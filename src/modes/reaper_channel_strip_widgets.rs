use std::time::Duration;

use crate::midi::v1m::EncoderRingMode::{FromCenter, FromLeft};
use crate::modes::color;
use crate::modes::color::RgbColor;
use crate::modes::reaper_channel_strip_router::{
    BandMode, ChannelStripMsg, CompBypass, CompMsg, CompMsgFormatted, CompOrder, CompType,
    EqBypass, EqMsg, EqMsgFormatted, EqPosition, EqType, GainMsg, GainMsgFormatted,
    SaturationBypass, SaturationMsg, SaturationMsgFormatted, SaturationType, TrimMsg,
    TrimMsgFormatted,
};
use crate::modes::reaper_fx::tdrvos_slick_eqge_vst as Slick;
use crate::modes::widget;
use crate::modes::widget::{
    Dirty, Disp, EncoderTurn, Widget, WidgetMode, WidgetView, WidgetViewBuilder, apply_accel,
    apply_accel_center, encoder_ring_msg,
};

// Scribble strips:
//
// Top displays:
// - Color is set per function (EQ, Comp, etc)
// - Range
// - Top line: function
// - Second line: numeric
// - Third line: click-in function
// - Bottom line: shift function
//
// Lower displays:
// - Top line: track name
// - Bottom line: ?

// Architecture ideas:
//
// In this mode, faders do the same thing as ReaperVolumePanMode. Faders are the surfaces where being out
// of step with Reaper can cause us problems, so for the unique channel strip stuff here, we have
// less stringent requirements around state synchronization.
//
// The channel-strip specific stuff here cares about the *top displays*. Each of these displays can
// implement its own adapter that encapsulates all channel-strip specific behavior:
//
// INPUT:
// - Encoder position
// - Encode press (used for push-in mode)
// - Encoder release (used to exit push-in mode or register click)
// - Shift (comes globally)
//
// OUTPUT:
// - Color
// - Range
// - Numeric value
// - Click-in function
// - Shift function
//
// In shift mode, display the click-in function on line 3 but not the shift function
//
// OUTPUTs can simply follow our best-known feedback values. We don't need to gate upstream
// messages for synchronization because the values shown on the displays do not affect inputs.
// Inputs are relative anyway.
//
// There should be some abstraction for hooking up messages to ChannelLayers. The naive
// implementation talks to some kind of reaper "compound" plugin. But we also need some kind of
// fallback implementation that does a best-effort mapping based on whatever plugins appear on the
// track. This is trickier.
//
// Dataflow goes:
// Reaper -> Router -> ChannelWidget -> Hardware
//
// Router links up messages to the appropriate ChannelWidget inputs?

// Architecture
// ChannelMode is responsible for processing and dispatching messages from downstream. Router is
// resopnsible for dispatching messages both to and from upsream.
//
// On receiving a message from downstream:
// - Update state for EACH widget
//      - Select Press/Release -> update all of them
//      - Encoder press -> update only the relevant widget
// - All of this happens in the main thread, all directly by ChannelMode.
// - For encoder turn messages, call the appropriate widget's message (part of the Widget trait)
// - Widget holds text for all the modes. Widget updates text accordingly. Widget returns a dirty flag to ChannelMode, which ChannelMode updates
// - Encoders return a vec of messages to send both upstream and downstream
//      - Downstream: encoder LED ring messages
//      - Upstream: ChannelMessages that go to the router
// - At the top of each loop where ChannelMode processes inputs on its crossbeam channels, check
// dity bit. If dirty AND we are not in backoff, coalesce text from all widgets and send downstream
// message(s) accordingly. If either not dirty or in backoff, no action.
//
// Notably, we can route all messages from downstream exactly where they need to go, meaning there
// is no need to send messages to all widgets and do fallthrough to the next widget if the message was irrelevant. Maybe we can do something similar in router for messages from upstream.
//
// ChannelMode processes messages from downstream and sets sets WidgetMode. Upstream can never
// change WidgetMode. WidgetMode is a key driver of scribble strip values.
//
// ChannelMode process incoming messages from upstream but delegates their processing to
// ChannelRouter. ChannelRouter turns these into ChannelMessages. Widgets also send ChannelMessages
// back to ChannelRouter, who converts them into the appropriate TrackMsg to send upward.
//
// Incoming ChannelMessages to a widget _can_ result in additional messages going downstream.
//
// IMPORTANT: widgets should NEVER access the upstream/downstream channels direcdtly

const EPHEMERAL_DURATION: Duration = Duration::from_millis(2000);

#[derive(Clone, Debug, Default)]
pub struct ChannelStripSnapshot {
    pub eq_enabled: Option<bool>,
    pub eq_type: Option<Slick::EQModel>,
    pub eq_pos: Option<EqPosition>,
    pub low_mode: Option<BandMode>,
    pub high_mode: Option<BandMode>,
    pub comp1_enabled: Option<bool>,
    pub comp2_enabled: Option<bool>,
    pub comp1_type: Option<CompType>,
    pub comp2_type: Option<CompType>,
    pub comp_1_sidechain_freq: Option<f32>,
    pub comp_2_sidechain_freq: Option<f32>,
    pub comp_order: Option<CompOrder>,
}

// ----------------------
// Individual Widget implementations
// ----------------------

pub type ChannelStripWidget =
    dyn Widget<UpstreamMsg = ChannelStripMsg, Snapshot = ChannelStripSnapshot>;

pub type DownstreamOutcome = widget::DownstreamOutcome<ChannelStripMsg, ChannelStripSnapshot>;
pub type UpstreamOutcome = widget::UpstreamOutcome;

// FIXME: it seems like we could ignore most feedback on the handle_click, handle_encoder_turn paths
// and trust handle_upstream to do all of it. This would simplify things significantly.
//
// TODO: we can probably change .dirty() to be aware of scopes, thus only updating if we are in the
// relevant shift/non-shift scope?
//
// TODO: in very many cases, we process Msg and MsgFormatted on the same widget elements. We could
// probably combine these into a single config directive to majorly reduce boilerplate in the handle_upsream match arms.
//
// FIXME: spec for EQ widgets has changed. Update according to channel_strip_design.md

pub struct LowFreqWidget {
    hw_idx: usize,
    view: WidgetView,
    freq: f32,
    hpf_mode: Slick::HPMode,
}

impl Widget for LowFreqWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        const DEFAULT_HP_MODE: Slick::HPMode = Slick::HPMode::Normal;
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_disabled("EnablEQ")
                .line2_disabled("")
                .line1_normal("Low Freq")
                .line2_normal("DisblEQ")
                .line1_shift("HP Freq")
                .line2_shift(DEFAULT_HP_MODE.as_str())
                .color_normal(color::DARK_BROWN)
                .color_shift(color::DARK_BROWN)
                .build(),
            freq: 0.1,
            hpf_mode: Slick::HPMode::Normal,
        }
    }
    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if snapshot.eq_enabled == Some(true) {
            self.set_mode(WidgetMode::Normal);
        } else {
            self.set_mode(WidgetMode::Disabled);
        }
        None
    }
    fn on_click(&mut self) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => Some(
                DownstreamOutcome::default()
                    .upstream(ChannelStripMsg::EnableEq)
                    .dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
                    .snapshot(ChannelStripSnapshot {
                        eq_enabled: Some(true),
                        ..Default::default()
                    }),
            ),
            WidgetMode::Normal => Some(
                DownstreamOutcome::default()
                    .upstream(ChannelStripMsg::DisableEq)
                    .dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
                    .snapshot(ChannelStripSnapshot {
                        eq_enabled: Some(false),
                        ..Default::default()
                    }),
            ),
            _ => None,
        }
    }

    fn on_shift_click(
        &mut self,
    ) -> Option<widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
        self.hpf_mode.next();
        Some(
            DownstreamOutcome::default()
                .upstream(Slick::Param::HPMode(self.hpf_mode).into())
                .dirty(Dirty::LINE2)
                .snapshot(ChannelStripSnapshot {
                    ..Default::default()
                }),
        )
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Normal => {
                self.freq = apply_accel(self.freq, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(Slick::Param::HPFreq(self.freq).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.freq, FromLeft))
                        .dirty(Dirty::LINE1),
                )
            }
            WidgetMode::Shift => {
                self.hpf_mode.step(turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(Slick::Param::HPMode(self.hpf_mode).into())
                        .dirty(Dirty::LINE2),
                )
            }
            _ => None,
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableEq => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableEq => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::SlickEq(msg) => match msg {
                Slick::Param::HPFreq(freq) => {
                    self.freq = freq;
                    UpstreamOutcome::default()
                        .dirty(Dirty::LINE1)
                        .downstream(encoder_ring_msg(self.hw_idx, self.freq, FromLeft))
                }
                Slick::Param::HPMode(hpf_mode) => {
                    self.hpf_mode = hpf_mode;
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                _ => UpstreamOutcome::default(),
            },
            ChannelStripMsg::SlickEqFormatted(msg) => match msg {
                Slick::ParamFormatted::HPFreq(formatted /*String*/) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                Slick::ParamFormatted::HPMode(formatted /*String*/) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE2)
                    .schedule_msgs(self.set_line2_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct LowGainWidget {
    hw_idx: usize,
    view: WidgetView,

    freq: f32,
    low_shape: Slick::LOWShape,
    eq_type: Slick::EQModel,
    low_bypass: Slick::LOWBypass,
}

impl Widget for LowGainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        const DEFAULT_LOW_SHAPE: Slick::LOWShape = Slick::LOWShape::Shelf;
        const DEFAULT_EQ_TYPE: Slick::EQModel = Slick::EQModel::American;
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("LowGain")
                .line2_normal(DEFAULT_LOW_SHAPE.as_str())
                .line1_shift(DEFAULT_EQ_TYPE.as_str())
                .line2_shift(Slick::LOWBypass::On.as_str())
                .color_normal(color::BROWN)
                .color_shift(color::BROWN)
                .build(),
            freq: 0.2,
            low_shape: DEFAULT_LOW_SHAPE,
            eq_type: DEFAULT_EQ_TYPE,
            low_bypass: Slick::LOWBypass::On,
        }
    }
    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if snapshot.eq_enabled == Some(true) {
            self.set_mode(WidgetMode::Normal);
        } else {
            self.set_mode(WidgetMode::Disabled);
        }
        None
    }

    fn on_click(&mut self) -> Option<DownstreamOutcome> {
        self.low_shape = self.low_shape.next();
        Some(
            DownstreamOutcome::default()
                .upstream(Slick::Param::LOWShape(self.low_shape).into())
                .dirty(Dirty::LINE2),
        )
    }

    fn on_shift_click(&mut self) -> Option<DownstreamOutcome> {
        self.low_bypass = self.low_bypass.next();
        Some(
            DownstreamOutcome::default()
                .upstream(Slick::Param::LOWBypass(self.low_bypass).into())
                .dirty(Dirty::LINE2),
        )
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal => {
                self.freq = apply_accel(self.freq, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(Slick::Param::LOWFreq(self.freq).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.freq, FromLeft))
                        .dirty(Dirty::LINE1),
                )
            }
            WidgetMode::Shift => {
                self.eq_type = self.eq_type.step(turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(Slick::Param::EQModel(self.eq_type).into())
                        .dirty(Dirty::LINE2),
                )
            }
            _ => None,
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableEq => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableEq => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::SlickEq(msg) => match msg {
                Slick::Param::LOWFreq(freq) => {
                    self.freq = freq;
                    UpstreamOutcome::default().downstream(encoder_ring_msg(
                        self.hw_idx,
                        self.freq,
                        FromLeft,
                    ))
                }
                Slick::Param::LOWShape(shape) => {
                    self.low_shape = shape;
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                Slick::Param::EQModel(eq_type) => {
                    self.eq_type = eq_type;
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                Slick::Param::LOWBypass(bypass) => {
                    self.low_bypass = bypass;
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                _ => UpstreamOutcome::default(),
            },
            ChannelStripMsg::SlickEqFormatted(msg) => match msg {
                Slick::ParamFormatted::LOWFreq(formatted /*String*/) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                Slick::ParamFormatted::LOWShape(formatted) => {
                    self.set_line2(Disp::Normal, &formatted);
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                Slick::ParamFormatted::EQModel(formatted) => {
                    self.set_line1(Disp::Shift, &formatted);
                    UpstreamOutcome::default().dirty(Dirty::LINE1)
                }
                Slick::ParamFormatted::LOWBypass(formatted) => {
                    self.set_line2(Disp::Shift, &formatted);
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
        // TODO
    }
}

pub struct MidFreqWidget {
    hw_idx: usize,
    view: WidgetView,

    freq: f32,
    shape: Slick::MIDShape,
    out_stage_drive: f32,
}

impl Widget for MidFreqWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        const DEFAULT_MID_SHAPE: Slick::MIDShape = Slick::MIDShape::Bell;
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("MidFreq")
                .line2_normal(DEFAULT_MID_SHAPE.as_str())
                .line1_shift("OutDrv")
                .color_normal(color::BROWN)
                .color_shift(color::BROWN)
                .build(),
            freq: 0.5,
            shape: DEFAULT_MID_SHAPE,
            out_stage_drive: 0.0,
        }
    }
    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if snapshot.eq_enabled == Some(true) {
            self.set_mode(WidgetMode::Normal);
        } else {
            self.set_mode(WidgetMode::Disabled);
        }
        None
    }

    fn on_click(&mut self) -> Option<DownstreamOutcome> {
        self.shape = self.shape.next();
        Some(
            DownstreamOutcome::default()
                .upstream(Slick::Param::MIDShape(self.shape).into())
                .dirty(Dirty::LINE2),
        )
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal => {
                self.freq = apply_accel_center(self.freq, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(Slick::Param::MIDFreq(self.freq).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.freq, FromLeft)),
                )
            }
            _ => None,
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableEq => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableEq => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::SlickEq(msg) => match msg {
                Slick::Param::MIDFreq(freq) => {
                    self.freq = freq;
                    // FIXME: we need these downstream messages to only fire in the appropriate scope!
                    UpstreamOutcome::default().downstream(encoder_ring_msg(
                        self.hw_idx,
                        self.freq,
                        FromLeft,
                    ))
                }
                Slick::Param::MIDShape(shape) => {
                    self.shape = shape;
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                Slick::Param::OUTDrive(drive) => {
                    self.out_stage_drive = drive;
                    UpstreamOutcome::default().dirty(Dirty::LINE1)
                }
                _ => UpstreamOutcome::default(),
            },
            ChannelStripMsg::SlickEqFormatted(msg) => match msg {
                Slick::ParamFormatted::MIDFreq(formatted /*String*/) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                Slick::ParamFormatted::MIDShape(formatted) => {
                    self.set_line2(Disp::Normal, &formatted);
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                Slick::ParamFormatted::OUTDrive(formatted /*String*/) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Shift,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct MidGainWidget {
    hw_idx: usize,
    view: WidgetView,

    gain: f32,
    out_stage_type: Slick::OUTStage,
    mid_bypass: Slick::MIDBypass,
}

impl Widget for MidGainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        const DEFAULT_OUT_STAGE_TYPE: Slick::OUTStage = Slick::OUTStage::Clean;
        const DEFAULT_MID_BYPASS: Slick::MIDBypass = Slick::MIDBypass::On;
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("MidGain")
                .line2_normal("Q")
                .line1_shift("LMFreq")
                .line2_shift("Q")
                .color_normal(color::DARK_BLUE)
                .color_shift(color::DARK_BLUE)
                .build(),
            gain: 0.5,
            q: 0.5,
        }
    }
    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if snapshot.eq_enabled == Some(true) {
            self.set_mode(WidgetMode::Normal);
        } else {
            self.set_mode(WidgetMode::Disabled);
        }
        None
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal | WidgetMode::Shift => {
                self.gain = apply_accel(self.gain, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(EqMsg::LmFreq(self.gain).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.gain, FromLeft))
                        .dirty(Dirty::LINE1),
                )
            }
            WidgetMode::Press | WidgetMode::ShiftPress => {
                self.q = apply_accel(self.q, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(EqMsg::LmQ(self.q).into())
                        .dirty(Dirty::LINE2),
                )
            }
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableEq(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableEq => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::Eq(msg) => match msg {
                EqMsg::LmFreq(freq) => {
                    self.gain = freq;
                    UpstreamOutcome::default().downstream(encoder_ring_msg(
                        self.hw_idx,
                        self.gain,
                        FromLeft,
                    ))
                }
                EqMsg::LmQ(q) => {
                    self.q = q;
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                _ => UpstreamOutcome::default(),
            },
            ChannelStripMsg::EqFormatted(msg) => match msg {
                EqMsgFormatted::LmFreq(freq) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &freq,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }

    fn line2_text(&self) -> String {
        match self.mode() {
            WidgetMode::Disabled => String::new(),
            _ => format!("{} Q", self.q),
        }
    }
}

pub struct LMGainWidget {
    hw_idx: usize,
    view: WidgetView,

    gain: f32,
}

impl Widget for LMGainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("LMGain")
                .line2_normal("zero")
                .line1_shift("LMGain")
                .line2_shift("zero")
                .color_normal(color::DARK_BLUE)
                .color_shift(color::DARK_BLUE)
                .build(),
            gain: 0.0,
        }
    }

    fn on_click(&mut self) -> Option<DownstreamOutcome> {
        self.gain = 0.5;
        Some(
            DownstreamOutcome::default()
                .upstream(EqMsg::LmGain(self.gain).into())
                .downstream(encoder_ring_msg(self.hw_idx, self.gain, FromCenter))
                .dirty(Dirty::LINE1),
        )
    }
    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if snapshot.eq_enabled == Some(true) {
            self.set_mode(WidgetMode::Normal);
        } else {
            self.set_mode(WidgetMode::Disabled);
        }
        None
    }

    fn on_shift_click(&mut self) -> Option<DownstreamOutcome> {
        self.on_click()
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal | WidgetMode::Shift => {
                self.gain = apply_accel_center(self.gain, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(EqMsg::LmGain(self.gain).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.gain, FromCenter))
                        .dirty(Dirty::LINE1),
                )
            }
            _ => None,
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableEq(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableEq => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::Eq(msg) => match msg {
                EqMsg::LmGain(gain) => {
                    self.gain = gain;
                    UpstreamOutcome::default().downstream(encoder_ring_msg(
                        self.hw_idx,
                        self.gain,
                        FromCenter,
                    ))
                }
                _ => UpstreamOutcome::default(),
            },
            ChannelStripMsg::EqFormatted(msg) => match msg {
                EqMsgFormatted::LmGain(formatted /*String*/) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct HMFreqWidget {
    hw_idx: usize,
    view: WidgetView,

    freq: f32,
    q: f32,
}

impl Widget for HMFreqWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("HMFreq")
                .line2_normal("Q")
                .line1_shift("HMFreq")
                .line2_shift("Q")
                .color_normal(color::GREEN)
                .color_shift(color::GREEN)
                .build(),
            freq: 0.5,
            q: 0.5,
        }
    }
    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if snapshot.eq_enabled == Some(true) {
            self.set_mode(WidgetMode::Normal);
        } else {
            self.set_mode(WidgetMode::Disabled);
        }
        None
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal | WidgetMode::Shift => {
                self.freq = apply_accel(self.freq, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(EqMsg::HmFreq(self.freq).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.freq, FromLeft))
                        .dirty(Dirty::LINE1),
                )
            }
            WidgetMode::Press | WidgetMode::ShiftPress => {
                self.q = apply_accel(self.q, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(EqMsg::HmQ(self.q).into())
                        .dirty(Dirty::LINE2),
                )
            }
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableEq(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableEq => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::Eq(msg) => match msg {
                EqMsg::HmFreq(freq) => {
                    self.freq = freq;
                    UpstreamOutcome::default().downstream(encoder_ring_msg(
                        self.hw_idx,
                        self.freq,
                        FromLeft,
                    ))
                }
                EqMsg::HmQ(q) => {
                    self.q = q;
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                _ => UpstreamOutcome::default(),
            },
            ChannelStripMsg::EqFormatted(msg) => match msg {
                EqMsgFormatted::HmFreq(freq) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &freq,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }

    fn line2_text(&self) -> String {
        match self.mode() {
            WidgetMode::Disabled => String::new(),
            _ => format!("{} Q", self.q),
        }
    }
}

pub struct HMGainWidget {
    hw_idx: usize,
    view: WidgetView,

    gain: f32,
}

impl Widget for HMGainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("HMGain")
                .line2_normal("zero")
                .line1_shift("HMGain")
                .line2_shift("zero")
                .color_normal(color::GREEN)
                .color_shift(color::GREEN)
                .build(),
            gain: 0.0,
        }
    }
    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if snapshot.eq_enabled == Some(true) {
            self.set_mode(WidgetMode::Normal);
        } else {
            self.set_mode(WidgetMode::Disabled);
        }
        None
    }

    fn on_click(&mut self) -> Option<DownstreamOutcome> {
        self.gain = 0.5;
        Some(
            DownstreamOutcome::default()
                .upstream(EqMsg::HmGain(0.0).into())
                .downstream(encoder_ring_msg(self.hw_idx, 0.0, FromCenter))
                .dirty(Dirty::LINE1),
        )
    }

    fn on_shift_click(&mut self) -> Option<DownstreamOutcome> {
        self.on_click()
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal | WidgetMode::Shift => {
                self.gain = apply_accel_center(self.gain, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(EqMsg::HmGain(self.gain).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.gain, FromCenter))
                        .dirty(Dirty::LINE1),
                )
            }
            _ => None,
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableEq(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableEq => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::Eq(msg) => match msg {
                EqMsg::HmGain(gain) => {
                    self.gain = gain;
                    UpstreamOutcome::default().downstream(encoder_ring_msg(
                        self.hw_idx,
                        self.gain,
                        FromCenter,
                    ))
                }
                _ => UpstreamOutcome::default(),
            },
            ChannelStripMsg::EqFormatted(msg) => match msg {
                EqMsgFormatted::HmGain(formatted /*String*/) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct HiFreqWidget {
    hw_idx: usize,
    view: WidgetView,

    freq: f32,
    q: f32,
    band_mode: BandMode,
}

impl Widget for HiFreqWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        const DEFAULT_BAND_MODE: BandMode = BandMode::Shelf;
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("Hi Freq")
                .line2_normal("Q")
                .line1_shift("Hi Mode")
                .line2_shift(DEFAULT_BAND_MODE.as_str())
                .color_normal(color::RED)
                .color_shift(color::RED)
                .build(),
            freq: 0.5,
            q: 0.5,
            band_mode: DEFAULT_BAND_MODE,
        }
    }
    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if snapshot.eq_enabled == Some(true) {
            self.set_mode(WidgetMode::Normal);
        } else {
            self.set_mode(WidgetMode::Disabled);
        }
        None
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal | WidgetMode::Press => {
                self.freq = apply_accel(self.freq, turn);
                match self.band_mode {
                    BandMode::Shelf => self.set_line2(Disp::Normal, &format!("{} Q", self.q)),
                    BandMode::Bell => self.set_line2(Disp::Normal, ""),
                }
                Some(
                    DownstreamOutcome::default()
                        .upstream(EqMsg::HighFreq(self.freq).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.freq, FromLeft))
                        .dirty(Dirty::LINE1),
                )
            }
            WidgetMode::Shift | WidgetMode::ShiftPress => {
                self.band_mode = self.band_mode.step(turn);
                self.set_line2(Disp::Shift, self.band_mode.as_str());
                Some(
                    DownstreamOutcome::default()
                        .upstream(EqMsg::HighBandMode(self.band_mode).into())
                        .dirty(Dirty::LINE2),
                )
            }
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableEq(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableEq => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::Eq(msg) => match msg {
                EqMsg::HighFreq(freq) => {
                    self.freq = freq;
                    UpstreamOutcome::default().downstream(encoder_ring_msg(
                        self.hw_idx,
                        self.freq,
                        FromLeft,
                    ))
                }
                EqMsg::HighQ(q) => {
                    self.q = q;
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                EqMsg::HighBandMode(band_mode) => {
                    self.band_mode = band_mode;
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                _ => UpstreamOutcome::default(),
            },
            ChannelStripMsg::EqFormatted(msg) => match msg {
                EqMsgFormatted::HighFreq(freq) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &freq,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
    // fn line2_text(&self) -> String {
    //     match self.mode() {
    //         WidgetMode::Disabled => String::new(),
    //         WidgetMode::Normal | WidgetMode::Press => format!("{} Q", self.q),
    //         // TODO: what do we do here?
    //         WidgetMode::Shift | WidgetMode::ShiftPress => self.view.line2_shift.clone(),
    //     }
    // }
}

pub struct HiGainWidget {
    hw_idx: usize,
    view: WidgetView,

    gain: f32,
    sides_gain: f32,

    band_mode: BandMode,
}

impl Widget for HiGainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("Hi Gain")
                .line2_normal("zero")
                .line1_shift("HiSides")
                .line2_shift("zero")
                .color_normal(color::RED)
                .color_shift(color::PINK)
                .build(),
            gain: 0.0,
            sides_gain: 0.0,
            band_mode: BandMode::Bell,
        }
    }
    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if snapshot.eq_enabled == Some(true) {
            self.set_mode(WidgetMode::Normal);
        } else {
            self.set_mode(WidgetMode::Disabled);
        }
        None
    }

    // NOTE: I don't think we actually need this, since we trust upstream to give us a repr of the
    // actual value it has set for whatever mode we're in
    // fn handle_snapshot(
    //     &mut self,
    //     snapshot: &ChannelStripSnapshot,
    // ) -> Option<DownstreamOutcome> {
    //     if let Some(band_mode) = snapshot.high_mode
    //         && band_mode != self.band_mode
    //     {
    //         self.band_mode = band_mode;
    //         return Some(
    //             DownstreamOutcome::default()
    //                 .dirty(Dirty::LINE2)
    //                 .downstream(encoder_ring_msg(self.hw_idx, 0.0, FromCenter)),
    //         );
    //     }
    //     None
    // }

    fn on_click(&mut self) -> Option<DownstreamOutcome> {
        self.gain = 0.5;
        Some(
            DownstreamOutcome::default()
                .upstream(EqMsg::HighGain(self.gain).into())
                .downstream(encoder_ring_msg(self.hw_idx, self.gain, FromCenter))
                .dirty(Dirty::LINE1),
        )
    }

    fn on_shift_click(&mut self) -> Option<DownstreamOutcome> {
        self.sides_gain = 0.5;
        Some(
            DownstreamOutcome::default()
                .upstream(EqMsg::HighSidesGain(self.sides_gain).into())
                .downstream(encoder_ring_msg(self.hw_idx, self.sides_gain, FromCenter))
                .dirty(Dirty::LINE2),
        )
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal | WidgetMode::Shift => {
                self.gain = apply_accel_center(self.gain, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(EqMsg::HighGain(self.gain).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.gain, FromLeft))
                        .dirty(Dirty::LINE1),
                )
            }
            WidgetMode::Press | WidgetMode::ShiftPress => {
                self.sides_gain = apply_accel_center(self.sides_gain, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(EqMsg::HighSidesGain(self.sides_gain).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.sides_gain, FromCenter))
                        .dirty(Dirty::LINE2),
                )
            }
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableEq(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableEq => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::EqFormatted(msg) => match msg {
                EqMsgFormatted::HighGain(formatted /*String*/) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                EqMsgFormatted::HighSidesGain(formatted /*String*/) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Shift,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct EqPosWidget {
    hw_idx: usize,
    view: WidgetView,

    eq_pos: EqPosition,
    eq_in: EqBypass,

    comp_order: CompOrder,

    eq_type: EqType,
}

impl Widget for EqPosWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        const DEFAULT_EQ_POS: EqPosition = EqPosition::First;
        const DEFAULT_EQ_IN: EqBypass = EqBypass::IN;
        const DEFAULT_COMP_ORDER: CompOrder = CompOrder::C1toC2;
        const DEFAULT_EQ_TYPE: EqType = EqType::Digital;
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal(DEFAULT_EQ_POS.as_str())
                .line2_normal(DEFAULT_EQ_IN.as_str())
                .line1_shift("CmpOrdr")
                .line2_shift(DEFAULT_COMP_ORDER.as_str())
                .color_normal(color::BLACK)
                .color_shift(color::BLACK)
                .starting_mode(WidgetMode::Normal)
                .build(),
            eq_pos: DEFAULT_EQ_POS,
            eq_in: DEFAULT_EQ_IN,
            comp_order: DEFAULT_COMP_ORDER,
            eq_type: DEFAULT_EQ_TYPE,
        }
    }

    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if let Some(eq_type) = snapshot.eq_type {
            self.eq_type = eq_type;
        }
        None
    }

    fn on_click(&mut self) -> Option<DownstreamOutcome> {
        self.eq_in.next();
        self.set_line2(Disp::Normal, self.eq_in.as_str());
        Some(match self.eq_in {
            EqBypass::IN => DownstreamOutcome::default()
                .upstream(ChannelStripMsg::EnableEq(self.eq_type))
                .dirty(Dirty::LINE2),
            EqBypass::OUT => DownstreamOutcome::default()
                .upstream(ChannelStripMsg::DisableEq)
                .dirty(Dirty::LINE2),
        })
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal | WidgetMode::Press => {
                self.eq_pos = self.eq_pos.step(turn);
                self.set_line1(Disp::Normal, self.eq_pos.as_str());
                Some(
                    DownstreamOutcome::default()
                        .upstream(ChannelStripMsg::EqPos(self.eq_pos))
                        .dirty(Dirty::LINE1 | Dirty::LINE2),
                )
            }
            WidgetMode::Shift | WidgetMode::ShiftPress => {
                self.comp_order = self.comp_order.step(turn);
                self.set_line2(Disp::Shift, self.comp_order.as_str());
                Some(
                    DownstreamOutcome::default()
                        .upstream(ChannelStripMsg::CompOrder(self.comp_order))
                        .dirty(Dirty::LINE2),
                )
            }
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            _ => UpstreamOutcome::default(),
        }
    }
}

const COMP1_COLOR: RgbColor = color::AMBER;
const COMP2_COLOR: RgbColor = color::WHITE;
const DEFAULT_COMP1_TYPE: CompType = CompType::Eleven76;
const DEFAULT_COMP2_TYPE: CompType = CompType::LA2A;

pub struct CompThreshWidget {
    hw_idx: usize,
    view: WidgetView,

    comp1_enabled: bool,
    comp2_enabled: bool,
    comp1_thresh: f32,
    comp1_attack: f32,
    comp2_thresh: f32,
    comp2_attack: f32,

    comp1_type: CompType,
    comp2_type: CompType,
}

impl Widget for CompThreshWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_disabled(DEFAULT_COMP1_TYPE.as_str())
                .line2_disabled("EblCmp1")
                .line1_normal("CompThr")
                .line2_normal("20ms") //TODO:
                .line1_shift("Cmp2Thr")
                .line2_shift("20ms") //TODO:
                .color_normal(COMP1_COLOR)
                .color_shift(COMP2_COLOR)
                .build(),
            comp1_enabled: false,
            comp2_enabled: false,
            comp1_thresh: 0.5,
            comp1_attack: 0.5,
            comp2_thresh: 0.5,
            comp2_attack: 0.5,
            comp1_type: DEFAULT_COMP1_TYPE,
            comp2_type: DEFAULT_COMP2_TYPE,
        }
    }

    fn on_click(&mut self) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => {
                self.comp1_enabled = true;
                self.set_mode(WidgetMode::Normal);
                Some(
                    DownstreamOutcome::default()
                        .upstream(ChannelStripMsg::EnableComp1(self.comp1_type))
                        .snapshot(ChannelStripSnapshot {
                            comp1_enabled: Some(self.comp1_enabled),
                            ..Default::default()
                        })
                        .dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR),
                )
            }
            _ => None,
        }
    }

    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if let Some(comp1_enabled) = snapshot.comp1_enabled {
            self.comp1_enabled = comp1_enabled;
            if self.mode() == WidgetMode::Disabled && self.comp1_enabled {
                self.set_mode(WidgetMode::Normal);
            }
        }
        if let Some(comp2_enabled) = snapshot.comp2_enabled {
            self.comp2_enabled = comp2_enabled;
        }
        if let Some(comp1_type) = snapshot.comp1_type {
            self.comp1_type = comp1_type;
        }
        if let Some(comp2_type) = snapshot.comp2_type {
            self.comp2_type = comp2_type;
        }

        // TODO: may need to change how we display Atk?

        None
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal => {
                self.comp1_thresh = apply_accel(self.comp1_thresh, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::CompThresh(self.comp1_thresh).into()),
                )
            }
            WidgetMode::Press => {
                self.comp1_attack = apply_accel(self.comp1_attack, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::CompAttack(self.comp1_attack).into())
                        .dirty(Dirty::LINE2),
                )
            }
            WidgetMode::Shift => {
                self.comp2_thresh = apply_accel(self.comp2_thresh, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::Comp2Thresh(self.comp2_thresh).into()),
                )
            }
            WidgetMode::ShiftPress => {
                self.comp2_attack = apply_accel(self.comp2_attack, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::Comp2Attack(self.comp2_attack).into())
                        .dirty(Dirty::LINE2),
                )
            }
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableComp1(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp1 => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            // TODO: need to do something about this but it gets a little tricky
            ChannelStripMsg::EnableComp2(_) => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp2 => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::CompFormatted(msg) => match msg {
                CompMsgFormatted::CompThresh(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                CompMsgFormatted::CompAttack(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE2)
                    .schedule_msgs(self.set_line2_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                CompMsgFormatted::Comp2Thresh(msg) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(Disp::Shift, &msg, EPHEMERAL_DURATION)),
                CompMsgFormatted::Comp2Attack(msg) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE2)
                    .schedule_msgs(self.set_line2_ephemeral(Disp::Shift, &msg, EPHEMERAL_DURATION)),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct CompRatWidget {
    hw_idx: usize,
    view: WidgetView,

    comp1_ratio: f32,
    comp2_ratio: f32,
    comp1_release: f32,
    comp2_release: f32,

    comp1_type: CompType,
    comp2_type: CompType,
}

impl Widget for CompRatWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("CompRat")
                .line2_normal("200ms") //TODO:
                .line1_shift("Cmp2Rat")
                .line2_shift("200ms") //TODO:
                .color_normal(COMP1_COLOR)
                .color_shift(COMP2_COLOR)
                .build(),
            comp1_ratio: 0.5,
            comp2_ratio: 0.5,
            comp1_release: 0.5,
            comp2_release: 0.5,
            comp1_type: DEFAULT_COMP1_TYPE,
            comp2_type: DEFAULT_COMP2_TYPE,
        }
    }

    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if let Some(comp1_enabled) = snapshot.comp1_enabled
            && self.mode() == WidgetMode::Disabled
            && comp1_enabled
        {
            self.set_mode(WidgetMode::Normal);
        }
        if let Some(comp1_type) = snapshot.comp1_type {
            self.comp1_type = comp1_type;
        }
        if let Some(comp2_type) = snapshot.comp2_type {
            self.comp2_type = comp2_type;
        }
        None
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal => {
                self.comp1_ratio = apply_accel(self.comp1_ratio, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::CompRatio(self.comp1_ratio).into()),
                )
            }
            WidgetMode::Press => {
                self.comp1_release = apply_accel(self.comp1_release, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::CompRelease(self.comp1_release).into())
                        .dirty(Dirty::LINE2),
                )
            }
            WidgetMode::Shift => {
                self.comp2_ratio = apply_accel(self.comp2_ratio, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::Comp2Ratio(self.comp2_ratio).into()),
                )
            }
            WidgetMode::ShiftPress => {
                self.comp2_release = apply_accel(self.comp2_release, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::Comp2Release(self.comp2_release).into())
                        .dirty(Dirty::LINE2),
                )
            }
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableComp1(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp1 => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            // TODO: need to do something about this but it gets a little tricky
            ChannelStripMsg::EnableComp2(_) => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp2 => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::CompFormatted(msg) => match msg {
                CompMsgFormatted::CompRatio(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                CompMsgFormatted::CompRelease(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE2)
                    .schedule_msgs(self.set_line2_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                CompMsgFormatted::Comp2Ratio(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Shift,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                CompMsgFormatted::Comp2Release(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE2)
                    .schedule_msgs(self.set_line2_ephemeral(
                        Disp::Shift,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct CompMkpWidget {
    hw_idx: usize,
    view: WidgetView,

    comp1_makeup: f32,
    comp2_makeup: f32,
    comp1_sidechain_freq: f32,
    comp2_sidechain_freq: f32,

    comp1_type: CompType,
    comp2_type: CompType,
}

impl Widget for CompMkpWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("CompMkp")
                .line2_normal("SideFreq") //TODO:
                .line1_shift("Cmp2Mkp")
                .line2_shift("SideFreq") //TODO:
                .color_normal(COMP1_COLOR)
                .color_shift(COMP2_COLOR)
                .build(),
            comp1_makeup: 0.5,
            comp2_makeup: 0.5,
            comp1_sidechain_freq: 0.5,
            comp2_sidechain_freq: 0.5,
            comp1_type: DEFAULT_COMP1_TYPE,
            comp2_type: DEFAULT_COMP2_TYPE,
        }
    }

    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if let Some(comp1_enabled) = snapshot.comp1_enabled
            && self.mode() == WidgetMode::Disabled
            && comp1_enabled
        {
            self.set_mode(WidgetMode::Normal);
        }
        if let Some(comp1_type) = snapshot.comp1_type {
            self.comp1_type = comp1_type;
        }
        if let Some(comp2_type) = snapshot.comp2_type {
            self.comp2_type = comp2_type;
        }
        None
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal => {
                self.comp1_makeup = apply_accel_center(self.comp1_makeup, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::CompMakeup(self.comp1_makeup).into()),
                )
            }
            WidgetMode::Press => {
                self.comp1_sidechain_freq = apply_accel(self.comp1_sidechain_freq, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::CompScFilter(self.comp1_sidechain_freq).into())
                        .dirty(Dirty::LINE2),
                )
            }
            WidgetMode::Shift => {
                self.comp2_makeup = apply_accel_center(self.comp2_makeup, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::Comp2Makeup(self.comp2_makeup).into()),
                )
            }
            WidgetMode::ShiftPress => {
                self.comp2_sidechain_freq = apply_accel(self.comp2_sidechain_freq, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(CompMsg::Comp2ScFilter(self.comp2_sidechain_freq).into())
                        .dirty(Dirty::LINE2),
                )
            }
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableComp1(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp1 => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            // TODO: need to do something about this but it gets a little tricky
            ChannelStripMsg::EnableComp2(_) => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp2 => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::CompFormatted(msg) => match msg {
                CompMsgFormatted::CompMakeup(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                CompMsgFormatted::CompScFilter(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE2)
                    .schedule_msgs(self.set_line2_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                CompMsgFormatted::Comp2Makeup(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Shift,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                CompMsgFormatted::Comp2ScFilter(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE2)
                    .schedule_msgs(self.set_line2_ephemeral(
                        Disp::Shift,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct CompTypeWidget {
    hw_idx: usize,
    view: WidgetView,

    comp1_type: CompType,
    comp2_type: CompType,
    comp1_in: CompBypass,
    comp2_in: CompBypass,
}

impl Widget for CompTypeWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        const DEFAULT_COMP1_BYPASS: CompBypass = CompBypass::IN;
        const DEFAULT_COMP2_BYPASS: CompBypass = CompBypass::OUT;
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal(DEFAULT_COMP1_TYPE.as_str())
                .line2_normal(DEFAULT_COMP1_BYPASS.as_str())
                .line1_shift(DEFAULT_COMP2_TYPE.as_str())
                .line2_shift(DEFAULT_COMP2_BYPASS.as_str())
                .color_normal(COMP1_COLOR)
                .color_shift(COMP2_COLOR)
                .build(),
            comp1_type: DEFAULT_COMP1_TYPE,
            comp2_type: DEFAULT_COMP2_TYPE,
            comp1_in: CompBypass::IN,
            comp2_in: CompBypass::IN,
        }
    }

    fn handle_snapshot(&mut self, snapshot: &ChannelStripSnapshot) -> Option<DownstreamOutcome> {
        if let Some(comp1_enabled) = snapshot.comp1_enabled
            && self.mode() == WidgetMode::Disabled
            && comp1_enabled
        {
            self.set_mode(WidgetMode::Normal);
        }
        if let Some(comp1_type) = snapshot.comp1_type {
            self.comp1_type = comp1_type;
        }
        if let Some(comp2_type) = snapshot.comp2_type {
            self.comp2_type = comp2_type;
        }
        None
    }

    fn on_click(&mut self) -> Option<DownstreamOutcome> {
        self.comp1_in.next();
        self.set_line2(Disp::Normal, self.comp1_in.as_str());
        Some(match self.comp1_in {
            CompBypass::IN => {
                self.comp1_in = CompBypass::OUT;
                DownstreamOutcome::default()
                    .upstream(ChannelStripMsg::EnableComp1(self.comp1_type))
                    .dirty(Dirty::LINE2)
            }
            CompBypass::OUT => {
                self.comp1_in = CompBypass::IN;
                DownstreamOutcome::default()
                    .upstream(ChannelStripMsg::DisableComp1)
                    .dirty(Dirty::LINE2)
            }
        })
    }

    fn on_shift_click(&mut self) -> Option<DownstreamOutcome> {
        self.comp2_in.next();
        self.set_line2(Disp::Shift, self.comp2_in.as_str());
        Some(match self.comp2_in {
            CompBypass::IN => {
                self.comp2_in = CompBypass::OUT;
                DownstreamOutcome::default()
                    .upstream(ChannelStripMsg::EnableComp2(self.comp2_type))
                    .dirty(Dirty::LINE2)
            }
            CompBypass::OUT => {
                self.comp2_in = CompBypass::IN;
                DownstreamOutcome::default()
                    .upstream(ChannelStripMsg::DisableComp2)
                    .dirty(Dirty::LINE2)
            }
        })
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal => {
                self.comp1_type = self.comp1_type.step(turn);
                self.set_line1(Disp::Normal, self.comp1_type.as_str());
                Some(
                    DownstreamOutcome::default()
                        .upstream(ChannelStripMsg::CompType(self.comp1_type))
                        .dirty(Dirty::LINE1),
                )
            }
            WidgetMode::Shift => {
                self.comp2_type = self.comp2_type.step(turn);
                self.set_line1(Disp::Shift, self.comp2_type.as_str());
                Some(
                    DownstreamOutcome::default()
                        .upstream(ChannelStripMsg::Comp2Type(self.comp2_type))
                        .dirty(Dirty::LINE1),
                )
            }
            _ => None,
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableComp1(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp1 => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            // TODO: need to do something about this but it gets a little tricky
            ChannelStripMsg::EnableComp2(_) => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp2 => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct SatWidget {
    hw_idx: usize,
    view: WidgetView,

    sat_drive: f32,
    sat_in: SaturationBypass,
    sat_type: SaturationType,
}

impl Widget for SatWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        const DEFAULT_SAT_TYPE: SaturationType = SaturationType::Tape;
        const DEFAULT_SAT_IN: SaturationBypass = SaturationBypass::IN;
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("Saturation")
                .line2_normal(DEFAULT_SAT_TYPE.as_str())
                .line1_shift("Saturation")
                .line2_shift(DEFAULT_SAT_IN.as_str())
                .color_normal(color::ORANGE)
                .color_shift(color::ORANGE)
                .build(),
            sat_drive: 0.5,
            sat_in: SaturationBypass::IN,
            sat_type: SaturationType::Tape,
        }
    }
    fn on_shift_click(&mut self) -> Option<DownstreamOutcome> {
        self.sat_in.next();
        self.set_line2(Disp::Normal, self.sat_in.as_str());
        Some(match self.sat_in {
            SaturationBypass::IN => DownstreamOutcome::default()
                .upstream(ChannelStripMsg::EnableSaturation(self.sat_type))
                .dirty(Dirty::LINE2),
            SaturationBypass::OUT => DownstreamOutcome::default()
                .upstream(ChannelStripMsg::DisableSaturation)
                .dirty(Dirty::LINE2),
        })
    }
    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal | WidgetMode::Shift => {
                self.sat_drive = apply_accel_center(self.sat_drive, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(SaturationMsg::Saturation(self.sat_drive).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.sat_drive, FromLeft))
                        .dirty(Dirty::LINE1),
                )
            }
            WidgetMode::Press => {
                self.sat_type = self.sat_type.step(turn);
                self.set_line2(Disp::Normal, self.sat_type.as_str());
                Some(
                    DownstreamOutcome::default()
                        .upstream(ChannelStripMsg::SaturationType(self.sat_type))
                        .dirty(Dirty::LINE2),
                )
            }
            WidgetMode::ShiftPress => None,
        }
    }
    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableSaturation(_) => {
                self.set_mode(WidgetMode::Normal);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableSaturation => {
                self.set_mode(WidgetMode::Disabled);
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::SaturationFormatted(msg) => match msg {
                SaturationMsgFormatted::Saturation(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct GainWidget {
    hw_idx: usize,
    view: WidgetView,

    gain: f32,
    interface_gain: f32,
    trim: f32,
}

impl Widget for GainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("Gain")
                .line2_normal("Trim")
                .line1_shift("Gain")
                .line2_shift("Trim")
                .color_normal(color::BLACK)
                .color_shift(color::BLACK)
                .starting_mode(WidgetMode::Normal)
                .build(),
            gain: 0.5,
            interface_gain: 0.5,
            trim: 0.5,
        }
    }

    // TODO:
    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal | WidgetMode::Shift => {
                self.gain = apply_accel_center(self.gain, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(GainMsg::Gain(self.gain).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.gain, FromCenter))
                        .dirty(Dirty::LINE1),
                )
            }
            WidgetMode::Press | WidgetMode::ShiftPress => {
                self.trim = apply_accel_center(self.trim, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(TrimMsg::Trim(self.trim).into())
                        .dirty(Dirty::LINE2),
                )
            }
        }
    }

    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::GainFormatted(msg) => match msg {
                GainMsgFormatted::Gain(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
            },
            ChannelStripMsg::TrimFormatted(msg) => match msg {
                TrimMsgFormatted::Trim(formatted) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Shift,
                        &formatted,
                        EPHEMERAL_DURATION,
                    )),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

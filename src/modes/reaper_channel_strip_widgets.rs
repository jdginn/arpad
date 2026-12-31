use crate::midi::v1m::EncoderRingMode::{FromCenter, FromLeft};
use crate::modes::color;
use crate::modes::color::RgbColor;
use crate::modes::reaper_channel_strip_router::{
    ChannelStripMsg, CompBypass, CompMsg, CompMsgFormatted, CompOrder, CompType, EqBypass,
    EqPosition, GainMsg, GainMsgFormatted, SaturationBypass, SaturationMsg, SaturationMsgFormatted,
    SaturationType, TrimMsg, TrimMsgFormatted,
};
use crate::modes::reaper_fx::tdrvos_slick_eqge_vst as Slick;
use crate::modes::widget;
use crate::modes::widget::{
    Dirty, EncoderRing, EncoderTurn, Layer, PressState, Widget, WidgetView, WidgetViewBuilder,
    apply_accel, apply_accel_center,
};
use widget_macros::{gesture_bindings, upstream_bindings};

fn set_shared_ring(view: &mut WidgetView, ring: EncoderRing) -> bool {
    let normal_selected = view.set_ring(Layer::Normal, PressState::NotPressed, ring);
    let shift_selected = view.set_ring(Layer::Shift, PressState::NotPressed, ring);
    normal_selected || shift_selected
}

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

#[derive(Clone, Debug, Default)]
pub struct ChannelStripSnapshot {
    pub eq_pos: Option<EqPosition>,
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

fn toggle_eq_on_upstream(
    view: &mut WidgetView,
    msg: &ChannelStripMsg,
    outcome: UpstreamOutcome,
) -> UpstreamOutcome {
    match msg {
        ChannelStripMsg::EnableEq => outcome.dirty(view.set_active_layer(Layer::Normal)),
        ChannelStripMsg::DisableEq => outcome.dirty(view.set_active_layer(Layer::Disabled)),
        _ => outcome,
    }
}

pub struct LowFreqWidget {
    hw_idx: usize,
    low_freq: Slick::LOWFreq,
    hpf_freq: Slick::HPFreq,
    hpf_mode: Slick::HPMode,
}

impl Widget for LowFreqWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_HP_MODE: Slick::HPMode = Slick::HPMode::Normal;
        (
            Self {
                hw_idx,
                low_freq: 0.1,
                hpf_freq: 0.0,
                hpf_mode: Slick::HPMode::Normal,
            },
            WidgetViewBuilder::new()
                .line1_disabled("EnablEQ")
                .line2_disabled("")
                .line1_normal("Low Freq")
                .line2_normal("DisblEQ")
                .line1_shift("HP Freq")
                .line2_shift(DEFAULT_HP_MODE.as_str())
                .color_normal(color::DARK_BROWN)
                .color_shift(color::DARK_BROWN)
                .build(),
        )
    }

    gesture_bindings! {
        normal => continuous low_freq: Slick::Param::LOWFreq,
        shift => continuous hpf_freq: Slick::Param::HPFreq,
        shift_click => enum hpf_mode: Slick::Param::HPMode,
    }

    fn on_click_disabled(
        &mut self,
        _: &mut WidgetView,
    ) -> Option<widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
        Some(DownstreamOutcome::default().upstream(ChannelStripMsg::EnableEq))
    }

    fn on_click(&mut self, _: &mut WidgetView) -> Option<DownstreamOutcome> {
        Some(DownstreamOutcome::default().upstream(ChannelStripMsg::DisableEq))
    }

    upstream_bindings! {
        ring_index: hw_idx,
        state {
           Slick::Param::LOWFreq => low_freq,
           Slick::Param::HPFreq => hpf_freq,
           Slick::Param::HPMode => hpf_mode,
        }
        normal {
            ring => Slick::Param::LOWFreq,
        }
        shift {
            line1 => Slick::Param::HPFreq,
            line2 => Slick::Param::HPMode,
        }
    }
}

pub struct LowGainWidget {
    hw_idx: usize,
    low_gain: Slick::LOWGain,
    low_shape: Slick::LOWShape,
    eq_model: Slick::EQModel,
    low_bypass: Slick::LOWBypass,
}

impl Widget for LowGainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_LOW_SHAPE: Slick::LOWShape = Slick::LOWShape::Shelf;
        const DEFAULT_EQ_TYPE: Slick::EQModel = Slick::EQModel::American;
        (
            Self {
                hw_idx,
                low_gain: 0.2,
                low_shape: DEFAULT_LOW_SHAPE,
                eq_model: DEFAULT_EQ_TYPE,
                low_bypass: Slick::LOWBypass::On,
            },
            WidgetViewBuilder::new()
                .line1_normal("LowGain")
                .line2_normal(DEFAULT_LOW_SHAPE.as_str())
                .line1_shift(DEFAULT_EQ_TYPE.as_str())
                .line2_shift(Slick::LOWBypass::On.as_str())
                .color_normal(color::BROWN)
                .color_shift(color::BROWN)
                .build(),
        )
    }

    gesture_bindings! {
        normal => continuous low_gain: Slick::Param::LOWGain,
        click => enum low_shape: Slick::Param::LOWShape,
        shift => enum eq_model: Slick::Param::EQModel,
        shift_click => enum low_bypass: Slick::Param::LOWBypass,
    }

    upstream_bindings! {
        ring_index: hw_idx,
        state {
           Slick::Param::LOWGain => low_gain,
           Slick::Param::LOWShape => low_shape,
           Slick::Param::EQModel => eq_model,
           Slick::Param::LOWBypass => low_bypass,
        }
        normal {
            ring => Slick::Param::LOWGain,
            line1 => Slick::Param::LOWGain,
            line2 => Slick::Param::LOWShape,
        }
        shift {
            line1 => Slick::Param::EQModel,
            line2 => Slick::Param::LOWBypass,
        }
    }

    fn handle_unbound_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: &ChannelStripMsg,
        outcome: UpstreamOutcome,
    ) -> UpstreamOutcome {
        toggle_eq_on_upstream(view, msg, outcome)
    }
}

pub struct MidFreqWidget {
    hw_idx: usize,
    freq: f32,
    shape: Slick::MIDShape,
    out_stage_drive: Slick::OUTDrive,
}

impl Widget for MidFreqWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_MID_SHAPE: Slick::MIDShape = Slick::MIDShape::Bell;
        (
            Self {
                hw_idx,
                freq: 0.5,
                shape: DEFAULT_MID_SHAPE,
                out_stage_drive: 0.0,
            },
            WidgetViewBuilder::new()
                .line1_normal("MidFreq")
                .line2_normal(DEFAULT_MID_SHAPE.as_str())
                .line1_shift("OutDrv")
                .color_normal(color::BROWN)
                .color_shift(color::BROWN)
                .build(),
        )
    }

    gesture_bindings! {
        normal => continuous freq: Slick::Param::MIDFreq {accel: center},
        click => enum shape: Slick::Param::MIDShape,
        shift => continuous out_stage_drive: Slick::Param::OUTDrive {reset: 0.0},
    }

    upstream_bindings! {
        ring_index: hw_idx,
        state {
           Slick::Param::MIDFreq => freq,
           Slick::Param::MIDShape => shape,
           Slick::Param::OUTDrive => out_stage_drive,
        }
        normal {
            ring => Slick::Param::MIDFreq,
            line1 => Slick::Param::MIDFreq,
            line2 => Slick::Param::MIDShape,
        }
        shift {
            ring => Slick::Param::OUTDrive,
            line1 => Slick::Param::OUTDrive,
        }
    }

    fn handle_unbound_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: &ChannelStripMsg,
        outcome: UpstreamOutcome,
    ) -> UpstreamOutcome {
        toggle_eq_on_upstream(view, msg, outcome)
    }
}

pub struct MidGainWidget {
    hw_idx: usize,
    gain: f32,
    out_stage_type: Slick::OUTStage,
    mid_bypass: Slick::MIDBypass,
}

impl Widget for MidGainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_OUT_STAGE_TYPE: Slick::OUTStage = Slick::OUTStage::Linear;
        const DEFAULT_MID_BYPASS: Slick::MIDBypass = Slick::MIDBypass::On;
        (
            Self {
                hw_idx,
                gain: 0.5,
                out_stage_type: DEFAULT_OUT_STAGE_TYPE,
                mid_bypass: DEFAULT_MID_BYPASS,
            },
            WidgetViewBuilder::new()
                .line1_normal("MidGain")
                .line2_normal(DEFAULT_MID_BYPASS.as_str())
                .line1_shift(DEFAULT_OUT_STAGE_TYPE.as_str())
                .color_normal(color::DARK_BLUE)
                .color_shift(color::DARK_BLUE)
                .build(),
        )
    }

    gesture_bindings! {
        normal => continuous gain: Slick::Param::MIDGain,
        click => enum mid_bypass: Slick::Param::MIDBypass,
        shift => enum out_stage_type: Slick::Param::OUTStage,
    }

    upstream_bindings! {
        ring_index: hw_idx,
        state {
           Slick::Param::MIDGain => gain,
           Slick::Param::OUTStage => out_stage_type,
           Slick::Param::MIDBypass => mid_bypass,
        }
        normal {
            ring => Slick::Param::MIDGain,
            line1 => Slick::Param::MIDGain,
            line2 => Slick::Param::MIDBypass,
        }
        shift {
            line1 => Slick::Param::OUTStage,
        }
    }

    fn handle_unbound_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: &ChannelStripMsg,
        outcome: UpstreamOutcome,
    ) -> UpstreamOutcome {
        toggle_eq_on_upstream(view, msg, outcome)
    }
}

pub struct TiltFreqWidget {
    hw_idx: usize,

    freq: f32,
    shape: Slick::TiltType,
    eq_sat: Slick::EQSat,
}

impl Widget for TiltFreqWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_TILT_SHAPE: Slick::TiltType = Slick::TiltType::Normal;
        const DEFAULT_EQ_SAT: Slick::EQSat = Slick::EQSat::Off;
        (
            Self {
                hw_idx,
                freq: 0.0,
                shape: DEFAULT_TILT_SHAPE,
                eq_sat: DEFAULT_EQ_SAT,
            },
            WidgetViewBuilder::new()
                .line1_normal("TiltFreq")
                .line2_normal(DEFAULT_TILT_SHAPE.as_str())
                .line1_shift("EQSat")
                .line2_shift(DEFAULT_EQ_SAT.as_str())
                .color_normal(color::DARK_BLUE)
                .color_shift(color::DARK_BLUE)
                .build(),
        )
    }

    gesture_bindings! {
        normal => continuous freq: Slick::Param::TiltFreq {accel: center},
        click => enum shape: Slick::Param::TiltType,
        shift_click => enum eq_sat: Slick::Param::EQSat,
    }

    upstream_bindings! {
        ring_index: hw_idx,
        state {
           Slick::Param::TiltFreq => freq,
           Slick::Param::TiltType => shape,
           Slick::Param::EQSat => eq_sat,
        }
        normal {
            ring => Slick::Param::TiltFreq {mode: FromCenter},
            line1 => Slick::Param::TiltFreq,
            line2 => Slick::Param::TiltType,
        }
        shift {
            line1 => Slick::Param::EQSat,
        }
    }

    fn handle_unbound_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: &ChannelStripMsg,
        outcome: UpstreamOutcome,
    ) -> UpstreamOutcome {
        toggle_eq_on_upstream(view, msg, outcome)
    }
}

pub struct TiltGainWidget {
    hw_idx: usize,
    gain: f32,
    bypass: Slick::TiltBypass,
}

impl Widget for TiltGainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_TILT_BYPASS: Slick::TiltBypass = Slick::TiltBypass::On;
        (
            Self {
                hw_idx,
                gain: 0.5,
                bypass: DEFAULT_TILT_BYPASS,
            },
            WidgetViewBuilder::new()
                .line1_normal("TiltGain")
                .line2_normal(DEFAULT_TILT_BYPASS.as_str())
                .color_normal(color::GREEN)
                .color_shift(color::GREEN)
                .build(),
        )
    }

    gesture_bindings! {
        normal => continuous gain: Slick::Param::TiltGain {accel: center},
        click => enum bypass: Slick::Param::TiltBypass,
    }

    upstream_bindings! {
        ring_index: hw_idx,
        state {
           Slick::Param::TiltGain => gain,
           Slick::Param::TiltBypass => bypass,
        }
        normal {
            ring => Slick::Param::TiltGain {mode: FromCenter},
            line1 => Slick::Param::TiltGain,
            line2 => Slick::Param::TiltBypass,
        }
    }

    fn handle_unbound_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: &ChannelStripMsg,
        outcome: UpstreamOutcome,
    ) -> UpstreamOutcome {
        toggle_eq_on_upstream(view, msg, outcome)
    }
}

pub struct HiFreqWidget {
    hw_idx: usize,
    hi_freq: f32,
    hi_shape: Slick::HIGHShape,
    lpf_freq: f32,
    lpf_shape: Slick::LPMode,
}

impl Widget for HiFreqWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_HI_SHAPE: Slick::HIGHShape = Slick::HIGHShape::Bell;
        const DEFAULT_LPF_SHAPE: Slick::LPMode = Slick::LPMode::Smooth;
        (
            Self {
                hw_idx,
                hi_freq: 0.5,
                hi_shape: DEFAULT_HI_SHAPE,
                lpf_freq: 0.5,
                lpf_shape: DEFAULT_LPF_SHAPE,
            },
            WidgetViewBuilder::new()
                .line1_normal("Hi Freq")
                .line2_normal(DEFAULT_HI_SHAPE.as_str())
                .line1_shift("LP Freq")
                .line2_shift(DEFAULT_LPF_SHAPE.as_str())
                .color_normal(color::RED)
                .color_shift(color::RED)
                .build(),
        )
    }

    gesture_bindings! {
        normal => continuous hi_freq: Slick::Param::HIGHFreq,
        click => enum hi_shape: Slick::Param::HIGHShape,
        shift => continuous lpf_freq: Slick::Param::LPFreq,
        shift_click => enum lpf_shape: Slick::Param::LPMode,
    }

    upstream_bindings! {
        ring_index: hw_idx,
        state {
           Slick::Param::HIGHFreq => hi_freq,
           Slick::Param::HIGHShape => hi_shape,
           Slick::Param::LPFreq => lpf_freq,
           Slick::Param::LPMode => lpf_shape,
        }
        normal {
            ring => Slick::Param::HIGHFreq {mode: FromLeft},
            line1 => Slick::Param::HIGHFreq,
            line2 => Slick::Param::HIGHShape,
        }
        shift {
            ring => Slick::Param::LPFreq {mode: FromLeft},
            line1 => Slick::Param::LPFreq,
            line2 => Slick::Param::LPMode,
        }
    }

    fn handle_unbound_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: &ChannelStripMsg,
        outcome: UpstreamOutcome,
    ) -> UpstreamOutcome {
        toggle_eq_on_upstream(view, msg, outcome)
    }
}

pub struct HiGainWidget {
    hw_idx: usize,
    gain: f32,
    bypass_high: Slick::HIGHBypass,
    bypass_lpf: Slick::LPBypass,
}

impl Widget for HiGainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_BYPASS_HIGH: Slick::HIGHBypass = Slick::HIGHBypass::On;
        const DEFAULT_BYPASS_LPF: Slick::LPBypass = Slick::LPBypass::On;
        (
            Self {
                hw_idx,
                gain: 0.0,
                bypass_high: DEFAULT_BYPASS_HIGH,
                bypass_lpf: DEFAULT_BYPASS_LPF,
            },
            WidgetViewBuilder::new()
                .line1_normal("Hi Gain")
                .line2_normal(DEFAULT_BYPASS_HIGH.as_str())
                .line1_shift("LPF Bypass")
                .line2_shift(DEFAULT_BYPASS_LPF.as_str())
                .color_normal(color::RED)
                .color_shift(color::PINK)
                .build(),
        )
    }

    gesture_bindings! {
        normal => continuous gain: Slick::Param::HIGHGain {accel: center},
        click => enum bypass_high: Slick::Param::HIGHBypass,
        shift_click => enum bypass_lpf: Slick::Param::LPBypass,
    }

    upstream_bindings! {
        ring_index: hw_idx,
        state {
           Slick::Param::HIGHGain => gain,
           Slick::Param::HIGHBypass => bypass_high,
           Slick::Param::LPBypass => bypass_lpf,
        }
        normal {
            ring => Slick::Param::HIGHGain {mode: FromCenter},
            line1 => Slick::Param::HIGHGain,
            line2 => Slick::Param::HIGHBypass,
        }
        shift {
            line2 => Slick::Param::LPBypass,
        }
    }

    fn handle_unbound_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: &ChannelStripMsg,
        outcome: UpstreamOutcome,
    ) -> UpstreamOutcome {
        toggle_eq_on_upstream(view, msg, outcome)
    }
}

pub struct EqPosWidget {
    hw_idx: usize,
    eq_pos: EqPosition,
    comp_order: CompOrder,
}

impl Widget for EqPosWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_EQ_POS: EqPosition = EqPosition::First;
        const DEFAULT_COMP_ORDER: CompOrder = CompOrder::C1toC2;
        (
            Self {
                hw_idx,
                eq_pos: DEFAULT_EQ_POS,
                comp_order: DEFAULT_COMP_ORDER,
            },
            WidgetViewBuilder::new()
                .line1_normal("EqPos")
                .line2_normal(DEFAULT_EQ_POS.as_str())
                .line1_shift("CmpOrdr")
                .line2_shift(DEFAULT_COMP_ORDER.as_str())
                .color_normal(color::BLACK)
                .color_shift(color::BLACK)
                .starting_layer(Layer::Normal)
                .build(),
        )
    }

    fn handle_encoder_turn_normal(
        &mut self,
        view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.eq_pos = self.eq_pos.step(turn);
        view.set_line2(Layer::Normal, self.eq_pos.as_str());
        Some(DownstreamOutcome::default().dirty(Dirty::LINE2))
    }

    fn handle_encoder_turn_shift(
        &mut self,
        view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
        self.comp_order = self.comp_order.step(turn);
        view.set_line2(Layer::Shift, self.comp_order.as_str());
        Some(DownstreamOutcome::default().dirty(Dirty::LINE2))
    }

    fn on_click(&mut self, view: &mut WidgetView) -> Option<DownstreamOutcome> {
        view.set_line2(Layer::Normal, self.eq_pos.as_str());
        Some(
            DownstreamOutcome::default()
                .upstream(ChannelStripMsg::EqPos(self.eq_pos))
                .dirty(Dirty::LINE2),
        )
    }

    fn on_shift_click(
        &mut self,
        view: &mut WidgetView,
    ) -> Option<widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
        view.set_line2(Layer::Shift, self.comp_order.as_str());
        Some(
            DownstreamOutcome::default()
                .upstream(ChannelStripMsg::CompOrder(self.comp_order))
                .dirty(Dirty::LINE2),
        )
    }
}

const COMP1_COLOR: RgbColor = color::AMBER;
const COMP2_COLOR: RgbColor = color::WHITE;
const DEFAULT_COMP1_TYPE: CompType = CompType::Eleven76;
const DEFAULT_COMP2_TYPE: CompType = CompType::LA2A;

pub struct CompThreshWidget {
    hw_idx: usize,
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

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        (
            Self {
                hw_idx,
                comp1_enabled: false,
                comp2_enabled: false,
                comp1_thresh: 0.5,
                comp1_attack: 0.5,
                comp2_thresh: 0.5,
                comp2_attack: 0.5,
                comp1_type: DEFAULT_COMP1_TYPE,
                comp2_type: DEFAULT_COMP2_TYPE,
            },
            WidgetViewBuilder::new()
                .line1_disabled(DEFAULT_COMP1_TYPE.as_str())
                .line2_disabled("EblCmp1")
                .line1_disabled_shift(DEFAULT_COMP2_TYPE.as_str())
                .line2_disabled_shift("EblCmp2")
                .line1_normal("CompThr")
                .line2_normal("20ms") //TODO:
                .line1_shift("Cmp2Thr")
                .line2_shift("20ms") //TODO:
                .color_normal(COMP1_COLOR)
                .color_shift(COMP2_COLOR)
                .build(),
        )
    }

    fn on_click_disabled(&mut self, view: &mut WidgetView) -> Option<DownstreamOutcome> {
        self.comp1_enabled = true;
        UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Normal));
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

    fn on_shift_click_disabled(
        &mut self,
        view: &mut WidgetView,
    ) -> Option<widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
        self.comp2_enabled = true;
        UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Shift));
        Some(
            DownstreamOutcome::default()
                .upstream(ChannelStripMsg::EnableComp2(self.comp2_type))
                .snapshot(ChannelStripSnapshot {
                    comp2_enabled: Some(self.comp2_enabled),
                    ..Default::default()
                })
                .dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR),
        )
    }

    fn handle_snapshot(
        &mut self,
        view: &mut WidgetView,
        snapshot: &ChannelStripSnapshot,
    ) -> Option<DownstreamOutcome> {
        if let Some(comp1_enabled) = snapshot.comp1_enabled {
            self.comp1_enabled = comp1_enabled;
            if view.layer() == Layer::Disabled && self.comp1_enabled {
                UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Normal));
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

    fn handle_encoder_turn_normal(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.comp1_thresh = apply_accel(self.comp1_thresh, turn);
        Some(DownstreamOutcome::default().upstream(CompMsg::CompThresh(self.comp1_thresh).into()))
    }
    fn handle_encoder_turn_pressed(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
        self.comp1_attack = apply_accel(self.comp1_attack, turn);
        Some(
            DownstreamOutcome::default()
                .upstream(CompMsg::CompAttack(self.comp1_attack).into())
                .dirty(Dirty::LINE2),
        )
    }
    fn handle_encoder_turn_shift(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.comp2_thresh = apply_accel(self.comp2_thresh, turn);
        Some(DownstreamOutcome::default().upstream(CompMsg::Comp2Thresh(self.comp2_thresh).into()))
    }
    fn handle_encoder_turn_shift_pressed(
        &mut self,
        _view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.comp2_attack = apply_accel(self.comp2_attack, turn);
        Some(
            DownstreamOutcome::default()
                .upstream(CompMsg::Comp2Attack(self.comp2_attack).into())
                .dirty(Dirty::LINE2),
        )
    }

    // TODO: this is probably wrong
    fn handle_message_from_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: ChannelStripMsg,
    ) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableComp1(_) => {
                UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Normal));
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp1 => {
                UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Disabled));
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            // TODO: need to do something about this but it gets a little tricky
            ChannelStripMsg::EnableComp2(_) => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp2 => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            // ChannelStripMsg::CompFormatted(msg) => match msg {
            //     CompMsgFormatted::CompThresh(formatted) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE1)
            //         .schedule_msgs(self.set_line1_ephemeral(
            //             Disp::Normal,
            //             &formatted,
            //             EPHEMERAL_DURATION,
            //         )),
            //     CompMsgFormatted::CompAttack(formatted) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE2)
            //         .schedule_msgs(self.set_line2_ephemeral(
            //             Disp::Normal,
            //             &formatted,
            //             EPHEMERAL_DURATION,
            //         )),
            //     CompMsgFormatted::Comp2Thresh(msg) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE1)
            //         .schedule_msgs(self.set_line1_ephemeral(Disp::Shift, &msg, EPHEMERAL_DURATION)),
            //     CompMsgFormatted::Comp2Attack(msg) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE2)
            //         .schedule_msgs(self.set_line2_ephemeral(Disp::Shift, &msg, EPHEMERAL_DURATION)),
            //     _ => UpstreamOutcome::default(),
            // },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct CompRatWidget {
    hw_idx: usize,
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

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        (
            Self {
                hw_idx,
                comp1_ratio: 0.5,
                comp2_ratio: 0.5,
                comp1_release: 0.5,
                comp2_release: 0.5,
                comp1_type: DEFAULT_COMP1_TYPE,
                comp2_type: DEFAULT_COMP2_TYPE,
            },
            WidgetViewBuilder::new()
                .line1_normal("CompRat")
                .line2_normal("200ms") //TODO:
                .line1_shift("Cmp2Rat")
                .line2_shift("200ms") //TODO:
                .color_normal(COMP1_COLOR)
                .color_shift(COMP2_COLOR)
                .build(),
        )
    }

    fn handle_snapshot(
        &mut self,
        view: &mut WidgetView,
        snapshot: &ChannelStripSnapshot,
    ) -> Option<DownstreamOutcome> {
        if let Some(comp1_enabled) = snapshot.comp1_enabled
            && view.layer() == Layer::Disabled
            && comp1_enabled
        {
            UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Normal));
        }
        if let Some(comp1_type) = snapshot.comp1_type {
            self.comp1_type = comp1_type;
        }
        if let Some(comp2_type) = snapshot.comp2_type {
            self.comp2_type = comp2_type;
        }
        None
    }

    gesture_bindings! {
        normal        => continuous comp1_ratio: CompMsg::CompRatio,
        pressed       => continuous comp1_release: CompMsg::CompRelease,
        shift         => continuous comp2_ratio: CompMsg::Comp2Ratio,
        shift_pressed => continuous comp2_release: CompMsg::Comp2Release,
    }

    upstream_bindings! {
        ring_index: hw_idx,
        state {
            CompMsg::CompRatio => comp1_ratio,
            CompMsg::CompRelease => comp1_release,
            CompMsg::Comp2Ratio => comp2_ratio,
            CompMsg::Comp2Release => comp2_release,
        }
        normal {
            ring => CompMsg::CompRatio,
            line1 => CompMsg::CompRatio,
            line2 => CompMsg::CompRelease,
        }
        shift {
            ring => CompMsg::Comp2Ratio,
            line1 => CompMsg::Comp2Ratio,
            line2 => CompMsg::Comp2Release,
        }
    }

    fn handle_unbound_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: &ChannelStripMsg,
        outcome: UpstreamOutcome,
    ) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableComp1(_) => {
                view.set_active_layer(Layer::Normal);
                outcome.dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp1 => {
                view.set_active_layer(Layer::Disabled);
                outcome.dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::EnableComp2(_) => {
                outcome.dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp2 => {
                outcome.dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            _ => outcome,
        }
    }
}

pub struct CompMkpWidget {
    hw_idx: usize,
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

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        (
            Self {
                hw_idx,
                comp1_makeup: 0.5,
                comp2_makeup: 0.5,
                comp1_sidechain_freq: 0.5,
                comp2_sidechain_freq: 0.5,
                comp1_type: DEFAULT_COMP1_TYPE,
                comp2_type: DEFAULT_COMP2_TYPE,
            },
            WidgetViewBuilder::new()
                .line1_normal("CompMkp")
                .line2_normal("SideFreq") //TODO:
                .line1_shift("Cmp2Mkp")
                .line2_shift("SideFreq") //TODO:
                .color_normal(COMP1_COLOR)
                .color_shift(COMP2_COLOR)
                .build(),
        )
    }

    fn handle_snapshot(
        &mut self,
        view: &mut WidgetView,
        snapshot: &ChannelStripSnapshot,
    ) -> Option<DownstreamOutcome> {
        if let Some(comp1_enabled) = snapshot.comp1_enabled
            && view.layer() == Layer::Disabled
            && comp1_enabled
        {
            UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Normal));
        }
        if let Some(comp1_type) = snapshot.comp1_type {
            self.comp1_type = comp1_type;
        }
        if let Some(comp2_type) = snapshot.comp2_type {
            self.comp2_type = comp2_type;
        }
        None
    }

    fn handle_encoder_turn_normal(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.comp1_makeup = apply_accel_center(self.comp1_makeup, turn);
        Some(DownstreamOutcome::default().upstream(CompMsg::CompMakeup(self.comp1_makeup).into()))
    }
    fn handle_encoder_turn_pressed(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.comp1_sidechain_freq = apply_accel(self.comp1_sidechain_freq, turn);
        Some(
            DownstreamOutcome::default()
                .upstream(CompMsg::CompScFilter(self.comp1_sidechain_freq).into())
                .dirty(Dirty::LINE2),
        )
    }
    fn handle_encoder_turn_shift(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.comp2_makeup = apply_accel_center(self.comp2_makeup, turn);
        Some(DownstreamOutcome::default().upstream(CompMsg::Comp2Makeup(self.comp2_makeup).into()))
    }
    fn handle_encoder_turn_shift_pressed(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.comp2_sidechain_freq = apply_accel(self.comp2_sidechain_freq, turn);
        Some(
            DownstreamOutcome::default()
                .upstream(CompMsg::Comp2ScFilter(self.comp2_sidechain_freq).into())
                .dirty(Dirty::LINE2),
        )
    }

    // TODO:
    fn handle_message_from_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: ChannelStripMsg,
    ) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableComp1(_) => {
                UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Normal));
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp1 => {
                UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Disabled));
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            // TODO: need to do something about this but it gets a little tricky
            ChannelStripMsg::EnableComp2(_) => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp2 => {
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            // ChannelStripMsg::CompFormatted(msg) => match msg {
            //     CompMsgFormatted::CompMakeup(formatted) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE1)
            //         .schedule_msgs(self.set_line1_ephemeral(
            //             Disp::Normal,
            //             &formatted,
            //             EPHEMERAL_DURATION,
            //         )),
            //     CompMsgFormatted::CompScFilter(formatted) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE2)
            //         .schedule_msgs(self.set_line2_ephemeral(
            //             Disp::Normal,
            //             &formatted,
            //             EPHEMERAL_DURATION,
            //         )),
            //     CompMsgFormatted::Comp2Makeup(formatted) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE1)
            //         .schedule_msgs(self.set_line1_ephemeral(
            //             Disp::Shift,
            //             &formatted,
            //             EPHEMERAL_DURATION,
            //         )),
            //     CompMsgFormatted::Comp2ScFilter(formatted) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE2)
            //         .schedule_msgs(self.set_line2_ephemeral(
            //             Disp::Shift,
            //             &formatted,
            //             EPHEMERAL_DURATION,
            //         )),
            //     _ => UpstreamOutcome::default(),
            // },
            _ => UpstreamOutcome::default(),
        }
    }
}

// TODO: this is also wrong
pub struct CompTypeWidget {
    hw_idx: usize,
    comp1_type: CompType,
    comp2_type: CompType,
    comp1_in: CompBypass,
    comp2_in: CompBypass,
}

impl Widget for CompTypeWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_COMP1_BYPASS: CompBypass = CompBypass::IN;
        const DEFAULT_COMP2_BYPASS: CompBypass = CompBypass::OUT;
        (
            Self {
                hw_idx,
                comp1_type: DEFAULT_COMP1_TYPE,
                comp2_type: DEFAULT_COMP2_TYPE,
                comp1_in: CompBypass::IN,
                comp2_in: CompBypass::IN,
            },
            WidgetViewBuilder::new()
                .line1_normal(DEFAULT_COMP1_TYPE.as_str())
                .line2_normal(DEFAULT_COMP1_BYPASS.as_str())
                .line1_shift(DEFAULT_COMP2_TYPE.as_str())
                .line2_shift(DEFAULT_COMP2_BYPASS.as_str())
                .color_normal(COMP1_COLOR)
                .color_shift(COMP2_COLOR)
                .build(),
        )
    }

    fn handle_snapshot(
        &mut self,
        view: &mut WidgetView,
        snapshot: &ChannelStripSnapshot,
    ) -> Option<DownstreamOutcome> {
        if let Some(comp1_enabled) = snapshot.comp1_enabled
            && view.layer() == Layer::Disabled
            && comp1_enabled
        {
            UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Normal));
        }
        if let Some(comp1_type) = snapshot.comp1_type {
            self.comp1_type = comp1_type;
        }
        if let Some(comp2_type) = snapshot.comp2_type {
            self.comp2_type = comp2_type;
        }
        None
    }

    fn on_click(&mut self, view: &mut WidgetView) -> Option<DownstreamOutcome> {
        self.comp1_in.next();
        view.set_line2(Layer::Normal, self.comp1_in.as_str());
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

    fn on_shift_click(&mut self, view: &mut WidgetView) -> Option<DownstreamOutcome> {
        self.comp2_in.next();
        view.set_line2(Layer::Shift, self.comp2_in.as_str());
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

    fn handle_encoder_turn_normal(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.comp1_type = self.comp1_type.step(turn);
        // FIXME:
        // self.set_line1(Disp::Normal, self.comp1_type.as_str());
        Some(
            DownstreamOutcome::default()
                .upstream(ChannelStripMsg::CompType(self.comp1_type))
                .dirty(Dirty::LINE1),
        )
    }
    fn handle_encoder_turn_shift(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.comp2_type = self.comp2_type.step(turn);
        // FIXME:
        // self.set_line1(Disp::Shift, self.comp2_type.as_str());
        Some(
            DownstreamOutcome::default()
                .upstream(ChannelStripMsg::Comp2Type(self.comp2_type))
                .dirty(Dirty::LINE1),
        )
    }

    fn handle_message_from_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: ChannelStripMsg,
    ) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableComp1(_) => {
                UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Normal));
                UpstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
            }
            ChannelStripMsg::DisableComp1 => {
                UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Disabled));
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
    sat_drive: f32,
    sat_in: SaturationBypass,
    sat_type: SaturationType,
}

impl Widget for SatWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        const DEFAULT_SAT_TYPE: SaturationType = SaturationType::Tape;
        const DEFAULT_SAT_IN: SaturationBypass = SaturationBypass::IN;
        let mut view = WidgetViewBuilder::new()
            .line1_normal("Saturation")
            .line2_normal(DEFAULT_SAT_TYPE.as_str())
            .line1_shift("Saturation")
            .line2_shift(DEFAULT_SAT_IN.as_str())
            .color_normal(color::ORANGE)
            .color_shift(color::ORANGE)
            .build();
        set_shared_ring(
            &mut view,
            EncoderRing {
                value: 0.5,
                mode: FromLeft,
            },
        );
        (
            Self {
                hw_idx,
                sat_drive: 0.5,
                sat_in: SaturationBypass::IN,
                sat_type: SaturationType::Tape,
            },
            view,
        )
    }
    fn on_shift_click(&mut self, view: &mut WidgetView) -> Option<DownstreamOutcome> {
        self.sat_in.next();
        view.set_line2(Layer::Normal, self.sat_in.as_str());
        Some(match self.sat_in {
            SaturationBypass::IN => DownstreamOutcome::default()
                .upstream(ChannelStripMsg::EnableSaturation(self.sat_type))
                .dirty(Dirty::LINE2),
            SaturationBypass::OUT => DownstreamOutcome::default()
                .upstream(ChannelStripMsg::DisableSaturation)
                .dirty(Dirty::LINE2),
        })
    }
    fn handle_encoder_turn_normal(
        &mut self,
        view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.sat_drive = apply_accel_center(self.sat_drive, turn);
        let ring = EncoderRing {
            value: self.sat_drive,
            mode: FromLeft,
        };
        let outcome = DownstreamOutcome::default()
            .upstream(SaturationMsg::Saturation(self.sat_drive).into())
            .dirty(Dirty::LINE1);
        Some(if set_shared_ring(view, ring) {
            outcome.downstream(ring.to_msg(self.hw_idx))
        } else {
            outcome
        })
    }
    fn handle_encoder_turn_shift(
        &mut self,
        view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.sat_drive = apply_accel_center(self.sat_drive, turn);
        let ring = EncoderRing {
            value: self.sat_drive,
            mode: FromLeft,
        };
        let outcome = DownstreamOutcome::default()
            .upstream(SaturationMsg::Saturation(self.sat_drive).into())
            .dirty(Dirty::LINE1);
        Some(if set_shared_ring(view, ring) {
            outcome.downstream(ring.to_msg(self.hw_idx))
        } else {
            outcome
        })
    }
    fn handle_encoder_turn_pressed(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
        self.sat_type = self.sat_type.step(turn);
        // FIXME:
        // self.set_line2(Disp::Normal, self.sat_type.as_str());
        Some(
            DownstreamOutcome::default()
                .upstream(ChannelStripMsg::SaturationType(self.sat_type))
                .dirty(Dirty::LINE2),
        )
    }
    fn handle_message_from_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: ChannelStripMsg,
    ) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::EnableSaturation(_) => {
                UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Normal))
            }
            ChannelStripMsg::DisableSaturation => {
                UpstreamOutcome::default().dirty(view.set_active_layer(Layer::Disabled))
            }
            // ChannelStripMsg::SaturationFormatted(msg) => match msg {
            //     SaturationMsgFormatted::Saturation(formatted) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE1)
            //         .schedule_msgs(self.set_line1_ephemeral(
            //             Disp::Normal,
            //             &formatted,
            //             EPHEMERAL_DURATION,
            //         )),
            //     _ => UpstreamOutcome::default(),
            // },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct GainWidget {
    hw_idx: usize,
    gain: f32,
    interface_gain: f32,
    trim: f32,
}

impl Widget for GainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = ChannelStripSnapshot;

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        let mut view = WidgetViewBuilder::new()
            .line1_normal("Gain")
            .line2_normal("Trim")
            .line1_shift("Gain")
            .line2_shift("Trim")
            .color_normal(color::BLACK)
            .color_shift(color::BLACK)
            .starting_layer(Layer::Normal)
            .build();
        set_shared_ring(
            &mut view,
            EncoderRing {
                value: 0.5,
                mode: FromCenter,
            },
        );
        (
            Self {
                hw_idx,
                gain: 0.5,
                interface_gain: 0.5,
                trim: 0.5,
            },
            view,
        )
    }

    // TODO:
    fn handle_encoder_turn_normal(
        &mut self,
        view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.gain = apply_accel_center(self.gain, turn);
        let ring = EncoderRing {
            value: self.gain,
            mode: FromCenter,
        };
        let outcome = DownstreamOutcome::default()
            .upstream(GainMsg::Gain(self.gain).into())
            .dirty(Dirty::LINE1);
        Some(if set_shared_ring(view, ring) {
            outcome.downstream(ring.to_msg(self.hw_idx))
        } else {
            outcome
        })
    }
    fn handle_encoder_turn_shift(
        &mut self,
        view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome> {
        self.gain = apply_accel_center(self.gain, turn);
        let ring = EncoderRing {
            value: self.gain,
            mode: FromCenter,
        };
        let outcome = DownstreamOutcome::default()
            .upstream(GainMsg::Gain(self.gain).into())
            .dirty(Dirty::LINE1);
        Some(if set_shared_ring(view, ring) {
            outcome.downstream(ring.to_msg(self.hw_idx))
        } else {
            outcome
        })
    }
    fn handle_encoder_turn_pressed(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
        self.trim = apply_accel_center(self.trim, turn);
        Some(
            DownstreamOutcome::default()
                .upstream(TrimMsg::Trim(self.trim).into())
                .dirty(Dirty::LINE2),
        )
    }
    fn handle_encoder_turn_shift_pressed(
        &mut self,
        _: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
        self.trim = apply_accel_center(self.trim, turn);
        Some(
            DownstreamOutcome::default()
                .upstream(TrimMsg::Trim(self.trim).into())
                .dirty(Dirty::LINE2),
        )
    }

    fn handle_message_from_upstream(
        &mut self,
        view: &mut WidgetView,
        msg: ChannelStripMsg,
    ) -> UpstreamOutcome {
        match msg {
            // ChannelStripMsg::GainFormatted(msg) => match msg {
            //     GainMsgFormatted::Gain(formatted) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE1)
            //         .schedule_msgs(self.set_line1_ephemeral(
            //             Disp::Normal,
            //             &formatted,
            //             EPHEMERAL_DURATION,
            //         )),
            // },
            // ChannelStripMsg::TrimFormatted(msg) => match msg {
            //     TrimMsgFormatted::Trim(formatted) => UpstreamOutcome::default()
            //         .dirty(Dirty::LINE1)
            //         .schedule_msgs(self.set_line1_ephemeral(
            //             Disp::Shift,
            //             &formatted,
            //             EPHEMERAL_DURATION,
            //         )),
            // },
            _ => UpstreamOutcome::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::midi::v1m;
    use crate::modes::widget::{DownstreamOutcome, WidgetBase, WidgetDyn};

    fn ring_from_outcome(
        outcome: DownstreamOutcome<ChannelStripMsg, ChannelStripSnapshot>,
    ) -> v1m::EncoderRingMsg {
        outcome
            .downstream_msgs
            .into_iter()
            .find_map(|msg| match msg {
                v1m::DownstreamMsg::EncoderRingLED(ring) => Some(ring),
                _ => None,
            })
            .expect("outcome should contain an encoder ring update")
    }

    fn assert_ring(
        ring: v1m::EncoderRingMsg,
        idx: usize,
        mode: v1m::EncoderRingMode,
        value: f32,
        map_value: fn(f32) -> u8,
    ) {
        assert_eq!(ring.idx, idx as i32);
        assert_eq!(
            std::mem::discriminant(&ring.mode),
            std::mem::discriminant(&mode)
        );
        assert_eq!(ring.val, map_value(value));
    }

    fn assert_shared_ring_transitions(
        widget: &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
        mode: v1m::EncoderRingMode,
        map_value: fn(f32) -> u8,
    ) {
        let initial = ring_from_outcome(widget.ring_msg(3).unwrap());
        assert_ring(initial, 3, mode, 0.5, map_value);

        let normal_turn = widget
            .handle_encoder_turn(EncoderTurn::Inc { accel: 1 })
            .unwrap();
        assert_ring(ring_from_outcome(normal_turn), 3, mode, 0.51, map_value);

        let shift = widget.handle_shift_press(Some(3)).unwrap();
        assert_ring(ring_from_outcome(shift), 3, mode, 0.51, map_value);

        let shift_turn = widget
            .handle_encoder_turn(EncoderTurn::Inc { accel: 1 })
            .unwrap();
        assert_ring(ring_from_outcome(shift_turn), 3, mode, 0.52, map_value);

        let release_shift = widget.handle_shift_release(Some(3)).unwrap();
        assert_ring(ring_from_outcome(release_shift), 3, mode, 0.52, map_value);

        let press = widget.handle_encoder_click(Some(3)).unwrap();
        assert_ring(ring_from_outcome(press), 3, mode, 0.52, map_value);

        let pressed_turn = widget
            .handle_encoder_turn(EncoderTurn::Inc { accel: 1 })
            .unwrap();
        assert!(
            pressed_turn
                .downstream_msgs
                .iter()
                .all(|msg| !matches!(msg, v1m::DownstreamMsg::EncoderRingLED(_)))
        );

        let release = widget.handle_encoder_click(Some(3)).unwrap();
        assert_ring(ring_from_outcome(release), 3, mode, 0.52, map_value);
    }

    #[test]
    fn saturation_ring_is_cached_for_both_layers_and_press_states() {
        let (widget, view) = SatWidget::new(3);
        let mut widget = WidgetBase::from((widget, view));
        widget
            .handle_message_from_upstream(ChannelStripMsg::EnableSaturation(SaturationType::Tape));

        assert_shared_ring_transitions(&mut widget, FromLeft, v1m::map_to_encoder_ring_from_left);
    }

    #[test]
    fn gain_ring_is_cached_for_both_layers_and_press_states() {
        let (widget, view) = GainWidget::new(3);
        let mut widget = WidgetBase::from((widget, view));

        assert_shared_ring_transitions(
            &mut widget,
            FromCenter,
            v1m::map_to_encoder_ring_from_center,
        );
    }
}

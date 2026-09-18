use std::time::Duration;

use crate::midi::v1m::EncoderRingMode::{FromCenter, FromLeft};
use crate::modes::color;
use crate::modes::color::RgbColor;
use crate::modes::reaper_channel_strip_router::{
    BandMode, ChannelStripMsg, CompBypass, CompMsg, CompMsgFormatted, CompOrder, CompType,
    EqBypass, EqPosition, EqType, GainMsg, GainMsgFormatted, SaturationBypass, SaturationMsg,
};
use crate::modes::reaper_fx::tdrvos_slick_eqge_au::{
    EQModel, Param as SlickEqMsg, ParamFormatted as SlickEqMsgFormatted,
};
use crate::modes::widget;
use crate::modes::widget::{
    Dirty, Disp, EncoderTurn, Widget, WidgetMode, WidgetView, WidgetViewBuilder, apply_accel,
    apply_accel_center, encoder_ring_msg,
};

const EPHEMERAL_DURATION: Duration = Duration::from_millis(2000);

#[derive(Debug, Clone, Copy, Default)]
pub struct Snapshot {
    eq_enabled: Option<bool>,
}

pub type ChannelStripWidget = dyn Widget<UpstreamMsg = ChannelStripMsg, Snapshot = Snapshot>;

pub type DownstreamOutcome = widget::DownstreamOutcome<ChannelStripMsg, Snapshot>;
pub type UpstreamOutcome = widget::UpstreamOutcome;

pub struct LowFreqWidget {
    hw_idx: usize,
    view: WidgetView,

    low_shape: bool,
    low_freq: f32,
    hpf_freq: f32,
}

impl Widget for LowFreqWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = Snapshot;
    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        const DEFAULT_EQ_TYPE: EQModel = EQModel::American;
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_disabled("EnablEQ")
                .line1_normal("Low Freq")
                .line2_normal("DisblEQ")
                .line1_shift("HpfFreq")
                .line2_shift("bell") // TODO:
                .color_normal(color::DARK_BROWN)
                .color_shift(color::DARK_BROWN)
                .build(),
            low_shape: false,
            low_freq: 0.5,
            hpf_freq: 0.0,
        }
    }
    fn handle_snapshot(&mut self, snapshot: &Snapshot) -> Option<DownstreamOutcome> {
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
                    .snapshot(Snapshot {
                        eq_enabled: Some(true),
                        ..Default::default()
                    }),
            ),
            WidgetMode::Normal => Some(
                DownstreamOutcome::default()
                    .upstream(ChannelStripMsg::DisableEq)
                    .dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
                    .snapshot(Snapshot {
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
        Some(DownstreamOutcome::default().upstream(SlickEqMsg::LOWShape(!self.low_shape).into()))
    }
    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Normal => {
                self.low_freq = apply_accel_center(self.low_freq, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(SlickEqMsg::LOWFreq(self.low_freq).into()),
                )
            }
            WidgetMode::Shift => {
                self.hpf_freq = apply_accel(self.hpf_freq, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(SlickEqMsg::HPFreq(self.hpf_freq).into())
                        .downstream(encoder_ring_msg(self.hw_idx, self.hpf_freq, FromLeft)),
                )
            }
            _ => None,
        }
    }
    fn handle_message_from_upstream(&mut self, msg: ChannelStripMsg) -> UpstreamOutcome {
        match msg {
            ChannelStripMsg::SlickEq(msg) => match msg {
                SlickEqMsg::LOWFreq(freq) => {
                    self.low_freq = freq;
                    UpstreamOutcome::default().downstream(encoder_ring_msg(
                        self.hw_idx,
                        freq,
                        FromCenter,
                    ))
                }
                SlickEqMsg::HPFreq(freq) => {
                    self.hpf_freq = freq;
                    UpstreamOutcome::default()
                }
                SlickEqMsg::LOWShape(shape) => {
                    self.low_shape = shape;
                    UpstreamOutcome::default()
                }
                _ => UpstreamOutcome::default(),
            },
            ChannelStripMsg::SlickEqFormatted(msg) => match msg {
                SlickEqMsgFormatted::LOWFreq(freq) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &freq,
                        EPHEMERAL_DURATION,
                    )),
                SlickEqMsgFormatted::HPFreq(freq) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Shift,
                        &freq,
                        EPHEMERAL_DURATION,
                    )),
                SlickEqMsgFormatted::LOWShape(shape) => {
                    self.set_line2(Disp::Normal, shape.as_str());
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct LowGainWidget {
    hw_idx: usize,
    view: WidgetView,

    low_gain: f32,
    low_bypass: bool,
    eq_type: EQModel,
}

impl Widget for LowGainWidget {
    type UpstreamMsg = ChannelStripMsg;
    type Snapshot = Snapshot;
    fn view(&self) -> &WidgetView {
        &self.view
    }
    fn view_mut(&mut self) -> &mut WidgetView {
        &mut self.view
    }
    fn new(hw_idx: usize) -> Self {
        const DEFAULT_EQ_TYPE: EQModel = EQModel::American;
        Self {
            hw_idx,
            view: WidgetViewBuilder::new()
                .line1_normal("Low Gain")
                .line2_normal("IN")
                .line1_shift("EQ Type")
                .line2_shift(DEFAULT_EQ_TYPE.as_str())
                .color_normal(color::DARK_BROWN)
                .color_shift(color::DARK_BROWN)
                .build(),
            low_gain: 0.0,
            low_bypass: false,
            eq_type: DEFAULT_EQ_TYPE,
        }
    }
    fn handle_snapshot(&mut self, snapshot: &Snapshot) -> Option<DownstreamOutcome> {
        if snapshot.eq_enabled == Some(true) {
            self.set_mode(WidgetMode::Normal);
        } else {
            self.set_mode(WidgetMode::Disabled);
        }
        None
    }
    fn on_click(&mut self) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Normal => Some(
                DownstreamOutcome::default()
                    .upstream(SlickEqMsg::LOWBypass(!self.low_bypass).into()),
            ),
            _ => None,
        }
    }
    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome> {
        match self.mode() {
            WidgetMode::Disabled => None,
            WidgetMode::Normal => {
                self.low_gain = apply_accel_center(self.low_gain, turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(SlickEqMsg::LOWGain(self.low_gain).into()),
                )
            }
            WidgetMode::Shift => {
                self.eq_type = self.eq_type.step(turn);
                Some(
                    DownstreamOutcome::default()
                        .upstream(SlickEqMsg::EQModel(self.eq_type).into())
                        .dirty(Dirty::LINE2),
                )
            }
            _ => None,
        }
    }
    fn handle_message_from_upstream(&mut self, msg: Self::UpstreamMsg) -> widget::UpstreamOutcome {
        match msg {
            ChannelStripMsg::SlickEq(msg) => match msg {
                SlickEqMsg::LOWGain(gain) => {
                    self.low_gain = gain;
                    UpstreamOutcome::default().downstream(encoder_ring_msg(
                        self.hw_idx,
                        gain,
                        FromCenter,
                    ))
                }
                SlickEqMsg::LOWBypass(bypass) => {
                    self.low_bypass = bypass;
                    UpstreamOutcome::default()
                }
                SlickEqMsg::EQModel(eq_type) => {
                    self.eq_type = eq_type;
                    UpstreamOutcome::default()
                }
                _ => UpstreamOutcome::default(),
            },
            ChannelStripMsg::SlickEqFormatted(msg) => match msg {
                SlickEqMsgFormatted::LOWGain(gain) => UpstreamOutcome::default()
                    .dirty(Dirty::LINE1)
                    .schedule_msgs(self.set_line1_ephemeral(
                        Disp::Normal,
                        &gain,
                        EPHEMERAL_DURATION,
                    )),
                SlickEqMsgFormatted::LOWBypass(bypass) => {
                    let text = if self.low_bypass { "OUT" } else { "IN" }; // TODO: potential
                    // race, would be better to implement this in the adapter
                    self.set_line2(Disp::Normal, text);
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                SlickEqMsgFormatted::EQModel(eq_type) => {
                    self.set_line2(Disp::Shift, eq_type.as_str());
                    UpstreamOutcome::default().dirty(Dirty::LINE2)
                }
                _ => UpstreamOutcome::default(),
            },
            _ => UpstreamOutcome::default(),
        }
    }
}

pub struct MidFreqWidget {
    hw_idx: usize,
    view: WidgetView,

    mid_freq: f32,
    out_stage_gain: f32,
    mid_shape: bool,
}

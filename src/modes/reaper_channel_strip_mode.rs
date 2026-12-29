use std::collections::HashMap;

use uuid::Uuid;

use crate::midi::v1m;
use crate::modes::mode_manager::{
    DownstreamIo, ModeAction, ModeHandler, ToV1m, TransitionRequest, UpstreamIo,
};
use crate::modes::reaper_channel_strip_router::{ChannelStripMsg, ChannelStripRouter};
use crate::modes::reaper_channel_strip_widgets as widgets;
use crate::modes::reaper_channel_strip_widgets::{
    ChannelStripSnapshot, ChannelStripWidget, DownstreamOutcome, UpstreamOutcome,
};
use crate::modes::reaper_faders_buttons_core::VolumeFadersCore;
use crate::modes::timer_scheduler;
use crate::modes::widget::{
    Dirty, EncoderTurn, SchedulableMsg, TimerKey, Widget, WidgetBase, WidgetDyn,
};
use crate::track;

type BoxedWidget<M, S> = Box<dyn WidgetDyn<M, S>>;

// struct WidgetBank<M, S> {
//     widgets: Vec<BoxedWidget<M, S>>,
// }
//
// impl<M, S> WidgetBank<M, S> {
//     fn new() -> Self {
//         WidgetBank {
//             widgets: Vec::new(),
//         }
//     }
// }
//
// impl<M: 'static, S: 'static> WidgetBank<M, S> {
//     fn push<W>(&mut self, w: ChannelStripWidget + 'static)
//     where
//         W: Widget<UpstreamMsg = M, Snapshot = S> + 'static,
//     {
//         self.widgets.push(Box::new(WidgetBase::new(w::new())));
//     }
// }

struct Widgets {
    low_freq: WidgetBase<widgets::LowFreqWidget>,
    low_gain: WidgetBase<widgets::LowGainWidget>,
    mid_freq: WidgetBase<widgets::MidFreqWidget>,
    mid_gain: WidgetBase<widgets::MidGainWidget>,
    tilt_freq: WidgetBase<widgets::TiltFreqWidget>,
    tilt_gain: WidgetBase<widgets::TiltGainWidget>,
    high_freq: WidgetBase<widgets::HiFreqWidget>,
    high_gain: WidgetBase<widgets::HiGainWidget>,
    eq_pos: WidgetBase<widgets::EqPosWidget>,
    comp_thresh: WidgetBase<widgets::CompThreshWidget>,
    comp_ratio: WidgetBase<widgets::CompRatWidget>,
    comp_makeup: WidgetBase<widgets::CompMkpWidget>,
    comp_type: WidgetBase<widgets::CompTypeWidget>,
    saturation: WidgetBase<widgets::SatWidget>,
    gain: WidgetBase<widgets::GainWidget>,
}

impl Widgets {
    fn new() -> Self {
        Widgets {
            low_freq: widgets::LowFreqWidget::new(0).into(),
            low_gain: widgets::LowGainWidget::new(1).into(),
            mid_freq: widgets::MidFreqWidget::new(2).into(),
            mid_gain: widgets::MidGainWidget::new(3).into(),
            tilt_freq: widgets::TiltFreqWidget::new(4).into(),
            tilt_gain: widgets::TiltGainWidget::new(5).into(),
            high_freq: widgets::HiFreqWidget::new(6).into(),
            high_gain: widgets::HiGainWidget::new(7).into(),
            eq_pos: widgets::EqPosWidget::new(9).into(),
            comp_thresh: widgets::CompThreshWidget::new(10).into(),
            comp_ratio: widgets::CompRatWidget::new(11).into(),
            comp_makeup: widgets::CompMkpWidget::new(12).into(),
            comp_type: widgets::CompTypeWidget::new(13).into(),
            saturation: widgets::SatWidget::new(14).into(),
            gain: widgets::GainWidget::new(15).into(),
        }
    }

    fn at_index(
        &mut self,
        idx: usize,
    ) -> &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot> {
        match idx {
            0 => &mut self.low_freq,
            1 => &mut self.low_gain,
            2 => &mut self.mid_freq,
            3 => &mut self.mid_gain,
            4 => &mut self.tilt_freq,
            5 => &mut self.tilt_gain,
            6 => &mut self.high_freq,
            7 => &mut self.high_gain,
            9 => &mut self.eq_pos,
            10 => &mut self.comp_thresh,
            11 => &mut self.comp_ratio,
            12 => &mut self.comp_makeup,
            13 => &mut self.comp_type,
            14 => &mut self.saturation,
            15 => &mut self.gain,
            _ => panic!("Invalid widget index: {}", idx),
        }
    }

    pub fn iter_mut(
        &mut self,
    ) -> impl Iterator<Item = &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>> {
        let Widgets {
            low_freq,
            low_gain,
            mid_freq: lm_freq,
            mid_gain: lm_gain,
            tilt_freq: hm_freq,
            tilt_gain: hm_gain,
            high_freq,
            high_gain,
            eq_pos,
            comp_thresh,
            comp_ratio,
            comp_makeup,
            comp_type,
            saturation,
            gain,
        } = self;

        [
            low_freq as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            low_gain as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            lm_freq as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            lm_gain as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            hm_freq as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            hm_gain as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            high_freq as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            high_gain as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            eq_pos as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            comp_thresh as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            comp_ratio as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            comp_makeup as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            comp_type as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            saturation as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            gain as &mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
        ]
        .into_iter()
    }

    pub fn iter(
        &self,
    ) -> impl Iterator<Item = &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>> {
        let Widgets {
            low_freq,
            low_gain,
            mid_freq: lm_freq,
            mid_gain: lm_gain,
            tilt_freq: hm_freq,
            tilt_gain: hm_gain,
            high_freq,
            high_gain,
            eq_pos,
            comp_thresh,
            comp_ratio,
            comp_makeup,
            comp_type,
            saturation,
            gain,
        } = self;

        [
            low_freq as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            low_gain as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            lm_freq as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            lm_gain as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            hm_freq as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            hm_gain as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            high_freq as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            high_gain as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            eq_pos as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            comp_thresh as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            comp_ratio as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            comp_makeup as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            comp_type as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            saturation as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
            gain as &dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>,
        ]
        .into_iter()
    }
}

pub struct ChannelStripMode {
    core: VolumeFadersCore,
    num_channels: usize,
    channel_offset: usize,

    routers: HashMap<Uuid, ChannelStripRouter>,
    selected_track_guid: Uuid,

    widgets: Widgets,
    dirty: Dirty,

    timer_cmd_tx:
        crossbeam_channel::Sender<timer_scheduler::SchedulerCmd<SchedulableMsg, TimerKey>>,
    timer_out_rx: crossbeam_channel::Receiver<SchedulableMsg>,
}

impl ChannelStripMode {
    pub fn new(num_channels: usize, channel_offset: usize, selected_track_guid: Uuid) -> Self {
        let (timer_cmd_tx, timer_cmd_rx) = crossbeam_channel::bounded(128);
        let (timer_out_tx, timer_out_rx) = crossbeam_channel::bounded(128);

        // FIXME: graceful shutdown!
        std::thread::spawn(move || {
            timer_scheduler::run_scheduler(
                timer_cmd_rx,
                timer_out_tx,
                std::time::Duration::from_millis(100),
            );
        });

        ChannelStripMode {
            core: VolumeFadersCore::new(num_channels, 1),
            num_channels,
            channel_offset,
            routers: HashMap::new(),
            widgets: Widgets::new(),
            selected_track_guid,
            dirty: Dirty::default() | Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR,
            timer_cmd_tx,
            timer_out_rx,
        }
    }

    pub fn init(mut self, io: &mut dyn DownstreamIo) -> Self {
        self.core = self.core.init(io);
        // Query full track state from Reaper to get fx info
        // io.send_to_reaper(
        //     track::TrackQuery {
        //         guid: self.selected_track_guid,
        //     }
        //     .into(),
        // );
        if let Some(hw_idx) = self.core.find_hw_channel(self.selected_track_guid) {
            io.send_to_v1m(
                v1m::SelectLEDMsg {
                    idx: hw_idx as i32,
                    state: v1m::LEDState::On,
                }
                .into(),
            );
        }
        // Update hardware to reflect all widgets in default state
        self.apply_downstream_outcome(DownstreamOutcome::default().dirty(Dirty::all()), io);
        self
    }

    fn apply_downstream_outcome(&mut self, outcome: DownstreamOutcome, io: &mut dyn DownstreamIo) {
        println!("Applying downstream outcome: {:?}", outcome);
        if let Some(snapshot) = outcome.snapshot {
            for w in self.widgets.iter_mut() {
                if let Some(o) = w.handle_snapshot(&snapshot) {
                    self.dirty |= o.dirty;
                    for m in o.downstream_msgs {
                        io.send_to_v1m(m);
                    }
                }
            }
        }
        self.dirty |= outcome.dirty;
        for m in outcome.downstream_msgs {
            match m {
                v1m::DownstreamMsg::EncoderRingLED(msg) => {
                    let mut new_msg = msg;
                    new_msg.idx -= self.channel_offset as i32;
                    io.send_to_v1m(new_msg.into());
                }
                _ => io.send_to_v1m(m),
            }
        }
        for m in outcome.upstream_msgs {
            let translated_messages = self
                .routers
                .entry(self.selected_track_guid)
                .or_insert(ChannelStripRouter::new(self.selected_track_guid))
                .translate_message_from_downstream(m);
            match translated_messages {
                Ok(messages) => {
                    for tm in messages {
                        io.send_to_reaper(tm);
                    }
                }
                Err(error) => eprintln!("channel strip routing failed: {error:?}"),
            }
        }
        for m in outcome.scheduled_msgs {
            println!("Scheduling msg: {:?}", m);
            self.timer_cmd_tx.send(m).unwrap();
        }
    }

    fn apply_upstream_outcome(&mut self, outcome: UpstreamOutcome, io: &mut dyn ToV1m) {
        self.dirty |= outcome.dirty;
        for m in outcome.downstream_msgs {
            match m {
                v1m::DownstreamMsg::EncoderRingLED(msg) => {
                    let mut new_msg = msg;
                    new_msg.idx -= self.channel_offset as i32;
                    io.send_to_v1m(new_msg.into());
                }
                _ => io.send_to_v1m(m),
            }
        }
        for m in outcome.scheduled_msgs {
            println!("Scheduling msg: {:?}", m);
            self.timer_cmd_tx.send(m).unwrap();
        }
    }
}

impl ModeHandler for ChannelStripMode {
    fn on_tick(&mut self, io: &mut dyn DownstreamIo) -> ModeAction {
        // Handle any timer messages previously enqueued by a widget
        if let Ok(scheduled_msg) = self.timer_out_rx.try_recv() {
            println!("Timer msg: {:?}", scheduled_msg);
            let mut outcomes = Vec::new();
            for w in self.widgets.iter_mut() {
                if let Some(outcome) = w.handle_scheduled_msg(scheduled_msg) {
                    println!("Outcome: {:?}", outcome);
                    outcomes.push(outcome)
                }

                #[cfg(test)]
                mod tests {
                    use super::*;
                    use crate::modes::bound_param::BoundParam;
                    use crate::modes::reaper_channel_strip_router::{CompMsg, CompType};

                    #[derive(Default)]
                    struct TestIo(Vec<v1m::DownstreamMsg>);

                    impl ToV1m for TestIo {
                        fn send_to_v1m(&mut self, msg: v1m::DownstreamMsg) {
                            self.0.push(msg);
                        }
                    }

                    impl DownstreamIo for TestIo {
                        fn send_to_reaper(&self, _: track::TrackMsg) {}
                    }

                    #[test]
                    fn ring_redraw_maps_logical_widgets_across_the_gap_and_offset() {
                        let mut mode = ChannelStripMode::new(4, 8, Uuid::new_v4());
                        let widget = mode.widgets.at_index(11);
                        widget.handle_message_from_upstream(ChannelStripMsg::Comp(
                            BoundParam::raw_only(CompMsg::CompRatio(0.7)),
                        ));
                        let outcome = widget.handle_message_from_upstream(
                            ChannelStripMsg::EnableComp1(CompType::Digital),
                        );
                        assert!(outcome.dirty.contains(Dirty::RING));
                        mode.dirty = Dirty::RING;
                        let mut io = TestIo::default();
                        mode.on_tick(&mut io);
                        let rings: Vec<_> = io
                            .0
                            .iter()
                            .map(|message| match message {
                                v1m::DownstreamMsg::EncoderRingLED(ring) => (ring.idx, ring.val),
                                other => panic!("unexpected output {other:?}"),
                            })
                            .collect();
                        assert_eq!(rings, vec![(0, 0), (1, 0), (2, 0), (3, 8)]);
                        mode.timer_cmd_tx
                            .send(timer_scheduler::SchedulerCmd::Shutdown)
                            .unwrap();
                    }
                }
            }
            for outcome in outcomes {
                self.apply_downstream_outcome(outcome, io);
            }
        }

        if self.dirty.intersects(Dirty::LINE1) {
            let mut msgs = vec![];
            for (i, w) in self.widgets.iter().enumerate() {
                if i < self.channel_offset {
                    continue;
                }
                if i > self.channel_offset + self.num_channels {
                    break;
                }
                msgs.push(
                    v1m::TopScribbleStripLine1TextMsgRaw {
                        idx: (i - self.channel_offset) as i32,
                        text: w.line1_text(),
                    }
                    .into(),
                );
            }
            io.send_to_v1m(v1m::DownstreamMsg::TopScribbleStripBatch(msgs));
        }
        if self.dirty.intersects(Dirty::LINE2) {
            let mut msgs = vec![];
            for (i, w) in self.widgets.iter().enumerate() {
                if i < self.channel_offset {
                    continue;
                }
                if i > self.channel_offset + self.num_channels {
                    break;
                }
                msgs.push(
                    v1m::TopScribbleStripLine2TextMsgRaw {
                        idx: (i - self.channel_offset) as i32,
                        text: w.line2_text(),
                    }
                    .into(),
                );
            }
            io.send_to_v1m(v1m::DownstreamMsg::TopScribbleStripBatch(msgs));
        }
        if self.dirty.intersects(Dirty::COLOR) {
            let mut msgs = vec![];
            for (i, w) in self.widgets.iter().enumerate() {
                if i < self.channel_offset {
                    continue;
                }
                if i > self.channel_offset + self.num_channels {
                    break;
                }
                msgs.push(
                    v1m::TopScribbleStripColorMsg {
                        idx: (i - self.channel_offset) as i32,
                        color: v1m::Color {
                            r: w.color().red,
                            g: w.color().green,
                            b: w.color().blue,
                        },
                    }
                    .into(),
                );
            }
            io.send_to_v1m(v1m::DownstreamMsg::TopScribbleStripBatch(msgs));
        }
        if self.dirty.intersects(Dirty::RING) {
            for physical in 0..self.num_channels {
                let logical = self.channel_offset + physical;
                let ring = if logical == 8 {
                    None
                } else {
                    let widget_index = if logical > 8 { logical - 1 } else { logical };
                    self.widgets
                        .iter()
                        .nth(widget_index)
                        .and_then(|widget| widget.ring())
                };
                io.send_to_v1m(match ring {
                    Some(ring) => ring.to_msg(physical),
                    None => v1m::EncoderRingMsg {
                        idx: physical as i32,
                        mode: v1m::EncoderRingMode::Point,
                        val: 0,
                    }
                    .into(),
                });
            }
        }
        self.dirty = Dirty::default();
        ModeAction::None
    }

    fn next_wake_deadline(&self) -> Option<std::time::Instant> {
        Some(std::time::Instant::now() + std::time::Duration::from_millis(100))
    }

    fn handle_msg_from_upstream(
        &mut self,
        msg: track::TrackMsg,
        io: &mut dyn UpstreamIo,
    ) -> ModeAction {
        match track::DataMsg::try_from(msg) {
            Ok(msg) => {
                match msg {
                    track::DataMsg::Name(msg) => {
                        if let Some(hw_channel) = self.core.find_hw_channel(msg.track_guid) {
                            io.send_to_v1m(
                                v1m::BottomScribbleStripLine2TextMsg {
                                    idx: hw_channel as i32,
                                    text: msg.name,
                                }
                                .into(),
                            );
                        }
                        ModeAction::None
                    }
                    _ => {
                        // Handle the functionality that is not unique to ChannelStripMode
                        // (e.g. volume on faders, mute/arm/solo buttons)
                        self.core
                            .handle_msg_from_upstream(msg.clone(), io, |_| None);
                        let router = self
                            .routers
                            .entry(self.selected_track_guid)
                            .or_insert(ChannelStripRouter::new(self.selected_track_guid));
                        // Each message from upstream may cause one or more ChannelStripMsgs
                        //
                        // ChannelStripMsgs are handled by the widgets themselves
                        match router.translate_message_from_upstream(msg) {
                            Ok(translated_msgs) => {
                                for translated_msg in translated_msgs {
                                    let outcomes = self
                                        .widgets
                                        .iter_mut()
                                        .map(|w| {
                                            w.handle_message_from_upstream(translated_msg.clone())
                                        })
                                        .collect::<Vec<_>>();
                                    outcomes.iter().for_each(|outcome| {
                                        self.apply_upstream_outcome(outcome.clone(), io)
                                    });
                                }
                            }
                            Err(error) => eprintln!("channel strip routing failed: {error:?}"),
                        }
                        // Ignore unhandled payloads (e.g., Selected, SendIndex, etc.)
                        ModeAction::None
                    }
                }
            }
            Err(_) => {
                // Ignore messages that fail to parse as track::DataMsg (e.g., ModeTransition, etc.)
                panic!("Failed to parse TrackMsg as track::DataMsg:");
            }
        }
    }
    fn handle_msg_from_downstream(
        &mut self,
        msg: v1m::UpstreamMsg,
        io: &mut dyn DownstreamIo,
    ) -> ModeAction {
        match msg {
            // Messages that touch widgets
            v1m::UpstreamMsg::FlipPress => {
                let mut outcomes = Vec::new();
                for w in self.widgets.iter_mut() {
                    if let Some(outcome) = w.handle_shift_press() {
                        outcomes.push(outcome);
                    }
                }
                for outcome in outcomes {
                    self.apply_downstream_outcome(outcome, io);
                }
                ModeAction::None
            }
            v1m::UpstreamMsg::FlipRelease => {
                let mut outcomes = Vec::new();
                for w in self.widgets.iter_mut() {
                    if let Some(outcome) = w.handle_shift_release() {
                        outcomes.push(outcome);
                    }
                }
                for outcome in outcomes {
                    self.apply_downstream_outcome(outcome, io);
                }
                ModeAction::None
            }
            // TODO: add banking for 8 widgets at a time
            v1m::UpstreamMsg::EncoderClick(msg) => {
                let widget = self
                    .widgets
                    .at_index(msg.idx as usize + self.channel_offset);
                if let Some(outcome) = widget.handle_encoder_click() {
                    self.apply_downstream_outcome(outcome, io);
                }
                ModeAction::None
            }
            v1m::UpstreamMsg::EncoderTurnInc(msg) => {
                let widget = self
                    .widgets
                    .at_index(msg.idx as usize + self.channel_offset);
                if let Some(outcome) =
                    widget.handle_encoder_turn(EncoderTurn::Inc { accel: msg.accel })
                {
                    self.apply_downstream_outcome(outcome, io);
                }
                ModeAction::None
            }
            v1m::UpstreamMsg::EncoderTurnDec(msg) => {
                let widget = self
                    .widgets
                    .at_index(msg.idx as usize + self.channel_offset);
                if let Some(outcome) =
                    widget.handle_encoder_turn(EncoderTurn::Dec { accel: msg.accel })
                {
                    self.apply_downstream_outcome(outcome, io);
                }
                ModeAction::None
            }
            // Banking
            v1m::UpstreamMsg::BankLeft8 => {
                if self.channel_offset > 7 {
                    self.channel_offset -= 8;
                    self.dirty |= Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR;
                }
                ModeAction::None
            }

            v1m::UpstreamMsg::BankRight8 => {
                self.channel_offset += 8;
                self.dirty |= Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR;
                ModeAction::None
            }

            // Messages switch modes
            v1m::UpstreamMsg::GlobalPress => {
                if let Some(last_selected) = self.core.find_hw_channel(self.selected_track_guid) {
                    io.send_to_v1m(
                        v1m::SelectLEDMsg {
                            idx: last_selected as i32,
                            state: v1m::LEDState::Off,
                        }
                        .into(),
                    );
                }
                ModeAction::Transition(TransitionRequest::ToReaperVolumePan {
                    offset: 1,
                    selected_track_guid: Some(self.selected_track_guid),
                })
            }
            v1m::UpstreamMsg::MIDITracksPress => {
                ModeAction::Transition(TransitionRequest::ToReaperSends {
                    offset: 0,
                    selected_track_guid: self.selected_track_guid,
                })
            }
            v1m::UpstreamMsg::InputsPress => ModeAction::None,
            v1m::UpstreamMsg::SelectPress(msg) => {
                if let Some(guid) = self.core.get_guid_for_hw_channel(msg.idx as usize) {
                    if guid != self.selected_track_guid {
                        io.send_to_reaper(
                            track::Selected {
                                track_guid: guid,
                                selected: true,
                            }
                            .into(),
                        );
                        if let Some(old_hw_idx) =
                            self.core.find_hw_channel(self.selected_track_guid)
                        {
                            io.send_to_v1m(
                                v1m::SelectLEDMsg {
                                    idx: old_hw_idx as i32,
                                    state: v1m::LEDState::Off,
                                }
                                .into(),
                            );
                        }
                        io.send_to_v1m(
                            v1m::SelectLEDMsg {
                                idx: msg.idx,
                                state: v1m::LEDState::On,
                            }
                            .into(),
                        );
                        return ModeAction::Transition(TransitionRequest::ToReaperChannelStrip {
                            offset: 0,
                            selected_track_guid: guid,
                        });
                    }
                }
                ModeAction::None
            }
            _ => {
                // Handle messages not specific to ChannelStripMode (e.g. faders, mute/arm/solo)
                self.core.handle_msg_from_downstream(msg, io);
                let router = self
                    .routers
                    .entry(self.selected_track_guid)
                    .or_insert(ChannelStripRouter::new(self.selected_track_guid));
                // Handle messages to the widgets
                // let channel_strip_msgs = self.widgets.handle_message_from_downstream(msg);
                let channel_strip_msgs = vec![];
                // Each upstream message may generate one or more ChannelStripMsgs
                for channel_strip_msg in channel_strip_msgs {
                    // Each channel_strip_msg may be translated into one or more reaper TrackMsgs
                    if let Ok(translated_msgs) =
                        router.translate_message_from_downstream(channel_strip_msg)
                    {
                        for translated_msg in translated_msgs {
                            // FIXME: unwrap
                            io.send_to_reaper(translated_msg);
                        }
                    }
                }
                ModeAction::None
            }
        }
    }
}

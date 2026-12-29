use std::collections::HashMap;

use uuid::Uuid;

use crate::midi::v1m;
use crate::modes::color::BLACK;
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

const WIDGET_SLOTS: usize = 16;
const EMPTY_WIDGET_SLOT: usize = 8;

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
    ) -> Option<&mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>> {
        Some(match idx {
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
            EMPTY_WIDGET_SLOT => return None,
            _ => {
                eprintln!("channel strip widget index out of range: {idx}");
                return None;
            }
        })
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
            dirty: Dirty::all(),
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
    fn widget_at_physical_index(
        &mut self,
        index: i32,
    ) -> Option<&mut dyn WidgetDyn<ChannelStripMsg, ChannelStripSnapshot>> {
        let Ok(index) = usize::try_from(index) else {
            eprintln!("invalid physical encoder index: {index}");
            return None;
        };
        if index >= self.num_channels {
            eprintln!("physical encoder index out of range: {index}");
            return None;
        }
        let Some(logical) = self.channel_offset.checked_add(index) else {
            eprintln!("channel strip widget index overflow");
            return None;
        };
        if logical >= WIDGET_SLOTS {
            return None;
        }
        self.widgets.at_index(logical)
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
            }
            for outcome in outcomes {
                self.apply_downstream_outcome(outcome, io);
            }
        }

        let mut line1 = Vec::new();
        let mut line2 = Vec::new();
        let mut colors = Vec::new();
        for physical in 0..self.num_channels {
            let widget = self
                .channel_offset
                .checked_add(physical)
                .filter(|&logical| logical < WIDGET_SLOTS)
                .and_then(|logical| self.widgets.at_index(logical));
            if self.dirty.contains(Dirty::LINE1) {
                line1.push(
                    v1m::TopScribbleStripLine1TextMsgRaw {
                        idx: physical as i32,
                        text: widget.as_ref().map_or_else(String::new, |w| w.line1_text()),
                    }
                    .into(),
                );
            }
            if self.dirty.contains(Dirty::LINE2) {
                line2.push(
                    v1m::TopScribbleStripLine2TextMsgRaw {
                        idx: physical as i32,
                        text: widget.as_ref().map_or_else(String::new, |w| w.line2_text()),
                    }
                    .into(),
                );
            }
            if self.dirty.contains(Dirty::COLOR) {
                let color = widget.as_ref().map_or(BLACK, |w| w.color());
                colors.push(
                    v1m::TopScribbleStripColorMsg {
                        idx: physical as i32,
                        color: v1m::Color {
                            r: color.red,
                            g: color.green,
                            b: color.blue,
                        },
                    }
                    .into(),
                );
            }
            if self.dirty.contains(Dirty::RING) {
                let ring = widget.as_ref().and_then(|w| w.ring());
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
        if self.dirty.contains(Dirty::LINE1) {
            io.send_to_v1m(v1m::DownstreamMsg::TopScribbleStripBatch(line1));
        }
        if self.dirty.contains(Dirty::LINE2) {
            io.send_to_v1m(v1m::DownstreamMsg::TopScribbleStripBatch(line2));
        }
        if self.dirty.contains(Dirty::COLOR) {
            io.send_to_v1m(v1m::DownstreamMsg::TopScribbleStripBatch(colors));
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
            v1m::UpstreamMsg::EncoderClick(msg) => {
                if let Some(outcome) = self
                    .widget_at_physical_index(msg.idx)
                    .and_then(|widget| widget.handle_encoder_click())
                {
                    self.apply_downstream_outcome(outcome, io);
                }
                ModeAction::None
            }
            v1m::UpstreamMsg::EncoderTurnInc(msg) => {
                if let Some(outcome) = self.widget_at_physical_index(msg.idx).and_then(|widget| {
                    widget.handle_encoder_turn(EncoderTurn::Inc { accel: msg.accel })
                }) {
                    self.apply_downstream_outcome(outcome, io);
                }
                ModeAction::None
            }
            v1m::UpstreamMsg::EncoderTurnDec(msg) => {
                if let Some(outcome) = self.widget_at_physical_index(msg.idx).and_then(|widget| {
                    widget.handle_encoder_turn(EncoderTurn::Dec { accel: msg.accel })
                }) {
                    self.apply_downstream_outcome(outcome, io);
                }
                ModeAction::None
            }
            // Banking
            v1m::UpstreamMsg::BankLeft8 => {
                if self.channel_offset > 7 {
                    self.channel_offset -= 8;
                    self.dirty |= Dirty::all();
                }
                ModeAction::None
            }

            v1m::UpstreamMsg::BankRight8 => {
                if let Some(next) = self.channel_offset.checked_add(8)
                    && next < WIDGET_SLOTS
                {
                    self.channel_offset = next;
                    self.dirty |= Dirty::all();
                }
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

    fn stop_timer(mode: &ChannelStripMode) {
        mode.timer_cmd_tx
            .send(timer_scheduler::SchedulerCmd::Shutdown)
            .unwrap();
    }

    fn set_comp_ring(mode: &mut ChannelStripMode) {
        let widget = mode.widgets.at_index(11).unwrap();
        widget.handle_message_from_upstream(ChannelStripMsg::Comp(BoundParam::raw_only(
            CompMsg::CompRatio(0.7),
        )));
        let outcome =
            widget.handle_message_from_upstream(ChannelStripMsg::EnableComp1(CompType::Digital));
        assert!(outcome.dirty.contains(Dirty::RING));
    }

    fn rings(io: &TestIo) -> Vec<(i32, u8)> {
        io.0.iter()
            .filter_map(|msg| match msg {
                v1m::DownstreamMsg::EncoderRingLED(ring) => Some((ring.idx, ring.val)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn redraw_clears_the_gap_and_keeps_following_widgets_aligned() {
        let mut mode = ChannelStripMode::new(4, 8, Uuid::new_v4());
        set_comp_ring(&mut mode);
        let mut io = TestIo::default();
        mode.on_tick(&mut io);

        assert_eq!(rings(&io), vec![(0, 0), (1, 0), (2, 0), (3, 8)]);
        let mut batches = io.0.iter().filter_map(|msg| match msg {
            v1m::DownstreamMsg::TopScribbleStripBatch(batch) => Some(batch),
            _ => None,
        });
        let line1 = batches.next().unwrap();
        assert_eq!(line1.len(), 4);
        assert!(
            matches!(&line1[0], v1m::TopScribbleStripMsg::Line1TextRaw(msg) if msg.idx == 0 && msg.text.is_empty())
        );
        assert!(
            matches!(&line1[1], v1m::TopScribbleStripMsg::Line1TextRaw(msg) if msg.idx == 1 && msg.text == "EqPos")
        );
        assert!(
            matches!(&line1[3], v1m::TopScribbleStripMsg::Line1TextRaw(msg) if msg.idx == 3 && msg.text == "CompRat")
        );
        let line2 = batches.next().unwrap();
        assert_eq!(line2.len(), 4);
        assert!(
            matches!(&line2[0], v1m::TopScribbleStripMsg::Line2TextRaw(msg) if msg.idx == 0 && msg.text.is_empty())
        );
        let colors = batches.next().unwrap();
        assert_eq!(colors.len(), 4);
        assert!(
            matches!(&colors[0], v1m::TopScribbleStripMsg::BackgroundColor(msg) if msg.idx == 0 && (msg.color.r, msg.color.g, msg.color.b) == (0, 0, 0))
        );
        assert!(
            matches!(&colors[3], v1m::TopScribbleStripMsg::BackgroundColor(msg) if msg.idx == 3 && (msg.color.r, msg.color.g, msg.color.b) == (255, 191, 0))
        );
        assert!(batches.next().is_none());
        stop_timer(&mode);
    }

    #[test]
    fn banking_redraws_rings_and_cannot_move_past_last_slot() {
        let mut mode = ChannelStripMode::new(8, 0, Uuid::new_v4());
        set_comp_ring(&mut mode);
        let mut io = TestIo::default();
        mode.on_tick(&mut io);
        io.0.clear();

        mode.handle_msg_from_downstream(v1m::UpstreamMsg::BankRight8, &mut io);
        mode.on_tick(&mut io);
        assert_eq!(mode.channel_offset, 8);
        assert_eq!(rings(&io)[3], (3, 8));
        io.0.clear();
        mode.handle_msg_from_downstream(v1m::UpstreamMsg::BankRight8, &mut io);
        assert_eq!(mode.channel_offset, 8);
        mode.on_tick(&mut io);
        assert!(io.0.is_empty());
        mode.handle_msg_from_downstream(v1m::UpstreamMsg::BankLeft8, &mut io);
        mode.on_tick(&mut io);
        assert_eq!(mode.channel_offset, 0);
        assert_eq!(rings(&io).len(), 8);
        stop_timer(&mode);
    }

    #[test]
    fn physical_input_ignores_gap_and_routes_the_following_widget() {
        let mut mode = ChannelStripMode::new(2, 8, Uuid::new_v4());
        let mut io = TestIo::default();
        mode.dirty = Dirty::NONE;
        mode.handle_msg_from_downstream(
            v1m::UpstreamMsg::EncoderClick(v1m::EncoderClickMsg { idx: 0 }),
            &mut io,
        );
        mode.handle_msg_from_downstream(
            v1m::UpstreamMsg::EncoderTurnInc(v1m::EncoderTurnCW { idx: 0, accel: 1 }),
            &mut io,
        );
        mode.handle_msg_from_downstream(
            v1m::UpstreamMsg::EncoderTurnDec(v1m::EncoderTurnCCW { idx: 0, accel: 1 }),
            &mut io,
        );
        assert!(mode.dirty.is_empty());
        assert!(io.0.is_empty());
        let before = mode.widgets.at_index(9).unwrap().line2_text();
        mode.handle_msg_from_downstream(
            v1m::UpstreamMsg::EncoderTurnInc(v1m::EncoderTurnCW { idx: 1, accel: 1 }),
            &mut io,
        );
        assert_ne!(mode.widgets.at_index(9).unwrap().line2_text(), before);
        assert!(mode.dirty.contains(Dirty::LINE2));
        stop_timer(&mode);
    }

    #[test]
    fn redraw_clears_slots_beyond_the_end_of_the_layout() {
        let mut mode = ChannelStripMode::new(4, 15, Uuid::new_v4());
        let mut io = TestIo::default();
        mode.on_tick(&mut io);
        assert_eq!(rings(&io), vec![(0, 0), (1, 0), (2, 0), (3, 0)]);
        let batch =
            io.0.iter()
                .find_map(|msg| match msg {
                    v1m::DownstreamMsg::TopScribbleStripBatch(batch)
                        if matches!(
                            batch.first(),
                            Some(v1m::TopScribbleStripMsg::Line1TextRaw(_))
                        ) =>
                    {
                        Some(batch)
                    }
                    _ => None,
                })
                .unwrap();
        assert!(
            matches!(&batch[0], v1m::TopScribbleStripMsg::Line1TextRaw(msg) if msg.text == "Gain")
        );
        for (index, item) in batch.iter().enumerate().skip(1) {
            assert!(
                matches!(item, v1m::TopScribbleStripMsg::Line1TextRaw(msg) if msg.idx == index as i32 && msg.text.is_empty())
            );
        }
        stop_timer(&mode);
    }
}

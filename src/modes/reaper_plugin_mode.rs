use std::collections::HashMap;
use std::time::{Duration, Instant};

use uuid::Uuid;

use crate::fx::widgets;
use crate::midi::v1m;
use crate::modes::mode_manager::{
    DownstreamIo, ModeAction, ModeHandler, ToV1m, TransitionRequest, UpstreamIo,
};
use crate::modes::plugin_catalog::PluginCatalog;
use crate::modes::plugin_widget_bank::{
    PluginInstanceRouter, PluginWidgetBank, PluginWidgetOutcome,
};
use crate::modes::reaper_faders_buttons_core::VolumeFadersCore;
use crate::modes::timer_scheduler::{self, SchedulerCmd};
use crate::track;
use crate::widget::{Dirty, EncoderTurn, SchedulableMsg, TimerKey, UpstreamOutcome};

type BankFactory = fn(&str, usize) -> Option<Box<dyn PluginWidgetBank>>;

#[derive(Default)]
struct TrackPlugins {
    catalog: PluginCatalog,
    values: HashMap<Uuid, HashMap<i32, track::FXParamValue>>,
}

pub struct ReaperPluginMode {
    core: VolumeFadersCore,
    num_channels: usize,
    selected_track: Option<Uuid>,
    tracks: HashMap<Uuid, TrackPlugins>,
    active: Option<(Uuid, Uuid, String)>,
    bank: Option<Box<dyn PluginWidgetBank>>,
    create_bank: BankFactory,
    offset: usize,
    shifted: bool,
    pending: Vec<PluginWidgetOutcome>,
    dirty: Dirty,
    refresh_rings: bool,
    timer_cmd: crossbeam_channel::Sender<SchedulerCmd<SchedulableMsg, TimerKey>>,
    timer_out: crossbeam_channel::Receiver<SchedulableMsg>,
}

impl ReaperPluginMode {
    pub fn new(num_channels: usize, selected_track: Uuid) -> Self {
        Self::with_factory(num_channels, selected_track, widgets::create_page)
    }

    fn with_factory(num_channels: usize, selected_track: Uuid, create_bank: BankFactory) -> Self {
        let (timer_cmd, cmd_rx) = crossbeam_channel::unbounded();
        let (out_tx, timer_out) = crossbeam_channel::unbounded();
        std::thread::spawn(move || {
            timer_scheduler::run_scheduler(cmd_rx, out_tx, Duration::from_millis(100))
        });
        Self {
            core: VolumeFadersCore::new(num_channels, 1),
            num_channels,
            selected_track: Some(selected_track),
            tracks: HashMap::new(),
            active: None,
            bank: None,
            create_bank,
            offset: 0,
            shifted: false,
            pending: Vec::new(),
            dirty: Dirty::all(),
            refresh_rings: true,
            timer_cmd,
            timer_out,
        }
    }

    pub fn init(mut self, io: &mut dyn DownstreamIo) -> Self {
        self.core = self.core.init(io);
        self.update_selection_lights(io);
        self
    }

    fn update_selection_lights(&self, io: &mut dyn ToV1m) {
        for hw in 0..self.num_channels {
            let selected = self.selected_track.is_some()
                && self.core.get_guid_for_hw_channel(hw) == self.selected_track;
            io.send_to_v1m(
                v1m::SelectLEDMsg {
                    idx: hw as i32,
                    state: if selected {
                        v1m::LEDState::On
                    } else {
                        v1m::LEDState::Off
                    },
                }
                .into(),
            );
        }
    }

    fn reconcile(&mut self, io: &mut dyn ToV1m) {
        let next = self.selected_track.and_then(|track| {
            let state = self.tracks.get(&track)?;
            let guid = state.catalog.get_fx_guid_from_index(0)?;
            let name = state.catalog.get_name(guid)?;
            Some((track, guid, name.to_owned()))
        });
        if self.active == next {
            return;
        }
        self.active = next;
        self.bank = None;
        self.pending.clear();
        self.offset = 0;
        self.dirty = Dirty::all();
        self.refresh_rings = true;
        if let Some((track, guid, name)) = &self.active {
            self.bank = (self.create_bank)(name, 0);
            if self.bank.is_none() {
                return;
            }
            let state = &self.tracks[track];
            let values: Vec<_> = state
                .values
                .get(guid)
                .into_iter()
                .flat_map(|values| values.values().cloned())
                .collect();
            for mut value in values {
                value.fx_index = 0;
                self.feedback(value, io);
            }
            if self.shifted {
                self.shift(true);
            }
        }
    }

    fn feedback(&mut self, msg: track::FXParamValue, io: &mut dyn ToV1m) {
        let offset = self.offset;
        let channels = self.num_channels;
        let outcomes = self
            .bank
            .as_mut()
            .map(|bank| {
                bank.handle_message_from_upstream(&msg, &|slot| {
                    slot.checked_sub(offset).filter(|idx| *idx < channels)
                })
            })
            .unwrap_or_default();
        for outcome in outcomes {
            self.apply_upstream(outcome, io);
        }
    }

    fn apply_upstream(&mut self, outcome: UpstreamOutcome, io: &mut dyn ToV1m) {
        self.dirty |= outcome.dirty;
        for msg in outcome.downstream_msgs {
            io.send_to_v1m(msg);
        }
        for cmd in outcome.scheduled_msgs {
            if let Err(error) = self.timer_cmd.send(cmd) {
                eprintln!("plugin widget timer failed: {error}");
            }
        }
    }

    fn apply_downstream(&mut self, outcome: PluginWidgetOutcome, io: &mut dyn DownstreamIo) {
        for edit in outcome.upstream_msgs {
            if let Some((track, guid, _)) = &self.active {
                let router = PluginInstanceRouter::new(*track, *guid, &self.tracks[track].catalog);
                match router.route_edit(edit) {
                    Ok(msg) => io.send_to_reaper(msg),
                    Err(error) => eprintln!("plugin widget edit routing failed: {error:?}"),
                }
            }
        }
        self.apply_upstream(
            UpstreamOutcome {
                downstream_msgs: outcome.downstream_msgs,
                scheduled_msgs: outcome.scheduled_msgs,
                dirty: outcome.dirty,
            },
            io,
        );
    }

    fn shift(&mut self, pressed: bool) {
        self.shifted = pressed;
        let mut outcomes = Vec::new();
        if let Some(bank) = &mut self.bank {
            for slot in 0..bank.len() {
                let hw = slot
                    .checked_sub(self.offset)
                    .filter(|idx| *idx < self.num_channels);
                if let Some(widget) = bank.at_index(slot) {
                    let outcome = if pressed {
                        widget.handle_shift_press(hw)
                    } else {
                        widget.handle_shift_release(hw)
                    };
                    outcomes.extend(outcome);
                }
            }
        }
        self.pending.extend(outcomes);
    }

    fn refresh(&mut self, io: &mut dyn DownstreamIo) {
        let dirty = self.dirty;
        let refresh_rings = self.refresh_rings;
        self.dirty = Dirty::default();
        self.refresh_rings = false;
        for hw in 0..self.num_channels {
            let widget = self
                .bank
                .as_mut()
                .and_then(|bank| bank.at_index(self.offset + hw));
            let (line1, line2, color, ring) = match widget {
                Some(widget) => (
                    widget.line1_text(),
                    widget.line2_text(),
                    widget.color(),
                    if refresh_rings {
                        widget.ring_msg(hw)
                    } else {
                        None
                    },
                ),
                None => (
                    String::new(),
                    String::new(),
                    crate::modes::color::BLACK,
                    None,
                ),
            };
            if dirty.intersects(Dirty::LINE1) {
                io.send_to_v1m(
                    v1m::TopScribbleStripLine1TextMsgRaw {
                        idx: hw as i32,
                        text: line1,
                    }
                    .into(),
                );
            }
            if dirty.intersects(Dirty::LINE2) {
                io.send_to_v1m(
                    v1m::TopScribbleStripLine2TextMsgRaw {
                        idx: hw as i32,
                        text: line2,
                    }
                    .into(),
                );
            }
            if dirty.intersects(Dirty::COLOR) {
                io.send_to_v1m(
                    v1m::TopScribbleStripColorMsg {
                        idx: hw as i32,
                        color: v1m::Color {
                            r: color.red,
                            g: color.green,
                            b: color.blue,
                        },
                    }
                    .into(),
                );
            }
            if refresh_rings {
                if let Some(outcome) = ring {
                    self.apply_downstream(outcome, io);
                } else {
                    io.send_to_v1m(
                        v1m::EncoderRingMsg {
                            idx: hw as i32,
                            mode: v1m::EncoderRingMode::FromLeft,
                            val: 0,
                        }
                        .into(),
                    );
                }
            }
        }
    }
}

impl ModeHandler for ReaperPluginMode {
    fn handle_msg_from_upstream(
        &mut self,
        msg: track::TrackMsg,
        io: &mut dyn UpstreamIo,
    ) -> ModeAction {
        let Ok(msg) = track::DataMsg::try_from(msg) else {
            return ModeAction::None;
        };
        match &msg {
            track::DataMsg::Selected(selected) => {
                if selected.selected {
                    self.selected_track = Some(selected.track_guid);
                } else if self.selected_track == Some(selected.track_guid) {
                    self.selected_track = None;
                }
            }
            track::DataMsg::FXGuid(fx) => {
                if let Err(index) = self
                    .tracks
                    .entry(fx.track_guid)
                    .or_default()
                    .catalog
                    .update_plugin_index(fx.fx_guid, fx.fx_index)
                {
                    eprintln!("plugin catalog rejected FX index {index}");
                }
            }
            track::DataMsg::FXName(fx) => {
                if let Err(index) = self
                    .tracks
                    .entry(fx.track_guid)
                    .or_default()
                    .catalog
                    .update_plugin_state(fx.fx_guid, &fx.name, fx.fx_index)
                {
                    eprintln!("plugin catalog rejected FX index {index}");
                }
            }
            track::DataMsg::FXEnabled(fx) => {
                if let Err(index) = self
                    .tracks
                    .entry(fx.track_guid)
                    .or_default()
                    .catalog
                    .update_plugin_index(fx.fx_guid, fx.fx_index)
                {
                    eprintln!("plugin catalog rejected FX index {index}");
                }
            }
            track::DataMsg::FXDeleted(fx) => {
                for state in self.tracks.values_mut() {
                    state.catalog.delete_by_guid(fx.fx_guid);
                    state.values.remove(&fx.fx_guid);
                }
            }
            track::DataMsg::FXParamValue(value) => {
                if let Some(state) = self.tracks.get_mut(&value.track_guid)
                    && let Some(guid) = state.catalog.get_fx_guid_from_index(value.fx_index)
                {
                    state
                        .values
                        .entry(guid)
                        .or_default()
                        .insert(value.param_index, value.clone());
                    if self.active.as_ref().is_some_and(|(track, active, _)| {
                        *track == value.track_guid && *active == guid
                    }) {
                        self.feedback(value.clone(), io);
                    }
                }
            }
            track::DataMsg::Name(name) => {
                if let Some(hw) = self.core.find_hw_channel(name.track_guid) {
                    io.send_to_v1m(
                        v1m::BottomScribbleStripLine2TextMsg {
                            idx: hw as i32,
                            text: name.name.clone(),
                        }
                        .into(),
                    );
                }
            }
            _ => {}
        }
        let refresh_selection = matches!(
            msg,
            track::DataMsg::Selected(_) | track::DataMsg::ReaperTrackIndex(_)
        );
        self.core.handle_msg_from_upstream(msg, io, |_| None);
        if refresh_selection {
            self.update_selection_lights(io);
        }
        self.reconcile(io);
        ModeAction::None
    }

    fn handle_msg_from_downstream(
        &mut self,
        msg: v1m::UpstreamMsg,
        io: &mut dyn DownstreamIo,
    ) -> ModeAction {
        match msg {
            v1m::UpstreamMsg::AudioTracksPress => {}
            v1m::UpstreamMsg::GlobalPress => {
                return ModeAction::Transition(TransitionRequest::ToReaperVolumePan {
                    offset: 1,
                    selected_track_guid: self.selected_track,
                });
            }
            v1m::UpstreamMsg::FlipPress => self.shift(true),
            v1m::UpstreamMsg::FlipRelease => self.shift(false),
            v1m::UpstreamMsg::BankLeft8 => {
                self.offset = self.offset.saturating_sub(self.num_channels);
                self.dirty = Dirty::all();
                self.refresh_rings = true;
            }
            v1m::UpstreamMsg::BankRight8 => {
                if let Some(bank) = &self.bank
                    && self.num_channels > 0
                    && self.offset.saturating_add(self.num_channels) < bank.len()
                {
                    self.offset += self.num_channels;
                    self.dirty = Dirty::all();
                    self.refresh_rings = true;
                }
            }
            v1m::UpstreamMsg::SelectPress(select) => {
                if let Ok(hw) = usize::try_from(select.idx)
                    && let Some(guid) = self.core.get_guid_for_hw_channel(hw)
                {
                    io.send_to_reaper(
                        track::Selected {
                            track_guid: guid,
                            selected: true,
                        }
                        .into(),
                    );
                    self.selected_track = Some(guid);
                    self.update_selection_lights(io);
                    self.reconcile(io);
                }
            }
            v1m::UpstreamMsg::EncoderClick(click) => {
                if let Ok(hw) = usize::try_from(click.idx)
                    && hw < self.num_channels
                    && let Some(widget) = self
                        .bank
                        .as_mut()
                        .and_then(|b| b.at_index(self.offset + hw))
                    && let Some(outcome) = widget.handle_encoder_click(Some(hw))
                {
                    self.apply_downstream(outcome, io);
                }
            }
            v1m::UpstreamMsg::EncoderTurnInc(turn) => {
                self.turn(turn.idx, EncoderTurn::Inc { accel: turn.accel }, io)
            }
            v1m::UpstreamMsg::EncoderTurnDec(turn) => {
                self.turn(turn.idx, EncoderTurn::Dec { accel: turn.accel }, io)
            }
            other => self.core.handle_msg_from_downstream(other, io),
        }
        ModeAction::None
    }

    fn on_tick(&mut self, io: &mut dyn DownstreamIo) -> ModeAction {
        for outcome in std::mem::take(&mut self.pending) {
            self.apply_downstream(outcome, io);
        }
        while let Ok(msg) = self.timer_out.try_recv() {
            let outcomes = self
                .bank
                .as_mut()
                .map(|bank| bank.handle_scheduled_msg(msg))
                .unwrap_or_default();
            for outcome in outcomes {
                self.apply_downstream(outcome, io);
            }
        }
        self.refresh(io);
        ModeAction::None
    }

    fn next_wake_deadline(&self) -> Option<Instant> {
        Some(Instant::now() + Duration::from_millis(100))
    }
}

impl ReaperPluginMode {
    fn turn(&mut self, idx: i32, turn: EncoderTurn, io: &mut dyn DownstreamIo) {
        if let Ok(hw) = usize::try_from(idx)
            && hw < self.num_channels
            && let Some(widget) = self
                .bank
                .as_mut()
                .and_then(|b| b.at_index(self.offset + hw))
            && let Some(outcome) = widget.handle_encoder_turn(turn)
        {
            self.apply_downstream(outcome, io);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    use crate::modes::color::{BLACK, RgbColor};
    use crate::modes::plugin_widget_bank::{ParamEdit, TypedPluginWidgetBank};
    use crate::widget::{DownstreamOutcome, WidgetDyn};

    #[derive(Default)]
    struct Io {
        reaper: RefCell<Vec<track::TrackMsg>>,
        surface: Vec<v1m::DownstreamMsg>,
    }
    impl ToV1m for Io {
        fn send_to_v1m(&mut self, msg: v1m::DownstreamMsg) {
            self.surface.push(msg);
        }
    }
    impl UpstreamIo for Io {}
    impl DownstreamIo for Io {
        fn send_to_reaper(&self, msg: track::TrackMsg) {
            self.reaper.borrow_mut().push(msg);
        }
    }

    struct TestWidget(f32);
    impl WidgetDyn<f32> for TestWidget {
        fn handle_scheduled_msg(&mut self, _: SchedulableMsg) -> Option<DownstreamOutcome<f32>> {
            None
        }
        fn handle_message_from_upstream(&mut self, msg: f32, hw: Option<usize>) -> UpstreamOutcome {
            self.0 = msg;
            let result = UpstreamOutcome::default().dirty(Dirty::LINE1);
            match hw {
                Some(hw) => result.downstream(crate::widget::encoder_ring_msg(
                    hw,
                    msg,
                    v1m::EncoderRingMode::FromLeft,
                )),
                None => result,
            }
        }
        fn handle_encoder_click(&mut self, _: Option<usize>) -> Option<DownstreamOutcome<f32>> {
            None
        }
        fn handle_encoder_turn(&mut self, _: EncoderTurn) -> Option<DownstreamOutcome<f32>> {
            Some(DownstreamOutcome::default().upstream(self.0))
        }
        fn handle_shift_press(&mut self, _: Option<usize>) -> Option<DownstreamOutcome<f32>> {
            None
        }
        fn handle_shift_release(&mut self, _: Option<usize>) -> Option<DownstreamOutcome<f32>> {
            None
        }
        fn line1_text(&self) -> String {
            format!("{}", self.0)
        }
        fn line2_text(&self) -> String {
            String::new()
        }
        fn color(&self) -> RgbColor {
            BLACK
        }
        fn ring_msg(&self, hw: usize) -> Option<DownstreamOutcome<f32>> {
            Some(
                DownstreamOutcome::default().downstream(crate::widget::encoder_ring_msg(
                    hw,
                    self.0,
                    v1m::EncoderRingMode::FromLeft,
                )),
            )
        }
    }

    fn create_bank(name: &str, page: usize) -> Option<Box<dyn PluginWidgetBank>> {
        if name != "supported" || page != 0 {
            return None;
        }
        let mut bank = TypedPluginWidgetBank::new(
            |msg: &track::FXParamValue| (msg.param_index == 0).then_some(msg.value),
            |value| ParamEdit {
                param_index: 0,
                value,
            },
        );
        bank.push(TestWidget(0.0));
        bank.skip();
        bank.push(TestWidget(0.0));
        Some(Box::new(bank))
    }

    fn name(
        mode: &mut ReaperPluginMode,
        io: &mut Io,
        track: Uuid,
        guid: Uuid,
        index: i32,
        name: &str,
    ) {
        mode.handle_msg_from_upstream(
            track::FXName {
                track_guid: track,
                fx_guid: guid,
                fx_index: index,
                name: name.into(),
            }
            .into(),
            io,
        );
    }
    fn value(mode: &mut ReaperPluginMode, io: &mut Io, track: Uuid, index: i32, value: f32) {
        mode.handle_msg_from_upstream(
            track::FXParamValue {
                track_guid: track,
                fx_index: index,
                param_index: 0,
                value,
                formatted_value: None,
            }
            .into(),
            io,
        );
    }
    fn turn(mode: &mut ReaperPluginMode, io: &mut Io, index: i32) {
        mode.handle_msg_from_downstream(
            v1m::UpstreamMsg::EncoderTurnInc(v1m::EncoderTurnCW {
                idx: index,
                accel: 1,
            }),
            io,
        );
    }

    #[test]
    fn first_fx_feedback_edits_banking_and_deletion() {
        let track = Uuid::new_v4();
        let other_track = Uuid::new_v4();
        let first = Uuid::new_v4();
        let second = Uuid::new_v4();
        let mut io = Io::default();
        let mut mode = ReaperPluginMode::with_factory(2, track, create_bank);
        name(&mut mode, &mut io, track, second, 1, "supported");
        value(&mut mode, &mut io, track, 1, 0.8);
        assert!(mode.bank.is_none());
        name(&mut mode, &mut io, track, first, 0, "unsupported");
        turn(&mut mode, &mut io, 0);
        assert!(io.reaper.borrow().is_empty());
        name(&mut mode, &mut io, track, first, 0, "supported");
        value(&mut mode, &mut io, other_track, 0, 0.9);
        value(&mut mode, &mut io, track, 0, 0.4);
        turn(&mut mode, &mut io, 0);
        assert!(
            matches!(io.reaper.borrow().last(), Some(track::TrackMsg::FXParamValue(msg)) if msg.track_guid == track && msg.fx_index == 0 && msg.value == 0.4)
        );
        mode.handle_msg_from_downstream(v1m::UpstreamMsg::BankRight8, &mut io);
        mode.on_tick(&mut io);
        assert_eq!(mode.offset, 2);
        assert!(
            io.surface.iter().any(
                |msg| matches!(msg, v1m::DownstreamMsg::EncoderRingLED(ring) if ring.idx == 0)
            )
        );
        turn(&mut mode, &mut io, 0);
        assert!(
            matches!(io.reaper.borrow().last(), Some(track::TrackMsg::FXParamValue(msg)) if msg.value == 0.4)
        );
        mode.handle_msg_from_upstream(track::FXDeleted { fx_guid: first }.into(), &mut io);
        assert_eq!(mode.offset, 0);
        turn(&mut mode, &mut io, 0);
        assert!(
            matches!(io.reaper.borrow().last(), Some(track::TrackMsg::FXParamValue(msg)) if msg.fx_index == 0 && msg.value == 0.8)
        );
    }

    #[test]
    fn selected_track_uses_its_cached_first_fx() {
        let first_track = Uuid::new_v4();
        let second_track = Uuid::new_v4();
        let mut io = Io::default();
        let mut mode = ReaperPluginMode::with_factory(2, first_track, create_bank);
        name(
            &mut mode,
            &mut io,
            second_track,
            Uuid::new_v4(),
            0,
            "supported",
        );
        value(&mut mode, &mut io, second_track, 0, 0.7);
        name(
            &mut mode,
            &mut io,
            first_track,
            Uuid::new_v4(),
            0,
            "supported",
        );
        value(&mut mode, &mut io, first_track, 0, 0.2);
        mode.handle_msg_from_upstream(
            track::Selected {
                track_guid: second_track,
                selected: true,
            }
            .into(),
            &mut io,
        );
        turn(&mut mode, &mut io, 0);
        assert!(
            matches!(io.reaper.borrow().last(), Some(track::TrackMsg::FXParamValue(msg)) if msg.track_guid == second_track && msg.value == 0.7)
        );
    }

    #[test]
    fn reordering_uses_only_the_confirmed_first_fx() {
        let track = Uuid::new_v4();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let mut io = Io::default();
        let mut mode = ReaperPluginMode::with_factory(2, track, create_bank);
        name(&mut mode, &mut io, track, a, 0, "supported");
        value(&mut mode, &mut io, track, 0, 0.1);
        name(&mut mode, &mut io, track, b, 1, "supported");
        value(&mut mode, &mut io, track, 1, 0.6);
        mode.handle_msg_from_upstream(
            track::FXGuid {
                track_guid: track,
                fx_guid: a,
                fx_index: 1,
            }
            .into(),
            &mut io,
        );
        assert!(mode.bank.is_none());
        turn(&mut mode, &mut io, 0);
        assert!(io.reaper.borrow().is_empty());
        mode.handle_msg_from_upstream(
            track::FXGuid {
                track_guid: track,
                fx_guid: b,
                fx_index: 0,
            }
            .into(),
            &mut io,
        );
        turn(&mut mode, &mut io, 0);
        assert!(
            matches!(io.reaper.borrow().last(), Some(track::TrackMsg::FXParamValue(msg)) if msg.fx_index == 0 && msg.value == 0.6)
        );
    }

    #[test]
    fn feedback_before_fx_name_populates_new_bank() {
        let track = Uuid::new_v4();
        let guid = Uuid::new_v4();
        let mut io = Io::default();
        let mut mode = ReaperPluginMode::with_factory(2, track, create_bank);
        mode.handle_msg_from_upstream(
            track::FXGuid {
                track_guid: track,
                fx_guid: guid,
                fx_index: 0,
            }
            .into(),
            &mut io,
        );
        value(&mut mode, &mut io, track, 0, 0.3);
        name(&mut mode, &mut io, track, guid, 0, "supported");
        turn(&mut mode, &mut io, 0);
        assert!(
            matches!(io.reaper.borrow().last(), Some(track::TrackMsg::FXParamValue(msg)) if msg.value == 0.3)
        );
    }
}

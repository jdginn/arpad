use crate::midi::v1m;
use crate::modes::color::RgbColor;
use crate::modes::plugin_catalog::PluginCatalog;
use crate::modes::widget::{
    DownstreamOutcome, EncoderTurn, SchedulableMsg, UpstreamOutcome, WidgetDyn,
};
use crate::track;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParamEdit {
    pub param_index: i32,
    pub value: f32,
}

impl ParamEdit {
    /// Convert this index-free edit using the selected plugin's current FX index.
    pub fn to_track_msg(
        self,
        track_guid: uuid::Uuid,
        fx_index: i32,
    ) -> Result<track::TrackMsg, i32> {
        if fx_index < 0 {
            return Err(fx_index);
        }

        Ok(track::FXParamValue {
            track_guid,
            fx_index,
            param_index: self.param_index,
            value: self.value,
            formatted_value: None,
        }
        .into())
    }
}

pub type PluginWidgetOutcome = DownstreamOutcome<ParamEdit, ()>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginRouteError {
    UnknownFxIndex(uuid::Uuid),
    InvalidFxIndex(i32),
}

/// Resolves feedback and edits against the selected FX instance's current catalog position.
pub struct PluginInstanceRouter<'a> {
    track_guid: uuid::Uuid,
    fx_guid: uuid::Uuid,
    catalog: &'a PluginCatalog,
}

impl<'a> PluginInstanceRouter<'a> {
    pub fn new(track_guid: uuid::Uuid, fx_guid: uuid::Uuid, catalog: &'a PluginCatalog) -> Self {
        Self {
            track_guid,
            fx_guid,
            catalog,
        }
    }

    /// Returns only feedback known to belong to this track and this FX instance.
    pub fn feedback_for<'msg>(
        &self,
        msg: &'msg track::FXParamValue,
    ) -> Option<&'msg track::FXParamValue> {
        (msg.track_guid == self.track_guid
            && self.catalog.get_fx_guid_from_index(msg.fx_index) == Some(self.fx_guid))
        .then_some(msg)
    }

    /// Filters a general track message down to feedback for the selected plugin.
    pub fn feedback_from_data_msg<'msg>(
        &self,
        msg: &'msg track::DataMsg,
    ) -> Option<&'msg track::FXParamValue> {
        match msg {
            track::DataMsg::FXParamValue(value) => self.feedback_for(value),
            _ => None,
        }
    }

    /// Uses the catalog's latest confirmed index; stale or unknown positions are not guessed.
    pub fn route_edit(&self, edit: ParamEdit) -> Result<track::TrackMsg, PluginRouteError> {
        let fx_index = self
            .catalog
            .get_index_from_fx_guid(self.fx_guid)
            .ok_or(PluginRouteError::UnknownFxIndex(self.fx_guid))?;
        edit.to_track_msg(self.track_guid, fx_index)
            .map_err(PluginRouteError::InvalidFxIndex)
    }
}

/// Plugin-neutral interface used by the mode to operate one widget.
///
/// Shift changes must be broadcast through the bank, rather than sent to individual widgets.
pub trait PluginWidget {
    fn handle_encoder_click(&mut self) -> Option<PluginWidgetOutcome>;
    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<PluginWidgetOutcome>;
    fn handle_shift_press(&mut self) -> Option<PluginWidgetOutcome>;
    fn handle_shift_release(&mut self) -> Option<PluginWidgetOutcome>;
    fn line1_text(&self) -> String;
    fn line2_text(&self) -> String;
    fn color(&self) -> RgbColor;
}

/// The plugin-specific implementation owns decoding and fans typed feedback out.
///
/// The caller must filter feedback by selected track and FX instance before forwarding it.
/// The current runtime boundary uses unit snapshots; extend it if generated plugin layouts need
/// to exchange a plugin-specific shared snapshot.
pub trait PluginWidgetBank {
    fn handle_message_from_upstream(&mut self, msg: &track::FXParamValue) -> Vec<UpstreamOutcome>;
    fn handle_scheduled_msg(&mut self, msg: SchedulableMsg) -> Vec<PluginWidgetOutcome>;
    fn handle_snapshot(&mut self, snapshot: &()) -> Vec<PluginWidgetOutcome>;
    /// Broadcast shift changes so widgets that become visible later use the same layer.
    fn handle_shift_press(&mut self) -> Vec<PluginWidgetOutcome>;
    fn handle_shift_release(&mut self) -> Vec<PluginWidgetOutcome>;
    fn at_index(&mut self, index: usize) -> Option<&mut dyn PluginWidget>;
    /// Move by one physical bank. Returns true if the window changed.
    fn bank_next(&mut self) -> bool;
    fn bank_previous(&mut self) -> bool;
    fn offset(&self) -> usize;
    fn hardware_widget_count(&self) -> usize;
    /// Ring state for every physical slot, including blanks. Redraw after banking.
    /// A layer or press change invalidates that widget's ring until it emits a new value.
    fn ring_messages(&self) -> Vec<v1m::DownstreamMsg>;
    /// Number of bankable logical slots, including gaps and excluding the pinned widget.
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

trait TypedPluginWidget<M>: PluginWidget {
    fn handle_typed_message(&mut self, msg: M) -> UpstreamOutcome;
    fn handle_typed_snapshot(&mut self, snapshot: &()) -> Option<PluginWidgetOutcome>;
    fn handle_typed_scheduled_msg(&mut self, msg: SchedulableMsg) -> Option<PluginWidgetOutcome>;
    fn set_position(&mut self, position: Option<usize>);
    fn ring(&self) -> Option<v1m::EncoderRingMsg>;
}

struct TypedPluginWidgetAdapter<M> {
    widget: Box<dyn WidgetDyn<M, ()>>,
    encode_edit: fn(M) -> ParamEdit,
    position: Option<usize>,
    ring: Option<v1m::EncoderRingMsg>,
}

impl<M> TypedPluginWidgetAdapter<M> {
    fn map_downstream(&mut self, messages: &mut Vec<v1m::DownstreamMsg>) {
        messages.retain_mut(|msg| {
            if let v1m::DownstreamMsg::EncoderRingLED(ring) = msg {
                self.ring = Some(*ring);
                if let Some(position) = self.position {
                    ring.idx = position as i32;
                }
            }
            self.position.is_some()
        });
    }

    fn map_outcome(&mut self, mut outcome: DownstreamOutcome<M, ()>) -> PluginWidgetOutcome {
        self.map_downstream(&mut outcome.downstream_msgs);
        DownstreamOutcome {
            upstream_msgs: outcome
                .upstream_msgs
                .into_iter()
                .map(self.encode_edit)
                .collect(),
            downstream_msgs: outcome.downstream_msgs,
            scheduled_msgs: outcome.scheduled_msgs,
            dirty: outcome.dirty,
            snapshot: outcome.snapshot,
        }
    }
}

impl<M: 'static> PluginWidget for TypedPluginWidgetAdapter<M> {
    fn handle_encoder_click(&mut self) -> Option<PluginWidgetOutcome> {
        self.ring = None;
        let outcome = self.widget.handle_encoder_click()?;
        Some(self.map_outcome(outcome))
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<PluginWidgetOutcome> {
        let outcome = self.widget.handle_encoder_turn(turn)?;
        Some(self.map_outcome(outcome))
    }

    fn handle_shift_press(&mut self) -> Option<PluginWidgetOutcome> {
        self.ring = None;
        let outcome = self.widget.handle_shift_press()?;
        Some(self.map_outcome(outcome))
    }

    fn handle_shift_release(&mut self) -> Option<PluginWidgetOutcome> {
        self.ring = None;
        let outcome = self.widget.handle_shift_release()?;
        Some(self.map_outcome(outcome))
    }

    fn line1_text(&self) -> String {
        self.widget.line1_text()
    }

    fn line2_text(&self) -> String {
        self.widget.line2_text()
    }

    fn color(&self) -> RgbColor {
        self.widget.color()
    }
}

impl<M: 'static> TypedPluginWidget<M> for TypedPluginWidgetAdapter<M> {
    fn handle_typed_message(&mut self, msg: M) -> UpstreamOutcome {
        let mut outcome = self.widget.handle_message_from_upstream(msg);
        self.map_downstream(&mut outcome.downstream_msgs);
        outcome
    }

    fn handle_typed_snapshot(&mut self, snapshot: &()) -> Option<PluginWidgetOutcome> {
        let outcome = self.widget.handle_snapshot(snapshot)?;
        Some(self.map_outcome(outcome))
    }

    fn handle_typed_scheduled_msg(&mut self, msg: SchedulableMsg) -> Option<PluginWidgetOutcome> {
        let outcome = self.widget.handle_scheduled_msg(msg)?;
        Some(self.map_outcome(outcome))
    }

    fn set_position(&mut self, position: Option<usize>) {
        self.position = position;
    }

    fn ring(&self) -> Option<v1m::EncoderRingMsg> {
        self.ring
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BankError {
    InvalidHardwareWidgetCount(usize),
    PinnedWidgetAlreadySet,
}

/// A widget bank for one plugin's concrete message type.
///
/// Generated code adds logical slots through `push` and `push_empty`. The pinned widget occupies
/// the rightmost physical slot; reserved columns must not be added to the bankable slots. After
/// banking, the caller must redraw the text, colors, and `ring_messages()` for all physical slots.
/// Widget downstream messages must be local to the widget: hidden output is suppressed, and
/// encoder ring indices are remapped to the physical position.
pub struct TypedPluginWidgetBank<M> {
    decode_feedback: fn(&track::FXParamValue) -> Option<M>,
    encode_edit: fn(M) -> ParamEdit,
    widgets: Vec<Option<Box<dyn TypedPluginWidget<M>>>>,
    pinned: Option<Box<dyn TypedPluginWidget<M>>>,
    hardware_widget_count: usize,
    offset: usize,
}

impl<M: Clone + 'static> TypedPluginWidgetBank<M> {
    pub fn new(
        hardware_widget_count: usize,
        decode_feedback: fn(&track::FXParamValue) -> Option<M>,
        encode_edit: fn(M) -> ParamEdit,
    ) -> Result<Self, BankError> {
        if hardware_widget_count < 2 || hardware_widget_count > i32::MAX as usize {
            return Err(BankError::InvalidHardwareWidgetCount(hardware_widget_count));
        }
        Ok(Self {
            decode_feedback,
            encode_edit,
            widgets: Vec::new(),
            pinned: None,
            hardware_widget_count,
            offset: 0,
        })
    }

    pub fn push<W>(&mut self, widget: W)
    where
        W: WidgetDyn<M, ()> + 'static,
    {
        let position = (self.widgets.len() >= self.offset
            && self.widgets.len() - self.offset < self.hardware_widget_count - 1)
            .then(|| self.widgets.len() - self.offset);
        self.widgets.push(Some(Box::new(TypedPluginWidgetAdapter {
            widget: Box::new(widget),
            encode_edit: self.encode_edit,
            position,
            ring: None,
        })));
    }

    pub fn push_empty(&mut self) {
        self.widgets.push(None);
    }

    pub fn set_pinned<W>(&mut self, widget: W) -> Result<(), BankError>
    where
        W: WidgetDyn<M, ()> + 'static,
    {
        if self.pinned.is_some() {
            return Err(BankError::PinnedWidgetAlreadySet);
        }
        self.pinned = Some(Box::new(TypedPluginWidgetAdapter {
            widget: Box::new(widget),
            encode_edit: self.encode_edit,
            position: Some(self.hardware_widget_count - 1),
            ring: None,
        }));
        Ok(())
    }

    fn update_positions(&mut self) {
        let width = self.hardware_widget_count - 1;
        for (index, widget) in self.widgets.iter_mut().enumerate() {
            if let Some(widget) = widget {
                let position = index.checked_sub(self.offset).filter(|&idx| idx < width);
                widget.set_position(position);
            }
        }
    }

    fn widgets_mut(&mut self) -> impl Iterator<Item = &mut Box<dyn TypedPluginWidget<M>>> {
        self.widgets
            .iter_mut()
            .filter_map(Option::as_mut)
            .chain(self.pinned.iter_mut())
    }
}

impl<M: Clone + 'static> PluginWidgetBank for TypedPluginWidgetBank<M> {
    fn handle_message_from_upstream(&mut self, msg: &track::FXParamValue) -> Vec<UpstreamOutcome> {
        let Some(msg) = (self.decode_feedback)(msg) else {
            return Vec::new();
        };

        self.widgets_mut()
            .map(|widget| widget.handle_typed_message(msg.clone()))
            .collect()
    }

    fn handle_scheduled_msg(&mut self, msg: SchedulableMsg) -> Vec<PluginWidgetOutcome> {
        self.widgets_mut()
            .filter_map(|widget| widget.handle_typed_scheduled_msg(msg))
            .collect()
    }

    fn handle_snapshot(&mut self, snapshot: &()) -> Vec<PluginWidgetOutcome> {
        self.widgets_mut()
            .filter_map(|widget| widget.handle_typed_snapshot(snapshot))
            .collect()
    }

    fn handle_shift_press(&mut self) -> Vec<PluginWidgetOutcome> {
        self.widgets_mut()
            .filter_map(|widget| widget.handle_shift_press())
            .collect()
    }

    fn handle_shift_release(&mut self) -> Vec<PluginWidgetOutcome> {
        self.widgets_mut()
            .filter_map(|widget| widget.handle_shift_release())
            .collect()
    }

    fn at_index(&mut self, index: usize) -> Option<&mut dyn PluginWidget> {
        if index >= self.hardware_widget_count {
            return None;
        }
        if index == self.hardware_widget_count - 1 {
            return self
                .pinned
                .as_mut()
                .map(|widget| widget.as_mut() as &mut dyn PluginWidget);
        }
        match self.widgets.get_mut(self.offset + index) {
            Some(Some(widget)) => Some(widget.as_mut()),
            _ => None,
        }
    }

    fn bank_next(&mut self) -> bool {
        let Some(next) = self.offset.checked_add(self.hardware_widget_count - 1) else {
            return false;
        };
        if next >= self.widgets.len() {
            return false;
        }
        self.offset = next;
        self.update_positions();
        true
    }

    fn bank_previous(&mut self) -> bool {
        if self.offset == 0 {
            return false;
        }
        self.offset = self.offset.saturating_sub(self.hardware_widget_count - 1);
        self.update_positions();
        true
    }

    fn offset(&self) -> usize {
        self.offset
    }

    fn hardware_widget_count(&self) -> usize {
        self.hardware_widget_count
    }

    fn ring_messages(&self) -> Vec<v1m::DownstreamMsg> {
        (0..self.hardware_widget_count)
            .map(|index| {
                let widget = if index == self.hardware_widget_count - 1 {
                    self.pinned.as_ref()
                } else {
                    self.widgets
                        .get(self.offset + index)
                        .and_then(Option::as_ref)
                };
                let mut ring =
                    widget
                        .and_then(|widget| widget.ring())
                        .unwrap_or(v1m::EncoderRingMsg {
                            idx: index as i32,
                            mode: v1m::EncoderRingMode::Point,
                            val: 0,
                        });
                ring.idx = index as i32;
                ring.into()
            })
            .collect()
    }

    fn len(&self) -> usize {
        self.widgets.len()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;
    use crate::modes::color::BLACK;
    use crate::modes::plugin_catalog::PluginCatalog;
    use crate::modes::widget::{Dirty, DownstreamOutcome};

    #[derive(Clone, Debug)]
    enum TestMsg {
        Feedback {
            value: f32,
            formatted: Option<String>,
        },
        Edit(f32),
    }

    fn decode_feedback(msg: &track::FXParamValue) -> Option<TestMsg> {
        (msg.param_index == 4).then(|| TestMsg::Feedback {
            value: msg.value,
            formatted: msg.formatted_value.clone(),
        })
    }

    fn encode_edit(msg: TestMsg) -> ParamEdit {
        match msg {
            TestMsg::Edit(value) => ParamEdit {
                param_index: 4,
                value,
            },
            TestMsg::Feedback { value, .. } => ParamEdit {
                param_index: 4,
                value,
            },
        }
    }

    struct MockWidget {
        messages: Rc<RefCell<Vec<Option<String>>>>,
        label: &'static str,
        ring: u8,
        shifted: bool,
    }

    impl WidgetDyn<TestMsg, ()> for MockWidget {
        fn handle_scheduled_msg(
            &mut self,
            _msg: SchedulableMsg,
        ) -> Option<DownstreamOutcome<TestMsg, ()>> {
            Some(
                DownstreamOutcome::default().downstream(
                    v1m::EncoderRingMsg {
                        idx: 123,
                        mode: v1m::EncoderRingMode::FromLeft,
                        val: self.ring,
                    }
                    .into(),
                ),
            )
        }

        fn handle_message_from_upstream(&mut self, msg: TestMsg) -> UpstreamOutcome {
            if let TestMsg::Feedback { formatted, .. } = msg {
                self.messages.borrow_mut().push(formatted);
            }
            UpstreamOutcome::default().dirty(Dirty::LINE1).downstream(
                v1m::EncoderRingMsg {
                    idx: 123,
                    mode: v1m::EncoderRingMode::FromLeft,
                    val: self.ring,
                }
                .into(),
            )
        }

        fn handle_snapshot(&mut self, _snapshot: &()) -> Option<DownstreamOutcome<TestMsg, ()>> {
            Some(
                DownstreamOutcome::default()
                    .dirty(Dirty::LINE2)
                    .snapshot(())
                    .downstream(
                        v1m::EncoderRingMsg {
                            idx: 123,
                            mode: v1m::EncoderRingMode::FromLeft,
                            val: self.ring,
                        }
                        .into(),
                    ),
            )
        }

        fn handle_encoder_click(&mut self) -> Option<DownstreamOutcome<TestMsg, ()>> {
            None
        }

        fn handle_encoder_turn(
            &mut self,
            _turn: EncoderTurn,
        ) -> Option<DownstreamOutcome<TestMsg, ()>> {
            Some(
                DownstreamOutcome::default()
                    .upstream(TestMsg::Edit(0.75))
                    .dirty(Dirty::LINE1)
                    .snapshot(())
                    .downstream(
                        v1m::EncoderRingMsg {
                            idx: 123,
                            mode: v1m::EncoderRingMode::FromLeft,
                            val: self.ring,
                        }
                        .into(),
                    ),
            )
        }

        fn handle_shift_press(&mut self) -> Option<DownstreamOutcome<TestMsg, ()>> {
            self.shifted = true;
            Some(DownstreamOutcome::default().dirty(Dirty::LINE1))
        }

        fn handle_shift_release(&mut self) -> Option<DownstreamOutcome<TestMsg, ()>> {
            self.shifted = false;
            Some(DownstreamOutcome::default().dirty(Dirty::LINE1))
        }

        fn line1_text(&self) -> String {
            if self.shifted {
                format!("{} shift", self.label)
            } else {
                self.label.to_owned()
            }
        }

        fn line2_text(&self) -> String {
            "line 2".to_owned()
        }

        fn color(&self) -> RgbColor {
            BLACK
        }
    }

    fn feedback(param_index: i32) -> track::FXParamValue {
        track::FXParamValue {
            track_guid: uuid::Uuid::nil(),
            fx_index: 0,
            param_index,
            value: 0.5,
            formatted_value: Some("half".to_owned()),
        }
    }

    fn test_bank(messages: Rc<RefCell<Vec<Option<String>>>>) -> TypedPluginWidgetBank<TestMsg> {
        let mut bank = TypedPluginWidgetBank::new(3, decode_feedback, encode_edit).unwrap();
        bank.push(MockWidget {
            messages: messages.clone(),
            label: "first",
            ring: 1,
            shifted: false,
        });
        bank.push(MockWidget {
            messages,
            label: "second",
            ring: 2,
            shifted: false,
        });
        bank
    }

    fn mock_widget(
        messages: &Rc<RefCell<Vec<Option<String>>>>,
        label: &'static str,
        ring: u8,
    ) -> MockWidget {
        MockWidget {
            messages: messages.clone(),
            label,
            ring,
            shifted: false,
        }
    }

    fn rings(messages: &[v1m::DownstreamMsg]) -> Vec<(i32, u8)> {
        messages
            .iter()
            .map(|message| match message {
                v1m::DownstreamMsg::EncoderRingLED(ring) => (ring.idx, ring.val),
                other => panic!("unexpected output: {other:?}"),
            })
            .collect()
    }

    #[test]
    fn banks_sparse_slots_across_layout_pages_and_pins_controls() {
        let messages = Rc::new(RefCell::new(Vec::new()));
        let mut bank = TypedPluginWidgetBank::new(4, decode_feedback, encode_edit).unwrap();
        bank.push(mock_widget(&messages, "a", 1));
        bank.push_empty();
        bank.push(mock_widget(&messages, "c", 3));
        bank.push(mock_widget(&messages, "d", 4));
        bank.push(mock_widget(&messages, "e", 5));
        bank.set_pinned(mock_widget(&messages, "pinned", 9))
            .unwrap();
        assert_eq!(
            bank.set_pinned(mock_widget(&messages, "duplicate", 0)),
            Err(BankError::PinnedWidgetAlreadySet)
        );

        assert_eq!(bank.len(), 5);
        assert_eq!(bank.hardware_widget_count(), 4);
        assert!(!bank.bank_previous());
        assert_eq!(bank.at_index(0).unwrap().line1_text(), "a");
        assert!(bank.at_index(1).is_none());
        assert_eq!(bank.at_index(2).unwrap().line1_text(), "c");
        assert_eq!(bank.at_index(3).unwrap().line1_text(), "pinned");
        assert!(bank.at_index(4).is_none());

        let outcomes = bank.handle_message_from_upstream(&feedback(4));
        assert_eq!(outcomes.len(), 5);
        assert_eq!(messages.borrow().len(), 5);
        assert_eq!(rings(&outcomes[0].downstream_msgs), vec![(0, 1)]);
        assert_eq!(rings(&outcomes[1].downstream_msgs), vec![(2, 3)]);
        assert!(outcomes[2].downstream_msgs.is_empty());
        assert!(outcomes[3].downstream_msgs.is_empty());
        assert_eq!(rings(&outcomes[4].downstream_msgs), vec![(3, 9)]);
        assert_eq!(
            rings(&bank.ring_messages()),
            vec![(0, 1), (1, 0), (2, 3), (3, 9)]
        );

        assert!(bank.bank_next());
        assert_eq!(bank.offset(), 3);
        assert_eq!(bank.at_index(0).unwrap().line1_text(), "d");
        assert_eq!(bank.at_index(1).unwrap().line1_text(), "e");
        assert!(bank.at_index(2).is_none());
        assert_eq!(bank.at_index(3).unwrap().line1_text(), "pinned");
        assert_eq!(
            rings(&bank.ring_messages()),
            vec![(0, 4), (1, 5), (2, 0), (3, 9)]
        );
        let turn = bank
            .at_index(0)
            .unwrap()
            .handle_encoder_turn(EncoderTurn::Inc { accel: 1 })
            .unwrap();
        assert_eq!(rings(&turn.downstream_msgs), vec![(0, 4)]);
        let snapshots = bank.handle_snapshot(&());
        assert_eq!(snapshots.len(), 5);
        assert!(snapshots[0].downstream_msgs.is_empty());
        assert_eq!(rings(&snapshots[2].downstream_msgs), vec![(0, 4)]);
        assert_eq!(rings(&snapshots[4].downstream_msgs), vec![(3, 9)]);

        let mut view = crate::modes::widget::WidgetViewBuilder::new().build();
        let commands = view.set_line1_ephemeral(
            crate::modes::widget::Disp::Normal,
            "temporary",
            std::time::Duration::from_secs(1),
        );
        let crate::modes::timer_scheduler::SchedulerCmd::Schedule { msg, .. } = commands[0] else {
            panic!("expected scheduled message");
        };
        let scheduled = bank.handle_scheduled_msg(msg);
        assert_eq!(scheduled.len(), 5);
        assert!(scheduled[0].downstream_msgs.is_empty());
        assert_eq!(rings(&scheduled[2].downstream_msgs), vec![(0, 4)]);
        assert_eq!(rings(&scheduled[4].downstream_msgs), vec![(3, 9)]);
        assert!(!bank.bank_next());
        let outcomes = bank.handle_message_from_upstream(&feedback(4));
        assert!(outcomes[0].downstream_msgs.is_empty());
        assert_eq!(rings(&outcomes[2].downstream_msgs), vec![(0, 4)]);
        assert!(bank.bank_previous());
        assert_eq!(bank.offset(), 0);
        assert_eq!(
            rings(&bank.ring_messages()),
            vec![(0, 1), (1, 0), (2, 3), (3, 9)]
        );
    }

    #[test]
    fn wider_hardware_shows_slots_from_multiple_layout_pages() {
        let messages = Rc::new(RefCell::new(Vec::new()));
        let mut bank = TypedPluginWidgetBank::new(6, decode_feedback, encode_edit).unwrap();
        for label in ["a", "b", "c", "d"] {
            bank.push(mock_widget(&messages, label, 0));
        }
        bank.set_pinned(mock_widget(&messages, "pinned", 0))
            .unwrap();
        assert_eq!(bank.at_index(2).unwrap().line1_text(), "c");
        assert_eq!(bank.at_index(3).unwrap().line1_text(), "d");
        assert!(bank.at_index(4).is_none());
        assert_eq!(bank.at_index(5).unwrap().line1_text(), "pinned");
        assert!(!bank.bank_next());
    }

    #[test]
    fn shift_is_synchronized_for_hidden_widgets_and_invalidates_rings() {
        let messages = Rc::new(RefCell::new(Vec::new()));
        let mut bank = TypedPluginWidgetBank::new(2, decode_feedback, encode_edit).unwrap();
        bank.push(mock_widget(&messages, "first", 1));
        bank.push(mock_widget(&messages, "second", 2));
        bank.set_pinned(mock_widget(&messages, "pinned", 9))
            .unwrap();
        bank.handle_message_from_upstream(&feedback(4));
        assert_eq!(bank.handle_shift_press().len(), 3);
        assert_eq!(rings(&bank.ring_messages()), vec![(0, 0), (1, 0)]);
        assert!(bank.bank_next());
        assert_eq!(bank.at_index(0).unwrap().line1_text(), "second shift");
        assert_eq!(bank.at_index(1).unwrap().line1_text(), "pinned shift");
        bank.handle_message_from_upstream(&feedback(4));
        assert_eq!(rings(&bank.ring_messages()), vec![(0, 2), (1, 9)]);
        assert_eq!(bank.handle_shift_release().len(), 3);
        assert_eq!(rings(&bank.ring_messages()), vec![(0, 0), (1, 0)]);
        assert!(bank.bank_previous());
        assert_eq!(bank.at_index(0).unwrap().line1_text(), "first");
    }

    #[test]
    fn requires_room_for_pinned_and_bankable_widgets() {
        assert!(matches!(
            TypedPluginWidgetBank::new(0, decode_feedback, encode_edit),
            Err(BankError::InvalidHardwareWidgetCount(0))
        ));
        assert!(matches!(
            TypedPluginWidgetBank::new(1, decode_feedback, encode_edit),
            Err(BankError::InvalidHardwareWidgetCount(1))
        ));
    }

    #[test]
    fn decodes_feedback_once_and_broadcasts_typed_message() {
        let messages = Rc::new(RefCell::new(Vec::new()));
        let mut bank = test_bank(messages.clone());

        let outcomes = bank.handle_message_from_upstream(&feedback(4));

        assert_eq!(outcomes.len(), 2);
        assert!(
            outcomes
                .iter()
                .all(|outcome| outcome.dirty.contains(Dirty::LINE1))
        );
        assert_eq!(
            &*messages.borrow(),
            &[Some("half".into()), Some("half".into())]
        );
        assert!(bank.handle_message_from_upstream(&feedback(5)).is_empty());
    }

    #[test]
    fn indexed_widget_maps_typed_edits_and_preserves_outcome_state() {
        let mut bank = test_bank(Rc::new(RefCell::new(Vec::new())));

        let outcome = bank
            .at_index(1)
            .unwrap()
            .handle_encoder_turn(EncoderTurn::Inc { accel: 1 })
            .unwrap();

        assert_eq!(
            outcome.upstream_msgs,
            vec![ParamEdit {
                param_index: 4,
                value: 0.75,
            }]
        );
        assert!(outcome.dirty.contains(Dirty::LINE1));
        assert_eq!(outcome.snapshot, Some(()));
        assert!(bank.at_index(2).is_none());
    }

    #[test]
    fn snapshot_broadcast_collects_widget_outcomes() {
        let mut bank = test_bank(Rc::new(RefCell::new(Vec::new())));

        let outcomes = bank.handle_snapshot(&());

        assert_eq!(outcomes.len(), 2);
        assert!(
            outcomes
                .iter()
                .all(|outcome| outcome.dirty.contains(Dirty::LINE2))
        );
    }

    #[test]
    fn parameter_edit_uses_a_current_nonnegative_fx_index() {
        let track_guid = uuid::Uuid::new_v4();
        let msg = ParamEdit {
            param_index: 4,
            value: 0.75,
        }
        .to_track_msg(track_guid, 3)
        .unwrap();

        assert!(matches!(
            msg,
            track::TrackMsg::FXParamValue(track::FXParamValue {
                track_guid: actual_track,
                fx_index: 3,
                param_index: 4,
                value: 0.75,
                formatted_value: None,
            }) if actual_track == track_guid
        ));
        assert!(matches!(
            ParamEdit {
                param_index: 4,
                value: 0.75,
            }
            .to_track_msg(track_guid, -1),
            Err(-1)
        ));
    }

    #[test]
    fn instance_router_filters_feedback_and_resolves_current_index() {
        let track_guid = uuid::Uuid::new_v4();
        let selected_fx = uuid::Uuid::new_v4();
        let other_fx = uuid::Uuid::new_v4();
        let mut catalog = PluginCatalog::new();
        catalog
            .update_plugin_state(selected_fx, "selected", 1)
            .unwrap();
        catalog.update_plugin_state(other_fx, "other", 0).unwrap();
        let feedback = feedback(4);
        let router = PluginInstanceRouter::new(track_guid, selected_fx, &catalog);

        assert!(router.feedback_for(&feedback).is_none());
        let selected_feedback = track::FXParamValue {
            track_guid,
            fx_index: 1,
            ..feedback.clone()
        };
        assert!(router.feedback_for(&selected_feedback).is_some());
        assert!(
            router
                .feedback_from_data_msg(&track::DataMsg::FXParamValue(selected_feedback.clone()))
                .is_some()
        );
        assert!(
            router
                .feedback_from_data_msg(&track::DataMsg::Name(track::Name {
                    track_guid,
                    name: "track".to_owned(),
                }))
                .is_none()
        );
        assert!(
            router
                .feedback_for(&track::FXParamValue {
                    track_guid: uuid::Uuid::new_v4(),
                    ..selected_feedback.clone()
                })
                .is_none()
        );
        assert!(
            router
                .feedback_for(&track::FXParamValue {
                    fx_index: 0,
                    ..selected_feedback.clone()
                })
                .is_none()
        );

        let edit = router
            .route_edit(ParamEdit {
                param_index: 4,
                value: 0.75,
            })
            .unwrap();
        assert!(matches!(
            edit,
            track::TrackMsg::FXParamValue(track::FXParamValue {
                track_guid: actual_track,
                fx_index: 1,
                param_index: 4,
                ..
            }) if actual_track == track_guid
        ));

        catalog.update_plugin_index(other_fx, 2).unwrap();
        let router = PluginInstanceRouter::new(track_guid, selected_fx, &catalog);
        assert!(matches!(
            router.route_edit(ParamEdit {
                param_index: 4,
                value: 0.75,
            }),
            Err(PluginRouteError::UnknownFxIndex(selected_fx))
        ));
    }
}

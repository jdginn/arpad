use crate::modes::color::RgbColor;
use crate::modes::plugin_catalog::PluginCatalog;
use crate::track;
use crate::widget::{DownstreamOutcome, EncoderTurn, SchedulableMsg, UpstreamOutcome, WidgetDyn};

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

pub type PluginWidgetOutcome = DownstreamOutcome<ParamEdit>;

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
pub trait PluginWidget {
    fn handle_encoder_click(&mut self, hw_idx: Option<usize>) -> Option<PluginWidgetOutcome>;
    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<PluginWidgetOutcome>;
    fn handle_shift_press(&mut self, hw_idx: Option<usize>) -> Option<PluginWidgetOutcome>;
    fn handle_shift_release(&mut self, hw_idx: Option<usize>) -> Option<PluginWidgetOutcome>;
    fn ring_msg(&self, hw_idx: usize) -> Option<PluginWidgetOutcome>;
    fn line1_text(&self) -> String;
    fn line2_text(&self) -> String;
    fn color(&self) -> RgbColor;
}

/// The plugin-specific implementation owns decoding and fans typed feedback out.
///
/// The caller must filter feedback by selected track and FX instance before forwarding it.
pub trait PluginWidgetBank {
    /// `hw_idx` maps a logical widget index to its current hardware index, if visible.
    /// Outcomes are returned in slot order for occupied slots only.
    fn handle_message_from_upstream(
        &mut self,
        msg: &track::FXParamValue,
        hw_idx: &dyn Fn(usize) -> Option<usize>,
    ) -> Vec<UpstreamOutcome>;
    fn handle_scheduled_msg(&mut self, msg: SchedulableMsg) -> Vec<PluginWidgetOutcome>;
    /// Returns the widget in a slot, or `None` if the slot is empty or out of range.
    fn at_index(&mut self, index: usize) -> Option<&mut dyn PluginWidget>;
    /// Number of slots, including empty slots.
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

trait TypedPluginWidget<M>: PluginWidget {
    fn handle_typed_message(&mut self, msg: M, hw_idx: Option<usize>) -> UpstreamOutcome;
    fn handle_typed_scheduled_msg(&mut self, msg: SchedulableMsg) -> Option<PluginWidgetOutcome>;
}

struct TypedPluginWidgetAdapter<M> {
    widget: Box<dyn WidgetDyn<M>>,
    encode_edit: fn(M) -> ParamEdit,
}

impl<M> TypedPluginWidgetAdapter<M> {
    fn map_outcome(&self, outcome: DownstreamOutcome<M>) -> PluginWidgetOutcome {
        DownstreamOutcome {
            upstream_msgs: outcome
                .upstream_msgs
                .into_iter()
                .map(self.encode_edit)
                .collect(),
            downstream_msgs: outcome.downstream_msgs,
            scheduled_msgs: outcome.scheduled_msgs,
            dirty: outcome.dirty,
        }
    }
}

impl<M: 'static> PluginWidget for TypedPluginWidgetAdapter<M> {
    fn handle_encoder_click(&mut self, hw_idx: Option<usize>) -> Option<PluginWidgetOutcome> {
        let outcome = self.widget.handle_encoder_click(hw_idx)?;
        Some(self.map_outcome(outcome))
    }

    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<PluginWidgetOutcome> {
        let outcome = self.widget.handle_encoder_turn(turn)?;
        Some(self.map_outcome(outcome))
    }

    fn handle_shift_press(&mut self, hw_idx: Option<usize>) -> Option<PluginWidgetOutcome> {
        let outcome = self.widget.handle_shift_press(hw_idx)?;
        Some(self.map_outcome(outcome))
    }

    fn handle_shift_release(&mut self, hw_idx: Option<usize>) -> Option<PluginWidgetOutcome> {
        let outcome = self.widget.handle_shift_release(hw_idx)?;
        Some(self.map_outcome(outcome))
    }

    fn ring_msg(&self, hw_idx: usize) -> Option<PluginWidgetOutcome> {
        self.widget
            .ring_msg(hw_idx)
            .map(|outcome| self.map_outcome(outcome))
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
    fn handle_typed_message(&mut self, msg: M, hw_idx: Option<usize>) -> UpstreamOutcome {
        self.widget.handle_message_from_upstream(msg, hw_idx)
    }

    fn handle_typed_scheduled_msg(&mut self, msg: SchedulableMsg) -> Option<PluginWidgetOutcome> {
        let outcome = self.widget.handle_scheduled_msg(msg)?;
        Some(self.map_outcome(outcome))
    }
}

/// A widget bank for one plugin's concrete message type.
///
/// Generated plugin code will provide the feedback decoder and typed-parameter encoder, and add
/// its heterogeneous widgets through `push`, leaving empty slots with `skip`.
pub struct TypedPluginWidgetBank<M> {
    decode_feedback: fn(&track::FXParamValue) -> Option<M>,
    encode_edit: fn(M) -> ParamEdit,
    widgets: Vec<Option<Box<dyn TypedPluginWidget<M>>>>,
}

impl<M: Clone + 'static> TypedPluginWidgetBank<M> {
    pub fn new(
        decode_feedback: fn(&track::FXParamValue) -> Option<M>,
        encode_edit: fn(M) -> ParamEdit,
    ) -> Self {
        Self {
            decode_feedback,
            encode_edit,
            widgets: Vec::new(),
        }
    }

    pub fn push<W>(&mut self, widget: W)
    where
        W: WidgetDyn<M> + 'static,
    {
        self.widgets.push(Some(Box::new(TypedPluginWidgetAdapter {
            widget: Box::new(widget),
            encode_edit: self.encode_edit,
        })));
    }

    /// Add an empty slot without constructing a widget.
    pub fn skip(&mut self) {
        self.widgets.push(None);
    }
}

impl<M: Clone + 'static> PluginWidgetBank for TypedPluginWidgetBank<M> {
    fn handle_message_from_upstream(
        &mut self,
        msg: &track::FXParamValue,
        hw_idx: &dyn Fn(usize) -> Option<usize>,
    ) -> Vec<UpstreamOutcome> {
        let Some(msg) = (self.decode_feedback)(msg) else {
            return Vec::new();
        };

        self.widgets
            .iter_mut()
            .enumerate()
            .filter_map(|(index, widget)| {
                widget
                    .as_mut()
                    .map(|widget| widget.handle_typed_message(msg.clone(), hw_idx(index)))
            })
            .collect()
    }

    fn handle_scheduled_msg(&mut self, msg: SchedulableMsg) -> Vec<PluginWidgetOutcome> {
        self.widgets
            .iter_mut()
            .filter_map(|widget| widget.as_mut()?.handle_typed_scheduled_msg(msg))
            .collect()
    }

    fn at_index(&mut self, index: usize) -> Option<&mut dyn PluginWidget> {
        match self.widgets.get_mut(index).and_then(Option::as_mut) {
            Some(widget) => Some(widget.as_mut()),
            None => None,
        }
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
    use crate::widget::{self, Dirty, DownstreamOutcome};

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
    }

    impl WidgetDyn<TestMsg> for MockWidget {
        fn handle_scheduled_msg(
            &mut self,
            _msg: SchedulableMsg,
        ) -> Option<DownstreamOutcome<TestMsg>> {
            None
        }

        fn handle_message_from_upstream(
            &mut self,
            msg: TestMsg,
            hw_idx: Option<usize>,
        ) -> UpstreamOutcome {
            if let TestMsg::Feedback { formatted, .. } = msg {
                self.messages.borrow_mut().push(formatted);
            }
            let outcome = UpstreamOutcome::default().dirty(Dirty::LINE1);
            match hw_idx {
                Some(idx) => outcome.downstream(widget::encoder_ring_msg(
                    idx,
                    0.5,
                    crate::midi::v1m::EncoderRingMode::FromLeft,
                )),
                None => outcome,
            }
        }

        fn handle_encoder_click(
            &mut self,
            _hw_idx: Option<usize>,
        ) -> Option<DownstreamOutcome<TestMsg>> {
            None
        }

        fn handle_encoder_turn(
            &mut self,
            _turn: EncoderTurn,
        ) -> Option<DownstreamOutcome<TestMsg>> {
            Some(
                DownstreamOutcome::default()
                    .upstream(TestMsg::Edit(0.75))
                    .dirty(Dirty::LINE1),
            )
        }

        fn handle_shift_press(
            &mut self,
            _hw_idx: Option<usize>,
        ) -> Option<DownstreamOutcome<TestMsg>> {
            None
        }

        fn handle_shift_release(
            &mut self,
            _hw_idx: Option<usize>,
        ) -> Option<DownstreamOutcome<TestMsg>> {
            None
        }

        fn line1_text(&self) -> String {
            "line 1".to_owned()
        }

        fn line2_text(&self) -> String {
            "line 2".to_owned()
        }

        fn color(&self) -> RgbColor {
            BLACK
        }

        fn ring_msg(&self, _hw_idx: usize) -> Option<DownstreamOutcome<TestMsg>> {
            // TODO
            None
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
        let mut bank = TypedPluginWidgetBank::new(decode_feedback, encode_edit);
        bank.push(MockWidget {
            messages: messages.clone(),
        });
        bank.push(MockWidget { messages });
        bank
    }

    #[test]
    fn decodes_feedback_once_and_broadcasts_typed_message() {
        let messages = Rc::new(RefCell::new(Vec::new()));
        let mut bank = test_bank(messages.clone());

        let outcomes = bank.handle_message_from_upstream(&feedback(4), &Some);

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
        assert!(
            bank.handle_message_from_upstream(&feedback(5), &Some)
                .is_empty()
        );
    }

    #[test]
    fn feedback_uses_current_mapping_and_still_reaches_hidden_widgets() {
        let messages = Rc::new(RefCell::new(Vec::new()));
        let mut bank = test_bank(messages.clone());
        let outcomes = bank.handle_message_from_upstream(&feedback(4), &|slot| match slot {
            0 => Some(6),
            _ => None,
        });
        assert!(matches!(
            outcomes[0].downstream_msgs.as_slice(),
            [crate::midi::v1m::DownstreamMsg::EncoderRingLED(msg)] if msg.idx == 6
        ));
        assert!(outcomes[1].downstream_msgs.is_empty());
        assert_eq!(messages.borrow().len(), 2);

        let outcomes = bank.handle_message_from_upstream(&feedback(4), &|slot| match slot {
            1 => Some(1),
            _ => None,
        });
        assert!(outcomes[0].downstream_msgs.is_empty());
        assert!(matches!(
            outcomes[1].downstream_msgs.as_slice(),
            [crate::midi::v1m::DownstreamMsg::EncoderRingLED(msg)] if msg.idx == 1
        ));
    }

    #[test]
    fn skipped_slots_preserve_indices_for_lookup_and_feedback() {
        let messages = Rc::new(RefCell::new(Vec::new()));
        let mut bank = TypedPluginWidgetBank::new(decode_feedback, encode_edit);
        bank.skip();
        bank.push(MockWidget {
            messages: messages.clone(),
        });
        bank.skip();
        bank.push(MockWidget {
            messages: messages.clone(),
        });
        bank.skip();

        assert_eq!(bank.len(), 5);
        assert!(bank.at_index(0).is_none());
        assert!(bank.at_index(1).is_some());
        assert!(bank.at_index(2).is_none());
        assert!(bank.at_index(3).is_some());
        assert!(bank.at_index(4).is_none());
        assert!(bank.at_index(5).is_none());

        let mapped_slots = RefCell::new(Vec::new());
        let outcomes = bank.handle_message_from_upstream(&feedback(4), &|slot| {
            mapped_slots.borrow_mut().push(slot);
            Some(slot + 4)
        });
        assert_eq!(*mapped_slots.borrow(), [1, 3]);
        assert_eq!(messages.borrow().len(), 2);
        assert_eq!(outcomes.len(), 2);
        for (outcome, expected_idx) in outcomes.iter().zip([5, 7]) {
            assert!(matches!(
                outcome.downstream_msgs.as_slice(),
                [crate::midi::v1m::DownstreamMsg::EncoderRingLED(msg)] if msg.idx == expected_idx
            ));
        }

        let mut empty = TypedPluginWidgetBank::new(decode_feedback, encode_edit);
        empty.skip();
        assert_eq!(empty.len(), 1);
        assert!(!empty.is_empty());
        assert!(empty.at_index(0).is_none());
        assert!(
            empty
                .handle_message_from_upstream(&feedback(4), &|_| {
                    panic!("empty slots must not be mapped")
                })
                .is_empty()
        );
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
        assert!(bank.at_index(2).is_none());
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

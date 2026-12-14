use super::*;
use crate::modes::bound_param::{BoundParam, TryExtractImpl};
use widget_macros::upstream_bindings;

#[derive(Clone, Debug)]
enum Param {
    Ratio(f32),
    Release(f32),
    Shift(f32),
    Other(f32),
}

#[derive(Clone, Debug)]
enum OtherParam {
    Level(f32),
    Unused,
}

#[derive(Clone, Debug)]
enum Message {
    Param(BoundParam<Param>),
    Other(BoundParam<OtherParam>),
    Custom,
}

impl TryExtractImpl<Param> for Message {
    fn try_extract_impl(&self) -> Option<BoundParam<Param>> {
        match self {
            Self::Param(param) => Some(param.clone()),
            Self::Other(_) | Self::Custom => None,
        }
    }
}

impl TryExtractImpl<OtherParam> for Message {
    fn try_extract_impl(&self) -> Option<BoundParam<OtherParam>> {
        match self {
            Self::Other(param) => Some(param.clone()),
            Self::Param(_) | Self::Custom => None,
        }
    }
}

struct TestWidget {
    hw_idx: usize,
    ratio: f32,
    release: f32,
    shift: f32,
    level: f32,
    hook_calls: usize,
}

impl Widget for TestWidget {
    type UpstreamMsg = Message;
    type Snapshot = ();

    fn new(hw_idx: usize) -> (Self, WidgetView) {
        (
            Self {
                hw_idx,
                ratio: 0.0,
                release: 0.0,
                shift: 0.0,
                level: 0.0,
                hook_calls: 0,
            },
            WidgetViewBuilder::new()
                .starting_layer(Layer::Normal)
                .line1_normal("normal label")
                .line2_normal("normal persistent")
                .line1_shift("shift label")
                .line2_shift("shift persistent")
                .build(),
        )
    }

    upstream_bindings! {
        ring_index: hw_idx,
        state {
            Param::Ratio => ratio,
            Param::Release => release,
            Param::Shift => shift,
            OtherParam::Level => level,
        }
        normal {
            ring => Param::Ratio,
            line1 => Param::Ratio,
            line2 => Param::Ratio { duration: Duration::from_secs(3) },
            line2 => Param::Release,
            line1 => Param::Other { raw: true },
        }
        shift {
            ring => Param::Shift { mode: FromCenter },
            line1 => Param::Ratio,
            line1 => Param::Shift,
            line2 => Param::Shift { raw: true },
            line2 => OtherParam::Level,
        }
        normal_pressed {
            ring => Param::Release { mode: Point },
        }
    }

    fn handle_unbound_upstream(
        &mut self,
        _view: &mut WidgetView,
        msg: &Message,
        outcome: UpstreamOutcome,
    ) -> UpstreamOutcome {
        self.hook_calls += 1;
        if matches!(
            msg,
            Message::Custom
                | Message::Param(BoundParam {
                    raw: Param::Ratio(_),
                    ..
                })
        ) {
            outcome.dirty(Dirty::COLOR)
        } else {
            outcome
        }
    }
}

fn message(param: Param, formatted: Option<&str>) -> Message {
    Message::Param(BoundParam::with_formatted(
        param,
        formatted.map(str::to_owned),
    ))
}

fn ring(outcome: &UpstreamOutcome) -> Option<v1m::EncoderRingMsg> {
    match outcome.downstream_msgs.as_slice() {
        [v1m::DownstreamMsg::EncoderRingLED(msg)] => Some(*msg),
        [] => None,
        other => panic!("unexpected downstream messages: {other:?}"),
    }
}

#[test]
fn formatted_routes_update_multiple_displays_and_raw_state() {
    let (mut widget, mut view) = TestWidget::new(4);
    let outcome =
        widget.handle_message_from_upstream(&mut view, message(Param::Ratio(0.7), Some("7:1")));
    assert_eq!(widget.ratio, 0.7);
    assert_eq!(widget.hook_calls, 1);
    assert_eq!(view.line1_text(), "7:1");
    assert_eq!(view.line2_text(), "7:1");
    assert!(outcome.dirty.contains(Dirty::LINE1 | Dirty::LINE2));
    assert!(outcome.dirty.contains(Dirty::COLOR));
    assert_eq!(outcome.scheduled_msgs.len(), 3);
    assert!(matches!(
        outcome.scheduled_msgs[0],
        SchedulerCmd::Schedule { delay, .. } if delay == Duration::from_secs(2)
    ));
    assert!(matches!(
        outcome.scheduled_msgs[1],
        SchedulerCmd::Schedule { delay, .. } if delay == Duration::from_secs(3)
    ));
    let ring_msg = ring(&outcome).unwrap();
    assert_eq!(ring_msg.idx, 4);
    assert!(matches!(ring_msg.mode, v1m::EncoderRingMode::FromLeft));
    view.set_active_layer(Layer::Shift);
    assert_eq!(view.line1_text(), "7:1");

    let (_, mut no_format_view) = TestWidget::new(0);
    let outcome =
        widget.handle_message_from_upstream(&mut no_format_view, message(Param::Ratio(0.2), None));
    assert_eq!(widget.ratio, 0.2);
    assert_eq!(no_format_view.line1_text(), "normal label");
    assert_eq!(no_format_view.line2_text(), "normal persistent");
    assert!(outcome.scheduled_msgs.is_empty());
    assert!(ring(&outcome).is_some());
}

#[test]
fn ephemeral_restore_preserves_persistent_labels() {
    let (mut widget, mut view) = TestWidget::new(0);
    let outcome = widget
        .handle_message_from_upstream(&mut view, message(Param::Ratio(0.7), Some("temporary")));
    for cmd in outcome.scheduled_msgs {
        if let SchedulerCmd::Schedule { msg, .. } = cmd {
            widget.handle_scheduled_msg(&mut view, msg);
        }
    }
    assert_eq!(view.line1_text(), "normal label");
    assert_eq!(view.line2_text(), "normal persistent");
    view.set_active_layer(Layer::Shift);
    assert_eq!(view.line1_text(), "shift label");
}

#[test]
fn persistent_text_replaces_ephemeral_and_raw_does_not_require_formatting() {
    let (mut widget, mut view) = TestWidget::new(0);
    widget.handle_message_from_upstream(&mut view, message(Param::Ratio(0.7), Some("temporary")));
    let outcome = widget
        .handle_message_from_upstream(&mut view, message(Param::Release(0.4), Some("persistent")));
    assert_eq!(widget.release, 0.4);
    assert_eq!(view.line2_text(), "persistent");
    assert!(matches!(
        outcome.scheduled_msgs.as_slice(),
        [SchedulerCmd::Cancel { .. }]
    ));
    widget.handle_message_from_upstream(&mut view, message(Param::Other(0.25), None));
    assert_eq!(view.line1_text(), "0.25");
    view.set_active_layer(Layer::Shift);
    widget.handle_message_from_upstream(&mut view, message(Param::Shift(-0.5), None));
    assert_eq!(view.line1_text(), "temporary");
    assert_eq!(view.line2_text(), "-0.5");
}

#[test]
fn ring_respects_active_layer_and_pressed_overrides() {
    let (mut widget, mut view) = TestWidget::new(3);
    let outcome = widget.handle_message_from_upstream(&mut view, message(Param::Shift(0.5), None));
    assert!(ring(&outcome).is_none());
    view.press_state = PressState::Pressed;
    assert!(
        ring(&widget.handle_message_from_upstream(&mut view, message(Param::Ratio(0.5), None)))
            .is_none()
    );
    let output = widget.handle_message_from_upstream(&mut view, message(Param::Release(0.5), None));
    assert!(matches!(
        ring(&output).unwrap().mode,
        v1m::EncoderRingMode::Point
    ));
    view.set_active_layer(Layer::Shift);
    let output = widget.handle_message_from_upstream(&mut view, message(Param::Shift(0.5), None));
    assert!(matches!(
        ring(&output).unwrap().mode,
        v1m::EncoderRingMode::FromCenter
    ));
    view.set_active_layer(Layer::Disabled);
    assert!(
        ring(&widget.handle_message_from_upstream(&mut view, message(Param::Shift(0.5), None)))
            .is_none()
    );
}

#[test]
fn custom_hook_receives_unknown_and_recognized_messages() {
    let (mut widget, mut view) = TestWidget::new(0);
    let outcome = widget.handle_message_from_upstream(&mut view, Message::Custom);
    assert!(outcome.dirty.contains(Dirty::COLOR));
    assert_eq!(widget.hook_calls, 1);
    widget.handle_message_from_upstream(&mut view, message(Param::Ratio(0.5), None));
    assert_eq!(widget.hook_calls, 2);
    assert_eq!(widget.ratio, 0.5);
}

#[test]
fn routes_from_multiple_bound_param_types() {
    let (mut widget, mut view) = TestWidget::new(0);
    view.set_active_layer(Layer::Shift);
    widget.handle_message_from_upstream(
        &mut view,
        Message::Other(BoundParam::with_formatted(
            OtherParam::Level(0.25),
            Some("level".into()),
        )),
    );
    assert_eq!(widget.level, 0.25);
    assert_eq!(view.line2_text(), "level");
    let outcome = widget.handle_message_from_upstream(
        &mut view,
        Message::Other(BoundParam::raw_only(OtherParam::Unused)),
    );
    assert!(outcome.downstream_msgs.is_empty());
    assert_eq!(view.line2_text(), "level");
}

#[test]
fn compressor_widget_turns_from_upstream_state() {
    use crate::modes::reaper_channel_strip_router::{ChannelStripMsg, CompMsg};
    use crate::modes::reaper_channel_strip_widgets::CompRatWidget;

    let (mut widget, mut view) = CompRatWidget::new(1);
    view.set_active_layer(Layer::Normal);
    let outcome = widget.handle_message_from_upstream(
        &mut view,
        ChannelStripMsg::Comp(BoundParam::with_formatted(
            CompMsg::CompRatio(0.7),
            Some("7:1".to_owned()),
        )),
    );
    assert_eq!(view.line1_text(), "7:1");
    assert!(ring(&outcome).is_some());
    let turn = widget
        .handle_encoder_turn_normal(&mut view, EncoderTurn::Inc { accel: 1 })
        .unwrap();
    assert!(matches!(
        turn.upstream_msgs.as_slice(),
        [ChannelStripMsg::Comp(BoundParam { raw: CompMsg::CompRatio(value), .. })]
            if (*value - 0.71).abs() < 0.00001
    ));
}

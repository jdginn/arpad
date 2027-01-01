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
    ratio: f32,
    release: f32,
    shift: f32,
    level: f32,
    hook_calls: usize,
}

impl Widget for TestWidget {
    type UpstreamMsg = Message;

    fn new() -> (Self, WidgetView) {
        (
            Self {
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
        shift_pressed {
            ring => Param::Other { mode: Width },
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

#[test]
fn pressed_display_overrides_fall_back_per_layer_and_redraw_on_press() {
    use crate::modes::color::{DARK_BLUE, RED};

    let (widget, mut view) = TestWidget::new();
    view.set_color(Layer::Normal, RED);
    view.set_line1_pressed(Layer::Normal, "pressed");
    view.set_line2_pressed(Layer::Shift, "shift pressed");
    view.set_color_pressed(Layer::Normal, DARK_BLUE);
    let mut widget = WidgetBase::from((widget, view));

    let press = widget.handle_encoder_click(None).unwrap();
    assert!(
        press
            .dirty
            .contains(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
    );
    assert_eq!(widget.line1_text(), "pressed");
    assert_eq!(widget.line2_text(), "normal persistent");
    assert_eq!(widget.color().blue, DARK_BLUE.blue);

    widget.handle_shift_press(None);
    assert_eq!(widget.line1_text(), "shift label");
    assert_eq!(widget.line2_text(), "shift pressed");
    widget.handle_shift_release(None);
    assert_eq!(widget.line1_text(), "pressed");

    let release = widget.handle_encoder_click(None).unwrap();
    assert!(
        release
            .dirty
            .contains(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR)
    );
    assert_eq!(widget.line1_text(), "normal label");
    assert_eq!(widget.color().red, RED.red);

    widget.view.press_state = PressState::Pressed;
    widget.view.set_active_layer(Layer::Disabled);
    assert_eq!(widget.line1_text(), "");
}

#[test]
fn pressed_overlays_restore_independently_of_unpressed_overlays() {
    use crate::modes::color::{RED, WHITE};

    let (mut widget, mut view) = TestWidget::new();
    let duration = Duration::from_secs(2);
    view.set_line1_pressed(Layer::Normal, "pressed");
    view.set_color_pressed(Layer::Normal, RED);
    let normal = view.set_line1_ephemeral(
        Layer::Normal,
        PressState::NotPressed,
        "normal temp",
        duration,
    );
    let pressed =
        view.set_line1_ephemeral(Layer::Normal, PressState::Pressed, "pressed temp", duration);
    let color = view.set_color_pressed_ephemeral(Layer::Normal, WHITE, duration);
    let key = |commands: &[SchedulerCmd<SchedulableMsg, TimerKey>]| match commands[0] {
        SchedulerCmd::Schedule { key, .. } => key,
        _ => panic!("expected schedule"),
    };
    assert_ne!(key(&normal), key(&pressed));
    view.press_state = PressState::Pressed;
    assert_eq!(view.line1_text(), "pressed temp");
    assert_eq!(view.color().blue, WHITE.blue);
    for commands in [pressed, color] {
        if let SchedulerCmd::Schedule { msg, .. } = commands[0] {
            widget.handle_scheduled_msg(&mut view, msg);
        }
    }
    assert_eq!(view.line1_text(), "pressed");
    assert_eq!(view.color().red, RED.red);
    view.press_state = PressState::NotPressed;
    assert_eq!(view.line1_text(), "normal temp");
    if let SchedulerCmd::Schedule { msg, .. } = normal[0] {
        widget.handle_scheduled_msg(&mut view, msg);
    }
    assert_eq!(view.line1_text(), "normal label");
}

#[test]
fn pressed_upstream_text_replaces_only_its_own_overlay() {
    let (mut widget, mut view) = TestWidget::new();
    let duration = Duration::from_secs(2);
    view.set_active_layer(Layer::Shift);
    view.press_state = PressState::Pressed;
    let original = view.set_line2_ephemeral(
        Layer::Shift,
        PressState::NotPressed,
        "unpressed temporary",
        duration,
    );
    let outcome = view.apply_upstream_text(
        UpstreamOutcome::default(),
        DisplayElement::Line2ShiftPressed,
        "pressed temporary",
        Some(duration),
    );
    assert_eq!(view.line2_text(), "pressed temporary");
    let pressed_key = match outcome.scheduled_msgs[0] {
        SchedulerCmd::Schedule { key, .. } => key,
        _ => panic!("expected schedule"),
    };
    let outcome = view.apply_upstream_text(
        UpstreamOutcome::default(),
        DisplayElement::Line2ShiftPressed,
        "pressed persistent",
        None,
    );
    assert!(
        matches!(outcome.scheduled_msgs[0], SchedulerCmd::Cancel { key } if key == pressed_key)
    );
    assert_eq!(view.line2_text(), "pressed persistent");
    view.press_state = PressState::NotPressed;
    assert_eq!(view.line2_text(), "unpressed temporary");
    if let SchedulerCmd::Schedule { msg, .. } = original[0] {
        widget.handle_scheduled_msg(&mut view, msg);
    }
    assert_eq!(view.line2_text(), "shift persistent");
}

#[test]
#[should_panic(expected = "pressed display is not supported on disabled layers")]
fn pressed_display_rejects_disabled_layers() {
    WidgetView::new().set_color_pressed(Layer::DisabledShift, BLACK);
}

#[test]
fn ring_updates_select_pressed_override_or_unpressed_fallback() {
    let (_, mut view) = TestWidget::new();
    let normal = EncoderRing {
        value: 0.25,
        mode: v1m::EncoderRingMode::FromLeft,
    };
    let pressed = EncoderRing {
        value: 0.75,
        mode: v1m::EncoderRingMode::Point,
    };
    let output = |view: &WidgetView| match view.ring_msg(5) {
        v1m::DownstreamMsg::EncoderRingLED(msg) => msg,
        other => panic!("unexpected message: {other:?}"),
    };

    assert!(view.set_ring(Layer::Normal, PressState::NotPressed, normal));
    assert!(!view.set_ring(Layer::Shift, PressState::Pressed, pressed));
    assert_eq!(output(&view).idx, 5);
    assert!(matches!(output(&view).mode, v1m::EncoderRingMode::FromLeft));
    view.press_state = PressState::Pressed;
    assert!(view.set_ring(Layer::Normal, PressState::NotPressed, normal));
    assert!(matches!(output(&view).mode, v1m::EncoderRingMode::FromLeft));
    assert!(view.set_ring(Layer::Normal, PressState::Pressed, pressed));
    assert!(!view.set_ring(Layer::Normal, PressState::NotPressed, normal));
    assert!(matches!(output(&view).mode, v1m::EncoderRingMode::Point));
    assert_eq!(output(&view).val, v1m::map_to_encoder_ring_from_left(0.75));
    view.set_active_layer(Layer::Shift);
    assert!(matches!(output(&view).mode, v1m::EncoderRingMode::Point));
    assert!(!view.set_ring(Layer::Shift, PressState::NotPressed, normal));
    view.press_state = PressState::NotPressed;
    assert!(!view.set_ring(Layer::Shift, PressState::Pressed, pressed));
    assert!(matches!(output(&view).mode, v1m::EncoderRingMode::FromLeft));
    view.set_active_layer(Layer::Disabled);
    assert!(!view.set_ring(Layer::Disabled, PressState::NotPressed, pressed));
    assert_eq!(output(&view).val, 0);
    view.set_active_layer(Layer::DisabledShift);
    assert!(!view.set_ring(Layer::DisabledShift, PressState::NotPressed, pressed));
    assert_eq!(output(&view).val, 0);
}

#[test]
#[should_panic(expected = "pressed display is not supported on disabled layers")]
fn pressed_ring_rejects_disabled_layers() {
    WidgetView::new().set_ring(Layer::Disabled, PressState::Pressed, EncoderRing::default());
}

#[test]
fn formatted_updates_target_each_line_and_press_state_without_changing_labels() {
    let targets = [
        (
            DisplayElement::Line1Normal,
            Layer::Normal,
            PressState::NotPressed,
            true,
        ),
        (
            DisplayElement::Line2Normal,
            Layer::Normal,
            PressState::NotPressed,
            false,
        ),
        (
            DisplayElement::Line1Shift,
            Layer::Shift,
            PressState::NotPressed,
            true,
        ),
        (
            DisplayElement::Line2Shift,
            Layer::Shift,
            PressState::NotPressed,
            false,
        ),
        (
            DisplayElement::Line1NormalPressed,
            Layer::Normal,
            PressState::Pressed,
            true,
        ),
        (
            DisplayElement::Line2NormalPressed,
            Layer::Normal,
            PressState::Pressed,
            false,
        ),
        (
            DisplayElement::Line1ShiftPressed,
            Layer::Shift,
            PressState::Pressed,
            true,
        ),
        (
            DisplayElement::Line2ShiftPressed,
            Layer::Shift,
            PressState::Pressed,
            false,
        ),
    ];
    for (element, layer, press, line1) in targets {
        let (mut widget, mut view) = TestWidget::new();
        view.set_active_layer(layer);
        view.press_state = press;
        let before = if line1 {
            view.line1_text()
        } else {
            view.line2_text()
        };
        let param = BoundParam::with_formatted(Param::Ratio(0.1), Some("temporary".to_owned()));
        let outcome = view.maybe_apply_formatted(
            UpstreamOutcome::default().dirty(Dirty::COLOR),
            &param,
            element,
            Duration::from_secs(2),
        );
        assert!(
            outcome
                .dirty
                .contains(if line1 { Dirty::LINE1 } else { Dirty::LINE2 })
        );
        assert!(outcome.dirty.contains(Dirty::COLOR));
        assert_eq!(
            if line1 {
                view.line1_text()
            } else {
                view.line2_text()
            },
            "temporary"
        );
        match outcome.scheduled_msgs.as_slice() {
            [SchedulerCmd::Schedule { msg, .. }] => {
                widget.handle_scheduled_msg(&mut view, *msg);
            }
            other => panic!("unexpected scheduled commands: {other:?}"),
        }
        assert_eq!(
            if line1 {
                view.line1_text()
            } else {
                view.line2_text()
            },
            before
        );
    }

    let (_, mut view) = TestWidget::new();
    let param = BoundParam::raw_only(Param::Ratio(0.1));
    let outcome = view.maybe_apply_formatted(
        UpstreamOutcome::default().dirty(Dirty::COLOR),
        &param,
        DisplayElement::Line1NormalPressed,
        Duration::from_secs(2),
    );
    assert!(outcome.dirty.contains(Dirty::COLOR));
    assert!(!outcome.dirty.contains(Dirty::LINE1));
    assert!(outcome.scheduled_msgs.is_empty());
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
    let (mut widget, mut view) = TestWidget::new();
    let outcome = widget.handle_message_from_upstream(
        &mut view,
        Some(4),
        message(Param::Ratio(0.7), Some("7:1")),
    );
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

    let (_, mut no_format_view) = TestWidget::new();
    let outcome = widget.handle_message_from_upstream(
        &mut no_format_view,
        Some(4),
        message(Param::Ratio(0.2), None),
    );
    assert_eq!(widget.ratio, 0.2);
    assert_eq!(no_format_view.line1_text(), "normal label");
    assert_eq!(no_format_view.line2_text(), "normal persistent");
    assert!(outcome.scheduled_msgs.is_empty());
    assert!(ring(&outcome).is_some());
}

#[test]
fn ephemeral_restore_preserves_persistent_labels() {
    let (mut widget, mut view) = TestWidget::new();
    let outcome = widget.handle_message_from_upstream(
        &mut view,
        Some(4),
        message(Param::Ratio(0.7), Some("temporary")),
    );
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
    let (mut widget, mut view) = TestWidget::new();
    widget.handle_message_from_upstream(
        &mut view,
        Some(4),
        message(Param::Ratio(0.7), Some("temporary")),
    );
    let outcome = widget.handle_message_from_upstream(
        &mut view,
        Some(4),
        message(Param::Release(0.4), Some("persistent")),
    );
    assert_eq!(widget.release, 0.4);
    assert_eq!(view.line2_text(), "persistent");
    assert!(matches!(
        outcome.scheduled_msgs.as_slice(),
        [SchedulerCmd::Cancel { .. }]
    ));
    widget.handle_message_from_upstream(&mut view, Some(4), message(Param::Other(0.25), None));
    assert_eq!(view.line1_text(), "0.25");
    view.set_active_layer(Layer::Shift);
    widget.handle_message_from_upstream(&mut view, Some(4), message(Param::Shift(-0.5), None));
    assert_eq!(view.line1_text(), "temporary");
    assert_eq!(view.line2_text(), "-0.5");
}

#[test]
fn ring_respects_active_layer_and_pressed_overrides() {
    let (mut widget, mut view) = TestWidget::new();
    let outcome =
        widget.handle_message_from_upstream(&mut view, Some(4), message(Param::Shift(0.5), None));
    assert!(ring(&outcome).is_none());
    view.press_state = PressState::Pressed;
    assert!(
        ring(&widget.handle_message_from_upstream(
            &mut view,
            Some(4),
            message(Param::Ratio(0.5), None)
        ))
        .is_some()
    );
    let output =
        widget.handle_message_from_upstream(&mut view, Some(4), message(Param::Release(0.5), None));
    assert!(matches!(
        ring(&output).unwrap().mode,
        v1m::EncoderRingMode::Point
    ));
    assert!(
        ring(&widget.handle_message_from_upstream(
            &mut view,
            Some(4),
            message(Param::Ratio(0.6), None)
        ))
        .is_none()
    );
    view.set_active_layer(Layer::Shift);
    let output =
        widget.handle_message_from_upstream(&mut view, Some(4), message(Param::Shift(0.5), None));
    assert!(matches!(
        ring(&output).unwrap().mode,
        v1m::EncoderRingMode::FromCenter
    ));
    view.set_active_layer(Layer::Disabled);
    assert!(
        ring(&widget.handle_message_from_upstream(
            &mut view,
            Some(4),
            message(Param::Shift(0.5), None)
        ))
        .is_none()
    );
}

#[test]
fn normalized_center_ring_maps_the_full_range() {
    struct NormalizedRing;
    impl Widget for NormalizedRing {
        type UpstreamMsg = Message;
        fn new() -> (Self, WidgetView) {
            (
                Self,
                WidgetViewBuilder::new()
                    .starting_layer(Layer::Normal)
                    .build(),
            )
        }
        upstream_bindings! {
            normal {
                ring => Param::Ratio { mode: FromCenter, normalized: true },
            }
        }
    }
    let (mut widget, mut view) = NormalizedRing::new();
    for (value, bipolar) in [(0.0, -1.0), (0.5, 0.0), (1.0, 1.0)] {
        let outcome = widget.handle_message_from_upstream(
            &mut view,
            Some(4),
            message(Param::Ratio(value), None),
        );
        assert_eq!(
            ring(&outcome).unwrap().val,
            v1m::map_to_encoder_ring_from_center(bipolar)
        );
    }
}

#[test]
fn discrete_ring_uses_the_parameter_codec() {
    use crate::modes::reaper_fx::tdr_nova_vst::{Band1Type, Param as NovaParam};

    #[derive(Clone)]
    struct NovaMessage(BoundParam<NovaParam>);
    impl TryExtractImpl<NovaParam> for NovaMessage {
        fn try_extract_impl(&self) -> Option<BoundParam<NovaParam>> {
            Some(self.0.clone())
        }
    }
    struct EnumRing;
    impl Widget for EnumRing {
        type UpstreamMsg = NovaMessage;
        fn new() -> (Self, WidgetView) {
            (
                Self,
                WidgetViewBuilder::new()
                    .starting_layer(Layer::Normal)
                    .build(),
            )
        }
        upstream_bindings! {
            normal {
                ring => NovaParam::Band1Type { value: to_raw },
            }
        }
    }
    let (mut widget, mut view) = EnumRing::new();
    for (choice, value) in [
        (Band1Type::LowS, 0.0),
        (Band1Type::Bell, 0.5),
        (Band1Type::HighS, 1.0),
    ] {
        let outcome = widget.handle_message_from_upstream(
            &mut view,
            Some(4),
            NovaMessage(BoundParam::raw_only(NovaParam::Band1Type(choice))),
        );
        assert_eq!(
            ring(&outcome).unwrap().val,
            v1m::map_to_encoder_ring_from_left(value)
        );
    }
}

#[test]
fn inactive_ring_feedback_is_cached_for_both_layers_and_press_states() {
    let (mut widget, mut view) = TestWidget::new();
    view.set_active_layer(Layer::Disabled);
    for param in [
        Param::Ratio(0.1),
        Param::Release(0.3),
        Param::Shift(0.5),
        Param::Other(0.8),
    ] {
        assert!(
            ring(&widget.handle_message_from_upstream(&mut view, Some(4), message(param, None)))
                .is_none()
        );
    }
    let check = |view: &WidgetView, expected_mode, value| match view.ring_msg(6) {
        v1m::DownstreamMsg::EncoderRingLED(msg) => {
            assert_eq!(
                std::mem::discriminant(&msg.mode),
                std::mem::discriminant(&expected_mode)
            );
            assert_eq!(msg.val, value);
            assert_eq!(msg.idx, 6);
        }
        other => panic!("unexpected downstream message: {other:?}"),
    };
    view.set_active_layer(Layer::Normal);
    check(
        &view,
        v1m::EncoderRingMode::FromLeft,
        v1m::map_to_encoder_ring_from_left(0.1),
    );
    view.press_state = PressState::Pressed;
    check(
        &view,
        v1m::EncoderRingMode::Point,
        v1m::map_to_encoder_ring_from_left(0.3),
    );
    view.set_active_layer(Layer::Shift);
    check(
        &view,
        v1m::EncoderRingMode::Width,
        v1m::map_to_encoder_ring_from_left(0.8),
    );
    view.press_state = PressState::NotPressed;
    check(
        &view,
        v1m::EncoderRingMode::FromCenter,
        v1m::map_to_encoder_ring_from_center(0.5),
    );

    view.set_active_layer(Layer::Normal);
    let output =
        widget.handle_message_from_upstream(&mut view, Some(4), message(Param::Ratio(0.7), None));
    let msg = ring(&output).unwrap();
    assert_eq!(msg.idx, 4);
    assert!(matches!(msg.mode, v1m::EncoderRingMode::FromLeft));
    assert_eq!(msg.val, v1m::map_to_encoder_ring_from_left(0.7));
}

#[test]
fn shared_ring_route_emits_only_the_final_selected_state() {
    struct SharedRingWidget;

    impl Widget for SharedRingWidget {
        type UpstreamMsg = Message;

        fn new() -> (Self, WidgetView) {
            (
                Self,
                WidgetViewBuilder::new()
                    .starting_layer(Layer::Normal)
                    .build(),
            )
        }

        upstream_bindings! {
            normal {
                ring => Param::Ratio,
            }
            normal_pressed {
                ring => Param::Ratio { mode: Point },
            }
        }
    }

    let (mut widget, mut view) = SharedRingWidget::new();
    view.press_state = PressState::Pressed;
    let outcome =
        widget.handle_message_from_upstream(&mut view, Some(4), message(Param::Ratio(0.7), None));
    let selected = ring(&outcome).unwrap();
    assert_eq!(selected.idx, 4);
    assert!(matches!(selected.mode, v1m::EncoderRingMode::Point));
    view.press_state = PressState::NotPressed;
    assert!(matches!(
        view.ring_msg(4),
        v1m::DownstreamMsg::EncoderRingLED(v1m::EncoderRingMsg {
            mode: v1m::EncoderRingMode::FromLeft,
            ..
        })
    ));
}

#[test]
fn upstream_ring_uses_current_index_and_caches_while_hidden() {
    let (widget, view) = TestWidget::new();
    let mut widget = WidgetBase::from((widget, view));
    let first = widget.handle_message_from_upstream(message(Param::Ratio(0.2), None), Some(7));
    assert_eq!(ring(&first).unwrap().idx, 7);
    let hidden = widget.handle_message_from_upstream(message(Param::Ratio(0.8), None), None);
    assert!(ring(&hidden).is_none());
    let cached = widget.ring_msg(2).unwrap();
    assert!(matches!(
        cached.downstream_msgs.as_slice(),
        [v1m::DownstreamMsg::EncoderRingLED(msg)]
            if msg.idx == 2 && msg.val == v1m::map_to_encoder_ring_from_left(0.8)
    ));
    let remapped = widget.handle_message_from_upstream(message(Param::Ratio(0.5), None), Some(2));
    assert_eq!(ring(&remapped).unwrap().idx, 2);
}

#[test]
fn press_and_shift_transitions_emit_the_selected_ring() {
    let (widget, mut view) = TestWidget::new();
    let rings = [
        (Layer::Normal, PressState::NotPressed, 0.1),
        (Layer::Normal, PressState::Pressed, 0.4),
        (Layer::Shift, PressState::NotPressed, 0.7),
        (Layer::Shift, PressState::Pressed, 1.0),
    ];
    for (layer, press, value) in rings {
        view.set_ring(
            layer,
            press,
            EncoderRing {
                value,
                mode: v1m::EncoderRingMode::Point,
            },
        );
    }
    let mut widget = WidgetBase::from((widget, view));
    let sent = |outcome: Option<DownstreamOutcome<Message>>| {
        outcome
            .unwrap()
            .downstream_msgs
            .into_iter()
            .map(|msg| match msg {
                v1m::DownstreamMsg::EncoderRingLED(ring) => (ring.idx, ring.val),
                other => panic!("unexpected message: {other:?}"),
            })
            .collect::<Vec<_>>()
    };

    let ring = |value| (5, v1m::map_to_encoder_ring_from_left(value));

    assert_eq!(sent(widget.handle_encoder_click(Some(5))), [ring(0.4)]);
    assert_eq!(sent(widget.handle_shift_press(Some(5))), [ring(1.0)]);
    assert_eq!(sent(widget.handle_encoder_click(Some(5))), [ring(0.7)]);
    assert_eq!(sent(widget.handle_shift_release(Some(5))), [ring(0.1)]);

    // Hidden widgets still change state, but stay silent.
    assert_eq!(sent(widget.handle_shift_press(None)), []);
    assert_eq!(sent(widget.handle_shift_release(Some(5))), [ring(0.1)]);
}

#[test]
fn custom_hook_receives_unknown_and_recognized_messages() {
    let (mut widget, mut view) = TestWidget::new();
    let outcome = widget.handle_message_from_upstream(&mut view, Some(4), Message::Custom);
    assert!(outcome.dirty.contains(Dirty::COLOR));
    assert_eq!(widget.hook_calls, 1);
    widget.handle_message_from_upstream(&mut view, Some(4), message(Param::Ratio(0.5), None));
    assert_eq!(widget.hook_calls, 2);
    assert_eq!(widget.ratio, 0.5);
}

#[test]
fn routes_from_multiple_bound_param_types() {
    let (mut widget, mut view) = TestWidget::new();
    view.set_active_layer(Layer::Shift);
    widget.handle_message_from_upstream(
        &mut view,
        Some(4),
        Message::Other(BoundParam::with_formatted(
            OtherParam::Level(0.25),
            Some("level".into()),
        )),
    );
    assert_eq!(widget.level, 0.25);
    assert_eq!(view.line2_text(), "level");
    let outcome = widget.handle_message_from_upstream(
        &mut view,
        Some(4),
        Message::Other(BoundParam::raw_only(OtherParam::Unused)),
    );
    assert!(outcome.downstream_msgs.is_empty());
    assert_eq!(view.line2_text(), "level");
}

#[test]
fn compressor_widget_turns_from_upstream_state() {
    use crate::modes::reaper_channel_strip_router::{ChannelStripMsg, CompMsg};
    use crate::modes::reaper_channel_strip_widgets::CompRatWidget;

    let (mut widget, mut view) = CompRatWidget::new();
    view.set_active_layer(Layer::Normal);
    let outcome = widget.handle_message_from_upstream(
        &mut view,
        Some(4),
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

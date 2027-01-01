use widget_macros::gesture_bindings;

mod modes {
    pub mod widget {
        #[derive(Clone, Copy)]
        pub enum EncoderTurn {
            Inc,
            Dec,
        }

        pub struct WidgetView;

        #[derive(Debug, PartialEq)]
        pub struct DownstreamOutcome<U> {
            pub upstream_msgs: Vec<U>,
            pub downstream_msgs: Vec<()>,
        }

        impl<U> Default for DownstreamOutcome<U> {
            fn default() -> Self {
                Self {
                    upstream_msgs: Vec::new(),
                    downstream_msgs: Vec::new(),
                }
            }
        }

        impl<U> DownstreamOutcome<U> {
            pub fn upstream(mut self, msg: U) -> Self {
                self.upstream_msgs.push(msg);
                self
            }
        }

        pub fn apply_accel(value: f32, turn: EncoderTurn) -> f32 {
            match turn {
                EncoderTurn::Inc => (value + 0.1).min(1.0),
                EncoderTurn::Dec => (value - 0.1).max(0.0),
            }
        }

        pub fn apply_accel_center(value: f32, turn: EncoderTurn) -> f32 {
            match turn {
                EncoderTurn::Inc => (value + 0.1).min(1.0),
                EncoderTurn::Dec => (value - 0.1).max(-1.0),
            }
        }

        pub trait Widget {
            type UpstreamMsg;
            fn handle_encoder_turn_normal(
                &mut self,
                _: &mut WidgetView,
                _: EncoderTurn,
            ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
                None
            }
            fn handle_encoder_turn_pressed(
                &mut self,
                _: &mut WidgetView,
                _: EncoderTurn,
            ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
                None
            }
            fn handle_encoder_turn_shift(
                &mut self,
                _: &mut WidgetView,
                _: EncoderTurn,
            ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
                None
            }
            fn handle_encoder_turn_shift_pressed(
                &mut self,
                _: &mut WidgetView,
                _: EncoderTurn,
            ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
                None
            }
            fn on_click(
                &mut self,
                _: &mut WidgetView,
            ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
                None
            }
            fn on_shift_click(
                &mut self,
                _: &mut WidgetView,
            ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
                None
            }
        }
    }
}

use modes::widget;
use modes::widget::{EncoderTurn, Widget, WidgetView};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Choice {
    First,
    Second,
    Third,
}

impl Choice {
    fn next(self) -> Self {
        self.step(EncoderTurn::Inc)
    }

    fn step(self, turn: EncoderTurn) -> Self {
        match (self, turn) {
            (Self::First, EncoderTurn::Inc) | (Self::Third, EncoderTurn::Dec) => Self::Second,
            (Self::Second, EncoderTurn::Inc) | (Self::First, EncoderTurn::Dec) => Self::Third,
            (Self::Third, EncoderTurn::Inc) | (Self::Second, EncoderTurn::Dec) => Self::First,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Toggle {
    Off,
    On,
}

impl Toggle {
    fn next(self) -> Self {
        match self {
            Self::Off => Self::On,
            Self::On => Self::Off,
        }
    }
}

#[derive(Debug, PartialEq)]
enum Param {
    Gain(f32),
    Attack(f32),
    Mode(Choice),
    Bypass(Toggle),
}

#[derive(Debug, PartialEq)]
struct Message(Param);

impl From<Param> for Message {
    fn from(param: Param) -> Self {
        Self(param)
    }
}

struct TestWidget {
    gain: f32,
    attack: f32,
    mode: Choice,
    bypass: Toggle,
}

impl Widget for TestWidget {
    type UpstreamMsg = Message;

    gesture_bindings! {
        normal => continuous gain: Param::Gain,
        pressed => enum mode: Param::Mode,
        shift => toggle bypass: Param::Bypass,
        shift_pressed => continuous attack: Param::Attack,
        click => toggle bypass: Param::Bypass,
        shift_click => enum mode: Param::Mode,
    }
}

struct ResetWidget {
    normal_gain: f32,
    shift_gain: f32,
}

impl Widget for ResetWidget {
    type UpstreamMsg = Message;

    gesture_bindings! {
        normal => continuous normal_gain: Param::Gain { accel: center, reset: 0.0 },
        shift => continuous shift_gain: Param::Attack { reset: 1.0, accel: left },
    }
}

struct AccelWidget {
    default: f32,
    left: f32,
    center: f32,
    shifted_center: f32,
}

impl Widget for AccelWidget {
    type UpstreamMsg = Message;

    gesture_bindings! {
        normal => continuous default: Param::Gain,
        pressed => continuous left: Param::Attack { accel: left },
        shift => continuous center: Param::Gain { accel: center },
        shift_pressed => continuous shifted_center: Param::Attack { accel: center },
    }
}

struct NormalizedCenterWidget {
    value: f32,
}

impl Widget for NormalizedCenterWidget {
    type UpstreamMsg = Message;

    gesture_bindings! {
        normal => continuous value: Param::Gain { accel: center_normalized },
    }
}

#[test]
fn normalized_center_acceleration_stays_in_the_normalized_range() {
    let mut widget = NormalizedCenterWidget { value: 0.5 };
    let mut view = WidgetView;
    widget.handle_encoder_turn_normal(&mut view, EncoderTurn::Dec);
    assert!((widget.value - 0.45).abs() < 0.00001);
    widget.value = 0.0;
    widget.handle_encoder_turn_normal(&mut view, EncoderTurn::Dec);
    assert_eq!(widget.value, 0.0);
    widget.value = 1.0;
    widget.handle_encoder_turn_normal(&mut view, EncoderTurn::Inc);
    assert_eq!(widget.value, 1.0);
}

#[test]
fn continuous_turns_use_the_selected_acceleration() {
    let mut view = WidgetView;
    let mut widget = AccelWidget {
        default: 0.0,
        left: 0.0,
        center: 0.0,
        shifted_center: 0.0,
    };
    assert_eq!(
        widget
            .handle_encoder_turn_normal(&mut view, EncoderTurn::Dec)
            .unwrap()
            .upstream_msgs,
        vec![Message(Param::Gain(0.0))]
    );
    assert_eq!(
        widget
            .handle_encoder_turn_pressed(&mut view, EncoderTurn::Dec)
            .unwrap()
            .upstream_msgs,
        vec![Message(Param::Attack(0.0))]
    );
    assert_eq!(
        widget
            .handle_encoder_turn_shift(&mut view, EncoderTurn::Dec)
            .unwrap()
            .upstream_msgs,
        vec![Message(Param::Gain(-0.1))]
    );
    assert_eq!(
        widget
            .handle_encoder_turn_shift_pressed(&mut view, EncoderTurn::Dec)
            .unwrap()
            .upstream_msgs,
        vec![Message(Param::Attack(-0.1))]
    );
    assert_eq!(
        (
            widget.default,
            widget.left,
            widget.center,
            widget.shifted_center
        ),
        (0.0, 0.0, -0.1, -0.1)
    );
}

#[test]
fn turns_and_clicks_send_only_the_corresponding_upstream_message() {
    let mut widget = TestWidget {
        gain: 0.5,
        attack: 0.5,
        mode: Choice::First,
        bypass: Toggle::Off,
    };
    let mut view = WidgetView;
    let outcome = widget
        .handle_encoder_turn_normal(&mut view, EncoderTurn::Inc)
        .unwrap();
    assert_eq!(outcome.upstream_msgs, vec![Message(Param::Gain(0.6))]);
    assert!(outcome.downstream_msgs.is_empty());
    assert_eq!(widget.gain, 0.6);
    assert_eq!(
        widget
            .handle_encoder_turn_pressed(&mut view, EncoderTurn::Dec)
            .unwrap()
            .upstream_msgs,
        vec![Message(Param::Mode(Choice::Third))]
    );
    assert_eq!(
        widget
            .handle_encoder_turn_shift(&mut view, EncoderTurn::Dec)
            .unwrap()
            .upstream_msgs,
        vec![Message(Param::Bypass(Toggle::On))]
    );
    assert_eq!(
        widget
            .handle_encoder_turn_shift_pressed(&mut view, EncoderTurn::Dec)
            .unwrap()
            .upstream_msgs,
        vec![Message(Param::Attack(0.4))]
    );
    assert_eq!(
        widget.on_click(&mut view).unwrap().upstream_msgs,
        vec![Message(Param::Bypass(Toggle::Off))]
    );
    assert_eq!(
        widget.on_shift_click(&mut view).unwrap().upstream_msgs,
        vec![Message(Param::Mode(Choice::First))]
    );
}

#[test]
fn resets_update_the_same_field_and_send_the_same_parameter() {
    let mut widget = ResetWidget {
        normal_gain: 0.7,
        shift_gain: 0.2,
    };
    let mut view = WidgetView;
    assert_eq!(
        widget.on_click(&mut view).unwrap().upstream_msgs,
        vec![Message(Param::Gain(0.0))]
    );
    assert_eq!(
        widget.on_shift_click(&mut view).unwrap().upstream_msgs,
        vec![Message(Param::Attack(1.0))]
    );
    assert_eq!((widget.normal_gain, widget.shift_gain), (0.0, 1.0));
    assert!(widget
        .handle_encoder_turn_pressed(&mut view, EncoderTurn::Inc)
        .is_none());
    assert!(widget
        .handle_encoder_turn_shift_pressed(&mut view, EncoderTurn::Inc)
        .is_none());
}

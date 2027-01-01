use once_cell::sync::Lazy;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::midi::v1m::EncoderRingMode::FromLeft;
use crate::midi::v1m::{self, DownstreamMsg};
use crate::modes::bound_param::{BoundParam, Formatted};
use crate::modes::color::{BLACK, RgbColor};
use crate::modes::timer_scheduler::SchedulerCmd;

#[cfg(test)]
mod upstream_tests;

// Used to provide widget_idx for scheduled messages
static WIDGET_COUNTER: Lazy<AtomicU64> = Lazy::new(|| AtomicU64::new(0));

// Used to associate a scheduled message to the appropriate widget
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct WidgetId(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Disabled,
    DisabledShift,
    Normal,
    Shift,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressState {
    NotPressed,
    Pressed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncoderTurn {
    Inc { accel: u8 },
    Dec { accel: u8 },
}

/// Marks control surface elements that have changed and need to be refreshed. This is used to avoid sending unnecessary messages to the control surface.
///
/// These elements are all "heavy" to update and each category needs to be updated in one go.
bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Dirty: u8 {
        const NONE = 0b000;
        const LINE1 = 0b001;
        const LINE2 = 0b010;
        const COLOR = 0b100;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimerKey {
    widget_id: WidgetId,
    pub element: DisplayElement,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DisplayElement {
    Line1Normal,
    Line2Normal,
    ColorNormal,
    Line1Shift,
    Line2Shift,
    ColorShift,
    Line1NormalPressed,
    Line2NormalPressed,
    ColorNormalPressed,
    Line1ShiftPressed,
    Line2ShiftPressed,
    ColorShiftPressed,
}

#[derive(Clone, Copy, Debug)]
pub struct EncoderRing {
    pub value: f32,
    pub mode: v1m::EncoderRingMode,
}

impl EncoderRing {
    pub fn to_msg(self, hw_idx: usize) -> v1m::DownstreamMsg {
        encoder_ring_msg(hw_idx, self.value, self.mode)
    }
}

impl Default for EncoderRing {
    fn default() -> Self {
        Self {
            value: 0.0,
            mode: v1m::EncoderRingMode::FromLeft,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ScheduledCmd {
    Restore(DisplayElement),
    // Maybe add Set() for each element later on
    // Each Set would take a different type, so we can't just use a single Set for everything
}

impl ScheduledCmd {
    fn display_element(&self) -> DisplayElement {
        match self {
            ScheduledCmd::Restore(element) => *element,
        }
    }
}

#[derive(Clone, Debug, Copy)]
pub struct SchedulableMsg {
    target: WidgetId,
    cmd: ScheduledCmd,
}

/// Bundle of all the messages and state changes that a widget can produce in response to a message
/// from upstream.
///
/// Messages from upstream are allowed to send feedback downstream to the control surface, schedule future messages, and mark the widget as dirty so that it will be refreshed on the next tick.
/// Messages from upstream are intentionally NOT allowed to propogate further messages upstream, because upstream is the source of truth and should have no self-update loops.
#[derive(Clone, Debug)]
pub struct UpstreamOutcome {
    pub downstream_msgs: Vec<v1m::DownstreamMsg>,
    pub scheduled_msgs: Vec<SchedulerCmd<SchedulableMsg, TimerKey>>,
    pub dirty: Dirty,
}

impl Default for UpstreamOutcome {
    fn default() -> Self {
        Self {
            downstream_msgs: Vec::new(),
            scheduled_msgs: Vec::new(),
            dirty: Dirty::NONE,
        }
    }
}

impl UpstreamOutcome {
    pub fn downstream(mut self, msg: v1m::DownstreamMsg) -> Self {
        self.downstream_msgs.push(msg);
        self
    }
    pub fn dirty(mut self, d: Dirty) -> Self {
        self.dirty |= d;
        self
    }
    pub fn schedule_msgs(mut self, msgs: Vec<SchedulerCmd<SchedulableMsg, TimerKey>>) -> Self {
        self.scheduled_msgs.extend(msgs);
        self
    }
}

/// Bundle of all the messages and state changes that a widget can produce in response to a message
/// from downstream message.
///
/// Messages from downstream are allowed to propogate upstream AND also send feedback back downstream to the control surface.
/// This is useful in situations where a button press needs to illuminate an LED, etc.
#[derive(Clone, Debug)]
pub struct DownstreamOutcome<U> {
    pub upstream_msgs: Vec<U>,
    pub downstream_msgs: Vec<v1m::DownstreamMsg>,
    pub scheduled_msgs: Vec<SchedulerCmd<SchedulableMsg, TimerKey>>,
    pub dirty: Dirty,
}

impl<U> Default for DownstreamOutcome<U> {
    fn default() -> Self {
        Self {
            upstream_msgs: Vec::new(),
            downstream_msgs: Vec::new(),
            scheduled_msgs: Vec::new(),
            dirty: Dirty::NONE,
        }
    }
}

impl<U> DownstreamOutcome<U> {
    pub fn upstream(mut self, msg: U) -> Self {
        self.upstream_msgs.push(msg);
        self
    }
    pub fn downstream(mut self, msg: v1m::DownstreamMsg) -> Self {
        self.downstream_msgs.push(msg);
        self
    }
    pub fn dirty(mut self, d: Dirty) -> Self {
        self.dirty |= d;
        self
    }
    pub fn schedule_msg(mut self, msgs: SchedulerCmd<SchedulableMsg, TimerKey>) -> Self {
        self.scheduled_msgs.push(msgs);
        self
    }
}

pub trait ExtractFrom<M>: Sized {
    fn extract(msg: &M) -> Option<BoundParam<Self>>;
}

pub trait WidgetDyn<M> {
    fn handle_scheduled_msg(&mut self, msg: SchedulableMsg) -> Option<DownstreamOutcome<M>>;

    /// Hidden widgets receive `None` and must still retain upstream state.
    fn handle_message_from_upstream(&mut self, msg: M, hw_idx: Option<usize>) -> UpstreamOutcome;

    /// `hw_idx` is the ring to refresh if the selected state changes. Pass `None` for hidden
    /// widgets, which update their state without emitting ring messages.
    fn handle_encoder_click(&mut self, hw_idx: Option<usize>) -> Option<DownstreamOutcome<M>>;
    fn handle_encoder_turn(&mut self, turn: EncoderTurn) -> Option<DownstreamOutcome<M>>;
    fn handle_shift_press(&mut self, hw_idx: Option<usize>) -> Option<DownstreamOutcome<M>>;
    fn handle_shift_release(&mut self, hw_idx: Option<usize>) -> Option<DownstreamOutcome<M>>;
    fn line1_text(&self) -> String;
    fn line2_text(&self) -> String;
    fn color(&self) -> RgbColor;
    #[cfg(test)]
    fn ring_msg(&self, hw_idx: usize) -> Option<DownstreamOutcome<M>>;
}

pub struct WidgetBase<W: Widget> {
    widget: W,
    view: WidgetView,
}

impl<W: Widget> From<(W, WidgetView)> for WidgetBase<W> {
    fn from((widget, view): (W, WidgetView)) -> Self {
        Self { widget, view }
    }
}

impl<W: Widget> WidgetBase<W> {
    fn with_ring(
        &self,
        outcome: DownstreamOutcome<W::UpstreamMsg>,
        hw_idx: Option<usize>,
    ) -> DownstreamOutcome<W::UpstreamMsg> {
        match hw_idx {
            Some(idx) => outcome.downstream(self.view.ring_msg(idx)),
            None => outcome,
        }
    }
}

impl<W: Widget> WidgetDyn<W::UpstreamMsg> for WidgetBase<W> {
    fn handle_scheduled_msg(
        &mut self,
        msg: SchedulableMsg,
    ) -> Option<DownstreamOutcome<<W>::UpstreamMsg>> {
        self.widget.handle_scheduled_msg(&mut self.view, msg)
    }

    fn handle_message_from_upstream(
        &mut self,
        msg: <W>::UpstreamMsg,
        hw_idx: Option<usize>,
    ) -> UpstreamOutcome {
        if let Some(outcome) = self
            .widget
            .intercept_message_from_upstream(&mut self.view, &msg)
        {
            UpstreamOutcome {
                downstream_msgs: outcome.downstream_msgs,
                scheduled_msgs: outcome.scheduled_msgs,
                dirty: outcome.dirty,
            }
        } else {
            self.widget
                .handle_message_from_upstream(&mut self.view, hw_idx, msg)
        }
    }

    fn handle_encoder_click(
        &mut self,
        hw_idx: Option<usize>,
    ) -> Option<DownstreamOutcome<W::UpstreamMsg>> {
        let previous_press_state = self.view.press_state;
        let outcome = if !self.view.encoder_pressed {
            let outcome = match self.view.active_layer {
                Layer::Disabled => self.widget.on_click_disabled(&mut self.view),
                Layer::DisabledShift => self.widget.on_shift_click_disabled(&mut self.view),
                Layer::Normal => {
                    if let Some(outcome) = self.widget.on_click(&mut self.view) {
                        Some(outcome)
                    } else {
                        self.view.press_state = PressState::Pressed;
                        Some(
                            DownstreamOutcome::default()
                                .dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR),
                        )
                    }
                }
                Layer::Shift => {
                    if let Some(outcome) = self.widget.on_shift_click(&mut self.view) {
                        Some(outcome)
                    } else {
                        self.view.press_state = PressState::Pressed;
                        Some(
                            DownstreamOutcome::default()
                                .dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR),
                        )
                    }
                }
            };
            self.view.encoder_pressed = true;
            outcome
        } else {
            let outcome = {
                if self.view.press_state == PressState::Pressed {
                    self.view.press_state = PressState::NotPressed;
                    Some(
                        DownstreamOutcome::default()
                            .dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR),
                    )
                } else {
                    None
                }
            };
            self.view.encoder_pressed = false;
            outcome
        };
        if self.view.press_state == previous_press_state {
            outcome
        } else {
            outcome.map(|outcome| self.with_ring(outcome, hw_idx))
        }
    }

    fn handle_encoder_turn(
        &mut self,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome<W::UpstreamMsg>> {
        match self.view.active_layer {
            Layer::Disabled => None,
            Layer::DisabledShift => None,
            Layer::Normal => match self.view.press_state {
                PressState::NotPressed => {
                    self.widget.handle_encoder_turn_normal(&mut self.view, turn)
                }
                PressState::Pressed => self
                    .widget
                    .handle_encoder_turn_pressed(&mut self.view, turn),
            },
            Layer::Shift => match self.view.press_state {
                PressState::NotPressed => {
                    self.widget.handle_encoder_turn_shift(&mut self.view, turn)
                }
                PressState::Pressed => self
                    .widget
                    .handle_encoder_turn_shift_pressed(&mut self.view, turn),
            },
        }
    }

    fn handle_shift_press(
        &mut self,
        hw_idx: Option<usize>,
    ) -> Option<DownstreamOutcome<W::UpstreamMsg>> {
        match self.view.active_layer {
            Layer::Disabled => None,
            Layer::DisabledShift => None,
            Layer::Normal => {
                self.view.active_layer = Layer::Shift;
                let outcome =
                    DownstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR);
                Some(self.with_ring(outcome, hw_idx))
            }
            Layer::Shift => None,
        }
    }

    fn handle_shift_release(
        &mut self,
        hw_idx: Option<usize>,
    ) -> Option<DownstreamOutcome<W::UpstreamMsg>> {
        match self.view.active_layer {
            Layer::Disabled => None,
            Layer::DisabledShift => None,
            Layer::Normal => None,
            Layer::Shift => {
                self.view.active_layer = Layer::Normal;
                let outcome =
                    DownstreamOutcome::default().dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR);
                Some(self.with_ring(outcome, hw_idx))
            }
        }
    }

    fn line1_text(&self) -> String {
        self.view.line1_text()
    }
    fn line2_text(&self) -> String {
        self.view.line2_text()
    }
    fn color(&self) -> RgbColor {
        self.view.color()
    }
    #[cfg(test)]
    fn ring_msg(&self, hw_idx: usize) -> Option<DownstreamOutcome<W::UpstreamMsg>> {
        Some(DownstreamOutcome::default().downstream(self.view.ring_msg(hw_idx)))
    }
}

pub trait Widget {
    type UpstreamMsg;

    fn new() -> (Self, WidgetView)
    where
        Self: Sized;

    fn init(&self, hw_idx: usize) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        Some(
            DownstreamOutcome::default()
                .downstream(v1m::DownstreamMsg::EncoderRingLED(v1m::EncoderRingMsg {
                    idx: hw_idx as i32,
                    mode: FromLeft,
                    val: 0,
                }))
                .dirty(Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR),
        )
    }

    fn intercept_message_from_upstream(
        &mut self,
        _view: &mut WidgetView,
        msg: &Self::UpstreamMsg,
    ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        let _ = msg;
        None
    }

    fn handle_message_from_upstream(
        &mut self,
        view: &mut WidgetView,
        _hw_idx: Option<usize>,
        msg: Self::UpstreamMsg,
    ) -> UpstreamOutcome {
        let _ = view;
        let _ = msg;
        UpstreamOutcome::default()
    }

    fn handle_unbound_upstream(
        &mut self,
        _view: &mut WidgetView,
        _msg: &Self::UpstreamMsg,
        outcome: UpstreamOutcome,
    ) -> UpstreamOutcome {
        outcome
    }

    fn on_click_disabled(
        &mut self,
        _view: &mut WidgetView,
    ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        None
    }

    fn on_shift_click_disabled(
        &mut self,
        _view: &mut WidgetView,
    ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        None
    }

    fn on_click(&mut self, _view: &mut WidgetView) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        None
    }

    fn on_shift_click(
        &mut self,
        _view: &mut WidgetView,
    ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        None
    }

    fn handle_encoder_turn_normal(
        &mut self,
        _view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        let _ = turn;
        None
    }

    fn handle_encoder_turn_shift(
        &mut self,
        _view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        let _ = turn;
        None
    }

    fn handle_encoder_turn_pressed(
        &mut self,
        _view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        let _ = turn;
        None
    }

    fn handle_encoder_turn_shift_pressed(
        &mut self,
        _view: &mut WidgetView,
        turn: EncoderTurn,
    ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        let _ = turn;
        None
    }

    fn handle_scheduled_msg(
        &mut self,
        view: &mut WidgetView,
        msg: SchedulableMsg,
    ) -> Option<DownstreamOutcome<Self::UpstreamMsg>> {
        if msg.target != view.widget_id {
            return None;
        }
        match msg.cmd {
            ScheduledCmd::Restore(element) => match element {
                DisplayElement::Line1Normal => {
                    view.line1_normal_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::LINE1))
                }
                DisplayElement::Line2Normal => {
                    view.line2_normal_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::LINE2))
                }
                DisplayElement::ColorNormal => {
                    view.color_normal_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::COLOR))
                }
                DisplayElement::Line1Shift => {
                    view.line1_shift_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::LINE1))
                }
                DisplayElement::Line2Shift => {
                    view.line2_shift_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::LINE2))
                }
                DisplayElement::ColorShift => {
                    view.color_shift_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::COLOR))
                }
                DisplayElement::Line1NormalPressed => {
                    view.line1_normal_pressed_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::LINE1))
                }
                DisplayElement::Line2NormalPressed => {
                    view.line2_normal_pressed_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::LINE2))
                }
                DisplayElement::ColorNormalPressed => {
                    view.color_normal_pressed_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::COLOR))
                }
                DisplayElement::Line1ShiftPressed => {
                    view.line1_shift_pressed_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::LINE1))
                }
                DisplayElement::Line2ShiftPressed => {
                    view.line2_shift_pressed_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::LINE2))
                }
                DisplayElement::ColorShiftPressed => {
                    view.color_shift_pressed_ephemeral = None;
                    Some(DownstreamOutcome::default().dirty(Dirty::COLOR))
                }
            },
        }
    }
}

pub struct WidgetView {
    widget_id: WidgetId,

    active_layer: Layer,
    press_state: PressState,

    encoder_pressed: bool,

    line1_disabled: String,
    line1_disabled_shift: String,
    line1_normal: String,
    line1_shift: String,
    line2_disabled: String,
    line2_disabled_shift: String,
    line2_normal: String,
    line2_shift: String,
    color_disabled: RgbColor,
    color_disabled_shift: RgbColor,
    color_normal: RgbColor,
    color_shift: RgbColor,
    ring_normal: EncoderRing,
    ring_shift: EncoderRing,
    ring_normal_pressed: Option<EncoderRing>,
    ring_shift_pressed: Option<EncoderRing>,

    line1_normal_pressed: Option<String>,
    line1_shift_pressed: Option<String>,
    line2_normal_pressed: Option<String>,
    line2_shift_pressed: Option<String>,
    color_normal_pressed: Option<RgbColor>,
    color_shift_pressed: Option<RgbColor>,

    line1_normal_ephemeral: Option<String>,
    line2_normal_ephemeral: Option<String>,
    line1_shift_ephemeral: Option<String>,
    line2_shift_ephemeral: Option<String>,
    color_normal_ephemeral: Option<RgbColor>,
    color_shift_ephemeral: Option<RgbColor>,
    line1_normal_pressed_ephemeral: Option<String>,
    line1_shift_pressed_ephemeral: Option<String>,
    line2_normal_pressed_ephemeral: Option<String>,
    line2_shift_pressed_ephemeral: Option<String>,
    color_normal_pressed_ephemeral: Option<RgbColor>,
    color_shift_pressed_ephemeral: Option<RgbColor>,
}

impl Default for WidgetView {
    fn default() -> Self {
        Self::new()
    }
}

impl WidgetView {
    pub fn new() -> Self {
        Self {
            widget_id: WidgetId(WIDGET_COUNTER.fetch_add(1, Ordering::SeqCst) as usize),
            active_layer: Layer::Disabled,
            press_state: PressState::NotPressed,
            encoder_pressed: false,
            line1_disabled: String::new(),
            line1_disabled_shift: String::new(),
            line1_normal: String::new(),
            line1_shift: String::new(),
            line2_disabled: String::new(),
            line2_disabled_shift: String::new(),
            line2_normal: String::new(),
            line2_shift: String::new(),
            color_disabled: BLACK,
            color_disabled_shift: BLACK,
            color_normal: BLACK,
            color_shift: BLACK,
            line1_normal_pressed: None,
            line1_shift_pressed: None,
            line2_normal_pressed: None,
            line2_shift_pressed: None,
            color_normal_pressed: None,
            color_shift_pressed: None,
            ring_normal: EncoderRing::default(),
            ring_shift: EncoderRing::default(),
            ring_normal_pressed: None,
            ring_shift_pressed: None,
            line1_normal_ephemeral: None,
            line2_normal_ephemeral: None,
            line1_shift_ephemeral: None,
            line2_shift_ephemeral: None,
            color_normal_ephemeral: None,
            color_shift_ephemeral: None,
            line1_normal_pressed_ephemeral: None,
            line1_shift_pressed_ephemeral: None,
            line2_normal_pressed_ephemeral: None,
            line2_shift_pressed_ephemeral: None,
            color_normal_pressed_ephemeral: None,
            color_shift_pressed_ephemeral: None,
        }
    }

    pub fn layer(&self) -> Layer {
        self.active_layer
    }

    pub fn press_state(&self) -> PressState {
        self.press_state
    }

    /// Apply an upstream text update without changing the persistent label for
    /// ephemeral updates. Persistent updates replace any current overlay.
    pub fn apply_upstream_text(
        &mut self,
        outcome: UpstreamOutcome,
        element: DisplayElement,
        text: &str,
        duration: Option<Duration>,
    ) -> UpstreamOutcome {
        let (display, press, dirty) = match element {
            DisplayElement::Line1Normal => (Layer::Normal, PressState::NotPressed, Dirty::LINE1),
            DisplayElement::Line1Shift => (Layer::Shift, PressState::NotPressed, Dirty::LINE1),
            DisplayElement::Line2Normal => (Layer::Normal, PressState::NotPressed, Dirty::LINE2),
            DisplayElement::Line2Shift => (Layer::Shift, PressState::NotPressed, Dirty::LINE2),
            DisplayElement::Line1NormalPressed => {
                (Layer::Normal, PressState::Pressed, Dirty::LINE1)
            }
            DisplayElement::Line1ShiftPressed => (Layer::Shift, PressState::Pressed, Dirty::LINE1),
            DisplayElement::Line2NormalPressed => {
                (Layer::Normal, PressState::Pressed, Dirty::LINE2)
            }
            DisplayElement::Line2ShiftPressed => (Layer::Shift, PressState::Pressed, Dirty::LINE2),
            _ => panic!("upstream text requires a line display element"),
        };
        let scheduled = match duration {
            Some(duration) if dirty.contains(Dirty::LINE1) => {
                self.set_line1_ephemeral(display, press, text, duration)
            }
            Some(duration) => self.set_line2_ephemeral(display, press, text, duration),
            None => {
                match element {
                    DisplayElement::Line1Normal => self.line1_normal_ephemeral = None,
                    DisplayElement::Line1Shift => self.line1_shift_ephemeral = None,
                    DisplayElement::Line2Normal => self.line2_normal_ephemeral = None,
                    DisplayElement::Line2Shift => self.line2_shift_ephemeral = None,
                    DisplayElement::Line1NormalPressed => {
                        self.line1_normal_pressed_ephemeral = None
                    }
                    DisplayElement::Line1ShiftPressed => self.line1_shift_pressed_ephemeral = None,
                    DisplayElement::Line2NormalPressed => {
                        self.line2_normal_pressed_ephemeral = None
                    }
                    DisplayElement::Line2ShiftPressed => self.line2_shift_pressed_ephemeral = None,
                    _ => unreachable!(),
                }
                match (dirty.contains(Dirty::LINE1), press) {
                    (true, PressState::NotPressed) => self.set_line1(display, text),
                    (true, PressState::Pressed) => self.set_line1_pressed(display, text),
                    (false, PressState::NotPressed) => self.set_line2(display, text),
                    (false, PressState::Pressed) => self.set_line2_pressed(display, text),
                }
                vec![SchedulerCmd::Cancel {
                    key: TimerKey {
                        widget_id: self.widget_id,
                        element,
                    },
                }]
            }
        };
        outcome.dirty(dirty).schedule_msgs(scheduled)
    }

    pub fn set_line1(&mut self, layer: Layer, txt: &str) {
        match layer {
            Layer::Disabled => self.line1_disabled = txt.to_string(),
            Layer::DisabledShift => self.line1_disabled_shift = txt.to_string(),
            Layer::Normal => self.line1_normal = txt.to_string(),
            Layer::Shift => self.line1_shift = txt.to_string(),
        }
    }
    pub fn set_line2(&mut self, layer: Layer, txt: &str) {
        match layer {
            Layer::Disabled => self.line2_disabled = txt.to_string(),
            Layer::DisabledShift => self.line2_disabled_shift = txt.to_string(),
            Layer::Normal => self.line2_normal = txt.to_string(),
            Layer::Shift => self.line2_shift = txt.to_string(),
        }
    }

    pub fn set_line1_pressed(&mut self, layer: Layer, txt: &str) {
        let value = Some(txt.to_owned());
        match layer {
            Layer::Normal => self.line1_normal_pressed = value,
            Layer::Shift => self.line1_shift_pressed = value,
            _ => panic!("pressed display is not supported on disabled layers"),
        }
    }

    pub fn set_line2_pressed(&mut self, layer: Layer, txt: &str) {
        let value = Some(txt.to_owned());
        match layer {
            Layer::Normal => self.line2_normal_pressed = value,
            Layer::Shift => self.line2_shift_pressed = value,
            _ => panic!("pressed display is not supported on disabled layers"),
        }
    }

    pub fn set_line1_ephemeral(
        &mut self,
        layer: Layer,
        press_state: PressState,
        txt: &str,
        duration: Duration,
    ) -> Vec<SchedulerCmd<SchedulableMsg, TimerKey>> {
        let mut schedule = Vec::new();
        match (layer, press_state) {
            (Layer::Normal, PressState::NotPressed) => {
                self.line1_normal_ephemeral = Some(txt.to_string());
                schedule.push(self.create_scheduled_msg(
                    duration,
                    ScheduledCmd::Restore(DisplayElement::Line1Normal),
                ));
            }
            (Layer::Shift, PressState::NotPressed) => {
                self.line1_shift_ephemeral = Some(txt.to_string());
                schedule.push(self.create_scheduled_msg(
                    duration,
                    ScheduledCmd::Restore(DisplayElement::Line1Shift),
                ));
            }
            (Layer::Normal, PressState::Pressed) => {
                self.line1_normal_pressed_ephemeral = Some(txt.to_string());
                schedule.push(self.create_scheduled_msg(
                    duration,
                    ScheduledCmd::Restore(DisplayElement::Line1NormalPressed),
                ));
            }
            (Layer::Shift, PressState::Pressed) => {
                self.line1_shift_pressed_ephemeral = Some(txt.to_string());
                schedule.push(self.create_scheduled_msg(
                    duration,
                    ScheduledCmd::Restore(DisplayElement::Line1ShiftPressed),
                ));
            }
            (_, PressState::NotPressed) => {}
            (_, PressState::Pressed) => {
                panic!("pressed display is not supported on disabled layers")
            }
        }
        schedule
    }

    pub fn set_line2_ephemeral(
        &mut self,
        layer: Layer,
        press_state: PressState,
        txt: &str,
        duration: Duration,
    ) -> Vec<SchedulerCmd<SchedulableMsg, TimerKey>> {
        let mut schedule = Vec::new();
        match (layer, press_state) {
            (Layer::Normal, PressState::NotPressed) => {
                self.line2_normal_ephemeral = Some(txt.to_string());
                schedule.push(self.create_scheduled_msg(
                    duration,
                    ScheduledCmd::Restore(DisplayElement::Line2Normal),
                ));
            }
            (Layer::Shift, PressState::NotPressed) => {
                self.line2_shift_ephemeral = Some(txt.to_string());
                schedule.push(self.create_scheduled_msg(
                    duration,
                    ScheduledCmd::Restore(DisplayElement::Line2Shift),
                ));
            }
            (Layer::Normal, PressState::Pressed) => {
                self.line2_normal_pressed_ephemeral = Some(txt.to_string());
                schedule.push(self.create_scheduled_msg(
                    duration,
                    ScheduledCmd::Restore(DisplayElement::Line2NormalPressed),
                ));
            }
            (Layer::Shift, PressState::Pressed) => {
                self.line2_shift_pressed_ephemeral = Some(txt.to_string());
                schedule.push(self.create_scheduled_msg(
                    duration,
                    ScheduledCmd::Restore(DisplayElement::Line2ShiftPressed),
                ));
            }
            (_, PressState::NotPressed) => {}
            (_, PressState::Pressed) => {
                panic!("pressed display is not supported on disabled layers")
            }
        }
        schedule
    }

    pub fn set_color_ephemeral(
        &mut self,
        layer: Layer,
        // TODO: maybe handle press state later
        color: RgbColor,
        duration: Duration,
    ) -> Vec<SchedulerCmd<SchedulableMsg, TimerKey>> {
        let mut schedule = Vec::new();
        match layer {
            Layer::Normal => {
                self.color_normal_ephemeral = Some(color);
                schedule.push(self.create_scheduled_msg(
                    duration,
                    ScheduledCmd::Restore(DisplayElement::ColorNormal),
                ));
            }
            Layer::Shift => {
                self.color_shift_ephemeral = Some(color);
                schedule.push(self.create_scheduled_msg(
                    duration,
                    ScheduledCmd::Restore(DisplayElement::ColorShift),
                ));
            }
            _ => {}
        }
        schedule
    }

    pub fn set_color_pressed_ephemeral(
        &mut self,
        layer: Layer,
        color: RgbColor,
        duration: Duration,
    ) -> Vec<SchedulerCmd<SchedulableMsg, TimerKey>> {
        let element = match layer {
            Layer::Normal => {
                self.color_normal_pressed_ephemeral = Some(color);
                DisplayElement::ColorNormalPressed
            }
            Layer::Shift => {
                self.color_shift_pressed_ephemeral = Some(color);
                DisplayElement::ColorShiftPressed
            }
            _ => panic!("pressed display is not supported on disabled layers"),
        };
        vec![self.create_scheduled_msg(duration, ScheduledCmd::Restore(element))]
    }

    pub fn set_active_layer(&mut self, layer: Layer) -> Dirty {
        if self.active_layer != layer {
            self.active_layer = layer;
            Dirty::LINE1 | Dirty::LINE2 | Dirty::COLOR
        } else {
            Dirty::NONE
        }
    }

    pub fn set_color(&mut self, layer: Layer, color: RgbColor) {
        match layer {
            Layer::Disabled => self.color_disabled = color,
            Layer::DisabledShift => self.color_disabled_shift = color,
            Layer::Normal => self.color_normal = color,
            Layer::Shift => self.color_shift = color,
        }
    }

    pub fn set_color_pressed(&mut self, layer: Layer, color: RgbColor) {
        match layer {
            Layer::Normal => self.color_normal_pressed = Some(color),
            Layer::Shift => self.color_shift_pressed = Some(color),
            _ => panic!("pressed display is not supported on disabled layers"),
        }
    }

    /// Store a ring and return whether it affects the currently selected ring.
    pub fn set_ring(&mut self, layer: Layer, press: PressState, ring: EncoderRing) -> bool {
        let selected = match (layer, press) {
            (Layer::Normal, PressState::NotPressed) => {
                self.ring_normal = ring;
                self.press_state == PressState::NotPressed || self.ring_normal_pressed.is_none()
            }
            (Layer::Shift, PressState::NotPressed) => {
                self.ring_shift = ring;
                self.press_state == PressState::NotPressed || self.ring_shift_pressed.is_none()
            }
            (Layer::Normal, PressState::Pressed) => {
                self.ring_normal_pressed = Some(ring);
                self.press_state == PressState::Pressed
            }
            (Layer::Shift, PressState::Pressed) => {
                self.ring_shift_pressed = Some(ring);
                self.press_state == PressState::Pressed
            }
            (Layer::Disabled | Layer::DisabledShift, PressState::NotPressed) => return false,
            (Layer::Disabled | Layer::DisabledShift, PressState::Pressed) => {
                panic!("pressed display is not supported on disabled layers")
            }
        };
        self.active_layer == layer && selected
    }

    // TODO: for these, return ephemeral if ephermeral is Some
    fn line1_text(&self) -> String {
        if self.press_state == PressState::Pressed {
            let pressed = match self.active_layer {
                Layer::Normal => self
                    .line1_normal_pressed_ephemeral
                    .as_ref()
                    .or(self.line1_normal_pressed.as_ref()),
                Layer::Shift => self
                    .line1_shift_pressed_ephemeral
                    .as_ref()
                    .or(self.line1_shift_pressed.as_ref()),
                _ => None,
            };
            if let Some(text) = pressed {
                return text.clone();
            }
        }
        match self.active_layer {
            Layer::Disabled => self.line1_disabled.clone(),
            Layer::DisabledShift => self.line1_disabled_shift.clone(),
            Layer::Normal => {
                if self.line1_normal_ephemeral.is_some() {
                    self.line1_normal_ephemeral.clone().unwrap()
                } else {
                    self.line1_normal.clone()
                }
            }
            Layer::Shift => {
                if self.line1_shift_ephemeral.is_some() {
                    self.line1_shift_ephemeral.clone().unwrap()
                } else {
                    self.line1_shift.clone()
                }
            }
        }
    }

    fn line2_text(&self) -> String {
        if self.press_state == PressState::Pressed {
            let pressed = match self.active_layer {
                Layer::Normal => self
                    .line2_normal_pressed_ephemeral
                    .as_ref()
                    .or(self.line2_normal_pressed.as_ref()),
                Layer::Shift => self
                    .line2_shift_pressed_ephemeral
                    .as_ref()
                    .or(self.line2_shift_pressed.as_ref()),
                _ => None,
            };
            if let Some(text) = pressed {
                return text.clone();
            }
        }
        match self.active_layer {
            Layer::Disabled => self.line2_disabled.clone(),
            Layer::DisabledShift => self.line2_disabled_shift.clone(),
            Layer::Normal => {
                if self.line2_normal_ephemeral.is_some() {
                    self.line2_normal_ephemeral.clone().unwrap()
                } else {
                    self.line2_normal.clone()
                }
            }
            Layer::Shift => {
                if self.line2_shift_ephemeral.is_some() {
                    self.line2_shift_ephemeral.clone().unwrap()
                } else {
                    self.line2_shift.clone()
                }
            }
        }
    }

    fn color(&self) -> RgbColor {
        if self.press_state == PressState::Pressed {
            let pressed = match self.active_layer {
                Layer::Normal => self
                    .color_normal_pressed_ephemeral
                    .or(self.color_normal_pressed),
                Layer::Shift => self
                    .color_shift_pressed_ephemeral
                    .or(self.color_shift_pressed),
                _ => None,
            };
            if let Some(color) = pressed {
                return color;
            }
        }
        match self.active_layer {
            Layer::Disabled => self.color_disabled,
            Layer::DisabledShift => self.color_disabled_shift,
            Layer::Normal => {
                if let Some(color) = self.color_normal_ephemeral {
                    color
                } else {
                    self.color_normal
                }
            }
            Layer::Shift => {
                if let Some(color) = self.color_shift_ephemeral {
                    color
                } else {
                    self.color_shift
                }
            }
        }
    }

    fn ring_msg(&self, hw_idx: usize) -> DownstreamMsg {
        match self.active_layer {
            Layer::Disabled => EncoderRing::default().to_msg(hw_idx),
            Layer::DisabledShift => EncoderRing::default().to_msg(hw_idx),
            Layer::Normal => {
                let ring = if self.press_state == PressState::Pressed {
                    self.ring_normal_pressed.unwrap_or(self.ring_normal)
                } else {
                    self.ring_normal
                };
                ring.to_msg(hw_idx)
            }
            Layer::Shift => {
                let ring = if self.press_state == PressState::Pressed {
                    self.ring_shift_pressed.unwrap_or(self.ring_shift)
                } else {
                    self.ring_shift
                };
                ring.to_msg(hw_idx)
            }
        }
    }

    fn create_scheduled_msg(
        &self,
        delay: Duration,
        cmd: ScheduledCmd,
    ) -> SchedulerCmd<SchedulableMsg, TimerKey> {
        SchedulerCmd::Schedule {
            key: TimerKey {
                widget_id: self.widget_id,
                element: cmd.display_element(),
            },
            delay,
            msg: SchedulableMsg {
                target: self.widget_id,
                cmd,
            },
        }
    }

    pub fn maybe_apply_formatted(
        &mut self,
        outcome: UpstreamOutcome,
        param: &dyn Formatted,
        target_line: DisplayElement,
        duration: Duration,
    ) -> UpstreamOutcome {
        if let Some(formatted) = param.formatted() {
            self.apply_upstream_text(outcome, target_line, &formatted, Some(duration))
        } else {
            outcome
        }
    }
}

pub struct WidgetViewBuilder {
    view: WidgetView,
}

impl WidgetViewBuilder {
    pub fn new() -> Self {
        Self {
            view: WidgetView::new(),
        }
    }

    pub fn line1_disabled(mut self, txt: &str) -> Self {
        self.view.line1_disabled = txt.to_string();
        self
    }

    pub fn line1_disabled_shift(mut self, txt: &str) -> Self {
        self.view.line1_disabled_shift = txt.to_string();
        self
    }

    pub fn line1_normal(mut self, txt: &str) -> Self {
        self.view.line1_normal = txt.to_string();
        self
    }

    pub fn line1_shift(mut self, txt: &str) -> Self {
        self.view.line1_shift = txt.to_string();
        self
    }

    pub fn line2_disabled(mut self, txt: &str) -> Self {
        self.view.line2_disabled = txt.to_string();
        self
    }

    pub fn line2_disabled_shift(mut self, txt: &str) -> Self {
        self.view.line2_disabled_shift = txt.to_string();
        self
    }

    pub fn line2_normal(mut self, txt: &str) -> Self {
        self.view.line2_normal = txt.to_string();
        self
    }

    pub fn line2_shift(mut self, txt: &str) -> Self {
        self.view.line2_shift = txt.to_string();
        self
    }

    pub fn color_disabled(mut self, color: RgbColor) -> Self {
        self.view.color_disabled = color;
        self
    }

    pub fn color_disabled_shift(mut self, color: RgbColor) -> Self {
        self.view.color_disabled_shift = color;
        self
    }

    pub fn color_normal(mut self, color: RgbColor) -> Self {
        self.view.color_normal = color;
        self
    }

    pub fn color_shift(mut self, color: RgbColor) -> Self {
        self.view.color_shift = color;
        self
    }

    pub fn starting_layer(mut self, layer: Layer) -> Self {
        self.view.active_layer = layer;
        self
    }

    pub fn build(self) -> WidgetView {
        self.view
    }
}

impl Default for WidgetViewBuilder {
    fn default() -> Self {
        Self::new()
    }
}

pub fn apply_accel(prev: f32, turn: EncoderTurn) -> f32 {
    fn factor(accel: u8) -> f32 {
        match accel {
            1 => 0.01,
            2 => 0.05,
            3 => 0.1,
            4 => 0.2,
            _ => 0.2,
        }
    }
    match turn {
        EncoderTurn::Inc { accel } => (prev + factor(accel)).min(1.0),
        EncoderTurn::Dec { accel } => (prev - factor(accel)).max(0.0),
    }
}

pub fn apply_accel_center(prev: f32, turn: EncoderTurn) -> f32 {
    fn factor(accel: u8) -> f32 {
        match accel {
            1 => 0.01,
            2 => 0.05,
            3 => 0.1,
            4 => 0.2,
            _ => 0.4,
        }
    }
    match turn {
        EncoderTurn::Inc { accel } => (prev + factor(accel)).min(1.0),
        EncoderTurn::Dec { accel } => (prev - factor(accel)).max(-1.0),
    }
}

pub fn encoder_ring_msg(hw_idx: usize, val: f32, mode: v1m::EncoderRingMode) -> v1m::DownstreamMsg {
    v1m::EncoderRingMsg {
        idx: hw_idx as i32,
        mode,
        val: match mode {
            v1m::EncoderRingMode::FromLeft => v1m::map_to_encoder_ring_from_left(val),
            v1m::EncoderRingMode::Point => v1m::map_to_encoder_ring_from_left(val),
            v1m::EncoderRingMode::Width => v1m::map_to_encoder_ring_from_left(val), //TODO:
            v1m::EncoderRingMode::FromCenter => v1m::map_to_encoder_ring_from_center(val),
        },
    }
    .into()
}

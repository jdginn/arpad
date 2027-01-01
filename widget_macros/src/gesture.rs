//! Implementation and usage of `gesture_bindings!`.
//!
//! The macro generates standard `Widget` gesture methods inside an existing
//! `impl Widget`. Define the struct, its
//! fields, `new`, and any bespoke methods as ordinary Rust; the macro does not
//! create the struct or initialize its fields.
//!
//! # Bindings
//!
//! Import `widget_macros::gesture_bindings` and write comma-separated bindings:
//!
//! ```ignore
//! gesture => kind field: Message::Variant,
//! ```
//!
//! `field` is an existing `self` field. `Message::Variant` is a path to a
//! single-argument constructor accepting that field's value. Its result must
//! implement `Into<Self::UpstreamMsg>`. The generated code passes the field
//! by value, so the field types used here normally implement `Copy`.
//!
//! Each gesture can appear at most once in an invocation:
//!
//! | Gesture | Generated method |
//! | --- | --- |
//! | `normal` | `handle_encoder_turn_normal` |
//! | `pressed` | `handle_encoder_turn_pressed` |
//! | `shift` | `handle_encoder_turn_shift` |
//! | `shift_pressed` | `handle_encoder_turn_shift_pressed` |
//! | `click` | `on_click` |
//! | `shift_click` | `on_shift_click` |
//!
//! Unspecified gestures are not generated and use the trait default unless
//! implemented separately. Disabled-layer clicks are not supported by this
//! macro and can be implemented with `on_click_disabled`.
//!
//! The declared kind determines how the field changes:
//!
//! | Kind | Turn | Click | Required field behavior |
//! | --- | --- | --- | --- |
//! | `continuous` | `apply_accel(field, turn)` by default | Not supported directly | `f32` value |
//! | `toggle` | `field.next()` | `field.next()` | `next()` returns the new value; turn direction is ignored |
//! | `enum` | `field.step(turn)` | `field.next()` | Both methods return the new value |
//!
//! A continuous click must use the reset option described below.
//!
//! # Continuous acceleration
//!
//! Continuous turns use `apply_accel` by default, which clamps to
//! `0.0..=1.0`. Specify `{ accel: left }` for the same behavior explicitly,
//! or `{ accel: center }` to use `apply_accel_center`, which clamps to
//! `-1.0..=1.0` and uses a different factor at high acceleration. This option
//! selects turn adjustment only; it does not configure the encoder ring.
//! Use `{ accel: center_normalized }` for a 0.0..=1.0 parameter whose
//! midpoint is centered; it applies the centered acceleration in bipolar
//! space and converts the result back to 0.0..=1.0.
//!
//! ```ignore
//! gesture_bindings! {
//!     normal  => continuous freq: Param::Freq,
//!     pressed => continuous attack: Param::Attack { accel: left },
//!     shift   => continuous gain: Param::Gain { accel: center },
//! }
//! ```
//!
//! The `accel` option is only valid for continuous bindings.
//!
//! For example, these bindings generate all four turn methods using existing
//! fields and message constructors:
//!
//! ```ignore
//! use widget_macros::gesture_bindings;
//!
//! struct CompRatWidget {
//!     comp1_ratio: f32,
//!     comp1_release: f32,
//!     comp2_ratio: f32,
//!     comp2_release: f32,
//! }
//!
//! impl Widget for CompRatWidget {
//!     type UpstreamMsg = ChannelStripMsg;
//!
//!     // Implement new and other widget behavior as usual.
//!
//!     gesture_bindings! {
//!         normal        => continuous comp1_ratio: CompMsg::CompRatio,
//!         pressed       => continuous comp1_release: CompMsg::CompRelease,
//!         shift         => continuous comp2_ratio: CompMsg::Comp2Ratio,
//!         shift_pressed => continuous comp2_release: CompMsg::Comp2Release,
//!     }
//! }
//! ```
//!
//! Toggle and enum bindings work for turns and clicks. For example, assuming
//! `bypass.next()` and `mode.step(turn)` return the updated values:
//!
//! ```ignore
//! gesture_bindings! {
//!     normal      => enum mode: Param::Mode,
//!     click       => toggle bypass: Param::Bypass,
//!     shift_click => enum other_mode: Param::OtherMode,
//! }
//! ```
//!
//! # Resetting a continuous parameter
//!
//! Add `{ reset: value }` to a `continuous` `normal` or `shift` binding to
//! generate the corresponding click method. The value must be a floating-point
//! literal between `0.0` and `1.0`, inclusive; constants and expressions are
//! not accepted. The click writes that value to the same field and sends the
//! same message constructor as the associated turn:
//!
//! ```ignore
//! gesture_bindings! {
//!     normal => continuous gain: Param::Gain { accel: center, reset: 0.5 },
//!     shift  => continuous sides_gain: Param::SidesGain { reset: 0.5, accel: left },
//! }
//! ```
//! The options may appear in either order. The reset range remains
//! `0.0..=1.0` even when `accel: center` is specified.
//!
//! A normal reset reserves `click` and `pressed`; a shift reset reserves
//! `shift_click` and `shift_pressed`. The macro rejects conflicts within the
//! same invocation. Separate invocations or handwritten handlers can bypass
//! the pressed-turn check, so callers must also enforce that rule themselves.
//! Duplicate generated trait methods, including duplicate click methods, are
//! rejected by Rust.
//!
//! # Generated behavior and escape hatches
//!
//! On each generated gesture, the handler updates its local field and returns
//! `Some(DownstreamOutcome)` with exactly one upstream message. It does not
//! update displays, set dirty flags, emit encoder-ring messages, schedule
//! messages. In particular, turn feedback is expected
//! from upstream, and this macro does not generate upstream message handling.
//!
//! For a bespoke gesture, omit that binding and implement the corresponding
//! `Widget` method by hand alongside the macro invocation. Do not define a
//! method both manually and through the macro. Bindings do not provide hooks
//! for extending or overriding a generated handler.
//!
//! Expansion refers to `crate::modes::widget` for widget types and
//! `apply_accel`, so it expects those items at that path in the consuming crate.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::{braced, Error, Ident, LitFloat, Path, Result, Token};

struct Binding {
    gesture: Ident,
    kind: Ident,
    field: Ident,
    message: Path,
    reset: Option<LitFloat>,
    accel: Option<Ident>,
}

pub(crate) struct Bindings(Vec<Binding>);

impl Parse for Bindings {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut bindings = Vec::new();
        while !input.is_empty() {
            let gesture = input.call(Ident::parse_any)?;
            input.parse::<Token![=>]>()?;
            let kind = input.call(Ident::parse_any)?;
            let field = input.parse()?;
            input.parse::<Token![:]>()?;
            let message = input.parse()?;
            let mut reset = None;
            let mut accel = None;
            if input.peek(syn::token::Brace) {
                let options;
                braced!(options in input);
                if options.is_empty() {
                    return Err(options.error("expected `reset` or `accel`"));
                }
                while !options.is_empty() {
                    let option = options.parse::<Ident>()?;
                    options.parse::<Token![:]>()?;
                    match option.to_string().as_str() {
                        "reset" => {
                            if reset.is_some() {
                                return Err(Error::new(option.span(), "duplicate `reset` option"));
                            }
                            reset = Some(options.parse::<LitFloat>()?);
                        }
                        "accel" => {
                            if accel.is_some() {
                                return Err(Error::new(option.span(), "duplicate `accel` option"));
                            }
                            let value = options.parse::<Ident>()?;
                            if value != "left" && value != "center" && value != "center_normalized"
                            {
                                return Err(Error::new(
                                    value.span(),
                                    "expected `left`, `center`, or `center_normalized`",
                                ));
                            }
                            accel = Some(value);
                        }
                        _ => return Err(Error::new(option.span(), "expected `reset` or `accel`")),
                    }
                    if !options.is_empty() {
                        options.parse::<Token![,]>()?;
                    }
                }
            }
            bindings.push(Binding {
                gesture,
                kind,
                field,
                message,
                reset,
                accel,
            });
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(Self(bindings))
    }
}

pub(crate) fn expand(bindings: Bindings) -> Result<TokenStream> {
    let mut seen = std::collections::HashSet::new();
    for binding in &bindings.0 {
        let gesture = binding.gesture.to_string();
        let kind = binding.kind.to_string();
        if !matches!(
            gesture.as_str(),
            "normal" | "pressed" | "shift" | "shift_pressed" | "click" | "shift_click"
        ) {
            return Err(Error::new(binding.gesture.span(), "unknown gesture"));
        }
        if !seen.insert(gesture.clone()) {
            return Err(Error::new(
                binding.gesture.span(),
                "duplicate gesture binding",
            ));
        }
        if !matches!(kind.as_str(), "continuous" | "toggle" | "enum") {
            return Err(Error::new(
                binding.kind.span(),
                "expected `continuous`, `toggle`, or `enum`",
            ));
        }
        if matches!(gesture.as_str(), "click" | "shift_click") && kind == "continuous" {
            return Err(Error::new(
                binding.kind.span(),
                "click bindings must be `toggle` or `enum`; use `reset` for continuous values",
            ));
        }
        if let Some(accel) = &binding.accel {
            if kind != "continuous" {
                return Err(Error::new(accel.span(), "accel requires a continuous turn"));
            }
        }
        if let Some(reset) = &binding.reset {
            if kind != "continuous" || !matches!(gesture.as_str(), "normal" | "shift") {
                return Err(Error::new(
                    reset.span(),
                    "reset requires a continuous normal or shift turn",
                ));
            }
            let value = reset.base10_parse::<f64>()?;
            if !(0.0..=1.0).contains(&value) {
                return Err(Error::new(
                    reset.span(),
                    "reset must be between 0.0 and 1.0",
                ));
            }
        }
    }
    for binding in &bindings.0 {
        if binding.reset.is_some() {
            let (click, pressed) = if binding.gesture == "normal" {
                ("click", "pressed")
            } else {
                ("shift_click", "shift_pressed")
            };
            if seen.contains(click) || seen.contains(pressed) {
                return Err(Error::new(
                    binding.gesture.span(),
                    "reset reserves this layer's click and pressed turn",
                ));
            }
        }
    }

    let mut methods = Vec::new();
    for binding in bindings.0 {
        let gesture = binding.gesture.to_string();
        let is_click = matches!(gesture.as_str(), "click" | "shift_click");
        let name = match gesture.as_str() {
            "normal" => "handle_encoder_turn_normal",
            "pressed" => "handle_encoder_turn_pressed",
            "shift" => "handle_encoder_turn_shift",
            "shift_pressed" => "handle_encoder_turn_shift_pressed",
            "click" => "on_click",
            "shift_click" => "on_shift_click",
            _ => unreachable!(),
        };
        let name = format_ident!("{name}");
        let field = &binding.field;
        let message = &binding.message;
        let arg = if is_click {
            quote! { _view: &mut crate::modes::widget::WidgetView }
        } else if binding.kind == "toggle" {
            quote! { _view: &mut WidgetView, _turn: crate::modes::widget::EncoderTurn }
        } else {
            quote! { _view: &mut WidgetView, turn: crate::modes::widget::EncoderTurn }
        };
        let update = match binding.kind.to_string().as_str() {
            "continuous" => {
                if binding
                    .accel
                    .as_ref()
                    .is_some_and(|mode| mode == "center_normalized")
                {
                    quote! {
                        self.#field = (crate::modes::widget::apply_accel_center(
                            self.#field * 2.0 - 1.0, turn,
                        ) + 1.0) / 2.0;
                    }
                } else {
                    let accel_fn = if binding.accel.as_ref().is_some_and(|mode| mode == "center") {
                        format_ident!("apply_accel_center")
                    } else {
                        format_ident!("apply_accel")
                    };
                    quote! { self.#field = crate::modes::widget::#accel_fn(self.#field, turn); }
                }
            }
            "toggle" => quote! { self.#field = self.#field.next(); },
            "enum" if is_click => quote! { self.#field = self.#field.next(); },
            "enum" => quote! { self.#field = self.#field.step(turn); },
            _ => unreachable!(),
        };
        methods.push(quote! {
            #[doc = "Generated by widget_macros::gesture_bindings!"]
            fn #name(&mut self, #arg) -> Option<crate::modes::widget::DownstreamOutcome<Self::UpstreamMsg>> {
                #update
                Some(crate::modes::widget::DownstreamOutcome::default().upstream(#message(self.#field).into()))
            }
        });
        if let Some(reset) = binding.reset {
            let click = if gesture == "normal" {
                "on_click"
            } else {
                "on_shift_click"
            };
            let click = format_ident!("{click}");
            methods.push(quote! {
                #[doc = "Generated by widget_macros::gesture_bindings!"]
                fn #click(&mut self, _view: &mut crate::modes::widget::WidgetView) -> Option<crate::modes::widget::DownstreamOutcome<Self::UpstreamMsg>> {
                    self.#field = #reset;
                    Some(crate::modes::widget::DownstreamOutcome::default().upstream(#message(self.#field).into()))
                }
            });
        }
    }
    Ok(quote! { #(#methods)* })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invalid(input: &str, expected: &str) {
        let bindings: Bindings = syn::parse_str(input).unwrap();
        let error = expand(bindings).unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
    }

    fn invalid_options(input: &str, expected: &str) {
        let error = match syn::parse_str::<Bindings>(input) {
            Ok(_) => panic!("expected invalid options"),
            Err(error) => error,
        };
        assert!(error.to_string().contains(expected), "{error}");
    }

    #[test]
    fn rejects_invalid_bindings() {
        invalid(
            "normal => continuous gain: Msg::Gain, normal => enum mode: Msg::Mode",
            "duplicate",
        );
        invalid("other => continuous gain: Msg::Gain", "unknown gesture");
        invalid("click => continuous gain: Msg::Gain", "click bindings");
        invalid(
            "normal => continuous gain: Msg::Gain { reset: 1.1 }",
            "between",
        );
        invalid(
            "pressed => continuous gain: Msg::Gain { reset: 0.5 }",
            "requires",
        );
        invalid("shift => enum mode: Msg::Mode { reset: 0.5 }", "requires");
        invalid(
            "normal => continuous gain: Msg::Gain { reset: 0.5 }, pressed => enum mode: Msg::Mode",
            "reserves",
        );
        invalid("shift => continuous gain: Msg::Gain { reset: 0.5 }, shift_click => toggle mode: Msg::Mode", "reserves");
        invalid(
            "normal => toggle mode: Msg::Mode { accel: center }",
            "continuous",
        );
        invalid(
            "shift => enum mode: Msg::Mode { accel: left }",
            "continuous",
        );
        invalid(
            "click => toggle mode: Msg::Mode { accel: center }",
            "continuous",
        );
        invalid(
            "normal => continuous gain: Msg::Gain { accel: center, reset: 1.1 }",
            "between",
        );
        invalid("normal => continuous gain: Msg::Gain { reset: 0.5, accel: center }, pressed => enum mode: Msg::Mode", "reserves");
        invalid_options(
            "normal => continuous gain: Msg::Gain { accel: middle }",
            "left",
        );
        invalid_options(
            "normal => continuous gain: Msg::Gain { accel: left, accel: center }",
            "duplicate",
        );
        invalid_options(
            "normal => continuous gain: Msg::Gain { reset: 0.5, reset: 0.0 }",
            "duplicate",
        );
        invalid_options(
            "normal => continuous gain: Msg::Gain { invalid: left }",
            "expected",
        );
    }
}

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
            let reset = if input.peek(syn::token::Brace) {
                let options;
                braced!(options in input);
                let option = options.parse::<Ident>()?;
                if option != "reset" {
                    return Err(Error::new(option.span(), "expected `reset`"));
                }
                options.parse::<Token![:]>()?;
                let value = options.parse::<LitFloat>()?;
                if !options.is_empty() {
                    return Err(options.error("unexpected reset option"));
                }
                Some(value)
            } else {
                None
            };
            bindings.push(Binding {
                gesture,
                kind,
                field,
                message,
                reset,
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
            quote! { _turn: crate::modes::widget::EncoderTurn }
        } else {
            quote! { turn: crate::modes::widget::EncoderTurn }
        };
        let update = match binding.kind.to_string().as_str() {
            "continuous" => {
                quote! { self.#field = crate::modes::widget::apply_accel(self.#field, turn); }
            }
            "toggle" => quote! { self.#field = self.#field.next(); },
            "enum" if is_click => quote! { self.#field = self.#field.next(); },
            "enum" => quote! { self.#field = self.#field.step(turn); },
            _ => unreachable!(),
        };
        methods.push(quote! {
            fn #name(&mut self, #arg) -> Option<crate::modes::widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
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
                fn #click(&mut self, _view: &mut crate::modes::widget::WidgetView) -> Option<crate::modes::widget::DownstreamOutcome<Self::UpstreamMsg, Self::Snapshot>> {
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
    }
}

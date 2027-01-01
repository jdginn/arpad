//! Generates upstream handling for `BoundParam` messages.
//!
//! ```ignore
//! upstream_bindings! {
//!     state {
//!         CompMsg::CompRatio => comp1_ratio,
//!         CompMsg::Comp2Ratio => comp2_ratio,
//!     }
//!     normal {
//!         ring => CompMsg::CompRatio,
//!         line1 => CompMsg::CompRatio,
//!         line2 => CompMsg::CompRatio { raw: true },
//!     }
//!     shift {
//!         ring => CompMsg::Comp2Ratio { mode: FromCenter },
//!         line1 => CompMsg::Comp2Ratio { duration: Duration::from_secs(3) },
//!     }
//! }
//! ```
//!
//! Place the invocation inside `impl Widget`. Each state route copies the raw
//! variant payload to the named field, regardless of whether formatted text is
//! present. Each display route independently names a tuple variant of an
//! extractable `BoundParam` type. Repeat a route to connect multiple messages
//! to one element, or repeat a message to update multiple elements.
//!
//! Text uses the optional formatted value by default; when it is absent, text
//! is unchanged. `{ raw: true }` uses the payload's `Display` implementation
//! instead (including `f32::to_string()`). Line 1 is ephemeral for two seconds
//! by default; line 2 is persistent. `{ duration: expression }` makes either
//! line ephemeral for the given `std::time::Duration`.
//!
//! Ring routes use the raw `f32` value and default to `FromLeft`. Set `mode`
//! to an `EncoderRingMode` variant to override it.
//! For a normalized 0.0..=1.0 value with `FromCenter`, set
//! `normalized: true` to map the value to the ring's -1.0..=1.0 range.
//! For a discrete value whose `to_raw()` returns a normalized `f32`, use
//! `{ value: to_raw }` to route that result to the ring.
//! Ring updates are stored for their target layer and press state, even when
//! inactive or hidden. The selected ring is emitted immediately when the
//! caller supplies an index; pressed states fall back to the unpressed ring
//! until an override has been received.
//!
//! The generated method calls `handle_unbound_upstream` after processing every
//! message, passing the borrowed original message and accumulated outcome.
//! Override that trait method to add bespoke behavior, including direct
//! non-`BoundParam` messages. The generated handler does not call an existing
//! handwritten `handle_message_from_upstream`.

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{braced, Error, Expr, Ident, LitBool, Path, Result, Token};

struct StateRoute {
    message: Path,
    field: Ident,
}

struct Route {
    layer: Ident,
    element: Ident,
    message: Path,
    raw: bool,
    duration: Option<Expr>,
    mode: Option<Ident>,
    normalized: Option<bool>,
    value_method: Option<Ident>,
}

pub(crate) struct Bindings {
    state: Vec<StateRoute>,
    routes: Vec<Route>,
}

impl Parse for Bindings {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut result = Self {
            state: Vec::new(),
            routes: Vec::new(),
        };
        let mut sections = std::collections::HashSet::new();
        while !input.is_empty() {
            let section: Ident = input.parse()?;
            let section_name = section.to_string();
            if !matches!(
                section_name.as_str(),
                "state" | "normal" | "shift" | "normal_pressed" | "shift_pressed"
            ) {
                return Err(Error::new(
                    section.span(),
                    "expected state, normal, shift, normal_pressed, or shift_pressed",
                ));
            }
            if !sections.insert(section_name.clone()) {
                return Err(Error::new(section.span(), "duplicate section"));
            }
            let content;
            braced!(content in input);
            while !content.is_empty() {
                if section == "state" {
                    let message = content.parse()?;
                    content.parse::<Token![=>]>()?;
                    let field = content.parse()?;
                    result.state.push(StateRoute { message, field });
                } else {
                    let element: Ident = content.parse()?;
                    if !matches!(element.to_string().as_str(), "ring" | "line1" | "line2") {
                        return Err(Error::new(element.span(), "expected ring, line1, or line2"));
                    }
                    if section_name.ends_with("_pressed") && element != "ring" {
                        return Err(Error::new(
                            element.span(),
                            "pressed sections currently support only ring routes",
                        ));
                    }
                    content.parse::<Token![=>]>()?;
                    let message = content.parse()?;
                    let mut raw = false;
                    let mut raw_seen = false;
                    let mut duration = None;
                    let mut mode = None;
                    let mut normalized = None;
                    let mut value_method = None;
                    if content.peek(syn::token::Brace) {
                        let options;
                        braced!(options in content);
                        while !options.is_empty() {
                            let name: Ident = options.parse()?;
                            options.parse::<Token![:]>()?;
                            match name.to_string().as_str() {
                                "raw" if !raw_seen => {
                                    raw_seen = true;
                                    raw = options.parse::<LitBool>()?.value;
                                }
                                "duration" if duration.is_none() => {
                                    duration = Some(options.parse::<Expr>()?)
                                }
                                "mode" if mode.is_none() => mode = Some(options.parse::<Ident>()?),
                                "normalized" if normalized.is_none() => {
                                    normalized = Some(options.parse::<LitBool>()?.value)
                                }
                                "value" if value_method.is_none() => {
                                    let method = options.parse::<Ident>()?;
                                    if method != "to_raw" {
                                        return Err(Error::new(method.span(), "expected to_raw"));
                                    }
                                    value_method = Some(method);
                                }
                                "raw" | "duration" | "mode" | "normalized" | "value" => {
                                    return Err(Error::new(name.span(), "duplicate route option"))
                                }
                                _ => {
                                    return Err(Error::new(
                                        name.span(),
                                        "expected raw, duration, mode, normalized, or value",
                                    ))
                                }
                            }
                            if !options.is_empty() {
                                options.parse::<Token![,]>()?;
                            }
                        }
                    }
                    if element == "ring" && (raw_seen || duration.is_some()) {
                        return Err(Error::new(
                            element.span(),
                            "ring supports only mode, normalized, and value options",
                        ));
                    }
                    if element != "ring"
                        && (mode.is_some() || normalized.is_some() || value_method.is_some())
                    {
                        return Err(Error::new(
                            element.span(),
                            "mode, normalized, and value are only valid for ring routes",
                        ));
                    }
                    if normalized == Some(true)
                        && !mode.as_ref().is_some_and(|mode| mode == "FromCenter")
                    {
                        return Err(Error::new(
                            element.span(),
                            "normalized requires FromCenter mode",
                        ));
                    }
                    result.routes.push(Route {
                        layer: section.clone(),
                        element,
                        message,
                        raw,
                        duration,
                        mode,
                        normalized,
                        value_method,
                    });
                }
                if !content.is_empty() {
                    content.parse::<Token![,]>()?;
                }
            }
        }
        Ok(result)
    }
}

struct Group {
    message: Path,
    parent: Path,
    fields: Vec<Ident>,
    routes: Vec<Route>,
}

fn parent(message: &Path) -> Result<Path> {
    if message.segments.len() < 2
        || message
            .segments
            .iter()
            .any(|segment| !matches!(segment.arguments, syn::PathArguments::None))
    {
        return Err(Error::new_spanned(
            message,
            "expected a tuple variant path such as CompMsg::CompRatio",
        ));
    }
    let mut parent = message.clone();
    parent.segments.pop();
    if parent.segments.trailing_punct() {
        parent.segments.pop_punct();
    }
    Ok(parent)
}

pub(crate) fn expand(bindings: Bindings) -> Result<TokenStream> {
    let has_ring = bindings.routes.iter().any(|route| route.element == "ring");
    let mut groups: Vec<Group> = Vec::new();
    for state in bindings.state {
        let parent = parent(&state.message)?;
        let index = groups
            .iter()
            .position(|g| g.message == state.message)
            .unwrap_or_else(|| {
                groups.push(Group {
                    message: state.message,
                    parent,
                    fields: Vec::new(),
                    routes: Vec::new(),
                });
                groups.len() - 1
            });
        groups[index].fields.push(state.field);
    }
    for route in bindings.routes {
        let parent = parent(&route.message)?;
        let index = groups
            .iter()
            .position(|g| g.message == route.message)
            .unwrap_or_else(|| {
                groups.push(Group {
                    message: route.message.clone(),
                    parent,
                    fields: Vec::new(),
                    routes: Vec::new(),
                });
                groups.len() - 1
            });
        groups[index].routes.push(route);
    }
    let mut handlers = Vec::new();
    for group in groups {
        let message = group.message;
        let parent = group.parent;
        let fields = group
            .fields
            .iter()
            .map(|field| quote! { self.#field = value.clone(); });
        let mut routes = Vec::new();
        for route in group.routes {
            if route.element == "ring" {
                let mode = route
                    .mode
                    .unwrap_or_else(|| Ident::new("FromLeft", route.element.span()));
                let raw_value = if route.value_method.is_some() {
                    quote! { value.to_raw() }
                } else {
                    quote! { *value }
                };
                let value = if route.normalized == Some(true) {
                    quote! { #raw_value * 2.0 - 1.0 }
                } else {
                    raw_value
                };
                let (layer, press) = match route.layer.to_string().as_str() {
                    "normal" => (quote! { Normal }, quote! { NotPressed }),
                    "shift" => (quote! { Shift }, quote! { NotPressed }),
                    "normal_pressed" => (quote! { Normal }, quote! { Pressed }),
                    "shift_pressed" => (quote! { Shift }, quote! { Pressed }),
                    _ => unreachable!(),
                };
                routes.push(quote! {
                    {
                        let ring = crate::modes::widget::EncoderRing {
                            value: #value,
                            mode: crate::midi::v1m::EncoderRingMode::#mode,
                        };
                        if view.set_ring(
                            crate::modes::widget::Layer::#layer,
                            crate::modes::widget::PressState::#press,
                            ring,
                        ) {
                            ring_update = Some(ring);
                        }
                    }
                });
            } else {
                let element = match (
                    route.layer.to_string().as_str(),
                    route.element.to_string().as_str(),
                ) {
                    ("normal", "line1") => quote! { Line1Normal },
                    ("normal", "line2") => quote! { Line2Normal },
                    ("shift", "line1") => quote! { Line1Shift },
                    ("shift", "line2") => quote! { Line2Shift },
                    _ => unreachable!(),
                };
                let duration = match route.duration {
                    Some(duration) => quote! { Some(#duration) },
                    None if route.element == "line1" => {
                        quote! { Some(std::time::Duration::from_secs(2)) }
                    }
                    None => quote! { None },
                };
                let text = if route.raw {
                    quote! { Some(value.to_string()) }
                } else {
                    quote! { param.formatted.clone() }
                };
                routes.push(quote! {
                    if let Some(text) = #text {
                        outcome = view.apply_upstream_text(
                            outcome, crate::modes::widget::DisplayElement::#element, &text, #duration,
                        );
                    }
                });
            }
        }
        handlers.push(quote! {
            if let Some(param) = crate::modes::bound_param::TryExtract::try_extract::<#parent>(&msg) {
                if let #message(value) = &param.raw {
                    #(#fields)*
                    #(#routes)*
                }
            }
        });
    }
    let ring_start = has_ring.then(|| quote! { let mut ring_update = None; });
    let ring_finish = has_ring.then(|| {
        quote! {
            if let (Some(ring), Some(idx)) = (ring_update, _hw_idx) {
                outcome = outcome.downstream(ring.to_msg(idx));
            }
        }
    });
    Ok(quote! {
        #[doc = "Generated by widget_macros::upstream_bindings!"]
        fn handle_message_from_upstream(
            &mut self,
            view: &mut crate::modes::widget::WidgetView,
            _hw_idx: Option<usize>,
            msg: Self::UpstreamMsg,
        ) -> crate::modes::widget::UpstreamOutcome {
            let mut outcome = crate::modes::widget::UpstreamOutcome::default();
            #ring_start
            #(#handlers)*
            #ring_finish
            self.handle_unbound_upstream(view, &msg, outcome)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_error(input: &str, expected: &str) {
        let error = match syn::parse_str::<Bindings>(input) {
            Ok(_) => panic!("expected parse error"),
            Err(error) => error,
        };
        assert!(error.to_string().contains(expected), "{error}");
    }

    #[test]
    fn invalid_routes_report_errors() {
        parse_error("normal { typo => Param::Value }", "expected ring");
        parse_error("normal_pressed { line1 => Param::Value }", "only ring");
        parse_error("normal { ring => Param::Value { raw: true } }", "only mode");
        parse_error(
            "normal { line1 => Param::Value { mode: Point } }",
            "only valid for ring",
        );
        parse_error(
            "normal { line1 => Param::Value { raw: true, raw: false } }",
            "duplicate",
        );
        parse_error(
            "normal { ring => Param::Value { normalized: true } }",
            "requires FromCenter",
        );
        parse_error(
            "normal { line1 => Param::Value { normalized: true } }",
            "only valid for ring",
        );
        parse_error(
            "normal { ring => Param::Value { value: other } }",
            "expected to_raw",
        );
        parse_error(
            "normal { line1 => Param::Value { value: to_raw } }",
            "only valid for ring",
        );
        parse_error("normal {} normal {}", "duplicate section");
        let bindings: Bindings = syn::parse_str("normal { ring => Param::Value }").unwrap();
        assert!(expand(bindings).is_ok());
        let bindings: Bindings = syn::parse_str("state { Value => field }").unwrap();
        assert!(expand(bindings)
            .unwrap_err()
            .to_string()
            .contains("variant path"));
    }
}

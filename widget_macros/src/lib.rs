use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, GenericArgument, PathArguments, Type};

mod gesture;
mod upstream;

/// Generates widget gesture handlers from parameter bindings.
///
/// ```ignore
/// gesture_bindings! {
///     normal  => continuous gain: Param::Gain,
///     shift   => enum mode: Param::Mode,
///     pressed => continuous attack: Param::Attack,
///     click   => toggle bypass: Param::Bypass,
/// }
/// ```
///
/// Continuous turns use `apply_accel` by default. Specify `{ accel: left }` to
/// select it explicitly or `{ accel: center }` to use `apply_accel_center`.
/// A continuous normal or shift turn can specify `{ reset: 0.5 }`. The reset
/// must be a floating-point literal in `0.0..=1.0` and reserves that layer's
/// click and pressed turn. Conflicts within one invocation are rejected;
/// handwritten handlers or separate invocations must honor this rule too.
/// Click bindings accept `toggle` or `enum`. Generated handlers update local
/// state and send one upstream message; display and encoder-ring feedback
/// are left to upstream handling.
#[proc_macro]
pub fn gesture_bindings(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as gesture::Bindings);
    match gesture::expand(input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

/// Generates `Widget::handle_message_from_upstream` for `BoundParam` messages.
///
/// ```ignore
/// upstream_bindings! {
///     state { CompMsg::CompRatio => ratio, }
///     normal {
///         ring => CompMsg::CompRatio,
///         line1 => CompMsg::CompRatio,
///         line2 => CompMsg::CompRatio { raw: true },
///     }
/// }
/// ```
///
/// State always uses raw values. Rings use raw `f32` values and default to
/// `FromLeft` and emit at the supplied index when visible; text defaults to
/// the optional formatted value. Line 1 is
/// ephemeral (two seconds by default), and line 2 is persistent; a `duration`
/// option overrides either duration. After processing, the generated handler
/// calls `Widget::handle_unbound_upstream` with the original message and
/// accumulated outcome. See `upstream.rs` for full syntax and limitations.
#[proc_macro]
pub fn upstream_bindings(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as upstream::Bindings);
    match upstream::expand(input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

#[proc_macro_derive(TryExtract, attributes(try_extract))]
pub fn derive_try_extract(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    match expand_try_extract(input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

fn expand_try_extract(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let enum_ident = input.ident;

    let data_enum = match input.data {
        Data::Enum(data) => data,
        _ => {
            return Err(syn::Error::new_spanned(
                enum_ident,
                "TryExtract can only be derived for enums",
            ));
        }
    };

    let mut implementations = Vec::new();

    for variant in data_enum.variants {
        let is_extractable = variant
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("try_extract"));

        if !is_extractable {
            continue;
        }

        let variant_ident = variant.ident;

        let field_type = match variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                fields.unnamed.first().unwrap().ty.clone()
            }
            _ => {
                return Err(syn::Error::new_spanned(
                    variant_ident,
                    "#[try_extract] requires a tuple variant with exactly one field of type BoundParam<T>",
                ));
            }
        };

        let target_type = bound_param_inner_type(&field_type).ok_or_else(|| {
            syn::Error::new_spanned(
                field_type,
                "#[try_extract] requires the variant field to be BoundParam<T>",
            )
        })?;

        implementations.push(quote! {
            impl TryExtractImpl<#target_type> for #enum_ident {
                fn try_extract_impl(
                    &self,
                ) -> Option<BoundParam<#target_type>> {
                    match self {
                        #enum_ident::#variant_ident(bound_param) => {
                            Some(bound_param.clone())
                        }
                        _ => None,
                    }
                }
            }
        });
    }

    Ok(quote! {
        #(#implementations)*
    })
}

fn bound_param_inner_type(ty: &Type) -> Option<Type> {
    let Type::Path(type_path) = ty else {
        return None;
    };

    let segment = type_path.path.segments.last()?;

    if segment.ident != "BoundParam" {
        return None;
    }

    let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return None;
    };

    let first_argument = arguments.args.first()?;

    let GenericArgument::Type(inner_type) = first_argument else {
        return None;
    };

    Some(inner_type.clone())
}

#[proc_macro_derive(TryExtractLeaf)]
pub fn derive_try_extract_leaf(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    match expand_try_extract_leaf(input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

fn expand_try_extract_leaf(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let enum_ident = input.ident;

    let data_enum = match input.data {
        Data::Enum(data) => data,
        _ => {
            return Err(syn::Error::new_spanned(
                enum_ident,
                "TryExtractLeaf can only be derived for enums",
            ));
        }
    };

    let mut implementations = Vec::new();

    for variant in data_enum.variants {
        let variant_ident = variant.ident;

        let leaf_type = match variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                fields.unnamed.first().unwrap().ty.clone()
            }
            _ => {
                return Err(syn::Error::new_spanned(
                    variant_ident,
                    "TryExtractLeaf requires every variant to be a tuple variant with exactly one field, e.g. Variant(LeafType)",
                ));
            }
        };

        implementations.push(quote! {
            impl TryExtractLeaf<#leaf_type> for #enum_ident {
                fn try_extract_leaf(&self) -> Option<#leaf_type> {
                    match self {
                        #enum_ident::#variant_ident(value) => Some(value.clone()),
                        _ => None,
                    }
                }
            }
        });
    }

    Ok(quote! {
        #(#implementations)*
    })
}

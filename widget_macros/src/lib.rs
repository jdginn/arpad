use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, GenericArgument, PathArguments, Type};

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

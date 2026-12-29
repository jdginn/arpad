use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

#[proc_macro_derive(RotaryEnum)]
pub fn derive_rotary_enum(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let variants = match input.data {
        Data::Enum(data) => data.variants,
        _ => {
            return syn::Error::new_spanned(name, "RotaryEnum can only be derived for enums")
                .to_compile_error()
                .into();
        }
    };

    let mut idents = Vec::new();
    for v in variants.iter() {
        if !matches!(v.fields, Fields::Unit) {
            return syn::Error::new_spanned(&v.ident, "RotaryEnum only supports unit variants")
                .to_compile_error()
                .into();
        }
        idents.push(v.ident.clone());
    }

    let expanded = quote! {
        impl #name {
            const ALL: &'static [Self] = &[ #(Self::#idents),* ];

            pub fn next(self) -> Self {
                let i = Self::ALL.iter().position(|v| *v == self).unwrap();
                Self::ALL[(i + 1) % Self::ALL.len()]
            }

            pub fn prev(self) -> Self {
                let i = Self::ALL.iter().position(|v| *v == self).unwrap();
                Self::ALL[(i + Self::ALL.len() - 1) % Self::ALL.len()]
            }

            pub fn step(self, dir: EncoderTurn) -> Self {
                match dir {
                    EncoderTurn::Inc {..} => self.next(),
                    EncoderTurn::Dec {..} => self.prev(),
                }
            }

            pub fn as_str(self) -> &'static str {
                match self {
                    #(Self::#idents => stringify!(#idents)),*
                }
            }
        }
    };

    expanded.into()
}

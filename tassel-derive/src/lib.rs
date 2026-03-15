use quote::quote;
use syn::{Data, DataStruct, DeriveInput, Fields, Meta, parse_macro_input};

fn has_valid_repr(input: &DeriveInput) -> bool {
    matches!(
        input.data,
        Data::Struct(DataStruct {
            fields: Fields::Unit,
            ..
        })
    ) || input.attrs.iter().any(|attr| {
        if !attr.path().is_ident("repr") {
            return false;
        }

        match &attr.meta {
            Meta::List(list) => {
                list.tokens.to_string().contains("C")
                    || list.tokens.to_string().contains("transparent")
            }
            _ => false,
        }
    })
}

#[proc_macro_derive(Tassel)]
pub fn derive_tassel(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    if !has_valid_repr(&input) {
        return syn::Error::new_spanned(
            &input.ident,
            "Tassel can only be derived for unit, #[repr(C)], or #[repr(transparent)] structs",
        )
        .to_compile_error()
        .into();
    }

    let name = input.ident;

    let mut fields = match input.data {
        Data::Struct(data) => match data.fields {
            Fields::Named(fields) => Some(fields.named),
            Fields::Unnamed(fields) => Some(fields.unnamed),
            Fields::Unit => None,
        },
        _ => {
            return syn::Error::new_spanned(name, "Tassel can only be derived for structs")
                .to_compile_error()
                .into();
        }
    }
    .iter()
    .flatten()
    .map(|f| f.ty.clone())
    .collect::<Vec<_>>()
    .into_iter();
    let first = match fields.next() {
        Some(first) => quote! { #first },
        None => quote! { () },
    };

    quote! {
        unsafe impl ::tassel::Tassel for #name {
            const TASSEL: u128 = const {
                let mut tassel = <#first as ::tassel::Tassel>::TASSEL;
                #( tassel = ::tassel::__tassel_digest(
                    tassel,
                    <#fields as ::tassel::Tassel>::TASSEL,
                ); )*
                tassel
            };
        }
    }
    .into()
}

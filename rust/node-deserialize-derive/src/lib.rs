//! Direct map deserialization for generated schema nodes with boxed options.
//! Both derives read the same field attributes as the standalone Serde derives.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Error, Fields, LitStr, Type, parse_macro_input, spanned::Spanned};

#[proc_macro_derive(DeserializeNode, attributes(serde))]
pub fn node(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = match derive_fields(&input) {
        Ok(fields) => fields,
        Err(error) => return error.into_compile_error().into(),
    };
    quote! {
        #fields
        impl<'de> serde::Deserialize<'de> for #name {
            fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
                crate::deserialize::fields::deserialize(input, |node: &mut Self| node.options.as_mut())
            }
        }
    }.into()
}

#[proc_macro_derive(DeserializeOptions, attributes(serde))]
pub fn options(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    derive_fields(&parse_macro_input!(input as DeriveInput))
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

// Serde's camelCase rule capitalizes each word after the first, including
// when the preceding word ends in a digit.
fn camel_case(name: &str) -> String {
    let mut parts = name.trim_start_matches("r#").split('_');
    let mut result = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            result.push(first.to_ascii_uppercase());
            result.push_str(chars.as_str());
        }
    }
    result
}

fn derive_fields(input: &DeriveInput) -> syn::Result<TokenStream> {
    let name = &input.ident;
    let Data::Struct(data) = &input.data else {
        return Err(Error::new(name.span(), "expected a schema struct"));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(Error::new(name.span(), "expected named fields"));
    };
    let mut keys = Vec::new();
    let mut names = Vec::new();
    let mut required = 0u128;
    let mut arms = Vec::new();
    let mut extra = None;
    for field in &fields.named {
        let Some(ident) = &field.ident else { continue };
        let ty = &field.ty;
        let mut aliases = Vec::new();
        let mut default = false;
        let mut skip = false;
        let mut flatten = false;
        let mut custom = None;
        for attr in &field.attrs {
            if attr.path().is_ident("default") {
                return Err(Error::new(
                    attr.span(),
                    "schema defaults may differ from Serde defaults",
                ));
            }
            if !attr.path().is_ident("serde") {
                continue;
            }
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("alias") {
                    aliases.push(meta.value()?.parse::<LitStr>()?.value());
                } else if meta.path.is_ident("deserialize_with") {
                    custom = Some(meta.value()?.parse::<LitStr>()?);
                } else if meta.path.is_ident("default") {
                    default = true;
                } else if meta.path.is_ident("flatten") {
                    flatten = true;
                } else if meta.path.is_ident("skip") {
                    skip = true;
                } else if !meta.path.is_ident("skip_serializing_if") {
                    return Err(meta.error("unsupported schema field attribute"));
                } else {
                    meta.value()?.parse::<LitStr>()?;
                }
                Ok(())
            })?;
        }
        if skip {
            continue;
        }
        if flatten {
            if ident == "extra"
                && custom
                    .as_ref()
                    .is_some_and(|s| s.value() == "empty_object_is_none")
            {
                extra = Some(quote! {
                    fn extra(&mut self) -> Option<&mut Option<crate::Object>> { Some(&mut self.extra) }
                });
            } else if ident != "options" {
                return Err(Error::new(
                    ident.span(),
                    "unsupported flattened schema field",
                ));
            }
            continue;
        }

        let index = names.len();
        if index >= 128 {
            return Err(Error::new(
                ident.span(),
                "too many properties for field mask",
            ));
        }
        let optional = matches!(ty, Type::Path(path) if path.path.segments.last().is_some_and(|s| s.ident == "Option"));
        if !default && (!optional || custom.is_some()) {
            required |= 1 << index;
        }
        let key = camel_case(&ident.to_string());
        keys.push((key.clone(), index));
        names.push(key);
        keys.extend(aliases.into_iter().map(|alias| (alias, index)));

        let reader = match custom {
            Some(custom) => custom.parse::<syn::Ident>()?,
            None => syn::Ident::new("read", ident.span()),
        };
        arms.push(quote!(#index => crate::deserialize::fields::#reader(map, &mut self.#ident)));
    }
    keys.sort_unstable();
    for pair in keys.windows(2) {
        if pair[0].0 == pair[1].0 && pair[0].1 != pair[1].1 {
            return Err(Error::new(
                name.span(),
                format!("ambiguous field alias: {}", pair[0].0),
            ));
        }
    }
    let keys = keys.iter().map(|(key, index)| quote!((#key, #index)));
    Ok(quote! {
        impl crate::deserialize::fields::Fields for #name {
            const TABLE: crate::deserialize::fields::Table = crate::deserialize::fields::Table {
                keys: &[#(#keys),*],
                names: &[#(#names),*],
                required: #required,
            };
            fn read_field<'de, M: serde::de::MapAccess<'de>>(&mut self, index: usize, map: &mut M) -> Result<(), M::Error> {
                match index {
                    #(#arms,)*
                    _ => Err(serde::de::Error::custom("invalid field index")),
                }
            }
            #extra
        }
    })
}

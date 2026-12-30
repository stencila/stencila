//! Provides a `HtmlCodec` derive macro for structs and enums in Stencila Schema

use std::collections::HashMap;

use darling::{FromDeriveInput, FromField};
use inflector::Inflector;
use itertools::Itertools;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DataEnum, DeriveInput, Fields, Ident, parse_macro_input};

#[derive(FromDeriveInput)]
#[darling(attributes(html))]
struct TypeAttr {
    ident: Ident,
    data: darling::ast::Data<darling::util::Ignored, FieldAttr>,

    #[darling(default)]
    elem: Option<String>,

    #[darling(default)]
    attribs: HashMap<String, String>,
}

#[derive(FromField)]
#[darling(attributes(html))]
struct FieldAttr {
    ident: Option<Ident>,

    #[darling(default)]
    attr: Option<String>,

    #[darling(default)]
    content: bool,

    #[darling(default)]
    slot: Option<String>,

    #[darling(default)]
    flatten: bool,
}

/// Derive the `HtmlCodec` trait for a `struct` or an `enum`
#[proc_macro_derive(HtmlCodec, attributes(html))]
pub fn derive(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    use proc_macro::TokenStream;

    let input = parse_macro_input!(input as DeriveInput);

    let attr = match TypeAttr::from_derive_input(&input) {
        Ok(value) => value,
        Err(error) => {
            return TokenStream::from(error.write_errors());
        }
    };

    let tokens = match &input.data {
        Data::Struct(..) => derive_struct(attr),
        Data::Enum(data) => derive_enum(attr, data),
        Data::Union(..) => return TokenStream::new(),
    };

    TokenStream::from(tokens)
}

/// Derive the `HtmlCodec` trait for a `struct`
fn derive_struct(type_attr: TypeAttr) -> TokenStream {
    let struct_name = type_attr.ident;

    let elem = type_attr
        .elem
        .clone()
        .unwrap_or_else(|| format!("stencila-{}", struct_name.to_string().to_kebab_case()));
    let mut attrs = TokenStream::new();
    let mut children = TokenStream::new();

    for (name, value) in type_attr.attribs.iter().sorted() {
        let name = name.replace("__", "-").replace('_', ":");
        attrs.extend(quote! { context.push_attr(#name, #value); });
    }

    type_attr.data.map_struct_fields(|field| {
        let Some(name) = field.ident else { return };
        if name == "r#type" || name == "uid" {
            return;
        }

        if field.flatten {
            attrs.extend(quote! { self.#name.to_html_attrs(context); });
            children.extend(quote! { self.#name.to_html_children(context); });
        } else if let Some(slot) = field.slot {
            children.extend(quote! {
                context.push_slot(#slot, stringify!(#name), &self.#name);
            });
        } else if name == "content" || field.content {
            children.extend(quote! { self.#name.to_html(context); });
        } else {
            let attr = field.attr.unwrap_or_else(|| {
                if type_attr.elem.is_some() {
                    format!("data-{name}")
                } else {
                    name.to_string()
                }
            }).to_kebab_case();
            attrs.extend(quote! {
                stencila_codec_html_trait::HtmlAttribute::push_html_attr(&self.#name, context, #attr);
            });
        }
    });

    // Options are flattened into their parent, never wrapped in their own tag.
    if struct_name.to_string().ends_with("Options") {
        return quote! {
            impl #struct_name {
                pub fn to_html_attrs(&self, context: &mut HtmlEncodeContext) {
                    #attrs
                }
                pub fn to_html_children(&self, context: &mut HtmlEncodeContext) {
                    #children
                }
            }
        };
    }

    quote! {
        impl stencila_codec_html_trait::HtmlAttribute for #struct_name {}

        impl stencila_codec_html_trait::HtmlCodec for #struct_name {
            fn to_html(&self, context: &mut HtmlEncodeContext) {
                context.enter_elem(#elem);
                #attrs
                #children
                context.exit_elem();
            }
        }
    }
}

fn derive_enum(type_attr: TypeAttr, data: &DataEnum) -> TokenStream {
    let enum_name = type_attr.ident;
    // Untagged unions expose their numeric variant as a scalar, including in lists.
    let number = data
        .variants
        .iter()
        .any(|v| v.ident == "Number" && matches!(v.fields, Fields::Unnamed(_)))
        .then(|| {
            quote! {
                fn write_html_json(&self, bytes: &mut Vec<u8>) -> serde_json::Result<()> {
                    if let Self::Number(number) = self {
                        stencila_codec_html_trait::HtmlAttribute::write_html_json(number, bytes)
                    } else {
                        serde_json::to_writer(bytes, self)
                    }
                }
            }
        });
    let variants = data.variants.iter().map(|variant| {
        let name = &variant.ident;
        match variant.fields {
            Fields::Unit => quote!(Self::#name => context.push_text(stringify!(#name)),),
            _ => quote!(Self::#name(value) => value.to_html(context),),
        }
    });
    quote! {
        impl stencila_codec_html_trait::HtmlAttribute for #enum_name { #number }

        impl stencila_codec_html_trait::HtmlCodec for #enum_name {
            fn to_html(&self, context: &mut HtmlEncodeContext) {
                match self {
                    #(#variants)*
                }
            }
        }
    }
}

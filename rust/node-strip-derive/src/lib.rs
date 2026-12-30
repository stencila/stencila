//! Provides a `StripNode` derive macro for structs and enums in Stencila Schema

use darling::{FromDeriveInput, FromField};
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DataEnum, DeriveInput, Fields, Ident, PathSegment, Type, parse_macro_input};

#[derive(FromDeriveInput)]
#[darling(attributes(strip))]
struct TypeAttr {
    ident: Ident,
    data: darling::ast::Data<darling::util::Ignored, FieldAttr>,
}

#[derive(FromField)]
#[darling(attributes(strip))]
struct FieldAttr {
    ident: Option<Ident>,
    ty: Type,

    #[darling(default)]
    authors: bool,

    #[darling(default)]
    metadata: bool,

    #[darling(default)]
    content: bool,

    #[darling(default)]
    archive: bool,

    #[darling(default)]
    temporary: bool,

    #[darling(default)]
    code: bool,

    #[darling(default)]
    compilation: bool,

    #[darling(default)]
    execution: bool,

    #[darling(default)]
    output: bool,

    #[darling(default)]
    timestamps: bool,
}

/// Derive the `StripNode` trait for a `struct` or `enum`
#[proc_macro_derive(StripNode, attributes(strip))]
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

/// Derive the `StripNode` trait for a `struct`
fn derive_struct(type_attr: TypeAttr) -> TokenStream {
    let struct_name = type_attr.ident;

    let type_name = struct_name
        .to_string()
        .trim_end_matches("Options")
        .to_string();

    let is_options = struct_name.to_string().ends_with("Options");
    let owner = if is_options {
        quote!(owner)
    } else {
        quote!(#type_name)
    };
    let mut fields = TokenStream::new();
    type_attr.data.map_struct_fields(|field| {
        let Some(field_name) = field.ident else {
            return;
        };
        if field_name == "r#type" || field_name == "uid" {
            return;
        }

        let Type::Path(type_path) = field.ty else {
            return;
        };
        let Some(PathSegment {
            ident: field_type, ..
        }) = type_path.path.segments.last()
        else {
            return;
        };

        let scopes = [
            (field.authors, quote!(StripScope::Authors)),
            (field.metadata, quote!(StripScope::Metadata)),
            (field.content, quote!(StripScope::Content)),
            (field.archive, quote!(StripScope::Archive)),
            (field.temporary, quote!(StripScope::Temporary)),
            (field.code, quote!(StripScope::Code)),
            (field.compilation, quote!(StripScope::Compilation)),
            (field.execution, quote!(StripScope::Execution)),
            (field.output, quote!(StripScope::Output)),
            (field.timestamps, quote!(StripScope::Timestamps)),
        ]
        .into_iter()
        .filter_map(|(enabled, scope)| enabled.then_some(scope));

        let name = field_name.to_string();
        let mask = quote! { 0u16 #(| (1u16 << (#scopes as u8)))* };
        if field_type == "Option" {
            fields.extend(quote! {
                context.optional(#owner, #name, #mask, &mut self.#field_name);
            });
            return;
        }

        let reset = if matches!(
            field_type.to_string().as_str(),
            "String" | "Vec" | "HashMap" | "IndexMap"
        ) {
            quote! { self.#field_name.clear(); }
        } else {
            quote! { self.#field_name = Default::default(); }
        };
        let visit = if field_name == "options" {
            quote!(self.options.strip_options(context, #type_name);)
        } else {
            quote! {
                if !<#type_path as StripNode>::IS_LEAF {
                    self.#field_name.strip_with(context);
                }
            }
        };
        fields.extend(quote! {
            if context.matches(#owner, #name, #mask) {
                #reset
            }
            #visit
        });
    });

    if !is_options {
        return implementation(struct_name, fields);
    }

    // Multiple nodes can share this options type. Qualify its fields with
    // the containing node, without changing how nested nodes are stripped.
    let standalone = implementation(
        struct_name.clone(),
        quote!(self.strip_options(context, #type_name);),
    );
    quote! {
        #standalone
        impl #struct_name {
            pub(crate) fn strip_options(&mut self, context: &::stencila_node_strip::StripContext<'_>, owner: &str) {
                #fields
            }
        }
    }
}

fn implementation(name: Ident, body: TokenStream) -> TokenStream {
    quote! {
        impl StripNode for #name {
            fn strip(&mut self, targets: &StripTargets) -> &mut Self {
                self.strip_with(&::stencila_node_strip::StripContext::new(targets));
                self
            }

            fn strip_with(&mut self, context: &::stencila_node_strip::StripContext<'_>) {
                #body
            }
        }
    }
}

/// Derive the `StripNode` trait for an `enum`
fn derive_enum(type_attr: TypeAttr, data: &DataEnum) -> TokenStream {
    let enum_name = type_attr.ident;

    let mut variants = TokenStream::new();
    for variant in &data.variants {
        let variant_name = &variant.ident;
        let case = match &variant.fields {
            Fields::Named(..) | Fields::Unnamed(..) => quote! {
                Self::#variant_name(v) => { v.strip_with(context); },
            },
            Fields::Unit => continue,
        };
        variants.extend(case)
    }

    if variants.is_empty() {
        quote! {
            impl StripNode for #enum_name {
                const IS_LEAF: bool = true;
            }
        }
    } else {
        implementation(enum_name, quote! { match self { #variants } })
    }
}

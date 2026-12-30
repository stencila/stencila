use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Attribute, Data, DataEnum, DataStruct, DeriveInput, Fields, parse_macro_input};

/// Derive the `FromAutomerge` trait
pub fn derive(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let tokens = match &input.data {
        Data::Struct(data) => derive_struct(&input, data),
        Data::Enum(data) => derive_enum(&input, data, &input.attrs),
        Data::Union(..) => return proc_macro::TokenStream::new(),
    };

    proc_macro::TokenStream::from(tokens)
}

/// Derive the `FromAutomerge` trait for a `struct`
pub fn derive_struct(input: &DeriveInput, data: &DataStruct) -> TokenStream {
    let struct_name = &input.ident;

    let mut methods = TokenStream::new();

    // Derive `load_map` method
    let mut fields = TokenStream::new();
    for field in &data.fields {
        let field_ident = &field.ident;
        let field_name = &field_ident
            .as_ref()
            .map(|ident| ident.to_string())
            .unwrap_or_default();

        let field = if field
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("editable"))
        {
            quote! { node.#field_ident = stencila_codec_automerge_trait::editable::read(store,obj_id,stringify!(#field_ident))?; }
        } else if field_name == "r#type" {
            // Skip reading type because it is implied
            continue;
        } else if field_name == "uid" {
            // Make the ObjId for this object the node's `uid`
            quote! {
                node.uid = NodeUid::from(obj_id.to_bytes());
            }
        } else if field_name == "options" {
            // Load options from the current object (ie. options are "flattened")
            let options_name = format_ident!("{struct_name}Options");
            quote! {
                *node.options = #options_name::load_map(store, obj_id)?;
            }
        } else {
            quote! {
                node.#field_ident.load_from(store, obj_id, stringify!(#field_ident).into())?;
            }
        };

        fields.extend(field);
    }
    methods.extend(quote! {
        fn load_map<S: stencila_codec_automerge_trait::AutomergeRead>(store: &S, obj_id: &stencila_codec_automerge_trait::ObjId) -> eyre::Result<Self> {
            let mut node = Self::default();

            #fields

            Ok(node)
        }
    });

    quote! {
        impl stencila_codec_automerge_trait::FromAutomerge for #struct_name {
            #methods
        }
    }
}

/// Derive the `FromAutomerge` trait for an `enum`
pub fn derive_enum(input: &DeriveInput, data: &DataEnum, attrs: &[Attribute]) -> TokenStream {
    let enum_name = &input.ident;

    let mut methods = TokenStream::new();

    // Derive `load_map` method
    let mut cases = TokenStream::new();
    for variant in &data.variants {
        let variant_name = &variant.ident;
        let case = match &variant.fields {
            Fields::Named(..) | Fields::Unnamed(..) => quote! {
                stringify!(#variant_name) => Ok(Self::#variant_name(#variant_name::load_map(store, obj_id)?)),
            },
            Fields::Unit => quote! {
                stringify!(#variant_name) => eyre::bail!(
                    "Attempting to load unit variant `{}::{}` as map",
                    stringify!(#enum_name),
                    stringify!(#variant_name)
                ),
            },
        };
        cases.extend(case)
    }
    methods.extend(quote! {
        fn load_map<S: stencila_codec_automerge_trait::AutomergeRead>(store: &S, obj_id: &stencila_codec_automerge_trait::ObjId) -> eyre::Result<Self> {
            let Some(node_type) = stencila_codec_automerge_trait::get_type(store, obj_id)? else {
                eyre::bail!("Automerge object has no `type` property needed for loading enum `{}`", stringify!(#enum_name));
            };
            match node_type.as_str() {
                #cases
                _ => eyre::bail!("Unexpected type `{node_type}` in Automerge store for enum `{}`", stringify!(#enum_name))
            }
        }
    });

    // Derive `load_str` method for enums with all unit variants
    if data
        .variants
        .iter()
        .all(|variant| matches!(variant.fields, Fields::Unit))
    {
        methods.extend(quote! {
            fn load_str(value: &smol_str::SmolStr) -> eyre::Result<Self> {
                Ok(serde_json::from_str(&["\"", &value, "\""].concat())?)
            }
        });
    }

    // Derive `load_none` for enums that implement `Defaults` trait
    // This is like using the `#serde[default]` attr.
    // It seems that we are unable to check the `derive` attr, maybe because
    // we are "in it" at this point in the code.
    let mut impl_default = false;
    for attr in attrs {
        if attr.path().is_ident("def") {
            impl_default = true;
        }
    }
    if impl_default {
        methods.extend(quote! {
            fn load_none() -> eyre::Result<Self> {
                Ok(Self::default())
            }
        });
    }

    quote! {
        impl stencila_codec_automerge_trait::FromAutomerge for #enum_name {
            #methods
        }
    }
}

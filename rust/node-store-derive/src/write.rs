use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DataEnum, DataStruct, DeriveInput, Fields, parse_macro_input};

/// Derive the `WriteNode` trait
pub fn derive(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let tokens = match &input.data {
        Data::Struct(data) => derive_struct(&input, data),
        Data::Enum(data) => derive_enum(&input, data),
        Data::Union(..) => return proc_macro::TokenStream::new(),
    };

    proc_macro::TokenStream::from(tokens)
}

/// Derive the `WriteNode` trait for a `struct`
pub fn derive_struct(input: &DeriveInput, data: &DataStruct) -> TokenStream {
    let struct_name = &input.ident;

    let mut list_key = TokenStream::new();
    let mut fields = TokenStream::new();
    for field in &data.fields {
        let Some(name) = &field.ident else {
            continue;
        };

        if name == "uid" {
            list_key = quote! {
                fn list_key(&self) -> Option<stencila_node_store::ListKey> {
                    stencila_node_store::ObjId::try_from(self.uid.as_slice())
                        .ok()
                        .map(stencila_node_store::ListKey::Object)
                }
            };
        } else if name == "r#type" {
            fields.extend(quote! {
                use stencila_node_store::automerge::transaction::Transactable;
                store.put(obj_id, "type", stringify!(#struct_name))?;
            });
        } else if name == "options" {
            fields.extend(quote! {
                stencila_node_store::map::WriteMap::write_fields(self.options.as_ref(), store, obj_id, mode)?;
            });
        } else if field
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("editable"))
        {
            fields.extend(quote! {
                crate::editable::write(&self.#name, store, obj_id, stringify!(#name))?;
            });
        } else {
            fields.extend(quote! {
                stencila_node_store::WriteNode::write_field(&self.#name, store, obj_id, stringify!(#name), mode)?;
            });
        }
    }

    quote! {
        impl stencila_node_store::map::WriteMap for #struct_name {
            fn write_fields(&self, store: &mut stencila_node_store::WriteStore, obj_id: &stencila_node_store::ObjId, mode: stencila_node_store::map::WriteMode) -> eyre::Result<()> {
                #fields
                Ok(())
            }
        }

        impl stencila_node_store::WriteNode for #struct_name {
            #list_key

            fn sync_map(&self, store: &mut stencila_node_store::WriteStore, obj_id: &stencila_node_store::ObjId) -> eyre::Result<()> {
                use stencila_node_store::map::{WriteMap, WriteMode};
                self.write_fields(store, obj_id, WriteMode::Sync)
            }

            fn insert_into(&self, store: &mut stencila_node_store::WriteStore, obj_id: &stencila_node_store::ObjId) -> eyre::Result<()> {
                use stencila_node_store::map::{WriteMap, WriteMode};
                self.write_fields(store, obj_id, WriteMode::Insert)
            }

            fn insert_prop(&self, store: &mut stencila_node_store::WriteStore, obj_id: &stencila_node_store::ObjId, prop: stencila_node_store::Prop) -> eyre::Result<()> {
                stencila_node_store::map::insert_map(self, store, obj_id, prop)
            }

            fn put_prop(&self, store: &mut stencila_node_store::WriteStore, obj_id: &stencila_node_store::ObjId, prop: stencila_node_store::Prop) -> eyre::Result<()> {
                stencila_node_store::map::put_map(self, store, obj_id, prop)
            }
        }
    }
}

/// Derive the `WriteNode` trait for an `enum`
pub fn derive_enum(input: &DeriveInput, data: &DataEnum) -> TokenStream {
    let enum_name = &input.ident;

    let mut methods = TokenStream::new();

    let keys = data.variants.iter().map(|variant| {
        let name = &variant.ident;
        match variant.fields {
            Fields::Unit => quote! {
                Self::#name => Some(stencila_node_store::ListKey::String(stringify!(#name).into())),
            },
            _ => quote! {
                Self::#name(value) => value.list_key(),
            },
        }
    });
    methods.extend(quote! {
        fn list_key(&self) -> Option<stencila_node_store::ListKey> {
            match self {
                #(#keys)*
            }
        }
    });

    // Derive `sync_map` method
    let mut cases = TokenStream::new();
    for variant in &data.variants {
        let variant_name = &variant.ident;
        let case = match &variant.fields {
            Fields::Named(..) | Fields::Unnamed(..) => quote! {
                Self::#variant_name(variant) => variant.sync_map(store, obj_id),
            },
            Fields::Unit => quote! {
                Self::#variant_name => eyre::bail!(
                    "Attempting to dump unit variant `{}::{}` as an Automerge object",
                    stringify!(#enum_name),
                    stringify!(#variant_name)
                ),
            },
        };
        cases.extend(case)
    }
    methods.extend(quote! {
        fn sync_map(&self, store: &mut stencila_node_store::WriteStore, obj_id: &stencila_node_store::ObjId) -> eyre::Result<()> {
            match self {
                #cases
            }
        }
    });

    // Derive `insert_prop` method
    let mut cases = TokenStream::new();
    for variant in &data.variants {
        let variant_name = &variant.ident;
        let case = match &variant.fields {
            Fields::Named(..) | Fields::Unnamed(..) => quote! {
                Self::#variant_name(variant) => variant.insert_prop(store, obj_id, prop),
            },
            Fields::Unit => quote! {
                Self::#variant_name => stringify!(#variant_name).to_string().insert_prop(store, obj_id, prop),
            },
        };
        cases.extend(case)
    }
    methods.extend(quote! {
        fn insert_prop(&self, store: &mut stencila_node_store::WriteStore, obj_id: &stencila_node_store::ObjId, prop: stencila_node_store::Prop) -> eyre::Result<()> {
            match self {
                #cases
            }
        }
    });

    // Derive `put_prop` method
    let mut cases = TokenStream::new();
    for variant in &data.variants {
        let variant_name = &variant.ident;
        let case = match &variant.fields {
            Fields::Named(..) | Fields::Unnamed(..) => quote! {
                Self::#variant_name(variant) => variant.put_prop(store, obj_id, prop),
            },
            Fields::Unit => quote! {
                Self::#variant_name => stringify!(#variant_name).to_string().put_prop(store, obj_id, prop),
            },
        };
        cases.extend(case)
    }
    methods.extend(quote! {
        fn put_prop(&self, store: &mut stencila_node_store::WriteStore, obj_id: &stencila_node_store::ObjId, prop: stencila_node_store::Prop) -> eyre::Result<()> {
            match self {
                #cases
            }
        }
    });

    quote! {
        impl stencila_node_store::WriteNode for #enum_name {
            #methods
        }
    }
}

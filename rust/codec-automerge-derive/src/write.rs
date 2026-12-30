use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DataEnum, DataStruct, DeriveInput, Fields, parse_macro_input};

/// Derive the `ToAutomerge` trait
pub fn derive(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let tokens = match &input.data {
        Data::Struct(data) => derive_struct(&input, data),
        Data::Enum(data) => derive_enum(&input, data),
        Data::Union(..) => return proc_macro::TokenStream::new(),
    };

    proc_macro::TokenStream::from(tokens)
}

/// Derive the `ToAutomerge` trait for a `struct`
pub fn derive_struct(input: &DeriveInput, data: &DataStruct) -> TokenStream {
    let struct_name = &input.ident;
    let properties = property_methods(quote! {
        stencila_codec_automerge_trait::map::write_map(self, store, obj_id, prop, mode)
    });

    let mut list_key = TokenStream::new();
    let mut fields = TokenStream::new();
    for field in &data.fields {
        let Some(name) = &field.ident else {
            continue;
        };

        if name == "uid" {
            list_key = quote! {
                fn list_key(&self) -> Option<stencila_codec_automerge_trait::ListKey> {
                    stencila_codec_automerge_trait::ObjId::try_from(self.uid.as_slice())
                        .ok()
                        .map(stencila_codec_automerge_trait::ListKey::Object)
                }
            };
        } else if name == "r#type" {
            fields.extend(quote! {
                use stencila_codec_automerge_trait::automerge::transaction::Transactable;
                store.put(obj_id, "type", stringify!(#struct_name))?;
            });
        } else if name == "options" {
            fields.extend(quote! {
                stencila_codec_automerge_trait::map::WriteMap::write_fields(self.options.as_ref(), store, obj_id, mode)?;
            });
        } else if field
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("editable"))
        {
            fields.extend(quote! {
                stencila_codec_automerge_trait::editable::write(&self.#name, store, obj_id, stringify!(#name))?;
            });
        } else {
            fields.extend(quote! {
                stencila_codec_automerge_trait::ToAutomerge::write_field(&self.#name, store, obj_id, stringify!(#name), mode)?;
            });
        }
    }

    quote! {
        impl stencila_codec_automerge_trait::map::WriteMap for #struct_name {
            fn write_fields(&self, store: &mut stencila_codec_automerge_trait::AutomergeDoc, obj_id: &stencila_codec_automerge_trait::ObjId, mode: stencila_codec_automerge_trait::map::WriteMode) -> eyre::Result<()> {
                #fields
                Ok(())
            }
        }

        impl stencila_codec_automerge_trait::ToAutomerge for #struct_name {
            #list_key

            fn sync_map(&self, store: &mut stencila_codec_automerge_trait::AutomergeDoc, obj_id: &stencila_codec_automerge_trait::ObjId) -> eyre::Result<()> {
                use stencila_codec_automerge_trait::map::{WriteMap, WriteMode};
                self.write_fields(store, obj_id, WriteMode::Sync)
            }

            fn insert_into(&self, store: &mut stencila_codec_automerge_trait::AutomergeDoc, obj_id: &stencila_codec_automerge_trait::ObjId) -> eyre::Result<()> {
                use stencila_codec_automerge_trait::map::{WriteMap, WriteMode};
                self.write_fields(store, obj_id, WriteMode::Insert)
            }

            #properties
        }
    }
}

/// Derive the `ToAutomerge` trait for an enum.
pub fn derive_enum(input: &DeriveInput, data: &DataEnum) -> TokenStream {
    let enum_name = &input.ident;

    // For string enums, share one lookup between list reconciliation, writes
    // and the diagnostic for a unit variant used as the document root.
    let units = data
        .variants
        .iter()
        .all(|v| matches!(v.fields, Fields::Unit));
    let names = data.variants.iter().map(|v| &v.ident);
    let lookup = units.then(|| {
        quote! {
            impl #enum_name {
                fn automerge_variant_name(&self) -> &'static str {
                    match self {
                        #(Self::#names => stringify!(#names),)*
                    }
                }
            }
        }
    });

    let (keys, sync, write) = if units {
        (
            quote!(self.automerge_variant_name().list_key()),
            quote!(stencila_codec_automerge_trait::unit_map_error(
                stringify!(#enum_name),
                self.automerge_variant_name()
            )),
            quote!(
                self.automerge_variant_name()
                    .write_prop(store, obj_id, prop, mode)
            ),
        )
    } else {
        let mut keys = TokenStream::new();
        let mut sync = TokenStream::new();
        let mut write = TokenStream::new();
        for variant in &data.variants {
            let name = &variant.ident;
            if matches!(variant.fields, Fields::Unit) {
                keys.extend(quote!(Self::#name => stringify!(#name).list_key(),));
                sync.extend(quote! {
                    Self::#name => stencila_codec_automerge_trait::unit_map_error(
                        stringify!(#enum_name), stringify!(#name)
                    ),
                });
                write.extend(
                    quote!(Self::#name => stringify!(#name).write_prop(store, obj_id, prop, mode),),
                );
            } else {
                keys.extend(quote!(Self::#name(value) => value.list_key(),));
                sync.extend(quote!(Self::#name(value) => value.sync_map(store, obj_id),));
                write.extend(
                    quote!(Self::#name(value) => value.write_prop(store, obj_id, prop, mode),),
                );
            }
        }
        (
            quote!(match self { #keys }),
            quote!(match self { #sync }),
            quote!(match self { #write }),
        )
    };

    let properties = property_methods(write);
    quote! {
        #lookup
        impl stencila_codec_automerge_trait::ToAutomerge for #enum_name {
            fn list_key(&self) -> Option<stencila_codec_automerge_trait::ListKey> {
                #keys
            }

            fn sync_map(&self, store: &mut stencila_codec_automerge_trait::AutomergeDoc, obj_id: &stencila_codec_automerge_trait::ObjId) -> eyre::Result<()> {
                #sync
            }

            #properties
        }
    }
}

/// Both public operations enter the same generated traversal.
fn property_methods(write: TokenStream) -> TokenStream {
    quote! {
        fn write_prop(
            &self,
            store: &mut stencila_codec_automerge_trait::AutomergeDoc,
            obj_id: &stencila_codec_automerge_trait::ObjId,
            prop: stencila_codec_automerge_trait::Prop,
            mode: stencila_codec_automerge_trait::map::WriteMode,
        ) -> eyre::Result<()> {
            #write
        }

        fn insert_prop(
            &self,
            store: &mut stencila_codec_automerge_trait::AutomergeDoc,
            obj_id: &stencila_codec_automerge_trait::ObjId,
            prop: stencila_codec_automerge_trait::Prop,
        ) -> eyre::Result<()> {
            self.write_prop(store, obj_id, prop, stencila_codec_automerge_trait::map::WriteMode::Insert)
        }

        fn put_prop(
            &self,
            store: &mut stencila_codec_automerge_trait::AutomergeDoc,
            obj_id: &stencila_codec_automerge_trait::ObjId,
            prop: stencila_codec_automerge_trait::Prop,
        ) -> eyre::Result<()> {
            self.write_prop(store, obj_id, prop, stencila_codec_automerge_trait::map::WriteMode::Sync)
        }
    }
}

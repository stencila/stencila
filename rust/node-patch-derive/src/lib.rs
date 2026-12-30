//! Provides the `PatchNode` derive macro for structs and enums in Stencila Schema

use darling::{FromDeriveInput, FromField, ast::Data as AstData, util::Ignored};
use inflector::Inflector;
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Data, DataEnum, DeriveInput, Fields, Ident, Path, Type, parse_macro_input, parse_str};

use stencila_format::Format;

#[derive(FromDeriveInput)]
#[darling(attributes(patch))]
struct TypeAttr {
    ident: Ident,
    data: AstData<Ignored, FieldAttr>,

    authors_on: Option<String>,

    #[darling(default)]
    authors_take: bool,

    apply_with: Option<String>,
}

#[derive(FromField)]
#[darling(attributes(patch), forward_attrs(editable))]
struct FieldAttr {
    attrs: Vec<syn::Attribute>,
    ident: Option<Ident>,

    ty: Type,

    #[darling(multiple, rename = "format")]
    formats: Vec<String>,
}

/// Derive the `PatchNode` trait for a `struct` or an `enum`
#[proc_macro_derive(PatchNode, attributes(patch))]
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

/// Return true when a field type is syntactically an `Option<T>`.
///
/// This keeps generated code for optional `id` fields separate from required
/// string IDs such as `GraphNode.id`.
fn is_option(ty: &Type) -> bool {
    let Type::Path(path) = ty else {
        return false;
    };

    path.path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "Option")
}

/// Derive the `PatchNode` trait for a `struct`
fn derive_struct(type_attr: TypeAttr) -> TokenStream {
    let struct_name = type_attr.ident;

    let is_options = struct_name.to_string().ends_with("Options");
    let mut has_options = false;

    let mut authorship_fields = TokenStream::new();
    let mut score_fields = TokenStream::new();
    let mut identity = TokenStream::new();
    let mut diff_fields = TokenStream::new();
    let mut apply_fields = TokenStream::new();

    type_attr.data.map_struct_fields(|field_attr| {
        let Some(field_name) = field_attr.ident else {
            return;
        };
        if field_name == "r#type" || field_name == "uid" {
            return;
        }

        // Options are flattened for lookup, but excluded from comparison and diffing.
        if field_name == "options" {
            has_options = true;
            return;
        }

        // Authors field is not patched
        if field_name == "authors" {
            return;
        }

        let property = Ident::new(
            &field_name.to_string().replace("r#", "").to_pascal_case(),
            Span::call_site(),
        );

        let editable = !field_attr.attrs.is_empty();
        if !is_options && !editable && field_name != "id" {
            authorship_fields.extend(quote! {
                self.#field_name.authorship(context)?;
            });
        }

        let kind = if editable { quote!(Editable) } else { quote!(Node) };
        apply_fields.extend(quote! {
            NodeProperty::#property => Ok(crate::patch::fields::Field::#kind(&mut self.#field_name)),
        });

        // Parents only delegate patch lookup and application to flattened options.
        if is_options {
            return;
        }
        // Diffing related methods are conditionally implemented based on the format
        let field_diffed = if field_attr.formats.contains(&"all".to_string()) {
            // Field should be diffed for all formats
            quote! { true }
        } else {
            // Field should be diffed if the context has no, or lossless format, or if
            // the context format is explicitly listed.
            let mut condition = quote! {
                context.format_is_lossless()
            };

            let formats = field_attr.formats.iter().fold(TokenStream::new(), |mut tokens, format| {
                let format = Format::from_name(format);
                if let Some(format) = match format {
                    Format::Docx => Some(quote!(Format::Docx)),
                    Format::Ipynb => Some(quote!(Format::Ipynb)),
                    Format::Koenig => Some(quote!(Format::Koenig)),
                    Format::Latex => Some(quote!(Format::Latex)),
                    Format::Lexical => Some(quote!(Format::Lexical)),
                    Format::Markdown => Some(quote!(Format::Markdown)),
                    Format::Myst => Some(quote!(Format::Myst)),
                    Format::Qmd => Some(quote!(Format::Qmd)),
                    Format::Smd => Some(quote!(Format::Smd)),
                    Format::Tiptap => Some(quote!(Format::Tiptap)),
                    _ => None
                } {
                    if !tokens.is_empty() {
                        tokens.extend(quote! {|});
                    }
                    tokens.extend(format);
                };

                tokens
            });

            if !formats.is_empty() {
                condition.extend(quote!{
                    || matches!(context.format, Some(#formats))
                });
            }

            condition
        };

        if editable {
            score_fields.extend(quote! {
                if #field_diffed {
                    fields.push(crate::editable::similarity(&self.#field_name, &other.#field_name));
                }
            });
            diff_fields.extend(quote! {
                if #field_diffed {
                    context.diff_text(NodeProperty::#property, &self.#field_name, &other.#field_name)?;
                }
            });
            return;
        }

        if field_name == "id" {
            let ids = if is_option(&field_attr.ty) {
                quote!(self.id.as_deref().unwrap_or_default(), other.id.as_deref().unwrap_or_default())
            } else {
                quote!(self.id.as_str(), other.id.as_str())
            };
            score_fields.extend(quote! {
                if (#field_diffed) && fields.score_id(#ids, mode, self.minimum_similarity(), self.maximum_similarity()) {
                    return Ok(self.maximum_similarity());
                }
            });
            identity = quote! {
                fn alignment_is_identity(&self, other: &Self, context: &mut PatchContext) -> Result<bool> {
                    Ok((#field_diffed) && crate::patch::same_id(#ids))
                }

                fn alignment_has_identity(&self, _other: &Self, context: &mut PatchContext) -> Result<bool> {
                    Ok(#field_diffed)
                }
            };
        } else {
            score_fields.extend(quote! {
                if #field_diffed {
                    fields.push(mode.score(&self.#field_name, &other.#field_name, context)?);
                }
            });
        }

        diff_fields.extend(quote! {
            if #field_diffed {
                context.diff_property(NodeProperty::#property, &self.#field_name, &other.#field_name)?;
            }
        });
    });

    let call_update_and_release_authors = |overwrite: bool| {
        if let Some(authors_on) = &type_attr.authors_on {
            let authors = if authors_on == "options" {
                quote! { self.options.authors }
            } else {
                quote! { self.authors }
            };

            let take = type_attr.authors_take;

            (
                quote! {
                    let authors_taken = context.update_authors(&mut #authors, #take, #overwrite);
                },
                quote! {
                    if authors_taken { context.release_authors() };
                },
            )
        } else {
            (TokenStream::new(), TokenStream::new())
        }
    };

    // Special implementations for node types that belong to
    // properties that are not `Block`s or `Inline`s.
    let to_from_value = if struct_name == "SuggestionBlock" {
        quote! {
            fn to_value(&self) -> Result<PatchValue> {
                Ok(PatchValue::#struct_name(self.clone()))
            }

            fn from_value(value: PatchValue) -> Result<Self> {
                match value {
                    PatchValue::#struct_name(me) => Ok(me),
                    PatchValue::Json(json) => Ok(serde_json::from_value(json)?),
                    _ => bail!("Invalid value for `{}`", stringify!(#struct_name)),
                }
            }
        }
    } else {
        TokenStream::new()
    };

    let authors = if let Some(authors_on) = &type_attr.authors_on {
        let authors = if authors_on == "options" {
            quote! { self.options.authors }
        } else {
            quote! { self.authors }
        };

        quote! {
            fn authors(&self) -> Option<Vec<Author>> {
                #authors.clone()
            }
        }
    } else {
        TokenStream::new()
    };

    let authorship = if type_attr.authors_on.is_some() || !authorship_fields.is_empty() {
        let (call_update_authors, call_release_authors) = call_update_and_release_authors(true);
        quote! {
            fn authorship(&mut self, context: &mut PatchContext) -> Result<()> {
                #call_update_authors

                #authorship_fields

                #call_release_authors

                Ok(())
            }
        }
    } else {
        TokenStream::new()
    };

    let (score, comparison) = if score_fields.is_empty() {
        (TokenStream::new(), TokenStream::new())
    } else {
        (
            quote! {
                impl #struct_name {
                    fn patch_score(&self, other: &Self, context: &mut PatchContext, mode: crate::patch::Comparison) -> Result<f32> {
                        let mut fields = crate::patch::Similarity::default();
                        #score_fields
                        Ok(fields.mean_or(self.minimum_similarity()))
                    }
                }
            },
            quote! {
                fn similarity(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
                    self.patch_score(other, context, crate::patch::Comparison::Similarity)
                }

                fn alignment(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
                    self.patch_score(other, context, crate::patch::Comparison::Alignment)
                }
            },
        )
    };

    let diff = if !diff_fields.is_empty() {
        quote! {
            fn diff(&self, other: &Self, context: &mut PatchContext) -> Result<()> {
                #diff_fields
                Ok(())
            }
        }
    } else {
        TokenStream::new()
    };

    let match_target = (!is_options).then(|| {
        quote! {
            if patch.node_id.as_ref().is_none_or(|id| id == &self.node_id()) {
                return patch.apply(self, context);
            }
        }
    });

    let unmatched = if has_options {
        quote!(self.options.field(property))
    } else {
        quote!(Err(stringify!(#struct_name)))
    };

    let apply = {
        let call_apply_with = match &type_attr.apply_with {
            Some(apply_with) => {
                let func =
                    parse_str::<Path>(apply_with).expect("invalid patch `apply_with` option");
                quote! {
                    if #func(self, path, &op, context)? {
                        return Ok(())
                    }
                }
            }
            None => TokenStream::new(),
        };

        let (call_update_authors, call_release_authors) = call_update_and_release_authors(false);

        quote! {
            fn apply(&mut self, path: &mut NodePath, op: PatchOp, context: &mut PatchContext) -> Result<()> {
                #call_apply_with
                #call_update_authors
                let result = context.apply_property(self, stringify!(#struct_name), path, op);
                #call_release_authors
                result
            }
        }
    };

    quote! {
        #score

        impl crate::patch::fields::PatchFields for #struct_name {
            fn field(&mut self, property: NodeProperty) -> Result<crate::patch::fields::Field<'_>, &'static str> {
                match property {
                    #apply_fields
                    _ => #unmatched,
                }
            }
        }

        impl PatchNode for #struct_name {
            #to_from_value
            #authors
            #authorship
            #comparison
            #identity
            #diff

            fn patch(&mut self, patch: &mut Patch, context: &mut PatchContext) -> Result<bool> {
                #match_target
                context.patch_children(self, patch, <Self as InspectType>::DIRECT_PROPERTIES, <Self as InspectType>::OPTION_PROPERTIES)
            }

            #apply
        }
    }
}

/// Derive the `PatchNode` trait for an `enum`
fn derive_enum(type_attr: TypeAttr, data: &DataEnum) -> TokenStream {
    let enum_name = type_attr.ident;

    let mut is_unit = false;
    let mut authors_variants = TokenStream::new();
    let mut authorship_variants = TokenStream::new();
    let mut similarity_variants = TokenStream::new();
    let mut alignment_variants = TokenStream::new();
    let mut alignment_identity_variants = TokenStream::new();
    let mut alignment_has_identity_variants = TokenStream::new();
    let mut diff_variants = TokenStream::new();
    let mut patch_variants = TokenStream::new();
    let mut apply_variants = TokenStream::new();
    for variant in &data.variants {
        let variant_name = &variant.ident;

        match &variant.fields {
            Fields::Named(..) | Fields::Unnamed(..) => {
                authors_variants.extend(quote! {
                    Self::#variant_name(me) => me.authors(),
                });
                authorship_variants.extend(quote! {
                    Self::#variant_name(me) => me.authorship(context),
                });
                similarity_variants.extend(quote! {
                    (Self::#variant_name(me), Self::#variant_name(other)) => me.similarity(other, context),
                });
                alignment_variants.extend(quote! {
                    (Self::#variant_name(me), Self::#variant_name(other)) => me.alignment(other, context),
                });
                alignment_identity_variants.extend(quote! {
                    (Self::#variant_name(me), Self::#variant_name(other)) => me.alignment_is_identity(other, context),
                });
                alignment_has_identity_variants.extend(quote! {
                    (Self::#variant_name(me), Self::#variant_name(other)) => me.alignment_has_identity(other, context),
                });
                diff_variants.extend(quote! {
                    (Self::#variant_name(me), Self::#variant_name(other)) => me.diff(other, context),
                });
                patch_variants.extend(quote! {
                    Self::#variant_name(me) => me.patch(patch, context),
                });
                apply_variants.extend(quote! {
                    Self::#variant_name(me) => me.apply(path, op, context),
                });
            }
            Fields::Unit => {
                is_unit = true;
                authors_variants.extend(quote! {
                    Self::#variant_name => None,
                });
                authorship_variants.extend(quote! {
                    Self::#variant_name => Ok(()),
                });
                similarity_variants.extend(quote! {
                    (Self::#variant_name, Self::#variant_name) => Ok(1.0),
                });
                alignment_variants.extend(quote! {
                    (Self::#variant_name, Self::#variant_name) => Ok(1.0),
                });
                alignment_identity_variants.extend(quote! {
                    (Self::#variant_name, Self::#variant_name) => Ok(false),
                });
                alignment_has_identity_variants.extend(quote! {
                    (Self::#variant_name, Self::#variant_name) => Ok(false),
                });
                diff_variants.extend(quote! {
                    (Self::#variant_name, Self::#variant_name) => Ok(()),
                });
            }
        };
    }

    let (patch, apply) = if is_unit {
        (
            quote! {
                Ok(false)
            },
            quote! {
                if let PatchOp::Set(value) = op {
                    *self = Self::from_value(value)?;
                    Ok(())
                } else {
                    bail!("Invalid op for enum `{}`", stringify!(#enum_name));
                }
            },
        )
    } else {
        (
            quote! {
                match self {
                    #patch_variants
                }
            },
            quote! {
                match self {
                    #apply_variants
                }
            },
        )
    };

    let (to_value, from_value) = match enum_name.to_string().as_str() {
        "Inline" | "Block" | "Node" => (
            quote! {
                Ok(PatchValue::#enum_name(self.clone()))
            },
            quote! {
                match value {
                    PatchValue::#enum_name(value) => Ok(value),
                    PatchValue::Json(value) => Ok(serde_json::from_value(value)?),
                    _ => bail!("Invalid value for `{}`", stringify!(#enum_name))
                }
            },
        ),
        _ => {
            if is_unit {
                (
                    quote! {
                        Ok(PatchValue::String(self.to_string()))
                    },
                    quote! {
                        match value {
                            PatchValue::Json(json) => Ok(serde_json::from_value(json)?),
                            PatchValue::String(string) => Ok(string.parse()?),
                            _ => bail!("Invalid patch value for unit enum `{}`", stringify!(#enum_name))
                        }
                    },
                )
            } else {
                (
                    quote! {
                        Ok(PatchValue::Json(serde_json::to_value(self)?))
                    },
                    quote! {
                        match value {
                            PatchValue::Json(json) => Ok(serde_json::from_value(json)?),
                            _ => bail!("Invalid patch value for enum `{}`", stringify!(#enum_name))
                        }
                    },
                )
            }
        }
    };

    quote! {
        impl PatchNode for #enum_name {
            fn authors(&self) -> Option<Vec<Author>> {
                match self {
                    #authors_variants
                }
            }

            fn authorship(&mut self, context: &mut PatchContext) -> Result<()> {
                match self {
                    #authorship_variants
                }
            }

            fn to_value(&self) -> Result<PatchValue> {
                #to_value
            }

            fn from_value(value: PatchValue) -> Result<Self> {
                #from_value
            }

            fn similarity(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
                match (self, other) {
                    // Same variants
                    #similarity_variants
                    // Different variants: zero similarity
                    _ => Ok(0.0)
                }
            }

            fn alignment(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
                match (self, other) {
                    // Same variants
                    #alignment_variants
                    // Different variants: zero similarity
                    _ => Ok(0.0)
                }
            }

            fn alignment_is_identity(&self, other: &Self, context: &mut PatchContext) -> Result<bool> {
                match (self, other) {
                    // Same variants
                    #alignment_identity_variants
                    // Different variants: no shared identity
                    _ => Ok(false)
                }
            }

            fn alignment_has_identity(&self, other: &Self, context: &mut PatchContext) -> Result<bool> {
                match (self, other) {
                    // Same variants
                    #alignment_has_identity_variants
                    // Different variants: no shared identity field
                    _ => Ok(false)
                }
            }

            fn diff(&self, other: &Self, context: &mut PatchContext) -> Result<()> {
                match (self, other) {
                    // Same variants
                    #diff_variants
                    // Different variants: set with other
                    _ => {
                        context.op_set(other.to_value()?);
                        Ok(())
                    }
                }
            }

            fn patch(&mut self, patch: &mut Patch, context: &mut PatchContext) -> Result<bool> {
                #patch
            }

            fn apply(&mut self, path: &mut NodePath, op: PatchOp, context: &mut PatchContext) -> Result<()> {
                #apply
            }
        }
    }
}

use convert_case::{
    Case::{Pascal, Snake},
    Casing,
};
use proc_macro2::Span;
use quote::{ToTokens, format_ident, quote};
use syn::{Ident, Type};

use crate::{
    build_src::file::{SchemaData, SchemaType, Schemas, TypeContainer},
    fix_rust_keywords, ident_to_type,
};

pub fn generate_schemas(schemas: &Schemas) -> proc_macro2::TokenStream {
    let mut structures: Vec<proc_macro2::TokenStream> = Vec::with_capacity(schemas.len());

    for (name, schema) in schemas {
        let resolved_name = name.to_case(Pascal);
        let name_ident = Ident::new(&resolved_name, Span::call_site());

        match schema {
            SchemaData::Enum { _type, _enum } => {
                assert_eq!(
                    SchemaType::String,
                    *_type,
                    "Currently all enums are strings so we only support that until further changes"
                );

                structures.push(generate_string_enum(&name_ident, &_enum));
            }
            SchemaData::Properties { _type, properties } => {
                assert_eq!(
                    &SchemaType::Object,
                    _type,
                    "root 'properties' must be of type Object"
                );
                structures.push(generate_struct(&resolved_name, properties, schemas));
            }
            _ => unimplemented!(
                "root types can't be anything other than enum(Enum) and properties(Struct)"
            ),
        }
    }

    quote! {
        #( #structures )*
    }
}

fn generate_string_enum(name: &Ident, variants: &[String]) -> proc_macro2::TokenStream {
    let mut resolved_variants = Vec::with_capacity(variants.len());

    for var in variants {
        let named = var.to_case(Pascal);
        let named_ident = Ident::new(&named, Span::call_site());
        resolved_variants.push(quote! {
            #[serde(rename = #var)]
            #named_ident
        });
    }

    quote! {
        #attrs
        pub enum #name {
            #( #resolved_variants, )*
        }
    }
}

fn generate_struct(
    name: &str,
    properties: &Schemas,
    all_schemas: &Schemas,
) -> proc_macro2::TokenStream {
    let mut fields: Vec<proc_macro2::TokenStream> = Vec::with_capacity(properties.len());
    let mut renames: Vec<proc_macro2::TokenStream> = Vec::new();
    let mut extra: Vec<proc_macro2::TokenStream> = Vec::new();

    let mut can_be_default = true;
    for (field_name, data) in properties {
        let mut field_name = field_name.to_string();
        fix_rust_keywords(&mut field_name);

        let snaked = field_name.to_case(Snake);
        let name_ident = Ident::new(&snaked, Span::call_site());

        // if the name didnt change we dont need to add an attr so check for that
        let diff_name = field_name != snaked;
        let rename_attr = if diff_name {
            quote! { #[serde(rename = #field_name)] }
        } else {
            quote! {}
        };
        renames.push(rename_attr);

        let ty = data_to_type(
            data,
            all_schemas,
            name,
            &field_name,
            &mut can_be_default,
            &mut extra,
        );

        match data {
            SchemaData::Items { _type: _, items: _ } => {
                fields.push(quote! {
                    #[serde(default)]
                    pub #name_ident: #ty
                });
            }
            _ => {
                fields.push(quote! {
                    pub #name_ident: #ty
                });
            }
        }
    }

    // if a struct didnt contain any enum fields and only simple & clear types
    // we can add a default for a nice QoL when constructing.
    // we cant have a sensible default for enums so we cant default on anything that has them
    // which is enum types and multiple type lists which generate their own enum
    let default_attr = if can_be_default {
        quote! { #[derive(Default)] }
    } else {
        quote! {}
    };

    let name_ident = Ident::new(name, Span::call_site());
    quote! {
        #(#extra)*

        #attrs
        #default_attr
        pub struct #name_ident {
            #(
                #renames
                #fields,
            )*
        }
    }
}

#[allow(non_camel_case_types)]
struct attrs;

impl ToTokens for attrs {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(quote! {
            #[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
        });
    }
}

pub fn data_to_type(
    data: &SchemaData,
    schemas: &Schemas,
    container_name: &str,
    field_name: &str,
    can_be_default: &mut bool,
    extra_generated: &mut Vec<proc_macro2::TokenStream>,
) -> Type {
    match data {
        SchemaData::Type { _type } => {
            match _type {
                TypeContainer::Single(t) => t.single_type(),
                TypeContainer::Multiple(ts) => {
                    // Since there are multiple types it may accept as a type here
                    // We have to create a unique enum to this field that conforms to those types.
                    let pascal_name = &field_name.to_case(Pascal);
                    let enum_ident = format_ident!("{container_name}{pascal_name}");
                    let tys = ts.iter().map(|s| s.single_type());
                    let vars = ts
                        .iter()
                        .map(|s| Ident::new(s.to_string(), Span::call_site()));

                    let param_enum = quote! {
                        #attrs
                        #[serde(untagged)]
                        pub enum #enum_ident {
                            #( #vars(#tys), )*
                        }
                    };
                    extra_generated.push(param_enum);
                    *can_be_default = false;

                    ident_to_type(enum_ident)
                }
            }
        }
        SchemaData::Ref { _ref } => {
            if _ref.is_enum(schemas) {
                *can_be_default = false;
            }

            let ref_ident = _ref.schema_ident();
            ident_to_type(ref_ident)
        }
        SchemaData::Items { _type, items } => {
            assert_eq!(
                &SchemaType::Array,
                _type,
                "items must have a array type to it"
            );

            let arr_type = match items.as_ref() {
                SchemaData::Ref { _ref } => ident_to_type(_ref.schema_ident()),
                SchemaData::Type { _type } => match _type {
                    TypeContainer::Single(t) => t.single_type(),
                    TypeContainer::Multiple(_) => unimplemented!("arrays are only 1 type"),
                },
                _ => {
                    unimplemented!("arrays never have any other type than $ref/type currently")
                }
            };

            vec_type(arr_type)
        }
        SchemaData::Enum { _type, _enum } => {
            assert_eq!(SchemaType::String, *_type,);
            *can_be_default = false;

            let pascal_name = &field_name.to_case(Pascal);
            let enum_ident = format_ident!("{container_name}{pascal_name}");
            extra_generated.push(generate_string_enum(&enum_ident, &_enum));

            ident_to_type(enum_ident)
        }
        n => unimplemented!("not available in a struct context: {n:?}"),
    }
}

pub fn simple_data_to_type(data: &SchemaData, schemas: &Schemas) -> Type {
    let mut can_be_default = true;
    let mut extra = Vec::new();
    let ty = data_to_type(data, schemas, "", "", &mut can_be_default, &mut extra);
    if !extra.is_empty() {
        panic!(
            "expected a simple type, like a $ref or a type. and not something that generates extra schemas"
        );
    }

    ty
}

fn vec_type(inner: Type) -> Type {
    syn::parse2(quote! { std::vec::Vec<#inner> }).expect("invalid vec type")
}

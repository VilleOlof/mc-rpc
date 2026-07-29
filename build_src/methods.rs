use convert_case::{Case::Snake, Casing};
use proc_macro2::Span;
use quote::quote;
use syn::{Ident, Type, TypeTuple, punctuated::Punctuated};

use crate::{
    build_src::{
        file::{Method, MethodParam, Schemas},
        schemas::simple_data_to_type,
    },
    fix_rust_keywords,
};

enum MethodType {
    Callable,
    Streaming,
}

pub fn generate_methods(methods: &[Method], schemas: &Schemas) -> proc_macro2::TokenStream {
    let mut fns: Vec<proc_macro2::TokenStream> = Vec::with_capacity(methods.len());

    for method in methods {
        let mtype = if method.name.contains("notification") {
            MethodType::Streaming
        } else {
            MethodType::Callable
        };

        match mtype {
            MethodType::Callable => {
                let desc = &method.description;
                let fn_ident = fn_ident(&method.name);
                let params = generate_params(&method.params, schemas);
                let body = generate_callable_body(&method.params, &method.name);

                let return_ty = if let Some(ref rt) = method.result {
                    simple_data_to_type(&rt.schema, schemas)
                } else {
                    unit_type()
                };

                fns.push(quote! {
                    #[doc = #desc]
                    pub async fn #fn_ident(&self, #( #params, )*) -> pale::Result<#return_ty> {
                        #body
                    }
                });
            }
            MethodType::Streaming => {
                let desc = &method.description;
                let fn_ident = fn_ident(&method.name);
                let body = generate_streaming_body(&method.name);

                assert!(
                    method.params.len() <= 1,
                    "Notifications can only have 1 or 0 arguments: {:?}",
                    method.params
                );
                // in notifications, the param (the only one) is the return type
                let ty = if let Some(param) = method.params.get(0) {
                    simple_data_to_type(&param.schema, schemas)
                } else {
                    unit_type()
                };
                let return_ty = quote! {
                    impl tokio_stream::Stream<Item = std::option::Option<std::result::Result<std::vec::Vec<#ty>, serde_json::Error>>>
                };

                fns.push(quote! {
                    #[doc = #desc]
                    pub async fn #fn_ident(&self) -> pale::Result<#return_ty> {
                        #body
                    }
                });
            }
        }
    }

    quote! {
        #( #fns )*
    }
}

fn fn_ident(name: &str) -> Ident {
    let (_, name) = name.split_once(':').unwrap();
    let name = name.replace("/", "_").to_case(Snake);
    Ident::new(&name, Span::call_site())
}

fn unit_type() -> Type {
    Type::Tuple(TypeTuple {
        attrs: Vec::new(),
        paren_token: syn::token::Paren::default(),
        elems: Punctuated::new(),
    })
}

fn generate_params(params: &[MethodParam], schemas: &Schemas) -> Vec<proc_macro2::TokenStream> {
    let mut param_pairs = Vec::with_capacity(params.len());

    for param in params {
        let name = param_name(&param.name);
        let ty = simple_data_to_type(&param.schema, schemas);

        // all parmas are always required but just for the sake of it
        let ty = if param.required {
            quote! { &#ty }
        } else {
            quote! { std::option::Option<&#ty> }
        };

        param_pairs.push(quote! {
            #name: #ty
        });
    }

    param_pairs
}

fn param_name(name: &str) -> Ident {
    let mut name = name.to_string();
    fix_rust_keywords(&mut name);
    Ident::new(&name.to_case(Snake), Span::call_site())
}

fn generate_callable_body(params: &[MethodParam], name: &str) -> proc_macro2::TokenStream {
    if params.is_empty() {
        return quote! {
            self.0.request(#name, None).await
        };
    }

    let len = params.len();
    let mut names = Vec::with_capacity(len);
    let mut values = Vec::with_capacity(len);

    for param in params {
        names.push(param.name.to_case(Snake));
        values.push(param_name(&param.name));
    }

    quote! {
        let mut map = std::collections::HashMap::<String, serde_json::Value>::with_capacity(#len);
        #( map.insert(String::from(#names), serde_json::to_value(#values)?); )*
        self.0.request(#name, Some(map)).await
    }
}

fn generate_streaming_body(name: &str) -> proc_macro2::TokenStream {
    quote! {
        self.0.subscribe(#name).await
    }
}

use std::{env, fs::write};

use quote::quote;

use crate::build_src::{
    client::generate_client, file::SchemaFile, methods::generate_methods, schemas::generate_schemas,
};

mod build_src;

fn main() {
    let file: SchemaFile = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/schema.json"
    )))
    .expect("Failed to deserialize RPC Schema");

    let schemas = generate_schemas(&file.components.schemas);
    let methods = generate_methods(&file.methods, &file.components.schemas);
    let client = generate_client();

    let output = quote! {
        pub use pale::{ClientConfig, Result, PaleError, RPCError, StreamExt, WebSocketConfig};

        #schemas

        #client

        impl Client {
            #methods
        }
    };

    let v: syn::File = syn::parse2(output).unwrap();
    let pretty = prettyplease::unparse(&v);

    write(
        format!("{}/json_rpc_bindings.rs", env::var("OUT_DIR").unwrap()),
        pretty,
    )
    .expect("Failed to write json_rpc_bindings.rs");
}

/// Converts a [`Ident`](syn::Ident) to a [`Type`](syn::Type) which has one part in it's path.
fn ident_to_type(i: syn::Ident) -> syn::Type {
    use syn::{Path, Type, TypePath, punctuated::Punctuated};
    let mut segments = Punctuated::new();
    segments.push_value(i.into());

    Type::Path(TypePath {
        attrs: Vec::new(),
        qself: None,
        path: Path {
            leading_colon: None,
            segments,
        },
    })
}

// only these come up in the schema for now
const RUST_IDENTS: &[&str] = &["type", "use"];
/// Adds a `_` before the string if it was found to be a rust keyword
fn fix_rust_keywords(s: &mut String) {
    if RUST_IDENTS.iter().any(|v| s == *v) {
        s.insert(0, '_');
    }
}

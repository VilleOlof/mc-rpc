use std::collections::HashMap;

use serde::Deserialize;

use crate::ident_to_type;

#[derive(Deserialize, Debug)]
pub struct SchemaFile {
    /// Data structures
    pub components: Components,
    /// Metadata
    pub info: Info,
    /// Methods and Notifications
    pub methods: Vec<Method>,
    /// OpenRPC version
    openrpc: String,
}

#[derive(Deserialize, Debug)]
pub struct Info {
    pub title: String,
    pub version: String,
}

pub type Schemas = HashMap<String, SchemaData>;

#[derive(Deserialize, Debug)]
pub struct Components {
    pub schemas: Schemas,
}

#[derive(Deserialize, Debug)]
pub struct Method {
    pub description: String,
    pub name: String,
    pub params: Vec<MethodParam>,
    /// Notifications has no result
    pub result: Option<MethodResult>,
}

#[derive(Deserialize, Debug)]
pub struct MethodParam {
    pub name: String,
    #[serde(default)]
    pub required: bool,
    pub schema: SchemaData,
}

#[derive(Deserialize, Debug)]
pub struct MethodResult {
    pub name: String,
    pub schema: SchemaData,
}

#[derive(Deserialize, Debug)]
#[serde(untagged)]
#[serde(deny_unknown_fields)]
pub enum SchemaData {
    Ref {
        // e.g: "#/components/schemas/version"
        #[serde(rename = "$ref")]
        _ref: Ref,
    },
    Enum {
        #[serde(rename = "type")]
        _type: SchemaType,
        // e.g: ["survival", "creative", "adventure", "spectator"]
        #[serde(rename = "enum")]
        _enum: Vec<String>,
    },
    Properties {
        #[serde(rename = "type")]
        _type: SchemaType,
        // e.g: { "id": { "type": "string" }, "name": { "type": "string" } }
        properties: Schemas,
    },
    Items {
        #[serde(rename = "type")]
        _type: SchemaType,
        items: Box<SchemaData>,
    },
    Type {
        #[serde(rename = "type")]
        _type: TypeContainer,
    },
}

#[derive(Deserialize, Debug)]
pub struct Ref(String);
impl Ref {
    /// Returns the schema that this `$ref` points at.
    pub fn schema<'s>(&self, schemas: &'s Schemas) -> &'s SchemaData {
        schemas
            .get(self.schema_id())
            .expect("no matching schema name")
    }

    /// $ref's are formatted like: `#/components/schemas/version` and this extracts the last segment, so `version` in this scenario.
    fn schema_id(&self) -> &str {
        let last_split = self
            .0
            .chars()
            .rev()
            .position(|s| s == '/')
            .expect("no segments");
        &self.0[self.0.len() - last_split..]
    }

    /// Returns the `Ident` resolved from this `$ref`.
    ///
    /// This means this `Ident` can be used to refer to the referenced data structure
    pub fn schema_ident(&self) -> syn::Ident {
        use convert_case::{Case, Casing};
        syn::Ident::new(
            &self.schema_id().to_case(Case::Pascal),
            proc_macro2::Span::call_site(),
        )
    }

    pub fn is_enum<'s>(&self, schemas: &'s Schemas) -> bool {
        match self.schema(schemas) {
            SchemaData::Enum { _type: _, _enum: _ } => true,
            _ => false,
        }
    }
}

#[derive(Deserialize, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum SchemaType {
    String,
    Object,
    Boolean,
    Integer,
    Number,
    Array,
}

impl SchemaType {
    /// # Panics
    /// if the variant is Object or Array as they are more complex than a single type
    pub fn single_type(&self) -> syn::Type {
        ident_to_type(self.single_ident())
    }

    pub fn single_ident(&self) -> syn::Ident {
        let r_type = match self {
            Self::String => "String",
            Self::Boolean => "bool",
            Self::Integer => "i32",
            Self::Number => "f32",
            _ => panic!("not a simple type"),
        };
        syn::Ident::new(r_type, proc_macro2::Span::call_site())
    }

    pub fn to_string(&self) -> &'static str {
        match self {
            Self::String => "String",
            Self::Object => "Object",
            Self::Boolean => "Boolean",
            Self::Integer => "Integer",
            Self::Number => "Number",
            Self::Array => "Array",
        }
    }
}

#[derive(Deserialize, Debug)]
#[serde(untagged)]
pub enum TypeContainer {
    Single(SchemaType),
    Multiple(Vec<SchemaType>),
}

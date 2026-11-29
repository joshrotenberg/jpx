//! JSON Schema inference that merges every value it sees.
//!
//! [`infer_schema`] describes one value. [`SchemaBuilder`] merges many values
//! into one schema, for example one per NDJSON line or one per input file.
//! Arrays merge all of their elements, and objects merge their properties
//! across every instance, so a field that appears only in a later element is
//! still described.
//!
//! - Objects list the union of their properties in first-seen order.
//!   `required` names the keys present in every object, sorted, and is omitted
//!   when empty.
//! - A position holding several types gets a sorted type array, such as
//!   `["null", "string"]`.
//! - Numbers are `integer` when every value is an integer and `number` once a
//!   non-integer is mixed in.
//! - Arrays that are all empty have no `items`.
//!
//! ```rust
//! use jpx_core::schema::{SchemaBuilder, infer_schema};
//! use serde_json::json;
//!
//! assert_eq!(infer_schema(&json!(42)), json!({"type": "integer"}));
//!
//! let mut builder = SchemaBuilder::new();
//! builder.add(&json!({"id": 1, "tag": "a"}));
//! builder.add(&json!({"id": 2}));
//! assert_eq!(
//!     builder.to_schema(),
//!     json!({
//!         "type": "object",
//!         "properties": {"id": {"type": "integer"}, "tag": {"type": "string"}},
//!         "required": ["id"]
//!     })
//! );
//! ```

use std::collections::{BTreeSet, HashMap};

use serde_json::{Map, Value};

/// Infer the JSON Schema of one value.
pub fn infer_schema(value: &Value) -> Value {
    let mut builder = SchemaBuilder::new();
    builder.add(value);
    builder.to_schema()
}

/// The merged shape of every value added at one position.
#[derive(Debug, Default)]
pub struct SchemaBuilder {
    /// JSON Schema type names seen here.
    types: BTreeSet<&'static str>,
    /// Number of objects merged into `properties`.
    objects: usize,
    /// Properties in first-seen order, with how many objects contained each.
    properties: Vec<(String, SchemaBuilder, usize)>,
    property_index: HashMap<String, usize>,
    /// Merged shape of every array element seen here.
    items: Option<Box<SchemaBuilder>>,
}

impl SchemaBuilder {
    /// An empty builder. Its schema is `{}` until a value is added.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether no value has been added.
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }

    /// Merge one value into the schema.
    pub fn add(&mut self, value: &Value) {
        match value {
            Value::Null => {
                self.types.insert("null");
            }
            Value::Bool(_) => {
                self.types.insert("boolean");
            }
            Value::Number(n) => {
                self.types.insert(if n.is_i64() || n.is_u64() {
                    "integer"
                } else {
                    "number"
                });
            }
            Value::String(_) => {
                self.types.insert("string");
            }
            Value::Array(arr) => {
                self.types.insert("array");
                let items = self.items.get_or_insert_with(Default::default);
                for element in arr {
                    items.add(element);
                }
            }
            Value::Object(obj) => {
                self.types.insert("object");
                self.objects += 1;
                for (key, val) in obj {
                    let index = match self.property_index.get(key) {
                        Some(&index) => index,
                        None => {
                            self.properties
                                .push((key.clone(), SchemaBuilder::default(), 0));
                            self.property_index
                                .insert(key.clone(), self.properties.len() - 1);
                            self.properties.len() - 1
                        }
                    };
                    let (_, shape, count) = &mut self.properties[index];
                    shape.add(val);
                    *count += 1;
                }
            }
        }
    }

    /// Render the merged schema as JSON Schema.
    pub fn to_schema(&self) -> Value {
        let mut schema = Map::new();
        let mut types: Vec<&str> = self.types.iter().copied().collect();
        // Every integer is a number, so a mix is just "number".
        if self.types.contains("number") {
            types.retain(|t| *t != "integer");
        }
        match types.as_slice() {
            [] => {}
            [single] => {
                schema.insert("type".to_string(), Value::String(single.to_string()));
            }
            many => {
                schema.insert(
                    "type".to_string(),
                    Value::Array(many.iter().map(|t| Value::String(t.to_string())).collect()),
                );
            }
        }
        if self.types.contains("object") {
            let mut properties = Map::new();
            let mut required = Vec::new();
            for (key, shape, count) in &self.properties {
                properties.insert(key.clone(), shape.to_schema());
                if *count == self.objects {
                    required.push(key.clone());
                }
            }
            schema.insert("properties".to_string(), Value::Object(properties));
            if !required.is_empty() {
                required.sort();
                schema.insert(
                    "required".to_string(),
                    Value::Array(required.into_iter().map(Value::String).collect()),
                );
            }
        }
        if let Some(items) = &self.items
            && !items.is_empty()
        {
            schema.insert("items".to_string(), items.to_schema());
        }
        Value::Object(schema)
    }
}

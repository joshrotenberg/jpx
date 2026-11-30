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
//! - An object whose keys are data rather than field names, such as feature
//!   names or IDs, is described as a map: `additionalProperties` holds the
//!   merged schema of its values, `propertyNames.examples` lists its first
//!   keys in sorted order, and `description` gives the number of distinct keys. A position is
//!   a map when it has more than 20 distinct keys, its values share one type
//!   (`null` aside), and either it held a single object or a key appears, on
//!   average, in fewer than half of the objects.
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

use serde_json::{Map, Value, json};

/// An object position needs more distinct keys than this to be a map.
const MAP_MIN_KEYS: usize = 20;

/// How many key names, in sorted order, a map schema lists in
/// `propertyNames.examples`.
const MAP_EXAMPLE_KEYS: usize = 5;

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
                    let index = self.property_index(key);
                    let (_, shape, count) = &mut self.properties[index];
                    shape.add(val);
                    *count += 1;
                }
            }
        }
    }

    /// Merge everything another builder has seen into this one, as if its
    /// values had been added here.
    fn merge(&mut self, other: &SchemaBuilder) {
        self.types.extend(other.types.iter().copied());
        self.objects += other.objects;
        for (key, shape, count) in &other.properties {
            let index = self.property_index(key);
            let (_, mine, mine_count) = &mut self.properties[index];
            mine.merge(shape);
            *mine_count += count;
        }
        if let Some(items) = &other.items {
            self.items.get_or_insert_with(Default::default).merge(items);
        }
    }

    /// The index of `key` in `properties`, adding it if it is new.
    fn property_index(&mut self, key: &str) -> usize {
        if let Some(&index) = self.property_index.get(key) {
            return index;
        }
        self.properties
            .push((key.to_string(), SchemaBuilder::default(), 0));
        self.property_index
            .insert(key.to_string(), self.properties.len() - 1);
        self.properties.len() - 1
    }

    /// The merged shape of every property value, when this object position
    /// looks like a map: many distinct keys, values of one type, and keys
    /// that are not shared by most of the objects.
    fn map_values(&self) -> Option<SchemaBuilder> {
        let keys = self.properties.len();
        if keys <= MAP_MIN_KEYS {
            return None;
        }
        let present: usize = self.properties.iter().map(|(_, _, count)| count).sum();
        // A key appears in fewer than half of the objects on average.
        let sparse = 2 * present < keys * self.objects;
        if self.objects > 1 && !sparse {
            return None;
        }
        let mut values = SchemaBuilder::default();
        for (_, shape, _) in &self.properties {
            values.merge(shape);
        }
        let kinds: BTreeSet<&str> = values
            .types
            .iter()
            .filter(|t| **t != "null")
            .map(|t| if *t == "integer" { "number" } else { *t })
            .collect();
        (kinds.len() == 1).then_some(values)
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
        if self.types.contains("object")
            && let Some(values) = self.map_values()
        {
            // Sorted, so the examples do not depend on input key order.
            let mut examples: Vec<&str> = self
                .properties
                .iter()
                .map(|(key, _, _)| key.as_str())
                .collect();
            examples.sort_unstable();
            examples.truncate(MAP_EXAMPLE_KEYS);
            schema.insert("additionalProperties".to_string(), values.to_schema());
            schema.insert("propertyNames".to_string(), json!({ "examples": examples }));
            schema.insert(
                "description".to_string(),
                Value::String(format!("{} distinct keys", self.properties.len())),
            );
        } else if self.types.contains("object") {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// An object with `n` keys named `prefix0`, `prefix1`, ..., each holding
    /// `value`.
    fn keyed(prefix: &str, n: usize, value: Value) -> Value {
        Value::Object(
            (0..n)
                .map(|i| (format!("{prefix}{i}"), value.clone()))
                .collect(),
        )
    }

    #[test]
    fn single_object_with_many_uniform_keys_is_a_map() {
        let schema = infer_schema(&json!({"dependencies": keyed("dep", 25, json!("1.0"))}));
        assert_eq!(
            schema["properties"]["dependencies"],
            json!({
                "type": "object",
                "additionalProperties": {"type": "string"},
                "propertyNames": {"examples": ["dep0", "dep1", "dep10", "dep11", "dep12"]},
                "description": "25 distinct keys"
            })
        );
    }

    #[test]
    fn sparse_keys_across_objects_are_a_map() {
        // Like cargo metadata's features: each package names its own keys,
        // and some values are empty arrays.
        let packages: Vec<Value> = (0..30)
            .map(|p| {
                json!({
                    "name": format!("pkg{p}"),
                    "features": {
                        format!("feature{p}"): ["dep"],
                        "default": []
                    }
                })
            })
            .collect();
        let schema = infer_schema(&Value::Array(packages));
        let features = &schema["items"]["properties"]["features"];
        assert_eq!(
            features["additionalProperties"],
            json!({"type": "array", "items": {"type": "string"}})
        );
        assert_eq!(features["description"], json!("31 distinct keys"));
        assert!(features.get("properties").is_none());
        assert!(features.get("required").is_none());
    }

    #[test]
    fn integers_numbers_and_nulls_count_as_one_type() {
        let mut map = keyed("k", 20, json!(1));
        map["x"] = json!(2.5);
        map["y"] = json!(null);
        assert_eq!(
            infer_schema(&map)["additionalProperties"],
            json!({"type": ["null", "number"]})
        );
    }

    #[test]
    fn nested_maps_collapse_inside_map_values() {
        // Each outer value names its own inner keys.
        let outer = Value::Object(
            (0..21)
                .map(|o| {
                    (
                        format!("outer{o}"),
                        keyed(&format!("inner{o}_"), 21, json!(true)),
                    )
                })
                .collect(),
        );
        let schema = infer_schema(&outer);
        assert_eq!(
            schema["additionalProperties"]["additionalProperties"],
            json!({"type": "boolean"})
        );
    }

    #[test]
    fn map_values_sharing_keys_are_records() {
        // Records keyed by ID: the outer object is a map, its values are not.
        let by_id = keyed("id", 21, keyed("field", 21, json!(1)));
        let schema = infer_schema(&by_id);
        let record = &schema["additionalProperties"];
        assert_eq!(record["properties"].as_object().unwrap().len(), 21);
        assert_eq!(record["required"].as_array().unwrap().len(), 21);
    }

    #[test]
    fn twenty_keys_stay_a_record() {
        let schema = infer_schema(&keyed("k", 20, json!("v")));
        assert_eq!(schema["properties"].as_object().unwrap().len(), 20);
        assert!(schema.get("additionalProperties").is_none());
    }

    #[test]
    fn wide_records_with_mixed_types_stay_records() {
        // Like a GitHub repository object: many fields of several types.
        let mut repo = keyed("s", 15, json!("text"));
        for i in 0..10 {
            repo[format!("n{i}")] = json!(i);
            repo[format!("b{i}")] = json!(true);
        }
        let schema = infer_schema(&repo);
        assert_eq!(schema["properties"].as_object().unwrap().len(), 35);
        assert_eq!(schema["required"].as_array().unwrap().len(), 35);
    }

    #[test]
    fn dense_uniform_records_stay_records() {
        // NDJSON metrics: the same 25 counters on every line.
        let mut builder = SchemaBuilder::new();
        for _ in 0..10 {
            builder.add(&keyed("counter", 25, json!(0)));
        }
        let schema = builder.to_schema();
        assert_eq!(schema["properties"].as_object().unwrap().len(), 25);
        assert!(schema.get("additionalProperties").is_none());
    }

    #[test]
    fn merge_matches_adding_values_to_one_builder() {
        let values = [
            json!({"a": 1, "b": [1, "x"]}),
            json!({"a": null, "c": {"d": true}}),
            json!([{"a": 1}]),
        ];
        let mut one = SchemaBuilder::new();
        let mut merged = SchemaBuilder::new();
        for value in &values {
            one.add(value);
            let mut part = SchemaBuilder::new();
            part.add(value);
            merged.merge(&part);
        }
        assert_eq!(one.to_schema(), merged.to_schema());
    }
}

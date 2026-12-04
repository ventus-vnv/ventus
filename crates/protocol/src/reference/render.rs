//! The renderer of the reference document's section "Types": each type of the schema's `$defs`,
//! written as Markdown in plain JSON terms.
//!
//! It reads JSON Schema values and nothing of the protocol's types, so it changes with the shape of
//! the schemas schemars writes, apart from the rest of the generator, which changes with the
//! messages and the rules; its own tests run on small schema values.

use std::fmt::Write as _;

use serde_json::{json, Value};

/// Writes a type's description and its members, as tables in plain JSON terms.
pub(super) fn render_type(def: &Value, put: &mut dyn FnMut(&str)) {
    if let Some(description) = def.get("description").and_then(Value::as_str) {
        put(&one_paragraph(description));
        put("");
    }
    if def.get("properties").is_none() && def.get("oneOf").is_none() && def.get("anyOf").is_none() {
        put(&format!("A JSON value of type {}.", type_of(def)));
        put("");
        return;
    }
    shape(def, put);
}

/// Writes the members of an object schema, then its alternatives, each alternative's own
/// alternatives nested under it, as a flattened enum inside a tagged one is.
fn shape(def: &Value, put: &mut dyn FnMut(&str)) {
    let has_members = def.get("properties").is_some();
    if has_members {
        members(def, put);
    }
    if let Some(extra) = def.get("additionalProperties").filter(|v| v.is_object()) {
        put(&format!(
            "Any other member, under any name, is of type {}.",
            type_of(extra)
        ));
        put("");
    }
    for key in ["oneOf", "anyOf"] {
        let Some(alternatives) = def.get(key).and_then(Value::as_array) else {
            continue;
        };
        put(if has_members {
            "Beside those members, the object holds the members of exactly one of these:"
        } else {
            "Exactly one of these:"
        });
        put("");
        for alternative in alternatives {
            let description = alternative
                .get("description")
                .and_then(Value::as_str)
                .map(one_paragraph)
                .unwrap_or_default();
            if alternative.get("properties").is_some() || alternative.get("anyOf").is_some() {
                put(&format!("- {description}"));
                put("");
                let mut indented = |line: &str| {
                    if line.is_empty() {
                        put("");
                    } else {
                        put(&format!("  {line}"));
                    }
                };
                shape(alternative, &mut indented);
            } else {
                put(&format!("- {}: {description}", type_of(alternative)));
            }
        }
        put("");
    }
}

/// Writes the table of an object schema's members.
fn members(def: &Value, put: &mut dyn FnMut(&str)) {
    let required: Vec<&str> = def
        .get("required")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    put("An object with these members:");
    put("");
    put("| member | JSON type | required | meaning |");
    put("| --- | --- | --- | --- |");
    for (name, property) in def["properties"].as_object().into_iter().flatten() {
        let description = property
            .get("description")
            .and_then(Value::as_str)
            .map(one_paragraph)
            .unwrap_or_default();
        let mut meaning = description;
        if let Some(default) = property.get("default") {
            let _ = write!(meaning, " Absent: `{default}`.");
        }
        put(&format!(
            "| `{name}` | {} | {} | {} |",
            type_of(property),
            if required.contains(&name.as_str()) {
                "yes"
            } else {
                "no, optional"
            },
            meaning.trim()
        ));
    }
    put("");
}

/// A schema's JSON type, in plain words.
fn type_of(schema: &Value) -> String {
    if let Some(constant) = schema.get("const") {
        return format!("the string `{constant}`");
    }
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let name = reference.rsplit('/').next().unwrap_or(reference);
        return format!("[`{name}`](#{})", name.to_lowercase());
    }
    if let Some(alternatives) = schema.get("anyOf").and_then(Value::as_array) {
        return alternatives
            .iter()
            .map(type_of)
            .collect::<Vec<_>>()
            .join(" or ");
    }
    match schema.get("type") {
        Some(Value::String(kind)) => match kind.as_str() {
            "array" => format!(
                "array of {}",
                schema
                    .get("items")
                    .map_or_else(|| "any JSON value".to_owned(), type_of)
            ),
            "object" => match schema.get("additionalProperties") {
                Some(values @ Value::Object(_)) => {
                    format!("object, each member {}", type_of(values))
                }
                _ => "object".to_owned(),
            },
            "integer" => {
                if schema.get("minimum") == Some(&json!(0)) {
                    "non-negative integer".to_owned()
                } else {
                    "integer".to_owned()
                }
            }
            other => other.to_owned(),
        },
        Some(Value::Array(kinds)) => kinds
            .iter()
            .filter_map(Value::as_str)
            .map(|kind| type_of(&json!({ "type": kind })))
            .collect::<Vec<_>>()
            .join(" or "),
        _ => "any JSON value".to_owned(),
    }
}

/// A doc comment's text as one paragraph per blank line, its wrapped lines joined.
fn one_paragraph(text: &str) -> String {
    text.split("\n\n")
        .map(|paragraph| paragraph.split('\n').collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join(" ")
}

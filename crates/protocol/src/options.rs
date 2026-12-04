//! The options a backend declares in its reply to `initialize`, the values ventus sends in the
//! request, and the refusal of a value by the backend.
//!
//! ventus knows no option by name: it reads each from the backend's declaration
//! (`design@protocol@backend-options`), and sends the values in every `initialize`, to every process
//! of the backend (`design@protocol@option-values-in-initialize`). An option applies to the whole
//! campaign, never to one study (`design@protocol@options-per-campaign`), and holds no secret
//! (`design@protocol@options-hold-no-secret`).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The values of a backend's options, by name, as `initialize` carries them.
///
/// Each value of [`OptionValue::Number`] must be finite: serde_json writes one that is not as
/// null, which no option value reads.
pub type OptionValues = BTreeMap<String, OptionValue>;

/// An option a backend declares.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OptionDeclaration {
    /// The option's name, unique among the backend's options.
    pub name: String,
    /// The type of its values.
    #[serde(flatten)]
    pub kind: OptionKind,
    /// The value the option takes where the user sets none, of the option's type.
    pub default: OptionValue,
    /// One line that tells the user what the option does.
    pub description: String,
}

/// The type of an option's values, written as the member `type` beside the option's other members:
/// `"string"`, `"integer"`, `"number"`, `"boolean"`, or `"choice"` with a member `values`, the list
/// of the strings the option accepts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum OptionKind {
    /// Any string.
    String,
    /// An integer, a JSON number with no fraction.
    Integer,
    /// Any JSON number.
    Number,
    /// `true` or `false`.
    Boolean,
    /// One string among those listed.
    Choice {
        /// The strings the option accepts.
        values: Vec<String>,
    },
}

/// A value of an option: a JSON string, number or boolean, of the option's declared type. A
/// choice's value is a string.
///
/// A [`OptionValue::Number`] must be finite: serde_json writes one that is not as null, which this
/// type does not read, and nothing in this crate checks it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(
    description = "A value of an option: a JSON string, number or boolean, of the option's declared type. A choice's value is a string."
)]
pub enum OptionValue {
    /// A boolean.
    Boolean(bool),
    /// An integer.
    Integer(i64),
    /// A number with a fraction, or beyond the range of an integer. It must be finite: one that
    /// is not is written as null.
    #[schemars(description = "A number with a fraction, or beyond the range of an integer.")]
    Number(f64),
    /// A string.
    String(String),
}

/// The data of the error -32003, `Option refused`: the backend refuses a value it was given in
/// `initialize`, and says why. The backend then stays uninitialised.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OptionRefusal {
    /// The name of the option whose value is refused.
    pub option: String,
    /// Why the backend refuses it.
    pub reason: String,
}

//! The types of the `initialize` exchange, the first request ventus sends a backend.

use serde::{Deserialize, Serialize};

/// The params of the request `initialize`, given by name, as an object.
///
/// The serving loop refuses params given by position, as an array, before it decodes them. The
/// type's own `Deserialize` accepts them: it decodes an array holding one element per field, in
/// the order of the fields, so a caller that decodes it outside the loop checks the shape itself
/// (`design@protocol@initialize-params-by-name`). Members beyond those this type declares are not
/// judged: they are ignored when it decodes (`design@protocol@unknown-members-not-judged`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitializeParams {
    /// The protocol version ventus speaks. The serving loop refuses the request when it differs
    /// from [`crate::PROTOCOL_VERSION`], before the backend sees it.
    pub protocol: String,
}

/// The result a backend returns to `initialize`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitializeResult {
    /// The backend's own name, which ventus can record.
    pub name: String,
    /// The backend's own version, which ventus can record.
    pub version: String,
    /// The roles the backend holds. One program may hold several.
    pub roles: Vec<Role>,
    /// The features the backend supports among those a backend may lack by its nature.
    pub capabilities: Capabilities,
}

/// A role a backend holds, written as its lowercase name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Describes a project's studies.
    Project,
    /// Runs tasks on computing resources.
    Executor,
    /// Declares and runs comparators of kinds of artifacts.
    Comparator,
}

/// The capabilities of a backend: an object of named flags, a flag absent meaning that the feature
/// is unsupported.
///
/// No flag exists in this version of the protocol, so it is written as an empty object.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {}

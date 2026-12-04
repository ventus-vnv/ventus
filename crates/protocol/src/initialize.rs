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
    /// The one role this backend process holds, written as the member `role`. A process holds
    /// exactly one role; one program may serve either role, one per process, chosen by its argv.
    pub role: Role,
    /// The features the backend supports among those a backend may lack by its nature.
    pub capabilities: Capabilities,
}

/// The role of a backend process: what it adapts ventus to, written as its lowercase name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// A project backend: adapts ventus to a project, its studies, how they are prepared and run,
    /// and which results they produce.
    Project,
    /// An executor backend: adapts ventus to the computing resources that run tasks.
    Executor,
}

/// The capabilities of a backend: an object of named flags, a flag absent meaning that the feature
/// is unsupported.
///
/// No flag exists in this version of the protocol, so it is written as an empty object.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {}

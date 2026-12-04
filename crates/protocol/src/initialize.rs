//! The types of the `initialize` exchange, the first request ventus sends a backend.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::executor::ExecutorDeclaration;
use crate::options::{OptionDeclaration, OptionValues};

/// The params of the request `initialize`, given by name, as an object.
///
/// The serving loop refuses params given by position, as an array, before it decodes them. The
/// type's own `Deserialize` accepts them: it decodes an array holding one element per field, in
/// the order of the fields, so a caller that decodes it outside the loop checks the shape itself
/// (`design@protocol@initialize-params-by-name`). Members beyond those this type declares are not
/// judged: they are ignored when it decodes (`design@protocol@unknown-members-not-judged`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(
    description = "The params of `initialize`, the first request ventus sends a backend process."
)]
pub struct InitializeParams {
    /// The protocol version ventus speaks. The serving loop refuses the request when it differs
    /// from [`crate::PROTOCOL_VERSION`], before the backend sees it.
    // A copy of `design@protocol@version-before-params` for a backend's author.
    #[schemars(
        description = "The protocol version ventus speaks. A backend refuses the request with the error -32001 when it differs from its own, before it reads the other params."
    )]
    pub protocol: String,
    /// The values of the backend's options, by name. The backend may refuse a value, with the
    /// error -32003. Each number must be finite, as [`crate::OptionValue`] says.
    #[schemars(
        description = "The values of the backend's options, by name. The backend may refuse a value, with the error -32003."
    )]
    pub options: OptionValues,
}

/// The result a backend returns to `initialize`.
///
/// `name`, `version`, `role`, `capabilities` and `options` are required. The protocol asks that
/// `executor` be present exactly when the role is `executor` (`design@protocol@executor-declaration`),
/// and nothing in this crate checks it: neither the serving loop on the reply a backend returns, nor
/// the supervision on the reply it reads.
///
/// The type's own `Deserialize` ignores a member it does not declare, so a reply that carries
/// `role` and a member `roles` beside it decodes, and `roles` is dropped. ventus reads the reply
/// with [`crate::decode_result`], which refuses it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(
    description = "The result a backend returns to `initialize`. An executor backend's result holds `executor`, and a project backend's does not."
)]
pub struct InitializeResult {
    /// The backend's own name, which ventus can record.
    pub name: String,
    /// The backend's own version, which ventus can record.
    pub version: String,
    /// The one role this backend process holds, written as the member `role`. A process holds
    /// exactly one role (`design@protocol@one-role-per-backend-process`); one program may serve
    /// either role, one per process, chosen by its argv
    /// (`design@protocol@program-may-serve-either-role`).
    #[schemars(
        description = "The one role this backend process holds. A program may serve either role, one per process, chosen by its command line."
    )]
    pub role: Role,
    /// The features the backend supports among those a backend may lack by its nature.
    pub capabilities: Capabilities,
    /// The options the backend declares, an empty list where it declares none.
    pub options: Vec<OptionDeclaration>,
    /// What an executor backend declares: its capacities and its polling interval. Present exactly
    /// when the role is `executor`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executor: Option<ExecutorDeclaration>,
}

/// The role of a backend process: what it adapts ventus to, written as its lowercase name. No
/// other role exists (`design@protocol@project-and-executor-roles`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(description = "The role of a backend process: `project` or `executor`.")]
pub enum Role {
    /// A project backend: adapts ventus to a project, its studies, how they are prepared and run,
    /// and which results they produce.
    Project,
    /// An executor backend: adapts ventus to the computing resources that run tasks.
    Executor,
}

/// The capabilities of a backend: an object of named flags, a flag absent meaning that the feature
/// is unsupported (`design@protocol@backend-capabilities`).
///
/// A flag that is false is written as absent, so a backend that supports none writes an empty
/// object.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(
    description = "The capabilities of a backend: an object of named flags, a flag absent meaning that the feature is unsupported."
)]
pub struct Capabilities {
    /// A project backend supplies a study's artifacts from a reference, `project/reference`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reference: bool,
}

// A flag is written only where it is true, so that a flag absent and a flag false read alike.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(flag: &bool) -> bool {
    !*flag
}

/// The data of the error -32001, `Protocol version refused`: the backend refuses `initialize`
/// because the version it carries is not the one the backend speaks, and stays uninitialised.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VersionRefusal {
    /// The version the backend speaks.
    pub supported: String,
    /// The version `initialize` carried.
    pub requested: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(result: &str) -> Result<InitializeResult, serde_json::Error> {
        serde_json::from_str(result)
    }

    // Slice 3, claim 2, without a process and on every platform: a result of the shape before one
    // role per process, or whose role is unknown or in another case than lowercase, does not
    // decode. The supervision reports such a reply as invalid, which
    // `reply_without_one_known_role_is_invalid` of the supervision's tests checks on Unix.
    #[test]
    fn result_without_one_known_role_does_not_decode() {
        for (case, result) in [
            (
                "roles-list",
                r#"{"name":"b","version":"0","roles":["project"],"capabilities":{},"options":[]}"#,
            ),
            (
                "role-named-comparator",
                r#"{"name":"b","version":"0","role":"comparator","capabilities":{},"options":[]}"#,
            ),
            (
                "roles-one-value",
                r#"{"name":"b","version":"0","roles":"project","capabilities":{},"options":[]}"#,
            ),
            (
                "role-capitalised",
                r#"{"name":"b","version":"0","role":"Project","capabilities":{},"options":[]}"#,
            ),
            (
                "role-uppercase",
                r#"{"name":"b","version":"0","role":"EXECUTOR","capabilities":{},"options":[]}"#,
            ),
            (
                "no-role",
                r#"{"name":"b","version":"0","capabilities":{},"options":[]}"#,
            ),
        ] {
            assert!(decode(result).is_err(), "{case}");
        }
    }

    // Slice 3, claim 1, on the side that reads the result: each role decodes from its lowercase
    // name.
    #[test]
    fn result_of_each_role_decodes_from_its_lowercase_name() {
        for (role, name) in [(Role::Project, "project"), (Role::Executor, "executor")] {
            let result = format!(
                r#"{{"name":"b","version":"0","role":"{name}","capabilities":{{}},"options":[]}}"#
            );
            assert_eq!(decode(&result).expect(name).role, role, "{name}");
        }
    }

    // The doc comment of `InitializeResult`: the type's own `Deserialize` ignores a member it does
    // not declare, `roles` beside `role` included, and `decode_result`, which ventus reads the
    // reply with, refuses it.
    #[test]
    fn member_beyond_those_declared_is_ignored_by_the_type_and_refused_by_decode_result() {
        let result = r#"{"name":"b","version":"0","role":"executor","roles":["project"],"capabilities":{},"options":[]}"#;
        assert_eq!(decode(result).expect("decodes").role, Role::Executor);
        assert_eq!(
            crate::decode_result::<InitializeResult>(serde_json::from_str(result).expect("JSON")),
            Err(crate::ResultError::Undeclared("roles".to_owned()))
        );
    }
}

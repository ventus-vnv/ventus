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
///
/// Its four members are all required. Members beyond those this type declares are ignored when it
/// decodes, so a reply that carries `role` and a member `roles` beside it decodes, and `roles` is
/// dropped; whether that holds is the question of `issue@protocol@initialize-result-members`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitializeResult {
    /// The backend's own name, which ventus can record.
    pub name: String,
    /// The backend's own version, which ventus can record.
    pub version: String,
    /// The one role this backend process holds, written as the member `role`. A process holds
    /// exactly one role (`design@protocol@one-role-per-backend-process`); one program may serve
    /// either role, one per process, chosen by its argv
    /// (`design@protocol@program-may-serve-either-role`).
    pub role: Role,
    /// The features the backend supports among those a backend may lack by its nature.
    pub capabilities: Capabilities,
}

/// The role of a backend process: what it adapts ventus to, written as its lowercase name. No
/// other role exists (`design@protocol@project-and-executor-roles`).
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
                r#"{"name":"b","version":"0","roles":["project"],"capabilities":{}}"#,
            ),
            (
                "role-named-comparator",
                r#"{"name":"b","version":"0","role":"comparator","capabilities":{}}"#,
            ),
            (
                "roles-one-value",
                r#"{"name":"b","version":"0","roles":"project","capabilities":{}}"#,
            ),
            (
                "role-capitalised",
                r#"{"name":"b","version":"0","role":"Project","capabilities":{}}"#,
            ),
            (
                "role-uppercase",
                r#"{"name":"b","version":"0","role":"EXECUTOR","capabilities":{}}"#,
            ),
            ("no-role", r#"{"name":"b","version":"0","capabilities":{}}"#),
        ] {
            assert!(decode(result).is_err(), "{case}");
        }
    }

    // Slice 3, claim 1, on the side that reads the result: each role decodes from its lowercase
    // name.
    #[test]
    fn result_of_each_role_decodes_from_its_lowercase_name() {
        for (role, name) in [(Role::Project, "project"), (Role::Executor, "executor")] {
            let result =
                format!(r#"{{"name":"b","version":"0","role":"{name}","capabilities":{{}}}}"#);
            assert_eq!(decode(&result).expect(name).role, role, "{name}");
        }
    }

    // The doc comment of `InitializeResult`: a member it does not declare, `roles` beside `role`
    // included, is ignored when it decodes (`issue@protocol@initialize-result-members`).
    #[test]
    fn member_beyond_those_declared_is_ignored() {
        let result =
            r#"{"name":"b","version":"0","role":"executor","roles":["project"],"capabilities":{}}"#;
        assert_eq!(decode(result).expect("decodes").role, Role::Executor);
    }
}

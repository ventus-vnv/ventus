//! The JSON-RPC 2.0 envelope: requests, responses and the error object, how each is read from a
//! JSON value and written, and how a message is framed as one line.

use std::io::{self, Write};

use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

/// The value of the member `jsonrpc` of every message.
pub const JSONRPC_VERSION: &str = "2.0";

/// A request or a notification, as read from a JSON value that JSON-RPC 2.0 reads as a Request
/// object.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    /// The request's `id`: `None` for a notification, which has no member `id`; `Some(Value::Null)`
    /// for a request whose `id` is null, which is a request, not a notification.
    pub id: Option<Value>,
    /// The method's name.
    pub method: String,
    /// The params: `None` where the member is absent, otherwise an object or an array.
    pub params: Option<Value>,
}

impl Request {
    /// Reads a request envelope out of a JSON value, or returns `None` when the value is none.
    ///
    /// A request envelope is an object whose `jsonrpc` is exactly "2.0", whose `method` is a
    /// string, whose `params` is absent, an object or an array, and whose `id`, where present, is
    /// a string, a number or null. Members beyond these are not judged
    /// (`design@protocol@unknown-members-not-judged`). A `params` of null is no envelope, since
    /// JSON-RPC 2.0 asks a structured value where `params` is present; an object with no
    /// `jsonrpc`, JSON-RPC 1.0's, is none either (`design@protocol@request-envelope`).
    #[must_use]
    pub fn from_value(value: Value) -> Option<Request> {
        let Value::Object(mut object) = value else {
            return None;
        };
        if object.get("jsonrpc") != Some(&Value::String(JSONRPC_VERSION.to_owned())) {
            return None;
        }
        let Some(Value::String(method)) = object.remove("method") else {
            return None;
        };
        let params = match object.remove("params") {
            None => None,
            Some(params @ (Value::Object(_) | Value::Array(_))) => Some(params),
            Some(_) => return None,
        };
        let id = match object.remove("id") {
            None => None,
            Some(id @ (Value::String(_) | Value::Number(_) | Value::Null)) => Some(id),
            Some(_) => return None,
        };
        Some(Request { id, method, params })
    }
}

impl Serialize for Request {
    /// Writes `jsonrpc`, then `id` where the request has one, `method`, then `params` where the
    /// request has them. A notification is written with no member `id`, and absent params with no
    /// member `params`, never as null (`design@protocol@request-envelope`).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("jsonrpc", JSONRPC_VERSION)?;
        if let Some(id) = &self.id {
            map.serialize_entry("id", id)?;
        }
        map.serialize_entry("method", &self.method)?;
        if let Some(params) = &self.params {
            map.serialize_entry("params", params)?;
        }
        map.end()
    }
}

/// A response: the `id` of the request it answers, and its result or its error.
#[derive(Debug, Clone, PartialEq)]
pub struct Response {
    /// The `id` of the request answered, or null where the line read yields none.
    pub id: Value,
    /// The member `result` on success, the member `error` on failure.
    pub outcome: Result<Value, ErrorObject>,
}

impl Response {
    /// Reads a response out of a JSON value, or returns `None` when the value is none.
    ///
    /// A response is an object whose `jsonrpc` is exactly "2.0", whose `id` is present and a
    /// string, a number or null, and which holds exactly one of `result` and `error`, the `error`
    /// an object with an integer `code`, a string `message` and, optionally, `data`, as JSON-RPC
    /// 2.0, section 5, describes a Response object. Members beyond these, in the response and in
    /// its error object, are not judged (`design@protocol@response-members-not-judged`).
    #[must_use]
    pub fn from_value(value: Value) -> Option<Response> {
        let Value::Object(mut object) = value else {
            return None;
        };
        if object.get("jsonrpc") != Some(&Value::String(JSONRPC_VERSION.to_owned())) {
            return None;
        }
        let id = match object.remove("id") {
            Some(id @ (Value::String(_) | Value::Number(_) | Value::Null)) => id,
            _ => return None,
        };
        let outcome = match (object.remove("result"), object.remove("error")) {
            (Some(result), None) => Ok(result),
            (None, Some(error)) => Err(serde_json::from_value::<ErrorObject>(error).ok()?),
            _ => return None,
        };
        Some(Response { id, outcome })
    }
}

impl Serialize for Response {
    /// Writes `jsonrpc`, `id`, then `result` or `error`. A result of null is written as the
    /// member `result` with the value null, since JSON-RPC 2.0 requires `result` on success
    /// (`design@protocol@error-codes`).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(3))?;
        map.serialize_entry("jsonrpc", JSONRPC_VERSION)?;
        map.serialize_entry("id", &self.id)?;
        match &self.outcome {
            Ok(result) => map.serialize_entry("result", result)?,
            Err(error) => map.serialize_entry("error", error)?,
        }
        map.end()
    }
}

/// The error object of a response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ErrorObject {
    /// The error's code.
    pub code: i64,
    /// A short description, the fixed phrase of the code.
    pub message: String,
    /// What the code adds, where it adds anything; the member is absent otherwise. A member
    /// `data` read with the value null is `Some(Value::Null)`, distinct from an absent member.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub data: Option<Value>,
}

/// Reads a member that is present, whatever its value, null included, as `Some`; an absent member
/// takes the field's default, `None`.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(deserializer).map(Some)
}

/// The errors the serving loop answers, each with its code and its fixed `message`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// -32700: a line that is not valid UTF-8, or not one JSON value.
    ParseError,
    /// -32600: a batch, or a value that is no request envelope.
    InvalidRequest,
    /// -32601: a method the backend does not serve.
    MethodNotFound,
    /// -32602: params that do not match the method's type.
    InvalidParams,
    /// -32603: the backend failed while answering.
    InternalError,
    /// -32002: a request with an `id`, other than `initialize`, before a successful `initialize`.
    NotInitialized,
    /// -32001: `initialize` with a protocol version other than the crate's.
    ProtocolVersionRefused,
    /// -32004: `initialize` after a successful one.
    AlreadyInitialized,
    /// -32003: `initialize` with an option value the backend refuses; its data is an
    /// [`OptionRefusal`](crate::options::OptionRefusal).
    OptionRefused,
}

impl ErrorCode {
    /// The numeric code written in the error object.
    #[must_use]
    pub fn code(self) -> i64 {
        match self {
            ErrorCode::ParseError => -32700,
            ErrorCode::InvalidRequest => -32600,
            ErrorCode::MethodNotFound => -32601,
            ErrorCode::InvalidParams => -32602,
            ErrorCode::InternalError => -32603,
            ErrorCode::NotInitialized => -32002,
            ErrorCode::ProtocolVersionRefused => -32001,
            ErrorCode::AlreadyInitialized => -32004,
            ErrorCode::OptionRefused => -32003,
        }
    }

    /// The fixed `message` written with the code.
    #[must_use]
    pub fn message(self) -> &'static str {
        match self {
            ErrorCode::ParseError => "Parse error",
            ErrorCode::InvalidRequest => "Invalid Request",
            ErrorCode::MethodNotFound => "Method not found",
            ErrorCode::InvalidParams => "Invalid params",
            ErrorCode::InternalError => "Internal error",
            ErrorCode::NotInitialized => "Not initialized",
            ErrorCode::ProtocolVersionRefused => "Protocol version refused",
            ErrorCode::AlreadyInitialized => "Already initialized",
            ErrorCode::OptionRefused => "Option refused",
        }
    }

    /// The error object of this code, with the given data or none.
    #[must_use]
    pub fn error(self, data: Option<Value>) -> ErrorObject {
        ErrorObject {
            code: self.code(),
            message: self.message().to_owned(),
            data,
        }
    }
}

/// Writes one message as one line of compact JSON ended by a newline, then flushes the writer.
///
/// The line holds no other newline: compact JSON puts no whitespace between tokens, and RFC 8259,
/// section 7, has every control character inside a string escaped, so the byte 0x0A appears only
/// at the end (`design@protocol@transport-framing`). This does not hold for a message that carries
/// a raw JSON value, of serde_json's feature `raw_value`, which a build may enable through another
/// crate: such a value is written as it is, and one that holds a newline breaks the line.
///
/// # Errors
///
/// Returns the writer's error when a write or the flush fails, and an error of kind
/// [`io::ErrorKind::Other`] when the message cannot be serialised.
pub fn write_message(writer: &mut impl Write, message: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(message).map_err(io::Error::other)?;
    line.push(b'\n');
    writer.write_all(&line)?;
    writer.flush()
}

/// Removes a line's ending: its newline, then one carriage return before it, since a writer in
/// text mode on Windows, Python's for instance, ends a line with CRLF
/// (`design@protocol@transport-framing`). A last line with no newline keeps its bytes, a carriage
/// return included.
pub(crate) fn strip_ending(raw: &[u8]) -> &[u8] {
    match raw.strip_suffix(b"\n") {
        Some(line) => line.strip_suffix(b"\r").unwrap_or(line),
        None => raw,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // A request with no params is written with no member `params`, never a null one.
    #[test]
    fn request_without_params_has_no_params_member() {
        let request = Request {
            id: Some(json!(1)),
            method: "m".to_owned(),
            params: None,
        };
        assert_eq!(
            serde_json::to_string(&request).expect("a request serialises"),
            r#"{"jsonrpc":"2.0","id":1,"method":"m"}"#
        );
    }

    // `Response::from_value` refuses every value that is no Response object.
    #[test]
    fn values_that_are_no_response_are_refused() {
        for value in [
            json!([]),
            json!({ "id": 1, "result": 1 }),
            json!({ "jsonrpc": "1.0", "id": 1, "result": 1 }),
            json!({ "jsonrpc": "2.0", "result": 1 }),
            json!({ "jsonrpc": "2.0", "id": [], "result": 1 }),
            json!({ "jsonrpc": "2.0", "id": 1 }),
            json!({ "jsonrpc": "2.0", "id": 1, "result": 1, "error": { "code": 1, "message": "m" } }),
            json!({ "jsonrpc": "2.0", "id": 1, "error": { "code": 1.5, "message": "m" } }),
            json!({ "jsonrpc": "2.0", "id": 1, "error": { "message": "m" } }),
        ] {
            assert_eq!(Response::from_value(value.clone()), None, "{value}");
        }
    }

    // An error's `data` of null is kept, distinct from an absent `data`.
    #[test]
    fn error_data_null_is_kept() {
        let read = |error: Value| {
            Response::from_value(json!({ "jsonrpc": "2.0", "id": 1, "error": error }))
                .expect("a response")
                .outcome
        };
        let null = read(json!({ "code": 1, "message": "m", "data": null }));
        assert_eq!(null.expect_err("an error").data, Some(Value::Null));
        let absent = read(json!({ "code": 1, "message": "m" }));
        assert_eq!(absent.expect_err("an error").data, None);
    }
}

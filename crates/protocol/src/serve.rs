//! The serving loop a backend runs: it reads one line, answers it, and reads the next.

use std::fmt;
use std::io::{self, BufRead, Write};

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::initialize::{InitializeParams, InitializeResult, VersionRefusal};
use crate::message::{strip_ending, write_message, ErrorCode, ErrorObject, Request, Response};
use crate::options::OptionRefusal;
use crate::PROTOCOL_VERSION;

/// What a backend implements to be served by [`serve`].
///
/// The loop calls one method at a time and waits for its return before it reads the next line, so
/// an implementation needs no concurrency. Neither method ever receives a notification, a request
/// with no `id`: the loop ignores one.
pub trait Backend {
    /// Answers `initialize`. It is called only once the loop has checked that the params'
    /// `protocol` equals [`PROTOCOL_VERSION`] and decoded the params. It is called again for each
    /// such `initialize` until one succeeds, since a refusal leaves the loop uninitialised, and
    /// never after a success, since a later `initialize` is refused before the backend sees it.
    /// Its result is written as the reply, and the loop then accepts other requests.
    ///
    /// # Errors
    ///
    /// Returns an [`OptionRefusal`] where it refuses one of `params.options`: the loop answers the
    /// error -32003 with it as data, and stays uninitialised, so a later `initialize` is judged
    /// again.
    fn initialize(&mut self, params: InitializeParams) -> Result<InitializeResult, OptionRefusal>;

    /// Answers every request other than `initialize`, after a successful `initialize`.
    ///
    /// `params` is the request's params, an object or an array, or `Value::Null` where the request
    /// has none; [`decode_params`] decodes it into a message's type, reading `Value::Null` as `{}`. The result is written as the member `result`, a null included. It is written at
    /// any depth of nesting, while serde_json reads back at most 127 levels, the response object
    /// counting as one: a result nested deeper cannot be read by a reader with that limit.
    ///
    /// # Errors
    ///
    /// Returns a [`HandlerError`], which the loop writes as the error of its code.
    fn handle(&mut self, method: &str, params: Value) -> Result<Value, HandlerError>;
}

/// Decodes the params of a request into the type of its message's params, for [`Backend::handle`].
///
/// The params of every message are given by name, as an object (`design@protocol@initialize-params-by-name`):
/// serde would also decode a structure from an array of its fields in order, params by position,
/// whose meaning would change silently as a later version adds fields. `Value::Null`, which
/// [`Backend::handle`] receives for a request with no params, is read as `{}`, since JSON-RPC 2.0,
/// section 4, lets params be omitted (`design@protocol@absent-params-read-as-empty`). Members
/// beyond those the type declares are ignored (`design@protocol@unknown-members-not-judged`).
///
/// # Errors
///
/// Returns [`HandlerError::InvalidParams`], saying why, where `params` is neither an object nor
/// `Value::Null`, an array included, or where it does not decode into `T`.
pub fn decode_params<T: DeserializeOwned>(params: Value) -> Result<T, HandlerError> {
    let params = match params {
        Value::Null => Value::Object(serde_json::Map::new()),
        Value::Object(_) => params,
        _ => {
            return Err(HandlerError::InvalidParams(
                "params must be an object, given by name".to_owned(),
            ))
        }
    };
    serde_json::from_value(params).map_err(|error| HandlerError::InvalidParams(error.to_string()))
}

/// Why [`Backend::handle`] gave no result.
// The string of `InvalidParams` and `Internal` is the error's data:
// `design@protocol@error-data-says-why`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandlerError {
    /// The backend does not serve the method: answered -32601, with no data.
    MethodNotFound,
    /// The params do not match the method's type: answered -32602, the string, saying why, as the
    /// error's data.
    InvalidParams(String),
    /// The backend failed while answering: answered -32603, the string, saying why, as the error's
    /// data.
    Internal(String),
}

impl HandlerError {
    fn into_error(self) -> ErrorObject {
        match self {
            HandlerError::MethodNotFound => ErrorCode::MethodNotFound.error(None),
            HandlerError::InvalidParams(why) => {
                ErrorCode::InvalidParams.error(Some(Value::String(why)))
            }
            HandlerError::Internal(why) => ErrorCode::InternalError.error(Some(Value::String(why))),
        }
    }
}

/// Why [`serve`] stopped before the end of its input.
#[derive(Debug)]
pub enum ServeError {
    /// Reading a line failed.
    Read(io::Error),
    /// Writing or flushing an answer failed, a broken pipe for instance; the answer is lost. A
    /// failure after part of the answer was written leaves that part, a line with no end, in the
    /// output stream.
    Write(io::Error),
}

impl fmt::Display for ServeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServeError::Read(error) => write!(f, "reading a request failed: {error}"),
            ServeError::Write(error) => write!(f, "writing an answer failed: {error}"),
        }
    }
}

impl std::error::Error for ServeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ServeError::Read(error) | ServeError::Write(error) => Some(error),
        }
    }
}

/// Serves the protocol over `reader` and `writer`, a backend's standard input and standard output.
///
/// It reads one line, writes its answer, if it has one, as one line and flushes it, then reads the
/// next line: at most one request is in flight. Before a successful `initialize`, every other
/// request with an `id` is refused, and a notification is ignored, as it is at any time;
/// `initialize` with another protocol version than [`PROTOCOL_VERSION`] is refused and leaves the
/// loop uninitialised. A line is split on the byte 0x0A alone, and one carriage return right before
/// that byte is removed; a last line that ends with no newline keeps every byte, a carriage return
/// included (`design@protocol@transport-framing`). A line has no bound on its length: the whole
/// line is held in memory before it is judged. Nothing but answers is written to `writer`, so a
/// backend writes its logs to its standard error (`design@protocol@logs-on-stderr`).
///
/// # Errors
///
/// Returns when its input ends, with `Ok`, so a backend exits when ventus closes its standard
/// input (`design@protocol@long-lived-backend`). Returns [`ServeError::Write`] when an answer
/// cannot be written, and reads no further line; [`ServeError::Read`] when reading fails.
pub fn serve(
    mut reader: impl BufRead,
    mut writer: impl Write,
    backend: &mut impl Backend,
) -> Result<(), ServeError> {
    let mut session = Session::default();
    let mut raw = Vec::new();
    loop {
        raw.clear();
        if reader
            .read_until(b'\n', &mut raw)
            .map_err(ServeError::Read)?
            == 0
        {
            return Ok(());
        }
        if let Some(answer) = session.answer(&raw, backend) {
            write_message(&mut writer, &answer).map_err(ServeError::Write)?;
        }
    }
}

/// The state the loop keeps between lines: whether `initialize` succeeded.
#[derive(Debug, Default)]
struct Session {
    initialized: bool,
}

impl Session {
    /// Judges one line read, its ending included, and returns its answer, or `None` where the line
    /// gets none. The rows of the table of `design@protocol@error-codes` are judged in order, the
    /// first that matches applying.
    fn answer(&mut self, raw: &[u8], backend: &mut impl Backend) -> Option<Response> {
        let line = strip_ending(raw);
        // Row 1: an empty line is skipped (`design@protocol@empty-line-skipped`).
        if line.is_empty() {
            return None;
        }
        // Row 2: not valid UTF-8, or not one JSON value. A line of whitespace only is no JSON
        // value, and serde_json refuses a byte order mark and an escaped lone surrogate.
        let parsed = std::str::from_utf8(line)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(text).ok());
        let Some(value) = parsed else {
            let data = Value::String(String::from_utf8_lossy(line).into_owned());
            return Some(Response {
                id: Value::Null,
                outcome: Err(ErrorCode::ParseError.error(Some(data))),
            });
        };
        // Row 3: a batch, or no request envelope.
        let Some(request) = Request::from_value(value) else {
            return Some(Response {
                id: Value::Null,
                outcome: Err(ErrorCode::InvalidRequest.error(None)),
            });
        };
        // Row 4: a notification is ignored.
        let id = request.id?;
        let outcome = self.dispatch(&request.method, request.params, backend);
        Some(Response { id, outcome })
    }

    /// Rows 5 to 15: a request with an `id`.
    fn dispatch(
        &mut self,
        method: &str,
        params: Option<Value>,
        backend: &mut impl Backend,
    ) -> Result<Value, ErrorObject> {
        if method == "initialize" {
            // Row 6 before rows 7 to 11: a second `initialize` is judged before its params and
            // its version (`design@protocol@initialize-refusal-order`).
            if self.initialized {
                return Err(ErrorCode::AlreadyInitialized.error(None));
            }
            return self.initialize(params, backend);
        }
        // Row 5.
        if !self.initialized {
            return Err(ErrorCode::NotInitialized.error(None));
        }
        // Rows 12 to 15: the handler's answer.
        backend
            .handle(method, params.unwrap_or(Value::Null))
            .map_err(HandlerError::into_error)
    }

    /// Rows 7 to 11: the version is compared before the rest of the params is decoded
    /// (`design@protocol@version-before-params`), and the backend judges its option values
    /// last, since it sees the request only once its version is accepted.
    fn initialize(
        &mut self,
        params: Option<Value>,
        backend: &mut impl Backend,
    ) -> Result<Value, ErrorObject> {
        // Row 7: params by name only, an object holding a string `protocol`. serde would also
        // decode the struct from an array of its fields in order, params by position, whose
        // meaning would change silently as fields are added
        // (`design@protocol@initialize-params-by-name`).
        let Some(params @ Value::Object(_)) = params else {
            return Err(ErrorCode::InvalidParams.error(None));
        };
        let Some(Value::String(protocol)) = params.get("protocol") else {
            return Err(ErrorCode::InvalidParams.error(None));
        };
        // Row 8: the version alone is read before it is compared, so that an `initialize` of
        // another version, whose other params may have another shape, is answered -32001 with
        // both versions, never -32602 (`design@protocol@version-before-params`).
        if protocol != PROTOCOL_VERSION {
            let refusal = VersionRefusal {
                supported: PROTOCOL_VERSION.to_owned(),
                requested: protocol.clone(),
            };
            // Two strings, which serde_json always writes.
            let data = serde_json::to_value(refusal).expect("a VersionRefusal serialises");
            return Err(ErrorCode::ProtocolVersionRefused.error(Some(data)));
        }
        // Row 9: the rest of the params, of this version's shape.
        let Ok(params) = serde_json::from_value::<InitializeParams>(params) else {
            return Err(ErrorCode::InvalidParams.error(None));
        };
        let result: InitializeResult = match backend.initialize(params) {
            Ok(result) => result,
            Err(refusal) => {
                // Row 10: the loop stays uninitialised. An `OptionRefusal` holds two strings, which
                // serde_json always writes.
                let data = serde_json::to_value(refusal).expect("an OptionRefusal serialises");
                return Err(ErrorCode::OptionRefused.error(Some(data)));
            }
        };
        // Row 11.
        self.initialized = true;
        // The reply's types hold strings, booleans, integers, floating-point numbers, JSON values,
        // lists, structures, enums and maps keyed by strings; serde_json writes each without failing,
        // a floating-point number that is not finite as null.
        Ok(serde_json::to_value(result).expect("an InitializeResult always serialises"))
    }
}

//! The line loop shared by both roles: framing, JSON-RPC checks, the order of
//! the rows of "How a backend answers each line", and validators of params.

use serde_json::{json, Map, Value};
use std::io::{BufRead, Write};

/// The protocol version this backend speaks.
pub const PROTOCOL: &str = "0.3";

/// Why `initialize` is refused after the version check.
pub enum InitError {
    /// Row 9: params do not decode into `InitializeParams`.
    InvalidParams,
    /// Row 10: an option value is refused.
    OptionRefused { option: String, reason: String },
}

/// Why a method other than `initialize` fails.
pub enum MethodError {
    /// Row 13: params are not an object of the method's type.
    InvalidParams(String),
    /// Row 14: the backend failed while answering.
    Internal(String),
}

/// One role's behaviour.
pub trait Role {
    /// Checks the options and returns the result of `initialize`.
    fn initialize(&mut self, options: &Map<String, Value>) -> Result<Value, InitError>;
    /// Answers a method of the role, or `None` when the role does not serve it.
    fn serve(&self, method: &str, params: Option<&Value>) -> Option<Result<Value, MethodError>>;
}

fn error(id: Value, code: i64, message: &str, data: Option<Value>) -> Value {
    let mut err = json!({ "code": code, "message": message });
    if let Some(d) = data {
        err["data"] = d;
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": err })
}

fn success(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// A request as JSON-RPC 2.0 section 4 defines it: `(method, id, params)`,
/// the id `None` for a notification.
type Request<'a> = (&'a str, Option<&'a Value>, Option<&'a Value>);

fn as_request(v: &Value) -> Option<Request<'_>> {
    let obj = v.as_object()?;
    if obj.get("jsonrpc") != Some(&Value::String("2.0".into())) {
        return None;
    }
    let method = obj.get("method")?.as_str()?;
    let id = obj.get("id");
    if let Some(id) = id {
        if !(id.is_string() || id.is_number() || id.is_null()) {
            return None;
        }
    }
    let params = obj.get("params");
    if let Some(p) = params {
        if !(p.is_object() || p.is_array()) {
            return None;
        }
    }
    Some((method, id, params))
}

/// The state of the loop: whether `initialize` has succeeded.
struct Session<R: Role> {
    role: R,
    initialized: bool,
}

impl<R: Role> Session<R> {
    /// Judges one line, its ending removed; returns the answer, if any.
    fn answer(&mut self, line: &[u8]) -> Option<Value> {
        // Row 1.
        if line.is_empty() {
            return None;
        }
        // Row 2.
        let text = match std::str::from_utf8(line) {
            Ok(t) => t,
            Err(_) => {
                let data = String::from_utf8_lossy(line).into_owned();
                return Some(error(
                    Value::Null,
                    -32700,
                    "Parse error",
                    Some(Value::String(data)),
                ));
            }
        };
        let value: Value = match serde_json::from_str(text) {
            Ok(v) => v,
            Err(_) => {
                return Some(error(
                    Value::Null,
                    -32700,
                    "Parse error",
                    Some(Value::String(text.into())),
                ));
            }
        };
        // Row 3.
        let Some((method, id, params)) = as_request(&value) else {
            return Some(error(Value::Null, -32600, "Invalid Request", None));
        };
        // Row 4.
        let id = id?.clone();
        // Row 5.
        if method != "initialize" && !self.initialized {
            return Some(error(id, -32002, "Not initialized", None));
        }
        if method == "initialize" {
            return Some(self.initialize(id, params));
        }
        // Rows 12 to 15.
        Some(match self.role.serve(method, params) {
            None => error(id, -32601, "Method not found", None),
            Some(Ok(result)) => success(id, result),
            Some(Err(MethodError::InvalidParams(why))) => {
                error(id, -32602, "Invalid params", Some(Value::String(why)))
            }
            Some(Err(MethodError::Internal(why))) => {
                error(id, -32603, "Internal error", Some(Value::String(why)))
            }
        })
    }

    fn initialize(&mut self, id: Value, params: Option<&Value>) -> Value {
        // Row 6.
        if self.initialized {
            return error(id, -32004, "Already initialized", None);
        }
        // Row 7.
        let Some(obj) = params.and_then(Value::as_object) else {
            return error(id, -32602, "Invalid params", None);
        };
        let Some(requested) = obj.get("protocol").and_then(Value::as_str) else {
            return error(id, -32602, "Invalid params", None);
        };
        // Row 8.
        if requested != PROTOCOL {
            let data = json!({ "requested": requested, "supported": PROTOCOL });
            return error(id, -32001, "Protocol version refused", Some(data));
        }
        // Row 9: `options` is an object whose every member is an OptionValue.
        let options = match obj.get("options").and_then(Value::as_object) {
            Some(o)
                if o.values()
                    .all(|v| v.is_boolean() || v.is_number() || v.is_string()) =>
            {
                o
            }
            _ => return error(id, -32602, "Invalid params", None),
        };
        // Rows 9 to 11.
        match self.role.initialize(options) {
            Ok(result) => {
                self.initialized = true;
                success(id, result)
            }
            Err(InitError::InvalidParams) => error(id, -32602, "Invalid params", None),
            Err(InitError::OptionRefused { option, reason }) => error(
                id,
                -32003,
                "Option refused",
                Some(json!({ "option": option, "reason": reason })),
            ),
        }
    }
}

/// Reads standard input line by line and answers on standard output, until
/// standard input ends.
pub fn run<R: Role>(role: R) {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    let mut session = Session {
        role,
        initialized: false,
    };
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match input.read_until(b'\n', &mut buf) {
            Ok(0) => return,
            Ok(_) => {}
            Err(e) => {
                eprintln!("reading standard input failed: {e}");
                return;
            }
        }
        // Remove the newline, then one carriage return before it; a last
        // line with no newline keeps every byte.
        if buf.last() == Some(&b'\n') {
            buf.pop();
            if buf.last() == Some(&b'\r') {
                buf.pop();
            }
        }
        if let Some(answer) = session.answer(&buf) {
            let mut line = answer.to_string();
            line.push('\n');
            if output
                .write_all(line.as_bytes())
                .and_then(|()| output.flush())
                .is_err()
            {
                eprintln!("writing standard output failed");
                return;
            }
        }
    }
}

// --- Validators of params, returning a string saying why on failure. ---

/// The params as an object; absent params are refused, since every message's
/// params are an object, `{}` where it has none.
pub fn params_object(params: Option<&Value>) -> Result<&Map<String, Value>, String> {
    match params {
        Some(Value::Object(o)) => Ok(o),
        Some(_) => Err("params are not an object".into()),
        None => Err("params are absent; an object is required".into()),
    }
}

pub fn req_str<'a>(obj: &'a Map<String, Value>, key: &str) -> Result<&'a str, String> {
    match obj.get(key) {
        Some(Value::String(s)) => Ok(s),
        Some(_) => Err(format!("member `{key}` is not a string")),
        None => Err(format!("member `{key}` is missing")),
    }
}

pub fn req_array<'a>(obj: &'a Map<String, Value>, key: &str) -> Result<&'a Vec<Value>, String> {
    match obj.get(key) {
        Some(Value::Array(a)) => Ok(a),
        Some(_) => Err(format!("member `{key}` is not an array")),
        None => Err(format!("member `{key}` is missing")),
    }
}

pub fn req_number(obj: &Map<String, Value>, key: &str) -> Result<f64, String> {
    match obj.get(key) {
        Some(Value::Number(n)) => Ok(n.as_f64().unwrap_or(f64::NAN)),
        Some(_) => Err(format!("member `{key}` is not a number")),
        None => Err(format!("member `{key}` is missing")),
    }
}

fn is_uint(v: &Value) -> bool {
    v.as_u64().is_some()
}

/// Checks a `TaskDescription`.
pub fn check_task_description(v: &Value) -> Result<(), String> {
    let t = v.as_object().ok_or("`task` is not an object")?;
    let argv = req_array(t, "argv")?;
    if !argv.iter().all(Value::is_string) {
        return Err("`argv` holds a value that is not a string".into());
    }
    match t.get("env") {
        Some(Value::Object(env)) if env.values().all(Value::is_string) => {}
        Some(_) => return Err("`env` is not an object of strings".into()),
        None => return Err("member `env` is missing".into()),
    }
    match t.get("resources") {
        Some(Value::Object(r)) => {
            if !r.get("cores").is_some_and(is_uint) {
                return Err("`resources.cores` is missing or not a non-negative integer".into());
            }
            if let Some((k, _)) = r.iter().find(|(_, v)| !is_uint(v)) {
                return Err(format!("`resources.{k}` is not a non-negative integer"));
            }
        }
        Some(_) => return Err("`resources` is not an object".into()),
        None => return Err("member `resources` is missing".into()),
    }
    req_str(t, "stderr")?;
    req_str(t, "stdout")?;
    req_str(t, "working_dir")?;
    match t.get("walltime_s") {
        None | Some(Value::Null) | Some(Value::Number(_)) => Ok(()),
        Some(_) => Err("`walltime_s` is not a number".into()),
    }
}

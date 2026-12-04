//! The claims of the serving loop, each tested in-process over byte streams, through the crate's
//! public API, with a backend that exists only in these tests.

use std::cell::RefCell;
use std::io::{self, BufRead, Read, Write};
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};
use ventus_protocol::{
    decode_params, serve, Backend, Capabilities, HandlerError, InitializeParams, InitializeResult,
    OptionRefusal, OptionValue, Role, ServeError, PROTOCOL_VERSION,
};

/// A backend whose methods exist only in these tests. It replies to `initialize` with the one role
/// it is built with, and records every method its handler sees, and how many times `initialize`
/// was called.
struct TestBackend {
    role: Role,
    handled: Vec<String>,
    initialize_calls: usize,
}

impl TestBackend {
    fn new(role: Role) -> Self {
        TestBackend {
            role,
            handled: Vec::new(),
            initialize_calls: 0,
        }
    }
}

impl Backend for TestBackend {
    fn initialize(&mut self, params: InitializeParams) -> Result<InitializeResult, OptionRefusal> {
        self.initialize_calls += 1;
        // An option named `refuse` is refused, its value being the reason (row 10).
        if let Some(OptionValue::String(reason)) = params.options.get("refuse") {
            return Err(OptionRefusal {
                option: "refuse".to_owned(),
                reason: reason.clone(),
            });
        }
        Ok(InitializeResult {
            name: "test-backend".to_owned(),
            version: "1.2.3".to_owned(),
            role: self.role,
            capabilities: Capabilities::default(),
            options: Vec::new(),
            executor: None,
        })
    }

    fn handle(&mut self, method: &str, params: Value) -> Result<Value, HandlerError> {
        self.handled.push(method.to_owned());
        match method {
            "echo" => Ok(params),
            "null" => Ok(Value::Null),
            // Params typed as an object whose `value` is an unsigned integer; fails on demand.
            "typed" => {
                let Some(value) = params.get("value").and_then(Value::as_u64) else {
                    return Err(HandlerError::InvalidParams(
                        "value must be an unsigned integer".to_owned(),
                    ));
                };
                if params.get("fail") == Some(&Value::Bool(true)) {
                    return Err(HandlerError::Internal(
                        "failed on demand\nsecond line".to_owned(),
                    ));
                }
                Ok(json!({ "value": value }))
            }
            _ => Err(HandlerError::MethodNotFound),
        }
    }
}

const INIT: &str =
    r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocol":"0.3","options":{}}}"#;

/// The reply of `TestBackend`, built with the role `Project`, to a successful `initialize` with the
/// given id.
fn init_reply(id: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": {
            "name": "test-backend",
            "version": "1.2.3",
            "role": "project",
            "capabilities": {},
            "options": [],
        },
    })
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn error_with_data(id: Value, code: i64, message: &str, data: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message, "data": data },
    })
}

/// Serves `input` to `backend` and returns the raw output and the loop's outcome.
fn serve_bytes(input: &[u8], backend: &mut TestBackend) -> (Vec<u8>, Result<(), ServeError>) {
    let mut output = Vec::new();
    let outcome = serve(input, &mut output, backend);
    (output, outcome)
}

/// Serves `input` to a fresh backend, checks that the loop ended without error, and returns each
/// answer line read back as JSON.
fn answers(input: &[u8]) -> Vec<Value> {
    answers_with(input, &mut TestBackend::new(Role::Project))
}

fn answers_with(input: &[u8], backend: &mut TestBackend) -> Vec<Value> {
    let (output, outcome) = serve_bytes(input, backend);
    outcome.expect("the loop ends without error at the end of its input");
    let text = String::from_utf8(output).expect("the answers are UTF-8");
    text.lines()
        .map(|line| serde_json::from_str(line).expect("each answer line is one JSON value"))
        .collect()
}

fn lines(lines: &[&str]) -> Vec<u8> {
    lines
        .iter()
        .flat_map(|line| format!("{line}\n").into_bytes())
        .collect()
}

// Claim 1: a message written is one line, and reads back equal.
#[test]
fn message_written_is_one_line_and_reads_back_equal() {
    let text = "a\nb\tc\u{1}d\u{1f}e\r\u{7f}f";
    let input = lines(&[
        INIT,
        &json!({"jsonrpc":"2.0","id":1,"method":"echo","params":{"text":text}}).to_string(),
        r#"{"jsonrpc":"2.0","id":2,"method":"typed","params":{"value":3,"fail":true}}"#,
    ]);
    let (output, outcome) = serve_bytes(&input, &mut TestBackend::new(Role::Project));
    outcome.unwrap();
    let written: Vec<&[u8]> = output.split_inclusive(|byte| *byte == b'\n').collect();
    assert_eq!(written.len(), 3, "three answers, each ended by a newline");
    for line in &written {
        let (last, body) = line.split_last().unwrap();
        assert_eq!(*last, b'\n', "an answer ends with one newline");
        assert!(
            body.iter().all(|byte| *byte >= 0x20),
            "an answer holds no raw control character: {:?}",
            String::from_utf8_lossy(body)
        );
    }
    let read_back = |line: &[u8]| serde_json::from_slice::<Value>(line).unwrap();
    assert_eq!(
        read_back(written[1]),
        json!({"jsonrpc":"2.0","id":1,"result":{"text":text}})
    );
    assert_eq!(
        read_back(written[2]),
        error_with_data(
            json!(2),
            -32603,
            "Internal error",
            json!("failed on demand\nsecond line")
        )
    );
}

// Claim 2: a batch is refused, and the loop goes on to the next line.
#[test]
fn batch_is_refused() {
    let input = lines(&[&format!("[{INIT}]"), INIT]);
    assert_eq!(
        answers(&input),
        vec![
            error(Value::Null, -32600, "Invalid Request"),
            init_reply(json!(0))
        ]
    );
}

// Claim 3: a line that is not one JSON value is reported with the line.
#[test]
fn line_not_json_is_reported_with_the_line() {
    let mut input = b"not json at all\n".to_vec();
    input.extend_from_slice(b"{\"bad\xff\xfe utf8\"}\n");
    input.extend_from_slice(format!("{INIT}\n").as_bytes());
    assert_eq!(
        answers(&input),
        vec![
            error_with_data(Value::Null, -32700, "Parse error", json!("not json at all")),
            error_with_data(
                Value::Null,
                -32700,
                "Parse error",
                json!("{\"bad\u{fffd}\u{fffd} utf8\"}")
            ),
            init_reply(json!(0)),
        ]
    );
}

// Claim 4: nothing is accepted before `initialize`.
#[test]
fn nothing_is_accepted_before_initialize() {
    let request = r#"{"jsonrpc":"2.0","id":1,"method":"echo","params":{"x":1}}"#;
    let input = lines(&[request, INIT, request]);
    let mut backend = TestBackend::new(Role::Project);
    assert_eq!(
        answers_with(&input, &mut backend),
        vec![
            error(json!(1), -32002, "Not initialized"),
            init_reply(json!(0)),
            json!({"jsonrpc":"2.0","id":1,"result":{"x":1}}),
        ]
    );
    assert_eq!(
        backend.handled,
        vec!["echo"],
        "the refused request never reached the handler"
    );
}

// Claim 5: a version mismatch is refused with both versions, and the loop stays uninitialised.
#[test]
fn version_mismatch_is_refused_with_both_versions() {
    let other = format!("{PROTOCOL_VERSION}0");
    let input = lines(&[
        &json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocol":other,"options":{}}})
            .to_string(),
        r#"{"jsonrpc":"2.0","id":1,"method":"echo","params":{}}"#,
    ]);
    let mut backend = TestBackend::new(Role::Project);
    assert_eq!(
        answers_with(&input, &mut backend),
        vec![
            error_with_data(
                json!(0),
                -32001,
                "Protocol version refused",
                json!({"supported": PROTOCOL_VERSION, "requested": other})
            ),
            error(json!(1), -32002, "Not initialized"),
        ]
    );
    assert_eq!(
        backend.initialize_calls, 0,
        "a refused version never reaches the backend"
    );
}

// Claim 6: each other row of the table of `design@protocol@error-codes` has its answer, in the
// table's order.

#[test]
fn row_1_empty_line_gets_no_answer() {
    let input = lines(&["", "\r", INIT]);
    assert_eq!(answers(&input), vec![init_reply(json!(0))]);
}

#[test]
fn row_2_line_of_spaces_is_a_parse_error() {
    let input = lines(&["   ", INIT]);
    assert_eq!(
        answers(&input),
        vec![
            error_with_data(Value::Null, -32700, "Parse error", json!("   ")),
            init_reply(json!(0)),
        ]
    );
}

#[test]
fn row_2_line_beginning_with_a_byte_order_mark_is_a_parse_error() {
    let line = format!("\u{feff}{INIT}");
    let input = lines(&[&line, INIT]);
    assert_eq!(
        answers(&input),
        vec![
            error_with_data(Value::Null, -32700, "Parse error", json!(line)),
            init_reply(json!(0)),
        ]
    );
}

#[test]
fn crlf_line_reads_as_the_same_message_as_lf() {
    let input = format!("{INIT}\r\nnot json\r\n");
    assert_eq!(
        answers(input.as_bytes()),
        vec![
            init_reply(json!(0)),
            error_with_data(Value::Null, -32700, "Parse error", json!("not json")),
        ]
    );
}

#[test]
fn row_3_response_object_is_an_invalid_request() {
    let input = lines(&[r#"{"jsonrpc":"2.0","id":1,"result":{}}"#, INIT]);
    assert_eq!(
        answers(&input),
        vec![
            error(Value::Null, -32600, "Invalid Request"),
            init_reply(json!(0))
        ]
    );
}

#[test]
fn row_3_value_that_is_no_request_envelope_is_an_invalid_request() {
    for line in [
        r#"{"jsonrpc":"1.0","id":1,"method":"initialize","params":{"protocol":"0.3","options":{}}}"#,
        r#"{"id":1,"method":"initialize","params":{"protocol":"0.3","options":{}}}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":null}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":7}"#,
        r#"{"jsonrpc":"2.0","id":{},"method":"initialize","params":{"protocol":"0.3","options":{}}}"#,
        r#""a string""#,
    ] {
        let input = lines(&[line, INIT]);
        assert_eq!(
            answers(&input),
            vec![
                error(Value::Null, -32600, "Invalid Request"),
                init_reply(json!(0))
            ],
            "line {line}"
        );
    }
}

#[test]
fn row_2_carriage_return_is_removed_only_before_a_newline() {
    let mut input = b"x\r\r\n".to_vec();
    input.extend_from_slice(format!("{INIT}\nabc\r").as_bytes());
    assert_eq!(
        answers(&input),
        vec![
            error_with_data(Value::Null, -32700, "Parse error", json!("x\r")),
            init_reply(json!(0)),
            error_with_data(Value::Null, -32700, "Parse error", json!("abc\r")),
        ]
    );
}

#[test]
fn row_2_lone_carriage_return_at_end_of_input_is_a_parse_error() {
    let input = format!("{INIT}\n\r");
    assert_eq!(
        answers(input.as_bytes()),
        vec![
            init_reply(json!(0)),
            error_with_data(Value::Null, -32700, "Parse error", json!("\r")),
        ]
    );
}

#[test]
fn row_3_id_of_another_type_is_an_invalid_request() {
    for id in ["true", "[1]"] {
        let line = format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"initialize","params":{{"protocol":"0.3","options":{{}}}}}}"#
        );
        let input = lines(&[&line, INIT]);
        assert_eq!(
            answers(&input),
            vec![
                error(Value::Null, -32600, "Invalid Request"),
                init_reply(json!(0))
            ],
            "id {id}"
        );
    }
}

#[test]
fn row_3_params_of_another_type_is_an_invalid_request() {
    for params in [r#""0.1""#, "1", "true"] {
        let line = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{params}}}"#);
        let input = lines(&[&line, INIT]);
        assert_eq!(
            answers(&input),
            vec![
                error(Value::Null, -32600, "Invalid Request"),
                init_reply(json!(0))
            ],
            "params {params}"
        );
    }
}

#[test]
fn row_4_notification_is_never_dispatched() {
    let input = lines(&[
        r#"{"jsonrpc":"2.0","method":"initialize","params":{"protocol":"0.3","options":{}}}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":"echo","params":{}}"#,
        INIT,
        r#"{"jsonrpc":"2.0","method":"echo","params":{}}"#,
    ]);
    let mut backend = TestBackend::new(Role::Project);
    assert_eq!(
        answers_with(&input, &mut backend),
        vec![
            error(json!(1), -32002, "Not initialized"),
            init_reply(json!(0))
        ]
    );
    assert_eq!(
        backend.initialize_calls, 1,
        "the notification initialize was not dispatched"
    );
    assert!(
        backend.handled.is_empty(),
        "the notification echo was not dispatched"
    );
}

#[test]
fn row_4_notification_gets_no_answer() {
    let input = lines(&[
        r#"{"jsonrpc":"2.0","method":"echo","params":{}}"#,
        INIT,
        r#"{"jsonrpc":"2.0","method":"echo","params":{}}"#,
    ]);
    assert_eq!(answers(&input), vec![init_reply(json!(0))]);
}

#[test]
fn request_envelope_with_an_extra_member_is_answered() {
    let input = lines(&[
        INIT,
        r#"{"jsonrpc":"2.0","id":1,"method":"echo","params":{},"extra":true}"#,
    ]);
    assert_eq!(
        answers(&input),
        vec![
            init_reply(json!(0)),
            json!({"jsonrpc":"2.0","id":1,"result":{}})
        ]
    );
}

#[test]
fn request_whose_id_is_a_number_with_a_fraction_is_answered_with_that_id() {
    let input = lines(&[
        r#"{"jsonrpc":"2.0","id":1.5,"method":"initialize","params":{"protocol":"0.3","options":{}}}"#,
    ]);
    assert_eq!(answers(&input), vec![init_reply(json!(1.5))]);
}

#[test]
fn request_whose_id_is_null_is_answered() {
    let input = lines(&[
        r#"{"jsonrpc":"2.0","id":null,"method":"initialize","params":{"protocol":"0.3","options":{}}}"#,
    ]);
    assert_eq!(answers(&input), vec![init_reply(Value::Null)]);
}

#[test]
fn row_6_second_initialize_is_already_initialized() {
    let input = lines(&[INIT, INIT]);
    assert_eq!(
        answers(&input),
        vec![
            init_reply(json!(0)),
            error(json!(0), -32004, "Already initialized")
        ]
    );
}

#[test]
fn row_6_second_initialize_is_refused_before_its_params_and_version_are_judged() {
    let input = lines(&[
        INIT,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocol":9}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocol":"9.9"}}"#,
    ]);
    let mut backend = TestBackend::new(Role::Project);
    assert_eq!(
        answers_with(&input, &mut backend),
        vec![
            init_reply(json!(0)),
            error(json!(1), -32004, "Already initialized"),
            error(json!(2), -32004, "Already initialized"),
        ]
    );
    assert_eq!(backend.initialize_calls, 1);
}

#[test]
fn row_7_initialize_params_by_position_are_invalid_params() {
    let input = lines(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":["0.1"]}"#,
        INIT,
    ]);
    assert_eq!(
        answers(&input),
        vec![
            error(json!(1), -32602, "Invalid params"),
            init_reply(json!(0))
        ]
    );
}

#[test]
fn initialize_with_an_extra_member_in_its_params_succeeds() {
    let input = lines(&[
        r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocol":"0.3","options":{},"extra":1}}"#,
    ]);
    assert_eq!(answers(&input), vec![init_reply(json!(0))]);
}

#[test]
fn row_8_version_must_equal_exactly() {
    let truncated = &PROTOCOL_VERSION[..PROTOCOL_VERSION.len() - 1];
    let near_misses = [
        String::new(),
        truncated.to_owned(),
        format!(" {PROTOCOL_VERSION}"),
        format!("{PROTOCOL_VERSION} "),
    ];
    for other in &near_misses {
        let line =
            json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocol":other,"options":{}}})
                .to_string();
        let input = lines(&[&line]);
        assert_eq!(
            answers(&input),
            vec![error_with_data(
                json!(0),
                -32001,
                "Protocol version refused",
                json!({"supported": PROTOCOL_VERSION, "requested": other})
            )],
            "version {other:?}"
        );
    }
}

// The version "0.1", which the reply of a list of roles was served under, is refused since the
// reply carries one role (`design@protocol@version-exchange`).
#[test]
fn the_version_before_one_role_per_process_is_refused() {
    let input = lines(&[
        r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocol":"0.1","options":{}}}"#,
    ]);
    assert_eq!(
        answers(&input),
        vec![error_with_data(
            json!(0),
            -32001,
            "Protocol version refused",
            json!({"supported": PROTOCOL_VERSION, "requested": "0.1"})
        )]
    );
}

#[test]
fn row_7_initialize_whose_params_hold_no_string_protocol_is_invalid_params() {
    let input = lines(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocol":9}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"initialize"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"initialize","params":{"options":{}}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"initialize","params":{"protocol":null,"options":{}}}"#,
        INIT,
    ]);
    let mut backend = TestBackend::new(Role::Project);
    assert_eq!(
        answers_with(&input, &mut backend),
        vec![
            error(json!(1), -32602, "Invalid params"),
            error(json!(2), -32602, "Invalid params"),
            error(json!(3), -32602, "Invalid params"),
            error(json!(4), -32602, "Invalid params"),
            init_reply(json!(0)),
        ]
    );
    assert_eq!(
        backend.initialize_calls, 1,
        "only the last reached the backend"
    );
}

// The version is compared before the rest of the params is decoded
// (`design@protocol@version-before-params`): an `initialize` of an earlier version, whose params
// hold no `options`, is refused with both versions, not as params that do not decode, and never
// reaches the backend.
#[test]
fn row_8_earlier_version_with_other_params_is_refused_with_both_versions() {
    let input = lines(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocol":"0.2"}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocol":"0.2","options":[1]}}"#,
    ]);
    let mut backend = TestBackend::new(Role::Project);
    assert_eq!(
        answers_with(&input, &mut backend),
        vec![
            error_with_data(
                json!(1),
                -32001,
                "Protocol version refused",
                json!({"supported": PROTOCOL_VERSION, "requested": "0.2"})
            ),
            error_with_data(
                json!(2),
                -32001,
                "Protocol version refused",
                json!({"supported": PROTOCOL_VERSION, "requested": "0.2"})
            ),
        ]
    );
    assert_eq!(
        backend.initialize_calls, 0,
        "a refused version never reaches the backend"
    );
}

// Row 9: the version is right, and the rest of the params does not decode.
#[test]
fn row_9_initialize_of_this_version_whose_params_do_not_decode_is_invalid_params() {
    let input = lines(&[
        &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocol":PROTOCOL_VERSION}})
            .to_string(),
        &json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocol":PROTOCOL_VERSION,"options":{"x":[1]}}})
            .to_string(),
        INIT,
    ]);
    let mut backend = TestBackend::new(Role::Project);
    assert_eq!(
        answers_with(&input, &mut backend),
        vec![
            error(json!(1), -32602, "Invalid params"),
            error(json!(2), -32602, "Invalid params"),
            init_reply(json!(0)),
        ]
    );
    assert_eq!(
        backend.initialize_calls, 1,
        "only the last reached the backend"
    );
}

#[test]
fn row_10_refused_option_value_is_option_refused_and_the_loop_stays_uninitialised() {
    let refused = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {"protocol": PROTOCOL_VERSION, "options": {"refuse": "too large"}},
    });
    let input = lines(&[
        &refused.to_string(),
        r#"{"jsonrpc":"2.0","id":2,"method":"echo","params":{}}"#,
        INIT,
        INIT,
    ]);
    let mut backend = TestBackend::new(Role::Project);
    assert_eq!(
        answers_with(&input, &mut backend),
        vec![
            error_with_data(
                json!(1),
                -32003,
                "Option refused",
                json!({"option": "refuse", "reason": "too large"})
            ),
            error(json!(2), -32002, "Not initialized"),
            init_reply(json!(0)),
            error(json!(0), -32004, "Already initialized"),
        ]
    );
    // The doc comment of `Backend::initialize`: called again after a refusal, never after a
    // success.
    assert_eq!(backend.initialize_calls, 2);
}

// The params of every message are given by name (`design@protocol@initialize-params-by-name`):
// `decode_params` refuses params by position or of any other type than an object, reads absent
// params, `Value::Null`, as `{}` (`design@protocol@absent-params-read-as-empty`), and ignores a
// member its type does not declare
// (`design@protocol@unknown-members-not-judged`).
#[test]
fn decode_params_takes_an_object_or_absent_params_only() {
    use ventus_protocol::project::StudyParams;
    let by_name: StudyParams =
        decode_params(json!({"study": "s", "run": "/r", "extra": 1})).expect("an object decodes");
    assert_eq!(
        by_name,
        StudyParams {
            study: "s".to_owned(),
            run: "/r".to_owned()
        }
    );
    use ventus_protocol::project::StudiesParams;
    assert_eq!(
        decode_params::<StudiesParams>(Value::Null),
        Ok(StudiesParams {}),
        "absent params read as {{}}"
    );
    assert!(
        matches!(
            decode_params::<StudyParams>(Value::Null),
            Err(HandlerError::InvalidParams(why)) if why.contains("missing field")
        ),
        "absent params decode as {{}}, which lacks the members of `StudyParams`"
    );
    for params in [json!(["s", "/r"]), json!("s"), json!(1)] {
        let refused = decode_params::<StudyParams>(params.clone()).expect_err("refused");
        assert_eq!(
            refused,
            HandlerError::InvalidParams("params must be an object, given by name".to_owned()),
            "{params}"
        );
    }
    assert!(matches!(
        decode_params::<StudyParams>(json!({"study": "s"})),
        Err(HandlerError::InvalidParams(_))
    ));
}

#[test]
fn row_12_unknown_method_is_method_not_found() {
    let input = lines(&[INIT, r#"{"jsonrpc":"2.0","id":"a","method":"nowhere"}"#]);
    assert_eq!(
        answers(&input),
        vec![
            init_reply(json!(0)),
            error(json!("a"), -32601, "Method not found")
        ]
    );
}

#[test]
fn row_13_params_of_the_wrong_type_are_invalid_params_with_the_handler_string() {
    let input = lines(&[
        INIT,
        r#"{"jsonrpc":"2.0","id":1,"method":"typed","params":{"value":"three"}}"#,
    ]);
    assert_eq!(
        answers(&input),
        vec![
            init_reply(json!(0)),
            error_with_data(
                json!(1),
                -32602,
                "Invalid params",
                json!("value must be an unsigned integer")
            ),
        ]
    );
}

#[test]
fn row_14_handler_failure_is_an_internal_error_with_the_handler_string() {
    let input = lines(&[
        INIT,
        r#"{"jsonrpc":"2.0","id":1,"method":"typed","params":{"value":3,"fail":true}}"#,
    ]);
    assert_eq!(
        answers(&input),
        vec![
            init_reply(json!(0)),
            error_with_data(
                json!(1),
                -32603,
                "Internal error",
                json!("failed on demand\nsecond line")
            ),
        ]
    );
}

#[test]
fn row_15_handler_result_is_answered() {
    let input = lines(&[
        INIT,
        r#"{"jsonrpc":"2.0","id":1,"method":"typed","params":{"value":3}}"#,
    ]);
    assert_eq!(
        answers(&input),
        vec![
            init_reply(json!(0)),
            json!({"jsonrpc":"2.0","id":1,"result":{"value":3}})
        ]
    );
}

#[test]
fn handler_receives_null_when_the_request_has_no_params() {
    let input = lines(&[INIT, r#"{"jsonrpc":"2.0","id":1,"method":"echo"}"#]);
    assert_eq!(
        answers(&input),
        vec![
            init_reply(json!(0)),
            json!({"jsonrpc":"2.0","id":1,"result":null})
        ]
    );
}

#[test]
fn handler_receives_params_by_position_as_the_array() {
    let input = lines(&[
        INIT,
        r#"{"jsonrpc":"2.0","id":1,"method":"echo","params":[1,"a"]}"#,
    ]);
    assert_eq!(
        answers(&input),
        vec![
            init_reply(json!(0)),
            json!({"jsonrpc":"2.0","id":1,"result":[1,"a"]})
        ]
    );
}

#[test]
fn row_15_null_result_is_written_as_result_null() {
    let input = lines(&[INIT, r#"{"jsonrpc":"2.0","id":1,"method":"null"}"#]);
    let (output, outcome) = serve_bytes(&input, &mut TestBackend::new(Role::Project));
    outcome.unwrap();
    let text = String::from_utf8(output).unwrap();
    let last = text.lines().last().unwrap();
    assert_eq!(last, r#"{"jsonrpc":"2.0","id":1,"result":null}"#);
}

#[test]
fn last_line_with_no_newline_is_answered() {
    assert_eq!(answers(INIT.as_bytes()), vec![init_reply(json!(0))]);
}

// The limit of `design@protocol@points-left-open`: a value nested 128 levels deep, the request
// object counting as one, is a line that is not one JSON value, and 127 levels are answered.
#[test]
fn value_nested_128_levels_deep_is_a_parse_error_and_127_levels_are_answered() {
    // The request object is one level, so params of n nested arrays make n + 1 levels.
    let nested = |levels: usize| {
        let params = format!("{}{}", "[".repeat(levels - 1), "]".repeat(levels - 1));
        format!(r#"{{"jsonrpc":"2.0","id":1,"method":"echo","params":{params}}}"#)
    };
    let (deep_127, deep_128) = (nested(127), nested(128));
    let answered: Value = serde_json::from_str(&deep_127).unwrap();
    let input = lines(&[INIT, &deep_127, &deep_128]);
    assert_eq!(
        answers(&input),
        vec![
            init_reply(json!(0)),
            json!({"jsonrpc":"2.0","id":1,"result":answered["params"]}),
            error_with_data(Value::Null, -32700, "Parse error", json!(deep_128)),
        ]
    );
}

// The one role of a backend process, `design@protocol@one-role-per-backend-process`, written as
// the member `role`, its value the role's lowercase name, with no member `roles`.
#[test]
fn each_role_is_written_as_its_lowercase_name() {
    for (role, name) in [(Role::Project, "project"), (Role::Executor, "executor")] {
        let answer = &answers_with(INIT.as_bytes(), &mut TestBackend::new(role))[0];
        let result = answer["result"]
            .as_object()
            .expect("the result is an object");
        assert_eq!(result.get("role"), Some(&json!(name)), "{role:?}");
        assert!(!result.contains_key("roles"), "{role:?}: {answer}");
    }
}

/// The answers and flushes a writer received, shared with the reader of claim 7.
#[derive(Default)]
struct Written {
    bytes: Vec<u8>,
    flushed_answers: usize,
}

struct RecordingWriter(Rc<RefCell<Written>>);

impl Write for RecordingWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().bytes.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        let mut written = self.0.borrow_mut();
        written.flushed_answers = written.bytes.iter().filter(|byte| **byte == b'\n').count();
        Ok(())
    }
}

/// A reader that hands out one line at a time and checks, before starting line n + 1, that the
/// writer already holds n flushed answers. It counts the lines started.
struct LockstepReader {
    lines: Vec<Vec<u8>>,
    started: usize,
    position: usize,
    written: Option<Rc<RefCell<Written>>>,
}

impl LockstepReader {
    fn new(lines: &[&str], written: Option<Rc<RefCell<Written>>>) -> Self {
        LockstepReader {
            lines: lines
                .iter()
                .map(|line| format!("{line}\n").into_bytes())
                .collect(),
            started: 0,
            position: 0,
            written,
        }
    }
}

impl Read for LockstepReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let available = self.fill_buf()?;
        let count = available.len().min(buf.len());
        buf[..count].copy_from_slice(&available[..count]);
        self.consume(count);
        Ok(count)
    }
}

impl BufRead for LockstepReader {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        let current_done = self.started == 0 || self.position == self.lines[self.started - 1].len();
        if current_done {
            if self.started == self.lines.len() {
                return Ok(&[]);
            }
            if let Some(written) = &self.written {
                let flushed = written.borrow().flushed_answers;
                assert!(
                    flushed >= self.started,
                    "line {} was asked for with {flushed} answers flushed",
                    self.started + 1
                );
            }
            self.started += 1;
            self.position = 0;
        }
        Ok(&self.lines[self.started - 1][self.position..])
    }

    fn consume(&mut self, amount: usize) {
        self.position += amount;
    }
}

// Claim 7: one request at a time.
#[test]
fn one_request_at_a_time() {
    let written = Rc::new(RefCell::new(Written::default()));
    let request = r#"{"jsonrpc":"2.0","id":1,"method":"echo","params":{}}"#;
    let reader = LockstepReader::new(&[INIT, request, request, request], Some(written.clone()));
    serve(
        reader,
        RecordingWriter(written.clone()),
        &mut TestBackend::new(Role::Project),
    )
    .unwrap();
    assert_eq!(written.borrow().flushed_answers, 4);
}

// Claim 8: the loop ends at end of input.
#[test]
fn loop_ends_at_end_of_input() {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut output = Vec::new();
        let outcome = serve(
            format!("{INIT}\n").as_bytes(),
            &mut output,
            &mut TestBackend::new(Role::Project),
        );
        sender.send((outcome.is_ok(), output)).unwrap();
    });
    let (ended_ok, output) = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the loop returns once its input ends");
    assert!(ended_ok, "the loop returns without error");
    let answer: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(answer, init_reply(json!(0)));
}

struct FailingWriter;

impl Write for FailingWriter {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::BrokenPipe))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::BrokenPipe))
    }
}

// Claim 9: a failed write ends the loop with an error, and no further line is read.
#[test]
fn failed_write_ends_the_loop_with_an_error() {
    let mut reader = LockstepReader::new(&[INIT, INIT], None);
    let outcome = serve(
        &mut reader,
        FailingWriter,
        &mut TestBackend::new(Role::Project),
    );
    assert!(
        matches!(&outcome, Err(ServeError::Write(error)) if error.kind() == io::ErrorKind::BrokenPipe),
        "{outcome:?}"
    );
    assert_eq!(reader.started, 1, "no line is read after the failed write");
}

struct FailingReader;

impl Read for FailingReader {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("the input failed"))
    }
}

impl BufRead for FailingReader {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        Err(io::Error::other("the input failed"))
    }

    fn consume(&mut self, _amount: usize) {}
}

// Claim 9's counterpart on the input side: a failed read ends the loop with an error.
#[test]
fn failed_read_ends_the_loop_with_an_error() {
    let outcome = serve(
        FailingReader,
        Vec::new(),
        &mut TestBackend::new(Role::Project),
    );
    assert!(
        matches!(&outcome, Err(ServeError::Read(error)) if error.kind() == io::ErrorKind::Other),
        "{outcome:?}"
    );
}

//! An executor backend with fixed answers: it starts nothing, and reports
//! every task ended with exit code 0.

use independent_test_backend::{
    check_task_description, params_object, req_array, req_number, req_str, run, InitError,
    MethodError, Role,
};
use serde_json::{json, Map, Value};

struct Executor;

fn handles(params: Option<&Value>) -> Result<&Vec<Value>, MethodError> {
    let p = params_object(params).map_err(MethodError::InvalidParams)?;
    req_array(p, "handles").map_err(MethodError::InvalidParams)
}

fn states(handles: &[Value]) -> Value {
    let states: Vec<Value> = handles
        .iter()
        .map(|_| json!({ "exit_code": 0, "state": "ended" }))
        .collect();
    json!({ "states": states })
}

impl Role for Executor {
    fn initialize(&mut self, _options: &Map<String, Value>) -> Result<Value, InitError> {
        // No option is declared; undeclared ones are ignored.
        Ok(json!({
            "capabilities": {},
            "executor": {
                "capacities": { "cores": { "amount": 1, "oversubscribable": true } },
                "polling_interval_s": 1.0,
            },
            "name": "independent-test-backend-executor",
            "options": [],
            "role": "executor",
            "version": env!("CARGO_PKG_VERSION"),
        }))
    }

    fn serve(&self, method: &str, params: Option<&Value>) -> Option<Result<Value, MethodError>> {
        let answer = match method {
            "executor/start" => params_object(params)
                .and_then(|p| {
                    req_str(p, "run")?;
                    check_task_description(p.get("task").ok_or("member `task` is missing")?)
                })
                .map_err(MethodError::InvalidParams)
                .map(|()| json!({ "handle": { "task": "fixed" } })),
            "executor/status" => handles(params).map(|h| states(h)),
            "executor/kill" => handles(params).map(|_| json!({})),
            "executor/wait" => params_object(params)
                .and_then(|p| {
                    req_number(p, "timeout_s")?;
                    req_array(p, "handles")
                })
                .map_err(MethodError::InvalidParams)
                // Every task is already final: nothing will change, so answer at once.
                .map(|h| states(h)),
            _ => return None,
        };
        Some(answer)
    }
}

fn main() {
    run(Executor);
}

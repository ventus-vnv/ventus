//! A project backend with fixed data: one study, one task, one artifact.

use independent_test_backend::{params_object, req_str, run, InitError, MethodError, Role};
use serde_json::{json, Map, Value};

const STUDY: &str = "fixed/one";
const MESHES: [&str; 2] = ["coarse", "fine"];

struct Project {
    /// The value of the option `mesh`, which `initialize` gives.
    mesh: String,
}

fn study_params(params: Option<&Value>) -> Result<(), MethodError> {
    let p = params_object(params).map_err(MethodError::InvalidParams)?;
    req_str(p, "run").map_err(MethodError::InvalidParams)?;
    known_study(p)
}

fn known_study(p: &Map<String, Value>) -> Result<(), MethodError> {
    let study = req_str(p, "study").map_err(MethodError::InvalidParams)?;
    if study != STUDY {
        return Err(MethodError::InvalidParams(format!(
            "unknown study `{study}`"
        )));
    }
    Ok(())
}

impl Role for Project {
    fn initialize(&mut self, options: &Map<String, Value>) -> Result<Value, InitError> {
        // Options not declared are ignored, as any undeclared member.
        if let Some(v) = options.get("mesh") {
            match v.as_str() {
                Some(m) if MESHES.contains(&m) => self.mesh = m.to_string(),
                _ => {
                    return Err(InitError::OptionRefused {
                        option: "mesh".into(),
                        reason: format!("{v} is not one of \"coarse\" or \"fine\""),
                    })
                }
            }
        }
        Ok(json!({
            "capabilities": { "reference": true },
            "name": "independent-test-backend-project",
            "options": [{
                "default": "coarse",
                "description": "The mesh the study uses.",
                "name": "mesh",
                "type": "choice",
                "values": MESHES,
            }],
            "role": "project",
            "version": env!("CARGO_PKG_VERSION"),
        }))
    }

    fn serve(&self, method: &str, params: Option<&Value>) -> Option<Result<Value, MethodError>> {
        let answer = match method {
            "project/studies" => params_object(params)
                .map_err(MethodError::InvalidParams)
                .map(|_| json!({ "studies": [{ "id": STUDY, "labels": ["fixed"] }] })),
            "project/prepare" => study_params(params).map(|()| json!({})),
            "project/tasks" => study_params(params).map(|()| {
                json!({ "tasks": [{
                    "depends_on": [],
                    "description": {
                        "argv": ["true"],
                        "env": {},
                        "resources": { "cores": 1 },
                        "stderr": "fixed/one/run.err",
                        "stdout": "fixed/one/run.out",
                        "working_dir": ".",
                    },
                    "id": "run",
                }] })
            }),
            "project/artifacts" => study_params(params).map(|()| {
                json!({
                    "artifacts": [{
                        "kind": "text",
                        "name": "out.txt",
                        "optional": false,
                        "path": "fixed/one/out.txt",
                        "status": "produced",
                        "warnings": [],
                    }],
                    "attachments": [],
                })
            }),
            "project/provenance" => study_params(params).map(|()| {
                json!({
                    "project_version": env!("CARGO_PKG_VERSION"),
                    "resolved": { "mesh": self.mesh },
                })
            }),
            "project/reference" => params_object(params)
                .map_err(MethodError::InvalidParams)
                .and_then(|p| {
                    let reference = req_str(p, "reference").map_err(MethodError::InvalidParams)?;
                    known_study(p)?;
                    Ok(json!({
                        "artifacts": [{
                            "name": "out.txt",
                            "path": format!("/references/{reference}/fixed/one/out.txt"),
                        }],
                        "project_version": "0.0.1",
                    }))
                }),
            _ => return None,
        };
        Some(answer)
    }
}

fn main() {
    run(Project {
        mesh: "coarse".into(),
    });
}

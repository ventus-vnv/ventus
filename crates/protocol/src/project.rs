//! The messages of the role `project`: the studies of a project, how each is prepared and run, which
//! artifacts and attachments it declares, what it was produced with, and the reference a project
//! may supply (`design@protocol@project-messages`).
//!
//! These are types only: what ventus does with each answer is built by later items. A project
//! backend keeps nothing that ventus relies on between two requests beyond what `initialize` gave
//! it, so each other request carries what it is about (`design@protocol@stateless-backends`): the requests about one study of a run name
//! the study and the run, `project/reference` names the study and the reference, and
//! `project/studies` names neither.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::task::TaskDescription;

/// The method that lists the project's studies.
pub const STUDIES: &str = "project/studies";
/// The method that describes a study's preparation.
pub const PREPARE: &str = "project/prepare";
/// The method that describes a study's tasks.
pub const TASKS: &str = "project/tasks";
/// The method that declares a study's artifacts and attachments.
pub const ARTIFACTS: &str = "project/artifacts";
/// The method that reports what a study was produced with.
pub const PROVENANCE: &str = "project/provenance";
/// The method that supplies a study's artifacts from a reference, where the backend declares the
/// capability `reference`.
pub const REFERENCE: &str = "project/reference";

/// The params of `project/studies`: an empty object.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StudiesParams {}

/// The result of `project/studies`: every study of the project, skipped ones included.
// Every study listed, ventus selecting among them: `design@protocol@study-selection`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StudiesResult {
    /// The studies, each once.
    pub studies: Vec<Study>,
}

/// A study, as `project/studies` lists it.
// Its identity: `design@protocol@stable-study-identity`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Study {
    /// The study's identity: it names the same study from one campaign to the next, since its
    /// history and its approvals are kept under it. A backend never derives it from anything that
    /// changes between campaigns.
    pub id: String,
    /// Labels the user's patterns may select the study by, beside its identity.
    pub labels: Vec<String>,
    /// Present when the study is skipped: why, in words the user reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_reason: Option<String>,
}

/// The params of the requests about one study of a run: `project/prepare`, `project/tasks`,
/// `project/artifacts` and `project/provenance`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StudyParams {
    /// The study's identity, as `project/studies` gave it.
    pub study: String,
    /// The absolute path of the run's directory, which every path of the answer is relative to.
    pub run: String,
}

/// The result of `project/prepare`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PrepareResult {
    /// The task that prepares the study, such as a copy of its files into the run; absent when the
    /// study needs none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<TaskDescription>,
}

/// The result of `project/tasks`, asked once the study's preparation has ended.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TasksResult {
    /// The study's tasks.
    pub tasks: Vec<StudyTask>,
}

/// One task of a study.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StudyTask {
    /// The task's identity, unique within the study.
    pub id: String,
    /// The identities of the tasks of the same study that must have ended before this one starts.
    pub depends_on: Vec<String>,
    /// What the task runs.
    pub description: TaskDescription,
}

/// The result of `project/artifacts`, asked once the study's tasks have ended, a failed one
/// included.
// A file not produced is declared, never left out: `design@protocol@not-produced-declared`;
// attachments beside the artifacts: `design@protocol@study-attachments`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ArtifactsResult {
    /// Every artifact the project declares for the study, those not produced included.
    pub artifacts: Vec<Artifact>,
    /// Every attachment the project declares for the study, those not produced included.
    pub attachments: Vec<Attachment>,
}

/// An artifact: an output of the study that ventus checks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Artifact {
    /// The artifact's name, unique within the study, which names the same artifact from one
    /// campaign to the next.
    pub name: String,
    /// Its kind, one that ventus provides.
    pub kind: String,
    /// Whether the study may lack it: an optional artifact missing from the campaign does not
    /// fail the verdict.
    pub optional: bool,
    /// The comparator of ventus, of the artifact's kind, that checks it, with its options; absent
    /// when the project names none, and ventus then checks that its bytes are identical.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comparator: Option<Comparator>,
    /// Whether the study produced it: the member `status`, with `path` or `reason`.
    #[serde(flatten)]
    pub produced: Produced,
    /// What the backend tells the user about the artifact that is no failure, each in words the
    /// user reads.
    // Diagnostics travel in the answers: `design@protocol@backend-diagnostics`.
    pub warnings: Vec<String>,
}

/// A comparator of ventus that an artifact names, and the options the project declares for it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Comparator {
    /// The comparator's name, among those ventus provides for the artifact's kind.
    pub name: String,
    /// Its options, by name, each a JSON value the comparator defines.
    pub options: Map<String, Value>,
}

/// An attachment: a file of the study that ventus keeps in the record and the report links, and
/// never checks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Attachment {
    /// The attachment's name, unique within the study.
    pub name: String,
    /// Whether the study produced it: the member `status`, with `path` or `reason`.
    #[serde(flatten)]
    pub produced: Produced,
}

/// Whether a study produced a file it declares, written as the member `status` beside the file's
/// other members: `"produced"` with `path`, or `"not-produced"` with `reason`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum Produced {
    /// The study produced the file.
    Produced {
        /// Its path, relative to the run's directory.
        path: String,
    },
    /// The study did not produce the file.
    NotProduced {
        /// Why, in words the user reads.
        reason: String,
    },
}

/// The result of `project/provenance`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProvenanceResult {
    /// The version of the project the study was produced with, such as a commit.
    pub project_version: String,
    /// What the backend's options and its environment resolved to, by a name the backend chooses,
    /// such as a program's path and its SHA-256; a resumed campaign compares them with the
    /// recorded ones.
    pub resolved: std::collections::BTreeMap<String, String>,
}

/// The params of `project/reference`.
// An optional capability: `design@protocol@reference-supply`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReferenceParams {
    /// The study's identity, as `project/studies` gave it.
    pub study: String,
    /// The reference, as the user named it, which the backend reads.
    pub reference: String,
}

/// The result of `project/reference`: the study's artifacts in the reference, which ventus copies
/// into the run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReferenceResult {
    /// The version of the project that produced the reference.
    pub project_version: String,
    /// The artifacts of the study that the reference holds.
    pub artifacts: Vec<ReferenceArtifact>,
}

/// An artifact of a reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReferenceArtifact {
    /// The artifact's name, as `project/artifacts` declares it.
    pub name: String,
    /// The absolute path of its file, which ventus copies into the run.
    pub path: String,
}

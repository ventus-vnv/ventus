//! The committed schema and reference document of the protocol, `path@protocol@reference/`, are
//! what the types generate, their examples read back as the values they show, and the schema did
//! not change under an unchanged protocol version.
//!
//! With `VENTUS_PROTOCOL_REFERENCE=write`, which `cargo x protocol-reference` sets, the test that
//! checks the files writes them instead.

use std::fs;
use std::path::PathBuf;

use serde_json::Value;
use ventus_protocol::reference::{
    generate, messages, read_guard, schema_sha256, COMMAND, DOCUMENT_PATH, SCHEMA_PATH,
};
use ventus_protocol::PROTOCOL_VERSION;

fn path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// Whether `cargo x protocol-reference` runs the tests to write the files: the tests that only
/// check them then stand aside, since they would read the files while they are written.
fn writing() -> bool {
    std::env::var("VENTUS_PROTOCOL_REFERENCE").as_deref() == Ok("write")
}

fn committed(relative: &str) -> Option<String> {
    fs::read_to_string(path(relative)).ok()
}

// The committed files are those the types generate: a change to a type that was not followed by
// `cargo x protocol-reference` fails here.
#[test]
fn committed_files_are_current() {
    let document = committed(DOCUMENT_PATH);
    let guard = document.as_deref().and_then(read_guard);
    let generated = generate(guard.as_ref());
    if writing() {
        fs::create_dir_all(path("reference")).expect("the directory is created");
        fs::write(path(SCHEMA_PATH), &generated.schema).expect("the schema is written");
        fs::write(path(DOCUMENT_PATH), &generated.document).expect("the document is written");
        return;
    }
    assert!(
        committed(SCHEMA_PATH).as_deref() == Some(generated.schema.as_str()),
        "{SCHEMA_PATH} differs from what the types generate: run `{COMMAND}`"
    );
    assert!(
        document.as_deref() == Some(generated.document.as_str()),
        "{DOCUMENT_PATH} differs from what the types generate: run `{COMMAND}`"
    );
}

// The guard of `design@protocol@version-exchange`: the committed document records the pair of the
// protocol version and the hash of the schema generated under it, and the pair is kept while the
// version is unchanged, so a schema that changed under the same version fails here even once the
// files are written again.
#[test]
fn schema_did_not_change_under_an_unchanged_version() {
    if writing() {
        return;
    }
    let document = committed(DOCUMENT_PATH).expect("the reference document is committed");
    let guard = read_guard(&document).expect("the document records its guard");
    let schema = generate(Some(&guard)).schema;
    if guard.version == PROTOCOL_VERSION {
        assert_eq!(
            guard.schema_sha256,
            schema_sha256(&schema),
            "the schema changed under protocol version {PROTOCOL_VERSION}: a change to the shape \
             of a message moves `PROTOCOL_VERSION` in the same change (`design@protocol@version-exchange`), \
             then run `{COMMAND}`; where no commit of the main branch holds this version yet, \
             delete `{DOCUMENT_PATH}` and run `{COMMAND}` to pair it with the schema anew"
        );
    }
}

// Each example of the committed document reads back, through its type, as the value the
// generator wrote: the document shows JSON a backend may write, and its member names are the
// types'.
#[test]
fn examples_of_the_document_read_back() {
    if writing() {
        return;
    }
    let document = committed(DOCUMENT_PATH).expect("the reference document is committed");
    let mut generator = schemars::SchemaGenerator::default();
    let messages = messages(&mut generator);
    let mut blocks = document.split("<!-- example ").skip(1);
    let mut count = 0;
    for message in &messages {
        for (what, example) in [("params", &message.params), ("result", &message.result)] {
            let block = blocks
                .next()
                .expect("one example block per params and result");
            let (marker, rest) = block.split_once(" -->").expect("the marker closes");
            assert_eq!(marker, format!("{} {what}", message.method));
            let json = rest
                .split_once("```json\n")
                .and_then(|(_, body)| body.split_once("\n```"))
                .map(|(body, _)| body)
                .expect("a fenced JSON block follows the marker");
            let value: Value = serde_json::from_str(json).expect("the example is JSON");
            example
                .reads_back(&value)
                .unwrap_or_else(|e| panic!("{marker}: {e}"));
            count += 1;
        }
    }
    assert!(
        blocks.next().is_none(),
        "no example block beyond the messages"
    );
    assert_eq!(count, messages.len() * 2);
}

//! The protocol between ventus and its backends: JSON-RPC 2.0, one message per line, over a
//! backend's standard input and standard output.
//!
//! A backend written in Rust implements [`Backend`] and runs [`serve()`] over its standard input and
//! standard output.
//!
//! The core's side, for ventus's core, which is not built yet, is a [`Supervisor`] per backend
//! process: it spawns the backend from a [`BackendCommand`], handshakes it, sends it one request
//! at a time, captures its standard error into a log file, stops it by the stop sequence, and
//! restarts it after a failure up to a bound.

// Ties this crate's build to its checkout.
const _: Option<&str> = option_env!("VENTUS_CHECKOUT");

pub mod executor;
pub mod initialize;
pub mod message;
pub mod options;
pub mod project;
pub mod reference;
pub mod result;
pub mod serve;
pub mod supervision;
pub mod task;

pub use initialize::{Capabilities, InitializeParams, InitializeResult, Role, VersionRefusal};
pub use options::{OptionDeclaration, OptionKind, OptionRefusal, OptionValue, OptionValues};
pub use result::{decode_result, ResultError};
pub use serve::{decode_params, serve, Backend, HandlerError, ServeError};
pub use supervision::{
    BackendCommand, RestartBound, StopStep, SupervisionConfig, SupervisionError,
    SupervisionErrorKind, Supervisor,
};

/// The version of the protocol this crate speaks.
///
/// `initialize` succeeds only when the version it carries equals this string exactly; any other
/// version is refused, and no earlier version is accepted. Every change to the shape of a message
/// moves it.
pub const PROTOCOL_VERSION: &str = "0.3";

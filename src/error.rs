//! Typed errors of the crate.

/// Result type used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong. Parsing a User-Agent never fails: only building the parser and asking for an
/// unknown result key can.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The bundled detection data could not be loaded. This is a packaging bug, not a runtime condition.
    #[error("the bundled detection data could not be loaded: {0}")]
    Data(String),
    /// A result key such as `isBot` does not exist. Mirrors the PHP package's `BadMethodCallException`.
    #[error("{0} does not exist on the detection result")]
    UnknownKey(String),
}

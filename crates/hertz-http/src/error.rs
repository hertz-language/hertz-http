//! HTTP errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpError {
    InvalidRequest(String),
    Timeout,
    Cancelled,
    Transport(String),
    Protocol(String),
}

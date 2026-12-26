//! Protocol adapter boundary.
use crate::{HttpError, Request, Response};
pub trait Transport: Send + Sync {
    /// Sends a request using the adapter's configured protocol stack.
    ///
    /// # Errors
    /// Returns transport, protocol, timeout, or cancellation failures.
    fn send(&self, request: &Request) -> Result<Response, HttpError>;
}

//! Client facade over a transport.
use crate::{HttpError, Request, Response, Transport};
pub struct HttpClient<T> {
    transport: T,
}
impl<T: Transport> HttpClient<T> {
    #[must_use]
    pub const fn new(transport: T) -> Self {
        Self { transport }
    }
    /// Executes a request after validating that a target URI is present.
    ///
    /// # Errors
    /// Returns validation or transport errors.
    pub fn execute(&self, request: &Request) -> Result<Response, HttpError> {
        if request.uri.trim().is_empty() {
            return Err(HttpError::InvalidRequest("URI must not be empty".into()));
        }
        self.transport.send(request)
    }
}

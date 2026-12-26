//! HTTP contracts. No wire-protocol engine is included.
pub mod client;
pub mod error;
pub mod headers;
pub mod request;
pub mod response;
pub mod transport;
pub use client::HttpClient;
pub use error::HttpError;
pub use request::{HttpMethod, Request};
pub use response::{Response, StatusCode};
pub use transport::Transport;

//! Header input validation; a full multi-value map is future work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub name: String,
    pub value: String,
}
impl Header {
    /// Creates a header after validating its name and value.
    ///
    /// # Errors
    /// Returns an error for invalid token characters or CR/LF injection.
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Result<Self, String> {
        let name = name.into();
        let value = value.into();
        if name.is_empty() || !name.bytes().all(is_token) {
            return Err("invalid HTTP header name".into());
        }
        if value.contains('\r') || value.contains('\n') {
            return Err("header value must not contain CR or LF".into());
        }
        Ok(Self { name, value })
    }
}
fn is_token(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
}

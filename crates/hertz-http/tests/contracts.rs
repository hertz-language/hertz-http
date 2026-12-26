use hertz_http::{HttpMethod, Request, StatusCode, headers::Header};
#[test]
fn request_init() {
    let request = Request::new(HttpMethod::Get, "https://example.invalid");
    assert_eq!(request.headers.len(), 0);
    assert_eq!(request.body.len(), 0);
}
#[test]
fn status_ranges() {
    assert!(StatusCode(200).is_success());
    assert!(StatusCode(404).is_client_error());
    assert!(StatusCode(503).is_server_error());
}
#[test]
fn header_validation() {
    assert!(Header::new("X-Test", "ok").is_ok());
    assert!(Header::new("X-Test", "bad\r\nInjected: yes").is_err());
    assert!(Header::new("Bad Header", "x").is_err());
}

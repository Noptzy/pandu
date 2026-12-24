use std::io;
use std::sync::{Arc, Mutex};

use axum::{body::Body, http::Request};
use pandu_presentation::request_span::{REQUEST_ID_HEADER, request_span};
use tracing_subscriber::fmt::MakeWriter;

#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Vec<u8>>>);

impl io::Write for Sink {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Sink {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

fn logged(request: &Request<Body>) -> String {
    let sink = Sink::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(sink.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        request_span(request).in_scope(|| tracing::info!("selesai"));
    });
    let bytes = sink.0.lock().unwrap().clone();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn the_span_carries_method_path_and_the_request_id_from_the_header() {
    let request = Request::builder()
        .method("POST")
        .uri("/api/auth/login?rahasia=1")
        .header(REQUEST_ID_HEADER, "abc-123")
        .body(Body::empty())
        .unwrap();

    let line = logged(&request);

    assert!(line.contains("http_request"));
    assert!(line.contains("method=POST"));
    assert!(line.contains("path=\"/api/auth/login\""));
    assert!(line.contains("request_id=\"abc-123\""));
}

#[test]
fn the_query_string_never_reaches_the_log() {
    let request = Request::builder()
        .uri("/api/auth/reset-password?token=sangat-rahasia")
        .body(Body::empty())
        .unwrap();

    let line = logged(&request);

    assert!(!line.contains("sangat-rahasia"));
    assert!(!line.contains("token="));
}

#[test]
fn a_missing_request_id_is_logged_as_empty_not_as_a_crash() {
    let request = Request::builder()
        .uri("/api/health")
        .body(Body::empty())
        .unwrap();

    let line = logged(&request);

    assert!(line.contains("path=\"/api/health\""));
    assert!(line.contains("request_id=\"\""));
}

#[test]
fn a_header_that_is_not_text_is_logged_as_empty() {
    let request = Request::builder()
        .uri("/api/health")
        .header(REQUEST_ID_HEADER, vec![0xff_u8, 0xfe])
        .body(Body::empty())
        .unwrap();

    let line = logged(&request);

    assert!(line.contains("path=\"/api/health\""));
}

#[test]
fn the_header_name_is_the_conventional_one() {
    assert_eq!(REQUEST_ID_HEADER.as_str(), "x-request-id");
}

//! A reply that is read while it is written, against real local sockets: put together from its pieces, cut
//! when it loops, and asked for in one piece when the server cannot stream it.

use aporia_agent::provider::http::HttpProvider;
use aporia_agent::{Message, ModelProvider, ModelRequest, ModelResponse, ProviderError};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Read one request and return its body.
fn read_request(stream: &TcpStream) -> String {
    let mut reader = BufReader::new(stream);
    let mut length = 0;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).expect("header");
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().expect("length");
        }
        if line.trim().is_empty() {
            break;
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).expect("body");
    String::from_utf8(body).expect("utf-8")
}

/// A server that gives each connection its answer and returns the bodies of the requests.
fn serve(answers: Vec<Vec<u8>>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}/v1", listener.local_addr().expect("address"));
    let server = thread::spawn(move || {
        answers
            .into_iter()
            .map(|answer| {
                let (mut stream, _) = listener.accept().expect("accept");
                let request = read_request(&stream);
                stream.write_all(&answer).expect("answer");
                request
            })
            .collect()
    });
    (base, server)
}

const EVENTS: &str =
    "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n";

fn events(events: &[&str]) -> Vec<u8> {
    let mut out = EVENTS.to_string();
    for event in events {
        out.push_str("data: ");
        out.push_str(event);
        out.push_str("\n\n");
    }
    out.into_bytes()
}

fn plain(status: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

fn request() -> ModelRequest {
    ModelRequest {
        messages: vec![Message::user("inspect this")],
        tools: Vec::new(),
    }
}

fn ask(answers: Vec<Vec<u8>>) -> (Result<ModelResponse, ProviderError>, Vec<String>) {
    let (base, server) = serve(answers);
    let mut provider = HttpProvider::new(&base, "m", 5_000).expect("provider");
    let answer = provider.complete(&request());
    (answer, server.join().expect("server"))
}

const CALL_IN_PIECES: [&str; 6] = [
    r#"{"choices":[{"index":0,"delta":{"role":"assistant","content":null}}]}"#,
    r#"{"choices":[{"delta":{"content":"Let me l\u00f6ok."}}]}"#,
    r#"{"choices":[{"delta":{"tool_calls":[{"index":0,"id":"a","type":"function","function":{"name":"read_file","arguments":""}}]}}]}"#,
    r#"{"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"arguments":"{\"path\":"}}]}}]}"#,
    r#"{"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"arguments":"\"r.py\"}"}}]}}]}"#,
    r#"{"choices":[{"delta":{},"finish_reason":"tool_calls"}]}"#,
];

#[test]
fn a_reply_is_put_together_from_its_pieces() {
    let mut pieces = CALL_IN_PIECES.to_vec();
    pieces.push(r#"{"choices":[],"usage":{"completion_tokens":9}}"#);
    pieces.push("[DONE]");
    let (answer, requests) = ask(vec![events(&pieces)]);
    let answer = answer.expect("a reply");
    assert_eq!(answer.content.as_deref(), Some("Let me löok."));
    assert_eq!(answer.tool_calls.len(), 1);
    assert_eq!(answer.tool_calls[0].id, "a");
    assert_eq!(answer.tool_calls[0].name, "read_file");
    assert_eq!(answer.tool_calls[0].arguments, r#"{"path":"r.py"}"#);
    assert_eq!(answer.cut, None);
    assert!(requests[0].contains(r#""stream":true"#), "{}", requests[0]);
}

#[test]
fn chunks_may_split_the_events_anywhere() {
    let body = events(&CALL_IN_PIECES);
    let body = &body[EVENTS.len()..];
    for size in [1, 7, 64] {
        let mut answer = b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec();
        for chunk in body.chunks(size) {
            answer.extend(format!("{:x}\r\n", chunk.len()).as_bytes());
            answer.extend(chunk);
            answer.extend(b"\r\n");
        }
        answer.extend(b"0\r\n\r\n");
        let answer = ask(vec![answer]).0.expect("a reply");
        assert_eq!(answer.content.as_deref(), Some("Let me löok."), "{size}");
        assert_eq!(answer.tool_calls[0].arguments, r#"{"path":"r.py"}"#);
    }
}

#[test]
fn calls_are_told_apart_by_their_ids_when_the_index_does_not() {
    // One server leaves the index out; another gives every call the index 0.
    for index in ["", r#""index":0,"#] {
        let one = format!(
            r#"{{"choices":[{{"delta":{{"tool_calls":[{{{index}"id":"a","function":{{"name":"read_file","arguments":"{{}}"}}}}]}}}}]}}"#
        );
        let two = one.replace(r#""id":"a""#, r#""id":"b""#);
        let end = r#"{"choices":[{"delta":{},"finish_reason":"stop"}]}"#;
        let answer = ask(vec![events(&[&one, &two, end])]).0.expect("a reply");
        let ids: Vec<&str> = answer.tool_calls.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["a", "b"]);
        assert!(answer.tool_calls.iter().all(|c| c.arguments == "{}"));
    }
}

#[test]
fn a_reply_that_never_ends_is_cut_and_the_server_is_hung_up_on() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}/v1", listener.local_addr().expect("address"));
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        read_request(&stream);
        let start = r#"{"choices":[{"delta":{"tool_calls":[{"index":0,"id":"w","function":{"name":"write_file","arguments":"{\"path\":\"t.js\",\"content\":\""}}]}}]}"#;
        stream.write_all(&events(&[start])).expect("start");
        // As in live run 29: the same line, with other numbers, until somebody hangs up.
        for n in 0_u64.. {
            let text = format!(
                r#"{{"choices":[{{"delta":{{"tool_calls":[{{"index":0,"function":{{"arguments":"const data{n} = [[16409952{n}, {n}]];\\n"}}}}]}}}}]}}"#
            );
            if stream
                .write_all(format!("data: {text}\n\n").as_bytes())
                .is_err()
            {
                return n;
            }
        }
        unreachable!("the numbers do not run out")
    });
    let mut provider = HttpProvider::new(&base, "m", 30_000).expect("provider");
    let mut heard = Vec::new();
    let mut text = String::new();
    let answer = provider
        .complete_watched(&request(), &mut |bytes, new| {
            heard.push(bytes);
            text.push_str(new);
        })
        .expect("a reply that was cut");
    drop(provider);

    let cut = answer.cut.expect("it was cut");
    assert!(cut.contains("repeating itself"), "{cut}");
    assert_eq!(answer.tool_calls[0].name, "write_file");
    assert!(answer.tool_calls[0].arguments.len() < 10_000);
    assert_eq!(
        text,
        format!("\n[call write_file] {}", answer.tool_calls[0].arguments)
    );
    assert!(heard.is_sorted() && *heard.last().expect("progress") > 1_000);
    // The server got as far as the loop had to be long to count as one: 1 KiB of rounds of 25 bytes.
    let sent = server.join().expect("the server noticed");
    assert!(sent >= 1024 / 25, "{sent}");
}

#[test]
fn a_limit_of_the_server_is_a_cut_too() {
    let streamed = events(&[
        CALL_IN_PIECES[2],
        CALL_IN_PIECES[3],
        r#"{"choices":[{"delta":{},"finish_reason":"length"}]}"#,
        "[DONE]",
    ]);
    let whole = plain(
        "200 OK",
        r#"{"choices":[{"finish_reason":"length","message":{"content":null,"tool_calls":[{"id":"a","type":"function","function":{"name":"read_file","arguments":"{\"path\":"}}]}}]}"#,
    );
    for answer in [streamed, whole] {
        let answer = ask(vec![answer]).0.expect("a reply");
        assert!(answer.cut.expect("cut").contains("limit on tokens"));
        assert_eq!(answer.tool_calls[0].arguments, r#"{"path":"#);
    }
}

#[test]
fn a_server_that_cannot_stream_is_asked_for_the_whole_reply_from_then_on() {
    let whole = plain("200 OK", r#"{"choices":[{"message":{"content":"hello"}}]}"#);
    let (base, server) = serve(vec![
        plain(
            "500 Internal Server Error",
            r#"{"error":{"message":"Cannot use tools with stream"}}"#,
        ),
        whole.clone(),
        whole,
    ]);
    let mut provider = HttpProvider::new(&base, "m", 5_000).expect("provider");
    for _ in 0..2 {
        let answer = provider.complete(&request()).expect("a reply");
        assert_eq!(answer.content.as_deref(), Some("hello"));
    }
    let streams: Vec<bool> = server
        .join()
        .expect("server")
        .iter()
        .map(|request| request.contains(r#""stream":true"#))
        .collect();
    assert_eq!(streams, [true, false, false]);
}

#[test]
fn events_that_make_no_reply_are_answered_by_asking_for_the_whole() {
    let whole = plain("200 OK", r#"{"choices":[{"message":{"content":"hello"}}]}"#);
    let end = r#"{"choices":[{"delta":{},"finish_reason":"stop"}]}"#;
    let nameless =
        r#"{"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"arguments":"{}"}}]}}]}"#;
    for bad in [
        events(&["{not json"]),
        events(&[nameless, end]),
        events(&[end]),
    ] {
        let (answer, requests) = ask(vec![bad, whole.clone()]);
        assert_eq!(answer.expect("a reply").content.as_deref(), Some("hello"));
        assert!(requests[1].contains(r#""stream":false"#));
    }
}

#[test]
fn an_error_in_the_stream_is_the_servers_error() {
    let error =
        r#"{"error":{"code":400,"message":"the request exceeds the available context size"}}"#;
    let error = ask(vec![events(&[CALL_IN_PIECES[1], error])])
        .0
        .expect_err("an error");
    assert!(matches!(error, ProviderError::Status(400, _)), "{error:?}");
    assert!(error.is_too_long());
}

#[test]
fn a_connection_that_closes_in_the_middle_is_not_a_reply() {
    let error = ask(vec![events(&CALL_IN_PIECES[..4])])
        .0
        .expect_err("an error");
    let ProviderError::Unreachable(reason) = &error else {
        panic!("{error:?}");
    };
    assert!(reason.contains("in the middle of a reply"), "{reason}");
}

#[test]
fn a_finished_reply_does_not_wait_for_the_server_to_hang_up() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}/v1", listener.local_addr().expect("address"));
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        read_request(&stream);
        let mut pieces = CALL_IN_PIECES.to_vec();
        pieces.push("[DONE]");
        stream.write_all(&events(&pieces)).expect("events");
        // Until the client closes.
        let _ = stream.read(&mut [0; 1]);
    });
    let started = Instant::now();
    let mut provider = HttpProvider::new(&base, "m", 20_000).expect("provider");
    provider.complete(&request()).expect("a reply");
    assert!(started.elapsed() < Duration::from_secs(10));
    server.join().expect("server");
}

#[test]
fn a_gateway_whose_upstream_failed_has_not_refused_to_stream() {
    let (answer, requests) = ask(vec![plain(
        "500 Internal Server Error",
        r#"{"error":"upstream connect error"}"#,
    )]);
    let error = answer.expect_err("an error");
    assert!(matches!(error, ProviderError::Status(500, _)), "{error:?}");
    assert_eq!(requests.len(), 1);
}

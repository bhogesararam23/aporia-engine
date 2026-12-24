//! The program against a model server whose first reply never ends (#151).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, channel};

mod common;
use common::Temp;

/// Read one request, headers and body.
fn request(stream: &mut TcpStream) -> String {
    let mut data = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let read = stream.read(&mut chunk).expect("read");
        data.extend_from_slice(&chunk[..read]);
        let text = String::from_utf8_lossy(&data);
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let length = head
                .lines()
                .find_map(|line| line.strip_prefix("Content-Length: "))
                .map_or(0, |value| value.parse().expect("length"));
            if read == 0 || body.len() >= length {
                return text.to_string();
            }
        }
    }
}

/// The first reply writes a file without end; every later one reads a file. The requests come back.
fn server() -> (String, Receiver<String>) {
    const HEAD: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n";
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}/v1", listener.local_addr().expect("address"));
    let (tell, told) = channel();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("connection");
        let _ = tell.send(request(&mut stream));
        let mut text = format!(
            "{HEAD}data: {}\n\n",
            r#"{"choices":[{"delta":{"tool_calls":[{"index":0,"id":"w","function":{"name":"write_file","arguments":"{\"path\":\"t.js\",\"content\":\""}}]}}]}"#
        );
        for n in 0_u64.. {
            if stream.write_all(text.as_bytes()).is_err() {
                break;
            }
            text = format!(
                "data: {{\"choices\":[{{\"delta\":{{\"tool_calls\":[{{\"index\":0,\"function\":{{\"arguments\":\"const data{n} = [[1, {n}]];\"}}}}]}}}}]}}\n\n"
            );
        }
        for stream in listener.incoming() {
            let mut stream = stream.expect("connection");
            let _ = tell.send(request(&mut stream));
            let _ = write!(
                stream,
                "{HEAD}data: {}\n\ndata: [DONE]\n\n",
                r#"{"choices":[{"delta":{"tool_calls":[{"index":0,"id":"r","function":{"name":"read_file","arguments":"{\"path\":\"rule.py\"}"}}]},"finish_reason":"tool_calls"}]}"#
            );
        }
    });
    (base, told)
}

#[test]
fn a_reply_without_an_end_costs_one_turn_and_not_the_session() {
    let project = Temp::new("reply-project");
    std::fs::write(project.0.join("rule.py"), "print(1)\n").expect("file");
    let work = Temp::new("reply-work");
    let (base, requests) = server();
    let out = Command::new(env!("CARGO_BIN_EXE_aporia"))
        .arg("agent")
        .arg(&project.0)
        .args(["--objective", "look", "--provider", &base, "--model", "m"])
        .args(["--batch", "--max-turns", "2", "--workdir"])
        .arg(&work.0)
        .stdin(Stdio::null())
        .output()
        .expect("run");
    let printed = String::from_utf8_lossy(&out.stdout);
    assert!(
        printed.contains("the reply was cut off: after ") && printed.contains("repeating itself"),
        "{printed}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(printed.contains("[failed] write_file"), "{printed}");
    assert!(printed.contains("[ok] read_file"), "{printed}");

    requests.recv().expect("the first request");
    let second = requests.recv().expect("the second request");
    assert!(second.contains("Your last reply was cut off"), "{second}");
    // What was cut off goes back as its beginning, and not as the pages of the loop.
    assert!(second.contains("not_valid_json"), "{second}");
    assert!(!second.contains("const data60 "), "{second}");
}

// SPDX-License-Identifier: Apache-2.0
//! The flow's endpoints served in a test's own process, at a free port of this machine, and asked over HTTP: no program serves them yet, so tests alone mount them.

use std::io::{Read as _, Write as _};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use axum::Router;
use serde_json::Value;
use tokio::net::TcpListener;

/// The longest that a test waits for what it asked: past it the test fails.
pub(crate) const WAIT: Duration = Duration::from_secs(20);

/// Serves `endpoints` while `asking` asks them at the address that it is handed, and returns what it returns.
pub(crate) async fn served<T: Send + 'static>(
    endpoints: Router,
    asking: impl FnOnce(SocketAddr) -> T + Send + 'static,
) -> T {
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let listen = socket.local_addr().unwrap();
    let asking = tokio::task::spawn_blocking(move || asking(listen));
    tokio::select! {
        said = asking => said.unwrap(),
        ended = axum::serve(socket, endpoints) => panic!("the server ended: {ended:?}"),
    }
}

/// Returns the address of the call `name` of the pool `pool` of the organisation `org`, each as the address writes it.
pub(crate) fn address(org: &str, pool: &str, name: &str) -> String {
    format!("/v1/orgs/{org}/pools/{pool}/runner/{name}")
}

/// Sends `body` to `path` at `listen`, and returns the connection, on which the answer comes. The request is written whole, by one call: a server that refuses its address reads no body, and one that closed on a part that came later would reset the connection, its answer unread.
pub(crate) fn sent(listen: SocketAddr, path: &str, body: &str) -> TcpStream {
    let mut stream = TcpStream::connect(listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream.set_write_timeout(Some(WAIT)).unwrap();
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).unwrap();
    stream
}

/// Sends `body` to `path` at `listen`, and returns the status and the JSON that it answers.
pub(crate) fn post(listen: SocketAddr, path: &str, body: &str) -> (u16, Value) {
    let mut text = String::new();
    sent(listen, path, body).read_to_string(&mut text).unwrap();
    let status = text.split(' ').nth(1).unwrap().parse().unwrap();
    let (_, body) = text.split_once("\r\n\r\n").unwrap();
    (status, serde_json::from_str(body).unwrap())
}

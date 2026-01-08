use std::{
    io::{self, Read, Result, Write},
    net::TcpStream,
};

mod ffi;
mod poll;

use ffi::Event;
use poll::Poll;

fn main() -> Result<()> {
    let mut poll = Poll::new()?;
    let n_events = 5;

    let mut streams = vec![];
    let addr = "127.0.0.1:8080";

    for i in 0..n_events {
        let delay = (n_events - i) * 1000;
        let url_path = format!("/{delay}/request-{i}");
        let req = get_req(&url_path);
        let mut stream = TcpStream::connect(addr)?;
        stream.set_nonblocking(true);
        poll.registry().register(&stream, 1, ffi::EPOLLIN)?;
        streams.push(stream);
    }

    Ok(())
}

fn get_req(path: &str) -> String {
    format!(
        "GET {path} HTTP/1.1\r\n\
Host: localhost\r\n\
Connection: close\r\n\
\r\n"
    )
}

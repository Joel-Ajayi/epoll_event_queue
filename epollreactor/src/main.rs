//! I/O concurrency (I/0 = TCP Socket(data + a handle))
//! Managed by the operating system
//! Driven by epoll
//! Executed on one thread
//!
//! The single thread, in the context of streams can:
//! Observe readiness changes
//! Switch which stream it reads from
//! Without blocking on any one of the stream
//!
//! Level	Type
//! Kernel	I/O concurrency
//! User space	Event-driven concurrency
//! Thread	Single-threaded
//!
//! when is blcking bad ?
//! You’re blocked holding a task
//! No other sockets can be handled

use std::{
    collections::HashSet,
    io::{self, Read, Result, Write},
    net::TcpStream,
};

mod ffi;
mod poll;

use ffi::Event;
use poll::Poll;

/// Start the epoll-based reactor example and drive I/O from a single thread.
///
/// read() never blocks the thread when sockets are non-blocking.
///
/// epoll_fd:
///     watch socket_fd
///     notify on EPOLLIN
///     associate token
///
/// epoll_wait:
///   ├── BLOCK thread
///   ├── kernel monitors sockets
///   ├── data arrives
///   ├── thread wakes up
///
/// The main loop is not: “Are you ready? Are you ready? Are you ready?”.
/// It is: “Sleep until the OS tells me something happened.”

fn main() -> Result<()> {
    let mut poll = Poll::new()?;
    let n_events = 5;

    let mut streams = vec![];
    let addr = "localhost:8080";

    for i in 0..n_events {
        let delay = (n_events - i) * 1000;
        let url_path = format!("/{delay}/request-{i}");
        let req = get_req(&url_path);
        let mut stream = TcpStream::connect(&addr)?;

        stream.set_nonblocking(true)?;

        stream.write_all(req.as_bytes())?;
        // register this socket with the poll instance
        poll.registry()
            .register(&stream, 1, ffi::EPOLLIN | ffi::EPOLLET)?;
        streams.push(stream);
    }

    let mut handled_events = 0;
    let mut handled_ids = HashSet::new();
    while handled_events < n_events {
        let mut events = Vec::with_capacity(10);
        // blocks the single thread while waiting for any socket to be ready
        poll.poll(&mut events, None)?;
        if events.is_empty() {
            println!("TIMEOUT (OR SPURIOUS EVENT NOTIFICATION)");
            continue;
        }
        handled_events += handle_events(&events, &mut streams, &mut handled_ids)?;
    }

    println!("FINISHED");
    Ok(())
}

/// Handle ready events reported by the kernel and drain available data.
///
/// Why draining requires a loop:
///
/// TCP is a stream, not messages. Data can arrive in chunks and epoll may
/// wake you once even if there is lots of data. Therefore you must keep
/// reading until the kernel indicates there's no more data right now
/// (i.e. until a `WouldBlock` error is returned on non-blocking sockets).
fn handle_events(
    events: &[Event],
    streams: &mut [TcpStream],
    handled: &mut HashSet<usize>,
) -> Result<usize> {
    let mut handled_events = 0;
    for event in events {
        let index = event.token();
        let mut data = vec![0u8; 4096];
        loop {
            match streams[index].read(&mut data) {
                Ok(n) if n == 0 => {
                    if !handled.insert(index) {
                        break;
                    }
                    handled_events += 1;
                    break;
                }
                Ok(n) => {
                    let txt = String::from_utf8_lossy(&data[..n]);
                    println!("RECEIVED: {:?}", event);
                    println!("{txt}\n------\n");
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => break,
                Err(e) => return Err(e),
            }
        }
    }

    println!("FINISHED");
    Ok(handled_events)
}

fn get_req(path: &str) -> String {
    format!(
        "GET {path} HTTP/1.1\r\n\
Host: localhost\r\n\
Connection: close\r\n\
\r\n"
    )
}

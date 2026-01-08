# Epoll Reactor

A small, educational Rust event queue built on Linux epoll — inspired by the design and goals of the `mio` crate.

This repository is a minimal implementation of an event poller and related helpers intended for learning and experimentation. It provides a compact, readable wrapper around the Linux `epoll` API and a tiny runtime to register file descriptors, wait for readiness events, and react to them.

**Goals**

- Keep the surface area small and easy to reason about.
- Explore safe Rust wrappers around low-level syscalls.
- Provide a simple API for registering FDs and polling readiness events.

# Epoll Reactor

An educational, minimal Rust wrapper around Linux epoll for learning and experimentation.

This repository demonstrates a compact, readable approach to registering file descriptors,
waiting for readiness events, and reacting to them from a single-threaded reactor.

Goals

- Keep the implementation small and easy to understand.
- Show safe Rust wrappers around low-level epoll syscalls.

Non-goals

- Production-grade features or cross-platform support.

Quick start

Build:

```bash
cargo build
```

Run the example:

```bash
cargo run --release
```

Files

- `src/poll.rs` — epoll wrapper and polling logic.
- `src/ffi.rs` — raw FFI bindings to the libc epoll API.
- `src/main.rs` — small example that registers sockets and prints received data.

Notes

- This is intended as a learning reference. For production or cross-platform I/O,
  prefer established crates such as `mio` or `tokio`.

Contributing

- Bug reports and documentation fixes are welcome.

License

- No license file is included; add one if you intend to reuse this code beyond learning.

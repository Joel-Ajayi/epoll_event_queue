# my-epoll

A small, educational Rust event queue built on Linux epoll — inspired by the design and goals of the `mio` crate.

This repository is a minimal implementation of an event poller and related helpers intended for learning and experimentation. It provides a compact, readable wrapper around the Linux `epoll` API and a tiny runtime to register file descriptors, wait for readiness events, and react to them.

**Goals**

- Keep the surface area small and easy to reason about.
- Explore safe Rust wrappers around low-level syscalls.
- Provide a simple API for registering FDs and polling readiness events.

**Non-Goals**

- Production-grade concurrency primitives or full `mio` feature parity.
- Cross-platform support (this project targets Linux/epoll only).

**Status**

- Learning / experimental. Use for reference and learning, not production.

**Quick Start**

- Build:

```bash
cargo build
```

- Run the small example binary (the project has `src/main.rs`):

```bash
cargo run --release
```

Replace `--release` with a plain `cargo run` for faster edit/run cycles.

Project layout

- `src/poll.rs` — core epoll wrapper and polling logic.
- `src/ffi.rs` — FFI bindings and small helpers around libc/epoll types.
- `src/main.rs` — example / tiny runtime that demonstrates registering FDs and polling.

See the source for the concrete APIs and examples.

Design notes

- The implementation is intentionally lightweight: a thin, safe wrapper around the `epoll` syscall surface.
- API surface focuses on registering file descriptors, specifying interest (read/write), and receiving readiness notifications.
- Inspiration and higher-level design ideas come from `mio`, but code and exact APIs are simplified for clarity.

Usage guidance

- Prefer the code as a study aid or starting point for experimentation with async/evented designs.
- If you need a feature-rich, cross-platform I/O library, see the `mio` and `tokio` ecosystems.

Contributing

- Bug reports, small improvements, and documentation fixes are welcome. Open an issue or create a PR.

License

- This repository contains code for learning purposes; add a LICENSE file if you want an explicit license.

Acknowledgements

- `mio` — conceptual inspiration for evented I/O patterns and design.

FROM rust:1-slim-bookworm

WORKDIR /usr/epoll

COPY . .

# Build everything once
RUN cargo build --release

# Default command can be overridden per service
CMD ["sleep", "infinity"]
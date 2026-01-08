FROM rust:1-slim-bookworm

WORKDIR /usr/my-epoll

COPY . .

RUN cargo build

CMD ["cargo", "run", "delayserver"]
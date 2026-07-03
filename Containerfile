FROM rust:1-slim AS builder

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /src/target/release/akclip /usr/local/bin/akclip
ENTRYPOINT ["akclip"]

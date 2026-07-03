FROM rust:1 AS builder

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN CARGO_NET_GIT_FETCH_WITH_CLI=true CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_BUILD_JOBS=1 cargo build --release --jobs 1

FROM debian:bookworm-slim
COPY --from=builder /src/target/release/akclip /usr/local/bin/akclip
ENTRYPOINT ["akclip"]

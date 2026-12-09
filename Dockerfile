FROM rust:1.86-slim AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY src-tauri ./src-tauri

RUN cargo build --release -p seven_db_server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app

COPY --from=builder /app/target/release/seven_db_server /usr/local/bin/seven_db_server

ENV SEVENDB_BIND=0.0.0.0:8080
ENV SEVENDB_DATA_DIR=/data
VOLUME ["/data"]
EXPOSE 8080

CMD ["seven_db_server"]

FROM rust:1.88-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY backend backend
COPY export-service export-service
COPY worker worker

RUN cargo build --release --locked -p backend -p export-service

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl ffmpeg \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# One image, two services: `backend` (core API, default) and `export-service`
COPY --from=builder /app/target/release/backend /usr/local/bin/backend
COPY --from=builder /app/target/release/export-service /usr/local/bin/export-service

RUN mkdir -p uploads tmp

EXPOSE 8080 8081

CMD ["backend"]

FROM rust:1.100.1-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY openapi.json ./openapi.json
COPY migrations ./migrations
RUN cargo build --locked --release

FROM debian:bookworm-slim
RUN useradd --create-home app && mkdir -p /app/data && chown app:app /app/data
WORKDIR /app
COPY --from=builder /app/target/release/rust-pocket-ledger-api /usr/local/bin/api
USER app
ENV BIND_ADDRESS=0.0.0.0:3102 DATABASE_PATH=/app/data/app.db
EXPOSE 3102
VOLUME ["/app/data"]
CMD ["api"]

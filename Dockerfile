
FROM rust:1.78 as builder

WORKDIR /app
COPY . .

RUN cargo build --release

FROM debian:bookworm-slim

WORKDIR /app
COPY --from=builder /app/target/release/nextgen_async_gateway .

CMD ["./nextgen_async_gateway"]

FROM rust:1.100-slim-bookworm AS builder
WORKDIR /usr/src
COPY . .
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 app
WORKDIR /usr/app
COPY --from=builder /usr/src/config config
COPY --from=builder /usr/src/target/release/arknox_api-cli arknox_api-cli
USER app
ENV LOCO_ENV=production
ENTRYPOINT ["/usr/app/arknox_api-cli"]
CMD ["start", "--server-and-worker"]

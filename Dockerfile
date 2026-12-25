# Alpine builds a static musl binary, which is required to run in scratch
FROM docker.io/library/rust:1-alpine AS builder
RUN addgroup -S healthcheck && adduser -S -D -H -G healthcheck healthcheck
WORKDIR /usr/src/healthcheck
COPY . ./
RUN cargo build --release --locked

FROM scratch
COPY --from=builder /etc/passwd /etc/group /etc/
COPY --from=builder /usr/src/healthcheck/target/release/healthcheck /healthcheck
USER healthcheck
HEALTHCHECK --interval=30s --timeout=3s CMD ["/healthcheck"]

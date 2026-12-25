# Healthcheck

[![Build Status](https://img.shields.io/endpoint.svg?url=https%3A%2F%2Factions-badge.atrox.dev%2Fcloudlena%2Fhealthcheck%2Fbadge&style=flat-square)](https://github.com/cloudlena/healthcheck/actions)
[![Docker Build](https://img.shields.io/docker/build/cloudlena/healthcheck.svg?style=flat-square)](https://hub.docker.com/r/cloudlena/healthcheck)

A base image for minimal Docker images. It is an extension of `scratch` that contains a built in HTTP health check and encourages non-privileged execution.
This image only adds about 0.5 MB to `scratch` and is intended for running HTTP services written in languages that compile to a binary format (e.g. [Go](https://golang.org) or [Rust](https://www.rust-lang.org)).

## Advantages

- Your binary will be executed using the non-privileged `healthcheck` user
- A HTTP health check is run every 30 seconds

## Usage

### Rust

```Dockerfile
FROM rust:1-alpine AS builder
WORKDIR /usr/src/myapp
COPY . .
RUN cargo build --release

FROM cloudlena/healthcheck:latest
WORKDIR /usr/myapp
COPY --from=builder /usr/src/myapp/target/release/myapp .
EXPOSE 8080
ENTRYPOINT ["./myapp"]
```

You can add the following lines to your `Cargo.toml` file to further minimize the size of the final image:

```toml
[profile.release]
opt-level = "z"
lto = true
```

The binary has to be statically linked because the image does not contain any system libraries. Building on `rust:1-alpine` takes care of that.

### Go

```Dockerfile
FROM golang:1 AS builder
WORKDIR /usr/src/myapp
COPY . .
RUN CGO_ENABLED=0 go build -ldflags="-s -w" -a -installsuffix cgo -o bin/myapp ./cmd/myapp

FROM cloudlena/healthcheck:latest
WORKDIR /usr/myapp
COPY --from=builder /usr/src/myapp/bin/myapp .
EXPOSE 8080
ENTRYPOINT ["./myapp"]
```

### Customize

You can set the following environment variables in your container to customize the health check:

- `PORT`: The port your app is listening on. Defaults to `8080`.
- `HEALTHCHECK_PATH`: The health check path of your app. Defaults to `/`.

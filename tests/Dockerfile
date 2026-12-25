# Minimal web server on top of the base image, used in CI to test the health check
FROM healthcheck:test
COPY --from=docker.io/library/busybox:musl /bin/busybox /busybox
COPY README.md /www/index.html
ENTRYPOINT ["/busybox", "httpd", "-f", "-p", "8080", "-h", "/www"]

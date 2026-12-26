FROM --platform=$BUILDPLATFORM rust AS builder

ARG TARGETPLATFORM

WORKDIR /app

COPY . .

RUN set -ex; \
    case "$TARGETPLATFORM" in \
    "linux/amd64") target='x86_64-unknown-linux-musl' ;; \
    "linux/arm64") target='aarch64-unknown-linux-musl' ;; \
    *) echo >&2 "error: unsupported $TARGETPLATFORM architecture"; exit 1 ;; \
    esac; \
    rustup target add "$target"; \
    cargo build --locked --release --target "$target"; \
    mv "target/$target/release/rsip" /usr/local/bin/rsip

FROM busybox:uclibc

COPY --from=builder /usr/local/bin/rsip /usr/local/bin/

EXPOSE 80

HEALTHCHECK --timeout=1s --start-period=3s --retries=2 \
    CMD wget -q --spider "http://127.0.0.1:${RSIP_PORT_NUMBER:-80}/health"

ENTRYPOINT ["/usr/local/bin/rsip"]

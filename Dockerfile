# Production image: the Rust server, serving the built front next to /api
# ([Production deployment](docs/platform/tooling/production-deployment.md)).
# One process: Caddy in front of it lives outside this image.

# ---------------------------------------------------------------- front
FROM oven/bun:1 AS front

WORKDIR /app/front
COPY front/package.json front/bun.lock ./
RUN bun install --frozen-lockfile
COPY front/ ./
RUN bun run build

# ---------------------------------------------------------------- server build
FROM rust:1-bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY shared/ shared/
COPY games/ games/
COPY back/ back/
# The desktop shell is a workspace member with no place in the server image.
# Dropping it prunes the lock file, so no --locked; the other pins hold.
RUN sed -i 's/, "src-tauri"//' Cargo.toml
# Cache mounts keep the registry and the build between deploys; the binary
# is copied out because the target cache is not part of the image.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --package rfp_back \
    && cp target/release/rfp_back /usr/local/bin/rfp-server

# ---------------------------------------------------------------- runtime
FROM debian:bookworm-slim

# curl is for the healthcheck.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 rfp \
    && useradd --system --uid 10001 --gid rfp --no-create-home --shell /usr/sbin/nologin rfp

COPY --from=builder /usr/local/bin/rfp-server /usr/local/bin/rfp-server
COPY --from=front /app/front/dist /srv/front
# The server runs unprivileged: every front file must be world-readable.
RUN chmod -R a+rX /srv/front

USER rfp:rfp
# Inside the container the server listens on every interface; the compose
# file publishes it on the host's loopback only, behind Caddy.
ENV BIND_ADDR=0.0.0.0 \
    PORT=3000 \
    FRONT_DIR=/srv/front \
    RUST_LOG=info
EXPOSE 3000
HEALTHCHECK --interval=10s --timeout=5s --start-period=30s --retries=3 \
    CMD curl -fsS http://127.0.0.1:3000/api/health || exit 1
CMD ["rfp-server"]

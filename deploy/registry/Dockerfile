# The Tulpa community registry as a service (`tulpa registry serve`).
#
#   docker build -f deploy/registry/Dockerfile -t tulpa-registry .
#   docker run -p 8470:8470 -v tulpa-registry:/data tulpa-registry
#
# On a platform that terminates TLS in front of the container (Render, Railway, Fly.io), the
# service listens on plain HTTP inside the platform network with --behind-tls-proxy. Anywhere
# else, mount a certificate and pass --tls-cert/--tls-key instead.
FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --bin tulpa

FROM debian:bookworm-slim
RUN useradd --system --home /data tulpa && mkdir -p /data && chown tulpa /data
COPY --from=build /src/target/release/tulpa /usr/local/bin/tulpa
COPY deploy/registry/entrypoint.sh /usr/local/bin/registry-entrypoint
USER tulpa
# persistent storage: mount a volume at /data (Railway/Render volumes; `docker run -v name:/data`)
ENV PORT=8470 TULPA_REGISTRY_ROOT=/data/registry
EXPOSE 8470
ENTRYPOINT ["/usr/local/bin/registry-entrypoint"]

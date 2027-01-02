# syntax=docker/dockerfile:1
#
# FastInk developer image: `fastink` CLI + `fastink-engine` service.
#
# The engine binaries (obscura + fastink-engine) are release assets, not source
# in this repository, so they are taken from ./dist at build time:
#
#   clients/fetch-binaries.sh            # downloads the current release into ./dist
#   docker build -t fastink .
#   docker run --rm -p 8793:8793 --name fastink fastink
#   docker exec fastink fastink render https://example.com
#
# See clients/README.md for the full developer quick start.

FROM rust:1-slim AS cli
WORKDIR /src
COPY clients/rust ./clients/rust
RUN cargo build --release --locked --manifest-path clients/rust/Cargo.toml -p fastink-cli -j4

FROM debian:trixie-slim AS runtime
RUN apt-get update \
 && apt-get install -y --no-install-recommends libstdc++6 ca-certificates \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=cli /src/clients/rust/target/release/fastink /usr/local/bin/fastink
COPY dist/obscura dist/fastink-engine /app/
RUN chmod 0755 /app/obscura /app/fastink-engine
ENV FASTINK_ENDPOINT=http://127.0.0.1:8793
EXPOSE 8793
ENTRYPOINT ["/app/fastink-engine"]
CMD ["--port", "8793", "--policy", "economy", "--engine-executable", "/app/obscura", "--engine-stealth", "--spoof", "identity", "--workers", "1"]

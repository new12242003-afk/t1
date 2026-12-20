# The Rust API. Build from the repository root: docker build -f deploy/cloudflare/api.Dockerfile .
FROM rust:1.100-slim-trixie AS build
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY backend/ ./
# Two jobs, because Docker Desktop on the development computer has 2 GB of memory.
RUN cargo build --release --locked --jobs 2 -p api

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends libssl3t64 ca-certificates && rm -rf /var/lib/apt/lists/* \
  && useradd --system --no-create-home app
COPY --from=build /src/target/release/api /usr/local/bin/api
# Public certificate that signs Supabase database servers; DATABASE_URL points to it.
COPY deploy/cloudflare/supabase-ca.crt /etc/ssl/supabase-ca.crt
USER app
ENV API_BIND=0.0.0.0:8080
EXPOSE 8080
CMD ["api"]

# Chef
FROM rust:1.96.0-trixie AS chef
RUN cargo install cargo-chef --version 0.1.77 --locked
WORKDIR /app

# Planner
FROM chef AS planner

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

RUN cargo chef prepare --recipe-path recipe.json

# Builder
FROM chef AS builder

COPY --from=planner /app/recipe.json recipe.json

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo chef cook --release --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --bin server --bin backup --bin storage --bin set-admin

# Runtime
FROM debian:trixie-20260623-slim AS runtime

# PostgreSQL client tools
ADD https://www.postgresql.org/media/keys/ACCC4CF8.asc /usr/share/keyrings/postgresql.asc
RUN chmod 644 /usr/share/keyrings/postgresql.asc \
    && echo "deb [signed-by=/usr/share/keyrings/postgresql.asc] http://apt.postgresql.org/pub/repos/apt trixie-pgdg main" \
    > /etc/apt/sources.list.d/pgdg.list

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates=20250419+deb13u1 \
    ffmpeg=7:7.1.5-0+deb13u1 \
    gosu=1.17-3+b4 \
    postgresql-client-19=19.0-2.pgdg13+1 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home --uid 1000 appuser

WORKDIR /app

COPY --from=builder \
    /app/target/release/server \
    /app/target/release/backup \
    /app/target/release/storage \
    /app/target/release/set-admin \
    /usr/local/bin/
COPY docker-entrypoint.sh /usr/local/bin/

RUN chmod +x /usr/local/bin/docker-entrypoint.sh

ARG GIT_COMMIT=unknown

EXPOSE 3000
ENV RUST_LOG=info
ENV GIT_COMMIT=$GIT_COMMIT

ENTRYPOINT ["docker-entrypoint.sh"]
CMD ["server"]

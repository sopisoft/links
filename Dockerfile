FROM rust:latest AS build
ARG TARGETARCH
ARG NODE_VERSION=24.10.0
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl musl-tools xz-utils \
    && rm -rf /var/lib/apt/lists/*
RUN case "$TARGETARCH" in \
      amd64) node_arch=x64; rust_arch=x86_64 ;; \
      arm64) node_arch=arm64; rust_arch=aarch64 ;; \
      *) exit 1 ;; \
    esac \
    && node_archive="node-v${NODE_VERSION}-linux-${node_arch}.tar.xz" \
    && cd /tmp \
    && curl -fsSLO "https://nodejs.org/dist/v${NODE_VERSION}/${node_archive}" \
    && curl -fsSLO "https://nodejs.org/dist/v${NODE_VERSION}/SHASUMS256.txt" \
    && awk -v name="$node_archive" '$2 == name' SHASUMS256.txt | sha256sum -c - \
    && tar -xJf "$node_archive" -C /usr/local --strip-components=1 \
    && rust_target="${rust_arch}-unknown-linux-musl" \
    && rustup target add "$rust_target" \
    && echo "$rust_target" > /tmp/rust-target
COPY package.json pnpm-lock.yaml ./
RUN corepack enable pnpm && pnpm install --frozen-lockfile
COPY vite.config.ts tsconfig.json ./
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
RUN pnpm build
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/app/target,sharing=locked \
    rust_target="$(cat /tmp/rust-target)" \
    && CC=musl-gcc cargo build --release --locked --target "$rust_target" \
    && cp "target/$rust_target/release/links" /links

RUN mkdir /service-cache && touch /service-cache/.keep

FROM scratch
COPY --from=build /links /links
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build --chown=65532:65532 /service-cache /service-cache
ENV PORT=3000 IP=0.0.0.0 SERVICE_CACHE_DIR=/service-cache
USER 65532:65532
EXPOSE 3000
ENTRYPOINT ["/links"]

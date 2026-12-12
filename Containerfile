# SPDX-License-Identifier: Apache-2.0
# Score It container image.
#
#   podman build -t score-it .
#
# Build stage: Rust toolchain, WebAssembly target and cargo-leptos.
FROM docker.io/library/rust:1-bookworm AS build

ARG CARGO_LEPTOS_VERSION=0.3.13
RUN rustup target add wasm32-unknown-unknown \
 && curl -fsSL --proto '=https' --tlsv1.2 \
      https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash \
 && cargo binstall -y --locked "cargo-leptos@${CARGO_LEPTOS_VERSION}"

WORKDIR /src
# cargo-leptos downloads a prebuilt wasm-bindgen, but the aarch64 one needs
# glibc 2.38 (Debian 12 has 2.36). On arm64, build the exact version from
# Cargo.lock instead; cargo-leptos uses a wasm-bindgen found on PATH.
ARG TARGETARCH
COPY Cargo.lock ./
RUN if [ "${TARGETARCH:-$(dpkg --print-architecture)}" = arm64 ]; then \
      v=$(sed -n '/^name = "wasm-bindgen"$/{n;s/^version = "\(.*\)"$/\1/p;}' Cargo.lock) \
      && test -n "$v" \
      && cargo install --locked wasm-bindgen-cli --version "$v"; \
    fi
COPY . .
RUN cargo leptos build --release \
 && mkdir -p /out \
 && cp target/release/score-it /out/score-it \
 && cp -r target/site /out/site

# Runtime stage: distroless (no shell, no package manager), non-root.
FROM gcr.io/distroless/cc-debian12:nonroot

LABEL org.opencontainers.image.title="Score It" \
      org.opencontainers.image.description="Board game score keeper — mobile-first web app" \
      org.opencontainers.image.source="https://github.com/rgasquet-gi/score-it" \
      org.opencontainers.image.licenses="Apache-2.0 AND LicenseRef-ScoreIt-Brand AND OFL-1.1"

WORKDIR /app
COPY --from=build /out/score-it /app/score-it
COPY --from=build /out/site /app/site
COPY games /app/games
COPY branding /app/branding
COPY LICENSE NOTICE /app/

ENV LEPTOS_SITE_ROOT=/app/site \
    LEPTOS_SITE_ADDR=0.0.0.0:8080 \
    LEPTOS_ENV=PROD \
    GAMES_DIR=/app/games \
    BRANDING_DIR=/app/branding \
    LEGAL_DIR=/app/legal \
    RUST_LOG=info

# Numeric user so that "runAsNonRoot" can be checked; any other UID works too
# (OpenShift assigns its own), as the image only needs to read /app.
USER 65532:65532
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
  CMD ["/app/score-it", "healthcheck"]
ENTRYPOINT ["/app/score-it"]

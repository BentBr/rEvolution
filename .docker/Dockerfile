# Toolchain image for running the gate (fmt, clippy, tests) without a local Rust
# install. The game window itself cannot run in a container; this image is for
# checks only. The nightly version must match rust-toolchain.toml.
FROM rust:1.96-bookworm

# Build-time libraries Bevy's Linux backends link against.
# Unpinned on purpose: Debian point releases replace these versions, so a pin
# breaks the build within weeks; the base image tag pins the distribution.
# hadolint ignore=DL3008
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        pkg-config libudev-dev libasound2-dev libx11-dev libxkbcommon-dev libwayland-dev \
    && rm -rf /var/lib/apt/lists/*

RUN rustup toolchain install nightly-2026-12-06 --profile minimal \
        --component rustfmt --component clippy --component llvm-tools \
    && rustup default nightly-2026-12-06 \
    && cargo install --locked cargo-machete@0.9.2

WORKDIR /workspace

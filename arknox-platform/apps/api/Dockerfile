# syntax=docker/dockerfile:1
FROM rust:1.100-slim-bookworm AS chef
ARG CARGO_CHEF_VERSION=0.1.71
RUN cargo install cargo-chef --locked --version ${CARGO_CHEF_VERSION}
WORKDIR /usr/src

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /usr/src/recipe.json recipe.json
# Dependencies only: this layer is reused until Cargo.toml or Cargo.lock change.
RUN cargo chef cook --release --locked --features r2 --examples --recipe-path recipe.json     && cargo chef cook --release --locked --features r2 --bin arknox_api-cli --recipe-path recipe.json
COPY . .
# Two commands: an example brings the test features of Loco, which the server is built without.
RUN cargo build --release --locked --features r2 --example quotation_sample \
    && cargo build --release --locked --features r2 --bin arknox_api-cli

# Tectonic with everything it needs already downloaded, so the server compiles documents
# without a network. See docs/specs/sales-backend.md, "Image".
FROM debian:bookworm-slim AS pdf
# The official static build, for x86-64 only. A new version needs its own checksum.
ARG TECTONIC_VERSION=0.17.0
ARG TECTONIC_SHA256=8533d07f9ccbd7a65824b9e0459041bca34af1eb33daba48f59215593753a3b7
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl fontconfig-config fonts-noto-core \
    && rm -rf /var/lib/apt/lists/*
RUN curl --fail --silent --show-error --location --output /tmp/tectonic.tar.gz \
        "https://github.com/tectonic-typesetting/tectonic/releases/download/tectonic%40${TECTONIC_VERSION}/tectonic-${TECTONIC_VERSION}-x86_64-unknown-linux-musl.tar.gz" \
    && echo "${TECTONIC_SHA256}  /tmp/tectonic.tar.gz" | sha256sum --check - \
    && tar --extract --gzip --file /tmp/tectonic.tar.gz --directory /usr/local/bin tectonic \
    && rm /tmp/tectonic.tar.gz
COPY --from=builder /usr/src/target/release/examples/quotation_sample /usr/local/bin/
ENV TECTONIC_CACHE_DIR=/opt/tectonic
# The warm-up: the sample quotation in every language uses every package, font and script of
# the templates. It runs Tectonic without the server's time limit, since the first run also
# builds the LaTeX format.
# Tectonic asks its server for a newer bundle once a week, also with --only-cached, and stops
# when it cannot write the answer down. The last check is dated 2100, so it never asks. The
# format file is readable by its owner alone until the `chmod`.
RUN set -eu; \
    for language in en hi ar; do \
        mkdir "/tmp/${language}"; \
        quotation_sample --source "/tmp/${language}" "${language}"; \
        (cd "/tmp/${language}" && tectonic -X compile --untrusted main.tex); \
        mkdir "/tmp/${language}-receipt"; \
        quotation_sample --source "/tmp/${language}-receipt" "${language}" receipt; \
        (cd "/tmp/${language}-receipt" && tectonic -X compile --untrusted main.tex); \
    done; \
    mkdir /opt/fonts; \
    cp /usr/share/fonts/truetype/noto/NotoSans-Regular.ttf \
        /usr/share/fonts/truetype/noto/NotoSans-Bold.ttf \
        /usr/share/fonts/truetype/noto/NotoSans-Italic.ttf \
        /usr/share/fonts/truetype/noto/NotoSans-BoldItalic.ttf \
        /usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf \
        /usr/share/fonts/truetype/noto/NotoSansDevanagari-Bold.ttf \
        /usr/share/fonts/truetype/noto/NotoNaskhArabic-Regular.ttf \
        /usr/share/fonts/truetype/noto/NotoNaskhArabic-Bold.ttf \
        /opt/fonts/; \
    test -n "$(find "${TECTONIC_CACHE_DIR}" -path '*/hashes/*.lock')"; \
    find "${TECTONIC_CACHE_DIR}" -path '*/hashes/*.lock' -exec sh -c 'echo 4102444800 > "$1"' _ {} \;; \
    chmod -R a+rX "${TECTONIC_CACHE_DIR}" /opt/fonts

FROM debian:bookworm-slim
# util-linux has `prlimit`, which limits a compile; the certificates are for calls to storage.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates fontconfig-config util-linux \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 app
WORKDIR /usr/app
COPY --from=pdf /usr/local/bin/tectonic /usr/local/bin/tectonic
COPY --from=pdf /opt/tectonic /opt/tectonic
COPY --from=pdf /opt/fonts /usr/share/fonts/truetype/noto
COPY --from=builder /usr/src/config config
COPY --from=builder /usr/src/target/release/arknox_api-cli arknox_api-cli
USER app
ENV LOCO_ENV=production TECTONIC_CACHE_DIR=/opt/tectonic
# The proof, as the server's user, under its limits and without a network: the build fails when
# a document in any language does not compile.
RUN --network=none --mount=type=bind,from=builder,source=/usr/src/target/release/examples/quotation_sample,target=/tmp/quotation_sample \
    set -eu; \
    for language in en hi ar; do \
        TECTONIC_OFFLINE=1 /tmp/quotation_sample "/tmp/${language}.pdf" "${language}"; \
        TECTONIC_OFFLINE=1 /tmp/quotation_sample "/tmp/${language}-receipt.pdf" "${language}" receipt; \
        rm "/tmp/${language}-receipt.pdf"; \
        rm "/tmp/${language}.pdf"; \
    done
ENTRYPOINT ["/usr/app/arknox_api-cli"]
# Production runs the server only: jobs arrive from Cloud Tasks (docs/specs/jobs.md), so there
# is no queue worker and no QUEUE_URL. To run the Loco queue worker too, for example locally
# with JOBS_DELIVERY=loco and QUEUE_URL set:
#   docker run ... <image> start --server-and-worker
CMD ["start"]

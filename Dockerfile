# syntax=docker/dockerfile:1
# Single-stage, multi-arch release image for scraper. The static musl binaries
# for linux/amd64 and linux/arm64 are prebuilt by .github/workflows/release.yml
# and staged into the build context as amd64/scraper and arm64/scraper.
# No Rust or Node toolchain is installed here, keeping the image well under 50MB.
ARG APP_VERSION=unknown

FROM alpine:3.21 AS runtime
ARG APP_VERSION
ARG TARGETARCH
LABEL org.opencontainers.image.title="scraper" \
      org.opencontainers.image.description="Scraping service (Laravel for Rust)" \
      org.opencontainers.image.version="${APP_VERSION}" \
      org.opencontainers.image.source="https://github.com/MythEclipse/scraper"

# ca-certificates: outbound HTTPS calls (GitHub, reqwest).
# tini: PID 1 that reaps python/yt-dlp children and forwards SIGTERM.
# busybox wget (in the base image) serves the HEALTHCHECK, so curl is not needed.
RUN apk add --no-cache ca-certificates tini \
 && addgroup -S scraper \
 && adduser -S -G scraper -h /app -s /sbin/nologin scraper

WORKDIR /app

# buildx sets TARGETARCH for each platform; COPY picks the matching prebuilt
# static musl binary without cross-compiling inside Docker.
COPY --chmod=0755 ${TARGETARCH}/scraper /usr/local/bin/scraper
# scrape_media.py is resolved next to the running executable by the Playwright
# fallback, so it must land in the same directory as the binary.
COPY --chown=scraper:scraper --chmod=0555 scrape_media.py /usr/local/bin/scrape_media.py
# MiniJinja views and Vite's built assets are read at runtime under APP_BASE_PATH.
COPY --chown=scraper:scraper public /app/public
COPY --chown=scraper:scraper resources/views /app/resources/views

USER scraper

EXPOSE 4091

ENV PORT=4091 \
    SERVER_PORT=4091 \
    APP_ENV=production \
    APP_BASE_PATH=/app

HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
  CMD wget -q -O /dev/null http://127.0.0.1:4091/health || exit 1

ENTRYPOINT ["/sbin/tini", "--"]
CMD ["scraper"]


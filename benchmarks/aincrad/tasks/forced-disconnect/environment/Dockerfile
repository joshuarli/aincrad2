FROM debian:bookworm-slim
RUN apt-get update && apt-get install --no-install-recommends -y bash ca-certificates libstdc++6 musl postgresql python3 util-linux && rm -rf /var/lib/apt/lists/*
COPY artifacts/bun /usr/local/bin/bun
COPY artifacts/opencode2 /usr/local/bin/opencode2
COPY artifacts/sdk /opt/aincrad/sdk
COPY artifacts/release /opt/aincrad/release
COPY artifacts/a2-server /opt/aincrad/bin/a2-server
COPY artifacts/a2-gateway /opt/aincrad/bin/a2-gateway
COPY artifacts/aincrad-fixture-prepare /opt/aincrad/bin/aincrad-fixture-prepare
COPY boot.sh /opt/aincrad/boot.sh
COPY fault-proxy-supervisor.ts /opt/aincrad/fault-proxy-supervisor.ts
COPY fault-proxy.ts /opt/aincrad/fault-proxy.ts
RUN chmod +x /usr/local/bin/bun /usr/local/bin/opencode2 /opt/aincrad/bin/a2-server /opt/aincrad/bin/a2-gateway /opt/aincrad/bin/aincrad-fixture-prepare /opt/aincrad/boot.sh && mkdir -p /solution/node_modules/@aincrad && ln -s /opt/aincrad/sdk /solution/node_modules/@aincrad/sdk
ENV PATH="/usr/local/bin:/usr/bin:/bin"
WORKDIR /solution
HEALTHCHECK --interval=5s --timeout=3s --retries=12 CMD python3 -c 'import urllib.request; urllib.request.urlopen("@AINCRAD_GATEWAY_URL@/healthz", timeout=2).read()'
CMD ["/opt/aincrad/boot.sh"]

FROM postgres:18-alpine
RUN apk add --no-cache bash ca-certificates libstdc++ python3 su-exec
COPY artifacts/bun /usr/local/bin/bun
COPY artifacts/opencode2 /usr/local/bin/opencode2
COPY artifacts/sdk /opt/aincrad/sdk
COPY artifacts/release /opt/aincrad/release
COPY artifacts/a2-server /opt/aincrad/bin/a2-server
COPY artifacts/a2-gateway /opt/aincrad/bin/a2-gateway
COPY artifacts/aincrad-fixture-prepare /opt/aincrad/bin/aincrad-fixture-prepare
COPY boot.sh /opt/aincrad/boot.sh
COPY container-entrypoint.sh /opt/aincrad/container-entrypoint.sh
COPY fault-proxy-supervisor.ts /opt/aincrad/fault-proxy-supervisor.ts
COPY fault-proxy.ts /opt/aincrad/fault-proxy.ts
RUN chmod +x /usr/local/bin/bun /usr/local/bin/opencode2 /opt/aincrad/bin/a2-server /opt/aincrad/bin/a2-gateway /opt/aincrad/bin/aincrad-fixture-prepare /opt/aincrad/boot.sh /opt/aincrad/container-entrypoint.sh && mkdir -p /solution/node_modules/@aincrad && ln -s /opt/aincrad/sdk /solution/node_modules/@aincrad/sdk
ENV PATH="/usr/local/bin:/usr/bin:/bin"
WORKDIR /solution
HEALTHCHECK --interval=5s --timeout=3s --retries=12 CMD python3 -c 'import urllib.request; urllib.request.urlopen("@AINCRAD_GATEWAY_URL@/healthz", timeout=2).read()'
ENTRYPOINT ["/opt/aincrad/container-entrypoint.sh"]
CMD ["sh", "-c", "sleep infinity"]

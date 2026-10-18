FROM debian:bookworm-slim
RUN apt-get update && apt-get install --no-install-recommends -y bash ca-certificates libstdc++6 musl python3 && rm -rf /var/lib/apt/lists/*
COPY artifacts/bun /usr/local/bin/bun
COPY artifacts/opencode2 /usr/local/bin/opencode2
COPY artifacts/worldlab /usr/local/bin/worldlab
COPY artifacts/sdk /opt/aincrad/sdk
COPY artifacts/release /opt/aincrad/release
COPY artifacts/checkpoint.bin /opt/aincrad/checkpoint.bin
RUN chmod +x /usr/local/bin/bun /usr/local/bin/opencode2 /usr/local/bin/worldlab && mkdir -p /solution/node_modules/@aincrad && ln -s /opt/aincrad/sdk /solution/node_modules/@aincrad/sdk
ENV PATH="/usr/local/bin:/usr/bin:/bin"
WORKDIR /solution

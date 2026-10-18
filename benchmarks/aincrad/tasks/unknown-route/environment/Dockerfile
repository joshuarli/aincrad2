FROM alpine:3.22
RUN apk add --no-cache bash ca-certificates libstdc++ python3
COPY artifacts/bun /usr/local/bin/bun
COPY artifacts/opencode2 /usr/local/bin/opencode2
COPY artifacts/worldlab /usr/local/bin/worldlab
COPY artifacts/sdk /opt/aincrad/sdk
COPY artifacts/release /opt/aincrad/release
COPY artifacts/checkpoint.bin /opt/aincrad/checkpoint.bin
RUN chmod +x /usr/local/bin/bun /usr/local/bin/opencode2 /usr/local/bin/worldlab && mkdir -p /solution/node_modules/@aincrad && ln -s /opt/aincrad/sdk /solution/node_modules/@aincrad/sdk
ENV PATH="/usr/local/bin:/usr/bin:/bin"
WORKDIR /solution

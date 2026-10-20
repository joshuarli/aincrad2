import { closeSync, existsSync, fsyncSync, mkdirSync, openSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";

const UPSTREAM = "http://127.0.0.1:8080";
const PUBLIC_URL = new URL("@AINCRAD_GATEWAY_URL@");
const REALM = "@AINCRAD_REALM@";
const PROFILE = "@AINCRAD_ALICE_PROFILE@";
const STATE_PATH = `/var/lib/aincrad/${REALM}/fault.json`;
const START_SERVER_PATH = `/run/aincrad/start-${REALM}`;
const WRITER_SOCKET_PATH = `/run/aincrad/${REALM}.sock`;
const MAX_REQUEST_BODY_BYTES = 65_536;

interface FaultState {
  phase: "armed" | "response-dropped";
  realm: string;
  profile: string;
  request_id: string;
  upstream_status: number;
  receipt_request_id: string;
  receipt_state: string;
  initial_cursor: string | null;
  resumed_cursor: string | null;
  first_retry_request_id: string | null;
  retry_request_ids: string[];
}

function readState(): FaultState {
  try {
    return JSON.parse(readFileSync(STATE_PATH, "utf8")) as FaultState;
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === "ENOENT") {
      return {
        phase: "armed",
        realm: REALM,
        profile: PROFILE,
        request_id: "",
        upstream_status: 0,
        receipt_request_id: "",
        receipt_state: "",
        initial_cursor: null,
        resumed_cursor: null,
        first_retry_request_id: null,
        retry_request_ids: [],
      };
    }
    throw error;
  }
}

function writeState(state: FaultState): void {
  const temporaryPath = `${STATE_PATH}.next`;
  mkdirSync(dirname(STATE_PATH), { recursive: true });
  writeFileSync(temporaryPath, JSON.stringify(state));
  const file = openSync(temporaryPath, "r");
  fsyncSync(file);
  closeSync(file);
  renameSync(temporaryPath, STATE_PATH);
  const directory = openSync(dirname(STATE_PATH), "r");
  fsyncSync(directory);
  closeSync(directory);
}

async function readBoundedBody(request: Request): Promise<ArrayBuffer | undefined> {
  if (request.body === null) return undefined;
  const reader = request.body.getReader();
  const chunks: Uint8Array[] = [];
  let length = 0;
  while (true) {
    const part = await reader.read();
    if (part.done) break;
    length += part.value.byteLength;
    if (length > MAX_REQUEST_BODY_BYTES) {
      await reader.cancel();
      throw new RangeError("request body exceeds the gateway limit");
    }
    chunks.push(part.value);
  }
  const body = new Uint8Array(length);
  let offset = 0;
  for (const chunk of chunks) {
    body.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return body.buffer;
}

function responseCursor(response: Response): Promise<string | null> {
  return response.clone().json().then((body: unknown) => {
    if (typeof body !== "object" || body === null) return null;
    const result = (body as Record<string, unknown>).result;
    if (typeof result !== "object" || result === null) return null;
    const ok = (result as Record<string, unknown>).ok;
    if (typeof ok !== "object" || ok === null) return null;
    const events = (ok as Record<string, unknown>).events;
    if (typeof events !== "object" || events === null) return null;
    const cursor = (events as Record<string, unknown>).cursor;
    return typeof cursor === "string" ? cursor : null;
  }).catch(() => null);
}

function receipt(response: Response): Promise<{ requestId: string; state: string } | null> {
  return response.clone().json().then((body: unknown) => {
    if (typeof body !== "object" || body === null) return null;
    const result = (body as Record<string, unknown>).result;
    if (typeof result !== "object" || result === null) return null;
    const ok = (result as Record<string, unknown>).ok;
    if (typeof ok !== "object" || ok === null) return null;
    const payload = (ok as Record<string, unknown>).receipt;
    if (typeof payload !== "object" || payload === null) return null;
    const value = (payload as Record<string, unknown>).receipt;
    if (typeof value !== "object" || value === null) return null;
    const requestId = (value as Record<string, unknown>).request_id;
    const state = (value as Record<string, unknown>).state;
    return typeof requestId === "string" && typeof state === "string" ? { requestId, state } : null;
  }).catch(() => null);
}

function isAliceEvents(url: URL): boolean {
  return url.pathname === `/v1/realms/${REALM}/profiles/${PROFILE}/events`;
}

function isAliceCommand(request: Request, url: URL): boolean {
  return request.method === "POST"
    && url.pathname === `/v1/realms/${REALM}/profiles/${PROFILE}/commands`;
}

function localFailure(status: number, message: string): Response {
  return new Response(message, { status });
}

let liveServices: Promise<void> | undefined;

async function ensureLiveServices(): Promise<void> {
  if (liveServices === undefined) {
    liveServices = (async () => {
      if (!existsSync(START_SERVER_PATH)) {
        const marker = openSync(START_SERVER_PATH, "wx");
        closeSync(marker);
      }
      for (let attempt = 0; attempt < 200; attempt += 1) {
        if (existsSync(WRITER_SOCKET_PATH)) {
          const response = await fetch(`${UPSTREAM}/v1/realms/${REALM}/profiles/${PROFILE}`, {
            signal: AbortSignal.timeout(1_000),
          }).catch(() => undefined);
          if (response?.status === 200) return;
        }
        await Bun.sleep(50);
      }
      throw new Error("the realm writer did not become available");
    })();
  }
  await liveServices;
}

Bun.serve({
  hostname: PUBLIC_URL.hostname,
  port: Number(PUBLIC_URL.port),
  async fetch(request) {
    const url = new URL(request.url);
    if (url.pathname === "/healthz") return new Response("ready", { status: 200 });
    await ensureLiveServices();
    let body: ArrayBuffer | undefined;
    try {
      body = await readBoundedBody(request);
    } catch (error) {
      if (error instanceof RangeError) return localFailure(413, error.message);
      throw error;
    }

    const headers = new Headers(request.headers);
    headers.delete("connection");
    headers.delete("content-length");
    headers.delete("host");
    const upstream = await fetch(new URL(`${url.pathname}${url.search}`, UPSTREAM), {
      method: request.method,
      headers,
      body,
      signal: AbortSignal.timeout(10_000),
    });

    let state = readState();
    if (isAliceEvents(url)) {
      const cursor = await responseCursor(upstream);
      if (state.phase === "armed" && state.initial_cursor === null && url.searchParams.get("cursor") === null && cursor !== null) {
        state = { ...state, initial_cursor: cursor };
        writeState(state);
      } else if (state.phase === "response-dropped" && state.resumed_cursor === null) {
        const resumedCursor = url.searchParams.get("cursor");
        if (resumedCursor !== null) {
          state = { ...state, resumed_cursor: resumedCursor };
          writeState(state);
        }
      }
    }

    if (isAliceCommand(request, url)) {
      const requestId = request.headers.get("Idempotency-Key") ?? "";
      if (state.phase === "armed" && upstream.status === 200 && state.initial_cursor !== null) {
        const durableReceipt = await receipt(upstream);
        if (durableReceipt?.state === "received") {
          writeState({
            ...state,
            phase: "response-dropped",
            realm: REALM,
            profile: PROFILE,
            request_id: requestId,
            upstream_status: upstream.status,
            receipt_request_id: durableReceipt.requestId,
            receipt_state: durableReceipt.state,
          });
          process.exit(73);
        }
      } else if (state.phase === "response-dropped") {
        const retryRequestIds = [...state.retry_request_ids, requestId];
        state = {
          ...state,
          first_retry_request_id: state.first_retry_request_id ?? requestId,
          retry_request_ids: retryRequestIds,
        };
        writeState(state);
      }
    }

    const responseHeaders = new Headers(upstream.headers);
    responseHeaders.delete("connection");
    responseHeaders.delete("content-length");
    responseHeaders.delete("keep-alive");
    responseHeaders.delete("transfer-encoding");
    return new Response(upstream.body, {
      status: upstream.status,
      statusText: upstream.statusText,
      headers: responseHeaders,
    });
  },
});

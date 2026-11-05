import { chmod, mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { expect } from "expect";
import { OfflineTransport } from "../../src/transport/offline";
import { SdkError } from "../../src/raw/errors";

const root = resolve(import.meta.dirname, "../../../../");
const scratch = join(root, ".work/tmp/sdk-server");

test("offline process rejects an oversized response frame", async () => {
  const directory = await makeScratchDirectory("offline-frame-limit-");
  try {
    const worldlab = await makeWorldlab(directory, "printf '%*s\\n' 9000000 ''\n");
    const transport = makeTransport(worldlab);

    await expect(transport.request({ profile: { profile: "offline-process" } })).rejects.toMatchObject({
      category: "malformed-response",
      message: "offline response exceeds the frame limit",
    });
    await expect(transport.close()).rejects.toMatchObject({ category: "malformed-response" });
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});

test("offline process reports stdout EOF before a response frame", async () => {
  const directory = await makeScratchDirectory("offline-eof-");
  try {
    const worldlab = await makeWorldlab(directory, "exit 0\n");
    const transport = makeTransport(worldlab);

    await expect(transport.request({ profile: { profile: "offline-process" } })).rejects.toBeInstanceOf(SdkError);
    await expect(transport.close()).rejects.toBeInstanceOf(SdkError);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});

test("aborting an operation queued behind offline startup does not wait for the child", async () => {
  const directory = await makeScratchDirectory("offline-abort-");
  try {
    const worldlab = await makeWorldlab(directory, "printf '%s\\n' 'not-json'\n");
    const transport = makeTransport(worldlab);
    const controller = new AbortController();
    const request = transport.request({ profile: { profile: "offline-process" } }, { signal: controller.signal });
    queueMicrotask(() => controller.abort(new Error("cancel queued operation")));

    await expect(request).rejects.toMatchObject({ category: "aborted" });
    await expect(transport.close()).rejects.toMatchObject({ category: "malformed-response" });
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});

async function makeScratchDirectory(prefix: string): Promise<string> {
  await mkdir(scratch, { recursive: true });
  return await mkdtemp(join(scratch, prefix));
}

async function makeWorldlab(directory: string, body: string): Promise<string> {
  const worldlab = join(directory, "worldlab");
  await writeFile(worldlab, `#!/bin/sh\n${body}`, { mode: 0o700 });
  await chmod(worldlab, 0o700);
  return worldlab;
}

function makeTransport(worldlab: string): OfflineTransport {
  return new OfflineTransport({ worldlab, release: "0".repeat(64), seed: "1", actor: 0, profile: "offline-process" });
}

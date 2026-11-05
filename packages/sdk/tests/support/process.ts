import { spawn } from "node:child_process";
import { once } from "node:events";

export interface ProcessResult {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}

export async function runProcess(
  cmd: readonly string[],
  options: { readonly input?: string; readonly timeoutMillis: number },
): Promise<ProcessResult> {
  const child = spawn(cmd[0]!, cmd.slice(1), { stdio: ["pipe", "pipe", "pipe"] });
  let stdout = "";
  let stderr = "";
  child.stdout.setEncoding("utf8");
  child.stderr.setEncoding("utf8");
  child.stdout.on("data", (chunk) => { stdout += chunk; });
  child.stderr.on("data", (chunk) => { stderr += chunk; });
  const exited = once(child, "close").then(([code]) => (code as number | null) ?? 1);
  let timer: ReturnType<typeof setTimeout> | undefined;
  const timeout = new Promise<never>((_, reject) => {
    timer = setTimeout(() => {
      if (child.exitCode === null) child.kill("SIGKILL");
      reject(new Error("process timeout"));
    }, options.timeoutMillis);
  });

  try {
    if (options.input !== undefined) child.stdin.write(options.input);
    child.stdin.end();
    const status = await Promise.race([exited, timeout]);
    return { status, stdout, stderr };
  } catch (error) {
    const cleanupErrors: unknown[] = [];
    if (child.exitCode === null) {
      try {
        child.kill("SIGKILL");
      } catch (cleanupError) {
        cleanupErrors.push(cleanupError);
      }
    }
    const result = await Promise.allSettled([exited]);
    if (result[0]?.status === "rejected") cleanupErrors.push(result[0].reason);
    if (cleanupErrors.length > 0) {
      throw new AggregateError([error, ...cleanupErrors], "process and subprocess cleanup failed");
    }
    throw error;
  } finally {
    if (timer !== undefined) clearTimeout(timer);
  }
}

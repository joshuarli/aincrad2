export interface ProcessResult {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}

export async function runProcess(
  cmd: readonly string[],
  options: { readonly input?: string; readonly timeoutMillis: number },
): Promise<ProcessResult> {
  const child = Bun.spawn({
    cmd: [...cmd],
    stdin: "pipe",
    stdout: "pipe",
    stderr: "pipe",
    timeout: options.timeoutMillis,
    killSignal: "SIGKILL",
  });
  const stdout = new Response(child.stdout).text();
  const stderr = new Response(child.stderr).text();
  const exited = child.exited;

  try {
    if (options.input !== undefined) child.stdin.write(options.input);
    child.stdin.end();
    const [status, output, errors] = await Promise.all([exited, stdout, stderr]);
    return { status, stdout: output, stderr: errors };
  } catch (error) {
    const cleanupErrors: unknown[] = [];
    if (child.exitCode === null) {
      try {
        child.kill("SIGKILL");
      } catch (cleanupError) {
        cleanupErrors.push(cleanupError);
      }
    }
    for (const result of await Promise.allSettled([exited, stdout, stderr])) {
      if (result.status === "rejected") cleanupErrors.push(result.reason);
    }
    if (cleanupErrors.length > 0) {
      throw new AggregateError([error, ...cleanupErrors], "process and subprocess cleanup failed");
    }
    throw error;
  }
}

let stopping = false;
let worker: Bun.Subprocess | undefined;
let injectedRestarts = 0;

const stopSupervisor = (): void => {
  stopping = true;
  worker?.kill("SIGTERM");
};

process.once("SIGINT", stopSupervisor);
process.once("SIGTERM", stopSupervisor);

while (!stopping) {
  worker = Bun.spawn(["/usr/local/bin/bun", "run", "/opt/aincrad/fault-proxy.ts"], {
    stdin: "ignore",
    stdout: "inherit",
    stderr: "inherit",
  });
  const exitCode = await worker.exited;
  worker = undefined;
  if (stopping) break;
  if (exitCode !== 73 || injectedRestarts !== 0) {
    process.exitCode = exitCode === 0 ? 1 : exitCode;
    break;
  }
  injectedRestarts += 1;
  await Bun.sleep(500);
}

export {};

import json
import math
import re
import shlex
import urllib.request
from pathlib import PurePosixPath
from typing import Annotated, Any, override

from pydantic import Field

from harbor.agents.installed.opencode import OpenCode, OpenCodeOptions
from harbor.agents.installed.base import NonZeroAgentExitCodeError, with_prompt_template
from harbor.agents.options import Cli
from harbor.environments.base import BaseEnvironment
from harbor.models.agent.context import AgentContext


class OpenCode2Options(OpenCodeOptions):
    verified_free_model: Annotated[str, Cli("--verified-free-model")] = Field(
        min_length=3,
        description="Explicit model confirmed in `opencode2 models --standalone`.",
    )


class OpenCode2(OpenCode):
    options_model = OpenCode2Options
    options: OpenCode2Options

    @staticmethod
    @override
    def name() -> str:
        return "aincrad-opencode2"

    @override
    def get_version_command(self) -> str | None:
        return "opencode2 --version"

    @override
    async def install(self, environment: BaseEnvironment) -> None:
        self._validate_selection()
        verify_zero_cost_model(self.options.verified_free_model, fetch_model_catalog())
        version = await self.exec_as_agent(environment, command="opencode2 --version")
        if not (version.stdout or "").strip():
            raise RuntimeError("opencode2 did not report its version")
        models = await self.exec_as_agent(
            environment,
            command="opencode2 models --standalone",
        )
        if self.options.verified_free_model not in advertised_models(models.stdout or ""):
            raise ValueError(
                "the explicitly selected model is not advertised by `opencode2 models --standalone`"
            )

    @override
    @with_prompt_template
    async def run(
        self,
        instruction: str,
        environment: BaseEnvironment,
        context: AgentContext,
    ) -> None:
        self._validate_selection()
        self._instruction = instruction
        expected_model = self.options.verified_free_model
        verify_zero_cost_model(expected_model, fetch_model_catalog())
        output = (self.environment_logs_dir / self._OUTPUT_FILENAME).as_posix()
        state_root = PurePosixPath("/solution/.work/opencode")
        env = {
            "OPENCODE_FAKE_VCS": "git",
            "XDG_CONFIG_HOME": (state_root / "config").as_posix(),
            "XDG_DATA_HOME": (state_root / "data").as_posix(),
            "XDG_STATE_HOME": (state_root / "state").as_posix(),
            "XDG_CACHE_HOME": (state_root / "cache").as_posix(),
            "OPENCODE_CONFIG_CONTENT": json.dumps({"model": expected_model}),
        }
        await self.exec_as_agent(
            environment,
            command=run_command(
                expected_model,
                instruction,
                output,
            ),
            env=env,
            timeout_sec=300,
        )
        verify_reported_models(self._parse_stdout(), expected_model)
        if messages := self._error_messages():
            raise NonZeroAgentExitCodeError(
                "OpenCode emitted error event(s): " + "; ".join(messages[:3])
            )

    def _validate_selection(self) -> None:
        expected = self.options.verified_free_model
        requested = self.model_name
        if requested is None:
            raise ValueError("an explicit OpenCode model is required")
        if not is_provider_model(requested):
            raise ValueError("OpenCode model must be in provider/model form")
        if requested != expected:
            raise ValueError("the requested model differs from the verified free model")


def is_provider_model(model: str) -> bool:
    provider, separator, name = model.partition("/")
    return bool(
        separator
        and model.count("/") == 1
        and provider
        and name
        and not any(char.isspace() for char in model)
    )


def advertised_models(output: str) -> set[str]:
    return set(re.findall(r"(?<![\w.-])[\w.-]+/[\w.+:-]+(?![\w.-])", output))


def fetch_model_catalog() -> dict[str, Any]:
    request = urllib.request.Request(
        "https://models.dev/api.json",
        headers={"User-Agent": "AincradBench/1"},
    )
    with urllib.request.urlopen(request, timeout=5) as response:
        catalog = json.load(response)
    if not isinstance(catalog, dict):
        raise ValueError("Models.dev returned an invalid model catalog")
    return catalog


def verify_zero_cost_model(model: str, catalog: dict[str, Any]) -> None:
    if not is_provider_model(model):
        raise ValueError("OpenCode model must be in provider/model form")
    provider, model_id = model.split("/", 1)
    try:
        cost = catalog[provider]["models"][model_id]["cost"]
    except (KeyError, TypeError) as error:
        raise ValueError("the selected model has no published Models.dev cost metadata") from error
    if not isinstance(cost, dict) or not {"input", "output"}.issubset(cost):
        raise ValueError("the selected model has incomplete Models.dev cost metadata")
    if any(
        isinstance(value, bool)
        or not isinstance(value, (int, float))
        or not math.isfinite(value)
        or value != 0
        for value in cost.values()
    ):
        raise ValueError("the selected model is not zero-cost in the current Models.dev catalog")


def verify_reported_models(events: list[dict[str, Any]], expected: str) -> None:
    provider, model = expected.split("/", 1)
    for event in events:
        for reported_provider, reported_model in event_models(event):
            if reported_provider is not None and reported_provider != provider:
                raise NonZeroAgentExitCodeError("OpenCode selected an unexpected provider")
            if reported_model is not None and reported_model not in {model, expected}:
                raise NonZeroAgentExitCodeError("OpenCode selected an unexpected model")


def event_models(event: dict[str, Any]) -> list[tuple[str | None, str | None]]:
    found: list[tuple[str | None, str | None]] = []
    pending: list[Any] = [event]
    while pending:
        value = pending.pop()
        if isinstance(value, list):
            pending.extend(value)
            continue
        if not isinstance(value, dict):
            continue
        provider = next(
            (value[key] for key in ("providerID", "providerId", "provider_id") if isinstance(value.get(key), str)),
            None,
        )
        model = next(
            (value[key] for key in ("modelID", "modelId", "model_id") if isinstance(value.get(key), str)),
            None,
        )
        model_value = value.get("model")
        if isinstance(model_value, str) and is_provider_model(model_value):
            model_provider, _, model_name = model_value.partition("/")
            found.append((model_provider, model_name))
        elif provider is not None or model is not None:
            found.append((provider, model))
        pending.extend(
            child
            for key, child in value.items()
            if key not in {"text", "output", "content", "input"}
            and isinstance(child, (dict, list))
        )
    return found


def run_command(
    model: str,
    instruction: str,
    output_path: str,
    timeout_seconds: int = 290,
    kill_after_seconds: int = 1,
    state_root: str = "/solution/.work/opencode",
) -> str:
    command = [
        "python3",
        "-c",
        _PROCESS_RUNNER,
        str(timeout_seconds),
        str(kill_after_seconds),
        output_path,
        "opencode2",
        "run",
        "--standalone",
        "--model",
        model,
        "--format",
        "json",
        "--",
        instruction,
    ]
    escaped = " ".join(shlex.quote(part) for part in command)
    return (
        f"mkdir -p {shlex.quote(state_root)} {shlex.quote(str(PurePosixPath(output_path).parent))} "
        f"&& {escaped}"
    )


_PROCESS_RUNNER = """import json, os, selectors, shutil, signal, subprocess, sys, time
timeout = float(sys.argv[1])
grace = float(sys.argv[2])
output_path = sys.argv[3]
command = sys.argv[4:]
max_frame_bytes = 1048576
process = None
selector = None
reaped = False
cached_status = None
def exit_status():
    if reaped:
        return cached_status
    result = os.waitid(os.P_PID, process.pid, os.WEXITED | os.WNOHANG | os.WNOWAIT)
    if result is None or result.si_pid == 0:
        return None
    return result.si_status if result.si_code == os.CLD_EXITED else -result.si_status
def group_has_running_child():
    try:
        entries = os.scandir('/proc')
    except OSError:
        return True
    with entries:
        for entry in entries:
            if not entry.name.isdecimal() or int(entry.name) == process.pid:
                continue
            try:
                fields = open(entry.path + '/stat').read().rsplit(')', 1)[1].split()
                state, process_group = fields[0], int(fields[2])
            except (OSError, ValueError, IndexError):
                continue
            if process_group == process.pid and state != 'Z':
                return True
    return False
def rate_limited(event):
    if not isinstance(event, dict) or event.get('type') != 'error':
        return False
    error = event.get('error')
    pending = [error]
    while pending:
        value = pending.pop()
        if isinstance(value, dict):
            for key, item in value.items():
                if key in {'status', 'statusCode', 'status_code', 'code'} and str(item) == '429':
                    return True
                if key in {'message', 'name', 'code'} and isinstance(item, str):
                    if '429' in item or 'rate limit' in item.lower() or 'too many requests' in item.lower():
                        return True
                if isinstance(item, (dict, list)):
                    pending.append(item)
        elif isinstance(value, list):
            pending.extend(value)
    return False
def output_has_rate_limit(line):
    try:
        return rate_limited(json.loads(line))
    except (UnicodeDecodeError, json.JSONDecodeError):
        return False
def terminate():
    global reaped, cached_status
    if process is None:
        return
    if reaped:
        return
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    deadline = time.monotonic() + grace
    while time.monotonic() < deadline:
        if exit_status() is not None and not group_has_running_child():
            break
        time.sleep(0.02)
    if exit_status() is None or group_has_running_child():
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    cached_status = process.wait()
    reaped = True
def stop(signum, frame):
    terminate()
    raise SystemExit(128 + signum)
signal.signal(signal.SIGTERM, stop)
signal.signal(signal.SIGINT, stop)
with open(output_path, 'wb') as output:
    process = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True, bufsize=0)
    selector = selectors.DefaultSelector()
    selector.register(process.stdout, selectors.EVENT_READ)
    pending = bytearray()
    deadline = time.monotonic() + timeout
    eof = False
    exit_code = None
    shutdown_started = False
    drain_deadline = None
    def inspect_frame(frame):
        global exit_code
        if output_has_rate_limit(frame):
            exit_code = 75
            return False
        return True
    def capture(chunk):
        global pending, exit_code
        output.write(chunk)
        output.flush()
        pending.extend(chunk)
        while b'\\n' in pending:
            line, _, rest = pending.partition(b'\\n')
            pending = bytearray(rest)
            if not inspect_frame(line):
                return False
        if len(pending) > max_frame_bytes:
            exit_code = 74
            return False
        return True
    try:
        while not eof or exit_status() is None:
            observed_exit = exit_status()
            if observed_exit is not None and not shutdown_started:
                exit_code = observed_exit
                terminate()
                shutdown_started = True
                drain_deadline = time.monotonic() + grace
            now = time.monotonic()
            if not shutdown_started and now >= deadline:
                exit_code = 124
                terminate()
                shutdown_started = True
                drain_deadline = time.monotonic() + grace
            remaining = (drain_deadline - now) if shutdown_started else (deadline - now)
            if remaining <= 0:
                break
            for key, _ in selector.select(min(remaining, 0.05)):
                chunk = os.read(key.fd, 65536)
                if not chunk:
                    eof = True
                    selector.unregister(key.fileobj)
                    continue
                if not capture(chunk):
                    terminate()
                    shutdown_started = True
                    drain_deadline = time.monotonic() + grace
                    break
        if pending and not inspect_frame(pending):
            terminate()
        if exit_code is None:
            exit_code = exit_status()
    finally:
        terminate()
        selector.close()
        process.stdout.close()
with open(output_path, 'rb') as output:
    shutil.copyfileobj(output, sys.stdout.buffer)
sys.exit(exit_code if exit_code >= 0 else 128 - exit_code)
"""

import argparse
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path


def arguments() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--tasks", type=Path, required=True)
    parser.add_argument("--sdk", type=Path, required=True)
    parser.add_argument("--release", type=Path, required=True)
    parser.add_argument("--release-id", required=True)
    parser.add_argument("--worldlab", type=Path, required=True)
    parser.add_argument("--server", type=Path, required=True)
    parser.add_argument("--gateway", type=Path, required=True)
    parser.add_argument("--bun", type=Path, required=True)
    parser.add_argument("--opencode2", type=Path)
    parser.add_argument("--fixture-checker", type=Path, required=True)
    parser.add_argument("--fixture-prepare", type=Path, required=True)
    parser.add_argument("--reference", type=Path, required=True)
    parser.add_argument("--strategies", type=Path, required=True)
    parser.add_argument("--disconnect", type=Path, required=True)
    parser.add_argument("--checkpoints", type=Path, required=True)
    parser.add_argument("--strategy", choices=("oracle", "wrong", "noop"), required=True)
    parser.add_argument("--work-root", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    return parser.parse_args()


def copy_sdk(source: Path, destination: Path) -> None:
    destination.mkdir(parents=True)
    shutil.copy2(source / "package.json", destination / "package.json")
    shutil.copytree(source / "src", destination / "src")


def replace_task_values(root: Path, values: dict[str, str]) -> None:
    for path in root.rglob("*"):
        if not path.is_file():
            continue
        try:
            content = path.read_text()
        except UnicodeDecodeError:
            continue
        updated = replace_task_text(content, values)
        if updated != content:
            path.write_text(updated)


def replace_task_text(content: str, values: dict[str, str]) -> str:
    markers = {f"@AINCRAD_{name}@": value for name, value in values.items()}
    updated = content
    for marker, value in markers.items():
        updated = updated.replace(marker, value)
    if "@AINCRAD_" in updated:
        raise ValueError("staged task text contains an unresolved Aincrad task value")
    return updated


def stage_task(source: Path, destination: Path, assets: argparse.Namespace, metadata: dict[str, object]) -> None:
    scenario = str(metadata["scenario"])
    is_live = scenario == "forced-disconnect"
    seed = int(metadata["seed"])
    actor = int(metadata["actor"])
    deadline = int(metadata["deadline_minutes"])
    if metadata["max_commands"] != 64:
        raise ValueError(f"{source} does not use the required 64-command cap")
    shutil.copytree(source, destination)
    dockerfile = destination / "environment" / "Dockerfile"
    dockerfile_text = dockerfile.read_text()
    dockerfile_text = dockerfile_text.replace("COPY artifacts/opencode2 /usr/local/bin/opencode2\n", "")
    dockerfile_text = dockerfile_text.replace("/usr/local/bin/opencode2 ", "")
    if assets.opencode2 is not None:
        dockerfile_text = dockerfile_text.replace(
            "COPY artifacts/bun /usr/local/bin/bun\n",
            "COPY artifacts/bun /usr/local/bin/bun\nCOPY artifacts/opencode2 /usr/local/bin/opencode2\n",
        )
        dockerfile_text = dockerfile_text.replace(
            "/usr/local/bin/bun ",
            "/usr/local/bin/bun /usr/local/bin/opencode2 ",
        )
    dockerfile.write_text(dockerfile_text)
    task_file = destination / "task.toml"
    task_source = task_file.read_text()
    values = {
        "AINCRAD_SCENARIO": scenario,
        "AINCRAD_SEED": str(seed),
        "AINCRAD_ACTOR": str(actor),
        "AINCRAD_DEADLINE_MINUTES": str(deadline),
        "AINCRAD_RELEASE_ID": assets.release_id,
    }
    operator_values: dict[str, str] = {}
    live_metadata: dict[str, object] = {}
    if is_live:
        live_metadata = {
            name: metadata[name]
            for name in ("realm", "alice_profile", "bob_profile", "bob_actor", "gateway_url")
        }
        if live_metadata["alice_profile"] == live_metadata["bob_profile"] or int(live_metadata["bob_actor"]) == actor:
            raise ValueError(f"{source} assigns Alice and Bob the same profile or actor")
        values.update({
            "AINCRAD_REALM": str(live_metadata["realm"]),
            "AINCRAD_PROFILE": str(live_metadata["alice_profile"]),
            "AINCRAD_GATEWAY_URL": str(live_metadata["gateway_url"]),
        })
        operator_values = {
            "REALM": str(live_metadata["realm"]),
            "SEED": str(seed),
            "ALICE_PROFILE": str(live_metadata["alice_profile"]),
            "ACTOR": str(actor),
            "BOB_PROFILE": str(live_metadata["bob_profile"]),
            "BOB_ACTOR": str(live_metadata["bob_actor"]),
            "GATEWAY_URL": str(live_metadata["gateway_url"]),
        }
    task_source = replace_task_text(task_source, operator_values)
    for name, value in values.items():
        placeholder = f'"${{{name}}}"'
        if task_source.count(placeholder) != 1:
            raise ValueError(f"{task_file} must contain exactly one {placeholder}")
        task_source = task_source.replace(placeholder, f'"{value}"')
    solution_env = "[solution.env]\n" + "".join(f'{name} = "{value}"\n' for name, value in values.items())
    solution_env += f'AINCRAD_STRATEGY = "{assets.strategy}"\n'
    task_source = task_source.replace("[solution.env]\n", solution_env)
    task_file.write_text(task_source)
    shutil.copy2(assets.reference, destination / "solution" / "reference.ts")
    shutil.copy2(assets.strategies, destination / "solution" / "strategies.ts")
    if is_live:
        shutil.copy2(assets.disconnect, destination / "solution" / "disconnect.ts")
    replace_task_values(destination / "environment", operator_values)
    replace_task_values(destination / "solution", operator_values)

    checkpoint: Path | None = None
    if not is_live:
        checkpoint = assets.checkpoints / f"{scenario}.checkpoint"
        if not checkpoint.is_file():
            subprocess.run([
                str(assets.fixture_checker),
                "emit",
                "--release",
                str(assets.release),
                "--output",
                str(assets.checkpoints),
                "--scenario",
                scenario,
                "--seed",
                str(seed),
                "--actor",
                str(actor),
            ], check=True)
        if not checkpoint.is_file():
            raise FileNotFoundError(checkpoint)

    environment = destination / "environment"
    artifacts = environment / "artifacts"
    artifacts.mkdir()
    shutil.copy2(assets.bun, artifacts / "bun")
    if assets.opencode2 is not None:
        shutil.copy2(assets.opencode2, artifacts / "opencode2")
        (artifacts / "opencode2").chmod(0o755)
    copy_sdk(assets.sdk, artifacts / "sdk")
    shutil.copytree(assets.release, artifacts / "release")
    if not is_live:
        shutil.copy2(assets.worldlab, artifacts / "worldlab")
        shutil.copy2(checkpoint, artifacts / "checkpoint.bin")
    if is_live:
        shutil.copy2(assets.server, artifacts / "a2-server")
        shutil.copy2(assets.gateway, artifacts / "a2-gateway")
        shutil.copy2(assets.fixture_prepare, artifacts / "aincrad-fixture-prepare")
        (artifacts / "a2-server").chmod(0o755)
        (artifacts / "a2-gateway").chmod(0o755)
        (artifacts / "aincrad-fixture-prepare").chmod(0o755)
    tests = destination / "tests" / "aincrad-fixtures"
    shutil.copy2(assets.fixture_checker, tests)
    tests.chmod(0o755)


def main() -> int:
    options = arguments()
    options.tasks = options.tasks.resolve(strict=True)
    options.sdk = options.sdk.resolve(strict=True)
    options.release = options.release.resolve(strict=True)
    options.worldlab = options.worldlab.resolve(strict=True)
    options.server = options.server.resolve(strict=True)
    options.gateway = options.gateway.resolve(strict=True)
    options.bun = options.bun.resolve(strict=True)
    if options.opencode2 is not None:
        options.opencode2 = options.opencode2.resolve(strict=True)
    options.fixture_checker = options.fixture_checker.resolve(strict=True)
    options.fixture_prepare = options.fixture_prepare.resolve(strict=True)
    options.reference = options.reference.resolve(strict=True)
    options.strategies = options.strategies.resolve(strict=True)
    options.disconnect = options.disconnect.resolve(strict=True)
    options.checkpoints = options.checkpoints.resolve()
    options.work_root = options.work_root.resolve(strict=True)
    options.output = options.output.resolve()
    if not options.output.is_relative_to(options.work_root):
        raise ValueError("staging output must remain under the repository .work directory")
    if not options.checkpoints.is_relative_to(options.work_root):
        raise ValueError("checkpoint output must remain under the repository .work directory")
    task_sources = sorted(path for path in options.tasks.iterdir() if path.is_dir())
    if len(task_sources) != 5:
        raise ValueError(f"expected five task directories, found {len(task_sources)}")
    tasks_output = options.output / "harbor" / "tasks"
    if tasks_output.exists():
        shutil.rmtree(tasks_output)
    tasks_output.mkdir(parents=True)
    options.checkpoints.mkdir(parents=True, exist_ok=True)
    options.checkpoints = options.checkpoints.resolve(strict=True)
    for source in task_sources:
        with (source / "task.toml").open("rb") as task_file:
            config = tomllib.load(task_file)
        metadata = config.get("metadata", {}).get("aincrad", {})
        if source.name != metadata.get("scenario"):
            raise ValueError(f"scenario metadata differs from task directory {source}")
        stage_task(source, tasks_output / source.name, options, metadata)
    print(tasks_output)
    print(options.checkpoints)
    return 0


if __name__ == "__main__":
    sys.exit(main())

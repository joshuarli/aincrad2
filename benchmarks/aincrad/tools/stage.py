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
    parser.add_argument("--bun", type=Path, required=True)
    parser.add_argument("--fixture-checker", type=Path, required=True)
    parser.add_argument("--reference", type=Path, required=True)
    parser.add_argument("--strategy", choices=("oracle", "wrong", "noop"), required=True)
    parser.add_argument("--work-root", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    return parser.parse_args()


def copy_sdk(source: Path, destination: Path) -> None:
    destination.mkdir(parents=True)
    shutil.copy2(source / "package.json", destination / "package.json")
    shutil.copytree(source / "src", destination / "src")


def stage_task(source: Path, destination: Path, assets: argparse.Namespace, metadata: dict[str, object]) -> None:
    scenario = str(metadata["scenario"])
    seed = int(metadata["seed"])
    actor = int(metadata["actor"])
    deadline = int(metadata["deadline_minutes"])
    if metadata["max_commands"] != 64:
        raise ValueError(f"{source} does not use the required 64-command cap")
    shutil.copytree(source, destination)
    task_file = destination / "task.toml"
    task_source = task_file.read_text()
    values = {
        "AINCRAD_SCENARIO": scenario,
        "AINCRAD_SEED": str(seed),
        "AINCRAD_ACTOR": str(actor),
        "AINCRAD_DEADLINE_MINUTES": str(deadline),
        "AINCRAD_RELEASE_ID": assets.release_id,
    }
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

    checkpoint_output = assets.output / "checkpoints"
    subprocess.run([
        str(assets.fixture_checker),
        "emit",
        "--release",
        str(assets.release),
        "--output",
        str(checkpoint_output),
        "--scenario",
        scenario,
        "--seed",
        str(seed),
        "--actor",
        str(actor),
    ], check=True)
    checkpoint = checkpoint_output / f"{scenario}.checkpoint"
    if not checkpoint.is_file():
        raise FileNotFoundError(checkpoint)

    environment = destination / "environment"
    artifacts = environment / "artifacts"
    artifacts.mkdir()
    shutil.copy2(assets.bun, artifacts / "bun")
    shutil.copy2(assets.worldlab, artifacts / "worldlab")
    shutil.copy2(checkpoint, artifacts / "checkpoint.bin")
    copy_sdk(assets.sdk, artifacts / "sdk")
    shutil.copytree(assets.release, artifacts / "release")
    tests = destination / "tests" / "aincrad-fixtures"
    shutil.copy2(assets.fixture_checker, tests)
    tests.chmod(0o755)


def main() -> int:
    options = arguments()
    options.tasks = options.tasks.resolve(strict=True)
    options.sdk = options.sdk.resolve(strict=True)
    options.release = options.release.resolve(strict=True)
    options.worldlab = options.worldlab.resolve(strict=True)
    options.bun = options.bun.resolve(strict=True)
    options.fixture_checker = options.fixture_checker.resolve(strict=True)
    options.reference = options.reference.resolve(strict=True)
    options.work_root = options.work_root.resolve(strict=True)
    options.output = options.output.resolve()
    if not options.output.is_relative_to(options.work_root):
        raise ValueError("staging output must remain under the repository .work directory")
    task_sources = sorted(path for path in options.tasks.iterdir() if path.is_dir())
    if len(task_sources) != 5:
        raise ValueError(f"expected five task directories, found {len(task_sources)}")
    tasks_output = options.output / "harbor" / "tasks"
    if tasks_output.exists():
        shutil.rmtree(tasks_output)
    tasks_output.mkdir(parents=True)
    checkpoint_output = options.output / "checkpoints"
    if checkpoint_output.exists():
        shutil.rmtree(checkpoint_output)
    for source in task_sources:
        with (source / "task.toml").open("rb") as task_file:
            config = tomllib.load(task_file)
        metadata = config.get("metadata", {}).get("aincrad", {})
        if source.name != metadata.get("scenario"):
            raise ValueError(f"scenario metadata differs from task directory {source}")
        stage_task(source, tasks_output / source.name, options, metadata)
    print(tasks_output)
    print(checkpoint_output)
    return 0


if __name__ == "__main__":
    sys.exit(main())

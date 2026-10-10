# aincrad2 — developer porcelain. Anything with real logic lives in `cargo xtask`.
# `make help` lists targets.

SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := history
MAKEFLAGS += --no-print-directory

SEED ?= 1
DAYS ?= 90
RELEASE_OUT ?= dist/local.a2

.PHONY: help setup check lint lint-floats lint-banned test \
        content battle-content battle-check battle-dashboard determinism release run history probe exercise ci clean clean-runs

help: ## List targets
	@grep -hE '^[a-z0-9-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN{FS=":.*## "}{printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

# ── setup ─────────────────────────────────────────────────────────────────────
setup: ## Install the pinned Rust toolchain
	rustup show active-toolchain   # installs the toolchain pinned in rust-toolchain.toml

# ── quality ───────────────────────────────────────────────────────────────────
check: lint ## Everything static: the determinism bans

lint: lint-floats lint-banned ## The determinism bans

lint-floats: ## No f32/f64 tokens in the deterministic crates
	cargo xtask lint-floats

lint-banned: ## No hash-ordered collections, wall clock, unkeyed randomness or free threads in the deterministic crates
	cargo xtask lint-banned

test: ## Rust unit/property tests
	cargo test --profile iteration-test --workspace --all-features

probe: ## Fast three-seed, 60-day campaign smoke
	cargo build --profile iteration -p a2-worldlab
	@mkdir -p batches
	@probe_dir=$$(mktemp -d batches/probe.XXXXXX); \
		rmdir "$$probe_dir"; \
		probe_source=$$(mktemp -d batches/probe-source.XXXXXX); \
		cp -R content "$$probe_source/content"; \
		cp target/iteration/worldlab "$$probe_source/worldlab"; \
		status=0; \
		"$$probe_source/worldlab" probe --content "$$probe_source/content" -o "$$probe_dir" || status=$$?; \
		if test -d "$$probe_dir"; then mv "$$probe_source/content" "$$probe_source/worldlab" "$$probe_dir/"; rmdir "$$probe_source"; fi; \
		exit $$status

exercise: ## Three-seed campaign gate: named counters and the performance budget
	cargo build --profile iteration -p a2-worldlab
	@mkdir -p batches
	@exercise_dir=$$(mktemp -d batches/exercise.XXXXXX); \
		rmdir "$$exercise_dir"; \
		exercise_binary=$$(mktemp batches/exercise-worldlab.XXXXXX); \
		cp target/iteration/worldlab "$$exercise_binary"; chmod +x "$$exercise_binary"; \
		status=0; "$$exercise_binary" exercise -o "$$exercise_dir" || status=$$?; \
		if test -d "$$exercise_dir"; then mv "$$exercise_binary" "$$exercise_dir/worldlab"; else rm "$$exercise_binary"; fi; \
		exit $$status

# ── builds ────────────────────────────────────────────────────────────────────
release: ## Freeze all six packs into an immutable artifact (RELEASE_OUT=dir, PLAYERS=n, FLOORS=n)
	cargo build --profile iteration -p a2-cardinal
	target/iteration/a2-cardinal release build content --out "$(RELEASE_OUT)" $(if $(PLAYERS),--players $(PLAYERS),) $(if $(FLOORS),--floors $(FLOORS),)

content: battle-content ## Compile the world pack and the battle packs from content/ into target/content/
	cargo run --quiet --release -p a2-cardinal -- build content -o target/content/world.pack

battle-content: ## Compile the battle and narration packs from content/ and the battle scenarios into target/content/
	cargo run --quiet --release -p a2-cardinal -- build-battle content -o target/content/battle.pack
	cargo run --quiet --release -p a2-cardinal -- build-battle-text content \
		--battle-pack target/content/battle.pack -o target/content/battle-text.pack
	cargo run --quiet --release -p a2-cardinal -- build-battle content --with tests/battle/content -o target/content/battle-test.pack
	cargo run --quiet --release -p a2-cardinal -- build-scenarios tests/battle/scenarios \
		--battle-pack target/content/battle-test.pack -o target/content/scenarios.pack

battle-dashboard: ## battlelab tournament: who beats whom, as runs/battle-review/dashboard.html
	cargo run --quiet --release -p a2-battlelab -- tournament --dashboard runs/battle-review/dashboard.html

battle-check: ## battlelab check: the battle system's health suites (FULL=1 adds the heavy sweeps)
	cargo run --quiet --release -p a2-battlelab -- check $(if $(FULL),--full,)
	cargo run --quiet --release -p a2-battlelab -- check --docs

# ── determinism ───────────────────────────────────────────────────────────────
determinism: ## Determinism seeds and battle scenarios: two separate runs must produce identical hashes
	cargo xtask determinism

# ── running ───────────────────────────────────────────────────────────────────
run: ## Write campaign history (RELEASE=dir or source exercise; SEED=n, DAYS=n; default 90 days)
	cargo build --profile iteration -p a2-worldlab
	@mkdir -p runs
	@set -eu; run_dir=$$(mktemp -d runs/run.XXXXXX); \
		rmdir "$$run_dir"; \
		run_source=$$(mktemp -d runs/run-source.XXXXXX); \
		cp target/iteration/worldlab "$$run_source/worldlab"; \
		"$$run_source/worldlab" world $(if $(RELEASE),--release "$(RELEASE)",--profile exercise --content content) --progress --seed $(SEED) --day-cap $(DAYS) $(if $(PLAYERS),--players $(PLAYERS),) $(if $(FLOORS),--floors $(FLOORS),) -o "$$run_dir"; \
		code=$$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["code"])' "$$run_dir/meta.json"); \
		mkdir -p runs/programs; \
		if test -f "runs/programs/$$code"; then cmp "$$run_source/worldlab" "runs/programs/$$code"; rm "$$run_source/worldlab"; else mv "$$run_source/worldlab" "runs/programs/$$code"; fi; \
		printf '../programs/%s\n' "$$code" > "$$run_dir/program.txt"; \
		rmdir "$$run_source"; \
		printf 'Open %s/history.html in your browser.\n' "$$run_dir"

# Deliberately no `cargo build` here: cargo tracks the files the report embeds, so a
# build would recompile on every style or template edit, which is what this avoids.
history: ## Re-render the newest run (or RUN=dir) from the report's files on disk, with no rebuild
	@set -eu; \
		bin=target/iteration/worldlab; \
		test -x "$$bin" || { echo "no $$bin: run 'make run' once first" >&2; exit 1; }; \
		run_dir="$(RUN)"; \
		if test -z "$$run_dir"; then run_dir=$$(ls -dt runs/run.*/ 2>/dev/null | head -n 1); fi; \
		test -n "$$run_dir" || { echo "no runs/run.*: run 'make run' once first" >&2; exit 1; }; \
		A2_WORKERS=$${A2_WORKERS:-$$(sysctl -n hw.ncpu 2>/dev/null || nproc)} "$$bin" history "$$run_dir" --assets crates/worldlab/src/report; \
		srv "$$run_dir/history.html"

# ── CI ────────────────────────────────────────────────────────────────────────
ci: ## Everything a change must pass: the determinism bans, tests, determinism, the battle suites
	cargo xtask ci $(if $(FULL),--full,)

clean: clean-runs ## Remove build outputs
	cargo clean

clean-runs: ## Remove generated simulation runs and batches
	rm -rf runs batches

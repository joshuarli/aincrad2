# aincrad2 — developer porcelain. Logic lives in `cargo xtask` or its owning script.
# `make help` lists targets.

SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help
MAKEFLAGS += --no-print-directory

SEED ?= 1
DAYS ?= 90
RELEASE_OUT ?= dist/local.a2
BENCH_ARGS ?=

# A static musl target requires Cargo to build proc macros separately for the host.
ifneq ($(filter check lint lint-floats lint-banned quick test ci determinism probe exercise release content battle-content battle-check run history,$(MAKECMDGOALS)),)
MUSL_HOST := $(shell rustc -vV | awk '/^host: .*linux-musl$$/{print $$2}')
ifneq ($(MUSL_HOST),)
export CARGO_BUILD_TARGET ?= $(MUSL_HOST)
endif
endif
ITERATION_BIN = $(or $(CARGO_TARGET_DIR),target)$(if $(CARGO_BUILD_TARGET),/$(CARGO_BUILD_TARGET))/iteration

.PHONY: help setup aincradbench-setup gateway-release check lint lint-floats lint-banned test quick \
        content battle-content battle-check determinism release run history probe exercise refs ci clean clean-runs clean-incremental \
        mvp-release mvp-setup mvp-dev mvp-smoke mvp-reset mvp-roster mvp-scene mvp-client mvp-client-build \
        mvp-claim mvp-join mvp-restart mvp-two-client mvp-shots mvp-purchase
.PHONY: bench bench-list bench-check bench-plan bench-edit

help: ## List targets
	@grep -hE '^[a-z0-9-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN{FS=":.*## "}{printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

# ── setup ─────────────────────────────────────────────────────────────────────
setup: ## Install system packages, rustup, the pinned Rust toolchain and locked crates
	scripts/setup-dev

aincradbench-setup: ## Build and provision the local Harbor benchmark environment
	@tools/sdk-server/aincradbench-setup.sh

gateway-release: ## Build the release gateway within its binary size limit
	@tools/sdk-server/build-gateway-release.sh

# Bounded native screens. D255 authorizes explicitly selected campaign workloads;
# the default is the small smoke, never the full ascent or all tests.
bench-list: ## List benchmark workloads, tiers, estimated costs and requirements
	python3 -B experiments/bench.py list

bench-plan: ## Print selected commands without writing or running (BENCH_ARGS=...)
	python3 -B experiments/bench.py plan $(BENCH_ARGS)

bench-check: ## Check only the selected frozen inputs and cloud capacity (BENCH_ARGS=...)
	python3 -B experiments/bench.py check $(BENCH_ARGS)

bench: ## Run selected paired screens, retaining per-seed results (BENCH_ARGS=...)
	python3 -B experiments/bench.py run $(BENCH_ARGS)

bench-edit: ## Check benchmark selection, evidence, interruption and resume contracts
	python3 -B -m unittest discover -s experiments -p test_bench.py

# ── quality ───────────────────────────────────────────────────────────────────
check: lint ## Everything static: the determinism bans

lint: lint-floats lint-banned ## The determinism bans

lint-floats: ## No f32/f64 tokens in the deterministic crates
	cargo xtask lint-floats

lint-banned: ## No hash-ordered collections, wall clock, unkeyed randomness or free threads in the deterministic crates
	cargo xtask lint-banned

test: ## Rust unit/property tests
	cargo test --profile iteration-test --workspace --all-features

# The commonest breakage in about two minutes: every test target compiles, then the compilers,
# the base crates, the narration and the quicker part of analysis and worldlab run. It is a
# subset of `make test`, never a replacement: the crates left out (the simulation and its
# agents are long to build and to run; release and battlelab are covered by `make ci`) are
# named here, and the tests skipped inside the crates that remain are listed, with the
# reason, in tools/slow-tests.txt. The exclusions are chosen so cargo resolves the same
# features as `make test`; a different set would rebuild every dependency in turn.
QUICK_EXCLUDE := a2-sim a2-agent a2-runtime a2-release a2-battlelab a2-allocation-audit xtask

quick: ## About two minutes: check all tests compile, run the core crates minus tools/slow-tests.txt
	cargo check --workspace --all-features --tests
	cargo test --profile iteration-test --workspace --all-features $(addprefix --exclude ,$(QUICK_EXCLUDE)) -- \
		$$(sed -e 's/[#].*//' -e '/^[[:space:]]*$$/d' tools/slow-tests.txt | awk '{print "--skip " $$1}')

probe: ## Fast three-seed, 60-day campaign smoke
	cargo build --profile iteration -p a2-worldlab
	@mkdir -p batches
	@probe_dir=$$(mktemp -d batches/probe.XXXXXX); \
		rmdir "$$probe_dir"; \
		probe_source=$$(mktemp -d batches/probe-source.XXXXXX); \
		cp -R content "$$probe_source/content"; \
		cp "$(ITERATION_BIN)/worldlab" "$$probe_source/worldlab"; \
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
		cp "$(ITERATION_BIN)/worldlab" "$$exercise_binary"; chmod +x "$$exercise_binary"; \
		status=0; "$$exercise_binary" exercise -o "$$exercise_dir" || status=$$?; \
		if test -d "$$exercise_dir"; then mv "$$exercise_binary" "$$exercise_dir/worldlab"; else rm "$$exercise_binary"; fi; \
		exit $$status

refs: ## Reference runs for lanes (seeds 1, 3, 5): runs/refN/{r1,r3,r5} and the program that made them (REF=N)
	scripts/refs.sh $(REF)

# ── builds ────────────────────────────────────────────────────────────────────
release: ## Freeze all six packs into an immutable artifact (RELEASE_OUT=dir, PLAYERS=n, FLOORS=n)
	cargo build --profile iteration -p a2-cardinal
	"$(ITERATION_BIN)/a2-cardinal" release build content --out "$(RELEASE_OUT)" $(if $(PLAYERS),--players $(PLAYERS),) $(if $(FLOORS),--floors $(FLOORS),)

# ── Tolbana MVP ───────────────────────────────────────────────────────────────
mvp-release: ## Freeze the 20-person Tolbana MVP release under target/mvp/releases/
	@scripts/mvp/realm.sh release

mvp-setup: ## Initialize the isolated PostgreSQL realm and claim Kirito
	@scripts/mvp/realm.sh setup

mvp-dev: ## Start the MVP server and gateway (the client follows with make mvp-client)
	@scripts/mvp/realm.sh dev

mvp-scene: ## Export the current release's compiled scene catalog for the client
	@scripts/mvp/realm.sh scene

mvp-client: ## Export the scene catalog and run the Vite client on 127.0.0.1:5173
	@scripts/mvp/client.sh dev

mvp-client-build: ## Build the static Tolbana client
	@scripts/mvp/client.sh build

mvp-smoke: ## Prove the 20-person realm, the gateway observation and checkpoint recovery
	@scripts/mvp/realm.sh smoke

mvp-claim: ## Claim a second local profile (PROFILE=... ACTOR=...)
	@scripts/mvp/realm.sh claim "$(PROFILE)" "$(ACTOR)"

mvp-join: ## Admit a second local profile as a new actor (PROFILE=...)
	@scripts/mvp/realm.sh join "$(PROFILE)"

mvp-restart: ## Recover the running writer through the supported restart path
	@scripts/mvp/realm.sh restart

mvp-two-client: ## Two browsers on one realm (needs mvp-dev and mvp-client running)
	@npm --prefix client run test:two-client

mvp-shots: ## Capture the M8 town, walk and NPC screenshots
	@npm --prefix client run test:shots

mvp-purchase: ## Apply a real vendor purchase and capture it after a refresh (can wait)
	@npm --prefix client run test:purchase

mvp-reset: ## Remove only the Tolbana MVP realm, its database and its state
	@scripts/mvp/realm.sh reset

mvp-roster: ## Print the committed MVP roster and activity
	@scripts/mvp/realm.sh roster

content: battle-content ## Compile the world pack and the battle packs from content/ into target/content/
	cargo run --quiet --release -p a2-cardinal -- build content -o target/content/world.pack

battle-content: ## Compile the battle and narration packs from content/ and the battle scenarios into target/content/
	cargo run --quiet --release -p a2-cardinal -- build-battle content -o target/content/battle.pack
	cargo run --quiet --release -p a2-cardinal -- build-battle-text content \
		--battle-pack target/content/battle.pack -o target/content/battle-text.pack
	cargo run --quiet --release -p a2-cardinal -- build-battle content --with tests/battle/content -o target/content/battle-test.pack
	cargo run --quiet --release -p a2-cardinal -- build-scenarios tests/battle/scenarios \
		--battle-pack target/content/battle-test.pack -o target/content/scenarios.pack

battle-check: ## battlelab check: the battle system's health suites (FULL=1 adds the heavy sweeps)
	cargo run --quiet --release -p a2-battlelab -- check $(if $(FULL),--full,)
	cargo run --quiet --release -p a2-battlelab -- check --docs

# ── determinism ───────────────────────────────────────────────────────────────
determinism: ## Determinism seeds and battle scenarios: two separate runs must produce identical hashes
	cargo xtask determinism

# ── running ───────────────────────────────────────────────────────────────────
# Always an allocation-audit build: the simulation's phase clocks are written when the run ends and
# the whole process is sampled (scripts/sample-run.sh), so every run says what to optimize.
# Both land in the run directory as profile-phases.txt and profile-samples.txt. The clocks
# carry instrumentation cost, so read shares, not release speed.
run: ## Write campaign history and a profile (RELEASE=dir or source exercise; SEED=n, DAYS=n; default 90 days)
	cargo build --profile iteration -p a2-worldlab --features allocation-audit
	@mkdir -p runs
	@set -eu; run_dir=$$(mktemp -d runs/run.XXXXXX); \
		rmdir "$$run_dir"; \
		run_source=$$(mktemp -d runs/run-source.XXXXXX); \
		cp "$(ITERATION_BIN)/worldlab" "$$run_source/worldlab"; \
		scripts/sample-run.sh "$$run_source/samples.txt" "$$run_source/worldlab" world $(if $(RELEASE),--release "$(RELEASE)",--profile exercise --content content) --progress --no-history --seed $(SEED) --day-cap $(DAYS) $(if $(PLAYERS),--players $(PLAYERS),) $(if $(FLOORS),--floors $(FLOORS),) -o "$$run_dir"; \
		"$$run_source/worldlab" history "$$run_dir" --no-decisions >/dev/null; \
		if test -f "$$run_source/samples.txt"; then mv "$$run_source/samples.txt" "$$run_dir/profile-samples.txt"; fi; \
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
		bin="$(ITERATION_BIN)/worldlab"; \
		test -x "$$bin" || { echo "no $$bin: run 'make run' once first" >&2; exit 1; }; \
		run_dir="$(RUN)"; \
		if test -z "$$run_dir"; then run_dir=$$(ls -dt runs/run.*/ 2>/dev/null | head -n 1); fi; \
		test -n "$$run_dir" || { echo "no runs/run.*: run 'make run' once first" >&2; exit 1; }; \
		A2_WORKERS=$${A2_WORKERS:-$$(sysctl -n hw.ncpu 2>/dev/null || nproc)} "$$bin" history "$$run_dir" --assets crates/worldlab/src/report; \
		srv "$$run_dir/history.html"

# ── CI ────────────────────────────────────────────────────────────────────────
ci: ## Everything a change must pass: the determinism bans, tests, determinism, the battle suites
	cargo xtask ci $(if $(FULL),--full,)

clean: ## Remove this checkout's Cargo build outputs
	@if test -L ./target || { test -e ./target && ! test -d ./target; }; then \
	  printf '%s\n' 'make clean: ./target must be a local build directory' >&2; exit 1; \
	fi
	rm -rf -- ./target

clean-runs: ## Remove generated simulation runs and batches
	rm -rf runs batches

# Incremental caches are rebuilt by the next edit and are a large share of a worktree's target
# directory. Binaries and the current builds stay, so nothing needs a full rebuild. Builds an
# edit has made stale are only dropped by `cargo clean --profile iteration-test`.
clean-incremental: ## Reclaim worktree disk: drop incremental caches and timing reports (keeps builds and binaries)
	rm -rf target/*/incremental target/*/incremental.kache-auto target/cargo-timings
	@du -sh target 2>/dev/null || true

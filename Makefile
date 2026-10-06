# aincrad2 — developer porcelain. Anything with real logic lives in `cargo xtask`.
# `make help` lists targets.

SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help
MAKEFLAGS += --no-print-directory

SEED ?= 1

.PHONY: help setup check lint lint-floats lint-banned test \
        content battle-content battle-check battle-dashboard determinism run probe mvp ci clean clean-runs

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

probe: ## Fast three-seed population diagnostic; full acceptance checks remain required
	cargo build --profile iteration -p a2-worldlab
	@mkdir -p batches
	@probe_dir=$$(mktemp -d batches/probe.XXXXXX); \
		rmdir "$$probe_dir"; \
		probe_source=$$(mktemp -d batches/probe-source.XXXXXX); \
		cp -R content "$$probe_source/content"; \
		cp target/iteration/worldlab "$$probe_source/worldlab"; \
		status=0; \
		"$$probe_source/worldlab" batch --content "$$probe_source/content" --seeds 1,2,42 --day-cap 60 -o "$$probe_dir" || status=$$?; \
		if test -d "$$probe_dir"; then mv "$$probe_source/content" "$$probe_source/worldlab" "$$probe_dir/"; rmdir "$$probe_source"; fi; \
		python3 experiments/acceptance.py --batch "$$probe_dir" --reference-run "$$probe_dir/s1" || status=$$?; \
		exit $$status

# ── builds ────────────────────────────────────────────────────────────────────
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
run: ## worldlab run (SEED=n)
	cargo run --quiet --release -p a2-worldlab -- run --seed $(SEED) --content content

mvp: ## Simulate the built floors and write their offline HTML history (SEED=n)
	cargo build --profile iteration -p a2-worldlab
	@mkdir -p runs
	@set -eu; mvp_dir=$$(mktemp -d runs/mvp.XXXXXX); \
		rmdir "$$mvp_dir"; \
		mvp_source=$$(mktemp -d runs/mvp-source.XXXXXX); \
		cp target/iteration/worldlab "$$mvp_source/worldlab"; \
		"$$mvp_source/worldlab" mvp --seed $(SEED) --content content -o "$$mvp_dir"; \
		mv "$$mvp_source/worldlab" "$$mvp_dir/worldlab"; \
		rmdir "$$mvp_source"; \
		printf 'Open %s/history.html in your browser.\n' "$$mvp_dir"

# ── CI ────────────────────────────────────────────────────────────────────────
ci: check test determinism battle-check ## Everything a change must pass: the determinism bans, tests, determinism, the battle suites

clean: clean-runs ## Remove build outputs
	cargo clean

clean-runs: ## Remove generated simulation runs and batches
	rm -rf runs batches

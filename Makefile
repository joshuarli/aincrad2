# aincrad2 — developer porcelain. Anything with real logic lives in `cargo xtask`.
# `make help` lists targets.

SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help
MAKEFLAGS += --no-print-directory

WASM_BINDGEN_VERSION := 0.2.129   # must equal the wasm-bindgen pin in Cargo.toml
SEED ?= 1

.PHONY: help setup wasm-tools check lint lint-floats typecheck test codegen \
        contracts-check content battle-content battle-check battle-dashboard battle-demo wasm-check wasm wasip1 determinism run probe mvp web ci clean

help: ## List targets
	@grep -hE '^[a-z0-9-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN{FS=":.*## "}{printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

# ── setup ─────────────────────────────────────────────────────────────────────
setup: ## Install toolchains and dependencies (rust targets, wasm-bindgen-cli, pnpm deps)
	rustup show active-toolchain   # installs the pinned toolchain + wasm targets from rust-toolchain.toml
	$(MAKE) wasm-tools
	corepack enable && pnpm install --frozen-lockfile
	@command -v deno >/dev/null || echo "note: install Deno for the TS task layer (deno task lint|typecheck|test) (https://deno.com)"
	@command -v wasmtime >/dev/null || echo "note: install wasmtime for the wasip1 determinism check (https://wasmtime.dev)"

wasm-tools: ## Install wasm-bindgen-cli at the pinned version (the single source for CI too)
	@installed=$$(wasm-bindgen --version 2>/dev/null | awk '{print $$2}'); \
	if [ "$$installed" != "$(strip $(WASM_BINDGEN_VERSION))" ]; then \
		cargo install --locked wasm-bindgen-cli --version $(strip $(WASM_BINDGEN_VERSION)); \
	fi

# ── quality ───────────────────────────────────────────────────────────────────
check: lint typecheck contracts-check ## Everything static: lints, floats, types, contract freshness

lint: lint-floats ## clippy (deny warnings) + float ban + oxlint (type-aware)
	cargo clippy --workspace --all-targets --all-features -- -D warnings
	deno task lint

lint-floats: ## No f32/f64 tokens in the deterministic crates
	cargo xtask lint-floats

typecheck: ## TypeScript typecheck of every web package
	deno task typecheck

test: ## Rust unit/property tests + vitest
	cargo test --profile iteration-test --workspace --all-features
	deno task test

# ── contracts ─────────────────────────────────────────────────────────────────
codegen: ## Regenerate TS types, JSON Schemas and projection constants from crates/protocol
	cargo xtask codegen

contracts-check: ## Fail if generated contracts are stale
	cargo xtask codegen --check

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

battle-demo: ## battlelab demo: a gallery of curated narrated fights, as runs/battle-demo/index.html
	cargo run --quiet --release -p a2-battlelab -- demo --out runs/battle-demo

battle-check: ## battlelab check: the battle system's health suites (FULL=1 adds the heavy sweeps)
	cargo run --quiet --release -p a2-battlelab -- check $(if $(FULL),--full,)
	cargo run --quiet --release -p a2-battlelab -- check --docs

wasm-check: ## The wasm-ok crates must build for the browser target
	cargo build --target wasm32-unknown-unknown \
		-p a2-base -p a2-content -p a2-protocol -p a2-sim -p a2-analysis -p a2-wasm \
		-p a2-battle -p a2-battle-text

wasm: wasm-tools ## Build the browser module into web/packages/engine/pkg
	cargo build -p a2-wasm --target wasm32-unknown-unknown --profile release-wasm
	wasm-bindgen --target web --out-dir web/packages/engine/pkg \
		target/wasm32-unknown-unknown/release-wasm/a2_wasm.wasm

wasip1: ## Build the headless runner for wasm32-wasip1
	cargo build --release -p a2-runner --target wasm32-wasip1

# ── determinism ───────────────────────────────────────────────────────────────
determinism: ## Determinism seeds and battle scenarios: native ×2 (+ wasip1 if available) must produce identical hashes
	cargo xtask determinism $(if $(REQUIRE_WASM),--require-wasm,)

# ── running ───────────────────────────────────────────────────────────────────
run: ## worldlab run (SEED=n)
	cargo run --quiet --release -p a2-worldlab -- run --seed $(SEED) --content content

mvp: ## Simulate one world and write its offline HTML history (SEED=n)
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

web: wasm ## Dev server for the observer app (Phase 1)
	@test -d web/apps/observer || { echo "web/apps/observer arrives in Phase 1"; exit 1; }
	pnpm --filter observer dev

# ── CI ────────────────────────────────────────────────────────────────────────
ci: check test wasm-check wasm ## Everything CI runs, locally (needs wasm targets + wasmtime)
	$(MAKE) determinism REQUIRE_WASM=1

clean: ## Remove build outputs
	cargo clean
	rm -rf web/packages/engine/pkg runs batches

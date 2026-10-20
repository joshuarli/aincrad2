# aincrad2 — developer porcelain. Anything with real logic lives in `cargo xtask`.
# `make help` lists targets.

SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := history
MAKEFLAGS += --no-print-directory

SEED ?= 1
DAYS ?= 90
RELEASE_OUT ?= dist/local.a2

.PHONY: help setup aincradbench-setup gateway-release check lint lint-floats lint-banned test quick \
        content battle-content battle-check battle-dashboard determinism release run history probe exercise refs ci clean clean-runs clean-incremental \
        verification-check verification-negative verification-smoke verification-release-corpus verification-registers \
        verification-full verification-drills verification-release verification-reproduce

help: ## List targets
	@grep -hE '^[a-z0-9-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN{FS=":.*## "}{printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

# ── setup ─────────────────────────────────────────────────────────────────────
setup: ## Install the pinned Rust toolchain
	rustup show active-toolchain   # installs the toolchain pinned in rust-toolchain.toml

aincradbench-setup: ## Build and provision the local Harbor benchmark environment
	@tools/sdk-server/aincradbench-setup.sh

gateway-release: ## Build the release gateway within its binary size limit
	@tools/sdk-server/build-gateway-release.sh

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

refs: ## Reference runs for lanes (seeds 1, 3, 5): runs/refN/{r1,r3,r5} and the program that made them (REF=N)
	scripts/refs.sh $(REF)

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
		cp target/iteration/worldlab "$$run_source/worldlab"; \
		scripts/sample-run.sh "$$run_source/samples.txt" "$$run_source/worldlab" world $(if $(RELEASE),--release "$(RELEASE)",--profile exercise --content content) --progress --seed $(SEED) --day-cap $(DAYS) $(if $(PLAYERS),--players $(PLAYERS),) $(if $(FLOORS),--floors $(FLOORS),) -o "$$run_dir"; \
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

# Incremental caches are rebuilt by the next edit and are a large share of a worktree's target
# directory. Binaries and the current builds stay, so nothing needs a full rebuild. Builds an
# edit has made stale are only dropped by `cargo clean --profile iteration-test`.
clean-incremental: ## Reclaim worktree disk: drop incremental caches and timing reports (keeps builds and binaries)
	rm -rf target/*/incremental target/*/incremental.kache-auto target/cargo-timings
	@du -sh target 2>/dev/null || true

# ── verification layer ────────────────────────────────────────────────────────
# Development-only: nothing here is part of `make ci` or of the shipped build. The Lean
# package is core-Lean only and the adapter is its own Cargo workspace.
VERIF_LEAN := verification/lean
VERIF_ADAPTER := verification/adapter/Cargo.toml
VERIF_BIN := verification/adapter/target/verif/a2-verification
VERIF_ORACLE := $(VERIF_LEAN)/.lake/build/bin/oracle
VERIF_PRIMARY_ROOT := $(shell git -C "$(CURDIR)" rev-parse --path-format=absolute --git-common-dir | sed 's@/\.git$$@@')
VERIF_TMP := $(VERIF_PRIMARY_ROOT)/.work/tmp
VERIF_EVIDENCE ?= $(if $(A2_EVIDENCE),$(A2_EVIDENCE),$(VERIF_PRIMARY_ROOT)/.work/evidence)
VERIF_ENV := PATH="$(HOME)/.cargo/bin:$(PATH)" RUSTC_WRAPPER="$(HOME)/.cargo/bin/kache" TMPDIR="$(VERIF_TMP)" A2_EVIDENCE="$(VERIF_EVIDENCE)" CARGO_BUILD_JOBS=2
PROFILE ?= reference-v1

verification-check: ## Lean proofs: build, axiom and statement audit, kernel replay of the registered modules
	@set -eu; \
		cd $(VERIF_LEAN); \
		lake build; \
		lake env lean CodexReaderTests.lean; \
		lake env lean TellingReaderTests.lean; \
		lake env lean StoryReaderTests.lean; \
		lake env lean NarrationReaderTests.lean; \
		lake env lean WorldPackReaderTests.lean; \
		lake env lean BattlePackReaderTests.lean; \
		lake env lean PackBodiesTests.lean; \
		lake env lean ReleaseReaderTests.lean; \
		lake exe audit --registry ../contracts/registry --closure-of Aincrad; \
		lp=$$(lake env printenv LEAN_PATH); \
		LEAN_PATH="$$lp" timeout 600 leanchecker --fresh Aincrad </dev/null; \
		echo "leanchecker --fresh: Aincrad and every module it imports replayed"

# Every fixture lives outside the accepted closure and must be refused by its own gate and
# by no other reason: the target fails on an accepted fixture and on a rejection whose
# code or detail is not the one recorded in negative/expect.
verification-negative: ## Fixtures that every gate must refuse, each for its intended reason
	@set -eu; \
		cargo build --quiet --manifest-path $(VERIF_ADAPTER) --profile verif; \
		cd $(VERIF_LEAN); \
		lake build --quiet Aincrad Negative oracle; \
		bad=0; n=0; \
		while read -r id reg code need extra; do \
			case "$$id" in ''|'#'*) continue;; esac; \
			n=$$((n + 1)); rc=0; \
			out=$$(lake exe audit --registry negative/$$reg $$extra 2>&1) || rc=$$?; \
			total=$$(printf '%s\n' "$$out" | grep -c '^REJECT ' || true); \
			wanted=$$(printf '%s\n' "$$out" | grep -c "^REJECT $$code .*$$need" || true); \
			if [ "$$rc" -eq 1 ] && [ "$$total" -ge 1 ] && [ "$$wanted" -eq "$$total" ]; then \
				echo "refused  $$id ($$code)"; \
			else \
				echo "WRONG    $$id: exit $$rc, expected only 'REJECT $$code ... $$need'"; \
				printf '%s\n' "$$out" | sed 's/^/         /'; bad=1; \
			fi; \
		done < negative/expect; \
		cd ../..; \
		$(VERIF_BIN) fixtures --oracle $(VERIF_ORACLE) || bad=1; \
		if [ "$$bad" -ne 0 ]; then echo "verification-negative: FAILED" >&2; exit 1; fi; \
		echo "verification-negative: $$n proof fixtures and the wire fixtures refused for their intended reasons"

verification-smoke: ## Vertical slice: wire fixtures, Lean oracle against the real helpers, the floor-to-truncation mutation, evidence record, synthetic-counter trace and transition cases
	@set -eu; \
		cargo build --quiet --manifest-path $(VERIF_ADAPTER) --profile verif; \
		(cd $(VERIF_LEAN) && lake build --quiet oracle); \
		$(VERIF_BIN) smoke --oracle $(VERIF_ORACLE); \
		$(VERIF_BIN) conform --oracle $(VERIF_ORACLE) --cases verification/corpus/hand-authored/synthetic-counter.trace.jsonl --mode trace --workers 4; \
		$(VERIF_BIN) conform --oracle $(VERIF_ORACLE) --cases verification/corpus/hand-authored/synthetic-counter.transition.jsonl --mode transition; \
		$(VERIF_BIN) recipe --oracle $(VERIF_ORACLE) --recipe verification/corpus/generated/synthetic-counter-depth3.json --workers 4; \
		$(VERIF_BIN) conform --oracle $(VERIF_ORACLE) --cases verification/corpus/battle/anatomy.trace.jsonl --mode trace --workers 4; \
		$(VERIF_BIN) conform --oracle $(VERIF_ORACLE) --cases verification/corpus/battle/anatomy.transition.jsonl --mode transition; \
		$(VERIF_BIN) conform --oracle $(VERIF_ORACLE) --cases verification/corpus/battle/fight.trace.jsonl --mode trace --workers 4; \
		$(VERIF_BIN) conform --oracle $(VERIF_ORACLE) --cases verification/corpus/battle/fight.transition.jsonl --mode transition; \
		$(VERIF_BIN) compare --oracle $(VERIF_ORACLE) --cases verification/corpus/hand-authored/release-decode-budget.jsonl
	@for set in literal scenarios; do $(VERIF_BIN) conform --oracle $(VERIF_ORACLE) --cases verification/corpus/world/$$set.jsonl --mode trace --workers 4 || exit 1; done
verification-release-corpus: ## Release corpus: derive the recipes from the built release (A2_CARDINAL builds it under .work/evidence when absent) and check production and the independent reader
	@set -eu; \
		cargo build --quiet --manifest-path $(VERIF_ADAPTER) --profile verif; \
		(cd $(VERIF_LEAN) && lake build --quiet oracle); \
		$(VERIF_BIN) release-corpus --oracle $(VERIF_ORACLE)

verification-registers: ## Check contracts, extraction coverage, required matrix rows and mutation evidence
	@set -eu; \
		cargo build --quiet --manifest-path $(VERIF_ADAPTER) --profile verif; \
		for check in contracts coverage matrix mutations; do $(VERIF_BIN) $$check check; done

# Qualification and subject workflows are explicit gates. The adapter aggregates every
# requested result and reports nonpassing rows instead of short-circuiting after the first.
verification-full: ## Run the complete reference profile and report every evidence class
	@set -eu; \
		test "$(PROFILE)" = reference-v1 || { echo "unsupported PROFILE=$(PROFILE)" >&2; exit 2; }; \
		$(VERIF_ENV) cargo build --quiet --manifest-path $(VERIF_ADAPTER) --profile verif --bin a2-verification; \
		$(VERIF_ENV) $(VERIF_BIN) workflow full --root "$(CURDIR)" --oracle "$(CURDIR)/$(VERIF_ORACLE)" --evidence "$(VERIF_EVIDENCE)" --profile "$(PROFILE)"

verification-drills: ## Run actual server recovery drills against a disposable PostgreSQL 18
	@set -eu; \
		$(VERIF_ENV) cargo build --profile iteration --package a2-server --package a2-cardinal; \
		$(VERIF_ENV) cargo build --quiet --manifest-path $(VERIF_ADAPTER) --profile verif --bin a2-verification --bin a2-verification-drills; \
		$(VERIF_ENV) $(VERIF_BIN) workflow drills --root "$(CURDIR)"

verification-release: ## Build and evaluate a dossier (RELEASE=dir ENGINE=worldlab PROFILE=reference-v1 EVIDENCE=new-dir NOMINATION=request-v5.json)
	@set -eu; \
		test -n "$(RELEASE)" || { echo "verification-release requires RELEASE" >&2; exit 2; }; \
		test -n "$(ENGINE)" || { echo "verification-release requires ENGINE" >&2; exit 2; }; \
		test -n "$(EVIDENCE)" || { echo "verification-release requires EVIDENCE" >&2; exit 2; }; \
		test -n "$(NOMINATION)" || { echo "verification-release requires NOMINATION (a dossier /5 request)" >&2; exit 2; }; \
		test "$(PROFILE)" = reference-v1 || { echo "unsupported PROFILE=$(PROFILE)" >&2; exit 2; }; \
		$(VERIF_ENV) cargo build --quiet --manifest-path $(VERIF_ADAPTER) --profile verif --bin a2-verification; \
		$(VERIF_ENV) $(VERIF_BIN) workflow release --release "$(RELEASE)" --engine "$(ENGINE)" --profile "$(PROFILE)" --evidence "$(EVIDENCE)" --nomination "$(NOMINATION)"

verification-reproduce: ## Independently reproduce a retained dossier (EVIDENCE=dir NOMINATION=request-v5.json OUTPUT=new-dir)
	@set -eu; \
		test -n "$(EVIDENCE)" || { echo "verification-reproduce requires EVIDENCE" >&2; exit 2; }; \
		test -n "$(NOMINATION)" || { echo "verification-reproduce requires NOMINATION (an independent dossier /5 request)" >&2; exit 2; }; \
		test -n "$(OUTPUT)" || { echo "verification-reproduce requires OUTPUT (a new directory)" >&2; exit 2; }; \
		$(VERIF_ENV) cargo build --quiet --manifest-path $(VERIF_ADAPTER) --profile verif --bin a2-verification; \
		$(VERIF_ENV) $(VERIF_BIN) workflow reproduce --evidence "$(EVIDENCE)" --nomination "$(NOMINATION)" --output "$(OUTPUT)"

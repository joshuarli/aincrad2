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
ifneq ($(filter check lint lint-floats lint-banned quick mechanisms microcosm test test-shard ci determinism probe exercise release content battle-content battle-check run history refs checkpoints,$(MAKECMDGOALS)),)
MUSL_HOST := $(shell rustc -vV | awk '/^host: .*linux-musl$$/{print $$2}')
ifneq ($(MUSL_HOST),)
export CARGO_BUILD_TARGET ?= $(MUSL_HOST)
endif
endif
ITERATION_BIN = $(or $(CARGO_TARGET_DIR),target)$(if $(CARGO_BUILD_TARGET),/$(CARGO_BUILD_TARGET))/iteration

.PHONY: help setup check lint lint-floats lint-banned test test-shard quick mechanisms microcosm \
        content battle-content battle-check determinism release run history probe exercise refs checkpoints ci clean clean-runs clean-incremental
.PHONY: bench bench-list bench-check bench-plan bench-edit

help: ## List targets
	@grep -hE '^[a-z0-9-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN{FS=":.*## "}{printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

# ── setup ─────────────────────────────────────────────────────────────────────
setup: ## Install system packages, rustup, the pinned Rust toolchain and locked crates
	scripts/setup-dev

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
	cargo test --profile iteration-test --workspace --all-features --no-fail-fast

# Together the shards run what `make test` runs: `rest` is every crate the others do not name, and
# the two worldlab shards split its targets.
SIM_CRATES := a2-agent a2-analysis a2-model a2-protocol a2-runtime a2-sim
SHARD_worldlab-lib := -p a2-worldlab --lib
SHARD_worldlab-bin := -p a2-worldlab --bins --examples --test '*'
SHARD_sim := $(addprefix -p ,$(SIM_CRATES))
SHARD_rest := --workspace $(addprefix --exclude ,a2-worldlab $(SIM_CRATES))

test-shard: ## One CI share of `make test` (SHARD=worldlab-lib, worldlab-bin, sim or rest)
	$(if $(SHARD_$(SHARD)),,$(error SHARD must be worldlab-lib, worldlab-bin, sim or rest))
	cargo test --profile iteration-test $(SHARD_$(SHARD)) --all-features --no-fail-fast
	$(if $(filter worldlab-bin,$(SHARD)),cargo test --profile iteration-test -p a2-worldlab --doc --all-features --no-fail-fast)

QUICK_TESTS := \
	agent::diagnostic_tests::boss_call_vetoes_are_subjective_and_leave_the_public_decision_unchanged \
	physics_tests::restarting_from_a_snapshot_at_every_choice_preserves_the_complete_fight \
	runtime::tests::raid_fact_shapes_reject_old_keys_wrong_values_and_wrong_truth \
	tests::scheduler_order_and_generation_cancel_stale_wakes \
	tests::invalid_act_has_no_effect_and_later_acts_continue \
	tests::external_lockstep_retry_and_snapshot_replay_preserve_hash \
	play::tests::an_expedition_plays_the_same_saved_batched_or_replayed \
	combat::tests::exponential_progression_spends_each_boundary_and_preserves_total_xp \
	guild_admin_tests::guild_cohesion_membership_decisions_match_native_and_owned_observations \
	guilds::tests::purse_and_policy_verbs_enforce_authority_and_conserve_col \
	numeric_envelope_tests::numeric_envelope_wallet_sale_accepts_last_col_and_refuses_overflow \
	tests::run_options_default_and_override_together \
	tests::every_documented_example_parses_and_every_command_has_one \
	experiments::tests::paired_clear_coverage_distinguishes_missing_from_zero_and_noise \
	release_experiments::screen::tests::failed_and_interrupted_screen_keeps_the_original_denominator

quick: check ## Run focused simulation, replay and measurement tests
	CARGO_PROFILE_TEST_DEBUG=$${CARGO_PROFILE_TEST_DEBUG:-0} cargo test --locked --lib --bin worldlab \
		-p a2-agent -p a2-battle -p a2-content -p a2-runtime -p a2-sim -p a2-worldlab \
		-- --exact --format pretty $(QUICK_TESTS) | \
		awk -v tests="$(QUICK_TESTS)" '{print} $$1 == "test" && $$3 == "..." && $$4 == "ok" {passed[$$2]++} \
			END {n=split(tests, names); for (i=1; i<=n; i++) if (passed[names[i]] != 1) {print "expected one pass for " names[i]; failed=1} exit failed}'

# The standard R0 set (docs/roadmap.md, Rungs): one line a mechanism, each a world of a few people that starts where it matters.
MECHANISMS := \
	recruitment_tests::the_authored_tavern_sales_plan_offers_a_paid_fact_after_its_social_episode \
	recruitment_tests::explicit_recruitment_works_without_gossip_through_the_shared_controller_verbs \
	storylet::tests::party_recruitment_remains_available_to_a_leader_with_room \
	social::tests::raid_forms_only_from_accepted_present_attendees_after_grace \
	social::tests::raid_diagnostics_distinguish_small_calls_absent_attendees_and_a_successful_successor \
	social::tests::a_leader_tells_those_present_and_a_raider_tells_the_leader_what_the_leader_lacks \
	social::tests::exchanges_conserve_money_and_finish_exactly_once_across_amounts \
	social::tests::paid_knowledge_sales_count_transactions_not_gifts_assets_or_failed_attempts_and_reset_by_week \
	life::larder::table_tests::economy_shipped_quotes_pay_cooks_without_an_instant_resale_loop \
	life::apothecary::tests::tuning_trace_distinguishes_instant_care_and_delivered_healing \
	life::medicine::tests::a_dying_medic_finishes_treatment_before_the_condition \
	tests::synthetic_late::synthetic_late_societies \
	tests::synthetic_late::synthetic_late_reserves

mechanisms: ## R0: recruitment, raid assembly, trade, healing and a guild on floors 45 to 95, each timed
	cargo build --locked --profile iteration -p a2-cardinal
	rm -rf target/late.a2
	"$(ITERATION_BIN)/a2-cardinal" release build content --out target/late.a2 --players 48 --floors 100
	A2_RELEASE_FIXTURE="$(CURDIR)/target/late.a2" cargo test --locked --profile iteration-test --all-features --lib --bin worldlab \
		-p a2-sim -p a2-worldlab -- --exact --include-ignored --test-threads 1 -Z unstable-options --report-time $(MECHANISMS) | \
		awk -v tests="$(MECHANISMS)" '$$1 == "test" {print} $$1 == "test" && $$3 == "..." && $$4 == "ok" {passed[$$2]++} \
			END {n=split(tests, names); for (i=1; i<=n; i++) if (passed[names[i]] != 1) {print "expected one pass for " names[i]; failed=1} exit failed}'

microcosm: ## R1: the standard small society, 500 people on 10 floors for 15 days, one worker (PROFILE=reference SEED=1)
	cargo build --locked --profile iteration -p a2-worldlab
	time A2_WORKERS=1 "$(ITERATION_BIN)/worldlab" run --profile $(or $(PROFILE),reference) --players 500 --floors 10 --day-cap 15 --seed $(SEED)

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

checkpoints: ## Make and check the saved worlds experiments restart from (WORLDS="town spread front")
	scripts/checkpoints.sh $(WORLDS)

# ── builds ────────────────────────────────────────────────────────────────────
release: ## Freeze all six packs into an immutable artifact (RELEASE_OUT=dir, PLAYERS=n, FLOORS=n)
	cargo build --profile iteration -p a2-cardinal
	"$(ITERATION_BIN)/a2-cardinal" release build content --out "$(RELEASE_OUT)" $(if $(PLAYERS),--players $(PLAYERS),) $(if $(FLOORS),--floors $(FLOORS),)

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
run: ## Save the simulation and profile without HTML (RELEASE=dir or source exercise; SEED=n, DAYS=n; default 90 days)
	cargo build --profile iteration -p a2-worldlab --features allocation-audit
	@mkdir -p runs
	@set -eu; run_dir=$$(mktemp -d runs/run.XXXXXX); \
		rmdir "$$run_dir"; \
		run_source=$$(mktemp -d runs/run-source.XXXXXX); \
		cp "$(ITERATION_BIN)/worldlab" "$$run_source/worldlab"; \
		scripts/sample-run.sh "$$run_source/samples.txt" "$$run_source/worldlab" world $(if $(RELEASE),--release "$(RELEASE)",--profile exercise --content content) --progress --no-history --seed $(SEED) --day-cap $(DAYS) $(if $(PLAYERS),--players $(PLAYERS),) $(if $(FLOORS),--floors $(FLOORS),) -o "$$run_dir"; \
		if test -f "$$run_source/samples.txt"; then mv "$$run_source/samples.txt" "$$run_dir/profile-samples.txt"; fi; \
		code=$$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["code"])' "$$run_dir/meta.json"); \
		mkdir -p runs/programs; \
		if test -f "runs/programs/$$code"; then cmp "$$run_source/worldlab" "runs/programs/$$code"; rm "$$run_source/worldlab"; else mv "$$run_source/worldlab" "runs/programs/$$code"; fi; \
		printf '../programs/%s\n' "$$code" > "$$run_dir/program.txt"; \
		rmdir "$$run_source"; \
		printf '%s\n' "$$run_dir"

history: ## Build the optional renderer and serve the newest run (or RUN=dir)
	@set -eu; \
		run_dir="$(RUN)"; \
		if test -z "$$run_dir"; then run_dir=$$(ls -dt runs/run.*/ 2>/dev/null | head -n 1); fi; \
		test -n "$$run_dir" || { echo "no runs/run.*: run 'make run' once first" >&2; exit 1; }; \
		cargo run --profile iteration -p a2-worldlab --features presentation -- history "$$run_dir" --assets crates/worldlab/src/report; \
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

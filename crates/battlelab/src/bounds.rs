//! Acceptance bounds for the battle system's calibration suites, as named constants.
//!
//! A bound changes only in a commit that changes nothing else, together with the sweep
//! evidence that shows it unreasonable. Missing a bound is a reason to tune content.

/// Seeds every scenario cell is run twice with by the determinism suite.
pub const DETERMINISM_SEEDS: u64 = 5;
/// Random tiny battles the recorder-equivalence property runs (default tier, full tier).
pub const EQUIVALENCE_FIGHTS: (u64, u64) = (500, 2000);
/// Permutations of combatant order that must not change a result.
pub const ORDER_PERMUTATIONS: u64 = 200;

// ── duels ────────────────────────────────────────────────────────────────────────

/// Each side of a mirror duel wins this share of decided fights, permille.
pub const MIRROR_WIN: (i64, i64) = (440, 560);
/// Fights allowed to end at a structural limit, permille, unless a scenario says otherwise.
pub const TIMEOUTS: i64 = 10;
/// A further armor piece may not cost the defender more than this many permille of win
/// rate: the 2,000-seed noise on a difference of two win rates is about 22 one sigma.
pub const ARMOR_STEP_TOLERANCE: i64 = 60;
/// Landed limb hits each channel cell needs before its rates mean anything.
pub const CHANNEL_MIN_LIMB_HITS: i64 = 200;
/// Edged weapons sever at least this many times as often as blunt ones, per limb hit.
pub const SEVER_EDGED_OVER_BLUNT: i64 = 3;
/// Blunt weapons fracture at least this many times as often as edged ones, per limb hit.
pub const FRACTURE_BLUNT_OVER_EDGED: i64 = 2;
/// Actions per tick track the action rate within this many permille.
pub const SPEED_SCALING_TOLERANCE: i64 = 50;
/// Random fights the anatomy invariants are audited over (default tier, full tier).
pub const INVARIANT_FIGHTS: (u64, u64) = (600, 5000);
/// `Recorder::Off` costs at most this share of `Recorder::Full` per fight, permille.
/// Recording is cheap here (a Log and Trace add about two fifths to a fight), so the
/// promise is that skipping it is measurably cheaper, not that it halves the cost.
pub const OFF_COST_OF_FULL: u64 = 850;

// ── decisions ────────────────────────────────────────────────────────────────────

/// The cautious doctrine flees at least this many permille more often than the bold one.
pub const CAUTIOUS_FLEES_MORE: i64 = 100;
/// No doctrine may win more than this share against every other doctrine, permille.
pub const DOMINANT_WIN: i64 = 700;
/// A weapon or doctrine is dominant if it wins that much against at least this share of the rest, permille.
pub const DOMINANT_SPREAD: usize = 800;
/// Seeds a tournament pairing is fought over (each from both sides).
pub const TOURNAMENT_SEEDS: u32 = 150;
/// With the same weapon in both hands, each way of fighting a person may be given wins at
/// least this share of its duels against the other six, permille.
pub const STYLE_SHARE: i64 = 300;
/// No way of fighting wins more than this share of its duels against any one other, permille.
pub const STYLE_PAIRING: i64 = 800;
/// The plain weapons of the types people are handed when they arrive: the two style
/// bounds are held for these.
pub const HANDED_WEAPONS: [&str; 11] = ["longsword", "curved-sword", "rapier", "mace", "hand-axe", "spear", "knife", "greatsword", "greataxe", "staff", "halberd"];
/// Seeds a knack is measured over at each level (each from both sides): a knack moves a
/// duel by a few fights in a hundred, which a tournament pairing's seeds would not show.
pub const KNACK_SEEDS: u32 = 1000;
/// Duels the stall check runs, and the stalemates allowed among them, permille.
pub const STALL_DUELS: u64 = 10_000;
pub const STALL_LIMIT: u64 = 1;
/// Viewer decisions a leak comparison must cover per twin fight, on average, before it means anything.
pub const LEAK_MIN_VIEWS: usize = 4;

// ── parties ──────────────────────────────────────────────────────────────────────

/// A front-line protector cuts the damage a rear-rank ally takes by at least this, permille.
pub const PROTECTOR_REDUCTION: i64 = 300;
/// Seeds in which a member routs after the leader is removed, at least, permille.
pub const LEADER_LOSS_ROUTS: i64 = 600;
/// A living, rallying leader lowers that rout rate by at least this many permille.
pub const LEADER_STEADIES: i64 = 250;
/// Player-side win rate against a level-appropriate wolf pack, permille.
pub const WOLVES_WIN: (i64, i64) = (550, 850);
/// Deaths per player per fight against that pack, permille. The severe combat
/// calibration admits roughly one third casualties while retaining the party win band.
pub const WOLVES_DEATHS: (i64, i64) = (30, 350);

// ── knowledge ────────────────────────────────────────────────────────────────────

/// Someone who has watched a cast three times breaks its first use at least this often, permille.
pub const VETERAN_INTERRUPTS: u64 = 600;
/// Someone who has never watched it breaks its first use at most this often, permille.
pub const NOVICE_INTERRUPTS: u64 = 100;
/// A party briefed with the wrong weakness takes at least this long over its first kill, permille of a rightly briefed party's time.
pub const WRONG_BRIEFING_SLOWER: u64 = 1250;
/// With equal fresh bodies and resources, learned resistance takes at most this long
/// over the next kill, permille of the rightly briefed party's time.
pub const CORRECTED_AS_QUICK: u64 = 1300;
/// By its fifth use a repeated move is slipped at least this often, permille, and this many times as often as its first use.
pub const HABIT_COUNTERED: u64 = 300;
pub const HABIT_COUNTERED_TIMES: u64 = 2;
/// Feints thrown at someone who has learned to answer the first sign of the skill leave them staggered at least this often, permille.
pub const FEINT_CATCHES: u64 = 300;

// ── narration ────────────────────────────────────────────────────────────────────


/// The narration-quality corpus: this many seeded fights, from seed 1, of the first cell of each scenario.
pub const QUALITY_SEEDS: u64 = 50;
pub const QUALITY_SCENARIOS: [&str; 4] = ["duel-mirror", "party-3v3-wolves", "party-vs-kobolds", "party-leader-death"];
/// Seeded fights, from seed 1, of each standard scenario the narration lint reads.
pub const LINT_SEEDS: u64 = 10;
/// A fight of at least this many full-tier sentences may have no one sentence shape above
/// `SKELETON_SHARE` permille of them.
pub const SKELETON_MIN_SENTENCES: usize = 16;
pub const SKELETON_SHARE: usize = 150;
/// Fights in a thousand allowed to hold a sentence that says nearly what the one before it said.
pub const RESTATING_FIGHTS: u64 = 50;
/// Five-word runs of a full-tier narration that an earlier sentence of the same fight already used, permille over the corpus.
pub const ECHOED_RUNS: u64 = 150;
/// Verbs for a landed blow, of all the pack offers, that the corpus must reach.
pub const VERBS_USED: usize = 80;

/// The company a floor's lord is measured against, told the truth about him, clears him
/// in this share of fights, permille: a real chance, and nothing like a sure thing.
pub const BOSS_CLEAR: (i64, i64) = (350, 750);
/// Told the old story instead, the same company clears him at least this much less often.
pub const BOSS_STALE_COST: i64 = 200;
/// A lone adventurer clears him in under this share of fights.
pub const BOSS_SHORT_HANDED: i64 = 50;
/// A company ordered to take the tail breaks it in at least this share of fights, permille.
pub const TAIL_BROKEN: u64 = 250;

// Shared narration bounds belong with the narration they constrain.
pub use a2_battle_text::bounds::{CALLBACK_SHARE, BEAT_KINDS, REPEATED_SHARE};

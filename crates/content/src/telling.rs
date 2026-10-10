//! The telling pack: the words the world is told in.
//!
//! Every sentence a reader sees that is not a name or a number comes from here: the
//! templates the life stories and chapters are built from, the sentence of each kind of
//! chronicle event, and how an offer describes itself. The simulation may say these
//! (a journal entry, an offer's description) but nothing decides on them and nothing
//! hashes them, so the pack is compiled apart from the world pack. Rewording a
//! sentence therefore never changes the fingerprint a run is replayed under. It carries
//! the fingerprint of the world pack its kinds were resolved against, since ids differ
//! from one world pack to the next.

use serde::{Deserialize, Serialize};
use crate::TemplateDef;

pub const TELLING_FORMAT: u32 = 5;
const TELLING_MAGIC: [u8; 4] = *b"A2TL";

/// The words every event can say beside its kind's roles and fields: what the interpreter derives from the event itself.
pub const EVENT_WORDS: &[&str] = &["loc", "reasons", "value", "item", "injury", "fish", "trap", "room", "recipe", "gear-grade", "fare-grade", "trait", "thing", "made", "lot", "held", "finest", "finest-grade", "vintage", "fault"];

/// The role, field or event word a clause is about: the run of letters, digits and hyphens it
/// begins with, so a clause may go straight on in a comma, a semicolon or a space.
pub fn clause_name(clause: &str) -> &str {
    let end = clause.find(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '-' || letter == '_')).unwrap_or(clause.len());
    &clause[..end]
}

/// The names the tokens of a sentence refer to, in order of appearance: a plain token is its own
/// name and a conditional, counted or kept-for-want clause (`{?x ...}`, `{#x ...}`, `{!x ...}`,
/// `{<x ...}`, `{>x ...}`, `{+x ...}`) is about the name it begins with. A clause holds tokens of its
/// own, so each token is read up to the next brace of either kind. An unclosed brace is an error.
pub fn token_names(said: &str) -> Result<Vec<&str>, ()> {
    let mut names = Vec::new();
    let mut rest = said;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let end = after.find(['{', '}']).ok_or(())?;
        let token = &after[..end];
        names.push(match token.strip_prefix(['?', '#', '!', '<', '>', '+']) { Some(clause) => clause_name(clause), None => token });
        rest = &after[end..];
    }
    Ok(names)
}

/// Templates a teller asks for by name, so that a pack lacking one is refused when it is
/// compiled and not when a page is written. Where a template has more wordings (`-2`, `-3`)
/// the first is the one required.
pub const REQUIRED_TEMPLATES: &[&str] = &[
    "outing-how-alone",
    "outing-how-leading",
    "outing-how-party",
    "outing-how-raid",
    "outing-how-raid-of",
    "outing-where-deep",
    "outing-beat-boss",
    "outing-beat-boss-raid",
    "outing-beat-lost",
    "outing-beat-cost",
    "outing-beat-ran",
    "outing-beat-trap",
    "reason-belief-held",
    "why-unrecorded",
    "why-recorded-where",
    "why-recorded-caused",
    "why-recorded-promise",
    "way-held",
    "way-lapsed",
    "promise-to-self",
    "band-ledger",
    "band-ledger-other",
    "reason-plan",
    "outing-beat-turned-hurt",
    "outing-beat-turned-pack",
    "outing-beat-turned-remedies",
    "outing-beat-turned-lost",
    "outing-beat-turned-trapped",
    "outing-beat-turned-nerve",
    "outing-beat-nothing",
    "outing-log-repeat",
    "thread-repeat",
    "thread-stage",
    "thread-stage-timed",
    "thread-where",
    "thread-where-bare",
    "thread-title-other",
    "roster-more",
    "roster-one-other",
    "roster-others",
    "chapter-title-at",
    "chapter-title-from",
    "front-title",
    "front-headlines",
    "front-people",
    "meanwhile-title",
    "records-title",
    "gazette-title",
    "gazette-day",
    "obit-known",
    "obit-unknown",
    "after-room",
    "after-course",
    "after-nothing",
    "monument-note",
    "monument-toll",
    "biography-places-several",
    "reason-belief",
    "reason-memory",
    "reason-commitment",
    "reason-event",
    "reason-trait",
    "reason-appeal",
    "reason-condition",
    "reasons-for",
    "reasons-against",
    "reasons-both",
    "reasons-derived",
    "reasons-unscored",
    "life-because",
    "life-because-2",
    "life-now",
    "life-now-unsettled",
    "tie-sort-warm",
    "tie-sort-party",
    "tie-sort-home",
    "tie-sort-trade",
    "tie-sort-harm",
    "tie-sort-loss",
    "tie-others",
    "tie-died",
    "tie-outlived",
    "tie-friend",
    "company-lede",
    "company-lede-one-day",
    "company-ended-together",
    "company-ended-died",
    "company-ended-quarrel-ground",
    "company-ended-quarrel-word",
    "company-open",
    "company-times-once",
    "company-times-twice",
    "company-times-many",
    "company-won-one",
    "company-won-many",
    "company-hunted-at",
    "company-hunted-about",
    "company-hunted",
    "company-steadied-one",
    "company-steadied-both",
    "company-steadied-all",
    "company-dates-one",
    "company-dates-many",
    "company-wed",
    "company-heir",
    "company-heirs-each",
    "household-lede",
    "household-now-one",
    "household-now-many",
    "household-now-none",
    "household-row",
    "raid-row",
    "tie-friend-against-record",
    "tie-act-befriended",
    "tie-act-hunted-with",
    "tie-act-saved-by",
    "tie-act-saved",
    "tie-act-left-behind-by",
    "tie-act-left-behind",
    "tie-act-traded",
    "tie-act-sold-knowledge-to",
    "tie-act-bought-knowledge-from",
    "tie-act-kept-word-to",
    "tie-act-word-kept-by",
    "tie-act-broke-word-to",
    "tie-act-word-broken-by",
    "tie-act-turned-away",
    "tie-act-turned-away-by",
    "tie-act-moved-in-with",
    "tie-act-joined-by",
    "tie-act-moved-out-on",
    "tie-act-left-by",
    "tie-act-mourned",
    "tie-act-mourned-by",
    "tie-act-tended",
    "tie-act-tended-by",
    "tie-act-misled-by",
    "tie-act-misled",
    "tie-act-kept-company",
    "tie-act-taught",
    "tie-act-taught-by",
    "tie-act-named-heir",
    "tie-act-named-heir-by",
    "tie-act-inherited-from",
    "tie-act-left-to",
    "tie-act-wed",
    "tie-act-intimate",
    "tie-act-date-kept",
    "tie-act-steadied",
    "tie-act-steadied-by",
    "ordinal-other",
    "raid-name-cleared",
    "raid-name-repelled",
    "raid-name-broke-up",
    "raid-name-mustered",
    "raid-story-call",
    "raid-story-first-call",
    "raid-story-muster",
    "raid-story-left",
    "raid-story-cleared",
    "raid-story-repelled",
    "raid-story-broke-up",
    "raid-story-mustered",
    "raid-story-march",
    "duel-terms-first-blood",
    "duel-terms-half",
    "duel-terms-death",
    "reason-belief-told",
    "reason-promise",
    "reason-cause",
    "outing-triumph",
    "outing-good-day",
    "outing-paid-for",
    "outing-narrow",
    "outing-rout",
    "outing-disaster",
    "outing-wasted",
    "outing-uneventful",
    "grief-present",
    "group-left-death",
    "records-first-death",
    "records-first-death-after-quiet",
    "records-first-death-on-floor",
    "records-first-death-on-floor-after-quiet",
    "outing-purpose",
    "outing-purpose-inferred",
    "outing-met-one",
    "outing-met-many",
    "outing-found-chest",
    "outing-found-room",
    "outing-found-water",
    "outing-found-key",
    "outing-found-book",
    "outing-found-vista",
    "outing-found-place",
    "outing-chests-one",
    "outing-chests-many",
    "outing-hidden-one",
    "outing-hidden-many",
    "outing-beat-found-chests",
    "outing-beat-found-hidden",
    "outing-beat-found-both",
    "outing-beat-takings",
    "outing-beat-takings-col",
    "outing-beat-takings-xp",
    "outing-cost-none",
    "outing-cost-some",
    "outing-beat-cost-against",
    "outing-beat-ran-from",
    "outing-facet-raid-fell",
    "outing-facet-raid-lost",
    "outing-facet-raid",
    "outing-facet-deepest",
    "outing-facet-deadliest",
    "outing-facet-richest",
    "outing-facet-finds",
    // What a sheet opens with, and the claims that head its sections: the page fills their tokens from the record.
    "sheet-person-lede",
    "sheet-person-ranked",
    "sheet-person-ranked-bare",
    "sheet-person-level",
    "sheet-person-alive",
    "sheet-died",
    "sheet-died-by",
    "sheet-killer-monster",
    "sheet-deed-led-cleared-raid",
    "sheet-deed-last-blow",
    "sheet-deed-led-raid",
    "sheet-deed-married",
    "sheet-deed-widowed",
    "sheet-deed-separated",
    "sheet-band-none",
    "sheet-band-history",
    "sheet-lifeline-rose",
    "sheet-lifeline-held",
    "sheet-kit-no-weapon",
    "sheet-kit-weapon-a",
    "sheet-kit-weapon-an",
    "sheet-kit-no-armor",
    "sheet-kit-armor",
    "sheet-kit-kinds",
    "sheet-kit-carries",
    "sheet-kit-carries-only",
    "sheet-identity",
    "sheet-identity-leans",
    "sheet-standing-alive",
    "sheet-standing-dead",
    "sheet-work-career",
    "sheet-work-placing",
    "sheet-living-meals",
    "sheet-living-nights",
    "sheet-living-rough",
    "sheet-brief-note",
    "sheet-chapters",
    "sheet-noted",
    "sheet-things",
    "sheet-players-known",
    "sheet-role-mourned",
    "sheet-role-rival",
    "sheet-role-estranged",
    "sheet-role-soured",
    "sheet-role-mended",
    "sheet-role-owed",
    "sheet-role-one-sided",
    "sheet-role-companion",
    "sheet-role-acquaintance",
    "sheet-role-spouse",
    "sheet-role-former-spouse",
    "sheet-marriage",
    "sheet-marriage-widowed",
    "sheet-marriage-parted",
    "sheet-ties-closest",
    "sheet-ties-groups",
    "sheet-knowledge-claim-facts",
    "sheet-knowledge-kept-all",
    "sheet-knowledge-kept-almost",
    "sheet-knowledge-kept-some",
    "sheet-knowledge-claim-wrong",
    "sheet-knowledge-claim-wrong-also",
    "sheet-knowledge-dealings",
    "sheet-knowledge-facts",
    "sheet-knowledge-heard",
    "sheet-knowledge-wrong",
    "sheet-knowledge-wrong-row",
    "sheet-knowledge-word-of",
    "sheet-knowledge-from-book",
    "sheet-knowledge-from-eyes",
    "sheet-knowledge-from",
    "sheet-knowledge-sold",
    "sheet-knowledge-sale",
    "sheet-knowledge-a-fact",
    "sheet-knowledge-first",
    "sheet-more-unlisted",
    "sheet-cost-remedies",
    "sheet-cost-wounds",
    "sheet-cost-died",
    "sheet-serving-claim",
    "sheet-serving",
    "sheet-had",
    "sheet-place-lede",
    "sheet-place-lede-floor",
    "sheet-place-meeting",
    "sheet-place-home-one",
    "sheet-place-home-two",
    "sheet-place-home-many",
    "sheet-place-danger-unbelieved",
    "sheet-place-danger-believed",
    "sheet-place-danger-term",
    "sheet-hunter-hunts",
    "sheet-hunter-won",
    "sheet-hunter-row",
    "sheet-place-hunted",
    "sheet-place-died",
    "sheet-place-found",
    "sheet-sells-vendor",
    "sheet-sells-inn",
    "sheet-sells-tavern",
    "sheet-sells-homes",
    "sheet-kept-inn",
    "sheet-kept-tavern",
    "sheet-place-kept",
    "sheet-place-routes",
    "sheet-place-chronicle",
    "sheet-boss-lede",
    "sheet-boss-field",
    "sheet-boss-floor",
    "sheet-boss-unfought",
    "sheet-boss-attempts",
    "sheet-boss-fell",
    "sheet-boss-stands",
    "sheet-boss-phases",
    "sheet-boss-rules-know",
    "sheet-boss-battles-won",
    "sheet-boss-battles-none",
    "sheet-monster-lede",
    "sheet-monster-places",
    "sheet-monster-kinds",
    "sheet-monster-met-nowhere",
    "sheet-monster-met-one",
    "sheet-monster-met-few",
    "sheet-monster-met-many",
    "sheet-monster-drops",
    "sheet-monster-eats-nothing",
    "sheet-monster-lives",
    "sheet-monster-eaten-by",
    "sheet-item-lede",
    "sheet-item-weapon",
    "sheet-item-weapon-generic",
    "sheet-item-armor",
    "sheet-item-other",
    "sheet-item-prices",
    "sheet-records-deaths",
    "sheet-records-head-deaths",
    "sheet-records-head-exploration",
    "sheet-gazette-lede",
    "sheet-gazette-days",
    "sheet-gazette-towns",
    "sheet-start-title",
    "sheet-start-read",
    "sheet-start-note",
    "sheet-key-title",
    "sheet-key-dot-mark",
    "sheet-key-disc-mark",
    "sheet-key-gone-mark",
    "sheet-key-chip-mark",
    "sheet-key-dot",
    "sheet-key-disc",
    "sheet-key-gone",
    "sheet-key-why",
    "sheet-key-chip",
    "bands-members",
    "bands-founded",
    "bands-tip",
    "bands-tip-in-one",
    "bands-card-tip",
    "bands-leader",
    "bands-dues",
    "bands-loot-turn",
    "bands-loot-claim",
    "bands-loot-store",
    "bands-together",
    "bands-put-by",
    "outing-find-chest",
    "outing-find-room",
    "outing-find-water",
    "outing-find-key",
    "outing-find-book",
    "outing-find-vista",
    "outing-find-vista-named",
    "outing-find-place",
    "outing-list-separator",
    "outing-list-and",
    "outing-facet-finds-named",
    "expedition-band-raid",
    "expedition-band-party",
    "expedition-band-alone",
    "expedition-label",
    "expedition-label-boss",
    "expedition-label-wiped",
    "expedition-label-fled",
    "expedition-label-turned",
    "expedition-label-home",
    "expedition-day",
    "expedition-days",
    "expedition-still-out",
    "expedition-route-fought",
    "expedition-came-here",
    "expedition-route-said",
    "expedition-log-hp",
    "expedition-log-fought",
    "expedition-arrive-home",
    "expedition-arrive-home-who",
    "expedition-arrive",
    "expedition-arrive-who",
    "expedition-arrive-first",
    "expedition-still-out-short",
    "expedition-came-back",
    "expedition-nobody",
    "expedition-outcome-won",
    "expedition-outcome-fled",
    "expedition-outcome-lost",
    "expedition-outcome-unresolved",
    "expedition-found-chests",
    "expedition-found-hidden",
    "expedition-found-sprung",
    "expedition-found-spotted",
    "expedition-found-disarmed",
    "expedition-found-chance",
    "expedition-found-reached",
    "expedition-found-left",
    "expedition-found-nothing",
    "expedition-unlogged",
    "expedition-eyebrow-raid",
    "expedition-eyebrow-party",
    "expedition-eyebrow-alone",
    "expedition-title",
    "expedition-section-note",
    "expedition-ending-out",
    "expedition-ending-home",
    "expedition-ending-home-with",
    "expedition-ending-turned",
    "expedition-ending-fled",
    "expedition-ending-wiped",
    "expedition-ending-boss",
    "expedition-why-hurt",
    "expedition-why-pack",
    "expedition-why-remedies",
    "expedition-why-lost",
    "expedition-why-nerve",
    "expedition-why-trapped",
    "codex-sheet-points",
    "codex-stump-open",
    "codex-feared-rates",
    "codex-feared-place",
    "codex-refund-cap",
    "codex-holders",
    "things-capped",
    "things-ages",
    "things-from-the-dead",
    "things-lot-none-left",
    "things-lot-left",
    "things-lot-held",
    "things-lot-held-dead",
    "things-lot-had",
    "things-lot-again",
    "things-lot-unaccounted",
    "things-lot-it",
    "things-lot-some-of-it",
    "things-lot-into-work",
    "things-lot-made-by",
    "things-lot-landed-by",
    "things-lot-passed-to",
    "things-lot-had-by",
    "things-lot-sold-one",
    "things-lot-sold",
    "things-lot-cooked",
    "things-lot-none",
    "things-lot-some-left",
    "works-rarity-largest",
    "works-rarity-only",
    "works-rarity-first",
    "works-rarity-among",
    "works-fish-row",
    "works-dish-price",
    "works-habit",
    "works-ages",
    "works-chests-opened",
    "works-nerve-broken",
    "works-nerve-mended",
    "works-goods-nothing",
    "works-goods-fact",
    "works-goods-graded",
    "works-proposal-exchange",
    "works-proposal-commission",
    "works-proposal-lesson",
    "works-proposal-pay",
    "works-proposal-loan",
    "works-proposal-outing",
    "works-proposal-spar",
    "works-proposal-date",
    "works-proposal-marriage",
    "works-proposal-intimacy",
    "works-proposal-reconcile",
    "works-proposal-meet",
    "works-proposal-escort",
    "works-proposal-membership",
    "works-proposal-tenancy",
    "works-stands-kept",
    "works-stands-closed",
    "works-stands-open",
    "works-origin-taken",
    "works-origin-foraged",
    "works-origin-found",
    "works-origin-fish",
    "works-origin-game",
    "works-origin-chest",
    "works-origin-quest",
    "works-origin-shop",
    "works-origin-garden",
    "works-note-events",
    "works-note-works",
    "facts-health",
    "facts-fatigue",
    "facts-stress",
    "facts-known-career",
    "facts-known-seen",
    "facts-known-dead",
    "facts-map",
    "facts-map-barred",
    "facts-injury-wound",
    "facts-injury-lost",
    "facts-injury-dressed",
    "facts-injury-bad",
    "facts-gone-bad",
    "facts-bleeding-out",
    "facts-practice",
    "facts-patients",
    "facts-dressed",
    "facts-staunched",
    "facts-cured",
    "facts-limbs",
    "facts-went-bad",
    "facts-paid",
    "facts-forage",
    "facts-things",
    "facts-forage-ways",
    "sheet-eyebrow-boss-field",
    "sheet-eyebrow-boss-floor",
    "sheet-eyebrow-boss-numbered",
    "sheet-boss-tip",
    "sheet-item-preview-prices",
    "fight-title-two",
    "fight-title-more",
    "economy-by-day",
    "economy-day-figure",
    "economy-circulation-said",
    "economy-flow-said",
    "economy-moved-none",
    "economy-market-said",
    "economy-rare-crafted",
    "economy-rare-caught",
    "economy-rare-eaten",
    "economy-rare-followed-none",
    "economy-rare-followed",
    "economy-rare-lede",
    "economy-rare-more",
    "economy-rare-made-by",
    "economy-rare-lot-made",
    "economy-rare-lot-caught",
    "floor-numbered",
    "floor-the-world",
    "floor-only",
    "ending-cleared",
    "ending-alive",
    "ending-none-standing",
    "ending-all-dead",
    "ending-stalled",
    "ending-in-progress",
    "dek-floor-fell",
    "dek-floor-standing",
    "dek-world",
    "timeline-alive",
    "timeline-deaths-none",
    "timeline-deaths-one",
    "timeline-deaths-one-day",
    "timeline-deaths-spread",
    "timeline-mustered",
    "timeline-raids",
    "timeline-fights-kept",
    "timeline-lane-events",
    "timeline-lane-works",
    "timeline-floor-fell",
    "timeline-floor-standing",
    "timeline-floor-label",
    "timeline-floor-first",
    "timeline-span-hours",
    "timeline-span-days",
    "timeline-day",
    "timeline-days",
    "timeline-level-said",
    "timeline-purse-said",
    "timeline-held-said",
    "timeline-stress-said",
    "timeline-stress-dot",
    "timeline-relief",
    "timeline-karma-said",
    "timeline-karma-dot",
    "timeline-fame-said",
    "timeline-fame-dot",
    "timeline-fame-heard",
    "timeline-longest-stay",
    "timeline-level-since",
    "timeline-silent",
    "knowledge-from-registry",
    "knowledge-from-sold",
    "knowledge-from",
    "knowledge-from-book",
    "knowledge-from-eyes",
    "knowledge-note",
    "knowledge-tree-said",
    "knowledge-lede-first",
    "knowledge-came",
    "knowledge-holders",
    "knowledge-lede-held",
    "knowledge-tellings",
    "knowledge-sale-row",
    "knowledge-sold-all",
    "knowledge-tip-tracked",
    "knowledge-tip-held",
    "knowledge-cost",
    "knowledge-cost-died",
    "knowledge-word-of",
    "knowledge-word-own",
    "knowledge-dealt",
    "knowledge-persons",
    "knowledge-card-secret",
    "knowledge-card-sold",
    "knowledge-in-stretch",
    "knowledge-in-all",
    "knowledge-no-cost",
    "knowledge-times",
    "knowledge-facts",
    "sheet-more",
    "renown-postings-said",
    "board-level",
    "board-xp",
    "board-fights-won",
    "board-stress",
    "board-tests-held",
    "board-marks",
    "places-meetings-one",
    "places-meetings",
    "places-closed-boss",
    "places-closed-floor",
    "places-way-said",
    "places-way-hidden",
    "places-way-closed",
    "places-here",
    "places-died-here",
    "places-hunts",
    "places-fights",
    "places-cause-none",
    "places-death-mark",
    "places-more-died",
    "places-fought",
    "fight-how-won",
    "fight-how-ran",
    "fight-how-lost",
    "fight-how-broke-off",
    "places-outings-stood",
    "places-corridor-said",
    "places-routes-said",
    "places-routes-ways",
    "places-routes-outings",
    "places-died-row",
    "places-found-chest-opened",
    "places-found-chest-unopened",
    "places-found-water",
    "places-found-water-hidden",
    "places-found-water-named",
    "places-times",
    "places-hours-fished",
    "places-fish-landed",
    "places-found-view",
    "places-found-views",
    "places-found-way",
    "places-stock-more",
    "places-vendor",
    "places-vendor-smith",
    "places-homes",
    "places-households",
];

/// How a promise is told: one template, `promise-<kind>`, for each kind of proposal a commitment
/// can hold, naming only the tokens listed here. The world fills them from the proposal, so the
/// terms a reader meets are the terms that were agreed and not "commitment 42". A duel's
/// `{terms}` is the text of `duel-terms-first-blood`, `duel-terms-half` or `duel-terms-death`.
pub const PROMISE_TERMS: &[(&str, &[&str])] = &[
    ("duel", &["terms", "at", "by"]),
    ("bribe", &["amount", "at", "by"]),
    ("exchange", &["give", "want", "at", "by"]),
    ("commission", &["made", "materials", "payment", "at", "by"]),
    ("pay", &["amount", "at", "by"]),
    ("meet", &["at", "by"]),
    ("escort", &["to", "payment", "by"]),
    ("guild-attack-order", &["target"]),
    ("guild-backing", &["challenger", "bribe"]),
    ("guild-pact", &["group", "until"]),
    ("guild-merger", &["group"]),
    ("guild-order", &["at", "by"]),
    ("membership", &[]),
    ("party-invite", &[]),
    ("friend", &[]),
    ("raid-signup", &["boss"]),
    ("lesson", &["made", "fee", "at", "by"]),
    ("apprenticeship", &["skill", "fee", "days", "at", "by"]),
    ("outing", &["pastime", "at", "by"]),
    ("spar", &["at", "by"]),
    ("tenancy", &["dwelling"]),
    ("loan", &["item", "at", "by"]),
    ("date", &["at", "by"]),
    ("marriage", &["at", "by"]),
    ("intimacy", &["at", "by"]),
    ("reconcile", &["at", "by"]),
    ("meal", &["dish", "at", "by"]),
];

/// The tokens a template that tells a fact of one kind may name: `{a}` and `{b}` are what its
/// first and second arguments name, as many as the kind has. The template is `fact-<kind>`.
pub const FACT_TERMS: &[&str] = &["a", "b"];

/// How an event came of its actor, which decides what a motive digest may say of it. A frame is declared
/// for every kind of chronicle event, so that no event is explained by a kind of cause it does not have.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Frame {
    /// The actor's scored decision: a goal, a method, its reasons and the way not taken.
    Chose,
    /// An act from a rule or a daily-life candidate, explained by the evidence its resolver recorded.
    Acted,
    /// A reply to a proposal or a demand, explained by the memories and the appeal behind it.
    Answered,
    /// A response to an earlier event: the digest tells that event and the tie to it.
    Reacted,
    /// Something that happened to them: told as circumstance, never as a reason.
    Befell,
    /// A rule's consequence: the digest names the condition that was counted.
    Settled,
}

impl Frame {
    pub const ALL: [Frame; 6] = [Frame::Chose, Frame::Acted, Frame::Answered, Frame::Reacted, Frame::Befell, Frame::Settled];
    pub fn name(self) -> &'static str {
        match self { Frame::Chose => "chose", Frame::Acted => "acted", Frame::Answered => "answered", Frame::Reacted => "reacted", Frame::Befell => "befell", Frame::Settled => "settled" }
    }
    pub fn parse(name: &str) -> Option<Frame> { Frame::ALL.into_iter().find(|frame| frame.name() == name) }
}

/// What a pack tells in. `sentences` has one entry for each chronicle kind of the world
/// pack, in kind id order, so a kind's sentence is found by its id; `stakes` is how much a
/// kind puts at risk when it happens to someone (a life, a limb, a tie that turned), in the
/// points a reader weighs a told event in, and is there so that what a reader tells is a
/// matter of words and not of the simulation.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Words {
    pub templates: Vec<TemplateDef>,
    pub sentences: Vec<String>,
    pub stakes: Vec<u16>,
    /// The family a kind belongs to, in kind id order, empty for a kind of no family: kinds of
    /// one family are the same story told again, and a front page tells at most a few of one.
    pub families: Vec<String>,
    /// How each kind of event came of its actor, in kind id order.
    pub frames: Vec<Frame>,
}

#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct TellingPack { pub world_fingerprint: [u8; 32], pub words: Words }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TellingLoadError {
    NotATellingPack,
    Truncated,
    Decode,
    Limit(a2_base::decode::LimitExceeded),
    TrailingBytes { remaining: usize },
    Format { found: u32, expected: u32 },
    WorldFingerprint,
}

impl core::fmt::Display for TellingLoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotATellingPack => write!(f, "not an aincrad2 telling pack (bad magic)"),
            Self::Truncated => write!(f, "telling pack header is truncated"),
            Self::Limit(error) => write!(f, "pack decode limit: {error}"),
            Self::TrailingBytes { remaining } => write!(f, "pack has {remaining} trailing bytes"),
            Self::Decode => write!(f, "telling pack decode error"),
            Self::Format { found, expected } => write!(f, "telling pack format {found}, expected {expected}"),
            Self::WorldFingerprint => write!(f, "telling pack was compiled against a different world pack fingerprint"),
        }
    }
}

impl std::error::Error for TellingLoadError {}

impl TellingPack {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&TELLING_MAGIC);
        bytes.extend_from_slice(&TELLING_FORMAT.to_le_bytes());
        bytes.extend_from_slice(&self.world_fingerprint);
        bytes.extend_from_slice(&postcard::to_allocvec(&self.words).expect("telling pack serialization is infallible"));
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TellingLoadError> {
        Self::from_bytes_bounded(bytes, &mut a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED))
    }

    /// Decodes one complete pack while charging the caller's shared allocation budget.
    pub fn from_bytes_bounded(bytes: &[u8], budget: &mut a2_base::decode::DecodeBudget) -> Result<Self, TellingLoadError> {
        if bytes.get(..4) != Some(&TELLING_MAGIC) { return Err(TellingLoadError::NotATellingPack); }
        let version = bytes.get(4..8).and_then(|slice| slice.try_into().ok()).map(u32::from_le_bytes).ok_or(TellingLoadError::Truncated)?;
        if version != TELLING_FORMAT { return Err(TellingLoadError::Format { found: version, expected: TELLING_FORMAT }); }
        let world_fingerprint = bytes.get(8..40).ok_or(TellingLoadError::Truncated)?.try_into().map_err(|_| TellingLoadError::Truncated)?;
        let mut decoder = postcard::Deserializer::from_bytes(&bytes[40..]);
        let words = a2_base::decode::bounded(&mut decoder, budget).map_err(|_| match budget.failure() {
            Some(limit) => TellingLoadError::Limit(limit),
            None => TellingLoadError::Decode,
        })?;
        let remaining = decoder.finalize().map_err(|_| TellingLoadError::Decode)?;
        if !remaining.is_empty() { return Err(TellingLoadError::TrailingBytes { remaining: remaining.len() }); }
        Ok(Self { world_fingerprint, words })
    }

    pub fn fingerprint(&self) -> [u8; 32] { *blake3::hash(&self.to_bytes()).as_bytes() }

    pub fn check_world(&self, fingerprint: &[u8; 32]) -> Result<(), TellingLoadError> {
        if &self.world_fingerprint == fingerprint { Ok(()) } else { Err(TellingLoadError::WorldFingerprint) }
    }

    /// Whether the pack says nothing: no sentence for any kind and no template.
    pub fn sentences_empty(&self) -> bool { self.words.sentences.is_empty() && self.words.templates.is_empty() }

    /// The template of that name, if the pack has one.
    pub fn template(&self, name: &str) -> Option<&TemplateDef> {
        self.words.templates.iter().find(|template| template.name == name)
    }

    /// What a kind of event puts at risk, in points; none for a kind the pack gives no stakes.
    pub fn stakes(&self, kind: a2_base::ids::ChronicleKindId) -> u16 {
        self.words.stakes.get(kind.index()).copied().unwrap_or(0)
    }

    /// The family of a kind of event, empty for a kind that belongs to none.
    pub fn family(&self, kind: a2_base::ids::ChronicleKindId) -> &str {
        self.words.families.get(kind.index()).map_or("", String::as_str)
    }

    /// How events of a kind came of their actor; `None` for a kind the pack declares no frame for.
    pub fn frame(&self, kind: a2_base::ids::ChronicleKindId) -> Option<Frame> {
        self.words.frames.get(kind.index()).copied()
    }

    /// The sentence of a chronicle kind, if the pack tells that kind.
    pub fn sentence(&self, kind: a2_base::ids::ChronicleKindId) -> Option<&str> {
        self.words.sentences.get(kind.index()).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pack_round_trips_and_is_bound_to_its_world() {
        let pack = TellingPack { world_fingerprint: [7; 32], words: Words {
            templates: vec![TemplateDef { name: "biography-times".into(), text: "{count} times".into(), many: None }],
            sentences: vec!["{who} died at {loc}.".into()],
            stakes: vec![1500],
            families: vec!["deaths".into()],
            frames: vec![Frame::Befell],
        } };
        let loaded = TellingPack::from_bytes(&pack.to_bytes()).unwrap();
        assert_eq!(loaded, pack);
        assert_eq!(loaded.template("biography-times").unwrap().text, "{count} times");
        assert_eq!(loaded.sentence(a2_base::ids::ChronicleKindId(0)), Some("{who} died at {loc}."));
        assert_eq!(loaded.sentence(a2_base::ids::ChronicleKindId(1)), None);
        assert_eq!((loaded.stakes(a2_base::ids::ChronicleKindId(0)), loaded.stakes(a2_base::ids::ChronicleKindId(1))), (1500, 0));
        assert!(loaded.check_world(&[7; 32]).is_ok());
        assert_eq!(loaded.check_world(&[8; 32]), Err(TellingLoadError::WorldFingerprint));
        assert_eq!(TellingPack::from_bytes(b"A2CX"), Err(TellingLoadError::NotATellingPack));
    }
}

#[cfg(test)]
mod strict_decode_tests {
    use super::*;

    #[test]
    fn trailing_pack_bytes_are_rejected() {
        let pack = TellingPack::default();
        let mut bytes = pack.to_bytes();
        bytes.push(0);
        assert!(matches!(TellingPack::from_bytes(&bytes), Err(TellingLoadError::TrailingBytes { remaining: 1 })));
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(matches!(TellingPack::from_bytes_bounded(&bytes, &mut budget), Err(TellingLoadError::TrailingBytes { remaining: 1 })));
    }
    #[test]
    fn bounded_pack_decoding_enforces_limits() {
        let bytes = TellingPack::default().to_bytes();
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(TellingPack::from_bytes_bounded(&bytes, &mut budget).is_ok());
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits { max_depth: 0, ..a2_base::decode::DecodeLimits::UNLIMITED });
        assert!(matches!(TellingPack::from_bytes_bounded(&bytes, &mut budget), Err(TellingLoadError::Limit(limit)) if limit.kind == a2_base::decode::LimitKind::Depth));
    }

}

//! Bounded offer matching over the actor's subjective decision state.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::time::{MINUTES_PER_DAY, T0_MINUTE_OF_DAY};
use a2_base::SimTime;
use a2_content::{Content, ItemKind, OfferKind, StoryletDef, StoryletKind};
use a2_protocol::*;
use std::collections::BTreeMap;

// A four-role cast has a bounded local neighborhood even in crowded towns.
const CANDIDATES_PER_ROLE: usize = 16;
const MATCHES_PER_STORYLET: usize = 64;

fn now(view: &Observation) -> SimTime {
    SimTime(view.time.day.checked_mul(MINUTES_PER_DAY).expect("clock overflow")
        .checked_add(view.time.minute_of_day).expect("clock overflow")
        .checked_sub(T0_MINUTE_OF_DAY).expect("clock precedes login"))
}

// Observation preserves the belief table's ascending key order.
fn fact<'a>(view: &'a Observation, content: &Content, name: &str, a: u32, b: u32) -> Option<&'a BeliefStatus> {
    let kind = content.facts.iter().find(|kind| kind.name == name)?.id;
    let index = view.beliefs.binary_search_by_key(&(kind, a, b), |belief| (belief.fact.kind, belief.fact.a, belief.fact.b)).ok()?;
    let belief = &view.beliefs[index];
    (belief.confidence.get() >= content.tuning.assumption_confidence).then_some(belief)
}

fn occupation(view: &Observation, content: &Content, player: PlayerId, name: &str) -> bool {
    if player == view.me.id {
        return view.mind.career.as_ref().is_some_and(|career| career.name == name);
    }
    let Some(career) = content.careers.iter().find(|career| career.name == name) else { return false; };
    fact(view, content, "player-occupation", player.0, 0).is_some_and(|belief| belief.value == i32::from(career.id.0))
}

fn known_boss(view: &Observation, content: &Content) -> Option<BossId> {
    content.bosses.iter().filter(|boss|!content.is_retired(boss.id)).find(|boss| fact(view, content, "location-exists", u32::from(boss.location.0), 0)
        .is_some_and(|belief| belief.value != 0)).map(|boss| boss.id)
}

fn next_upgrade<'a>(view: &Observation, content: &'a Content) -> Option<&'a a2_content::UpgradeDef> {
    let weapon = view.me.weapon.as_ref()?;
    if u16::from(weapon.plus) >= content.items[weapon.kind.id.index()].max_plus { return None; }
    content.upgrades.iter().find(|upgrade| upgrade.plus == u16::from(weapon.plus) + 1)
}

fn held(view: &Observation, kind: ItemKindId) -> u16 {
    view.me.inventory.iter().filter(|entry| entry.kind.id == kind && entry.item.is_none())
        .map(|entry| entry.qty).sum()
}

fn shortfall(view: &Observation, content: &Content) -> Option<(ItemKindId, u16)> {
    next_upgrade(view, content)?.needs.iter().find_map(|&(kind, quantity)| {
        let missing = quantity.saturating_sub(held(view, kind));
        (missing > 0).then_some((kind, missing))
    })
}

fn valuable_facts<'a>(view: &'a Observation, content: &Content) -> Vec<&'a BeliefStatus> {
    let mut facts: Vec<_> = view.beliefs.iter().filter(|belief| {
        let kind = &content.facts[belief.fact.kind.index()];
        kind.price > 0 && belief.confidence.get() >= content.tuning.assumption_confidence
    }).collect();
    facts.sort_by_key(|belief| (std::cmp::Reverse(content.facts[belief.fact.kind.index()].news),
        belief.fact.kind, belief.fact.a, belief.fact.b));
    facts
}

fn desired_destination(view: &Observation) -> Option<LocationId> {
    view.mind.intention.as_ref()?.steps.iter().find_map(|step| match step {
        BoundStep::Action(Action::Travel { to }) | BoundStep::Repeat { action: Action::Travel { to }, .. } => Some(*to),
        _ => None,
    })
}

fn planned_group_work(view: &Observation, content: &Content) -> bool {
    view.mind.intention.as_ref().is_some_and(|intention| intention.steps.iter().skip(usize::from(intention.step)).any(|step| {
        let action = match step {
            BoundStep::Action(action) | BoundStep::Repeat { action, .. } => action,
            _ => return false,
        };
        match action {
            Action::Hunt { .. } | Action::Explore | Action::FightBoss => true,
            Action::Travel { to } => !content.locations[to.index()].safe,
            _ => false,
        }
    }))
}

fn predicate(view: &Observation, content: &Content, name: &str, subject: PlayerId) -> bool {
    match name {
        "safe-town" => content.locations[view.me.location.id.index()].safe,
        "needs-material" => shortfall(view, content).is_some(),
        "needs-upgrade" => next_upgrade(view, content).is_some(),
        "needs-party" => planned_group_work(view, content) && view.me.raid.is_none() && view.me.party.as_ref().is_none_or(|party|
            party.leader.id == view.me.id && !party.suspended && party.members.len() < 6),
        "has-materials" => view.me.inventory.iter().any(|entry| entry.qty > 0 && content.items[entry.kind.id.index()].kind == ItemKind::Material),
        "knows-valuable-fact" => view.beliefs.iter().any(|belief| content.facts[belief.fact.kind.index()].price > 0
            && belief.confidence.get() >= content.tuning.assumption_confidence),
        "knows-boss" => known_boss(view, content).is_some(),
        "can-recruit-raid" => known_boss(view, content).is_some_and(|boss| crate::agent::can_announce_raid(&crate::agent::Deliberation::new(view, content), content, boss))
            && occupation(view, content, view.me.id, "frontliner"),
        "trustworthy" => view.relationships.iter().find(|edge| edge.player.id == subject).is_none_or(|edge| edge.trust >= 0),
        "occupation-smith" => occupation(view, content, subject, "smith"),
        "occupation-broker" => occupation(view, content, subject, "broker") || occupation(view, content, subject, "scout"),
        "occupation-frontliner" => occupation(view, content, subject, "frontliner"),
        "bold" | "loyal" => {
            let trait_name = if name == "bold" { "boldness" } else { "loyalty" };
            view.mind.traits.iter().find(|status| status.kind.name == trait_name)
                .is_some_and(|status| status.value.get() >= content.tuning.offer_trait_threshold)
        }
        "needs-escort" => view.me.party.is_none() && desired_destination(view).is_some_and(|destination| {
            fact(view, content, "zone-danger", u32::from(destination.0), 0)
                .is_some_and(|belief| belief.value > i32::from(view.me.level))
        }),
        unknown => panic!("unregistered offer predicate {unknown}"),
    }
}

fn reachable(view: &Observation, player: PlayerId) -> bool {
    view.here.players.iter().any(|present| present.player.id == player)
        || view.relationships.iter().any(|edge| edge.player.id == player && edge.friend)
}

fn candidates<'a>(view: &'a Observation, content: &Content, selector: &str, seed: u64) -> Vec<&'a NamedPlayer> {
    let mut known: Vec<_> = view.here.players.iter().map(|present| &present.player).collect();
    known.extend(view.relationships.iter().filter(|edge| edge.friend).map(|edge| &edge.player));
    known.sort_by_key(|player| player.id);
    known.dedup_by_key(|player| player.id);
    known.retain(|player| player.id != view.me.id && reachable(view, player.id)
        && !fact(view, content, "player-alive", player.id.0, 0).is_some_and(|belief| belief.value == 0));
    known.retain(|player| match selector {
        "nearby-player" => view.here.players.iter().any(|present| present.player.id == player.id),
        "known-smith" => occupation(view, content, player.id, "smith"),
        "friend" => view.relationships.iter().any(|edge| edge.player.id == player.id && edge.friend),
        "known-buyer" => occupation(view, content, player.id, "smith") || occupation(view, content, player.id, "merchant"),
        "known-raid-organizer" => known_boss(view, content).is_some_and(|boss| {
            fact(view, content, "raid-organizer", u32::from(boss.0), 0).is_some_and(|belief| belief.value == i32::try_from(player.id.0).expect("player ID fits fact"))
        }),
        unknown => panic!("unregistered offer role selector {unknown}"),
    });
    if known.len() > CANDIDATES_PER_ROLE {
        let mut rng = crate::rng::stream(seed, crate::rng::RngTag::Storylet, u64::from(view.me.id.0), u64::from(now(view).0));
        for index in 0..CANDIDATES_PER_ROLE {
            let selected = usize::try_from(rng.range(u32::try_from(index).expect("cast index fits"), u32::try_from(known.len()).expect("population fits"))).expect("sample index fits");
            known.swap(index, selected);
        }
        known.truncate(CANDIDATES_PER_ROLE);
        known.sort_by_key(|player| player.id);
    }
    known
}

fn price(base: u32, multiplier: u16) -> u32 {
    u32::try_from(mul_div(i64::from(base), i64::from(multiplier), 1000)).expect("offer price fits wallet")
}

fn already_offered(view: &Observation, to: PlayerId, proposal: &Proposal) -> bool {
    view.commitments.iter().any(|commitment| commitment.proposer.id == view.me.id && commitment.recipient.id == to
        && matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
        && std::mem::discriminant(&commitment.proposal) == std::mem::discriminant(proposal))
}

#[derive(Default)]
struct OfferFacts<'a> {
    shared: Vec<&'a BeliefStatus>,
    valuable: Vec<&'a BeliefStatus>,
}

impl<'a> OfferFacts<'a> {
    fn for_storylet(view: &'a Observation, content: &Content, storylet: &StoryletDef) -> Self {
        match storylet.offer {
            Some(OfferKind::ShareFacts) if content.tuning.gossip_facts>0 => {
                let mut shared: Vec<_> = view.beliefs.iter().filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence
                    && content.facts[belief.fact.kind.index()].news.get() > 0).collect();
                let context=crate::topics::TopicContext::from_view(view);let scorer=crate::topics::TopicScorer::new(content,&context);
                shared.sort_by_cached_key(|belief| (std::cmp::Reverse(scorer.score(&belief.fact,belief.value,belief.learned)), belief.fact.kind, belief.fact.a, belief.fact.b));
                shared.truncate(usize::from(content.tuning.gossip_facts));
                Self { shared, valuable: Vec::new() }
            }
            Some(OfferKind::SellFact) => Self { shared: Vec::new(), valuable: valuable_facts(view, content) },
            _ => Self::default(),
        }
    }
}

fn build(view: &Observation, content: &Content, storylet: &StoryletDef, cast: &[NamedPlayer], facts: &OfferFacts<'_>) -> Option<Act> {
    let kind = storylet.offer.as_ref()?;
    let time = now(view);
    let window = Window { start: time, end: SimTime(time.0.checked_add(u32::from(storylet.window_minutes)).expect("offer window overflow")) };
    let to = cast.get(1).map(|player| player.id);
    if *kind == OfferKind::AnnounceRaid {
        let boss = known_boss(view, content)?;
        if view.commitments.iter().any(|commitment| matches!(commitment.proposal, Proposal::RaidSignup { boss: existing } if existing == boss)
            && matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)) { return None; }
        let start = time.0.checked_add(u32::from(storylet.window_minutes)).expect("meeting time overflow");
        return Some(Act::AnnounceRaid { boss, at: view.me.location.id, window: Window {
            start: SimTime(start), end: SimTime(start.checked_add(u32::from(content.tuning.raid_grace_minutes)).expect("meeting deadline overflow")),
        } });
    }
    let to = to?;
    if *kind == OfferKind::ShareFacts {
        if facts.shared.is_empty() { return None; }
        return Some(Act::Tell { to, facts: facts.shared.iter().map(|belief| Assertion { fact: belief.fact.clone(), value: None }).collect(), via: Some(storylet.id) });
    }
    let proposal = match kind {
        OfferKind::InviteParty => {
            if !crate::agent::willing_to_party(view,to){return None;}
            Proposal::PartyInvite
        },
        OfferKind::Friend => Proposal::Friend,
        OfferKind::SellFact => {
            let fact = facts.valuable.iter().copied().find(|belief| !view.commitments.iter().any(|commitment| {
                commitment.proposer.id == view.me.id && commitment.recipient.id == to && commitment.state == CommitmentState::Kept
                    && matches!(&commitment.proposal, Proposal::Exchange { give, .. } if give.goods.iter().any(|good| matches!(good, Good::Fact { fact } if *fact == belief.fact)))
            }))?;
            Proposal::Exchange { give: Bundle { goods: vec![Good::Fact { fact: fact.fact.clone() }] },
                want: Bundle { goods: vec![Good::Col { amount: price(u32::from(content.facts[fact.fact.kind.index()].price), storylet.price_multiplier) }] },
                at: view.me.location.id, window }
        }
        OfferKind::SellMaterials => {
            let material = view.me.inventory.iter().find(|entry| entry.item.is_none() && entry.qty > 0 && content.items[entry.kind.id.index()].kind == ItemKind::Material)?;
            let qty = if storylet.quantity == 0 { material.qty } else { material.qty.min(storylet.quantity) };
            let base = u32::from(content.items[material.kind.id.index()].sell_price).checked_mul(u32::from(qty)).expect("material price overflow");
            Proposal::Exchange { give: Bundle { goods: vec![Good::Items { kind: material.kind.id, qty }] },
                want: Bundle { goods: vec![Good::Col { amount: price(base, storylet.price_multiplier) }] }, at: view.me.location.id, window }
        }
        OfferKind::AskMaterials => {
            let (material, needed) = shortfall(view, content)?;
            let qty = if storylet.quantity == 0 { needed } else { needed.min(storylet.quantity) };
            let base = u32::from(content.items[material.index()].sell_price).checked_mul(u32::from(qty)).expect("material price overflow");
            let amount = price(base, storylet.price_multiplier);
            if amount > view.me.col { return None; }
            Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount }] }, want: Bundle { goods: vec![Good::Items { kind: material, qty }] }, at: view.me.location.id, window }
        }
        OfferKind::Meet => Proposal::Meet { at: view.me.location.id, window },
        OfferKind::AskEscort => {
            let destination = desired_destination(view)?;
            let amount = price(u32::from(storylet.base_price), storylet.price_multiplier);
            if amount > view.me.col { return None; }
            Proposal::Escort { to: destination, payment: Bundle { goods: vec![Good::Col { amount }] }, window }
        }
        OfferKind::Commission => {
            let upgrade = next_upgrade(view, content)?;
            if upgrade.needs.iter().any(|&(kind, qty)| held(view, kind) < qty) { return None; }
            let materials = Bundle { goods: upgrade.needs.iter().map(|&(kind, qty)| Good::Items { kind, qty }).collect() };
            let base: u32 = upgrade.needs.iter().map(|&(kind, qty)| u32::from(content.items[kind.index()].sell_price) * u32::from(qty)).sum();
            let amount = price(base, storylet.price_multiplier);
            if amount > view.me.col { return None; }
            Proposal::Commission { item: view.me.weapon.as_ref()?.item, plus: u8::try_from(upgrade.plus).expect("weapon plus fits"),
                materials, payment: Bundle { goods: vec![Good::Col { amount }] }, at: view.me.location.id, window }
        }
        OfferKind::RaidSignup => Proposal::RaidSignup { boss: known_boss(view, content)? },
        OfferKind::AnnounceRaid | OfferKind::ShareFacts => unreachable!("handled before target proposals"),
    };
    if already_offered(view, to, &proposal) { return None; }
    Some(Act::Propose { to, proposal, via: Some(storylet.id) })
}

fn expand(view: &Observation, content: &Content, storylet: &StoryletDef, cast: &mut Vec<NamedPlayer>, matches: &mut Vec<Opportunity>, facts: &OfferFacts<'_>, roles: &[Vec<&NamedPlayer>]) {
    if matches.len() >= MATCHES_PER_STORYLET { return; }
    let role = cast.len() - 1;
    if role == storylet.roles.len() {
        if let Some(act) = build(view, content, storylet, cast, facts) {
            let description = content.templates.iter().find(|template| template.name == storylet.present)
                .map_or_else(|| storylet.present.clone(), |template| template.text.clone());
            matches.push(Opportunity { storylet: NamedStorylet { id: storylet.id, name: storylet.name.clone() }, description, cast: cast.clone(), act });
        }
        return;
    }
    for &player in &roles[role] {
        if cast.iter().any(|bound| bound.id == player.id) { continue; }
        cast.push(player.clone());
        expand(view, content, storylet, cast, matches, facts, roles);
        cast.pop();
        if matches.len() >= MATCHES_PER_STORYLET { break; }
    }
}

/// Cooldowns are filtered by the resolver after matching; history never supplies a predicate.
pub fn offers(view: &Observation, content: &Content, seed: u64) -> Vec<Opportunity> {
    match_storylets(view, content, seed, content.storylets.iter())
}

/// Validation repeats only the claimed offer's matching against the current view.
pub fn offers_for_storylet(view: &Observation, content: &Content, seed: u64, storylet: StoryletId) -> Vec<Opportunity> {
    match_storylets(view, content, seed, content.storylets.get(storylet.index()).into_iter())
}

fn match_storylets<'a>(view: &Observation, content: &Content, seed: u64, storylets: impl Iterator<Item = &'a StoryletDef>) -> Vec<Opportunity> {
    let mut result = Vec::new();
    let mut selectors = BTreeMap::new();
    // Every storylet's considerations are read from the same observation.
    let considered = crate::agent::Deliberation::new(view, content);
    for storylet in storylets.filter(|storylet| storylet.kind == StoryletKind::Offer && !content.is_retired(storylet.id)) {
        assert_eq!(storylet.anchor, "actor", "offer anchor must be the deciding actor");
        if !storylet.requires.iter().all(|name| predicate(view, content, name, view.me.id)) { continue; }
        let mut allowed = true;
        for term in &storylet.considerations {
            let consideration = &content.considerations[term.consideration.index()];
            let input = crate::agent::input(&considered, content, &consideration.input, consideration.argument.as_ref());
            let value = content.curves[consideration.curve.index()].curve.eval(input);
            allowed &= !term.gate || value != 0;
        }
        if !allowed { continue; }
        let roles: Vec<Vec<&NamedPlayer>> = storylet.roles.iter().map(|role| {
            selectors.entry(role.selector.as_str()).or_insert_with(|| candidates(view, content, &role.selector, seed))
                .iter().copied().filter(|player| role.requires.iter().all(|name| predicate(view, content, name, player.id))).collect()
        }).collect();
        if roles.iter().any(Vec::is_empty) { continue; }
        let mut matches = Vec::new();
        let facts = OfferFacts::for_storylet(view, content, storylet);
        expand(view, content, storylet, &mut vec![NamedPlayer { id: view.me.id, name: view.me.name.clone() }], &mut matches, &facts, &roles);
        result.extend(matches);
    }
    result.sort_by_key(|offer| (offer.storylet.id, offer.cast.iter().map(|player| player.id).collect::<Vec<_>>()));
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::Permille;
    use a2_content::{FactKindDef, FactType, StoryletRoleDef};

    fn fixture() -> (Content, Observation) {
        let mut content = Content::empty("offers");
        for (id,name,points) in [(0,"gossip-worth-by-price",vec![(0,0),(40,2000),(120,6000)]),(1,"gossip-stake-by-relevance",vec![(0,0),(1000,2000)])] {content.curves.push(a2_content::CurveDef {id:CurveId(id),name:name.into(),curve:a2_base::Curve::new(&points).unwrap()});}
        content.tuning.assumption_confidence = 300;
        content.tuning.gossip_facts = 3;
        content.facts.push(FactKindDef { id: FactKindId(0), name: "location-exists".into(), args: vec![FactType::Location], value: FactType::Bool,
            secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 100, cap: 256, price: 40, lie_allowed: false, truth: None, track: true });
        content.storylets.push(StoryletDef { id: StoryletId(0), name: "news".into(), kind: StoryletKind::Offer, anchor: "actor".into(),
            roles: vec![StoryletRoleDef { name: "listener".into(), selector: "nearby-player".into(), requires: vec![] }],
            requires: vec![], considerations: vec![], verb: None, offer: Some(OfferKind::ShareFacts), window_minutes: 60,
            quantity: 0, price_multiplier: 1000, base_price: 0, weight: 1, cooldown_minutes: 60, present: "news".into() });
        let location = NamedLocation { id: LocationId(0), name: "place".into() };
        let view = Observation { protocol: PROTOCOL_VERSION, run_end: None, time: Clock { day: 0, minute_of_day: T0_MINUTE_OF_DAY },
            me: SelfStatus { id: PlayerId(0), name: "speaker".into(), alive: true, level: 1, xp: 0, xp_next: 1000, hp: 240, hp_max: 240, fatigue: 0, col: 300, knowledge_sales_this_week: 0,
                location: location.clone(), visited_locations: vec![location.clone()], explored_locations: vec![], quests: vec![], weapon: None, armor: None, skills: vec![], inventory: vec![], party: None, raid: None,
                policy: Policy { potion_below: Permille::new(400), retreat_below: Permille::new(200), tavern_talk: 2, share: ShareMode::Open, fights: FightMode::Habit }, injuries: Vec::new(), stress: 0, stress_shaken: u16::MAX },
            mind: MindStatus { traits: vec![], career: None, career_since: SimTime::ZERO, candidate_career: None, candidate_reviews: 0,
                last_review_day: None, goals: vec![], intention: None, recent_shock: None },
            here: LocalPerception { location, inn: None, players: vec![PerceivedPlayer { player: NamedPlayer { id: PlayerId(1), name: "listener".into() }, level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }],
                vendors: vec![], quest_givers: vec![], landmarks: vec![], routes: vec![] },
            last_outcome: None, beliefs: vec![BeliefStatus { fact: FactRef { kind: FactKindId(0), a: 7, b: 0 }, text: "place exists".into(), value: 1,
                confidence: Permille::ONE, source: BeliefSource::Beta, learned: SimTime::ZERO, last_confirmed: SimTime::ZERO, hops: 0 }],
            relationships: vec![], inbox: vec![], commitments: vec![], opportunities: vec![], failures: vec![], battle: None };
        (content, view)
    }

    #[test]
    fn raid_announcement_offers_yield_to_a_known_reachable_meeting() {
        let (mut content, mut view) = fixture();
        content.tuning.raid_min_level = 8;
        content.bosses.push(a2_content::BossDef { id: BossId(0), name: "boss".into(), location: LocationId(7), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100 });
        content.storylets[0].offer = Some(OfferKind::AnnounceRaid);
        content.storylets[0].roles.clear();
        content.storylets[0].requires = vec!["can-recruit-raid".into()];
        view.me.level = 8;
        view.mind.career = Some(NamedCareer { id: CareerId(0), name: "frontliner".into() });
        assert!(offers(&view, &content, 42).is_empty());
        for id in 0..8 {
            content.locations.push(a2_content::LocationDef { id: LocationId(id), name: format!("place-{id}"), kind: a2_content::LocationKind::Town, safe: true, level_min: 1, level_max: 8, hidden: false, difficulty: 0, inn_price: 0, encounter_table: None, encounters_per_hour: 0, spawn_pool: 0, respawn_per_hour: 0, tavern_sessions: vec![], monument: false });
        }
        view.here.routes.push(RouteStatus { to: NamedLocation { id: LocationId(7), name: "boss room".into() }, minutes: 60 });
        assert_eq!(offers(&view, &content, 42).len(), 1);
        for (id, name, value) in [(1, "raid-organizer", 1), (2, "raid-meeting", 120)] {
            let mut definition = content.facts[0].clone();
            definition.id = FactKindId(id);
            definition.name = name.into();
            content.facts.push(definition);
            view.beliefs.push(BeliefStatus { fact: FactRef { kind: FactKindId(id), a: 0, b: 0 }, value, ..view.beliefs[0].clone() });
        }
        assert!(offers(&view, &content, 42).is_empty());
        view.here.players.clear();
        assert_eq!(offers(&view, &content, 42).len(), 1);
    }

    #[test]
    fn authored_offer_survives_renaming_and_uses_only_held_beliefs() {
        let (mut content, mut view) = fixture();
        let original = offers(&view, &content, 42);
        content.storylets[0].name = "a-new-authored-situation".into();
        assert_eq!(offers(&view, &content, 42)[0].act, original[0].act);
        view.beliefs.clear();
        assert!(offers(&view, &content, 42).is_empty());
    }

    #[test]
    fn party_recruitment_remains_available_to_a_leader_with_room() {
        let (mut content, mut view) = fixture();
        content.storylets[0].requires.push("needs-party".into());
        assert!(offers(&view, &content, 42).is_empty());
        view.mind.intention = Some(IntentionStatus { goal: 0, method: NamedMethod { id: MethodId(0), name: "hunt".into() },
            step: 0, steps: vec![BoundStep::Action(Action::Hunt { hours: 1 })], last_step_at: SimTime::ZERO,
            assumptions: vec![], utility: 1, started: SimTime::ZERO, protected_until: SimTime::ZERO, failures: 0, reasons: vec![] });
        assert_eq!(offers(&view, &content, 42).len(), 1);
        view.me.party = Some(PartyStatus { id: PartyId(0), suspended: false,
            leader: NamedPlayer { id: PlayerId(0), name: "speaker".into() },
            members: vec![NamedPlayer { id: PlayerId(0), name: "speaker".into() }, NamedPlayer { id: PlayerId(2), name: "member".into() }], next_action: None });
        assert_eq!(offers(&view, &content, 42).len(), 1);
        view.me.party.as_mut().unwrap().leader.id = PlayerId(2);
        assert!(offers(&view, &content, 42).is_empty());
        view.me.party.as_mut().unwrap().leader.id = PlayerId(0);
        view.me.party.as_mut().unwrap().suspended = true;
        assert!(offers(&view, &content, 42).is_empty());
        view.me.party.as_mut().unwrap().suspended = false;
        view.me.party.as_mut().unwrap().members = (0..6).map(|id| NamedPlayer { id: PlayerId(id), name: format!("member-{id}") }).collect();
        assert!(offers(&view, &content, 42).is_empty());
    }

    #[test]
    fn party_offer_uses_own_relationship_willingness_and_can_recover_without_forgetting() {
        let (mut content,mut view)=fixture();content.storylets[0].offer=Some(OfferKind::InviteParty);content.storylets[0].roles[0].requires.push("trustworthy".into());
        view.relationships.push(RelationshipStatus {player:view.here.players[0].player.clone(),trust:0,affinity:-20,respect:0,familiarity:Permille::new(100),friend:false,memories:vec![MemoryStatus {kind:"refused-my-proposal".into(),event:EventId(0),time:SimTime::ZERO,weight:10,text:"declined".into()}]});
        view.here.players.push(PerceivedPlayer {player:NamedPlayer {id:PlayerId(2),name:"another partner".into()},level:1,weapon:None,party:None,raid:None, missing_parts: Vec::new()});
        let eligible=offers(&view,&content,42);assert_eq!(eligible.len(),1);assert_eq!(eligible[0].cast[1].id,PlayerId(2));assert_eq!(offers_for_storylet(&view,&content,42,StoryletId(0)),eligible);
        view.relationships[0].affinity=0;assert_eq!(offers(&view,&content,42).len(),2);assert_eq!(view.relationships[0].memories.len(),1);
        view.relationships[0].affinity = -20;view.relationships[0].trust=20;assert_eq!(offers(&view,&content,42).len(),2);
        view.relationships[0].trust=0;content.storylets[0].offer=Some(OfferKind::Meet);assert_eq!(offers(&view,&content,42).len(),2);
    }

    #[test]
    fn disabled_gossip_suppresses_free_fact_offers_without_suppressing_sales() {
        let (mut content,view)=fixture();content.tuning.gossip_facts=0;content.curves.retain(|curve|!curve.name.starts_with("gossip-"));
        assert!(offers(&view,&content,42).is_empty());
        content.storylets[0].offer=Some(OfferKind::SellFact);content.facts[0].price=10;
        assert!(offers(&view,&content,42).iter().any(|offer|matches!(offer.act,Act::Propose {proposal:Proposal::Exchange {..},..})));
    }
    #[test]
    fn shared_topics_rank_generic_information_worth_above_routine_stranger_status() {
        let (mut content, mut view)=fixture();content.tuning.gossip_facts=1;content.facts[0].news=Permille::new(300);
        content.facts.push(FactKindDef {id:FactKindId(1),name:"player-alive".into(),args:vec![FactType::Player],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::new(800),decay_per_day:0,floor:100,cap:40,price:0,lie_allowed:false,truth:None,track:false});
        let mut status=view.beliefs[0].clone();status.fact=FactRef {kind:FactKindId(1),a:9,b:0};view.beliefs.push(status);
        let matches=offers(&view,&content,42);
        let Act::Tell {facts,..}=&matches[0].act else{panic!("shared information offer");};
        assert_eq!(facts[0].fact.kind,FactKindId(0));
        view.relationships.push(RelationshipStatus {player:NamedPlayer {id:PlayerId(9),name:"known person".into()},affinity:0,trust:0,respect:0,familiarity:Permille::ZERO,friend:false,memories:vec![MemoryStatus {kind:"saved".into(),event:EventId(0),time:SimTime::ZERO,weight:1000,text:"remembered help".into()}]});
        let matches=offers(&view,&content,42);let Act::Tell {facts,..}=&matches[0].act else{panic!("shared information offer");};
        assert_eq!(facts[0].fact.kind,FactKindId(1));
    }

    #[test]
    fn shared_topic_limit_and_id_ties_are_independent_of_belief_input_order() {
        let (mut content,mut view)=fixture();content.tuning.gossip_facts=1;
        let mut second=view.beliefs[0].clone();second.fact.a=6;view.beliefs.push(second);
        let selected=offers(&view,&content,42);let Act::Tell {facts,..}=&selected[0].act else{panic!("shared information offer");};
        assert_eq!(facts.len(),1);assert_eq!(facts[0].fact.a,6);
        view.beliefs.reverse();assert_eq!(offers(&view,&content,42),selected);
    }

    #[test]
    fn crowded_offer_casts_sample_beyond_the_lowest_player_ids() {
        let (content, mut view) = fixture();
        view.here.players = (1..=100).map(|id| PerceivedPlayer { player: NamedPlayer { id: PlayerId(id), name: format!("listener-{id}") }, level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        let matches = offers(&view, &content, 42);
        assert_eq!(matches.len(), CANDIDATES_PER_ROLE);
        assert!(matches.iter().any(|offer| offer.cast[1].id.0 > 16));
        assert_eq!(offers(&view, &content, 42), matches);
        assert_ne!(offers(&view, &content, 43), matches);
        assert_eq!(offers_for_storylet(&view, &content, 42, StoryletId(0)), matches);
        view.time.minute_of_day += 1;
        assert_ne!(offers(&view, &content, 42), matches);
    }

    #[test]
    fn local_cast_limit_applies_independently_to_each_storylet() {
        let (mut content, mut view) = fixture();
        view.here.players = (1..=20).map(|id| PerceivedPlayer { player: NamedPlayer { id: PlayerId(id), name: format!("listener-{id}") }, level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        for id in 1..5 {
            let mut declaration = content.storylets[0].clone();
            declaration.id = StoryletId(id);
            content.storylets.push(declaration);
        }
        let matches = offers(&view, &content, 42);
        assert_eq!(matches.len(), 5 * CANDIDATES_PER_ROLE);
        assert!(matches.iter().all(|offer| offer.cast[1].id.0 <= 20));
        assert!(matches.iter().any(|offer| offer.cast[1].id.0 > 16));
    }

    #[test]
    fn multiple_roles_keep_distinct_casts_and_the_match_budget() {
        let (mut content, mut view) = fixture();
        let mut witness = content.storylets[0].roles[0].clone();
        witness.name = "witness".into();
        content.storylets[0].roles.push(witness);
        view.here.players = (1..=20).map(|id| PerceivedPlayer { player: NamedPlayer { id: PlayerId(id), name: format!("listener-{id}") }, level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        let matches = offers(&view, &content, 42);
        assert_eq!(matches.len(), MATCHES_PER_STORYLET);
        assert!(matches.iter().all(|offer| offer.cast.len() == 3 && offer.cast[1].id != offer.cast[2].id));
        assert!(matches.windows(2).all(|pair| pair[0].cast.iter().map(|player| player.id).collect::<Vec<_>>() < pair[1].cast.iter().map(|player| player.id).collect::<Vec<_>>()));
        assert!(matches.iter().all(|offer| offer.cast.iter().all(|player| player.id.0 <= 20)));
        assert_eq!(offers_for_storylet(&view, &content, 42, StoryletId(0)), matches);
    }

    #[test]
    fn claimed_storylet_validation_matches_the_full_offer_set() {
        let (mut content, view) = fixture();
        let mut second = content.storylets[0].clone();
        second.id = StoryletId(1);
        content.storylets.push(second);
        let expected: Vec<_> = offers(&view, &content, 42).into_iter().filter(|offer| offer.storylet.id == StoryletId(1)).collect();
        assert_eq!(offers_for_storylet(&view, &content, 42, StoryletId(1)), expected);
        assert!(offers_for_storylet(&view, &content, 42, StoryletId(u16::MAX)).is_empty());
        content.retired.push(a2_content::RetiredId::Storylet(StoryletId(1)));
        assert!(offers_for_storylet(&view, &content, 42, StoryletId(1)).is_empty());
    }

    #[test]
    #[should_panic(expected = "unregistered offer predicate")]
    fn unknown_predicate_never_silently_matches() {
        let (mut content, view) = fixture();
        content.storylets[0].requires.push("misspelled-requirement".into());
        let _ = offers(&view, &content, 42);
    }
}

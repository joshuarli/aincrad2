//! Bounded offer matching over the actor's subjective decision state.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::time::{MINUTES_PER_DAY, T0_MINUTE_OF_DAY};
use a2_base::SimTime;
use a2_content::{Content, ItemKind, OfferKind, StoryletDef};
use a2_content::runtime::{CareerName, FactName, Predicate, Selector, TraitName};
use a2_protocol::*;
use std::cell::OnceCell;
use crate::view::AgentView;
use crate::life::making::materials::{good_for, stock_spare, stock_worth};

// A four-role cast has a bounded local neighborhood even in crowded towns.
const CANDIDATES_PER_ROLE: usize = 16;
const MATCHES_PER_STORYLET: usize = 64;

fn now(view: &AgentView<'_>) -> SimTime {
    SimTime(view.time.day.checked_mul(MINUTES_PER_DAY).expect("clock overflow")
        .checked_add(view.time.minute_of_day).expect("clock overflow")
        .checked_sub(T0_MINUTE_OF_DAY).expect("clock precedes login"))
}

// Observation preserves the belief table's ascending key order.
fn fact(view: &AgentView<'_>, content: &Content, name: FactName, a: u32, b: u32) -> Option<BeliefStatus> {
    let kind = content.runtime.fact(name)?;
    view.knowledge_of(content, &FactRef { kind, a, b }).filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence)
}

fn occupation(view: &AgentView<'_>, content: &Content, player: PlayerId, name: CareerName) -> bool {
    let Some(career) = content.runtime.career(name) else { return false; };
    if player == view.me.id {
        return view.mind.career == Some(career);
    }
    view.relationships.with(player).is_some_and(|known| known.occupation == Some(career))
}

/// The boss a person would raise or join a raid against: the one their climb stands
/// before, once they hold that its room exists.
fn known_boss(view: &AgentView<'_>, content: &Content) -> Option<BossId> {
    crate::agent::standing_boss(view, content).filter(|boss| fact(view, content, FactName::LocationExists, u32::from(boss.location.0), 0)
        .is_some_and(|belief| belief.value != 0)).map(|boss| boss.id)
}

fn next_upgrade<'a>(view: &AgentView<'_>, content: &'a Content) -> Option<&'a a2_content::RecipeDef> { view.me.weapon.as_ref()?; a2_model::craft::next_tempering(view, content) }

/// What a shop would give for `qty` of `kind`: by the unit for bulk, at the price the
/// person knows for its stock, and otherwise the item's own.
fn shop_value(view: &AgentView<'_>, content: &Content, kind: ItemKindId, qty: u16) -> u32 {
    match good_for(content, kind, qty) {
        Good::Stock { stock, amount } => stock_worth(view, content, stock).1.checked_mul(u32::from(amount)).expect("material price overflow"),
        _ => u32::from(content.items[kind.index()].sell_price).checked_mul(u32::from(qty)).expect("material price overflow"),
    }
}

/// The carried thing the person is short of for tempering their weapon once more, and how many.
fn shortfall(view: &AgentView<'_>, content: &Content) -> Option<(ItemKindId, u16)> {
    let recipe = next_upgrade(view, content)?;
    let kind = crate::agent::missing_material(view, content, recipe)?;
    let missing = crate::agent::kept_for(view, content, recipe, kind).saturating_sub(a2_model::craft::carried(view, kind));
    u16::try_from(missing).ok().filter(|missing| *missing > 0).map(|missing| (kind, missing))
}

fn valuable_facts(view: &AgentView<'_>, content: &Content) -> Vec<BeliefStatus> {
    let mut facts: Vec<_> = view.knowledge_where(content, |kind, confidence| content.facts[kind.index()].price > 0 && confidence.get() >= content.tuning.assumption_confidence).collect();
    // Keys are worked out once and the facts moved once: the order is a stable sort's.
    facts.sort_by_cached_key(|belief| (std::cmp::Reverse(content.facts[belief.fact.kind.index()].news),
        belief.fact.kind, belief.fact.a, belief.fact.b));
    facts
}

fn desired_destination(view: &AgentView<'_>) -> Option<LocationId> {
    view.mind.intention.as_ref()?.steps.iter().find_map(|step| match step {
        BoundStep::Action(Action::Travel { to }) | BoundStep::Repeat { action: Action::Travel { to }, .. } => Some(*to),
        _ => None,
    })
}

fn planned_group_work(view: &AgentView<'_>, content: &Content) -> bool {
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

fn predicate(view: &AgentView<'_>, content: &Content, name: Predicate, subject: PlayerId, index: &CandidateIndex<'_, '_>,diagnostics:Option<&crate::instrumentation::DecisionTallies>) -> bool {
    let allowed=match name {
        Predicate::SafeTown => content.locations[view.me.location.index()].safe,
        Predicate::NeedsMaterial => shortfall(view, content).is_some(),
        Predicate::NeedsUpgrade => next_upgrade(view, content).is_some(),
        Predicate::NeedsParty => planned_group_work(view, content) && view.me.raid.is_none() && view.me.party.as_ref().is_none_or(|party|
            party.leader == view.me.id && !party.suspended && party.members.len() < 6),
        Predicate::HasMaterials => view.me.inventory.iter().any(|entry| entry.qty > 0 && content.items[entry.kind.index()].kind == ItemKind::Material) || stock_spare(view, content).iter().any(|spare| *spare > 0),
        Predicate::KnowsValuableFact => view.knowledge_where(content, |kind, confidence| content.facts[kind.index()].price > 0
            && confidence.get() >= content.tuning.assumption_confidence).next().is_some(),
        Predicate::KnowsBoss => known_boss(view, content).is_some(),
        Predicate::CanRecruitRaid => known_boss(view, content).is_some_and(|boss| crate::agent::can_announce_raid(&crate::agent::Deliberation::counted(view, content,diagnostics), content, boss))
            && occupation(view, content, view.me.id, CareerName::Frontliner),
        // What the person holds the other to be weighs with their trust of them; where they hold nothing that weighs, trust alone decides as it did.
        Predicate::Trustworthy => match a2_model::impression::weight(view.me.impressions, &content.impressions, subject, a2_content::ImpressionHook::Approach) {
            0 => index.trust(subject).is_none_or(|trust| trust >= 0),
            weighed => i32::from(index.trust(subject).unwrap_or(0)) + weighed >= 0,
        },
        Predicate::OccupationSmith => occupation(view, content, subject, CareerName::Smith),
        Predicate::OccupationBroker => occupation(view, content, subject, CareerName::Broker) || occupation(view, content, subject, CareerName::Scout),
        Predicate::OccupationFrontliner => occupation(view, content, subject, CareerName::Frontliner),
        Predicate::Bold | Predicate::Loyal => {
            let trait_name = if name == Predicate::Bold { TraitName::Boldness } else { TraitName::Loyalty };
            let kind = content.runtime.trait_kind(trait_name);
            view.mind.traits.iter().find(|status| Some(status.kind) == kind)
                .is_some_and(|status| status.value.get() >= content.tuning.offer_trait_threshold)
        }
        Predicate::NeedsEscort => view.me.party.is_none() && desired_destination(view).is_some_and(|destination| {
            fact(view, content, FactName::ZoneDanger, u32::from(destination.0), 0)
                .is_some_and(|belief| belief.value > i32::from(view.me.level))
        }),
    };
    if let Some(counts)=diagnostics {
        use crate::instrumentation::{Stage,Reason as R};
        let reason=match name {Predicate::KnowsBoss=>R::UnknownRoom,Predicate::SafeTown=>R::NotAllowedHere,Predicate::Trustworthy=>R::Distrusted,Predicate::HasMaterials|Predicate::NeedsMaterial=>R::MissingItems,_=>R::Utility};
        counts.note(Stage::OfferPrerequisite,None,if allowed {Ok(())}else{Err(reason)});
        if !allowed&&name==Predicate::KnowsBoss {counts.note(Stage::BossCallCandidate,crate::agent::standing_boss(view,content).map(|boss|boss.id),Err(R::UnknownRoom));}
    }
    allowed
}

/// Whether everything a storylet's matching reads is in `World::observe_for_offer`. Considerations may read anything a person sees, so a storylet
/// that weighs one is not. A new predicate or kind of offer has to be placed here before the crate builds: say `false` for one that reads
/// more, or have the look hold it.
pub(crate) fn matches_on_offer_look(content: &Content, storylet: &StoryletDef) -> bool {
    let runtime = content.runtime.storylet(storylet.id);
    let predicate = |name: &Predicate| match name {
        Predicate::SafeTown | Predicate::NeedsMaterial | Predicate::NeedsUpgrade | Predicate::NeedsParty | Predicate::HasMaterials | Predicate::KnowsValuableFact
        | Predicate::KnowsBoss | Predicate::CanRecruitRaid | Predicate::Trustworthy | Predicate::OccupationSmith | Predicate::OccupationBroker | Predicate::OccupationFrontliner
        | Predicate::Bold | Predicate::Loyal | Predicate::NeedsEscort => true,
    };
    let offer = |kind: &OfferKind| match kind {
        OfferKind::InviteParty | OfferKind::Friend | OfferKind::SellFact | OfferKind::ShareFacts | OfferKind::SellMaterials | OfferKind::AskMaterials | OfferKind::Meet
        | OfferKind::AskEscort | OfferKind::Commission | OfferKind::RaidSignup | OfferKind::AnnounceRaid | OfferKind::WarnFriend => true,
    };
    storylet.considerations.is_empty() && storylet.offer.as_ref().is_none_or(offer)
        && runtime.requires.iter().chain(runtime.roles.iter().flat_map(|role| &role.requires)).all(predicate)
}

struct Candidate {
    player: PlayerId,
    nearby: bool,
}

struct RelationshipCandidate {
    player: PlayerId,
    trust: i16,
    friend: bool,
    dead: bool,
    occupation: Option<CareerId>,
}

// Each neighborhood is built only when a matching role needs it. Friendship selectors
// use the actor's own edges; occupation selectors walk held facts into indexed membership.
struct CandidateIndex<'a, 'v> {
    view: &'a AgentView<'v>,
    content: &'a Content,
    known: OnceCell<Vec<Candidate>>,
    relationships: OnceCell<Vec<RelationshipCandidate>>,
}

impl<'a, 'v> CandidateIndex<'a, 'v> {
    fn new(view: &'a AgentView<'v>, content: &'a Content) -> Self {
        Self { view, content, known: OnceCell::new(), relationships: OnceCell::new() }
    }

    fn eligible(&self, player: PlayerId) -> bool {
        player != self.view.me.id && !self.relationships().binary_search_by_key(&player, |edge| edge.player).is_ok_and(|index| self.relationships()[index].dead)
    }

    fn known(&self) -> &[Candidate] {
        self.known.get_or_init(|| {
            let mut known: Vec<_> = self.view.here.players.iter().map(|present| Candidate {
                player: present.player, nearby: true,
            }).collect();
            known.extend(self.view.relationships.iter().filter(|edge| edge.friend).map(|edge| Candidate {
                player: edge.player, nearby: false,
            }));
            known.sort_by_key(|candidate| candidate.player);
            known.dedup_by(|later, earlier| {
                if later.player != earlier.player { return false; }
                earlier.nearby |= later.nearby;
                true
            });
            known.retain(|candidate| self.eligible(candidate.player));
            known
        })
    }

    fn relationships(&self) -> &[RelationshipCandidate] {
        self.relationships.get_or_init(|| {
            let mut relationships: Vec<_> = self.view.relationships.iter().map(|edge| RelationshipCandidate {
                player: edge.player, trust: edge.trust, friend: edge.friend, dead: edge.dead, occupation: edge.occupation,
            }).collect();
            relationships.sort_by_key(|edge| edge.player);
            // Trust and trade read the first edge, while friendship and a death are taken from any edge retained.
            relationships.dedup_by(|later, earlier| {
                if later.player != earlier.player { return false; }
                earlier.friend |= later.friend;
                earlier.dead |= later.dead;
                true
            });
            relationships
        })
    }

    fn trust(&self, player: PlayerId) -> Option<i16> {
        let relationships = self.relationships();
        relationships.binary_search_by_key(&player, |edge| edge.player).ok().map(|index| relationships[index].trust)
    }

    fn known_player(&self, player: PlayerId) -> Option<&PlayerId> {
        let known = self.known();
        known.binary_search_by_key(&player, |candidate| candidate.player).ok().map(|index| &known[index].player)
    }

    fn occupations(&self, careers: &[Option<CareerId>]) -> Vec<&PlayerId> {
        self.relationships().iter().filter(|edge| edge.occupation.is_some() && careers.contains(&edge.occupation))
            .filter_map(|edge| self.known_player(edge.player)).collect()
    }

    fn candidates(&self, selector: Selector, seed: u64) -> Vec<&PlayerId> {
        let mut known = match selector {
            Selector::NearbyPlayer => self.known().iter().filter(|candidate| candidate.nearby).map(|candidate| &candidate.player).collect(),
            Selector::Friend => self.relationships().iter().filter(|edge| edge.friend && self.eligible(edge.player)).map(|edge| &edge.player).collect(),
            // Whoever the person holds an impression of, wherever that person is: the reading is the person's own.
            Selector::ImpressionSubject => self.view.me.impressions.iter().map(|held| &held.about).filter(|about| self.eligible(**about)).collect(),
            Selector::KnownSmith => self.occupations(&[self.content.runtime.career(CareerName::Smith)]),
            Selector::KnownBuyer => self.occupations(&[self.content.runtime.career(CareerName::Smith), self.content.runtime.career(CareerName::Merchant)]),
            Selector::KnownRaidOrganizer => known_boss(self.view,self.content).into_iter().flat_map(|boss| {
                self.content.runtime.fact(FactName::RaidMeeting).into_iter().flat_map(|kind|self.view.beliefs.of_kind(kind)).filter(move |held|held.fact.a==u32::from(boss.0)
                    &&held.confidence.get()>=self.content.tuning.assumption_confidence&&u32::try_from(held.value).is_ok_and(|start|start>now(self.view).0))
                    .filter(|held|fact(self.view,self.content,FactName::RaidMeetingLocation,held.fact.a,held.fact.b).is_some())
                    .filter_map(|held|self.known_player(PlayerId(held.fact.b)))
            }).collect(),
            unknown => panic!("unsupported offer role selector {}", unknown.name()),
        };
        known.sort();known.dedup();
        if known.len() > CANDIDATES_PER_ROLE {
            let mut rng = crate::rng::stream(seed, crate::rng::RngTag::Storylet, u64::from(self.view.me.id.0), u64::from(now(self.view).0));
            for index in 0..CANDIDATES_PER_ROLE {
                let selected = usize::try_from(rng.range(u32::try_from(index).expect("cast index fits"), u32::try_from(known.len()).expect("population fits"))).expect("sample index fits");
                known.swap(index, selected);
            }
            known.truncate(CANDIDATES_PER_ROLE);
            known.sort_by_key(|player| **player);
        }
        known
    }
}

fn price(base: u32, multiplier: u16) -> u32 {
    u32::try_from(mul_div(i64::from(base), i64::from(multiplier), 1000)).expect("offer price fits wallet")
}

/// What the person takes `to` to know, as the person's own relationship has it; nothing if they have none.
fn presumed_of<'a>(view: &AgentView<'a>, to: PlayerId) -> &'a [a2_protocol::Presumed] {
    view.relationships.with(to).map_or(&[], |edge| edge.presumed)
}

fn already_offered(view: &AgentView<'_>, to: PlayerId, proposal: &Proposal) -> bool {
    view.commitments.iter().any(|commitment| commitment.proposer == view.me.id && commitment.recipient == to
        && matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
        && std::mem::discriminant(&commitment.proposal) == std::mem::discriminant(proposal))
}

#[derive(Default)]
struct OfferFacts {
    /// The news a tale is taken from, worked out at the first friend it could be told to.
    shared: OnceCell<Vec<BeliefStatus>>,
    /// How many statements that news holds at least, as far as beliefs alone show.
    sharable: OnceCell<usize>,
    /// What is for sale to a buyer who is not a frontliner, worked out at the first such buyer.
    valuable: OnceCell<Vec<BeliefStatus>>,
    /// The boss room and held route sold whole to a frontliner, worked out at the first
    /// such buyer: it is the same for every buyer.
    navigation: OnceCell<Option<Vec<FactRef>>>,
}

/// How many of the best items of news are looked out for a tale: the handful it carries, and as many as one listener can be presumed to hold.
fn news_limit(content: &Content) -> usize { usize::from(content.tuning.gossip_facts) + usize::from(content.tuning.presumed_limit) }

fn worth_telling(content: &Content, kind: FactKindId, confidence: a2_base::Permille) -> bool {
    confidence.get() >= content.tuning.assumption_confidence && content.facts[kind.index()].news.get() > 0
}

impl OfferFacts {
    /// Whether there is surely something to tell `to`, found without weighing the news: it holds more statements than what `to` is taken to
    /// hold can strike out. A fact strikes out one statement, or two where a map shows it and it is believed besides. `false` says nothing.
    fn surely_tells(&self, view: &AgentView<'_>, content: &Content, to: PlayerId) -> bool {
        if content.tuning.gossip_facts == 0 { return false; }
        let news = *self.sharable.get_or_init(|| view.beliefs.outlines().filter(|(_, held)| worth_telling(content, held.fact.kind, held.confidence)).take(news_limit(content)).count());
        let struck: usize = presumed_of(view, to).iter().map(|held| match &held.what {
            a2_protocol::PresumedWhat::Fact { fact, .. } if view.map_kinds(content).contains(&Some(fact.kind)) => 1 + usize::from(view.beliefs.outlines_of_kind(fact.kind).any(|held| held.fact == *fact)),
            _ => 1,
        }).sum();
        news > struck
    }
}

/// The `gossip-facts` best items of news the person knows, best first: by topic score, then
/// kind, subject and argument, and between equal keys in the order the person knows them
/// (what a stable sort of everything they know would leave first). Only the few kept are
/// held while the rest stream past, since a long memory would otherwise be copied and
/// sorted whole for the handful a tale carries. A few more than `gossip-facts` are kept, as many as
/// one listener can be presumed to hold, so that leaving those out for one listener still leaves the
/// full handful for them.
fn news_to_share(view: &AgentView<'_>, content: &Content) -> Vec<BeliefStatus> {
    // Where a kept item comes from: a fact the map shows, or a belief projected only if it is kept.
    enum Known { Map(BeliefStatus), Belief(usize) }
    if content.tuning.gossip_facts == 0 { return Vec::new(); }
    let limit = news_limit(content);
    let context = crate::topics::TopicContext::from_agent_view(view); let scorer = crate::topics::TopicScorer::new(content, &context);
    let mut best: Vec<((std::cmp::Reverse<i64>, FactKindId, u32, u32, usize), Known)> = Vec::with_capacity(limit + 1);
    // Whether a fact that scores no more than this comes after everything kept: most of a long memory does.
    let past = |best: &[((std::cmp::Reverse<i64>, FactKindId, u32, u32, usize), Known)], score: i64, fact: &FactRef, order: usize|
        best.len() == limit && best.last().is_some_and(|(last, _)| (std::cmp::Reverse(score), fact.kind, fact.a, fact.b, order) > *last);
    let keep = |best: &mut Vec<((std::cmp::Reverse<i64>, FactKindId, u32, u32, usize), Known)>, key: (std::cmp::Reverse<i64>, FactKindId, u32, u32, usize), known: Known| {
        let at = best.partition_point(|(held, _)| *held < key);
        best.insert(at, (key, known));
        best.truncate(limit);
    };
    // Between equal keys the order is what `knowledge` gives: the map first, then beliefs. Beliefs are weighed first all the same, since the few
    // best of them often leave nothing for the map's thousands of statements to do.
    for (index, held) in view.beliefs.outlines().filter(|(_, held)| worth_telling(content, held.fact.kind, held.confidence)) {
        let order = usize::MAX / 2 + index;
        if !past(&best, scorer.ceiling(&held.fact, held.learned), &held.fact, order) {
            let score = scorer.score(&held.fact, held.value, held.learned);
            if !past(&best, score, &held.fact, order) { keep(&mut best, (std::cmp::Reverse(score), held.fact.kind, held.fact.a, held.fact.b, order), Known::Belief(index)); }
        }
    }
    for kind in view.map_kinds(content).into_iter().flatten().filter(|kind| worth_telling(content, *kind, a2_base::Permille::ONE)) {
        // What the map shows was all seen as it is now, so facts of one kind can score no more than one another.
        let most = scorer.ceiling(&FactRef { kind, a: 0, b: 0 }, context.time);
        if best.len() == limit && best.last().is_some_and(|(last, _)| most < last.0.0) { continue; }
        for (order, (kind, a, b, value)) in view.map_outlines_of(content, kind).enumerate() {
            let fact = FactRef { kind, a, b };
            if past(&best, most, &fact, order) { continue; }
            let score = scorer.score(&fact, value, context.time);
            if !past(&best, score, &fact, order) { keep(&mut best, (std::cmp::Reverse(score), kind, a, b, order), Known::Map(view.map_fact(kind, a, b, value))); }
        }
    }
    best.into_iter().map(|(_, known)| match known { Known::Map(seen) => seen, Known::Belief(index) => view.beliefs.get(index).expect("belief index is in bounds") }).collect()
}

fn build(view: &AgentView<'_>, content: &Content, storylet: &StoryletDef, cast: &[PlayerId], facts: &OfferFacts) -> Option<Act> {
    let kind = storylet.offer.as_ref()?;
    let time = now(view);
    let window = Window { start: time, end: SimTime(time.0.checked_add(u32::from(storylet.window_minutes)).expect("offer window overflow")) };
    let to = cast.get(1).copied();
    if *kind == OfferKind::AnnounceRaid {
        let boss = known_boss(view, content)?;
        // A raid musters in a safe place on its boss's floor: a call raised anywhere else is refused.
        if !content.locations[view.me.location.index()].safe || content.runtime.floor_of(view.me.location) != content.runtime.floor_of(content.bosses[boss.index()].location) { return None; }
        if view.commitments.iter().any(|commitment| matches!(commitment.proposal, Proposal::RaidSignup { boss: existing } if existing == boss)
            && matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)) { return None; }
        let start = time.0.checked_add(u32::from(storylet.window_minutes)).expect("meeting time overflow");
        return Some(Act::AnnounceRaid { boss, at: view.me.location, window: Window {
            start: SimTime(start), end: SimTime(start.checked_add(u32::from(content.tuning.raid_grace_minutes)).expect("meeting deadline overflow")),
        } });
    }
    let to = to?;
    if *kind == OfferKind::WarnFriend {
        // Any friend standing here is told, unless taken to hold every one of these incidents already.
        if !view.here.players.iter().any(|present| present.player == to) { return None; }
        // What is told is what the impressions asked of each role rest on: the teller's own incidents, as held.
        let mut incidents: Vec<IncidentRef> = content.runtime.storylet(storylet.id).roles.iter().zip(cast.iter().skip(1))
            .flat_map(|(role, about)| a2_model::impression::held_of(view.me.impressions, *about).iter().filter(|held| role.impressions.contains(&held.impression)))
            .flat_map(|held| held.supporting()).collect();
        incidents.sort_by_key(|incident| (incident.kind, incident.doer, incident.target, incident.day));
        incidents.dedup();
        incidents.retain(|incident| !crate::agent::presumes_incident(presumed_of(view, to), incident));
        if incidents.is_empty() { return None; }
        return Some(Act::Tell { to, facts: Vec::new(), incidents: incidents.into_iter().map(|incident| IncidentAssertion { incident, doer: None }).collect(), via: Some(storylet.id) });
    }
    if *kind == OfferKind::ShareFacts {
        // What this listener is taken to hold already, at the value held, is left out before the few are kept.
        let told: Vec<Assertion> = facts.shared.get_or_init(|| news_to_share(view, content)).iter().filter(|belief| !crate::agent::presumes_fact(presumed_of(view, to), &belief.fact, belief.value))
            .take(usize::from(content.tuning.gossip_facts)).map(|belief| Assertion {cite_source:true, fact: belief.fact.clone(), value: None }).collect();
        if told.is_empty() { return None; }
        return Some(Act::Tell { to, facts: told, incidents:Vec::new(),via: Some(storylet.id) });
    }
    let proposal = match kind {
        OfferKind::InviteParty => {
            if !crate::agent::willing_to_party_view(view,to){return None;}
            Proposal::PartyInvite
        },
        OfferKind::Friend => Proposal::Friend,
        OfferKind::SellFact => {
            if occupation(view,content,to,CareerName::Frontliner) {
                let facts=facts.navigation.get_or_init(||crate::agent::boss_navigation_facts_view(view,content)).clone()?;
                // The route is sold whole, so a buyer taken to hold all of it is skipped and one who may lack a part is not.
                if facts.iter().all(|fact| crate::agent::presumes_viewer_fact(view, content, to, fact)) { return None; }
                let base=facts.iter().try_fold(0u32,|sum,fact|sum.checked_add(u32::from(content.facts[fact.kind.index()].price))).expect("bounded navigation quote fits");
                let amount=price(base,storylet.price_multiplier);if amount==0 {return None;}
                Proposal::Exchange {give:Bundle {goods:facts.into_iter().map(|fact|Good::Fact {fact}).collect()},want:Bundle {goods:vec![Good::Col {amount}]},at:view.me.location,window}
            } else {
                let fact = facts.valuable.get_or_init(|| valuable_facts(view, content)).iter()
                    .filter(|belief| !crate::agent::presumes_fact(presumed_of(view, to), &belief.fact, belief.value))
                    .find(|belief| !view.commitments.iter().any(|commitment| {
                    commitment.proposer == view.me.id && commitment.recipient == to && commitment.state == CommitmentState::Kept
                        && matches!(&commitment.proposal, Proposal::Exchange { give, .. } if give.goods.iter().any(|good| matches!(good, Good::Fact { fact } if *fact == belief.fact)))
                }))?;
                Proposal::Exchange { give: Bundle { goods: vec![Good::Fact { fact: fact.fact.clone() }] },
                    want: Bundle { goods: vec![Good::Col { amount: price(u32::from(content.facts[fact.fact.kind.index()].price), storylet.price_multiplier) }] },
                    at: view.me.location, window }
            }
        }
        OfferKind::SellMaterials => {
            let material = view.me.inventory.iter().find(|entry| entry.item.is_none() && entry.qty > 0 && content.items[entry.kind.index()].kind == ItemKind::Material);
            let (give, base) = if let Some(material) = material {
                let qty = if storylet.quantity == 0 { material.qty } else { material.qty.min(storylet.quantity) };
                (Good::Items { kind: material.kind, qty }, u32::from(content.items[material.kind.index()].sell_price).checked_mul(u32::from(qty)).expect("material price overflow"))
            } else {
                // Bulk to spare is offered by the unit, at what a shop would give for it.
                let (stock, spare) = a2_base::Stock::ALL.iter().zip(stock_spare(view, content)).find(|(_, spare)| *spare > 0)?;
                let amount = u16::try_from(if storylet.quantity == 0 { spare } else { spare.min(u32::from(storylet.quantity)) }).expect("no more than is held");
                (Good::Stock { stock: *stock, amount }, stock_worth(view, content, *stock).1.checked_mul(u32::from(amount)).expect("material price overflow"))
            };
            if base == 0 { return None; }
            Proposal::Exchange { give: Bundle { goods: vec![give] },
                want: Bundle { goods: vec![Good::Col { amount: price(base, storylet.price_multiplier) }] }, at: view.me.location, window }
        }
        OfferKind::AskMaterials => {
            let (material, needed) = shortfall(view, content)?;
            let qty = if storylet.quantity == 0 { needed } else { needed.min(storylet.quantity) };
            let amount = price(shop_value(view, content, material, qty), storylet.price_multiplier);
            if amount == 0 || amount > view.me.col { return None; }
            Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount }] }, want: Bundle { goods: vec![good_for(content, material, qty)] }, at: view.me.location, window }
        }
        OfferKind::Meet => Proposal::Meet { at: view.me.location, window },
        OfferKind::AskEscort => {
            let destination = desired_destination(view)?;
            let amount = price(u32::from(storylet.base_price), storylet.price_multiplier);
            if amount > view.me.col { return None; }
            Proposal::Escort { to: destination, payment: Bundle { goods: vec![Good::Col { amount }] }, window }
        }
        OfferKind::Commission => {
            let upgrade = next_upgrade(view, content)?;
            let materials = crate::agent::materials_for(view, content, upgrade)?;
            let base = u32::try_from(crate::agent::recipe_cost(content, upgrade)).expect("a recipe's cost fits");
            let amount = price(base, storylet.price_multiplier);
            if amount > view.me.col { return None; }
            Proposal::Commission { recipe: upgrade.id, item: Some(view.me.weapon.as_ref()?.item),
                materials, payment: Bundle { goods: vec![Good::Col { amount }] }, at: view.me.location, window }
        }
        OfferKind::RaidSignup => {
            let boss = known_boss(view, content)?;
            // Nobody answers a call to a place they know no way to, or cannot reach before it gathers.
            let meeting=fact(view,content,FactName::RaidMeeting,u32::from(boss.0),to.0)?;
            let place=fact(view,content,FactName::RaidMeetingLocation,u32::from(boss.0),to.0)?;
            let (Ok(start),Ok(raw))=(u32::try_from(meeting.value),u16::try_from(place.value)) else {return None;};let at=LocationId(raw);
            if at.index()>=content.locations.len()||content.is_retired(at)||time.0>=start
                ||crate::agent::travel_minutes_view(view,content,at).is_none_or(|minutes|minutes>start-time.0) {return None;}
            Proposal::RaidSignup { boss }
        },
        OfferKind::AnnounceRaid | OfferKind::ShareFacts | OfferKind::WarnFriend => unreachable!("handled before target proposals"),
    };
    if already_offered(view, to, &proposal) { return None; }
    Some(Act::Propose { to, proposal, via: Some(storylet.id) })
}

struct OfferExpansion<'a> {
    matches: &'a mut Vec<Opportunity>,
    matches_start: usize,
    count: usize,
    claimed: Option<&'a Act>,
    description: &'a str,
    available: &'a dyn Fn(&Opportunity) -> bool,
    /// Whether this storylet rests for a cast. It is asked, and an offer that rests counted, only where whoever matches passes it.
    resting: Option<&'a dyn Fn(&[PlayerId]) -> bool>,
}

impl OfferExpansion<'_> {
    fn finished(&self) -> bool {
        self.count >= MATCHES_PER_STORYLET || (self.claimed.is_some() && self.matches.len() > self.matches_start)
    }
}

fn expand(view: &AgentView<'_>, content: &Content, storylet: &StoryletDef, cast: &mut Vec<PlayerId>, expansion: &mut OfferExpansion<'_>, facts: &OfferFacts, roles: &[Vec<&PlayerId>]) {
    if expansion.finished() { return; }
    let role = cast.len() - 1;
    if role == storylet.roles.len() {
        // A tale to a friend told one a while ago is not put together, for it would be passed over. That there is one to tell has to be known all
        // the same: it counts among the storylet's matches.
        if storylet.offer == Some(OfferKind::ShareFacts) && let Some(&to) = cast.get(1) && facts.surely_tells(view, content, to) && expansion.resting.is_some_and(|resting| resting(cast)) {
            expansion.count += 1;
            return;
        }
        if let Some(act) = build(view, content, storylet, cast, facts) {
            expansion.count += 1;
            if expansion.claimed.is_none_or(|claimed| *claimed == act) {
                let opportunity = Opportunity { storylet: storylet.id, description: expansion.description.into(), cast: cast.clone(), act };
                if (expansion.available)(&opportunity) { expansion.matches.push(opportunity); }
            }
        }
        return;
    }
    for &player in &roles[role] {
        if cast.contains(player) { continue; }
        cast.push(*player);
        expand(view, content, storylet, cast, expansion, facts, roles);
        cast.pop();
        if expansion.finished() { break; }
    }
}

/// Cooldowns are filtered by the resolver after matching; history never supplies a predicate.
pub(crate) fn offers_view(view: &AgentView<'_>, content: &Content, seed: u64) -> Vec<Opportunity> {
    match_storylets(view, content, seed, content.storylets.iter(), None, &|_| true, None, None, None)
}

pub fn raid_signup_offers_before_cooldown(observation: &a2_protocol::Observation, content: &Content, seed: u64) -> Vec<Opportunity> {
    let storylets = content.storylets.iter().filter(|storylet| storylet.offer == Some(OfferKind::RaidSignup));
    match_storylets(&AgentView::from_observation(observation), content, seed, storylets, None, &|_| true, None, None, None)
}

/// Validation repeats only the claimed offer's matching against the current view.
pub(crate) fn offers_for_storylet_view(view: &AgentView<'_>, content: &Content, seed: u64, storylet: StoryletId) -> Vec<Opportunity> {
    match_storylets(view, content, seed, content.storylets.get(storylet.index()).into_iter(), None, &|_| true, None, None, None)
}

// Validation keeps the same successful-cast budget as a complete expansion and
// materializes only matching acts, returning the first available cast in ascending ID order.
pub(crate) fn matching_offer_view(view: &AgentView<'_>, content: &Content, seed: u64, storylet: StoryletId, act: &Act, available: impl Fn(&Opportunity) -> bool) -> Option<Opportunity> {
    match_storylets(view, content, seed, content.storylets.get(storylet.index()).into_iter(), Some(act), &available, None, None, None).into_iter().next()
}

pub(crate) fn offers_counted_view_cached(view:&AgentView<'_>,content:&Content,seed:u64,diagnostics:&crate::instrumentation::DecisionTallies,cache:&crate::agent::DeliberationCache,resting:&dyn Fn(StoryletId,&[PlayerId])->bool)->Vec<Opportunity> {
    match_storylets(view,content,seed,content.storylets.iter(),None,&|_|true,Some(diagnostics),Some(cache),Some(resting))
}

fn match_storylets<'a>(view: &AgentView<'_>, content: &Content, seed: u64, storylets: impl Iterator<Item = &'a StoryletDef>, claimed: Option<&Act>, available: &dyn Fn(&Opportunity) -> bool, diagnostics: Option<&crate::instrumentation::DecisionTallies>, cache: Option<&crate::agent::DeliberationCache>, resting: Option<&dyn Fn(StoryletId, &[PlayerId]) -> bool>) -> Vec<Opportunity> {
    crate::allocation::phase(crate::allocation::Phase::Offers, || {
    let mut result = Vec::new();
    let selectors: [OnceCell<Vec<&PlayerId>>; 6] = std::array::from_fn(|_| OnceCell::new());
    let index = CandidateIndex::new(view, content);
    // Every storylet's considerations are read from the same observation.
    let considered = match cache {
        Some(cache) => crate::agent::Deliberation::counted_cached(view, content, diagnostics, cache),
        None => crate::agent::Deliberation::counted(view, content, diagnostics),
    };
    let offer_facts: [OnceCell<OfferFacts>; 3] = std::array::from_fn(|_| OnceCell::new());
    let mut roles_buf: Vec<Vec<&PlayerId>> = Vec::new();
    let mut cast_buf: Vec<PlayerId> = Vec::with_capacity(4);
    for storylet in storylets.filter(|storylet| !content.is_retired(storylet.id)) {
        let runtime = content.runtime.storylet(storylet.id);
        if !runtime.requires.iter().all(|&name| predicate(view, content, name, view.me.id, &index,diagnostics)) { continue; }
        let mut allowed = true;
        for term in &storylet.considerations {
            let consideration = &content.considerations[term.consideration.index()];
            let input = crate::agent::input(&considered, content, content.runtime.input(consideration.id), consideration.argument.as_ref());
            let value = content.curves[consideration.curve.index()].curve.eval(input);
            allowed &= !term.gate || value != 0;
        }
        if let Some(counts)=diagnostics {counts.note(crate::instrumentation::Stage::OfferConsideration,None,if allowed {Ok(())}else{Err(crate::instrumentation::Reason::Utility)});}
        if !allowed {continue;}
        let role_count = runtime.roles.len();
        if roles_buf.len() < role_count { roles_buf.resize_with(role_count, Vec::new); }
        let mut partners = true;
        for (slot_idx, role) in runtime.roles.iter().enumerate() {
            let slot = match role.selector {
                Selector::NearbyPlayer => 0,
                Selector::Friend => 1,
                Selector::KnownSmith => 2,
                Selector::KnownBuyer => 3,
                Selector::KnownRaidOrganizer => 4,
                Selector::ImpressionSubject => 5,
                unknown => panic!("unsupported offer role selector {}", unknown.name()),
            };
            let target_buf = &mut roles_buf[slot_idx];
            target_buf.clear();
            let candidates = selectors[slot].get_or_init(|| index.candidates(role.selector, seed));
            for &player in candidates {
                if role.requires.iter().all(|&name| predicate(view, content, name, *player, &index, diagnostics))
                    && role.impressions.iter().all(|wanted| a2_model::impression::held_of(view.me.impressions, *player).iter().any(|held| held.impression == *wanted))
                {
                    target_buf.push(player);
                }
            }
            if target_buf.is_empty() { partners = false; break; }
        }
        if let Some(counts)=diagnostics {counts.note(crate::instrumentation::Stage::OfferPartners,None,if partners {Ok(())}else{Err(crate::instrumentation::Reason::TargetUnavailable)});}
        if !partners {continue;}
        // An offer matched here names its presentation; the world puts it into words when it is shown.
        let description = storylet.present.as_str();
        let matches_start = result.len();
        let rests = resting.map(|resting| move |cast: &[PlayerId]| resting(storylet.id, cast));
        let mut expansion = OfferExpansion { matches: &mut result, matches_start, count: 0, claimed, description, available, resting: rests.as_ref().map(|rests| rests as &dyn Fn(&[PlayerId]) -> bool) };
        // Every storylet of one offer kind reads the same facts from the same view.
        let slot = match storylet.offer { Some(OfferKind::ShareFacts) => 0, Some(OfferKind::SellFact) => 1, _ => 2 };
        let facts = offer_facts[slot].get_or_init(OfferFacts::default);
        cast_buf.clear();
        cast_buf.push(view.me.id);
        expand(view, content, storylet, &mut cast_buf, &mut expansion, facts, &roles_buf[..role_count]);
    }
    result.sort_by(|left, right| left.storylet.cmp(&right.storylet)
        .then_with(|| left.cast.cmp(&right.cast)));
    result
    })
}

pub fn offers(view: &Observation, content: &Content, seed: u64) -> Vec<Opportunity> {
    offers_view(&AgentView::from_observation(view), content, seed)
}

pub fn offers_for_storylet(view: &Observation, content: &Content, seed: u64, storylet: StoryletId) -> Vec<Opportunity> {
    offers_for_storylet_view(&AgentView::from_observation(view), content, seed, storylet)
}

#[cfg(test)]
fn matching_offer(view: &Observation, content: &Content, seed: u64, storylet: StoryletId, act: &Act, available: impl Fn(&Opportunity) -> bool) -> Option<Opportunity> {
    matching_offer_view(&AgentView::from_observation(view), content, seed, storylet, act, available)
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::Permille;
    use a2_content::{FactKindDef, FactType, StoryletRoleDef};

    fn resolved(content: &Content) -> Content {
        let mut content = content.clone();
        content.resolve_runtime().unwrap();
        content
    }

    fn offers(view: &Observation, content: &Content, seed: u64) -> Vec<Opportunity> {
        super::offers(view, &resolved(content), seed)
    }

    fn offers_for_storylet(view: &Observation, content: &Content, seed: u64, storylet: StoryletId) -> Vec<Opportunity> {
        super::offers_for_storylet(view, &resolved(content), seed, storylet)
    }

    fn matching_offer(view: &Observation, content: &Content, seed: u64, storylet: StoryletId, act: &Act, available: impl Fn(&Opportunity) -> bool) -> Option<Opportunity> {
        super::matching_offer(view, &resolved(content), seed, storylet, act, available)
    }

    fn fixture() -> (Content, Observation) {
        let mut content = crate::tests::empty_content("offers");
        for (name,points) in [("gossip-worth-by-price",vec![(0,0),(40,2000),(120,6000)]),("gossip-stake-by-relevance",vec![(0,0),(1000,2000)])] {content.curves.push(a2_content::CurveDef {id:CurveId(u16::try_from(content.curves.len()).unwrap()),name:name.into(),curve:a2_base::Curve::new(&points).unwrap()});}
        content.tuning.assumption_confidence = 300;
        content.tuning.gossip_facts = 3;
        content.facts.push(FactKindDef { id: FactKindId(0), name: "location-exists".into(), args: vec![FactType::Location], value: FactType::Bool,
            secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 100, cap: 256, price: 40, lie_allowed: false, truth: None, track: true });
        content.storylets.push(StoryletDef { id: StoryletId(0), name: "news".into(),
            roles: vec![StoryletRoleDef { name: "listener".into(), selector: "nearby-player".into(), requires: vec![] }],
            requires: vec![], considerations: vec![], verb: None, offer: Some(OfferKind::ShareFacts), window_minutes: 60,
            quantity: 0, price_multiplier: 1000, base_price: 0, weight: 1, cooldown_minutes: 60, present: "news".into() });
        let location = LocationId(0);
        let view = Observation { protocol: PROTOCOL_VERSION, run_end: None, time: Clock { day: 0, minute_of_day: T0_MINUTE_OF_DAY },
            me: SelfStatus {incidents:Vec::new(),impressions:Vec::new(),counter:None,keeps:None,mark:Default::default(), gender:a2_base::Gender::Man,romance:Default::default(),nerve:Default::default(), fame_rung:a2_protocol::FameRung::Unknown,registry:None, whimsy: Default::default(), group:None, medicine: Default::default(), id: PlayerId(0), name: "speaker".into(), alive: true, level: 1, xp: 0, xp_next: 1000, hp: 240, hp_max: 240, fatigue: 0, col: 300, knowledge_sales_this_week: 0, sheet: SheetStatus { background: BackgroundId(0), age: 20, comfort_food: ComfortFoodId(0), budget: 0, traits: Vec::new() },
                location, explored_locations: vec![], quests: vec![], weapon: None, armor: Default::default(), skills: vec![], inventory: vec![], party: None, raid: None,
                policy: Policy { potion_below: Permille::new(400), retreat_below: Permille::new(200), tavern_talk: 2, share: ShareMode::Open, fights: FightMode::Habit, encounters: a2_protocol::EncounterPolicy::AvoidStronger, lodging: a2_base::Lodging::Bunk }, injuries: Vec::new(), stress: 0, stress_shaken: u16::MAX , conditions: Vec::new(), habits: Vec::new(), making: Default::default(), larder: Default::default(), pack: Default::default(), home: None, heir: None, leisure: Default::default()},
            mind: MindStatus { traits: vec![], career: None, career_since: SimTime::ZERO, candidate_career: None, candidate_reviews: 0,
                last_review_day: None, goals: [].into(), intention: None, recent_shock: None, unproductive_training: Vec::new() },
            here: LocalPerception {crime:Default::default(), location, inn: None, players: vec![PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(1), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }],
                vendors: vec![], quest_givers: vec![], landmarks: vec![], routes: vec![], barred: vec![], life: LocalLife {tavern:None, soup_kitchens: Vec::new(), counters: Vec::new(), care: Default::default(), weather: a2_base::Weather::Clear, waters: vec![], market: None, housing: Default::default(), stations: Vec::new(), leisure: Default::default(), game: Vec::new(), songs: Vec::new() } },
            last_outcome: None, map: MapStatus::default(), beliefs: vec![BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(), fact: FactRef { kind: FactKindId(0), a: 7, b: 0 }, value: 1,
                confidence: Permille::ONE, source: BeliefSource::Observed, learned: SimTime::ZERO, last_confirmed: SimTime::ZERO, hops: 0 }],
            relationships: vec![], inbox: vec![], commitments: vec![], opportunities: vec![], failures: vec![], battle: None };
        content.resolve_runtime().unwrap();
        (content, view)
    }

    fn paid_navigation_fixture()->(Content,Observation) {
        let (mut content,mut view)=fixture();
        content.tuning.gossip_facts=0;
        for id in 0..3 {content.locations.push(a2_content::LocationDef {id:LocationId(id),name:format!("place-{id}"),kind:if id==0 {a2_content::LocationKind::Town}else{a2_content::LocationKind::Field},safe:id==0,level_min:1,level_max:3,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:vec![],monument:false});}
        content.bosses.push(a2_content::BossDef {id:BossId(0),name:"boss".into(),location:LocationId(2),phases:vec![],sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:100,xp:0,col:0,field:false,raid_min_level:1,raid_min_size:1});
        content.facts.push(FactKindDef {id:FactKindId(1),name:"route".into(),args:vec![FactType::Location,FactType::Location],value:FactType::Minutes,secrecy:Permille::new(300),news:Permille::new(900),decay_per_day:0,floor:0,cap:256,price:20,lie_allowed:false,truth:None,track:false});
        for (id,name) in [(0,"smith"),(1,"frontliner")] {content.careers.push(a2_content::CareerDef {id:CareerId(id),name:name.into(),slot:None,goals:vec![],considerations:vec![],settled:None});}
        view.mind.career=Some(CareerId(0));view.beliefs.clear();view.map.places=vec![LocationId(0),LocationId(2)];
        view.map.ways=vec![MapWay {from:LocationId(0),to:LocationId(1),minutes:20,open:true},MapWay {from:LocationId(1),to:LocationId(2),minutes:30,open:true}];
        view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:PlayerId(1),trust:600,affinity:100,respect:0,familiarity:Permille::ZERO,friend:false,memories:vec![],seen:None,dead:false,occupation:Some(CareerId(1))});
        let storylet=&mut content.storylets[0];storylet.name="navigation-sale".into();storylet.offer=Some(OfferKind::SellFact);storylet.requires=vec!["knows-boss".into()];storylet.roles[0].requires=vec!["occupation-frontliner".into(),"trustworthy".into()];storylet.window_minutes=1440;storylet.cooldown_minutes=1440;
        (content,view)
    }

    #[test]
    fn paid_navigation_offer_contains_the_held_room_and_complete_route() {
        let (mut content,mut view)=paid_navigation_fixture();
        content.edges.push(a2_content::EdgeDef {id:EdgeId(0),from:LocationId(0),to:LocationId(2),minutes:1,hidden:true,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
        let offered=offers(&view,&content,1);assert_eq!(offered.len(),1);
        let Act::Propose {to,proposal:Proposal::Exchange {give,want,..},..}=&offered[0].act else {panic!("paid route must be an exchange");};
        assert_eq!(*to,PlayerId(1));
        assert_eq!(give.goods,vec![Good::Fact {fact:FactRef {kind:FactKindId(0),a:2,b:0}},Good::Fact {fact:FactRef {kind:FactKindId(1),a:0,b:1}},Good::Fact {fact:FactRef {kind:FactKindId(1),a:1,b:2}}]);
        assert_eq!(want.goods,vec![Good::Col {amount:80}]);
        assert!(view.beliefs.is_empty(),"advertisement construction must not change the speaker's knowledge");
        let proposal=if let Act::Propose {proposal,..}=&offered[0].act {proposal.clone()}else{unreachable!()};
        view.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:view.me.id,recipient:PlayerId(1),proposal,state:CommitmentState::Proposed,obligations:vec![],offered_items:vec![],window:None,location:Some(view.me.location)});
        assert!(offers(&view,&content,1).is_empty(),"an active exchange suppresses another navigation offer to that buyer");
    }

    #[test]
    fn kept_fact_sales_suppress_only_the_same_fact_for_the_same_recipient() {
        let (mut content,mut view)=paid_navigation_fixture();
        content.storylets[0].roles[0].requires.clear();
        view.relationships[0].occupation=Some(CareerId(0));
        let kept_fact=FactRef {kind:FactKindId(0),a:0,b:0};
        let other_fact=FactRef {kind:FactKindId(0),a:1,b:0};
        view.beliefs.push(BeliefStatus {retained_confidence:Permille::new(300),evidence:Default::default(),fact:other_fact.clone(),value:1,
            confidence:Permille::new(300),source:BeliefSource::Observed,learned:SimTime::ZERO,last_confirmed:SimTime::ZERO,hops:0});
        let mut other=view.here.players[0].clone();other.player=PlayerId(2);view.here.players.push(other);
        let mut relationship=view.relationships[0].clone();relationship.player=PlayerId(2);view.relationships.push(relationship);
        view.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:view.me.id,recipient:PlayerId(1),
            proposal:Proposal::Exchange {give:Bundle {goods:vec![Good::Fact {fact:kept_fact.clone()}]},want:Bundle {goods:vec![Good::Col {amount:20}]},at:view.me.location,
                window:Window {start:SimTime::ZERO,end:SimTime(1440)}},state:CommitmentState::Kept,obligations:vec![],offered_items:vec![],window:None,location:Some(view.me.location)});
        let sales:Vec<_>=offers(&view,&content,1).iter().filter_map(|opportunity| {
            let to=*opportunity.cast.get(1)?;
            let Act::Propose {proposal:Proposal::Exchange {give,..},..}=&opportunity.act else {return None;};
            let Good::Fact {fact}=give.goods.first()? else {return None;};
            Some((to,fact.clone()))
        }).collect();
        assert!(sales.contains(&(PlayerId(1),other_fact)));
        assert!(!sales.contains(&(PlayerId(1),kept_fact.clone())));
        assert!(sales.contains(&(PlayerId(2),kept_fact)));
    }

    #[test]
    fn paid_navigation_offer_requires_publishable_room_and_open_credible_route() {
        let (content,view)=paid_navigation_fixture();
        let mut blocked=view.clone();blocked.map.ways[1].open=false;
        assert!(offers(&blocked,&content,1).is_empty(),"a barred mapped stair cannot be advertised as open");
        let mut perceived=view.clone();perceived.map.ways.clear();perceived.here.routes.push(RouteStatus {to:LocationId(2),minutes:1,fee:0});
        assert!(offers(&perceived,&content,1).is_empty(),"a perceived shortcut without a held claim cannot be sold");
        let mut told=view.clone();told.map.ways.pop();
        told.beliefs.push(BeliefStatus {retained_confidence:Permille::new(299),evidence:Default::default(),fact:FactRef {kind:FactKindId(1),a:1,b:2},value:30,confidence:Permille::new(299),source:BeliefSource::Told {source:PlayerId(2)},learned:SimTime::ZERO,last_confirmed:SimTime::ZERO,hops:1});
        assert!(offers(&told,&content,1).is_empty(),"an untrusted route cannot complete the proof");
        told.beliefs[0].confidence=Permille::new(300);assert_eq!(offers(&told,&content,1).len(),1,"a credible held claim may complete the proof");
        let mut denied=view.clone();denied.map.ways.pop();denied.map.places.pop();
        denied.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind:FactKindId(0),a:2,b:0},value:-1,confidence:Permille::ONE,source:BeliefSource::Observed,learned:SimTime::ZERO,last_confirmed:SimTime::ZERO,hops:0});
        assert!(offers(&denied,&content,1).is_empty(),"the seller must positively hold that the room exists");
        let mut unknown=view.clone();unknown.map=MapStatus::default();
        assert!(offers(&unknown,&content,1).is_empty(),"an unheld boss room cannot be invented");
        let mut untrusted=view.clone();untrusted.relationships[0].trust=-1;
        assert!(offers(&untrusted,&content,1).is_empty());
        let mut other=view.clone();other.relationships[0].occupation=Some(CareerId(0));
        assert!(offers(&other,&content,1).is_empty(),"the authored role requires a known frontliner");
        let mut generic=content.clone();generic.storylets[0].roles[0].requires.clear();
        let sale=offers(&other,&generic,1);let Act::Propose {proposal:Proposal::Exchange {give,..},..}=&sale[0].act else {panic!("generic fact exchange");};
        assert_eq!(give.goods,vec![Good::Fact {fact:FactRef {kind:FactKindId(0),a:0,b:0}}],"non-frontliner sales retain their generic single-fact selection");
    }

    #[test]
    fn paid_navigation_offer_does_not_trim_an_oversized_route() {
        let (mut content,mut view)=paid_navigation_fixture();let template=content.locations[1].clone();
        for id in 3..17 {content.locations.push(a2_content::LocationDef {id:LocationId(id),name:format!("place-{id}"),..template.clone()});}
        content.bosses[0].location=LocationId(16);view.map.places=vec![LocationId(0),LocationId(16)];
        view.map.ways=(0..16).map(|id|MapWay {from:LocationId(id),to:LocationId(id+1),minutes:10,open:true}).collect();
        assert!(offers(&view,&content,1).is_empty(),"sixteen edges plus the room exceed the complete advertisement bound");
        content.bosses[0].location=LocationId(15);view.map.places=vec![LocationId(0),LocationId(15)];view.map.ways.pop();
        let sale=offers(&view,&content,1);let Act::Propose {proposal:Proposal::Exchange {give,..},..}=&sale[0].act else {panic!("complete navigation exchange");};
        assert_eq!(give.goods.len(),16,"fifteen edges and the room fit the existing fact budget");
    }

    #[test]
    fn paid_navigation_claims_are_learned_only_after_payment_and_presence() {
        let (navigation,_)=paid_navigation_fixture();let mut content=crate::tests::fixture();
        content.locations=navigation.locations;content.bosses=navigation.bosses;content.facts=navigation.facts;content.careers=navigation.careers;content.storylets=navigation.storylets;content.tuning.gossip_facts=0;
        for name in ["commitment-kept","fair-trade"] {content.rel_rules.push(a2_content::RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:name.into(),trust:0,affinity:0,respect:0,familiarity:0,memory:false});}
        content.edges=vec![a2_content::EdgeDef {id:EdgeId(0),from:LocationId(0),to:LocationId(1),minutes:20,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always},a2_content::EdgeDef {id:EdgeId(1),from:LocationId(1),to:LocationId(2),minutes:30,hidden:true,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always}];
        let mut world=crate::World::new(&content,&a2_battle::BattlePack::default(),1);world.queue.clear();world.decision_queue.clear();
        world.players[0].mind.career=Some(CareerId(0));world.players[1].mind.career=Some(CareerId(1));
        world.players[0].map.show(LocationId(2));world.players[0].map.draw(EdgeId(1),true);
        world.players[0].relations.push(crate::state::Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(1),trust:a2_base::fixed::Signed::new(600),affinity:a2_base::fixed::Signed::new(100),respect:Permille::ZERO,familiarity:Permille::ZERO,friend:false,memories:vec![],seen:None,last_contact:0,dead:false,occupation:Some(CareerId(1))});
        let offer=offers(&world.observe(PlayerId(0)),&world.content,1).pop().expect("held navigation advertisement");
        let Act::Propose {to,proposal,via}=offer.act else {panic!("exchange advertisement");};
        let key=crate::state::FactKey {kind:FactKindId(1),a:1,b:2};
        let wallets=(world.players[0].wallet,world.players[1].wallet);
        world.propose(PlayerId(0),to,proposal,via).unwrap();
        assert!(world.knowledge_of(PlayerId(1),&key).is_none(),"the proposal advertises keys, not the claimed route value");
        assert_eq!((world.players[0].wallet,world.players[1].wallet),wallets);
        world.players[1].body.location=LocationId(1);
        let message=*world.players[1].standing.inbox.last().unwrap();world.reply(PlayerId(1),message,true).unwrap();
        world.settle_commitments(PlayerId(0));
        assert!(world.knowledge_of(PlayerId(1),&key).is_none(),"acceptance without both people's presence cannot deliver navigation");
        assert_eq!((world.players[0].wallet,world.players[1].wallet),wallets);
        world.players[1].body.location=LocationId(0);world.players[1].wallet=0;world.settle_commitments(PlayerId(1));
        assert!(world.knowledge_of(PlayerId(1),&key).is_none(),"both people's presence without payment cannot deliver navigation");
        world.players[1].wallet=wallets.1;world.settle_commitments(PlayerId(1));
        assert_eq!(world.players[1].beliefs.iter().find(|b|b.key==key).unwrap().value,30);
        assert!(!world.players[1].map.has_way(EdgeId(1)),"a sold route is a belief until the buyer walks it");
        assert!(!world.players[1].map.shows(LocationId(2)),"buying room knowledge does not chart an unvisited room");
        assert_eq!((world.players[0].wallet,world.players[1].wallet),(wallets.0+80,wallets.1-80));
        world.settle_commitments(PlayerId(1));assert_eq!((world.players[0].wallet,world.players[1].wallet),(wallets.0+80,wallets.1-80),"a closed exchange cannot pay twice");
        assert_eq!(world.players.iter().map(|p|u64::from(p.wallet)).sum::<u64>()+world.money_sinks,world.money_initial+world.money_sources);
    }

    #[test]
    fn borrowed_matching_preserves_owned_offers_for_each_subjective_view() {
        let content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        let world = crate::World::new(&content, &a2_battle::BattlePack::default(), 42);
        for player in &world.players {
            let owned = world.observe_state(player.id);
            let borrowed = world.observe_view_minding(player.id, player.mind.status());
            let expected = super::offers(&owned, &world.content, world.seed);
            assert_eq!(offers_view(&borrowed, &world.content, world.seed), expected, "player {}", player.id.0);
            for storylet in &content.storylets {
                let expected: Vec<_> = expected.iter().filter(|offer| offer.storylet == storylet.id).cloned().collect();
                assert_eq!(offers_for_storylet_view(&borrowed, &world.content, world.seed, storylet.id), expected);
            }
        }
    }

    #[test]
    fn a_signup_offer_requires_the_selected_organizers_complete_reachable_call() {
        let (mut content,mut view)=fixture();
        for id in 0..8 {content.locations.push(a2_content::LocationDef {id:LocationId(id),name:format!("place-{id}"),kind:a2_content::LocationKind::Town,safe:true,level_min:1,level_max:8,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:Vec::new(),monument:false});}
        content.bosses.push(a2_content::BossDef {id:BossId(0),name:"boss".into(),location:LocationId(7),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:100,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:0});
        for (id,name,value) in [(1,"raid-meeting",FactType::Time),(2,"raid-meeting-location",FactType::Location)] {let mut definition=content.facts[0].clone();definition.id=FactKindId(id);definition.name=name.into();definition.args=vec![FactType::Boss,FactType::Player];definition.value=value;content.facts.push(definition);}
        content.storylets[0].offer=Some(OfferKind::RaidSignup);view.here.routes.push(RouteStatus {fee:0,to:LocationId(2),minutes:20});
        for (kind,value) in [(1,120),(2,0)] {view.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(kind),a:0,b:2},value,..view.beliefs[0].clone()});}
        content.resolve_runtime().unwrap();let cast=[view.me.id,PlayerId(1)];let facts=OfferFacts::default();
        let offer=|view:&Observation|build(&crate::view::AgentView::from_observation(view),&content,&content.storylets[0],&cast,&facts);
        assert!(offer(&view).is_none(),"another organizer's route cannot justify this signup");
        for (kind,value) in [(1,160),(2,7)] {view.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(kind),a:0,b:1},value,..view.beliefs[0].clone()});}
        assert!(offer(&view).is_none(),"this organizer's meeting has no known route");
        view.beliefs.iter_mut().find(|belief|belief.fact.kind==FactKindId(2)&&belief.fact.b==1).unwrap().value=0;
        assert!(matches!(offer(&view),Some(Act::Propose {to:PlayerId(1),proposal:Proposal::RaidSignup {boss:BossId(0)},..})));
        view.beliefs.iter_mut().find(|belief|belief.fact.kind==FactKindId(1)&&belief.fact.b==1).unwrap().confidence=Permille::ZERO;
        assert!(offer(&view).is_none(),"both parts of the call require sufficient confidence");
    }

    #[test]
    fn raid_announcement_offers_yield_to_a_known_reachable_meeting() {
        let (mut content, mut view) = fixture();
        content.bosses.push(a2_content::BossDef { id: BossId(0), name: "boss".into(), location: LocationId(7), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:8,raid_min_size:0 });
        content.storylets[0].offer = Some(OfferKind::AnnounceRaid);
        content.storylets[0].roles.clear();
        content.storylets[0].requires = vec!["can-recruit-raid".into()];
        view.me.level = 8;
        content.careers.push(a2_content::CareerDef { id: CareerId(0), name: "frontliner".into(), slot: None, goals: vec![], considerations: vec![] ,settled:None});
        view.mind.career = Some(CareerId(0));
        assert!(offers(&view, &content, 42).is_empty());
        for id in 0..8 {
            content.locations.push(a2_content::LocationDef { id: LocationId(id), name: format!("place-{id}"), kind: a2_content::LocationKind::Town, safe: true, level_min: 1, level_max: 8, hidden: false, difficulty: 0, inn_price: 0, encounter_table: None, encounters_per_hour: 0, spawn_pool: 0, respawn_per_hour: 0, tavern_sessions: vec![], monument: false });
        }
        view.here.routes.push(RouteStatus {fee:0, to: LocationId(7), minutes: 60 });
        assert_eq!(offers(&view, &content, 42).len(), 1);
        for (id, name, value) in [(1, "raid-meeting-location", 0), (2, "raid-meeting", 120)] {
            let mut definition = content.facts[0].clone();
            definition.id = FactKindId(id);
            definition.name = name.into();definition.args=vec![FactType::Boss,FactType::Player];definition.value=if id==1 {FactType::Location}else{FactType::Time};
            content.facts.push(definition);
            view.beliefs.push(BeliefStatus { fact: FactRef { kind: FactKindId(id), a: 0, b: 1 }, value, ..view.beliefs[0].clone() });
        }
        assert!(offers(&view, &content, 42).is_empty());
        view.here.players.clear();
        assert!(offers(&view, &content, 42).is_empty(), "a known reachable meeting can be sought while its caller is elsewhere");
    }

    #[test]
    fn a_call_is_answered_only_by_someone_who_holds_a_way_that_reaches_its_muster_in_time() {
        let (mut content, mut view) = fixture();
        content.bosses.push(a2_content::BossDef { id: BossId(0), name: "boss".into(), location: LocationId(7), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:0,raid_min_size:0 });
        for id in 0..8 {
            content.locations.push(a2_content::LocationDef { id: LocationId(id), name: format!("place-{id}"), kind: a2_content::LocationKind::Town, safe: true, level_min: 1, level_max: 8, hidden: false, difficulty: 0, inn_price: 0, encounter_table: None, encounters_per_hour: 0, spawn_pool: 0, respawn_per_hour: 0, tavern_sessions: vec![], monument: false });
        }
        for (id,name,value) in [(1,"raid-meeting",FactType::Time),(2,"raid-meeting-location",FactType::Location)] {let mut definition=content.facts[0].clone();definition.id=FactKindId(id);definition.name=name.into();definition.args=vec![FactType::Boss,FactType::Player];definition.value=value;content.facts.push(definition);}
        content.resolve_runtime().unwrap();
        content.storylets[0].offer = Some(OfferKind::RaidSignup);
        let start = now(&AgentView::from_observation(&view)).0 + 120;
        // The muster is at place 3, two hours off, and the caller stands beside them.
        view.beliefs.push(BeliefStatus { fact: FactRef { kind: FactKindId(1), a: 0, b: 1 }, value: i32::try_from(start).unwrap(), ..view.beliefs[0].clone() });
        view.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(2),a:0,b:1},value:3,..view.beliefs[0].clone()});
        let answered = |view: &Observation| build(&AgentView::from_observation(view), &content, &content.storylets[0], &[PlayerId(0), PlayerId(1)], &OfferFacts::default());
        assert_eq!(answered(&view), None, "no way to the place is known");
        view.here.routes.push(RouteStatus {fee:0, to: LocationId(3), minutes: 121 });
        assert_eq!(answered(&view), None, "the way known gets there after it has gathered");
        view.here.routes[0].minutes = 120;
        assert_eq!(answered(&view), Some(Act::Propose { to: PlayerId(1), proposal: Proposal::RaidSignup { boss: BossId(0) }, via: Some(StoryletId(0)) }));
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
        view.mind.intention = Some(IntentionStatus { goal: 0, method: MethodId(0),
            step: 0, steps: [BoundStep::Action(Action::Hunt { hours: 1 })].into(), last_step_at: SimTime::ZERO,
            assumptions: [].into(), utility: 1, started: SimTime::ZERO, protected_until: SimTime::ZERO, failures: 0, reasons: [].into() });
        assert_eq!(offers(&view, &content, 42).len(), 1);
        view.me.party = Some(PartyStatus { id: PartyId(0), suspended: false,
            leader: PlayerId(0),
            members: vec![PlayerId(0), PlayerId(2)], next_action: None });
        assert_eq!(offers(&view, &content, 42).len(), 1);
        view.me.party.as_mut().unwrap().leader = PlayerId(2);
        assert!(offers(&view, &content, 42).is_empty());
        view.me.party.as_mut().unwrap().leader = PlayerId(0);
        view.me.party.as_mut().unwrap().suspended = true;
        assert!(offers(&view, &content, 42).is_empty());
        view.me.party.as_mut().unwrap().suspended = false;
        view.me.party.as_mut().unwrap().members = (0..6).map(PlayerId).collect();
        assert!(offers(&view, &content, 42).is_empty());
    }

    #[test]
    fn party_offer_uses_own_relationship_willingness_and_can_recover_without_forgetting() {
        let (mut content,mut view)=fixture();content.storylets[0].offer=Some(OfferKind::InviteParty);content.storylets[0].roles[0].requires.push("trustworthy".into());
        view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:view.here.players[0].player,trust:0,affinity:-20,respect:0,familiarity:Permille::new(100),friend:false,memories:vec![MemoryStatus {kind:"refused-my-proposal".into(),event:EventId(0),time:SimTime::ZERO,weight:10,text:"declined".into()}],seen:None,dead:false,occupation:None});
        view.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player:PlayerId(2),level:1,weapon:None,party:None,raid:None, missing_parts: Vec::new()});
        let eligible=offers(&view,&content,42);assert_eq!(eligible.len(),1);assert_eq!(eligible[0].cast[1],PlayerId(2));assert_eq!(offers_for_storylet(&view,&content,42,StoryletId(0)),eligible);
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
        content.facts.push(FactKindDef {id:FactKindId(1),name:"standing".into(),args:vec![FactType::Player],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::new(800),decay_per_day:0,floor:100,cap:40,price:0,lie_allowed:false,truth:None,track:false});
        let mut status=view.beliefs[0].clone();status.fact=FactRef {kind:FactKindId(1),a:9,b:0};view.beliefs.push(status);
        let matches=offers(&view,&content,42);
        let Act::Tell {facts,..}=&matches[0].act else{panic!("shared information offer");};
        assert_eq!(facts[0].fact.kind,FactKindId(0));
        view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:PlayerId(9),affinity:0,trust:0,respect:0,familiarity:Permille::ZERO,friend:false,memories:vec![MemoryStatus {kind:"saved".into(),event:EventId(0),time:SimTime::ZERO,weight:1000,text:"remembered help".into()}],seen:None,dead:false,occupation:None});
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
    fn candidate_membership_preserves_sampling_and_source_order_in_large_neighborhoods() {
        let (mut content, mut view) = fixture();
        // Someone here is known to be dead: no offer is made to them.
        view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: PlayerId(8), trust: 0, affinity: 0, respect: 0, familiarity: Permille::ZERO, friend: false, memories: vec![], seen: None, dead: true, occupation: None });
        view.here.players = (1..=1000).rev().map(|id| PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(id), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        view.here.players.push(view.here.players[0].clone());
        for id in (500..=1500).rev() {
            view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: PlayerId(id), trust: -1, affinity: 0, respect: 0,
                familiarity: Permille::ZERO, friend: id % 2 == 0, memories: vec![], seen: None, dead: false, occupation: None });
        }
        content.resolve_runtime().unwrap();
        let borrowed = AgentView::from_observation(&view);
        let index = CandidateIndex::new(&borrowed, &content);
        for selector in [Selector::NearbyPlayer, Selector::Friend] {
            let mut expected: Vec<_> = if selector == Selector::NearbyPlayer {
                view.here.players.iter().map(|present| present.player).collect()
            } else {
                view.relationships.iter().filter(|edge| edge.friend).map(|edge| edge.player).collect()
            };
            expected.sort();
            expected.dedup();
            expected.retain(|id| *id != view.me.id && *id != PlayerId(8));
            let mut rng = crate::rng::stream(42, crate::rng::RngTag::Storylet, u64::from(view.me.id.0), u64::from(now(&AgentView::from_observation(&view)).0));
            for position in 0..CANDIDATES_PER_ROLE {
                let selected = rng.range(position as u32, expected.len() as u32) as usize;
                expected.swap(position, selected);
            }
            expected.truncate(CANDIDATES_PER_ROLE);
            expected.sort();
            assert_eq!(index.candidates(selector, 42).iter().map(|player| **player).collect::<Vec<_>>(), expected);
        }
        assert_eq!(index.known().len(), 1249);
        assert!(index.trust(PlayerId(1000)) == Some(-1));
        assert!(index.trust(PlayerId(1501)).is_none());
    }

    fn scan_candidates(view: &AgentView<'_>, content: &Content, selector: Selector, seed: u64) -> Vec<PlayerId> {
        let mut known: Vec<_> = view.here.players.iter().map(|present| present.player).collect();
        known.extend(view.relationships.iter().filter(|edge| edge.friend).map(|edge| edge.player));
        known.sort();
        known.dedup();
        known.retain(|player| *player != view.me.id && !view.relationships.iter().any(|edge| edge.player == *player && edge.dead));
        known.retain(|player| match selector {
            Selector::NearbyPlayer => view.here.players.iter().any(|present| present.player == *player),
            Selector::Friend => view.relationships.iter().any(|edge| edge.player == *player && edge.friend),
            Selector::KnownSmith => occupation(view, content, *player, CareerName::Smith),
            Selector::KnownBuyer => occupation(view, content, *player, CareerName::Smith) || occupation(view, content, *player, CareerName::Merchant),
            Selector::KnownRaidOrganizer => known_boss(view,content).is_some_and(|boss|
                fact(view,content,FactName::RaidMeeting,u32::from(boss.0),player.0).is_some_and(|held|u32::try_from(held.value).is_ok_and(|start|start>now(view).0))
                    &&fact(view,content,FactName::RaidMeetingLocation,u32::from(boss.0),player.0).is_some()),
            unknown => panic!("unsupported test selector {}", unknown.name()),
        });
        if known.len() > CANDIDATES_PER_ROLE {
            let mut rng = crate::rng::stream(seed, crate::rng::RngTag::Storylet, u64::from(view.me.id.0), u64::from(now(view).0));
            for index in 0..CANDIDATES_PER_ROLE {
                let selected = rng.range(index as u32, known.len() as u32) as usize;
                known.swap(index, selected);
            }
            known.truncate(CANDIDATES_PER_ROLE);
            known.sort();
        }
        known
    }

    #[test]
    fn indexed_selectors_match_scanning_with_sparse_beliefs_in_a_crowd() {
        let (mut content, mut view) = fixture();
        for (id, name) in [(0, "smith"), (1, "merchant"), (2, "scout")] {
            content.careers.push(a2_content::CareerDef { id: CareerId(id), name: name.into(), slot: None, goals: vec![], considerations: vec![] ,settled:None});
        }
        for (id,name,value) in [(1,"raid-meeting-location",FactType::Location),(2,"raid-meeting",FactType::Time)] {let mut definition=content.facts[0].clone();definition.id=FactKindId(id);definition.name=name.into();definition.args=vec![FactType::Boss,FactType::Player];definition.value=value;content.facts.push(definition);}
        content.bosses.push(a2_content::BossDef { id: BossId(0), name: "boss".into(), location: LocationId(7), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:0,raid_min_size:0 });
        view.here.players = (1..=1000).rev().map(|id| PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(id), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        for id in (4..=1200).step_by(17) {
            view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: PlayerId(id), trust: -1, affinity: 0, respect: 0,
                familiarity: Permille::ZERO, friend: false, memories: vec![], seen: None, dead: false, occupation: None });
            view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: PlayerId(id), trust: 0, affinity: 0, respect: 0,
                familiarity: Permille::ZERO, friend: true, memories: vec![], seen: None, dead: false, occupation: None });
        }
        // Some of the crowd are known by their trade, some known and of no known trade, and some known to be dead.
        for (index, id) in (1..=1100).step_by(17).enumerate() {
            view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: PlayerId(id), trust: 0, affinity: 0, respect: 0, familiarity: Permille::ZERO, friend: false, memories: vec![],
                seen: None, dead: false, occupation: (index % 5 != 0).then_some(CareerId((index % 3) as u16)) });
        }
        for id in (1..=1100).step_by(101) {
            view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: PlayerId(id), trust: 0, affinity: 0, respect: 0, familiarity: Permille::ZERO, friend: false, memories: vec![], seen: None, dead: true, occupation: None });
        }
        for (kind,value) in [(1,0),(2,120)] {view.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(kind),a:0,b:37},value,..view.beliefs[0].clone()});}
        view.beliefs.sort_by_key(|belief| (belief.fact.kind, belief.fact.a, belief.fact.b));
        content.resolve_runtime().unwrap();
        let borrowed = AgentView::from_observation(&view);
        let index = CandidateIndex::new(&borrowed, &content);
        for selector in [Selector::NearbyPlayer, Selector::Friend, Selector::KnownSmith, Selector::KnownBuyer, Selector::KnownRaidOrganizer] {
            for seed in [1, 42, 1337] {
                assert_eq!(index.candidates(selector, seed).into_iter().copied().collect::<Vec<_>>(),
                    scan_candidates(&borrowed, &content, selector, seed), "selector {selector:?}, seed {seed}");
            }
        }
        assert_eq!(index.trust(PlayerId(4)), Some(-1));
    }

    #[test]
    fn role_selectors_follow_subjective_occupations_and_remote_friends() {
        let (mut content, mut view) = fixture();
        for (id, name) in [(0, "smith"), (1, "merchant"), (2, "scout")] {
            content.careers.push(a2_content::CareerDef { id: CareerId(id), name: name.into(), slot: None, goals: vec![], considerations: vec![] ,settled:None});
        }
        for (id,name,value) in [(1,"raid-meeting-location",FactType::Location),(2,"raid-meeting",FactType::Time)] {let mut definition=content.facts[0].clone();definition.id=FactKindId(id);definition.name=name.into();definition.args=vec![FactType::Boss,FactType::Player];definition.value=value;content.facts.push(definition);}
        content.bosses.push(a2_content::BossDef { id: BossId(0), name: "boss".into(), location: LocationId(7), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:0,raid_min_size:0 });
        view.here.players = (1..=3).map(|id| PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(id), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        // Three people here are known by their trade, and two friends elsewhere by theirs.
        for (player, career) in [(1, 0), (2, 1), (3, 2), (4, 0), (5, 1)] {
            view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: PlayerId(player), trust: 0, affinity: 0, respect: 0,
                familiarity: Permille::ZERO, friend: player >= 4, memories: vec![], seen: None, dead: false, occupation: Some(CareerId(career)) });
        }
        for (kind,value) in [(1,0),(2,120)] {view.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(kind),a:0,b:4},value,..view.beliefs[0].clone()});}
        content.resolve_runtime().unwrap();
        let borrowed = AgentView::from_observation(&view);
        let index = CandidateIndex::new(&borrowed, &content);
        let selected = |selector| index.candidates(selector, 42).into_iter().copied().collect::<Vec<_>>();
        assert_eq!(selected(Selector::NearbyPlayer), vec![PlayerId(1), PlayerId(2), PlayerId(3)]);
        assert_eq!(selected(Selector::Friend), vec![PlayerId(4), PlayerId(5)]);
        assert_eq!(selected(Selector::KnownSmith), vec![PlayerId(1), PlayerId(4)]);
        assert_eq!(selected(Selector::KnownBuyer), vec![PlayerId(1), PlayerId(2), PlayerId(4), PlayerId(5)]);
        assert_eq!(selected(Selector::KnownRaidOrganizer), vec![PlayerId(4)]);
    }

    #[test]
    fn role_requirements_filter_the_sample_without_replacing_rejected_candidates() {
        let (mut content, mut view) = fixture();
        content.storylets[0].roles[0].requires.push("trustworthy".into());
        view.here.players = (1..=1000).map(|id| PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(id), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        let selected: Vec<_> = {
            let borrowed = AgentView::from_observation(&view);
            let index = CandidateIndex::new(&borrowed, &content);
            index.candidates(Selector::NearbyPlayer, 42).into_iter().copied().collect()
        };
        for player in selected {
            view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player, trust: -1, affinity: 0, respect: 0,
                familiarity: Permille::ZERO, friend: false, memories: vec![], seen: None, dead: false, occupation: None });
        }
        assert!(offers(&view, &content, 42).is_empty());
        for relationship in &mut view.relationships { relationship.trust = 0; }
        assert_eq!(offers(&view, &content, 42).len(), CANDIDATES_PER_ROLE);
    }

    #[test]
    fn crowded_neighborhood_keeps_expansion_bounded_at_large_population() {
        let (mut content, mut view) = fixture();
        let witness = content.storylets[0].roles[0].clone();
        content.storylets[0].roles.push(witness);
        view.here.players = (1..=100_000).map(|id| PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(id), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        let matches = offers(&view, &content, 42);
        assert_eq!(matches.len(), MATCHES_PER_STORYLET);
        assert!(matches.iter().all(|offer| offer.cast.len() == 3 && offer.cast[1] != offer.cast[2]));
        assert_eq!(matches.iter().flat_map(|offer| &offer.cast[1..]).collect::<std::collections::BTreeSet<_>>().len(), CANDIDATES_PER_ROLE);
    }

    #[test]
    fn crowded_offer_casts_sample_beyond_the_lowest_player_ids() {
        let (content, mut view) = fixture();
        view.here.players = (1..=100).map(|id| PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(id), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        let matches = offers(&view, &content, 42);
        assert_eq!(matches.len(), CANDIDATES_PER_ROLE);
        assert!(matches.iter().any(|offer| offer.cast[1].0 > 16));
        assert_eq!(offers(&view, &content, 42), matches);
        assert_ne!(offers(&view, &content, 43), matches);
        assert_eq!(offers_for_storylet(&view, &content, 42, StoryletId(0)), matches);
        view.time.minute_of_day += 1;
        assert_ne!(offers(&view, &content, 42), matches);
    }

    #[test]
    fn local_cast_limit_applies_independently_to_each_storylet() {
        let (mut content, mut view) = fixture();
        view.here.players = (1..=20).map(|id| PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(id), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        for id in 1..5 {
            let mut declaration = content.storylets[0].clone();
            declaration.id = StoryletId(id);
            content.storylets.push(declaration);
        }
        let matches = offers(&view, &content, 42);
        assert_eq!(matches.len(), 5 * CANDIDATES_PER_ROLE);
        assert!(matches.iter().all(|offer| offer.cast[1].0 <= 20));
        assert!(matches.iter().any(|offer| offer.cast[1].0 > 16));
    }

    #[test]
    fn multiple_roles_keep_distinct_casts_and_the_match_budget() {
        let (mut content, mut view) = fixture();
        let mut witness = content.storylets[0].roles[0].clone();
        witness.name = "witness".into();
        content.storylets[0].roles.push(witness);
        view.here.players = (1..=20).map(|id| PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(id), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        let matches = offers(&view, &content, 42);
        assert_eq!(matches.len(), MATCHES_PER_STORYLET);
        assert!(matches.iter().all(|offer| offer.cast.len() == 3 && offer.cast[1] != offer.cast[2]));
        assert!(matches.windows(2).all(|pair| pair[0].cast < pair[1].cast));
        assert!(matches.iter().all(|offer| offer.cast.iter().all(|player| player.0 <= 20)));
        assert_eq!(offers_for_storylet(&view, &content, 42, StoryletId(0)), matches);
    }

    #[test]
    fn claimed_act_validation_preserves_cast_budget_and_cooldown_selection() {
        let (mut content, mut view) = fixture();
        let witness = content.storylets[0].roles[0].clone();
        content.storylets[0].roles.push(witness);
        view.here.players = (1..=20).map(|id| PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(id), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() }).collect();
        let matches = offers(&view, &content, 42);
        assert_eq!(matches.len(), MATCHES_PER_STORYLET);
        for offer in &matches {
            let first = matches.iter().find(|candidate| candidate.act == offer.act).unwrap();
            assert_eq!(matching_offer(&view, &content, 42, StoryletId(0), &offer.act, |_| true).as_ref(), Some(first));
        }
        let selected = &matches[10];
        assert_eq!(matching_offer(&view, &content, 42, StoryletId(0), &selected.act, |offer| offer.cast == selected.cast).as_ref(), Some(selected));
        content.resolve_runtime().unwrap();
        let borrowed = AgentView::from_observation(&view);
        let index = CandidateIndex::new(&borrowed, &content);
        let to = **index.candidates(Selector::NearbyPlayer, 42).last().unwrap();
        let Act::Tell { facts, via, .. } = matches[0].act.clone() else { panic!("gossip offer"); };
        let excluded = Act::Tell { to, facts, incidents:Vec::new(),via };
        assert!(matches.iter().all(|offer| offer.act != excluded));
        assert!(matching_offer(&view, &content, 42, StoryletId(0), &excluded, |_| true).is_none());
    }

    #[test]
    fn claimed_storylet_validation_matches_the_full_offer_set() {
        let (mut content, view) = fixture();
        let mut second = content.storylets[0].clone();
        second.id = StoryletId(1);
        content.storylets.push(second);
        let expected: Vec<_> = offers(&view, &content, 42).into_iter().filter(|offer| offer.storylet == StoryletId(1)).collect();
        assert_eq!(offers_for_storylet(&view, &content, 42, StoryletId(1)), expected);
        assert!(offers_for_storylet(&view, &content, 42, StoryletId(u16::MAX)).is_empty());
        content.retired.push(a2_content::RetiredId::Storylet(StoryletId(1)));
        assert!(offers_for_storylet(&view, &content, 42, StoryletId(1)).is_empty());
    }

    /// A second listener standing by, each known to the speaker, the first of whom the speaker is taken to have told the fact.
    fn two_listeners(told_first: bool) -> (Content, Observation) {
        let (mut content, mut view) = fixture();
        content.tuning.presumed_limit = 4;
        let second = PerceivedPlayer { player: PlayerId(2), ..view.here.players[0].clone() };
        view.here.players.push(second);
        for player in [1, 2] {
            let presumed = if told_first && player == 1 { vec![a2_protocol::Presumed { what: a2_protocol::PresumedWhat::Fact { fact: view.beliefs[0].fact.clone(), value: view.beliefs[0].value }, when: SimTime::ZERO }] } else { Vec::new() };
            view.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed,answers:Default::default(),fights:0,player:PlayerId(player),trust:600,affinity:100,respect:0,familiarity:Permille::ZERO,friend:false,memories:vec![],seen:None,dead:false,occupation:None});
        }
        content.resolve_runtime().unwrap();
        (content, view)
    }
    fn told_to(offered: &[Opportunity]) -> Vec<PlayerId> {
        offered.iter().filter_map(|offer| match &offer.act { Act::Tell { to, .. } | Act::Propose { to, .. } => Some(*to), _ => None }).collect()
    }

    #[test]
    fn a_fact_is_left_out_for_the_listener_taken_to_hold_it_and_said_to_another() {
        let (content, view) = two_listeners(true);
        assert_eq!(told_to(&offers(&view, &content, 42)), vec![PlayerId(2)]);
        // At another value it is news again, and with nothing presumed it is said to both.
        let mut changed = view.clone();
        changed.beliefs[0].value = 0;
        assert_eq!(told_to(&offers(&changed, &content, 42)), vec![PlayerId(1), PlayerId(2)]);
        let (content, view) = two_listeners(false);
        assert_eq!(told_to(&offers(&view, &content, 42)), vec![PlayerId(1), PlayerId(2)]);
    }

    #[test]
    fn leaving_out_what_a_listener_holds_still_fills_the_handful_from_what_is_next() {
        let (mut content, mut view) = two_listeners(true);
        content.tuning.gossip_facts = 1;
        let mut second = view.beliefs[0].clone();second.fact.a = 6;view.beliefs.push(second);
        // Of the two, a=6 is the one said first; the first listener is taken to hold it, so is told a=7.
        view.relationships[0].presumed = vec![a2_protocol::Presumed { what: a2_protocol::PresumedWhat::Fact { fact: view.beliefs[1].fact.clone(), value: 1 }, when: SimTime::ZERO }];
        let said: Vec<_> = offers(&view, &content, 42).into_iter().filter_map(|offer| match offer.act { Act::Tell { to, facts, .. } => Some((to, facts[0].fact.a)), _ => None }).collect();
        assert_eq!(said, vec![(PlayerId(1), 7), (PlayerId(2), 6)]);
    }

    fn selling() -> (Content, Observation) {
        let (mut content, view) = two_listeners(true);
        let storylet = &mut content.storylets[0];
        storylet.offer = Some(OfferKind::SellFact);storylet.window_minutes = 1440;storylet.cooldown_minutes = 1440;
        content.resolve_runtime().unwrap();
        (content, view)
    }

    #[test]
    fn a_seller_skips_a_buyer_they_told_and_still_offers_to_one_who_learned_it_elsewhere() {
        let (content, view) = selling();
        let offered = offers(&view, &content, 42);
        // The second buyer may well have learned it from someone else; the seller has no way to know, and asks.
        assert_eq!(told_to(&offered), vec![PlayerId(2)]);
        assert!(matches!(&offered[0].act, Act::Propose { proposal: Proposal::Exchange { give, .. }, .. } if give.goods == vec![Good::Fact { fact: view.beliefs[0].fact.clone() }]));
        // Told at one value and held at another, it is a different thing to sell.
        let mut changed = view.clone();
        changed.beliefs[0].value = 0;
        assert_eq!(told_to(&offers(&changed, &content, 42)), vec![PlayerId(1), PlayerId(2)]);
    }

    #[test]
    fn with_an_empty_ring_every_offer_is_the_one_made_with_no_room_for_presuming() {
        for build in [two_listeners as fn(bool) -> (Content, Observation), |_| selling()] {
            let (mut content, view) = build(false);
            let with_room = offers(&view, &content, 42);
            assert!(!with_room.is_empty());
            content.tuning.presumed_limit = 0;
            assert_eq!(offers(&view, &content, 42), with_room);
        }
    }

    #[test]
    fn a_route_sold_whole_is_skipped_only_for_a_buyer_taken_to_hold_all_of_it() {
        let (mut content, mut view) = paid_navigation_fixture();
        content.tuning.presumed_limit = 4;
        content.edges.push(a2_content::EdgeDef {id:EdgeId(0),from:LocationId(0),to:LocationId(2),minutes:1,hidden:true,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
        content.resolve_runtime().unwrap();
        let route = [FactRef {kind:FactKindId(0),a:2,b:0},FactRef {kind:FactKindId(1),a:0,b:1},FactRef {kind:FactKindId(1),a:1,b:2}];
        let resolved_content = resolved(&content);
        let held: Vec<a2_protocol::Presumed> = route.iter().map(|fact| {
            let value = AgentView::from_observation(&view).knowledge_of(&resolved_content, fact).expect("the seller holds the route").value;
            a2_protocol::Presumed { what: a2_protocol::PresumedWhat::Fact { fact: fact.clone(), value }, when: SimTime::ZERO }
        }).collect();
        assert_eq!(offers(&view, &content, 1).len(), 1);
        view.relationships[0].presumed = held[..2].to_vec();
        assert_eq!(offers(&view, &content, 1).len(), 1, "a buyer who may lack a part is still offered the whole");
        view.relationships[0].presumed = held;
        assert!(offers(&view, &content, 1).is_empty(), "a buyer taken to hold it all is skipped");
    }

    /// The look an offer is checked on leaves out most of what a person sees, so every offer of the shipped pack has to come out of it as it
    /// comes out of a whole look, for everybody in a world that is lived.
    #[test]
    fn every_shipped_offer_is_matched_on_its_own_look_as_on_a_whole_one() {
        let mut content = crate::tests::shipped_pack().clone();
        content.population.count = 150;
        content.resolve_runtime().unwrap();
        assert!(content.storylets.iter().all(|storylet| matches_on_offer_look(&content, storylet)));
        let mut world = crate::World::new(&content, crate::combat::tests::battle_pack(), 7);
        let mut made = vec![0usize; content.storylets.len()];
        let mut same = |world: &crate::World| for person in world.players.iter().filter(|person| person.is_alive()) {
            let mind = person.mind.status();
            let whole = world.borrow_projection(person.id, world.observe_projection(person.id, mind.clone()));
            let few = world.borrow_projection(person.id, world.observe_for_offer(person.id, mind));
            for storylet in &content.storylets {
                let offers = offers_for_storylet_view(&whole, &content, world.seed, storylet.id);
                assert_eq!(offers, offers_for_storylet_view(&few, &content, world.seed, storylet.id), "{} of {:?} at {:?}", storylet.name, person.id, world.time);
                made[storylet.id.index()] += offers.len();
            }
        };
        for at in 1..=24 {
            world.run_until(SimTime(at * 480));
            same(&world);
        }
        // Raids and warnings come later in a life than these days: two who climb stand in the town below the first lord, knowing the way to him,
        // one calls and the other has heard of a call, and each holds something of the other.
        let boss = &content.bosses[content.runtime.boss_order()[0].index()];
        let floor = content.runtime.floor_of(boss.location);
        let town = content.locations.iter().find(|place| place.safe && content.runtime.floor_of(place.id) == floor).unwrap().id;
        let climbs = content.runtime.career(CareerName::Frontliner);
        let pair: Vec<PlayerId> = world.players.iter().filter(|person| person.is_alive()).map(|person| person.id).take(2).collect();
        for (me, other) in [(pair[0], pair[1]), (pair[1], pair[0])] {
            for edge in content.edges.iter().filter(|edge| content.runtime.floor_of(edge.from) == floor && content.runtime.floor_of(edge.to) == floor) { world.chart_way(me, edge); }
            let start = world.time.0 + 600;
            let mut facts = vec![(FactName::LocationExists, u32::from(boss.location.0), 0, 1)];
            if me == pair[1] { facts.extend([(FactName::RaidMeeting, u32::from(boss.id.0), other.0, i32::try_from(start).unwrap()), (FactName::RaidMeetingLocation, u32::from(boss.id.0), other.0, i32::from(town.0))]); }
            for (name, a, b, value) in facts {
                let key = crate::state::FactKey { kind: content.runtime.fact(name).unwrap(), a, b };
                world.learn(me, crate::state::Belief { learned_event: None, evidence: Default::default(), key, value, confidence: a2_base::Permille::ONE, source: crate::state::Source::Observed, hops: 0, learned: world.time, contested: false });
            }
            world.ensure_relationship(me, other).unwrap();
            let person = &mut world.players[me.index()];
            person.activity = None; person.party = None; person.raid = None;
            person.body.location = town; person.body.level = 30; person.mind.career = climbs; person.nerve.stress = 0;
            let edge = person.relations.iter_mut().find(|edge| edge.to == other).unwrap();
            edge.friend = true; edge.dead = false; edge.trust = a2_base::Signed::new(500); edge.affinity = a2_base::Signed::new(500); edge.occupation = climbs;
            let borne_out = content.impressions.iter().find(|impression| impression.name == "borne-out").unwrap().id;
            let incident = IncidentRef { kind: IncidentKindId(0), doer: pair[0], target: Some(pair[1]), day: 1 };
            let about = world.players.iter().map(|person| person.id).find(|id| !pair.contains(id)).unwrap();
            world.players[me.index()].impressions = vec![Impression { impression: borne_out, about, support: std::array::from_fn(|at| (at == 0).then_some(incident)) }];
        }
        same(&world);
        let made: Vec<_> = content.storylets.iter().map(|storylet| (storylet.name.as_str(), made[storylet.id.index()])).collect();
        assert!(made.iter().all(|(_, offers)| *offers > 0), "{made:?}");
    }
    /// A tale that rests is counted without being put together, so what is left and what is counted have to be as if each had been.
    #[test]
    fn tales_that_rest_are_counted_and_left_out_as_if_they_had_been_put_together() {
        use crate::instrumentation::{DecisionTallies, Reason, Stage, Tallies};
        let mut content = crate::tests::shipped_pack().clone();
        content.population.count = 150;
        content.resolve_runtime().unwrap();
        let mut world = crate::World::new(&content, crate::combat::tests::battle_pack(), 7);
        let (mut skipped, mut rested, mut left) = (0u64, 0u64, 0usize);
        for at in 1..=12 {
            world.run_until(SimTime(at * 480));
            for person in world.players.iter().filter(|person| person.is_alive()) {
                let view = world.observe_view_minding(person.id, person.mind.status());
                let tally = |local: &mut DecisionTallies| { let mut tallies = Tallies::new(content.bosses.len()); tallies.merge(local); tallies };
                let mut counted = DecisionTallies::default();
                let offers = world.counted_offer_opportunities_view_cached(&view, &counted, &crate::agent::DeliberationCache::default());
                let mut whole = DecisionTallies::default();
                let every = offers_counted_view_cached(&view, &content, world.seed, &whole, &crate::agent::DeliberationCache::default(), &|_, _| false);
                let some = offers_counted_view_cached(&view, &content, world.seed, &DecisionTallies::default(), &crate::agent::DeliberationCache::default(), &|storylet, cast| world.offer_rests(storylet, cast));
                let kept: Vec<_> = every.iter().filter(|offer| {
                    let available = world.offer_available(offer);
                    whole.note(Stage::OfferCooldown, None, if available { Ok(()) } else { Err(Reason::Duplicate) });
                    available
                }).map(|offer| (offer.storylet, offer.cast.clone(), offer.act.clone())).collect();
                assert_eq!(offers.iter().map(|offer| (offer.storylet, offer.cast.clone(), offer.act.clone())).collect::<Vec<_>>(), kept, "{:?} at {:?}", person.id, world.time);
                let whole = tally(&mut whole);
                assert_eq!(tally(&mut counted), whole, "{:?} at {:?}", person.id, world.time);
                skipped += u64::try_from(every.len() - some.len()).unwrap();
                rested += whole.count(Stage::OfferCooldown).attempts - whole.count(Stage::OfferCooldown).passed;
                left += kept.len();
            }
        }
        assert!(skipped > 100 && rested > skipped && left > 1000, "{skipped} skipped of {rested} at rest, {left} left");
    }
    #[test]
    fn a_storylet_that_weighs_a_consideration_is_matched_on_a_whole_look() {
        let mut content = crate::tests::shipped_pack().clone();
        content.storylets[0].considerations.push(a2_content::WeightedConsideration { consideration: ConsiderationId(0), gate: true });
        assert!(!matches_on_offer_look(&content, &content.storylets[0]));
    }

    #[test]
    fn unknown_predicate_is_rejected_before_matching() {
        let (mut content, _) = fixture();
        content.storylets[0].requires.push("misspelled-requirement".into());
        assert!(content.resolve_runtime().unwrap_err().contains("misspelled-requirement"));
    }
}

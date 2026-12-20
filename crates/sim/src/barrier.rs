//! The minute barrier: companies run on copies of the minute-start world and the barrier
//! merges what they wrote, in company order, so a run does not depend on which worker ran a
//! company. A serial world never enters this module; its scheduler is unchanged.

use std::collections::{BTreeMap, BTreeSet};

use a2_base::ids::{ConditionId, EventId, Minted, MintedId, PlayerId, RecipeId, Rewrite, HoldsIds};
use a2_base::SimTime;

use crate::company_effects::CompanyWork;
use crate::shared::Shared;
use crate::state::{EventKind, ItemInstance};
use crate::world::World;

/// The execution semantics stored in a run; worker budgets do not select the mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum RunMode {#[default] Serial,Barrier}

/// The run's execution semantics, pending decision minute and cumulative barrier counters.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarrierState {
    pub mode: RunMode,
    pub minutes: u64,
    pub units: u64,
    pub merged: u64,
    pub fell_back: u64,
    pub fallback_fields: Shared<BTreeMap<String, u64>>,
    pub late_decisions: u64,
    pub claims: u64,
    pub claim_refusals: u64,
    pub deliveries: u64,
    pub delivery_refusals: u64,
    pub(crate) decisions_at: Option<SimTime>,
    pub(crate) inbox: Vec<(PlayerId, crate::company_effects::Inboxed)>,
    #[serde(skip)] pub(crate) execution:BarrierExecution,
}
#[derive(Clone,Debug)]
pub(crate) struct BarrierExecution {
    pub workers:usize,pub minute_active:bool,pub fame_holders:Shared<BTreeMap<PlayerId,crate::renown::HeldNames>>,
    /// The company whose effects the barrier is delivering: writes to its own people land at once.
    pub delivering:Vec<u32>,
}
impl Default for BarrierExecution {fn default()->Self {Self {workers:1,minute_active:false,fame_holders:Shared::default(),delivering:Vec::new()}}}
impl PartialEq for BarrierExecution {fn eq(&self,_:&Self)->bool {true}}
impl Eq for BarrierExecution {}
/// Remembers a holder whose name contributions must be reckoned once the minute's beliefs are merged.
pub(crate) fn note_fame_holder(world: &mut World, holder: PlayerId, before: crate::renown::HeldNames) { world.barrier.execution.fame_holders.entry(holder).or_insert(before); }

/// Companies with only inbox writes to receive share a copy in groups of this many, taken in
/// leader order, so a minute's copies do not grow with everyone a deed was witnessed by.
const RECEIVING_COMPANIES_PER_COPY: usize = 32;

/// The people a minute's copy runs and what it runs: a company due this minute, or a group of
/// companies that only receive inbox writes, keyed by their lowest leader.
#[derive(Clone)]
struct MinuteCompany {
    leader: PlayerId,
    members: Vec<u32>,
    units: Vec<Unit>,
    writes: Vec<(PlayerId, crate::company_effects::Inboxed)>,
}
impl MinuteCompany {
    fn work(&self) -> usize { self.units.len() + self.writes.len() }
}

/// One piece of a company's due work in a minute.
#[derive(Clone, Copy)]
pub(crate) enum Unit {
    Decide(PlayerId),
    Wake { player: PlayerId, generation: u32, time: SimTime, seq: u64 },
    ConditionEnd { player: PlayerId, condition: ConditionId, until: SimTime, seq: u64 },
}
impl Unit {
    fn scheduled(time:SimTime,seq:u64,event:&EventKind)->Option<(PlayerId,Self)> {
        match *event {
            EventKind::Wake {player,generation}=>Some((player,Self::Wake {player,generation,time,seq})),
            EventKind::ConditionEnd {player,condition,until}=>Some((player,Self::ConditionEnd {player,condition,until,seq})),
            _=>None,
        }
    }
}

/// Where a company's local ids go: its `n`th id of a kind, minted from `base[kind]`, becomes
/// `first[kind] + n`. Ids below the base are the ones the company started with and stay put.
#[derive(Clone, Copy, Debug)]
struct Shifted { first: [u32; Minted::COUNT], base: [u32; Minted::COUNT] }
impl Rewrite for Shifted {
    fn id<I: MintedId>(&self, id: I) -> I {
        let kind = I::KIND as usize;
        let bits = id.bits();
        if bits < self.base[kind] { return id; }
        let placed = self.first[kind].checked_add(bits - self.base[kind]).filter(|placed| *placed < (1 << 31));
        I::from_bits(placed.unwrap_or_else(|| panic!("{:?} ids stay under 2^31", I::KIND)))
    }
}

/// The shared parts of the world as the minute began, by pointer: a company copy that still
/// shares one of these wrote nothing through it.
struct SharedBase {
    work: Shared<crate::bridge::work::Work>,
    active_encounters: Shared<Vec<crate::encounters::ActiveEncounter>>,
    live_episodes: Shared<Vec<crate::encounters::EpisodeContinuation>>,
    episode_transitions: Shared<Vec<crate::lifecycle::EpisodeTransition>>,
    encounter_boundaries: Shared<Vec<crate::encounters::PendingBoundary>>,
    crimes: Shared<crate::crime::CrimeState>,
    violence: Shared<crate::violence::ViolenceState>,
    moments: Shared<Vec<crate::life::whimsy::MomentState>>,
    groups: Shared<Vec<crate::guilds::Group>>,
    items: Shared<Vec<ItemInstance>>,
    parties: Shared<Vec<crate::state::Party>>,
    raids: Shared<Vec<crate::state::Raid>>,
    standing: Shared<crate::state::CommitmentHistory>,
    marriages: Shared<Vec<a2_protocol::MarriageStatus>>,
    locations: Shared<Vec<crate::state::LocationState>>,
    bosses: Shared<Vec<crate::state::BossState>>,
    floors: Shared<Vec<crate::state::FloorState>>,
    market: Shared<Vec<Vec<u32>>>,
    registries: Shared<Vec<crate::renown::RegistryBoard>>,
    wedding_events: Shared<Vec<EventId>>,
    fights: Shared<Vec<crate::bridge::FightRecord>>,
    expeditions: crate::shared::Rows<crate::expedition::Expedition>,
    told: Shared<Vec<a2_base::ids::ExpeditionId>>,
    outings: Shared<crate::expedition::OutingCounts>,
    storylet_cooldowns: Shared<BTreeMap<(a2_base::ids::StoryletId, [u32; 4]), SimTime>>,
    chartered: Shared<Vec<a2_base::ids::GroupId>>,
    guild_deed_totals: Shared<Vec<u64>>,
    episode_company: Shared<crate::attribution::EpisodeCompany>,
    waiting_parties: Shared<crate::social::WaitingParties>,
    combat_metrics: Shared<crate::state::CombatMetrics>,
    misinformation_metrics: Shared<crate::state::MisinformationMetrics>,
    waters: Shared<Vec<crate::life::WaterState>>,
    game: Shared<Vec<crate::life::game::GameStock>>,
    chests: Shared<Vec<crate::life::ChestState>>,
    batches: Shared<Vec<crate::life::Batch>>,
    dwellings: Shared<Vec<crate::life::DwellingState>>,
    taverns: Shared<Vec<crate::life::Tavern>>,
    apprenticeships: Shared<Vec<crate::life::making::apprenticeship::Term>>,
    songs: Shared<Vec<crate::life::songs::Song>>,
    traps: Shared<Vec<crate::dungeon::TrapState>>,
    rooms: Shared<Vec<crate::dungeon::RoomState>>,
    first_made: Shared<Vec<RecipeId>>,
    lots: Shared<Vec<crate::life::Lot>>,
    garden: Shared<crate::life::garden::Gardens>,
    cook_offs: Shared<Vec<crate::life::larder::feast::CookOff>>,
    patronage: Shared<crate::life::patronage::Patronage>,
}
impl SharedBase {
    fn of(world: &World) -> Self {
        Self {
            work: world.work.clone(), active_encounters: world.active_encounters.clone(), live_episodes: world.live_episodes.clone(),
            episode_transitions: world.episode_transitions.clone(), encounter_boundaries: world.encounter_boundaries.clone(),
            crimes: world.crimes.clone(), violence: world.violence.clone(), moments: world.moments.clone(), groups: world.groups.clone(),
            items: world.items.clone(), parties: world.parties.clone(), raids: world.raids.clone(), standing: world.standing.clone(),
            marriages: world.marriages.clone(), locations: world.locations.clone(), bosses: world.bosses.clone(), floors: world.floors.clone(),
            market: world.market.clone(), registries: world.registries.clone(), wedding_events: world.wedding_events.clone(),
            fights: world.fights.clone(), expeditions: world.expeditions.clone(), told: world.told.clone(), outings: world.outings.clone(),
            storylet_cooldowns: world.storylet_cooldowns.clone(),
            chartered: world.chartered.clone(), guild_deed_totals: world.guild_deed_totals.clone(),
            episode_company: world.episode_company.clone(),
            waiting_parties: world.waiting_parties.clone(), combat_metrics: world.combat_metrics.clone(), misinformation_metrics: world.misinformation_metrics.clone(),
            waters: world.waters.clone(), game: world.game.clone(), chests: world.chests.clone(), batches: world.batches.clone(),
            dwellings: world.dwellings.clone(), taverns: world.taverns.clone(), apprenticeships: world.apprenticeships.clone(),
            songs: world.songs.clone(), traps: world.traps.clone(), rooms: world.rooms.clone(), first_made: world.first_made.clone(),
            lots: world.lots.clone(), garden: world.garden.clone(), cook_offs: world.cook_offs.clone(), patronage: world.patronage.clone(),
        }
    }
    fn changed(&self, copy: &World) -> BTreeSet<&'static str> {
        let mut changed = BTreeSet::new();
        macro_rules! shared { ($($field:ident),* $(,)?) => { $(if !copy.$field.shares(&self.$field) { changed.insert(stringify!($field)); })* } }
        shared!(work, crimes, violence, moments, groups,
            items, parties, raids, standing, marriages, locations, bosses, floors, market, registries, wedding_events, fights,
            expeditions, told, outings, storylet_cooldowns, chartered, guild_deed_totals, episode_company,
            waiting_parties, combat_metrics, misinformation_metrics, waters, game, chests, batches, dwellings, taverns,
            apprenticeships, songs, traps, rooms, first_made, lots, cook_offs, patronage);
        if !copy.garden.shares(&self.garden)&&copy.garden!=self.garden {changed.insert("garden");}
        if copy.active_encounters != self.active_encounters { changed.insert("active_encounters"); }
        if copy.live_episodes != self.live_episodes { changed.insert("live_episodes"); }
        if copy.episode_transitions != self.episode_transitions { changed.insert("episode_transitions"); }
        if copy.encounter_boundaries != self.encounter_boundaries { changed.insert("encounter_boundaries"); }
        changed
    }
}

/// What the world held when the minute's companies were copied, for the merge rules that need
/// a delta rather than a pointer: counters and the append-only tails.
struct MinuteBase {
    shared: SharedBase,
    tallies: crate::instrumentation::Tallies,
    ledger: crate::ledger::Ledger,
    money_sources: u64,
    money_sinks: u64,
    combat_metrics: crate::state::CombatMetrics,
    misinformation_metrics: crate::state::MisinformationMetrics,
    chronicle_len: usize,
    propagation_len: usize,
    decision_queue: Vec<PlayerId>,
    items_len: usize,
    lots_len: usize,
    work_count: u32,
    next_episode: u32,
    fight_count: u32,
    expedition_count: u32,
    seq: u64,
    made_best: [u8; crate::life::crafting::CRAFTS.len()],
    ended: Option<crate::state::EndReason>,
}
impl MinuteBase {
    fn of(world: &World) -> Self {
        Self {
            shared: SharedBase::of(world), tallies: world.tallies.clone(), ledger: world.ledger.clone(),
            money_sources: world.money_sources, money_sinks: world.money_sinks,
            combat_metrics: (*world.combat_metrics).clone(), misinformation_metrics: (*world.misinformation_metrics).clone(),
            chronicle_len: world.chronicle.len(), propagation_len: world.propagation.len(),
            decision_queue: world.decision_queue.clone(), items_len: world.items.len(), lots_len: world.lots.len(),
            work_count: world.work.count,
            next_episode: world.next_episode, fight_count: world.fight_count, expedition_count: world.expedition_count, seq: world.seq,
            made_best: world.made_best, ended: world.ended.clone(),
        }
    }
}

type Crew<'a> = a2_base::native_parallel::Crew<'a, CrewJob, CrewDone>;
/// What the barrier's workers do in a minute: run a company on its copy, or free a copy the
/// merge has finished with.
enum CrewJob { Run(MinuteCompany, World), Drop(World) }
type Ran = ((PlayerId, MinuteCompany), Result<(World, Box<CompanyWork>), usize>, usize, crate::place_claims::StockSubmission);
enum CrewDone { Ran(Box<Ran>), Dropped }
fn crew_job(job: CrewJob) -> CrewDone {
    match job {
        CrewJob::Run(company, mut run) => {
            run.receive_company_writes(&company.writes);
            run.run_company_units(&company.units);
            let requests=run.company_work.as_ref().expect("the company owns its requests").stocks.submission().clone();
            let work = run.finish_company_work_checked();
            let count = company.work();
            CrewDone::Ran(Box::new(((company.leader, company), work.map(|work| (run, work)), count, requests)))
        }
        CrewJob::Drop(copy) => { drop(copy); CrewDone::Dropped }
    }
}

/// A field a company's copy may change and the barrier may merge.
fn mergeable(field: &'static str) -> bool {
    matches!(field,
        "players" | "continuations" | "wallet_debits" | "external_consent" | "encounter_owners" | "fame_totals" | "fame_days"
        | "fame_start_days" | "goal_events" | "career_events" | "tallies" | "ledger" | "money_sources" | "money_sinks"
        | "combat_metrics" | "misinformation_metrics" | "chronicle" | "services" | "propagation" | "queue" | "decision_queue"
        | "next_episode" | "fight_count" | "expedition_count" | "seq" | "items" | "lots" | "fights" | "expeditions" | "told"
        | "outings" | "work" | "first_made" | "made_best" | "storylet_cooldowns" | "episode_company" | "parties" | "locations" | "waters")
}

fn changed_fields(base: &MinuteBase, copy: &World) -> BTreeSet<&'static str> {
    let mut changed = base.shared.changed(copy);
    macro_rules! people { ($($field:ident),* $(,)?) => { $(if !copy.$field.written().is_empty() { changed.insert(stringify!($field)); })* } }
    people!(players, continuations, wallet_debits, external_consent, encounter_owners, fame_totals, fame_days, fame_start_days, goal_events, career_events);
    if !copy.chronicle.recorded().is_empty() { changed.insert("chronicle"); }
    if !copy.services.recorded().is_empty() { changed.insert("services"); }
    if copy.propagation.len() != base.propagation_len { changed.insert("propagation"); }
    if !copy.queue.changes().0.is_empty() || !copy.queue.changes().1.is_empty() { changed.insert("queue"); }
    if copy.decision_queue != base.decision_queue { changed.insert("decision_queue"); }
    if copy.tallies != base.tallies { changed.insert("tallies"); }
    if copy.ledger != base.ledger { changed.insert("ledger"); }
    if copy.money_sources != base.money_sources { changed.insert("money_sources"); }
    if copy.money_sinks != base.money_sinks { changed.insert("money_sinks"); }
    if copy.next_episode != base.next_episode { changed.insert("next_episode"); }
    if copy.fight_count != base.fight_count { changed.insert("fight_count"); }
    if copy.expedition_count != base.expedition_count { changed.insert("expedition_count"); }
    if copy.seq != base.seq { changed.insert("seq"); }
    if copy.made_best != base.made_best { changed.insert("made_best"); }
    if copy.ended != base.ended { changed.insert("ended"); }
    changed
}

impl World {
    /// Makes this run take its minutes at a barrier between companies.
    pub fn enable_barrier(&mut self) -> Result<(), String> {
        let workers = match std::env::var("A2_WORKERS") {
            Ok(value) => value.parse::<usize>().ok().filter(|workers| *workers > 0).ok_or_else(|| format!("A2_WORKERS must be a positive integer, not `{value}`"))?,
            Err(std::env::VarError::NotPresent) => 8,
            Err(error) => return Err(format!("A2_WORKERS: {error}")),
        };
        self.enable_barrier_with(workers)
    }
    /// As `enable_barrier`, on an explicit worker count.
    pub fn enable_barrier_with(&mut self, workers: usize) -> Result<(), String> {
        if workers == 0 { return Err("a barrier needs at least one worker".into()); }
        if self.pending.is_some() { return Err("barrier mode cannot start with a pending decision".into()); }
        if self.players.iter().any(|player| matches!(player.controller, crate::Controller::External(_))) {
            return Err("barrier mode has no external controllers; every person decides for themself".into());
        }
        if self.trace_player.is_some() || !self.traced.is_empty() { return Err("barrier mode does not trace decisions".into()); }
        if self.live_encounters { return Err("barrier mode does not run live encounters".into()); }
        if self.tuning_trace.is_some() { return Err("barrier mode does not keep tuning traces".into()); }
        self.barrier.mode = RunMode::Barrier;
        self.barrier.execution.workers = workers;
        Ok(())
    }
    pub fn run_mode(&self)->RunMode {self.barrier.mode}
    pub fn barrier_enabled(&self) -> bool { self.run_mode()==RunMode::Barrier }
    pub fn barrier_report(&self) -> &BarrierState { &self.barrier }
    /// The current worker budget. Restored runs use one worker until explicitly changed.
    pub fn barrier_workers(&self) -> usize { self.barrier.execution.workers }

    /// Runs the next due work as minute batches: outside events serially, then each due
    /// company on its own copy, then the merge in company order.
    pub(crate) fn advance_barrier(&mut self, until: SimTime, budget: u32, stop_after_fallen: Option<usize>) -> (u32, bool) {
        let workers = self.barrier.execution.workers;
        a2_base::native_parallel::with_crew(workers, &crew_job, |crew| self.advance_barrier_with(crew, until, budget, stop_after_fallen))
    }

    fn advance_barrier_with(&mut self, crew: &Crew<'_>, until: SimTime, budget: u32, stop_after_fallen: Option<usize>) -> (u32, bool) {
        let mut work = 0u32;
        let mut stopped = false;
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        loop {
            if work >= budget || self.ended.is_some() || self.pending.is_some() { break; }
            if until.0 == u32::MAX { break; }
            if self.pending.is_none() && self.violence.pending.is_some() { self.service_player_battle(); work = work.saturating_add(1); continue; }
            if let Some(before) = stop_after_fallen && self.decision_queue.is_empty()
                && self.queue.first_key_value().is_none_or(|((at, _), _)| *at > self.time) && self.floor_bosses_fallen() > before { stopped = true; break; }
            let next_queue = self.queue.first_key_value().map(|((at, _), _)| *at);
            let next_decision = (!self.decision_queue.is_empty()).then_some(self.barrier.decisions_at.unwrap_or(self.time));
            let next_receipt = (!self.barrier.inbox.is_empty()).then(|| self.time.plus_minutes(1));
            let next = next_queue.into_iter().chain(next_decision).chain(next_receipt).min();
            if next.is_none_or(|at| at > until) {
                if self.time < until { self.move_clock(until); }
                break;
            }
            if let Some(at) = next && at > self.time { self.move_clock(at); }
            if self.time > until { break; }
            work = work.saturating_add(self.barrier_minute(crew));
            if !self.players.is_empty()&&self.players.iter().all(|person|!person.is_alive()) {self.finish(crate::state::EndReason::AllDead);}
        }
        if self.ended.is_some() {self.standing.commitments.seal_all_terminal();} else {self.standing.commitments.seal_terminal();}
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        (work, stopped)
    }

    /// One minute: outside events, then every company due, then the merge in company order.
    fn barrier_minute(&mut self, crew: &Crew<'_>) -> u32 {
        let minute = self.time;
        self.barrier.execution.minute_active = true;
        let mut companies: BTreeMap<PlayerId, Vec<Unit>> = BTreeMap::new();
        let mut work = 0u32;
        loop {
            let Some(((due, _), _)) = self.queue.first_key_value() else { break; };
            if *due > minute { break; }
            let ((due, seq), event) = self.queue.pop_first().expect("the queue holds the event");
            self.pending_wakes.dequeued(&event);
            self.move_clock(due);
            work = work.saturating_add(1);
            if let Some((player,unit))=Unit::scheduled(due,seq,&event) {
                let leader=self.acting_company(player);
                companies.entry(leader).or_default().push(unit);
            } else {self.dispatch_event(due,seq,event);}
        }
        let due = if self.barrier.decisions_at.is_none_or(|at|at<=minute) {
            self.barrier.decisions_at=None;
            std::mem::take(&mut self.decision_queue)
        } else {Vec::new()};
        for player in due {
            work = work.saturating_add(1);
            let leader = self.acting_company(player);
            companies.entry(leader).or_default().push(Unit::Decide(player));
        }
        let mut received: BTreeMap<PlayerId, Vec<(PlayerId, crate::company_effects::Inboxed)>> = BTreeMap::new();
        for (person, write) in std::mem::take(&mut self.barrier.inbox) {
            received.entry(self.acting_company(person)).or_default().push((person, write));
        }
        if companies.is_empty() && received.is_empty() { self.flush_fame_holders(); return work; }
        self.barrier.minutes = self.barrier.minutes.checked_add(1).expect("barrier minute count fits");
        self.pending_wakes.settle();
        if self.standing.commitments.unfiled() {self.standing.commitments.file_touched();}
        let mut due_companies: Vec<MinuteCompany> = Vec::with_capacity(companies.len());
        for (leader, mut units) in companies {
            units.sort_by_key(|unit| match unit { Unit::Decide(_) => (0, 0), Unit::Wake { seq, .. }|Unit::ConditionEnd {seq,..} => (1, *seq) });
            due_companies.push(MinuteCompany {leader, members: self.company_members(leader), units, writes: received.remove(&leader).unwrap_or_default()});
        }
        let receiving: Vec<_> = std::mem::take(&mut received).into_iter().collect();
        for group in receiving.chunks(RECEIVING_COMPANIES_PER_COPY) {
            let mut members: Vec<u32> = group.iter().flat_map(|(leader, _)| self.company_members(*leader)).collect();
            members.sort_unstable();
            due_companies.push(MinuteCompany {leader: group[0].0, members, units: Vec::new(), writes: group.iter().flat_map(|(_, writes)| writes.iter().cloned()).collect()});
        }
        let mut copies: Vec<(MinuteCompany, World)> = Vec::with_capacity(due_companies.len());
        for company in due_companies {
            let copy = self.company_copy_with(company.members.clone());
            copies.push((company, copy));
        }
        let base = MinuteBase::of(self);
        copies.sort_by_key(|(company, _)| (std::cmp::Reverse(company.work()), company.leader));
        let results: Vec<_> = crew.map(copies.into_iter().map(|(company, copy)| CrewJob::Run(company, copy)).collect()).into_iter()
            .map(|done| match done { CrewDone::Ran(ran) => *ran, CrewDone::Dropped => unreachable!("a company job runs its company") }).collect();
        let mut results=results;
        results.sort_by_key(|((leader, _), _, _,_)| *leader);
        let submitted:Vec<_>=results.iter_mut().map(|((leader,_),_,_,requests)|(*leader,std::mem::take(requests))).collect();
        let mut settlement=crate::place_claims::settle_stock_claims(self.seed,minute,submitted,|resource|match resource {
            crate::place_claims::StockResource::Encounters(place)=>(place,base.shared.locations[place.index()].pool),
            crate::place_claims::StockResource::Water(water)=>(self.content.waters[water.index()].location,base.shared.waters[water.index()].stock),
        });
        self.barrier.claims=self.barrier.claims.checked_add(settlement.claims).expect("claim count fits");
        self.barrier.claim_refusals=self.barrier.claim_refusals.checked_add(settlement.refused).expect("claim refusal count fits");
        let mut deliveries: Vec<Box<CompanyWork>> = Vec::new();
        let mut spent: Vec<World> = Vec::new();
        for ((leader, minute_company), result, count,_) in results {
            let grants=settlement.allocations.remove(&leader).expect("every company has a stock allocation");
            let limited=grants.is_limited();
            self.barrier.units = self.barrier.units.checked_add(u64::try_from(count).expect("unit count fits")).expect("barrier unit count fits");
            match result {
                Ok((mut copy, mut company)) => {
                    let changed = changed_fields(&base, &copy);
                    let unsupported = if limited {Some("stock_claim")}else {changed.iter().find(|field| !mergeable(field)).copied()};
                    if let Some(field) = unsupported {
                        self.barrier.fell_back = self.barrier.fell_back.checked_add(1).expect("fallback count fits");
                        *self.barrier.fallback_fields.entry(field.to_owned()).or_default() += 1;
                        spent.push(copy); drop(company);
                        deliveries.push(self.run_company_on_world(&minute_company, grants));
                    } else if let Err(field) = self.absorb_company(&base, &mut copy, &changed, &mut company) {
                        self.barrier.fell_back = self.barrier.fell_back.checked_add(1).expect("fallback count fits");
                        *self.barrier.fallback_fields.entry(field.to_owned()).or_default() += 1;
                        spent.push(copy); drop(company);
                        deliveries.push(self.run_company_on_world(&minute_company, grants));
                    } else {
                        self.barrier.merged = self.barrier.merged.checked_add(1).expect("merge count fits");
                        spent.push(copy);
                        deliveries.push(company);
                    }
                }
                Err(_) => {
                    self.barrier.fell_back = self.barrier.fell_back.checked_add(1).expect("fallback count fits");
                    *self.barrier.fallback_fields.entry("outsider".to_owned()).or_default() += 1;
                    deliveries.push(self.run_company_on_world(&minute_company, grants));
                }
            }
        }
        crew.map(spent.into_iter().map(CrewJob::Drop).collect());
        drop(base);
        for company in &deliveries { for (holder, before) in &company.fame { self.barrier.execution.fame_holders.entry(*holder).or_insert_with(|| before.clone()); } }
        let mut purchases = Vec::new();
        for mut company in deliveries {
            purchases.append(&mut company.purchases);
            let report = self.deliver_company_effects(*company);
            self.barrier.deliveries = self.barrier.deliveries.checked_add(report.delivered).expect("delivery count fits");
            self.barrier.delivery_refusals = self.barrier.delivery_refusals.checked_add(report.refused).expect("refusal count fits");
        }
        self.deliver_purchase_claims(purchases);
        let next_minute=SimTime(minute.0.checked_add(1).expect("barrier minute fits"));
        while self.queue.first_key_value().is_some_and(|((at,_),_)|*at<=minute) {
            let ((_,seq),event)=self.queue.pop_first().expect("a due event exists");
            self.queue.insert((next_minute,seq),event);
        }
        if !self.decision_queue.is_empty() {
            self.barrier.decisions_at=Some(next_minute);
        }
        self.flush_fame_holders();
        self.barrier.execution.minute_active = false;
        self.settle_copies();
        work
    }

    fn run_company_unit(&mut self, unit: Unit) {
        match unit {
            Unit::Decide(player) => {
                if self.awaits_company_turn(player) {self.decision_queue.push(player);} else {self.decide_player(player);}
            }
            Unit::Wake { player, generation, time, seq } => { self.wake_player(player, generation, time, seq); }
            Unit::ConditionEnd {player,condition,until,..}=>{
                if !self.defer_condition_after_completion(player,condition,until) {self.end_condition(player,condition,until);}
            }
        }
    }

    fn receive_company_writes(&mut self, writes: &[(PlayerId, crate::company_effects::Inboxed)]) {
        for (person, write) in writes { self.receive_inboxed(*person, write.clone()); }
        self.decide_company_ready();
    }

    fn run_company_units(&mut self,units:&[Unit]) {
        for unit in units {self.run_company_unit(*unit);self.decide_company_ready();}
        loop {
            let Some((&(time,seq),event))=self.queue.first_key_value() else {break;};
            if time>self.time {break;}
            let Some((person,unit))=Unit::scheduled(time,seq,event) else {break;};
            if self.is_outsider(person) {break;}
            let (_,event)=self.queue.pop_first().expect("a local event is due");
            self.pending_wakes.dequeued(&event);
            self.run_company_unit(unit);
            self.decide_company_ready();
        }
    }

    fn decide_company_ready(&mut self) {
        let due=std::mem::take(&mut self.decision_queue);
        for person in due {
            if self.is_outsider(person)||self.company_action_is_pending(person)||self.awaits_company_turn(person) {self.decision_queue.push(person);}
            else {self.decide_player(person);}
        }
    }

    fn flush_fame_holders(&mut self) {
        let holders = std::mem::take(&mut self.barrier.execution.fame_holders);
        self.barrier.execution.minute_active = false;
        let holders: Vec<_> = holders.into_inner().into_iter().collect();
        let world = &*self;
        let after = a2_base::native_parallel::map_with_workers(&holders, &|(holder, _)| world.held_fame(*holder), self.barrier.execution.workers);
        for ((_, before), after) in holders.iter().zip(after) { self.change_held_fame(before, &after); }
    }

    fn run_company_on_world(&mut self, minute_company: &MinuteCompany, grants:crate::place_claims::StockAllocation) -> Box<CompanyWork> {
        assert!(self.company_work.is_none(), "the barrier owns company work");
        let mut company=CompanyWork::new(minute_company.members.clone());
        company.stocks=crate::place_claims::StockClaims::Allocated(grants);
        self.company_work = Some(Box::new(company));
        self.receive_company_writes(&minute_company.writes);
        self.run_company_units(&minute_company.units);
        self.company_work.take().expect("the fallback's company work is active")
    }

    fn absorb_company(&mut self, base: &MinuteBase, copy: &mut World, changed: &BTreeSet<&'static str>, company: &mut CompanyWork) -> Result<(), &'static str> {
        macro_rules! conflicts { ($($field:ident),* $(,)?) => { $(if copy.$field.conflicts(&self.$field) { return Err(stringify!($field)); })* } }
        conflicts!(players, continuations, wallet_debits, external_consent, encounter_owners, fame_totals, fame_days, fame_start_days, goal_events, career_events);
        let tallies = copy.tallies.tracked_delta(&base.tallies).map_err(|_| "tallies")?;
        let ledger = copy.ledger.delta(&base.ledger).map_err(|_| "ledger")?;
        let money_sources = copy.money_sources.checked_sub(base.money_sources).ok_or("money_sources")?;
        let money_sinks = copy.money_sinks.checked_sub(base.money_sinks).ok_or("money_sinks")?;
        let next_episode = copy.next_episode.checked_sub(base.next_episode).ok_or("next_episode")?;
        let fight_count = copy.fight_count.checked_sub(base.fight_count).ok_or("fight_count")?;
        let expedition_count = copy.expedition_count.checked_sub(base.expedition_count).ok_or("expedition_count")?;
        let work = if changed.contains("work") { Some(WorkAddition::of(base, copy)?) } else { None };
        if changed.contains("items") && !prefix_mergeable(&self.items, &base.shared.items, &copy.items) { return Err("items"); }
        if changed.contains("lots") && !prefix_mergeable(&self.lots, &base.shared.lots, &copy.lots) { return Err("lots"); }
        let mut expedition_rows=Vec::new();
        let mut removed_expeditions=Vec::new();
        if changed.contains("expeditions") {
            let (before,after)=(&base.shared.expeditions,&copy.expeditions);
            let held_unchanged=|id,at_before:usize| self.expeditions.binary_search_by_key(&id,|held|held.id).is_ok_and(|at|self.expeditions.shares_row(at,before,at_before)||self.expeditions[at]==before[at_before]);
            let (mut at_before,mut at_after)=(0,0);
            loop {
                match (before.get(at_before).map(|row|row.id),after.get(at_after).map(|row|row.id)) {
                    (None,None)=>break,
                    (Some(was),Some(is)) if was==is=>{
                        if !after.shares_row(at_after,before,at_before)&&after[at_after]!=before[at_before] {
                            if !held_unchanged(was,at_before) {return Err("expeditions");}
                            expedition_rows.push(at_after);
                        }
                        at_before+=1;at_after+=1;
                    },
                    (Some(was),is) if is.is_none_or(|is|was<is)=>{
                        if before[at_before].ended.is_none() {
                            if !held_unchanged(was,at_before) {return Err("expeditions");}
                            removed_expeditions.push(was);
                        }
                        at_before+=1;
                    },
                    _=>{expedition_rows.push(at_after);at_after+=1;},
                }
            }
        }
        let mut parties=Vec::new();
        if changed.contains("parties") {
            if self.parties.len()!=base.shared.parties.len()||copy.parties.len()!=base.shared.parties.len() {return Err("parties");}
            for (index,(before,after)) in base.shared.parties.iter().zip(copy.parties.iter()).enumerate() {
                if before!=after {
                    if self.parties[index]!=*before {return Err("parties");}
                    parties.push((index,after.clone()));
                }
            }
        }
        let mut locations=Vec::new();
        if changed.contains("locations") {
            if self.locations.len()!=base.shared.locations.len()||copy.locations.len()!=base.shared.locations.len() {return Err("locations");}
            for (index,(before,after)) in base.shared.locations.iter().zip(copy.locations.iter()).enumerate() {
                if before==after {continue;}
                let held=&self.locations[index];
                if after.replenished!=before.replenished||held.replenished!=before.replenished {return Err("locations");}
                let used=before.pool.checked_sub(after.pool).ok_or("locations")?;
                let mut merged=held.clone();merged.pool=held.pool.checked_sub(used).ok_or("locations")?;
                if after.discovered!=before.discovered {
                    if before.discovered||held.discovered!=before.discovered {return Err("locations");}
                    merged.discovered=after.discovered;
                }
                locations.push((index,merged));
            }
        }
        let mut waters=Vec::new();
        if changed.contains("waters") {
            if self.waters.len()!=base.shared.waters.len()||copy.waters.len()!=base.shared.waters.len() {return Err("waters");}
            for (index,(before,after)) in base.shared.waters.iter().zip(copy.waters.iter()).enumerate() {
                if before==after {continue;}
                let held=&self.waters[index];
                let used=before.stock.checked_sub(after.stock).ok_or("waters")?;
                let mut merged=held.clone();merged.stock=held.stock.checked_sub(used).ok_or("waters")?;
                merged.tally.accumulate_delta(&before.tally,&after.tally).map_err(|()|"waters")?;
                waters.push((index,merged));
            }
        }
        if changed.contains("storylet_cooldowns") && !self.storylet_cooldowns.shares(&base.shared.storylet_cooldowns) { return Err("storylet_cooldowns"); }
        let outings = if changed.contains("outings") { Some(add_outings(&self.outings, &base.shared.outings, &copy.outings).map_err(|_| "outings")?) } else { None };
        self.money_sources.checked_add(money_sources).ok_or("money_sources")?;
        self.money_sinks.checked_add(money_sinks).ok_or("money_sinks")?;
        self.next_episode.checked_add(next_episode).ok_or("next_episode")?;
        self.fight_count.checked_add(fight_count).ok_or("fight_count")?;
        self.expedition_count.checked_add(expedition_count).ok_or("expedition_count")?;
        if let Some(work) = &work {
            self.work.count.checked_add(work.count).ok_or("work")?;
            self.work.cooking.checked_add(work.cooking).ok_or("work")?;
            self.work.fishing.checked_add(work.fishing).ok_or("work")?;
            self.work.stalking.checked_add(work.stalking).ok_or("work")?;
        }
        let shift = self.placement(base);
        copy.rewrite_company_ids(&shift, changed);
        company.rewrite_ids(&shift);
        for index in &expedition_rows { copy.expeditions[*index].rewrite_ids(&shift); }
        for (index, after) in copy.players.written() {
            let before = crate::presence::PresenceFacts::of(&self.players[*index]);
            let after = crate::presence::PresenceFacts::of(after);
            self.presence.reflect(before, after);
        }
        macro_rules! absorb { ($($field:ident),* $(,)?) => { $(let written=copy.$field.take_written();self.$field.absorb(written).expect("company conflicts were checked");)* } }
        absorb!(players, continuations, wallet_debits, external_consent, encounter_owners, fame_totals, fame_days, fame_start_days, goal_events, career_events);
        for (index,party) in parties {self.parties[index]=party;}
        for (index,location) in locations {self.locations[index]=location;}
        for (index,water) in waters {self.waters[index]=water;}
        self.tallies.absorb_delta(&tallies).expect("barrier tally deltas only grow");
        self.ledger.accumulate(&ledger).expect("barrier ledger deltas only grow");
        self.money_sources = self.money_sources.checked_add(money_sources).expect("money sources were checked");
        self.money_sinks = self.money_sinks.checked_add(money_sinks).expect("money sinks were checked");
        self.combat_metrics.absorb(&base.combat_metrics, &copy.combat_metrics).expect("barrier combat metrics only grow");
        absorb_misinformation(&mut self.misinformation_metrics, &base.misinformation_metrics, &copy.misinformation_metrics).expect("barrier misinformation metrics only grow");
        self.next_episode = self.next_episode.checked_add(next_episode).expect("episode ids were checked");
        self.fight_count = self.fight_count.checked_add(fight_count).expect("fight ids were checked");
        self.expedition_count = self.expedition_count.checked_add(expedition_count).expect("expedition ids were checked");
        for event in copy.chronicle.recorded() { self.chronicle.push(event.clone()); }
        let services: Vec<_> = copy.services.recorded().to_vec();
        self.services.absorb(services);
        for mut record in copy.propagation.take_since(base.propagation_len) { record.rewrite_source(&shift); self.propagation.push(record); }
        self.absorb_queue(copy);
        self.decision_queue.extend(copy.decision_queue.iter().copied());
        if changed.contains("items") { self.absorb_items(base, copy); }
        if changed.contains("lots") { self.absorb_lots(base, copy); }
        if changed.contains("fights") { self.absorb_fights(base, copy); }
        if changed.contains("expeditions") || changed.contains("told") { self.absorb_expeditions(copy,&expedition_rows,&removed_expeditions); }
        if let Some(outings) = outings { self.outings = Shared::from(outings); }
        if let Some(work) = work { self.absorb_work(copy, work); }
        if changed.contains("first_made") {
            let mut made: Vec<RecipeId> = self.first_made.iter().copied().chain(copy.first_made.iter().copied()).collect();
            made.sort_unstable();
            made.dedup();
            self.first_made = Shared::from(made);
        }
        for (held, made) in self.made_best.iter_mut().zip(copy.made_best) { *held = (*held).max(made); }
        if changed.contains("storylet_cooldowns") { self.storylet_cooldowns = copy.storylet_cooldowns.clone(); }
        if changed.contains("episode_company") { self.episode_company = copy.episode_company.clone(); }
        Ok(())
    }

    fn placement(&self, base: &MinuteBase) -> Shifted {
        Shifted {
            first: [
                u32::try_from(self.chronicle.len()).expect("chronicle fits"), self.next_episode, self.fight_count, self.expedition_count,
                u32::try_from(self.items.len()).expect("items fit"), u32::try_from(self.lots.len()).expect("lots fit"), self.work.count,
            ],
            base: [
                u32::try_from(base.chronicle_len).expect("chronicle fits"), base.next_episode, base.fight_count, base.expedition_count,
                u32::try_from(base.items_len).expect("items fit"), u32::try_from(base.lots_len).expect("lots fit"), base.work_count,
            ],
        }
    }

    fn rewrite_company_ids(&mut self, shift: &Shifted, changed: &BTreeSet<&'static str>) {
        self.players.rewrite_ids(shift);
        self.continuations.rewrite_ids(shift);
        self.goal_events.rewrite_ids(shift);
        self.career_events.rewrite_ids(shift);
        for event in self.chronicle.recorded_mut() { event.rewrite_ids(shift); }
        if changed.contains("fights") { self.fights.rewrite_ids(shift); }
        if changed.contains("told") { self.told.rewrite_ids(shift); }
        if changed.contains("items") { self.items.rewrite_ids(shift); }
        if changed.contains("lots") { self.lots.rewrite_ids(shift); }
        if changed.contains("work") { self.work.records.rewrite_ids(shift); }
    }

    fn absorb_queue(&mut self, copy: &World) {
        let (own, dropped) = copy.queue.changes();
        if !dropped.is_empty() {
            let dropped: BTreeSet<_> = dropped.iter().copied().collect();
            for due in &dropped { if let Some(event) = self.queue.get(due).cloned() { self.pending_wakes.dequeued(&event); } }
            self.queue.retain(|due, _| !dropped.contains(due));
        }
        let mut own: Vec<_> = own.iter().map(|(due, event)| (*due, event.clone())).collect();
        own.sort_by_key(|(due, _)| *due);
        for ((time, _), event) in own {
            self.seq = self.seq.checked_add(1).expect("scheduler sequence exhausted");
            self.pending_wakes.queued(&event);
            self.queue.insert((time, self.seq), event);
        }
    }

    fn absorb_items(&mut self, base: &MinuteBase, copy: &World) {
        for at in 0..base.items_len {
            if copy.items[at] != base.shared.items[at] { self.items[at] = copy.items[at].clone(); }
        }
        let added: Vec<_> = copy.items[base.items_len..].to_vec();
        self.items.extend(added);
    }

    fn absorb_lots(&mut self, base: &MinuteBase, copy: &World) {
        for at in 0..base.lots_len {
            if copy.lots[at] != base.shared.lots[at] { self.lots[at] = copy.lots[at].clone(); }
        }
        let added: Vec<_> = copy.lots[base.lots_len..].to_vec();
        self.lots.extend(added);
    }

    /// Keeps every fight either side retained, then trims ordinary fights to the pack's bound.
    fn absorb_fights(&mut self, base: &MinuteBase, copy: &World) {
        let mut by_id: BTreeMap<u32, crate::bridge::FightRecord> = self.fights.iter().map(|fight| (fight.id.0, fight.clone())).collect();
        for fight in copy.fights.iter() {
            let before = base.shared.fights.binary_search_by_key(&fight.id, |held| held.id).ok().map(|at| &base.shared.fights[at]);
            if before != Some(fight) { by_id.insert(fight.id.0, fight.clone()); }
        }
        let mut fights: Vec<_> = by_id.into_values().collect();
        let bound = usize::from(self.bridge().retained_fights);
        while fights.iter().filter(|fight| fight.boss.is_none()).count() > bound {
            let least = fights.iter().enumerate().filter(|(_, fight)| fight.boss.is_none())
                .min_by_key(|(_, fight)| (fight.significance, fight.id)).map(|(at, _)| at).expect("ordinary fights are kept");
            fights.remove(least);
        }
        self.fights = Shared::from(fights);
    }

    fn absorb_expeditions(&mut self, copy: &World,rows:&[usize],removed:&[a2_base::ids::ExpeditionId]) {
        let mut told: Vec<u32> = self.told.iter().chain(copy.told.iter()).map(|id| id.0).collect();
        told.sort_unstable();
        told.dedup();
        let untell = |told: &mut Vec<u32>, id: u32| if let Ok(at) = told.binary_search(&id) { told.remove(at); };
        let expeditions = &mut self.expeditions;
        for id in removed { if let Ok(at) = expeditions.binary_search_by_key(id, |expedition| expedition.id) { expeditions.remove(at); } }
        for index in rows {
            let expedition = copy.expeditions.row(*index).clone();
            match expeditions.binary_search_by_key(&expedition.id, |held| held.id) {
                Ok(at) => expeditions.set_shared(at, expedition),
                Err(at) => expeditions.insert_shared(at, expedition),
            }
        }
        for at in 0..expeditions.len() {
            let expedition = &expeditions[at];
            let id = expedition.id.0;
            if expedition.ended.is_some() {
                if expedition.detail.is_none() { untell(&mut told, id); }
                else if told.binary_search(&id).is_err() { expeditions[at].detail = None; }
            } else {
                untell(&mut told, id);
            }
        }
        let told_limit = usize::from(self.content.expeditions.told);
        while told.len() > told_limit {
            let least = expeditions.iter().filter(|expedition| told.binary_search(&expedition.id.0).is_ok())
                .min_by_key(|expedition| (expedition.significance, expedition.id)).map(|expedition| expedition.id.0).expect("a told expedition is kept");
            untell(&mut told, least);
            let held = expeditions.iter().position(|expedition| expedition.id.0 == least);
            if let Some(at) = held { expeditions[at].detail = None; }
        }
        let kept = usize::from(self.content.expeditions.kept);
        while expeditions.iter().filter(|expedition| expedition.ended.is_some()).count() > kept {
            let least = expeditions.iter().filter(|expedition| expedition.ended.is_some())
                .min_by_key(|expedition| (expedition.significance, expedition.id)).map(|expedition| expedition.id.0).expect("ended expeditions are kept");
            expeditions.retain(|expedition| expedition.id.0 != least);
            untell(&mut told, least);
        }
        self.told = Shared::from(told.into_iter().map(a2_base::ids::ExpeditionId).collect::<Vec<_>>());
    }

    fn absorb_work(&mut self, copy: &World, work: WorkAddition) {
        let mut records: BTreeMap<u32, crate::bridge::work::Record> = self.work.records.iter().map(|record| (record.id.0, record.clone())).collect();
        for record in &copy.work.records { records.insert(record.id.0, record.clone()); }
        let mut records: Vec<_> = records.into_values().collect();
        let bound = usize::from(self.bridge().retained_fights);
        while records.len() > bound {
            let kind = |subject: crate::bridge::work::Subject| match subject {
                crate::bridge::work::Subject::Recipe(_) => 0,
                crate::bridge::work::Subject::Fish(_) => 1,
                crate::bridge::work::Subject::Game(_) => 2,
            };
            let remove = records.iter().enumerate().find(|(_, record)| records.iter().filter(|other| kind(other.subject) == kind(record.subject)).count() > 1).map(|(at, _)| at).unwrap_or(0);
            records.remove(remove);
        }
        self.work.records = records;
        self.work.count = self.work.count.checked_add(work.count).expect("work ids were checked");
        self.work.cooking = self.work.cooking.checked_add(work.cooking).expect("work counters were checked");
        self.work.fishing = self.work.fishing.checked_add(work.fishing).expect("work counters were checked");
        self.work.stalking = self.work.stalking.checked_add(work.stalking).expect("work counters were checked");
        self.work.attempted = union_sorted(&self.work.attempted, &copy.work.attempted);
    }
}

/// What a company's copy did through the world's work records.
#[derive(Clone, Copy)]
struct WorkAddition { count: u32, cooking: u32, fishing: u32, stalking: u32 }
impl WorkAddition {
    fn of(base: &MinuteBase, copy: &World) -> Result<Self, &'static str> {
        Ok(Self {
            count: copy.work.count.checked_sub(base.work_count).ok_or("work")?,
            cooking: copy.work.cooking.checked_sub(base.shared.work.cooking).ok_or("work")?,
            fishing: copy.work.fishing.checked_sub(base.shared.work.fishing).ok_or("work")?,
            stalking: copy.work.stalking.checked_sub(base.shared.work.stalking).ok_or("work")?,
        })
    }
}

/// Every entry of two ascending lists without repeats, ascending and without repeats.
fn union_sorted<T: Ord + Copy>(held: &[T], added: &[T]) -> Vec<T> {
    let mut union = Vec::with_capacity(held.len().max(added.len()));
    let (mut at_held, mut at_added) = (0, 0);
    while at_held < held.len() && at_added < added.len() {
        let (mine, theirs) = (held[at_held], added[at_added]);
        union.push(mine.min(theirs));
        if mine <= theirs { at_held += 1; }
        if theirs <= mine { at_added += 1; }
    }
    union.extend_from_slice(&held[at_held..]);
    union.extend_from_slice(&added[at_added..]);
    union
}

/// Whether a company copy's vector changed only entries this world still holds as the base did,
/// and added entries at the end.
fn prefix_mergeable<T: PartialEq>(world: &[T], base: &[T], copy: &[T]) -> bool {
    if copy.len() < base.len() || world.len() < base.len() { return false; }
    (0..base.len()).all(|at| copy[at] == base[at] || world[at] == base[at])
}

fn absorb_misinformation(world: &mut crate::state::MisinformationMetrics, base: &crate::state::MisinformationMetrics, copy: &crate::state::MisinformationMetrics) -> Result<(), ()> {
    let apply = |held: u32, from: u32, to: u32| -> Result<u32, ()> {
        let delta = i64::from(to) - i64::from(from);
        u32::try_from(i64::from(held) + delta).map_err(|_| ())
    };
    world.injured_episodes = apply(world.injured_episodes, base.injured_episodes, copy.injured_episodes)?;
    world.attributed_harms = apply(world.attributed_harms, base.attributed_harms, copy.attributed_harms)?;
    world.unknown_episodes = apply(world.unknown_episodes, base.unknown_episodes, copy.unknown_episodes)?;
    Ok(())
}

fn add_outings(world: &crate::expedition::OutingCounts, base: &crate::expedition::OutingCounts, copy: &crate::expedition::OutingCounts) -> Result<crate::expedition::OutingCounts, ()> {
    let add = |held: u32, from: u32, to: u32| -> Result<u32, ()> { held.checked_add(to.checked_sub(from).ok_or(())?).ok_or(()) };
    let mut result = *world;
    result.ended = add(world.ended, base.ended, copy.ended)?;
    for at in 0..4 { result.sizes[at] = add(world.sizes[at], base.sizes[at], copy.sizes[at])?; }
    for at in 0..8 { result.depths[at] = add(world.depths[at], base.depths[at], copy.depths[at])?; }
    for at in 0..5 { result.endings[at] = add(world.endings[at], base.endings[at], copy.endings[at])?; }
    result.fights = add(world.fights, base.fights, copy.fights)?;
    result.lost = add(world.lost, base.lost, copy.lost)?;
    result.minutes = add(world.minutes, base.minutes, copy.minutes)?;
    result.col = add(world.col, base.col, copy.col)?;
    Ok(result)
}

#[cfg(feature = "allocation-audit")]
mod census {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use crate::world::World;

    macro_rules! world_fields {
        ($callback:ident!($($head:tt)*)) => { $callback!($($head)*
            continuations, company_work, battle_snapshots, encounter_reads, work, active_encounters, live_episodes, episode_transitions, lifecycle_capture,
            live_encounters, battle_tick_millis, scheduler_minute, scheduler_decided, scheduler_watched, wallet_debits,
            external_consent, encounter_owners, encounter_boundaries, crimes, violence, moments, seed, content_fp, battle_fp,
            time, seq, groups, players, items, parties, raids, standing, marriages, locations, bosses, floors, market, queue,
            chronicle, chronicle_keeping, services, registries, fame_totals, fame_days, fame_start_days, goal_events,
            career_events, wedding_events, fights, fight_count, expeditions, expedition_count, told, outings, propagation,
            storylet_cooldowns, ended, input_log, pending, pending_battle, battle_inputs, decision_queue, next_episode,
            money_initial, money_sources, money_sinks, tallies, ledger, tuning_trace, decision_scratch, barrier, live_commitments,
            chartered, guild_deed_totals, presence, wanted_board, episode_company, pending_wakes, replay_checks,
            waiting_parties, combat_metrics, misinformation_metrics, waters, game, chests, batches, dwellings, taverns,
            weather, apprenticeships, songs, weather_history, weather_day, traps, rooms, first_made, made_best, lots, garden,
            cook_offs, patronage, trace_player, traced, traces, content, battle, telling, links,
        ) };
    }

    macro_rules! changed {
        ($kind:path; $before:ident, $after:ident; $($field:ident),* $(,)?) => {{
            let $kind {$($field: _),*} = $before;
            let mut changed = Vec::new();
            $(if $before.$field != $after.$field { changed.push(stringify!($field)); })*
            changed
        }};
    }

    macro_rules! clone_times {
        ($world:ident, $times:ident; $($field:ident),* $(,)?) => {{
            $(let started = a2_allocation_audit::barrier::Clock::now(); let copy = $world.$field.clone(); let took = started.elapsed_nanos(); let _ = std::hint::black_box(copy);
            *$times.entry(stringify!($field)).or_default() += took;)*
        }};
    }

    /// What a serial run's company units wrote: for each `World` field, how many units changed it,
    /// and how many people outside the acting company a unit changed.
    #[derive(Clone, Debug, Default)]
    pub struct Census {
        pub units: u64,
        pub fields: BTreeMap<&'static str, u64>,
        pub units_writing_outsiders: u64,
        pub outsiders_written: u64,
        pub units_changing_company: u64,
        pub outsider_fields: BTreeMap<&'static str, u64>,
        pub rehearsal: Rehearsal,
    }
    /// Each company unit run first on a company's copy of the world, then on the world itself.
    #[derive(Clone, Debug, Default)]
    pub struct Rehearsal {
        pub units: u64,
        pub copy_nanos: u64,
        pub copied_run_nanos: u64,
        pub run_nanos: u64,
        pub clone_nanos: BTreeMap<&'static str, u64>,
        pub differed: BTreeMap<&'static str, u64>,
    }

    thread_local! {
        static CENSUS: RefCell<Option<Census>> = const { RefCell::new(None) };
    }

    /// Runs `operation` with every company unit compared against a copy of the world taken before it.
    pub fn take_census<R>(operation: impl FnOnce() -> R) -> (R, Census) {
        CENSUS.with(|cell| {
            let mut slot = cell.borrow_mut();
            assert!(slot.is_none(), "censuses cannot nest");
            *slot = Some(Census::default());
        });
        let result = operation();
        let census = CENSUS.with(|cell| cell.borrow_mut().take().expect("the census is still installed"));
        (result, census)
    }

    pub(crate) struct Before {world: Box<World>, members: Vec<u32>, company: a2_base::ids::PlayerId, rehearsed: Option<Rehearsed>}
    struct Rehearsed {world: Box<World>, copy: u64, run: u64, started: a2_allocation_audit::barrier::Clock}

    pub(crate) fn before(world: &mut World, actor: a2_base::ids::PlayerId, rehearse: Option<&dyn Fn(&mut World)>) -> Option<Before> {
        if !CENSUS.with(|cell| cell.borrow().is_some()) { return None; }
        let rehearsed = rehearse.map(|unit| {
            let started = a2_allocation_audit::barrier::Clock::now();
            let mut copy = world.company_copy();
            let copied = started.elapsed_nanos();
            unit(&mut copy);
            let run = started.elapsed_nanos() - copied;
            let world_after = detached(copy);
            world.settle_copies();
            Rehearsed {world: Box::new(world_after), copy: copied, run, started: a2_allocation_audit::barrier::Clock::now()}
        });
        if rehearsed.is_some() { CENSUS.with(|cell| { let mut slot = cell.borrow_mut(); let times = &mut slot.as_mut().expect("a census is installed").rehearsal.clone_nanos; world_fields!(clone_times!(world, times;)); }); }
        let snapshot = Box::new(world.clone());
        let mut rehearsed = rehearsed;
        if let Some(rehearsed) = &mut rehearsed { rehearsed.started = a2_allocation_audit::barrier::Clock::now(); }
        Some(Before {world: snapshot, members: world.company_members(actor), company: world.acting_company(actor), rehearsed})
    }

    fn detached(mut copy: World) -> World {
        macro_rules! own { ($($field:ident),*) => { $(copy.$field = copy.$field.iter().cloned().collect();)* } }
        own!(continuations, players, wallet_debits, external_consent, encounter_owners, fame_totals, fame_days, fame_start_days, goal_events, career_events);
        copy.chronicle = copy.chronicle.detached();
        copy.queue = copy.queue.iter().map(|(due, event)| (*due, event.clone())).collect();
        copy.services = copy.services.detached();
        copy.ledger.items = copy.ledger.items.iter().cloned().collect();
        let mut propagation = crate::state::PropagationHistory::default();
        for record in copy.propagation.iter() { propagation.push(record); }
        copy.propagation = propagation;
        copy
    }

    pub(crate) fn after(before: Option<Before>, world: &World) {
        let Some(Before {world: before, members, company, rehearsed}) = before else { return };
        let rehearsal = rehearsed.map(|rehearsed| {
            let real = rehearsed.started.elapsed_nanos();
            (changed_fields(&rehearsed.world, world), rehearsed.copy, rehearsed.run, real)
        });
        let changed = changed_fields(&before, world);
        let written: Vec<(&crate::state::Player, &crate::state::Player)> = before.players.iter().zip(world.players.iter()).enumerate()
            .filter(|(index, (was, is))| was != is && !members.contains(&u32::try_from(*index).expect("ids fit")))
            .map(|(_, pair)| pair).collect();
        let outsiders = written.len() as u64;
        let outsider_fields: Vec<&'static str> = written.iter().flat_map(|(was, is)| changed_player_fields(was, is)).collect();
        let moved = members.iter().any(|member| world.acting_company(a2_base::ids::PlayerId(*member)) != company);
        CENSUS.with(|cell| {
            let mut slot = cell.borrow_mut();
            let census = slot.as_mut().expect("a census is installed");
            census.units += 1;
            for field in changed { *census.fields.entry(field).or_default() += 1; }
            if outsiders > 0 { census.units_writing_outsiders += 1; census.outsiders_written += outsiders; }
            if moved { census.units_changing_company += 1; }
            for field in outsider_fields { *census.outsider_fields.entry(field).or_default() += 1; }
            if let Some((differed, copy, run, real)) = rehearsal {
                let rehearsal = &mut census.rehearsal;
                rehearsal.units += 1;
                rehearsal.copy_nanos += copy;
                rehearsal.copied_run_nanos += run;
                rehearsal.run_nanos += real;
                for field in differed { *rehearsal.differed.entry(field).or_default() += 1; }
            }
        });
    }

    fn changed_fields(before: &World, after: &World) -> Vec<&'static str> { world_fields!(changed!(World; before, after;)) }

    fn changed_player_fields(before: &crate::state::Player, after: &crate::state::Player) -> Vec<&'static str> {
        changed!(crate::state::Player; before, after;
            id, name, gender, controller, life, body, activity, wake_gen, group, party, raid, settling, expedition, wallet, policy,
            inventory, unique_items, weapon, armor, slots, proficiency, traits, base_traits, trait_drift, pending_drift, drift_week,
            drift_week_day, wealth_loss_active, knowledge_sales, renown, romance, beliefs, incidents, impressions, relations,
            standing, quests, completed_quests, map, explored_locations, rewarded_discoveries, failures, last_inn, episode_damage,
            episode_remedies, whimsy, fighting, nerve, mind, last_outcome, cognition, wealth_history, last_review_day, conditions,
            habits, sheet, making, larder, home, apothecary, medicine, counter, days,
        )
    }
}
#[cfg(feature = "allocation-audit")]
pub use census::*;

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use a2_base::SimTime;

    use crate::world::World;

    fn world(people: u16, seed: u64) -> World {
        let mut content = crate::tests::shipped_pack().clone();
        content.population.count = people;
        content.population.cast = false;
        content.resolve_runtime().unwrap();
        World::new(&content, crate::combat::tests::battle_pack(), seed)
    }

    #[test]
    fn finishing_a_recipe_without_grown_ingredients_needs_no_serial_replay() {
        use a2_base::ids::PlayerId;
        use a2_protocol::Turn;
        use crate::life::crafting::tests::{COOKING,TROUT,make,recipe};
        let mut world=crate::life::crafting::tests::world(COOKING,250);
        world.add_graded(PlayerId(0),TROUT,a2_content::making::PLAIN,1,Some(crate::ledger::Source::Found)).unwrap();
        let action=make(recipe(&world,"skewer"));
        assert_eq!(world.apply(PlayerId(0),Turn {acts:Vec::new(),action}).action_failure,None);
        world.time=world.players[0].activity.as_ref().unwrap().ends;
        world.sync_fame_fixture();
        let mut serial=world.clone();
        serial.complete_episode(PlayerId(0));
        let mut copy=world.company_copy_for(PlayerId(0));
        let base=super::MinuteBase::of(&world);
        copy.complete_episode(PlayerId(0));
        let mut company=copy.finish_company_work_checked().unwrap();
        let changed=super::changed_fields(&base,&copy);
        assert!(changed.iter().all(|field|super::mergeable(field)),"the recipe can merge without replay: {changed:?}");
        world.absorb_company(&base,&mut copy,&changed,&mut company).unwrap();
        drop(copy);drop(base);
        world.deliver_company_effects(*company);
        world.settle_copies();
        assert_eq!(world.hash(),serial.hash());
    }

    #[test]
    fn queued_causes_and_turns_follow_their_companys_placed_ids() {
        use a2_base::{Permille,ids::PlayerId};
        use a2_content::runtime::{FactName,SkillName};
        use a2_protocol::{Action,Reason,ReasonRef,Turn};
        use crate::state::{Belief,FactKey,Source};
        let mut world=world(4,3);
        world.queue.clear();world.decision_queue.clear();
        let smith=world.content.runtime.skill(SkillName::Smithing).unwrap();
        let key=FactKey {kind:world.content.runtime.fact(FactName::BossFallen).unwrap(),a:0,b:0};
        let kind=world.content.items.iter().find(|kind|kind.kind==a2_content::ItemKind::Weapon&&kind.durability>0).unwrap().id;
        for person in [PlayerId(0),PlayerId(1)] {world.players[person.index()].slots[1]=Some(smith);}
        for person in [PlayerId(2),PlayerId(3)] {world.players[person.index()].beliefs.retain(|held|held.key!=key);}
        let mut copies=Vec::new();
        for (person,learner) in [(PlayerId(0),PlayerId(2)),(PlayerId(1),PlayerId(3))] {
            let mut copy=world.company_copy_for(person);
            let event=copy.record_with_decision(crate::receipt::Receipt::Rest {resters:[person].into(),minutes:1},copy.players[person.index()].body.location,person);
            let item=copy.create_item(kind,person,crate::ledger::Source::Made);
            copy.learn_belief_with_causes(learner,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:Source::Told(person),hops:1,learned:copy.time,contested:false},&[event]);
            copy.suspend_company_turn(person,Turn {acts:Vec::new(),action:Action::Repair {item}},crate::company_effects::TurnScope::Ordinary);
            let effects=copy.finish_company_work_checked().unwrap();
            copies.push((copy,effects));
        }
        let base=super::MinuteBase::of(&world);
        let mut deliveries=Vec::new();
        for (mut copy,mut effects) in copies {
            let changed=super::changed_fields(&base,&copy);
            assert!(changed.iter().all(|field|super::mergeable(field)),"{changed:?}");
            world.absorb_company(&base,&mut copy,&changed,&mut effects).unwrap();
            deliveries.push(effects);
        }
        drop(base);
        for effects in deliveries {world.deliver_company_effects(*effects);}
        world.settle_copies();
        for (person,learner) in [(PlayerId(0),PlayerId(2)),(PlayerId(1),PlayerId(3))] {
            let rest=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="rest"&&event.actors.contains(&person)).unwrap().id;
            let learned=world.chronicle.iter().find(|event|event.fact==Some(key)&&event.actors.contains(&learner)).unwrap();
            assert_eq!(learned.reasons,vec![Reason {reference:ReasonRef::Event(rest),weight:1000}]);
            let item=*world.players[person.index()].unique_items.last().unwrap();
            world.decide_player(person).unwrap();
            assert_eq!(world.players[person.index()].activity.as_ref().unwrap().action,Action::Repair {item});
        }
    }

    #[test]
    fn separate_parties_keep_both_companies_hunt_history() {
        use a2_base::ids::PlayerId;
        for leaders in [[PlayerId(0),PlayerId(2)],[PlayerId(2),PlayerId(0)]] {
            let mut world=world(4,3);
            world.join_party(PlayerId(0),PlayerId(1)).unwrap();
            world.join_party(PlayerId(2),PlayerId(3)).unwrap();
            let mut expected=world.clone();
            let mut copies=Vec::new();
            for leader in leaders {
                let party=world.players[leader.index()].party.unwrap();
                let mut copy=world.company_copy_for(leader);
                copy.parties[party.index()].hunts+=1;
                copy.parties[party.index()].loot_cursor+=2;
                expected.parties[party.index()].hunts+=1;
                expected.parties[party.index()].loot_cursor+=2;
                let effects=copy.finish_company_work_checked().unwrap();
                copies.push((copy,effects));
            }
            let base=super::MinuteBase::of(&world);
            for (mut copy,mut effects) in copies {
                let changed=super::changed_fields(&base,&copy);
                assert!(changed.iter().all(|field|super::mergeable(field)),"{changed:?}");
                world.absorb_company(&base,&mut copy,&changed,&mut effects).unwrap();
                world.deliver_company_effects(*effects);
            }
            drop(base);world.settle_copies();
            assert_eq!(world.hash(),expected.hash());
        }
    }

    #[test]
    fn a_changed_party_refuses_the_company_before_any_person_is_written() {
        use a2_base::ids::PlayerId;
        let mut world=world(2,3);
        world.join_party(PlayerId(0),PlayerId(1)).unwrap();
        let party=world.players[0].party.unwrap();
        let mut copy=world.company_copy_for(PlayerId(0));
        let base=super::MinuteBase::of(&world);
        copy.parties[party.index()].hunts+=1;
        copy.players[0].wallet+=1;
        let mut effects=copy.finish_company_work_checked().unwrap();
        world.parties[party.index()].hunts+=2;
        let before=world.hash();
        let changed=super::changed_fields(&base,&copy);
        assert_eq!(world.absorb_company(&base,&mut copy,&changed,&mut effects),Err("parties"));
        assert_eq!(world.hash(),before);
    }

    #[test]
    fn an_expedition_conflict_refuses_before_writing_people() {
        use a2_base::ids::PlayerId;
        let mut world=world(2,3);
        let origin=world.players[0].body.location;
        world.begin_expedition(PlayerId(0),&[PlayerId(0)],origin);
        let mut copy=world.company_copy_for(PlayerId(0));
        let base=super::MinuteBase::of(&world);
        copy.expedition_home(PlayerId(0));
        let mut work=copy.finish_company_work_checked().unwrap();
        world.expedition_takings(PlayerId(0),7);
        let before=world.hash();
        let changed=super::changed_fields(&base,&copy);
        assert_eq!(world.absorb_company(&base,&mut copy,&changed,&mut work),Err("expeditions"));
        assert_eq!(world.hash(),before);
    }

    #[test]
    fn closing_a_pruned_expedition_preserves_other_companies_updates() {
        use a2_base::ids::PlayerId;
        for reverse in [false,true] {
            let mut world=world(2,3);
            let origin=world.players[0].body.location;
            for person in [PlayerId(0),PlayerId(1)] {world.begin_expedition(person,&[person],origin);}
            let mut expected=world.clone();
            expected.expedition_takings(PlayerId(1),7);expected.expedition_home(PlayerId(0));
            expected.validate_expeditions().unwrap();
            let mut first=world.company_copy_for(PlayerId(1));
            let mut second=world.company_copy_for(PlayerId(0));
            let base=super::MinuteBase::of(&world);
            first.expedition_takings(PlayerId(1),7);second.expedition_home(PlayerId(0));
            assert_eq!(second.expeditions.len(),1);
            let first_work=first.finish_company_work_checked().unwrap();
            let second_work=second.finish_company_work_checked().unwrap();
            let mut copies=vec![(first,first_work),(second,second_work)];
            if reverse {copies.reverse();}
            for (mut copy,mut work) in copies {
                let changed=super::changed_fields(&base,&copy);
                world.absorb_company(&base,&mut copy,&changed,&mut work).unwrap();
            }
            world.validate_expeditions().unwrap();
            assert_eq!(world.hash(),expected.hash());
        }
    }

    #[test]
    fn a_fight_another_company_trims_keeps_this_minutes_update_to_a_later_one() {
        use a2_base::ids::{EpisodeId,EventId,FightId,LocationId,MonsterId,PlayerId};
        let mut world=world(2,3);
        for id in 0..3 {
            world.fights.push(crate::bridge::FightRecord {id:FightId(id),started:SimTime::ZERO,time:SimTime::ZERO,episode:EpisodeId(0),encounter_index:0,location:LocationId(0),raid:None,expedition:None,boss:None,monster:MonsterId(0),count:1,players:Vec::new(),
                setup:a2_battle::Setup {opening:None,seed:0,limits:a2_battle::Limits {max_events:1,max_ticks:1},arena:a2_battle::Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new()},
                result:crate::bridge::FightResult::Defeated,events:Vec::new(),significance:1,digest:[0;32],choices:Vec::new(),boundaries:Vec::new(),rewards:Vec::new()});
        }
        world.fight_count=3;
        let mut updating=world.company_copy_for(PlayerId(1));
        let mut trimming=world.company_copy_for(PlayerId(0));
        let base=super::MinuteBase::of(&world);
        updating.fights[2].events.push(EventId(0));
        trimming.fights.remove(0);
        for mut copy in [updating,trimming] {
            let mut work=copy.finish_company_work_checked().unwrap();
            let changed=super::changed_fields(&base,&copy);
            world.absorb_company(&base,&mut copy,&changed,&mut work).unwrap();
        }
        let kept=world.fights.iter().find(|fight|fight.id==FightId(2)).expect("the updated fight is kept");
        assert_eq!(kept.events,[EventId(0)]);
    }

    #[test]
    fn snapshots_bind_the_run_mode_but_exclude_the_worker_budget() {
        let mut serial=world(2,3);
        let before=serial.snapshot();
        let copy=serial.company_copy_for(a2_base::ids::PlayerId(0));
        drop(copy);serial.settle_copies();
        assert_eq!(serial.snapshot(),before);
        let mut one=serial.clone();
        one.enable_barrier_with(1).unwrap();
        let mut many=serial.clone();
        many.enable_barrier_with(18).unwrap();
        assert_ne!(serial.hash(),one.hash());
        assert_eq!(one.snapshot(),many.snapshot());
    }

    #[test]
    fn a_restored_barrier_resumes_its_suspended_turn_at_the_ready_minute() {
        use a2_base::ids::PlayerId;
        use a2_protocol::{Action,Turn};
        let mut direct=world(2,3);
        direct.queue.retain(|_,event|!matches!(event,crate::state::EventKind::Wake {..}));
        direct.decision_queue=vec![PlayerId(0)];
        direct.continuations=vec![Some(Box::new(crate::company_effects::Continuation {
            turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:10}},uses:Vec::new(),
            scope:crate::company_effects::TurnScope::Ordinary,gate:None,
        })),None].into();
        direct.enable_barrier_with(4).unwrap();
        direct.barrier.decisions_at=Some(SimTime(5));
        direct.barrier.claims=2;direct.barrier.claim_refusals=1;
        let mut restored=World::restore(&direct.content,&direct.battle,&direct.snapshot()).unwrap();
        assert!(restored.barrier_enabled());
        assert_eq!(restored.barrier_workers(),1);
        assert_eq!(restored.barrier_report().claims,2);
        assert_eq!(restored.barrier_report().claim_refusals,1);
        direct.run_until(SimTime(4));restored.run_until(SimTime(4));
        assert!(restored.players[0].activity.is_none());
        assert_eq!(restored.snapshot(),direct.snapshot());
        direct.run_until(SimTime(6));restored.run_until(SimTime(6));
        assert_eq!(restored.players[0].activity.as_ref().unwrap().started,SimTime(5));
        assert_eq!(restored.players[0].activity.as_ref().unwrap().action,Action::Wait {minutes:10});
        assert_eq!(restored.snapshot(),direct.snapshot());
    }

    #[test]
    fn restored_suspended_turns_require_queued_barrier_people() {
        use a2_base::ids::PlayerId;
        use a2_protocol::{Action,Turn};
        let mut world=world(2,3);
        let turn=Box::new(crate::company_effects::Continuation {
            turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:10}},uses:Vec::new(),
            scope:crate::company_effects::TurnScope::Ordinary,gate:None,
        });
        world.enable_barrier_with(1).unwrap();
        world.continuations=vec![None,None,Some(turn.clone())].into();
        assert!(World::restore(&world.content,&world.battle,&world.snapshot()).unwrap_err().contains("outside the population"));
        world.continuations=vec![Some(turn),None].into();world.decision_queue.clear();
        assert!(World::restore(&world.content,&world.battle,&world.snapshot()).unwrap_err().contains("no ready decision"));
        world.decision_queue=vec![PlayerId(0)];world.barrier.mode=super::RunMode::Serial;
        assert!(World::restore(&world.content,&world.battle,&world.snapshot()).unwrap_err().contains("serial snapshots"));
    }

    #[test]
    fn water_debits_and_tallies_merge_until_capacity_without_partial_writes() {
        use a2_base::ids::PlayerId;
        for stock in [1,2] {
            let mut world=world(2,3);world.waters[0].stock=stock;
            let mut expected=world.clone();expected.waters[0].stock=0;
            expected.players[0].body.fatigue+=1;
            expected.waters[0].tally.hours+=u32::from(stock);
            expected.waters[0].tally.caught[0][0]+=u32::from(stock);
            if stock==2 {expected.players[1].body.fatigue+=1;}
            let mut first=world.company_copy_for(PlayerId(0));
            let mut second=world.company_copy_for(PlayerId(1));
            let base=super::MinuteBase::of(&world);
            for (copy,person) in [(&mut first,PlayerId(0)),(&mut second,PlayerId(1))] {
                copy.waters[0].stock-=1;copy.waters[0].tally.hours+=1;copy.waters[0].tally.caught[0][0]+=1;
                copy.players[person.index()].body.fatigue+=1;
            }
            let mut first_work=first.finish_company_work_checked().unwrap();
            let mut second_work=second.finish_company_work_checked().unwrap();
            let changed=super::changed_fields(&base,&first);
            world.absorb_company(&base,&mut first,&changed,&mut first_work).unwrap();
            let before=world.hash();
            let changed=super::changed_fields(&base,&second);
            let result=world.absorb_company(&base,&mut second,&changed,&mut second_work);
            if stock==1 {assert_eq!(result,Err("waters"));assert_eq!(world.hash(),before);}else {result.unwrap();}
            assert_eq!(world.hash(),expected.hash());
        }
    }

    #[test]
    fn location_debits_merge_until_capacity_without_partial_writes() {
        use a2_base::ids::PlayerId;
        for pool in [1,2] {
            let mut world=world(2,3);world.locations[0].pool=pool;
            let mut expected=world.clone();expected.locations[0].pool=0;expected.players[0].wallet+=1;
            if pool==2 {expected.players[1].wallet+=1;}
            let mut first=world.company_copy_for(PlayerId(0));
            let mut second=world.company_copy_for(PlayerId(1));
            let base=super::MinuteBase::of(&world);
            first.locations[0].pool-=1;first.players[0].wallet+=1;
            second.locations[0].pool-=1;second.players[1].wallet+=1;
            let mut first_work=first.finish_company_work_checked().unwrap();
            let mut second_work=second.finish_company_work_checked().unwrap();
            let first_changed=super::changed_fields(&base,&first);
            world.absorb_company(&base,&mut first,&first_changed,&mut first_work).unwrap();
            let before=world.hash();
            let second_changed=super::changed_fields(&base,&second);
            let result=world.absorb_company(&base,&mut second,&second_changed,&mut second_work);
            if pool==1 {assert_eq!(result,Err("locations"));assert_eq!(world.hash(),before);}else {result.unwrap();}
            assert_eq!(world.hash(),expected.hash());
        }
    }

    #[test]
    fn the_last_encounter_has_one_keyed_company_and_one_counted_refusal() {
        use a2_base::ids::{LocationId,PlayerId};
        use a2_protocol::{Action,Failure,Turn};
        let mut winners=BTreeSet::new();
        for seed in 0..8 {
            let mut content=crate::combat::tests::fixture_content(2);
            content.tuning.max_episode_minutes=360;
            content.curves=crate::tests::shipped_pack().curves.clone();
            content.resolve_runtime().unwrap();
            let mut world=crate::combat::tests::world_of(&content);
            world.seed=seed;world.queue.clear();world.decision_queue.clear();
            world.locations[0].pool=1;
            for person in [PlayerId(0),PlayerId(1)] {
                assert_eq!(world.apply(person,Turn {acts:Vec::new(),action:Action::Hunt {hours:1}}).action_failure,None);
            }
            let mut other=world.clone();
            world.enable_barrier_with(1).unwrap();other.enable_barrier_with(4).unwrap();
            world.run_until(SimTime(60));other.run_until(SimTime(60));
            assert_eq!(world.hash(),other.hash());
            assert_eq!(world.locations[LocationId(0).index()].pool,0);
            assert_eq!(world.fight_count,1);
            assert_eq!(world.barrier.claims,2);
            assert_eq!(world.barrier.claim_refusals,1);
            let loser=world.players.iter().find(|person|person.failures.contains(&Failure::TargetUnavailable)).expect("one refused hunter").id;
            let winner=if loser==PlayerId(0) {PlayerId(1)} else {PlayerId(0)};
            winners.insert(winner);
            let expected=[PlayerId(0),PlayerId(1)].into_iter().min_by_key(|person|crate::place_claims::place_claim_order(seed,SimTime(60),LocationId(0),*person)).unwrap();
            assert_eq!(winner,expected);
            assert!(world.players[loser.index()].activity.is_none());
            world.run_until(SimTime(61));
            let wait=world.players[loser.index()].activity.as_ref().unwrap();
            assert_eq!(wait.started,SimTime(61));
            assert_eq!(wait.action,Action::Wait {minutes:world.content.world_physics.rejected_turn_wait_minutes});
        }
        assert_eq!(winners.len(),2);
    }

    #[test]
    fn the_last_estate_item_has_one_keyed_buyer_and_one_counted_refusal() {
        use a2_base::ids::PlayerId;
        use a2_protocol::{Act, Action, Good, Turn};
        let mut winners = BTreeSet::new();
        for seed in 0..8 {
            let mut world = world(3, seed);
            world.queue.clear();
            let dwelling = world.content.dwellings.iter().find(|home|world.content.vendors.iter().any(|vendor|vendor.location==home.location&&!vendor.smith)).unwrap().clone();
            let vendor = world.content.vendors.iter().find(|vendor|vendor.location==dwelling.location&&!vendor.smith).unwrap().id;
            let item = world.players[0].weapon.unwrap();
            let kind = world.items[item.index()].kind;
            world.transfer_item(item,crate::state::ItemOwner::Dwelling(dwelling.id));
            world.dwellings[dwelling.id.index()].sale.push(crate::life::home::SaleLot {of:PlayerId(0),good:Good::Item {item},price:100});
            world.continuations=vec![None;3].into();
            for person in [PlayerId(1), PlayerId(2)] {
                world.players[person.index()].body.location=dwelling.location;
                world.players[person.index()].wallet=1000;
                world.continuations[person.index()]=Some(Box::new(crate::company_effects::Continuation {
                    turn:Turn {acts:vec![Act::Buy {vendor,item:kind,qty:1}],action:Action::Wait {minutes:10}},
                    uses:Vec::new(),scope:crate::company_effects::TurnScope::Ordinary,gate:None,
                }));
            }
            world.decision_queue=vec![PlayerId(2),PlayerId(1)];
            let mut other=world.clone();
            other.decision_queue.reverse();
            world.enable_barrier_with(1).unwrap();
            other.enable_barrier_with(4).unwrap();
            world.run_until(SimTime(0));
            other.run_until(SimTime(0));
            assert_eq!(world.hash(),other.hash());
            assert_eq!(world.barrier.claims,2);
            assert_eq!(world.barrier.claim_refusals,1);
            assert!(world.dwellings[dwelling.id.index()].sale.is_empty());
            let crate::state::ItemOwner::Player(winner)=world.items[item.index()].owner else {panic!("one buyer owns the item")};
            winners.insert(winner);
            let loser=if winner==PlayerId(1) {PlayerId(2)} else {PlayerId(1)};
            assert_eq!(world.players[loser.index()].wallet,1000);
            assert_eq!(world.players[loser.index()].failures,vec![a2_protocol::Failure::MissingItems]);
            assert!(world.players[winner.index()].wallet<1000);
            world.run_until(SimTime(1));
            let wait=world.players[loser.index()].activity.as_ref().unwrap();
            assert_eq!(wait.started,SimTime(1));
            assert_eq!(wait.action,Action::Wait {minutes:world.content.world_physics.rejected_turn_wait_minutes});
        }
        assert_eq!(winners,BTreeSet::from([PlayerId(1),PlayerId(2)]));
    }

    #[test]
    fn a_terminal_condition_waits_for_the_companys_due_wake() {
        use a2_base::ids::PlayerId;
        use a2_protocol::{Action,Turn};
        let mut content=crate::tests::shipped_pack().clone();
        content.population.count=1;
        content.population.cast=false;
        content.medicine.throws_off.fill(0);
        content.resolve_runtime().unwrap();
        let terminal=*content.medicine.stages.last().unwrap();
        let mut world=World::new(&content,crate::combat::tests::battle_pack(),3);
        world.queue.clear();
        world.time=SimTime(1);
        world.apply_condition_lasting(PlayerId(0),terminal,1,1);
        assert_eq!(world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Wait {minutes:3}}).action_failure,None);
        world.enable_barrier_with(1).unwrap();
        world.run_until(SimTime(4));
        assert!(!world.players[0].is_alive());
        assert_eq!(world.time,SimTime(4));
        assert_eq!(world.ended,Some(crate::state::EndReason::AllDead));
    }

    #[test]
    fn isolated_companies_finish_and_decide_like_serial() {
        use a2_base::ids::PlayerId;
        use a2_protocol::{Action, Turn};
        let mut barrier=world(2,3);
        barrier.queue.clear();
        let other=barrier.content.locations.iter().find(|place|place.safe&&place.id!=barrier.players[0].body.location).unwrap().id;
        barrier.players[1].body.location=other;
        for person in 0..2 {barrier.players[person].relations.retain(|tie|!tie.friend);}
        for person in [PlayerId(0),PlayerId(1)] {
            assert_eq!(barrier.apply(person,Turn {acts:Vec::new(),action:Action::Wait {minutes:10}}).action_failure,None);
        }
        let mut serial=barrier.clone();
        barrier.enable_barrier_with(4).unwrap();
        serial.run_until(SimTime(10));
        barrier.run_until(SimTime(10));
        assert!(barrier.barrier.inbox.is_empty(),"isolated people send each other nothing");
        for person in 0..2 {
            assert_eq!(barrier.players[person].activity,serial.players[person].activity);
            assert!(barrier.players[person]==serial.players[person],"isolated person {person} matches serial");
        }
    }

    #[test]
    fn a_friend_told_from_another_company_learns_it_at_the_next_minute() {
        use a2_base::ids::PlayerId;
        use a2_protocol::{Act, Action, Assertion, Turn};
        let mut barrier=world(2,3);
        barrier.queue.clear();
        let other=barrier.content.locations.iter().find(|place|place.safe&&place.id!=barrier.players[0].body.location).unwrap().id;
        barrier.players[1].body.location=other;
        assert_eq!(barrier.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Wait {minutes:10}}).action_failure,None);
        let news=crate::FactKey {kind:barrier.content.runtime.fact(a2_content::runtime::FactName::BossFallen).unwrap(),a:0,b:0};
        let mut seen=barrier.players[1].beliefs.iter().next().unwrap().clone();
        seen.key=news;seen.value=1;
        barrier.learn(PlayerId(1),seen);
        barrier.continuations=vec![None;2].into();
        barrier.continuations[1]=Some(Box::new(crate::company_effects::Continuation {
            turn:Turn {acts:vec![Act::Tell {to:PlayerId(0),facts:vec![Assertion {cite_source:true,fact:news.into(),value:None}],incidents:Vec::new(),via:None}],action:Action::Wait {minutes:10}},
            uses:Vec::new(),scope:crate::company_effects::TurnScope::Ordinary,gate:None,
        }));
        barrier.decision_queue=vec![PlayerId(1)];
        let mut serial=barrier.clone();
        barrier.enable_barrier_with(4).unwrap();
        serial.run_until(SimTime(0));
        barrier.run_until(SimTime(0));
        let told:Vec<_>=barrier.barrier.inbox.iter().filter_map(|(person,write)|match write {
            crate::company_effects::Inboxed::TellFact {from,belief,..} if *person==PlayerId(0)&&*from==PlayerId(1)=>Some(belief.key),
            _=>None,
        }).collect();
        assert_eq!(told,vec![news],"the friend's tell waits for the next minute");
        assert!(barrier.players[0]!=serial.players[0],"nothing told reaches them before it arrives");
        let saved:super::BarrierState=postcard::from_bytes(&postcard::to_allocvec(&barrier.barrier).unwrap()).unwrap();
        assert_eq!(saved.inbox,barrier.barrier.inbox,"a checkpoint keeps what is on its way");
        barrier.run_until(SimTime(1));serial.run_until(SimTime(1));
        assert!(barrier.barrier.inbox.is_empty());
        let ties=|world:&World|world.players[0].relations.iter().map(|tie|(tie.to,tie.familiarity,tie.trust,tie.affinity,tie.presumed.iter().map(|presumed|presumed.what.clone()).collect::<Vec<_>>())).collect::<Vec<_>>();
        assert_eq!(ties(&barrier),ties(&serial),"the tell lands as serial had it, stamped with the minute it arrived");
    }

    #[test]
    fn an_accepted_invite_joins_the_next_minutes_company() {
        use a2_base::ids::{MessageId, PlayerId};
        use a2_protocol::{Act, Action, Proposal, Turn};
        let mut world=world(2,3);
        world.queue.clear();
        world.propose(PlayerId(0),PlayerId(1),Proposal::PartyInvite,None).unwrap();
        world.continuations=vec![None;2].into();
        world.continuations[1]=Some(Box::new(crate::company_effects::Continuation {
            turn:Turn {acts:vec![Act::Reply {message:MessageId(0),accept:true}],action:Action::Wait {minutes:10}},
            uses:Vec::new(),scope:crate::company_effects::TurnScope::Ordinary,gate:None,
        }));
        world.decision_queue=vec![PlayerId(1)];
        assert_eq!(world.acting_company(PlayerId(1)),PlayerId(1));
        world.enable_barrier_with(4).unwrap();
        world.run_until(SimTime(0));
        assert_eq!(world.acting_company(PlayerId(1)),PlayerId(0));
        assert!(world.players[0].activity.is_none());
        assert!(world.queue.first_key_value().is_none_or(|((due,_),_)|*due>=SimTime(1)));
        world.run_until(SimTime(1));
        assert_eq!(world.acting_company(PlayerId(1)),PlayerId(0));
        assert_eq!(world.company_members(PlayerId(1)),vec![0,1]);
    }

    #[test]
    fn separate_run_calls_preserve_the_barrier_schedule() {
        let mut whole=world(8,3);
        let mut split=whole.clone();
        whole.enable_barrier_with(1).unwrap();
        split.enable_barrier_with(4).unwrap();
        whole.run_until(SimTime(240));
        for minute in [1,60,120,180,240] {split.run_until(SimTime(minute));}
        assert_eq!(whole.hash(),split.hash(),"guard minutes: whole {:?}, split {:?}",whole.scheduler_minute,split.scheduler_minute);
    }

    #[test]
    fn bounded_calls_preserve_the_barrier_schedule() {
        let mut whole=world(8,3);
        let mut bounded=whole.clone();
        whole.enable_barrier_with(1).unwrap();
        bounded.enable_barrier_with(4).unwrap();
        let until=SimTime(240);
        whole.run_until(until);
        while bounded.time<until {
            bounded.advance_bounded(until,1);
        }
        assert_eq!(whole.hash(),bounded.hash());
    }

    #[test]
    fn an_empty_minute_finishes_its_fame_updates() {
        let mut world = world(2, 3);
        world.queue.clear();
        world.decision_queue.clear();
        let holder = a2_base::ids::PlayerId(0);
        let before = world.held_fame(holder);
        super::note_fame_holder(&mut world, holder, before);
        a2_base::native_parallel::with_crew(1, &super::crew_job, |crew| world.barrier_minute(crew));
        assert!(!world.barrier.execution.minute_active);
        assert!(world.barrier.execution.fame_holders.is_empty());
    }

    #[test]
    fn rejected_company_leaves_every_field_unchanged() {
        let mut world = world(2, 3);
        world.settle_copies();
        let base = super::MinuteBase::of(&world);
        let mut copy = world.company_copy_for(a2_base::ids::PlayerId(0));
        copy.players[0].wallet += 1;
        copy.fame_start_days[0] += 1;
        let mut company=copy.finish_company_work();
        world.fame_start_days[0] += 2;
        let before = world.hash();
        let changed = super::changed_fields(&base, &copy);
        assert_eq!(world.absorb_company(&base, &mut copy, &changed, &mut company), Err("fame_start_days"));
        assert_eq!(world.hash(), before);
    }

    #[test]
    fn isolated_waits_merge_to_the_serial_person_states() {
        use a2_base::ids::PlayerId;
        use a2_protocol::{Action, Turn};

        let mut world = world(2, 3);
        world.queue.clear();
        world.decision_queue.clear();
        let mut serial = world.clone();
        world.settle_copies();
        let base = super::MinuteBase::of(&world);
        let mut copies = Vec::new();
        for person in [PlayerId(0), PlayerId(1)] {
            let turn = Turn { acts: Vec::new(), action: Action::Wait { minutes: 10 } };
            assert_eq!(serial.apply(person, turn.clone()).action_failure, None);
            let mut copy = world.company_copy_for(person);
            assert_eq!(copy.apply(person, turn).action_failure, None);
            let effects = copy.finish_company_work();
            copies.push((copy, effects));
        }
        for (mut copy, mut effects) in copies {
            let changed = super::changed_fields(&base, &copy);
            assert!(changed.iter().all(|field| super::mergeable(field)));
            world.absorb_company(&base, &mut copy, &changed, &mut effects).unwrap();
            world.deliver_company_effects(*effects);
        }
        for person in 0..2 {
            assert_eq!(world.players[person], serial.players[person]);
        }
    }

    #[test]
    fn a_barrier_run_is_the_same_at_any_worker_count() {
        let mut serial = world(40, 3);
        let mut parallel = world(40, 3);
        serial.enable_barrier_with(1).unwrap();
        parallel.enable_barrier_with(4).unwrap();
        let until = SimTime(2 * a2_base::time::MINUTES_PER_DAY);
        serial.run_until(until);
        parallel.run_until(until);
        assert_eq!(serial.hash(), parallel.hash());
        assert!(serial.barrier_report().minutes > 0);
        assert!(parallel.barrier_report().merged > 0);
    }
}

//! Decoded snapshot comparisons across the change in state ownership.

use std::collections::BTreeMap;
use std::sync::Arc;
use a2_base::ids::*;
use a2_base::{Permille, SimTime};
use a2_battle::BattlePack;
use a2_content::Content;
use a2_protocol::{Failure, Policy};
use serde::{Deserialize, Serialize};
use crate::state::*;
use crate::World;

fn empty_content()->Arc<Content> {Arc::new(Content::empty("snapshot"))}

// These verification-only shapes retain the decoded order of the former snapshot.
// Comparing every serialized field keeps histories and controller state in the check.
#[derive(Serialize, Deserialize)]
struct LegacyPlayer {
    pub id:PlayerId, pub name:NameId, pub controller:Controller, pub life:Life,
    pub body:Body, pub activity:Option<Activity>, pub wake_gen:u32,
    pub party:Option<PartyId>, pub raid:Option<RaidId>,
    /// The expedition they are out on: none for someone standing in a safe place.
    pub expedition:Option<ExpeditionId>, pub wallet:u32,
    pub policy:Policy, pub inventory:BTreeMap<ItemKindId,u16>, pub unique_items:Vec<ItemId>,
    pub weapon:Option<ItemId>, pub armor:a2_base::ArmorLoadout, pub slots:[Option<SkillId>;3],
    pub proficiency:BTreeMap<SkillId,Permille>, pub traits:BTreeMap<TraitId,Permille>,
    pub base_traits:BTreeMap<TraitId,Permille>, pub trait_drift:BTreeMap<TraitId,a2_base::Signed>, pub pending_drift:BTreeMap<TraitId,i16>,
    pub drift_week:BTreeMap<TraitId,DriftWeek>, pub drift_week_day:u32, pub wealth_loss_active:bool,
    pub knowledge_sales:KnowledgeSales,
    pub beliefs:Vec<Belief>, pub relations:Vec<Relationship>, pub commitments:Vec<CommitmentId>,
    pub inbox:Vec<MessageId>, pub quests:Vec<QuestId>, pub completed_quests:Vec<QuestId>,
    /// Where they have stood and the ways they have seen: kept for good, and no belief.
    pub map:crate::map::Map,
    pub explored_locations:Vec<LocationId>, pub rewarded_discoveries:Vec<LocationId>, pub failures:Vec<Failure>, pub last_inn:Option<SimTime>,
    pub episode_damage:u32, pub episode_remedies:u16,
    pub injuries:Vec<crate::bridge::Wounding>, pub stress:u16, pub build:a2_battle::Build,
    pub mind:a2_protocol::MindStatus, pub last_outcome:Option<a2_protocol::ActionOutcome>,
    pub cognition:crate::cognition_metrics::CognitionMetrics,
    pub wealth_history:[u32;7], pub last_review_day:u32,
    /// In the order they were taken on; a replacement takes the place of what it replaced.
    pub conditions:Vec<ActiveCondition>,
    /// Ascending by kind.
    pub habits:Vec<HabitState>,
    pub sheet:crate::sheet::Sheet,
    pub making:crate::life::Making, pub larder:crate::life::Larder, pub home:crate::life::Home, pub leisure:crate::life::Leisure, pub apothecary:crate::life::Apothecary, pub medicine:crate::life::Medicine,
    /// One mark for each day they were asked what to do on, ascending by day.
    pub days:Vec<DayMark>,
}

#[derive(Serialize, Deserialize)]
#[allow(dead_code)]
struct LegacyWorld {
    pub seed:u64, pub content_fp:[u8;32],
    /// Fingerprint of the battle pack fights are resolved under; a snapshot restores only beside the same pack.
    pub battle_fp:[u8;32], pub time:SimTime, pub seq:u64,
    pub players:Vec<LegacyPlayer>, pub items:Vec<ItemInstance>, pub parties:Vec<Party>, pub raids:Vec<Raid>,
    pub commitments:Vec<Commitment>, pub messages:Vec<Message>,
    pub locations:Vec<LocationState>, pub bosses:Vec<BossState>,
    /// One for each built floor of the pack, in its order.
    pub floors:Vec<FloorState>,
    pub market:Vec<Vec<u32>>, pub queue:BTreeMap<(SimTime,u64),EventKind>,
    pub chronicle:Vec<ChronicleEvent>,
    /// The last intention event and the adoption event for each live goal, by person.
    /// Goal slots are fixed at the same three-goal limit as `MindStatus`.
    pub(crate) decision_events:Vec<Option<EventId>>,
    pub(crate) goal_events:Vec<[Option<(GoalKindId,EventId)>;3]>,
    /// Encounters worth keeping, ascending by id, and how many encounters were fought in all.
    pub weather_history:[Option<a2_base::Weather>;2],pub weather_day:Option<u32>,
    pub work:crate::bridge::work::Work,
    pub fights:Vec<crate::bridge::FightRecord>, pub fight_count:u32,
    /// The expeditions the run holds, ascending by id: every one that is out and the ended ones that weighed something. How many
    /// ever began, which of the ended keep their logs (ascending), and every ended one counted.
    pub expeditions:Vec<crate::expedition::Expedition>, pub expedition_count:u32, pub told:Vec<ExpeditionId>, pub outings:crate::expedition::OutingCounts, pub propagation:Vec<PropagationRecord>,
    pub storylet_cooldowns:BTreeMap<(StoryletId,[u32;4]),SimTime>,
    pub ended:Option<EndReason>, pub input_log:Vec<InputRecord>, pub pending:Option<PendingDecision>,
    /// The fight the pending decision is about, when it is a choice inside one, and the
    /// choices already made in fights of the episode it belongs to.
    pub pending_battle:Option<PendingBattle>, pub battle_inputs:Vec<BattleInput>,
    pub decision_queue:Vec<PlayerId>, pub next_episode:u32,
    pub money_initial:u64, pub money_sources:u64, pub money_sinks:u64,
    pub tallies:crate::instrumentation::Tallies,
    pub ledger:crate::ledger::Ledger,
    #[serde(skip)] pub(crate) decision_scratch:crate::instrumentation::DecisionScratch,
    pub combat_metrics:CombatMetrics,
    pub misinformation_metrics:MisinformationMetrics,
    /// What daily life keeps beyond its people: one entry for each water, chest and
    /// dwelling of the pack, whatever stands until it is ready, and today's weather.
    pub waters:Vec<crate::life::WaterState>, pub chests:Vec<crate::life::ChestState>, pub batches:Vec<crate::life::Batch>, pub dwellings:Vec<crate::life::DwellingState>, pub weather:a2_base::Weather,
    /// One entry for each trap and each hidden room of the pack.
    pub traps:Vec<crate::dungeon::TrapState>, pub rooms:Vec<crate::dungeon::RoomState>,
    /// The recipes something has been made by, ascending.
    pub first_made:Vec<RecipeId>,
    /// Every count of something made or caught that is followed from hand to hand, by its id.
    pub lots:Vec<crate::life::Lot>,
    #[serde(skip)] pub trace_player:Option<PlayerId>,
    /// Everyone else whose decisions are traced too, ascending.
    #[serde(skip)] pub traced:Vec<PlayerId>,
    #[serde(skip)] pub traces:Vec<DecisionRecord>,
    #[serde(skip,default="empty_content")] pub content:Arc<Content>,
    #[serde(skip)] pub battle:Arc<BattlePack>,
    #[serde(skip)] pub links:crate::bridge::Links,
}

impl From<&Player> for LegacyPlayer {
    fn from(player:&Player)->Self {Self {
        id:player.id.clone(),
        name:player.name.clone(),
        controller:player.controller.clone(),
        life:player.life.clone(),
        body:player.body.clone(),
        activity:player.activity.clone(),
        wake_gen:player.wake_gen.clone(),
        party:player.party.clone(),
        raid:player.raid.clone(),
        expedition:player.expedition.clone(),
        wallet:player.wallet.clone(),
        policy:player.policy.clone(),
        inventory:player.inventory.clone(),
        unique_items:player.unique_items.clone(),
        weapon:player.weapon.clone(),
        armor:player.armor.clone(),
        slots:player.slots.clone(),
        proficiency:player.proficiency.clone(),
        traits:player.traits.clone(),
        base_traits:player.base_traits.clone(),
        trait_drift:player.trait_drift.clone(),
        pending_drift:player.pending_drift.clone(),
        drift_week:player.drift_week.clone(),
        drift_week_day:player.drift_week_day.clone(),
        wealth_loss_active:player.wealth_loss_active.clone(),
        knowledge_sales:player.knowledge_sales.clone(),
        beliefs:player.beliefs.clone().into_inner(),
        relations:player.relations.clone().into_inner(),
        commitments:player.standing.commitments.clone(),
        inbox:player.standing.inbox.clone(),
        quests:player.quests.clone(),
        completed_quests:player.completed_quests.clone(),
        map:player.map.clone().into_inner(),
        explored_locations:player.explored_locations.clone(),
        rewarded_discoveries:player.rewarded_discoveries.clone(),
        failures:player.failures.clone(),
        last_inn:player.last_inn.clone(),
        episode_damage:player.episode_damage.clone(),
        episode_remedies:player.episode_remedies.clone(),
        injuries:player.fighting.injuries.clone(),
        stress:player.nerve.stress.clone(),
        build:player.fighting.build.clone(),
        mind:player.mind.status(),
        last_outcome:player.last_outcome.clone(),
        cognition:player.cognition.clone(),
        wealth_history:player.wealth_history.clone(),
        last_review_day:player.last_review_day.clone(),
        conditions:player.conditions.clone(),
        habits:player.habits.clone(),
        sheet:player.sheet.clone(),
        making:player.making.clone(),
        larder:player.larder.clone(),
        home:player.home.clone(),
        leisure:player.nerve.leisure.clone(),
        apothecary:player.apothecary.clone(),
        medicine:player.medicine.clone(),
        days:player.days.clone(),
    }}
}

impl From<&World> for LegacyWorld {
    fn from(world:&World)->Self {Self {
        seed:world.seed.clone(),
        content_fp:world.content_fp.clone(),
        battle_fp:world.battle_fp.clone(),
        time:world.time.clone(),
        seq:world.seq.clone(),
        players:world.players.iter().map(LegacyPlayer::from).collect(),
        items:(world.items.clone()).into_inner(),
        parties:world.parties.iter().cloned().collect(),
        raids:(world.raids.clone()).into_inner(),
        commitments:world.standing.commitments.iter().map(|record|(*record).clone()).collect(),
        messages:world.standing.messages.iter().cloned().collect(),
        locations:(world.locations.clone()).into_inner(),
        bosses:(world.bosses.clone()).into_inner(),
        floors:(world.floors.clone()).into_inner(),
        market:(world.market.clone()).into_inner(),
        queue:world.queue.iter().map(|(due,event)|(*due,event.clone())).collect(),
        chronicle:world.chronicle.iter().cloned().collect(),
        decision_events:world.players.iter().map(|player|player.mind.intention.receipt()).collect(),
        goal_events:world.goal_events.iter().copied().collect(),
        weather_history:world.weather_history,weather_day:world.weather_day,
        work:(world.work.clone()).into_inner(),
        fights:(world.fights.clone()).into_inner(),
        fight_count:world.fight_count.clone(),
        expeditions:(world.expeditions.clone()).into_inner(),
        expedition_count:world.expedition_count.clone(),
        told:(world.told.clone()).into_inner(),
        outings:(world.outings.clone()).into_inner(),
        propagation:world.propagation.iter().collect(),
        storylet_cooldowns:(world.storylet_cooldowns.clone()).into_inner(),
        ended:world.ended.clone(),
        input_log:world.input_log.clone(),
        pending:world.pending.clone(),
        pending_battle:world.pending_battle.clone(),
        battle_inputs:world.battle_inputs.clone(),
        decision_queue:world.decision_queue.clone(),
        next_episode:world.next_episode.clone(),
        money_initial:world.money_initial.clone(),
        money_sources:world.money_sources.clone(),
        money_sinks:world.money_sinks.clone(),
        tallies:world.tallies.clone(),
        ledger:world.ledger.clone(),
        decision_scratch:world.decision_scratch.clone(),
        combat_metrics:(world.combat_metrics.clone()).into_inner(),
        misinformation_metrics:(world.misinformation_metrics.clone()).into_inner(),
        waters:(world.waters.clone()).into_inner(),
        chests:(world.chests.clone()).into_inner(),
        batches:(world.batches.clone()).into_inner(),
        dwellings:(world.dwellings.clone()).into_inner(),
        weather:world.weather.clone(),
        traps:(world.traps.clone()).into_inner(),
        rooms:(world.rooms.clone()).into_inner(),
        first_made:(world.first_made.clone()).into_inner(),
        lots:(world.lots.clone()).into_inner(),
        trace_player:world.trace_player.clone(),
        traced:world.traced.clone(),
        traces:world.traces.clone(),
        content:world.content.clone(),
        battle:world.battle.clone(),
        links:(world.links.clone()).into_inner(),
    }}
}

#[test]
fn grouped_state_survives_snapshot_with_the_same_projection() {
    let content=crate::tests::fixture();
    let battle=BattlePack::default();
    let mut world=World::new(&content,&battle,7);
    world.players[0].nerve.stress=37;
    world.players[0].nerve.leisure.mourning_until=8;
    world.players[0].nerve.leisure.withdrawn_until=4;
    world.players[0].nerve.leisure.days=9;
    world.players[0].nerve.leisure.shaken_days=2;
    let baseline=postcard::to_allocvec(&LegacyWorld::from(&world)).unwrap();
    let restored=World::restore(&content,&battle,&world.snapshot()).unwrap();
    assert_eq!(postcard::to_allocvec(&LegacyWorld::from(&restored)).unwrap(),baseline);
    assert_eq!(restored.observe(PlayerId(0)),world.observe(PlayerId(0)));
}

#[test]
#[ignore = "requires the original and current snapshots of the same completed run"]
fn decoded_reference_run_is_unchanged() {
    let baseline_path=std::env::var("A2_SEAMS_BASELINE_SNAPSHOT").expect("set A2_SEAMS_BASELINE_SNAPSHOT");
    let current_path=std::env::var("A2_SEAMS_CURRENT_SNAPSHOT").expect("set A2_SEAMS_CURRENT_SNAPSHOT");
    let baseline=std::fs::read(baseline_path).unwrap();
    let current=std::fs::read(current_path).unwrap();
    assert_eq!(&baseline[..8],b"A2SV\x24\x00\x00\x00");
    assert_eq!(&current[..4],b"A2SV");
    assert_eq!(u32::from_le_bytes(current[4..8].try_into().unwrap()),crate::world::SAVE_FORMAT);
    let mut before:LegacyWorld=postcard::from_bytes(&baseline[8..]).unwrap();
    let world:World=postcard::from_bytes(&current[8..]).unwrap();
    let mut after=LegacyWorld::from(&world);
    assert_eq!(before.seed,after.seed);
    assert_eq!(before.time,after.time);
    assert_eq!(before.battle_fp,after.battle_fp);
    assert_eq!(before.chronicle,after.chronicle);
    assert_eq!(before.fights,after.fights);
    // Chance declarations change the content pack's fingerprint without changing draws.
    before.content_fp=[0;32];after.content_fp=[0;32];
    let before=postcard::to_allocvec(&before).unwrap();
    let after=postcard::to_allocvec(&after).unwrap();
    let hash=blake3::hash(&after);
    assert!(before==after,"decoded reference state differs: {} != {}",blake3::hash(&before),hash);
    eprintln!("decoded seed {} day {} hash {}",world.seed,world.time.day(),hash);
}

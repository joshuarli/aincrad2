//! Battle storylets: a positive and a near-miss fixture for each shipped shape, the bounds
//! on casting, their place in narration, and the proof that recognizing a story never
//! touches the fight it was found in.

use a2_battle::record::{Condition, Degree, Event, EventKind, Log};
use a2_battle::{AbilityId, ActorId, Battle, ChannelId, CombatantSetup, EquipmentId, EventId, PartId, Recorder, Setup, SideId, SideResult, WoundId};
use a2_battle_text::narrate::{Tier, narrate};
use a2_battle_text::reading::{Reading, Source, Viewpoint};
use a2_battle_text::storylet::{CastRole, MAX_CANDIDATES, MAX_ROLES, Matcher, Pattern, Relation, RoleSource, Storylet, StoryletKind, Temporal};
use a2_battle_text::{Dossier, PersonCard, Pronouns};

use crate::lab::Lab;
use crate::tests::lab;

fn human(lab: &Lab, id: u16, side: u8) -> CombatantSetup {
    let species = lab.pack.species.iter().position(|def| def.name == "human").unwrap();
    let sword = sword(lab);
    CombatantSetup {initial_life:None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
        id: ActorId(id), side: SideId(side), species: a2_battle::SpeciesId(species as u16), body: lab.pack.species[species].body, attributes: vec![], build: Default::default(),
        equipment: vec![a2_battle::Equipped {visor_open:false,part:None, slot: lab.pack.equipment[sword.index()].slot, equipment: sword, integrity: 100, quality: 1000, provenance: 0 }], consumables: vec![], qualities: vec![], injuries: vec![], start_shares: vec![], start_gauges: vec![], start_statuses: vec![],
        order_scope:a2_battle::OrderScope::Side, orders: Vec::new(), company: None, bonds: Vec::new(), nerve: None, knowledge: vec![], doctrine: lab.pack.species[species].doctrine, secondary_doctrine: None, placement: Default::default(), leader: false, retreat_below: 0, potion_below: 0,
    }
}

fn sword(lab: &Lab) -> EquipmentId { EquipmentId(lab.pack.equipment.iter().position(|def| def.name == "longsword").unwrap() as u16) }

/// A fight between the given `(actor, side)` pairs; nothing in it is ever resolved.
fn setup(lab: &Lab, fighters: &[(u16, u8)]) -> Setup {
    let mut sides: Vec<u8> = fighters.iter().map(|(_, side)| *side).collect();
    sides.sort();
    sides.dedup();
    Setup { opening: None, seed: 1, limits: a2_battle::Limits { max_events: 20_000, max_ticks: 3000 }, arena: a2_battle::Arena { zones: vec![], bands: 1 },
        sides: sides.into_iter().map(|side| a2_battle::SideSetup { id: SideId(side), objective: a2_battle::Objective::Kill, orders: vec![] }).collect(),
        combatants: fighters.iter().map(|(id, side)| human(lab, *id, *side)).collect(), script: vec![] }
}

/// The humanoid's sword arm: a part a blow can land on, cripple or take off.
const ARM: PartId = PartId(4);

/// A hand-written log. Event ids are positions; every helper returns the id of the
/// last event it wrote, to hang consequences from.
struct Script {
    events: Vec<Event>,
}

impl Script {
    fn new() -> Script { Script { events: vec![Event { id: EventId(0), tick: 0, cause: None, kind: EventKind::BattleStarted }] } }

    fn at(&mut self, tick: u32, cause: Option<u32>, kind: EventKind) -> u32 {
        let id = self.events.len() as u32;
        assert!(self.events.last().is_none_or(|last| last.tick <= tick), "a log runs forward in time");
        self.events.push(Event { id: EventId(id), tick, cause: cause.map(EventId), kind });
        id
    }

    /// A blow and how well it landed. Nothing follows from it until a helper says so.
    fn blow(&mut self, tick: u32, attacker: u16, target: u16, degree: Degree) -> u32 {
        self.at(tick, None, EventKind::AttackResolved { attacker: ActorId(attacker), target: ActorId(target), ability: AbilityId(0), location: Some(ARM), margin: 0, degree })
    }

    /// A blow that lands, costs `vitality` and leaves a wound. Returns the damage event.
    fn wound(&mut self, tick: u32, attacker: u16, target: u16, vitality: i32) -> u32 {
        let blow = self.blow(tick, attacker, target, Degree::Hit);
        let damage = self.at(tick, Some(blow), EventKind::DamageApplied { target: ActorId(target), by: Some(ActorId(attacker)), part: Some(ARM), channel: ChannelId(0), amount: vitality, vitality });
        self.at(tick, Some(damage), EventKind::WoundCreated { target: ActorId(target), part: ARM, kind: WoundId(0), severity: 1 });
        damage
    }

    /// A blow that ruins the sword arm. Returns the condition change, which is what a
    /// dropped weapon or a severing hangs from.
    fn maim(&mut self, tick: u32, attacker: u16, target: u16, to: Condition) -> u32 {
        let damage = self.wound(tick, attacker, target, 1);
        self.at(tick, Some(damage), EventKind::PartConditionChanged { actor: ActorId(target), part: ARM, from: Condition::Sound, to })
    }

    /// Closes the fight: the first side given won, the others lost.
    fn end(mut self, tick: u32, sides: &[u8]) -> Log {
        for (index, side) in sides.iter().enumerate() { self.at(tick, None, EventKind::SideResolved { side: SideId(*side), result: if index == 0 { SideResult::Won } else { SideResult::Lost } }); }
        self.at(tick, None, EventKind::BattleEnded { stalled: false });
        Log { audiences:Vec::new(), events: self.events }
    }
}

fn dossier(setup: &Setup) -> Dossier {
    Dossier { people: setup.combatants.iter().map(|combatant| PersonCard { actor: combatant.id, name: format!("P{}", combatant.id.0), pronouns: Pronouns::They, traits: vec![], history: vec![] }).collect(), relations: vec![], items: vec![] }
}

/// The storylet beats a log yields: `(storylet name, cast in role order)`.
/// Checks on the way that every beat is well formed and that casting stayed in bounds.
fn recognized(lab: &Lab, setup: &Setup, log: &Log) -> Vec<(String, Vec<u16>)> {
    let dossier = dossier(setup);
    let source = Source { pack: &lab.pack, text: &lab.text, setup, dossier: &dossier, log, trace: None };
    let reading = Reading::new(source);
    let matcher = Matcher::open(source);
    let mut found = Vec::new();
    for beat in reading.beats.iter().filter(|beat| beat.storylet.is_some()) {
        let storylet = &lab.text.storylets[usize::from(beat.storylet.unwrap())];
        let cast: Vec<ActorId> = [beat.features.actor, beat.features.target, beat.features.other, beat.features.fourth].into_iter().take(storylet.roles.len()).map(|actor| actor.expect("every role is cast")).collect();
        // Bounded casting: no more roles than a sentence can hold, no more candidates than the cap.
        assert!(storylet.roles.len() <= MAX_ROLES, "{} casts {} roles", storylet.name, storylet.roles.len());
        for role in 0..storylet.roles.len() {
            let candidates = matcher.candidates(storylet, role, beat.root, &cast[..role]);
            assert!(candidates.len() <= MAX_CANDIDATES, "{} role {} had {} candidates", storylet.name, storylet.roles[role].name, candidates.len());
            assert!(candidates.contains(&cast[role]), "{} cast {:?} as {}, who was not a candidate", storylet.name, cast[role], storylet.roles[role].name);
        }
        // The beat is what the composer expects of any beat.
        assert_eq!(beat.key, lab.text.keys[usize::from(storylet.present.0)]);
        assert_eq!(beat.significance, storylet.weight);
        assert!(beat.evidence.contains(&log.events[beat.root].id), "the anchor is evidence");
        assert!(beat.evidence.windows(2).all(|pair| pair[0] < pair[1]), "evidence is ascending and distinct");
        let ticks: Vec<u32> = beat.evidence.iter().map(|id| log.get(*id).unwrap().tick).collect();
        assert_eq!(beat.span, (*ticks.iter().min().unwrap(), *ticks.iter().max().unwrap()));
        found.push((storylet.name.clone(), cast.iter().map(|actor| actor.0).collect()));
    }
    // Whatever was recognized can be said, at every tier, with no hole left open.
    for tier in [Tier::Full, Tier::Headline] {
        for sentence in narrate(&reading, tier, Viewpoint::Omniscient).sentences { assert!(!sentence.text.contains('{') && !sentence.text.contains('}'), "{}", sentence.text); }
    }
    let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
    for beat in reading.beats.iter().filter(|beat| beat.storylet.is_some()) {
        assert!(full.sentences.iter().any(|sentence| sentence.beat == beat.id && sentence.storylet == beat.storylet), "the full tier tells `{}`", beat.key);
    }
    found
}

fn casts(found: &[(String, Vec<u16>)], name: &str) -> Vec<Vec<u16>> { found.iter().filter(|(storylet, _)| storylet == name).map(|(_, cast)| cast.clone()).collect() }

/// The vitality a fresh human starts with, to write damage that means something.
fn vitality(lab: &Lab, setup: &Setup) -> i32 {
    Battle::new(&lab.pack, setup, Recorder::Off).state().actors[0].gauges[lab.pack.core.vitality.index()].max
}

#[test]
fn first_blood_is_the_first_wound_of_the_fight_dealt_across_sides() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 1)]);
    let mut script = Script::new();
    script.wound(10, 0, 1, 5);
    script.wound(20, 1, 0, 5);
    let found = recognized(&lab, &fight, &script.end(30, &[0, 1]));
    assert_eq!(casts(&found, "first-blood"), [vec![0, 1]], "striker then bled, and only the first wound counts");

    // The same wound between two of one side is no first blood (it is something else).
    let fight = setup(&lab, &[(0, 0), (1, 0), (2, 1)]);
    let mut script = Script::new();
    script.wound(10, 0, 1, 5);
    let found = recognized(&lab, &fight, &script.end(30, &[0, 1]));
    assert!(casts(&found, "first-blood").is_empty(), "{found:?}");
}

#[test]
fn a_rescue_is_stepping_into_the_second_blow_of_the_one_who_struck_the_first() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 0), (2, 1)]);
    let interposed = |wounded_at: u32, by: u16, stepped_at: u32| {
        let mut script = Script::new();
        script.wound(wounded_at, by, 1, 5);
        script.at(stepped_at, None, EventKind::Intercepted { protector: ActorId(0), protected: ActorId(1), attacker: ActorId(2) });
        recognized(&lab, &fight, &script.end(stepped_at + 10, &[0, 1]))
    };
    assert_eq!(casts(&interposed(10, 2, 40), "rescue-interposed"), [vec![0, 1, 2]], "rescuer, rescued, threat");
    // Too long after the wound, it is only someone stepping in.
    assert!(casts(&interposed(10, 2, 100), "rescue-interposed").is_empty());

    // The wound came from someone other than the one now attacking.
    let fight = setup(&lab, &[(0, 0), (1, 0), (2, 1), (3, 1)]);
    let mut script = Script::new();
    script.wound(10, 3, 1, 5);
    script.at(40, None, EventKind::Intercepted { protector: ActorId(0), protected: ActorId(1), attacker: ActorId(2) });
    assert!(casts(&recognized(&lab, &fight, &script.end(50, &[0, 1])), "rescue-interposed").is_empty());
}

#[test]
fn a_rescue_is_also_going_back_for_someone_an_enemy_put_down() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 0), (2, 1)]);
    let tended = |by: u16, downed_first: bool| {
        let mut script = Script::new();
        let down = |script: &mut Script, tick: u32| { let damage = script.wound(tick, 2, 1, 5); script.at(tick, Some(damage), EventKind::Downed { actor: ActorId(1), by: Some(ActorId(2)) }); };
        if downed_first { down(&mut script, 10); }
        script.at(50, None, EventKind::Stabilized { actor: ActorId(1), by: ActorId(by) });
        if !downed_first { down(&mut script, 60); }
        recognized(&lab, &fight, &script.end(70, &[0, 1]))
    };
    assert_eq!(casts(&tended(0, true), "rescue-tended"), [vec![0, 1, 2]], "rescuer, rescued, the one who downed them");
    // Nobody rescues themself, and tending cannot answer a fall that came after it.
    assert!(casts(&tended(1, true), "rescue-tended").is_empty());
    assert!(casts(&tended(0, false), "rescue-tended").is_empty());
}

#[test]
fn a_last_stand_is_fighting_on_outnumbered_after_the_rest_are_gone_and_never_running() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 0), (2, 1), (3, 1)]);
    let stand = |ally_falls: bool, runs: bool| {
        let mut script = Script::new();
        if ally_falls { let damage = script.wound(10, 2, 1, 5); script.at(10, Some(damage), EventKind::Died { actor: ActorId(1), by: Some(ActorId(2)) }); }
        for tick in [20, 30, 40] { script.blow(tick, 0, 2, Degree::Hit); }
        if runs { let fled = script.at(50, None, EventKind::Fled { actor: ActorId(0) }); script.at(50, Some(fled), EventKind::Left { actor: ActorId(0), how: a2_battle::pack::Leave::Flee }); }
        recognized(&lab, &fight, &script.end(60, &[1, 0]))
    };
    assert_eq!(casts(&stand(true, false), "last-stand"), [vec![0, 1]], "the one who stood, and the ally they had lost; once, however many blows followed");
    // With an ally still up it is only a fight; and whoever ran in the end made no stand.
    assert!(casts(&stand(false, false), "last-stand").is_empty());
    assert!(casts(&stand(true, true), "last-stand").is_empty());
}

#[test]
fn a_disarm_is_a_weapon_an_enemy_struck_away_that_was_never_taken_back_up() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 1)]);
    let slot = lab.pack.equipment[sword(&lab).index()].slot;
    let disarm = |recovered: bool| {
        let mut script = Script::new();
        let crippled = script.maim(10, 1, 0, Condition::Crippled);
        script.at(10, Some(crippled), EventKind::ItemDropped { actor: ActorId(0), equipment: sword(&lab), slot });
        if recovered { script.at(30, None, EventKind::ItemRecovered { actor: ActorId(0), equipment: sword(&lab), part: PartId(3) }); }
        recognized(&lab, &fight, &script.end(40, &[1, 0]))
    };
    // The dropped weapon names nobody; the disarmer is found through the blow that caused it.
    assert_eq!(casts(&disarm(false), "disarm"), [vec![1, 0]], "disarmer then disarmed");
    assert!(casts(&disarm(true), "disarm").is_empty(), "a weapon taken back up was only dropped");
}

#[test]
fn a_comeback_is_killing_the_one_who_had_you_all_but_beaten() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 1)]);
    let full = vitality(&lab, &fight);
    let comeback = |hurt: i32, winner: u8| {
        let mut script = Script::new();
        script.wound(10, 1, 0, hurt);
        let damage = script.wound(40, 0, 1, full);
        script.at(40, Some(damage), EventKind::Died { actor: ActorId(1), by: Some(ActorId(0)) });
        recognized(&lab, &fight, &script.end(50, &[winner, 1 - winner]))
    };
    // Down to a tenth while the other was untouched: three health bands behind.
    assert_eq!(casts(&comeback(full * 9 / 10, 0), "comeback"), [vec![0, 1]], "hero then fallen");
    // Barely scratched, the winner was never behind; and a kill by a side that lost turned nothing around.
    assert!(casts(&comeback(full / 10, 0), "comeback").is_empty());
    assert!(casts(&comeback(full * 9 / 10, 1), "comeback").is_empty());
}

#[test]
fn a_telegraph_is_punished_when_whoever_read_it_interrupts_it_in_time() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 1), (2, 0)]);
    let slant = AbilityId(lab.pack.abilities.iter().position(|def| def.name == "slant").unwrap() as u16);
    let punished = |observer: u16, interrupted_at: u32, same_action:bool| {
        let mut script = Script::new();
        let started = script.at(10, None, EventKind::ActionStarted { actor: ActorId(1), ability: slant, target: Some(ActorId(0)), aim: None, source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 } });
        script.at(10, Some(started), EventKind::ActionIntentObserved { observer: ActorId(observer), source: ActorId(1), cue: a2_battle::CueId(0), specificity: 2, ability: Some(slant), eta: Some(25), detail: None, started: EventId(started) });
        let interrupted_start=if same_action {started}else {
            script.at(11,Some(started),EventKind::ActionResolved {actor:ActorId(1),ability:slant,source:a2_battle::record::ActionSource {instance:a2_battle::AbilityInstanceId(0),generation:a2_battle::SourceGeneration(0),clock:0,part:None,hands:0}});
            script.at(12,None,EventKind::ActionStarted {actor:ActorId(1),ability:slant,target:Some(ActorId(0)),aim:None,source:a2_battle::record::ActionSource {instance:a2_battle::AbilityInstanceId(0),generation:a2_battle::SourceGeneration(0),clock:0,part:None,hands:0}})
        };
        let damage = script.wound(interrupted_at, 0, 1, 5);
        script.at(interrupted_at, Some(damage), EventKind::ActionInterrupted { actor: ActorId(1), ability: slant, by: Some(ActorId(0)), refund: false, source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 }, started: EventId(interrupted_start), reason: a2_battle::record::InterruptionReason::Interrupted });
        recognized(&lab, &fight, &script.end(interrupted_at + 10, &[0, 1]))
    };
    assert_eq!(casts(&punished(0, 20,true), "telegraph-punished"), [vec![0, 1]], "punisher then caught");
    // Someone else saw the tell, or the answer came long after it: an interruption, not a reading.
    assert!(casts(&punished(2, 20,true), "telegraph-punished").is_empty());
    assert!(casts(&punished(0, 200,true), "telegraph-punished").is_empty());
    assert!(casts(&punished(0,20,false),"telegraph-punished").is_empty(),"another startup of the same technique is not the observed action");
}

#[test]
fn private_reading_storylets_are_only_told_to_the_reader() {
    let lab=lab();let fight=setup(&lab,&[(0,0),(1,1),(2,0)]);let slant=ability(&lab,"slant");
    let mut script=Script::new();
    let started=script.at(10,None,EventKind::ActionStarted {actor:ActorId(1),ability:slant,target:Some(ActorId(0)),aim:None,source:a2_battle::record::ActionSource {instance:a2_battle::AbilityInstanceId(0),generation:a2_battle::SourceGeneration(0),clock:0,part:None,hands:0}});
    script.at(11,Some(started),EventKind::ActionIntentObserved {observer:ActorId(0),source:ActorId(1),cue:a2_battle::CueId(0),specificity:2,ability:Some(slant),eta:Some(25),detail:None,started:EventId(started)});
    let damage=script.wound(20,0,1,5);
    script.at(20,Some(damage),EventKind::ActionInterrupted {actor:ActorId(1),ability:slant,by:Some(ActorId(0)),refund:false,source:a2_battle::record::ActionSource {instance:a2_battle::AbilityInstanceId(0),generation:a2_battle::SourceGeneration(0),clock:0,part:None,hands:0},started:EventId(started),reason:a2_battle::record::InterruptionReason::Interrupted});
    let log=script.end(30,&[0,1]);let dossier=dossier(&fight);
    let reading=Reading::new(Source {pack:&lab.pack,text:&lab.text,setup:&fight,dossier:&dossier,log:&log,trace:None});
    let id=lab.text.storylets.iter().position(|shape|shape.name=="telegraph-punished").unwrap() as u16;
    for (viewpoint,told) in [(Viewpoint::Omniscient,true),(Viewpoint::Participant(ActorId(0)),true),(Viewpoint::Participant(ActorId(2)),false)] {
        assert_eq!(narrate(&reading,Tier::Full,viewpoint).sentences.iter().any(|sentence|sentence.storylet==Some(id)),told,"a foreign private cue cannot establish what another participant read");
    }
    let mut script=Script::new();let fact=|name:&str|a2_battle::FactKey(lab.pack.facts.iter().position(|fact|fact.name==name).unwrap() as u16);
    script.at(10,None,EventKind::FactLearned {actor:ActorId(0),fact:fact("resists"),subject:a2_battle::Subject::Species(fight.combatants[1].species),value:1,overturned:Some(fact("weak-to"))});
    let log=script.end(30,&[0,1]);
    let reading=Reading::new(Source {pack:&lab.pack,text:&lab.text,setup:&fight,dossier:&dossier,log:&log,trace:None});
    let id=lab.text.storylets.iter().position(|shape|shape.name=="wrong-briefing").unwrap() as u16;
    for (viewpoint,told) in [(Viewpoint::Omniscient,true),(Viewpoint::Participant(ActorId(0)),true),(Viewpoint::Participant(ActorId(2)),false)] {
        assert_eq!(narrate(&reading,Tier::Full,viewpoint).sentences.iter().any(|sentence|sentence.storylet==Some(id)),told,"another participant's changed belief remains private");
    }
}

fn ability(lab: &Lab, name: &str) -> AbilityId { AbilityId(lab.pack.abilities.iter().position(|def| def.name == name).unwrap() as u16) }

/// What a fighter is sure of about a technique's look, as a briefing would give it.
fn knows_the_look(lab: &Lab, of: AbilityId) -> a2_battle::KnowledgeFact {
    a2_battle::KnowledgeFact { key: lab.pack.core.signature.unwrap(), subject: a2_battle::Subject::Ability(of), value: 1, confidence: 200, provenance: a2_battle::Provenance::Briefed, last_confirmed: 0 }
}

#[test]
fn a_tell_is_recognized_when_whoever_stopped_the_technique_knew_its_look_and_had_timed_it() {
    let lab = lab();
    let slant = ability(&lab, "slant");
    let signature = lab.pack.core.signature.unwrap();
    // `briefed`: came in knowing the look. `learned`: became sure of it earlier in the fight. `timed`: could tell when it would land.
    let stopped = |briefed: bool, learned: bool, timed: bool| {
        let mut fight = setup(&lab, &[(0, 0), (1, 1)]);
        if briefed { fight.combatants[0].knowledge.push(knows_the_look(&lab, slant)); }
        let mut script = Script::new();
        if learned { script.at(5, None, EventKind::FactLearned { actor: ActorId(0), fact: signature, subject: a2_battle::Subject::Ability(slant), value: 1, overturned: None }); }
        let started = script.at(10, None, EventKind::ActionStarted { actor: ActorId(1), ability: slant, target: Some(ActorId(0)), aim: None, source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 } });
        script.at(16, Some(started), EventKind::ActionIntentObserved { observer: ActorId(0), source: ActorId(1), cue: a2_battle::CueId(0), specificity: if timed { 2 } else { 1 }, ability: None, eta: timed.then_some(24), detail: None, started: EventId(started) });
        let damage = script.wound(20, 0, 1, 5);
        script.at(20, Some(damage), EventKind::ActionInterrupted { actor: ActorId(1), ability: slant, by: Some(ActorId(0)), refund: false, source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 }, started: EventId(started), reason: a2_battle::record::InterruptionReason::Interrupted });
        recognized(&lab, &fight, &script.end(30, &[0, 1]))
    };
    for found in [stopped(true, false, true), stopped(false, true, true)] {
        assert_eq!(casts(&found, "tell-recognized"), [vec![0, 1]], "reader then caught");
        assert!(casts(&found, "telegraph-punished").is_empty(), "the plainer reading of the same moment gives way: {found:?}");
    }
    // Reading that something was coming without knowing what is the plainer shape.
    let found = stopped(false, false, true);
    assert!(casts(&found, "tell-recognized").is_empty(), "{found:?}");
    assert_eq!(casts(&found, "telegraph-punished"), [vec![0, 1]]);
    // Knowing the look is not enough if the moment could not be timed.
    assert!(casts(&stopped(true, false, false), "tell-recognized").is_empty());
}

#[test]
fn a_wrong_briefing_is_seeing_for_oneself_what_overturns_what_one_was_told_and_a_disaster_when_the_day_is_lost() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 1)]);
    let fact = |name: &str| a2_battle::FactKey(lab.pack.facts.iter().position(|def| def.name == name).unwrap() as u16);
    let species = a2_battle::Subject::Species(fight.combatants[1].species);
    let found_out = |overturned: Option<a2_battle::FactKey>, winners: &[u8]| {
        let mut script = Script::new();
        let blow = script.blow(10, 0, 1, Degree::Hit);
        script.at(10, Some(blow), EventKind::FactLearned { actor: ActorId(0), fact: fact("resists"), subject: species, value: 1, overturned });
        recognized(&lab, &fight, &script.end(30, winners))
    };
    let found = found_out(Some(fact("weak-to")), &[0, 1]);
    assert_eq!(casts(&found, "wrong-briefing"), [vec![0]]);
    assert!(casts(&found, "wrong-briefing-disaster").is_empty());
    // The same discovery on the losing side is told as what it cost, and only as that.
    let found = found_out(Some(fact("weak-to")), &[1, 0]);
    assert_eq!(casts(&found, "wrong-briefing-disaster"), [vec![0]]);
    assert!(casts(&found, "wrong-briefing").is_empty(), "{found:?}");
    // Learning something nobody had said otherwise about is only learning.
    let found = found_out(None, &[1, 0]);
    assert!(casts(&found, "wrong-briefing").is_empty() && casts(&found, "wrong-briefing-disaster").is_empty(), "{found:?}");
}

#[test]
fn a_pattern_is_exploited_when_the_third_of_the_same_technique_is_timed_and_slipped() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 1)]);
    let (slant, thrust) = (ability(&lab, "slant"), ability(&lab, "thrust"));
    // The habit throws `earlier` and then a slant at 90 that is `timed` or not and ends in `degree`.
    let slipped = |earlier: [AbilityId; 2], timed: bool, degree: Degree| {
        let mut script = Script::new();
        for (index, used) in earlier.into_iter().enumerate() { script.at(10 + 40 * index as u32, None, EventKind::ActionStarted { actor: ActorId(1), ability: used, target: Some(ActorId(0)), aim: None, source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 } }); }
        let started = script.at(90, None, EventKind::ActionStarted { actor: ActorId(1), ability: slant, target: Some(ActorId(0)), aim: None, source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 } });
        script.at(96, Some(started), EventKind::ActionIntentObserved { observer: ActorId(0), source: ActorId(1), cue: a2_battle::CueId(0), specificity: if timed { 2 } else { 1 }, ability: None, eta: timed.then_some(106), detail: None, started: EventId(started) });
        script.at(106, Some(started), EventKind::AttackResolved { attacker: ActorId(1), target: ActorId(0), ability: slant, location: None, margin: -20, degree });
        recognized(&lab, &fight, &script.end(120, &[0, 1]))
    };
    assert_eq!(casts(&slipped([slant, slant], true, Degree::Miss), "pattern-exploited"), [vec![0, 1]], "reader then habit");
    // Twice is not yet a habit: something else came between.
    assert!(casts(&slipped([slant, thrust], true, Degree::Miss), "pattern-exploited").is_empty());
    // A miss nobody timed is luck, and a blow that was timed and landed anyway is no exploit.
    assert!(casts(&slipped([slant, slant], false, Degree::Miss), "pattern-exploited").is_empty());
    assert!(casts(&slipped([slant, slant], true, Degree::Hit), "pattern-exploited").is_empty());
}

#[test]
fn a_conditioned_counter_is_a_feint_that_staggers_someone_taught_to_expect_the_skill() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 1)]);
    let (slant, feint, thrust) = (ability(&lab, "slant"), ability(&lab, "feint"), ability(&lab, "thrust"));
    let staggered = lab.pack.core.staggered.unwrap();
    // Two openers, then `last`, which staggers whoever it was thrown at.
    let wrong_footed = |openers: [AbilityId; 2], last: AbilityId| {
        let mut script = Script::new();
        for (index, used) in openers.into_iter().enumerate() { script.at(10 + 40 * index as u32, None, EventKind::ActionStarted { actor: ActorId(1), ability: used, target: Some(ActorId(0)), aim: None, source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 } }); }
        let started = script.at(90, None, EventKind::ActionStarted { actor: ActorId(1), ability: last, target: Some(ActorId(0)), aim: None, source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 } });
        let resolved = script.at(99, Some(started), EventKind::ActionResolved { actor: ActorId(1), ability: last, source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 } });
        script.at(99, Some(resolved), EventKind::StatusApplied { actor: ActorId(0), status: staggered, stacks: 1, by: Some(ActorId(1)), scope: a2_battle::state::ControlScope::Body, until: 0 });
        recognized(&lab, &fight, &script.end(120, &[1, 0]))
    };
    assert_eq!(casts(&wrong_footed([slant, slant], feint), "conditioned-counter"), [vec![0, 1]], "fooled then feinter");
    // Nobody had been taught anything: one skill is not a habit.
    assert!(casts(&wrong_footed([slant, thrust], feint), "conditioned-counter").is_empty());
    // Staggered by the real thing is just being hit.
    assert!(casts(&wrong_footed([slant, slant], slant), "conditioned-counter").is_empty());
}

#[test]
fn friendly_fire_is_a_blow_that_lands_on_ones_own_side() {
    let lab = lab();
    let friendly = |sides: [u8; 3], degree: Degree| {
        let fight = setup(&lab, &[(0, sides[0]), (1, sides[1]), (2, sides[2])]);
        let mut script = Script::new();
        script.blow(10, 0, 1, degree);
        recognized(&lab, &fight, &script.end(20, &[0, 1]))
    };
    assert_eq!(casts(&friendly([0, 0, 1], Degree::Hit), "friendly-fire"), [vec![0, 1]], "striker then struck");
    // The same blow across sides is the fight itself; a miss hurt nobody.
    assert!(casts(&friendly([0, 1, 1], Degree::Hit), "friendly-fire").is_empty());
    assert!(casts(&friendly([0, 0, 1], Degree::Miss), "friendly-fire").is_empty());
}

#[test]
fn a_rout_cascades_when_one_breaks_soon_after_an_ally_broke_or_ran() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 0), (2, 0), (3, 1)]);
    let cascade = |first: EventKind, follower_at: u32| {
        let mut script = Script::new();
        script.at(10, None, first);
        script.at(follower_at, None, EventKind::Routed { actor: ActorId(2) });
        recognized(&lab, &fight, &script.end(follower_at + 10, &[1, 0]))
    };
    assert_eq!(casts(&cascade(EventKind::Routed { actor: ActorId(1) }, 50), "rout-cascade"), [vec![2, 1]], "follower, then the one who broke first");
    assert_eq!(casts(&cascade(EventKind::Fled { actor: ActorId(1) }, 50), "rout-cascade-after-flight"), [vec![2, 1]]);
    // Long after, it is a separate failure of nerve; and an enemy's rout is no reason to break.
    assert!(cascade(EventKind::Routed { actor: ActorId(1) }, 400).is_empty());
    assert!(cascade(EventKind::Routed { actor: ActorId(3) }, 50).is_empty());
    // The first to break follows nobody.
    let mut script = Script::new();
    script.at(10, None, EventKind::Routed { actor: ActorId(2) });
    script.at(50, None, EventKind::Routed { actor: ActorId(1) });
    assert_eq!(casts(&recognized(&lab, &fight, &script.end(60, &[1, 0])), "rout-cascade"), [vec![1, 2]]);
}

#[test]
fn an_ironic_reversal_is_dying_at_the_hands_of_the_one_you_maimed_or_disarmed() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 1), (2, 1)]);
    let slot = lab.pack.equipment[sword(&lab).index()].slot;
    let reversal = |maimer: u16, sever: bool, killed: u16| {
        let mut script = Script::new();
        let ruined = script.maim(10, maimer, 0, if sever { Condition::Gone } else { Condition::Crippled });
        if sever { script.at(10, Some(ruined), EventKind::PartSevered { actor: ActorId(0), part: ARM, by: Some(ActorId(maimer)) }); }
        script.at(10, Some(ruined), EventKind::ItemDropped { actor: ActorId(0), equipment: sword(&lab), slot });
        let damage = script.wound(60, 0, killed, 5);
        script.at(60, Some(damage), EventKind::Died { actor: ActorId(killed), by: Some(ActorId(0)) });
        recognized(&lab, &fight, &script.end(70, &[0, 1]))
    };
    let found = reversal(1, true, 1);
    assert_eq!(casts(&found, "ironic-reversal"), [vec![0, 1]], "avenger then fallen");
    assert_eq!(casts(&found, "ironic-reversal-disarmed"), [vec![0, 1]], "the lost weapon is its own irony");
    // A crippled arm that stayed on is a disarming only.
    let found = reversal(1, false, 1);
    assert!(casts(&found, "ironic-reversal").is_empty());
    assert_eq!(casts(&found, "ironic-reversal-disarmed"), [vec![0, 1]]);
    // Killing someone other than the one who did it settles no score.
    let found = reversal(1, true, 2);
    assert!(casts(&found, "ironic-reversal").is_empty() && casts(&found, "ironic-reversal-disarmed").is_empty(), "{found:?}");
}

#[test]
fn a_near_miss_spoils_the_kill_when_the_one_it_spared_goes_on_to_win() {
    let lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 1)]);
    let full = vitality(&lab, &fight);
    let spoiled = |hurt: i32, degree: Degree, winner: u8| {
        let mut script = Script::new();
        script.wound(10, 1, 0, hurt);
        script.blow(20, 1, 0, degree);
        recognized(&lab, &fight, &script.end(60, &[winner, 1 - winner]))
    };
    assert_eq!(casts(&spoiled(full * 9 / 10, Degree::Miss, 0), "near-miss-spoil"), [vec![0, 1]], "spared then striker");
    // A miss at someone still strong spoiled nothing; a blow that landed was no miss; and
    // a miss that only delayed the loser's end changed nothing.
    assert!(casts(&spoiled(full / 10, Degree::Miss, 0), "near-miss-spoil").is_empty());
    assert!(casts(&spoiled(full * 9 / 10, Degree::Graze, 0), "near-miss-spoil").is_empty());
    assert!(casts(&spoiled(full * 9 / 10, Degree::Miss, 1), "near-miss-spoil").is_empty());
}

#[test]
fn casting_from_a_side_tries_at_most_sixteen_in_ascending_id_however_large_the_side() {
    let lab = lab();
    // Twenty to a side: more than any one role may consider.
    let fighters: Vec<(u16, u8)> = (0..40).map(|id| (id, u8::from(id >= 20))).collect();
    let fight = setup(&lab, &fighters);
    let cascade = |first: u16| {
        let mut script = Script::new();
        script.at(10, None, EventKind::Routed { actor: ActorId(first) });
        script.at(50, None, EventKind::Routed { actor: ActorId(0) });
        script.end(60, &[1, 0])
    };
    let log = cascade(5);
    let dossier = dossier(&fight);
    let source = Source { pack: &lab.pack, text: &lab.text, setup: &fight, dossier: &dossier, log: &log, trace: None };
    let matcher = Matcher::open(source);
    let anchor = log.events.iter().position(|event| matches!(event.kind, EventKind::Routed { actor } if actor.0 == 0)).unwrap();
    let mut sided = 0;
    for storylet in &lab.text.storylets {
        assert!(storylet.roles.len() <= MAX_ROLES);
        for (role, def) in storylet.roles.iter().enumerate() {
            // Whatever the earlier roles are bound to, a role never sees more than the cap.
            let bound: Vec<ActorId> = (0..role as u16).map(|slot| ActorId(slot * 20)).collect();
            let candidates = matcher.candidates(storylet, role, anchor, &bound);
            assert!(candidates.len() <= MAX_CANDIDATES, "{} role {}", storylet.name, def.name);
            assert!(candidates.windows(2).all(|pair| pair[0] < pair[1]), "candidates come in ascending id");
            if matches!(def.from, RoleSource::AllyOf(_) | RoleSource::EnemyOf(_) | RoleSource::WinningSide | RoleSource::LosingSide) {
                assert_eq!(candidates.len(), MAX_CANDIDATES, "{} role {}: a side of twenty fills the cap", storylet.name, def.name);
                sided += 1;
            }
        }
    }
    assert!(sided >= 3, "the shipped storylets do cast from sides");
    // The ally who broke first is inside the cap: found.
    assert_eq!(casts(&recognized(&lab, &fight, &log), "rout-cascade"), [vec![0, 5]]);
    // One beyond the sixteenth candidate is never tried, so the shape goes unrecognized
    // rather than costing a search of the whole side.
    assert!(casts(&recognized(&lab, &fight, &cascade(19)), "rout-cascade").is_empty());
}

/// One temporal predicate asked around a fixed anchor, and the evidence it should yield
/// (nothing when it should not hold).
struct Probe {
    name: &'static str,
    relation: Relation,
    ticks: Option<u32>,
    kind: &'static str,
    count: u16,
    evidence: Option<Vec<u32>>,
}

#[test]
fn temporal_predicates_keep_to_their_side_of_the_anchor_their_window_and_their_count() {
    let mut lab = lab();
    let fight = setup(&lab, &[(0, 0), (1, 0), (2, 0), (3, 1)]);
    // One rout forty ticks before someone goes down, another twenty ticks after.
    let mut script = Script::new();
    let early = script.at(10, None, EventKind::Routed { actor: ActorId(1) });
    let anchor = script.at(50, None, EventKind::Downed { actor: ActorId(0), by: Some(ActorId(3)) });
    let late = script.at(70, None, EventKind::Routed { actor: ActorId(2) });
    let log = script.end(80, &[1, 0]);
    let kind = |key: &str| a2_battle::record::EVENT_KEYS.iter().position(|known| *known == key).unwrap() as u8;
    let present = lab.text.key("downed").unwrap();
    // Each probe is anchored on the fall and asks one thing of the routs (or flights) around it.
    let probes = [
        Probe { name: "before, at the edge of the window", relation: Relation::Before, ticks: Some(40), kind: "routed", count: 1, evidence: Some(vec![early, anchor]) },
        Probe { name: "before, one tick short", relation: Relation::Before, ticks: Some(39), kind: "routed", count: 1, evidence: None },
        Probe { name: "before, anywhere earlier", relation: Relation::Before, ticks: None, kind: "routed", count: 1, evidence: Some(vec![early, anchor]) },
        Probe { name: "before, needing two", relation: Relation::Before, ticks: None, kind: "routed", count: 2, evidence: None },
        Probe { name: "after, at the edge of the window", relation: Relation::After, ticks: Some(20), kind: "routed", count: 1, evidence: Some(vec![anchor, late]) },
        Probe { name: "after, one tick short", relation: Relation::After, ticks: Some(19), kind: "routed", count: 1, evidence: None },
        Probe { name: "within, reaching only the later one", relation: Relation::Within, ticks: Some(20), kind: "routed", count: 1, evidence: Some(vec![anchor, late]) },
        Probe { name: "within, reaching neither", relation: Relation::Within, ticks: Some(19), kind: "routed", count: 1, evidence: None },
        Probe { name: "within, needing and finding two", relation: Relation::Within, ticks: Some(40), kind: "routed", count: 2, evidence: Some(vec![early, anchor, late]) },
        Probe { name: "never, of something that did not happen", relation: Relation::Never, ticks: None, kind: "fled", count: 1, evidence: Some(vec![anchor]) },
        Probe { name: "never, of something that did", relation: Relation::Never, ticks: None, kind: "routed", count: 1, evidence: None },
    ];
    lab.text.storylets = probes.iter().map(|probe| Storylet {
        name: probe.name.to_owned(), kind: StoryletKind::Observe, anchor: Pattern { kind: kind("downed"), qualifier: None, tagged: None }, roles: vec![], requires: vec![],
        temporal: vec![Temporal { relation: probe.relation, ticks: probe.ticks, pattern: Pattern { kind: kind(probe.kind), qualifier: None, tagged: None }, on: None, by: None, count: probe.count, same_technique: false }], weight: 500, present, supersedes: vec![],
    }).collect();
    // The same question asked of one person: only the rout of the one cast counts.
    let about = |role: &str, from: RoleSource| Storylet {
        name: role.to_owned(), kind: StoryletKind::Observe, anchor: Pattern { kind: kind("downed"), qualifier: None, tagged: None }, roles: vec![CastRole { name: "who".to_owned(), from }], requires: vec![],
        temporal: vec![Temporal { relation: Relation::Within, ticks: Some(100), pattern: Pattern { kind: kind("routed"), qualifier: None, tagged: None }, on: Some(0), by: None, count: 1, same_technique: false }], weight: 500, present, supersedes: vec![],
    };
    lab.text.storylets.push(about("the fallen routed", RoleSource::EventActor));
    lab.text.storylets.push(about("an ally of the fallen routed", RoleSource::EventActor));
    lab.text.storylets.last_mut().unwrap().roles = vec![CastRole { name: "fallen".to_owned(), from: RoleSource::EventActor }, CastRole { name: "who".to_owned(), from: RoleSource::AllyOf(0) }];
    lab.text.storylets.last_mut().unwrap().temporal[0].on = Some(1);

    let dossier = dossier(&fight);
    let found = Matcher::open(Source { pack: &lab.pack, text: &lab.text, setup: &fight, dossier: &dossier, log: &log, trace: None }).matches();
    for (index, probe) in probes.iter().enumerate() {
        let evidence: Option<Vec<u32>> = found.iter().find(|known| usize::from(known.storylet) == index).map(|known| known.evidence.iter().map(|id| id.0).collect());
        assert_eq!(evidence, probe.evidence, "{}", probe.name);
    }
    assert!(!found.iter().any(|known| usize::from(known.storylet) == probes.len()), "the one who fell never routed");
    let ally = found.iter().find(|known| usize::from(known.storylet) == probes.len() + 1).expect("an ally did rout");
    assert_eq!((ally.cast.clone(), ally.anchor as u32, ally.span), (vec![ActorId(0), ActorId(1)], anchor, (10, 50)), "the first ally by id who fits is cast, and the beat spans its evidence");
}

#[test]
fn recognizing_stories_in_a_finished_fight_leaves_the_fight_exactly_as_it_was() {
    let lab = lab();
    let scenario = lab.scenario("party-3v3-wolves").unwrap();
    let cell = scenario.cells().remove(0);
    for seed in [2, 6, 11] {
        let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Log);
        let before = (instance.setup.clone(), outcome.log.clone());
        let dossier = lab.dossier(&instance);
        let reading = Reading::new(Source { pack: &lab.pack, text: &lab.text, setup: &instance.setup, dossier: &dossier, log: &outcome.log, trace: None });
        assert!(reading.beats.iter().any(|beat| beat.storylet.is_some()), "seed {seed}: storylets ran over this log");
        let told: Vec<String> = [Tier::Full, Tier::Headline].into_iter().map(|tier| narrate(&reading, tier, Viewpoint::Omniscient).text()).collect();
        // Nothing the storylets were given changed under them.
        assert_eq!((&instance.setup, &outcome.log), (&before.0, &before.1));
        // The same battle run again is the same battle, and reads the same.
        let (again_instance, again) = lab.fight(scenario, seed, &cell, Recorder::Log);
        assert_eq!(outcome.state_digest, again.state_digest, "seed {seed}");
        assert_eq!(outcome.log_digest, again.log_digest, "seed {seed}");
        let reread = Reading::new(Source { pack: &lab.pack, text: &lab.text, setup: &again_instance.setup, dossier: &dossier, log: &again.log, trace: None });
        let retold: Vec<String> = [Tier::Full, Tier::Headline].into_iter().map(|tier| narrate(&reread, tier, Viewpoint::Omniscient).text()).collect();
        assert_eq!(told, retold, "seed {seed}");
    }
}

#[test]
fn storylet_beats_are_told_after_their_moment_and_explained_by_name() {
    let lab = lab();
    let mut in_full = 0;
    for name in ["party-3v3-wolves", "party-vs-kobolds"] {
        let scenario = lab.scenario(name).unwrap();
        for seed in 1..=25 {
            let told = crate::tell::Told::new(&lab, scenario, seed, 0).unwrap();
            let reading = Reading::new(told.source(&lab));
            let place = |beat: u32| reading.order.iter().position(|id| *id == beat).unwrap();
            for beat in reading.beats.iter().filter(|beat| beat.storylet.is_some()) {
                // An interpretation sits right behind the moment its anchor belongs to (or behind another reading of that moment).
                let home = reading.owner[beat.root].unwrap();
                let between = &reading.order[place(home) + 1..place(beat.id)];
                assert!(between.iter().all(|id| reading.beats[*id as usize].storylet.is_some() && reading.owner[reading.beats[*id as usize].root] == Some(home)), "{name} seed {seed}");
            }
            for tier in [Tier::Full] {
                let narration = narrate(&reading, tier, Viewpoint::Omniscient);
                let places: Vec<usize> = narration.sentences.iter().map(|sentence| place(sentence.beat)).collect();
                assert!(places.windows(2).all(|pair| pair[0] <= pair[1]), "{name} seed {seed}: the {tier:?} tier tells beats in order: {places:?}; {:?}", narration.sentences.iter().map(|sentence| (sentence.beat, sentence.storylet)).collect::<Vec<_>>());
                in_full += narration.sentences.iter().filter(|sentence| sentence.storylet.is_some()).count();
                // Every sentence is explained: a storylet by name with its cast and evidence by kind, anything else by its phrase.
                let explained = crate::tell::explained(&lab, &reading, &narration);
                let lines: Vec<&str> = explained.lines().collect();
                assert_eq!(lines.len(), narration.sentences.len() * 2);
                for (sentence, pair) in narration.sentences.iter().zip(lines.chunks(2)) {
                    assert_eq!(pair[0], sentence.text);
                    assert!(pair[1].contains("evidence #"), "{}", pair[1]);
                    match sentence.storylet {
                        Some(id) => {
                            let storylet = &lab.text.storylets[usize::from(id)];
                            assert!(pair[1].contains(&format!("storylet \"{}\" cast {}=", storylet.name, storylet.roles[0].name)) && pair[1].contains("worded by phrase"), "{}", pair[1]);
                            assert!(pair[1].contains(&format!("#{} {}", reading.source.log.events[reading.beats[sentence.beat as usize].root].id.0, reading.source.log.events[reading.beats[sentence.beat as usize].root].kind.key())), "{}", pair[1]);
                        }
                        None => assert!(pair[1].trim_start().starts_with("from phrase \""), "{}", pair[1]),
                    }
                }
            }
        }
    }
    assert!(in_full > 50, "storylets reached the full tier {in_full} times");
}

#[test]
fn the_narration_quality_corpus_passes() {
    let summary = crate::prose::quality(&lab(), false).unwrap();
    assert!(summary.starts_with(&format!("{} fights", crate::bounds::QUALITY_SEEDS * crate::bounds::QUALITY_SCENARIOS.len() as u64)), "{summary}");
}

#[test]
fn coverage_reports_what_spoke_what_stayed_silent_and_what_never_fired() {
    let lab = lab();
    let scenario = lab.scenario("party-3v3-wolves").unwrap();
    let coverage = crate::coverage::run(&lab, scenario, (1, 10));
    assert_eq!(coverage.fights, 10);
    let kind = |key: &str| a2_battle::record::EVENT_KEYS.iter().position(|known| *known == key).unwrap();
    // Every blow reaches prose; action beginnings can also become storylet evidence.
    assert_eq!(coverage.narrated[kind("attack-resolved")], coverage.occurred[kind("attack-resolved")]);
    assert!(!coverage.silent().contains(&kind("action-started")));
    let first_blood = lab.text.storylets.iter().position(|storylet| storylet.name == "first-blood").unwrap();
    // A first wound is told as a first only of someone who lived: for one who fell, the fall is the story.
    assert!((3..=10).contains(&coverage.fired[first_blood]), "first blood fired in {} of 10 fights", coverage.fired[first_blood]);
    assert!(coverage.tellers.contains_key(&(kind("wound-created"), crate::coverage::Teller::Storylet(first_blood as u16))));
    let report = crate::coverage::text(&lab, &scenario.name, &coverage);
    for heading in ["event kinds told", "event kinds that occurred and were never told", "phrases never selected", "storylets (beats recognized"] { assert!(report.contains(heading), "{report}"); }
    // No wolf pack fights with its own, so this one is reported as never having fired.
    assert!(report.lines().any(|line| line.contains("friendly-fire") && line.ends_with("never fired")), "{report}");
    assert!(report.contains("storylet \"first-blood\" ×"), "{report}");
}

#[test]
fn a_telling_recalls_only_what_the_dossier_holds_and_says_whose_work_a_mended_blade_was() {
    use a2_battle_text::{Citation, History, ItemCard, Outsider, Relation};
    let lab = lab();
    let mut fight = setup(&lab, &[(0, 0), (1, 0), (2, 1)]);
    // Each of the party's blades is a thing of its own, known by a key.
    for (index, combatant) in fight.combatants.iter_mut().enumerate() { for equipped in &mut combatant.equipment { equipped.provenance = index as u32 + 1; } }
    let mut script = Script::new();
    script.wound(10, 2, 0, 5);
    let log = script.end(30, &[0, 1]);
    let told = |dossier: &Dossier| {
        let reading = Reading::new(Source { pack: &lab.pack, text: &lab.text, setup: &fight, dossier, log: &log, trace: None });
        let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
        for sentence in &full.sentences { if let Some(citation) = sentence.cites { assert!(dossier.bears_out(&fight, citation), "`{}` cites {citation:?}, which is not in the dossier", sentence.text); } }
        full.sentences.into_iter().filter(|sentence| sentence.cites.is_some()).map(|sentence| (sentence.cites.unwrap(), sentence.text)).collect::<Vec<_>>()
    };
    // Nothing known of anyone: nothing is recalled.
    let bare = dossier(&fight);
    assert!(told(&bare).is_empty());
    // A blade someone mended: the telling says whose work it was, by name.
    let mut mended = bare.clone();
    mended.items.push(ItemCard { provenance: 1, name: None, maker: None, material: None, repairs: vec![Outsider { name: "Lisbeth".to_owned(), key: 1 }] });
    let recalled = told(&mended);
    assert_eq!(recalled.len(), 1, "one thing from before is enough: {recalled:?}");
    assert_eq!(recalled[0].0, Citation::Mender(1));
    assert!(recalled[0].1.contains("Lisbeth"), "{}", recalled[0].1);
    // Its maker is named before its mender, and a friend who was there before either.
    mended.items[0].maker = Some(Outsider { name: "Agil".to_owned(), key: 2 });
    let recalled = told(&mended);
    assert_eq!(recalled[0].0, Citation::Maker(1));
    assert!(recalled[0].1.contains("Agil") && !recalled[0].1.contains("Lisbeth"), "{}", recalled[0].1);
    mended.relations.push((ActorId(0), ActorId(1), Relation::Friend));
    let recalled = told(&mended);
    assert_eq!(recalled[0].0, Citation::Relation(ActorId(0), ActorId(1), Relation::Friend));
    assert!(recalled[0].1.contains("P0") && recalled[0].1.contains("P1"), "{}", recalled[0].1);
    // An old loss, and an earlier fight come through, are recalled when nothing nearer is known.
    let mut scarred = bare.clone();
    scarred.people[0].history = vec![History::Survivor];
    assert_eq!(told(&scarred)[0].0, Citation::History(ActorId(0), History::Survivor));
    scarred.people[0].history = vec![History::Scarred, History::Survivor];
    assert_eq!(told(&scarred)[0].0, Citation::History(ActorId(0), History::Scarred));
    // A citation the dossier does not hold is not borne out, whatever a sentence might claim.
    assert!(!bare.bears_out(&fight, Citation::Maker(1)) && !bare.bears_out(&fight, Citation::Relation(ActorId(0), ActorId(1), Relation::Friend)));
    assert!(!bare.bears_out(&fight, Citation::CarriedWound(ActorId(0), ARM)));
}

/// The beats of a boss fight are told in the fights where they happen: every fight in
/// which the lord's tail breaks says what that took from him, and being staggered is
/// told as the opening it is.
#[test]
fn the_lords_turns_are_told_when_they_happen() {
    let lab = lab();
    let scenario = lab.scenario("boss-floor1-tail").unwrap();
    let cell = scenario.cells().remove(0);
    let key = |name: &str| lab.text.keys.iter().position(|key| key == name).unwrap_or_else(|| panic!("the narration pack has the phrase {name}"));
    let (tail_broken, exposed, enraged) = (key("lord-tail-broken"), key("lord-exposed"), key("lord-enraged"));
    let (mut broke, mut opened, mut raged) = (0, 0, 0);
    for seed in 1..=40 {
        let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Log);
        let dossier = lab.dossier(&instance);
        let source = Source { pack: &lab.pack, text: &lab.text, setup: &instance.setup, dossier: &dossier, log: &outcome.log, trace: None };
        let reading = Reading::new(source);
        let told = |phrase: usize| reading.beats.iter().any(|beat| beat.storylet.is_some() && lab.text.keys.iter().position(|key| key == beat.key) == Some(phrase));
        let lord = instance.actors.iter().find(|(name, _)| name == "illfang").unwrap().1;
        let body = &lab.pack.bodies[source.body(lord).map(|body| lab.pack.bodies.iter().position(|known| std::ptr::eq(known, body)).unwrap()).unwrap()];
        let tail_gone = outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::PartConditionChanged { actor, part, to, .. } if actor == lord && body.parts[part.index()].name == "tail" && to >= Condition::Crippled));
        assert_eq!(told(tail_broken), tail_gone, "seed {seed}: the tail beat is told exactly when the tail breaks");
        let wild = outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::StatusApplied { actor, status, .. } if actor == lord && lab.pack.statuses[status.index()].name == "lord-enraged"));
        assert_eq!(told(enraged), wild, "seed {seed}: the last quarter is marked exactly when it begins");
        broke += usize::from(tail_gone);
        opened += usize::from(told(exposed));
        raged += usize::from(wild);
        // Whatever is said of him is said by name.
        for sentence in narrate(&reading, Tier::Full, Viewpoint::Omniscient).sentences { assert!(!sentence.text.contains("illfang") && !sentence.text.contains("omeone"), "seed {seed}: {}", sentence.text); }
    }
    // Anatomical death can skip later forms; require a witnessed sample,
    // then verify narration against each actual event above. Balance has its own suite.
    assert!(broke >= 8 && opened >= 3 && raged > 0, "across 40 fights the tail broke in {broke}, he was caught open in {opened} and reached his last quarter in {raged}");
}

fn tempo_opening(kind: a2_battle::tempo::Meeting) -> EventKind {
    use a2_battle::tempo::{Approach, NoticeParts};
    EventKind::Opening { kind, distance:1, notice:[0,0], parts:[NoticeParts {watch:0,stealth:0,approach:0,hidden:0,ground:0,perturbation:0,margin:0};2], approaches:[Approach::Travelling,Approach::LyingInWait] }
}

#[test]
fn a_fight_is_named_for_the_course_it_took() {
    use a2_battle_text::tempo::{Shape, shape};
    let lab = lab();
    let setup = setup(&lab, &[(0, 0), (1, 1)]);
    let dossier = dossier(&setup);
    let surging = lab.pack.rules.tempo_tide_surging;
    let shaped = |log: &Log| shape(Source { pack: &lab.pack, text: &lab.text, setup: &setup, dossier: &dossier, log, trace: None });
    // The party took a beating at the start (the tide ran against it) and then won: a comeback.
    let mut script = Script::new();
    script.wound(1, 1, 0, 200);
    script.at(1, None, EventKind::TideChanged { from: 0, to: -surging, by: Some(ActorId(1)) });
    script.wound(2, 0, 1, 300);
    script.wound(3, 0, 1, 300);
    script.at(3, None, EventKind::TideChanged { from: -surging, to: surging, by: Some(ActorId(0)) });
    assert_eq!(shaped(&script.end(10, &[0, 1])), Shape::Comeback);
    // The tide ran against the party for a moment but it never took more than a scratch to the lord's thousand: not a comeback.
    let mut script = Script::new();
    script.wound(1, 1, 0, 10);
    script.at(1, None, EventKind::TideChanged { from: 0, to: -surging, by: Some(ActorId(1)) });
    script.wound(2, 0, 1, 500);
    script.wound(3, 0, 1, 500);
    script.at(3, None, EventKind::TideChanged { from: -surging, to: surging, by: Some(ActorId(0)) });
    assert_ne!(shaped(&script.end(10, &[0, 1])), Shape::Comeback);
    // One of the winners losing heart and running does not make the fight a rout; the losers running does.
    let mut script = Script::new();
    script.wound(1, 0, 1, 100);
    script.at(2, None, EventKind::Routed { actor: ActorId(0) });
    assert_ne!(shaped(&script.end(10, &[0, 1])), Shape::Rout);
    let mut script = Script::new();
    script.wound(1, 0, 1, 100);
    script.at(2, None, EventKind::Routed { actor: ActorId(1) });
    assert_eq!(shaped(&script.end(10, &[0, 1])), Shape::Rout);
}

#[test]
fn tempo_storylets_each_have_a_positive_and_a_near_miss() {
    use a2_battle::tempo::{Deed, Meeting};
    use a2_battle::record::MoraleState;
    let lab=lab(); let setup=setup(&lab,&[(0,0),(1,0),(2,1)]);
    let morale=lab.pack.core.morale.unwrap(); let cornered=lab.pack.core.cornered.unwrap(); let shaken=lab.pack.core.shaken.unwrap();
    let pressing=lab.pack.rules.tempo_tide_pressing; let surging=lab.pack.rules.tempo_tide_surging;
    let tide=|from,to,actor|EventKind::TideChanged {from,to,by:Some(ActorId(actor))};
    let mut fixtures:Vec<(&str,Log,Log,&str)>=Vec::new();
    let mut yes=Script::new();yes.at(0,None,tempo_opening(Meeting::Ambush(1)));yes.at(1,None,tide(0,-pressing,2));
    let mut no=Script::new();no.at(0,None,tempo_opening(Meeting::Ambush(1)));no.at(1,None,tide(0,-pressing,2));no.at(2,None,tide(-pressing,0,0));
    fixtures.push(("caught-napping",yes.end(20,&[1,0]),no.end(20,&[1,0]),"the surprised side regained even ground"));
    let mut yes=Script::new();yes.at(0,None,tempo_opening(Meeting::Ambush(1)));
    let mut no=Script::new();no.at(0,None,tempo_opening(Meeting::Meeting));
    fixtures.push(("turned-the-ambush",yes.end(20,&[0,1]),no.end(20,&[0,1]),"the winner had never been surprised"));
    let mut yes=Script::new();yes.at(0,None,tempo_opening(Meeting::Drop(0)));yes.blow(1,0,2,Degree::Hit);
    let mut no=Script::new();no.at(0,None,tempo_opening(Meeting::Drop(0)));no.blow(1,2,0,Degree::Hit);no.blow(2,0,2,Degree::Hit);
    fixtures.push(("saw-them-first",yes.end(20,&[0,1]),no.end(20,&[0,1]),"the other side struck before the watcher used the drop"));
    let mut yes=Script::new();yes.at(1,None,tide(0,-pressing,2));let deed=yes.at(2,None,EventKind::Deed {actor:ActorId(0),target:ActorId(2),kind:Deed::FoeFelled});yes.at(2,Some(deed),EventKind::GaugeChanged {actor:ActorId(1),gauge:morale,from:10,to:30});yes.at(2,Some(deed),tide(-pressing,pressing,0));
    let mut no=Script {events:yes.events.clone()};no.at(3,None,tide(pressing,-pressing,2));
    fixtures.push(("the-turn",yes.end(20,&[0,1]),no.end(20,&[0,1]),"the lead did not stay"));
    let mut yes=Script::new();yes.at(1,None,EventKind::StatusApplied {actor:ActorId(0),status:shaken,by:None,stacks:1, scope: a2_battle::state::ControlScope::Body, until: 0 });let deed=yes.at(2,None,EventKind::Deed {actor:ActorId(1),target:ActorId(2),kind:Deed::TellingBlow});yes.at(2,Some(deed),EventKind::GaugeChanged {actor:ActorId(0),gauge:morale,from:10,to:30});yes.at(3,None,EventKind::Deed {actor:ActorId(0),target:ActorId(2),kind:Deed::TellingBlow});
    let mut no=Script {events:yes.events.clone()};no.events[3].cause=None;
    let mut yes=Script::new();yes.at(1,None,EventKind::MoraleStateChanged {actor:ActorId(0),state:MoraleState::Exultant});yes.at(3,None,EventKind::Downed {actor:ActorId(0),by:Some(ActorId(2))});
    let mut no=Script::new();no.at(1,None,EventKind::MoraleStateChanged {actor:ActorId(0),state:MoraleState::Exultant});no.at(2,None,EventKind::MoraleStateChanged {actor:ActorId(0),state:MoraleState::Steady});no.at(3,None,EventKind::Downed {actor:ActorId(0),by:Some(ActorId(2))});
    fixtures.push(("overreached",yes.end(20,&[1,0]),no.end(20,&[1,0]),"exultation had ended before the fall"));
    let mut yes=Script::new();yes.at(1,None,EventKind::StatusApplied {actor:ActorId(0),status:cornered,by:None,stacks:1, scope: a2_battle::state::ControlScope::Body, until: 0 });yes.at(3,None,tide(-pressing,pressing,0));
    let mut no=Script {events:yes.events.clone()};no.at(4,None,EventKind::Fled {actor:ActorId(0)});
    fixtures.push(("backs-to-the-wall",yes.end(20,&[0,1]),no.end(20,&[0,1]),"the cornered fighter fled"));
    let mut yes=Script::new();yes.at(1,None,EventKind::Downed {actor:ActorId(1),by:Some(ActorId(2))});yes.at(2,None,EventKind::Covered {actor:ActorId(0),target:ActorId(1),until:20});
    let mut no=Script {events:yes.events.clone()};no.events[2].kind=EventKind::Covered {actor:ActorId(0),target:ActorId(1),until:19};
    fixtures.push(("stood-over",yes.end(20,&[0,1]),no.end(20,&[0,1]),"cover expired before the ending"));
    let mut yes=Script::new();yes.at(1,None,EventKind::Switched {actor:ActorId(0),partner:ActorId(1),enemy:ActorId(2),until:10,timely:true});let blow=yes.blow(2,1,2,Degree::Hit);yes.at(2,Some(blow),EventKind::Downed {actor:ActorId(2),by:Some(ActorId(1))});
    let mut no=Script {events:yes.events.clone()};no.events[2].tick=10;no.events[3].tick=10;
    fixtures.push(("the-switch",yes.end(20,&[0,1]),no.end(20,&[0,1]),"the finishing blow came after the opening closed"));
    let mut yes=Script::new();yes.at(1,None,EventKind::Switched {actor:ActorId(0),partner:ActorId(1),enemy:ActorId(2),until:1,timely:false});yes.wound(2,2,1,1);
    let no=Script {events:yes.events[..2].to_vec()};
    fixtures.push(("late-to-the-switch",yes.end(20,&[0,1]),no.end(20,&[0,1]),"the late arrival took no blow"));
    let mut yes=Script::new();yes.at(1,None,EventKind::Routed {actor:ActorId(0)});yes.at(20,None,EventKind::SideResolved {side:SideId(0),result:SideResult::Fled});
    let mut no=Script::new();let hp=vitality(&lab,&setup);no.wound(1,2,0,hp);no.wound(2,2,1,hp);no.at(3,None,EventKind::Routed {actor:ActorId(0)});no.at(20,None,EventKind::SideResolved {side:SideId(0),result:SideResult::Fled});
    let mut yes=Script::new();yes.at(1,None,tide(0,pressing,0));yes.at(2,None,tide(pressing,-pressing,2));yes.at(3,None,tide(-pressing,surging,0));yes.at(4,None,tide(surging,-pressing,2));
    let no=Script {events:yes.events[..4].to_vec()};
    fixtures.push(("see-saw",yes.end(20,&[0,1]),no.end(20,&[0,1]),"there were fewer than three turns"));
    for (name,yes,no,reason) in fixtures {
        assert!(!casts(&recognized(&lab,&setup,&yes),name).is_empty(),"{name}: positive fixture was not recognized");
        assert!(casts(&recognized(&lab,&setup,&no),name).is_empty(),"{name}: near miss matched despite {reason}");
    }
}

#[test]
fn tempo_phrases_reactions_and_stress_are_visible_without_changing_the_fight() {
    use a2_battle::tempo::Deed;
    use a2_battle::setup::{NerveEntry,NerveEffect,NerveLevel,NerveSetup};
    let lab=lab();let mut setup=setup(&lab,&[(0,0),(1,0),(2,1)]);
    let stress=lab.pack.core.stress.unwrap();let morale=lab.pack.core.morale.unwrap();
    setup.combatants[0].start_gauges.push((stress,30));
    setup.combatants[0].nerve=Some(NerveSetup {armed:1,strain_share:1000,levels:vec![NerveLevel {level:1,threshold:60,rearm_below:0,hold_permille:0,entries:vec![NerveEntry {entry:7,mark:3,weight:1,held:false,effect:NerveEffect::Freeze {ticks:90}}]}],reprieve_ticks:0,reprieve_remaining:0});
    let mut dossier=dossier(&setup);dossier.people[1].traits.push("warm-hearted".into());dossier.people[2].traits.push("rattled-easily".into());
    let mut script=Script::new();script.at(0,None,tempo_opening(a2_battle::tempo::Meeting::Meeting));
    let first=script.blow(1,0,2,Degree::Hit);
    let deed=script.at(2,Some(first),EventKind::Deed {actor:ActorId(0),target:ActorId(2),kind:Deed::TellingBlow});
    script.at(2,Some(deed),EventKind::GaugeChanged {actor:ActorId(1),gauge:morale,from:20,to:25});
    script.at(2,Some(deed),EventKind::MoraleStateChanged {actor:ActorId(1),state:a2_battle::record::MoraleState::Heartened});
    script.at(2,Some(deed),EventKind::GaugeChanged {actor:ActorId(2),gauge:morale,from:40,to:20});
    script.at(2,Some(deed),EventKind::TideChanged {from:0,to:lab.pack.rules.tempo_tide_surging,by:Some(ActorId(0))});
    let blow=script.blow(3,0,2,Degree::Hit);
    script.at(3,Some(blow),EventKind::GaugeChanged {actor:ActorId(0),gauge:stress,from:30,to:70});
    script.at(3,Some(blow),EventKind::NerveTest {actor:ActorId(0),level:1,entry:7,mark:3,held:false});
    let log=script.end(20,&[0,1]);let before=log.clone();
    let source=Source {pack:&lab.pack,text:&lab.text,setup:&setup,dossier:&dossier,log:&log,trace:None};
    let reading=Reading::new(source);
    let full=narrate(&reading,Tier::Full,Viewpoint::Omniscient);
    // Morale that moved only a gauge is not prose: nobody changed state, so nothing is said of it.
    assert!(!full.text().contains("way out")&&!full.sentences.iter().any(|sentence|sentence.text.contains("morale")),"{}",full.text());
    // A telling blow the others saw is the blow's own news: whoever it heartened or shook is in the ledger beside the blow, not a sentence of its own.
    assert!(!full.text().contains("took heart")&&!full.text().contains("faltered")&&!full.text().contains("turned the fight"),"{}",full.text());
    assert!(full.text().contains("P0 froze"),"{}",full.text());
    let participant=narrate(&reading,Tier::Full,Viewpoint::Participant(ActorId(1)));
    assert!(!participant.text().contains("P2 looked at the way out"),"private morale was exposed");
    let sheet=a2_battle_text::sheet::sheet(&reading,Viewpoint::Omniscient,&a2_battle_text::Plain);
    assert!(sheet.contains("Stress entering: 30") && sheet.contains("Stress after: 70"),"{sheet}");
    assert!(sheet.contains("data-stress=\"true\"") && sheet.contains("tide-chip"),"{sheet}");
    assert!(sheet.contains("P0 and P1 against P2") && sheet.contains("; P0 and P1 let P2 go, and nobody fell."),"{sheet}");
    assert!(!sheet.contains("one-sided fight:"),"a fight is named in a clause after its sides, not by a label before them: {sheet}");
    let private=a2_battle_text::sheet::sheet(&reading,Viewpoint::Participant(ActorId(1)),&a2_battle_text::Plain);
    assert!(!private.contains("Stress entering: 30")&&!private.contains("Stress after: 70"),"private stress was exposed");
    assert_eq!(log,before,"telling cannot mutate its source");
}

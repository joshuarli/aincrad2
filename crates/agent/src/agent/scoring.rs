//! Authored considerations and trait policy inputs.
use super::*;
use a2_content::ConsiderationDef;

pub(super) fn ratio(value: u32, maximum: u32) -> i32 {
    i32::try_from(mul_div(i64::from(value), 1000, i64::from(maximum.max(1)))).expect("status fraction fits")
}

pub fn input(view: &Deliberation, content: &Content, name: Input, argument: Option<&ConsiderationArgument>) -> i32 {
    match name {
        Input::ArmorUpgradeAvailable => if armor_supply(view, content).is_some() { 1000 } else { 0 },
        Input::ArmorDefenseGain => armor_supply(view, content).map_or(0, |(_, _, gain)| i32::from(gain)),
        Input::WeaponSupplyAvailable => if weapon_supply(view, content).is_some() { 1000 } else { 0 },
        Input::WeaponAttackGain => weapon_supply(view, content).map_or(0, |(_, _, gain)| i32::from(gain)),
        Input::CanMake => if choose_recipe_in(view, content, false).is_some_and(|recipe| station_town(view, content, recipe.station).is_some()) { 1000 } else { 0 },
        Input::CraftMaterialNeeded => if craft_material_zone(view, content).is_some() { 1000 } else { 0 },
        Input::HasWares => if view.has_wares() { 1000 } else { 0 },
        Input::CraftSuppliesKnown => if supply_run(view, content).is_some() { 1000 } else { 0 },
        Input::StockDearerElsewhere => if dearest_stock_town(view, content).is_some() { 1000 } else { 0 },
        Input::Trait => {
            let Some(ConsiderationArgument::Trait(id)) = argument else { panic!("trait input requires a trait argument"); };
            view.mind.traits.iter().find(|t| t.kind == *id).map_or(0, |t| i32::from(t.value.get()))
        },
        Input::NeedsTrainingForFrontier => if frontier(view, content).is_none() && training_zone(view, content).is_some()
            && view.known_locations(content).iter().map(|id| &content.locations[id.index()]).any(|location| !location.safe && location.kind != a2_content::LocationKind::Boss
                && information_gain(view, content, location.id) > 0 && route(view, content, location.id).is_some() && risk(view, content, location.id) > 0) { 1000 } else { 0 },
        Input::NeedsNewTrainingZone => if training_zone(view, content).is_none() { 1000 } else { 0 },
        Input::BelievedTrainingDangerMinusRiskTolerance => training_zone(view, content).map_or(1000, |location| risk(view, content, location)),
        Input::BossNavigationNeeded => boss_navigation_needed(view, content),
        Input::FrontierInformationGain => frontier(view, content).map_or(0, |location| information_gain(view, content, location)),
        Input::RecruitmentFrontierInformationGain => recruitment_frontier(view, content).map_or(0, |location| information_gain(view, content, location)),
        Input::KnownZoneInformationGain => hunting_zone(view, content, false).map_or(0, |location| information_gain(view, content, location)),
        Input::RaidLevelGap => i32::from(raid_level_asked(view, content).saturating_sub(u16::from(view.me.level))),
        Input::RaidLevelReady => if u16::from(view.me.level) >= raid_level_asked(view, content) { 1000 } else { 0 },
        Input::RaidRosterSeen => roster::seen(view, content),
        Input::FormedRaidMember => if view.me.raid.is_some() { 1000 } else { 0 },
        Input::GuildRaidResolve => cohesion::raid_resolve(view,content),
        Input::UpgradeMaterialDeficit => i32::try_from(upgrade_deficit(view, content)).expect("material deficit fits input"),
        Input::UpgradeMaterialSourceUnavailable => if missing_upgrade_material(view, content).is_some_and(|kind| material_zone(view, content, kind).is_none()) { 1000 } else { 0 },
        Input::WeaponUpgradePossible => if next_tempering(view, content).is_some() { 1000 } else { 0 },
        Input::FishingWaterKnown => if life::water::fishing_water(view, content, false).is_some() { 1000 } else { 0 },
        Input::StalkingGroundKnown => if life::game::stalking_ground(view, content).is_some() { 1000 } else { 0 },
        Input::NamedFishWithinReach => if life::water::fishing_water(view, content, true).is_some() { 1000 } else { 0 },
        Input::UnsearchedPlaceKnown => if life::water::unsearched_place(view, content).is_some() { 1000 } else { 0 },
        Input::CatchBuyerKnown => if life::water::catch_buyer_location(view, content).is_some() { 1000 } else { 0 },
        Input::CatchForBuyer => score_input(life::water::catch_for_buyer(view, content)),
        Input::Level => i32::from(view.me.level),
        Input::HpFraction => ratio(view.me.hp, view.me.hp_max),
        Input::Fatigue => i32::from(view.me.fatigue),
        Input::Wallet => score_input(i64::from(view.me.col)),
        Input::WeaponPlus => view.me.weapon.as_ref().map_or(0, |w| i32::from(w.plus)),
        Input::WeaponDurability => view.me.weapon.as_ref().map_or(0, |w| i32::from(w.durability)),
        Input::Proficiency => argument.and_then(|a| match a { ConsiderationArgument::Skill(id) => Some(*id), _ => None }).and_then(|id| view.me.skills.iter().find(|s| s.skill == id)).map_or(0, |s| i32::from(s.proficiency.get())),
        Input::CanSlot => i32::from(argument.is_some_and(|a| matches!(a, ConsiderationArgument::Skill(id) if !content.is_retired(*id)))) ,
        Input::SlotSwitchCost => argument.and_then(|a| match a { ConsiderationArgument::Skill(id) => Some(*id), _ => None }).and_then(|id| skill_slot(view, id)).and_then(|slot| view.me.skills.iter().find(|s| s.slot == slot)).map_or(0, |s| i32::from(s.proficiency.get())),
        Input::DaysInCareer => i32::try_from(view.time.day.saturating_sub(view.mind.career_since.day())).expect("elapsed days fit"),
        Input::BelievedZoneDanger => match argument {
            Some(ConsiderationArgument::Location(id)) => zone_danger(view, content, *id).unwrap_or(0),
            None => hunting_zone(view, content, false).and_then(|l| zone_danger(view, content, l)).unwrap_or(0),
            _ => panic!("zone danger requires a location argument"),
        },
        Input::BelievedFrontierDangerMinusRiskTolerance => frontier(view, content).map_or(1000, |l| risk(view, content, l)) ,
        Input::BelievedZoneDangerMinusRiskTolerance => hunting_zone(view, content, false).and_then(|l| zone_danger(view, content, l).map(|d| d + feared_danger(view, content, l)))
            .map_or(1000, |d| (d - i32::from(view.me.level)) * content.agent_scoring.danger_level_weight - trait_value(view, content, TraitName::Boldness)),
        Input::KnowsLocation => {
            let Some(ConsiderationArgument::Location(id)) = argument else { panic!("location input requires a location argument"); };
            i32::from(knows_location(view, content, *id))
        },
        Input::KnowsNpcSmith => i32::from(npc_smith_location(view, content).is_some()),
        Input::KnownSmithCount => {
            let Some(smith) = content.runtime.career(CareerName::Smith) else { return 0; };
            i32::try_from(view.relationships.iter().filter(|known| known.occupation == Some(smith)).count() + usize::from(view.mind.career == Some(smith))).expect("bounded relationships")
        }
        Input::UnsoldValuableFacts => i32::try_from(view.knowledge_where(content, |kind, confidence| content.facts[kind.index()].price > 0 && confidence.get() >= content.tuning.assumption_confidence).count()).expect("bounded beliefs"),
        // What is held of the boss the person stands before; what they know of one long fallen prepares them for nothing.
        Input::BossPatternConfidence => fact_kind(content, FactName::BossPattern).zip(standing_boss(view, content)).map_or(0, |(kind, boss)| view.beliefs.of_kind(kind).filter(|b| b.fact.a == u32::from(boss.id.0)).map(|b| i32::from(b.confidence.get())).min().unwrap_or(0)),
        Input::PartySize => view.me.party.as_ref().filter(|p| !p.suspended).map_or(1, |p| i32::try_from(p.members.len()).expect("bounded party")),
        Input::Trust | Input::Affinity | Input::KnownReliability => {
            let target = best_smith(view, content).or_else(|| friend(view));
            let edge = target.and_then(|id| view.relationships.with(id));
            edge.map_or(0, |r| if name == Input::Affinity { i32::from(r.affinity) } else { i32::from(r.trust) })
        }
        Input::FriendsInOccupation => {
            let Some(ConsiderationArgument::Career(occupation)) = argument else { panic!("occupation input requires a career argument"); };
            i32::try_from(view.relationships.iter().filter(|r| r.friend && r.occupation == Some(*occupation)).count()).expect("bounded friends")
        }
        Input::MinutesUntilNextObligation => view.commitments.iter().filter(|c|!matches!(c.proposal,Proposal::Membership)).filter_map(|c| c.window.as_ref()).map(|w| w.start.0.saturating_sub(now(view).0)).min().map_or(i32::MAX, |m| i32::try_from(m).expect("window fits")),
        Input::ObligationValue => view.commitments.iter().filter(|c|!matches!(c.proposal,Proposal::Membership)).map(|c| proposal_value(view, content, &c.proposal)).max().unwrap_or(0),
        Input::DaysSinceWitnessedDeath | Input::DaysSinceBetrayal => {
            view.relationships.iter().flat_map(|r| r.memories.iter()).filter(|memory| if name == Input::DaysSinceBetrayal { memory.class.broken } else { witnessed_death(memory) })
                .map(|m| view.time.day.saturating_sub(m.time.day())).min().map_or(i32::MAX, |d| i32::try_from(d).expect("days fit"))
        }
    }
}

// A formed raid supplies the destination. Other explorers prepare for the first
// boss they believe still stands, using only their own usable route knowledge.
fn boss_navigation_needed(view: &Deliberation, content: &Content) -> i32 {
    let boss = match &view.me.raid {
        Some(raid) => Some(&content.bosses[raid.boss.index()]),
        None => standing_boss(view, content),
    };
    let Some(boss) = boss.filter(|boss| !content.is_retired(boss.id) && !content.is_retired(boss.location) && !believes_fallen(view, content, boss.id)) else { return 0; };
    if view.me.location == boss.location { return 0; }
    if knows_location(view, content, boss.location) && route(view, content, boss.location).is_some() { 0 } else { 1000 }
}

pub(super) fn scores(view: &Deliberation, content: &Content, refs: &[WeightedConsideration], base: i32) -> (i32, bool, Vec<Reason>) {
    let mut terms = Vec::new();
    let (total, allowed) = evaluate_scores(view, content, refs, base, |id, weight| {
        terms.push(Reason { reference: ReasonRef::Consideration { id, name: content.considerations[id.index()].name.clone() }, weight });
    });
    (total, allowed, terms)
}

// Utility comparisons do not retain explanations. Both paths share the exact
// contribution and gate arithmetic so requesting a trace cannot change a choice.
pub(super) fn utility(view: &Deliberation, content: &Content, refs: &[WeightedConsideration], base: i32) -> (i32, bool) {
    evaluate_scores(view, content, refs, base, |_, _| {})
}

fn raid_approach_multiplier(consideration: &ConsiderationDef, input: Input) -> i32 {
    if input == Input::RaidLevelReady && consideration.name == "ready-for-a-call" { 4 } else { 1 }
}

fn promising_raid_approach(view: &Deliberation, content: &Content) -> bool {
    let Some((boss, organizer, hub)) = joinable_raid(view, content) else { return false; };
    if hub == view.me.location || view.here.players.iter().any(|player| player.player == organizer) ||
        view.relationships.is_friend(organizer) || needs_recovery(view, content) {
        return false;
    }
    let now = now(view);
    let Some(seen) = view.relationships.with(organizer).and_then(|edge| edge.seen) else { return false; };
    if seen.at != hub || seen.time > now ||
        seen.time.plus_minutes(u32::from(content.tuning.max_episode_minutes)) < now {
        return false;
    }
    let Some(start) = belief(view, content, FactName::RaidMeeting, u32::from(boss.0), organizer.0)
        .and_then(|meeting| u32::try_from(meeting.value).ok()) else { return false; };
    route(view, content, hub).is_some_and(|(_, minutes)| minutes < start - now.0)
}

pub(super) fn contribution_ceiling(content:&Content,consideration:ConsiderationId)->i32 {
    let c=&content.considerations[consideration.index()];
    let ceiling = content.curves[c.curve.index()].curve.points().iter().map(|&(_,shaped)|i32::try_from(mul_div(i64::from(c.weight),i64::from(shaped),1000)).expect("utility contribution fits")).max().expect("a curve has points");
    ceiling.max(ceiling * raid_approach_multiplier(c, content.runtime.input(c.id)))
}

pub(super) fn utility_ceiling(content:&Content,refs:&[WeightedConsideration],base:i32)->i32 {
    refs.iter().map(|reference|contribution_ceiling(content,reference.consideration)).fold(base,|total,contribution|total.checked_add(contribution).expect("utility sum overflow"))
}

pub(super) struct Weighed {pub(super) contribution:i32,pub(super) refusal:Option<crate::instrumentation::Reason>}

pub(super) fn weigh(view:&Deliberation,content:&Content,reference:&WeightedConsideration)->Weighed {
    let c=&content.considerations[reference.consideration.index()];
    let kind = content.runtime.input(c.id);
    let value=input(view,content,kind,c.argument.as_ref());
    let shaped=content.curves[c.curve.index()].curve.eval(value);
    let contribution=i32::try_from(mul_div(i64::from(c.weight),i64::from(shaped),1000)).expect("utility contribution fits");
    let multiplier = raid_approach_multiplier(c, kind);
    let contribution = if contribution > 0 && multiplier > 1 && promising_raid_approach(view, content) {
        contribution * multiplier
    } else { contribution };
    use crate::instrumentation::Reason as R;
    let refusal=(reference.gate&&shaped==0).then(||match content.runtime.input(c.id) {
        Input::RaidLevelReady=>R::UnderLevel,
        Input::BelievedTrainingDangerMinusRiskTolerance|Input::BelievedFrontierDangerMinusRiskTolerance|Input::BelievedZoneDangerMinusRiskTolerance=>R::Risk,
        Input::KnowsLocation=>R::UnknownRoom,
        Input::FormedRaidMember=>R::AlreadyGrouped,
        Input::CanMake=>R::NoNeed,
        Input::UpgradeMaterialDeficit=>R::MissingItems,
        _=>R::Utility,
    });
    Weighed {contribution,refusal}
}

fn evaluate_scores(view: &Deliberation, content: &Content, refs: &[WeightedConsideration], base: i32, mut record: impl FnMut(ConsiderationId, i32)) -> (i32, bool) {
    let mut total = base;
    let mut refusal=None;
    for reference in refs {
        let weighed=weigh(view,content,reference);
        refusal=refusal.or(weighed.refusal);
        total = total.checked_add(weighed.contribution).expect("utility sum overflow");
        record(reference.consideration, weighed.contribution);
    }
    (total, refusal.is_none())
}

pub(super) fn top_reasons(mut terms: Vec<Reason>) -> Vec<Reason> {
    terms.sort_by_key(|r| std::cmp::Reverse(r.weight.unsigned_abs()));
    terms.truncate(3);
    terms
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{decide,subjective,pack,view};

    #[test]
    fn raid_approach_values_a_recent_hub_sighting_without_assuming_contact() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        let c = &mut content.considerations[0];
        c.name = "ready-for-a-call".into();
        c.input = "raid-level-ready".into();
        c.weight = 600;
        let caller = actor.here.players.remove(0);
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {to:LocationId(0),minutes:20,fee:0}];
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken:0,
            fights:0,player:caller.player,affinity:0,trust:0,respect:0,familiarity:Permille::ONE,
            friend:false,memories:vec![],presumed:vec![],answers:Default::default(),dead:false,occupation:None,
            seen:Some(Sighting {at:LocationId(0),time:SimTime::ZERO})});
        let c = WeightedConsideration {consideration:ConsiderationId(0),gate:false};
        let score = |actor: &Observation, content: &mut Content| {
            let held = subjective(actor, content);
            weigh(&Deliberation::new(&held, content), content, &c).contribution
        };
        assert_eq!(score(&actor, &mut content), 2400);
        assert_eq!(contribution_ceiling(&content, c.consideration), 2400);
        actor.time.minute_of_day = T0_MINUTE_OF_DAY + 100;
        assert_eq!(score(&actor, &mut content), 600);
        actor.time.minute_of_day = T0_MINUTE_OF_DAY;
        actor.here.players.push(caller);
        assert_eq!(score(&actor, &mut content), 600);
        actor.here.players.clear();
        actor.relationships[0].seen = None;
        assert_eq!(score(&actor, &mut content), 600);
    }

    fn boss_scout_fixture() -> (Content, Observation) {
        use a2_content::{BossDef, ConsiderationDef, GoalDef, MethodDef};
        let mut content = pack();
        content.locations[2].kind = a2_content::LocationKind::Boss;
        content.verbs[1].name = "explore".into();
        content.verbs[1].resolver = "explore".into();
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0, field: false, raid_min_level: 0, raid_min_size: 1 });
        content.goals[0].name = "clear-boss".into();
        content.goals[0].complete = "ongoing".into();
        content.goals.push(GoalDef { id: GoalKindId(1), name: "discover".into(), complete: "ongoing".into(), abandon_after_failures: 3, abandon_if: vec![], methods: vec![MethodId(1)] });
        content.considerations.push(ConsiderationDef { says: String::new(), id: ConsiderationId(2), name: "frontier-information-gain".into(), input: "frontier-information-gain".into(), argument: None, curve: CurveId(0), weight: 700 });
        content.methods[0].name = "scout-boss-room".into();
        content.methods[0].considerations = vec![WeightedConsideration { consideration: ConsiderationId(2), gate: true }];
        content.methods[0].steps[0].selector = Some("frontier-target".into());
        content.methods.push(MethodDef { id: MethodId(1), name: "explore-frontier".into(), goal: GoalKindId(1), ..content.methods[0].clone() });
        content.considerations.push(ConsiderationDef { says: String::new(), id: ConsiderationId(3), name: "boss-navigation-needed".into(), input: "boss-navigation-needed".into(), argument: None, curve: CurveId(0), weight: 0 });
        content.methods[0].considerations.push(WeightedConsideration { consideration: ConsiderationId(3), gate: true });
        let mut actor = view();
        actor.me.level = 8;
        actor.beliefs.push(crate::agent::fixtures::zone_belief(2, 1));
        actor.beliefs.last_mut().unwrap().fact.kind = FactKindId(0);
        actor.mind.goals = (0..2).map(|id| GoalStatus { kind: GoalKindId(id), origin: GoalOrigin::Career(CareerId(0)), abandonment: vec![], target: 0, priority: 600, progress: Permille::ZERO, failures: 0, created: SimTime::ZERO }).collect();
        (content, actor)
    }

    #[test]
    fn complete_boss_navigation_disallows_scouting_without_blocking_discovery() {
        let (mut content, actor) = boss_scout_fixture();
        let observed = subjective(&actor, &mut content);
        let deliberation = Deliberation::new(&observed, &content);
        assert!(input(&deliberation, &content, Input::FrontierInformationGain, None) > 0);
        assert!(route(&deliberation, &content, LocationId(2)).is_some());
        let candidates = method_candidates(&deliberation, &content);
        assert!(!candidates.iter().find(|candidate| candidate.id == 0).unwrap().allowed, "knowing a usable boss route removes the boss scouting purpose");
        assert!(candidates.iter().find(|candidate| candidate.id == 1).unwrap().allowed, "independent discovery still has useful ground to explore");
    }

    #[test]
    fn a_boss_room_scout_goes_on_with_a_mending_serious_injury() {
        use a2_protocol::InjuryStatus;
        let (mut content, mut actor) = boss_scout_fixture();
        actor.here.routes.retain(|way| way.to != LocationId(2));
        actor.beliefs.retain(|held| held.fact.kind != FactKindId(0));
        let sprain = InjuryStatus {part:1,part_name:"ankle".into(),wound:Some("sprain".into()),severity:2,permanent:false,needs_treatment:false,treated:true,open:false,dressing:0,infected:false,severable:false,prosthetic:None,limb:None,mends:Some(SimTime(5000)),support_until:None};
        let turns = |actor: &mut Observation, content: &mut Content| {
            actor.me.injuries.clear();
            actor.mind = crate::agent::fixtures::review(actor, content);
            let sound = decide(actor, content).action;
            actor.me.injuries.push(sprain.clone());
            (sound, decide(actor, content).action)
        };
        let (sound, hurt) = turns(&mut actor, &mut content);
        assert_eq!(hurt, sound, "a scout of the boss room keeps to the labyrinth with a mending injury");
        content.methods[0].considerations.retain(|weighted| weighted.consideration != ConsiderationId(3));
        let (sound, hurt) = turns(&mut actor, &mut content);
        assert_ne!(hurt, sound, "anyone else rests while a serious injury mends");
    }

    fn navigation_need(actor: &Observation, content: &mut Content) -> i32 {
        let observed = subjective(actor, content);
        input(&Deliberation::new(&observed, content), content, Input::BossNavigationNeeded, None)
    }

    #[test]
    fn unknown_boss_room_and_incomplete_route_keep_scouting_available() {
        let (mut content, mut actor) = boss_scout_fixture();
        actor.here.routes.retain(|way| way.to != LocationId(2));
        actor.beliefs.retain(|held| held.fact.kind != FactKindId(0));
        for known_room in [false, true] {
            if known_room {
                let mut room = crate::agent::fixtures::zone_belief(2, 1);
                room.fact.kind = FactKindId(0);
                actor.beliefs.push(room);
            }
            assert_eq!(navigation_need(&actor, &mut content), 1000);
            let observed = subjective(&actor, &mut content);
            let candidates = method_candidates(&Deliberation::new(&observed, &content), &content);
            assert!(candidates.iter().find(|candidate| candidate.id == 0).unwrap().allowed);
            assert!(candidates.iter().find(|candidate| candidate.id == 1).unwrap().allowed);
        }
        actor.map.ways.push(a2_protocol::MapWay { from: LocationId(1), to: LocationId(2), minutes: 20, open: true });
        assert_eq!(navigation_need(&actor, &mut content), 0);
        actor.map.ways[0].open = false;
        assert_eq!(navigation_need(&actor, &mut content), 1000, "barred memory cannot complete the route");
    }

    #[test]
    fn perceived_boss_exit_and_being_in_the_room_need_no_navigation() {
        let (mut content, mut actor) = boss_scout_fixture();
        actor.beliefs.clear();
        assert_eq!(navigation_need(&actor, &mut content), 0, "a perceived open exit is usable subjective knowledge");
        actor.here.routes.clear();
        actor.me.location = LocationId(2);
        actor.here.location = LocationId(2);
        assert_eq!(navigation_need(&actor, &mut content), 0, "standing in the room requires no remembered route");
    }

    #[test]
    fn navigation_targets_the_own_raid_before_the_standing_boss() {
        let (mut content, mut actor) = boss_scout_fixture();
        let mut boss = content.bosses[0].clone();
        boss.id = BossId(1);
        boss.location = LocationId(1);
        content.bosses.push(boss);
        actor.here.routes.retain(|way| way.to != LocationId(2));
        assert_eq!(navigation_need(&actor, &mut content), 1000);
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(1), leader: actor.me.id, members: vec![actor.me.id], next_action: None });
        assert_eq!(navigation_need(&actor, &mut content), 0, "own raid destination is already reachable");
        actor.here.routes = vec![RouteStatus { to: LocationId(2), minutes: 20, fee: 0 }];
        assert_eq!(navigation_need(&actor, &mut content), 1000, "knowledge of another boss does not navigate the own raid");
    }

    #[test]
    fn absent_retired_and_believed_fallen_bosses_need_no_navigation() {
        use a2_content::{FactKindDef, FactType, RetiredId};
        let (mut content, mut actor) = boss_scout_fixture();
        actor.here.routes.clear();
        actor.beliefs.clear();
        content.facts.push(FactKindDef { id: FactKindId(3), name: "boss-fallen".into(), args: vec![], value: FactType::Level, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        let mut fallen = crate::agent::fixtures::zone_belief(0, 1);
        fallen.fact.kind = FactKindId(3);
        actor.beliefs.push(fallen);
        assert_eq!(navigation_need(&actor, &mut content), 0);
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(0), leader: actor.me.id, members: vec![actor.me.id], next_action: None });
        assert_eq!(navigation_need(&actor, &mut content), 0, "fallen own raid destination has no scouting purpose");
        actor.beliefs.clear();
        content.retired.push(RetiredId::Boss(BossId(0)));
        assert_eq!(navigation_need(&actor, &mut content), 0);
        actor.me.raid = None;
        assert_eq!(navigation_need(&actor, &mut content), 0);
        content.retired.clear();
        content.bosses.clear();
        assert_eq!(navigation_need(&actor, &mut content), 0);
    }

    #[test]
    fn boss_navigation_uses_affordable_routes_without_the_publication_size_cap() {
        use a2_content::{FloorDef, LocationDef, LocationKind};
        let (mut content, mut actor) = boss_scout_fixture();
        content.tuning.gate_fee = 5;
        content.locations[2].kind = LocationKind::Town;
        content.locations[2].safe = true;
        let floor = |number, locations| FloorDef { number, locations, boss: None, monsters: vec![], items: vec![], vendors: vec![], quests: vec![] };
        content.floors = vec![floor(1, vec![LocationId(0), LocationId(1)]), floor(2, vec![LocationId(2)])];
        actor.here.routes.clear();
        actor.map.ways = vec![a2_protocol::MapWay { from: LocationId(0), to: LocationId(2), minutes: 0, open: true }];
        actor.me.col = 4;
        assert_eq!(navigation_need(&actor, &mut content), 1000);
        actor.me.col = 5;
        assert_eq!(navigation_need(&actor, &mut content), 0);
        content.floors.clear();
        let template = content.locations[1].clone();
        for id in 3..19 { content.locations.push(LocationDef { id: LocationId(id), name: format!("waypoint-{id}"), ..template.clone() }); }
        content.bosses[0].location = LocationId(18);
        actor.map.places.push(LocationId(18));
        actor.map.ways = (0..18).map(|id| a2_protocol::MapWay { from: LocationId(id), to: LocationId(id + 1), minutes: 20, open: true }).collect();
        assert_eq!(navigation_need(&actor, &mut content), 0, "a complete usable route may exceed the guide sale's fact limit");
    }

    #[test]
    fn utility_and_explanations_agree_on_scores_and_gates() {
        let mut content = pack();
        let refs = [WeightedConsideration { consideration: ConsiderationId(0), gate: true }, WeightedConsideration { consideration: ConsiderationId(1), gate: false }];
        for trait_value in [Permille::ZERO, Permille::new(600), Permille::ONE] {
            let mut actor = view();actor.mind.traits[0].value = trait_value;
            let observed = subjective(&actor, &mut content);
            let deliberation = Deliberation::new(&observed, &content);
            for base in [-250, 0, 300] {
                let (total, allowed, reasons) = scores(&deliberation, &content, &refs, base);
                assert_eq!(utility(&deliberation, &content, &refs, base), (total, allowed));
                assert_eq!(total, base + reasons.iter().map(|reason|reason.weight).sum::<i32>());
                assert_eq!(allowed, trait_value != Permille::ZERO);
                assert_eq!(reasons.len(), refs.len());
                for (reason, reference) in reasons.iter().zip(&refs) {
                    let definition = &content.considerations[reference.consideration.index()];
                    assert_eq!(reason.reference, ReasonRef::Consideration { id: definition.id, name: definition.name.clone() });
                }
            }
        }
    }

    #[test]
    fn slot_selection_preserves_the_most_trained_skill() {
        let mut actor = view();
        assert_eq!(skill_slot(&AgentView::from_observation(&actor), SkillId(1)), Some(1));
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(2), proficiency: Permille::new(50) });
        assert_eq!(skill_slot(&AgentView::from_observation(&actor), SkillId(1)), Some(1));
        assert_eq!(skill_slot(&AgentView::from_observation(&actor), SkillId(0)), None);
    }

    #[test]
    fn authored_trait_curves_change_reflex_and_social_policy() {
        let mut content = pack();
        let mut timid = view();
        timid.mind.traits[0].value = Permille::ZERO;
        let mut bold = timid.clone();
        bold.mind.traits[0].value = Permille::ONE;
        let timid_policy = { let seen = subjective(&timid,&mut content); policy(&Deliberation::new(&seen, &content), &content) };
        let bold_policy = { let seen = subjective(&bold,&mut content); policy(&Deliberation::new(&seen, &content), &content) };
        assert!(timid_policy.retreat_below > bold_policy.retreat_below);
        assert!(timid_policy.potion_below > bold_policy.potion_below);
        assert!(decide(&timid, &content).acts.iter().any(|a| matches!(a, Act::SetPolicy { policy } if *policy == timid_policy)));
        timid.me.policy = timid_policy;
        assert!(!decide(&timid, &content).acts.iter().any(|a| matches!(a, Act::SetPolicy { .. })));
    }
}

#[cfg(test)]
#[path="scoring_numeric_envelope_tests.rs"]
mod numeric_envelope_tests;

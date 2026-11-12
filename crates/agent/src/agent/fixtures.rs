//! Shared subjective fixtures for the decision domains.
use super::*;
use a2_base::fixed::Curve;
use a2_content::*;

pub(super) fn review(view:&Observation,content:&Content)->MindStatus {super::review(view,&prepared(content))}

pub(super) fn review_with_cause(view:&Observation,content:&Content)->(MindStatus,ReviewCause) {super::review_with_cause(view,&prepared(content))}

pub(super) fn review_with_transitions(view:&Observation,content:&Content)->(MindStatus,ReviewCause,Vec<GoalTransition>) {super::review_with_transitions(view,&prepared(content))}

pub(super) fn decide(view:&Observation,content:&Content)->Turn {super::decide(view,&prepared(content))}

pub(super) fn decide_with_evidence(view:&Observation,content:&Content)->(Turn,Vec<DecisionBeliefUse>) {super::decide_with_evidence(view,&prepared(content))}
pub(super) fn belief_uses(view:&Observation,content:&Content,turn:&Turn)->Vec<DecisionBeliefUse> {super::belief_uses(view,&prepared(content),turn)}

pub(super) fn trace(view:&Observation,content:&Content)->DecisionTrace {super::trace(view,&prepared(content))}

pub(super) fn career_reasons(view:&Observation,content:&Content,career:CareerId)->Vec<Reason> {super::career_reasons(view,&prepared(content),career)}

pub(super) fn goal_reasons(view:&Observation,content:&Content,goal:&GoalStatus)->Vec<Reason> {super::goal_reasons(view,&prepared(content),goal)}

pub(super) fn reply_reasons(view:&Observation,content:&Content,message:MessageId)->Vec<Reason> {super::reply_evidence_view(&AgentView::from_observation(view),&prepared(content),message).0}

pub(super) fn travel_minutes(view:&Observation,content:&Content,target:LocationId)->Option<u32> {super::travel_minutes(view,&prepared(content),target)}

pub(super) fn subjective<'a>(view:&'a Observation,content:&mut Content)->AgentView<'a> {content.resolve_runtime().expect("fixture functions resolve");AgentView::from_observation(view)}

pub(super) fn prepared(content:&Content)->Content {let mut content=content.clone();content.resolve_runtime().expect("fixture functions resolve");content}

pub(super) fn pack() -> Content {
    let mut content = Content::empty("cognition-test");
    content.tuning.assumption_confidence = 500;
    content.tuning.emergency_hp = 200;
    content.tuning.emergency_fatigue = 800;
    content.tuning.career_margin = 150;
    content.tuning.career_reviews = 3;
    content.tuning.method_margin = 200;
    content.tuning.max_episode_minutes = 360;
    content.tuning.proposal_threshold = 100;
    content.tuning.offer_threshold = 100;
    content.population.wallet = 100;
    for (id, name) in ["combat", "smithing", "searching"].into_iter().enumerate() {
        content.skills.push(SkillDef { id: SkillId(id as u16), name: name.into() });
    }
    for (id, name) in ["boldness", "sociability", "curiosity", "greed"].into_iter().enumerate() {
        content.traits.push(TraitDef::axis(TraitId(id as u16), name));
    }
    content.curves.push(CurveDef { id: CurveId(0), name: "rising".into(), curve: Curve::new(&[(0, 0), (1000, 1000)]).unwrap() });
    content.curves.push(CurveDef { id: CurveId(1), name: "falling".into(), curve: Curve::new(&[(0, 1000), (1000, 0)]).unwrap() });
    for (name, points) in [
        ("proposal-commercial-by-greed", [(0, 0), (1000, 1000)]),
        ("proposal-exchange-surplus", [(-1000, -1000), (1000, 1000)]),
        ("risk-levels-by-boldness", [(0, 0), (1000, 2)]),
        // These fixtures isolate the existing trait and belief components of danger.
        ("dungeon-caution-by-companions", [(0, 0), (2, 0)]),
        ("uncertainty-danger-by-travel-minutes", [(20, 1), (240, 4)]),
        ("policy-potion-by-boldness", [(0, 600), (1000, 200)]),
        ("policy-retreat-by-boldness", [(0, 500), (1000, 100)]),
        ("policy-talk-by-sociability", [(0, 0), (1000, 4)]),
        ("policy-share-by-greed", [(0, 0), (1000, 2)]),
    ] {
        content.curves.push(CurveDef { id: CurveId(content.curves.len() as u16), name: name.into(), curve: Curve::new(&points).unwrap() });
    }
    for id in 0..2 {
        content.considerations.push(ConsiderationDef {says: String::new(),  id: ConsiderationId(id), name: format!("risk-{id}"), input: "trait".into(), argument: Some(ConsiderationArgument::Trait(TraitId(0))), curve: CurveId(id), weight: 1000 });
    }
    for id in 0..2 {
        content.careers.push(CareerDef { id: CareerId(id), name: format!("career-{id}"), slot: if id == 1 { Some(SkillId(1)) } else { None }, goals: vec![(GoalKindId(0), 600)], considerations: vec![WeightedConsideration { consideration: ConsiderationId(id), gate: false }] ,settled:None});
    }
    content.goals.push(GoalDef { id: GoalKindId(0), name: "level-up".into(), complete: "level-at-least".into(), abandon_after_failures: 3, abandon_if: Vec::new(), methods: vec![MethodId(0)] });
    content.verbs.push(VerbDef { id: VerbId(0), name: "travel".into(), kind: VerbKind::Action, resolver: "travel".into(), describe: "Travel".into(), min_minutes: 20, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
    content.verbs.push(VerbDef { id: VerbId(1), name: "hunt".into(), kind: VerbKind::Action, resolver: "hunt".into(), describe: "Hunt".into(), min_minutes: 60, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
    content.methods.push(MethodDef {says: String::new(),  id: MethodId(0), name: "known-zone".into(), goal: GoalKindId(0), min_minutes: 240, considerations: vec![], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("best-hunting-zone".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }] });
    for id in 0..3 {
        content.locations.push(LocationDef { id: LocationId(id), name: format!("place-{id}"), kind: if id == 0 { LocationKind::Town } else { LocationKind::Field }, safe: id == 0, level_min: 1, level_max: 5, hidden: false, difficulty: 0, inn_price: 0, encounter_table: None, encounters_per_hour: 0, spawn_pool: 0, respawn_per_hour: 0, tavern_sessions: vec![], monument: false });
    }
    for (id, name) in ["location-exists", "zone-danger", "route"].into_iter().enumerate() {
        content.facts.push(FactKindDef { id: FactKindId(id as u16), name: name.into(), args: vec![], value: FactType::Level, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
    }
    content
}

/// Gives the pack a recipe that tempers a weapon to `plus` from `hide` of the hide stock,
/// and what making needs to be possible at all: item 0 feeds hide one for one, smithing is
/// the craft, and place 0 is a town with a forge anyone may use for nothing.
pub(super) fn tempering(content: &mut Content, plus: u8, hide: u16) {
    content.crafting.grade_step = 150;
    content.crafting.stations = vec![StationRule { station: Station::Forge, place: StationPlace::Town, fee: Some(0) }];
    if content.materials.is_empty() { content.materials.push(MaterialDef { item: ItemKindId(0), stock: Stock::Hide, worth: 1 }); }
    if content.towns.is_empty() { content.towns.push(TownDef { location: LocationId(0), tavern: String::new(), describe: String::new(), house_dish: ItemKindId(0), house_drink: ItemKindId(0), bathhouse_fee: None, brewhouse: false, kitchen_fee: 0, market_day: None, grocer_lacks: Vec::new(), rooms: 0 }); }
    recipe(content, Made::Tempering { plus, success: Permille::ONE }, hide);
}

/// Adds a smith's recipe of an hour at the forge that asks for `hide` of the hide stock, and says which it is.
pub(super) fn recipe(content: &mut Content, makes: Made, hide: u16) -> RecipeId {
    let id = RecipeId(u16::try_from(content.recipes.len()).unwrap());
    content.recipes.push(RecipeDef { id, name: format!("recipe-{}", id.0), craft: SkillId(1), station: Station::Forge, tier: ItemRarity::Common, makes, quantity: 1, difficulty: 0, minutes: 60,
        fuel: if hide == 0 { Vec::new() } else { vec![(Stock::Hide, hide)] }, parts: Vec::new(), keys: Vec::new(), ingredients: Vec::new(), servings: None, batch_days: 0, ages: false, needs_cask: false });
    id
}

/// A forge the person may use where they stand, for nothing.
pub(super) fn forge() -> StationQuote { StationQuote { station: Station::Forge, fee: 0, shift: 0 } }

pub(super) fn view() -> Observation {
    let location = LocationId(0);
    Observation { protocol: PROTOCOL_VERSION, run_end: None, time: Clock { day: 0, minute_of_day: T0_MINUTE_OF_DAY },
        me: SelfStatus {incidents:Vec::new(),impressions:Vec::new(),counter:None,keeps:None,mark:Default::default(), gender:a2_base::Gender::Man,romance:Default::default(),nerve:Default::default(), fame_rung:a2_protocol::FameRung::Unknown,registry:None, whimsy: Default::default(), group:None, medicine: Default::default(), id: PlayerId(0), name: "player".into(), alive: true, level: 3, xp: 0, xp_next: 100, hp: 100, hp_max: 100, fatigue: 0, col: 100, location, knowledge_sales_this_week: 0, quests: Vec::new(), explored_locations: Vec::new(), weapon: None, armor: Default::default(), injuries: Vec::new(), stress: 0, stress_shaken: u16::MAX, conditions: Vec::new(), habits: Vec::new(), sheet: SheetStatus { background: BackgroundId(0), age: 20, comfort_food: ComfortFoodId(0), budget: 0, traits: Vec::new() }, raid: None, making: Default::default(), larder: Default::default(), pack: Default::default(), home: None, heir: None, leisure: Default::default(),
            skills: vec![SkillStatus { slot: 0, skill: SkillId(0), proficiency: Permille::new(800) }], inventory: vec![], party: None,
            policy: Policy { potion_below: Permille::new(300), retreat_below: Permille::new(200), tavern_talk: 1, share: ShareMode::Open, fights: FightMode::Habit, encounters: a2_protocol::EncounterPolicy::AvoidStronger, lodging: a2_base::Lodging::Bunk } },
        mind: MindStatus { traits: vec![TraitStatus { kind: TraitId(0), value: Permille::new(600) }, TraitStatus { kind: TraitId(1), value: Permille::new(500) }], career: None, career_since: SimTime::ZERO, candidate_career: None, candidate_reviews: 0, last_review_day: None, recent_shock: None, unproductive_training: Vec::new(), goals: [].into(), intention: None },
        here: LocalPerception {crime:Default::default(), location, inn: Some(InnQuote { fee: 0, minutes: 360 }), players: vec![], vendors: vec![], quest_givers: vec![], landmarks: vec![], routes: vec![RouteStatus {fee:0, to: LocationId(1), minutes: 20 }, RouteStatus {fee:0, to: LocationId(2), minutes: 30 }], barred: vec![], life: LocalLife {tavern:None, soup_kitchens: Vec::new(), counters: Vec::new(), care: Default::default(), weather: a2_base::Weather::Clear, waters: vec![], market: None, housing: Default::default(), stations: Vec::new(), leisure: Default::default(), game: Vec::new(), songs: Vec::new() } },
        last_outcome: None, map: MapStatus { places: vec![location], ways: Vec::new() }, beliefs: vec![zone_belief(1, 4), zone_belief(2, 8)], relationships: vec![], inbox: vec![], commitments: vec![], opportunities: vec![], failures: vec![], battle: None, scene: None }
}

pub(super) fn zone_belief(location: u32, value: i32) -> BeliefStatus {
    BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(), fact: FactRef { kind: FactKindId(1), a: location, b: 0 }, value, confidence: Permille::ONE, source: BeliefSource::Observed, learned: SimTime::ZERO, last_confirmed: SimTime::ZERO, hops: 0 }
}

pub(super) fn route_asked_alone(view: &Observation, content: &Content, target: LocationId) -> Option<(LocationId, u32)> {
    let start = view.me.location;
    if target == start { return Some((start, 0)); }
    let mut known = Vec::<(LocationId, LocationId, u32)>::new();
    for r in &view.here.routes { known.push((start, r.to, u32::from(r.minutes))); }
    if let Some(kind) = fact_kind(content, FactName::Route) {
        for b in view.beliefs.iter().filter(|b| b.fact.kind == kind && b.value > 0 && b.confidence.get() >= content.tuning.assumption_confidence) {
            if let (Ok(a), Ok(z)) = (u16::try_from(b.fact.a), u16::try_from(b.fact.b)) { known.push((LocationId(a), LocationId(z), u32::try_from(b.value).unwrap())); }
        }
    }
    known.sort_unstable();
    known.dedup();
    let mut costs = vec![None::<(u32, LocationId)>; content.locations.len()];
    let mut visited = vec![false; content.locations.len()];
    if start.index() >= costs.len() || target.index() >= costs.len() { return None; }
    costs[start.index()] = Some((0, start));
    loop {
        let current = costs.iter().enumerate().filter(|(i, value)| !visited[*i] && value.is_some())
            .min_by_key(|(i, value)| (value.unwrap().0, *i)).map(|(i, _)| LocationId(i as u16))?;
        let (cost, first) = costs[current.index()].unwrap();
        if current == target { return Some((first, cost)); }
        visited[current.index()] = true;
        for &(a, b, minutes) in &known {
            let next = if a == current { b } else if b == current { a } else { continue };
            if next.index() >= costs.len() { continue; }
            let candidate = (cost + minutes, if current == start { next } else { first });
            if costs[next.index()].is_none_or(|old| candidate < old) { costs[next.index()] = Some(candidate); }
        }
    }
}

pub(super) fn infirmary() -> Content {
    let mut content = pack();
    for (name, min, max) in [("treat", 45, 45), ("rest-to-heal", 240, 360)] {
        content.verbs.push(VerbDef { id: VerbId(u16::try_from(content.verbs.len()).unwrap()), name: name.into(), kind: VerbKind::Action, resolver: name.into(), describe: String::new(), min_minutes: min, max_minutes: max, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
    }
    content
}

pub(super) fn hurt(part: u8, wound: Option<&str>, needs_treatment: bool, treated: bool) -> InjuryStatus {
    InjuryStatus { open: false, dressing: 0, infected: false, severable: false, part, part_name: "left-arm".into(), wound: wound.map(str::to_owned), severity: if wound.is_some() { 2 } else { 3 }, permanent: wound.is_none(), needs_treatment, treated, support_until: None, prosthetic: None, limb: None, mends: wound.map(|_| SimTime(9000)) }
}

pub(super) fn raid_planning_fixture() -> (Content, Observation) {
    let mut content = pack();
    content.goals[0].complete = "ongoing".into();
    content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:8,raid_min_size:0 });
    for (id, name, value) in [(3, "raid-meeting", FactType::Time), (4, "raid-meeting-location", FactType::Location)] {
        content.facts.push(FactKindDef { id: FactKindId(id), name: name.into(), args: vec![FactType::Boss, FactType::Player], value, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
    }
    for (id, name) in [(2, "announce-raid"), (3, "propose")] {
        content.verbs.push(VerbDef { id: VerbId(id), name: name.into(), kind: VerbKind::Act, resolver: name.into(), describe: name.into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
    }
    content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(2)), selector: Some("raid-meeting".into()), argument: None, until: None }];
    content.methods[0].considerations = vec![WeightedConsideration { consideration: ConsiderationId(0), gate: false }];
    content.methods.push(MethodDef {says: String::new(),  id: MethodId(1), name: "join".into(), goal: GoalKindId(0), min_minutes: 60, considerations: vec![], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(3)), selector: Some("raid-meeting".into()), argument: Some("raid-sign-up".into()), until: None }, StepDef { operator: StepOperator::Attend, selector: Some("raid-meeting".into()), argument: None, until: None }] });
    content.goals[0].methods.push(MethodId(1));
    let mut actor = view();
    actor.me.level = 8;
    actor.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(1), level: 8, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
    for (kind, value) in [(3, 120), (4, 0)] {
        actor.beliefs.push(BeliefStatus { fact: FactRef { kind: FactKindId(kind), a: 0, b: 1 }, value, ..zone_belief(0, 0) });
    }
    (content, actor)
}


pub(super) fn runtime_step(step: &StepDef) -> RuntimeStep {
    RuntimeStep {
        selector: step.selector.as_deref().map(|name| Selector::parse(name).expect("fixture selector resolves")),
        argument: step.argument.as_deref().map(|name| StepArgument::parse(name).expect("fixture argument resolves")),
        until: step.until.as_deref().map(|name| Condition::parse(name).expect("fixture condition resolves")),
    }
}

pub(super) fn dungeon_scout_fixture() -> (Content, Observation) {
    let mut content = pack();
    content.locations[2].kind = LocationKind::Labyrinth;
    content.curves.iter_mut().find(|curve| curve.name == "dungeon-caution-by-companions").unwrap().curve = Curve::new(&[(0, 5), (1, 2), (2, 0)]).unwrap();
    content.goals[0].name = "discover".into();
    content.goals[0].complete = "ongoing".into();
    content.goals[0].methods = vec![MethodId(0), MethodId(1)];
    for (id, name) in [(2, "explore"), (3, "propose")] {
        content.verbs.push(VerbDef { id: VerbId(id), name: name.into(), kind: if name == "propose" { VerbKind::Act } else { VerbKind::Action }, resolver: name.into(), describe: name.into(), min_minutes: 0, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
    }
    for (id, input) in [(2, "frontier-information-gain"), (3, "recruitment-frontier-information-gain")] {
        content.considerations.push(ConsiderationDef { says: String::new(), id: ConsiderationId(id), name: input.into(), input: input.into(), argument: None, curve: CurveId(0), weight: 700 });
    }
    let travel = StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("frontier-target".into()), argument: None, until: None };
    let explore = StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None };
    content.methods[0].steps = vec![travel.clone(), explore.clone()];
    content.methods[0].considerations = vec![WeightedConsideration { consideration: ConsiderationId(2), gate: true }];
    content.methods.push(MethodDef { says: String::new(), id: MethodId(1), name: "gather-dungeon-scouts".into(), goal: GoalKindId(0), min_minutes: 60,
        considerations: vec![WeightedConsideration { consideration: ConsiderationId(3), gate: true }],
        steps: vec![StepDef { operator: StepOperator::Verb(VerbId(3)), selector: Some("party-candidates".into()), argument: Some("party-invite".into()), until: None }, StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None }, travel, explore] });
    let mut actor = view();
    actor.me.level = 8;
    actor.beliefs[1].value = 6;
    actor.me.explored_locations.push(LocationId(1));
    actor.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, player: PlayerId(1), level: 8, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), weapon: None, party: None, raid: None, missing_parts: Vec::new() });
    actor.mind = review(&actor, &content);
    (content, actor)
}

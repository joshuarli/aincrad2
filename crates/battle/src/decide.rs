//! The decision interface and the doctrine AI. A decider sees a `CombatView` and
//! returns an `ActionIntent`; the engine validates and resolves it. Doctrine is
//! content: ordered gambit rules, then a utility score over the legal choices.

use serde::{Deserialize, Serialize};
use a2_base::fixed::{mul_div,mul_div_wide};

use crate::expr::{FAR, Selector, holds, quantity};
use crate::ids::*;
use crate::pack::*;
use crate::perception::{CombatView, LegalIntent, ViewLens};
use crate::record::MoraleState;
use crate::setup::{LifeState, Order, Outcome};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ActionIntent {
    pub instance: AbilityInstanceId,
    pub generation: SourceGeneration,
    pub ability: AbilityId,
    pub targets: TargetSpec,
    pub aim: Option<PartTag>,
    pub stance: Option<StanceId>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum TargetSpec {
    Actors(Vec<ActorId>),
    Zone(ZoneId),
    SelfOnly,
    /// An explicit anatomical instance; head-only moves never silently choose another head.
    Part { actor: ActorId, part: PartId },
}

// The request is returned by value because the caller owns it across the pause; a fight
// produces one `Done` and many `Need`s, so boxing the common variant would cost more.
#[allow(clippy::large_enum_variant)]
pub enum Step {
    Need(ChoiceRequest),
    Done(Box<Outcome>),
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ChoiceRequest {
    pub actor: ActorId,
    pub view: CombatView,
    pub deadline_tick: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Reject {
    NotYourTurn,
    IllegalIntent(LegalityReason),
    BattleEnded,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LegalityReason {
    UnknownAbility,
    UnknownInstance,
    StaleSource,
    WrongClock,
    Cooldown,
    Spent,
    Unaffordable,
    NoWeapon,
    NoGrip,
    Unskilled,
    Sealed,
    Requirement,
    BadTarget,
    BadAim,
    /// Fear, a taunt or a broken nerve rules the choice out for now.
    Compelled,
    PartAbsent,
    PartLost,
    PartHidden,
    PartUnreachable,
    PartProtected,
    BadStance,
    BadZone,
}

pub trait Decider {
    fn choose(&mut self, view: &CombatView) -> ActionIntent;
}

pub trait Deciders {
    fn decider(&mut self, actor: ActorId) -> &mut dyn Decider;
}

/// The doctrine AI. It holds no state: everything it weighs is in the view, so the
/// same view always yields the same choice and a snapshot needs nothing from it.
pub struct Doctrine<'p> {
    pub pack: &'p BattlePack,
    /// Why the last choice came out as it did: the rule that fired (or none) and the score.
    pub last: (Option<u16>, i32, u64),
}

impl<'p> Doctrine<'p> {
    pub fn new(pack: &'p BattlePack) -> Doctrine<'p> { Doctrine { pack, last: (None, 0, 0) } }

    fn intent(&self, view:&CombatView, legal: LegalIntent, aim: Option<PartTag>) -> ActionIntent {
        let targets = legal.target.map_or(TargetSpec::SelfOnly,|target|TargetSpec::Actors(vec![target]));
        let targets=if self.pack.abilities[legal.ability.index()].restricted.is_some() || aim.is_some() {
            legal.target.and_then(|target|Some(view.part_choices(legal.instance,target)).and_then(|parts|parts.iter().find(|part|aim.is_none_or(|tag|view.other(target).is_some_and(|seen|self.pack.bodies[self.pack.species[seen.species.index()].body.index()].parts[part.index()].tags.contains(&tag))))).map(|&part|TargetSpec::Part {actor:target,part})).unwrap_or(targets)
        } else {targets};
        let aim=aim.filter(|tag|legal.target.and_then(|target|view.other(target)).is_some_and(|target|view.part_choices(legal.instance,target.id).iter().any(|part|self.pack.bodies[self.pack.species[target.species.index()].body.index()].parts[part.index()].tags.contains(tag))));
        ActionIntent { instance: legal.instance, generation: legal.generation, ability: legal.ability, targets, aim, stance: None }
    }

    /// Picks which of an ability's legal targets a selector means.
    fn pick(&self, view: &CombatView, selector: &Selector, mut options: impl Iterator<Item=LegalIntent>) -> Option<(LegalIntent, Option<PartTag>)> {
        let seen = |legal: &LegalIntent| legal.target.and_then(|id| view.other(id));
        // Someone still fighting always comes before someone already down. Among equals,
        // whoever fewer companions are already on comes first, so a side does not pile onto
        // one opponent for no reason; ties end in ascending id.
        let standing = |legal: &LegalIntent| seen(legal).is_some_and(|other| other.life == Some(LifeState::Active));
        let crowded = |legal: &LegalIntent| seen(legal).map_or(0, |other| other.pressed_by);
        match selector {
            Selector::Own => options.find(|legal| legal.target.is_none() || legal.target == Some(view.me.id)).map(|legal| (legal, None)),
            Selector::Lowest(q) | Selector::Highest(q) => {
                let value = |legal: &LegalIntent| seen(legal).map_or(0, |other| quantity(q, &ViewLens { view, other: Some(other), rules: &self.pack.rules, pack: self.pack }));
                let lowest = matches!(selector, Selector::Lowest(_));
                options.min_by_key(|legal| (!standing(legal), if lowest { value(legal) } else { -value(legal) }, crowded(legal), legal.target)).map(|legal| (legal, None))
            }
            Selector::Nearest => options.min_by_key(|legal| (!standing(legal), seen(legal).map_or(u8::MAX, |other| other.distance), crowded(legal), legal.target)).map(|legal| (legal, None)),
            Selector::Part(tag) => {
                // The first exposed part that answers to the tag; the shot is called at exactly that part.
                let shows = |legal: &LegalIntent| seen(legal).and_then(|other| {
                    let parts = &self.pack.bodies[self.pack.species[other.species.index()].body.index()].parts;
                    other.exposed.iter().find(|part| tag.is_none_or(|tag| parts[part.index()].tags.contains(&tag))).map(|part| parts[part.index()].name_tag)
                });
                options.filter(|legal| shows(legal).is_some()).min_by_key(|legal| (!standing(legal), legal.target)).map(|legal| (legal, shows(&legal)))
            }
            _ => options.min_by_key(|legal| (!standing(legal), crowded(legal), legal.target)).map(|legal| (legal, None)),
        }
    }

    /// How much one legal choice is worth to this doctrine right now.
    fn utility(&self, view: &CombatView, doctrine: &DoctrineDef, legal: LegalIntent) -> i32 {
        assert!(view.allies.len()<=usize::from(u16::MAX),"allies exceed the combat actor identity domain");
        let pack = self.pack;
        let scoring = &pack.doctrine_scoring;
        let def = &pack.abilities[legal.ability.index()];
        let weight = |kind: IntentKind| doctrine.utility.iter().find(|(intent, _)| *intent == kind).map_or(0, |(_, weight)| *weight);
        let vitality = view.gauge_share(pack.core.vitality);
        let lens = ViewLens { view, other: None, rules: &pack.rules, pack };
        let threat = crate::expr::Lens::threat_eta(&lens);
        let target = legal.target.and_then(|id| view.other(id));
        let mut score = 0i64;
        if def.intents.contains(&IntentKind::Damage) && matches!(view.me.morale,MoraleState::Heartened|MoraleState::Exultant) {score += i64::from(def.startup) * i64::from(scoring.heartened_damage_startup_weight);}
        if view.tide>0 && def.intents.contains(&IntentKind::Damage) {score+=i64::from(def.startup)*i64::from(view.tide)*i64::from(scoring.tide_damage_startup_weight);}
        if view.tide<0 && def.intents.contains(&IntentKind::Defense) {score-=i64::from(view.tide)*i64::from(scoring.tide_defense_weight);}
        for &kind in &def.intents {
            let situation: i64 = match kind {
                IntentKind::Damage => {
                    let Some(target) = target else { continue; };
                    if target.life != Some(LifeState::Active) { i64::from(scoring.fallen_target_damage) } else {
                        let bands = i64::from(pack.rules.health_bands.max(1));
                        // Weakened, open and already-pressed enemies are worth more.
                        let mut value = i64::from(scoring.active_target_damage) + mul_div(i64::from(scoring.injured_target_damage_bonus), bands - i64::from(target.health), bands);
                        if target.open || target.helpless { value += i64::from(scoring.exposed_target_damage_bonus); }
                        if doctrine.focus { value += i64::from(scoring.focused_companion_damage_bonus) * i64::from(target.pressed_by.min(scoring.focused_companion_cap)); }
                        if target.engaged_with_me { value += i64::from(scoring.engaged_target_damage_bonus); }
                        value += i64::from(crate::num::pm(scoring.ordered_focus_damage_bonus,view.order_authority(|order|*order==Order::FocusTarget(target.id))));
                        // Whoever has hurt this fighter most is who it has most reason to stop.
                        value += i64::from(scoring.threat_damage_bonus) * i64::from(target.threat.min(scoring.threat_damage_cap));
                        if target.guarding { value -= i64::from(scoring.guarded_target_damage_penalty); }
                        value
                    }
                }
                IntentKind::Control => if target.is_some_and(|target| target.life == Some(LifeState::Active) && !target.helpless) { i64::from(scoring.active_target_control) } else { 0 },
                IntentKind::Defense => {
                    // Guarding is worth it when something is seen coming, more so when hurt.
                    let coming = if threat < FAR { i64::from(scoring.incoming_threat_defense) } else { i64::from(scoring.unthreatened_defense) };
                    coming + mul_div(i64::from(1000 - vitality), i64::from(scoring.defense_injury_share), 1000)
                }
                IntentKind::Heal => { let who = target.map_or(vitality, |ally| i32::try_from(mul_div(1000, i64::from(ally.health), i64::from(pack.rules.health_bands.max(1)))).expect("health share fits")); i64::from(1000 - who) * i64::from(scoring.healing_injury_weight) }
                // Whether treatment fits the patient is the ability's own target requirement; here it is only urgency.
                IntentKind::Treat => if target.is_some_and(|ally| ally.life == Some(LifeState::Downed)) { i64::from(scoring.downed_ally_treatment) } else { i64::from(scoring.standing_ally_treatment) },
                // Ordered to hold the rear, a rear-rank fighter does not go looking for the fight.
                IntentKind::Mobility => {
                    let value=if view.legal.iter().any(|other| pack.abilities[other.ability.index()].intents.contains(&IntentKind::Damage)) {scoring.engaged_mobility}else{scoring.unengaged_mobility};
                    let held=if view.me.slot==2 {view.order_authority(|order|*order==Order::HoldRear)}else{0};
                    i64::from(crate::num::pm(value,1000-held))
                },
                IntentKind::Escape => {
                    // An order to fall back once the side has lost enough weighs in; it does not decide.
                    let out = mul_div(i64::try_from(view.allies.iter().filter(|ally| ally.life != Some(LifeState::Active)).count()).expect("ally count fits"), 1000, i64::try_from(view.allies.len()).expect("ally count fits") + 1);
                    let authority=view.order_authority(|order|matches!(order,Order::RetreatAt(share) if out>=i64::from(*share)));
                    (if view.me.morale == MoraleState::Broken { i64::from(scoring.broken_morale_escape) } else { mul_div(i64::from(1000 - vitality), i64::from(scoring.escape_injury_share), 1000) }) + i64::from(crate::num::pm(scoring.ordered_retreat_escape_bonus,authority))
                }
                IntentKind::Support => if view.allies.iter().any(|ally| ally.life == Some(LifeState::Active)) { i64::from(scoring.active_ally_support) } else { 0 },
                IntentKind::Speech => if view.allies.iter().any(|ally| ally.morale != MoraleState::Steady) { i64::from(scoring.unsteady_ally_speech) } else { i64::from(scoring.steady_ally_speech) },
                IntentKind::Idle | IntentKind::Work => i64::from(scoring.idle_work),
            };
            // Situation totals are wider than individual doctrine coefficients.
            score += mul_div_wide(situation,i64::from(weight(kind)),1000);
        }
        // Bold fighters discount what protects them; cautious ones what exposes them.
        if def.intents.contains(&IntentKind::Defense) || def.intents.contains(&IntentKind::Escape) { score = mul_div_wide(score,i64::from(scoring.cautious_defense_baseline)-i64::from(doctrine.boldness.clamp(0,1000)),1000); }
        // An action that would empty the tank is worth less than one that would not.
        for &(gauge, amount) in &def.costs {
            let (current, _) = view.me.gauges.get(gauge.index()).copied().unwrap_or((0, 0));
            if amount > 0 && i64::from(current) < i64::from(amount) * i64::from(scoring.low_resource_cost_multiple) { score = mul_div_wide(score,i64::from(scoring.low_resource_utility_share),1000); }
        }
        i32::try_from(score.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).expect("clamped")
    }
}

impl Decider for Doctrine<'_> {
    fn choose(&mut self, view: &CombatView) -> ActionIntent {
        let pack = self.pack;
        let doctrine = &pack.doctrines[view.me.doctrine.index()];
        self.last = (None, 0, view.legal.len());
        let lens = ViewLens { view, other: None, rules: &pack.rules, pack };
        // Roles compose: the primary's first rule (survival) always runs first, then the
        // secondary's duty rules each with its own trigger, then the primary's ordinary
        // work rules. The fallback stays the primary's utility weights.
        let mut composed: Vec<(usize, bool, &crate::pack::Rule)> = Vec::new();
        if let Some(first) = doctrine.rules.first() { composed.push((0, false, first)); }
        if let Some(secondary) = view.me.secondary_doctrine.and_then(|id| pack.doctrines.get(id.index())) {
            for (index, rule) in secondary.rules.iter().enumerate() { composed.push((index, true, rule)); }
        }
        for (index, rule) in doctrine.rules.iter().enumerate().skip(1) { composed.push((index, false, rule)); }
        // An order to go for a part is followed with whatever blow can be placed: the chosen
        // technique if it can be aimed, or else a measured blow at the same target in its
        // stead. It outranks whatever the doctrine would have aimed at.
        let ordered = |legal: LegalIntent| -> (LegalIntent, Option<TagId>) {
            let has = |tag: &TagId| legal.target.and_then(|id| view.other(id)).is_some_and(|target| pack.bodies[pack.species[target.species.index()].body.index()].parts.iter().any(|part| part.tags.contains(tag)));
            let Some(tag) = view.me.orders.iter().chain(view.me.scoped_orders.iter().filter(|command|command.authority>0).map(|command|&command.order)).find_map(|order| match order { Order::FocusPart(tag) => Some(*tag), _ => None }).filter(has) else { return (legal, None); };
            let can_aim=|choice:&LegalIntent|pack.abilities[choice.ability.index()].aimable&&choice.target.and_then(|id|view.other(id)).is_some_and(|target|view.part_choices(choice.instance,target.id).iter().any(|part|pack.bodies[pack.species[target.species.index()].body.index()].parts[part.index()].tags.contains(&tag)));
            if can_aim(&legal) { return (legal, Some(tag)); }
            if !pack.abilities[legal.ability.index()].intents.contains(&IntentKind::Damage) { return (legal, None); }
            match view.legal.iter().find(|other| other.target == legal.target && can_aim(other) && pack.abilities[other.ability.index()].intents.contains(&IntentKind::Damage)) {
                Some(placed) => (placed, Some(tag)),
                None => (legal, None),
            }
        };
        for (index, _secondary, rule) in composed {
            if !holds(&rule.when, &lens) { continue; }
            let wanted=match rule.ability {
                AbilityRef::Id(ability)=>Some(ability),
                AbilityRef::Tag(tag)=>view.legal.sources.iter().filter(|choice|pack.abilities[choice.ability.index()].tags.contains(&tag)).min_by_key(|choice|(!view.me.weapon_abilities.contains(&choice.ability),choice.ability,choice.source.instance)).map(|choice|choice.ability),
            };
            let Some(wanted)=wanted else {continue;};
            if let Some((legal, aim)) = self.pick(view, &rule.target,view.legal.iter().filter(|legal|legal.ability==wanted)) {
                self.last.0 = Some(index as u16);
                let aimable = pack.abilities[legal.ability.index()].aimable;
                // A rule's standing aim only means something against a body that has such a part.
                let standing = rule.aim.filter(|tag| legal.target.and_then(|id| view.other(id)).is_some_and(|other| pack.bodies[pack.species[other.species.index()].body.index()].parts.iter().any(|part| part.tags.contains(tag))));
                let (placed, part) = ordered(legal);
                if part.is_some() { return self.intent(view, placed, part); }
                return self.intent(view, legal, if aimable { aim.or(standing) } else { None });
            }
        }
        // Utility fallback: the best-scoring legal choice; the earliest wins a tie, and
        // the legal list is in the order its owner holds abilities, then ascending target.
        let mut best: Option<(i32, LegalIntent)> = None;
        for legal in view.legal.iter() {
            let score = self.utility(view, doctrine, legal);
            if best.is_none_or(|(top, _)| score > top) { best = Some((score, legal)); }
        }
        let (score, legal) = best.expect("waiting is always legal");
        self.last.1 = score;
        let (legal, aim) = ordered(legal);
        self.intent(view, legal, aim)
    }
}

impl Deciders for Doctrine<'_> {
    fn decider(&mut self, _actor: ActorId) -> &mut dyn Decider { self }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utility_choices() -> (BattlePack, CombatView) {
        let pack=BattlePack {
            abilities:vec![AbilityDef {intents:vec![IntentKind::Idle],..Default::default()},AbilityDef {intents:vec![IntentKind::Defense],..Default::default()}],
            doctrines:vec![DoctrineDef {utility:vec![(IntentKind::Idle,1000),(IntentKind::Defense,1000)],boldness:500,..Default::default()}],
            ..Default::default()
        };
        let view=CombatView {legal:vec![LegalIntent {instance:AbilityInstanceId(0),generation:SourceGeneration(0),source:crate::record::ActionSource {instance:AbilityInstanceId(0),generation:SourceGeneration(0),clock:0,part:None,hands:0},ability:AbilityId(0),target:None},LegalIntent {instance:AbilityInstanceId(1),generation:SourceGeneration(0),source:crate::record::ActionSource {instance:AbilityInstanceId(1),generation:SourceGeneration(0),clock:0,part:None,hands:0},ability:AbilityId(1),target:None}].try_into().unwrap(),..Default::default()};
        (pack,view)
    }

    #[test]
    fn secondary_duty_runs_between_survival_and_work() {
        use crate::pack::{AbilityRef, Rule};
        use crate::expr::Predicate;
        let mut pack = BattlePack {
            abilities: vec![
                AbilityDef { name: "survive".into(), intents: vec![IntentKind::Idle], ..Default::default() },
                AbilityDef { name: "duty".into(), intents: vec![IntentKind::Idle], ..Default::default() },
                AbilityDef { name: "work".into(), intents: vec![IntentKind::Idle], ..Default::default() },
            ],
            doctrines: vec![
                DoctrineDef { name: "primary".into(), rules: vec![
                    Rule { when: Predicate::True, ability: AbilityRef::Id(AbilityId(0)), target: crate::expr::Selector::Own, aim: None },
                    Rule { when: Predicate::True, ability: AbilityRef::Id(AbilityId(2)), target: crate::expr::Selector::Own, aim: None },
                ], ..Default::default() },
                DoctrineDef { name: "secondary".into(), rules: vec![
                    Rule { when: Predicate::True, ability: AbilityRef::Id(AbilityId(1)), target: crate::expr::Selector::Own, aim: None },
                ], ..Default::default() },
            ],
            ..Default::default()
        };
        let mut view = CombatView { legal: vec![
            LegalIntent { instance: AbilityInstanceId(0), generation: SourceGeneration(0), source: crate::record::ActionSource { instance: AbilityInstanceId(0), generation: SourceGeneration(0), clock: 0, part: None, hands: 0 }, ability: AbilityId(0), target: None },
            LegalIntent { instance: AbilityInstanceId(1), generation: SourceGeneration(0), source: crate::record::ActionSource { instance: AbilityInstanceId(1), generation: SourceGeneration(0), clock: 0, part: None, hands: 0 }, ability: AbilityId(1), target: None },
            LegalIntent { instance: AbilityInstanceId(2), generation: SourceGeneration(0), source: crate::record::ActionSource { instance: AbilityInstanceId(2), generation: SourceGeneration(0), clock: 0, part: None, hands: 0 }, ability: AbilityId(2), target: None },
        ].try_into().unwrap(), ..Default::default() };
        view.me.doctrine = DoctrineId(0);
        view.me.secondary_doctrine = Some(DoctrineId(1));
        // Survival first: only survival legal.
        view.legal = vec![LegalIntent { instance: AbilityInstanceId(0), generation: SourceGeneration(0), source: crate::record::ActionSource { instance: AbilityInstanceId(0), generation: SourceGeneration(0), clock: 0, part: None, hands: 0 }, ability: AbilityId(0), target: None }].try_into().unwrap();
        assert_eq!(Doctrine::new(&pack).choose(&view).ability, AbilityId(0));
        // Duty before work: both duty and work legal, duty wins.
        view.legal = vec![
            LegalIntent { instance: AbilityInstanceId(1), generation: SourceGeneration(0), source: crate::record::ActionSource { instance: AbilityInstanceId(1), generation: SourceGeneration(0), clock: 0, part: None, hands: 0 }, ability: AbilityId(1), target: None },
            LegalIntent { instance: AbilityInstanceId(2), generation: SourceGeneration(0), source: crate::record::ActionSource { instance: AbilityInstanceId(2), generation: SourceGeneration(0), clock: 0, part: None, hands: 0 }, ability: AbilityId(2), target: None },
        ].try_into().unwrap();
        // Make survival illegal by removing it: duty should beat work.
        pack.doctrines[0].rules[0].ability = AbilityRef::Id(AbilityId(99));
        assert_eq!(Doctrine::new(&pack).choose(&view).ability, AbilityId(1));
    }

    #[test]
    fn packed_doctrine_coefficients_change_the_selected_ability() {
        let (mut pack,view)=utility_choices();
        assert_eq!(Doctrine::new(&pack).choose(&view).ability,AbilityId(1));
        pack.doctrine_scoring.unthreatened_defense=0;
        pack.doctrine_scoring.defense_injury_share=0;
        assert_eq!(Doctrine::new(&pack).choose(&view).ability,AbilityId(0));
    }

    #[test]
    fn composed_doctrine_utility_keeps_wide_products_before_the_score_cap() {
        let (mut pack,mut view)=utility_choices();
        pack.abilities[0].intents=vec![IntentKind::Damage];
        pack.doctrines[0].utility=vec![(IntentKind::Damage,i32::MAX)];
        pack.doctrines[0].focus=true;
        pack.doctrine_scoring.focused_companion_damage_bonus=i32::MAX;
        pack.doctrine_scoring.focused_companion_cap=u8::MAX;
        pack.doctrine_scoring.threat_damage_bonus=i32::MAX;
        pack.doctrine_scoring.threat_damage_cap=u8::MAX;
        view.enemies.push(crate::perception::Perceived {id:ActorId(1),life:Some(LifeState::Active),pressed_by:u8::MAX,threat:u8::MAX,..Default::default()});
        let mut choice=view.legal.first().unwrap();
        choice.target=Some(ActorId(1));
        assert_eq!(Doctrine::new(&pack).utility(&view,&pack.doctrines[0],choice),i32::MAX);
        pack.doctrines[0].utility[0].1=i32::MIN;
        assert_eq!(Doctrine::new(&pack).utility(&view,&pack.doctrines[0],choice),i32::MIN);
    }

    #[test]
    fn negative_utility_weights_floor_fractional_contributions() {
        let (mut pack,view)=utility_choices();
        pack.doctrines[0].utility=vec![(IntentKind::Idle,-333)];
        let doctrine=Doctrine::new(&pack);
        assert_eq!(doctrine.utility(&view,&pack.doctrines[0],view.legal.first().unwrap()),-34);
    }
}

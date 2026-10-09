//! Static checks on a compiled battle pack. Everything here is something the engine
//! would otherwise discover mid-fight, or never: a rule nobody can use is silent.

use a2_battle::ids::*;
use a2_battle::pack::*;
use crate::error::Result;

use crate::source::SourceNode;

fn node<'a>(nodes: &'a [SourceNode], category: &str, index: usize) -> &'a SourceNode {
    nodes.iter().filter(|source| source.category() == category).nth(index).expect("a compiled entry has a source node")
}

/// Calls `visit` on every effect in a list, including those nested in conditions,
/// repetitions and on-hit blocks.
fn walk<'a>(effects: &'a [Effect], visit: &mut dyn FnMut(&'a Effect)) {
    for effect in effects {
        visit(effect);
        match effect {
            Effect::Damage(spec) => {walk(&spec.on_hit,visit);walk(&spec.on_contact,visit);walk(&spec.on_guard,visit);},
            Effect::If { then, otherwise, .. } => { walk(then, visit); walk(otherwise, visit); }
            Effect::Repeat { effects, .. } => walk(effects, visit),
            _ => {}
        }
    }
}

/// Triggered techniques inherit their caller's source, within the same runtime depth bound.
fn needs_weapon(pack:&BattlePack,effects:&[Effect],depth:u8)->bool {
    effects.iter().any(|effect|match effect {
        Effect::Damage(spec)=>matches!(spec.power,Power::Weapon)||needs_weapon(pack,&spec.on_hit,depth)||needs_weapon(pack,&spec.on_contact,depth)||needs_weapon(pack,&spec.on_guard,depth),
        Effect::If {then,otherwise,..}=>needs_weapon(pack,then,depth)||needs_weapon(pack,otherwise,depth),
        Effect::Repeat {effects,..}=>needs_weapon(pack,effects,depth),
        Effect::Trigger {ability} if depth<a2_battle::engine::TRIGGER_DEPTH=>needs_weapon(pack,&pack.abilities[ability.index()].effects,depth+1),
        _=>false,
    })
}

/// Every effect list a status carries.
fn status_effects(status: &StatusDef) -> impl Iterator<Item = &[Effect]> {
    std::iter::once(status.periodic.as_slice()).chain(status.triggers.iter().map(|(_, effects)| effects.as_slice()))
}

/// Effect lists a status runs with nobody else's help: on being applied, on ending, and on its own clock.
fn spontaneous(status: &StatusDef) -> impl Iterator<Item = &[Effect]> {
    std::iter::once(status.periodic.as_slice()).chain(status.triggers.iter().filter(|(kind, _)| matches!(kind, TriggerKind::Applied | TriggerKind::Expired)).map(|(_, effects)| effects.as_slice()))
}

fn matching_part(part:&PartDef,tags:&[TagId],tissues:&[TagId])->bool {
    tags.iter().all(|tag|part.tags.contains(tag))&&tissues.iter().all(|tissue|part.tissues.contains(tissue))
}

fn subtree_supplies(body:&BodyPlanDef,root:usize,capacity:CapacityId)->bool {
    body.parts.iter().enumerate().any(|(index,part)| {
        if !part.capacities.iter().any(|(given,amount)|*given==capacity&&*amount>0) {return false;}
        let mut at=Some(index);
        while let Some(index)=at {if index==root {return true;}at=body.parts[index].parent.map(PartId::index);}
        false
    })
}

fn gripping_parts(pack:&BattlePack,body:&BodyPlanDef)->usize {
    pack.core.grip.map_or(0,|grip|body.parts.iter().filter(|part|part.capacities.iter().any(|(capacity,amount)|*capacity==grip&&*amount>0)).count())
}

fn holding_mount(pack:&BattlePack,body:&BodyPlanDef,slot:Option<EquipSlot>)->bool {
    pack.core.grip.is_some_and(|grip|body.parts.iter().any(|part|part.capacities.iter().any(|(capacity,amount)|*capacity==grip&&*amount>0)&&part.slots.iter().any(|mount|slot.map_or_else(||matches!(pack.slots[mount.index()].as_str(),"main-hand"|"off-hand"),|slot|*mount==slot))))
}

fn target_quantity(quantity:&a2_battle::expr::Quantity)->bool {
    use a2_battle::expr::Quantity;
    matches!(quantity,Quantity::Const(_)|Quantity::Stat(_)|Quantity::Gauge(_)|Quantity::GaugeShare(_)|Quantity::StatusStacks(_)|Quantity::PartCondition(_)|Quantity::PartIntegrityShare(_)|Quantity::Capacity(_))
}

fn target_predicate(predicate:&a2_battle::expr::Predicate)->bool {
    use a2_battle::expr::Predicate;
    match predicate {
        Predicate::True|Predicate::HasTag(_)|Predicate::Exposed(_)=>true,
        Predicate::Cmp(left,_,right)=>target_quantity(left)&&target_quantity(right),
        Predicate::Not(predicate)=>target_predicate(predicate),
        Predicate::And(predicates)|Predicate::Or(predicates)=>predicates.iter().all(target_predicate),
        _=>false,
    }
}

/// Contact restrictions accumulate through nested follow-ups. A wound must have at
/// least one possible material-bearing contact; current injuries remain runtime facts.
fn effect_semantics(pack:&BattlePack,effects:&[Effect],tags:&[TagId],tissues:&[TagId],contact:bool)->std::result::Result<(),String> {
    for effect in effects {
        match effect {
            Effect::Stabilize if !pack.core.stabilized.is_some_and(|status|pack.statuses[status.index()].duration>0)=>return Err("stabilize requires a core stabilized status with a positive safety duration".into()),
            Effect::Damage(spec)=>{
                let mut local_tags=tags.to_vec();local_tags.extend(&spec.local_tags);
                let mut local_tissues=tissues.to_vec();local_tissues.extend(&spec.local_tissues);
                if (!spec.local_tags.is_empty()||!spec.local_tissues.is_empty())&&!pack.bodies.iter().any(|body|body.parts.iter().any(|part|matching_part(part,&local_tags,&local_tissues))) {return Err("damage local-tags/local-tissues admit no anatomical contact".into());}
                effect_semantics(pack,&spec.on_hit,&local_tags,&local_tissues,true)?;
                effect_semantics(pack,&spec.on_contact,&local_tags,&local_tissues,true)?;
                effect_semantics(pack,&spec.on_guard,tags,tissues,false)?;
            }
            Effect::Wound {wound,part}=>{
                let wound=&pack.wounds[wound.index()];
                if !pack.bodies.iter().any(|body|body.parts.iter().any(|candidate|candidate.tags.contains(part)&&matching_part(candidate,tags,tissues)&&matching_part(candidate,&wound.part_tags,&wound.tissues))) {return Err(format!("wound {} cannot affect any part admitted by its contact constraints",wound.name));}
            }
            Effect::ApplyStatus {scope:StatusScope::Contact,who,status,..}=>{
                if !contact||*who!=Who::Target {return Err("apply-status scope=contact needs a target body-contact follow-up".into());}
                for (capacity,_) in &pack.statuses[status.index()].impairs {
                    if !pack.bodies.iter().any(|body|body.parts.iter().enumerate().any(|(index,part)|matching_part(part,tags,tissues)&&subtree_supplies(body,index,*capacity))) {return Err(format!("contact status {} impairs {} but admitted contact subtree has no such capacity",pack.statuses[status.index()].name,pack.capacities[capacity.index()]));}
                }
            }
            Effect::If {then,otherwise,..}=>{effect_semantics(pack,then,tags,tissues,contact)?;effect_semantics(pack,otherwise,tags,tissues,contact)?;}
            Effect::Repeat {effects,..}=>effect_semantics(pack,effects,tags,tissues,contact)?,
            _=>{}
        }
    }
    Ok(())
}

fn semantic_checks(pack:&BattlePack,nodes:&[SourceNode])->Result<()> {
    let blood=pack.tag("blood");let eye=pack.tag("eye");let brain=pack.tag("brain");
    let vision=pack.capacities.iter().position(|capacity|capacity=="vision").map(|index|CapacityId(index as u8));
    if let Some(stabilized)=pack.core.stabilized {
        if pack.statuses[stabilized.index()].duration==0 {return Err(node(nodes,"status",stabilized.index()).error("stabilized duration must be a positive safety window"));}
    }
    for (index,wound) in pack.wounds.iter().enumerate() {
        let source=node(nodes,"wound",index);
        if wound.bleed>0&&!blood.is_some_and(|blood|wound.tissues.contains(&blood)) {return Err(source.error("bleed requires blood tissue; role tags do not establish circulating physiology"));}
        if wound.destroys&&vision.is_some_and(|vision|wound.impairs.contains(&vision))&&!eye.is_some_and(|eye|wound.part_tags.contains(&eye)) {return Err(source.error("vision destruction requires an eye part; a head is not an individual eye inventory"));}
        let eligible:Vec<_>=pack.bodies.iter().flat_map(|body|body.parts.iter().enumerate().map(move |(index,part)|(body,index,part))).filter(|(_,_,part)|matching_part(part,&wound.part_tags,&wound.tissues)).collect();
        if eligible.is_empty() {return Err(source.error("wound tissues and part-tags match no anatomical part"));}
        for capacity in &wound.impairs {
            if !eligible.iter().any(|(body,index,_)|subtree_supplies(body,*index,*capacity)) {return Err(source.error(format!("impairs {} but no tissue-compatible eligible part subtree supplies that capacity",pack.capacities[capacity.index()])));}
        }
        if wound.cripples&&!wound.tissues.iter().any(|tissue|matches!(pack.tags[tissue.index()].as_str(),"bone"|"rigid"|"stone"|"metal"|"wood"|"chitin")) {return Err(source.error("cripples requires an explicit rigid tissue such as bone, stone, metal, wood or chitin"));}
    }
    for (index,body) in pack.bodies.iter().enumerate() {
        let source=node(nodes,"body-plan",index);
        let controllers:Vec<_>=body.parts.iter().filter(|part|brain.is_some_and(|brain|part.tissues.contains(&brain))).collect();
        if controllers.len()==1&&controllers[0].source!=Some(0) {return Err(source.error(format!("brain part {} requires source=0 so the main body clock depends on its physical controller",controllers[0].name)));}
        for part in &body.parts {
            if part.capacities.iter().any(|(_,amount)|*amount<0) {return Err(source.error(format!("part {} capacity contribution must not be negative",part.name)));}
            if eye.is_some_and(|eye|part.tags.contains(&eye))&&!vision.is_some_and(|vision|part.capacities.iter().any(|(capacity,amount)|*capacity==vision&&*amount>0)) {return Err(source.error(format!("part {} eye inventory needs a positive vision contribution; tissue may explicitly describe an inorganic sensor",part.name)));}
        }
        if body.stump_bleed>0&&body.parts.iter().filter(|part|part.severable).any(|part|!blood.is_some_and(|blood|part.tissues.contains(&blood))) {return Err(source.error("stump-bleed requires blood tissue on every severable part"));}
    }
    for (index,ability) in pack.abilities.iter().enumerate() {
        let source=node(nodes,"ability",index);
        let tags:Vec<_>=ability.restricted.into_iter().collect();
        effect_semantics(pack,&ability.effects,&tags,&[],false).map_err(|message|source.error(message))?;
        if ability.hands>0&&pack.core.grip.is_none() {return Err(source.error("hands requirement needs a core grip capacity"));}
        if ability.startup.checked_add(ability.active).and_then(|ticks|ticks.checked_add(ability.recovery)).is_none() {return Err(source.error("action phases exceed the supported tick range"));}
        if ability.restricted.is_some_and(|tag|!pack.bodies.iter().any(|body|body.parts.iter().any(|part|part.tags.contains(&tag)))) {return Err(source.error("restricted anatomy matches no body part"));}
        match ability.delivery {
            Delivery::Contact=>{},
            Delivery::Projectile {travel_ticks}=>{
                if travel_ticks==0 {return Err(source.error("projectile travel-ticks must be positive"));}
                if ability.startup.checked_add(travel_ticks).is_none() {return Err(source.error("projectile travel-ticks and startup exceed the supported tick range"));}
                if ability.reaction.is_some() {return Err(source.error("projectile delivery does not support reactions"));}
                let mut unsupported=None;
                walk(&ability.effects,&mut |effect| {
                    let supported=match effect {
                        Effect::Damage(_)|Effect::ApplyStatus {who:Who::Target,..}|Effect::Wound {..}|Effect::Sever {..}|Effect::Repeat {..}=>true,
                        Effect::Gauge {amount:a2_battle::expr::Quantity::Const(_),who:Who::Target,..}=>true,
                        Effect::If {when,..}=>target_predicate(when),
                        _=>false,
                    };
                    if !supported {unsupported=Some(effect);}
                });
                if let Some(effect)=unsupported {return Err(source.error(format!("projectile delivery cannot freeze source-mutating effect {effect:?}")));}
            }
            Delivery::Sustained {interval_ticks}=>{
                if interval_ticks==0||ability.active==0 {return Err(source.error("sustained delivery needs positive interval-ticks and active duration"));}
                if ability.reaction.is_some() {return Err(source.error("sustained delivery does not support reactions"));}
                let mut unsupported=None;let mut callback_status=None;
                walk(&ability.effects,&mut |effect| {
                    if let Effect::ApplyStatus {status,..}=effect {
                        let status=&pack.statuses[status.index()];
                        if !status.periodic.is_empty()||status.triggers.iter().any(|(_,effects)|!effects.is_empty()) {callback_status=Some(status.name.as_str());}
                    }
                    if !matches!(effect,Effect::Damage(_)|Effect::Gauge {..}|Effect::ApplyStatus {..}|Effect::If {..}|Effect::Repeat {..}) {unsupported=Some(effect);}
                });
                if let Some(status)=callback_status {return Err(source.error(format!("sustained apply-status {status} cannot own periodic or trigger effects; callbacks can create persistent mutations")));}
                if let Some(effect)=unsupported {return Err(source.error(format!("sustained delivery cannot own unsupported persistent effect {effect:?}")));}
            }
        }
    }
    for (index,status) in pack.statuses.iter().enumerate() {for effects in status_effects(status) {
        // Status callbacks start in their recipient's context without an equipment source.
        if needs_weapon(pack,effects,1) {return Err(node(nodes,"status",index).error(format!("status {} callback uses weapon power without a physical equipment source; declare explicit power",status.name)));}
        effect_semantics(pack,effects,&[],&[],false).map_err(|message|node(nodes,"status",index).error(message))?;
    }}
    for (index,reaction) in pack.reactions.iter().enumerate() {effect_semantics(pack,&reaction.effects,&[],&[],false).map_err(|message|node(nodes,"reaction",index).error(message))?;}
    for (index,species) in pack.species.iter().enumerate() {
        let source=node(nodes,"species",index);let body=&pack.bodies[species.body.index()];let hands=gripping_parts(pack,body);
        for (given,&gear) in species.equipment.iter().enumerate() {
            if species.equipment[..given].contains(&gear) {return Err(source.error(format!("natural {} is granted twice; matching body mounts already create its finite source instances",pack.equipment[gear.index()].name)));}
        }
        for &ability in &species.abilities {
            let ability=&pack.abilities[ability.index()];
            if needs_weapon(pack,&ability.effects,0) {return Err(source.error(format!("ability {} uses weapon power but its species grant has no physical equipment source; grant it through the weapon or declare explicit power",ability.name)));}
            if ability.hands>0&&(hands<usize::from(ability.hands)||!holding_mount(pack,body,None)) {return Err(source.error(format!("ability {} hands requirement needs a gripping holding mount and {} functional grips",ability.name,ability.hands)));}
        }
        for &gear in &species.loadout {
            let def=&pack.equipment[gear.index()];let EquipKind::Weapon(weapon)=&def.kind else {continue;};
            if def.natural {return Err(source.error(format!("carried loadout {} is natural equipment; author it as a natural grant",def.name)));}
            let stowed=pack.slots[def.slot.index()]=="belt";
            if !holding_mount(pack,body,if stowed {None}else{Some(def.slot)}) {return Err(source.error(format!("carried weapon {} needs a gripping holding mount; stowing does not provide a grip",def.name)));}
            if hands<usize::from(weapon.hands.max(1)) {return Err(source.error(format!("carried weapon {} needs {} functional grips but body {} supplies {hands}",def.name,weapon.hands.max(1),body.name)));}
        }
        for &gear in &species.equipment {
            let def=&pack.equipment[gear.index()];
            let mounts:Vec<_>=body.parts.iter().filter(|part|part.slots.contains(&def.slot)).collect();
            let mut abilities=def.abilities.clone();
            let weapon_hands=if let EquipKind::Weapon(weapon)=&def.kind {abilities.extend(&pack.families[weapon.family.index()].abilities);weapon.hands}else{0};
            for mount in mounts {
                let mounted_grip=pack.core.grip.is_some_and(|grip|mount.capacities.iter().any(|(capacity,amount)|*capacity==grip&&*amount>0));
                if weapon_hands>0&&(!mounted_grip||hands<usize::from(weapon_hands)) {return Err(source.error(format!("natural weapon {} hands requirement has no viable grip at mounted source {}",def.name,mount.name)));}
                for &ability in &abilities {
                    let ability=&pack.abilities[ability.index()];
                    if ability.hands>0&&(!mounted_grip||hands<usize::from(ability.hands)) {return Err(source.error(format!("natural ability {} hands requirement has no viable grip at mounted source {}",ability.name,mount.name)));}
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn check(pack: &BattlePack, nodes: &[SourceNode]) -> Result<()> {
    semantic_checks(pack,nodes)?;
    for (index,wound) in pack.wounds.iter().enumerate() {if wound.treat_tags.len()>64||wound.treat_tags.iter().enumerate().any(|(i,tag)|wound.treat_tags[..i].contains(tag)) {return Err(node(nodes,"wound",index).error("wound treatment dimensions must be unique and bounded to 64"));}}
    let ability_node = |index: usize| node(nodes, "ability", index);
    let status_node = |index: usize| node(nodes, "status", index);

    for (index,doctrine) in pack.doctrines.iter().enumerate() {for rule in &doctrine.rules {
        if let (AbilityRef::Id(id),Some(aim))=(rule.ability,rule.aim) {
            if let Some(required)=pack.abilities[id.index()].restricted {
                if !pack.bodies.iter().any(|body|body.parts.iter().any(|part|part.tags.contains(&required)&&part.tags.contains(&aim))) {return Err(node(nodes,"doctrine",index).error("doctrine aim contradicts restricted anatomy"));}
            }
        }
    }}
    // ── abilities: purpose, time, reach of telegraphs, affordability ──────────────
    let granted = |ability: usize| {
        let id = AbilityId(ability as u16);
        id == pack.core.wait || Some(id) == pack.core.flee || Some(id) == pack.core.surrender
            || pack.species.iter().any(|species| species.abilities.contains(&id))
            || pack.families.iter().any(|family| family.abilities.contains(&id))
            || pack.equipment.iter().any(|equipment| equipment.abilities.contains(&id))
            || pack.items.iter().any(|item| item.ability == id)
            || pack.spec_nodes.iter().any(|spec| spec.abilities.contains(&id))
    };
    let mut triggered = vec![false; pack.abilities.len()];
    let mut mark = |effects: &[Effect]| walk(effects, &mut |effect| if let Effect::Trigger { ability } = effect { triggered[ability.index()] = true; });
    for ability in &pack.abilities { mark(&ability.effects); }
    for status in &pack.statuses { for effects in status_effects(status) { mark(effects); } }
    for reaction in &pack.reactions { mark(&reaction.effects); }
    for (index, ability) in pack.abilities.iter().enumerate() {
        let source = ability_node(index);
        if ability.costs.len()>a2_battle::state::MAX_COSTS {return Err(source.error("an action supports at most three gauge costs"));}
        if ability.target==TargetKind::Zone {return Err(source.error("zone-target actions are unsupported; use a ground-state effect on an actor"));}
        // The decision layer scores abilities by what they are for; one that says nothing can never be chosen on purpose.
        if ability.intents.is_empty() { return Err(source.error("ability declares no intent, so no doctrine can weigh it")); }
        if !granted(index) && !triggered[index] { return Err(source.error("nothing grants this ability: no species, weapon family, equipment, item or spec node has it, and no effect triggers it")); }
        for telegraph in &ability.telegraph {
            if telegraph.specificity == 0 || usize::from(telegraph.specificity) > pack.rules.read_thresholds.len() {
                return Err(source.error(format!("telegraph specificity {} can never be read: the rules define {} levels", telegraph.specificity, pack.rules.read_thresholds.len())));
            }
            // A cue shown as the blow lands gives nobody anything to act on.
            if telegraph.at >= ability.startup { return Err(source.error(format!("telegraph at tick {} comes no earlier than the action's resolution at {}: no observer could respond to it", telegraph.at, ability.startup))); }
        }
        for &(gauge, amount) in &ability.costs {
            let def = &pack.gauges[gauge.index()];
            if def.max_stat.is_none() && amount > def.max_base { return Err(source.error(format!("costs {amount} {} but that gauge never holds more than {}: nobody can ever afford it", def.name, def.max_base))); }
            if gauge != pack.core.vitality && !pack.species.iter().any(|species| species.gauges.contains(&gauge)) { return Err(source.error(format!("costs {} but no species has that gauge", def.name))); }
        }
        // Largest damage the ability could ask the pipeline for must stay far inside an i32.
        let mut worst: i64 = 0;
        walk(&ability.effects, &mut |effect| if let Effect::Damage(spec) = effect {
            let base = match spec.power { Power::Fixed(power) => i64::from(power), Power::Weapon => pack.equipment.iter().filter_map(|equipment| match &equipment.kind { EquipKind::Weapon(weapon) => Some(i64::from(weapon.power)), EquipKind::Armor(_) => None }).max().unwrap_or(0) };
            let stat = pack.core.power.map_or(1000, |stat| i64::from(pack.stats[stat.index()].max.min(1_000_000)));
            worst = worst.max(base.abs() * i64::from(spec.scale.abs()) / 1000 * stat / 1000);
        });
        if worst > i64::from(i32::MAX / 16) { return Err(source.error(format!("could deliver {worst} damage, which leaves no room before overflow"))); }
    }
    let wait = &pack.abilities[pack.core.wait.index()];
    if wait.target != TargetKind::Own || !wait.costs.is_empty() || !matches!(wait.requires, a2_battle::expr::Predicate::True) {
        return Err(ability_node(pack.core.wait.index()).error("the core wait ability must be free, unconditional and self-targeted so a decision always has a legal answer"));
    }

    // ── statuses: a way on and a way off ──────────────────────────────────────────
    let mut applied = vec![false; pack.statuses.len()];
    // Whether every place that applies the status gives it a duration of its own.
    let mut timed = vec![true; pack.statuses.len()];
    let mut removable_tags: Vec<TagId> = Vec::new();
    let mut treated: Vec<TagId> = Vec::new();
    {
        let mut note = |effects: &[Effect]| walk(effects, &mut |effect| match effect {
            Effect::ApplyStatus { status, ticks, .. } | Effect::Protect { status, ticks } => { applied[status.index()] = true; if *ticks == 0 { timed[status.index()] = false; } }
            Effect::RemoveStatus { tag, .. } => removable_tags.push(*tag),
            Effect::Treat { class, .. } => treated.push(*class),
            _ => {}
        });
        for ability in &pack.abilities { note(&ability.effects); }
        for status in &pack.statuses { for effects in status_effects(status) { note(effects); } }
        for reaction in &pack.reactions { note(&reaction.effects); }
    }
    let held_by_threshold = |status: usize| pack.gauges.iter().any(|gauge| gauge.thresholds.iter().any(|threshold| threshold.status.index() == status));
    let held_by_ground = |status: usize| pack.zone_tags.iter().any(|zone| zone.status.is_some_and(|held| held.index() == status));
    // Statuses the engine itself applies and lifts as state changes.
    let engine_held = |status: usize| [pack.core.downed, pack.core.disarmed, pack.core.stabilized, pack.core.heartened, pack.core.exultant, pack.core.cornered].iter().any(|core| core.is_some_and(|core| core.index() == status));
    let engine_applied = |status: usize| engine_held(status) || [pack.core.staggered, pack.core.shaken, pack.core.broken, pack.core.surprised].iter().any(|core| core.is_some_and(|core| core.index() == status));
    for (index, status) in pack.statuses.iter().enumerate() {
        let source = status_node(index);
        // A boss's phase puts its status on through the fight's script.
        let scripted = pack.bridge.as_ref().is_some_and(|bridge| bridge.bosses.iter().any(|boss| boss.phases.iter().any(|phase| phase.status.is_some_and(|held| held.index() == index))));
        // A person's condition is put on by whoever sets the fight up, and may be theirs for the whole of it.
        let carried_in = status.mirrors.is_some();
        if !applied[index] && !held_by_threshold(index) && !held_by_ground(index) && !engine_applied(index) && !scripted && !carried_in { return Err(source.error("nothing ever applies this status: no effect, gauge threshold, ground state or core binding")); }
        let ends = status.duration > 0 || carried_in || (applied[index] && timed[index]) || held_by_threshold(index) || held_by_ground(index) || engine_held(index)
            || status.tags.iter().any(|tag| removable_tags.contains(tag)) || status.treat_tags.iter().any(|tag| treated.contains(tag));
        if !ends { return Err(source.error("this status can never be removed: it has no duration, nothing that holds it lets go, and no effect removes or treats it")); }
        if status.control && status.immunity == 0 { return Err(source.error("a control status needs an immunity window after it, or it can be chained without end")); }
    }

    // ── trigger graph: nothing may set itself off without outside help ────────────
    // Nodes are abilities followed by statuses. An ability reaches what its effects trigger or
    // apply; a status reaches what it does on its own (applied, expired, periodic).
    let abilities = pack.abilities.len();
    let total = abilities + pack.statuses.len();
    let mut edges: Vec<Vec<usize>> = vec![Vec::new(); total];
    {
        let mut link = |from: usize, effects: &[Effect]| walk(effects, &mut |effect| match effect {
            Effect::Trigger { ability } => edges[from].push(ability.index()),
            Effect::ApplyStatus { status, .. } | Effect::Protect { status, .. } => edges[from].push(abilities + status.index()),
            _ => {}
        });
        for (index, ability) in pack.abilities.iter().enumerate() { link(index, &ability.effects); }
        for (index, status) in pack.statuses.iter().enumerate() { for effects in spontaneous(status) { link(abilities + index, effects); } }
    }
    let mut state = vec![0u8; total];
    fn visit(at: usize, edges: &[Vec<usize>], state: &mut [u8]) -> Option<usize> {
        match state[at] { 2 => return None, 1 => return Some(at), _ => {} }
        state[at] = 1;
        for &next in &edges[at] { if let Some(found) = visit(next, edges, state) { return Some(found); } }
        state[at] = 2;
        None
    }
    for start in 0..total {
        if let Some(on_cycle) = visit(start, &edges, &mut state) {
            let source = if on_cycle < abilities { ability_node(on_cycle) } else { status_node(on_cycle - abilities) };
            return Err(source.error("trigger cycle: this sets itself off again through what it triggers or applies, with nothing outside needed to keep it going"));
        }
    }

    // ── spec nodes: each must change behavior, and none may be strictly worse than another ──
    for (index, spec) in pack.spec_nodes.iter().enumerate() {
        let source = node(nodes, "spec", index);
        if spec.abilities.is_empty() && spec.tunes.is_empty() { return Err(source.error("a spec node must grant an ability or tune a technique: a node of bare numbers changes no decision")); }
        // A tune on a tag no technique carries could never do anything.
        if let Some(tune) = spec.tunes.iter().find(|tune| !pack.abilities.iter().any(|ability| ability.tags.contains(&tune.tag))) { return Err(source.error(format!("tunes the tag {}, which no technique carries", pack.tags[tune.tag.index()]))); }
        for (other_index, other) in pack.spec_nodes.iter().enumerate() {
            if other_index == index || other.requires_family != spec.requires_family { continue; }
            let covers = spec.abilities.iter().all(|ability| other.abilities.contains(ability)) && spec.tunes.iter().all(|tune| other.tunes.contains(tune))
                && spec.modifiers.iter().all(|modifier| other.modifiers.iter().any(|better| better.stat == modifier.stat && better.kind == modifier.kind && better.amount >= modifier.amount));
            let strictly = other.abilities.len() > spec.abilities.len() || other.tunes.len() > spec.tunes.len() || other.modifiers.len() > spec.modifiers.len() || other.modifiers.iter().any(|better| spec.modifiers.iter().any(|modifier| better.stat == modifier.stat && better.kind == modifier.kind && better.amount > modifier.amount));
            if covers && strictly { return Err(source.error(format!("dominated on every axis by spec node {}: nobody would ever pick this one", other.name))); }
        }
    }

    for (index, species) in pack.species.iter().enumerate() {
        let source = node(nodes, "species", index);
        let body = &pack.bodies[species.body.index()];
        for &equipment in &species.equipment {
            let def = &pack.equipment[equipment.index()];
            if !def.natural { return Err(source.error(format!("{} is not natural equipment", def.name))); }
            if !body.parts.iter().any(|part| part.slots.contains(&def.slot)) { return Err(source.error(format!("body plan {} has no part with the slot {} needs", body.name, def.name))); }
        }
        if species.sources.len()>256||species.sources.iter().enumerate().any(|(index,name)|species.sources[..index].contains(name)) {return Err(source.error("source instance names must be unique and bounded to 256"));}
        for (part,def) in body.parts.iter().enumerate() {
            if let Some(clock)=def.source {
                if usize::from(clock)>=species.sources.len().max(1)||body.parts[..part].iter().any(|other|other.source==Some(clock)) {return Err(source.error("body source mount is duplicate or absent in this species"));}
            }
        }
        for &equipment in &species.loadout {
            if !body.parts.iter().any(|part|part.slots.contains(&pack.equipment[equipment.index()].slot)) {return Err(source.error("carried equipment has no authored mount"));}
        }
        // A doctrine rule that asks for "a technique tagged so" takes the first one its
        // fighter holds: weapon in hand before the body's own before what anyone can do,
        // ascending id within each. A rule that aims wants one that can be aimed, so an
        // unaimable technique ahead of an aimable one under the same tag means the one
        // the rule was written for is never chosen by it.
        let mut order: Vec<(u8, AbilityId)> = Vec::new();
        for (list, natural) in [(&species.loadout, false), (&species.equipment, true)] {
            for &equipment in list {
                let def = &pack.equipment[equipment.index()];
                if def.natural != natural { continue; }
                order.extend(def.abilities.iter().map(|&ability| (u8::from(natural), ability)));
                if let EquipKind::Weapon(weapon) = &def.kind { order.extend(pack.families[weapon.family.index()].abilities.iter().map(|&ability| (u8::from(natural), ability))); }
            }
        }
        order.extend(species.abilities.iter().map(|&ability| (2, ability)));
        order.retain(|(_, ability)| { let def = &pack.abilities[ability.index()]; def.reaction.is_none() && def.proficiency == 0 });
        order.sort();
        for rule in &pack.doctrines[species.doctrine.index()].rules {
            let (AbilityRef::Tag(tag), Some(_)) = (rule.ability, rule.aim) else { continue };
            let mut tagged = order.iter().map(|(_, ability)| &pack.abilities[ability.index()]).filter(|ability| ability.tags.contains(&tag));
            let Some(first) = tagged.next() else { continue };
            if first.aimable { continue; }
            if let Some(shadowed) = tagged.find(|ability| ability.aimable) {
                return Err(source.error(format!("doctrine {} aims its {} technique, but {} comes first in this species' hands and cannot be aimed, so {}, which can, is never chosen by that rule", pack.doctrines[species.doctrine.index()].name, pack.tags[tag.index()], first.name, shadowed.name)));
            }
        }
        // A boss is harder to bring to a state, never beyond it: what holds a state on
        // everyone else must be able to hold it on a boss, and nothing of the boss's own
        // may simply take such a state off again.
        if !pack.tags.iter().position(|tag| tag == "boss").is_some_and(|boss| species.tags.contains(&TagId(boss as u16))) { continue; }
        for gauge in [pack.core.poise, pack.core.shock].into_iter().flatten() {
            if species.gauges.contains(&gauge) { continue; }
            return Err(source.error(format!("a boss cannot be immune by lacking the {0} gauge: nothing could ever stagger or drop it. Give it the gauge, and a `scale` if it should take more", pack.gauges[gauge.index()].name)));
        }
        let own = species.abilities.iter().chain(species.equipment.iter().chain(&species.loadout).flat_map(|equipment| &pack.equipment[equipment.index()].abilities));
        for &ability in own {
            let def = &pack.abilities[ability.index()];
            let mut shed = None;
            walk(&def.effects, &mut |effect| if let Effect::RemoveStatus { tag, who: Who::Actor } = effect && let Some(status) = pack.statuses.iter().find(|status| status.control && status.tags.contains(tag)) { shed = Some(status.name.as_str()); });
            if let Some(status) = shed { return Err(source.error(format!("a boss cannot shake off control at will: {} takes {status} off whoever uses it. Use resistance or a `scale` instead", def.name))); }
        }
    }
    Ok(())
}

/// Expected damage per tick of every damaging ability at its nominal power, and which
/// stand far above the rest. A report, not a rule: an outlier is a question, not an error.
pub fn budget_report(pack: &BattlePack) -> Vec<String> {
    let mut rows: Vec<(String, i64)> = Vec::new();
    for ability in &pack.abilities {
        let mut power: i64 = 0;
        walk(&ability.effects, &mut |effect| if let Effect::Damage(spec) = effect {
            let base = match spec.power { Power::Fixed(power) => i64::from(power), Power::Weapon => 14 };
            power += base * i64::from(spec.scale) / 1000;
        });
        let ticks = i64::from(ability.startup + ability.active + ability.recovery).max(1);
        if power > 0 && ability.reaction.is_none() { rows.push((ability.name.clone(), power * 1000 / ticks)); }
    }
    let mut sorted: Vec<i64> = rows.iter().map(|(_, rate)| *rate).collect();
    sorted.sort_unstable();
    let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0).max(1);
    rows.sort_by_key(|(name, rate)| (std::cmp::Reverse(*rate), name.clone()));
    rows.into_iter().map(|(name, rate)| format!("{name}: {}.{:03} damage per tick{}", rate / 1000, rate % 1000, if rate > median * 2 { "  <-- more than twice the median" } else { "" })).collect()
}

#[cfg(test)]
mod semantic_tests {
    use std::path::PathBuf;
    use crate::battle::{compile_battle_unlocked, export_facet};

    struct Fixture { dir: PathBuf }
    impl Fixture {
        fn new(name: &str) -> Self {
            let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf();
            let dir=std::env::temp_dir().join(format!("a2-semantic-{name}-{}",std::process::id()));
            if dir.exists() {std::fs::remove_dir_all(&dir).unwrap();}
            std::fs::create_dir_all(&dir).unwrap();
            export_facet(&root.join("content"),"battle",&dir).unwrap();
            Self {dir}
        }
        fn append(&self, text:&str) {std::fs::write(self.dir.join("zz-semantic.kdl"),text).unwrap();}
        fn replace(&self, path:&str, from:&str, to:&str) {
            let path=self.dir.join(path);let source=std::fs::read_to_string(&path).unwrap();
            assert!(source.contains(from),"fixture edit must match its source");
            std::fs::write(path,source.replacen(from,to,1)).unwrap();
        }
        fn error(&self)->String {match compile_battle_unlocked(&self.dir) {Ok(_)=>panic!("invalid semantic fixture compiled successfully"),Err(error)=>error.to_string()}}
    }
    impl Drop for Fixture {fn drop(&mut self) {std::fs::remove_dir_all(&self.dir).unwrap();}}

    #[test]
    fn semantic_stabilize_requires_a_bounded_core_status() {
        let fixture=Fixture::new("bounded-stabilization");
        fixture.replace("rules/battle/rules.kdl","stabilized \"stabilized\"","");
        assert!(fixture.error().contains("stabilize requires a core stabilized status with a positive safety duration"));
    }

    #[test]
    fn semantic_bleeding_requires_blood_tissue() {
        let fixture=Fixture::new("bleed");
        fixture.append("wound \"dry-bleed\" {\n tissues \"stone\"\n depth 1 1000\n bleed 1\n}\n");
        let error=fixture.error();assert!(error.contains("bleed requires blood tissue"),"{error}");assert!(error.contains("zz-semantic.kdl:"),"{error}");
    }

    #[test]
    fn semantic_wound_requires_compatible_anatomy() {
        let fixture=Fixture::new("wound");
        fixture.append("wound \"impossible-fracture\" {\n tissues \"bone\"\n part-tags \"vine\"\n depth 1 1000\n cripples\n}\n");
        let error=fixture.error();assert!(error.contains("tissues and part-tags match no anatomical part"),"{error}");
    }

    #[test]
    fn semantic_fracture_without_rigid_tissue_rejects() {
        let fixture=Fixture::new("flesh-fracture");
        fixture.append("wound \"flesh-fracture\" {\n tissues \"flesh\"\n part-tags \"limb\"\n depth 1 1000\n cripples\n}\n");
        assert!(fixture.error().contains("cripples requires an explicit rigid tissue"));
    }

    #[test]
    fn semantic_direct_wound_respects_contact_constraints() {
        let fixture=Fixture::new("contact");
        fixture.append("ability \"fracture-vine\" {\n intent \"damage\"\n restricted \"vine\"\n selector \"enemy\"\n effect \"damage\" channel=\"blunt\" local-tissues=\"wood\" {\n on-contact {\n effect \"wound\" wound=\"fracture\" part=\"limb\"\n }\n }\n}\nfamily \"fracture-vine\" {\n ability \"fracture-vine\"\n}\n");
        let error=fixture.error();assert!(error.contains("wound fracture cannot affect any part admitted by its contact constraints"),"{error}");
    }

    #[test]
    fn semantic_eye_destruction_requires_an_eye_inventory() {
        let fixture=Fixture::new("eyes");
        fixture.append("wound \"head-eye\" {\n tissues \"brain\"\n part-tags \"head\"\n depth 1 1000\n impairs \"vision\"\n destroys\n}\n");
        let error=fixture.error();assert!(error.contains("vision destruction requires an eye part"),"{error}");
    }

    #[test]
    fn semantic_carried_weapon_requires_gripping_mount() {
        let fixture=Fixture::new("grip");
        fixture.append("species \"ungripping\" body=\"ooze\" doctrine=\"adventurer\" {\n carries \"longsword\"\n}\n");
        let error=fixture.error();assert!(error.contains("gripping holding mount"),"{error}");
    }

    #[test]
    fn semantic_two_hand_natural_technique_requires_a_gripping_source() {
        let fixture=Fixture::new("natural-hands");
        fixture.append("ability \"jaw-hilt\" {\n intent \"damage\"\n hands 2\n}\nfamily \"jaw-hilt\" {\n ability \"jaw-hilt\"\n}\nequipment \"jaw-hilt\" slot=\"jaws\" natural=#true {\n weapon family=\"jaw-hilt\" power=1 channel=\"blunt\" hands=0\n}\nspecies \"jaw-hilt\" body=\"quadruped\" doctrine=\"adventurer\" {\n natural \"jaw-hilt\"\n}\n");
        let error=fixture.error();assert!(error.contains("hands requirement")&&error.contains("grip"),"{error}");
    }

    #[test]
    fn semantic_natural_hand_weapon_requires_its_exact_mounted_grip() {
        let fixture=Fixture::new("natural-weapon-grip");
        fixture.append("equipment \"false-fist\" slot=\"jaws\" natural=#true {\n weapon family=\"bite\" power=1 channel=\"blunt\" hands=1\n}\nspecies \"false-fist\" body=\"humanoid\" doctrine=\"adventurer\" {\n natural \"false-fist\"\n}\n");
        let error=fixture.error();assert!(error.contains("natural weapon false-fist hands requirement has no viable grip at mounted source head"),"{error}");
    }

    #[test]
    fn semantic_source_contract_rejects_unbound_weapon_power_grant() {
        let fixture=Fixture::new("unbound-weapon-power");
        fixture.append("ability \"body-strike\" {\n intent \"damage\"\n selector \"enemy\"\n effect \"damage\" scale=1000\n}\nspecies \"body-strike\" body=\"humanoid\" doctrine=\"swing\" {\n natural \"fists\"\n ability \"body-strike\"\n}\n");
        assert!(fixture.error().contains("ability body-strike uses weapon power but its species grant has no physical equipment source"));
        let explicit=Fixture::new("fixed-body-power");
        explicit.append("ability \"body-strike\" {\n intent \"damage\"\n selector \"enemy\"\n effect \"damage\" power=4 channel=\"blunt\"\n}\nspecies \"body-strike\" body=\"humanoid\" doctrine=\"swing\" {\n ability \"body-strike\"\n}\n");
        compile_battle_unlocked(&explicit.dir).unwrap();
    }

    #[test]
    fn semantic_source_contract_rejects_transitive_unbound_weapon_power() {
        let fixture=Fixture::new("transitive-unbound-weapon");
        fixture.append("ability \"body-trigger\" {\n intent \"damage\"\n selector \"enemy\"\n effect \"trigger\" ability=\"punch\"\n}\nspecies \"body-trigger\" body=\"humanoid\" doctrine=\"swing\" {\n natural \"fists\"\n ability \"body-trigger\"\n}\n");
        assert!(fixture.error().contains("ability body-trigger uses weapon power but its species grant has no physical equipment source"));
    }

    #[test]
    fn semantic_status_callbacks_require_explicit_power_without_a_weapon_source() {
        for (name,callback) in [("periodic-weapon","every 1 { effect \"damage\" scale=1000 }"),("applied-trigger","on \"applied\" { effect \"trigger\" ability=\"punch\" }")] {
            let fixture=Fixture::new(name);
            fixture.append(&format!("status \"unsourced-status\" {{\n duration 10\n {callback}\n}}\nability \"status-seed\" {{\n intent \"support\"\n effect \"apply-status\" \"unsourced-status\" who=\"actor\"\n}}\nspecies \"status-seed\" body=\"humanoid\" doctrine=\"swing\" {{\n ability \"status-seed\"\n}}\n"));
            assert!(fixture.error().contains("status unsourced-status callback uses weapon power without a physical equipment source; declare explicit power"));
        }
    }

    #[test]
    fn semantic_single_brain_requires_its_main_clock_controller() {
        let fixture=Fixture::new("unanchored-brain");
        fixture.replace("rules/battle/body-plans.kdl","part \"head\" source=0 parent=\"body\"","part \"head\" parent=\"body\"");
        assert!(fixture.error().contains("brain part head requires source=0 so the main body clock depends on its physical controller"));
    }

    #[test]
    fn semantic_source_contract_rejects_duplicate_natural_mounts() {
        let fixture=Fixture::new("duplicate-natural-source");
        fixture.append("species \"four-phantom-fists\" body=\"humanoid\" doctrine=\"swing\" {\n natural \"fists\"\n natural \"fists\"\n}\n");
        assert!(fixture.error().contains("natural fists is granted twice; matching body mounts already create its finite source instances"));
    }

    #[test]
    fn semantic_natural_grant_requires_an_actual_mount() {
        let fixture=Fixture::new("natural-mount");
        fixture.append("equipment \"unmounted\" slot=\"main-hand\" natural=#true {\n weapon family=\"sword\" power=1 channel=\"blunt\" hands=0\n}\nspecies \"unmounted\" body=\"quadruped\" doctrine=\"adventurer\" {\n natural \"unmounted\"\n}\n");
        let error=fixture.error();assert!(error.contains("has no part with the slot"),"{error}");
    }

    #[test]
    fn semantic_invalid_phase_draw_rejects() {
        let fixture=Fixture::new("phase-draw");
        fixture.replace("floors/1/boss.kdl","draw=\"lord-nodachi\"","draw=\"longsword\"");
        assert!(fixture.error().contains("phase must draw a carried weapon"));
    }

    #[test]
    fn semantic_stowed_weapon_and_authored_calcified_plant_are_valid() {
        let fixture=Fixture::new("exceptions");
        fixture.append("body-plan \"calcified-plant\" {\n part \"vine\" weight=100 integrity=100 tags=\"limb vine\" tissues=\"wood bone\" {\n capacity \"mobility\" 1000\n }\n}\n");
        let (pack,_)=compile_battle_unlocked(&fixture.dir).unwrap();
        let plant=pack.bodies.iter().find(|body|body.name=="calcified-plant").unwrap();
        let fracture=pack.wounds.iter().find(|wound|wound.name=="fracture").unwrap();
        assert!(fracture.tissues.iter().all(|tissue|plant.parts[0].tissues.contains(tissue)));
        let lord=pack.species.iter().find(|species|species.name=="illfang").unwrap();
        assert!(lord.loadout.iter().any(|gear|pack.slots[pack.equipment[gear.index()].slot.index()]=="belt"));
    }

    fn delivery_fixture(name:&str,fields:&str,effects:&str)->Fixture {
        let fixture=Fixture::new(name);
        fixture.append(&format!("ability \"semantic-delivery\" {{\n intent \"damage\"\n selector \"enemy\"\n {fields}\n {effects}\n}}\nfamily \"semantic-delivery\" {{\n ability \"semantic-delivery\"\n}}\n"));fixture
    }
    #[test]
    fn semantic_projectile_zero_travel_rejects() {
        let fixture=delivery_fixture("zero-travel","delivery \"projectile\" travel-ticks=0","effect \"damage\" power=10 channel=\"blunt\"");
        assert!(fixture.error().contains("projectile travel-ticks must be positive"));
    }
    #[test]
    fn semantic_projectile_travel_and_startup_must_fit_the_tick_range() {
        let fixture=delivery_fixture("travel-overflow","phases startup=1\n delivery \"projectile\" travel-ticks=4294967295","effect \"damage\" power=10 channel=\"blunt\"");
        assert!(fixture.error().contains("projectile travel-ticks and startup exceed the supported tick range"));
        let boundary=delivery_fixture("travel-boundary","phases startup=1\n delivery \"projectile\" travel-ticks=4294967294","effect \"damage\" power=10 channel=\"blunt\"");
        compile_battle_unlocked(&boundary.dir).unwrap();
    }
    #[test]
    fn semantic_projectile_source_mutation_rejects() {
        let fixture=delivery_fixture("shot-draw","delivery \"projectile\" travel-ticks=3","effect \"draw\" equipment=\"longsword\"");
        assert!(fixture.error().contains("projectile delivery cannot freeze source-mutating effect"));
    }
    #[test]
    fn semantic_projectile_dynamic_gauge_and_source_condition_reject() {
        for (name,effect) in [("shot-gauge","effect \"restore\" gauge=\"vitality\" quantity=\"stat(power)\""),("shot-condition","effect \"if\" when=\"cmp(of-actor(stat(power)), gt, const(1))\" {\n then {\n effect \"damage\" power=10 channel=\"blunt\"\n }\n}")] {
            let fixture=delivery_fixture(name,"delivery \"projectile\" travel-ticks=3",effect);
            assert!(fixture.error().contains("projectile delivery cannot freeze source-mutating effect"));
        }
    }
    #[test]
    fn semantic_sustained_duration_interval_and_owned_effects_reject() {
        for (name,fields,effect,message) in [
            ("sustain-zero","delivery \"sustained\" interval-ticks=0\n phases active=10","effect \"damage\" power=10 channel=\"blunt\"","positive interval-ticks and active"),
            ("sustain-instant","delivery \"sustained\" interval-ticks=3","effect \"damage\" power=10 channel=\"blunt\"","positive interval-ticks and active"),
            ("sustain-zone","delivery \"sustained\" interval-ticks=3\n phases active=10","effect \"zone\" state=\"oil\"","cannot own unsupported persistent effect"),
        ] {let fixture=delivery_fixture(name,fields,effect);assert!(fixture.error().contains(message));}
    }
    #[test]
    fn semantic_sustained_owned_status_rejects_persistent_callbacks() {
        for callback in ["every 2 {\n effect \"heal\" amount=1\n}","on \"expired\" {\n effect \"heal\" amount=1\n}","on \"applied\" {\n effect \"heal\" amount=1\n}"] {
            let fixture=Fixture::new(if callback.starts_with("every") {"owned-periodic"}else{"owned-expiry"});
            fixture.append(&format!("status \"callback-state\" {{\n duration 10\n {callback}\n}}\nability \"semantic-delivery\" {{\n intent \"damage\"\n selector \"enemy\"\n delivery \"sustained\" interval-ticks=2\n phases active=10\n effect \"apply-status\" \"callback-state\"\n}}\nfamily \"semantic-delivery\" {{\n ability \"semantic-delivery\"\n}}\n"));
            assert!(fixture.error().contains("sustained apply-status callback-state cannot own periodic or trigger effects"));
        }
    }

    #[test]
    fn semantic_unsupported_source_replacement_rejects_explicitly() {
        for kind in ["regrow","replace-source","regenerate-source"] {
            let fixture=delivery_fixture(kind,"",&format!("effect \"{kind}\""));assert!(fixture.error().contains("source regrowth and replacement are unsupported"));
        }
    }
    #[test]
    fn semantic_contact_scope_requires_actual_target_contact() {
        let fixture=delivery_fixture("contact-outside","","effect \"apply-status\" \"stunned\" scope=\"contact\"");assert!(fixture.error().contains("target body-contact follow-up"));
    }
    #[test]
    fn semantic_contact_scope_impairment_reaches_descendant_sensors() {
        let fixture=Fixture::new("contact-descendants");
        fixture.append("status \"sensor-fog\" {\n duration 10\n impairs \"vision\" share=500\n}\nability \"sensor-fog\" {\n intent \"damage\"\n selector \"enemy\"\n effect \"damage\" local-tags=\"head\" local-tissues=\"brain\" {\n on-contact {\n effect \"apply-status\" \"sensor-fog\" scope=\"contact\"\n }\n }\n}\nfamily \"sensor-fog\" {\n ability \"sensor-fog\"\n}\n");
        compile_battle_unlocked(&fixture.dir).unwrap();
    }

    #[test]
    fn semantic_supported_delivery_and_local_impairment_compile() {
        for (name,fields,effects) in [
            ("supported-shot","delivery \"projectile\" travel-ticks=3","effect \"damage\" power=10 channel=\"blunt\""),
            ("supported-channel","delivery \"sustained\" interval-ticks=3\n phases active=10","effect \"damage\" power=10 channel=\"blunt\" {\n on-contact {\n effect \"apply-status\" \"stunned\" ticks=3 scope=\"contact\"\n }\n}"),
        ] {let fixture=delivery_fixture(name,fields,effects);compile_battle_unlocked(&fixture.dir).unwrap();}
    }
}

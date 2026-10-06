use std::collections::{BTreeMap, BTreeSet};
use a2_base::fixed::mul_div;
use a2_content::Content;
use a2_sim::World;
use serde::{Deserialize, Serialize};
use crate::statistics::{gini_permille, percentile};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Metrics {
    pub values: BTreeMap<String, i64>,
    pub unavailable: Vec<String>,
}

pub fn measure(world: &World, content: &Content) -> Metrics {
    let mut metrics = Metrics::default();
    let values = &mut metrics.values;
    values.insert("players".into(), world.players.len() as i64);
    values.insert("day".into(), i64::from(world.time.day()));
    values.insert("deaths".into(), world.players.iter().filter(|player| !player.is_alive()).count() as i64);
    values.insert("wealth_gini_permille".into(), i64::from(gini_permille(&world.players.iter().map(|player| player.wallet).collect::<Vec<_>>())));
    for definition in &content.chronicle_kinds {values.insert(format!("events.{}",definition.name),0);}
    for definition in &content.careers {values.insert(format!("career.{}",definition.name),0);}
    for definition in &content.locations {values.insert(format!("deaths.zone.{}",definition.name),0);}
    for day in 0..=world.time.day() {values.insert(format!("deaths.day.{day}"),0);}
    for player in &world.players {
        if let Some(career) = &player.mind.career {
            *values.entry(format!("career.{}", world.content.careers[career.index()].name)).or_default() += 1;
        }
    }
    // Who people are: how many came from each life, how many hold each trait, and how many
    // sheets do not cost what they were built from, which is none in a sound world.
    for definition in &content.backgrounds {values.insert(format!("background.{}",definition.name),0);}
    for definition in content.traits.iter().filter(|definition|definition.family!=a2_content::TraitFamily::Temperament) {values.insert(format!("sheet.trait.{}",definition.name),0);}
    let mut mismatched=0i64;
    for player in &world.players {
        *values.entry(format!("background.{}",content.backgrounds[player.sheet.background.index()].name)).or_default()+=1;
        for (kind,_) in &player.sheet.traits {*values.entry(format!("sheet.trait.{}",content.traits[kind.index()].name)).or_default()+=1;}
        mismatched+=i64::from(a2_sim::sheet::cost(content,&player.sheet)!=i32::from(player.sheet.budget));
    }
    values.insert("sheet.budget_mismatch".into(),mismatched);
    // What the living carry at the end: how many hold a weapon of each type.
    for definition in &content.weapon_types {values.insert(format!("weapon_type.{}",definition.name),0);}
    for player in world.players.iter().filter(|player|player.is_alive()) {
        if let Some(kind)=player.weapon.and_then(|weapon|content.items[world.items[weapon.index()].kind.index()].weapon_type) {*values.entry(format!("weapon_type.{}",content.weapon_types[kind.index()].name)).or_default()+=1;}
    }
    // The authored people who are here: how many still live, and each one's life and level.
    let mut cast_alive=0i64;
    for (member,player) in crate::cast::members(world,content) {
        let handle=&content.names[member.handle.index()];
        values.insert(format!("cast.{handle}.alive"),i64::from(player.is_alive()));
        values.insert(format!("cast.{handle}.level"),i64::from(player.body.level));
        cast_alive+=i64::from(player.is_alive());
    }
    values.insert("cast.alive".into(),cast_alive);
    for event in &world.chronicle {
        let name = &content.chronicle_kinds[event.kind.index()].name;
        *values.entry(format!("events.{name}")).or_default() += 1;
        if name == "death" {
            *values.entry(format!("deaths.zone.{}", content.locations[event.location.index()].name)).or_default() += 1;
            *values.entry(format!("deaths.day.{}", event.time.day())).or_default() += 1;
            let source=if content.locations[event.location.index()].kind==a2_content::LocationKind::Boss {"boss"}else{"monster"};
            *values.entry(format!("deaths.cause.{source}.{}",event.value)).or_default()+=1;
        }
        if name == "boss-clear" || name == "boss-cleared" { values.insert("clear_day".into(), i64::from(event.time.day())); }
    }
    let mut player_upgrades=0i64;let mut npc_upgrades=0i64;
    for event in &world.chronicle {if event.value>0 {match content.chronicle_kinds[event.kind.index()].name.as_str(){"upgrade"=>player_upgrades+=1,"npc-upgrade"=>npc_upgrades+=1,_=>{}}}}
    values.insert("upgrades_by_players".into(),player_upgrades);values.insert("upgrades_by_npcs".into(),npc_upgrades);
    making(world,content,values);
    let detected=crate::stories::detect(world,content);
    let party_evidence:BTreeSet<_>=detected.iter().filter(|d|d.pattern=="recurring-party").map(|d|d.evidence.clone()).collect();
    values.insert("recurring_parties".into(),party_evidence.len() as i64);
    values.insert("town_stayers".into(),detected.iter().find(|d|d.pattern=="low-risk-town-stayers").map_or(0,|d|d.actors.len() as i64));
    let friendships:BTreeSet<_>=world.players.iter().flat_map(|player|player.relations.iter().filter(|edge|edge.friend).map(move |edge|if player.id<edge.to {(player.id,edge.to)}else{(edge.to,player.id)})).collect();
    values.insert("friendships".into(),friendships.len() as i64);
    values.insert("failed_boss_attempts".into(),*values.get("events.boss-retreat").unwrap_or(&0));
    if !world.players.is_empty(){values.insert("career_changes_per_player_permille".into(),mul_div(*values.get("events.career-change").unwrap_or(&0),1000,world.players.len() as i64));}
    let hops:Vec<_>=world.propagation.iter().map(|record|u32::from(record.hops)).collect();
    if let Some(value)=percentile(&hops,50){values.insert("propagation_hops_p50".into(),i64::from(value));}
    for item in &content.items {
        if let Some(prices)=world.market.get(item.id.index()).filter(|prices|!prices.is_empty()) {
            let spread=prices.iter().max().expect("nonempty")-prices.iter().min().expect("nonempty");
            values.insert(format!("material_price_spread.{}",item.name),i64::from(spread));
        }
    }
    for location in content.locations.iter().filter(|location|location.hidden) {
        if let Some(fact)=content.facts.iter().find(|fact|fact.name=="location-exists") {
            for day in 0..=world.time.day() {
                let learners:BTreeSet<_>=world.propagation.iter().filter(|record|record.key.kind==fact.id&&record.key.a==u32::from(location.id.0)&&record.value>0&&record.time.day()<=day).map(|record|record.learner).collect();
                if !world.players.is_empty(){values.insert(format!("hidden_knowledge_ever_share.{}.d{day}",location.name),mul_div(learners.len() as i64,1000,world.players.len() as i64));}
            }
        }
    }
    let decisions:i64=world.players.iter().map(|player|i64::from(player.cognition.decisions)).sum();
    let switches:i64=world.players.iter().map(|player|i64::from(player.cognition.voluntary_switches)).sum();
    values.insert("decision_count".into(),decisions);
    let attempts:i64=world.players.iter().map(|player|i64::from(player.cognition.turn_attempts)).sum();
    let rejected:i64=world.players.iter().map(|player|i64::from(player.cognition.rejected_actions)).sum();
    values.insert("turn_attempt_count".into(),attempts);
    values.insert("rejected_action_count".into(),rejected);
    values.insert("rejected_act_count".into(),world.players.iter().map(|player|i64::from(player.cognition.rejected_acts)).sum());
    values.insert("retry_fallback_count".into(),world.players.iter().map(|player|i64::from(player.cognition.retry_fallbacks)).sum());
    if attempts>0 {values.insert("rejected_action_share_permille".into(),mul_div(rejected,1000,attempts));}
    values.insert("voluntary_intention_switches".into(),switches);
    if !world.players.is_empty()&&world.time.0>0 {values.insert("voluntary_switches_per_player_day_milli".into(),mul_div(switches,1_440_000,world.players.len() as i64*i64::from(world.time.0)));}
    let waking:i64=world.players.iter().map(|player|i64::try_from(player.cognition.waking_minutes).expect("waking time fits")).sum();
    let aligned:i64=world.players.iter().map(|player|i64::try_from(player.cognition.career_aligned_minutes).expect("aligned time fits")).sum();
    if waking>0 {values.insert("career_aligned_waking_share_permille".into(),mul_div(aligned,1000,waking));}
    let completed:i64=world.players.iter().map(|player|i64::from(player.cognition.intentions_completed)).sum();
    let durations:i64=world.players.iter().map(|player|i64::try_from(player.cognition.completed_intention_minutes).expect("intention time fits")).sum();
    if completed>0 {values.insert("completed_intention_duration_mean_minutes".into(),mul_div(durations,1,completed));}
    let persistence:Vec<u32>=world.players.iter().flat_map(|player|&player.cognition.days).filter(|day|day.waking_minutes>0)
        .map(|day|u32::try_from(mul_div(i64::from(day.longest_intention_minutes),1000,i64::from(day.waking_minutes))).expect("persistence share fits")).collect();
    if let Some(value)=percentile(&persistence,50){values.insert("daily_intention_persistence_p50_permille".into(),i64::from(value));}
    if !persistence.is_empty(){values.insert("agent_days_above_seventy_percent_persistence_permille".into(),mul_div(persistence.iter().filter(|share|**share>=700).count() as i64,1000,persistence.len() as i64));}
    let mut duration_counts=BTreeMap::new();
    for player in &world.players {for (&duration,&count) in &player.cognition.intention_durations {*duration_counts.entry(duration).or_insert(0u64)+=u64::from(count);}}
    if let Some(duration)=crate::statistics::histogram_median(&duration_counts){values.insert("completed_intention_duration_p50_minutes".into(),i64::from(duration));}
    let mut sequences:BTreeMap<a2_base::ids::PlayerId,Vec<u16>>=BTreeMap::new();
    for event in &world.chronicle {if content.chronicle_kinds[event.kind.index()].name=="intention-change"
        && let Some(player)=event.actors.first() && let Ok(method)=u16::try_from(event.value) {sequences.entry(*player).or_default().push(method);}
    }
    let grams:BTreeSet<[u16;5]>=sequences.values().flat_map(|sequence|sequence.windows(5)).map(|window|window.try_into().expect("five methods")).collect();
    let windows:i64=sequences.values().map(|sequence|sequence.len().saturating_sub(4) as i64).sum();
    values.insert("method_5gram_unique_count".into(),grams.len() as i64);
    if windows>0{values.insert("method_5gram_diversity_permille".into(),mul_div(grams.len() as i64,1000,windows));}
    let beliefs: Vec<u32> = world.players.iter().map(|player| player.beliefs.len() as u32).collect();
    let edges: Vec<u32> = world.players.iter().map(|player| player.relations.len() as u32).collect();
    for (name, counts) in [("beliefs", beliefs), ("edges", edges)] {
        if let Some(value) = percentile(&counts, 50) { values.insert(format!("{name}_p50"), i64::from(value)); }
        if let Some(value) = percentile(&counts, 99) { values.insert(format!("{name}_p99"), i64::from(value)); }
    }
    let chronicle_bytes = postcard::to_allocvec(&world.chronicle).expect("chronicle serializes").len() as i64;
    values.insert("chronicle_bytes".into(), chronicle_bytes);
    if !world.players.is_empty() && world.time.0 > 0 {
        values.insert("chronicle_bytes_per_player_day".into(), mul_div(chronicle_bytes, 1440, world.players.len() as i64 * i64::from(world.time.0)));
    }
    values.insert("snapshot_bytes".into(), world.snapshot().len() as i64);
    for kind in ["exchange","commission","pay","meet","escort","party-invite","friend","raid-signup"] {
        for status in ["created","kept","broken","withdrawn","void","proposed","refused","expired","open"] {values.insert(format!("commitments.{kind}.{status}"),0);}
    }
    for commitment in &world.commitments {
        use a2_protocol::Proposal;
        use a2_sim::state::{CPhase,OStatus};
        let kind=match commitment.proposal {Proposal::Exchange{..}=>"exchange",Proposal::Commission{..}=>"commission",Proposal::Pay{..}=>"pay",Proposal::Meet{..}=>"meet",Proposal::Escort{..}=>"escort",Proposal::PartyInvite=>"party-invite",Proposal::Friend=>"friend",Proposal::RaidSignup{..}=>"raid-signup",Proposal::Lesson{..}=>"lesson",Proposal::Outing{..}=>"outing",Proposal::Spar{..}=>"spar",Proposal::Tenancy{..}=>"tenancy"};
        *values.entry(format!("commitments.{kind}.created")).or_default()+=1;
        let status=match commitment.phase {CPhase::Proposed=>"proposed",CPhase::Refused=>"refused",CPhase::Expired=>"expired",CPhase::Open=>"open",CPhase::Closed=>{
            if commitment.obligations.iter().any(|o|matches!(o.status,OStatus::Broken(_))){"broken"}
            else if commitment.obligations.iter().any(|o|o.status==OStatus::Withdrawn){"withdrawn"}
            else if commitment.obligations.iter().any(|o|o.status==OStatus::Void){"void"}else{"kept"}
        }};
        *values.entry(format!("commitments.{kind}.{status}")).or_default()+=1;
        *values.entry(format!("commitment_phase.{:?}", commitment.phase)).or_default() += 1;
        for obligation in &commitment.obligations {
            *values.entry(format!("obligations.{:?}", obligation.status)).or_default() += 1;
        }
    }
    let mut raid_attended=0i64;let mut raid_due=0i64;
    for commitment in &world.commitments {
        if matches!(commitment.proposal,a2_protocol::Proposal::RaidSignup{..}) {
            for obligation in &commitment.obligations {
                if !matches!(obligation.duty,a2_sim::state::Duty::BePresent){continue;}
                match obligation.status {a2_sim::state::OStatus::Met=>{raid_attended+=1;raid_due+=1;},a2_sim::state::OStatus::Broken(_)=>{raid_due+=1;},_=>{}}
            }
        }
    }
    values.insert("raid_signups_attended".into(),raid_attended);values.insert("raid_signups_due_terminal".into(),raid_due);
    if raid_due>0{values.insert("raid_attendance_rate_permille".into(),mul_div(raid_attended,1000,raid_due));}
    let weapon_pluses: Vec<u32> = world.raids.iter().flat_map(|raid| raid.members.iter())
        .filter_map(|player| world.players[player.index()].weapon)
        .map(|item| u32::from(world.items[item.index()].plus)).collect();
    if let Some(value) = percentile(&weapon_pluses, 50) { values.insert("raider_weapon_plus_p50".into(), i64::from(value)); }
    let mut attempts=0i64;let mut deaths=0i64;
    for (&(difference,group),counts) in &world.combat_metrics.bands {
        let prefix=format!("encounters.band.{difference}.group.{group}");
        values.insert(format!("{prefix}.attempts"),i64::from(counts.attempts));
        values.insert(format!("{prefix}.deaths"),i64::from(counts.deaths));
        if counts.attempts>0 {values.insert(format!("{prefix}.death_rate_permille"),mul_div(i64::from(counts.deaths),1000,i64::from(counts.attempts)));}
        attempts+=i64::from(counts.attempts);deaths+=i64::from(counts.deaths);
    }
    values.insert("normal_encounter_participant_attempts".into(),attempts);
    values.insert("normal_encounter_participant_deaths".into(),deaths);
    if attempts>0 {values.insert("normal_encounter_death_rate_permille".into(),mul_div(deaths,1000,attempts));}
    let mut victories=0i64;
    for (&level,&wins) in &world.combat_metrics.wins_by_level {
        values.insert(format!("victories.starting_level.{level}"),i64::from(wins));victories+=i64::from(wins);
    }
    values.insert("normal_encounter_participant_victories".into(),victories);
    let injuries=&world.combat_metrics.injuries;
    values.insert("injuries.permanent".into(),i64::from(injuries.permanent));
    values.insert("injuries.serious".into(),i64::from(injuries.serious));
    values.insert("injuries.light".into(),i64::from(injuries.light));
    values.insert("encounters.fought".into(),i64::from(world.fight_count));
    values.insert("encounters.kept".into(),world.fights.len() as i64);
    values.insert("encounters.flights".into(),i64::from(world.combat_metrics.flights));
    values.insert("encounters.rescues".into(),i64::from(world.combat_metrics.rescues));
    values.insert("players_carrying_permanent_injury".into(),world.players.iter().filter(|player|player.injuries.iter().any(|injury|injury.permanent)).count() as i64);
    // The craft loop the body feeds: pieces whose last mending was a player smith's or a shop's, and parts made and still worn.
    values.insert("items.mended_by_smith".into(),world.items.iter().filter(|item|item.mended.is_some_and(|mend|mend.by.is_some())).count() as i64);
    values.insert("items.mended_by_shop".into(),world.items.iter().filter(|item|item.mended.is_some_and(|mend|mend.by.is_none())).count() as i64);
    values.insert("players_wearing_made_part".into(),world.players.iter().filter(|player|player.injuries.iter().any(|injury|injury.prosthetic.is_some())).count() as i64);
    values.insert("players_missing_part".into(),world.players.iter().filter(|player|player.injuries.iter().any(|injury|injury.bare_loss())).count() as i64);
    // What the living could do at the end: the sum of their levels, a plain measure of the population's strength.
    values.insert("living_level_sum".into(),world.players.iter().filter(|player|player.is_alive()).map(|player|i64::from(player.body.level)).sum());
    let misinformation=&world.misinformation_metrics;
    values.insert("misinformation_caused_harms".into(),i64::from(misinformation.attributed_harms));
    values.insert("misinformation_injured_episodes".into(),i64::from(misinformation.injured_episodes));
    values.insert("misinformation_harm_attribution_unknown_episodes".into(),i64::from(misinformation.unknown_episodes));
    if misinformation.injured_episodes>0 {
        let known=misinformation.injured_episodes.checked_sub(misinformation.unknown_episodes).expect("unknown injuries are a subset of injured episodes");
        values.insert("misinformation_recorded_context_coverage_permille".into(),mul_div(i64::from(known),1000,i64::from(misinformation.injured_episodes)));
    }
    for name in ["clear_day","propagation_hops_p50","career_aligned_waking_share_permille",
        "completed_intention_duration_p50_minutes","daily_intention_persistence_p50_permille",
        "agent_days_above_seventy_percent_persistence_permille","method_5gram_diversity_permille",
        "raid_attendance_rate_permille","raider_weapon_plus_p50","normal_encounter_death_rate_permille",
        "misinformation_recorded_context_coverage_permille"] {
        if !values.contains_key(name){metrics.unavailable.push(name.into());}
    }
    for item in content.items.iter().filter(|item|item.kind==a2_content::ItemKind::Material) {
        let name=format!("material_price_spread.{}",item.name);
        if !values.contains_key(&name){metrics.unavailable.push(name);}
    }
    metrics
}

/// How many other living people must believe someone follows a craft for them to count as known for it.
const KNOWN_BY:usize=3;

/// Making: what was made, by craft and grade; each rare thing the pack has a recipe for,
/// how many of it were made and by how many hands; what makers sold their plain gear for
/// against a shop; healing draughts made against those bought; and the makers people know of.
fn making(world:&World,content:&Content,values:&mut BTreeMap<String,i64>) {
    use a2_content::{ItemRarity,Made,making::Output};
    use a2_protocol::{Good,Proposal};
    use a2_sim::state::{CPhase,OStatus};
    for (at,craft) in a2_sim::life::crafting::CRAFTS.iter().enumerate() {
        for grade in 0..5 {values.insert(format!("made.{}.grade{}",craft.name(),grade+1),world.players.iter().map(|player|i64::from(player.making.works.made[at][grade])).sum());}
    }
    let (mut kinds,mut made_kinds,mut hands)=(0i64,0i64,BTreeSet::new());
    for recipe in content.recipes.iter().filter(|recipe|recipe.tier>=ItemRarity::Rare) {
        let (Made::Item(kind),Some(Output::Unique(_)))=(recipe.makes,content.output(recipe)) else {continue;};
        let makers:Vec<_>=world.items.iter().filter(|item|item.kind==kind&&item.grade>0).filter_map(|item|item.maker).collect();
        let distinct:BTreeSet<_>=makers.iter().copied().collect();
        let name=&content.items[kind.index()].name;
        values.insert(format!("made.rare.{name}"),makers.len() as i64);values.insert(format!("made.rare.{name}.hands"),distinct.len() as i64);
        kinds+=1;made_kinds+=i64::from(!makers.is_empty());hands.extend(distinct);
    }
    values.insert("made.rare_kinds".into(),made_kinds);values.insert("made.rare_kinds_possible".into(),kinds);values.insert("made.rare_hands".into(),hands.len() as i64);
    values.insert("recipes.first_made".into(),world.first_made.len() as i64);
    // What was sold one thing for col and nothing else, either way round: plain made gear by
    // its maker, against a shop's price for it, and the parts, servings and draughts that changed hands.
    let (mut sales,mut paid,mut shop,mut parts,mut servings,mut draughts)=(0i64,0i64,0i64,0i64,0i64,0i64);
    for commitment in world.commitments.iter().filter(|commitment|commitment.phase==CPhase::Closed&&commitment.obligations.iter().all(|duty|duty.status==OStatus::Met)) {
        let Proposal::Exchange {give,want,..}=&commitment.proposal else {continue;};
        let (good,amount,seller)=match (give.goods.as_slice(),want.goods.as_slice()) {
            ([good],[Good::Col {amount}]) if !matches!(good,Good::Col {..})=>(good,*amount,commitment.created_by),
            ([Good::Col {amount}],[good]) if !matches!(good,Good::Col {..})=>(good,*amount,commitment.recipient),
            _=>continue,
        };
        match good {
            Good::Item {item}=>{
                let piece=&world.items[item.index()];let kind=&content.items[piece.kind.index()];
                // A piece that was ever tempered is worth more than its kind, so only work sold as it was made is set against the shop.
                if piece.grade==0||piece.maker!=Some(seller)||kind.rarity>=ItemRarity::Rare||kind.buy_price==0||!piece.upgrades.is_empty() {continue;}
                sales+=1;paid+=i64::from(amount);shop+=i64::from(kind.buy_price);
            }
            Good::Parts {qty,..}=>parts+=i64::from(*qty),
            Good::Graded {qty,..}=>servings+=i64::from(*qty),
            Good::Items {kind,qty} if content.is_draught(*kind)=>draughts+=i64::from(*qty),
            _=>{}
        }
    }
    values.insert("gear.sold_by_makers".into(),sales);
    if shop>0 {values.insert("gear.maker_price_permille".into(),mul_div(paid,1000,shop));}
    values.insert("wares.parts_sold".into(),parts);values.insert("wares.servings_sold".into(),servings);values.insert("wares.draughts_sold".into(),draughts);
    let draughts_made:i64=world.players.iter().map(|player|i64::from(player.making.works.draughts_made)).sum();
    let draughts_bought:i64=world.players.iter().map(|player|i64::from(player.making.works.draughts_bought)).sum();
    values.insert("draughts.made".into(),draughts_made);values.insert("draughts.bought".into(),draughts_bought);
    if draughts_made+draughts_bought>0 {values.insert("draughts.made_share_permille".into(),mul_div(draughts_made,1000,draughts_made+draughts_bought));}
    // Who is known for a craft: a living maker whom enough other living people believe to follow it.
    let occupation=content.runtime.fact(a2_content::runtime::FactName::PlayerOccupation);
    for career in content.careers.iter().filter(|career|career.slot.is_some_and(|slot|a2_sim::life::crafting::CRAFTS.iter().any(|craft|content.runtime.skill(*craft)==Some(slot)))) {
        let known=world.players.iter().filter(|maker|maker.is_alive()&&maker.mind.career==Some(career.id)).filter(|maker|world.players.iter().filter(|other|other.id!=maker.id&&other.is_alive()
            &&other.beliefs.iter().any(|belief|Some(belief.key.kind)==occupation&&belief.key.a==maker.id.0&&belief.value==i32::from(career.id.0))).count()>=KNOWN_BY).count();
        values.insert(format!("known.{}",career.name),known as i64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{PartyId,PlayerId};
    use a2_protocol::{Action,Turn};
    use a2_sim::state::{Party,PendingDecision};

    fn battle_pack()->&'static a2_battle::BattlePack {
        static PACK:std::sync::OnceLock<a2_battle::BattlePack>=std::sync::OnceLock::new();
        PACK.get_or_init(||a2_cardinal::battle::compile_battle_unlocked(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap().0)
    }
    fn encounter_world(players:u16,lethal:bool)->World {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=players;
        let location=content.locations.iter().find(|location|location.kind==a2_content::LocationKind::Field&&!content.is_retired(location.id)).unwrap().id;
        content.locations[location.index()].encounters_per_hour=if lethal {1}else{2};
        let table=content.locations[location.index()].encounter_table.unwrap();
        content.encounter_tables[table.index()].groups.truncate(1);
        // The lethal meeting is three of them at once; the world's own level is what the bands are counted from.
        let group=&mut content.encounter_tables[table.index()].groups[0];group.count=if lethal {3}else{1};group.weight=1;
        let monster=&mut content.monsters[group.monster.index()];monster.level=if lethal {3}else{1};
        if !lethal {content.tuning.xp_per_level=10;content.tuning.xp_danger=vec![(-255,1000)];}
        let mut world=World::new(&content,battle_pack(),0);world.setup_external(PlayerId(0),0).unwrap();world.queue.clear();
        for player in &mut world.players {player.body.location=location;player.policy.retreat_below=a2_base::Permille::ZERO;player.inventory.remove(&content.population.potion);}
        if players==2 {
            world.parties.push(Party {id:PartyId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],pending_members:vec![],active:true,suspended:false,hunts:0,loot_cursor:0});
            for player in &mut world.players {player.party=Some(PartyId(0));}
            // One goes in all but dead and falls to the first blow; the other leaves at the first scratch, and with that the field.
            world.players[0].body.hp=1;
            world.players[1].body.level=4;world.players[1].body.hp_max=360;world.players[1].body.hp=360;world.players[1].policy.retreat_below=a2_base::Permille::new(990);
        }
        world.pending=Some(PendingDecision {player:PlayerId(0),seq:0,attempt:0});
        assert!(world.submit_external(PlayerId(0),Turn {acts:vec![],action:Action::Hunt {hours:1}}).action_failure.is_none());
        world.advance_until_external();world.validate_invariants().unwrap();world
    }

    #[test]
    fn actual_encounter_attempts_include_a_dead_member_in_the_initial_group() {
        let world=encounter_world(2,true);assert!(!world.players[0].is_alive());assert!(world.players[1].is_alive());
        let measured=measure(&world,&world.content);
        assert_eq!(measured.values["encounters.band.-2.group.2.attempts"],1);
        assert_eq!(measured.values["encounters.band.-2.group.2.deaths"],1);
        assert_eq!(measured.values["encounters.band.-2.group.2.death_rate_permille"],1000);
        assert_eq!(measured.values["encounters.band.1.group.2.attempts"],1);
        assert_eq!(measured.values["encounters.band.1.group.2.deaths"],0);
        assert_eq!(measured.values["normal_encounter_participant_attempts"],2);
        assert_eq!(measured.values["normal_encounter_death_rate_permille"],500);
    }

    #[test]
    fn actual_victories_use_starting_levels_before_encounter_xp() {
        let world=encounter_world(1,false);assert_eq!(world.players[0].body.level,3);
        let measured=measure(&world,&world.content);
        assert_eq!(measured.values["victories.starting_level.1"],1);
        assert_eq!(measured.values["victories.starting_level.2"],1);
        assert!(!measured.values.contains_key("victories.starting_level.3"));
        assert_eq!(measured.values["normal_encounter_participant_attempts"],2);
        assert_eq!(measured.values["normal_encounter_participant_victories"],2);
        assert_eq!(measured.values["normal_encounter_death_rate_permille"],0);
        assert_eq!(measured.values["misinformation_caused_harms"],0);
        assert_eq!(measured.values["misinformation_injured_episodes"],1);
        assert_eq!(measured.values["misinformation_harm_attribution_unknown_episodes"],1);
        assert_eq!(measured.values["misinformation_recorded_context_coverage_permille"],0);
        let empty_content=Content::empty("no encounters");let empty=measure(&World::new(&empty_content,&a2_battle::BattlePack::default(),0),&empty_content);
        assert_eq!(empty.values["normal_encounter_participant_attempts"],0);
        assert!(!empty.values.contains_key("normal_encounter_death_rate_permille"));
        assert!(empty.unavailable.iter().any(|name|name=="normal_encounter_death_rate_permille"));
        assert_eq!(empty.values["misinformation_injured_episodes"],0);
        assert!(!empty.values.contains_key("misinformation_recorded_context_coverage_permille"));
        assert!(empty.unavailable.iter().any(|name|name=="misinformation_recorded_context_coverage_permille"));
    }

    #[test]
    fn injured_external_party_members_are_unclassified_without_recorded_belief_use() {
        let world=encounter_world(2,true);
        let measured=measure(&world,&world.content);
        assert_eq!(measured.values["misinformation_injured_episodes"],2);
        assert_eq!(measured.values["misinformation_caused_harms"],0);
        assert_eq!(measured.values["misinformation_harm_attribution_unknown_episodes"],2);
        assert_eq!(measured.values["misinformation_recorded_context_coverage_permille"],0);
        assert!(!measured.unavailable.iter().any(|name|name=="misinformation_caused_harms"));
        let restored=World::restore(&world.content,battle_pack(),&world.snapshot()).unwrap();
        assert_eq!(measure(&restored,&restored.content).values,measured.values);
    }

    #[test]
    fn recorded_context_coverage_includes_known_context_without_attributed_harm() {
        let content=Content::empty("coverage");let mut world=World::new(&content,&a2_battle::BattlePack::default(),0);
        world.misinformation_metrics=a2_sim::state::MisinformationMetrics {injured_episodes:3,attributed_harms:1,unknown_episodes:1};
        let measured=measure(&world,&content);
        assert_eq!(measured.values["misinformation_caused_harms"],1);
        assert_eq!(measured.values["misinformation_recorded_context_coverage_permille"],666);
    }
}

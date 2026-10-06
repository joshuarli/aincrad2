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
    leisure(world,content,values);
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

/// Nerve and leisure. Who has a pastime they return to, among the living; how much of
/// their days people with one began shaken, against people without; which pastime each
/// person favours and how many different sets of pastimes are returned to; who holds a
/// way of life; and in how many life stories one is told.
fn leisure(world:&World,content:&Content,values:&mut BTreeMap<String,i64>) {
    if content.pastimes.is_empty() {return;}
    for pastime in &content.pastimes {values.insert(format!("leisure.favourite.{}",pastime.name),0);values.insert(format!("leisure.returned_to.{}",pastime.name),0);}
    for rule in &content.lifestyles {values.insert(format!("leisure.lifestyle.{}",content.traits[rule.earns.index()].name),0);}
    let (mut living,mut returning,mut holders)=(0i64,0i64,0i64);
    // Days begun and days begun shaken, for those with a pastime they return to and those without.
    let mut days=[(0i64,0i64);2];
    let mut routines=BTreeSet::new();
    for player in &world.players {
        let returns=player.leisure.returns_to(content);
        let group=&mut days[usize::from(returns.is_empty())];
        group.0+=i64::from(player.leisure.days);group.1+=i64::from(player.leisure.shaken_days);
        for (kind,_) in &player.leisure.lifestyle {*values.entry(format!("leisure.lifestyle.{}",content.traits[kind.index()].name)).or_default()+=1;}
        if !player.is_alive() {continue;}
        living+=1;returning+=i64::from(!returns.is_empty());holders+=i64::from(!player.leisure.lifestyle.is_empty());
        for (pastime,..) in &returns {*values.entry(format!("leisure.returned_to.{}",content.pastimes[pastime.index()].name)).or_default()+=1;}
        if let Some((favourite,..))=player.leisure.favourite(content) {*values.entry(format!("leisure.favourite.{}",content.pastimes[favourite.index()].name)).or_default()+=1;}
        if !returns.is_empty() {routines.insert(returns.iter().map(|entry|entry.0).collect::<Vec<_>>());}
    }
    values.insert("leisure.returning".into(),returning);
    values.insert("leisure.distinct_routines".into(),routines.len() as i64);
    if living>0 {
        values.insert("leisure.returning_share_permille".into(),mul_div(returning,1000,living));
        values.insert("leisure.lifestyle_holders_share_permille".into(),mul_div(holders,1000,living));
    }
    if returning>0 {
        let most=content.pastimes.iter().map(|pastime|values[&format!("leisure.favourite.{}",pastime.name)]).max().unwrap_or(0);
        values.insert("leisure.top_favourite_share_permille".into(),mul_div(most,1000,returning));
    }
    for (name,(begun,shaken)) in [("with_pastime",days[0]),("without_pastime",days[1])] {
        values.insert(format!("leisure.days_begun.{name}"),begun);
        if begun>0 {values.insert(format!("leisure.shaken_days_share_permille.{name}"),mul_div(shaken,1000,begun));}
    }
    let stress:Vec<u32>=world.players.iter().filter(|player|player.is_alive()).map(|player|u32::from(player.stress)).collect();
    if let Some(value)=percentile(&stress,50) {values.insert("leisure.stress_p50".into(),i64::from(value));}
    // A life story tells of a way of life when one of its lines rests on its being earned.
    let earned=content.chronicle_kinds.iter().find(|kind|kind.name=="lifestyle-earned").map(|kind|kind.id);
    let lives=crate::biography::BiographyIndex::new(world,content,&crate::history::significance_scores(world,content));
    let (mut told,mut told_of)=(0i64,0i64);
    for player in &world.players {
        let lines=lives.lines(player.id);
        if lines.is_empty() {continue;}
        told+=1;
        told_of+=i64::from(lines.iter().flat_map(|line|&line.evidence).any(|event|Some(world.chronicle[event.index()].kind)==earned));
    }
    if told>0 {values.insert("leisure.biographies_with_lifestyle_permille".into(),mul_div(told_of,1000,told));}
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
    fn leisure_is_measured_by_who_returns_to_a_pastime_and_what_it_did_for_them() {
        use a2_sim::life::Earning;
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=5;
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),0);world.queue.clear();
        let rule=|name:&str|u8::try_from(content.lifestyles.iter().position(|rule|content.traits[rule.earns.index()].name==name).unwrap()).unwrap();
        let had=|name:&str,days:u8|Earning {rule:rule(name),days,count:u16::from(days),last_day:0};
        let returns=content.leisure.returns_days;
        // Two go back to the bath, one of them to the tavern more; one fishes; one has only tried things; one is dead.
        let mut routines=vec![vec![had("bath-regular",returns)],vec![had("bath-regular",returns),had("tavern-regular",returns+1)],vec![had("angler",returns+2)],vec![had("bath-regular",returns-1),had("dice-regular",1)],vec![had("angler",returns)]];
        for (player,earning) in world.players.iter_mut().zip(&mut routines) {earning.sort_by_key(|entry|entry.rule);player.leisure.earning=earning.clone();player.leisure.days=10;}
        for (at,shaken) in [1,0,2,5,0].into_iter().enumerate() {world.players[at].leisure.shaken_days=shaken;}
        world.players[4].life=a2_sim::state::Life::Dead {at:world.time,event:a2_base::ids::EventId(0)};world.players[4].body.hp=0;
        let scarred=content.traits.iter().find(|def|def.name=="scarred").unwrap().id;
        world.players[3].leisure.lifestyle=vec![(scarred,1)];
        let values=measure(&world,&content).values;
        let read=|name:&str|values.get(name).copied();
        assert_eq!([read("leisure.returning"),read("leisure.returning_share_permille"),read("leisure.distinct_routines"),read("leisure.top_favourite_share_permille")],[Some(3),Some(750),Some(3),Some(333)]);
        assert_eq!([read("leisure.favourite.bath"),read("leisure.favourite.evening-drinking"),read("leisure.favourite.fishing"),read("leisure.returned_to.bath"),read("leisure.favourite.dice")],[Some(1),Some(1),Some(1),Some(2),Some(0)]);
        // The dead count toward how days were begun: 3 shaken days of 40 for those who went back to something, 5 of 10 for the one who did not.
        assert_eq!([read("leisure.shaken_days_share_permille.with_pastime"),read("leisure.shaken_days_share_permille.without_pastime")],[Some(75),Some(500)]);
        assert_eq!([read("leisure.lifestyle.scarred"),read("leisure.lifestyle.angler"),read("leisure.lifestyle_holders_share_permille")],[Some(1),Some(0),Some(250)]);
        let bare=Content::empty("no leisure");
        assert!(measure(&World::new(&bare,&a2_battle::BattlePack::default(),0),&bare).values.keys().all(|name|!name.starts_with("leisure.")),"a pack with no pastimes measures none of it");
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

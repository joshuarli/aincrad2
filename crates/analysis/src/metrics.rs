use std::collections::{BTreeMap, BTreeSet};
use a2_base::fixed::{mul_div,mul_div_wide};
use a2_base::ids::PlayerId;
use a2_content::{Content, LocationKind};
use a2_content::runtime::TraitName;
use a2_sim::World;
use serde::{Deserialize, Serialize};
use crate::statistics::{gini_permille, percentile};
use crate::stories::Recognised;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Metrics {
    pub values: BTreeMap<String, i64>,
    pub unavailable: Vec<String>,
}

/// A world's metrics with no story program read over it: nothing is recognised.
pub fn measure(world: &World, content: &Content) -> Metrics { measure_recognised(world, content, &Recognised::default()) }

/// The low-risk town-stayers result is a population statistic, not an event pattern.
pub fn low_risk_town_stayers(world:&World,content:&Content)->Vec<PlayerId> {
    let Some(mut stayers)=TownStayers::new(world,content) else {return Vec::new();};
    for event in world.chronicle.held(..) {stayers.observe(&event,content);}
    stayers.finish(world,content)
}

struct TownStayers {
    field:a2_base::ids::LocationId,
    left_town:Vec<bool>,
}

struct EarnedEvidence {
    reconstructed_len:Option<usize>,
    earned:Option<a2_base::ids::ChronicleKindId>,
    positions:Option<Vec<Option<bool>>>,
}

impl EarnedEvidence {
    fn new(world:&World,content:&Content)->Self {
        let earned=content.chronicle_kinds.iter().find(|kind|kind.name=="lifestyle-earned").map(|kind|kind.id);
        let eligible=!content.pastimes.is_empty()&&world.chronicle.resident()==world.chronicle.len()-world.chronicle.first_recent();
        Self {earned,positions:eligible.then(||Vec::with_capacity(world.chronicle.len())),reconstructed_len:None}
    }

    fn reconstruct(&mut self,len:usize) {
        self.reconstructed_len=Some(len);
        self.positions=Some(Vec::with_capacity(len));
    }

    fn observe(&mut self,position:usize,event:&a2_sim::ChronicleEvent) {
        if self.reconstructed_len.is_none()&&event.id.index()!=position {self.positions=None;}
        if let Some(positions)=&mut self.positions {positions.push(Some(Some(event.kind)==self.earned));}
    }

    fn finish(mut self,world:&World)->Vec<Option<bool>> {
        if let Some(len)=self.reconstructed_len {
            let positions=self.positions.expect("reconstructed evidence is collected");
            assert_eq!(positions.len(),len,"reconstructed evidence matches the preconstructed view");
            return positions;
        }
        if self.positions.as_ref().is_some_and(|positions|positions.len()!=world.chronicle.len()) {self.positions=None;}
        self.positions.unwrap_or_else(|| {
            let mut reader=world.chronicle.reader();
            (0..world.chronicle.len()).map(|position|reader.get(position).map(|event|Some(event.kind)==self.earned)).collect()
        })
    }
}

impl TownStayers {
    fn new(world:&World,content:&Content)->Option<Self> {
        let field=content.locations.iter().filter(|location|location.kind==LocationKind::Field&&!content.is_retired(location.id))
            .min_by_key(|location|(location.level_min,location.id))?.id;
        Some(Self {field,left_town:vec![false;world.players.len()]})
    }

    fn observe(&mut self,event:&a2_sim::ChronicleEvent,content:&Content) {
        if event.time.day()>3&&!content.locations[event.location.index()].safe&&event.location!=self.field {
            for actor in &event.actors {self.left_town[actor.index()]=true;}
        }
    }

    fn finish(self,world:&World,content:&Content)->Vec<PlayerId> {
        let stayers:Vec<_>=world.players.iter().filter(|player|{
            let survived_day_three=match player.life {
                a2_sim::state::Life::Alive=>world.time.day()>3,
                a2_sim::state::Life::Dead {at,..}=>at.day()>3,
            };
            survived_day_three&&(content.locations[player.body.location.index()].safe||player.body.location==self.field)
                &&!self.left_town[player.id.index()]
        }).map(|player|player.id).collect();
        if stayers.len()<5 {return Vec::new();}
        let Some(boldness)=content.runtime.trait_kind(TraitName::Boldness) else {return Vec::new();};
        let risk=|player:PlayerId|u64::from(world.players[player.index()].traits[&boldness].get());
        let group_sum:u64=stayers.iter().copied().map(risk).sum();
        let population_sum:u64=world.players.iter().map(|player|risk(player.id)).sum();
        if group_sum*(world.players.len() as u64)<population_sum*(stayers.len() as u64) {stayers} else {Vec::new()}
    }
}

// Whole-population progression and present residents answer different questions:
// a cleared frontier does not imply everyone has moved up with it.
fn living_levels(world:&World,content:&Content,values:&mut BTreeMap<String,i64>) {
    let mut measure=|prefix:&str,levels:Vec<u32>| {
        let count=i64::try_from(levels.len()).expect("population fits");
        values.insert(format!("{prefix}.count"),count);
        if count==0 {return;}
        let sum=levels.iter().map(|level|i64::from(*level)).sum();
        values.insert(format!("{prefix}.mean_permille"),mul_div(sum,1000,count));
        values.insert(format!("{prefix}.median"),crate::statistics::median(&levels.iter().map(|level|i64::from(*level)).collect::<Vec<_>>()).expect("population is nonempty"));
        for (name,percent) in [("p90",90),("max",100)] {
            values.insert(format!("{prefix}.{name}"),i64::from(percentile(&levels,percent).expect("population is nonempty")));
        }
    };
    measure("living.level",world.players.iter().filter(|player|player.is_alive()).map(|player|u32::from(player.body.level)).collect());
    for floor in &content.floors {
        measure(&format!("floor.{}.living.level",floor.number),world.players.iter().filter(|player|player.is_alive()&&content.runtime.floor_of(player.body.location)==floor.number).map(|player|u32::from(player.body.level)).collect());
    }
    values.insert("floors.unlocked".into(),i64::try_from(world.floors.iter().filter(|floor|floor.opened.is_some()).count()).expect("floor count fits"));
}

/// A world's metrics, with what a story program recognised in it counted and told.

pub fn measure_recognised(world:&World,content:&Content,recognised:&Recognised)->Metrics {measure_recognised_using(world,content,recognised,true)}

fn measure_recognised_using(world:&World,content:&Content,recognised:&Recognised,use_held:bool)->Metrics {
    measure_recognised_impl(world,content,recognised,use_held,None,#[cfg(test)] false,#[cfg(test)] false,None)
}

#[cfg(test)]
fn measure_recognised_with_unsealed_evidence(world:&World,content:&Content,recognised:&Recognised,view:a2_model::chronicle::UnsealedChronicleView<'_>)->Metrics {
    let reconstructed=match view {a2_model::chronicle::UnsealedChronicleView::Reconstructed(view)=>Some(view.len()),a2_model::chronicle::UnsealedChronicleView::Resident(_)=>None};
    measure_recognised_impl(world,content,recognised,true,reconstructed,#[cfg(test)] false,#[cfg(test)] false,None)
}

/// Measures a batch using the world bound to its preconstructed view. The view is held's own sequence for a sealed log;
/// every other log keeps its own traversal, so those measure through the log's held walk, exactly as measuring the world alone does.
pub fn measure_batch(batch:&a2_sim::world::BatchChronicle<'_>,recognised:&Recognised)->Metrics {
    let world=batch.world();
    let reconstructed=batch.reconstructed().then(||batch.view().len());
    let view=batch.reconstructed().then(||batch.view());
    measure_recognised_impl(world,&world.content,recognised,true,reconstructed,#[cfg(test)] false,#[cfg(test)] false,view)
}

fn measure_recognised_impl(world:&World,content:&Content,recognised:&Recognised,use_held:bool,post_unseal:Option<usize>,#[cfg(test)] separate_passes:bool,#[cfg(test)] separate_clears:bool,view:Option<&a2_model::chronicle::ChronicleViewCell<'_>>)->Metrics {
    let mut metrics = Metrics::default();
    let values = &mut metrics.values;
    let propagation=PropagationMetrics::read(world,content);
    #[cfg(test)]
    if separate_passes {values.extend(crate::social_psychology::measure(world,content));}
    let mut social=crate::social_psychology::Accumulator::new();
    let mut event_counts=vec![0usize;content.chronicle_kinds.len()];
    let mut inspirations=vec![0usize;a2_content::Inspiration::ALL.len()];
    let mut voluntary_departures=0u64;
    let mut breaches=BTreeMap::new();let mut accusations=Vec::new();
    let mut married=vec![false;world.players.len()];let mut remarriages=0i64;
    let mut travel=vec![0u32;world.players.len()];let mut moments=vec![0u32;world.players.len()];
    let mut player_upgrades=0i64;let mut npc_upgrades=0i64;
    let mut taken_dwellings=BTreeSet::new();let mut named_counts=BTreeMap::new();
    let mut roster_counts=vec![0u16;world.groups.len()];let mut three_by_twenty=vec![false;world.groups.len()];let mut outlasted=0u32;
    let mut event_details=BTreeMap::new();
    let mut sequences:Vec<Vec<u16>>=vec![Vec::new();world.players.len()];
    let mut keys_taken=BTreeMap::new();let (mut keys_total,mut keys_order,mut found_again)=(0i64,0i64,0i64);
    let mut nerve_events=NerveEvents::new(world,content);
    let mut town_stayers=TownStayers::new(world,content);
    let mut significance=(!content.pastimes.is_empty()).then(||crate::history::SignificanceScores::new(world,content));
    let mut earned_evidence=EarnedEvidence::new(world,content);
    if let Some(view)=post_unseal {if !content.pastimes.is_empty() {earned_evidence.reconstruct(view);}}
    #[cfg(test)]
    let mut observed_clears=if separate_clears {None} else {crate::floors::ClearCollector::new(content)};
    #[cfg(not(test))]
    let mut observed_clears=crate::floors::ClearCollector::new(content);
    if !use_held {earned_evidence.positions=None;}
    let count_impressions=!content.impressions.is_empty()&&world.players.iter().any(|player|player.is_alive());
    crate::walk::for_each_event(world,view,|position,event|{
        #[cfg(test)]
        if !separate_passes {social.observe(&event,content);}
        #[cfg(not(test))]
        social.observe(&event,content);
        earned_evidence.observe(position,&event);
        if let Some(scores)=&mut significance {scores.observe(&event,content);}
        if let Some(stayers)=&mut town_stayers {stayers.observe(&event,content);}
        event_counts[event.kind.index()]+=1;
        let name=content.chronicle_kinds[event.kind.index()].name.as_str();
        if matches!(name,"moment-found"|"moment-echo") {
            let flavour=content.moments[usize::try_from(event.value).expect("moment id is nonnegative")].flavour;
            let at=a2_content::Inspiration::ALL.iter().position(|known|*known==flavour).expect("moment inspiration is known");
            inspirations[at]+=1;
        }
        if content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::GroupLeft)&&event.second.is_some_and(|reason|(0..=3).contains(&reason)) {voluntary_departures+=1;}
        match name {
            "affair-accused"=>accusations.push((event.id.index(),(event.actors.get(1).copied(),event.actors.get(2).copied()))),
            "fidelity-breached"=>{breaches.entry((event.actors.first().copied(),event.actors.get(1).copied())).or_insert(position);},
            _=>{},
        }
        match name {
            "wedding"=>{if event.actors.iter().any(|actor|married[actor.index()]) {remarriages+=1;}for actor in &event.actors {married[actor.index()]=true;}},
            "travel-arrived"=>for actor in &event.actors {travel[actor.index()]+=1;},
            "moment-found"|"moment-echo"=>if let Some(actor)=event.actors.first() {moments[actor.index()]+=1;},
            "upgrade" if event.value>0=>player_upgrades+=1,
            "npc-upgrade" if event.value>0=>npc_upgrades+=1,
            "home-taken"|"household-formed"=>{taken_dwellings.insert(event.value);},
            _=>{},
        }
        use a2_content::runtime::ChronicleName as N;
        let kind=content.runtime.chronicle_name(event.kind);
        if matches!(kind,Some(N::BandFounded|N::GroupJoined|N::GroupLeft)) {
            let group=usize::try_from(event.value).expect("group receipt is nonnegative");
            match kind {
                Some(N::BandFounded)=>roster_counts[group]=1,
                Some(N::GroupJoined)=>{roster_counts[group]+=1;if event.time.day()<=20&&roster_counts[group]>=3 {three_by_twenty[group]=true;}},
                Some(N::GroupLeft)=>{roster_counts[group]-=1;if event.second==Some(a2_protocol::GroupLeaveReason::Death as i32)&&roster_counts[group]>0 {outlasted+=1;}},
                _=>unreachable!("filtered group roster receipt"),
            }
        }
        if name=="death" {
            *event_details.entry(format!("deaths.zone.{}",content.locations[event.location.index()].name)).or_insert(0i64)+=1;
            *event_details.entry(format!("deaths.day.{}",event.time.day())).or_insert(0)+=1;
            match crate::medicine::death_cause(content,event.value) {
                Some(cause)=>*event_details.entry(format!("deaths.cause.{cause}")).or_insert(0)+=1,
                None=>{let source=if content.locations[event.location.index()].kind==a2_content::LocationKind::Boss {"boss"}else{"monster"};
                    *event_details.entry(format!("deaths.cause.{source}.{}",event.value)).or_insert(0)+=1;}
            }
        }
        if name=="boss-retreat" && let Some(floor)=u16::try_from(event.value).ok().and_then(|boss|crate::floors::of_boss(content,a2_base::ids::BossId(boss))) {
            *event_details.entry(format!("failed_boss_attempts.floor{}",floor.number)).or_insert(0)+=1;
        }
        if name=="intention-change" && let Some(player)=event.actors.first() && let Ok(method)=u16::try_from(event.value) {sequences[player.index()].push(method);}
        let event_kind=Some(event.kind);
        if event_kind==content.runtime.chronicle(N::KeyTaken) {keys_total+=1;keys_order+=i64::from(event.commitment.is_some());*keys_taken.entry(event.value).or_insert(0i64)+=1;}
        if event_kind==content.runtime.chronicle(N::BookFound)&&event.value==1 {found_again+=1;}
        nerve_events.observe(&event,content,kind);
        if count_impressions {
            let named:BTreeSet<_>=event.reasons.iter().filter_map(|reason|match reason.reference {a2_protocol::ReasonRef::Impression {impression,..}=>Some(impression),_=>None}).collect();
            for impression in named {*named_counts.entry(impression).or_insert(0i64)+=1;}
        }
        if let Some(collector)=&mut observed_clears {collector.observe(&event);}
    });
    #[cfg(test)]
    if !separate_passes {values.extend(social.finish(world));}
    #[cfg(not(test))]
    values.extend(social.finish(world));
    let count_name=|name:&str|content.chronicle_kinds.iter().filter(|kind|kind.name==name).map(|kind|event_counts[kind.id.index()]).sum::<usize>();
    let count_kind=|name:a2_content::runtime::ChronicleName|content.runtime.chronicle(name).map_or(0,|kind|event_counts[kind.index()] as u64);
    for (key,name) in [
        ("dates","date-kept"),("marriages","wedding"),("intimacy","intimacy-shared"),
        ("fidelity_breaches","fidelity-breached"),("discoveries","affair-discovered"),
        ("accusations","affair-accused"),("denials","affair-denied"),("confessions","affair-confessed"),
        ("reconciliations","reconciled"),("care","spouse-cared"),("separations","separated"),
        ("widowhood","widowed"),("interruptions","relationship-interrupted"),
    ] {
        let count=count_name(name);
        values.insert(format!("relationships.{key}"),i64::try_from(count).expect("relationship receipts fit"));
    }
    let false_accusations=accusations.into_iter().filter(|(id,key)|breaches.get(key).is_none_or(|position|position>=id)).count();
    values.insert("relationships.false_accusations".into(),i64::try_from(false_accusations).expect("accusations fit"));
    values.insert("relationships.remarriages".into(),remarriages);

    values.extend(crate::countryside::metrics(world));
    values.insert("whimsy.cooking_bouts".into(),i64::from(world.work.cooking));
    values.insert("whimsy.fishing_bouts".into(),i64::from(world.work.fishing));
    values.insert("whimsy.kept_work_bouts".into(),world.work.records.len() as i64);
    values.extend(game_metrics(world));
    for (key,name) in [("moments_found","moment-found"),("moment_echoes","moment-echo"),("moments_shared","moment-shared"),("names_given","moment-named"),("keepsakes_given","keepsake-given"),("ways_earned","way-earned"),("picnics","picnic"),("picnics_spoiled","picnic-spoiled"),("gifts_welcomed","gift-welcomed"),("gifts_slighted","gift-slighted")] {
        values.insert(format!("whimsy.{key}"),i64::try_from(count_name(name)).expect("event count fits"));
    }
    for (flavour,count) in a2_content::Inspiration::ALL.iter().zip(inspirations) {
        values.insert(format!("whimsy.inspired_{}",flavour.name()),i64::try_from(count).expect("inspirations fit"));
    }
    values.insert("whimsy.moment_place_told".into(),i64::try_from(propagation.moment_told).expect("tellings fit"));
    let tenth=usize::try_from(a2_base::fixed::ceil_div(i64::try_from(world.players.len()).expect("population fits"),10)).expect("tenth fits");
    for (name,wandering) in [("wanderers",true),("stayers",false)] {
        let mut people:Vec<_>=world.players.iter().map(|player|player.id).collect();
        people.sort_by_key(|id|(if wandering {u32::MAX-travel[id.index()]}else{travel[id.index()]},*id));
        let found:i64=people.iter().take(tenth).map(|id|i64::from(moments[id.index()])).sum();
        let lived:i64=people.iter().take(tenth).map(|id|i64::from(match world.players[id.index()].life {a2_sim::Life::Alive=>world.time.0,a2_sim::Life::Dead {at,..}=>at.0})).sum();
        let key=format!("whimsy.{name}_moments_per_week_permille");
        if lived>0 {values.insert(key,mul_div(found*1000,7*i64::from(a2_base::time::MINUTES_PER_DAY),lived));}else{metrics.unavailable.push(key);}
    }
    values.insert("whimsy.journal_firsts".into(),i64::try_from(world.players.iter().map(|player|player.whimsy.journal.len()).sum::<usize>()).expect("firsts fit"));
    let groups=&world.groups;
    values.insert("groups.three_by_day20".into(),i64::try_from(three_by_twenty.iter().filter(|&&formed|formed).count()).expect("group count fits"));
    values.insert("groups.outlasted_death".into(),i64::from(outlasted));
    for (name,count) in [
        ("groups.founded",groups.len() as u64),
        ("groups.active",groups.iter().filter(|group|group.dissolved.is_none()).count() as u64),
        ("groups.members",world.players.iter().filter(|player|player.group.is_some()).count() as u64),
        ("groups.purse_col",groups.iter().map(|group|u64::from(group.purse)).sum()),
        ("groups.dues_paid",count_kind(a2_content::runtime::ChronicleName::GroupDues)),
        ("groups.dues_broken",count_kind(a2_content::runtime::ChronicleName::GroupDuesBroken)),
        ("groups.voluntary_departures",voluntary_departures),
        ("groups.departures",count_kind(a2_content::runtime::ChronicleName::GroupLeft)),
    ] {values.insert(name.into(),i64::try_from(count).expect("group count fits metrics"));}
    values.insert("funnel.schema_version".into(),i64::from(a2_sim::instrumentation::SCHEMA_VERSION));
    values.insert("funnel.boss_count".into(),i64::try_from(content.bosses.len()).expect("boss count fits metrics"));
    for stage in a2_sim::instrumentation::Stage::ALL {
        let counts=world.tallies.count(stage);
        values.insert(format!("funnel.{}.attempts",stage.name()),i64::try_from(counts.attempts).expect("gate attempts fit metrics"));
        values.insert(format!("funnel.{}.passed",stage.name()),i64::try_from(counts.passed).expect("gate passes fit metrics"));
        if counts.attempts>0 {values.insert(format!("funnel.{}.rate_permille",stage.name()),mul_div_wide(i64::try_from(counts.passed).expect("gate passes fit"),1000,i64::try_from(counts.attempts).expect("gate attempts fit")));}else{metrics.unavailable.push(format!("funnel.{}.rate_permille",stage.name()));}
        for (reason,count) in counts.reasons {values.insert(format!("funnel.{}.refused.{}",stage.name(),reason.name()),i64::try_from(count).expect("gate refusals fit metrics"));}
        for boss in &content.bosses {
            let counts=world.tallies.boss(boss.id,stage);
            if counts.attempts==0 {continue;}
            let prefix=format!("funnel.boss{}.{}",boss.id.0,stage.name());
            values.insert(format!("{prefix}.attempts"),i64::try_from(counts.attempts).expect("boss attempts fit metrics"));
            values.insert(format!("{prefix}.passed"),i64::try_from(counts.passed).expect("boss passes fit metrics"));
            values.insert(format!("{prefix}.rate_permille"),mul_div_wide(i64::try_from(counts.passed).expect("boss passes fit"),1000,i64::try_from(counts.attempts).expect("boss attempts fit")));
            for (reason,count) in counts.reasons {values.insert(format!("{prefix}.refused.{}",reason.name()),i64::try_from(count).expect("boss refusal count fits"));}
        }
    }
    for boss in &content.bosses {
        let called=world.tallies.boss(boss.id,a2_sim::instrumentation::Stage::BossCalled).passed;
        let formed=world.tallies.boss(boss.id,a2_sim::instrumentation::Stage::BossMuster).passed;
        if called>0 {values.insert(format!("funnel.boss{}.formed_per_called_permille",boss.id.0),mul_div_wide(i64::try_from(formed).expect("formed raids fit"),1000,i64::try_from(called).expect("calls fit")));}else{metrics.unavailable.push(format!("funnel.boss{}.formed_per_called_permille",boss.id.0));}
    }
    let mut held_items=world.items.iter().filter(|item|item.owner!=a2_sim::ItemOwner::Destroyed).count() as u64;
    for player in &world.players {held_items+=player.inventory.values().map(|quantity|u64::from(*quantity)).sum::<u64>()+player.larder.pantry.iter().map(|held|u64::from(held.qty)).sum::<u64>();}
    for dwelling in &world.dwellings {
        for good in dwelling.store.iter().map(|lot|&lot.good).chain(dwelling.sale.iter().map(|lot|&lot.good)) {
            held_items+=match good {a2_protocol::Good::Items {qty,..}|a2_protocol::Good::Graded {qty,..}=>u64::from(*qty),_=>0};
        }
    }
    values.insert("funnel.items.held_units".into(),i64::try_from(held_items).expect("held items fit metrics"));
    values.insert("instrumentation.state_bytes".into(),i64::try_from(world.instrumentation_state_bytes()).expect("instrumentation bytes fit metrics"));
    values.insert("ledger.state_bytes".into(),i64::try_from(world.ledger.state_bytes()).expect("ledger bytes fit metrics"));
    ledger_metrics(world,values);
    let deeds=content.runtime.fact(a2_content::runtime::FactName::Deed);
    let luck=content.runtime.fact(a2_content::runtime::FactName::Luck);
    values.insert("renown.deed_holders".into(),world.players.iter().filter(|person|person.is_alive()&&person.beliefs.iter().any(|belief|Some(belief.key.kind)==deeds)).count() as i64);
    values.insert("renown.luck_holders".into(),world.players.iter().filter(|person|person.is_alive()&&person.beliefs.iter().any(|belief|Some(belief.key.kind)==luck)).count() as i64);
    values.insert("renown.max_fame".into(),world.players.iter().map(|person|i64::try_from(world.fame(person.id)).expect("fame fits a metric")).max().unwrap_or(0));
    values.insert("renown.karma_min".into(),world.players.iter().map(|person|i64::from(person.renown.karma)).min().unwrap_or(0));
    values.insert("renown.karma_max".into(),world.players.iter().map(|person|i64::from(person.renown.karma)).max().unwrap_or(0));
    values.insert("renown.posted_boards".into(),world.registries.len() as i64);
    let mut karma:Vec<_>=world.players.iter().map(|person|(person.renown.karma,person.id)).collect();karma.sort();
    let ceiling=content.chance_rules.iter().filter(|row|row.kind!=a2_content::DrawKind::FortuneKind).map(|row|row.lean).max().unwrap_or(0);
    let tenth=usize::try_from(mul_div(karma.len() as i64,1,10)).expect("population tenth fits").max(1);
    for (name,people) in [("cruellest",karma.iter().take(tenth).collect::<Vec<_>>()),("kindest",karma.iter().rev().take(tenth).collect::<Vec<_>>())] {
        let sum: i64=people.iter().map(|(karma,_)|mul_div(i64::from(*karma),i64::from(ceiling),i64::from(content.renown.karma_limit.max(1)))).sum();
        if !people.is_empty() {values.insert(format!("renown.{name}_mean_lean"),mul_div(sum,1,people.len() as i64));}
    }
    values.insert("players".into(), world.players.len() as i64);
    values.insert("day".into(), i64::from(world.time.day()));
    values.insert("deaths".into(), world.players.iter().filter(|player| !player.is_alive()).count() as i64);
    values.insert("wealth_gini_permille".into(), i64::from(gini_permille(&world.players.iter().map(|player| player.wallet).collect::<Vec<_>>())));
    for definition in &content.chronicle_kinds {values.insert(format!("events.{}",definition.name),0);}
    for definition in &content.chronicle_kinds {*values.entry(format!("events.{}",definition.name)).or_default()+=event_counts[definition.id.index()] as i64;}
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
    for (key,count) in event_details {*values.entry(key).or_default()+=count;}
    // Each floor has its own clear day. `clear_day` is the first built floor's, so a batch
    // measured when the world had one floor still compares with one that has more.
    #[cfg(test)]
    let clears=if separate_clears {crate::frozen::clears(world,||crate::floors::legacy_read_clears(world,content))} else {crate::frozen::clears(world,||observed_clears.map_or_else(Vec::new,|collector|collector.finish()))};
    #[cfg(not(test))]
    let clears=crate::frozen::clears(world,||observed_clears.map_or_else(Vec::new,|collector|collector.finish()));
    values.insert("floors_cleared".into(),clears.len() as i64);
    for clear in &clears {values.insert(format!("clear_day.floor{}",clear.floor),i64::from(clear.time.day()));}
    if let Some(first)=content.floors.first().and_then(|floor|clears.iter().find(|clear|clear.floor==floor.number)) {values.insert("clear_day".into(),i64::from(first.time.day()));}
    for floor in &content.floors {values.entry(format!("failed_boss_attempts.floor{}",floor.number)).or_default();}
    values.insert("upgrades_by_players".into(),player_upgrades);values.insert("upgrades_by_npcs".into(),npc_upgrades);
    making(world,content,values);
    for (storylet,count) in &recognised.counts {values.insert(format!("story.{storylet}"),*count as i64);}
    values.insert("town_stayers".into(),town_stayers.map_or(0,|stayers|stayers.finish(world,content).len()) as i64);
    let friendships:BTreeSet<_>=world.players.iter().flat_map(|player|player.relations.iter().filter(|edge|edge.friend).map(move |edge|if player.id<edge.to {(player.id,edge.to)}else{(edge.to,player.id)})).collect();
    values.insert("friendships".into(),friendships.len() as i64);
    values.insert("failed_boss_attempts".into(),*values.get("events.boss-retreat").unwrap_or(&0));
    if !world.players.is_empty(){values.insert("career_changes_per_player_permille".into(),mul_div(*values.get("events.career-change").unwrap_or(&0),1000,world.players.len() as i64));}
    if let Some(value)=propagation.hops_p50 {values.insert("propagation_hops_p50".into(),i64::from(value));}
    for item in &content.items {
        if let Some(prices)=world.market.get(item.id.index()).filter(|prices|!prices.is_empty()) {
            let spread=prices.iter().max().expect("nonempty")-prices.iter().min().expect("nonempty");
            values.insert(format!("material_price_spread.{}",item.name),i64::from(spread));
        }
    }
    values.extend(propagation.hidden_knowledge);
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
    if !world.players.is_empty()&&world.time.0>0 {values.insert("voluntary_switches_per_player_day_milli".into(),mul_div_wide(switches,1_440_000,world.players.len() as i64*i64::from(world.time.0)));}
    let waking:i64=world.players.iter().map(|player|i64::try_from(player.cognition.waking_minutes).expect("waking time fits")).sum();
    let aligned:i64=world.players.iter().map(|player|i64::try_from(player.cognition.career_aligned_minutes).expect("aligned time fits")).sum();
    if waking>0 {values.insert("career_aligned_waking_share_permille".into(),mul_div_wide(aligned,1000,waking));}
    let completed:i64=world.players.iter().map(|player|i64::from(player.cognition.intentions_completed)).sum();
    let durations:i64=world.players.iter().map(|player|i64::try_from(player.cognition.completed_intention_minutes).expect("intention time fits")).sum();
    if completed>0 {values.insert("completed_intention_duration_mean_minutes".into(),mul_div(durations,1,completed));}
    let persistence:Vec<u32>=world.players.iter().flat_map(|player|&player.cognition.days).filter(|day|day.waking_minutes>0)
        .map(|day|u32::try_from(mul_div(i64::from(day.longest_intention_minutes),1000,i64::from(day.waking_minutes))).expect("persistence share fits")).collect();
    if let Some(value)=percentile(&persistence,50){values.insert("daily_intention_persistence_p50_permille".into(),i64::from(value));}
    if !persistence.is_empty(){values.insert("agent_days_above_seventy_percent_persistence_permille".into(),persistence_share_permille(persistence.iter().filter(|share|**share>=700).count(),persistence.len()));}
    let mut duration_counts=BTreeMap::new();
    for player in &world.players {for (&duration,&count) in player.cognition.intention_durations.iter() {*duration_counts.entry(duration).or_insert(0u64)+=u64::from(count);}}
    if let Some(duration)=crate::statistics::histogram_median(&duration_counts){values.insert("completed_intention_duration_p50_minutes".into(),i64::from(duration));}
    let grams:BTreeSet<[u16;5]>=sequences.iter().flat_map(|sequence|sequence.windows(5)).map(|window|window.try_into().expect("five methods")).collect();
    let windows:i64=sequences.iter().map(|sequence|sequence.len().saturating_sub(4) as i64).sum();
    values.insert("method_5gram_unique_count".into(),grams.len() as i64);
    if windows>0{values.insert("method_5gram_diversity_permille".into(),mul_div(grams.len() as i64,1000,windows));}
    let beliefs: Vec<u32> = world.players.iter().map(|player| player.beliefs.len() as u32).collect();
    let edges: Vec<u32> = world.players.iter().map(|player| player.relations.len() as u32).collect();
    for (name, counts) in [("beliefs", beliefs), ("edges", edges)] {
        if let Some(value) = percentile(&counts, 50) { values.insert(format!("{name}_p50"), i64::from(value)); }
        if let Some(value) = percentile(&counts, 99) { values.insert(format!("{name}_p99"), i64::from(value)); }
    }
    // What the living hold at the end: how full their memory is, and of what.
    let living:Vec<_>=world.players.iter().filter(|player|player.is_alive()).collect();
    for share in [50,90,99] {if let Some(value)=percentile(&living.iter().map(|player|player.beliefs.len() as u32).collect::<Vec<_>>(),share) {values.insert(format!("beliefs.living_p{share}"),i64::from(value));}}
    // The particular acts the living hold: how many each, of what kind, by what road, and how many of
    // them stand with no deed of their kind held of the doer (the two are taught together and travel apart).
    if !living.is_empty()&&!content.incidents.is_empty() {
        for share in [50,99] {if let Some(value)=percentile(&living.iter().map(|player|player.incidents.len() as u32).collect::<Vec<_>>(),share) {values.insert(format!("incidents.living_p{share}"),i64::from(value));}}
        values.insert("incidents.holders_permille".into(),mul_div(living.iter().filter(|player|!player.incidents.is_empty()).count() as i64,1000,living.len() as i64));
        let held=||living.iter().flat_map(|player|player.incidents.held().iter().map(move |incident|(*player,incident)));
        for kind in &content.incidents {values.insert(format!("incidents.kind.{}",kind.name),held().filter(|(_,incident)|incident.kind==kind.id).count() as i64);}
        for (name,distance) in [("took-part",0),("saw",1),("told",2),("read",3),("board",4)] {values.insert(format!("incidents.source.{name}"),held().filter(|(_,incident)|incident.source.distance()==distance).count() as i64);}
        if let Some(deed_fact)=content.runtime.fact(a2_content::runtime::FactName::Deed) {
            let named=||held().filter_map(|(player,incident)|content.incidents[incident.kind.index()].deed.map(|deed|(player,a2_sim::FactKey {kind:deed_fact,a:incident.doer.0,b:u32::from(deed.0)})));
            values.insert("incidents.of_a_deed_kind".into(),named().count() as i64);
            let bare=||held().filter(|(player,incident)|content.incidents[incident.kind.index()].deed.is_some_and(|deed|player.beliefs.binary_search_by_key(&a2_sim::FactKey {kind:deed_fact,a:incident.doer.0,b:u32::from(deed.0)},|belief|belief.key).is_err()));
            values.insert("incidents.without_deed".into(),bare().count() as i64);
            // Why: by which road the incident came, and whether its holder's deed beliefs were already at the
            // kind's cap, so that a deed taught beside the incident had to push another out or go itself.
            for (name,distance) in [("took-part",0),("saw",1),("told",2)] {values.insert(format!("incidents.without_deed.{name}"),bare().filter(|(_,incident)|incident.source.distance()==distance).count() as i64);}
            let cap=usize::from(content.facts[deed_fact.index()].cap);
            values.insert("incidents.without_deed.holder_at_deed_cap".into(),bare().filter(|(player,_)|player.beliefs.iter().filter(|belief|belief.key.kind==deed_fact).count()>=cap).count() as i64);
        }
    }
    // What the living make of one another: for each impression, the share of them holding it of anyone
    // (permille of the living), and the events whose reasons name it, each counted once.
    if !living.is_empty()&&!content.impressions.is_empty() {
        for definition in &content.impressions {
            let holders=living.iter().filter(|player|player.impressions.iter().any(|held|held.impression==definition.id)).count() as i64;
            values.insert(format!("impressions.holders_permille.{}",definition.name),mul_div(holders,1000,living.len() as i64));
            let named=named_counts.get(&definition.id).copied().unwrap_or(0);
            values.insert(format!("impressions.named_by_events.{}",definition.name),named as i64);
        }
    }
    if !living.is_empty() {
        values.insert("beliefs.living_max".into(),living.iter().map(|player|player.beliefs.len() as i64).max().unwrap_or(0));
        values.insert("beliefs.at_limit_permille".into(),mul_div(living.iter().filter(|player|player.beliefs.len()>=world.belief_limit(player.id)).count() as i64,1000,living.len() as i64));
        for kind in &content.facts {
            let held=|player:&&a2_sim::Player|player.beliefs.iter().filter(|belief|belief.key.kind==kind.id).count() as i64;
            values.insert(format!("beliefs.kind.{}",kind.name),living.iter().map(held).sum());
            // The most of the kind any one of them holds, against its cap.
            values.insert(format!("beliefs.kind_most.{}",kind.name),living.iter().map(held).max().unwrap_or(0));
        }
    }
    let chronicle_bytes = a2_sim::world::encoded_len(&world.chronicle) as i64;
    values.insert("chronicle_bytes".into(), chronicle_bytes);
    let chronicle_storage_bytes = i64::try_from(crate::chronicle_storage::stored_len(world.chronicle.held(..),&content.fingerprint()).expect("chronicle storage encodes")).expect("stored chronicle size fits");
    values.insert("chronicle_storage_bytes".into(), chronicle_storage_bytes);
    if !world.players.is_empty() && world.time.0 > 0 {
        values.insert("chronicle_bytes_per_player_day".into(), mul_div_wide(chronicle_bytes,1440,world.players.len() as i64*i64::from(world.time.0)));
        values.insert("chronicle_storage_bytes_per_player_day".into(), mul_div_wide(chronicle_storage_bytes,1440,world.players.len() as i64*i64::from(world.time.0)));
    }
    values.insert("snapshot_bytes".into(), world.snapshot_len() as i64);
    for kind in ["duel","bribe","exchange","commission","pay","meet","escort","party-invite","friend","raid-signup","date","marriage","intimacy","reconcile"] {
        for status in ["created","kept","broken","withdrawn","void","proposed","refused","expired","open"] {values.insert(format!("commitments.{kind}.{status}"),0);}
    }
    for commitment in &world.standing.commitments {
        use a2_protocol::Proposal;
        use a2_sim::state::{CPhase,OStatus};
        let kind=match commitment.proposal {Proposal::Duel {..}=>"duel",Proposal::Bribe {..}=>"bribe",Proposal::GuildAttackOrder {..}=>"guild-attack-order",Proposal::GuildBacking {..}=>"guild-backing",Proposal::GuildPact {..}=>"guild-pact",Proposal::GuildMerger {..}=>"guild-merger",Proposal::GuildOrder {..}=>"guild-order",Proposal::Exchange{..}=>"exchange",Proposal::Commission{..}=>"commission",Proposal::Pay{..}=>"pay",Proposal::Meet{..}=>"meet",Proposal::Escort{..}=>"escort",Proposal::Membership=>"membership",Proposal::PartyInvite=>"party-invite",Proposal::Friend=>"friend",Proposal::RaidSignup{..}=>"raid-signup",Proposal::Lesson{..}=>"lesson",Proposal::Apprenticeship{..}=>"apprenticeship",Proposal::Outing{..}=>"outing",Proposal::Spar{..}=>"spar",Proposal::Tenancy{..}=>"tenancy",Proposal::Loan{..}=>"loan",Proposal::Date{..}=>"date",Proposal::Marriage{..}=>"marriage",Proposal::Intimacy{..}=>"intimacy",Proposal::Reconcile{..}=>"reconcile",Proposal::Meal{..}=>"meal"};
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
    for commitment in &world.standing.commitments {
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
    variant_metrics(world,values);
    let tempo=&world.combat_metrics.tempo;
    values.insert("tempo.openings".into(),i64::from(tempo.openings));
    values.insert("tempo.ambushes".into(),i64::from(tempo.ambushes));
    values.insert("tempo.blunders".into(),i64::from(tempo.blunders));
    values.insert("tempo.declined".into(),i64::from(tempo.declined));
    values.insert("tempo.unchosen-fights".into(),i64::from(tempo.unchosen_fights));
    values.insert("tempo.unchosen-deaths".into(),i64::from(tempo.unchosen_deaths));
    values.insert("tempo.ambush-deaths".into(),i64::from(tempo.ambush_deaths));
    values.insert("tempo.meeting-deaths".into(),i64::from(tempo.meeting_deaths));
    values.insert("tempo.first-blood-wins".into(),i64::from(tempo.first_blood_wins));
    values.insert("tempo.first-blood-fights".into(),i64::from(tempo.first_blood_fights));
    values.insert("tempo.first-heartened-wins".into(),i64::from(tempo.first_heartened_wins));
    values.insert("tempo.first-heartened-fights".into(),i64::from(tempo.first_heartened_fights));
    values.insert("tempo.no-turn".into(),i64::from(tempo.no_turn));
    values.insert("tempo.one-turn".into(),i64::from(tempo.one_turn));
    values.insert("tempo.several-turns".into(),i64::from(tempo.several_turns));
    values.insert("encounters.flights".into(),i64::from(world.combat_metrics.flights));
    values.insert("encounters.rescues".into(),i64::from(world.combat_metrics.rescues));
    // How people fight. The living who would fight by each doctrine now; and for each
    // doctrine, each family of weapon and for those who went in afraid, the fights
    // entered, deaths in them, fights left while still going and fights won on the field.
    if let Some(bridge)=world.battle.bridge.as_ref() {
        let doctrine=|id:a2_battle::DoctrineId|world.battle.doctrines[id.index()].name.as_str();
        for name in std::iter::once(bridge.player_doctrine).chain(world.links.styles.iter().flatten().copied()).map(doctrine) {
            for measure in ["style","fights.style","deaths.style","flights.style","wins.style"] {values.insert(format!("{measure}.{name}"),0);}
        }
        for player in world.players.iter().filter(|player|player.is_alive()) {*values.entry(format!("style.{}",doctrine(world.fighting_doctrine(player.id)))).or_default()+=1;}
        let mut counted=|kind:&str,name:&str,counts:&a2_sim::state::StyleCounts|{
            for (measure,count) in [("fights",counts.entered),("deaths",counts.deaths),("flights",counts.flights),("wins",counts.wins)] {values.insert(format!("{measure}.{kind}{name}"),i64::from(count));}
        };
        for (&id,counts) in &world.combat_metrics.styles {counted("style.",doctrine(a2_battle::DoctrineId(id)),counts);}
        for (&id,counts) in &world.combat_metrics.families {counted("weapon.",&world.battle.families[usize::from(id)].name,counts);}
        counted("afraid","",&world.combat_metrics.afraid);
    }
    // The style each person arrived with, before any drift and whatever they have since
    // learned of a weapon: how many arrived so, how many of those are dead, and the levels
    // they reached. The same people arrive under any overlay of the styles, so two batches
    // of the same seeds can be set side by side group for group.
    let born=|player:&a2_sim::state::Player|content.fighting_style(|kind|player.sheet.level(kind),|axis|player.base_traits.get(&axis).copied(),None,|_|false).map_or("none",|style|content.styles[style].name.as_str());
    for name in content.styles.iter().map(|style|style.name.as_str()).chain(["none"]) {for measure in ["born","born.dead","born.levels"] {values.insert(format!("{measure}.{name}"),0);}}
    for player in &world.players {
        let name=born(player);
        *values.entry(format!("born.{name}")).or_default()+=1;
        *values.entry(format!("born.dead.{name}")).or_default()+=i64::from(!player.is_alive());
        *values.entry(format!("born.levels.{name}")).or_default()+=i64::from(player.body.level);
    }
    values.insert("players_carrying_permanent_injury".into(),world.players.iter().filter(|player|player.fighting.injuries.iter().any(|injury|injury.permanent)).count() as i64);
    // The craft loop the body feeds: pieces whose last mending was a player smith's or a shop's, and parts made and still worn.
    values.insert("items.mended_by_smith".into(),world.items.iter().filter(|item|item.mended.is_some_and(|mend|mend.by.is_some())).count() as i64);
    values.insert("items.mended_by_shop".into(),world.items.iter().filter(|item|item.mended.is_some_and(|mend|mend.by.is_none())).count() as i64);
    values.insert("players_wearing_made_part".into(),world.players.iter().filter(|player|player.fighting.injuries.iter().any(|injury|injury.prosthetic.is_some())).count() as i64);
    values.insert("players_missing_part".into(),world.players.iter().filter(|player|player.fighting.injuries.iter().any(|injury|injury.bare_loss())).count() as i64);
    water(world,content,values,count_name("hidden-water-found"),count_name("water-secret-sold"),propagation.water_told);
    // What the living could do at the end: the sum of their levels, a plain measure of the population's strength.
    values.insert("living_level_sum".into(),world.players.iter().filter(|player|player.is_alive()).map(|player|i64::from(player.body.level)).sum());
    living_levels(world,content,values);
    let misinformation=&world.misinformation_metrics;
    values.insert("misinformation_caused_harms".into(),i64::from(misinformation.attributed_harms));
    values.insert("misinformation_injured_episodes".into(),i64::from(misinformation.injured_episodes));
    values.insert("misinformation_harm_attribution_unknown_episodes".into(),i64::from(misinformation.unknown_episodes));
    if misinformation.injured_episodes>0 {
        let known=misinformation.injured_episodes.checked_sub(misinformation.unknown_episodes).expect("unknown injuries are a subset of injured episodes");
        values.insert("misinformation_recorded_context_coverage_permille".into(),mul_div(i64::from(known),1000,i64::from(misinformation.injured_episodes)));
    }
    // A home: how the living are housed at the end and were on the day addresses are
    // counted, which named places are held and were ever held, where nights were spent,
    // and what a roof cost beside everything else col was spent on.
    let homes=world.home_counts();
    let share=|part:u32,whole:u32|mul_div(i64::from(part),1000,i64::from(whole.max(1)));
    values.insert("home.living".into(),i64::from(homes.living));
    values.insert("home.housed".into(),i64::from(homes.housed));
    values.insert("home.sharing".into(),i64::from(homes.sharing));
    values.insert("home.housed_share_permille".into(),share(homes.housed,homes.living));
    values.insert("home.sharing_share_permille".into(),share(homes.sharing,homes.living));
    if homes.living_when_counted>0 {
        values.insert("home.counted.housed_share_permille".into(),share(homes.counted,homes.living_when_counted));
        values.insert("home.counted.sharing_share_permille".into(),share(homes.counted_sharing,homes.living_when_counted));
    }
    for (name,nights) in ["rough","bunk","room","home"].into_iter().zip(homes.nights) {values.insert(format!("home.nights.{name}"),i64::try_from(nights).expect("nights fit"));}
    values.insert("home.rent_paid".into(),i64::try_from(homes.rent_paid).expect("rent fits"));
    values.insert("home.inn_paid".into(),i64::try_from(homes.inn_paid).expect("inn fees fit"));
    if world.money_sinks>0 {
        values.insert("home.rent_share_of_spending_permille".into(),mul_div_wide(i64::try_from(homes.rent_paid).expect("rent fits"),1000,i64::try_from(world.money_sinks).expect("spending fits")));
        values.insert("home.inn_share_of_spending_permille".into(),mul_div_wide(i64::try_from(homes.inn_paid).expect("inn fees fit"),1000,i64::try_from(world.money_sinks).expect("spending fits")));
    }
    values.insert("home.store.places".into(),i64::from(homes.places));
    values.insert("home.store.places_used".into(),i64::from(homes.places_used));
    if homes.places>0 {values.insert("home.store.used_share_permille".into(),share(homes.places_used,homes.places));}
    values.insert("home.store.enlarged".into(),i64::from(homes.stores_enlarged));
    values.insert("home.store.stows_refused".into(),i64::from(homes.stows_refused));
    values.insert("home.heirs_named".into(),world.players.iter().filter(|player|player.home.heir.is_some()).count() as i64);
    let mut held=0i64;let mut ever=0i64;
    for definition in &content.dwellings {
        let taken=taken_dwellings.contains(&i32::from(definition.id.0));
        let tenants=world.dwellings[definition.id.index()].tenants.len();
        values.insert(format!("home.held.{}",definition.name),i64::from(tenants>0));
        values.insert(format!("home.ever_held.{}",definition.name),i64::from(taken));
        held+=i64::from(tenants>0);ever+=i64::from(taken);
    }
    values.insert("home.places".into(),content.dwellings.len() as i64);
    values.insert("home.places_held".into(),held);
    values.insert("home.places_ever_held".into(),ever);
    #[cfg(test)]
    let biography_clears=if separate_passes {None} else {Some(clears.as_slice())};
    #[cfg(not(test))]
    let biography_clears=Some(clears.as_slice());
    leisure(world,content,values,recognised,&significance.map_or_else(Vec::new,|scores|scores.finish()),earned_evidence,biography_clears,view);
    nerve(world,values,nerve_events);
    for name in ["clear_day","propagation_hops_p50","career_aligned_waking_share_permille",
        "completed_intention_duration_p50_minutes","daily_intention_persistence_p50_permille",
        "agent_days_above_seventy_percent_persistence_permille","method_5gram_diversity_permille",
        "raid_attendance_rate_permille","raider_weapon_plus_p50","normal_encounter_death_rate_permille",
        "misinformation_recorded_context_coverage_permille"] {
        if !values.contains_key(name){metrics.unavailable.push(name.into());}
    }
    // What the world is made of and what is known about making it: keys by kind and how
    // many were taken to fill an order, orders placed and kept, books that passed from one
    // person to another, chests opened and walks to a chest someone had already emptied,
    // recipes and books nobody living knows, and what each town charges for bulk.
    {
        use a2_content::runtime::ChronicleName;
        use a2_protocol::{Good,Proposal};
        use a2_sim::state::{CPhase,OStatus};
        let sold=count_kind(ChronicleName::BookSold) as i64;
        let lent=count_kind(ChronicleName::BookLent) as i64;
        let stale=count_kind(ChronicleName::ChestEmpty) as i64;
        for key in &content.keys {values.insert(format!("keys.taken.{}",content.items[key.item.index()].name),keys_taken.get(&i32::from(key.item.0)).copied().unwrap_or(0));}
        values.insert("keys.taken".into(),keys_total);
        values.insert("keys.taken_to_order".into(),keys_order);
        let orders:Vec<_>=world.standing.commitments.iter().filter(|commitment|matches!(&commitment.proposal,Proposal::Exchange {want,..} if commitment.window.start>commitment.created&&want.goods.iter().any(|good|matches!(good,Good::Items {kind,..} if content.key(*kind).is_some())))).collect();
        values.insert("keys.orders_placed".into(),orders.len() as i64);
        values.insert("keys.orders_taken".into(),orders.iter().filter(|order|!matches!(order.phase,CPhase::Proposed|CPhase::Refused|CPhase::Expired)).count() as i64);
        values.insert("keys.orders_kept".into(),orders.iter().filter(|order|order.phase==CPhase::Closed&&order.obligations.iter().all(|duty|duty.status==OStatus::Met)).count() as i64);
        values.insert("books.changed_hands".into(),sold+lent+found_again);
        values.insert("books.found_again".into(),found_again);
        values.insert("chests.total".into(),world.chests.len() as i64);
        values.insert("chests.opened".into(),world.chests.iter().filter(|chest|chest.opened_by.is_some()).count() as i64);
        values.insert("chests.stale_walks".into(),stale);
        let unknown=world.recipes_unknown();
        let mut knowers=vec![0u32;content.recipes.len()];
        for player in world.players.iter().filter(|player|player.is_alive()) {for recipe in &player.making.recipes {knowers[recipe.index()]+=1;}}
        values.insert("recipes.total".into(),content.recipes.len() as i64);
        values.insert("recipes.known_by_nobody".into(),unknown.len() as i64);
        values.insert("recipes.known_by_one".into(),knowers.iter().filter(|known|**known==1).count() as i64);
        values.insert("recipes.known_per_person_permille".into(),if world.players.is_empty() {0} else {mul_div(knowers.iter().map(|known|i64::from(*known)).sum(),1000,world.players.len() as i64)});
        values.insert("books.without_a_reader".into(),content.books.iter().filter(|book|!book.teaches.is_empty()&&book.teaches.iter().all(|recipe|knowers[recipe.index()]==0)).count() as i64);
        values.insert("people.third_skill".into(),world.players.iter().filter(|player|player.slots[2].is_some()).count() as i64);
        for market in &content.stock_markets {
            for &stock in a2_base::Stock::ALL {
                if let Some(price)=world.stock_price(market.location,stock) {values.insert(format!("stock_price.{}.{}",content.locations[market.location.index()].name,stock.name()),i64::from(price));}
            }
        }
        for &stock in a2_base::Stock::ALL {values.insert(format!("stock_held.{}",stock.name()),world.players.iter().filter(|player|player.is_alive()).map(|player|i64::from(player.making.stocks[stock.index()])).sum());}
    }
    for floor in &content.floors {
        let name=format!("clear_day.floor{}",floor.number);
        if !values.contains_key(&name){metrics.unavailable.push(name);}
    }
    for item in content.items.iter().filter(|item|item.kind==a2_content::ItemKind::Material) {
        let name=format!("material_price_spread.{}",item.name);
        if !values.contains_key(&name){metrics.unavailable.push(name);}
    }
    crate::fare::measure(world,content,&mut metrics.values,view);
    crate::climb::measure_with_view(world,content,&mut metrics.values,view);
    crate::expeditions::measure_with_view(world,content,&mut metrics.values,view);
    crate::apothecary::measure(world,content,&mut metrics.values);
    crate::medicine::measure(world,content,&mut metrics.values);
    crate::forecast::measure_with_view(world,content,&mut metrics.values,view);
    metrics
}

struct PropagationMetrics {
    moment_told:usize,
    hops_p50:Option<u32>,
    hidden_knowledge:BTreeMap<String,i64>,
    water_told:usize,
}

fn propagation_hops_p50(hops:&[usize;256],len:usize)->Option<u32> {
    if len==0 {return None;}
    let last=i64::try_from(len-1).expect("length fits i64");
    let rank=usize::try_from(mul_div(last,1,2)).expect("percentile index fits usize");
    let mut count=0usize;
    Some(hops.iter().position(|bucket|{count+=bucket;count>rank}).expect("hop rank is present") as u32)
}

impl PropagationMetrics {
    fn read(world:&World,content:&Content)->Self {
        let moment=content.runtime.fact(a2_content::runtime::FactName::MomentPlace);
        let hidden=content.facts.iter().find(|fact|fact.name=="location-exists").map(|fact|fact.id);
        let water=content.facts.iter().find(|fact|fact.name=="hidden-water").map(|fact|fact.id);
        let horizon=world.time.day();
        let mut learned:BTreeMap<u32,BTreeMap<PlayerId,u32>>=if !world.players.is_empty()&&hidden.is_some() {
            content.locations.iter().filter(|location|location.hidden).map(|location|(u32::from(location.id.0),BTreeMap::new())).collect()
        } else {BTreeMap::new()};
        let mut water_learners=BTreeSet::new();
        let mut hops=[0usize;256];let mut moment_told=0usize;
        for record in &world.propagation {
            hops[usize::from(record.hops)]+=1;
            let key=record.key();
            if Some(key.kind)==hidden&&record.value>0&&record.time.day()<=horizon {
                if let Some(people)=learned.get_mut(&key.a) {
                    people.entry(record.learner).and_modify(|day|*day=(*day).min(record.time.day())).or_insert(record.time.day());
                }
            }
            if matches!(record.source(),a2_sim::Source::Told(_)) {
                if Some(key.kind)==moment {moment_told+=1;}
                if Some(key.kind)==water&&record.value!=0 {water_learners.insert((record.learner,key.a));}
            }
        }
        let hops_p50=propagation_hops_p50(&hops,world.propagation.len());
        let mut hidden_knowledge=BTreeMap::new();
        for location in content.locations.iter().filter(|location|location.hidden) {
            let Some(people)=learned.get(&u32::from(location.id.0)) else {continue;};
            let mut days=BTreeMap::<u32,i64>::new();
            for day in people.values() {*days.entry(*day).or_default()+=1;}
            let mut count=0;
            for day in 0..=horizon {
                count+=days.get(&day).copied().unwrap_or(0);
                hidden_knowledge.insert(format!("hidden_knowledge_ever_share.{}.d{day}",location.name),mul_div(count,1000,world.players.len() as i64));
            }
        }
        Self {moment_told,hops_p50,hidden_knowledge,water_told:water_learners.len()}
    }
}

/// The water: how long lines were in it and how many people held one, what was landed by
/// rarity and by grade, how much of the catch reached someone else and how much of that a
/// cook, what vendors took and paid for, how many hidden waters were found, told of and
/// sold, and how each water's great fish fared.
fn water(world:&World,content:&Content,values:&mut BTreeMap<String,i64>,found:usize,sold:usize,told:usize) {
    let anglers=||world.players.iter().map(|player|&player.larder.angling);
    values.insert("water.hours".into(),world.waters.iter().map(|water|i64::from(water.tally.hours)).sum());
    values.insert("water.empty_hours".into(),world.waters.iter().map(|water|i64::from(water.tally.empty)).sum());
    values.insert("water.people_who_fished".into(),anglers().filter(|angling|angling.hours>0).count() as i64);
    for (index,rarity) in a2_content::ItemRarity::ALL.iter().enumerate() {
        values.insert(format!("water.caught.rarity.{}",rarity.name()),world.waters.iter().flat_map(|water|&water.tally.caught[index]).map(|count|i64::from(*count)).sum());
    }
    for grade in 0..5 {
        values.insert(format!("water.caught.grade.{}",grade+1),world.waters.iter().flat_map(|water|water.tally.caught.iter().map(move |row|i64::from(row[grade]))).sum());
    }
    values.insert("water.caught".into(),anglers().map(|angling|i64::from(angling.caught)).sum());
    values.insert("water.traded".into(),anglers().map(|angling|i64::from(angling.traded)).sum());
    values.insert("water.traded_to_cooks".into(),anglers().map(|angling|i64::from(angling.to_cooks)).sum());
    values.insert("water.people_who_traded_fish".into(),anglers().filter(|angling|angling.traded>0).count() as i64);
    values.insert("water.sold_to_vendors".into(),anglers().map(|angling|i64::from(angling.sold)).sum());
    values.insert("water.col_from_vendors".into(),anglers().map(|angling|i64::from(angling.earned)).sum());
    values.insert("water.hidden.found".into(),found as i64);
    values.insert("water.hidden.told".into(),told as i64);
    values.insert("water.hidden.sold".into(),sold as i64);
    let (mut hooked,mut lost,mut landed)=(0i64,0i64,0i64);
    for (state,water) in world.waters.iter().zip(&content.waters) {
        let Some(named)=water.named_fish else {continue;};
        let name=&content.items[named.index()].name;
        for (what,count) in [("hooked",state.tally.hooked),("lost",state.tally.lost),("landed",state.tally.landed)] {values.insert(format!("water.named.{name}.{what}"),i64::from(count));}
        hooked+=i64::from(state.tally.hooked);lost+=i64::from(state.tally.lost);landed+=i64::from(state.tally.landed);
    }
    values.insert("water.named.hooked".into(),hooked);values.insert("water.named.lost".into(),lost);values.insert("water.named.landed".into(),landed);
}

/// How many other living people must believe someone follows a craft for them to count as known for it.
const KNOWN_BY:usize=3;

/// Making: what was made, by craft and grade; each rare thing the pack has a recipe for,
/// how many of it were made and by how many hands; what makers sold their plain gear for
/// against a shop; healing draughts made against those bought; and the makers people know of.
/// What stalking came to over the run: game taken and spoiled, the bouts it was taken in,
/// how many game places stand hunted out now and for how long the longest run lasted,
/// those that ever stood hunted out for more than three days, who stalks, and what of the
/// take was sold: meat, cured game and hide, with the col it brought and how many sold any.
/// Fights in which a monster was an Alpha or a Chief, and how many of those the company lost.
/// The variant is read from the presence its setup carries, so a kept fight says it itself.
fn variant_metrics(world:&World,values:&mut BTreeMap<String,i64>) {
    let status=|name:&str| world.battle.statuses.iter().position(|status|status.name==name).map(|index|u16::try_from(index).expect("status count fits"));
    let kinds=[("alpha",status("alpha-presence")),("chief",status("chief-presence"))];
    for (name,status) in kinds {
        let Some(status)=status else {continue;};
        let mut encounters=0i64;
        let mut losses=0i64;
        for fight in &world.fights {
            let present=fight.setup.combatants.iter().any(|combatant|combatant.start_statuses.iter().any(|(held,_)|*held==a2_battle::ids::StatusId(status)));
            if present {
                encounters+=1;
                if fight.result==a2_sim::bridge::FightResult::Defeated {losses+=1;}
            }
        }
        values.insert(format!("variants.encounters.{name}"),encounters);
        values.insert(format!("variants.losses.{name}"),losses);
    }
}

fn game_metrics(world:&World)->BTreeMap<String,i64> {
    let mut values=BTreeMap::new();
    let count=|n:usize|i64::try_from(n).expect("a count fits");
    values.insert("game.places".into(),count(world.game.len()));
    values.insert("game.taken".into(),world.game.iter().map(|state|i64::from(state.taken)).sum());
    values.insert("game.spoiled".into(),world.game.iter().map(|state|i64::from(state.spoiled)).sum());
    values.insert("game.places_taken_from".into(),count(world.game.iter().filter(|state|state.taken>0).count()));
    values.insert("game.hunted_out_over_three_days_now".into(),count(world.game.iter().filter(|state|state.low_days>3).count()));
    values.insert("game.hunted_out_over_three_days_ever".into(),count(world.game.iter().filter(|state|state.longest_low>3).count()));
    values.insert("game.longest_hunted_out_days".into(),world.game.iter().map(|state|i64::from(state.longest_low)).max().unwrap_or(0));
    values.insert("game.stalking_bouts".into(),i64::from(world.work.stalking));
    let stalker=world.content.runtime.career(a2_content::runtime::CareerName::Stalker);
    let living=||world.players.iter().filter(|player|player.is_alive());
    values.insert("game.stalkers".into(),count(living().filter(|player|stalker.is_some()&&player.mind.career==stalker).count()));
    values.insert("game.stalked".into(),count(world.players.iter().filter(|player|player.larder.stalking.hours>0).count()));
    let tally=|f:fn(&a2_sim::life::game::Stalking)->u32|world.players.iter().map(|player|i64::from(f(&player.larder.stalking))).sum::<i64>();
    values.insert("game.meat_sold".into(),tally(|t|u32::from(t.sold_meat)));
    values.insert("game.cured_sold".into(),tally(|t|u32::from(t.sold_cured)));
    values.insert("game.hide_sold".into(),tally(|t|u32::from(t.sold_hide)));
    values.insert("game.earned".into(),tally(|t|t.earned));
    values.insert("game.sellers".into(),count(world.players.iter().filter(|player|player.larder.stalking.sold_meat>0||player.larder.stalking.sold_cured>0||player.larder.stalking.sold_hide>0).count()));
    values
}
fn ledger_metrics(world:&World,values:&mut BTreeMap<String,i64>) {
    use a2_sim::ledger::{Flow,Source,Loss,MoneySource,MoneySink,Service};
    fn put_flows<'a>(name:&str,flows:impl Iterator<Item=&'a Flow>+Clone,held:&[u64],put:&mut impl FnMut(String,u64)) {
        put(format!("ledger.{name}.held"),held.iter().sum());
        for source in Source::ALL {put(format!("ledger.{name}.source.{}",source.name()),flows.clone().map(|flow|flow.sources[*source as usize]).sum());}
        for loss in Loss::ALL {put(format!("ledger.{name}.loss.{}",loss.name()),flows.clone().map(|flow|flow.losses[*loss as usize]).sum());}
        for (index,(flow,held)) in flows.clone().zip(held).enumerate() {
            if flow.is_empty()&&*held==0 {continue;}
            let prefix=format!("ledger.{name}.{index}");put(format!("{prefix}.entered"),flow.entered());put(format!("{prefix}.left"),flow.left());put(format!("{prefix}.held"),*held);put(format!("{prefix}.col_spent"),flow.col_spent);put(format!("{prefix}.col_earned"),flow.col_earned);
            for source in Source::ALL {let count=flow.sources[*source as usize];if count>0 {put(format!("{prefix}.source.{}",source.name()),count);}}
            for loss in Loss::ALL {let count=flow.losses[*loss as usize];if count>0 {put(format!("{prefix}.loss.{}",loss.name()),count);}}
        }
    }
    let held=world.ledger_holdings();let mut put=|key:String,value:u64|{values.insert(key,i64::try_from(value).expect("ledger count fits metrics"));};
    put("ledger.item_count".into(),u64::try_from(world.ledger.items.len()).expect("item cardinality fits"));put("ledger.col.held".into(),held.col);put("ledger.col.estates".into(),held.estates_col);
    for source in MoneySource::ALL {put(format!("ledger.col.source.{}",source.name()),world.ledger.money_sources[*source as usize]);}
    for sink in MoneySink::ALL {put(format!("ledger.col.sink.{}",sink.name()),world.ledger.money_sinks[*sink as usize]);}
    for service in Service::ALL {put(format!("ledger.service.{}.paid",service.name()),world.ledger.services[*service as usize]);}
    put_flows("items",world.ledger.items.iter(),&held.items,&mut put);
    put_flows("stocks",world.ledger.stocks.iter(),&held.stocks,&mut put);
    put_flows("parts",world.ledger.parts.iter(),&held.parts,&mut put);
}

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
    for commitment in world.standing.commitments.iter().filter(|commitment|commitment.phase==CPhase::Closed&&commitment.obligations.iter().all(|duty|duty.status==OStatus::Met)) {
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
            Good::Graded {kind,qty,..} if content.remedy(*kind).is_some()=>draughts+=i64::from(*qty),
            Good::Graded {qty,..}=>servings+=i64::from(*qty),
            _=>{}
        }
    }
    values.insert("gear.sold_by_makers".into(),sales);
    if shop>0 {values.insert("gear.maker_price_permille".into(),mul_div_wide(paid,1000,shop));}
    values.insert("wares.parts_sold".into(),parts);values.insert("wares.servings_sold".into(),servings);values.insert("wares.draughts_sold".into(),draughts);
    // Everything of the shelf, by where it came from: a made remedy is used wherever a bought one is.
    let draughts_made:i64=world.players.iter().map(|player|i64::from(player.apothecary.shelf.made)).sum();
    let draughts_bought:i64=world.players.iter().map(|player|i64::from(player.apothecary.shelf.bought)).sum();
    values.insert("draughts.made".into(),draughts_made);values.insert("draughts.bought".into(),draughts_bought);
    if draughts_made+draughts_bought>0 {values.insert("draughts.made_share_permille".into(),mul_div(draughts_made,1000,draughts_made+draughts_bought));}
    // Who is known for a craft: a living maker whom enough other living people know to follow it.
    for career in content.careers.iter().filter(|career|career.slot.is_some_and(|slot|a2_sim::life::crafting::CRAFTS.iter().any(|craft|content.runtime.skill(*craft)==Some(slot)))) {
        let known=world.players.iter().filter(|maker|maker.is_alive()&&maker.mind.career==Some(career.id)).filter(|maker|world.players.iter().filter(|other|other.id!=maker.id&&other.is_alive()
            &&other.relations.iter().any(|known|known.to==maker.id&&known.occupation==Some(career.id))).count()>=KNOWN_BY).count();
        values.insert(format!("known.{}",career.name),known as i64);
    }
}

/// Nerve and leisure. Who has a pastime they return to, among the living; how much of
/// their days people with one began shaken, against people without; which pastime each
/// person favours and how many different sets of pastimes are returned to; who holds a
/// way of life; and in how many life stories one is told.
fn leisure(world:&World,content:&Content,values:&mut BTreeMap<String,i64>,recognised:&Recognised,scores:&[i64],earned_evidence:EarnedEvidence,clears:Option<&[crate::floors::Clear]>,view:Option<&a2_model::chronicle::ChronicleViewCell<'_>>) {
    if content.pastimes.is_empty() {return;}
    for pastime in &content.pastimes {values.insert(format!("leisure.favourite.{}",pastime.name),0);values.insert(format!("leisure.returned_to.{}",pastime.name),0);}
    for rule in &content.lifestyles {values.insert(format!("leisure.lifestyle.{}",content.traits[rule.earns.index()].name),0);}
    let (mut living,mut returning,mut holders)=(0i64,0i64,0i64);
    // Days begun and days begun shaken, for those with a pastime they return to and those without.
    let mut days=[(0i64,0i64);2];
    let mut routines=BTreeSet::new();
    for player in &world.players {
        let returns=player.nerve.leisure.returns_to(content);
        let group=&mut days[usize::from(returns.is_empty())];
        group.0+=i64::from(player.nerve.leisure.days);group.1+=i64::from(player.nerve.leisure.shaken_days);
        for (kind,_) in &player.nerve.leisure.lifestyle {*values.entry(format!("leisure.lifestyle.{}",content.traits[kind.index()].name)).or_default()+=1;}
        if !player.is_alive() {continue;}
        living+=1;returning+=i64::from(!returns.is_empty());holders+=i64::from(!player.nerve.leisure.lifestyle.is_empty());
        for (pastime,..) in &returns {*values.entry(format!("leisure.returned_to.{}",content.pastimes[pastime.index()].name)).or_default()+=1;}
        if let Some((favourite,..))=player.nerve.leisure.favourite(content) {*values.entry(format!("leisure.favourite.{}",content.pastimes[favourite.index()].name)).or_default()+=1;}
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
    let stress:Vec<u32>=world.players.iter().filter(|player|player.is_alive()).map(|player|u32::from(player.nerve.stress)).collect();
    if let Some(value)=percentile(&stress,50) {values.insert("leisure.stress_p50".into(),i64::from(value));}
    // A life story tells of a way of life when one of its lines rests on its being earned.
    let lives=match clears {
        Some(clears)=>crate::biography::BiographyIndex::with_clears_view(world,content,scores,&recognised.lines,&[],clears,view),
        None=>crate::biography::BiographyIndex::with_view(world,content,scores,&recognised.lines,&[],view),
    };
    let (mut told,mut told_of)=(0i64,0i64);
    let earned_at=earned_evidence.finish(world);
    for player in &world.players {
        let lines=lives.lines(player.id);
        if lines.is_empty() {continue;}
        told+=1;
        told_of+=i64::from(lines.iter().flat_map(|line|&line.evidence).any(|event|earned_at.get(event.index()).copied().flatten().expect("biography evidence is recorded")));
    }
    if told>0 {values.insert("leisure.biographies_with_lifestyle_permille".into(),mul_div(told_of,1000,told));}
}

/// Completed episodes can revisit an earlier day, so sample counts are bounded by
/// their vector storage rather than the number of elapsed calendar days.
fn persistence_share_permille(above:usize,total:usize)->i64 {
    assert!(total>0&&above<=total,"persistence sample counts are invalid");
    let (above,total)=(i64::try_from(above).expect("sample count fits"),i64::try_from(total).expect("sample count fits"));
    mul_div_wide(above,1000,total)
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
        content.population.count=players;content.population.cast=false;
        // These receipts require exactly the requested number of encounters, regardless
        // of the shipped frequency multiplier or any authored named-player advantages.
        content.encounter_frequency=a2_base::calibration::Calibration::default().supplies.encounter_frequency;
        // Nobody arrives fed: the queue is cleared below, and the meal's end would go with it.
        content.fare=None;
        let location=content.locations.iter().find(|location|location.kind==a2_content::LocationKind::Field&&!content.is_retired(location.id)).unwrap().id;
        content.locations[location.index()].encounters_per_hour=if lethal {1}else{2};
        let table=content.locations[location.index()].encounter_table.unwrap();
        content.encounter_tables[table.index()].groups.truncate(1);
        // The lethal meeting is three of them at once; the world's own level is what the bands are counted from.
        let group=&mut content.encounter_tables[table.index()].groups[0];group.count=if lethal {3}else{1};group.weight=1;
        let monster=&mut content.monsters[group.monster.index()];monster.level=if lethal {3}else{1};
        // Each victory crosses one level, without the shipped solo reward bonus.
        if !lethal {content.tuning.xp_first_level=10;content.tuning.xp_growth=1150;content.tuning.encounter_xp=11;content.tuning.xp_danger=vec![(-255,1000)];content.tuning.party_xp[0]=1000;}
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);world.setup_external(PlayerId(0),0).unwrap();world.queue.clear();
        // The fixture measures entering fights; a favorable opening must not let the
        // leader decline the deliberately stronger encounter before anyone enters it.
        for player in &mut world.players {player.body.location=location;player.policy.encounters=a2_protocol::EncounterPolicy::AlwaysFight;player.policy.retreat_below=a2_base::Permille::ZERO;player.apothecary.belt.clear();}
        if players==2 {
            world.parties.push(Party {id:PartyId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],pending_members:vec![],active:true,suspended:false,hunts:0,loot_cursor:0});
            for player in &mut world.players {player.party=Some(PartyId(0));}
            // One goes in all but dead; the companion leaves as the fight turns against them.
            world.players[0].body.hp=1;
            world.players[1].body.level=4;world.players[1].body.hp_max=360;world.players[1].body.hp=360;world.players[1].policy.retreat_below=a2_base::Permille::new(990);
        }
        world.pending=Some(PendingDecision {player:PlayerId(0),seq:0,attempt:0});
        assert!(world.submit_external(PlayerId(0),Turn {acts:vec![],action:Action::Hunt {hours:1}}).action_failure.is_none());
        world.advance_until_external();world.validate_invariants().unwrap();world
    }

    #[test]
    fn native_stress_metrics_require_complete_meter_readings_in_the_storage_domain() {
        let mut world=encounter_world(1,false);
        let kind=world.content.runtime.chronicle(a2_content::runtime::ChronicleName::NerveEased).unwrap();
        world.chronicle.push(a2_sim::ChronicleEvent {id:a2_base::ids::EventId(u32::try_from(world.chronicle.len()).unwrap()),time:world.time,kind,actors:vec![PlayerId(0)],location:world.players[0].body.location,item:None,commitment:None,fact:None,value:i32::from(u16::MAX),second:None,reasons:Vec::new(),expedition:None});
        let _=measure(&world,&world.content);
        for value in [-1,i32::from(u16::MAX)+1] {
            world.chronicle.last_mut().unwrap().value=value;
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||measure(&world,&world.content))).is_err());
        }
    }

    #[test]
    fn persistence_shares_preserve_full_native_sample_counts() {
        let maximum=usize::try_from(isize::MAX).unwrap();
        for (above,total) in [(0,1),(1,1),(maximum,maximum),(maximum/2,maximum),(maximum-1,maximum)] {
            let expected=i64::try_from((i128::try_from(above).unwrap()*1000).div_euclid(i128::try_from(total).unwrap())).unwrap();
            assert_eq!(persistence_share_permille(above,total),expected);
        }
    }

    #[test]
    fn accumulated_waking_shares_keep_wide_counter_products_exact() {
        let mut world=encounter_world(1,false);
        world.players[0].cognition.waking_minutes=u64::try_from(i64::MAX).unwrap();
        world.players[0].cognition.career_aligned_minutes=u64::try_from(i64::MAX/2).unwrap();
        let metrics=measure(&world,&world.content);
        assert_eq!(metrics.values["career_aligned_waking_share_permille"],499);
    }

    #[test]
    fn progression_metrics_count_all_living_people_and_separate_floor_residents() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();
        content.population.count=4;
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);
        for (player,level) in world.players.iter_mut().zip([1,3,5,100]) {player.body.level=level;}
        world.players[3].life=a2_sim::state::Life::Dead {at:a2_base::SimTime(0),event:a2_base::ids::EventId(0)};
        world.players[2].body.location=content.floors[1].locations[0];
        let mut values=BTreeMap::new();living_levels(&world,&content,&mut values);
        assert_eq!((values["living.level.count"],values["living.level.mean_permille"],values["living.level.median"],values["living.level.max"]),(3,3000,3,5));
        assert_eq!((values["floor.1.living.level.count"],values["floor.1.living.level.mean_permille"]),(2,2000));
        assert_eq!((values["floor.2.living.level.count"],values["floor.2.living.level.mean_permille"]),(1,5000));
        assert_eq!(values["floor.3.living.level.count"],0);
        assert!(!values.contains_key("floor.3.living.level.mean_permille"));
    }

    fn hidden_knowledge_reference(world:&World,content:&Content)->BTreeMap<String,i64> {
        let mut values=BTreeMap::new();
        for location in content.locations.iter().filter(|location|location.hidden) {
            if let Some(fact)=content.facts.iter().find(|fact|fact.name=="location-exists") {
                for day in 0..=world.time.day() {
                    let learners:BTreeSet<_>=world.propagation.iter().filter(|record|record.key().kind==fact.id&&record.key().a==u32::from(location.id.0)&&record.value>0&&record.time.day()<=day).map(|record|record.learner).collect();
                    if !world.players.is_empty() {values.insert(format!("hidden_knowledge_ever_share.{}.d{day}",location.name),mul_div(learners.len() as i64,1000,world.players.len() as i64));}
                }
            }
        }
        values
    }

    fn hidden_knowledge(world:&World,content:&Content,values:&mut BTreeMap<String,i64>) {
        values.extend(PropagationMetrics::read(world,content).hidden_knowledge);
    }

    fn propagation_reference(world:&World,content:&Content,mut metrics:Metrics)->Metrics {
        let told=content.runtime.fact(a2_content::runtime::FactName::MomentPlace).map_or(0,|kind|world.propagation.iter().filter(|record|record.key().kind==kind&&matches!(record.source(),a2_sim::Source::Told(_))).count());
        metrics.values.insert("whimsy.moment_place_told".into(),i64::try_from(told).expect("tellings fit"));
        let hops:Vec<_>=world.propagation.iter().map(|record|u32::from(record.hops)).collect();
        metrics.values.remove("propagation_hops_p50");
        if let Some(value)=percentile(&hops,50) {metrics.values.insert("propagation_hops_p50".into(),i64::from(value));}
        metrics.values.retain(|name,_|!name.starts_with("hidden_knowledge_ever_share."));
        metrics.values.extend(hidden_knowledge_reference(world,content));
        let hidden=content.facts.iter().find(|fact|fact.name=="hidden-water").map(|fact|fact.id);
        let told:BTreeSet<_>=world.propagation.iter().filter(|record|Some(record.key().kind)==hidden&&record.value!=0&&matches!(record.source(),a2_sim::Source::Told(_))).map(|record|(record.learner,record.key().a)).collect();
        metrics.values.insert("water.hidden.told".into(),told.len() as i64);
        metrics
    }

    #[test]
    fn propagation_hop_percentile_keeps_lower_rank_and_large_counts() {
        let mut counts=[0usize;256];
        assert_eq!(propagation_hops_p50(&counts,0),None);
        counts[0]=2;counts[255]=2;
        assert_eq!(propagation_hops_p50(&counts,4),Some(0));
        counts[255]=3;
        assert_eq!(propagation_hops_p50(&counts,5),Some(255));
        if usize::BITS>=64 {
            let large=usize::try_from(i64::MAX).unwrap();
            counts=[0;256];counts[1]=large/2;counts[254]=large-large/2;
            assert_eq!(propagation_hops_p50(&counts,large),Some(254));
        }
    }

    #[test]
    fn propagation_fusion_matches_independent_readers_in_complete_metrics() {
        use a2_sim::state::{FactKey,PropagationRecord,Source};
        let mut world=knowledge_world();world.time=a2_base::SimTime(5*1440);
        let location=world.content.locations.iter().find(|location|location.hidden).unwrap().id;
        let place=world.content.facts.iter().find(|fact|fact.name=="location-exists").unwrap().id;
        let water=world.content.facts.iter().find(|fact|fact.name=="hidden-water").unwrap().id;
        let moment=world.content.runtime.fact(a2_content::runtime::FactName::MomentPlace).unwrap();
        let record=|day:u32,learner,kind,a,value,source,hops|PropagationRecord::new(a2_base::SimTime(day*1440),PlayerId(learner),FactKey {kind,a,b:0},value,a2_base::Permille::ONE,source,hops);
        let records=vec![record(4,0,place,u32::from(location.0),1,Source::Observed,255),
            record(1,0,place,u32::from(location.0),1,Source::Told(PlayerId(1)),0),
            record(0,1,place,u32::from(location.0),0,Source::Observed,3),
            record(2,1,place,u32::from(location.0),1,Source::Observed,3),
            record(9,2,place,u32::from(location.0),1,Source::Observed,4),
            record(2,1,water,7,-1,Source::Told(PlayerId(0)),5),
            record(3,1,water,7,1,Source::Told(PlayerId(2)),6),
            record(3,1,water,8,1,Source::Told(PlayerId(2)),7),
            record(3,2,water,7,0,Source::Told(PlayerId(0)),8),
            record(3,2,water,7,1,Source::Observed,9),
            record(3,2,water,7,1,Source::Told(PlayerId(0)),9),
            record(3,0,moment,0,0,Source::Told(PlayerId(1)),10),
            record(3,0,moment,0,-1,Source::Told(PlayerId(1)),11),
            record(3,1,moment,0,1,Source::Observed,12)];
        let check=|world:&World,content:&Content| {
            let actual=measure(world,content);
            let expected=propagation_reference(world,content,actual.clone());
            assert_eq!(actual.values,expected.values);assert_eq!(actual.unavailable,expected.unavailable);
            assert_eq!(actual.unavailable.iter().filter(|name|name.as_str()=="propagation_hops_p50").count(),usize::from(world.propagation.is_empty()));
        };
        world.propagation=records.clone().into_iter().collect();
        check(&world,&world.content);
        assert_eq!(measure(&world,&world.content).values["water.hidden.told"],3);
        assert_eq!(measure(&world,&world.content).values["whimsy.moment_place_told"],2);
        world.propagation=records.iter().cloned().cycle().take(4101).collect();
        check(&world,&world.content);
        let mut absent=(*world.content).clone();absent.facts.retain(|fact|fact.name!="location-exists"&&fact.name!="hidden-water");
        check(&world,&absent);
        let mut empty_facts=(*world.content).clone();empty_facts.facts.clear();
        let empty=PropagationMetrics::read(&world,&empty_facts);
        assert_eq!(empty.hidden_knowledge,hidden_knowledge_reference(&world,&empty_facts));assert_eq!(empty.water_told,0);
        let mut empty_population=world.clone();empty_population.players=Default::default();
        assert_eq!(PropagationMetrics::read(&empty_population,&world.content).hidden_knowledge,hidden_knowledge_reference(&empty_population,&world.content));
        world.propagation.clear();check(&world,&world.content);
    }

    fn knowledge_world()->World {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=3;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),0);world.queue.clear();world.propagation.clear();world
    }

    #[test]
    fn hidden_knowledge_counts_first_positive_acquisitions_by_day_in_any_record_order() {
        use a2_sim::state::{FactKey,PropagationRecord,Source};
        let mut world=knowledge_world();world.time=a2_base::SimTime(5*1440);
        let hidden:Vec<_>=world.content.locations.iter().filter(|location|location.hidden).map(|location|location.id).take(2).collect();
        assert_eq!(hidden.len(),2);
        let fact=world.content.facts.iter().find(|fact|fact.name=="location-exists").unwrap().id;
        let learned=|day:u32,person:u32,location:a2_base::ids::LocationId,value:i32|PropagationRecord::new(a2_base::SimTime(day*1440),PlayerId(person),FactKey {kind:fact,a:u32::from(location.0),b:0},value,a2_base::Permille::ONE,Source::Observed,0);
        world.propagation=vec![learned(3,0,hidden[0],1),learned(1,0,hidden[0],1),learned(2,0,hidden[0],0),learned(0,1,hidden[0],2),learned(4,2,hidden[0],1),
            learned(2,0,hidden[1],1),learned(4,0,hidden[1],-1),learned(1,1,hidden[1],0),learned(9,2,hidden[1],1),learned(0,2,world.players[0].body.location,1)].into_iter().collect();
        world.players[1].life=a2_sim::state::Life::Dead {at:a2_base::SimTime(2*1440),event:a2_base::ids::EventId(0)};
        world.players[1].body.hp=0;
        let mut values=BTreeMap::new();hidden_knowledge(&world,&world.content,&mut values);
        assert_eq!(values,hidden_knowledge_reference(&world,&world.content));
        let shares=|location:a2_base::ids::LocationId|(0..=5).map(|day|values[&format!("hidden_knowledge_ever_share.{}.d{day}",world.content.locations[location.index()].name)]).collect::<Vec<_>>();
        assert_eq!(shares(hidden[0]),[333,666,666,666,1000,1000],"death and later false beliefs do not erase ever knowing");
        assert_eq!(shares(hidden[1]),[0,0,333,333,333,333],"future acquisitions and nonpositive beliefs do not count");
        world.propagation=world.propagation.iter_rev().collect();let mut reversed=BTreeMap::new();hidden_knowledge(&world,&world.content,&mut reversed);
        assert_eq!(values,reversed);
        let actual=measure(&world,&world.content);let mut reference=actual.clone();
        reference.values.retain(|name,_|!name.starts_with("hidden_knowledge_ever_share."));
        reference.values.extend(hidden_knowledge_reference(&world,&world.content));
        assert_eq!(actual.values,reference.values);assert_eq!(actual.unavailable,reference.unavailable);
    }

    #[test]
    fn hidden_knowledge_keeps_zero_shares_and_omits_unmeasurable_series() {
        let mut world=knowledge_world();world.time=a2_base::SimTime(2*1440);
        let mut values=BTreeMap::new();hidden_knowledge(&world,&world.content,&mut values);
        assert!(!values.is_empty());assert!(values.values().all(|share|*share==0));
        assert_eq!(values,hidden_knowledge_reference(&world,&world.content));
        let mut absent=(*world.content).clone();absent.facts.retain(|fact|fact.name!="location-exists");
        let mut values=BTreeMap::new();hidden_knowledge(&world,&absent,&mut values);
        assert_eq!(values,hidden_knowledge_reference(&world,&absent));assert!(values.is_empty());
        let mut visible=(*world.content).clone();for location in &mut visible.locations {location.hidden=false;}
        hidden_knowledge(&world,&visible,&mut values);
        assert_eq!(values,hidden_knowledge_reference(&world,&visible));assert!(values.is_empty());
        world.players=Default::default();hidden_knowledge(&world,&world.content,&mut values);
        assert_eq!(values,hidden_knowledge_reference(&world,&world.content));assert!(values.is_empty());
    }

    #[test]
    fn leisure_is_measured_by_who_returns_to_a_pastime_and_what_it_did_for_them() {
        use a2_sim::life::Earning;
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=5;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),0);world.queue.clear();
        let rule=|name:&str|u8::try_from(content.lifestyles.iter().position(|rule|content.traits[rule.earns.index()].name==name).unwrap()).unwrap();
        let had=|name:&str,days:u8|Earning {rule:rule(name),days,count:u16::from(days),last_day:0};
        let returns=content.leisure.returns_days;
        // Two go back to the bath, one of them to the tavern more; one fishes; one has only tried things; one is dead.
        let mut routines=vec![vec![had("bath-regular",returns)],vec![had("bath-regular",returns),had("tavern-regular",returns+1)],vec![had("angler",returns+2)],vec![had("bath-regular",returns-1),had("dice-regular",1)],vec![had("angler",returns)]];
        for (player,earning) in world.players.iter_mut().zip(&mut routines) {earning.sort_by_key(|entry|entry.rule);player.nerve.leisure.earning=earning.clone();player.nerve.leisure.days=10;}
        for (at,shaken) in [1,0,2,5,0].into_iter().enumerate() {world.players[at].nerve.leisure.shaken_days=shaken;}
        world.players[4].life=a2_sim::state::Life::Dead {at:world.time,event:a2_base::ids::EventId(0)};world.players[4].body.hp=0;
        let scarred=content.traits.iter().find(|def|def.name=="scarred").unwrap().id;
        world.players[3].nerve.leisure.lifestyle=vec![(scarred,1)];
        let values=measure(&world,&content).values;
        let read=|name:&str|values.get(name).copied();
        assert_eq!([read("leisure.returning"),read("leisure.returning_share_permille"),read("leisure.distinct_routines"),read("leisure.top_favourite_share_permille")],[Some(3),Some(750),Some(3),Some(333)]);
        assert_eq!([read("leisure.favourite.bath"),read("leisure.favourite.evening-drinking"),read("leisure.favourite.fishing"),read("leisure.returned_to.bath"),read("leisure.favourite.dice")],[Some(1),Some(1),Some(1),Some(2),Some(0)]);
        // The dead count toward how days were begun: 3 shaken days of 40 for those who went back to something, 5 of 10 for the one who did not.
        assert_eq!([read("leisure.shaken_days_share_permille.with_pastime"),read("leisure.shaken_days_share_permille.without_pastime")],[Some(75),Some(500)]);
        assert_eq!([read("leisure.lifestyle.scarred"),read("leisure.lifestyle.angler"),read("leisure.lifestyle_holders_share_permille")],[Some(1),Some(0),Some(250)]);
        let bare=Content::empty("no leisure");
        assert!(measure(&crate::test_run::told_world(&bare,&a2_battle::BattlePack::default(),0),&bare).values.keys().all(|name|!name.starts_with("leisure.")),"a pack with no pastimes measures none of it");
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
    fn people_are_counted_by_the_style_they_fight_in_and_fights_by_how_each_style_fared() {
        let world=encounter_world(2,true);
        let measured=measure(&world,&world.content);
        let doctrine=|id:PlayerId|world.battle.doctrines[world.fighting_doctrine(id).index()].name.clone();
        // Everyone who can be given a style has a count, whether or not anyone fights that way.
        for style in &world.content.styles {for measure in ["style","fights.style","deaths.style","flights.style","wins.style"] {assert!(measured.values.contains_key(&format!("{measure}.{}",style.fights_as)),"{measure}.{}",style.fights_as);}}
        assert!(measured.values.contains_key("style.adventurer"));
        // The one who lived is counted where they would fight now; the dead are not.
        let living:i64=measured.values.iter().filter(|(name,_)|name.starts_with("style.")).map(|(_,count)|*count).sum();
        assert_eq!((living,measured.values[&format!("style.{}",doctrine(PlayerId(1)))]>=1),(1,true));
        // One fight entered by two: one death, and the other left it.
        let sum=|measure:&str|measured.values.iter().filter(|(name,_)|name.starts_with(&format!("{measure}.style."))).map(|(_,count)|*count).sum::<i64>();
        assert_eq!((sum("fights"),sum("deaths"),sum("flights"),sum("wins")),(2,1,1,0));
        let by_weapon=|measure:&str|measured.values.iter().filter(|(name,_)|name.starts_with(&format!("{measure}.weapon."))).map(|(_,count)|*count).sum::<i64>();
        assert_eq!((by_weapon("fights"),by_weapon("deaths")),(2,1));
        assert_eq!((measured.values["fights.afraid"],measured.values["deaths.afraid"]),(0,0));
        // A world with no fights in it has no styles to count.
        let empty_content=Content::empty("no fights");
        assert!(!measure(&crate::test_run::told_world(&empty_content,&a2_battle::BattlePack::default(),0),&empty_content).values.keys().any(|name|name.starts_with("style.")));
    }

    #[test]
    fn variant_encounters_and_losses_are_counted_from_the_fight_setup() {
        let mut world=encounter_world(1,false);
        let alpha=u16::try_from(world.battle.statuses.iter().position(|status|status.name=="alpha-presence").unwrap()).unwrap();
        let chief=u16::try_from(world.battle.statuses.iter().position(|status|status.name=="chief-presence").unwrap()).unwrap();
        let (_,source)=crate::test_run::twelve_days();
        let fight=source.fights.iter().find(|fight|!fight.setup.combatants.iter().any(|combatant|combatant.start_statuses.iter().any(|(status,_)|*status==a2_battle::ids::StatusId(alpha)))).expect("a kept fight without an alpha").clone();
        world.fights.push(fight);
        let monster=world.fights[0].setup.combatants.iter_mut().find(|combatant|combatant.side==a2_sim::bridge::MONSTERS).unwrap();
        monster.start_statuses.push((a2_battle::ids::StatusId(alpha),1));
        let measured=measure(&world,&world.content);
        assert_eq!((measured.values["variants.encounters.alpha"],measured.values["variants.encounters.chief"]),(1,0));
        assert_eq!((measured.values["variants.losses.alpha"],measured.values["variants.losses.chief"]),(0,0));
        world.fights[0].result=a2_sim::bridge::FightResult::Defeated;
        world.fights[0].setup.combatants.iter_mut().find(|combatant|combatant.side==a2_sim::bridge::MONSTERS).unwrap().start_statuses.push((a2_battle::ids::StatusId(chief),1));
        let lost=measure(&world,&world.content);
        assert_eq!((lost.values["variants.encounters.alpha"],lost.values["variants.encounters.chief"]),(1,1));
        assert_eq!((lost.values["variants.losses.alpha"],lost.values["variants.losses.chief"]),(1,1));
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
        // The hunt was a turn given from outside the world, and what it rested on was read all the same.
        assert_eq!(measured.values["misinformation_injured_episodes"],1);
        assert_eq!(measured.values["misinformation_harm_attribution_unknown_episodes"],0);
        assert_eq!(measured.values["misinformation_recorded_context_coverage_permille"],1000);
        let empty_content=Content::empty("no encounters");let empty=measure(&crate::test_run::told_world(&empty_content,&a2_battle::BattlePack::default(),0),&empty_content);
        assert_eq!(empty.values["normal_encounter_participant_attempts"],0);
        assert!(!empty.values.contains_key("normal_encounter_death_rate_permille"));
        assert!(empty.unavailable.iter().any(|name|name=="normal_encounter_death_rate_permille"));
        assert_eq!(empty.values["misinformation_injured_episodes"],0);
        assert!(!empty.values.contains_key("misinformation_recorded_context_coverage_permille"));
        assert!(empty.unavailable.iter().any(|name|name=="misinformation_recorded_context_coverage_permille"));
    }

    #[test]
    fn injured_external_party_members_have_a_recorded_belief_context_and_no_wrong_belief_to_blame() {
        let world=encounter_world(2,true);
        assert!(!world.players[0].is_alive());assert!(world.players[1].is_alive());
        assert_eq!(world.players[1].body.hp,world.players[1].body.hp_max);assert!(world.players[1].fighting.injuries.is_empty());
        // The leader's hunt came from an external controller. Its beliefs were read as a native decision's are, so the
        // casualty's injury has a context and nobody's is of unknown attribution; the companion routed without taking damage.
        let unknown=world.chronicle.held(..).filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::MisinformationAttributionUnknown)).collect::<Vec<_>>();
        assert!(unknown.is_empty());
        let harmed=i64::try_from(world.players.iter().filter(|player|!player.is_alive()||player.body.hp<player.body.hp_max||!player.fighting.injuries.is_empty()).count()).unwrap();
        let measured=measure(&world,&world.content);
        assert_eq!(measured.values["misinformation_injured_episodes"],harmed);
        assert_eq!(measured.values["misinformation_caused_harms"],0);
        assert_eq!(measured.values["misinformation_harm_attribution_unknown_episodes"],0);
        assert_eq!(measured.values["misinformation_recorded_context_coverage_permille"],1000);
        assert!(!measured.unavailable.iter().any(|name|name=="misinformation_caused_harms"));
        let restored=World::restore(&world.content,battle_pack(),&world.snapshot()).unwrap().told_in(world.telling.clone());
        assert_eq!(measure(&restored,&restored.content).values,measured.values);
    }

    #[test]
    fn the_water_is_measured_from_what_each_water_gave_and_what_each_angler_did_with_it() {
        use a2_base::ids::{EventId,LocationId,WaterId};
        use a2_sim::life::{Angling,WaterState,WaterTally};
        use a2_sim::state::{ChronicleEvent,FactKey,PropagationRecord,Source};
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=4;
        let king=content.fish.iter().find(|fish|fish.named).expect("the pack has a named fish").item;
        let water=|id:u16,named_fish|a2_content::WaterDef {id:WaterId(id),name:format!("water {id}"),location:LocationId(0),hidden:id==1,describe:String::new(),stock_per_day:10,named_fish,catches:vec![a2_content::CatchDef {fish:king,weight:1000,min_proficiency:0,hours:None,weather:None,bait:None}]};
        content.waters=vec![water(0,Some(king)),water(1,None)];
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();world.propagation.clear();
        let mut caught=[[0u32;5];6];caught[a2_content::ItemRarity::Poor as usize]=[4,3,0,0,0];caught[a2_content::ItemRarity::Rare as usize][4]=2;
        world.waters=vec![WaterState {stock:3,tally:WaterTally {hours:30,empty:21,caught,hooked:3,lost:2,landed:1}},
            WaterState {stock:10,tally:WaterTally {hours:5,empty:4,caught:{let mut pool=[[0u32;5];6];pool[a2_content::ItemRarity::Poor as usize][1]=1;pool},hooked:0,lost:0,landed:0}}].into();
        world.players[0].larder.angling=Angling {hours:20,caught:7,traded:3,to_cooks:2,sold:4,earned:55,records:Vec::new()};
        world.players[1].larder.angling=Angling {hours:15,caught:3,traded:0,to_cooks:0,sold:3,earned:9,records:Vec::new()};
        let kind=|name:&str|content.chronicle_kinds.iter().find(|definition|definition.name==name).unwrap().id;
        let event=|id:u32,name:&str,actors:&[u32]|ChronicleEvent {id:EventId(id),time:a2_base::SimTime(10),kind:kind(name),actors:actors.iter().copied().map(PlayerId).collect(),location:LocationId(0),reasons:vec![],item:None,commitment:None,value:1,expedition:None,fact:None,second:None};
        world.chronicle=vec![event(0,"hidden-water-found",&[0]),event(1,"water-secret-sold",&[0,1])].into();
        let secret=FactKey {kind:content.facts.iter().find(|fact|fact.name=="hidden-water").unwrap().id,a:1,b:0};
        let learned=|learner:u32,source|PropagationRecord::new(a2_base::SimTime(10),PlayerId(learner),secret,1,a2_base::Permille::ONE,source,1);
        // Found by one, told to two, one of whom heard it twice.
        world.propagation=vec![learned(0,Source::Observed),learned(1,Source::Told(PlayerId(0))),learned(2,Source::Told(PlayerId(1))),learned(2,Source::Told(PlayerId(0)))].into_iter().collect();
        let measured=measure(&world,&content).values;
        let read=|name:&str|measured[&format!("water.{name}")];
        assert_eq!((read("hours"),read("empty_hours"),read("people_who_fished")),(35,25,2));
        assert_eq!((read("caught"),read("caught.rarity.poor"),read("caught.rarity.rare"),read("caught.rarity.common")),(10,8,2,0));
        assert_eq!([1,2,3,4,5].map(|grade|read(&format!("caught.grade.{grade}"))),[4,4,0,0,2]);
        assert_eq!((read("traded"),read("traded_to_cooks"),read("people_who_traded_fish"),read("sold_to_vendors"),read("col_from_vendors")),(3,2,1,7,64));
        assert_eq!((read("hidden.found"),read("hidden.told"),read("hidden.sold")),(1,2,1));
        let fish=&content.items[king.index()].name;
        assert_eq!((read("named.hooked"),read("named.lost"),read("named.landed"),read(&format!("named.{fish}.landed"))),(3,2,1,1));
    }

    #[test]
    fn the_floors_own_waters_give_fish_to_a_beginner_with_a_bare_line() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        // The queue is emptied below, and where a pack has rules for eating a person arrives
        // fed with that condition's end waiting in it, so this one has none.
        content.population.count=1;content.fare=None;
        let pond=content.waters.iter().find(|water|!water.hidden&&content.locations[water.location.index()].safe).expect("the floor has a water inside a town's walls").clone();
        let mut world=crate::test_run::told_world(&content,battle_pack(),3);world.setup_external(PlayerId(0),0).unwrap();world.queue.clear();
        world.players[0].body.location=pond.location;
        for _ in 0..3 {
            world.pending=Some(PendingDecision {player:PlayerId(0),seq:0,attempt:0});
            assert!(world.submit_external(PlayerId(0),Turn {acts:vec![],action:Action::Fish {water:pond.id,hours:6}}).action_failure.is_none());
            world.advance_until_external();
        }
        world.validate_invariants().unwrap();
        let measured=measure(&world,&world.content).values;
        let landed=measured["water.caught"];
        assert_eq!((measured["water.hours"],measured["water.people_who_fished"]),(18,1));
        assert!(landed>0&&landed+measured["water.empty_hours"]==18,"{landed} fish in eighteen hours");
        // Nobody starts with a rod or the skill: what comes up is what a bare line and no practice can hold.
        assert_eq!(landed,measured["water.caught.grade.1"]+measured["water.caught.grade.2"]);
        assert_eq!(i64::from(world.players[0].larder.pantry.iter().filter(|held|content.fish.iter().any(|fish|fish.item==held.kind)).map(|held|u32::from(held.qty)).sum::<u32>()),landed);
        assert_eq!(i64::from(world.waters[pond.id.index()].stock),i64::from(pond.stock_per_day)-landed,"and the water is that much thinner until tomorrow");
    }

    #[test]
    fn each_floor_has_its_own_clear_day_and_the_plain_one_stays_the_first_floors() {
        use a2_base::{SimTime,ids::{BossId,EventId}};
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;
        // Of the floors the pack is built from the table keeps the first, so that the floor
        // above it is the one written here: its boss a second boss; a third boss is no floor's.
        content.floors.truncate(1);
        let first=content.floors[0].boss.unwrap();let (second,stray)=(BossId(first.0+1),BossId(first.0+2));
        content.floors.push(a2_content::FloorDef {number:2,locations:Vec::new(),monsters:Vec::new(),boss:Some(second),items:Vec::new(),vendors:Vec::new(),quests:Vec::new()});
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),0);world.chronicle.clear();
        let none=measure(&world,&content);
        assert_eq!(none.values["floors_cleared"],0);
        assert!(!none.values.contains_key("clear_day"));
        for name in ["clear_day","clear_day.floor1","clear_day.floor2"] {assert!(none.unavailable.iter().any(|missing|missing==name),"{name} could not be measured");}
        let recorded=|id:u32,day:u32,kind:&str,boss:BossId|a2_sim::state::ChronicleEvent {id:EventId(id),time:SimTime(day*1440),kind:content.chronicle_kinds.iter().find(|definition|definition.name==kind).unwrap().id,
            actors:vec![PlayerId(0)],location:content.population.start,reasons:vec![],item:None,commitment:None,value:i32::from(boss.0),expedition:None,fact:None,second:None};
        // A retreat from the first floor's boss; the stray boss beaten on day 2; the first floor
        // cleared on day 5; two retreats from the second floor's boss, which falls on day 9.
        world.chronicle=vec![recorded(0,1,"boss-retreat",first),recorded(1,2,"boss-cleared",stray),recorded(2,5,"boss-cleared",first),recorded(3,6,"boss-retreat",second),recorded(4,7,"boss-retreat",second),recorded(5,9,"boss-cleared",second)].into();
        world.time=SimTime(10*1440);
        let both=measure(&world,&content);
        assert_eq!((both.values["clear_day"],both.values["clear_day.floor1"],both.values["clear_day.floor2"],both.values["floors_cleared"]),(5,5,9,2));
        assert_eq!((both.values["failed_boss_attempts"],both.values["failed_boss_attempts.floor1"],both.values["failed_boss_attempts.floor2"]),(3,1,2));
        assert!(!both.unavailable.iter().any(|missing|missing.starts_with("clear_day")));
        world.chronicle.truncate(5);
        let lower=measure(&world,&content);
        assert_eq!((lower.values["clear_day"],lower.values["floors_cleared"]),(5,1));
        assert!(lower.unavailable.iter().any(|missing|missing=="clear_day.floor2")&&!lower.unavailable.iter().any(|missing|missing=="clear_day"));
    }

    #[test]
    fn earned_evidence_matches_reader_for_dense_and_anomalous_histories() {
        use a2_base::ids::EventId;
        assert_eq!(std::mem::size_of::<Option<bool>>(),1);
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=1;content.population.cast=false;
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);world.chronicle.clear();
        let earned=content.chronicle_kinds.iter().find(|kind|kind.name=="lifestyle-earned").unwrap().id;
        let other=content.chronicle_kinds.iter().find(|kind|kind.name=="intimacy-shared").unwrap().id;
        for id in 0..4 {
            world.chronicle.push(a2_sim::ChronicleEvent {id:EventId(id),time:a2_base::SimTime(id*10),kind:if id%2==0 {earned}else{other},actors:vec![],location:content.population.start,item:None,commitment:None,fact:None,value:0,second:None,reasons:vec![],expedition:None});
        }
        let check=|world:&World,fast:bool,expected:Vec<Option<bool>>| {
            let mut evidence=EarnedEvidence::new(world,&content);
            for (position,event) in world.chronicle.held(..).enumerate() {evidence.observe(position,&event);}
            assert_eq!(evidence.positions.as_ref().is_some_and(|positions|positions.len()==world.chronicle.len()),fast);
            let mut reader=world.chronicle.reader();
            let oracle:Vec<_>=(0..world.chronicle.len()).map(|position|reader.get(position).map(|event|Some(event.kind)==Some(earned))).collect();
            assert_eq!(oracle,expected);
            assert_eq!(evidence.finish(world),oracle);
            let mut literal=world.clone();literal.chronicle.unseal();
            let mut literal_reader=literal.chronicle.reader();
            let literal_evidence:Vec<_>=(0..literal.chronicle.len()).map(|position|literal_reader.get(position).map(|event|Some(event.kind)==Some(earned))).collect();
            let mut batch=EarnedEvidence::new(world,&content);
            if let a2_model::chronicle::UnsealedChronicleView::Reconstructed(view)=world.chronicle.unsealed_view() {batch.reconstruct(view.len());}
            for (position,event) in world.chronicle.held(..).enumerate() {batch.observe(position,&event);}
            assert_eq!(batch.finish(world),literal_evidence);
            let actual=std::panic::catch_unwind(||measure_recognised_with_unsealed_evidence(world,&content,&Recognised::default(),world.chronicle.unsealed_view()));
            let expected=std::panic::catch_unwind(||measure(&literal,&content));
            match (actual,expected) {
                (Ok(actual),Ok(expected))=>{assert_eq!(actual.values,expected.values);assert_eq!(actual.unavailable,expected.unavailable);},
                (Err(actual),Err(expected))=>{
                    let message=|failure:Box<dyn std::any::Any+Send>|failure.downcast_ref::<String>().cloned().or_else(||failure.downcast_ref::<&str>().map(|text|(*text).to_owned())).unwrap();
                    assert_eq!(message(actual),message(expected));
                },
                _=>panic!("batch and literal metrics differ in whether they fail"),
            }
            if world.chronicle.held(..).enumerate().all(|(position,event)|event.id.index()==position) {
                let actual=measure_recognised_using(world,&content,&Recognised::default(),true);
                let reference=measure_recognised_using(world,&content,&Recognised::default(),false);
                assert_eq!(actual.values,reference.values);
                assert_eq!(actual.unavailable,reference.unavailable);
            }
        };
        check(&world,true,vec![Some(true),Some(false),Some(true),Some(false)]);
        let whole=measure(&world,&content);
        let mut sealed=world.clone();sealed.chronicle.seal(2,|_|false);sealed.chronicle.seal(4,|_|false);
        check(&sealed,true,vec![Some(true),Some(false),Some(true),Some(false)]);
        let measured=measure(&sealed,&content);
        assert_eq!(measured.values,whole.values);assert_eq!(measured.unavailable,whole.unavailable);
        let mut retained=world.clone();retained.chronicle.seal(2,|event|event.id==EventId(0));retained.chronicle[0].kind=other;
        check(&retained,false,vec![Some(false),Some(false),Some(true),Some(false)]);
        let mut shared=world.clone();shared.chronicle=shared.chronicle.copy();
        check(&shared,false,vec![Some(true),Some(false),Some(true),Some(false)]);
        let mut shared_sealed=sealed.clone();shared_sealed.chronicle.seal(4,|_|false);shared_sealed.chronicle=shared_sealed.chronicle.copy();
        check(&shared_sealed,true,vec![Some(true),Some(false),Some(true),Some(false)]);
        let mut shared_retained=retained.clone();shared_retained.chronicle=shared_retained.chronicle.copy();
        check(&shared_retained,false,vec![Some(false),Some(false),Some(true),Some(false)]);
        let mut shifted=world.clone();for event in shifted.chronicle.iter_mut() {event.id.0+=1;}
        check(&shifted,false,vec![Some(true),Some(false),Some(true),Some(false)]);
        let mut sparse=shifted.clone();sparse.chronicle.seal(2,|_|false);
        check(&sparse,false,vec![None,Some(true),Some(true),Some(false)]);
        let mut duplicate=world.clone();
        duplicate.chronicle.iter_mut().nth(1).unwrap().id=EventId(0);
        duplicate.chronicle.seal(2,|_|false);
        check(&duplicate,false,vec![Some(true),Some(false),Some(true),Some(false)]);
    }

    #[test]
    fn batch_lifestyle_evidence_matches_literal_unseal_after_retained_edit() {
        use a2_base::ids::EventId;
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=1;content.population.cast=false;
        let earned=content.chronicle_kinds.iter().find(|kind|kind.name=="lifestyle-earned").unwrap().id;
        let other=content.chronicle_kinds.iter().find(|kind|kind.name=="intimacy-shared").unwrap().id;
        content.chronicle_kinds[earned.index()].significance=3000;
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);world.chronicle.clear();
        let way=i32::from(content.traits.iter().find(|definition|definition.name=="bath-regular").unwrap().id.0);
        world.chronicle.push(a2_sim::ChronicleEvent {id:EventId(0),time:a2_base::SimTime(1440),kind:earned,actors:vec![PlayerId(0)],location:content.population.start,item:None,commitment:None,fact:None,value:way,second:None,reasons:vec![],expedition:None});
        world.time=a2_base::SimTime(25*1440);
        world.chronicle.seal(1,|_|true);world.chronicle[0].kind=other;
        let mut literal=world.clone();literal.chronicle.unseal();
        let key="leisure.biographies_with_lifestyle_permille";
        let expected=measure(&literal,&content).values[key];
        assert_eq!(expected,1000);
        assert_eq!(measure(&world,&content).values[key],0);
        let actual=measure_recognised_with_unsealed_evidence(&world,&content,&Recognised::default(),world.chronicle.unsealed_view());
        let bound=measure_batch(&a2_sim::world::BatchChronicle::new(&world),&Recognised::default());
        assert_eq!(bound.values,actual.values);assert_eq!(bound.unavailable,actual.unavailable);
        assert_eq!(actual.values[key],expected);
        let expected_all=measure(&literal,&content);
        assert_eq!(actual.values,expected_all.values);
        assert_eq!(actual.unavailable,expected_all.unavailable);
        let mut shared=world.clone();shared.chronicle=shared.chronicle.copy();
        let mut shared_literal=shared.clone();shared_literal.chronicle.unseal();
        let shared_expected=measure(&shared_literal,&content);
        let shared_actual=measure_recognised_with_unsealed_evidence(&shared,&content,&Recognised::default(),shared.chronicle.unsealed_view());
        let shared_bound=measure_batch(&a2_sim::world::BatchChronicle::new(&shared),&Recognised::default());
        assert_eq!(shared_bound.values,shared_actual.values);assert_eq!(shared_bound.unavailable,shared_actual.unavailable);
        assert_eq!(shared_actual.values,shared_expected.values);
        assert_eq!(shared_actual.unavailable,shared_expected.unavailable);
        let mut empty=content.clone();empty.pastimes.clear();
        let actual=measure_recognised_with_unsealed_evidence(&world,&empty,&Recognised::default(),world.chronicle.unsealed_view());
        let expected=measure(&literal,&empty);
        assert_eq!(actual.values,expected.values);
        assert_eq!(actual.unavailable,expected.unavailable);
    }

    #[test]
    fn earned_evidence_matches_frozen_history() {
        use a2_base::ids::EventId;
        let content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);
        let earned=content.chronicle_kinds.iter().find(|kind|kind.name=="lifestyle-earned").unwrap().id;
        let events=(0..a2_sim::state::CHUNK_EVENTS).map(|id|a2_sim::ChronicleEvent {id:EventId(id as u32),time:a2_base::SimTime(id as u32),kind:earned,actors:vec![],location:content.population.start,item:None,commitment:None,fact:None,value:0,second:None,reasons:vec![],expedition:None}).collect();
        world.chronicle=a2_sim::state::ChronicleLog::frozen([events]);
        let mut evidence=EarnedEvidence::new(&world,&content);
        for (position,event) in world.chronicle.held(..).enumerate() {evidence.observe(position,&event);}
        let mut reader=world.chronicle.reader();
        let oracle=(0..world.chronicle.len()).map(|position|reader.get(position).map(|event|event.kind==earned)).collect::<Vec<_>>();
        assert_eq!(evidence.finish(&world),oracle);
    }

    #[test]
    fn relationship_metrics_count_receipts_false_claims_and_remarried_couples() {
        use a2_base::ids::{CommitmentId,EventId,MarriageId};
        use a2_protocol::{Reason,ReasonRef};
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=5;
        content.chronicle_kinds.iter_mut().find(|kind|kind.name=="lifestyle-earned").unwrap().significance=3000;
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);world.chronicle.clear();
        let bath=i32::from(content.traits.iter().find(|definition|definition.name=="bath-regular").unwrap().id.0);
        for (name,actors,bond,value) in [
            ("wedding",vec![0,1],Some(MarriageId(0)),0),("separated",vec![0,1],Some(MarriageId(0)),0),
            ("wedding",vec![0,2],Some(MarriageId(1)),0),("widowed",vec![0,2],Some(MarriageId(1)),0),
            ("wedding",vec![0,3],Some(MarriageId(2)),0),("intimacy-shared",vec![0,3],None,0),
            ("affair-accused",vec![1,0,2],None,0),("affair-accused",vec![1,0,3],None,1),
            ("fidelity-breached",vec![0,2],Some(MarriageId(0)),0),("affair-accused",vec![1,0,2],None,0),
            ("lifestyle-earned",vec![4],None,bath),("intimacy-shared",vec![0,3],None,0),
        ] {
            let value=bond.map_or(value,|bond|i32::try_from(bond.0).unwrap());
            let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
            world.chronicle.push(a2_sim::ChronicleEvent {id,time:a2_base::SimTime(id.0*1440),kind:content.chronicle_kinds.iter().find(|definition|definition.name==name).unwrap().id,
                actors:actors.into_iter().map(PlayerId).collect(),location:content.population.start,reasons:Vec::new(),item:None,commitment:Some(CommitmentId(id.0)),fact:None,value,second:None,expedition:None});
        }
        let dwelling=content.dwellings[0].id;
        let impression=content.impressions[0].id;
        for (name,actor,value) in [("travel-arrived",0,0),("travel-arrived",0,0),("moment-found",0,0),
            ("moment-echo",1,0),("upgrade",0,1),("upgrade",0,0),("npc-upgrade",1,1),
            ("home-taken",0,i32::from(dwelling.0)),("household-formed",1,i32::from(dwelling.0))] {
            let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
            let reasons=if name=="travel-arrived" {vec![Reason {reference:ReasonRef::Impression {impression,about:PlayerId(1)},weight:1};2]} else {Vec::new()};
            world.chronicle.push(a2_sim::ChronicleEvent {id,time:a2_base::SimTime(id.0*1440),kind:content.chronicle_kinds.iter().find(|definition|definition.name==name).unwrap().id,
                actors:vec![PlayerId(actor)],location:content.population.start,reasons,item:None,commitment:None,fact:None,value,second:None,expedition:None});
        }
        world.time=a2_base::SimTime(25*1440);
        let whole=measure(&world,&content);
        let reference=|world:&World,measured:&Metrics| {
            let mut values=measured.values.clone();
            values.retain(|name,_|!name.starts_with("leisure."));
            leisure(world,&content,&mut values,&Recognised::default(),&crate::history::significance_scores(world,&content),EarnedEvidence {earned:content.chronicle_kinds.iter().find(|kind|kind.name=="lifestyle-earned").map(|kind|kind.id),positions:None,reconstructed_len:None},None,None);
            assert_eq!(measured.values,values);
        };
        reference(&world,&whole);
        assert!(whole.values["leisure.biographies_with_lifestyle_permille"]>0);
        world.chronicle.seal(4,|event|event.id==EventId(1));world.chronicle.seal(21,|_|false);
        let sealed=measure(&world,&content);
        reference(&world,&sealed);
        assert_eq!(sealed.values["leisure.biographies_with_lifestyle_permille"],whole.values["leisure.biographies_with_lifestyle_permille"]);
        assert_eq!(sealed.values,whole.values);assert_eq!(sealed.unavailable,whole.unavailable);
        let values=whole.values;
        assert_eq!((values["relationships.marriages"],values["relationships.remarriages"]),(3,2));
        assert_eq!((values["relationships.accusations"],values["relationships.false_accusations"]),(3,2));
        assert_eq!((values["relationships.intimacy"],values["relationships.separations"],values["relationships.widowhood"]),(2,1,1));
        assert_eq!(values["relationships.fidelity_breaches"],1);
        assert_eq!((values["upgrades_by_players"],values["upgrades_by_npcs"]),(1,1));
        assert_eq!((values["whimsy.moments_found"],values["whimsy.moment_echoes"]),(1,1));
        assert_eq!((values["whimsy.wanderers_moments_per_week_permille"],values["whimsy.stayers_moments_per_week_permille"]),(280,280));
        assert_eq!(values[&format!("home.ever_held.{}",content.dwellings[0].name)],1);
        assert_eq!(values[&format!("impressions.named_by_events.{}",content.impressions[0].name)],2);
    }

    #[test]
    fn impression_metrics_count_the_share_of_the_living_holding_each_and_the_events_naming_it() {
        use a2_base::ids::EventId;
        use a2_protocol::{Impression,Reason,ReasonRef};
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=4;content.population.cast=false;
        let (first,second)=(content.impressions[0].clone(),content.impressions[1].clone());
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);world.chronicle.clear();
        // One of four holds the first impression of two different people; another holds the second.
        for (holder,held,about) in [(0,first.id,1),(0,first.id,2),(3,second.id,1)] {
            world.players[holder].impressions.push(Impression {impression:held,about:PlayerId(about),support:[None;a2_protocol::IMPRESSION_SUPPORT]});
        }
        let kind=content.chronicle_kinds[0].id;
        // Two events name the first impression (one twice over), none names the second.
        for (index,named) in [vec![first.id],vec![first.id,first.id],vec![]].into_iter().enumerate() {
            let id=EventId(u32::try_from(index).unwrap());
            world.chronicle.push(a2_sim::ChronicleEvent {id,time:a2_base::SimTime(id.0*1440),kind,actors:vec![PlayerId(0)],location:content.population.start,
                reasons:named.into_iter().map(|impression|Reason {reference:ReasonRef::Impression {impression,about:PlayerId(1)},weight:-100}).collect(),
                item:None,commitment:None,fact:None,value:0,second:None,expedition:None});
        }
        let values=measure(&world,&content).values;
        let living=i64::try_from(world.players.iter().filter(|player|player.is_alive()).count()).unwrap();
        assert_eq!(values[&format!("impressions.holders_permille.{}",first.name)],1000/living);
        assert_eq!(values[&format!("impressions.holders_permille.{}",second.name)],1000/living);
        assert_eq!((values[&format!("impressions.named_by_events.{}",first.name)],values[&format!("impressions.named_by_events.{}",second.name)]),(2,0));
    }

    #[test]
    fn reused_clears_match_reader_oracle_for_metrics_and_biographies() {
        use a2_base::{SimTime,ids::{BossId,EventId}};
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;content.population.cast=false;
        let boss=content.floors[0].boss.unwrap();
        let unknown=(0..=u16::MAX).map(BossId).find(|boss|crate::floors::of_boss(&content,*boss).is_none()).unwrap();
        let kind=content.chronicle_kinds.iter().find(|kind|kind.name=="boss-cleared").unwrap().id;
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);world.chronicle.clear();
        for (id,value,actors) in [(0,i32::from(boss.0),vec![PlayerId(0)]),(1,i32::from(boss.0),vec![PlayerId(1)]),(2,i32::from(unknown.0),vec![]),(3,-1,vec![]),(4,65536,vec![])] {
            world.chronicle.push(a2_sim::ChronicleEvent {id:EventId(id),time:SimTime((5-id)*1440),kind,actors,location:content.population.start,reasons:vec![],item:None,commitment:None,value,expedition:None,fact:None,second:None});
        }
        world.time=SimTime(6*1440);
        let mut sealed=world.clone();sealed.chronicle.seal(3,|event|event.id==EventId(1));sealed.chronicle.seal(5,|_|false);
        let mut retained=world.clone();retained.chronicle.seal(5,|event|event.id==EventId(0)||event.id==EventId(3));
        for source in [&world,&sealed,&retained] {
            let mut reader=source.chronicle.reader();
            let mut oracle=Vec::new();
            for position in 0..source.chronicle.len() {
                let event=reader.get(position).unwrap();
                if event.kind!=kind {continue;}
                let Some(boss)=u16::try_from(event.value).ok().map(BossId) else {continue;};
                let Some(floor)=crate::floors::of_boss(&content,boss) else {continue;};
                if oracle.iter().all(|clear:&crate::floors::Clear|clear.floor!=floor.number) {oracle.push(crate::floors::Clear {floor:floor.number,boss,time:event.time,event:event.id});}
            }
            assert_eq!(oracle.len(),1);assert_eq!(oracle[0].event,EventId(0));
            assert_eq!(crate::floors::clears(source,&content),oracle);
            let compare=|clears:&[crate::floors::Clear]| {
                let scores=crate::history::significance_scores(source,&content);
                let expected=crate::biography::BiographyIndex::with(source,&content,&scores,&[],&[]);
                let actual=crate::biography::BiographyIndex::with_clears_view(source,&content,&scores,&[],&[],clears,None);
                for player in source.players.iter().map(|player|player.id) {
                    assert_eq!(actual.lines(player),expected.lines(player));
                    assert_eq!(actual.chapters(player),expected.chapters(player));
                    assert_eq!(actual.opening(player),expected.opening(player));
                    assert_eq!(actual.closing(player),expected.closing(player));
                    assert_eq!(actual.nerve(player),expected.nerve(player));
                }
                let actual=measure_recognised_impl(source,&content,&Recognised::default(),true,None,false,false,None);
                let expected=measure_recognised_impl(source,&content,&Recognised::default(),true,None,true,true,None);
                assert_eq!(actual.values,expected.values);assert_eq!(actual.unavailable,expected.unavailable);
            };
            compare(&oracle);
            crate::frozen::scoped(|| {compare(&oracle);assert_eq!(crate::floors::clears(source,&content),oracle);});
            crate::frozen::scoped(|| {
                let cached=crate::frozen::clears(source,Vec::new);
                assert!(cached.is_empty());compare(&cached);
                assert!(crate::floors::clears(source,&content).is_empty());
            });
        }
    }

    #[test]
    fn collected_floor_clears_match_independent_reader_and_full_metrics() {
        use a2_base::{SimTime,ids::{BossId,ChronicleKindId,EventId}};
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;content.population.cast=false;
        content.floors.truncate(1);
        let first=content.floors[0].boss.unwrap();
        let second=(0..=u16::MAX).map(BossId).find(|boss|*boss!=first).unwrap();
        let stray=(0..=u16::MAX).map(BossId).find(|boss|*boss!=first&&*boss!=second).unwrap();
        let mut floor=content.floors[0].clone();floor.number=2;floor.boss=Some(second);content.floors.push(floor);
        let kind=content.chronicle_kinds.iter().find(|kind|kind.name=="boss-cleared").unwrap().id;
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);world.chronicle.clear();
        let mut duplicate=content.chronicle_kinds[kind.index()].clone();duplicate.id=ChronicleKindId(content.chronicle_kinds.len() as u16);
        let duplicate_kind=duplicate.id;content.chronicle_kinds.push(duplicate);
        for (id,event_kind,value,day) in [(0,duplicate_kind,i32::from(first.0),1),(1,kind,-1,2),(2,kind,65536,3),
            (3,kind,i32::from(stray.0),4),(4,kind,i32::from(second.0),8),(5,kind,i32::from(first.0),6),
            (6,kind,i32::from(second.0),5),(7,kind,i32::from(first.0),4)] {
            world.chronicle.push(a2_sim::ChronicleEvent {id:EventId(id),time:SimTime(day*1440),kind:event_kind,actors:vec![],location:content.population.start,reasons:vec![],item:None,commitment:None,value,expedition:None,fact:None,second:None});
        }
        world.time=SimTime(10*1440);
        let check=|source:&World,content:&Content| {
            let cleared=content.chronicle_kinds.iter().find(|kind|kind.name=="boss-cleared").map(|kind|kind.id);
            let mut reader=source.chronicle.reader();let mut oracle:Vec<crate::floors::Clear>=Vec::new();
            for position in 0..source.chronicle.len() {
                let event=reader.get(position).unwrap();
                if Some(event.kind)!=cleared {continue;}
                let Some(boss)=u16::try_from(event.value).ok().map(BossId) else {continue;};
                let Some(floor)=content.floors.iter().find(|floor|floor.boss==Some(boss)) else {continue;};
                if oracle.iter().all(|clear|clear.floor!=floor.number) {oracle.push(crate::floors::Clear {floor:floor.number,boss,time:event.time,event:event.id});}
            }
            assert_eq!(crate::floors::clears(source,content),oracle);
            let expected=measure_recognised_impl(source,content,&Recognised::default(),true,None,false,true,None);
            let actual=crate::frozen::scoped(|| {
                let actual=measure_recognised_impl(source,content,&Recognised::default(),true,None,false,false,None);
                assert_eq!(crate::floors::clears(source,content),oracle);
                actual
            });
            assert_eq!(actual.values,expected.values);assert_eq!(actual.unavailable,expected.unavailable);
            let cached=vec![crate::floors::Clear {floor:content.floors[0].number,boss:first,time:SimTime(1440),event:EventId(99)}];
            let reference=crate::frozen::scoped(|| {
                crate::frozen::clears(source,||cached.clone());
                measure_recognised_impl(source,content,&Recognised::default(),true,None,false,true,None)
            });
            crate::frozen::scoped(|| {
                crate::frozen::clears(source,||cached.clone());
                let measured=measure_recognised_impl(source,content,&Recognised::default(),true,None,false,false,None);
                assert_eq!(measured.values,reference.values);assert_eq!(measured.unavailable,reference.unavailable);
                assert_eq!(crate::floors::clears(source,content),cached);
            });
            oracle
        };
        let whole=check(&world,&content);
        assert_eq!(whole.iter().map(|clear|clear.event).collect::<Vec<_>>(),vec![EventId(4),EventId(5)]);
        let mut sealed=world.clone();sealed.chronicle.seal(3,|event|event.id==EventId(1));sealed.chronicle.seal(7,|_|false);
        assert_eq!(check(&sealed,&content),whole);
        let mut shifted=world.clone();for event in shifted.chronicle.iter_mut() {event.id.0+=10;}
        let mut reader=shifted.chronicle.reader();let mut shifted_oracle=Vec::new();
        for position in 0..shifted.chronicle.len() {
            let event=reader.get(position).unwrap();
            if event.kind!=kind {continue;}
            let Some(boss)=u16::try_from(event.value).ok().map(BossId) else {continue;};
            let Some(floor)=content.floors.iter().find(|floor|floor.boss==Some(boss)) else {continue;};
            if shifted_oracle.iter().all(|clear:&crate::floors::Clear|clear.floor!=floor.number) {shifted_oracle.push(crate::floors::Clear {floor:floor.number,boss,time:event.time,event:event.id});}
        }
        assert_eq!(shifted_oracle.iter().map(|clear|clear.event).collect::<Vec<_>>(),vec![EventId(14),EventId(15)]);
        let panic=|source:&World,separate_clears| {
            let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||measure_recognised_impl(source,&content,&Recognised::default(),true,None,false,separate_clears,None))).unwrap_err();
            caught.downcast_ref::<String>().cloned().or_else(||caught.downcast_ref::<&str>().map(|message|(*message).to_owned())).unwrap()
        };
        let shifted_reference=panic(&shifted,true);
        crate::frozen::scoped(|| {
            assert_eq!(panic(&shifted,false),shifted_reference);
            assert_eq!(crate::floors::clears(&shifted,&content),shifted_oracle);
        });
        let mut unmapped=content.clone();for floor in &mut unmapped.floors {floor.boss=None;}
        assert!(check(&world,&unmapped).is_empty());
        let mut no_kind=content.clone();for kind in &mut no_kind.chronicle_kinds {if kind.name=="boss-cleared" {kind.name="other-clear".into();}}
        assert!(check(&world,&no_kind).is_empty());
        let mut malformed=world.clone();malformed.chronicle.iter_mut().next().unwrap().kind=ChronicleKindId(u16::MAX);
        assert_eq!(panic(&malformed,false),panic(&malformed,true));
    }

    #[test]
    fn sealed_history_matches_whole_for_social_nerve_and_water_metrics() {
        use a2_base::ids::EventId;
        use a2_protocol::{Reason,ReasonRef};
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;content.population.cast=false;
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);world.chronicle.clear();
        for (id,name,value,reasons) in [(0,"nerve-strained",20,vec![]),(1,"nerve-recovered",0,vec![Reason {reference:ReasonRef::Event(EventId(0)),weight:1}]),(2,"hidden-water-found",0,vec![]),(3,"water-secret-sold",0,vec![]),(4,"confided",7,vec![])] {
            world.chronicle.push(a2_sim::ChronicleEvent {id:EventId(id),time:a2_base::SimTime(id*10),kind:content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id,actors:vec![PlayerId(0)],location:content.population.start,item:None,commitment:None,fact:None,value,second:None,reasons,expedition:None});
        }
        let compare=|source:&World| {
            let fused=measure(source,&content);
            let separate=measure_recognised_impl(source,&content,&Recognised::default(),true,None,true,true,None);
            assert_eq!(fused.values,separate.values);assert_eq!(fused.unavailable,separate.unavailable);
            let social=crate::social_psychology::measure(source,&content);
            for (key,value) in social {assert_eq!(fused.values.get(&key),Some(&value),"{key}");}
        };
        compare(&world);
        let mut missing=world.clone();missing.chronicle[1].reasons.insert(0,Reason {reference:ReasonRef::Event(EventId(u32::MAX)),weight:1});
        compare(&missing);
        let mut shared=missing.clone();shared.chronicle=shared.chronicle.copy();compare(&shared);
        let mut retained=world.clone();retained.chronicle.seal(4,|event|event.id.0==0);retained.chronicle[0].time=a2_base::SimTime(7);compare(&retained);
        let mut retained_shared=retained.clone();retained_shared.chronicle=retained_shared.chronicle.copy();compare(&retained_shared);
        let social=crate::social_psychology::measure(&world,&content);
        let whole=measure(&world,&content);
        world.chronicle.seal(4,|event|event.id.0==2);
        assert_eq!(crate::social_psychology::measure(&world,&content),social);
        compare(&world);
        let sealed=measure(&world,&content);
        assert_eq!(sealed.values,whole.values);assert_eq!(sealed.unavailable,whole.unavailable);
        assert_eq!(social["social.trajectory.recovered_response_minutes"],10);
        assert_eq!(whole.values["water.hidden.found"],1);
        assert_eq!(whole.values["water.hidden.sold"],1);
    }

    #[test]
    fn town_stayers_match_measurement_across_whole_and_sealed_histories() {
        use a2_base::ids::EventId;
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=10;content.population.cast=false;
        let mut fields:Vec<_>=content.locations.iter().filter(|location|location.kind==LocationKind::Field&&!content.is_retired(location.id)).map(|location|(location.level_min,location.id)).collect();
        fields.sort();
        let field=fields[0].1;
        let other=content.locations.iter().find(|location|!location.safe&&location.kind!=LocationKind::Field).unwrap().id;
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);world.chronicle.clear();
        world.time=a2_base::SimTime(8*1440);
        let boldness=content.runtime.trait_kind(TraitName::Boldness).unwrap();
        for (index,player) in world.players.iter_mut().enumerate() {
            player.traits.insert(boldness,if index<6 {a2_base::Permille::ZERO} else {a2_base::Permille::ONE});
            player.body.location=content.population.start;
        }
        world.players[0].body.location=field;
        world.players[5].life=a2_sim::Life::Dead {at:a2_base::SimTime(4*1440),event:EventId(0)};
        world.players[8].life=a2_sim::Life::Dead {at:a2_base::SimTime(3*1440),event:EventId(0)};
        world.players[9].body.location=other;
        let kind=content.chronicle_kinds.iter().find(|kind|kind.name=="travel-arrived").unwrap().id;
        for (id,day,location,actors) in [(0,3,other,vec![0]),(1,4,field,vec![0]),(2,4,other,vec![6,6,7]),(3,6,content.population.start,vec![2])] {
            world.chronicle.push(a2_sim::ChronicleEvent {id:EventId(id),time:a2_base::SimTime(day*1440),kind,actors:actors.into_iter().map(PlayerId).collect(),location,reasons:vec![],item:None,commitment:None,value:0,expedition:None,fact:None,second:None});
        }
        let check=|world:&World,content:&Content,expected:&[PlayerId]| {
            let standalone=low_risk_town_stayers(world,content);
            assert_eq!(standalone,expected);
            let measured=measure(world,content);
            assert_eq!(measured.values["town_stayers"],standalone.len() as i64);
            measured
        };
        let expected:Vec<_>=(0..6).map(PlayerId).collect();
        let whole=check(&world,&content,&expected);
        world.chronicle.seal(2,|event|event.id==EventId(1));
        world.chronicle.seal(3,|_|false);
        let sealed=check(&world,&content,&expected);
        assert_eq!(sealed.values,whole.values);assert_eq!(sealed.unavailable,whole.unavailable);
        content.retired.push(a2_content::RetiredId::Location(field));content.retired.sort();
        let retired=check(&world,&content,&expected[1..]);
        world.chronicle.unseal();
        let retired_whole=check(&world,&content,&expected[1..]);
        assert_eq!(retired.values,retired_whole.values);assert_eq!(retired.unavailable,retired_whole.unavailable);
        for location in &mut content.locations {if location.kind==LocationKind::Field {location.kind=LocationKind::Village;}}
        let no_field=check(&world,&content,&[]);
        world.chronicle.seal(3,|_|false);
        let no_field_sealed=check(&world,&content,&[]);
        assert_eq!(no_field.values,no_field_sealed.values);assert_eq!(no_field.unavailable,no_field_sealed.unavailable);
    }

    #[test]
    fn consolidated_event_metrics_match_across_sealed_segments() {
        use a2_base::ids::{CommitmentId,EventId,GroupId,GroupNameId};
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=3;content.population.cast=false;
        let mut world=crate::test_run::told_world(&content,battle_pack(),0);world.chronicle.clear();
        world.groups.push(a2_sim::guilds::Group {id:GroupId(0),name:GroupNameId(0),name_serial:0,founded:a2_base::SimTime(0),dissolved:None,leader:Some(PlayerId(0)),members:vec![PlayerId(0),PlayerId(2)],purse:0,address:content.population.start,loot_due:vec![],store:vec![],ledger:vec![],dues:0,loot:content.bands.loot,last_dues_week:0,guild:Default::default()});
        let inspiration=content.stress_causes.iter().position(|cause|cause.name=="inspiration").unwrap() as i32;
        let key=i32::from(content.keys[0].item.0);
        let boss=i32::from(content.floors[0].boss.unwrap().0);
        let events=[("band-founded",0,None,false),("group-joined",0,None,false),("group-joined",0,None,false),
            ("group-left",0,Some(a2_protocol::GroupLeaveReason::Death as i32),false),
            ("nerve-strained",30,Some(inspiration),false),("nerve-eased",10,Some(inspiration),false),
            ("broke",0,None,false),("death",0,None,false),("boss-retreat",boss,None,false),
            ("intention-change",1,None,false),("intention-change",2,None,false),("intention-change",3,None,false),
            ("intention-change",4,None,false),("intention-change",5,None,false),("intention-change",6,None,false),
            ("key-taken",key,None,true),("key-taken",key,None,false),("book-sold",0,None,false),
            ("book-lent",0,None,false),("book-found",1,None,false),("book-found",0,None,false),
            ("chest-empty",0,None,false),("hidden-water-found",0,None,false),("water-secret-sold",0,None,false)];
        for (id,(name,value,second,ordered)) in events.into_iter().enumerate() {
            let id=EventId(id as u32);
            let book=name.starts_with("book-");
            world.chronicle.push(a2_sim::ChronicleEvent {id,time:a2_base::SimTime(id.0*10),kind:content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id,actors:if book {vec![PlayerId(0),PlayerId(1)]} else {vec![PlayerId(0)]},location:content.population.start,item:book.then(||world.items[0].id),commitment:ordered.then_some(CommitmentId(0)),fact:None,value,second,reasons:vec![],expedition:None});
        }
        world.time=a2_base::SimTime(1440);
        let whole=measure(&world,&content);
        for (name,expected) in [("groups.three_by_day20",1),("groups.outlasted_death",1),("events.group-joined",2),
            ("events.death",1),("deaths.day.0",1),("failed_boss_attempts.floor1",1),
            ("method_5gram_unique_count",2),("method_5gram_diversity_permille",1000),
            ("nerve.strain.inspiration",30),("nerve.relief.inspiration",20),("nerve.deaths_after_break",1),
            ("whimsy.inspiration_relief_share_permille",1000),("keys.taken",2),("keys.taken_to_order",1),
            ("books.changed_hands",3),("books.found_again",1),("chests.stale_walks",1),
            ("water.hidden.found",1),("water.hidden.sold",1)] {assert_eq!(whole.values[name],expected,"{name}");}
        assert_eq!(whole.values[&format!("keys.taken.{}",content.items[content.keys[0].item.index()].name)],2);
        assert_eq!(whole.values[&format!("deaths.zone.{}",content.locations[content.population.start.index()].name)],1);
        world.chronicle.seal(6,|event|event.id.0==2);
        world.chronicle.seal(17,|event|event.id.0==10);
        let sealed=measure(&world,&content);
        assert_eq!(sealed.values,whole.values);
        assert_eq!(sealed.unavailable,whole.unavailable);
    }

    #[test]
    fn recorded_context_coverage_includes_known_context_without_attributed_harm() {
        let content=Content::empty("coverage");let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),0);
        world.misinformation_metrics=a2_sim::shared::Shared::from(a2_sim::state::MisinformationMetrics {injured_episodes:3,attributed_harms:1,unknown_episodes:1});
        let measured=measure(&world,&content);
        assert_eq!(measured.values["misinformation_caused_harms"],1);
        assert_eq!(measured.values["misinformation_recorded_context_coverage_permille"],666);
    }
}

struct NerveEvents {
    before:Vec<i32>, last_break:Vec<Option<a2_base::SimTime>>, following:i64, total_relief:i64,
    causes:BTreeMap<String,i64>,
}

impl NerveEvents {
    fn new(world:&World,content:&Content)->Self {
        let mut causes=BTreeMap::new();
        for cause in &content.stress_causes {causes.insert(format!("nerve.strain.{}",cause.name),0);causes.insert(format!("nerve.relief.{}",cause.name),0);}
        Self {before:vec![0;world.players.len()],last_break:vec![None;world.players.len()],following:0,total_relief:0,causes}
    }

    fn observe(&mut self,event:&a2_sim::ChronicleEvent,content:&Content,kind:Option<a2_content::runtime::ChronicleName>) {
        let Some(&id)=event.actors.first() else {return;};
        match kind {
            Some(a2_content::runtime::ChronicleName::NerveStrained|a2_content::runtime::ChronicleName::NerveEased)=>{assert!((0..=i32::from(u16::MAX)).contains(&event.value),"stress reading exceeds the meter storage domain");let change=event.value-self.before[id.index()];self.before[id.index()]=event.value;if change<0 {self.total_relief-=i64::from(change);}if let Some(source)=event.second {let cause=&content.stress_causes[usize::try_from(source).expect("source fits")];*self.causes.entry(format!("nerve.{}.{}",if change>=0 {"strain"} else {"relief"},cause.name)).or_default()+=i64::from(change.abs());}},
            Some(a2_content::runtime::ChronicleName::Broke)=>self.last_break[id.index()]=Some(event.time),
            Some(a2_content::runtime::ChronicleName::Death)=>{if self.last_break[id.index()].is_some_and(|time|event.time.0.saturating_sub(time.0)<=a2_base::time::MINUTES_PER_DAY) {self.following+=1;}},_=>{},
        }
    }
}

fn nerve(world:&World,values:&mut BTreeMap<String,i64>,events:NerveEvents) {
    for level in 0..=5 {values.insert(format!("nerve.level.{level}"),world.players.iter().filter(|player|player.is_alive()&&world.nerve_level(player.id)==level).count() as i64);}
    for level in 0..5 {values.insert(format!("nerve.breaks.{}",level+1),world.players.iter().map(|player|i64::from(player.nerve.course.breaks[level])).sum());values.insert(format!("nerve.holds.{}",level+1),world.players.iter().map(|player|i64::from(player.nerve.course.holds[level])).sum());}
    values.insert("nerve.retested".into(),world.players.iter().map(|player|(0..5).filter(|&level|u32::from(player.nerve.course.breaks[level])+u32::from(player.nerve.course.holds[level])>1).count() as i64).sum());
    values.insert("nerve.marks_deepened".into(),world.players.iter().map(|player|player.nerve.course.marks.iter().filter(|mark|mark.grade>1).count() as i64).sum());
    values.extend(events.causes);
    values.insert("nerve.deaths_after_break".into(),events.following);
    let inspired=values.get("nerve.relief.inspiration").copied().unwrap_or(0);
    values.insert("whimsy.inspiration_relief_share_permille".into(),if events.total_relief>0 {mul_div(inspired,1000,events.total_relief)}else{0});
}

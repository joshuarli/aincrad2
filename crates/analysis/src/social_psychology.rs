//! Observer measurements. None of these diagnostic totals enter actor decisions.
use std::collections::BTreeMap;
use a2_content::Content;
use a2_sim::World;

pub(crate) fn measure(world:&World,content:&Content)->BTreeMap<String,i64> {
    let mut values=BTreeMap::new();
    values.insert("social.cohort.initial".into(),world.players.len() as i64);
    values.insert("social.cohort.living".into(),world.players.iter().filter(|p|p.is_alive()).count() as i64);
    let trajectories=[("strain_changes","nerve-strained"),("crossing_holds","held"),("crossing_breaks","broke"),("recoveries","nerve-recovered"),("known_losses","grief"),("wakes","wake-kept"),("confiding","confided"),("corrections","misinformed"),("forgiveness","forgave-incident"),("explicit_expulsions","guild-member-cast-out")];
    let mut counts=BTreeMap::<&str,i64>::new();let mut crossings=[0i64;5];let mut holds=[0i64;5];let mut breaks=[0i64;5];
    let mut recovered_minutes=0i64;let mut recovered_with_onset=0i64;let mut fatigue=0i64;
    let mut reader=world.chronicle.reader();
    for event in world.chronicle.held(..) {
        let name=content.chronicle_kinds[event.kind.index()].name.as_str();
        *counts.entry(name).or_default()+=1;
        if name=="level-reached" && (1..=5).contains(&event.value) {crossings[(event.value-1) as usize]+=1;}
        if matches!(name,"held"|"broke") {
            if let Some(level)=usize::try_from(event.value).ok().and_then(|id|content.nerve_entries.get(id)).map(|entry|i32::from(entry.level)).filter(|level|(1..=5).contains(level)) {
                if name=="held" {holds[(level-1) as usize]+=1;} else {breaks[(level-1) as usize]+=1;}
            }
        }
        if name=="nerve-recovered" {
            if let Some(onset)=event.reasons.iter().find_map(|reason|match reason.reference {a2_protocol::ReasonRef::Event(id)=>reader.get(id.index()).map(|event|event.time),_=>None}) {recovered_minutes+=i64::from(event.time.0.saturating_sub(onset.0));recovered_with_onset+=1;}
        }
        if name=="confided" {fatigue+=i64::from(event.value);}
    }
    for (key,name) in trajectories {values.insert(format!("social.trajectory.{key}"),counts.get(name).copied().unwrap_or(0));}
    for level in 1..=5 {let index=level-1;values.insert(format!("social.exposure.level{level}.crossings"),crossings[index]);values.insert(format!("social.exposure.level{level}.held"),holds[index]);values.insert(format!("social.exposure.level{level}.broke"),breaks[index]);}
    values.insert("social.trajectory.recovered_response_minutes".into(),recovered_minutes);values.insert("social.trajectory.recoveries_with_onset".into(),recovered_with_onset);
    for living in [false,true] {
        let prefix=if living {"social.living"}else{"social.full_cohort"};
        let people:Vec<_>=world.players.iter().filter(|p|!living||p.is_alive()).collect();
        values.insert(format!("{prefix}.denominator"),people.len() as i64);
        values.insert(format!("{prefix}.acute_responses"),people.iter().map(|p|p.nerve.course.marks.iter().filter(|m|m.until.is_some_and(|day|day>world.time.day())).count() as i64).sum());
        values.insert(format!("{prefix}.persistent_responses"),people.iter().map(|p|p.nerve.course.marks.iter().filter(|m|m.until.is_none()).count() as i64).sum());
        values.insert(format!("{prefix}.retained_losses"),people.iter().map(|p|p.nerve.course.losses.len() as i64).sum());
        values.insert(format!("{prefix}.supported_losses"),people.iter().map(|p|p.nerve.course.losses.iter().filter(|l|l.supported.is_some()).count() as i64).sum());
        values.insert(format!("{prefix}.active_losses"),people.iter().map(|p|p.nerve.course.losses.iter().filter(|l|l.acute_until>world.time.day()).count() as i64).sum());
        values.insert(format!("{prefix}.same_value_repetitions"),people.iter().flat_map(|p|&p.beliefs).map(|b|i64::from(b.evidence.repetitions)).sum());
        values.insert(format!("{prefix}.known_source_beliefs"),people.iter().flat_map(|p|&p.beliefs).filter(|b|b.evidence.known_origin.is_some()).count() as i64);
        values.insert(format!("{prefix}.domain_divergent_ties"),people.iter().flat_map(|p|&p.relations).filter(|t|t.reliability.iter().any(|v|*v!=t.trust.get())).count() as i64);
        values.insert(format!("{prefix}.isolated"),people.iter().filter(|p|!p.relations.iter().any(|t|!t.dead&&t.friend)).count() as i64);
    }
    let mut members=0i64;let mut legitimate=0i64;let mut dependent=0i64;let mut coerced=0i64;let mut outside=0i64;
    for player in world.players.iter().filter(|p|p.is_alive()&&p.group.is_some()) {
        if let Some(group)=world.observe(player.id).me.group {let standing=group.guild.standing;members+=1;legitimate+=i64::from(standing.legitimacy>0);dependent+=i64::from(standing.dependency>0);coerced+=i64::from(standing.coercion>0);outside+=i64::from(standing.outside_option.is_some());}
    }
    for (name,count) in [("members",members),("procedurally_legitimate",legitimate),("dependent",dependent),("coerced",coerced),("known_outside_option",outside)] {values.insert(format!("social.institution.living.{name}"),count);}
    let mut contributions=BTreeMap::new();let mut contributed=0i64;let mut dues_broken=0i64;let mut dismissals=0i64;
    for event in world.chronicle.held(..) {let name=content.chronicle_kinds[event.kind.index()].name.as_str();
        if matches!(name,"group-dues"|"purse-given") {let amount=i64::from(event.second.unwrap_or(0).max(0));contributed+=amount;if let Some(person)=event.actors.first() {*contributions.entry(*person).or_insert(0i64)+=amount;}}
        dues_broken+=i64::from(name=="group-dues-broken");dismissals+=i64::from(name=="group-left"&&event.second==Some(a2_protocol::GroupLeaveReason::Dismissed as i32));
    }
    for (name,count) in [("contributed_col",contributed),("contributing_people",contributions.len() as i64),("largest_person_contribution",contributions.values().copied().max().unwrap_or(0)),("dues_broken",dues_broken),("dismissed_exits",dismissals)] {values.insert(format!("social.institution.trajectory.{name}"),count);}
    // Amount on the confiding receipt is actual provider effort, not inferred distress.
    values.insert("social.trajectory.provider_fatigue".into(),fatigue);
    values
}

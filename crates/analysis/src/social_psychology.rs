//! Observer measurements. None of these diagnostic totals enter actor decisions.
use std::collections::BTreeMap;
use a2_content::Content;
use a2_sim::World;

pub(crate) struct Accumulator<'a> {
    counts:BTreeMap<&'a str,i64>,
    crossings:[i64;5],holds:[i64;5],breaks:[i64;5],
    fatigue:i64,
    recoveries:Vec<(a2_base::SimTime,Option<(usize,a2_base::SimTime)>)>,
    onset_requests:Vec<(usize,usize,usize)>,
    contributions:BTreeMap<a2_base::ids::PlayerId,i64>,
    contributed:i64,dues_broken:i64,dismissals:i64,
}

impl<'a> Accumulator<'a> {
    pub(crate) fn new()->Self {
        Self {counts:BTreeMap::new(),crossings:[0;5],holds:[0;5],breaks:[0;5],fatigue:0,recoveries:Vec::new(),onset_requests:Vec::new(),contributions:BTreeMap::new(),contributed:0,dues_broken:0,dismissals:0}
    }

    pub(crate) fn observe(&mut self,event:&a2_sim::ChronicleEvent,content:&'a Content) {
        let Self {counts,crossings,holds,breaks,fatigue,recoveries,onset_requests,contributions,contributed,dues_broken,dismissals}=self;
        let name=content.chronicle_kinds[event.kind.index()].name.as_str();
        *counts.entry(name).or_default()+=1;
        if name=="level-reached" && (1..=5).contains(&event.value) {crossings[(event.value-1) as usize]+=1;}
        if matches!(name,"held"|"broke") {
            if let Some(level)=usize::try_from(event.value).ok().and_then(|id|content.nerve_entries.get(id)).map(|entry|i32::from(entry.level)).filter(|level|(1..=5).contains(level)) {
                if name=="held" {holds[(level-1) as usize]+=1;} else {breaks[(level-1) as usize]+=1;}
            }
        }
        if name=="nerve-recovered" {
            let recovery=recoveries.len();
            recoveries.push((event.time,None));
            for (order,reason) in event.reasons.iter().enumerate() {
                if let a2_protocol::ReasonRef::Event(id)=reason.reference {onset_requests.push((id.index(),recovery,order));}
            }
        }
        if name=="confided" {*fatigue+=i64::from(event.value);}
        if matches!(name,"group-dues"|"purse-given") {let amount=i64::from(event.second.unwrap_or(0).max(0));*contributed+=amount;if let Some(person)=event.actors.first() {*contributions.entry(*person).or_insert(0i64)+=amount;}}
        *dues_broken+=i64::from(name=="group-dues-broken");*dismissals+=i64::from(name=="group-left"&&event.second==Some(a2_protocol::GroupLeaveReason::Dismissed as i32));
    }

    pub(crate) fn finish(self,world:&World)->BTreeMap<String,i64> {
        let Self {counts,crossings,holds,breaks,fatigue,mut recoveries,mut onset_requests,contributions,contributed,dues_broken,dismissals}=self;
        let mut values=BTreeMap::new();
        values.insert("social.cohort.initial".into(),world.players.len() as i64);
        values.insert("social.cohort.living".into(),world.players.iter().filter(|p|p.is_alive()).count() as i64);
        let trajectories=[("strain_changes","nerve-strained"),("crossing_holds","held"),("crossing_breaks","broke"),("recoveries","nerve-recovered"),("known_losses","grief"),("wakes","wake-kept"),("confiding","confided"),("corrections","misinformed"),("forgiveness","forgave-incident"),("explicit_expulsions","guild-member-cast-out")];
        let mut recovered_minutes=0i64;let mut recovered_with_onset=0i64;
        onset_requests.sort_unstable_by_key(|request|request.0);
        let mut reader=world.chronicle.reader();
        let mut at=0;
        while at<onset_requests.len() {
            let id=onset_requests[at].0;
            let onset=reader.get(id).map(|event|event.time);
            while at<onset_requests.len()&&onset_requests[at].0==id {
                let (_,recovery,order)=onset_requests[at];
                if let Some(onset)=onset {
                    let chosen=&mut recoveries[recovery].1;
                    if chosen.is_none_or(|(earlier,_)|order<earlier) {*chosen=Some((order,onset));}
                }
                at+=1;
            }
        }
        drop(onset_requests);
        for (time,onset) in recoveries {
            if let Some((_,onset))=onset {recovered_minutes+=i64::from(time.0.saturating_sub(onset.0));recovered_with_onset+=1;}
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
        for (name,count) in [("contributed_col",contributed),("contributing_people",contributions.len() as i64),("largest_person_contribution",contributions.values().copied().max().unwrap_or(0)),("dues_broken",dues_broken),("dismissed_exits",dismissals)] {values.insert(format!("social.institution.trajectory.{name}"),count);}
        values.insert("social.trajectory.provider_fatigue".into(),fatigue);
        values
    }

}

#[cfg(test)]
pub(crate) fn measure(world:&World,content:&Content)->BTreeMap<String,i64> {
    let mut values=BTreeMap::new();
    values.insert("social.cohort.initial".into(),world.players.len() as i64);
    values.insert("social.cohort.living".into(),world.players.iter().filter(|p|p.is_alive()).count() as i64);
    let trajectories=[("strain_changes","nerve-strained"),("crossing_holds","held"),("crossing_breaks","broke"),("recoveries","nerve-recovered"),("known_losses","grief"),("wakes","wake-kept"),("confiding","confided"),("corrections","misinformed"),("forgiveness","forgave-incident"),("explicit_expulsions","guild-member-cast-out")];
    let mut counts=BTreeMap::<&str,i64>::new();let mut crossings=[0i64;5];let mut holds=[0i64;5];let mut breaks=[0i64;5];
    let mut recovered_minutes=0i64;let mut recovered_with_onset=0i64;let mut fatigue=0i64;
    let mut recoveries=Vec::new();let mut onset_requests=Vec::new();
    let mut contributions=BTreeMap::new();let mut contributed=0i64;let mut dues_broken=0i64;let mut dismissals=0i64;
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
            let recovery=recoveries.len();
            recoveries.push((event.time,None));
            for (order,reason) in event.reasons.iter().enumerate() {
                if let a2_protocol::ReasonRef::Event(id)=reason.reference {onset_requests.push((id.index(),recovery,order));}
            }
        }
        if name=="confided" {fatigue+=i64::from(event.value);}
        if matches!(name,"group-dues"|"purse-given") {let amount=i64::from(event.second.unwrap_or(0).max(0));contributed+=amount;if let Some(person)=event.actors.first() {*contributions.entry(*person).or_insert(0i64)+=amount;}}
        dues_broken+=i64::from(name=="group-dues-broken");dismissals+=i64::from(name=="group-left"&&event.second==Some(a2_protocol::GroupLeaveReason::Dismissed as i32));
    }
    onset_requests.sort_unstable_by_key(|request|request.0);
    let mut reader=world.chronicle.reader();
    let mut at=0;
    while at<onset_requests.len() {
        let id=onset_requests[at].0;
        let onset=reader.get(id).map(|event|event.time);
        while at<onset_requests.len()&&onset_requests[at].0==id {
            let (_,recovery,order)=onset_requests[at];
            if let Some(onset)=onset {
                let chosen=&mut recoveries[recovery].1;
                if chosen.is_none_or(|(earlier,_)|order<earlier) {*chosen=Some((order,onset));}
            }
            at+=1;
        }
    }
    for (time,onset) in recoveries {
        if let Some((_,onset))=onset {recovered_minutes+=i64::from(time.0.saturating_sub(onset.0));recovered_with_onset+=1;}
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
    for (name,count) in [("contributed_col",contributed),("contributing_people",contributions.len() as i64),("largest_person_contribution",contributions.values().copied().max().unwrap_or(0)),("dues_broken",dues_broken),("dismissed_exits",dismissals)] {values.insert(format!("social.institution.trajectory.{name}"),count);}
    // Amount on the confiding receipt is actual provider effort, not inferred distress.
    values.insert("social.trajectory.provider_fatigue".into(),fatigue);
    values
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{SimTime,ids::{EventId,PlayerId}};
    use a2_protocol::{Reason,ReasonRef};

    fn oracle(world:&World,content:&Content)->(i64,i64) {
        let mut reader=world.chronicle.reader();
        let mut minutes=0;let mut count=0;
        for event in world.chronicle.held(..).filter(|event|content.chronicle_kinds[event.kind.index()].name=="nerve-recovered") {
            if let Some(onset)=event.reasons.iter().find_map(|reason|match reason.reference {ReasonRef::Event(id)=>reader.get(id.index()).map(|source|source.time),_=>None}) {
                minutes+=i64::from(event.time.0.saturating_sub(onset.0));count+=1;
            }
        }
        (minutes,count)
    }

    #[test]
    fn recovery_references_match_reader_oracle_across_segments_and_positions() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;content.population.cast=false;
        let mut whole=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),0);whole.chronicle.clear();
        let event_ref=|id|Reason {reference:ReasonRef::Event(EventId(id)),weight:1};
        let other=||Reason {reference:ReasonRef::Memory {about:PlayerId(0),slot:0},weight:1};
        for id in 0..11 {
            let reasons=match id {
                3=>vec![event_ref(u32::MAX),event_ref(6),event_ref(0)],
                7=>vec![event_ref(4),event_ref(1)],
                8=>vec![other(),event_ref(u32::MAX)],
                9=>vec![other(),event_ref(1),event_ref(0)],
                10=>vec![event_ref(99),event_ref(10),event_ref(0)],
                _=>vec![],
            };
            let name=match id {3|7|8|9|10=>"nerve-recovered",0=>"group-dues",1=>"purse-given",2=>"group-dues-broken",4=>"group-left",5=>"purse-given",6=>"group-dues",_=>"nerve-strained"};
            whole.chronicle.push(a2_sim::ChronicleEvent {id:EventId(id),time:SimTime((id+1)*10),kind:content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id,
                actors:if id==6 {vec![]} else {vec![PlayerId(if id==1 {1} else {0})]},location:content.population.start,reasons,item:None,commitment:None,fact:None,value:0,second:match id {0=>Some(12),1=>Some(7),4=>Some(a2_protocol::GroupLeaveReason::Dismissed as i32),5=>Some(-4),6=>Some(3),_=>None},expedition:None});
        }
        let mut shifted=whole.clone();shifted.chronicle[1].id=EventId(2);shifted.chronicle[2].id=EventId(1);shifted.chronicle[10].id=EventId(99);
        for source in [&whole,&shifted] {
            let expected=measure(source,&content);
            let fused=|world:&World| {let mut accumulator=Accumulator::new();for event in world.chronicle.held(..) {accumulator.observe(&event,&content);}accumulator.finish(world)};
            assert_eq!(fused(source),expected);
            for (key,value) in [("contributed_col",22),("contributing_people",2),("largest_person_contribution",12),("dues_broken",1),("dismissed_exits",1)] {
                assert_eq!(expected[&format!("social.institution.trajectory.{key}")],value);
            }
            assert_eq!(oracle(source,&content),(110,4));
            assert_eq!((expected["social.trajectory.recovered_response_minutes"],expected["social.trajectory.recoveries_with_onset"]),oracle(source,&content));
            let mut sealed=source.clone();sealed.chronicle.seal(3,|_|false);sealed.chronicle.seal(6,|_|false);sealed.chronicle.seal(9,|_|false);
            assert_eq!(measure(&sealed,&content),expected);
            assert_eq!(fused(&sealed),expected);
            let mut shared=sealed.clone();shared.chronicle=shared.chronicle.copy();
            assert_eq!(fused(&shared),measure(&shared,&content));
            assert_eq!(oracle(&sealed,&content),oracle(source,&content));
        }
        let mut kept=shifted.clone();kept.chronicle.seal(3,|event|event.id==EventId(1));kept.chronicle.seal(6,|_|false);kept.chronicle.seal(9,|_|false);
        assert_eq!(oracle(&kept,&content),(100,4));
        let values=measure(&kept,&content);
        let mut accumulator=Accumulator::new();for event in kept.chronicle.held(..) {accumulator.observe(&event,&content);}
        assert_eq!(accumulator.finish(&kept),values);
        assert_eq!((values["social.trajectory.recovered_response_minutes"],values["social.trajectory.recoveries_with_onset"]),oracle(&kept,&content));
        kept.chronicle[1].time=SimTime(999);
        let mut shared=kept.clone();shared.chronicle=shared.chronicle.copy();
        for source in [&kept,&shared] {let mut accumulator=Accumulator::new();for event in source.chronicle.held(..) {accumulator.observe(&event,&content);}assert_eq!(accumulator.finish(source),measure(source,&content));}
    }
}

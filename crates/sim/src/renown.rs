//! Objective judgment stays here; fame is truth about subjective, local hearsay.
use crate::receipt::Receipt;
use a2_base::{ids::*,Permille};
use a2_content::{runtime::{FactName},DrawKind,LocationKind};
use a2_protocol::{BeliefStatus,BeliefSource};
use serde::{Serialize,Deserialize};
use crate::{World,state::{Belief,FactKey,Source},chance::DrawOdds};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Fortune {pub day:u32,pub kind:FortuneKindId,pub good:bool,pub lean:i16}
/// Private judgment and a bounded receipt ring; neither is projected to controllers.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Renown {pub mark:a2_protocol::Mark,pub harmed_at:a2_base::SimTime,pub restitution:u32,pub karma:i16,pub ceiling:i16,pub fortunes:[Option<Fortune>;8],pub next:u8,pub deeds:Vec<u32>,pub named_floors:Vec<u8>,pub read_boards:Vec<(LocationId,u32)>}
impl Renown {pub fn new(ceiling:i16)->Self {Self {mark:Default::default(),harmed_at:a2_base::SimTime::ZERO,restitution:0,karma:0,ceiling,fortunes:[None;8],next:0,deeds:Vec::new(),named_floors:Vec::new(),read_boards:Vec::new()}}}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct RegistryName {pub person:PlayerId,pub weight:u32,pub standing:i32,pub deed:DeedKindId,pub count:i32}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct RegistryBoard {pub location:LocationId,pub day:u32,pub names:Vec<RegistryName>}
pub(crate) fn status(belief:&Belief)->BeliefStatus {BeliefStatus {retained_confidence:belief.confidence,evidence:Default::default(),fact:belief.key.into(),value:belief.value,confidence:belief.confidence,source:BeliefSource::Observed,learned:belief.learned,last_confirmed:belief.learned,hops:belief.hops}}
/// Weight contributed by one deed or guild-deed belief: linear in count and confidence.
#[inline]
pub(crate) fn deed_belief_weight(content:&a2_content::Content,belief:&Belief)->u32 {
    let deed=&content.deeds[usize::try_from(belief.key.b).expect("deed fits")];
    let count=belief.value.max(0);
    if count==0 {return 0;}
    let weight=if belief.confidence==Permille::ONE {
        i64::from(deed.weight)*i64::from(count)
    } else {
        a2_base::fixed::mul_div(i64::from(deed.weight)*i64::from(count),i64::from(belief.confidence.get()),1000)
    };
    u32::try_from(weight).expect("deed weight fits")
}
/// Net fame deltas accumulated during one belief learning, without rescanning the holder's
/// deed slice. Both personal and guild deed weights are strictly additive across beliefs.
/// A dead holder holds no names, so their learning moves none.
pub(crate) struct FameTouch {
    deed: Option<FactKindId>,
    guild_deed: Option<FactKindId>,
    first: Option<(PlayerId, u64, u64)>,
    second: Option<(PlayerId, u64, u64)>,
    rest: Vec<(PlayerId, u64, u64)>,
    first_guild: Option<(GroupId, u64, u64)>,
    guilds_rest: Vec<(GroupId, u64, u64)>,
}
impl FameTouch {
    #[inline]
    fn record_person(&mut self,id:PlayerId,removed:u32,added:u32) {
        if removed==added {return;}
        let (r,a)=(u64::from(removed),u64::from(added));
        if let Some((p,rem,add))=&mut self.first && *p==id {*rem+=r;*add+=a;return;}
        if let Some((p,rem,add))=&mut self.second && *p==id {*rem+=r;*add+=a;return;}
        if let Some((_,rem,add))=self.rest.iter_mut().find(|(p,_,_)|*p==id) {*rem+=r;*add+=a;return;}
        if self.first.is_none() {self.first=Some((id,r,a));}
        else if self.second.is_none() {self.second=Some((id,r,a));}
        else {self.rest.push((id,r,a));}
    }
    #[inline]
    fn record_guild(&mut self,id:GroupId,removed:u32,added:u32) {
        if removed==added {return;}
        let (r,a)=(u64::from(removed),u64::from(added));
        if let Some((g,rem,add))=&mut self.first_guild && *g==id {*rem+=r;*add+=a;return;}
        if let Some((_,rem,add))=self.guilds_rest.iter_mut().find(|(g,_,_)|*g==id) {*rem+=r;*add+=a;return;}
        if self.first_guild.is_none() {self.first_guild=Some((id,r,a));}
        else {self.guilds_rest.push((id,r,a));}
    }
    #[inline]
    pub(crate) fn replace(&mut self,content:&a2_content::Content,old:&Belief,new:&Belief) {
        let kind=Some(old.key.kind);
        if kind!=self.deed&&kind!=self.guild_deed {return;}
        if old.value==new.value&&old.confidence==new.confidence {return;}
        let (removed,added)=(deed_belief_weight(content,old),deed_belief_weight(content,new));
        if kind==self.deed {self.record_person(PlayerId(old.key.a),removed,added);}
        else {self.record_guild(GroupId(old.key.a),removed,added);}
    }
    #[inline]
    pub(crate) fn insert(&mut self,content:&a2_content::Content,belief:&Belief) {
        let kind=Some(belief.key.kind);
        if kind!=self.deed&&kind!=self.guild_deed {return;}
        let added=deed_belief_weight(content,belief);
        if kind==self.deed {self.record_person(PlayerId(belief.key.a),0,added);}
        else {self.record_guild(GroupId(belief.key.a),0,added);}
    }
    #[inline]
    pub(crate) fn remove(&mut self,content:&a2_content::Content,belief:&Belief) {
        let kind=Some(belief.key.kind);
        if kind!=self.deed&&kind!=self.guild_deed {return;}
        let removed=deed_belief_weight(content,belief);
        if kind==self.deed {self.record_person(PlayerId(belief.key.a),removed,0);}
        else {self.record_guild(GroupId(belief.key.a),removed,0);}
    }
}
/// What one holder's beliefs about `group`'s deeds lend its name: each deed's weight at the count held, taken at the
/// holder's confidence.
fn guild_deeds_in(content:&a2_content::Content,beliefs:&[Belief],group:GroupId)->u32 {
    let Some(kind)=content.runtime.fact(FactName::GuildDeed) else {return 0;};
    let subject=(kind,group.0);
    let start=beliefs.partition_point(|belief|(belief.key.kind,belief.key.a)<subject);
    let end=start+beliefs[start..].partition_point(|belief|(belief.key.kind,belief.key.a)==subject);
    beliefs[start..end].iter().try_fold(0u32,|sum,belief|{
        sum.checked_add(deed_belief_weight(content,belief))
    }).expect("guild prestige fits")
}
/// The names one holder lends, of people and of guilds, each with its weight.
#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct HeldNames {people:Vec<(PlayerId,u32)>,guilds:Vec<(GroupId,u32)>}
/// Visits each subject of `held` and `now` once, in order, with what it weighed in each.
fn each_change<K:Ord+Copy>(held:&[(K,u32)],now:&[(K,u32)],mut change:impl FnMut(K,u32,u32)) {
    let (mut old,mut new)=(0,0);
    while old<held.len()||new<now.len() {
        let subject=match (held.get(old),now.get(new)) {
            (Some(a),Some(b))=>a.0.min(b.0),(Some(a),None)=>a.0,(None,Some(b))=>b.0,(None,None)=>unreachable!(),
        };
        let removed=if held.get(old).is_some_and(|entry|entry.0==subject) {let weight=held[old].1;old+=1;weight} else {0};
        let added=if now.get(new).is_some_and(|entry|entry.0==subject) {let weight=now[new].1;new+=1;weight} else {0};
        change(subject,removed,added);
    }
}
/// One holder's reckoning of a person's name from the holder's sorted beliefs.
fn held_names_in(content:&a2_content::Content,beliefs:&[Belief])->HeldNames {
    let subjects=|kind:Option<FactKindId>|->Vec<u32> {
        let Some(kind)=kind else {return Vec::new();};
        let start=beliefs.partition_point(|belief|belief.key.kind<kind);
        let end=beliefs.partition_point(|belief|belief.key.kind<=kind);
        let mut subjects=Vec::new();let mut at=start;
        while at<end {let subject=beliefs[at].key.a;subjects.push(subject);at+=beliefs[at..end].partition_point(|belief|belief.key.a==subject);}
        subjects
    };
    HeldNames {
        people:subjects(content.runtime.fact(FactName::Deed)).into_iter().map(|person|(PlayerId(person),name_in(content,beliefs,PlayerId(person)).weight)).collect(),
        guilds:subjects(content.runtime.fact(FactName::GuildDeed)).into_iter().map(|group|(GroupId(group),guild_deeds_in(content,beliefs,GroupId(group)))).collect(),
    }
}

fn name_in(content:&a2_content::Content,beliefs:&[Belief],person:PlayerId)->a2_model::renown::Name {
    let Some(kind)=content.runtime.fact(FactName::Deed) else{return a2_model::renown::Name::default();};
    // Native belief keys are sorted by kind, subject and argument. Project only
    // the contiguous deeds of this person; the shared reducer keeps their order.
    let subject=(kind,person.0);
    let start=beliefs.partition_point(|belief|(belief.key.kind,belief.key.a)<subject);
    if !beliefs.get(start).is_some_and(|belief|(belief.key.kind,belief.key.a)==subject) {return a2_model::renown::Name::default();}
    let end=start+beliefs[start..].partition_point(|belief|(belief.key.kind,belief.key.a)==subject);
    a2_model::renown::name(content,person,beliefs[start..end].iter().map(status))
}

impl World {
    /// Fame days since a subject entered the world, retained after death.
    pub fn fame_series(&self,person:PlayerId)->&[crate::state::FameDay] {&self.fame_days[person.index()]}

    /// Moving the clock seals the preceding day before any event in the next day.
    /// Carrying the running totals costs one visit per person, with no belief scan.
    pub(crate) fn move_clock(&mut self,time:a2_base::SimTime) {
        assert!(time>=self.time,"the clock cannot travel backward");
        for day in self.time.day().checked_add(1).expect("day fits")..=time.day() {
            for (days,&fame) in self.fame_days.iter_mut().zip(&self.fame_totals) {
                if days.len()==days.capacity() {days.reserve_exact(crate::state::DAY_MARK_STEP);}
                days.push(crate::state::FameDay {day,fame});
            }
        }
        self.time=time;
    }

    /// Only the holder's sorted deed range contributes. Normally this is bounded
    /// by the authored deed cap; protected beliefs remain subject to the memory bound.
    pub(crate) fn held_fame(&self,holder:PlayerId)->HeldNames {
        if !self.players[holder.index()].is_alive() {return HeldNames {people:Vec::new(),guilds:Vec::new()};}
        held_names_in(&self.content,&self.players[holder.index()].beliefs)
    }

    /// Starts noting the names a learning by `holder` moves; see `FameTouch`.
    pub(crate) fn fame_touch(&mut self,holder:PlayerId)->FameTouch {
        let alive=self.players[holder.index()].is_alive();
        FameTouch {deed:self.content.runtime.fact(FactName::Deed).filter(|_|alive),guild_deed:self.content.runtime.fact(FactName::GuildDeed).filter(|_|alive),first:None,second:None,rest:Vec::new(),first_guild:None,guilds_rest:Vec::new()}
    }
    /// Commits the net change of each name a learning touched.
    pub(crate) fn settle_fame(&mut self,touch:FameTouch) {
        let mut apply_person=|person:PlayerId,removed:u64,added:u64| {
            if removed==added {return;}
            let total=&mut self.fame_totals[person.index()];
            *total=if added>removed {total.checked_add(added-removed).expect("fame fits")} else {total.checked_sub(removed-added).expect("held fame was counted")};
            self.fame_days[person.index()].last_mut().expect("every subject has a fame day").fame=*total;
        };
        if let Some((person,removed,added))=touch.first {apply_person(person,removed,added);}
        if let Some((person,removed,added))=touch.second {apply_person(person,removed,added);}
        for (person,removed,added) in touch.rest {apply_person(person,removed,added);}
        let mut apply_guild=|group:GroupId,removed:u64,added:u64| {
            if removed==added {return;}
            if group.index()>=self.guild_deed_totals.len() {self.guild_deed_totals.resize(group.index()+1,0);}
            let total=&mut self.guild_deed_totals[group.index()];
            *total=if added>removed {total.checked_add(added-removed).expect("guild prestige fits")} else {total.checked_sub(removed-added).expect("held guild deeds were counted")};
        };
        if let Some((group,removed,added))=touch.first_guild {apply_guild(group,removed,added);}
        for (group,removed,added) in touch.guilds_rest {apply_guild(group,removed,added);}
    }
    pub(crate) fn change_guild_deeds(&mut self,group:GroupId,removed:u32,added:u32) {
        if removed==added {return;}
        if group.index()>=self.guild_deed_totals.len() {self.guild_deed_totals.resize(group.index()+1,0);}
        let total=&mut self.guild_deed_totals[group.index()];
        *total=if added>removed {total.checked_add(u64::from(added-removed)).expect("guild prestige fits")} else {total.checked_sub(u64::from(removed-added)).expect("held guild deeds were counted")};
    }
    /// What every living holder's beliefs lend `group`'s name, carried through every change.
    pub(crate) fn guild_deeds(&self,group:GroupId)->u64 {self.guild_deed_totals.get(group.index()).copied().unwrap_or(0)}
    /// What every living holder's beliefs lend each guild's name, counted afresh.
    pub(crate) fn counted_guild_deeds(&self)->Vec<u64> {
        let mut totals=Vec::new();
        for holder in self.players.iter().filter(|holder|holder.is_alive()) {
            for (group,weight) in self.held_fame(holder.id).guilds {
                if group.index()>=totals.len() {totals.resize(group.index()+1,0u64);}
                totals[group.index()]=totals[group.index()].checked_add(u64::from(weight)).expect("guild prestige fits");
            }
        }
        totals
    }
    pub(crate) fn change_fame(&mut self,person:PlayerId,removed:u32,added:u32) {
        if removed==added {return;}
        let total=&mut self.fame_totals[person.index()];
        *total=if added>removed {total.checked_add(u64::from(added-removed)).expect("fame fits")} else {total.checked_sub(u64::from(removed-added)).expect("held fame was counted")};
        self.fame_days[person.index()].last_mut().expect("every subject has a fame day").fame=*total;
    }

    /// Commit each subject's net change once, so unchanged weights neither churn
    /// history nor risk overflow from subtracting and adding unchanged totals.
    pub(crate) fn update_held_fame(&mut self,holder:PlayerId,before:HeldNames) {
        let after=self.held_fame(holder);
        self.change_held_fame(&before,&after);
    }
    /// Moves each name from what a holder held before to what they hold now.
    pub(crate) fn change_held_fame(&mut self,before:&HeldNames,after:&HeldNames) {
        let mut people=Vec::new();each_change(&before.people,&after.people,|person,removed,added|people.push((person,removed,added)));
        for (person,removed,added) in people {self.change_fame(person,removed,added);}
        let mut guilds=Vec::new();each_change(&before.guilds,&after.guilds,|group,removed,added|guilds.push((group,removed,added)));
        for (group,removed,added) in guilds {self.change_guild_deeds(group,removed,added);}
    }

    pub(crate) fn validate_fame_history(&self)->Result<(),String> {
        if self.fame_totals.len()!=self.players.len()||self.fame_days.len()!=self.players.len()||self.fame_start_days.len()!=self.players.len() {return Err("fame subject slots disagree".into());}
        let mut expected=vec![0u64;self.players.len()];
        for holder in self.players.iter().filter(|holder|holder.is_alive()) {
            for (subject,weight) in self.held_fame(holder.id).people {
                let total=expected.get_mut(subject.index()).ok_or("held deed subject is outside the population")?;
                *total=total.checked_add(u64::from(weight)).ok_or("held fame total overflow")?;
            }
        }
        for player in &self.players {
            let days=&self.fame_days[player.id.index()];
            let start=self.fame_start_days[player.id.index()];
            if start>self.time.day()||u32::try_from(days.len()).ok()!=self.time.day().checked_sub(start).and_then(|elapsed|elapsed.checked_add(1))||days.iter().enumerate().any(|(index,sample)|start.checked_add(u32::try_from(index).unwrap_or(u32::MAX))!=Some(sample.day)) {return Err("fame calendar history is incomplete".into());}
            let total=self.fame_totals[player.id.index()];
            if days.last().is_none_or(|sample|sample.fame!=total) {return Err(format!("fame history for player {} ends at {:?}, not {total}",player.id.0,days.last().map(|sample|sample.fame)));}
            if total!=expected[player.id.index()] {return Err(format!("fame history disagrees with held deeds for player {}: held {total}, deeds {}",player.id.0,expected[player.id.index()]));}
        }
        let guilds=self.counted_guild_deeds();
        if (0..guilds.len().max(self.guild_deed_totals.len())).any(|at|guilds.get(at).copied().unwrap_or(0)!=self.guild_deeds(GroupId(u32::try_from(at).expect("group fits")))) {return Err("guild deed totals disagree with held guild deeds".into());}
        Ok(())
    }

    /// Fixtures that directly edit beliefs or authored weights must explicitly
    /// rebuild the current totals before exercising normal mutations.
    #[cfg(test)]
    pub(crate) fn sync_fame_fixture(&mut self) {
        self.fame_totals=self.players.iter().map(|person|self.counted_fame(person.id)).collect();
        self.guild_deed_totals=crate::shared::Shared::from(self.counted_guild_deeds());
        for (index,(days,&fame)) in self.fame_days.iter_mut().zip(&self.fame_totals).enumerate() {
            let start=self.fame_start_days[index];
            while start.checked_add(u32::try_from(days.len()).expect("day count fits")).is_some_and(|day|day<=self.time.day()) {let day=start.checked_add(u32::try_from(days.len()).expect("day count fits")).expect("day fits");days.push(crate::state::FameDay {day,fame});}
            days.last_mut().expect("a fame day exists").fame=fame;
        }
    }

    pub fn fame_rung(&self,person:PlayerId)->a2_protocol::FameRung {
        use a2_protocol::FameRung;
        let player=&self.players[person.index()];
        let known=&player.renown.named_floors;
        if known.len()>1&&known.len()>=self.content.floors.len() {return FameRung::KnownEverywhere;}
        let floor=self.content.floors.iter().find(|floor|floor.locations.contains(&player.body.location)).map(|floor|floor.number);
        if floor.is_some_and(|floor|known.contains(&floor)) {FameRung::KnownOnFloor} else if !known.is_empty() {FameRung::HeardOfHere} else {FameRung::Unknown}
    }

    /// A resolver reckoning of one holder's hearsay, using the same pure controller function.
    pub fn held_name(&self,holder:PlayerId,person:PlayerId)->a2_model::renown::Name {
        name_in(&self.content,&self.players[holder.index()].beliefs,person)
    }
    /// What `holder` holds of `person` for every deed but `deed`.
    pub(crate) fn held_name_besides(&self,holder:PlayerId,person:PlayerId,deed:a2_base::ids::DeedKindId)->a2_model::renown::Name {
        let Some(kind)=self.content.runtime.fact(FactName::Deed) else{return a2_model::renown::Name::default();};
        a2_model::renown::name(&self.content,person,self.players[holder.index()].beliefs.iter().filter(|belief|belief.key.kind==kind&&belief.key.a==person.0&&belief.key.b!=u32::from(deed.0)).map(status))
    }
    /// The game's tally of what living people hold of `person`, carried through every change. No controller reads it.
    pub fn fame(&self,person:PlayerId)->u64 {self.fame_totals[person.index()]}
    /// The same tally counted afresh from every living holder's beliefs.
    #[cfg(test)]
    pub(crate) fn counted_fame(&self,person:PlayerId)->u64 {
        self.players.iter().filter(|holder|holder.is_alive()).map(|holder|u64::from(self.held_name(holder.id,person).weight)).sum()
    }
    pub fn posted_registry(&self,location:LocationId)->Option<&RegistryBoard> {self.registries.iter().rev().find(|board|board.location==location)}
    pub(crate) fn witness_luck(&mut self,event:EventId,person:PlayerId,amount:i16) {
        let Some(kind)=self.content.runtime.fact(FactName::Luck) else{return;};
        let location=self.chronicle[event.index()].location;
        let mut witnesses=self.attended_players(&self.players[person.index()]);witnesses.push(person);
        witnesses.retain(|holder|self.players[holder.index()].is_alive()&&self.players[holder.index()].body.location==location);
        witnesses.sort_unstable();witnesses.dedup();
        for witness in witnesses {
            let key=FactKey {kind,a:person.0,b:0};
            let beliefs=&self.players[witness.index()].beliefs;
            let old=beliefs.binary_search_by_key(&key,|belief|belief.key).ok().map_or(0,|at|beliefs[at].value);
            self.learn_with_causes(witness,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:(old+i32::from(amount)).clamp(-1000,1000),confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[event]);
        }
    }
    /// A refusal's deed is judged before any belief changes.
    pub(crate) fn witness_refusal(&mut self,event:EventId,person:PlayerId) {
        if self.fame(person)>=u64::from(self.content.renown.cost_threshold)&&self.content.renown.cost_threshold>0 {
            let deed=self.content.renown.refusal_deed.expect("known refusals have an authored deed");
            self.witness_deed(event,person,deed);
        }
    }
    pub(crate) fn witness_deed(&mut self,event:EventId,person:PlayerId,deed:DeedKindId) {
        let Some(kind)=self.content.runtime.fact(FactName::Deed) else {return;};
        let (location,event_kind,event_value)={let recorded=&self.chronicle[event.index()];(recorded.location,recorded.kind,recorded.value)};
        let (regard,unit,every,witness_mode)={let def=&self.content.deeds[deed.index()];(def.regard,def.unit,def.every,def.witness)};
        if regard<0&&!(self.violence_innate(person,a2_content::runtime::TraitName::Evil)&&self.content.crime.accusation_deeds.contains(&deed))&&self.content.renown.cost_threshold>0&&self.fame(person)>=u64::from(self.content.renown.cost_threshold) {let cause=self.content.stress_cause(a2_content::stats::StressCauseName::Betrayed).expect("a damaging deed has a failure stress cause");self.strain_by(person,cause,i64::from(self.content.renown.failure_strain));}
        let key=FactKey {kind,a:person.0,b:u32::from(deed.0)};
        let counts=&mut self.players[person.index()].renown.deeds;
        if counts.is_empty() {counts.resize(self.content.deeds.len(),0);}
        let increment=match unit {a2_content::DeedUnit::Event=>1,a2_content::DeedUnit::Value=>u32::try_from(event_value).expect("deed units are nonnegative")};
        let previous=a2_base::fixed::mul_div(i64::from(counts[deed.index()]),1,i64::from(every));
        counts[deed.index()]=counts[deed.index()].checked_add(increment).expect("deed count fits");
        let count=i32::try_from(a2_base::fixed::mul_div(i64::from(counts[deed.index()]),1,i64::from(every))).expect("deed count fits");

        let mut witnesses:Vec<_>=match witness_mode {
            a2_content::DeedWitness::AllPresent=>self.players_at(location).iter().map(|present|&self.players[present.index()]).filter(|holder|holder.is_alive()&&holder.body.location==location).map(|holder|holder.id).collect(),
            a2_content::DeedWitness::Actors=>self.chronicle[event.index()].actors.iter().copied().filter(|person|self.players[person.index()].is_alive()).collect(),
            a2_content::DeedWitness::LocalAudience=> {
                // One performer-relative audience is frozen before anyone learns.
                // Participants and the living performer witness their own local act.
                let mut audience=self.attended_players(&self.players[person.index()]);
                audience.extend(self.chronicle[event.index()].actors.iter().copied());audience.push(person);
                audience.retain(|id|self.players[id.index()].is_alive()&&self.players[id.index()].body.location==location);
                audience.sort_unstable();audience.dedup();audience
            },
        };
        let needs_check=self.event_kind_needs_witness_check(event_kind);
        if needs_check {
            let recorded=&self.chronicle[event.index()];
            witnesses.retain(|who|self.event_known(recorded,*who));
        }
        self.witness_incidents(event,&witnesses);
        let every_u32=u32::from(every);
        let every_i64=i64::from(every);
        for &witness in &witnesses {
            let beliefs=&self.players[witness.index()].beliefs;
            let search=beliefs.binary_search_by_key(&key,|belief|belief.key);
            let held=search.ok().map(|at|(beliefs[at].value,beliefs[at].evidence.observed_remainder));
            let known=held.map_or(0,|(value,_)|value.max(0));
            let units=held.map_or(0,|(_,remainder)|remainder).checked_add(increment).expect("observed units fit");
            let advance=if every_u32==1 {i32::try_from(units).expect("observed increment fits")} else {i32::try_from(a2_base::fixed::mul_div(i64::from(units),1,every_i64)).expect("observed increment fits")};
            if witness==person&&i64::from(count)==previous {continue;}
            let value=if witness==person {count}else{known.checked_add(advance).expect("known deeds fit")};
            let mut evidence=a2_model::state::StoredEvidence::default();evidence.observed_remainder=if every_u32==1 {0} else {units%every_u32};
            self.learn_belief_with_causes_at(witness,Belief {learned_event:None,origin:None,evidence,key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[event],Some(search));
        }
        if self.players[person.index()].group.is_some()&&self.content.runtime.fact(FactName::GuildDeed).is_some() {
            if !needs_check {
                if !matches!(witness_mode,a2_content::DeedWitness::LocalAudience) {witnesses.sort_unstable();witnesses.dedup();}
                self.witness_guild_deed_to(event,person,deed,increment,&witnesses);
            } else {
                self.witness_guild_deed(event,person,deed);
            }
        }
    }
    /// Refresh only at the authored interval, using holders physically on this floor.
    pub(crate) fn post_registries(&mut self) {
        let Some(kind)=self.content.runtime.fact(FactName::Deed) else{return;};
        let towns:Vec<_>=self.content.locations.iter().filter(|location|location.kind==LocationKind::Town).map(|location|location.id).collect();
        for town in towns {
            let floor=self.content.floors.iter().find(|floor|floor.locations.contains(&town));
            // Group references once per holder while retaining their belief order.
            // Each name still forms a checked subtotal before joining the board.
            let holders:Vec<_>=self.players.iter().filter(|holder|holder.is_alive()&&floor.map_or(holder.body.location==town,|floor|floor.locations.contains(&holder.body.location))).map(|holder| {
                let mut deeds=std::collections::BTreeMap::<PlayerId,Vec<&Belief>>::new();
                for belief in &holder.beliefs {
                    if belief.key.kind==kind {deeds.entry(PlayerId(belief.key.a)).or_default().push(belief);}
                }
                deeds
            }).collect();
            let mut names=Vec::new();
            for person in &self.players {
                let mut weight=0u32;let mut standing=0i32;let mut deeds=std::collections::BTreeMap::<DeedKindId,(u32,i32)>::new();
                for holder in &holders {
                    let beliefs=holder.get(&person.id).map_or(&[][..],Vec::as_slice);
                    let name=a2_model::renown::name(&self.content,person.id,beliefs.iter().copied().map(status));weight=weight.checked_add(name.weight).expect("local fame fits");standing=standing.checked_add(name.standing).expect("local standing fits");
                    for belief in beliefs {let deed=DeedKindId(u16::try_from(belief.key.b).expect("deed id fits"));let row=deeds.entry(deed).or_default();row.0+=u32::from(belief.confidence.get());row.1=row.1.max(belief.value);}
                }
                if weight==0 {continue;}
                let (&deed,&(_,count))=deeds.iter().max_by_key(|(id,(heard,_))|(*heard,std::cmp::Reverse(**id))).expect("a name has deeds");
                names.push(RegistryName {person:person.id,weight,standing,deed,count});
            }
            names.sort_by_key(|name|(std::cmp::Reverse(name.weight),name.person));names.truncate(usize::from(self.content.renown.board_size));
            self.registries.push(RegistryBoard {location:town,day:self.time.day(),names});
        }
    }
    pub(crate) fn read_registry(&mut self,person:PlayerId) {
        self.read_crime_board(person);
        self.read_reviews(person);
        let Some(kind)=self.content.runtime.fact(FactName::Deed) else{return;};
        let Some(board)=self.posted_registry(self.players[person.index()].body.location) else{return;};
        let receipt=self.players[person.index()].renown.read_boards.binary_search_by_key(&board.location,|receipt|receipt.0);
        if receipt.is_ok_and(|at|self.players[person.index()].renown.read_boards[at].1==board.day) {return;}
        let board=board.clone();
        let read=&mut self.players[person.index()].renown.read_boards;
        match receipt {
            Ok(at)=>read[at].1=board.day,
            Err(at)=>read.insert(at,(board.location,board.day)),
        }
        if let Some(floor)=self.content.floors.iter().find(|floor|floor.locations.contains(&board.location)) {
            let named=&mut self.players[person.index()].renown.named_floors;
            match (board.names.iter().any(|name|name.person==person),named.binary_search(&floor.number)) {
                (true,Err(at))=>named.insert(at,floor.number),
                (false,Ok(at))=>{named.remove(at);},
                _=>{},
            }
        }
        for name in board.names {self.learn(person,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:name.person.0,b:u32::from(name.deed.0)},value:name.count,confidence:Permille::new(i32::from(self.content.renown.board_confidence)),source:Source::Registry(board.location),hops:1,learned:self.time,contested:false});}
    }
    pub(crate) fn renown_day(&mut self) {
        let rules=self.content.renown.clone();if rules.karma_limit==0 {return;}
        for player in &mut self.players {let karma=i32::from(player.renown.karma);player.renown.karma=(karma-karma.signum()*karma.abs().min(i32::from(rules.karma_settle))).min(i32::from(player.renown.ceiling)) as i16;}
        if self.time.day()%u32::from(rules.board_days)!=0 {return;}
        self.post_registries();
        for holder in &mut self.players {
            if !holder.is_alive() {continue;}
            let own=a2_model::renown::name(&self.content,holder.id,holder.beliefs.iter().map(status));
            for edge in &mut holder.relations {
                let rival=a2_model::renown::name(&self.content,edge.to,holder.beliefs.iter().map(status));
                if own.weight>0&&rival.weight>own.weight&&rival.weight>=rules.cost_threshold {edge.affinity=a2_base::Signed::new(i32::from(edge.affinity.get())-i32::from(rules.envy));}
            }
        }
        let people:Vec<_>=self.players.iter().filter(|person|person.is_alive()).map(|person|person.id).collect();
        for person in people {
            let a=u64::from(person.0);let b=u64::from(self.time.day());
            let mut stream=self.chance_stream(a2_base::rng::RngTag::Fortune,a,b);
            if !stream.roll(self,DrawKind::Fortune,person,Permille::new(i32::from(rules.fortune_odds))) {continue;}
            let drawn=stream.draw(self,DrawKind::FortuneKind,person,DrawOdds::Roll(Permille::new(500)));
            let good=drawn.happened();let lean=match drawn.odds {DrawOdds::Roll(odds)=>i32::from(odds.get())-500,_=>unreachable!()};
            let fortunes:Vec<_>=self.content.fortunes.iter().filter(|fortune|fortune.good==good).cloned().collect();
            let total: u32=fortunes.iter().map(|fortune|u32::from(fortune.weight)).sum();
            let mut roll=stream.range(self,DrawKind::FortuneChoice,person,0,total);
            let fortune=fortunes.iter().find(|fortune|{if roll<u32::from(fortune.weight) {true} else {roll-=u32::from(fortune.weight);false}}).expect("fortune weight covers draw");
            let state=&mut self.players[person.index()].renown;state.fortunes[usize::from(state.next)]=Some(Fortune {day:self.time.day(),kind:fortune.id,good,lean:i16::try_from(lean).expect("lean fits")});state.next=(state.next+1)%8;
            if fortune.col>0 {let col=u32::from(fortune.col);self.players[person.index()].wallet=self.players[person.index()].wallet.checked_add(col).expect("wallet fits");self.money_sources+=u64::from(col);self.ledger.money_source(crate::ledger::MoneySource::Fortune,u64::from(col));}
            if fortune.strain>0 {let cause=self.content.stress_cause(a2_content::stats::StressCauseName::Alone).expect("a harmful fortune has a stress cause");self.strain_by(person,cause,i64::from(fortune.strain));}
            let location=self.players[person.index()].body.location;
            let event=self.record(Receipt::Fortune {who:person,turn:fortune.id,lean},location);
            self.witness_luck(event,person,fortune.luck);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use crate::chance::Odds;
    fn world()->World {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=3;content.population.cast=false;content.population.friend_count=0;
        World::new(&content,crate::combat::tests::battle_pack(),751)
    }

    // Keep the eager refusal gate as an independent oracle for state and failure order.
    fn original_refusal(world:&mut World,event:EventId,person:PlayerId) {
        if world.fame(person)>=u64::from(world.content.renown.cost_threshold)&&world.content.renown.cost_threshold>0 {
            let deed=world.content.renown.refusal_deed.expect("known refusals have an authored deed");
            world.witness_deed(event,person,deed);
        }
    }

    fn compare_refusal(mut world:World,event:EventId)->Result<(),String> {
        let mut original=world.clone();
        let message=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|text|(*text).to_owned())).unwrap();
        let expected=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||original_refusal(&mut original,event,PlayerId(0)))).map_err(message);
        let actual=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||world.witness_refusal(event,PlayerId(0)))).map_err(message);
        assert_eq!(actual,expected);assert_eq!(world.snapshot(),original.snapshot());
        actual
    }

    fn refusal_world()->(World,EventId) {
        let mut world=world();let kind=world.content.runtime.fact(FactName::Deed).unwrap();
        {let content=std::sync::Arc::make_mut(&mut world.content);content.deeds[0].weight=10;content.deeds[0].regard=500;}
        for holder in &mut world.players {holder.beliefs.clear();}
        world.players[0].beliefs.push(Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:0,b:0},value:2,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});
        world.sync_fame_fixture();
        let event=world.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(1)},world.players[0].body.location);
        (world,event)
    }

    #[test]
    fn a_person_may_be_famous_past_what_thirty_two_bits_hold() {
        let (mut world,_)=refusal_world();
        let start=world.fame(PlayerId(0));
        world.fame_totals[0]=u64::from(u32::MAX);
        world.change_fame(PlayerId(0),0,start.try_into().unwrap());
        assert_eq!(world.fame(PlayerId(0)),u64::from(u32::MAX)+start);
    }

    #[test]
    fn refusal_fame_reuse_preserves_strain_deeds_and_complete_snapshot() {
        let (base,event)=refusal_world();let refusal=base.content.renown.refusal_deed.unwrap();assert_eq!(base.fame(PlayerId(0)),20);
        for regard in [-200,200] {for threshold in [0,19,20,21] {
            let mut world=base.clone();
            {let content=std::sync::Arc::make_mut(&mut world.content);content.deeds[refusal.index()].regard=regard;content.renown.cost_threshold=threshold;}
            let before=world.players[0].nerve.stress;let mut actual=world.clone();actual.witness_refusal(event,PlayerId(0));
            compare_refusal(world,event).unwrap();
            let witnessed=threshold>0&&threshold<=20;
            assert_eq!(actual.players[0].renown.deeds.get(refusal.index()).copied().unwrap_or(0),u32::from(witnessed));
            if witnessed&&regard<0 {assert!(actual.players[0].nerve.stress>before);}else{assert_eq!(actual.players[0].nerve.stress,before);}
        }}
    }

    #[test]
    fn refusal_fame_reuse_preserves_missing_definitions_and_witness_error_order() {
        let mut missing=World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),1);
        assert_eq!(missing.content.runtime.fact(FactName::Deed),None);
        for threshold in [0,1] {std::sync::Arc::make_mut(&mut missing.content).renown.cost_threshold=threshold;compare_refusal(missing.clone(),EventId(u32::MAX)).unwrap();}
        let before=missing.snapshot();missing.witness_deed(EventId(u32::MAX),PlayerId(u32::MAX),DeedKindId(u16::MAX));assert_eq!(missing.snapshot(),before);
        let (base,event)=refusal_world();
        for case in 0..4 {
            let mut world=base.clone();let mut receipt=event;
            std::sync::Arc::make_mut(&mut world.content).renown.cost_threshold=1;
            match case {
                0=>std::sync::Arc::make_mut(&mut world.content).renown.refusal_deed=None,
                1=>std::sync::Arc::make_mut(&mut world.content).renown.refusal_deed=Some(DeedKindId(u16::MAX)),
                2=>{receipt=EventId(u32::MAX);std::sync::Arc::make_mut(&mut world.content).renown.refusal_deed=Some(DeedKindId(u16::MAX));},
                3=>{let refusal=world.content.renown.refusal_deed.unwrap();world.players[0].renown.deeds=vec![0;world.content.deeds.len()];world.players[0].renown.deeds[refusal.index()]=u32::MAX;},
                _=>unreachable!(),
            }
            assert!(compare_refusal(world,receipt).is_err());
        }
    }

    fn audience_world(quota:i32,witness:a2_content::DeedWitness)->World {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=48;content.population.cast=false;content.population.friend_count=0;
        let curve=content.curves.iter_mut().find(|curve|curve.name==a2_content::runtime::CurveName::LocalAttentionStrangers.name()).unwrap();
        curve.curve=a2_base::Curve::new(&[(0,quota),(48,quota)]).unwrap();
        content.deeds.iter_mut().find(|deed|deed.name=="discovered").unwrap().witness=witness;
        World::new(&content,crate::combat::tests::battle_pack(),751)
    }

    fn discovered(world:&World)->DeedKindId {world.content.deeds.iter().find(|deed|deed.name=="discovered").unwrap().id}

    fn deed_holders(world:&World,person:PlayerId,deed:DeedKindId)->Vec<PlayerId> {
        let key=FactKey {kind:world.content.runtime.fact(FactName::Deed).unwrap(),a:person.0,b:u32::from(deed.0)};
        world.players.iter().filter(|holder|holder.beliefs.iter().any(|belief|belief.key==key)).map(|holder|holder.id).collect()
    }

    #[test]
    fn local_audience_keeps_participants_and_required_visible_peers_without_strangers() {
        for controller in [crate::Controller::Heuristic,crate::Controller::External(0)] {
            let mut world=audience_world(0,a2_content::DeedWitness::LocalAudience);let person=PlayerId(0);let location=world.players[0].body.location;
            world.players[0].controller=controller;
            world.join_party(person,PlayerId(1)).unwrap();
            world.raids.push(crate::state::Raid {id:RaidId(0),leader:person,members:vec![person,PlayerId(2)],active:true,muster:None,loot_cursor:0,boss:BossId(0)});
            for member in [person,PlayerId(2)] {world.players[member.index()].raid=Some(RaidId(0));}
            world.propose_membership(person,PlayerId(3),None).unwrap();let message=world.players[3].standing.inbox[0];world.reply(PlayerId(3),message,true).unwrap();
            for friend in [PlayerId(4),PlayerId(9),PlayerId(10),PlayerId(11)] {world.acquaint(person,friend).friend=true;}
            let meet=a2_protocol::Proposal::Meet {at:location,window:a2_protocol::Window {start:world.time.plus_minutes(60),end:world.time.plus_minutes(120)}};
            world.propose(person,PlayerId(5),meet.clone(),None).unwrap();let message=world.players[5].standing.inbox[0];world.reply(PlayerId(5),message,true).unwrap();
            world.propose(PlayerId(6),person,meet.clone(),None).unwrap();world.propose(person,PlayerId(7),meet,None).unwrap();
            world.players[9].life=crate::state::Life::Dead {at:world.time,event:EventId(0)};world.players[9].body.hp=0;
            world.players[10].body.location=LocationId(1);
            world.players[11].activity=Some(crate::state::Activity {id:EpisodeId(0),action:a2_protocol::Action::Travel {to:LocationId(1)},started:world.time,ends:world.time.plus_minutes(60),attribution:Default::default(),expedition:None});
            for holder in &mut world.players {holder.beliefs.clear();}
            world.sync_fame_fixture();
            let deed=discovered(&world);let event=world.record(Receipt::Conversation {speaker:person,partner:PlayerId(8)},location);let before=world.chronicle.len();
            world.witness_deed(event,person,deed);
            let expected=(0..=8).map(PlayerId).collect::<Vec<_>>();assert_eq!(deed_holders(&world,person,deed),expected);
            let key=FactKey {kind:world.content.runtime.fact(FactName::Deed).unwrap(),a:person.0,b:u32::from(deed.0)};
            let relearned=world.chronicle.range(before..).filter(|event|event.fact==Some(key)&&world.content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::FactLearned)).count();
            assert_eq!(relearned,0,"a witnessed deed is not told a second time as a learning");
            for witness in &expected {assert_eq!(world.knowledge_of(*witness,&key).and_then(|held|held.learned_event),Some(event),"each witness learned it at the deed itself");}
            assert_eq!(world.observe_view_minding(person,world.players[0].mind.status()).into_observation(),world.observe_state(person));
        }
    }

    #[test]
    fn local_audience_caps_strangers_and_reproduces_after_snapshot_restore() {
        for quota in [0,3,32] {
            let mut world=audience_world(quota,a2_content::DeedWitness::LocalAudience);let person=PlayerId(0);let location=world.players[0].body.location;let deed=discovered(&world);
            let snapshot=world.snapshot();let attended=world.attended_players(&world.players[0]);
            assert_eq!(attended,world.attended_players(&world.players[0]));assert_eq!(world.snapshot(),snapshot);
            let mut restored=World::restore(&world.content,&world.battle,&snapshot).unwrap();let mut repeated=world.clone();
            let mut expected=attended;expected.extend([person,PlayerId(47)]);expected.sort_unstable();expected.dedup();
            assert!(expected.iter().filter(|id|**id!=person&&**id!=PlayerId(47)).count()<=usize::try_from(quota).unwrap());
            for candidate in [&mut world,&mut restored,&mut repeated] {
                let event=candidate.record(Receipt::Conversation {speaker:person,partner:PlayerId(47)},location);candidate.witness_deed(event,person,deed);
                assert_eq!(deed_holders(candidate,person,deed),expected);
            }
            assert_eq!(world.snapshot(),restored.snapshot());assert_eq!(world.snapshot(),repeated.snapshot());assert_eq!(world.hash(),restored.hash());
        }
    }

    #[test]
    fn local_audience_filters_remote_actors_and_remote_or_dead_performers() {
        for performer_state in 0..3 {for remote_actor in [false,true] {
            let mut world=audience_world(0,a2_content::DeedWitness::LocalAudience);let person=PlayerId(0);let location=world.players[0].body.location;let deed=discovered(&world);
            if performer_state==1 {world.players[0].body.location=LocationId(1);}
            world.players[3].body.location=LocationId(1);world.acquaint(person,PlayerId(3)).friend=true;
            if remote_actor {world.players[2].body.location=LocationId(1);}else{world.players[2].life=crate::state::Life::Dead {at:world.time,event:EventId(0)};world.players[2].body.hp=0;}
            if performer_state==2 {world.players[0].life=crate::state::Life::Dead {at:world.time,event:EventId(0)};world.players[0].body.hp=0;}
            let event=world.record(Receipt::Conversation {speaker:PlayerId(1),partner:PlayerId(2)},location);world.witness_deed(event,person,deed);
            assert_eq!(deed_holders(&world,person,deed),if performer_state==0 {vec![person,PlayerId(1)]}else{vec![PlayerId(1)]});
        }}
    }

    #[test]
    fn existing_deed_witness_policies_keep_their_presence_rules() {
        for witness in [a2_content::DeedWitness::AllPresent,a2_content::DeedWitness::Actors] {
            let mut world=audience_world(0,witness);let location=world.players[0].body.location;let deed=discovered(&world);
            world.players[2].body.location=LocationId(1);world.players[3].life=crate::state::Life::Dead {at:world.time,event:EventId(0)};world.players[3].body.hp=0;
            world.players[4].activity=Some(crate::state::Activity {id:EpisodeId(0),action:a2_protocol::Action::Travel {to:LocationId(1)},started:world.time,ends:world.time.plus_minutes(60),attribution:Default::default(),expedition:None});
            let expected=match witness {
                a2_content::DeedWitness::AllPresent=>world.players.iter().filter(|holder|holder.is_alive()&&holder.body.location==location).map(|holder|holder.id).collect::<Vec<_>>(),
                a2_content::DeedWitness::Actors=>vec![PlayerId(1),PlayerId(2)],
                a2_content::DeedWitness::LocalAudience=>unreachable!(),
            };
            let event=world.record(Receipt::Conversation {speaker:PlayerId(1),partner:PlayerId(2)},location);world.witness_deed(event,PlayerId(0),deed);
            assert_eq!(deed_holders(&world,PlayerId(0),deed),expected);
        }
    }

    fn scalar_registry_boards(world:&World)->Vec<RegistryBoard> {
        let Some(kind)=world.content.runtime.fact(FactName::Deed) else{return Vec::new();};
        world.content.locations.iter().filter(|location|location.kind==LocationKind::Town).map(|town| {
            let floor=world.content.floors.iter().find(|floor|floor.locations.contains(&town.id));
            let holders:Vec<_>=world.players.iter().filter(|holder|holder.is_alive()&&floor.map_or(holder.body.location==town.id,|floor|floor.locations.contains(&holder.body.location))).collect();
            let mut names=Vec::new();
            for person in &world.players {
                let mut weight=0u32;let mut standing=0i32;let mut deeds=std::collections::BTreeMap::<DeedKindId,(u32,i32)>::new();
                for holder in &holders {
                    let name=a2_model::renown::name(&world.content,person.id,holder.beliefs.iter().map(status));
                    weight=weight.checked_add(name.weight).expect("local fame fits");standing=standing.checked_add(name.standing).expect("local standing fits");
                    for belief in &holder.beliefs {
                        if belief.key.kind==kind&&belief.key.a==person.id.0 {
                            let row=deeds.entry(DeedKindId(u16::try_from(belief.key.b).expect("deed id fits"))).or_default();
                            row.0+=u32::from(belief.confidence.get());row.1=row.1.max(belief.value);
                        }
                    }
                }
                if weight==0 {continue;}
                let (&deed,&(_,count))=deeds.iter().max_by_key(|(id,(heard,_))|(*heard,std::cmp::Reverse(**id))).expect("a name has deeds");
                names.push(RegistryName {person:person.id,weight,standing,deed,count});
            }
            names.sort_by_key(|name|(std::cmp::Reverse(name.weight),name.person));names.truncate(usize::from(world.content.renown.board_size));
            RegistryBoard {location:town.id,day:world.time.day(),names}
        }).collect()
    }

    #[test]
    fn registry_aggregation_matches_scalar_deeds_and_holder_boundaries() {
        let mut world=world();
        let kind=world.content.runtime.fact(FactName::Deed).unwrap();
        let luck=world.content.runtime.fact(FactName::Luck).unwrap();
        let first_floor=world.content.floors[0].clone();
        let town=first_floor.locations.iter().copied().find(|id|world.content.locations[id.index()].kind==LocationKind::Town).unwrap();
        let field=first_floor.locations.iter().copied().find(|id|world.content.locations[id.index()].kind!=LocationKind::Town).unwrap();
        let remote=world.content.floors[1].locations.iter().copied().find(|id|world.content.locations[id.index()].kind==LocationKind::Town).unwrap();
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.deeds[0].weight=7;content.deeds[0].regard=333;
        content.deeds[1].weight=5;content.deeds[1].regard=-701;
        content.renown.board_size=2;
        let held=|person:u32,deed:u32,value,confidence|Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:person,b:deed},value,confidence:Permille::new(confidence),source:Source::Observed,hops:0,learned:world.time,contested:false};
        world.players[0].body.location=town;world.players[1].body.location=field;world.players[2].body.location=remote;
        world.players[0].beliefs=vec![held(1,1,3,1000),held(0,0,2,500),held(0,1,3,1000),held(0,0,4,500),held(1,0,3,1000),held(0,0,99,0),held(2,0,-3,1000),Belief {key:FactKey {kind:luck,a:0,b:0},..held(0,0,100,1000)}];
        world.players[1].beliefs=vec![held(0,1,1,333),held(0,0,1,333)];
        world.players[2].beliefs=vec![held(2,1,5,1000)];
        let first=world.players[0].beliefs.iter().find(|belief|belief.key==FactKey {kind,a:0,b:0}).unwrap();
        assert_eq!(first.value,2);
        assert_eq!(a2_model::renown::name(&world.content,PlayerId(0),world.players[0].beliefs.iter().map(status)),a2_model::renown::Name {weight:36,standing:-5});
        for dead_holder in [false,true] {
            if dead_holder {world.players[1].life=crate::state::Life::Dead {at:world.time,event:EventId(0)};}
            for reverse in [false,true] {
                if reverse {for holder in &mut world.players {holder.beliefs.reverse();}}
                let expected=scalar_registry_boards(&world);
                world.registries.clear();world.post_registries();
                assert_eq!(postcard::to_allocvec(&world.registries).unwrap(),postcard::to_allocvec(&expected).unwrap());
                let local=world.posted_registry(town).unwrap();
                assert_eq!(local.names[0],RegistryName {person:PlayerId(0),weight:if dead_holder {36}else{39},standing:if dead_holder {-5}else{-6},deed:DeedKindId(0),count:99});
                assert_eq!(local.names[1].person,PlayerId(1));
                assert_eq!(world.posted_registry(remote).unwrap().names[0].person,PlayerId(2));
            }
        }
        for holder in &mut world.players {holder.beliefs.clear();}
        std::sync::Arc::make_mut(&mut world.content).deeds.clear();
        let expected=scalar_registry_boards(&world);
        world.registries.clear();world.post_registries();assert_eq!(world.registries,crate::shared::Shared::from(expected));
        assert!(world.registries.iter().all(|board|board.names.is_empty()));
    }

    #[test]
    fn registry_keeps_signed_standing_subtotals_per_holder() {
        let mut world=world();
        let kind=world.content.runtime.fact(FactName::Deed).unwrap();
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.deeds[0].weight=1;content.deeds[0].regard=30000;
        content.deeds[1].weight=1;content.deeds[1].regard=-30000;
        let held=|deed:u32,value|Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:0,b:deed},value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false};
        world.players[0].beliefs=vec![held(0,47_000_000),held(1,13_000_000)];
        world.players[1].beliefs=vec![held(0,50_000_000),held(1,50_000_000)];
        world.players[2].beliefs.clear();
        let expected=scalar_registry_boards(&world);
        world.post_registries();assert_eq!(world.registries,crate::shared::Shared::from(expected));
        let named=&world.posted_registry(world.players[0].body.location).unwrap().names[0];
        assert_eq!((named.weight,named.standing),(160_000_000,1_020_000_000));
    }

    #[test]
    fn native_names_match_scalar_sorted_deed_ranges() {
        let mut world=world();
        let kind=world.content.runtime.fact(FactName::Deed).unwrap();
        let other=world.content.facts.iter().find(|fact|fact.id!=kind).unwrap().id;
        {let content=std::sync::Arc::make_mut(&mut world.content);content.deeds[0].weight=7;content.deeds[0].regard=333;content.deeds[1].weight=5;content.deeds[1].regard=-701;}
        for confidence in [0,1,333,1000] {for duplicate in [false,true] {
            for holder in &mut world.players {
                let held=|person,deed,value|Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:person,b:deed},value,confidence:Permille::new(confidence),source:Source::Observed,hops:0,learned:world.time,contested:false};
                holder.beliefs=vec![held(0,0,9),held(0,1,2),held(1,0,-4),held(2,1,3),held(4,0,7),Belief {key:FactKey {kind:other,a:0,b:0},..held(0,0,i32::MAX)}];
                if duplicate {holder.beliefs.push(held(0,0,4));}
                holder.beliefs.sort_by_key(|belief|belief.key);
            }
            for person in [PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3),PlayerId(4),PlayerId(5),PlayerId(u32::MAX)] {
                for holder in &world.players {
                    assert_eq!(world.held_name(holder.id,person),a2_model::renown::name(&world.content,person,holder.beliefs.iter().map(status)));
                }
                let expected=world.players.iter().filter(|holder|holder.is_alive()).map(|holder|u64::from(a2_model::renown::name(&world.content,person,holder.beliefs.iter().map(status)).weight)).sum::<u64>();
                assert_eq!(world.counted_fame(person),expected);
            }
        }}
        world.players[2].life=crate::state::Life::Dead {at:world.time,event:EventId(0)};
        let expected=world.players.iter().take(2).map(|holder|u64::from(a2_model::renown::name(&world.content,PlayerId(0),holder.beliefs.iter().map(status)).weight)).sum::<u64>();
        assert_eq!(world.counted_fame(PlayerId(0)),expected);
        let missing=World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),1);
        assert_eq!(missing.content.runtime.fact(FactName::Deed),None);
        assert_eq!(missing.held_name(PlayerId(0),PlayerId(0)),a2_model::renown::Name::default());assert_eq!(missing.counted_fame(PlayerId(0)),0);
    }

    #[test]
    fn native_name_ranges_preserve_checked_weight_standing_and_fame_failures() {
        let mut world=world();let kind=world.content.runtime.fact(FactName::Deed).unwrap();
        let held=|deed,value|Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:0,b:deed},value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false};
        let message=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|text|(*text).to_owned())).unwrap();
        for (weight,regard,count,two_deeds) in [(u16::MAX,0,i32::MAX,false),(1,30000,100_000_000,false),(1,30000,50_000_000,true)] {
            {let content=std::sync::Arc::make_mut(&mut world.content);for deed in &mut content.deeds[..2] {deed.weight=weight;deed.regard=regard;}}
            world.players[0].beliefs=vec![held(0,count)];if two_deeds {world.players[0].beliefs.push(held(1,count));}
            let expected=std::panic::catch_unwind(||a2_model::renown::name(&world.content,PlayerId(0),world.players[0].beliefs.iter().map(status))).map_err(message);
            let actual=std::panic::catch_unwind(||world.held_name(PlayerId(0),PlayerId(0))).map_err(message);
            assert!(expected.is_err());assert_eq!(actual,expected);
        }
        {let deed=&mut std::sync::Arc::make_mut(&mut world.content).deeds[0];deed.weight=1;deed.regard=0;}
        for holder in &mut world.players {holder.beliefs=vec![held(0,1_500_000_000)];}
        let expected:u64=world.players.iter().map(|holder|u64::from(a2_model::renown::name(&world.content,PlayerId(0),holder.beliefs.iter().map(status)).weight)).sum();
        assert!(expected>u64::from(u32::MAX),"three holders of a billion and a half each make a fame past thirty-two bits");
        assert_eq!(world.counted_fame(PlayerId(0)),expected);
    }
    #[test]
    fn witnessed_deeds_travel_with_confidence_and_fame_counts_living_holders() {
        let mut world=world();let place=world.players[0].body.location;world.players[2].body.location=world.content.locations.iter().find(|location|location.id!=place).unwrap().id;
        let event=world.record(Receipt::Discovery {explorer:PlayerId(0)},place);
        let kind=world.content.runtime.fact(FactName::Deed).unwrap();
        assert_eq!(world.players[0].renown.karma,5);
        assert!(world.players[2].beliefs.iter().all(|belief|belief.key.kind!=kind));
        let deed=world.players[1].beliefs.iter().find(|belief|belief.key.kind==kind).unwrap().clone();
        let before=world.fame(PlayerId(0));world.players[2].body.location=place;assert!(world.social_can_talk(PlayerId(1),PlayerId(2)));world.tell_fact(PlayerId(1),PlayerId(2),deed);
        assert!(world.fame(PlayerId(0))>before);
        assert!(world.players[2].beliefs.iter().any(|belief|belief.key.kind==kind&&belief.hops==1));
        world.players[2].life=crate::state::Life::Dead {at:world.time,event};assert_eq!(world.counted_fame(PlayerId(0)),before);
    }
    #[test]
    fn registry_is_local_and_stays_posted_until_its_next_publication() {
        let mut world=world();let place=world.players[0].body.location;
        world.record(Receipt::Discovery {explorer:PlayerId(0)},place);world.post_registries();
        let posted=world.posted_registry(place).unwrap().clone();let before=world.fame(PlayerId(0));
        world.record(Receipt::Discovery {explorer:PlayerId(0)},place);
        assert!(world.fame(PlayerId(0))>before);assert_eq!(world.posted_registry(place),Some(&posted));
        world.read_registry(PlayerId(1));assert!(world.observe(PlayerId(1)).me.registry.is_some());
        let remote=world.content.floors.iter().find(|floor|!floor.locations.contains(&place)).and_then(|floor|floor.locations.iter().copied().find(|id|world.content.locations[id.index()].kind==LocationKind::Town)).unwrap();
        assert!(world.posted_registry(remote).unwrap().names.is_empty());
    }
    #[test]
    fn clearing_a_boss_credits_the_named_leader_and_keeps_the_other_participants() {
        let mut world=world();let location=world.players[0].body.location;
        let event=world.record(Receipt::BossCleared {leader:PlayerId(1),raiders:vec![PlayerId(0)].into_iter().collect(),boss:BossId(0)},location);
        let kind=world.content.runtime.fact(FactName::Deed).unwrap();
        let deed=world.content.deeds.iter().find(|deed|deed.name=="led-boss-clear").unwrap().id;
        assert_eq!(world.chronicle[event.index()].actors,[PlayerId(1),PlayerId(0)]);
        assert!(world.players[2].beliefs.iter().any(|belief|belief.key.kind==kind&&belief.key.b==u32::from(deed.0)&&belief.key.a==1));
        assert!(world.players[2].beliefs.iter().all(|belief|belief.key.kind!=kind||belief.key.b!=u32::from(deed.0)||belief.key.a!=0));
    }
    #[test]
    fn counted_wounds_make_a_deed_only_when_the_authored_hundred_is_reached() {
        let mut world=world();let location=world.players[0].body.location;
        let deed=world.content.deeds.iter().find(|deed|deed.unit==a2_content::DeedUnit::Value).unwrap().id;
        let kind=world.content.runtime.fact(FactName::Deed).unwrap();
        world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:99},location);
        assert!(world.players[1].beliefs.iter().any(|belief|belief.key.kind==kind&&belief.key.b==u32::from(deed.0)&&belief.value==0&&belief.evidence.observed_remainder==99));
        world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:1},location);
        assert!(world.players[1].beliefs.iter().any(|belief|belief.key.kind==kind&&belief.key.b==u32::from(deed.0)&&belief.value==1));
    }
    #[test]
    fn reading_one_registry_publication_twice_does_not_reinforce_its_claims() {
        let mut world=world();let location=world.players[0].body.location;
        world.record(Receipt::Discovery {explorer:PlayerId(0)},location);world.post_registries();
        let kind=world.content.runtime.fact(FactName::Deed).unwrap();world.players[2].beliefs.retain(|belief|belief.key.kind!=kind);
        world.sync_fame_fixture();
        world.read_registry(PlayerId(2));let first=world.snapshot();
        world.read_registry(PlayerId(2));assert_eq!(first,world.snapshot());
    }
    #[test]
    fn karma_leans_opposite_directions_without_exposing_it_to_controllers() {
        let mut world=world();let person=PlayerId(0);
        world.players[0].renown.karma=1000;
        let positive=world.chance(DrawKind::Infection,person,1,2,Odds::roll(Permille::new(500)));
        let before=world.observe(person);
        world.players[0].renown.karma=-1000;
        let negative=world.chance(DrawKind::Infection,person,1,2,Odds::roll(Permille::new(500)));
        assert_eq!(positive.odds,DrawOdds::Roll(Permille::new(450)));assert_eq!(negative.odds,DrawOdds::Roll(Permille::new(550)));
        assert_eq!(before,world.observe(person));
    }
    #[test]
    fn snapshot_retains_hidden_judgment_and_fortune_receipts() {
        let mut world=world();world.players[0].renown.karma=700;world.renown_day();
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(world.hash(),restored.hash());
    }
    #[test]
    fn fortunes_of_both_kinds_make_luck_beliefs_and_conserve_money() {
        let mut world=world();std::sync::Arc::make_mut(&mut world.content).renown.fortune_odds=1000;world.content_fp=world.content.fingerprint();
        for week in 1..20 {world.time=a2_base::SimTime(week*7*1440);world.renown_day();}
        let kind=world.content.runtime.fact(FactName::Luck).unwrap();
        assert!(world.players.iter().any(|person|person.renown.fortunes.iter().flatten().any(|fortune|fortune.good)));
        assert!(world.players.iter().any(|person|person.renown.fortunes.iter().flatten().any(|fortune|!fortune.good)));
        assert!(world.players.iter().any(|person|person.beliefs.iter().any(|belief|belief.key.kind==kind)));
        world.ledger.validate(&world.ledger_holdings()).unwrap();

    }

    #[test]
    fn fame_touch_deltas_match_full_recomputation_across_randomized_sequences() {
        let mut world=world();
        let deed=world.content.runtime.fact(FactName::Deed).expect("fixture has deed fact");
        let deed_count=u32::try_from(world.content.deeds.len()).unwrap();
        let n_players=u32::try_from(world.players.len()).unwrap();
        let base_time=world.time.0;
        let mut rng=a2_base::rng::Pcg32::new(0x4641_4d45_544f_5543,1);
        for step in 0..120u32 {
            let holder=PlayerId(rng.range(0,n_players));
            let subject=PlayerId(rng.range(0,n_players));
            let deed_id=rng.range(0,deed_count);
            let value=rng.range(0,6) as i32;
            let conf=Permille::new(rng.range(100,1001) as i32);
            world.time=a2_base::SimTime(base_time+step*2);
            let key=FactKey {kind:deed,a:subject.0,b:deed_id};
            let belief=Belief {learned_event:None,origin:None,evidence:Default::default(),key,value,confidence:conf,source:Source::Observed,hops:0,learned:world.time,contested:false};
            world.learn_belief(holder,belief);
            world.validate_fame_history().expect("incremental fame matches full recomputation");
        }
    }
}

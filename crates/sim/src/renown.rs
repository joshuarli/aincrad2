//! Objective judgment stays here; fame is truth about subjective, local hearsay.
use a2_base::{ids::*,Permille};
use a2_content::{runtime::{FactName,ChronicleName},DrawKind,LocationKind};
use a2_protocol::{BeliefStatus,BeliefSource};
use serde::{Serialize,Deserialize};
use crate::{World,state::{Belief,FactKey,Source},chance::DrawOdds};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Fortune {pub day:u32,pub kind:FortuneKindId,pub good:bool,pub lean:i16}
/// Private judgment and a bounded receipt ring; neither is projected to controllers.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Renown {pub karma:i16,pub ceiling:i16,pub fortunes:[Option<Fortune>;8],pub next:u8,pub deeds:Vec<u32>,pub named_floors:Vec<u8>,pub read_boards:Vec<(LocationId,u32)>}
impl Renown {pub fn new(ceiling:i16)->Self {Self {karma:0,ceiling,fortunes:[None;8],next:0,deeds:Vec::new(),named_floors:Vec::new(),read_boards:Vec::new()}}}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct RegistryName {pub person:PlayerId,pub weight:u32,pub standing:i32,pub deed:DeedKindId,pub count:i32}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct RegistryBoard {pub location:LocationId,pub day:u32,pub names:Vec<RegistryName>}
fn status(belief:&Belief)->BeliefStatus {BeliefStatus {fact:belief.key.into(),value:belief.value,confidence:belief.confidence,source:BeliefSource::Observed,learned:belief.learned,last_confirmed:belief.learned,hops:belief.hops}}
impl World {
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
        a2_model::renown::name(&self.content,person,self.players[holder.index()].beliefs.iter().map(status))
    }
    /// The game's tally of what living people hold, in person order. No controller reads it.
    pub fn fame(&self,person:PlayerId)->u32 {
        self.players.iter().filter(|holder|holder.is_alive()).map(|holder|a2_model::renown::name(&self.content,person,holder.beliefs.iter().map(status)).weight).try_fold(0u32,|sum,value|sum.checked_add(value)).expect("fame fits")
    }
    pub fn posted_registry(&self,location:LocationId)->Option<&RegistryBoard> {self.registries.iter().rev().find(|board|board.location==location)}
    pub(crate) fn witness_luck(&mut self,event:EventId,person:PlayerId,amount:i16) {
        let Some(kind)=self.content.runtime.fact(FactName::Luck) else{return;};
        let location=self.chronicle[event.index()].location;
        let witnesses:Vec<_>=self.players.iter().filter(|holder|holder.is_alive()&&holder.body.location==location).map(|holder|holder.id).collect();
        for witness in witnesses {
            let key=FactKey {kind,a:person.0,b:0};let old=self.players[witness.index()].beliefs.iter().find(|belief|belief.key==key).map_or(0,|belief|belief.value);
            self.learn_with_causes(witness,Belief {key,value:(old+i32::from(amount)).clamp(-1000,1000),confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},vec![event]);
        }
    }
    pub(crate) fn witness_deed(&mut self,event:EventId,person:PlayerId,deed:DeedKindId) {
        let Some(kind)=self.content.runtime.fact(FactName::Deed) else {return;};
        let location=self.chronicle[event.index()].location;
        if self.content.deeds[deed.index()].regard<0&&self.content.renown.cost_threshold>0&&self.fame(person)>=self.content.renown.cost_threshold {let cause=self.content.stress_cause(a2_content::stats::StressCauseName::Betrayed).expect("a damaging deed has a failure stress cause");self.strain_by(person,cause,i64::from(self.content.renown.failure_strain));}
        let key=FactKey {kind,a:person.0,b:u32::from(deed.0)};
        let counts=&mut self.players[person.index()].renown.deeds;
        if counts.is_empty() {counts.resize(self.content.deeds.len(),0);}
        let definition=&self.content.deeds[deed.index()];
        let increment=match definition.unit {a2_content::DeedUnit::Event=>1,a2_content::DeedUnit::Value=>u32::try_from(self.chronicle[event.index()].value).expect("deed units are nonnegative")};
        let previous=a2_base::fixed::mul_div(i64::from(counts[deed.index()]),1,i64::from(definition.every));
        counts[deed.index()]=counts[deed.index()].checked_add(increment).expect("deed count fits");
        let count=i32::try_from(a2_base::fixed::mul_div(i64::from(counts[deed.index()]),1,i64::from(definition.every))).expect("deed count fits");
        if i64::from(count)==previous {return;}
        let witnesses:Vec<_>=match self.content.deeds[deed.index()].witness {
            a2_content::DeedWitness::AllPresent=>self.players.iter().filter(|holder|holder.is_alive()&&holder.body.location==location).map(|holder|holder.id).collect(),
            a2_content::DeedWitness::Actors=>self.chronicle[event.index()].actors.iter().copied().filter(|person|self.players[person.index()].is_alive()).collect(),
        };
        for witness in witnesses {self.learn_with_causes(witness,Belief {key,value:count,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},vec![event]);}
    }
    /// Refresh only at the authored interval, using holders physically on this floor.
    pub(crate) fn post_registries(&mut self) {
        let Some(kind)=self.content.runtime.fact(FactName::Deed) else{return;};
        let towns:Vec<_>=self.content.locations.iter().filter(|location|location.kind==LocationKind::Town).map(|location|location.id).collect();
        for town in towns {
            let floor=self.content.floors.iter().find(|floor|floor.locations.contains(&town));
            let holders:Vec<_>=self.players.iter().filter(|holder|holder.is_alive()&&floor.map_or(holder.body.location==town,|floor|floor.locations.contains(&holder.body.location))).collect();
            let mut names=Vec::new();
            for person in &self.players {
                let mut weight=0u32;let mut standing=0i32;let mut deeds=std::collections::BTreeMap::<DeedKindId,(u32,i32)>::new();
                for holder in &holders {
                    let name=a2_model::renown::name(&self.content,person.id,holder.beliefs.iter().map(status));weight=weight.checked_add(name.weight).expect("local fame fits");standing=standing.checked_add(name.standing).expect("local standing fits");
                    for belief in &holder.beliefs {if belief.key.kind==kind&&belief.key.a==person.id.0 {let deed=DeedKindId(u16::try_from(belief.key.b).expect("deed id fits"));let row=deeds.entry(deed).or_default();row.0+=u32::from(belief.confidence.get());row.1=row.1.max(belief.value);}}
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
        let Some(kind)=self.content.runtime.fact(FactName::Deed) else{return;};
        let Some(board)=self.posted_registry(self.players[person.index()].body.location).cloned() else{return;};
        let read=&mut self.players[person.index()].renown.read_boards;
        match read.binary_search_by_key(&board.location,|receipt|receipt.0) {
            Ok(at)=>{if read[at].1==board.day {return;}read[at].1=board.day;},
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
        for name in board.names {self.learn(person,Belief {key:FactKey {kind,a:name.person.0,b:u32::from(name.deed.0)},value:name.count,confidence:Permille::new(i32::from(self.content.renown.board_confidence)),source:Source::Registry(board.location),hops:1,learned:self.time,contested:false});}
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
            let event=self.record_with_slots(ChronicleName::Fortune,vec![person],location,None,None,None,i32::from(fortune.id.0),Some(lean));
            self.witness_luck(event,person,fortune.luck);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chance::Odds;
    fn world()->World {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=3;content.population.cast=false;content.population.friend_count=0;
        World::new(&content,crate::combat::tests::battle_pack(),751)
    }
    #[test]
    fn witnessed_deeds_travel_with_confidence_and_fame_counts_living_holders() {
        let mut world=world();let place=world.players[0].body.location;world.players[2].body.location=world.content.locations.iter().find(|location|location.id!=place).unwrap().id;
        let event=world.record(ChronicleName::Discovery,vec![PlayerId(0)],place,None,None,0);
        let kind=world.content.runtime.fact(FactName::Deed).unwrap();
        assert_eq!(world.players[0].renown.karma,5);
        assert!(world.players[2].beliefs.iter().all(|belief|belief.key.kind!=kind));
        let deed=world.players[1].beliefs.iter().find(|belief|belief.key.kind==kind).unwrap().clone();
        let before=world.fame(PlayerId(0));world.players[2].body.location=place;assert!(world.social_can_talk(PlayerId(1),PlayerId(2)));world.tell_fact(PlayerId(1),PlayerId(2),deed);
        assert!(world.fame(PlayerId(0))>before);
        assert!(world.players[2].beliefs.iter().any(|belief|belief.key.kind==kind&&belief.hops==1));
        world.players[2].life=crate::state::Life::Dead {at:world.time,event};assert_eq!(world.fame(PlayerId(0)),before);
    }
    #[test]
    fn registry_is_local_and_stays_posted_until_its_next_publication() {
        let mut world=world();let place=world.players[0].body.location;
        world.record(ChronicleName::Discovery,vec![PlayerId(0)],place,None,None,0);world.post_registries();
        let posted=world.posted_registry(place).unwrap().clone();let before=world.fame(PlayerId(0));
        world.record(ChronicleName::Discovery,vec![PlayerId(0)],place,None,None,0);
        assert!(world.fame(PlayerId(0))>before);assert_eq!(world.posted_registry(place),Some(&posted));
        world.read_registry(PlayerId(1));assert!(world.observe(PlayerId(1)).me.registry.is_some());
        let remote=world.content.floors.iter().find(|floor|!floor.locations.contains(&place)).and_then(|floor|floor.locations.iter().copied().find(|id|world.content.locations[id.index()].kind==LocationKind::Town)).unwrap();
        assert!(world.posted_registry(remote).unwrap().names.is_empty());
    }
    #[test]
    fn clearing_a_boss_credits_the_named_leader_and_keeps_the_other_participants() {
        let mut world=world();let location=world.players[0].body.location;
        let event=world.record(ChronicleName::BossCleared,vec![PlayerId(1),PlayerId(0)],location,None,None,0);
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
        world.record(ChronicleName::Treated,vec![PlayerId(0),PlayerId(1)],location,None,None,99);
        assert!(world.players[1].beliefs.iter().all(|belief|belief.key.kind!=kind||belief.key.b!=u32::from(deed.0)));
        world.record(ChronicleName::Treated,vec![PlayerId(0),PlayerId(1)],location,None,None,1);
        assert!(world.players[1].beliefs.iter().any(|belief|belief.key.kind==kind&&belief.key.b==u32::from(deed.0)&&belief.value==1));
    }
    #[test]
    fn reading_one_registry_publication_twice_does_not_reinforce_its_claims() {
        let mut world=world();let location=world.players[0].body.location;
        world.record(ChronicleName::Discovery,vec![PlayerId(0)],location,None,None,0);world.post_registries();
        let kind=world.content.runtime.fact(FactName::Deed).unwrap();world.players[2].beliefs.retain(|belief|belief.key.kind!=kind);
        world.read_registry(PlayerId(2));let first=world.players[2].beliefs.clone();
        world.read_registry(PlayerId(2));assert_eq!(first,world.players[2].beliefs);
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
}

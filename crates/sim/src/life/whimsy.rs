//! Discovery happens when an ordinary episode finishes. Projections only read its record.
use crate::receipt::Receipt;
use a2_base::{SimTime, Permille, ids::*};
use a2_content::{Content, MomentDef, MomentOccasion, DrawKind, ItemKind, Way};
use a2_content::runtime::{ChronicleName, FactName};
use a2_content::stats::Stat;
pub use a2_model::whimsy::First;
use a2_protocol::{Action, Failure, FirstStatus, JournalSubject, KnownMoment, KeepsakeStatus, WhimsyStatus, SheetTrait};
use serde::{Deserialize, Serialize};
use crate::{World, Player, Belief, FactKey, Source};
use crate::chance::Odds;

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct MomentState { pub first_finder:Option<PlayerId>, pub found:Option<SimTime>, pub name:Option<String> }

pub(in crate::life) fn at_hour(hour:u8,hours:(u8,u8))->bool {if hours.0<=hours.1 {(hours.0..=hours.1).contains(&hour)}else{hour>=hours.0||hour<=hours.1}}
fn occasion(content:&Content,action:&Action)->Option<MomentOccasion> {
    Some(match action {Action::Travel {..}=>MomentOccasion::Walk,Action::Forage {..}|Action::Stalk {..}=>MomentOccasion::Forage,Action::Fish {..}=>MomentOccasion::Fish,Action::HangOut {..}=>MomentOccasion::Evening,
        Action::Relax {pastime,..}=>match content.pastimes[pastime.index()].needs {Some(a2_content::PastimeNeed::Vista)=>MomentOccasion::Vista,_=>MomentOccasion::Evening},_=>return None})
}
impl World {
    pub(crate) fn complete_whimsy(&mut self,members:&[PlayerId],action:&Action,episode:EpisodeId) {
        let mut participants=members.to_vec();participants.sort();let members=participants.as_slice();
        for &id in members {if self.players[id.index()].is_alive() {
            self.note_first(id,First::Place(self.players[id.index()].body.location));
        }}
        let Some(occasion)=occasion(&self.content,action) else {return;};
        if self.content.moments.is_empty() {return;}
        for &id in members {
            let player=&self.players[id.index()];
            if !player.is_alive()||player.episode_damage>0||player.whimsy.last_moment.is_some_and(|at|self.time.0-at.0<u32::from(self.content.whimsy.cooldown_minutes)) {continue;}
            let notice=self.stat(id,Stat::Notice,i32::from(self.content.whimsy.notice));
            let eligible=|def:&&MomentDef|def.location==player.body.location&&def.occasion==occasion
                &&at_hour(u8::try_from(a2_base::fixed::mul_div(i64::from(self.time.minute_of_day()),1,60)).expect("hour fits"),def.hours)
                &&self.time.day()>=u32::from(def.days.0)&&self.time.day()<=u32::from(def.days.1)
                &&def.weather.is_none_or(|weather|weather==self.weather)&&notice>=i32::from(def.notice)
                &&def.temperament.is_none_or(|(kind,at)|player.traits.get(&kind).is_some_and(|value|value.get()>=at));
            // Novel sights precede echoes, and authored source order breaks equal ties.
            let Some(def)=self.content.moments.iter().filter(eligible).min_by_key(|def|(player.whimsy.has(First::Moment(def.id)),def.id)).cloned() else {continue;};
            let first=!player.whimsy.has(First::Moment(def.id));
            let odds=if first {self.content.whimsy.chance}else{self.content.whimsy.echo_chance};
            if !self.chance(DrawKind::Moment,id,u64::from(id.0),u64::from(episode.0),Odds::roll(Permille::new(i32::from(odds)))).happened() {continue;}
            self.find_moment(id,&def);
            if first {
                // A shared episode is the evidence of company; simply standing nearby is not.
                for &with in members {if with!=id&&self.players[with.index()].is_alive()
                    &&self.players[with.index()].body.location==def.location&&self.players[with.index()].episode_damage==0
                    &&self.players[with.index()].whimsy.last_moment.is_none_or(|at|self.time.0-at.0>=u32::from(self.content.whimsy.cooldown_minutes))
                    &&!self.players[with.index()].whimsy.has(First::Moment(def.id)) {
                    self.find_moment(with,&def);
                    let event=self.record(Receipt::MomentShared {finder:id,companion:with,moment:def.id},def.location);
                    self.warm_pair(id,with,a2_content::runtime::RelRuleName::MomentShared,event);
                }}
            }
        }
    }
    /// Firsts are permanent. An echo renews the mood faintly and never creates another keepsake.
    pub(crate) fn find_moment(&mut self,id:PlayerId,def:&MomentDef) {
        let first=!self.players[id.index()].whimsy.has(First::Moment(def.id));
        let state=&mut self.moments[def.id.index()];
        if state.first_finder.is_none() {state.first_finder=Some(id);state.found=Some(self.time);}
        self.players[id.index()].whimsy.last_moment=Some(self.time);
        self.apply_condition(id,def.condition,if first {self.content.whimsy.first_grade}else{self.content.whimsy.echo_grade});
        let kind=self.content.runtime.fact(FactName::MomentPlace).expect("moments need their place fact");
        let belief=Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:u32::from(def.id.0),b:0},value:i32::from(def.location.0),confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false};
        self.learn(id,belief.clone());
        let mut item=None;
        if first&&let Some(keepsake)=def.keepsake {
            if self.players[id.index()].unique_items.len()<16&&crate::life::apothecary::pack_free(&self.content,&self.players[id.index()])>0 {
                let held=self.create_item(keepsake,id,crate::ledger::Source::Found);
                self.items[held.index()].author=Some(id);self.items[held.index()].facts.push(belief);
                item=Some(held);
            }else {self.record_pack_full(id,def.location);}
        }
        let name=if first {ChronicleName::MomentFound}else{ChronicleName::MomentEcho};
        let kind=self.content.runtime.chronicle(name).expect("a moment has a chronicle kind");
        let relief=self.content.chronicle_kinds[kind.index()].consequences.iter().filter_map(|effect|match effect {a2_content::ChronicleConsequence::Ease {role:0,amount,..}=>Some(*amount),_=>None}).try_fold(0u16,|total,amount|total.checked_add(amount)).expect("moment relief fits");
        let eased=self.players[id.index()].nerve.stress.min(relief);
        let receipt=if first {Receipt::MomentFound {finder:id,eased:i32::from(eased),moment:def.id,keepsake:item}} else {Receipt::MomentEcho {finder:id,eased:i32::from(eased),moment:def.id}};
        self.record(receipt,def.location);
        self.note_first(id,First::Moment(def.id));
        if item.is_some() {self.note_first(id,First::Keepsake(def.id));}
        if first&&def.song {self.note_first(id,First::Song(def.id));}
    }
    pub(crate) fn note_first(&mut self,id:PlayerId,first:First)->bool {
        let fresh=self.players[id.index()].whimsy.note(first,self.time.day());
        if fresh {self.reckon_ways(id);}fresh
    }
    pub(crate) fn day_whimsy(&mut self) {
        for raw in 0..self.players.len() {if self.players[raw].is_alive() {
            let id=self.players[raw].id;
            let relief=self.stillness_fade(id).checked_add(self.keepsake_comfort(id)).expect("inspiration relief fits");
            self.ease_nerve_from(id,relief,self.cause_named("inspiration"));
            self.reckon_ways(id);
        }}
    }
    /// The part of daily settling contributed by Stillness is recorded as inspiration.
    pub(crate) fn stillness_fade(&self,id:PlayerId)->u16 {
        if self.stress_held(id) {return 0;}
        let player=&self.players[id.index()];
        let Some(stillness)=player.conditions.iter().find(|held|self.content.conditions[held.kind.index()].name=="inspired-stillness").map(|held|held.kind) else {return 0;};
        let without=a2_model::reckon::nerve_stat_of(&self.content,player.sheet.traits.iter().chain(&player.nerve.leisure.lifestyle).chain(&player.whimsy.ways).copied(),player.conditions.iter().filter(|held|held.kind!=stillness).map(|held|(held.kind,held.grade)),player.nerve.stress,Stat::StressFade,1000).max(0);
        let fade=i64::from(self.bridge().stress_fade.max(0));
        let extra=a2_base::fixed::mul_div(fade,self.rate(id,Stat::StressFade),1000)-a2_base::fixed::mul_div(fade,i64::from(without),1000);
        u16::try_from(extra.max(0)).expect("stillness relief fits")
    }
    fn reckon_ways(&mut self,id:PlayerId) {
        let definitions=self.content.ways_of_life.clone();
        for def in definitions {
            let state=&self.players[id.index()].whimsy;
            let (count,last)=state.breadth(def.way);
            let broad=def.way!=Way::Cultured||state.journal.iter().map(|row|row.first.domain()).collect::<std::collections::BTreeSet<_>>().len()>=usize::from(self.content.world_physics.cultured_domains);
            let earned=if count>=usize::from(def.first)&&broad {1+a2_base::fixed::mul_div(i64::try_from(count).expect("breadth fits")-i64::from(def.first),1,i64::from(def.step))}else{0};
            let faded=last.map_or(0,|day|a2_base::fixed::mul_div(i64::from(self.time.day()-day),1,i64::from(def.fade_days)));
            let level=u8::try_from((earned.min(5)-faded).max(0)).expect("level fits");
            let previous=state.ways.iter().find(|(kind,_)|*kind==def.trait_kind).map_or(0,|(_,level)|*level);
            if previous==level {continue;}
            let ways=&mut self.players[id.index()].whimsy.ways;
            ways.retain(|(kind,_)|*kind!=def.trait_kind);
            if level>0 {ways.push((def.trait_kind,level));ways.sort_by_key(|(kind,_)|*kind);}
            self.trim_beliefs(id);self.tuning_nerve_state(id);
            let receipt=if level>previous {Receipt::WayEarned {who:id,way:def.trait_kind,level:i32::from(level)}} else {Receipt::WayLost {who:id,way:def.trait_kind,level:i32::from(level)}};
            self.record(receipt,self.players[id.index()].body.location);
        }
    }
    pub(in crate::life) fn warm_pair(&mut self,id:PlayerId,to:PlayerId,rule:a2_content::runtime::RelRuleName,event:EventId) {
        // Both parties remember the same shared receipt through their authored relationship rule.
        self.relation_effect(id,to,rule,event,None);
        self.relation_effect(to,id,rule,event,None);
    }
    pub(crate) fn name_moment(&mut self,id:PlayerId,moment:MomentId,name:&str)->Result<(),Failure> {
        let state=self.moments.get_mut(moment.index()).ok_or(Failure::TargetUnavailable)?;
        if state.first_finder!=Some(id)||state.name.is_some() {return Err(Failure::NotAllowedHere);}
        if name.trim()!=name||name.is_empty()||name.chars().count()>64||name.chars().any(char::is_control) {return Err(Failure::InvalidParams);}
        state.name=Some(name.into());
        self.record(Receipt::MomentNamed {finder:id,moment},self.players[id.index()].body.location);Ok(())
    }
    pub(crate) fn keepsake_moment(&self,item:ItemId)->Option<MomentId> {
        let item=self.items.get(item.index())?;
        if self.content.items[item.kind.index()].kind!=ItemKind::Keepsake {return None;}
        let fact=self.content.runtime.fact(FactName::MomentPlace)?;
        item.facts.iter().find(|belief|belief.key.kind==fact).and_then(|belief|u16::try_from(belief.key.a).ok()).map(MomentId)
    }
    pub(crate) fn give_keepsake(&mut self,id:PlayerId,item:ItemId,to:PlayerId)->Result<(),Failure> {
        self.give_gift(id,a2_protocol::Gift::Keepsake {item},to)
    }
    pub(crate) fn observe_whimsy(&self,player:&Player)->WhimsyStatus {
        let journal=player.whimsy.journal.iter().map(|row|{
            let (subject,title)=match row.first {
                First::Moment(id)=>(JournalSubject::Moment(id),self.content.moments[id.index()].title.clone()),
                First::Keepsake(id)=>(JournalSubject::Keepsake(id),self.content.moments[id.index()].title.clone()),
                First::Dish(id)=>(JournalSubject::Dish(id),self.content.items[id.index()].name.clone()),
                First::Fish(id)=>(JournalSubject::Fish(id),self.content.items[id.index()].name.clone()),
                First::Plant(id)=>(JournalSubject::Plant(id),self.content.items[id.index()].name.clone()),
                First::Place(id)=>(JournalSubject::Place(id),self.content.locations[id.index()].name.clone()),
                First::Song(id)=>(JournalSubject::Song(id),self.content.moments[id.index()].title.clone()),
            };FirstStatus {subject,day:row.day,title}
        }).collect();
        let moments=player.whimsy.journal.iter().filter_map(|row|if let First::Moment(id)=row.first {
            let def=&self.content.moments[id.index()];let state=&self.moments[id.index()];
            Some(KnownMoment {moment:id,title:def.title.clone(),describe:def.describe.clone(),first_finder:state.first_finder,name:state.name.clone(),can_name:state.first_finder==Some(player.id)&&state.name.is_none()})
        }else{None}).collect();
        let keepsakes=player.unique_items.iter().filter_map(|&item|self.keepsake_moment(item).map(|moment|KeepsakeStatus {item,moment,title:self.content.items[self.items[item.index()].kind.index()].name.clone(),given:self.items[item.index()].author!=Some(player.id)||self.items[item.index()].owners.iter().any(|&owner|owner!=player.id)})).collect();
        WhimsyStatus {journal,moments,keepsakes,ways:player.whimsy.ways.iter().map(|&(kind,level)|SheetTrait {kind,level}).collect()}
    }
}

impl World {
    /// A keepsake comforts once, whether carried or in the person's own home. More copies do not stack.
    pub fn keepsake_comfort(&self,id:PlayerId)->u16 {
        let person=&self.players[id.index()];
        let carried=person.unique_items.iter().any(|&item|self.keepsake_moment(item).is_some());
        let shelved=person.home.dwelling.is_some_and(|home|self.dwellings[home.index()].store.iter().any(|held|matches!(&held.good,a2_protocol::Good::Item {item} if self.keepsake_moment(*item).is_some())));
        if carried||shelved {self.content.whimsy.keepsake_comfort}else{0}
    }
    pub(crate) fn validate_whimsy(&self)->Result<(),String> {
        if self.moments.len()!=self.content.moments.len() {return Err("one discovery state per authored moment".into());}
        for state in &self.moments {
            if state.first_finder.is_some()!=state.found.is_some()||state.first_finder.is_some_and(|id|id.index()>=self.players.len())||state.found.is_some_and(|at|at>self.time)||state.name.as_ref().is_some_and(|name|state.first_finder.is_none()||name.is_empty()||name.trim()!=name||name.chars().count()>64||name.chars().any(char::is_control)) {return Err("invalid first finder, discovery time or moment name".into());}
        }
        for person in &self.players {
            let state=&person.whimsy;
            if state.journal.windows(2).any(|rows|rows[0].first>=rows[1].first)||state.last_moment.is_some_and(|at|at>self.time) {return Err("journal firsts ascend uniquely and discoveries never lie in the future".into());}
            for row in &state.journal {
                let valid=match row.first {First::Moment(id)|First::Keepsake(id)|First::Song(id)=>id.index()<self.content.moments.len(),First::Dish(id)|First::Fish(id)|First::Plant(id)=>id.index()<self.content.items.len(),First::Place(id)=>id.index()<self.content.locations.len()};
                if !valid||row.day>self.time.day() {return Err("journal first refers to no authored thing or a future day".into());}
            }
            if state.ways.windows(2).any(|rows|rows[0].0>=rows[1].0)||state.ways.iter().any(|&(kind,level)|!(1..=5).contains(&level)||!self.content.ways_of_life.iter().any(|way|way.trait_kind==kind)) {return Err("invalid way of life".into());}
        }Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ItemOwner;
    use a2_content::{Inspiration, Way};
    use a2_protocol::{Act, Turn};
    use std::{path::Path,sync::{Arc,OnceLock}};
    fn shipped()->&'static (Content,a2_battle::BattlePack) {
        static PACKS:OnceLock<(Content,a2_battle::BattlePack)>=OnceLock::new();
        PACKS.get_or_init(||{
            let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
            (a2_cardinal::compile(&path).unwrap(),a2_cardinal::battle::compile_battle(&path).unwrap())
        })
    }
    fn world()->World {
        let (content,battle)=shipped();let mut content=content.clone();
        let mut moments=Vec::new();
        for flavour in Inspiration::ALL {
            let mut def=content.moments.iter().find(|def|def.flavour==*flavour&&def.keepsake.is_some()).unwrap().clone();
            def.id=MomentId(u16::try_from(moments.len()).unwrap());def.location=content.population.start;
            def.occasion=MomentOccasion::Walk;def.hours=(0,23);def.days=(0,u16::MAX);def.weather=None;def.temperament=None;def.notice=0;
            moments.push(def);
        }
        content.moments=moments;content.whimsy.chance=1000;content.whimsy.echo_chance=1000;
        content.resolve_runtime().unwrap();
        let mut world=World::new(&content,battle,92);world.players[0].controller=crate::Controller::External(0);world
    }
    fn count(world:&World,kind:ChronicleName)->usize {let kind=world.content.runtime.chronicle(kind).unwrap();world.chronicle.iter().filter(|event|event.kind==kind).count()}
    fn discover(world:&mut World,id:PlayerId,index:usize) {let def=world.content.moments[index].clone();world.find_moment(id,&def);}
    fn apply(world:&mut World,id:PlayerId,act:Act)->a2_protocol::TurnReport {world.apply(id,Turn {acts:vec![act],action:Action::Wait {minutes:1}})}
    #[test]
    fn a_discovery_with_a_full_pack_is_recorded_without_minting_a_keepsake() {
        let mut world=world();let id=PlayerId(0);let kind=world.content.population.weapon;
        while world.players[id.index()].unique_items.len()<16 {world.create_item(kind,id,crate::ledger::Source::Found);}
        let items=world.items.len();discover(&mut world,id,0);
        let full=world.chronicle.iter().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::PackFull)).unwrap();
        assert_eq!(full.value,0);assert_eq!(full.item,None);assert_eq!(world.items.len(),items);
        assert!(world.players[id.index()].whimsy.has(First::Moment(MomentId(0))));
        assert!(!world.players[id.index()].whimsy.has(First::Keepsake(MomentId(0))));
        let found=world.chronicle.iter().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::MomentFound)).unwrap();
        assert_eq!(found.item,None);
        world.ledger.validate(&world.ledger_holdings()).unwrap();
    }
    #[test]
    fn discovery_and_echo_record_actual_relief_and_only_the_first_adds_karma() {
        let mut world=world();let id=PlayerId(0);let karma=world.players[id.index()].renown.karma;
        world.players[id.index()].nerve.stress=70;world.players[id.index()].nerve.course.armed=0;
        discover(&mut world,id,0);
        let first=world.chronicle.iter().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::MomentFound)).unwrap();
        // A discovery lifts all the strain they carried.
        assert_eq!(first.second,Some(70));assert_eq!(world.players[id.index()].nerve.stress,0);assert_ne!(world.players[id.index()].nerve.course.armed,0);
        assert_eq!(world.players[id.index()].renown.karma,karma+50);
        let cause=world.cause_named("inspiration").unwrap();
        assert!(world.chronicle.iter().any(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::NerveEased)&&event.second==Some(i32::from(cause.0))&&event.reasons.iter().any(|reason|reason.reference==a2_protocol::ReasonRef::Event(first.id))));
        world.players[id.index()].nerve.stress=6;discover(&mut world,id,0);
        let echo=world.chronicle.iter().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::MomentEcho)).unwrap();
        assert_eq!(echo.second,Some(6));assert_eq!(world.players[id.index()].nerve.stress,0);
        assert_eq!(world.players[id.index()].renown.karma,karma+50);
    }
    #[test]
    fn daily_inspiration_adds_only_stillness_extra_and_one_keepsake_comfort() {
        let mut world=world();let id=PlayerId(0);
        let moment=world.content.moments.iter().position(|def|def.flavour==Inspiration::Stillness).unwrap();
        discover(&mut world,id,moment);world.players[id.index()].nerve.stress=50;
        let extra=world.stillness_fade(id);assert!(extra>0);
        let fading=u16::try_from(a2_base::fixed::mul_div(i64::from(world.bridge().stress_fade),world.rate(id,Stat::StressFade),1000)).unwrap();
        let comfort=world.keepsake_comfort(id);assert!(comfort>0);
        world.mend();world.day_whimsy();
        assert_eq!(world.players[id.index()].nerve.stress,50-fading-comfort);
        let recent=&world.players[id.index()].nerve.course.recent;
        assert_eq!(recent.last().unwrap().cause,world.cause_named("inspiration"));
        assert_eq!(recent.last().unwrap().change,-i16::try_from(extra+comfort).unwrap());
        let first=world.players[id.index()].unique_items.iter().find(|&&item|world.keepsake_moment(item).is_some()).copied().unwrap();
        let kind=world.items[first.index()].kind;world.create_item(kind,id,crate::ledger::Source::Found);
        assert_eq!(world.keepsake_comfort(id),comfort);
    }
    #[test]
    fn authored_moments_are_distinct_and_dense_on_each_built_floor() {
        let (content,_)=shipped();assert_eq!(content.moments.len(),24*content.floors.len(),"every moment is on a built floor");
        let mut prose=std::collections::BTreeSet::new();
        for (index,def) in content.moments.iter().enumerate() {assert_eq!(def.id.index(),index);assert!(prose.insert(&def.describe));assert!(!def.title.is_empty());assert!(def.describe.len()>60);}
        for floor in &content.floors {
            let moments:Vec<_>=content.moments.iter().filter(|def|floor.locations.contains(&def.location)).collect();assert_eq!(moments.len(),24);
            for flavour in Inspiration::ALL {assert!(moments.iter().any(|def|def.flavour==*flavour));}
            for occasion in MomentOccasion::ALL {assert!(moments.iter().any(|def|def.occasion==*occasion));}
        }
    }
    #[test]
    fn projections_do_not_discover_and_an_episode_honours_eligibility_and_cooldown() {
        let mut world=world();let me=PlayerId(0);let place=world.players[0].body.location;
        let snapshot=world.snapshot();for _ in 0..3 {let observation=world.observe(me);let _=world.journal(me);assert!(observation.me.whimsy.moments.is_empty());}assert_eq!(world.snapshot(),snapshot);
        Arc::make_mut(&mut world.content).moments[0].weather=Some(a2_base::Weather::Rain);
        Arc::make_mut(&mut world.content).moments[1].hours=(1,2);
        Arc::make_mut(&mut world.content).moments[2].days=(70,90);
        for moment in Arc::make_mut(&mut world.content).moments.iter_mut().skip(3) {moment.days=(70,90);}
        world.complete_whimsy(&[me],&Action::Travel {to:place},EpisodeId(0));assert_eq!(count(&world,ChronicleName::MomentFound),0);
        Arc::make_mut(&mut world.content).moments[0].weather=None;
        world.complete_whimsy(&[me],&Action::Travel {to:place},EpisodeId(1));assert_eq!(count(&world,ChronicleName::MomentFound),1);
        world.complete_whimsy(&[me],&Action::Travel {to:place},EpisodeId(2));assert_eq!(count(&world,ChronicleName::MomentFound),1,"a second episode cannot farm the sight");
        world.time=SimTime(u32::from(world.content.whimsy.cooldown_minutes));world.queue.clear();
        world.complete_whimsy(&[me],&Action::Travel {to:place},EpisodeId(3));assert_eq!(count(&world,ChronicleName::MomentEcho),1);
        assert_eq!(world.players[0].conditions.iter().find(|condition|condition.kind==world.content.moments[0].condition).unwrap().grade,world.content.whimsy.echo_grade);
        assert_eq!(world.players[0].unique_items.iter().filter(|&&item|world.keepsake_moment(item).is_some()).count(),1);
    }
    #[test]
    fn finishing_a_shared_travel_verb_is_the_causal_discovery_point() {
        let mut world=world();let me=PlayerId(0);let start=world.players[0].body.location;
        let edge=world.content.edges.iter().find(|edge|edge.from==start&&edge.opens==a2_content::Opens::Always).unwrap().clone();
        let content=Arc::make_mut(&mut world.content);content.edges[edge.id.index()].encounter_rate=0;content.moments[0].location=edge.to;
        let result=world.apply(me,Turn {acts:Vec::new(),action:Action::Travel {to:edge.to}});assert!(result.action_failure.is_none());
        assert_eq!(count(&world,ChronicleName::MomentFound),0,"starting a walk reveals nothing");
        world.time=world.players[0].activity.as_ref().unwrap().ends;world.complete_episode(me);
        assert_eq!(world.players[0].body.location,edge.to);assert_eq!(count(&world,ChronicleName::MomentFound),1);
        let view=world.observe(me);assert_eq!(view.me.whimsy.moments[0].moment,MomentId(0));
    }
    #[test]
    fn inspirations_replace_one_another_and_native_and_owned_stats_agree() {
        let mut world=world();let me=PlayerId(0);
        for index in 0..world.content.moments.len() {
            discover(&mut world,me,index);
            let condition=world.content.moments[index].condition;
            assert_eq!(world.players[0].conditions.iter().filter(|held|world.content.moments.iter().any(|def|held.kind==def.condition)).count(),1);
            assert_eq!(world.players[0].conditions.iter().find(|held|held.kind==condition).unwrap().grade,4);
            let view=world.observe_view_minding(me,world.players[me.index()].mind.status());let owned=world.observe(me);let external=a2_model::view::AgentView::from_observation(&owned);
            for stat in [Stat::XpGain,Stat::RestRate,Stat::StressFade,Stat::WarmthGain,Stat::Persuasion,Stat::Notice] {assert_eq!(view.stat(&world.content,stat,1000),world.stat(me,stat,1000));assert_eq!(external.stat(&world.content,stat,1000),world.stat(me,stat,1000));}
        }
        let delight=world.content.moments.iter().find(|def|def.flavour==Inspiration::Delight).unwrap().condition;world.apply_condition(me,delight,4);
        assert!(world.stat(me,Stat::Persuasion,0)>0);
    }
    #[test]
    fn first_finder_names_once_and_gifting_preserves_the_origin_and_subjective_lore() {
        let mut world=world();let (me,other)=(PlayerId(0),PlayerId(1));discover(&mut world,me,0);
        let item=*world.players[0].unique_items.iter().find(|&&item|world.keepsake_moment(item).is_some()).unwrap();
        let original=world.items[item.index()].facts.clone();
        let report=apply(&mut world,me,Act::NameMoment {moment:MomentId(0),name:"Our rain bells".into()});assert!(report.act_failures.is_empty());
        world.players[0].activity=None;
        assert_eq!(apply(&mut world,other,Act::NameMoment {moment:MomentId(0),name:"Stolen name".into()}).act_failures,[(0,Failure::NotAllowedHere)]);
        world.players[1].activity=None;
        assert_eq!(apply(&mut world,me,Act::NameMoment {moment:MomentId(0),name:"Again".into()}).act_failures,[(0,Failure::NotAllowedHere)]);world.players[0].activity=None;
        assert!(world.observe(other).me.whimsy.moments.is_empty(),"another person's first is not an observed moment");
        let report=apply(&mut world,me,Act::GiveKeepsake {item,to:other});assert!(report.act_failures.is_empty());
        assert_eq!(world.items[item.index()].facts,original);assert_eq!(world.items[item.index()].author,Some(me));assert_eq!(world.items[item.index()].owner,ItemOwner::Player(other));
        assert!(!world.players[0].unique_items.contains(&item));assert!(world.players[1].unique_items.contains(&item));
        let lore=world.players[1].beliefs.iter().find(|belief|belief.key==original[0].key).unwrap();assert_eq!(lore.source,Source::Told(me));
        assert!(world.players[1].whimsy.has(First::Keepsake(MomentId(0))));assert!(!world.players[1].whimsy.has(First::Moment(MomentId(0))));
        assert_eq!(world.moments[0].name.as_deref(),Some("Our rain bells"));assert_eq!(count(&world,ChronicleName::KeepsakeGiven),1);
        assert!(world.keepsake_comfort(other)>0);assert_eq!(world.keepsake_comfort(me),0);
    }
    #[test]
    fn shared_activity_warms_both_and_records_both_firsts() {
        let mut world=world();let members=[PlayerId(0),PlayerId(1)];let place=world.players[0].body.location;
        world.complete_whimsy(&members,&Action::Travel {to:place},EpisodeId(0));
        assert_eq!(count(&world,ChronicleName::MomentShared),1);assert_eq!(count(&world,ChronicleName::MomentFound),2);
        for (id,to) in [(members[0],members[1]),(members[1],members[0])] {assert!(world.players[id.index()].whimsy.has(First::Moment(MomentId(0))));assert!(world.players[id.index()].relations.iter().any(|tie|tie.to==to&&tie.affinity.get()>0));}
    }
    #[test]
    fn a_fading_collection_keeps_beliefs_within_the_reduced_memory_limit() {
        let mut world=world();let me=PlayerId(0);
        Arc::make_mut(&mut world.content).tuning.belief_limit=64;
        for index in 0..3 {discover(&mut world,me,index);}
        let collector=world.content.ways_of_life.iter().find(|def|def.way==Way::Collector).unwrap().clone();
        assert!(world.players[0].whimsy.ways.iter().any(|(kind,_)|*kind==collector.trait_kind));
        let limit=world.belief_limit(me);let kind=world.content.runtime.fact(FactName::MomentPlace).unwrap();
        world.players[0].beliefs=(0..limit).map(|raw|Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:u32::try_from(raw).unwrap(),b:0},value:0,confidence:Permille::new(500),source:Source::Observed,hops:0,learned:world.time,contested:false}).collect();
        world.time=SimTime(u32::from(collector.fade_days)*1440);world.reckon_ways(me);
        assert!(world.belief_limit(me)<limit);
        assert_eq!(world.players[0].beliefs.len(),world.belief_limit(me));
    }
    #[test]
    fn packed_cultured_domains_changes_the_breadth_needed_for_the_trait() {
        for (domains,expected) in [(3,false),(2,true),(0,true)] {
            let mut world=world();let me=PlayerId(0);let content=Arc::make_mut(&mut world.content);
            content.world_physics.cultured_domains=domains;
            let cultured=content.ways_of_life.iter_mut().find(|def|def.way==Way::Cultured).unwrap();cultured.first=2;
            let trait_kind=cultured.trait_kind;
            world.note_first(me,First::Place(world.content.locations[0].id));
            let dish=world.content.dishes[0].item;world.note_first(me,First::Dish(dish));
            assert_eq!(world.players[0].whimsy.ways.contains(&(trait_kind,1)),expected);
        }
    }
    #[test]
    fn journal_breadth_earns_ways_repetition_does_not_and_inactivity_fades() {
        let mut world=world();let me=PlayerId(0);let rambler=world.content.ways_of_life.iter().find(|def|def.way==Way::Rambler).unwrap().clone();
        let places:Vec<_>=world.content.locations.iter().take(4).map(|def|def.id).collect();
        for place in places.iter().copied() {world.note_first(me,First::Place(place));}
        assert_eq!(world.players[0].whimsy.ways.iter().find(|(kind,_)|*kind==rambler.trait_kind),Some(&(rambler.trait_kind,1)));
        for _ in 0..20 {assert!(!world.note_first(me,First::Place(places[0])));}assert_eq!(count(&world,ChronicleName::WayEarned),1);
        world.time=SimTime(u32::from(rambler.fade_days)*1440);world.day_whimsy();assert!(!world.players[0].whimsy.ways.iter().any(|(kind,_)|*kind==rambler.trait_kind));assert_eq!(count(&world,ChronicleName::WayLost),1);
        let new=world.content.locations[4].id;world.note_first(me,First::Place(new));assert_eq!(count(&world,ChronicleName::WayEarned),2);
    }
    #[test]
    fn firsts_and_first_finder_names_round_trip_and_restore_refuses_invalid_journals() {
        let mut world=world();discover(&mut world,PlayerId(0),0);world.name_moment(PlayerId(0),MomentId(0),"A small blue morning").unwrap();
        let snapshot=world.snapshot();let restored=World::restore(&world.content,&world.battle,&snapshot).unwrap();assert_eq!(restored.snapshot(),snapshot);
        let duplicate=world.players[0].whimsy.journal[0];world.players[0].whimsy.journal.push(duplicate);let invalid=world.snapshot();assert!(World::restore(&world.content,&world.battle,&invalid).is_err());
    }
}

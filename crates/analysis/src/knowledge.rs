//! What people knew: what each holds and whether it is so, how a fact of note went from
//! hand to hand, who was told it wrong and what that cost. A fact the pack tracks is read
//! from the propagation record, hearing by hearing; a fact of note it does not track (where
//! a key falls, how a creature fights) is read from who holds it at the world's moment,
//! which keeps when and from whom each came to hold it and forgets whoever lost it since.
//! Nothing is resolved again.
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet};
use a2_base::{SimTime,ids::{EventId,PlayerId}};
use a2_content::{Content,runtime::{ChronicleName,FactName}};
use a2_protocol::ReasonRef;
use a2_sim::state::{FactKey,Life,Source};
use a2_sim::World;

/// One thing someone holds to be so, with what is so now where the pack can say.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Held {pub key:FactKey,pub value:i32,pub confidence:i32,pub told_by:Option<PlayerId>,pub read:bool,pub hops:u8,pub learned:SimTime,pub truth:Option<i32>}
impl Held {
    /// Whether it is false at the world's moment; `None` where the pack cannot say what is so.
    pub fn wrong(&self)->Option<bool> {self.truth.map(|truth|truth!=self.value)}
}
/// The one place a person's beliefs are read: everything they hold, in the order they keep it.
pub fn held(world:&World,player:PlayerId)->Vec<Held> {held_by(world,player,&Truths::new(world))}

/// What is so of facts in a frozen world, each worked out once however many people hold it: some kinds of fact are found by reading
/// everything the world has of one kind.
pub struct Truths<'a> {world:&'a World,known:RefCell<BTreeMap<FactKey,Option<i32>>>}
impl<'a> Truths<'a> {
    pub fn new(world:&'a World)->Self {Self {world,known:RefCell::new(BTreeMap::new())}}
    /// What `World::truth` says of the fact.
    pub fn of(&self,key:&FactKey)->Option<i32> {
        if let Some(known)=self.known.borrow().get(key) {return *known;}
        let truth=self.world.truth(key);
        self.known.borrow_mut().insert(*key,truth);
        truth
    }
}

/// As `held`, asking `truths` what is so of each fact.
pub fn held_by(world:&World,player:PlayerId,truths:&Truths<'_>)->Vec<Held> {
    world.players[player.index()].beliefs.iter().map(|belief|Held {key:belief.key,value:belief.value,confidence:i32::from(belief.confidence.get()),
        told_by:match belief.source {Source::Told(by)=>Some(by),_=>None},read:matches!(belief.source,Source::Book(_)),hops:belief.hops,learned:belief.learned,truth:truths.of(&belief.key)}).collect()
}

/// The first time someone came to hold a fact: when, what they took it to be, and from
/// whom (nobody, for their own eyes or a book).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Hearing {pub registry:Option<a2_base::ids::LocationId>,pub time:SimTime,pub learner:PlayerId,pub value:i32,pub from:Option<PlayerId>,pub read:bool,pub hops:u8,
    /// What they paid whoever told them, and the event of the sale, where it was sold.
    pub sold:Option<(u32,EventId)>}
/// Someone told one thing who then saw another for themselves.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Misheard {pub learner:PlayerId,pub from:PlayerId,pub heard:SimTime,pub value:i32,pub found:SimTime,pub actual:i32}
/// What acting on something false cost someone: the harm the world attributed to it.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Cost {pub key:FactKey,pub victim:PlayerId,pub harm:EventId,pub time:SimTime,pub hp:u32,pub died:bool,pub believed:i32,pub actual:i32,
    /// Whose word it was, where it was someone's.
    pub from:Option<PlayerId>}
/// How one fact travelled.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Travel {
    pub key:FactKey,
    /// Whether the pack records every hearing of it; otherwise this is who holds it now.
    pub tracked:bool,
    /// Each person's first hearing, in the order they came; equal minutes by ascending person.
    pub hearings:Vec<Hearing>,
    /// Every time it was told and taken in, first hearings and later ones alike.
    pub tellings:u32,
    /// Every sale of it: the event, who sold, who bought, for how much.
    pub sales:Vec<(EventId,PlayerId,PlayerId,u32)>,
    pub misheard:Vec<Misheard>,pub costs:Vec<Cost>,
    /// How many hold it at the world's moment.
    pub holders:usize,
}
impl Travel {
    /// Who first held it, and when.
    pub fn found(&self)->Option<&Hearing> {self.hearings.first()}
    pub fn col(&self)->u64 {self.sales.iter().map(|sale|u64::from(sale.3)).sum()}
}

/// The fact a sale transferred, held in the event's typed payload.
fn sold_fact(event:&a2_sim::state::ChronicleEvent)->Option<FactKey> { event.fact }

/// What acting on something false cost, across a world: each harm the world attributed
/// to a belief that was not so, with whose word the belief was where a record says.
pub fn costs(world:&World,content:&Content)->Vec<Cost> {
    let (Some(harm),Some(used))=(content.runtime.chronicle(ChronicleName::MisinformationHarm),content.runtime.chronicle(ChronicleName::WrongBeliefUse)) else {return Vec::new();};
    let mut found=Vec::new();
    for event in world.chronicle.iter().filter(|event|event.kind==harm) {
        let Some(&victim)=event.actors.first() else {continue;};
        let died=matches!(world.players[victim.index()].life,Life::Dead {at,..} if at==event.time);
        for cause in event.reasons.iter().filter_map(|reason|match reason.reference {ReasonRef::Event(cause)=>world.chronicle.get(cause.index()),_=>None}).filter(|cause|cause.kind==used) {
            let Some(key)=cause.fact else {continue;};
            let Some(believed)=cause.second else {continue;};
            // Whose word it was: the last telling of that value to them before they acted on it, or how they hold it still.
            let told=world.propagation.iter().rev().find(|record|record.learner==victim&&record.key()==key&&record.value==believed&&record.time<=cause.time).map(|record|record.source())
                .or_else(||world.players[victim.index()].beliefs.iter().find(|belief|belief.key==key&&belief.value==believed).map(|belief|belief.source.clone()));
            found.push(Cost {key,victim,harm:event.id,time:event.time,hp:u32::try_from(event.value.max(0)).expect("harm fits"),died,believed,actual:cause.value,from:told.and_then(|source|match source {Source::Told(by)=>Some(by),_=>None})});
        }
    }
    found
}

/// The kinds of fact a history follows though the pack does not track them.
fn followed_untracked(content:&Content)->Vec<a2_base::ids::FactKindId> {
    [FactName::KeySource,FactName::MonsterTechnique].into_iter().filter_map(|name|content.runtime.fact(name)).filter(|kind|!content.facts[kind.index()].track).collect()
}

/// How every fact of note travelled, in the order of their keys: every fact the pack
/// tracks that anyone ever learned, and the followed kinds it does not track that anyone holds.
pub fn travels(world:&World,content:&Content)->Vec<Travel> {
    // The facts are looked up by key for every record of a long run, so they sit in a hash index over a list and are put in key order at the end.
    let mut slots=hashbrown::HashMap::<(u32,u32,u32),usize>::new();
    let mut found=Vec::<Travel>::new();
    let slot_of=|key:FactKey|(u32::from(key.kind.0),key.a,key.b);
    let travel_of=|found:&'_ mut Vec<Travel>,slots:&mut hashbrown::HashMap<(u32,u32,u32),usize>,key:FactKey,tracked:bool|->usize {
        *slots.entry(slot_of(key)).or_insert_with(||{
            found.push(Travel {key,tracked,hearings:Vec::new(),tellings:0,sales:Vec::new(),misheard:Vec::new(),costs:Vec::new(),holders:0});
            found.len()-1
        })
    };
    // What each person last took a fact for from someone's telling, to see who found otherwise.
    let mut told=hashbrown::HashMap::<(u32,u32,u32,u32),(PlayerId,SimTime,i32)>::new();
    let mut heard=hashbrown::HashSet::<(u32,u32,u32,u32)>::new();
    for record in &world.propagation {
        let key=record.key();
        let (kind,a,b)=slot_of(key);
        let by_person=(kind,a,b,record.learner.0);
        let at=travel_of(&mut found,&mut slots,key,true);
        let travel=&mut found[at];
        let from=match record.source() {Source::Told(by)=>Some(by),_=>None};
        if from.is_some() {travel.tellings+=1;}
        if heard.insert(by_person) {
            travel.hearings.push(Hearing {registry:match record.source() {Source::Registry(location)=>Some(location),_=>None},time:record.time,learner:record.learner,value:record.value,from,read:matches!(record.source(),Source::Book(_)),hops:record.hops,sold:None});
        }
        match (from,told.get(&by_person)) {
            (Some(by),_)=>{told.insert(by_person,(by,record.time,record.value));},
            (None,Some(&(by,at,value))) if record.source()==Source::Observed&&value!=record.value=>{
                travel.misheard.push(Misheard {learner:record.learner,from:by,heard:at,value,found:record.time,actual:record.value});
                told.remove(&by_person);
            },
            _=>{},
        }
    }
    let untracked=followed_untracked(content);
    for player in &world.players {
        // What is so now is not needed here, and finding it for every belief of every person is the dearer half of reading them.
        for belief in &player.beliefs {
            if untracked.contains(&belief.key.kind) {
                let (from,read)=(match belief.source {Source::Told(by)=>Some(by),_=>None},matches!(belief.source,Source::Book(_)));
                let at=travel_of(&mut found,&mut slots,belief.key,false);
                found[at].hearings.push(Hearing {registry:None,time:belief.learned,learner:player.id,value:belief.value,from,read,hops:belief.hops,sold:None});
            }
            if let Some(at)=slots.get(&slot_of(belief.key)) {found[*at].holders+=1;}
        }
    }
    if let Some(sold)=content.runtime.chronicle(ChronicleName::FactSold) {
        for event in world.chronicle.iter().filter(|event|event.kind==sold&&event.actors.len()>=2) {
            let Some(at)=sold_fact(event).and_then(|key|slots.get(&slot_of(key)).copied()) else {continue;};
            let travel=&mut found[at];
            let (seller,buyer,col)=(event.actors[0],event.actors[1],u32::try_from(event.value.max(0)).expect("a price fits"));
            travel.sales.push((event.id,seller,buyer,col));
            // The sale is how the buyer first heard it, where that is so.
            if let Some(hearing)=travel.hearings.iter_mut().find(|hearing|hearing.learner==buyer&&hearing.from==Some(seller)&&hearing.sold.is_none()) {hearing.sold=Some((col,event.id));}
        }
    }
    for cost in costs(world,content) {if let Some(at)=slots.get(&slot_of(cost.key)) {found[*at].costs.push(cost);}}
    let mut travels=found;
    travels.sort_by_key(|travel|travel.key);
    for travel in &mut travels {travel.hearings.sort_by_key(|hearing|(hearing.time,hearing.learner));}
    travels
}

/// What one person did with what they knew.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Dealings {
    /// Every fact they sold: the event, the buyer, the fact where the sale records it, the price.
    pub sold:Vec<(EventId,PlayerId,Option<FactKey>,u32)>,
    /// How many tellings of tracked facts name them as the teller, and to how many different people.
    pub told:u32,pub told_to:usize,
    /// The tracked facts they were the first of anyone to hold.
    pub first:Vec<FactKey>,
}
/// Read every person's dealings once, indexed by their retained player slot. Sales
/// keep chronicle order and first discoveries keep the supplied travel order.
pub fn dealings_all(world:&World,content:&Content,travels:&[Travel])->Vec<Dealings> {
    let mut dealings=vec![Dealings {sold:Vec::new(),told:0,told_to:0,first:Vec::new()};world.players.len()];
    if let Some(kind)=content.runtime.chronicle(ChronicleName::FactSold) {
        for event in world.chronicle.iter().filter(|event|event.kind==kind&&event.actors.len()>=2) {
            dealings[event.actors[0].index()].sold.push((event.id,event.actors[1],sold_fact(event),u32::try_from(event.value.max(0)).expect("a price fits")));
        }
    }
    let mut hearers=vec![BTreeSet::new();world.players.len()];
    for record in &world.propagation {
        if let Source::Told(teller)=record.source() {
            dealings[teller.index()].told=dealings[teller.index()].told.checked_add(1).expect("tellings fit");
            hearers[teller.index()].insert(record.learner);
        }
    }
    for (dealing,hearers) in dealings.iter_mut().zip(hearers) {dealing.told_to=hearers.len();}
    for travel in travels.iter().filter(|travel|travel.tracked) {
        if let Some(found)=travel.found() {dealings[found.learner.index()].first.push(travel.key);}
    }
    dealings
}

/// The world's knowledge at a glance.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Board {
    /// The secret kept longest by the fewest: of the tracked facts the pack calls secret,
    /// the one with the most days of people not knowing it since it was found.
    pub secret:Option<FactKey>,
    /// The fact sold most often; equal counts by the col it fetched.
    pub most_sold:Option<FactKey>,
    /// The falsehood that cost the most: the harm with the most taken, a death before any figure.
    pub costliest:Option<Cost>,
    /// Whose word was most often found false by whoever they told, and how often.
    pub found_out:Option<(PlayerId,u32)>,
    /// Who was most often the first of anyone to hold a tracked fact, and how often.
    pub first:Option<(PlayerId,u32)>,
}
pub fn board(world:&World,content:&Content,travels:&[Travel])->Board {board_since(world,content,travels,None)}

/// The sales of a fact after `since`, or all of them: the event, who sold, who bought, for how much.
pub fn sales_since<'a>(world:&'a World,travel:&'a Travel,since:Option<SimTime>)->impl Iterator<Item=&'a (EventId,PlayerId,PlayerId,u32)> {
    travel.sales.iter().filter(move |(event,..)|since.is_none_or(|since|world.chronicle[event.index()].time>since))
}

/// The world's knowledge at a glance, counting only what happened after `since` where there is
/// one: facts first found then, sales then, harm and false word found out then.
pub fn board_since(world:&World,content:&Content,travels:&[Travel],since:Option<SimTime>)->Board {
    let people=world.players.len();
    let after=|time:SimTime|since.is_none_or(|since|time>since);
    let unknown=|travel:&&Travel|travel.found().map_or(0,|found|u64::from(world.time.day()-found.time.day())*u64::try_from(people-travel.hearings.len().min(people)).expect("people fit"));
    let secret=travels.iter().filter(|travel|travel.tracked&&content.facts[travel.key.kind.index()].secrecy.get()>0&&travel.found().is_some_and(|found|after(found.time))).max_by_key(|travel|(unknown(travel),std::cmp::Reverse(travel.key))).map(|travel|travel.key);
    let sold=|travel:&&Travel|(sales_since(world,travel,since).count(),sales_since(world,travel,since).map(|sale|u64::from(sale.3)).sum::<u64>());
    let most_sold=travels.iter().filter(|travel|sold(travel).0>0).max_by_key(|travel|(sold(travel),std::cmp::Reverse(travel.key))).map(|travel|travel.key);
    let costliest=costs(world,content).into_iter().filter(|cost|after(cost.time)).max_by_key(|cost|(cost.died,cost.hp,std::cmp::Reverse(cost.harm)));
    let mut out=BTreeMap::<PlayerId,u32>::new();
    for misheard in travels.iter().flat_map(|travel|&travel.misheard).filter(|misheard|after(misheard.found)) {*out.entry(misheard.from).or_default()+=1;}
    let mut firsts=BTreeMap::<PlayerId,u32>::new();
    for found in travels.iter().filter(|travel|travel.tracked).filter_map(Travel::found).filter(|found|after(found.time)) {*firsts.entry(found.learner).or_default()+=1;}
    let most=|counts:BTreeMap<PlayerId,u32>|counts.into_iter().max_by_key(|(player,count)|(*count,std::cmp::Reverse(*player)));
    Board {secret,most_sold,costliest,found_out:most(out),first:most(firsts)}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_run::twelve_days;

    #[test]
    fn what_someone_holds_is_read_from_their_beliefs_with_what_is_so_now() {
        let (_,world)=twelve_days();
        let mut wrong=0;
        for player in &world.players {
            let read=held(world,player.id);
            assert_eq!(read.len(),player.beliefs.len());
            for (held,belief) in read.iter().zip(&player.beliefs) {
                assert_eq!((held.key,held.value,held.learned,held.truth),(belief.key,belief.value,belief.learned,world.truth(&belief.key)));
                wrong+=usize::from(held.wrong()==Some(true));
            }
        }
        assert!(wrong>0,"someone holds something that is no longer so");
    }

    #[test]
    fn a_tracked_fact_travels_as_the_propagation_record_has_it() {
        let (content,world)=twelve_days();
        let travels=travels(world,content);
        let tracked:Vec<&Travel>=travels.iter().filter(|travel|travel.tracked).collect();
        let keys:BTreeSet<FactKey>=world.propagation.iter().map(|record|record.key()).collect();
        assert_eq!(tracked.iter().map(|travel|travel.key).collect::<BTreeSet<_>>(),keys,"every fact anyone learned and no other");
        assert!(!tracked.is_empty());
        for travel in &tracked {
            let records:Vec<_>=world.propagation.iter().filter(|record|record.key()==travel.key).collect();
            let learners:BTreeSet<PlayerId>=records.iter().map(|record|record.learner).collect();
            assert_eq!(travel.hearings.len(),learners.len(),"one first hearing for each who ever learned it");
            assert!(travel.hearings.windows(2).all(|pair|pair[0].time<=pair[1].time));
            assert_eq!(travel.found().map(|found|(found.time,found.learner)),records.iter().map(|record|(record.time,record.learner)).min());
            assert_eq!(travel.tellings as usize,records.iter().filter(|record|matches!(record.source(),Source::Told(_))).count());
            assert_eq!(travel.holders,world.players.iter().filter(|player|player.beliefs.iter().any(|belief|belief.key==travel.key)).count());
            for hearing in &travel.hearings {
                let first=records.iter().find(|record|record.learner==hearing.learner).unwrap();
                assert_eq!((hearing.time,hearing.value,hearing.from),(first.time,first.value,match first.source() {Source::Told(by)=>Some(by),_=>None}));
                if let Some((col,sale))=hearing.sold {assert!(world.chronicle[sale.index()].actors==vec![hearing.from.unwrap(),hearing.learner]&&world.chronicle[sale.index()].value==i32::try_from(col).unwrap());}
            }
            for misheard in &travel.misheard {assert!(misheard.heard<=misheard.found&&misheard.value!=misheard.actual&&misheard.learner!=misheard.from,"{misheard:?}");}
        }
        // A kind the pack does not track is told from who holds it now.
        let untracked:Vec<&Travel>=travels.iter().filter(|travel|!travel.tracked).collect();
        assert!(!untracked.is_empty(),"people hold how creatures fight");
        for travel in untracked {
            assert_eq!(travel.hearings.len(),travel.holders);
            assert!(travel.hearings.iter().all(|hearing|world.players[hearing.learner.index()].beliefs.iter().any(|belief|belief.key==travel.key&&belief.learned==hearing.time)));
        }
        let all=board(world,content,&travels);
        assert!(all.first.is_some()&&all.secret.is_some_and(|key|content.facts[key.kind.index()].secrecy.get()>0));
        let sales=world.chronicle.iter().filter(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::FactSold)).count();
        let told:usize=dealings_all(world,content,&travels).iter().map(|dealing|dealing.sold.len()).sum();
        assert_eq!(told,sales,"every sale is its seller's");
    }

    #[test]
    fn a_boards_stretch_counts_only_what_happened_after_its_start() {
        let (content,world)=twelve_days();
        let travels=travels(world,content);
        assert_eq!(board_since(world,content,&travels,None),board(world,content,&travels));
        let whole=board(world,content,&travels);
        let end=Some(world.time);
        let none=board_since(world,content,&travels,end);
        assert_eq!((none.secret,none.most_sold,none.costliest,none.found_out,none.first),(None,None,None,None,None),"nothing happens after the last minute");
        // Starting after the first hearing of a tracked fact leaves out those facts found before it.
        let middle=travels.iter().filter(|travel|travel.tracked).filter_map(Travel::found).map(|found|found.time).max().expect("a tracked fact was found");
        let later=board_since(world,content,&travels,Some(middle));
        assert!(whole.first.is_some_and(|(_,count)|count>0)&&later.first.is_none_or(|(_,count)|count<=whole.first.unwrap().1));
        for travel in travels.iter().filter(|travel|travel.sales.len()>1) {assert!(sales_since(world,travel,Some(middle)).count()<=travel.sales.len());}
    }

    #[test]
    fn dealings_preserve_sales_payloads_repeated_tellings_and_travel_order() {
        use a2_base::{Permille,ids::LocationId};
        use a2_sim::state::{ChronicleEvent,PropagationRecord};
        let (content,run)=twelve_days();let mut world=run.clone();
        world.chronicle.clear();world.propagation.clear();
        let (seller,buyer,other)=(PlayerId(0),PlayerId(1),PlayerId(2));
        let kind=content.runtime.fact(FactName::Deed).unwrap();
        let keys=[FactKey {kind,a:0,b:0},FactKey {kind,a:1,b:0}];
        for (index,fact) in [Some(keys[1]),None,Some(keys[0])].into_iter().enumerate() {
            world.chronicle.push(ChronicleEvent {id:EventId(index as u32),time:SimTime(10),kind:content.runtime.chronicle(ChronicleName::FactSold).unwrap(),actors:vec![seller,buyer],location:LocationId(0),reasons:vec![],item:None,commitment:None,value:17,expedition:None,fact,second:None});
        }
        for learner in [buyer,buyer,other] {world.propagation.push(PropagationRecord::new(SimTime(10),learner,keys[0],1,Permille::ONE,Source::Told(seller),1));}
        let travels:Vec<_>=keys.into_iter().rev().map(|key|Travel {key,tracked:true,hearings:vec![Hearing {registry:None,time:SimTime(0),learner:seller,value:1,from:None,read:false,hops:0,sold:None}],tellings:0,sales:vec![],misheard:vec![],costs:vec![],holders:1}).collect();
        let expected=Dealings {sold:vec![(EventId(0),buyer,Some(keys[1]),17),(EventId(1),buyer,None,17),(EventId(2),buyer,Some(keys[0]),17)],told:3,told_to:2,first:vec![keys[1],keys[0]]};
        let dealings=dealings_all(&world,content,&travels);
        assert_eq!(dealings.len(),world.players.len());
        assert_eq!(dealings[seller.index()],expected);
        for person in world.players.iter().filter(|person|person.id!=seller) {assert_eq!(dealings[person.id.index()],Dealings {sold:vec![],told:0,told_to:0,first:vec![]});}
    }

    #[test]
    fn harm_done_by_a_false_belief_is_a_cost_of_the_fact_with_whose_word_it_was() {
        use a2_base::{Permille,ids::{EventId,LocationId}};
        use a2_protocol::Reason;
        use a2_sim::state::{ChronicleEvent,PropagationRecord};
        let (content,run)=twelve_days();
        let mut world=run.clone();
        let danger=content.runtime.fact(FactName::ZoneDanger).unwrap();
        let key=FactKey {kind:danger,a:1,b:0};
        let (victim,teller)=(PlayerId(0),PlayerId(1));
        world.propagation.push(PropagationRecord::new(SimTime(10),victim,key,2,Permille::ONE,Source::Told(teller),1));
        let mut push=|name:ChronicleName,value:i32,fact:Option<FactKey>,second:Option<i32>,reasons:Vec<Reason>|{
            let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
            world.chronicle.push(ChronicleEvent {id,time:world.time,kind:content.runtime.chronicle(name).unwrap(),actors:vec![victim],location:LocationId(1),reasons,item:None,commitment:None,value,expedition:None,fact,second});id
        };
        let used=push(ChronicleName::WrongBeliefUse,5,Some(key),Some(2),Vec::new());
        let harm=push(ChronicleName::MisinformationHarm,37,None,None,vec![Reason {reference:ReasonRef::Event(used),weight:1}]);
        let found=costs(&world,content);
        assert_eq!(found,vec![Cost {key,victim,harm,time:world.time,hp:37,died:false,believed:2,actual:5,from:Some(teller)}]);
        let travels=travels(&world,content);
        assert_eq!(travels.iter().find(|travel|travel.key==key).map(|travel|travel.costs.clone()),Some(found.clone()),"the cost is told with the fact");
        assert_eq!(board(&world,content,&travels).costliest,Some(found[0]));
    }
}

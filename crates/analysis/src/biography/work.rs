//! What a person did with their days, as a life story tells it: the ground they hunted
//! and who beside, the talking and dealing they did in town, the water, the bench and where
//! they slept. A life tells one line of its working life, resting on no single event.
//!
//! A chapter has several frames, each true of some working lives and not of others, and
//! every frame that is true of a person is offered. Which one is told is decided with the
//! rest of the life: a trade first, then whichever of fighting and talking there was more of,
//! and within that the frame that says the most particular thing.
use std::collections::BTreeMap;
use a2_base::{SimTime,ids::{LocationId,PastimeId,PlayerId}};
use a2_content::{Content,runtime::{ScaleName,SkillName}};
use a2_sim::state::{ChronicleEvent,Life};
use crate::told::{Entity,Told};
use super::{Candidate,Context,Role,Theme};

/// The first and last time something was done.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
struct Span(Option<(SimTime,SimTime)>);
impl Span {
    fn note(&mut self,time:SimTime) {self.0=Some(self.0.map_or((time,time),|(from,to)|(from.min(time),to.max(time))));}
}

/// What one person's days came to, counted from the events that name them: fights won
/// by where and beside whom, fights run from; conversations by where and with whom,
/// knowledge sold and to whom, bargains struck and with whom, guides written.
#[derive(Debug,Default,PartialEq,Eq)]
pub(super) struct Ledger {
    won:BTreeMap<LocationId,u32>,beside:BTreeMap<PlayerId,u32>,hunted:Span,fled:u32,
    talks:BTreeMap<LocationId,u32>,talked_with:BTreeMap<PlayerId,u32>,talked:Span,told_to:BTreeMap<PlayerId,u32>,dealt_with:BTreeMap<PlayerId,u32>,guides:u32,
    fishing_started:Option<SimTime>,
}
impl Ledger {
    #[cfg(test)]
    pub(super) fn of(content:&Content,player:PlayerId,events:&[(&ChronicleEvent,i64)])->Ledger {
        let mut ledger=Ledger::default();
        for (event,_) in events {ledger.note(content,player,event);}
        ledger
    }
    fn note(&mut self,content:&Content,player:PlayerId,event:&ChronicleEvent) {
        let personal=event.actors.first()==Some(&player);
        let others=||event.actors.iter().copied().filter(|actor|*actor!=player);
        match content.chronicle_kinds[event.kind.index()].name.as_str() {
            // Everyone who won a fight is recorded on it.
            "hunt"=>{*self.won.entry(event.location).or_default()+=1;self.hunted.note(event.time);for other in others() {*self.beside.entry(other).or_default()+=1;}}
            "flight" if personal=>self.fled+=1,
            "conversation"=>{*self.talks.entry(event.location).or_default()+=1;self.talked.note(event.time);for other in others() {*self.talked_with.entry(other).or_default()+=1;}}
            // The seller is recorded before the buyer.
            "fact-sold" if personal=>for buyer in others() {*self.told_to.entry(buyer).or_default()+=1;},
            "fair-trade"=>for other in others() {*self.dealt_with.entry(other).or_default()+=1;},
            "guide-written" if personal=>self.guides+=1,
            "career-change" if personal&&self.fishing_started.is_none()=>{
                let fishing=content.runtime.skill(SkillName::Fishing);
                if usize::try_from(event.value).ok().and_then(|career|content.careers.get(career)).is_some_and(|career|fishing.is_some()&&career.slot==fishing) {self.fishing_started=Some(event.time);}
            }
            _=>{},
        }
    }
    fn fights(&self)->u32 {self.won.values().sum()}
    fn conversations(&self)->u32 {self.talks.values().sum()}
}
/// Every person's ledger, and the most fights won and the most conversations had, each
/// where one person alone had that many: two who share a most have neither more than anyone.
#[derive(Debug,PartialEq,Eq)]
pub(super) struct Ledgers {people:Vec<Ledger>,most_fights:Option<u32>,most_conversations:Option<u32>}
pub(super) struct LedgersBuilder {people:Vec<Ledger>}
impl LedgersBuilder {
    pub(super) fn new(people:usize)->Self {Self {people:(0..people).map(|_|Ledger::default()).collect()}}
    pub(super) fn push(&mut self,content:&Content,event:&ChronicleEvent) {
        for person in super::named_once(event) {self.people[person.index()].note(content,person,event);}
    }
    pub(super) fn finish(self)->Ledgers {Ledgers::new(self.people)}
}
impl Ledgers {
    #[cfg(test)]
    pub(super) fn read(world:&a2_sim::World,content:&Content)->Ledgers {
        let mut builder=LedgersBuilder::new(world.players.len());
        for event in world.chronicle.held(..) {builder.push(content,&event);}
        builder.finish()
    }
    pub(super) fn new(people:Vec<Ledger>)->Ledgers {
        let alone=|counted:fn(&Ledger)->u32|{let most=people.iter().map(counted).max().filter(|most|*most>0)?;(people.iter().filter(|ledger|counted(ledger)==most).count()==1).then_some(most)};
        let (most_fights,most_conversations)=(alone(Ledger::fights),alone(Ledger::conversations));
        Ledgers {people,most_fights,most_conversations}
    }
}
/// What was counted most and how often; between equals, the lowest id.
fn most<K:Copy+Ord>(counted:&BTreeMap<K,u32>)->Option<(K,u32)> {counted.iter().max_by_key(|(key,count)|(**count,std::cmp::Reverse(**key))).map(|(key,count)|(*key,*count))}

/// How much a frame of the working life weighs against the others: a trade over everything, then
/// the side of the life (fighting or talking) there was more of, then the frame's own place in its
/// list, which runs from the plainest to the most particular.
const TRADE:i64=200;
const MAIN:i64=100;
const SIDE:i64=0;

impl Context<'_> {
    /// One clause of a row: the template's own words for one of the thing, and its counted
    /// form for more, which has the count as a figure.
    fn clause(&self,name:&str,count:u32,values:&[(&str,Told)])->Option<Told> {
        if count==0 {return None;}
        let authored=self.authored(name);
        let mut all=vec![("{count}",self.count(usize::try_from(count).expect("a count fits"))),("{times}",self.times(usize::try_from(count).expect("a count fits")))];all.extend_from_slice(values);
        Some(self.filled(name,if count==1 {&authored.text} else {authored.many.as_deref().unwrap_or_else(||panic!("biography clause {name} has no counted form"))},&all))
    }
    fn last_day(&self,player:PlayerId)->SimTime {match self.world.players[player.index()].life {Life::Alive=>self.world.time,Life::Dead {at,..}=>at}}
    pub(super) fn chapter(&self,from:SimTime,to:SimTime,frame:&'static str,values:Vec<(&'static str,Told)>,theme:Theme,score:i64,role:Role)->Candidate {
        // What a frame of a working life is when lives are compared: the frame and the place it is about.
        let place=values.iter().find_map(|(_,value)|value.mentions.iter().find_map(|mention|match mention.entity {Entity::Location(place)=>Some(place.0),_=>None}));
        let mut line=self.tallied(from,to,frame,values);
        line.repeat=format!("{frame}|{place:?}");
        Candidate {line,theme,score,mandatory:false,role}
    }
    /// Every line a working life could be told in: the frames of the field and the town, the water or
    /// the bench for whoever took one up as a trade, and where they slept and what they did with a
    /// free hour. Only a frame of the working life is told beside the events of a life; the others
    /// only where nothing else is.
    pub(super) fn work_lines(&self,player:PlayerId)->Vec<Candidate> {
        let ledger=&self.ledgers.people[player.index()];
        let more_fights=ledger.fights()>=ledger.conversations();
        let mut lines=self.field(ledger,if more_fights {MAIN} else {SIDE});
        lines.append(&mut self.town(ledger,if more_fights {SIDE} else {MAIN}));
        if let Some(water)=self.water(player) {lines.push(water);}
        lines.extend(self.bench(player));
        lines.extend(self.lodging(player));
        lines.extend(self.free_hours(player));
        lines
    }
    /// The field: where they fought most and beside whom most. The first two are true of anyone
    /// who won a fight; each of the others says one thing that marks a way of hunting.
    fn field(&self,ledger:&Ledger,weight:i64)->Vec<Candidate> {
        let (Some((place,there)),Some((from,to)))=(most(&ledger.won),ledger.hunted.0) else {return Vec::new();};
        let won=ledger.fights();
        let beside=most(&ledger.beside);
        let mut values=vec![("{place}",self.place(place)),("{clauses}",Told::default())];
        if let Some((other,_))=beside {values.push(("{other}",self.player(other)));}
        // Each frame with how particular a thing it says: a record or a flight over a companion, a companion over a ground kept to.
        let mut frames=vec![(if beside.is_some() {"biography-work-field"} else {"biography-work-field-alone"},Told::default(),3)];
        if Some(won)==self.ledgers.most_fights {frames.push(("biography-work-field-most",Told::default(),6));}
        if beside.is_some_and(|(_,together)|together*2>won) {frames.push(("biography-work-field-pair",Told::default(),4));}
        if ledger.fled>won {frames.push(("biography-work-field-ran",Told::default(),5));}
        if ledger.fled==0 {frames.push(("biography-work-field-stood",Told::default(),2));}
        if there==won {frames.push(("biography-work-field-kept",Told::default(),1));} else if there*2<=won {frames.push(("biography-work-field-roamed",Told::default(),1));}
        frames.into_iter().map(|(frame,fact,particular)|{
            let mut values=values.clone();values[1]=("{clauses}",fact);
            self.chapter(from,to,frame,values,Theme::Field,weight+particular,Role::Working)
        }).collect()
    }
    /// The town: where they talked most and with whom most, and what passed with the talk.
    fn town(&self,ledger:&Ledger,weight:i64)->Vec<Candidate> {
        let (Some((place,_)),Some((other,with)),Some((from,to)))=(most(&ledger.talks),most(&ledger.talked_with),ledger.talked.0) else {return Vec::new();};
        let talks=ledger.conversations();
        let (buyer,partner)=(most(&ledger.told_to),most(&ledger.dealt_with));
        let mut values=vec![("{place}",self.place(place)),("{other}",self.player(other)),("{clauses}",Told::default())];
        let mut frames=vec![("biography-work-talk",Told::default(),1)];
        if Some(talks)==self.ledgers.most_conversations {frames.push(("biography-work-talk-most",Told::default(),6));}
        if with*2>talks&&ledger.talked_with.len()>1 {frames.push(("biography-work-talk-pair",Told::default(),4));}
        if ledger.talks.len()==1 {frames.push(("biography-work-talk-kept",Told::default(),2));}
        if let Some((partner,_))=partner {values.push(("{partner}",self.player(partner)));frames.push(("biography-work-talk-dealer",Told::default(),5));}
        if let Some((buyer,_))=buyer {values.push(("{buyer}",self.player(buyer)));frames.push(("biography-work-talk-seller",Told::default(),5));}
        if ledger.guides>0 {frames.push(("biography-work-talk-writer",Told::default(),5));}
        if ledger.fights()==0 {frames.push(("biography-work-talk-only",Told::default(),3));}
        frames.into_iter().map(|(frame,fact,particular)|{
            let mut values=values.clone();
            if let Some(slot)=values.iter_mut().find(|(token,_)|*token=="{clauses}") {slot.1=fact;}
            self.chapter(from,to,frame,values,Theme::Town,weight+particular,Role::Working)
        }).collect()
    }
    /// The water, for anyone who landed something, and whether it was their trade: a
    /// living from the day they took up a trade that asks for the skill, or what they did
    /// when there was time.
    fn water(&self,player:PlayerId)->Option<Candidate> {
        let person=&self.world.players[player.index()];let angling=&person.larder.angling;
        if angling.caught==0 {return None;}
        let taken_up=self.ledgers.people[player.index()].fishing_started;
        // The catch worth most to tell: the rarest kind, then the best landed of it.
        let best=angling.records.iter().max_by_key(|record|(self.content.items[record.fish.index()].rarity,record.grade,std::cmp::Reverse(record.fish)))
            .map(|record|self.template("biography-water-best",&[("{fish}",Told::naming(&self.content.items[record.fish.index()].name,Entity::Kind(record.fish)))]));
        let clauses=self.row([self.clause("biography-water-caught",u32::from(angling.caught),&[]),best].into_iter().flatten());
        Some(match taken_up {
            Some(at)=>self.chapter(at,self.last_day(player),"biography-water-trade",vec![("{clauses}",clauses)],Theme::Trade,TRADE,Role::Working),
            None=>self.chapter(SimTime(0),self.last_day(player),"biography-water-leisure",vec![("{clauses}",clauses)],Theme::Trade,i64::from(angling.caught),Role::Filler),
        })
    }
    /// The bench, for someone whose trade is a craft and who finished something at it: how
    /// much, the best of it, and who has carried it.
    fn bench(&self,player:PlayerId)->Option<Candidate> {
        let person=&self.world.players[player.index()];
        let career=&self.content.careers[person.mind.career?.index()];
        let craft=a2_sim::life::crafting::CRAFTS.iter().position(|name|self.content.runtime.skill(*name)==career.slot&&career.slot.is_some())?;
        let made=person.making.works.made[craft];
        let count:u32=made.iter().map(|count|u32::from(*count)).sum();
        let best=made.iter().rposition(|count|*count>0)?+1;
        let fare=matches!(a2_sim::life::crafting::CRAFTS[craft],SkillName::Cooking|SkillName::Mixing);
        let grade=self.content.grade_word(if fare {ScaleName::FareGrade}else{ScaleName::GearGrade},i32::try_from(best).expect("a grade fits"));
        // Whoever has owned a piece they made, in the order the pieces were made and then passed on.
        let mut carriers:Vec<PlayerId>=Vec::new();
        for owner in self.world.items.iter().filter(|item|item.maker==Some(player)).flat_map(|item|&item.owners) {if *owner!=player&&!carriers.contains(owner) {carriers.push(*owner);}}
        let carried=(!carriers.is_empty()).then(||self.template("biography-maker-carried",&[("{others}",self.list(carriers.into_iter().map(|carrier|self.player(carrier))))]));
        let clauses=self.row([self.clause("biography-maker-made",count,&[("{grade}",grade.into())]),carried].into_iter().flatten());
        let until=self.last_day(player);
        Some(self.chapter(person.mind.career_since.min(until),until,"biography-maker",vec![("{career}",Told::naming(&career.name.replace('-'," "),Entity::Career(career.id))),("{clauses}",clauses)],Theme::Trade,TRADE,Role::Working))
    }
    /// Where they slept: a home and who shared it, or the open, or inns. Told whole only where nothing else of the working life is.
    fn lodging(&self,player:PlayerId)->Option<Candidate> {
        let home=&self.world.players[player.index()].home;
        let [rough,bunk,room,own]=home.nights.map(u32::from);
        let nights=rough+bunk+room+own;
        if nights==0 {return None;}
        let mut values=Vec::new();
        let frame=match home.dwelling {
            Some(dwelling)=>{
                values.push(("{dwelling}",self.content.dwellings[dwelling.index()].name.as_str().into()));
                let others:Vec<Told>=self.world.dwellings[dwelling.index()].tenants.iter().filter(|tenant|**tenant!=player).map(|tenant|self.player(*tenant)).collect();
                if others.is_empty() {"biography-home-kept"} else {values.push(("{others}",self.list(others)));"biography-home-shared"}
            }
            None if rough*2>nights=>"biography-home-rough",
            None if room>bunk=>"biography-home-room",
            None=>"biography-home-inn",
        };
        Some(self.chapter(SimTime(0),self.last_day(player),frame,values,Theme::Home,i64::from(nights),Role::Filler))
    }
    /// Whether a pastime is practice at the skill of the person's trade. An hour of it is
    /// then their work, and what their work is said to have come to covers it.
    pub(super) fn of_their_trade(&self,player:PlayerId,pastime:PastimeId)->bool {
        let trade=self.world.players[player.index()].mind.career.and_then(|career|self.content.careers[career.index()].slot);
        trade.is_some_and(|skill|self.content.pastimes[pastime.index()].also_gives==Some(a2_content::PastimeGift::Skill(skill)))
    }
    /// What they went back to with a free hour, where there is anything that was not
    /// their trade: told of the day they last had the one they had most.
    fn free_hours(&self,player:PlayerId)->Option<Candidate> {
        let leisure=&self.world.players[player.index()].nerve.leisure;
        let mut had=leisure.returns_to(self.content);
        had.retain(|&(pastime,_,_)|!self.of_their_trade(player,pastime));
        // The one had most first, and the rest by how many days they were had on; between equals, the first in the pack.
        had.sort_by_key(|&(pastime,days,_)|(std::cmp::Reverse(days),pastime));
        let &(favourite,days,last_day)=had.first()?;
        let when=SimTime((last_day*a2_base::time::MINUTES_PER_DAY).saturating_sub(a2_base::time::T0_MINUTE_OF_DAY));
        let title=|pastime:PastimeId|Told::from(self.content.pastimes[pastime.index()].title.to_lowercase());
        let (frame,values)=if had.len()==1 {("biography-pastime",vec![("{pastime}",title(favourite)),("{days}",self.count(usize::try_from(days).expect("days fit")))])} else {
            ("biography-pastimes",vec![("{pastimes}",self.row(had.into_iter().map(|(pastime,days,_)|self.template("biography-pastime-days",&[("{pastime}",title(pastime)),("{days}",self.count(usize::try_from(days).expect("days fit")))]))))])
        };
        Some(self.chapter(when,when,frame,values,Theme::Living,0,Role::Filler))
    }
}

#[cfg(test)]
mod tests {
    use a2_base::ids::{DwellingId,EventId,LocationId,PlayerId};
    use a2_base::SimTime;
    use a2_content::{Content,runtime::SkillName};
    use a2_sim::World;
    use a2_sim::state::ChronicleEvent;
    use crate::biography::{BiographyIndex,BiographyLine};

    struct Told {content:Content,world:World}
    impl Told {
        fn new()->Told {
            let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
            content.population.count=40;
            let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();world.time=SimTime(30*1440);
            Told {content,world}
        }
        fn record(&mut self,day:u32,kind:&str,actors:&[u32],location:u16,value:i32) {
            let id=EventId(u32::try_from(self.world.chronicle.len()).unwrap());
            self.world.chronicle.push(ChronicleEvent {id,time:SimTime(day*1440),kind:self.content.chronicle_kinds.iter().find(|definition|definition.name==kind).unwrap().id,actors:actors.iter().copied().map(PlayerId).collect(),location:LocationId(location),reasons:vec![],item:None,commitment:None,value,expedition:None,fact:None,second:None});
        }
        fn lines(&self,player:u32)->Vec<BiographyLine> {
            BiographyIndex::new(&self.world,&self.content,&vec![100;self.world.chronicle.len()]).lines(PlayerId(player)).to_vec()
        }
        fn words(&self,template:&str)->&str {&self.world.telling.template(template).unwrap().text}
        /// What a template says before its first token, which is how a line is known for the frame it was told in.
        fn opens(&self,template:&str)->&str {self.words(template).split('{').next().unwrap()}
        /// Whether a line was told in a frame, in any of its wordings: the template itself or one of its
        /// numbered others (`-2`, `-3`), among which the line's own names choose.
        fn told_in(&self,text:&str,template:&str)->bool {
            std::iter::once(template.to_owned()).chain((2..).map(|number|format!("{template}-{number}")).take_while(|name|self.world.telling.template(name).is_some()))
                .any(|name|text.starts_with(self.opens(&name)))
        }
        fn name(&self,player:u32)->&str {crate::history::player_name(&self.world,&self.content,PlayerId(player))}
    }

    #[test]
    fn ledgers_count_all_named_people_across_sealed_segments() {
        let mut told=Told::new();
        told.record(1,"hunt",&[0,1,1],1,0);
        told.record(2,"conversation",&[1,0],1,0);
        told.record(3,"flight",&[0],1,0);
        let fishing=told.content.runtime.skill(SkillName::Fishing).unwrap();
        let career=i32::from(told.content.careers.iter().find(|career|career.slot==Some(fishing)).unwrap().id.0);
        told.record(4,"career-change",&[0],1,career);
        told.record(5,"career-change",&[0],1,career);
        for mode in 0..3 {
            let mut world=told.world.clone();
            if mode==1 {world.chronicle[1].id=EventId(2);world.chronicle[2].id=EventId(1);}
            if mode==2 {world.chronicle[1].id=EventId(20);}
            for seal in [false,true] {
                let mut source=world.clone();
                if seal {source.chronicle.seal(2,|event|event.id==EventId(1));source.chronicle.seal(4,|_|false);}
                assert_eq!(crate::biography::BiographyInputs::read(&source,&told.content,None).ledgers,super::Ledgers::read(&source,&told.content));
            }
        }
        let whole=super::Ledgers::read(&told.world,&told.content);
        told.world.chronicle.seal(2,|event|event.id==EventId(1));told.world.chronicle.seal(4,|_|false);
        let sealed=super::Ledgers::read(&told.world,&told.content);
        for person in 0..2 {
            assert_eq!((sealed.people[person].fights(),sealed.people[person].conversations(),sealed.people[person].fled),(whole.people[person].fights(),whole.people[person].conversations(),whole.people[person].fled));
        }
        assert_eq!((sealed.people[0].fights(),sealed.people[1].fights(),sealed.people[0].conversations(),sealed.people[0].fled),(1,1,1,1));
        assert_eq!(sealed.people[0].fishing_started,Some(SimTime(4*1440)));
    }

    #[test]
    fn fishing_work_begins_with_the_first_recorded_career_change() {
        let mut told=Told::new();
        let fishing=told.content.runtime.skill(SkillName::Fishing).unwrap();
        let career=i32::from(told.content.careers.iter().find(|career|career.slot==Some(fishing)).unwrap().id.0);
        told.record(4,"career-change",&[0],1,career);
        told.record(5,"career-change",&[0],1,career);
        told.world.players[0].larder.angling.caught=1;
        let lines=told.lines(0);
        let water=lines.iter().find(|line|told.told_in(&line.text,"biography-water-trade")).expect("fishing is told as work");
        assert_eq!(water.from.day(),4);
    }

    #[test]
    fn a_working_life_is_one_line_told_in_the_most_particular_way_it_has() {
        let mut told=Told::new();
        // Eleven people hunt one ground together and never run. One hunts it alone, runs once, and sells twice.
        for day in 1..=6 {told.record(day,"hunt",&[2,3,4,5,6,7,8,9,10,11,12],1,0);}
        for day in 2..=6 {told.record(day,"hunt",&[0],1,0);}
        told.record(7,"flight",&[0],1,0);
        told.record(9,"sell",&[0],0,30);told.record(9,"sell",&[0],0,12);
        let own=told.lines(0);
        // Alone is what only this one of them was, so that is how the hunting is said, once, from its first day to its last.
        assert_eq!(own.len(),1,"{own:?}");
        assert!(told.told_in(&own[0].text,"biography-work-field-alone"),"{}",own[0].text);
        assert_eq!((own[0].from.day(),own[0].to.day(),own[0].evidence.len()),(2,6,0));
        // Nothing of the loot or the beds is added to it: one fact, or none.
        assert!(!own[0].text.contains("loot")&&!own[0].text.contains(':'),"{}",own[0].text);
        // Everything true of the eleven is true of all eleven. Each is still told what their days went on, once.
        let common=told.lines(5);
        assert_eq!(common.len(),1,"{common:?}");
        // Which of the true frames it is depends on how many before them were told it: the world is told several ways of getting by.
        assert!(common[0].text.contains(told.name(2))||told.told_in(&common[0].text,"biography-work-field-stood"),"{}",common[0].text);
        // Eleven who won as many as each other have none of them won more than anyone. Whoever then wins one more has, and is told so with the figure.
        assert!(!told.told_in(&common[0].text,"biography-work-field-most"),"{}",common[0].text);
        told.record(7,"hunt",&[5],1,0);
        let most=told.lines(5);
        assert!(told.told_in(&most[0].text,"biography-work-field-most")&&!most[0].text.contains('7'),"{most:?}");
        // A living is whichever there was more of. With more talk than fights the talk is the line told, and the hunting is not told beside it.
        for other in 20..29 {told.record(10,"conversation",&[5,other],0,0);}
        let talker=told.lines(5);
        assert_eq!(talker.len(),1,"{talker:?}");
        assert!(told.told_in(&talker[0].text,"biography-work-talk-most"),"{}",talker[0].text);
    }

    #[test]
    fn the_bench_is_a_living_told_with_what_was_made_and_who_carried_it() {
        let mut told=Told::new();
        let smith=told.content.careers.iter().find(|career|career.name=="smith").unwrap().id;
        told.world.players[0].mind.career=Some(smith);told.world.players[0].mind.career_since=SimTime(2*1440);
        // Three pieces, the best of them a grade above plain; one of the world's things is their work and has passed to another.
        told.world.players[0].making.works.made[0]=[0,2,1,0,0];
        told.world.items[0].maker=Some(PlayerId(0));told.world.items[0].owners=vec![PlayerId(0),PlayerId(1)];
        for other in 10..14 {told.record(4,"conversation",&[0,other],0,0);}
        let lines=told.lines(0);
        // A trade is the living whatever else filled the days, and the talk is not told beside it.
        assert_eq!(lines.len(),1,"{lines:?}");
        let bench=&lines[0];
        assert!(bench.text.starts_with(told.opens("biography-maker")),"{}",bench.text);
        assert_eq!((bench.from.day(),bench.to.day()),(2,30));
        for clause in ["smith","pieces made",told.content.grade_word(a2_content::runtime::ScaleName::GearGrade,3),told.name(1)] {assert!(bench.text.contains(clause),"{clause}: {}",bench.text);}
        assert!(!bench.text.contains("three"),"the work details remain available without a story aggregate: {}",bench.text);
        // Someone of the same trade who finished nothing has no bench to tell of.
        told.world.players[2].mind.career=Some(smith);told.record(5,"conversation",&[2,3],0,0);
        assert!(told.lines(2).iter().all(|line|!line.text.starts_with(told.opens("biography-maker"))));
    }

    #[test]
    fn where_someone_slept_is_told_only_where_nothing_else_of_the_life_is() {
        let mut told=Told::new();
        // Everyone slept: most in bunks, one in the open, two under a shared roof. Nobody did anything else worth a line.
        for player in 0..40 {told.record(1,"commitment-kept",&[u32::try_from(player).unwrap()],0,0);}
        for player in 3..40 {told.world.players[player].home.nights=[1,20,0,0];}
        told.world.players[0].home.nights=[9,1,0,0];
        for tenant in [1,2] {
            told.world.players[tenant].home.dwelling=Some(DwellingId(0));told.world.players[tenant].home.nights=[0,3,0,12];
            told.world.dwellings[0].tenants.push(PlayerId(u32::try_from(tenant).unwrap()));
        }
        let slept=|lines:&[BiographyLine],frame:&str|lines.iter().find(|line|told.told_in(&line.text,frame)).unwrap_or_else(||panic!("{frame}: {lines:?}")).clone();
        let rough=slept(&told.lines(0),"biography-home-rough");
        assert_eq!((rough.from,rough.to),(SimTime(0),SimTime(30*1440)));
        assert!(!rough.text.contains("col")&&!rough.text.contains("times"),"{}",rough.text);
        let shared=slept(&told.lines(1),"biography-home-shared");
        assert!(shared.text.contains(told.name(2))&&shared.text.contains(&told.content.dwellings[0].name),"{}",shared.text);
        // With anything else recorded in the life, where they slept is not told.
        told.record(2,"conversation",&[7,8],0,0);
        assert!(told.lines(7).iter().all(|line|!told.told_in(&line.text,"biography-home-inn")),"{:?}",told.lines(7));
    }
}

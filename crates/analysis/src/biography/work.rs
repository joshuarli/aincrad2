//! What a person did with their days, as a life story tells it: the ground they hunted
//! and who beside, the talking and dealing they did in town, their word, the water, the
//! bench, where they slept and what they did with a free hour. Each is one line that
//! spans the days of it and rests on counts, not on any one event: a frame from the pack
//! and a row of clauses, each clause told only where there is something to count.
//!
//! A chapter has several frames, each true of some working lives and not of others, and
//! every frame that is true of a person is offered. Which one is told is decided with the
//! rest of the life, by how few lives it is true of.
use std::collections::BTreeMap;
use a2_base::{SimTime,ids::{LocationId,PastimeId,PlayerId}};
use a2_content::{Content,runtime::{ScaleName,SkillName}};
use a2_sim::state::{ChronicleEvent,Life};
use crate::told::{Entity,Told};
use super::{Candidate,Context,Emphasis,Theme};

/// The first and last time something was done.
#[derive(Clone,Copy,Default)]
struct Span(Option<(SimTime,SimTime)>);
impl Span {
    fn note(&mut self,time:SimTime) {self.0=Some(self.0.map_or((time,time),|(from,to)|(from.min(time),to.max(time))));}
}

/// What one person's days came to, counted from the events that name them: fights won
/// by where and beside whom, fights run from, spells in bed, pushes into unmapped
/// ground, loads sold to shops and what they brought; conversations by where and with
/// whom, knowledge sold and to whom, bargains struck and with whom, guides written;
/// promises kept and broken; and pieces made to order and weapons tempered for someone else.
#[derive(Default)]
pub(super) struct Ledger {
    won:BTreeMap<LocationId,u32>,beside:BTreeMap<PlayerId,u32>,hunted:Span,fled:u32,laid_up:u32,explored:u32,sales:u32,sold_for:i64,
    talks:BTreeMap<LocationId,u32>,talked_with:BTreeMap<PlayerId,u32>,talked:Span,told_to:BTreeMap<PlayerId,u32>,told_for:i64,dealt_with:BTreeMap<PlayerId,u32>,guides:u32,
    kept:u32,broken:u32,promised:Span,
    orders:u32,tempered:u32,
}
impl Ledger {
    pub(super) fn of(content:&Content,player:PlayerId,events:&[(&ChronicleEvent,i64)])->Ledger {
        let mut ledger=Ledger::default();
        for (event,_) in events {
            let personal=event.actors.first()==Some(&player);
            let others=||event.actors.iter().copied().filter(|actor|*actor!=player);
            match content.chronicle_kinds[event.kind.index()].name.as_str() {
                // Everyone who won a fight is recorded on it.
                "hunt"=>{*ledger.won.entry(event.location).or_default()+=1;ledger.hunted.note(event.time);for other in others() {*ledger.beside.entry(other).or_default()+=1;}}
                "flight" if personal=>ledger.fled+=1,
                "convalesced" if personal=>ledger.laid_up+=1,
                "explore" if personal=>ledger.explored+=1,
                "sell" if personal=>{ledger.sales+=1;ledger.sold_for+=i64::from(event.value);}
                "conversation"=>{*ledger.talks.entry(event.location).or_default()+=1;ledger.talked.note(event.time);for other in others() {*ledger.talked_with.entry(other).or_default()+=1;}}
                // The seller is recorded before the buyer.
                "fact-sold" if personal=>{ledger.told_for+=i64::from(event.value);for buyer in others() {*ledger.told_to.entry(buyer).or_default()+=1;}}
                "fair-trade"=>for other in others() {*ledger.dealt_with.entry(other).or_default()+=1;},
                "guide-written" if personal=>ledger.guides+=1,
                // Whoever kept or broke their word is recorded before those it was given to.
                "commitment-kept" if personal=>{ledger.kept+=1;ledger.promised.note(event.time);}
                "commitment-broken" if personal=>{ledger.broken+=1;ledger.promised.note(event.time);}
                "made-to-order" if personal=>ledger.orders+=1,
                "upgrade" if personal&&event.value>0&&event.actors.len()>=2=>ledger.tempered+=1,
                _=>{},
            }
        }
        ledger
    }
    fn fights(&self)->u32 {self.won.values().sum()}
    fn conversations(&self)->u32 {self.talks.values().sum()}
}
/// Every person's ledger, and the most fights won and the most conversations had, each
/// where one person alone had that many: two who share a most have neither more than anyone.
pub(super) struct Ledgers {people:Vec<Ledger>,most_fights:Option<u32>,most_conversations:Option<u32>}
impl Ledgers {
    pub(super) fn new(people:Vec<Ledger>)->Ledgers {
        let alone=|counted:fn(&Ledger)->u32|{let most=people.iter().map(counted).max().filter(|most|*most>0)?;(people.iter().filter(|ledger|counted(ledger)==most).count()==1).then_some(most)};
        let (most_fights,most_conversations)=(alone(Ledger::fights),alone(Ledger::conversations));
        Ledgers {people,most_fights,most_conversations}
    }
}
/// What was counted most and how often; between equals, the lowest id.
fn most<K:Copy+Ord>(counted:&BTreeMap<K,u32>)->Option<(K,u32)> {counted.iter().max_by_key(|(key,count)|(**count,std::cmp::Reverse(**key))).map(|(key,count)|(*key,*count))}

impl Context<'_> {
    /// One clause of a row: the template's own words for one of the thing, and its counted
    /// form for more, which has the count as a figure and how often as the pack says that.
    fn clause(&self,name:&str,count:u32,values:&[(&str,Told)])->Option<Told> {
        if count==0 {return None;}
        let authored=self.authored(name);
        let mut all=vec![("{count}",self.count(usize::try_from(count).expect("a count fits"))),("{times}",self.times(usize::try_from(count).expect("a count fits")))];all.extend_from_slice(values);
        Some(self.filled(name,if count==1 {&authored.text} else {authored.many.as_deref().unwrap_or_else(||panic!("biography clause {name} has no counted form"))},&all))
    }
    fn last_day(&self,player:PlayerId)->SimTime {match self.world.players[player.index()].life {Life::Alive=>self.world.time,Life::Dead {at,..}=>at}}
    fn chapter(&self,from:SimTime,to:SimTime,frame:&'static str,values:Vec<(&'static str,Told)>,theme:Theme,score:i64)->Candidate {
        Candidate {line:self.tallied(from,to,frame,values),emphasis:Emphasis::Recognition,theme,score,mandatory:false,living:false}
    }
    /// Every line a working life could be told in. The frames of the chapter that was the
    /// person's living are marked, so that one of them is told whatever else is: a trade
    /// at the water or the bench for whoever took one up and has something to show for
    /// it, and otherwise whichever there was more of, fights won or conversations.
    pub(super) fn work_lines(&self,player:PlayerId,events:&[(&ChronicleEvent,i64)])->Vec<Candidate> {
        let ledger=&self.ledgers.people[player.index()];
        let (mut field,mut town,mut trade)=(self.field(ledger),self.town(ledger),Vec::new());
        if let Some((water,taken_up))=self.water(player,events) {if taken_up {trade.push(water);} else {town.push(water);}}
        trade.extend(self.bench(player,ledger));
        let living=if !trade.is_empty() {&mut trade} else if ledger.fights()>=ledger.conversations() {&mut field} else {&mut town};
        for line in living.iter_mut() {line.living=true;}
        let mut lines=field;lines.append(&mut town);lines.append(&mut trade);
        // Their word: never broken, broken more often than kept, or neither.
        if let Some((from,to))=ledger.promised.0 {
            let clauses=self.row([self.clause("biography-word-kept-count",ledger.kept,&[]),self.clause("biography-word-broken-count",ledger.broken,&[])].into_iter().flatten());
            let frame=if ledger.broken==0 {"biography-word-kept"} else if ledger.broken>ledger.kept {"biography-word-broken"} else {"biography-word"};
            lines.push(self.chapter(from,to,frame,vec![("{clauses}",clauses)],Theme::Promises,i64::from(ledger.kept+ledger.broken)));
        }
        lines.extend(self.lodging(player));
        lines.extend(self.free_hours(player));
        lines.extend(self.cup(player));
        lines
    }
    /// The field: where they fought most and beside whom most, with what it cost and
    /// brought. Each frame says one thing that marks a way of hunting.
    fn field(&self,ledger:&Ledger)->Vec<Candidate> {
        let (Some((place,there)),Some((from,to)))=(most(&ledger.won),ledger.hunted.0) else {return Vec::new();};
        let won=ledger.fights();
        let clauses=self.row([self.clause("biography-work-won",won,&[]),self.clause("biography-work-fled",ledger.fled,&[]),self.clause("biography-work-laid-up",ledger.laid_up,&[]),
            self.clause("biography-work-explored",ledger.explored,&[]),self.clause("biography-work-loot",ledger.sales,&[("{col}",self.amount(ledger.sold_for))])].into_iter().flatten());
        let beside=most(&ledger.beside);
        let mut values=vec![("{place}",self.place(place)),("{clauses}",clauses)];
        if let Some((other,_))=beside {values.push(("{other}",self.player(other)));}
        let mut frames=vec![if beside.is_some() {"biography-work-field"} else {"biography-work-field-alone"}];
        if Some(won)==self.ledgers.most_fights {frames.push("biography-work-field-most");}
        if beside.is_some_and(|(_,together)|together*2>won) {frames.push("biography-work-field-pair");}
        if ledger.fled>won {frames.push("biography-work-field-ran");}
        if ledger.fled==0 {frames.push("biography-work-field-stood");}
        if there==won {frames.push("biography-work-field-kept");} else if there*2<=won {frames.push("biography-work-field-roamed");}
        frames.into_iter().map(|frame|self.chapter(from,to,frame,values.clone(),Theme::Field,i64::from(won))).collect()
    }
    /// The town: where they talked most and with whom most, and what passed with the talk.
    fn town(&self,ledger:&Ledger)->Vec<Candidate> {
        let (Some((place,_)),Some((other,with)),Some((from,to)))=(most(&ledger.talks),most(&ledger.talked_with),ledger.talked.0) else {return Vec::new();};
        let talks=ledger.conversations();
        let (buyer,partner)=(most(&ledger.told_to),most(&ledger.dealt_with));
        let clauses=self.row([self.clause("biography-work-talks",talks,&[]),self.clause("biography-work-told",ledger.told_to.values().sum(),&[("{col}",self.amount(ledger.told_for))]),
            self.clause("biography-work-deals",ledger.dealt_with.values().sum(),&[]),self.clause("biography-work-guides",ledger.guides,&[])].into_iter().flatten());
        let mut values=vec![("{place}",self.place(place)),("{other}",self.player(other)),("{clauses}",clauses)];
        let mut frames=vec!["biography-work-talk"];
        if Some(talks)==self.ledgers.most_conversations {frames.push("biography-work-talk-most");}
        if with*2>talks&&ledger.talked_with.len()>1 {frames.push("biography-work-talk-pair");}
        if ledger.talks.len()==1 {frames.push("biography-work-talk-kept");}
        if let Some((partner,_))=partner {values.push(("{partner}",self.player(partner)));frames.push("biography-work-talk-dealer");}
        if let Some((buyer,_))=buyer {values.push(("{buyer}",self.player(buyer)));frames.push("biography-work-talk-seller");}
        if ledger.guides>0 {frames.push("biography-work-talk-writer");}
        if ledger.fights()==0 {frames.push("biography-work-talk-only");}
        frames.into_iter().map(|frame|self.chapter(from,to,frame,values.clone(),Theme::Town,i64::from(talks))).collect()
    }
    /// The water, for anyone who landed something, and whether it was their trade: a
    /// living from the day they took up a trade that asks for the skill, or what they did
    /// when there was time. A trade weighs what taking it up weighed.
    fn water(&self,player:PlayerId,events:&[(&ChronicleEvent,i64)])->Option<(Candidate,bool)> {
        let person=&self.world.players[player.index()];let angling=&person.larder.angling;
        if angling.caught==0 {return None;}
        let fishing=self.content.runtime.skill(SkillName::Fishing);
        let taken_up=events.iter().find(|(event,_)|self.kind(event)=="career-change"&&event.actors.first()==Some(&player)
            &&usize::try_from(event.value).ok().and_then(|career|self.content.careers.get(career)).is_some_and(|career|fishing.is_some()&&career.slot==fishing));
        // The catch worth most to tell: the rarest kind, then the best landed of it.
        let best=angling.records.iter().max_by_key(|record|(self.content.items[record.fish.index()].rarity,record.grade,std::cmp::Reverse(record.fish)))
            .map(|record|self.template("biography-water-best",&[("{fish}",Told::naming(&self.content.items[record.fish.index()].name,Entity::Kind(record.fish)))]));
        let clauses=self.row([self.clause("biography-water-hours",u32::from(angling.hours),&[]),self.clause("biography-water-caught",u32::from(angling.caught),&[]),best,
            self.clause("biography-water-sold",u32::from(angling.sold),&[("{col}",self.amount(angling.earned))]),self.clause("biography-water-cooks",u32::from(angling.to_cooks),&[]),
            self.clause("biography-water-traded",u32::from(angling.traded.saturating_sub(angling.to_cooks)),&[])].into_iter().flatten());
        let (frame,from,score)=match taken_up {Some((event,score))=>("biography-water-trade",event.time,*score),None=>("biography-water-leisure",SimTime(0),0)};
        Some((self.chapter(from,self.last_day(player),frame,vec![("{clauses}",clauses)],Theme::Trade,score),taken_up.is_some()))
    }
    /// The bench, for someone whose trade is a craft and who finished something at it: how
    /// much, the best of it, who has carried it, and what was made or tempered for others.
    fn bench(&self,player:PlayerId,ledger:&Ledger)->Option<Candidate> {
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
        let clauses=self.row([self.clause("biography-maker-made",count,&[("{grade}",grade.into())]),carried,self.clause("biography-maker-orders",ledger.orders,&[]),self.clause("biography-maker-tempered",ledger.tempered,&[])].into_iter().flatten());
        let until=self.last_day(player);
        Some(self.chapter(person.mind.career_since.min(until),until,"biography-maker",vec![("{career}",Told::naming(&career.name.replace('-'," "),Entity::Career(career.id))),("{clauses}",clauses)],Theme::Trade,i64::from(count)))
    }
    /// Where they slept: a home and who shared it, or the open, or inns. A long rest is
    /// what the world counts, and there may be more than one of those to a day.
    fn lodging(&self,player:PlayerId)->Option<Candidate> {
        let home=&self.world.players[player.index()].home;
        let [rough,bunk,room,own]=home.nights.map(u32::from);
        let nights=rough+bunk+room+own;
        if nights==0 {return None;}
        let paid=|name:&str,col:u32|(col>0).then(||self.template(name,&[("{col}",self.amount(col))]));
        let clauses=self.row([self.clause("biography-home-nights",own,&[]),self.clause("biography-home-bunk-nights",bunk,&[]),self.clause("biography-home-room-nights",room,&[]),self.clause("biography-home-rough-nights",rough,&[]),
            paid("biography-home-rent",home.rent_paid),paid("biography-home-inn-paid",home.inn_paid)].into_iter().flatten());
        let mut values=vec![("{clauses}",clauses)];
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
        Some(self.chapter(SimTime(0),self.last_day(player),frame,values,Theme::Home,i64::from(nights)))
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
        Some(self.chapter(when,when,frame,values,Theme::Living,0))
    }
    /// What they drank over the whole life and what it cost them, for someone who drank at all.
    fn cup(&self,player:PlayerId)->Option<Candidate> {
        let tally=&self.world.players[player.index()].larder.tally;
        if tally.drinks==0 {return None;}
        let mut values=vec![("{times}",self.times(usize::from(tally.drinks))),("{col}",self.amount(tally.spent_drink))];
        let frame=if tally.drunk_days==0 {"biography-cup"} else {values.push(("{drunk}",self.times(usize::from(tally.drunk_days))));"biography-cup-drunk"};
        Some(self.chapter(SimTime(0),self.last_day(player),frame,values,Theme::Cup,i64::from(tally.drinks)))
    }
}

#[cfg(test)]
mod tests {
    use a2_base::ids::{DwellingId,EventId,LocationId,PlayerId};
    use a2_base::SimTime;
    use a2_content::Content;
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
        /// numbered others (`-2`, `-3`), among which the line's own figures and names choose.
        fn told_in(&self,text:&str,template:&str)->bool {
            std::iter::once(template.to_owned()).chain((2..).map(|number|format!("{template}-{number}")).take_while(|name|self.world.telling.template(name).is_some()))
                .any(|name|text.starts_with(self.opens(&name)))
        }
        fn name(&self,player:u32)->&str {crate::history::player_name(&self.world,&self.content,PlayerId(player))}
    }

    #[test]
    fn a_working_life_is_one_line_told_in_the_way_fewest_other_lives_could_be() {
        let mut told=Told::new();
        // Eleven people hunt one ground together and never run. One hunts it alone, runs once, is laid up once and sells twice.
        for day in 1..=6 {told.record(day,"hunt",&[2,3,4,5,6,7,8,9,10,11,12],1,0);}
        for day in 2..=6 {told.record(day,"hunt",&[0],1,0);}
        told.record(7,"flight",&[0],1,0);told.record(8,"convalesced",&[0],0,5);
        told.record(9,"sell",&[0],0,30);told.record(9,"sell",&[0],0,12);
        let own=told.lines(0);
        // Alone is what only this one of them was, so that is how the hunting is said, once, from its first day to its last.
        assert_eq!(own.len(),1,"{own:?}");
        assert!(own[0].text.starts_with(told.opens("biography-work-field-alone")),"{}",own[0].text);
        assert_eq!((own[0].from.day(),own[0].to.day(),own[0].evidence.len()),(2,6,0));
        // What was counted is a row: figures for several, the pack's own words for one, and nothing for what never happened.
        for clause in ["several fights won",told.words("biography-work-fled"),told.words("biography-work-laid-up"),"two loads of loot sold for a few col"] {assert!(own[0].text.contains(clause),"{clause}: {}",own[0].text);}
        assert!(!own[0].text.contains("unmapped"),"{}",own[0].text);
        // Everything true of the eleven is true of all eleven. Each is still told what their days went on, once.
        let common=told.lines(5);
        assert_eq!(common.len(),1,"{common:?}");
        assert!(common[0].text.contains("several fights won")&&common[0].text.contains(told.name(2)),"{}",common[0].text);
        // Eleven who won as many as each other have none of them won more than anyone. Whoever then wins one more has, and is told so.
        assert!(!common[0].text.starts_with(told.opens("biography-work-field-most")),"{}",common[0].text);
        told.record(7,"hunt",&[5],1,0);
        assert!(told.lines(5)[0].text.starts_with(told.opens("biography-work-field-most")),"{:?}",told.lines(5));
        // A living is whichever there was more of. With more talk than fights the talk is the line always told,
        // and the hunting is told beside it because so few others' was like it.
        for other in 20..29 {told.record(10,"conversation",&[5,other],0,0);}
        let talker=told.lines(5);
        assert_eq!(talker.iter().filter(|line|line.text.contains("several conversations")).count(),1,"{talker:?}");
        assert_eq!(talker.len(),2,"{talker:?}");
    }

    #[test]
    fn the_bench_is_a_living_told_with_what_was_made_and_who_carried_it() {
        let mut told=Told::new();
        let smith=told.content.careers.iter().find(|career|career.name=="smith").unwrap().id;
        told.world.players[0].mind.career=Some(smith);told.world.players[0].mind.career_since=SimTime(2*1440);
        // Three pieces, the best of them a grade above plain; one of the world's things is their work and has passed to another.
        told.world.players[0].making.works.made[0]=[0,2,1,0,0];
        told.world.items[0].maker=Some(PlayerId(0));told.world.items[0].owners=vec![PlayerId(0),PlayerId(1)];
        told.record(3,"made-to-order",&[0,1],0,0);
        for other in 10..14 {told.record(4,"conversation",&[0,other],0,0);}
        let lines=told.lines(0);
        let bench=lines.iter().find(|line|line.text.starts_with(told.opens("biography-maker"))).unwrap_or_else(||panic!("{lines:?}"));
        assert_eq!((bench.from.day(),bench.to.day()),(2,30));
        for clause in ["smith","three things made",told.content.grade_word(a2_content::runtime::ScaleName::GearGrade,3),told.name(1),told.words("biography-maker-orders")] {assert!(bench.text.contains(clause),"{clause}: {}",bench.text);}
        // A trade is the living whatever else filled the days: the talk is told beside it, as the rarer thing it is here, and not instead.
        assert!(lines.iter().any(|line|line.text.contains("several conversations")),"{lines:?}");
        // Someone of the same trade who finished nothing has no bench to tell of.
        told.world.players[2].mind.career=Some(smith);told.record(5,"conversation",&[2,3],0,0);
        assert!(told.lines(2).iter().all(|line|!line.text.starts_with(told.opens("biography-maker"))));
    }

    #[test]
    fn where_someone_slept_and_what_they_drank_are_told_of_the_whole_life() {
        let mut told=Told::new();
        // Everyone has one event to their name. Most slept in bunks; one slept in the open, and two share a place.
        for player in 0..40 {told.record(1,"commitment-kept",&[player],0,0);}
        for player in 3..40 {told.world.players[player].home.nights=[1,20,0,0];told.world.players[player].home.inn_paid=200;}
        told.world.players[0].home.nights=[9,1,0,0];told.world.players[0].home.inn_paid=10;
        for tenant in [1,2] {
            told.world.players[tenant].home.dwelling=Some(DwellingId(0));told.world.players[tenant].home.nights=[0,3,0,12];told.world.players[tenant].home.rent_paid=240;
            told.world.dwellings[0].tenants.push(PlayerId(u32::try_from(tenant).unwrap()));
        }
        told.world.players[0].larder.tally.drinks=2;told.world.players[0].larder.tally.spent_drink=24;
        let slept=|lines:&[BiographyLine],frame:&str|lines.iter().find(|line|told.told_in(&line.text,frame)).unwrap_or_else(||panic!("{frame}: {lines:?}")).clone();
        let rough=slept(&told.lines(0),"biography-home-rough");
        assert!(rough.text.contains("slept in the open several times")&&rough.text.contains(told.words("biography-home-bunk-nights"))&&rough.text.contains("a few col"),"{}",rough.text);
        assert_eq!((rough.from,rough.to),(SimTime(0),SimTime(30*1440)));
        let shared=slept(&told.lines(1),"biography-home-shared");
        assert!(shared.text.contains(told.name(2))&&shared.text.contains(&told.content.dwellings[0].name)&&shared.text.contains("slept at home many times")&&shared.text.contains("hundreds of col"),"{}",shared.text);
        // Nearly everyone lived out of inns and kept their word, so one of the two is said of each of them and no more.
        assert_eq!(told.lines(7).len(),1,"{:?}",told.lines(7));
        // Drink is told with how often and what it cost.
        let cup=slept(&told.lines(0),"biography-cup");
        assert!(cup.text.contains("a few col"),"{}",cup.text);
    }
}

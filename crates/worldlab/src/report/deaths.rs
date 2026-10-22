//! A death told once. One card is made of each death from the run's final world and every teller of it (the chapter, the
//! Monument, the records, the death sheet) reads that card, so they say the same things and count the same mourners on every tab.
//! A card is the headline (who fell, to what, where and when, said once), why they were there, how the fight went, what they left,
//! who grieved and what changed. Each part is a line of the telling pack with its people and places as tokens a page turns into links.
use a2_analysis::episodes::Death;
use a2_analysis::history;
use a2_analysis::why::{self,Did};
use a2_base::ids::{EventId,PlayerId};
use a2_content::runtime::ChronicleName;
use crate::storage::SavedRun;
use super::told::{clock,said,say,roster};
use super::works::capital;
use super::{btok,dtok,gtok,mtok,ptok,ltok};

pub(in crate::report) struct DeathCard {
    /// Who fell, to what, where and when, and on what kind of march.
    pub(in crate::report) headline:String,
    /// The events the headline stands on, which a chip hangs from.
    pub(in crate::report) headline_events:Vec<EventId>,
    /// What was believed of the place, where it was wrong.
    pub(in crate::report) why:Option<String>,
    /// The decision of the dead that put them where they died, whose motive digest is the first word on why.
    pub(in crate::report) decision:Option<EventId>,
    pub(in crate::report) how:Option<String>,
    pub(in crate::report) cost:Option<String>,
    pub(in crate::report) cost_events:Vec<EventId>,
    /// The mourners as one count with its roster behind one link, and the one who stood over the dead when one did.
    pub(in crate::report) grief:Option<String>,
    pub(in crate::report) grief_events:Vec<EventId>,
    pub(in crate::report) change:Option<String>,
    pub(in crate::report) change_events:Vec<EventId>,
    /// The mourners in a few words, without a link, for a row that already links the death.
    pub(in crate::report) mourned:Option<String>,
    /// How many mourned them, by the count the record keeps.
    pub(in crate::report) mourners:usize,
    /// Every event of the death's own scene that the card tells.
    pub(in crate::report) told:Vec<EventId>,
}

/// A count of people as a sentence says it: "one person", "49 people".
fn people(count:usize)->String {if count==1 {"one person".to_owned()} else {format!("{} people",a2_base::prose::number_word(count))}}

/// Builds the card of one death.
pub(in crate::report) fn card(saved:&SavedRun,death:&Death)->DeathCard {
    let (world,content)=(&saved.world,&saved.content);
    let telling=&world.telling;
    let none=why::Decisions::new(world.players.len(),&[]);
    let story=why::death_story(world,content,&none,death.dead).expect("a death card is of someone who died");
    let who=ptok(death.dead);
    let place=ltok(death.place);
    let minute_events:Vec<&a2_sim::state::ChronicleEvent>=world.chronicle[world.chronicle.partition_point(|event|event.time<death.at)..].iter().take_while(|event|event.time==death.at).filter(|event|event.location==death.place).collect();
    let named_kind=|event:&&a2_sim::state::ChronicleEvent,kind:ChronicleName|content.runtime.chronicle_name(event.kind)==Some(kind);
    let cleared=minute_events.iter().find(|event|named_kind(event,ChronicleName::BossCleared));
    let turned=minute_events.iter().any(|event|named_kind(event,ChronicleName::BossRetreat));
    let march=match (cleared,turned) {
        (Some(_),_)=>say(telling,"death-march-took",&[]),
        (None,true)=>say(telling,"death-march-turned",&[]),
        (None,false)=>String::new(),
    };
    let clock_and_day=[("{clock}",clock(death.at)),("{day}",death.at.day().to_string())];
    let mut headline_events=vec![death.event];
    headline_events.extend(cleared.map(|event|event.id));
    headline_events.extend(death.spouse.map(|spouse|spouse.wedding));
    let headline=match (story.monster,story.boss,story.of) {
        (Some(monster),_,_)=>{
            let label=content.monsters[monster.index()].name.clone();
            let article=if a2_base::prose::takes_an(&label) {"an"} else {"a"};
            say(telling,"death-headline",&[("{who}",who.clone()),("{killer}",mtok(monster,&format!("{article} {label}"))),("{where}",place.clone()),("{clock}",clock_and_day[0].1.clone()),("{day}",clock_and_day[1].1.clone()),("{march}",march)])
        },
        (None,Some(boss),_)=>say(telling,"death-headline",&[("{who}",who.clone()),("{killer}",btok(boss)),("{where}",place.clone()),("{clock}",clock_and_day[0].1.clone()),("{day}",clock_and_day[1].1.clone()),("{march}",march)]),
        (None,None,Some(cause))=>{
            let told=said(saved,&world.chronicle[cause.index()]);
            // The cause says where it was when it can; the place is said once.
            say(telling,if told.contains(&place) {"death-headline-of"} else {"death-headline-of-in"},&[("{cause}",told.trim_end_matches('.').to_owned()),("{where}",place.clone()),("{clock}",clock_and_day[0].1.clone()),("{day}",clock_and_day[1].1.clone())])
        },
        (None,None,None)=>say(telling,"death-headline-unnamed",&[("{who}",who.clone()),("{where}",place.clone()),("{clock}",clock_and_day[0].1.clone()),("{day}",clock_and_day[1].1.clone())]),
    };
    // Who was left a widow is told with the death, wherever the death is.
    let headline=match death.spouse {
        Some(spouse)=>{
            let since=death.at.day().saturating_sub(spouse.married.day());
            let template=match since {0=>"death-spouse-same-day",1..=30=>"death-spouse-recent",_=>"death-spouse"};
            format!("{headline} {}",say(telling,template,&[("{spouse}",ptok(spouse.who)),("{day}",spouse.married.day().to_string())]))
        },
        None=>headline,
    };

    // Why they were there is the motive of the decision that sent them, told from its digest; the errand alone says again what the headline
    // does. A place misjudged is a reason of its own.
    let decision=story.pursuing.map(|(_,taken)|taken);
    let why=match (story.danger.believed,story.danger.actual) {
        // Having judged the place rightly explains nothing; only a wrong judgement is said.
        (Some(believed),Some(actual)) if believed!=actual=>Some(capital(&say(telling,"death-believed-not",&[("{where}",place.clone()),("{believed}",format!("level {believed}")),("{actual}",format!("level {actual}"))]))),
        _=>None,
    };

    // How the fight went: who went in, what the lord did, who stood to the end.
    let how=if story.fight.is_some()||story.boss.is_some()||!death.surprises.is_empty() {
        let phases=death.surprises.len();
        let ready=death.surprises.iter().all(|id|world.chronicle[id.index()].fact.is_none());
        let mut parts=Vec::new();
        let went=1+story.with.len();
        parts.push(if story.with.is_empty() {say(telling,"death-how-alone",&[("{who}",who.clone())])} else {capital(&say(telling,"death-how-went",&[("{count}",a2_base::prose::number_word(went))]))});
        if phases>0 {
            let times=history::times_word(world,phases);
            parts.push(say(telling,match (phases,ready) {(1,true)=>"death-how-phase-unready",(1,false)=>"death-how-phase",(_,true)=>"death-how-phases-unready",(_,false)=>"death-how-phases"},&[("{times}",times)]));
        }
        let by=|did:Did|story.with.iter().filter(|(_,known)|*known==did).map(|(other,_)|*other).collect::<Vec<_>>();
        for (did,template) in [(Did::Stood,"death-how-stood"),(Did::Fled,"death-how-fled"),(Did::LeftThem,"death-how-left"),(Did::Fell,"death-how-fell")] {
            let others=by(did);
            if !others.is_empty() {parts.push(say(telling,template,&[("{names}",roster(telling,others.len(),|at|ptok(others[at])))]));}
        }
        Some(parts.join(" "))
    } else {None};

    // What the dead left, and who took it: one line for all of it.
    let mut by_heir:Vec<(PlayerId,Vec<a2_base::ids::ItemId>)>=Vec::new();
    for (heir,item,_) in &death.heirs {
        match by_heir.iter_mut().find(|(known,_)|known==heir) {Some((_,items))=>items.push(*item),None=>by_heir.push((*heir,vec![*item]))}
    }
    let mut cost_parts:Vec<String>=by_heir.iter().take(3).map(|(heir,items)|{
        let things:Vec<String>=items.iter().map(|item|gtok(*item)).collect();
        say(telling,"death-cost-heir",&[("{heir}",ptok(*heir)),("{things}",list(telling,&things))])
    }).collect();
    if by_heir.len()>3 {cost_parts.push(say(telling,"death-cost-more",&[("{count}",a2_base::prose::number_word(by_heir.len()-3))]));}
    if let Some((heir,event))=death.home_left_to {
        let dwelling=usize::try_from(world.chronicle[event.index()].value).ok().and_then(|at|content.dwellings.get(at)).map(|home|home.name.clone());
        cost_parts.push(match dwelling {
            Some(home)=>say(telling,"death-cost-home",&[("{who}",who.clone()),("{heir}",ptok(heir)),("{home}",home)]),
            None=>say(telling,"death-cost-home-bare",&[("{who}",who.clone()),("{heir}",ptok(heir))]),
        });
    }
    let cost=(!cost_parts.is_empty()).then(||cost_parts.join(" "));
    let mut cost_events:Vec<EventId>=death.heirs.iter().map(|(_,_,event)|*event).collect();
    cost_events.extend(death.home_left_to.map(|(_,event)|event));

    // Who grieved: one count, a few named, the roster behind one link.
    let count=death.mourners.len();
    let wakes=match death.wakes.len() {0=>String::new(),1=>say(telling,"death-wakes-one",&[]),many=>say(telling,"death-wakes",&[("{count}",a2_base::prose::number_word(many))])};
    let day=death.counted_to.to_string();
    let named:Vec<String>=death.named.iter().map(|id|ptok(*id)).collect();
    let mut grief=match count {
        0=>None,
        1|2|3=>Some(say(telling,"death-grief-few",&[("{names}",list(telling,&death.mourners.iter().map(|id|ptok(*id)).collect::<Vec<_>>())),("{who}",who.clone()),("{day}",day.clone()),("{wakes}",wakes.clone())])),
        _=>Some(match death.spouse.filter(|spouse|death.mourners.contains(&spouse.who)) {
            Some(spouse)=>{
                let others:Vec<String>=death.named.iter().filter(|id|**id!=spouse.who).map(|id|ptok(*id)).collect();
                let values=[("{count}",dtok(death.dead,&people(count))),("{who}",who.clone()),("{day}",day.clone()),("{spouse}",ptok(spouse.who)),("{married}",spouse.married.day().to_string()),("{others}",list(telling,&others)),("{wakes}",wakes)];
                say(telling,if others.is_empty() {"death-grief-widow-alone"} else {"death-grief-widow"},&values)
            },
            None=>say(telling,"death-grief",&[("{count}",dtok(death.dead,&people(count))),("{who}",who.clone()),("{day}",day.clone()),("{named}",list(telling,&named)),("{wakes}",wakes)]),
        }),
    };
    let after=world.chronicle.partition_point(|event|event.time<death.at);
    let until=a2_base::SimTime(death.at.0+a2_base::calibration::storytelling::AFTERMATH_DAYS*a2_base::time::MINUTES_PER_DAY);
    let grief_events:Vec<EventId>=world.chronicle[after..].iter().take_while(|event|event.time<=until).filter(|event|named_kind(event,ChronicleName::Grief)&&event.actors.get(1)==Some(&death.dead)&&death.mourners.contains(&event.actors[0])).map(|event|event.id).collect();
    let wake_events:Vec<EventId>=world.chronicle[after..].iter().take_while(|event|event.time<=until).filter(|event|named_kind(event,ChronicleName::WakeKept)&&event.actors.get(1)==Some(&death.dead)&&death.wakes.contains(&event.actors[0])).map(|event|event.id).collect();
    // The one who stood over the dead is said to have only when they were there within the hour, in the words of their own grief.
    let mut told:Vec<EventId>=vec![death.event];
    if let (Some(text),Some(witness))=(grief.as_mut(),death.witness) {
        if witness.stood_over {
            let stood=world.chronicle[world.chronicle.partition_point(|event|event.time<death.at)..].iter().take_while(|event|event.time.0<=death.at.0+60).find(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Grief)&&event.actors.first()==Some(&witness.who)&&event.actors.get(1)==Some(&death.dead));
            if let Some(event) = stood {text.push(' ');text.push_str(&said(saved,event));}
        }
    }
    told.extend(death.heirs.iter().map(|(_,_,event)|*event));
    told.extend(grief_events.iter().copied());
    told.extend(wake_events);
    // The headline has said the march turned back, or took the floor, so the events that record that are told with it.
    told.extend(minute_events.iter().filter(|event|named_kind(event,ChronicleName::BossRetreat)||named_kind(event,ChronicleName::BossCleared)).map(|event|event.id));
    // Who ran and who was left is what the fight's telling says of them.
    told.extend(minute_events.iter().filter(|event|named_kind(event,ChronicleName::Flight)||named_kind(event,ChronicleName::Abandoned)).map(|event|event.id));
    let mourned=match count {
        0=>None,
        1|2|3=>Some(say(telling,"death-mourned-few",&[("{names}",list(telling,&death.mourners.iter().map(|id|ptok(*id)).collect::<Vec<_>>())),("{day}",death.counted_to.to_string())])),
        _=>Some(say(telling,"death-mourned",&[("{count}",count.to_string()),("{day}",death.counted_to.to_string())])),
    };
    let mut changes=Vec::new();
    let mut change_events=Vec::new();
    for (who,event) in death.took_the_room.iter().take(2) {changes.push(say(telling,"after-room",&[("{who}",ptok(*who))]));change_events.push(*event);}
    for (who,event) in death.changed_course.iter().take(2) {changes.push(say(telling,"after-course",&[("{who}",ptok(*who))]));change_events.push(*event);}
    let change=(!changes.is_empty()).then(||changes.join(" "));
    told.extend(change_events.iter().copied());
    told.sort_unstable();told.dedup();
    DeathCard {headline,headline_events,why,decision,how,cost,cost_events,grief,grief_events,change,change_events,mourned,mourners:count,told}
}

/// Some tokens or names as a list in a sentence: "A", "A and B", "A, B and C".
fn list(telling:&a2_content::telling::TellingPack,items:&[String])->String {super::list_and(telling,items)}

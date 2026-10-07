//! The reader's judgments alongside the delayed names people actually saw.
use std::collections::{BTreeMap,BTreeSet};
use std::fmt::Write;
use minijinja::{context,Value};
use a2_base::fixed::mul_div;
use a2_base::{SimTime,ids::*};
use a2_content::runtime::FactName;
use super::{escape,assets::html,sheets::{Ctx,Ref},works::plural};
pub(super) const TITLE:&str="Fame and karma";
/// How many people a card of the panel ranks.
const RANKED:usize=6;
/// The columns the panel's drawing sorts everyone's karma into, half of them either side of zero.
const BINS:i64=10;

/// A display name for the confidence-weighted fame tally; 1,500 is where a known
/// person's harmful deeds and refusals begin to carry their authored cost.
pub(super) fn fame_level(fame:u32)->&'static str {
    match fame {
        0..=1_499=>"Citizen",
        1_500..=4_999=>"Established",
        5_000..=14_999=>"Distinguished",
        15_000..=49_999=>"Illustrious",
        50_000..=149_999=>"Exalted",
        150_000..=499_999=>"Legendary",
        _=>"Godlike",
    }
}

/// Hidden karma as a bar either side of zero: where it starts, how far it runs, its figure, and
/// the figure against its limit for a reader who points at it.
fn karma_bar(value:i16,limit:i16)->Value {
    let width=if limit>0 {mul_div(i64::from(value).abs(),58,i64::from(limit)).min(58)}else{0};
    context! {signed=>format!("{value:+}"),reveal=>format!("Hidden karma {value:+} of ±{limit}"),positive=>value>=0,start=>if value>=0 {60}else{60-width},width}
}
/// A deed in a few words: the pack's sentence for it without its full stop.
pub(super) fn deed_words(deed:&a2_content::DeedDef)->&str {deed.describe.trim_end_matches('.')}

/// Everyone's hidden karma as columns from the lowest it can be to the highest, each as
/// tall as the people in it.
fn karma_spread(karma:&[i16],limit:i16)->Vec<Value> {
    let limit=i64::from(limit.max(1));
    let mut held=[0usize;BINS as usize];
    for value in karma {held[usize::try_from(mul_div((i64::from(*value)+limit).clamp(0,2*limit-1),BINS,2*limit)).expect("a column is not negative")]+=1;}
    let most=i64::try_from(held.iter().copied().max().unwrap_or(0).max(1)).expect("people fit");
    held.iter().enumerate().map(|(index,count)| {
        let index=i64::try_from(index).expect("columns fit");let people=i64::try_from(*count).expect("people fit");
        let (from,to)=(-limit+index*2*limit/BINS,-limit+(index+1)*2*limit/BINS);
        context! {people,x=>10+index*22,tall=>if people==0 {0} else {mul_div(people,52,most).max(2)},positive=>index>=BINS/2,said=>format!("{} with karma from {from:+} to {to:+}",plural(people,"person","people"))}
    }).collect()
}

/// The panel: who is most famous, how everyone's hidden karma lies, what the Registries
/// last posted and whose names they posted longest.
pub(super) fn section(ctx:&Ctx,anchor:&str)->String {
    let content=&ctx.saved.content;
    if content.deeds.is_empty() {return String::new();}
    let world=&ctx.saved.world;
    let name=|person:PlayerId|html(ctx.mention(Ref::Player(person)));
    let mut famous:Vec<_>=world.players.iter().map(|person|(ctx.renown_index().people[person.id.index()].fame,person.id)).filter(|(fame,_)|*fame>0).collect();
    famous.sort_by_key(|(fame,id)|(std::cmp::Reverse(*fame),*id));
    let limit=content.renown.karma_limit;
    let karma:Vec<i16>=world.players.iter().map(|person|person.renown.karma).collect();
    let mut lowest:Vec<_>=world.players.iter().filter(|person|person.renown.karma<0).map(|person|(person.renown.karma,person.id)).collect();
    lowest.sort();
    // The last posting only, and one list for the towns that posted the same names. Beside
    // each name is how many of the weekly postings, on any board, have carried it.
    let mut registries=Vec::new();
    if let Some(day)=world.registries.iter().filter(|board|!board.names.is_empty()).map(|board|board.day).max() {
        let weeks:BTreeSet<u32>=world.registries.iter().map(|board|board.day).collect();
        let mut posted:BTreeMap<PlayerId,BTreeSet<u32>>=BTreeMap::new();
        for board in &world.registries {for name in &board.names {posted.entry(name.person).or_default().insert(board.day);}}
        let mut lists:Vec<(Vec<(PlayerId,DeedKindId)>,Vec<LocationId>)>=Vec::new();
        for board in world.registries.iter().filter(|board|board.day==day&&!board.names.is_empty()) {
            let names:Vec<_>=board.names.iter().map(|name|(name.person,name.deed)).collect();
            match lists.iter_mut().find(|(known,_)|*known==names) {Some((_,towns))=>towns.push(board.location),None=>lists.push((names,vec![board.location]))}
        }
        for (names,towns) in lists {
            let names:Vec<_>=names.iter().take(RANKED).map(|(person,deed)| {
                // How loudly their name was posted, week by week: nothing in a week it was not.
                let course:Vec<i64>=weeks.iter().map(|week|world.registries.iter().filter(|board|board.day==*week).flat_map(|board|&board.names).filter(|name|name.person==*person).map(|name|i64::from(name.weight)).max().unwrap_or(0)).collect();
                context! {
                    name=>name(*person),deed=>deed_words(&content.deeds[deed.index()]),held=>plural(i64::try_from(posted[person].len()).expect("postings fit"),"week","weeks"),
                    course=>html(super::timeline::spark(&course,&format!("How loudly the Registries posted their name over {} weekly postings",weeks.len()))),
                }
            }).collect();
            registries.push(context! {day,weeks=>weeks.len(),names,towns=>towns.iter().map(|town|html(ctx.mention(Ref::Location(*town)))).collect::<Vec<_>>()});
        }
    }
    ctx.assets.render("renown.html",context! {
        anchor,title=>TITLE,karma_word=>html(ctx.mention_as(super::codex::Word::Karma,"karma")),
        known=>plural(i64::try_from(famous.len()).expect("people fit"),"person","people"),
        // In a later tab a place among the famous says how it moved since the floor before fell.
        famous=>famous.iter().take(RANKED).enumerate().map(|(index,(fame,id))|context! {name=>name(*id),level=>fame_level(*fame),moved=>ctx.before.as_ref().and_then(|before|super::board::moved(before.famous.iter().position(|known|known==id).map(|at|at+1),index+1))}).collect::<Vec<_>>(),
        people=>karma.len(),limit=>limit.max(1),spread=>karma_spread(&karma,limit),
        lowest=>lowest.iter().take(RANKED).map(|(value,id)|context! {name=>name(*id),karma=>karma_bar(*value,limit)}).collect::<Vec<_>>(),
        registries,crime=>html(crime_section(ctx)),
    })
}
/// How loud someone's name has carried, step by step: what the living hold of them after
/// the step, and the deed whose telling raised it. A holder's death lowers it with no deed.
pub(super) struct FameStep {pub time:SimTime,pub fame:u32,pub deed:Option<DeedKindId>,pub change:i64}
/// One judgment of someone's karma by the chronicle, before the day's settling.
pub(super) struct KarmaMove {pub time:SimTime,pub kind:ChronicleKindId,pub amount:i16}
#[derive(Default)]
struct PersonRenown {fame:u32,fame_steps:Vec<FameStep>,karma_moves:Vec<KarmaMove>}
pub(super) struct RenownIndex {people:Vec<PersonRenown>}

/// What each living holder has heard of each person's deeds, replayed from what was learned
/// when: the weight of every account, and its sum for each person as accounts arrive and
/// their holders die. A belief a holder was made to forget leaves no record, so the end of
/// a course can differ from the fame the world reckons now.
struct Replay {fame:Vec<i64>,held:Vec<BTreeMap<a2_sim::state::FactKey,i64>>,steps:Vec<Vec<FameStep>>}
impl Replay {
    fn step(&mut self,time:SimTime,key:a2_sim::state::FactKey,change:i64,deed:Option<DeedKindId>) {
        let subject=key.a as usize;
        self.fame[subject]+=change;
        self.steps[subject].push(FameStep {time,fame:u32::try_from(self.fame[subject]).expect("replayed fame is not negative"),deed,change});
    }
    fn hear(&mut self,time:SimTime,holder:PlayerId,key:a2_sim::state::FactKey,weight:i64) {
        let before=self.held[holder.index()].insert(key,weight).unwrap_or(0);
        if weight!=before {self.step(time,key,weight-before,Some(DeedKindId(u16::try_from(key.b).expect("deed id fits"))));}
    }
    fn bury(&mut self,time:SimTime,holder:PlayerId) {
        for (key,weight) in std::mem::take(&mut self.held[holder.index()]) {if weight>0 {self.step(time,key,-weight,None);}}
    }
}

impl RenownIndex {
    fn new(ctx:&Ctx)->Self {
        let world=&ctx.saved.world;let content=&ctx.saved.content;
        let mut people:Vec<PersonRenown>=(0..world.players.len()).map(|_|PersonRenown::default()).collect();
        let deed_kind=content.runtime.fact(FactName::Deed);
        for holder in world.players.iter().filter(|holder|holder.is_alive()) {
            let mut named=BTreeSet::new();
            for belief in &holder.beliefs {if Some(belief.key.kind)==deed_kind {named.insert(PlayerId(belief.key.a));}}
            // The existing pure reckoning counts every deed belief, including repeated keys.
            for subject in named {
                let weight=world.held_name(holder.id,subject).weight;
                people[subject.index()].fame=people[subject.index()].fame.checked_add(weight).expect("fame fits");
            }
        }
        if let Some(deed_kind)=deed_kind {
            let mut replay=Replay {fame:vec![0;people.len()],held:vec![BTreeMap::new();people.len()],steps:(0..people.len()).map(|_|Vec::new()).collect()};
            let mut deaths:Vec<(SimTime,PlayerId)>=world.players.iter().filter_map(|person|match person.life {a2_sim::state::Life::Dead {at,..}=>Some((at,person.id)),a2_sim::state::Life::Alive=>None}).collect();
            deaths.sort();
            let mut gone=0;
            for record in world.propagation.iter().filter(|record|record.key.kind==deed_kind) {
                // A holder who died before a record was made of the same minute's learning cannot be the learner.
                while gone<deaths.len()&&deaths[gone].0<record.time {replay.bury(deaths[gone].0,deaths[gone].1);gone+=1;}
                let deed=&content.deeds[record.key.b as usize];
                replay.hear(record.time,record.learner,record.key,mul_div(i64::from(deed.weight)*i64::from(record.value.max(0)),i64::from(record.confidence.get()),1000));
            }
            for &(time,holder) in &deaths[gone..] {replay.bury(time,holder);}
            for (person,steps) in people.iter_mut().zip(replay.steps) {person.fame_steps=steps;}
        }
        for event in &world.chronicle {
            let def=&content.chronicle_kinds[event.kind.index()];
            for line in &def.consequences {
                let a2_content::ChronicleConsequence::Karma {role,amount}=line else {continue;};
                let start=usize::from(*role);
                let judged=KarmaMove {time:event.time,kind:event.kind,amount:*amount};
                if matches!(def.schema.roles[start].value_type,a2_content::ChronicleValueType::Group {..}) {
                    if let Some(actors)=event.actors.get(start..) {
                        let unique:BTreeSet<_>=actors.iter().copied().collect();
                        for actor in unique {people[actor.index()].karma_moves.push(KarmaMove {..judged});}
                    }
                } else if let Some(actor)=event.actors.get(start) {people[actor.index()].karma_moves.push(judged);}
            }
        }
        Self {people}
    }
}

impl Ctx<'_> {
    fn renown_index(&self)->&RenownIndex {self.renown.get_or_init(||RenownIndex::new(self))}

    pub(super) fn chance_tip(&self,kind:a2_content::DrawKind,text:String)->String {
        format!("<span title=\"Karma leans these odds by at most {} per thousand\">{text}</span>",self.saved.content.chance_rule(kind).lean)
    }

    /// What the world makes of someone and what the game does, for the head of their sheet:
    /// the level of their fame, and their hidden karma as a bar. Nothing in a pack with no deeds.
    pub(super) fn renown_figures(&self,id:PlayerId)->Option<(&'static str,String)> {
        let content=&self.saved.content;
        if content.deeds.is_empty() {return None;}
        let karma=karma_bar(self.saved.world.players[id.index()].renown.karma,content.renown.karma_limit);
        Some((fame_level(self.renown_index().people[id.index()].fame),self.assets.render("karma-bar.html",context! {karma})))
    }

    /// How loudly someone's name has carried, as the fame of each step and the deed heard at it,
    /// ending on the fame the world reckons now. Nothing in a pack with no deeds.
    pub(super) fn fame_course(&self,id:PlayerId)->&[FameStep] {&self.renown_index().people[id.index()].fame_steps}
    /// The fame the world reckons for someone now.
    pub(super) fn fame_now(&self,id:PlayerId)->u32 {self.renown_index().people[id.index()].fame}
    /// Their hidden karma through the days up to `until`, as the world reckoned it: each judgment
    /// adds to it within the limits, and each new day settles it toward zero.
    pub(super) fn karma_course(&self,id:PlayerId,until:SimTime)->Vec<(SimTime,i16)> {
        let rules=&self.saved.content.renown;let ceiling=i32::from(self.saved.world.players[id.index()].renown.ceiling);
        let (limit,settle)=(i32::from(rules.karma_limit),i32::from(rules.karma_settle));
        let mut karma=0_i32;let mut day=0;let mut points=vec![(SimTime(0),0_i16)];
        let settle_to=|karma:&mut i32,day:&mut u32,points:&mut Vec<(SimTime,i16)>,to:u32| {
            while *day<to {
                // Nothing settles from zero, and nothing at all where the pack settles nothing.
                if *karma==0||settle==0 {*day=to;break;}
                *day+=1;
                *karma=(*karma-karma.signum()*karma.abs().min(settle)).min(ceiling);
                points.push((super::timeline::day_start(*day),i16::try_from(*karma).expect("karma fits")));
            }
        };
        for judged in self.renown_index().people[id.index()].karma_moves.iter().take_while(|judged|judged.time<=until) {
            settle_to(&mut karma,&mut day,&mut points,judged.time.day());
            karma=(karma+i32::from(judged.amount)).clamp(-limit,ceiling);
            points.push((judged.time,i16::try_from(karma).expect("karma fits")));
        }
        settle_to(&mut karma,&mut day,&mut points,until.day());
        points
    }
    /// The judgments of someone's karma that moved it most within `until`: what it was, when, and by how much.
    pub(super) fn karma_judgments(&self,id:PlayerId,until:SimTime)->Vec<&KarmaMove> {
        self.renown_index().people[id.index()].karma_moves.iter().take_while(|judged|judged.time<=until).collect()
    }
}

// These ledgers are a reader projection. A controller never receives them.
fn crime_section(ctx:&Ctx)->String {
    let world=&ctx.saved.world;
    let mut out=String::from("<h3>Crimes and wanted names</h3><p class=\"note\">The reader can see acts that nobody in the world discovered.</p><table><thead><tr><th>Person</th><th>Mark</th><th>Open bounty</th><th>Hidden karma</th></tr></thead><tbody>");
    for person in world.players.iter().filter(|person|person.renown.mark!=a2_protocol::Mark::Clear) {
        let bounty:u64=world.crimes.bounties.iter().filter(|bounty|bounty.target==person.id&&bounty.collected.is_none()).map(|bounty|u64::from(bounty.amount)).sum();
        write!(out,"<tr><td>{}</td><td>{:?}</td><td>{bounty} col</td><td>{}</td></tr>",ctx.mention(Ref::Player(person.id)),person.renown.mark,ctx.assets.render("karma-bar.html",context! {karma=>karma_bar(person.renown.karma,ctx.saved.content.renown.karma_limit)})).expect("string write");
    }
    out.push_str("</tbody></table><details><summary>Every theft</summary><table><thead><tr><th>Day</th><th>Thief</th><th>Victim</th><th>Witnesses</th><th>Disclosure</th></tr></thead><tbody>");
    for crime in &world.crimes.ledger {
        let event=&world.chronicle[crime.event.index()];
        let witnesses=if crime.witnesses.is_empty() {"Unseen".into()} else {crime.witnesses.iter().map(|id|ctx.mention(Ref::Player(*id))).collect::<Vec<_>>().join(", ")};
        let told=world.propagation.iter().filter(|record|Some(record.key.kind)==ctx.saved.content.runtime.fact(FactName::Deed)&&record.key.a==crime.thief.0&&record.time>=event.time&&!matches!(record.source,a2_sim::state::Source::Observed)).count();
        write!(out,"<tr><td>{}</td><td>{}</td><td>{}</td><td>{witnesses}</td><td>{told} later accounts; {} recognitions</td></tr>",event.time.day(),ctx.mention(Ref::Player(crime.thief)),crime.victim.map_or_else(||"Store".into(),|id|ctx.mention(Ref::Player(id))),crime.recognised.len()).expect("string write");
    }
    out.push_str("</tbody></table></details><details><summary>Bribes and accusations</summary><ul>");
    for bribe in &world.crimes.bribes {
        write!(out,"<li>{} paid {} for {}: {}</li>",ctx.mention(Ref::Player(bribe.briber)),ctx.mention(Ref::Player(bribe.taker)),match bribe.purpose {a2_protocol::BribePurpose::Silence {..}=>"silence",a2_protocol::BribePurpose::FalseWitness {..}=>"false testimony",a2_protocol::BribePurpose::Vote {..}=>"a vote",a2_protocol::BribePurpose::BlindEye {..}=>"a blind eye"},if bribe.broken.is_some() {"broken"} else {"kept so far"}).expect("string write");
    }
    for posting in &world.crimes.postings {
        write!(out,"<li>{} posted at {}, weight {}: {}</li>",ctx.mention(Ref::Player(posting.person)),ctx.mention(Ref::Location(posting.location)),posting.weight,if posting.fell.is_some() {"removed"} else {"standing"}).expect("string write");
    }
    out.push_str("</ul></details><details><summary>Duels and killings</summary><table><thead><tr><th>Day</th><th>People</th><th>Terms or situation</th><th>Witnesses</th><th>Deaths</th><th>Fight</th></tr></thead><tbody>");
    let mut killings:BTreeMap<String,u32>=BTreeMap::new();
    for fight in &world.violence.fights {
        let kind=match &fight.kind {
            a2_sim::violence::ViolenceKind::Duel {terms,public,..}=>format!("{:?}, {}",terms,if *public {"public"} else {"private"}),
            a2_sim::violence::ViolenceKind::Attack {situation,..}=>format!("{:?}",situation),
        };
        let deaths=fight.dead.iter().filter(|dead|**dead).count();
        if deaths>0 {*killings.entry(kind.clone()).or_default()+=u32::try_from(deaths).expect("two deaths fit");}
        let kept=if world.fights.iter().any(|kept|kept.id==fight.fight) {ctx.mention(Ref::Fight(fight.fight))}else{"No kept fight".into()};
        write!(out,"<tr><td>{}</td><td>{} and {}</td><td>{}</td><td>{}</td><td>{deaths}</td><td>{}</td></tr>",fight.time.day(),ctx.mention(Ref::Player(fight.pair[0])),ctx.mention(Ref::Player(fight.pair[1])),escape(&kind),fight.witnesses.len(),kept).expect("string write");
    }
    out.push_str("</tbody></table><ul>");
    for (situation,count) in killings {write!(out,"<li>{}: {count} deaths</li>",escape(&situation)).expect("string write");}
    out.push_str("</ul></details>");out
}

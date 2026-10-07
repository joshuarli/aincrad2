//! The reader's judgments alongside the delayed names people actually saw.
use std::collections::{BTreeMap,BTreeSet};
use minijinja::{context,Value};
use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_content::runtime::FactName;
use super::{assets::html,readable,sheets::{Ctx,Ref},works::plural};
pub(super) const TITLE:&str="Fame and karma";
/// How many people a card of the panel ranks, and how many deeds, judgments or fortunes a sheet lists.
const RANKED:usize=6;
/// The columns the panel's drawing sorts everyone's karma into, half of them either side of zero.
const BINS:i64=10;

/// A display name for the confidence-weighted fame tally; 1,500 is where a known
/// person's harmful deeds and refusals begin to carry their authored cost.
fn fame_level(fame:u32)->&'static str {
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

/// Hidden karma as a bar either side of zero: where it starts, how far it runs, and its figure.
fn karma_bar(value:i16,limit:i16)->Value {
    let width=if limit>0 {mul_div(i64::from(value).abs(),58,i64::from(limit)).min(58)}else{0};
    context! {signed=>format!("{value:+}"),positive=>value>=0,start=>if value>=0 {60}else{60-width},width}
}
/// A deed in a few words: the pack's sentence for it without its full stop.
fn deed_words(deed:&a2_content::DeedDef)->&str {deed.describe.trim_end_matches('.')}
/// The tint of something that is to someone's good or ill; nothing for what is neither.
fn valence(amount:i64)->&'static str {match amount.signum() {1=>"good",0=>"",_=>"bad"}}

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
        registries,
    })
}
/// Frozen report tallies. Only living holders contribute to reputation; receipt
/// positions retain record order even when their timestamps are not ascending.
#[derive(Default)]
struct DeedHolders {held:usize,wrong:usize,floors:BTreeSet<u8>}
#[derive(Clone,Copy,Default)]
struct LuckHolders {held:usize,lucky:usize,unlucky:usize}
#[derive(Default)]
struct PersonRenown {fame:u32,deeds:BTreeMap<DeedKindId,DeedHolders>,judged:BTreeMap<(ChronicleKindId,i16),i64>,luck:LuckHolders}
pub(super) struct RenownIndex {people:Vec<PersonRenown>,first:BTreeMap<a2_sim::state::FactKey,usize>}
impl RenownIndex {
    fn new(ctx:&Ctx)->Self {
        let world=&ctx.saved.world;let content=&ctx.saved.content;
        let mut people:Vec<PersonRenown>=(0..world.players.len()).map(|_|PersonRenown::default()).collect();
        let deed_kind=content.runtime.fact(FactName::Deed);let luck_kind=content.runtime.fact(FactName::Luck);
        for holder in world.players.iter().filter(|holder|holder.is_alive()) {
            let floor=content.floors.iter().find(|floor|floor.locations.contains(&holder.body.location)).map(|floor|floor.number);
            let mut deeds=BTreeSet::new();let mut lucky=BTreeSet::new();let mut named=BTreeSet::new();
            for belief in &holder.beliefs {
                if Some(belief.key.kind)==deed_kind {
                    let subject=PlayerId(belief.key.a);named.insert(subject);
                    if !deeds.insert(belief.key) {continue;}
                    let deed=&content.deeds[belief.key.b as usize];
                    let person=&world.players[subject.index()];
                    let actual=u32::try_from(mul_div(i64::from(person.renown.deeds.get(deed.id.index()).copied().unwrap_or(0)),1,i64::from(deed.every))).expect("deed count fits");
                    let held=people[subject.index()].deeds.entry(deed.id).or_default();
                    held.held+=1;held.wrong+=usize::from(u32::try_from(belief.value).ok()!=Some(actual));
                    if let Some(floor)=floor {held.floors.insert(floor);}
                } else if Some(belief.key.kind)==luck_kind&&lucky.insert(belief.key.a) {
                    let luck=&mut people[belief.key.a as usize].luck;
                    luck.held+=1;luck.lucky+=usize::from(belief.value>0);luck.unlucky+=usize::from(belief.value<0);
                }
            }
            // The existing pure reckoning counts every deed belief, including repeated
            // keys; the holder tallies above count the first account of each deed.
            for subject in named {
                let weight=world.held_name(holder.id,subject).weight;
                people[subject.index()].fame=people[subject.index()].fame.checked_add(weight).expect("fame fits");
            }
        }
        let mut first=BTreeMap::new();
        for (index,record) in world.propagation.iter().enumerate().filter(|(_,record)|Some(record.key.kind)==deed_kind) {first.entry(record.key).or_insert(index);}
        for event in &world.chronicle {
            let def=&content.chronicle_kinds[event.kind.index()];
            for line in &def.consequences {
                let a2_content::ChronicleConsequence::Karma {role,amount}=line else {continue;};
                let start=usize::from(*role);
                if matches!(def.schema.roles[start].value_type,a2_content::ChronicleValueType::Group {..}) {
                    if let Some(actors)=event.actors.get(start..) {
                        let unique:BTreeSet<_>=actors.iter().copied().collect();
                        for actor in unique {*people[actor.index()].judged.entry((event.kind,*amount)).or_default()+=1;}
                    }
                } else if let Some(actor)=event.actors.get(start) {*people[actor.index()].judged.entry((event.kind,*amount)).or_default()+=1;}
            }
        }
        Self {people,first}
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
    /// What a person is known for and how truly, then what moved their karma and what it
    /// brought them. Their fame and karma themselves are at the head of their sheet.
    pub(super) fn person_renown(&self,id:PlayerId,title:&str)->String {
        let content=&self.saved.content;
        if content.deeds.is_empty() {return String::new();}
        let world=&self.saved.world;let person=&world.players[id.index()];let Some(kind)=content.runtime.fact(FactName::Deed) else{return String::new();};
        // What they did, how many living people hold an account of it, and how many of those have the count wrong.
        let mut deeds=Vec::new();
        for deed in &content.deeds {
            let held=self.renown_index().people[id.index()].deeds.get(&deed.id);
            let actual=u32::try_from(mul_div(i64::from(person.renown.deeds.get(deed.id.index()).copied().unwrap_or(0)),1,i64::from(deed.every))).expect("deed count fits");
            let count=held.map_or(0,|held|held.held);
            if actual==0&&count==0 {continue;}
            let wrong=held.map_or(0,|held|held.wrong);
            let floors:Vec<_>=held.into_iter().flat_map(|held|held.floors.iter().copied()).collect();
            let key=a2_sim::state::FactKey {kind,a:id.0,b:u32::from(deed.id.0)};
            let first=self.renown_index().first.get(&key).map(|index|&world.propagation[*index]).map(|first|context! {name=>html(self.mention(Ref::Player(first.learner))),day=>first.time.day()});
            deeds.push((deed,actual,count,wrong,floors,first));
        }
        deeds.sort_by_key(|(deed,actual,held,..)|(std::cmp::Reverse(*held),std::cmp::Reverse(*actual),deed.id));
        // Judgments of one kind and size are one line: what it was, how often, and what it came to.
        let mut judgments:Vec<_>=self.renown_index().people[id.index()].judged.iter().map(|(&(kind,amount),&times)|(i64::from(amount)*times,kind,times)).collect();
        judgments.sort_by_key(|(total,kind,_)|(std::cmp::Reverse(total.unsigned_abs()),*kind));
        let mut fortunes:Vec<_>=person.renown.fortunes.iter().flatten().collect();fortunes.sort_by_key(|fortune|fortune.day);
        // What the living make of their luck, as a count each way: an opinion above nothing is lucky.
        let LuckHolders {held:views,lucky,unlucky}=self.renown_index().people[id.index()].luck;
        if deeds.is_empty()&&judgments.is_empty()&&fortunes.is_empty()&&views==0 {return String::new();}
        self.assets.render("renown-of.html",context! {
            title,
            deeds=>deeds.into_iter().map(|(deed,times,held,wrong,floors,first)|context! {lean=>valence(i64::from(deed.regard)),words=>deed_words(deed),times,held,wrong,floors,first}).collect::<Vec<_>>(),
            judgments=>judgments.iter().take(RANKED).map(|(total,kind,times)|context! {kind=>readable(&content.chronicle_kinds[kind.index()].name),times,total=>format!("{total:+}"),lean=>valence(*total)}).collect::<Vec<_>>(),
            smaller=>(judgments.len()>RANKED).then(||plural(i64::try_from(judgments.len()-RANKED).expect("kinds fit"),"kind","kinds")),
            fortunes=>fortunes.iter().map(|fortune|context! {lean=>fortune.lean,day=>fortune.day,words=>content.fortunes[fortune.kind.index()].describe.trim_end_matches('.'),valence=>if fortune.good {"good"} else {"bad"},signed=>format!("{:+}",fortune.lean)}).collect::<Vec<_>>(),
            luck=>(views>0).then(||context! {lucky,unlucky,neither=>views-lucky-unlucky}),
        })
    }
}

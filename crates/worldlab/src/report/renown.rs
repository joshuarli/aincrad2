//! The reader's judgments alongside the delayed names people actually saw.
use std::collections::{BTreeMap,BTreeSet};
use std::fmt::Write;
use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_content::runtime::FactName;
use super::{escape,readable,sheets::{Ctx,Ref},works::plural};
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

fn karma_bar(value:i16,limit:i16)->String {
    let width=if limit>0 {mul_div(i64::from(value).abs(),58,i64::from(limit)).min(58)}else{0};
    let start=if value>=0 {60}else{60-width};
    format!("<span class=\"karma-reading\"><svg viewBox=\"0 0 120 16\" role=\"img\" aria-label=\"Hidden karma: {value:+}, zero at the centre\"><path class=\"karma-rail\" d=\"M2 8H118\"/><rect class=\"karma-fill\" data-positive=\"{}\" x=\"{start}\" y=\"4\" width=\"{width}\" height=\"8\" rx=\"2\"/><path class=\"karma-zero\" d=\"M60 2V14\"/></svg><span>{value:+}</span></span>",value>=0)
}
/// A deed in a few words: the pack's sentence for it without its full stop.
fn deed_words(deed:&a2_content::DeedDef)->String {escape(deed.describe.trim_end_matches('.'))}
/// The tint of something that is to someone's good or ill; nothing for what is neither.
fn valence(amount:i64)->&'static str {match amount.signum() {1=>" data-valence=\"good\"",0=>"",_=>" data-valence=\"bad\""}}

/// Everyone's hidden karma as one drawing: columns from the lowest it can be to the
/// highest, each as tall as the people in it, with zero ruled down the middle.
fn karma_spread(karma:&[i16],limit:i16)->String {
    let limit=i64::from(limit.max(1));
    let mut held=[0usize;BINS as usize];
    for value in karma {held[usize::try_from(mul_div((i64::from(*value)+limit).clamp(0,2*limit-1),BINS,2*limit)).expect("a column is not negative")]+=1;}
    let most=i64::try_from(held.iter().copied().max().unwrap_or(0).max(1)).expect("people fit");
    let mut out=format!("<svg class=\"tl-plot karma-spread\" viewBox=\"0 0 240 84\" role=\"img\" aria-label=\"Hidden karma of {} people, from -{limit} to +{limit}\">",karma.len());
    for (index,count) in held.iter().enumerate() {
        let index=i64::try_from(index).expect("columns fit");let people=i64::try_from(*count).expect("people fit");
        let (from,to)=(-limit+index*2*limit/BINS,-limit+(index+1)*2*limit/BINS);
        let tall=if people==0 {0} else {mul_div(people,52,most).max(2)};
        let x=10+index*22;
        write!(out,"<g><title>{} with karma from {from:+} to {to:+}</title><rect class=\"karma-fill\" data-positive=\"{}\" x=\"{x}\" y=\"{}\" width=\"20\" height=\"{tall}\" rx=\"2\"/>",plural(people,"person","people"),index>=BINS/2,66-tall).expect("string write");
        if people>0 {write!(out,"<text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{people}</text>",x+10,62-tall).expect("string write");}
        out.push_str("</g>");
    }
    write!(out,"<path class=\"tl-rule\" d=\"M10 66.5H230\"/><path class=\"karma-zero\" d=\"M120 4V70\"/><text x=\"10\" y=\"80\">-{limit}</text><text x=\"120\" y=\"80\" text-anchor=\"middle\">0</text><text x=\"230\" y=\"80\" text-anchor=\"end\">+{limit}</text></svg>").expect("string write");
    out
}

/// The panel: who is most famous, how everyone's hidden karma lies, what the Registries
/// last posted and whose names they posted longest.
pub(super) fn section(ctx:&Ctx,anchor:&str)->String {
    let content=&ctx.saved.content;
    if content.deeds.is_empty() {return String::new();}
    let world=&ctx.saved.world;
    // In a later tab a place among the famous says how it moved since the floor before fell.
    let moved=|now:usize,person:PlayerId|ctx.before.as_ref().map_or(String::new(),|before|super::board::moved(before.famous.iter().position(|known|*known==person).map(|at|at+1),now));
    let rank=|rank:usize,person:PlayerId,note:String|format!("<li><span class=\"field-rank\">{}</span><div class=\"field-person\">{}<small>{note}</small></div></li>",rank+1,ctx.mention(Ref::Player(person)));
    let mut out=format!("<section id=\"{anchor}\"><p class=\"label\">What was said of them</p><h2>{TITLE}</h2><p class=\"note\">Fame is what living people believe someone did. Karma is the game's own judgment, which nobody in the world can read. A town's Registry posts the names heard on its floor once a week.</p><div class=\"field-grid\">");
    let mut famous:Vec<_>=world.players.iter().map(|person|(ctx.renown_index().people[person.id.index()].fame,person.id)).filter(|(fame,_)|*fame>0).collect();
    famous.sort_by_key(|(fame,id)|(std::cmp::Reverse(*fame),*id));
    if !famous.is_empty() {
        write!(out,"<article class=\"field\"><h3>Most famous</h3><p class=\"field-by\">By Fame level. {} have a known name.</p><ol>",plural(i64::try_from(famous.len()).expect("people fit"),"person","people")).expect("string write");
        for (index,(fame,id)) in famous.iter().take(RANKED).enumerate() {out.push_str(&rank(index,*id,format!("{}{}",fame_level(*fame),moved(index+1,*id))));}
        out.push_str("</ol></article>");
    }
    let limit=content.renown.karma_limit;
    let karma:Vec<i16>=world.players.iter().map(|person|person.renown.karma).collect();
    write!(out,"<article class=\"field\"><h3>Hidden {}</h3><p class=\"field-by\">Everyone by the judgment they carry, lowest at the left.</p>{}",ctx.mention_as(super::codex::Word::Karma,"karma"),karma_spread(&karma,limit)).expect("string write");
    let mut lowest:Vec<_>=world.players.iter().filter(|person|person.renown.karma<0).map(|person|(person.renown.karma,person.id)).collect();
    lowest.sort();
    if !lowest.is_empty() {
        out.push_str("<ol>");
        for (index,(value,id)) in lowest.iter().take(RANKED).enumerate() {out.push_str(&rank(index,*id,karma_bar(*value,limit)));}
        out.push_str("</ol>");
    }
    out.push_str("</article>");
    // The last posting only, and one list for the towns that posted the same names. Beside
    // each name is how many of the weekly postings, on any board, have carried it.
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
            write!(out,"<article class=\"field\"><h3>On the Registry</h3><p class=\"field-by\">As posted on day {day} in {}, with the weeks each name has been posted, of {}.</p><ol>",towns.iter().map(|town|ctx.mention(Ref::Location(*town))).collect::<Vec<_>>().join(", "),weeks.len()).expect("string write");
            for (index,(person,deed)) in names.iter().take(RANKED).enumerate() {
                // How loudly their name was posted, week by week: nothing in a week it was not.
                let course:Vec<i64>=weeks.iter().map(|week|world.registries.iter().filter(|board|board.day==*week).flat_map(|board|&board.names).filter(|name|name.person==*person).map(|name|i64::from(name.weight)).max().unwrap_or(0)).collect();
                let held=plural(i64::try_from(posted[person].len()).expect("postings fit"),"week","weeks");
                out.push_str(&rank(index,*person,format!("{}{} · {held}",super::timeline::spark(&course,&format!("How loudly the Registries posted their name over {} weekly postings",weeks.len())),deed_words(&content.deeds[deed.index()]))));
            }
            out.push_str("</ol></article>");
        }
    }
    out.push_str("</div>");
    out.push_str(&crime_section(ctx));
    out.push_str("</section>");out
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

    /// A person's name in the world beside the game's judgment of them: what they are
    /// known for and how truly, then what moved their karma and what it brought them.
    pub(super) fn person_renown(&self,id:PlayerId,title:&str)->String {
        let content=&self.saved.content;
        if content.deeds.is_empty() {return String::new();}
        let world=&self.saved.world;let person=&world.players[id.index()];let Some(kind)=content.runtime.fact(FactName::Deed) else{return String::new();};
        let mut out=format!("<h3>{title}</h3><dl class=\"facts\"><div><dt>Fame level</dt><dd>{}</dd></div><div><dt>Hidden karma</dt><dd>{}</dd></div></dl><p class=\"note\">Nobody in the world can read this judgment.</p>",fame_level(self.renown_index().people[id.index()].fame),karma_bar(person.renown.karma,content.renown.karma_limit));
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
            let first=self.renown_index().first.get(&key).map(|index|&world.propagation[*index]).map(|first|format!("{} <small>day {}</small>",self.mention(Ref::Player(first.learner)),first.time.day()));
            deeds.push((deed,actual,count,wrong,floors,first));
        }
        deeds.sort_by_key(|(deed,actual,held,..)|(std::cmp::Reverse(*held),std::cmp::Reverse(*actual),deed.id));
        if !deeds.is_empty() {
            out.push_str("<table class=\"history-table deeds\"><thead><tr><th>Known for</th><th class=\"number\">Times</th><th class=\"number\">Believed by</th><th>First held by</th></tr></thead><tbody>");
            for (deed,actual,held,wrong,floors,first) in deeds {
                // Where those who hold it stand is worth saying once a name has carried past one floor.
                let reach=if floors.len()>1 {format!(" <small>floors {}</small>",floors.iter().map(u8::to_string).collect::<Vec<_>>().join(", "))} else {String::new()};
                let mistaken=if wrong>0 {format!(" <small data-valence=\"bad\">{wrong} wrongly</small>")} else {String::new()};
                write!(out,"<tr><td{}>{}</td><td class=\"number\">{actual}</td><td class=\"number\">{held}{mistaken}{reach}</td><td>{}</td></tr>",valence(i64::from(deed.regard)),deed_words(deed),first.unwrap_or_default()).expect("string write");
            }
            out.push_str("</tbody></table>");
        }
        // Judgments of one kind and size are one line: what it was, how often, and what it came to.
        let mut judgments:Vec<_>=self.renown_index().people[id.index()].judged.iter().map(|(&(kind,amount),&times)|(i64::from(amount)*times,kind,times)).collect();
        judgments.sort_by_key(|(total,kind,_)|(std::cmp::Reverse(total.unsigned_abs()),*kind));
        if !judgments.is_empty() {
            out.push_str("<h4>Karma changes</h4><ul class=\"ledger\">");
            for (total,kind,times) in judgments.iter().take(RANKED) {write!(out,"<li><span>{}{}</span><b{}>{total:+}</b></li>",escape(&readable(&content.chronicle_kinds[kind.index()].name)),if *times>1 {format!(" <small>×{times}</small>")} else {String::new()},valence(*total)).expect("string write");}
            out.push_str("</ul>");
            if judgments.len()>RANKED {write!(out,"<p class=\"note\">and {} smaller.</p>",plural(i64::try_from(judgments.len()-RANKED).expect("kinds fit"),"kind","kinds")).expect("string write");}
        }
        let mut fortunes:Vec<_>=person.renown.fortunes.iter().flatten().collect();fortunes.sort_by_key(|fortune|fortune.day);
        if !fortunes.is_empty() {
            out.push_str("<h4>Fortunes</h4><ul class=\"ledger\">");
            for fortune in fortunes {write!(out,"<li title=\"Karma leaned this by {} per thousand\"><span><small>Day {}</small> {}</span><b{}>{:+}</b></li>",fortune.lean,fortune.day,escape(content.fortunes[fortune.kind.index()].describe.trim_end_matches('.')),valence(if fortune.good {1} else {-1}),fortune.lean).expect("string write");}
            out.push_str("</ul>");
        }
        // What the living make of their luck, as a count each way: an opinion above nothing is lucky.
        let LuckHolders {held:views,lucky,unlucky}=self.renown_index().people[id.index()].luck;
        if views>0 {
            write!(out,"<h4>Reputed luck</h4><p class=\"luck-views\"><span data-valence=\"good\">{lucky} think them lucky</span> · <span data-valence=\"bad\">{unlucky} unlucky</span>{}</p>",if views>lucky+unlucky {format!(" · {} neither",views-lucky-unlucky)} else {String::new()}).expect("string write");
        }
        out
    }
}

// These ledgers are a reader projection. A controller never receives them.
fn crime_section(ctx:&Ctx)->String {
    let world=&ctx.saved.world;
    let mut out=String::from("<h3>Crimes and wanted names</h3><p class=\"note\">The reader can see acts that nobody in the world discovered.</p><table><thead><tr><th>Person</th><th>Mark</th><th>Open bounty</th><th>Hidden karma</th></tr></thead><tbody>");
    for person in world.players.iter().filter(|person|person.renown.mark!=a2_protocol::Mark::Clear) {
        let bounty:u64=world.crimes.bounties.iter().filter(|bounty|bounty.target==person.id&&bounty.collected.is_none()).map(|bounty|u64::from(bounty.amount)).sum();
        write!(out,"<tr><td>{}</td><td>{:?}</td><td>{bounty} col</td><td>{}</td></tr>",ctx.mention(Ref::Player(person.id)),person.renown.mark,karma_bar(person.renown.karma,ctx.saved.content.renown.karma_limit)).expect("string write");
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

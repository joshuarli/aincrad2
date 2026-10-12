//! The reader's judgments alongside the delayed names people actually saw.
use std::collections::{BTreeMap,BTreeSet};
use minijinja::{context,Value};
use a2_base::fixed::mul_div;
use a2_base::{SimTime,ids::*};
use a2_content::runtime::FactName;
use super::{assets::html,sheets::{Ctx,Ref},works::plural};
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
pub(super) fn karma_bar(value:i16,limit:i16)->Value {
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
pub(super) fn section(ctx:&Ctx,anchor:&str,scope:super::Scope)->String {
    let content=&ctx.saved.content;
    if content.deeds.is_empty() {return String::new();}
    let world=&ctx.saved.world;
    let name=|person:PlayerId|html(ctx.mention(Ref::Player(person)));
    let mut famous:Vec<_>=world.players.iter().map(|person|(ctx.fame_now(person.id),person.id)).filter(|(fame,_)|*fame>0).collect();
    famous.sort_by_key(|(fame,id)|(std::cmp::Reverse(*fame),*id));
    let limit=content.renown.karma_limit;
    let karma:Vec<i16>=world.players.iter().map(|person|person.renown.karma).collect();
    let mut lowest:Vec<_>=world.players.iter().filter(|person|person.renown.karma<0).map(|person|(person.renown.karma,person.id)).collect();
    lowest.sort();
    // The last posting only, and one list for the towns that posted the same names. Beside
    // each name is how many of the weekly postings, on any board, have carried it.
    // Only the postings of the floor's own towns, in the stretch told.
    let boards:Vec<_>=world.registries.iter().filter(|board|scope.holds(board.location)&&scope.tells(SimTime(board.day*a2_base::time::MINUTES_PER_DAY))).collect();
    let mut registries=Vec::new();
    if let Some(day)=boards.iter().filter(|board|!board.names.is_empty()).map(|board|board.day).max() {
        let weeks:BTreeSet<u32>=boards.iter().map(|board|board.day).collect();
        let mut posted:BTreeMap<PlayerId,BTreeSet<u32>>=BTreeMap::new();
        for board in &boards {for name in &board.names {posted.entry(name.person).or_default().insert(board.day);}}
        let mut lists:Vec<(Vec<(PlayerId,DeedKindId)>,Vec<LocationId>)>=Vec::new();
        for board in boards.iter().filter(|board|board.day==day&&!board.names.is_empty()) {
            let names:Vec<_>=board.names.iter().map(|name|(name.person,name.deed)).collect();
            match lists.iter_mut().find(|(known,_)|*known==names) {Some((_,towns))=>towns.push(board.location),None=>lists.push((names,vec![board.location]))}
        }
        for (names,towns) in lists {
            let names:Vec<_>=names.iter().take(RANKED).map(|(person,deed)| {
                // How loudly their name was posted, week by week: nothing in a week it was not.
                let course:Vec<i64>=weeks.iter().map(|week|boards.iter().filter(|board|board.day==*week).flat_map(|board|&board.names).filter(|name|name.person==*person).map(|name|i64::from(name.weight)).max().unwrap_or(0)).collect();
                context! {
                    name=>name(*person),deed=>deed_words(&content.deeds[deed.index()]),held=>plural(i64::try_from(posted[person].len()).expect("postings fit"),"week","weeks"),
                    course=>html(super::timeline::spark(ctx.assets,&course,&super::told::say_counted(&ctx.saved.world.telling,"renown-postings-said",u64::try_from(weeks.len()).expect("weeks fit"),&[]))),
                }
            }).collect();
            registries.push(context! {day,weeks=>weeks.len(),names,towns=>towns.iter().map(|town|html(ctx.mention(Ref::Location(*town)))).collect::<Vec<_>>()});
        }
    }
    ctx.assets.render("renown.html",context! {
        anchor,title=>TITLE,karma_word=>html(ctx.mention_as(super::codex::Word::Karma,"karma")),
        known=>plural(i64::try_from(famous.len()).expect("people fit"),"person","people"),
        // In a later tab a place among the famous says how it moved since the floor before fell.
        famous=>famous.iter().take(RANKED).enumerate().map(|(index,(fame,id))|context! {name=>name(*id),level=>super::grouped(u64::from(*fame)),moved=>ctx.before.as_ref().and_then(|before|super::board::moved(before.famous.iter().position(|known|known==id).map(|at|at+1),index+1))}).collect::<Vec<_>>(),
        people=>karma.len(),limit=>limit.max(1),spread=>karma_spread(&karma,limit),
        lowest=>lowest.iter().take(RANKED).map(|(value,id)|context! {name=>name(*id),karma=>karma_bar(*value,limit)}).collect::<Vec<_>>(),
        registries,crime=>html(super::crime::section(ctx,scope)),
    })
}
/// One judgment of someone's karma by the chronicle, before the day's settling.
pub(super) struct KarmaMove {pub time:SimTime,pub event:EventId,pub kind:ChronicleKindId,pub amount:i16}
#[derive(Default)]
/// `deed_events` are the chronicle events that made someone the subject of a deed, in order.
struct PersonRenown {karma_moves:Vec<KarmaMove>,heard_deeds:BTreeMap<u32,(i64,DeedKindId)>,deed_events:Vec<(SimTime,DeedKindId,EventId)>}
pub(super) struct RenownIndex {people:Vec<PersonRenown>,
    /// Each person's place among everyone by fame, the first being 1; people with equal fame stand in ascending ID order.
    fame_place:Vec<usize>}

impl RenownIndex {
    fn new(ctx:&Ctx)->Self {
        let world=&ctx.saved.world;let content=&ctx.saved.content;
        let mut people:Vec<PersonRenown>=(0..world.players.len()).map(|_|PersonRenown::default()).collect();
        // A daily dot can say which deed's strongest reported account was heard that
        // day. This is context from retained receipts, never an estimate of the fame rise.
        let deed_kind=content.runtime.fact(FactName::Deed);
        for record in world.propagation.iter().filter(|record|Some(record.key().kind)==deed_kind&&record.value>0) {
            let deed=&content.deeds[record.key().b as usize];
            let weight=mul_div(i64::from(deed.weight)*i64::from(record.value),i64::from(record.confidence.get()),1000);
            if weight==0 {continue;}
            let heard=&mut people[record.key().a as usize].heard_deeds;
            let candidate=(weight,deed.id);
            match heard.entry(record.time.day()) {
                std::collections::btree_map::Entry::Vacant(entry)=>{entry.insert(candidate);},
                std::collections::btree_map::Entry::Occupied(mut entry)=>{
                    let held=*entry.get();
                    // Equal account weights choose ascending deed ID, regardless of receipt order.
                    if weight>held.0||weight==held.0&&deed.id<held.1 {entry.insert(candidate);}
                },
            }
        }
        let mut broken_receipts:BTreeMap<(CommitmentId,PlayerId),usize>=BTreeMap::new();
        for event in &world.chronicle {
            let def=&content.chronicle_kinds[event.kind.index()];
            // Canonical obligation recording withholds moral judgment for physical failure.
            // Read the persisted terminal obligation, rather than treating every broken
            // commitment receipt as a dishonest act.
            let physical_failure=def.name=="commitment-broken"&&event.commitment.zip(event.actors.first().copied())
                .and_then(|(id,who)| {
                    let seen=broken_receipts.entry((id,who)).or_default();
                    // Existing proposal duties terminate in authored obligation order.
                    let obligation=world.standing.commitments.get(id.index())?.obligations.iter()
                        .filter(|obligation|obligation.who==who&&matches!(obligation.status,a2_sim::state::OStatus::Broken(_))).nth(*seen);
                    *seen+=1;
                    obligation
                })
                .is_some_and(|obligation|matches!(obligation.status,a2_sim::state::OStatus::Broken(a2_sim::state::BreakReason::GoodsUnavailable|a2_sim::state::BreakReason::InsufficientCol)));
            for line in &def.consequences {
                if physical_failure&&matches!(line,a2_content::ChronicleConsequence::Karma {..}|a2_content::ChronicleConsequence::Deed {..}) {continue;}
                if let a2_content::ChronicleConsequence::Deed {role,kind}=line&&let Some(subject)=event.actors.get(usize::from(*role)) {people[subject.index()].deed_events.push((event.time,*kind,event.id));}
                let a2_content::ChronicleConsequence::Karma {role,amount}=line else {continue;};
                let start=usize::from(*role);
                let judged=KarmaMove {time:event.time,event:event.id,kind:event.kind,amount:*amount};
                if matches!(def.schema.roles[start].value_type,a2_content::ChronicleValueType::Group {..}) {
                    if let Some(actors)=event.actors.get(start..) {
                        let unique:BTreeSet<_>=actors.iter().copied().collect();
                        for actor in unique {people[actor.index()].karma_moves.push(KarmaMove {..judged});}
                    }
                } else if let Some(actor)=event.actors.get(start) {people[actor.index()].karma_moves.push(judged);}
            }
        }
        let mut order:Vec<PlayerId>=world.players.iter().map(|person|person.id).collect();
        order.sort_by_key(|id|(std::cmp::Reverse(ctx.fame_now(*id)),*id));
        let mut fame_place=vec![0;world.players.len()];
        for (at,id) in order.into_iter().enumerate() {fame_place[id.index()]=at+1;}
        Self {people,fame_place}
    }
}

impl Ctx<'_> {
    fn renown_index(&self)->&RenownIndex {self.renown.get_or_init(||RenownIndex::new(self))}

    pub(super) fn chance_tip(&self,kind:a2_content::DrawKind,text:String)->String {
        self.aside(format!("Karma leans these odds by at most {} per thousand",self.saved.content.chance_rule(kind).lean),text)
    }

    /// What the world makes of someone, for the head of their sheet: their fame as a figure and their place among everyone. The
    /// level's word is the same for most of a world, so it distinguishes nobody and is left to the drawing's tooltip.
    /// Nothing in a pack with no deeds.
    pub(super) fn fame_figure(&self,id:PlayerId)->Option<String> {
        if self.saved.content.deeds.is_empty() {return None;}
        Some(format!("{} · #{} of {}",super::grouped(u64::from(self.fame_now(id))),self.renown_index().fame_place[id.index()],self.saved.world.players.len()))
    }
    /// Their hidden karma as a bar, where it tells them from others. Karma held at the limit either way is held by many and the
    /// course of it is drawn on their lifeline, so the bar is left off.
    pub(super) fn karma_figure(&self,id:PlayerId)->Option<String> {
        let content=&self.saved.content;
        if content.deeds.is_empty() {return None;}
        let player=&self.saved.world.players[id.index()];
        // Karma goes on settling toward zero in a dead person's record. Their sheet states what it was when they died,
        // which is the figure their lifeline ends on.
        let karma=match player.life {
            a2_sim::state::Life::Dead {at,..}=>self.karma_course(id,at).last().expect("a start").1,
            a2_sim::state::Life::Alive=>player.renown.karma,
        };
        if karma.unsigned_abs()>=content.renown.karma_limit.unsigned_abs() {return None;}
        Some(self.assets.render("karma-bar.html",context! {karma=>karma_bar(karma,content.renown.karma_limit)}))
    }

    /// The authoritative daily tally of living holders' beliefs, including forgotten
    /// accounts and confidence decay. The last recorded day is the current minute.
    pub(super) fn fame_course(&self,id:PlayerId)->&[a2_sim::state::FameDay] {self.saved.world.fame_series(id)}
    /// The latest authoritative fame sample, shared by the drawing, figures and ranking.
    pub(super) fn fame_now(&self,id:PlayerId)->u32 {self.fame_course(id).last().expect("every person has an initial fame sample").fame}
    /// Optional context for a daily rise: the strongest positive account heard that
    /// day, with equal weights resolved by ascending deed ID. It supplies no fame value.
    pub(super) fn fame_deed_on_day(&self,id:PlayerId,day:u32)->Option<DeedKindId> {self.renown_index().people[id.index()].heard_deeds.get(&day).map(|(_,deed)|*deed)}
    /// The event that made someone the subject of the deed their fame was raised by on a day: the
    /// latest of that deed's events by the end of the day. Nothing where the deed's account
    /// reached them from an event the chronicle does not hold.
    pub(super) fn fame_deed_event(&self,id:PlayerId,day:u32)->Option<EventId> {
        let person=&self.renown_index().people[id.index()];
        let (_,deed)=person.heard_deeds.get(&day)?;
        person.deed_events.iter().rev().find(|(time,kind,_)|kind==deed&&time.day()<=day).map(|(_,_,event)|*event)
    }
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

/// The days of a fame series up to and including the one `end` falls in.
pub(super) fn fame_until(series:&[a2_sim::state::FameDay],end:SimTime)->&[a2_sim::state::FameDay] {
    &series[..series.partition_point(|sample|sample.day<=end.day())]
}

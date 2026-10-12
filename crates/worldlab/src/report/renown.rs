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
    /// Each person's karma as the world reckoned it, day by day from the first to the last of the run.
    karma:Vec<KarmaLedger>,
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
        let karma=karma_ledgers(ctx,&people);
        Self {people,karma,fame_place}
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
            a2_sim::state::Life::Dead {at,..}=>{
                if !self.karma_course_exact(id,at) {return None;}
                self.karma_course(id,at).last().expect("a start").1
            },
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
    /// Their hidden karma through the days up to `until`, as the world reckoned it: each judgment, killing and
    /// righteous duel moves it within the limits, and each new day settles it toward zero.
    pub(super) fn karma_course(&self,id:PlayerId,until:SimTime)->Vec<(SimTime,i16)> {
        let points=&self.renown_index().karma[id.index()].points;
        points[..points.partition_point(|(time,_)|*time<=until)].to_vec()
    }
    /// Whether their karma course through `until` is the world's own: false where it rests on a killing's witnesses or
    /// a mark's clearing that the saved run does not keep, and a sheet should then draw no figure for it.
    pub(super) fn karma_course_exact(&self,id:PlayerId,until:SimTime)->bool {
        self.renown_index().karma[id.index()].inexact_from.is_none_or(|from|from>until)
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

/// One person's karma through the run: a point wherever it changed, as the world reckoned it.
struct KarmaLedger {points:Vec<(SimTime,i16)>,
    /// The first moment the course rests on something the saved run does not hold, so that it may differ from the
    /// world's from there on.
    inexact_from:Option<SimTime>}

/// What the chronicle and the saved fights say happened to karma, in the order the world did it.
enum KarmaOp {
    Judged {person:PlayerId,time:SimTime,amount:i16},
    Marked {person:PlayerId,red:bool},
    Penance {person:PlayerId},
    /// A fallen posting clears the mark only if no blow of theirs stood against it, which the chronicle does not say.
    PostingFell {person:PlayerId},
    /// The winner of a duel is credited with righteousness if the loser stood marked or beneath the kill ceiling,
    /// and pays the killing cost if the loser died of it.
    DuelWon {winner:PlayerId,loser:PlayerId,time:SimTime,killed:Option<Unseen>},
    Killed {killer:PlayerId,time:SimTime,unseen:Unseen},
    /// A duel's loser who died of the winner's wound some time after, costed at the death.
    DuelDied {killer:PlayerId,victim:PlayerId,time:SimTime,unseen:Unseen},
}
/// Whether nobody but the two of them saw a killing.
#[derive(Clone,Copy)]
enum Unseen {Yes,No,Unsaid}

#[derive(Clone,Copy,PartialEq)]
enum MarkHeld {Clear,Orange,OrangeMaybeCleared,Red}

struct Walk {karma:i32,ceiling:i32,day:u32,mark:MarkHeld,points:Vec<(SimTime,i16)>,inexact_from:Option<SimTime>}

/// Replays the world's karma for everyone at once: a duel's righteousness depends on the loser's karma and mark at
/// that moment, so no one's course can be read alone.
fn karma_ledgers(ctx:&Ctx,people:&[PersonRenown])->Vec<KarmaLedger> {
    let (world,content)=(&ctx.saved.world,&ctx.saved.content);
    let kind=|name:&str|content.chronicle_kinds.iter().position(|def|def.name==name).map(|at|ChronicleKindId(u16::try_from(at).expect("kinds fit")));
    let (killed_player,duel,death,marked,penance,fell)=(kind("killed-player"),kind("duel"),kind("death"),kind("marked"),kind("penance-done"),kind("posting-fell"));
    let player_cause_base=content.monsters.len()+content.bosses.len()+4;
    let (bled_out,infected,fought)=(kind("bled-out"),kind("died-of-infection"),kind("fight-fought"));
    // A killing nobody but the two of them saw: of those who watched the first blow, only the killer and the victim were
    // among those about when the victim died. A death some time after the blow has its own company, which the chronicle
    // keeps as the people of the fight it came in or the count of those by a bleeding death.
    let unseen_at=|origin:&a2_sim::violence::ViolenceRecord,pair:[PlayerId;2],death:Option<EventId>|->Unseen {
        let bystanders=||origin.witnesses.iter().copied().filter(|witness|!pair.contains(witness));
        if bystanders().next().is_none() {return Unseen::Yes;}
        let Some(death)=death else {return Unseen::No;};
        let death=&world.chronicle[death.index()];
        let mut about:Option<Vec<PlayerId>>=None;
        for cited in death.reasons.iter().filter_map(|reason|match &reason.reference {a2_protocol::ReasonRef::Event(id)=>Some(&world.chronicle[id.index()]),_=>None}) {
            if Some(cited.kind)==bled_out||Some(cited.kind)==infected {if cited.value==0 {about=Some(Vec::new());}}
            else if Some(cited.kind)==fought&&death.actors.first().is_some_and(|victim|cited.actors.contains(victim)) {
                // Two people's fight keeps its onlookers in its own record, written once the fight is over.
                let record=world.violence.fights.iter().find(|fight|fight.time==death.time&&fight.event>death.id&&death.actors.first().is_some_and(|victim|fight.pair.contains(victim)));
                about=Some(record.map_or_else(||cited.actors.clone(),|fight|fight.witnesses.clone()));
            }
        }
        match about {Some(about) if bystanders().all(|witness|!about.contains(&witness))=>Unseen::Yes,Some(_)=>Unseen::No,None=>Unseen::Unsaid}
    };
    let fight_of=|event:EventId|world.violence.fights.iter().find(|fight|fight.event==event);
    let mut ops:Vec<(EventId,KarmaOp)>=Vec::new();
    for (person,state) in people.iter().enumerate() {
        for judged in &state.karma_moves {ops.push((judged.event,KarmaOp::Judged {person:PlayerId(u32::try_from(person).expect("people fit")),time:judged.time,amount:judged.amount}));}
    }
    // A death by a player's hand is costed at the killing event when the chronicle holds one, at the duel when the
    // loser fell in it, and otherwise at the death itself.
    let mut costed:BTreeSet<PlayerId>=BTreeSet::new();
    for event in &world.chronicle {
        let at=Some(event.kind);
        if at==marked {if let Some(&person)=event.actors.first() {ops.push((event.id,KarmaOp::Marked {person,red:event.value==2}));}}
        else if at==penance {if let Some(&person)=event.actors.first() {ops.push((event.id,KarmaOp::Penance {person}));}}
        else if at==fell {if let Some(&person)=event.actors.first() {ops.push((event.id,KarmaOp::PostingFell {person}));}}
        else if at==killed_player&&let [killer,victim,..]=event.actors[..] {
            let death_event=match world.players[victim.index()].life {a2_sim::state::Life::Dead {event,..}=>Some(event),_=>None};
            let cited:Vec<EventId>=event.reasons.iter().filter_map(|reason|match &reason.reference {a2_protocol::ReasonRef::Event(id)=>Some(*id),_=>None}).collect();
            let delayed=death_event.is_some_and(|death|cited.contains(&death));
            let origin=cited.iter().find_map(|id|fight_of(*id).filter(|fight|fight.pair.contains(&killer)&&fight.pair.contains(&victim)));
            let unseen=origin.map_or(Unseen::Unsaid,|fight|unseen_at(fight,[killer,victim],death_event.filter(|_|delayed)));
            if delayed {costed.insert(victim);}
            ops.push((event.id,KarmaOp::Killed {killer,time:event.time,unseen}));
        } else if at==duel&&let Some(fight)=fight_of(event.id)&&let Some(winner)=fight.winner {
            let loser=fight.pair.iter().copied().find(|person|*person!=winner).expect("a duel has a loser");
            let slot=usize::from(loser!=fight.pair[0]);
            let direct=fight.dead[slot]&&fight.killers[slot]==Some(winner);
            let unseen=unseen_at(fight,fight.pair,None);
            if direct {costed.insert(loser);}
            ops.push((event.id,KarmaOp::DuelWon {winner,loser,time:event.time,killed:direct.then_some(unseen)}));
        }
    }
    // A player killed some time after the blow: by a monster, or by a wound bled out. A duel's wound has no killing
    // event of its own, so its cost is found at the death, which names the winner whose wound it was.
    for event in &world.chronicle {
        if Some(event.kind)!=death {continue;}
        let Some(&victim)=event.actors.first() else {continue;};
        if costed.contains(&victim) {continue;}
        let player_cause=usize::try_from(event.value).ok().and_then(|raw|raw.checked_sub(player_cause_base));
        let last_fight=world.violence.fights.iter().rev().find(|fight|fight.time<=event.time&&fight.pair.contains(&victim));
        let Some(fight)=last_fight else {continue;};
        let a2_sim::violence::ViolenceKind::Duel {..}=fight.kind else {continue;};
        let Some(winner)=fight.winner.filter(|winner|*winner!=victim) else {continue;};
        if player_cause==Some(winner.index()) {
            ops.push((event.id,KarmaOp::DuelDied {killer:winner,victim,time:event.time,unseen:unseen_at(fight,fight.pair,Some(event.id))}));
        }
    }
    ops.sort_by_key(|(event,_)|*event);
    let rules=&content.renown;let violence=&content.violence;
    let (limit,settle)=(i32::from(rules.karma_limit),i32::from(rules.karma_settle));
    let mut walks:Vec<Walk>=(0..world.players.len()).map(|_|Walk {karma:0,ceiling:limit,day:0,mark:MarkHeld::Clear,points:vec![(SimTime(0),0)],inexact_from:None}).collect();
    let settle_to=|walk:&mut Walk,to:u32| {
        while walk.day<to {
            if walk.karma==0||settle==0 {walk.day=to;break;}
            walk.day+=1;
            walk.karma=(walk.karma-walk.karma.signum()*walk.karma.abs().min(settle)).min(walk.ceiling);
            walk.points.push((super::timeline::day_start(walk.day),i16::try_from(walk.karma).expect("karma fits")));
        }
    };
    let righteous_of=|walks:&mut Vec<Walk>,person:PlayerId,time:SimTime,settle_to:&dyn Fn(&mut Walk,u32)|->Option<bool> {
        settle_to(&mut walks[person.index()],time.day());
        let held=&walks[person.index()];
        let beneath=held.karma<i32::from(violence.kill_ceiling);
        match held.mark {
            MarkHeld::Red|MarkHeld::Orange=>Some(true),
            MarkHeld::Clear if held.inexact_from.is_none()=>Some(beneath),
            MarkHeld::OrangeMaybeCleared|MarkHeld::Clear=>(beneath&&held.inexact_from.is_none()).then_some(true),
        }
    };
    let say=|walk:&mut Walk,time:SimTime| walk.points.push((time,i16::try_from(walk.karma).expect("karma fits")));
    for (_,op) in ops {
        match op {
            KarmaOp::Judged {person,time,amount}=>{
                let walk=&mut walks[person.index()];settle_to(walk,time.day());
                walk.karma=(walk.karma+i32::from(amount)).clamp(-limit,walk.ceiling);say(walk,time);
            },
            KarmaOp::Marked {person,red}=>{
                let walk=&mut walks[person.index()];
                if walk.mark!=MarkHeld::Red {walk.mark=if red {MarkHeld::Red}else{MarkHeld::Orange};}
            },
            KarmaOp::Penance {person}=>{let walk=&mut walks[person.index()];if walk.mark!=MarkHeld::Red {walk.mark=MarkHeld::Clear;}},
            KarmaOp::PostingFell {person}=>{let walk=&mut walks[person.index()];if walk.mark==MarkHeld::Orange {walk.mark=MarkHeld::OrangeMaybeCleared;}},
            KarmaOp::DuelWon {winner,loser,time,killed}=>{
                let righteous=righteous_of(&mut walks,loser,time,&settle_to);
                let walk=&mut walks[winner.index()];settle_to(walk,time.day());
                match righteous {
                    Some(true)=>{walk.karma=(walk.karma+i32::from(violence.righteousness_karma)).min(walk.ceiling);say(walk,time);},
                    Some(false)=>{},
                    None=>{walk.inexact_from.get_or_insert(time);},
                }
                if let Some(unseen)=killed {costed_kill(walk,violence,limit,true,righteous,unseen,time,&say);}
            },
            KarmaOp::DuelDied {killer,victim,time,unseen}=>{
                let righteous=righteous_of(&mut walks,victim,time,&settle_to);
                let walk=&mut walks[killer.index()];settle_to(walk,time.day());
                costed_kill(walk,violence,limit,true,righteous,unseen,time,&say);
            },
            KarmaOp::Killed {killer,time,unseen}=>{
                let walk=&mut walks[killer.index()];settle_to(walk,time.day());
                costed_kill(walk,violence,limit,false,Some(true),unseen,time,&say);
            },
        }
    }
    let end=world.time.day();
    walks.into_iter().map(|mut walk|{settle_to(&mut walk,end);KarmaLedger {points:walk.points,inexact_from:walk.inexact_from}}).collect()
}

/// A killer's karma after the killing: the ceiling lowered for good, the karma held beneath it, and the costs of a
/// killing nobody saw and of a duel to the death that was not righteous.
fn costed_kill(walk:&mut Walk,rules:&a2_content::ViolenceRules,limit:i32,duel:bool,righteous:Option<bool>,unseen:Unseen,time:SimTime,say:&dyn Fn(&mut Walk,SimTime)) {
    walk.ceiling=walk.ceiling.min(i32::from(rules.kill_ceiling));walk.karma=walk.karma.min(walk.ceiling);
    match unseen {Unseen::Yes=>walk.karma=(walk.karma+i32::from(rules.unseen_kill_karma)).max(-limit),Unseen::No=>{},Unseen::Unsaid=>{walk.inexact_from.get_or_insert(time);}}
    match righteous {Some(false) if duel=>walk.karma=(walk.karma+i32::from(rules.duel_kill_karma)).max(-limit),Some(_)=>{},None=>{walk.inexact_from.get_or_insert(time);}}
    say(walk,time);
}

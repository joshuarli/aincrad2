//! Economy: how the world's col and its work changed from day to day.
//! One chart draws the col in circulation by each day, and one flow drawing shows where it came from and went. Under them, what was
//! made, caught, eaten and sold is a row for each sort with a small line of its own days and its total. A town's price for each stock is
//! a line through its weeks. A day is drawn where the run kept its state at that day's
//! start, so every point is the world's own figure and none is reckoned between.
//! Nothing here needs the page's script: every figure is in the text or a mark's title.
use minijinja::{context,Value};
use a2_analysis::economy::{self,Counted,Economy};
use a2_analysis::things::LotCame;
use a2_base::ids::ItemKindId;
use a2_content::{ItemKind,ItemRarity};
use a2_analysis::scales::percent;
use a2_base::fixed::{mul_div,mul_div_wide};
use a2_base::time::{SimTime,MINUTES_PER_DAY};
use std::cell::{Cell,RefCell};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use super::codex::Word;
use super::sheets::{Blocks,Ctx,Entry,Facts,Ref};
use super::{assets::html,escape,grouped};


pub(super) const TITLE:&str="Economy";

/// How many ways in, and how many ways out, the flow names before it gathers the rest, and how far apart its labels stand.
const FLOW_NAMED:usize=8;
const FLOW_LABEL_STEP:i64=15;

/// How a band that gathers several ways of one side is drawn: as a source if they are all sources, otherwise as a sink.
fn side_flow(parts:&[(String,&str,u64)])->&'static str {if parts.iter().all(|(_,flow,_)|*flow=="source") {"source"} else {"sink"}}

/// How many followed things of one rarity a list names before it counts the rest.
const RARE_LISTED:usize=30;

/// What a count by rarity is headed.
pub(super) fn counted_title(counted:Counted)->&'static str {
    match counted {Counted::Crafted=>"Crafted",Counted::Caught=>"Fish caught",Counted::Eaten=>"Food and drink eaten"}
}

/// The economy as it stood at one minute of the run.
pub(super) struct Moment {pub(super) minute:u32,pub(super) economy:Economy}

/// Where a run keeps the reductions of its daily states, beside the states themselves.
const CACHE:&str="economy-days.bin";

/// Daily states belong to the run, so every tab can reuse their validated economy.
/// Keep only the reduction, not the decoded world; absent checkpoints have no point.
///
/// Decoding and checking a day's state dominates a report's cost, and a run's states never
/// change, so the reductions are also kept in the run's directory for its next render. The file
/// opens with the digest of the executable that wrote it: a reduction is code, so a different
/// build reads nothing from it and writes its own over it.
#[derive(Default)]
pub(super) struct DailyEconomies {
    days:RefCell<BTreeMap<u32,Option<Arc<Moment>>>>,
    /// Whether the run's file has been read yet.
    cache_read:Cell<bool>,
    elapsed:Cell<Duration>,
}
/// What a day's reduction is kept as: the minute of its state and the economy at it.
type Kept=(u32,Economy);
impl DailyEconomies {
    /// The reductions of the days the run kept a state for, in order, and none for the rest.
    /// An economy is a reckoning of the live state alone, so the days are read without their
    /// histories.
    fn read(saved:&crate::storage::SavedRun,days:&[u32])->Vec<(u32,Option<Arc<Moment>>)> {
        let kept:Vec<u32>=days.iter().copied().filter(|day|saved.root.join(format!("snapshots/d{day:03}.bin")).exists()).collect();
        let mut moments=crate::storage::read_saved_days(saved,&kept,|world|Arc::new(Moment {minute:world.time.0,economy:economy::economy(world,&saved.content)}))
            .unwrap_or_else(|error|panic!("the run's state could not be read for its economy: {error}")).into_iter();
        let mut kept=kept.into_iter().peekable();
        days.iter().map(|&day|(day,kept.next_if_eq(&day).map(|_|moments.next().expect("a moment for each kept day")))).collect()
    }
    fn identity()->String {crate::storage::code_identity().unwrap_or_else(|error|panic!("the economy cache is keyed by the running executable: {error}"))}
    /// The reductions this executable kept for the run. A file another build wrote holds none
    /// of use; one this build wrote that cannot be read is damaged, and is said to be.
    fn kept(saved:&crate::storage::SavedRun)->BTreeMap<u32,Option<Arc<Moment>>> {
        let path=saved.root.join(CACHE);
        let bytes=match std::fs::read(&path) {Ok(bytes)=>bytes,Err(error) if error.kind()==std::io::ErrorKind::NotFound=>return BTreeMap::new(),Err(error)=>panic!("{} could not be read: {error}",path.display())};
        let damaged=|error:postcard::Error|format!("{} is damaged ({error}); delete it and it is made again",path.display());
        let (code,rest)=postcard::take_from_bytes::<String>(&bytes).unwrap_or_else(|error|panic!("{}",damaged(error)));
        if code!=Self::identity() {return BTreeMap::new();}
        let days:Vec<(u32,Option<Kept>)>=postcard::from_bytes(rest).unwrap_or_else(|error|panic!("{}",damaged(error)));
        days.into_iter().map(|(day,kept)|(day,kept.map(|(minute,economy)|Arc::new(Moment {minute,economy})))).collect()
    }
    /// Writes every reduction held, whole and then moved into place, so a render that stops
    /// partway or a second render of the run never leaves or reads half a file.
    fn keep(&self,saved:&crate::storage::SavedRun) {
        let held=self.days.borrow();
        let days:Vec<(u32,Option<(u32,&Economy)>)>=held.iter().map(|(day,moment)|(*day,moment.as_deref().map(|moment|(moment.minute,&moment.economy)))).collect();
        let mut bytes=postcard::to_allocvec(&Self::identity()).expect("a digest encodes");
        bytes.extend(postcard::to_allocvec(&days).expect("an economy encodes"));
        let (path,partial)=(saved.root.join(CACHE),saved.root.join(format!("{CACHE}.{}",std::process::id())));
        std::fs::write(&partial,bytes).and_then(|()|std::fs::rename(&partial,&path)).unwrap_or_else(|error|panic!("{} could not be written: {error}",path.display()));
    }
    /// Reads the days not yet held together: each is an independent decode of its own file, and
    /// they dominate a report's cost. The first day that cannot be read, in order, stops the render.
    pub(super) fn load(&self,saved:&crate::storage::SavedRun,days:&[u32]) {
        let started=super::RenderClock::start();
        if !self.cache_read.replace(true) {self.days.borrow_mut().extend(Self::kept(saved));}
        let missing:Vec<u32>=days.iter().copied().filter(|day|!self.days.borrow().contains_key(day)).collect();
        let mut decoded=false;
        for (day,moment) in Self::read(saved,&missing) {
            decoded|=moment.is_some();
            self.days.borrow_mut().insert(day,moment);
        }
        // A run with no state to decode has nowhere to keep anything.
        if decoded {self.keep(saved);}
        self.elapsed.set(self.elapsed.get()+started.elapsed());
    }
    fn day(&self,saved:&crate::storage::SavedRun,day:u32)->Option<Arc<Moment>> {
        self.load(saved,&[day]);
        self.days.borrow()[&day].clone()
    }
    pub(super) fn elapsed(&self)->Duration {self.elapsed.get()}
}

/// A part's share of a whole, as a percentage. Lifetime col can require a wider
/// product before division while retaining the checked i64 report range.
fn share(amount:u64,total:u64)->String {percent(mul_div_wide(i64::try_from(amount).expect("col fits"),1000,i64::try_from(total.max(1)).expect("col fits")))}

/// What each stretch between two kept moments added to a running count: the minute the stretch ended on and the figure.
fn added(moments:&[Arc<Moment>],count:impl Fn(&Economy)->u64)->Vec<(u32,u64)> {
    moments.windows(2).map(|pair|(pair[1].minute,count(&pair[1].economy).saturating_sub(count(&pair[0].economy)))).collect()
}
/// What each stretch between two kept moments added to a running count, in words: the
/// figure a row's tooltip gives for each day.
fn by_day(telling:&a2_content::telling::TellingPack,added:&[(u32,u64)],what:&str)->String {
    let days=added.iter().map(|(minute,amount)|day_figure(telling,minute.div_ceil(MINUTES_PER_DAY),*amount)).collect::<Vec<_>>().join(", ");
    super::told::say(telling,"economy-by-day",&[("{what}",what.to_owned()),("{days}",days)])
}
/// A row's days as a line in a 120 by 24 box on a scale of `most` the box's whole height, along its own floor: one point for each
/// stretch, spread from the first end to the last. Nothing where there are not two points to join.
fn spark(added:&[(u32,u64)],most:u64)->Option<String> {
    let (first,last)=(i64::from(added.first()?.0),i64::from(added.last()?.0));
    if added.len()<2||last<=first {return None;}
    let most=i64::try_from(most.max(1)).expect("counts fit");
    Some(added.iter().map(|(minute,amount)|{
        let x=mul_div(i64::from(*minute)-first,1200,last-first);
        let y=210-mul_div(i64::try_from(*amount).expect("counts fit"),190,most);
        format!("{}.{},{}.{}",x/10,x%10,y/10,y%10)
    }).collect::<Vec<_>>().join(" "))
}
/// A figure and the day it belongs to, for a tooltip that reads a line day by day.
fn day_figure(telling:&a2_content::telling::TellingPack,day:u32,figure:u64)->String {
    super::told::say(telling,"economy-day-figure",&[("{day}",day.to_string()),("{figure}",grouped(figure))])
}

impl Ctx<'_> {
    /// The things of one rarity that a count by rarity reached and the world followed, heaviest
    /// story first: made things, the makings of food and drink, and catches, each with a link.
    /// Only a rarity that is followed has any; plainer kinds are counted and nothing more.
    pub(super) fn rare_sheet(&self,counted:Counted,rarity:ItemRarity)->Entry {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let noted=self.noted();
        let within=|time:SimTime|self.since.is_none_or(|since|time>since);
        let of_rarity=|kind:ItemKindId|content.items[kind.index()].rarity==rarity;
        let mut found:Vec<(i64,String,String)>=Vec::new();
        if counted==Counted::Crafted {
            for story in &noted.items {
                let piece=&world.items[story.item.index()];
                let Some(making)=story.making() else {continue;};
                if !of_rarity(piece.kind)||!within(piece.created) {continue;}
                found.push((story.weight,self.mention(Ref::Gear(story.item)),self.say_plain("economy-rare-made-by",&[("{maker}",self.mention(Ref::Player(making.maker))),("{day}",piece.created.day().to_string())])));
            }
        }
        for story in &noted.lots {
            let lot=&world.lots[story.lot.index()];
            let origin=&world.chronicle[lot.origin.index()];
            if !of_rarity(lot.kind)||!within(origin.time) {continue;}
            let counts=match (counted,&story.came) {
                (Counted::Crafted,LotCame::Made(_))|(Counted::Caught,LotCame::Caught {..})=>true,
                // A serving counts as eaten once someone has had some of it.
                (Counted::Eaten,_)=>matches!(content.items[lot.kind.index()].kind,ItemKind::Food|ItemKind::Drink)&&!story.had.is_empty(),
                _=>false,
            };
            if !counts {continue;}
            let how=if matches!(story.came,LotCame::Made(_)) {"economy-rare-lot-made"} else {"economy-rare-lot-caught"};
            found.push((story.weight,self.mention(Ref::Lot(story.lot)),self.say_plain(how,&[("{count}",lot.count.to_string()),("{maker}",self.mention(Ref::Player(story.maker()))),("{day}",origin.time.day().to_string())])));
        }
        found.sort_by_key(|(weight,..)|std::cmp::Reverse(*weight));
        let total=self.economy().tallies.iter().find(|tally|tally.by_rarity==Some(counted)).and_then(|tally|tally.lines.iter().find(|line|line.label==rarity.name())).map_or(0,|line|line.amount);
        let amount=self.say_counted(match counted {Counted::Crafted=>"economy-rare-crafted",Counted::Caught=>"economy-rare-caught",Counted::Eaten=>"economy-rare-eaten"},total,&[("{rarity}",rarity.name().to_owned())]);
        let followed=if found.is_empty() {self.say_plain("economy-rare-followed-none",&[])} else {self.say_counted("economy-rare-followed",found.len(),&[])};
        let lede=self.say_plain("economy-rare-lede",&[("{amount}",amount),("{followed}",followed.clone())]);
        let left=found.len().saturating_sub(RARE_LISTED);
        let mut facts=Facts::default();
        for (_,thing,told) in found.iter().take(RARE_LISTED).cloned() {facts=facts.add(thing,told);}
        if left>0 {facts=facts.add("And",self.say_counted("economy-rare-more",left,&[]));}
        // The count is the one fact; what was followed by name is the list under it, or one muted line where nothing was.
        let noun=match counted {Counted::Crafted=>"Pieces of work",Counted::Caught=>"Fish landed",Counted::Eaten=>"Meals, cups and drinks"};
        let count=Facts::default().add(format!("{noun} of {} kind",rarity.name()),grouped(total));
        let mut body=Blocks::default().facts(count,"").facts(facts,"wide").html(self.assets);
        if found.is_empty() {body.push_str(&format!("<p class=\"detail remark\">{}</p>",escape(&followed)));}
        Entry {kind:"record",eyebrow:"Economy".into(),title:format!("{}: {}",counted_title(counted),rarity.name()),tip:lede,body,attrs:self.data("rarity",super::rarity_name(rarity))}
    }
    pub(super) fn economy_to_date(&self)->&Economy {self.economy_to_date.get_or_init(||economy::economy(&self.saved.world,&self.saved.content))}
    /// The economy of the stretch told: all of it to the moment, or what changed since the floor before fell.
    pub(super) fn economy(&self)->&Economy {
        self.economy.get_or_init(||match &self.before {Some(before)=>self.economy_to_date().since(&before.economy),None=>self.economy_to_date().clone()})
    }
    /// The economy at the first minute (or, in a later tab, when the floor before fell), at the
    /// start of each day after it the run kept its state for, and at this history's moment. A
    /// day whose state was not kept has no point.
    pub(super) fn economy_moments(&self)->&[Arc<Moment>] {
        self.economy_days.get_or_init(|| {
            let saved=self.saved;let now=self.economy_to_date();
            let (began,first)=match (&self.before,self.since) {
                (Some(before),Some(since))=>(since.0,before.economy.clone()),
                _=>{
                    // The first minute's purses are the ledger's own opening figure; nothing had moved yet.
                    let mut first=now.clone();
                    first.tallies.iter_mut().for_each(|tally|tally.lines.iter_mut().for_each(|line|line.amount=0));
                    for flow in [&mut first.spent,&mut first.earned] {flow.total=0;flow.parts.iter_mut().for_each(|part|part.amount=0);}
                    first.held=now.began_with;first.estates_held=0;
                    (0,first)
                },
            };
            let mut moments=vec![Arc::new(Moment {minute:began,economy:first})];
            let days:Vec<u32>=(1..=saved.world.time.day()).filter(|day|day*MINUTES_PER_DAY>began&&day*MINUTES_PER_DAY<saved.world.time.0).collect();
            self.economy_snapshots.load(saved,&days);
            moments.extend(days.iter().filter_map(|&day|self.economy_snapshots.day(saved,day)));
            moments.push(Arc::new(Moment {minute:saved.world.time.0,economy:now.clone()}));
            moments
        })
    }
    /// The col in circulation at each kept moment, as one line over the days: what the
    /// purses and estates held, which is all that came in less all that went out for good. Its rules
    /// stand at round figures, its days at round days, and a floor's fall inside the stretch is marked.
    fn col_chart(&self,moments:&[Arc<Moment>])->Value {
        let (width,height,left,right,top,bottom)=(800i64,140i64,56i64,10i64,12i64,32i64);
        let from=i64::from(moments[0].minute);
        let until=i64::from(moments.last().expect("a history has a moment").minute.max(1)).max(from+1);
        let lines:[(&str,&str,fn(&Economy)->u64);1]=[("held","in circulation",|economy|economy.held)];
        let most=moments.iter().flat_map(|moment|lines.iter().map(|(_,_,of)|of(&moment.economy))).max().unwrap_or(0).max(1);
        let most_i=i64::try_from(most).expect("col fits");
        let x=|minute:u32|left+mul_div(i64::from(minute)-from,width-left-right,until-from);
        // Lifetime col may exceed the i64 product range before scaling to pixels.
        let y=|col:u64|height-bottom-mul_div_wide(i64::try_from(col).expect("col fits"),height-top-bottom,most_i);
        let (first_day,last_day)=((from+i64::from(MINUTES_PER_DAY)-1)/i64::from(MINUTES_PER_DAY),until/i64::from(MINUTES_PER_DAY));
        // A rule at each round figure (1, 2 or 5 of a power of ten) that puts at most four above nothing within the most held.
        let mut step=1u64;
        'step: loop {for round in [1,2,5] {if most/(step*round)<=4 {step*=round;break 'step;}}step*=10;}
        // A day is numbered at every round step of days: the smallest that gives no more than seven.
        let day_step=[1i64,2,5,10,20,50,100].into_iter().find(|step|(last_day-first_day)/step<=7).unwrap_or(100);
        let falls:Vec<SimTime>=self.world_timeline().floors.iter().filter_map(|floor|floor.cleared).filter(|at|i64::from(at.0)>from&&i64::from(at.0)<until).collect();
        let fall_days:Vec<i64>=falls.iter().map(|at|i64::from(at.day())).collect();
        context! {
            width,height,left,right=>width-right,floor=>height-bottom,
            said=>self.say_counted("economy-circulation-said",last_day-first_day,&[]),
            lines=>lines.iter().map(|(name,said,of)| {
                let last=moments.last().expect("a history has a moment");
                context! {name=>*name,said=>*said,now=>grouped(of(&last.economy)),x=>x(last.minute),y=>y(of(&last.economy)),points=>moments.iter().map(|moment|format!("{},{}",x(moment.minute),y(of(&moment.economy)))).collect::<Vec<_>>().join(" "),
                    told=>moments.iter().map(|moment|day_figure(&self.saved.world.telling,moment.minute/MINUTES_PER_DAY,of(&moment.economy))).collect::<Vec<_>>().join(", ")}
            }).collect::<Vec<_>>(),
            rules=>(0..=most/step).map(|at|{let col=at*step;context! {y=>y(col),col=>grouped(col)}}).collect::<Vec<_>>(),
            // A day that sits within a step of a fall's own number gives way to it.
            days=>(first_day..=last_day).filter(|day|(day-first_day)%day_step==0&&fall_days.iter().all(|fall|(fall-day).abs()*3>=day_step)).map(|day|context! {day,x=>x(u32::try_from(day).expect("days fit")*MINUTES_PER_DAY)}).collect::<Vec<_>>(),
            falls=>falls.iter().map(|at|context! {day=>at.day(),x=>x(at.0)}).collect::<Vec<_>>(),
        }
    }
    /// All the col there has been as it flowed: at the left what the purses began with and
    /// each way more came in, at the right each way it went out for good and what is still
    /// held, every band as thick as its col. Both sides come to the same sum, which is the
    /// trunk between them. The largest ways are named, in order; the rest are gathered into
    /// one band that says how many they are, so that no two labels touch.
    fn col_flow(&self,economy:&Economy)->Value {
        let (width,top,tall,gap,node,trunk)=(800i64,6i64,190i64,4i64,8i64,12i64);
        let (left,right,middle)=(190i64,width-234,width/2-28);
        let mut ins:Vec<(String,&str,u64)>=std::iter::once(("held at the start".to_owned(),"start",economy.began_with)).chain(economy.earned.parts.iter().map(|part|(part.label.clone(),"source",part.amount))).filter(|(_,_,col)|*col>0).collect();
        let mut outs:Vec<(String,&str,u64)>=economy.spent.parts.iter().map(|part|(part.label.clone(),"sink",part.amount)).filter(|(_,_,col)|*col>0).collect();
        // The largest first on each side; what is held stays last.
        ins.sort_by_key(|(_,_,col)|std::cmp::Reverse(*col));
        outs.sort_by_key(|(_,_,col)|std::cmp::Reverse(*col));
        for side in [&mut ins,&mut outs] {
            if side.len()>FLOW_NAMED+1 {
                let smaller=side.split_off(FLOW_NAMED);
                side.push((format!("{} smaller",smaller.len()),side_flow(&smaller),smaller.iter().map(|(_,_,col)|*col).sum()));
            }
        }
        if economy.held>0 {outs.push(("still held".to_owned(),"held",economy.held));}
        let whole=i64::try_from(ins.iter().map(|(_,_,col)|*col).sum::<u64>().max(outs.iter().map(|(_,_,col)|*col).sum::<u64>()).max(1)).expect("col fits");
        // One side of the drawing: its nodes spread down the height with a gap between, each joined to its own slice of the trunk.
        // Thin bands keep a line's height between their labels, which can run below the bands themselves.
        let lowest=Cell::new(top+tall);
        let side=|parts:&[(String,&str,u64)],at:i64,trunk_at:i64,label_at:i64,anchor:&'static str| {
            let room=tall-gap*i64::try_from(parts.len().max(1)-1).expect("parts fit");
            let (mut y,mut slice,mut label)=(top,top,i64::MIN);
            parts.iter().map(|(name,flow,col)| {
                // Keep full lifetime col through both independent pixel floors.
                let col_i=i64::try_from(*col).expect("col fits");
                let (thick,cut)=(mul_div_wide(col_i,room,whole).max(1),mul_div_wide(col_i,tall,whole).max(1));
                // A band leaves its node level and arrives at its slice of the trunk level, curving between.
                let (from,to)=if at<trunk_at {(at+node,trunk_at)} else {(trunk_at,at)};
                let bend=(from+to)/2;
                let ((a0,a1),(b0,b1))=if at<trunk_at {((y,y+thick),(slice,slice+cut))} else {((slice,slice+cut),(y,y+thick))};
                // Labels keep a line's height between them, so thin bands' names do not overprint.
                label=(y+thick/2+4).max(label+FLOW_LABEL_STEP);
                lowest.set(lowest.get().max(label));
                let drawn=context! {
                    name=>name.as_str(),flow=>*flow,amount=>grouped(*col),share=>share(*col,u64::try_from(whole).expect("col is not negative")),
                    x=>at,y,thick,band=>format!("M{from} {a0}C{bend} {a0} {bend} {b0} {to} {b0}V{b1}C{bend} {b1} {bend} {a1} {from} {a1}Z"),
                    label_x=>label_at,label_y=>label,anchor,
                };
                y+=thick+gap;slice+=cut;
                drawn
            }).collect::<Vec<_>>()
        };
        let (ins,outs)=(side(&ins,left,middle,left-8,"end"),side(&outs,right,middle+trunk,right+node+8,"start"));
        context! {
            width,height=>lowest.get()+10,node,trunk_x=>middle,trunk_y=>top,trunk_w=>trunk,trunk_h=>tall,
            ins,outs,
            said=>self.say_plain("economy-flow-said",&[("{col}",grouped(u64::try_from(whole).expect("col is not negative")))]),
        }
    }
    /// The flow of col alone, as a figure the front page holds: nothing where nothing changed hands.
    pub(super) fn economy_flow(&self)->String {
        let economy=self.economy();
        if economy.is_quiet() {return String::new();}
        self.assets.render("economy.html",context! {only_flow=>true,flow=>self.col_flow(economy)})
    }
    /// The economy as a section of the story, or nothing in a world where nothing changed hands.
    pub(super) fn economy_section(&self,anchor:&str)->String {
        let economy=self.economy();
        if economy.is_quiet() {return String::new();}
        let moments=self.economy_moments();
        // Every row of a count by rarity is drawn on one scale, so that a rare row beside the common ones is the flat line it is;
        // the rows of the others share another.
        let series:Vec<Vec<Vec<(u32,u64)>>>=economy.tallies.iter().map(|tally|tally.lines.iter().map(|held|added(moments,|economy|economy.tallies.iter().find(|known|known.title==tally.title).and_then(|known|known.lines.iter().find(|known|known.label==held.label)).map_or(0,|known|known.amount))).collect()).collect();
        let busiest=|by_rarity:bool|economy.tallies.iter().zip(&series).filter(|(tally,_)|tally.by_rarity.is_some()==by_rarity).flat_map(|(_,lines)|lines.iter().flatten().map(|(_,amount)|*amount)).max().unwrap_or(0);
        let (rarity_most,kind_most)=(busiest(true),busiest(false));
        let whole_days=moments.windows(2).all(|pair|pair[1].minute.div_ceil(MINUTES_PER_DAY)==pair[0].minute.div_ceil(MINUTES_PER_DAY)+1);
        let scale_note=if rarity_most==0 {String::new()} else {format!("One scale for every rarity row, 0 to {} {}: a flat line is rare beside the common ones.",grouped(rarity_most),if whole_days {"a day"} else {"between one kept day and the next"})};
        let tallies:Vec<_>=economy.tallies.iter().zip(&series).map(|(tally,lines)| {
            let most=if tally.by_rarity.is_some() {rarity_most} else {kind_most};
            context! {
                title=>tally.title.as_str(),counts=>tally.counts.as_str(),
                // A tally counted by rarity has rows that wear each rarity's own colour.
                by_rarity=>tally.by_rarity.is_some(),
                // A line is found by its label: a day before a sort first happened has no line for it.
                lines=>tally.lines.iter().zip(lines).map(|(held,added)|context! {label=>held.label.clone(),amount=>grouped(held.amount),spark=>spark(added,most),
                    // A rarity worth following opens the things of it that were: the plainer rows are only counts.
                    link=>tally.by_rarity.and_then(|counted|ItemRarity::ALL.iter().copied().find(|rarity|rarity.name()==held.label).filter(|rarity|rarity.is_followed()).map(|rarity|html(self.mention_as(Ref::Rare(counted,rarity),&held.label)))),
                    by_day=>by_day(&self.saved.world.telling,added,&held.label)}).collect::<Vec<_>>(),
            }
        }).collect();
        let stocks:Vec<Value>=economy.markets.first().map_or(Vec::new(),|first|first.stocks.iter().enumerate().map(|(row,(stock,_))| {
            // A town's price is read against the stock's average across towns this week: within a
            // twentieth of it, a price is level.
            let nows:Vec<i64>=economy.markets.iter().map(|market|i64::from(*market.stocks[row].1.last().expect("a market has a price for the first week"))).collect();
            let average=nows.iter().sum::<i64>()/i64::try_from(nows.len().max(1)).expect("towns fit");
            let band=average/20;
            let prices:Vec<_>=economy.markets.iter().map(|market| {
                let weekly=&market.stocks[row].1;
                let (first,now)=(i64::from(weekly[0]),i64::from(*weekly.last().expect("a market has a price for the first week")));
                let moved=(now-first)*100/first.max(1);
                let against=if now>average+band {"above"} else if now<average-band {"below"} else {"level"};
                let moved=match moved.signum() {1=>format!("▲ {moved}%"),-1=>format!("▼ {}%",-moved),_=>self.say_plain("economy-moved-none",&[])};
                context! {now,moved,against,said=>self.say_plain("economy-market-said",&[("{stock}",stock.name().to_owned()),("{place}",self.label(Ref::Location(market.location))),("{prices}",weekly.iter().map(u32::to_string).collect::<Vec<_>>().join(", "))])}
            }).collect();
            context! {name=>stock.name(),prices}
        }).collect());
        self.assets.render("economy.html",context! {
            only_flow=>false,anchor,title=>TITLE,col=>html(self.mention(Word::Col)),col_word=>html(self.mention_as(Word::Col,"Col")),
            began_with=>grouped(economy.began_with),held=>grouped(economy.held),estates=>grouped(economy.estates_held),
            earned=>grouped(economy.earned.total),spent=>grouped(economy.spent.total),
            // How many of the run's days have a point of their own: every one, where the run kept each day's state.
            kept=>moments.len().saturating_sub(2),days=>self.saved.world.time.day().saturating_sub(self.since.map_or(0,|since|since.day())),
            // A later tab's economy begins with what the purses held when the floor before fell.
            stretch=>self.since.is_some(),
            chart=>self.col_chart(moments),flow=>self.col_flow(economy),tallies,scale_note,
            towns=>economy.markets.iter().map(|market|html(self.mention(Ref::Location(market.location)))).collect::<Vec<_>>(),
            weeks=>economy.markets.first().and_then(|first|first.stocks.first()).map_or(0,|(_,prices)|prices.len()),weeks_said=>a2_base::prose::number_word(economy.markets.first().and_then(|first|first.stocks.first()).map_or(0,|(_,prices)|prices.len())),stocks,
        })
    }
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::*;
    #[test]
    fn maximum_supported_lifetime_col_share_is_exact() {
        assert_eq!(share(i64::MAX as u64,i64::MAX as u64),percent(1000));
        assert_eq!(share((i64::MAX as u64)/2,i64::MAX as u64),percent(499));
    }

}

//! Economy: how the world's col and its work changed from day to day.
//! One chart draws the col in circulation by each day. Under it, what was made, caught, eaten and sold, where the col went and
//! where it came from are each a row with a small line of its own days and its total;
//! where the col went is also one bar split by where. A town's price for each stock is
//! a line through its weeks. A day is drawn where the run kept its state at that day's
//! start, so every point is the world's own figure and none is reckoned between.
//! Nothing here needs the page's script: every figure is in the text or a mark's title.
use minijinja::{context,Value};
use a2_analysis::economy::{self,Economy};
use a2_analysis::scales::percent;
use a2_base::fixed::mul_div;
use a2_base::time::MINUTES_PER_DAY;
use std::cell::{Cell,RefCell};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use super::codex::Word;
use super::sheets::{Ctx,Ref};
use super::{assets::html,grouped};


pub(super) const TITLE:&str="Economy";

/// The economy as it stood at one minute of the run.
pub(super) struct Moment {pub(super) minute:u32,pub(super) economy:Economy}

/// Daily states belong to the run, so every tab can reuse their validated economy.
/// Keep only the reduction, not the decoded world; absent checkpoints have no point.
#[derive(Default)]
pub(super) struct DailyEconomies {
    days:RefCell<BTreeMap<u32,Option<Arc<Moment>>>>,
    elapsed:Cell<Duration>,
}
impl DailyEconomies {
    fn day(&self,saved:&crate::storage::SavedRun,day:u32)->Option<Arc<Moment>> {
        if let Some(moment)=self.days.borrow().get(&day) {return moment.clone();}
        let started=super::RenderClock::start();
        let moment=if saved.root.join(format!("snapshots/d{day:03}.bin")).exists() {
            let world=crate::storage::saved_day(saved,day).unwrap_or_else(|error|panic!("the run's state at day {day} could not be read for its economy: {error}"));
            Some(Arc::new(Moment {minute:world.time.0,economy:economy::economy(&world,&saved.content)}))
        } else {None};
        self.days.borrow_mut().insert(day,moment.clone());
        self.elapsed.set(self.elapsed.get()+started.elapsed());
        moment
    }
    pub(super) fn elapsed(&self)->Duration {self.elapsed.get()}
}

/// A part's share of a whole, as a percentage.
fn share(amount:u64,total:u64)->String {percent(mul_div(i64::try_from(amount).expect("col fits"),1000,i64::try_from(total.max(1)).expect("col fits")))}

/// What each stretch between two kept moments added to a running count: a small line from
/// nothing to the most any stretch added, ending on a dot, with every stretch's figure in words.
fn course(moments:&[Arc<Moment>],what:&str,count:impl Fn(&Economy)->u64)->Value {
    let (width,height,pad)=(72i64,24i64,4i64);
    let added:Vec<(u32,u64)>=moments.windows(2).map(|pair|(pair[1].minute,count(&pair[1].economy).saturating_sub(count(&pair[0].economy)))).collect();
    let most=i64::try_from(added.iter().map(|(_,amount)|*amount).max().unwrap_or(0).max(1)).expect("a count fits");
    let last=i64::try_from(added.len().max(2)-1).expect("days fit");
    let at=|index:usize,amount:u64|(pad+mul_div(i64::try_from(index).expect("days fit"),width-2*pad,last),height-pad-mul_div(i64::try_from(amount).expect("a count fits"),height-2*pad,most));
    let points=added.iter().enumerate().map(|(index,(_,amount))|{let (x,y)=at(index,*amount);format!("{x},{y}")}).collect::<Vec<_>>().join(" ");
    let (x,y)=added.last().map_or((pad,height-pad),|(_,amount)|at(added.len()-1,*amount));
    let said=format!("{what}, by the day it ended on: {}",added.iter().map(|(minute,amount)|format!("day {} {}",minute.div_ceil(MINUTES_PER_DAY),grouped(*amount))).collect::<Vec<_>>().join(", "));
    context! {width,height,points,x,y,said}
}

/// A line through a stock's weekly prices in one town, drawn on the scale of the lowest
/// and highest price any town charged for that stock, ending on a dot at this week's.
fn price_spark(prices:&[u32],low:u32,high:u32,said:&str)->Value {
    let (width,height,pad,radius)=(72i64,24i64,5i64,4i64);
    let span=i64::from(high-low);
    let last=i64::try_from(prices.len()).expect("weeks fit")-1;
    let at=|index:usize,price:u32|{
        let x=if last==0 {width-pad} else {pad+mul_div(i64::try_from(index).expect("weeks fit"),width-2*pad,last)};
        let y=if span==0 {height/2} else {pad+mul_div(i64::from(high-price),height-2*pad,span)};
        (x,y)
    };
    let points=prices.iter().enumerate().map(|(index,price)|{let (x,y)=at(index,*price);format!("{x},{y}")}).collect::<Vec<_>>().join(" ");
    let now=*prices.last().expect("a market has a price for the first week");
    let (x,y)=at(prices.len()-1,now);
    context! {width,height,radius,points,x,y,said,now}
}

impl Ctx<'_> {
    pub(super) fn economy(&self)->&Economy {self.economy.get_or_init(||economy::economy(&self.saved.world,&self.saved.content))}
    /// The economy at the first minute, at the start of each day the run kept its state
    /// for, and at this history's moment. A day whose state was not kept has no point.
    pub(super) fn economy_moments(&self)->&[Arc<Moment>] {
        self.economy_days.get_or_init(|| {
            let saved=self.saved;let now=self.economy();
            // The first minute's purses are the ledger's own opening figure; nothing had moved yet.
            let mut first=now.clone();
            first.tallies.iter_mut().for_each(|tally|tally.lines.iter_mut().for_each(|line|line.amount=0));
            for flow in [&mut first.spent,&mut first.earned] {flow.total=0;flow.parts.iter_mut().for_each(|part|part.amount=0);}
            first.held=now.began_with;first.estates_held=0;
            let mut moments=vec![Arc::new(Moment {minute:0,economy:first})];
            for day in 1..=saved.world.time.day() {
                if day*MINUTES_PER_DAY>=saved.world.time.0 {continue;}
                if let Some(moment)=self.economy_snapshots.day(saved,day) {moments.push(moment);}
            }
            moments.push(Arc::new(Moment {minute:saved.world.time.0,economy:now.clone()}));
            moments
        })
    }
    /// The col in circulation at each kept moment, as one line over the days: what the
    /// purses and estates held, which is all that came in less all that went out for good.
    fn col_chart(&self,moments:&[Arc<Moment>])->Value {
        let (width,height,left,right,top,bottom)=(640i64,188i64,54i64,10i64,10i64,22i64);
        let until=i64::from(moments.last().expect("a history has a moment").minute.max(1));
        let lines:[(&str,&str,fn(&Economy)->u64);1]=[("held","in circulation",|economy|economy.held)];
        let most=i64::try_from(moments.iter().flat_map(|moment|lines.iter().map(|(_,_,of)|of(&moment.economy))).max().unwrap_or(0).max(1)).expect("col fits");
        let x=|minute:u32|left+mul_div(i64::from(minute),width-left-right,until);
        let y=|col:u64|height-bottom-mul_div(i64::try_from(col).expect("col fits"),height-top-bottom,most);
        let days=until/i64::from(MINUTES_PER_DAY);
        // A tick a day while they fit, then every so many.
        let step=(days/8+1).max(1);
        context! {
            width,height,left,right=>width-right,floor=>height-bottom,
            said=>format!("Col in circulation over {} days",days),
            lines=>lines.iter().map(|(name,said,of)| {
                let last=moments.last().expect("a history has a moment");
                context! {name,said,now=>grouped(of(&last.economy)),x=>x(last.minute),y=>y(of(&last.economy)),points=>moments.iter().map(|moment|format!("{},{}",x(moment.minute),y(of(&moment.economy)))).collect::<Vec<_>>().join(" "),
                    told=>moments.iter().map(|moment|format!("day {} {}",moment.minute/MINUTES_PER_DAY,grouped(of(&moment.economy)))).collect::<Vec<_>>().join(", ")}
            }).collect::<Vec<_>>(),
            rules=>(0..=4).map(|step|{let col=u64::try_from(most).expect("col is not negative")*step/4;context! {y=>y(col),col=>grouped(col)}}).collect::<Vec<_>>(),
            days=>(0..=days).filter(|day|day%step==0).map(|day|context! {day,x=>x(u32::try_from(day).expect("days fit")*MINUTES_PER_DAY)}).collect::<Vec<_>>(),
        }
    }
    /// All the col there has been as it flowed: at the left what the purses began with and
    /// each way more came in, at the right each way it went out for good and what is still
    /// held, every band as thick as its col. Both sides come to the same sum, which is the
    /// trunk between them.
    fn col_flow(&self,economy:&Economy)->Value {
        let (width,top,tall,gap,node,trunk)=(640i64,6i64,236i64,4i64,8i64,14i64);
        let (left,right,middle)=(176i64,width-208,width/2-18);
        let ins:Vec<(&str,&str,u64)>=std::iter::once(("held at the start","start",economy.began_with)).chain(economy.earned.parts.iter().map(|part|(part.label.as_str(),"source",part.amount))).filter(|(_,_,col)|*col>0).collect();
        let outs:Vec<(&str,&str,u64)>=economy.spent.parts.iter().map(|part|(part.label.as_str(),"sink",part.amount)).chain(std::iter::once(("still held","held",economy.held))).filter(|(_,_,col)|*col>0).collect();
        let whole=i64::try_from(ins.iter().map(|(_,_,col)|*col).sum::<u64>().max(outs.iter().map(|(_,_,col)|*col).sum::<u64>()).max(1)).expect("col fits");
        // One side of the drawing: its nodes spread down the height with a gap between, each joined to its own slice of the trunk.
        let side=|parts:&[(&str,&str,u64)],at:i64,trunk_at:i64,label_at:i64,anchor:&'static str| {
            let room=tall-gap*i64::try_from(parts.len().max(1)-1).expect("parts fit");
            let (mut y,mut slice,mut label)=(top,top,i64::MIN);
            parts.iter().map(|(name,flow,col)| {
                let col_i=i64::try_from(*col).expect("col fits");
                let (thick,cut)=(mul_div(col_i,room,whole).max(1),mul_div(col_i,tall,whole).max(1));
                // A band leaves its node level and arrives at its slice of the trunk level, curving between.
                let (from,to)=if at<trunk_at {(at+node,trunk_at)} else {(trunk_at,at)};
                let bend=(from+to)/2;
                let ((a0,a1),(b0,b1))=if at<trunk_at {((y,y+thick),(slice,slice+cut))} else {((slice,slice+cut),(y,y+thick))};
                // Labels keep a line's height between them, so thin bands' names do not overprint.
                label=(y+thick/2+3).max(label+11);
                let drawn=context! {
                    name,flow,amount=>grouped(*col),share=>share(*col,u64::try_from(whole).expect("col is not negative")),
                    x=>at,y,thick,band=>format!("M{from} {a0}C{bend} {a0} {bend} {b0} {to} {b0}V{b1}C{bend} {b1} {bend} {a1} {from} {a1}Z"),
                    label_x=>label_at,label_y=>label,anchor,
                };
                y+=thick+gap;slice+=cut;
                drawn
            }).collect::<Vec<_>>()
        };
        context! {
            width,height=>top+tall+10,node,trunk_x=>middle,trunk_y=>top,trunk_w=>trunk,trunk_h=>tall,
            ins=>side(&ins,left,middle,left-6,"end"),outs=>side(&outs,right,middle+trunk,right+node+6,"start"),
            said=>format!("Where {} col came from and where it went",grouped(u64::try_from(whole).expect("col is not negative"))),
        }
    }
    /// The economy as a section of the story, or nothing in a world where nothing changed hands.
    pub(super) fn economy_section(&self,anchor:&str)->String {
        let economy=self.economy();
        if economy.is_quiet() {return String::new();}
        let moments=self.economy_moments();
        let tallies:Vec<_>=economy.tallies.iter().enumerate().map(|(at,tally)|context! {
            title=>tally.title,counts=>tally.counts,
            // The catch is counted by rarity, and its rows wear each rarity's own colour.
            by_rarity=>tally.title=="Caught",
            lines=>tally.lines.iter().enumerate().map(|(line,held)|context! {label=>held.label,amount=>grouped(held.amount),
                course=>course(moments,&held.label,|economy|economy.tallies[at].lines.get(line).filter(|known|known.label==held.label).map_or(0,|known|known.amount))}).collect::<Vec<_>>(),
        }).collect();
        let flow=|flow:&economy::Flow,of:fn(&Economy)->&economy::Flow|context! {
            total=>grouped(flow.total),
            parts=>flow.parts.iter().map(|part|context! {label=>part.label,col=>part.amount,amount=>grouped(part.amount),share=>share(part.amount,flow.total),
                course=>course(moments,&part.label,|economy|of(economy).parts.iter().find(|known|known.label==part.label).map_or(0,|known|known.amount))}).collect::<Vec<_>>(),
        };
        let stocks:Vec<Value>=economy.markets.first().map_or(Vec::new(),|first|first.stocks.iter().enumerate().map(|(row,(stock,_))| {
            // A stock's lines share the scale of the lowest and highest price any town charged for it.
            let all=||economy.markets.iter().flat_map(|market|market.stocks[row].1.iter().copied());
            let (low,high)=(all().min().expect("a market has prices"),all().max().expect("a market has prices"));
            let prices:Vec<_>=economy.markets.iter().map(|market| {
                let prices=&market.stocks[row].1;
                price_spark(prices,low,high,&format!("{} in {}, week by week: {}",stock.name(),self.label(Ref::Location(market.location)),prices.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")))
            }).collect();
            context! {name=>stock.name(),prices}
        }).collect());
        self.assets.render("economy.html",context! {
            anchor,title=>TITLE,col=>html(self.mention(Word::Col)),col_word=>html(self.mention_as(Word::Col,"Col")),
            began_with=>grouped(economy.began_with),held=>grouped(economy.held),estates=>grouped(economy.estates_held),
            // How many of the run's days have a point of their own: every one, where the run kept each day's state.
            kept=>moments.len().saturating_sub(2),days=>self.saved.world.time.day(),
            chart=>self.col_chart(moments),flow=>self.col_flow(economy),tallies,spent=>flow(&economy.spent,|economy|&economy.spent),earned=>flow(&economy.earned,|economy|&economy.earned),
            towns=>economy.markets.iter().map(|market|html(self.mention(Ref::Location(market.location)))).collect::<Vec<_>>(),
            weeks=>economy.markets.first().and_then(|first|first.stocks.first()).map_or(0,|(_,prices)|prices.len()),stocks,
        })
    }
}

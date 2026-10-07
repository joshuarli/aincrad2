//! Economy: a small section of plain bars and lines before the chapters.
//! What was made, caught, eaten and sold is a bar for each sort with its count at the
//! tip; where the col went is one bar split by where, with every part named and counted
//! beside it; where it came from is the same count without a bar; and a town's price
//! for each stock is a line through its weeks ending on this week's price. Nothing here
//! needs the page's script: every figure is in the text, and a mark only repeats it.
use std::fmt::Write;
use a2_analysis::economy::{self,Economy,Flow,Tally};
use a2_analysis::scales::percent;
use a2_base::fixed::mul_div;
use super::codex::Word;
use super::sheets::{Ctx,Ref};
use super::{escape,grouped};


pub(super) const TITLE:&str="Economy";


/// One bar for each sort, as long as its share of the largest, with the count at its tip.
fn bars(tally:&Tally)->String {
    let most=tally.lines.iter().map(|line|line.amount).max().unwrap_or(0).max(1);
    let mut out=format!("<article class=\"econ\"><h3>{}</h3><p class=\"field-by\">{}</p><ul class=\"bars\">",tally.title,escape(tally.counts));
    for line in &tally.lines {
        let share=mul_div(i64::try_from(line.amount).expect("a count fits"),100,i64::try_from(most).expect("a count fits"));
        write!(out,"<li><span class=\"bar-label\">{}</span><span class=\"bar-track\"><span class=\"bar\" style=\"--share:{share}\" aria-hidden=\"true\"></span><span class=\"bar-value\">{}</span></span></li>",escape(&line.label),grouped(line.amount)).expect("string write");
    }
    out.push_str("</ul></article>");
    out
}

/// A part's share of a whole, as a percentage.
fn share(amount:u64,total:u64)->String {percent(mul_div(i64::try_from(amount).expect("col fits"),1000,i64::try_from(total.max(1)).expect("col fits")))}

/// Each part of a flow of col named and counted, with its share of the whole. With
/// `split`, one bar above them is divided as the col was, a part to a colour.
fn parts(flow:&Flow,split:bool)->String {
    let mut out=String::new();
    let whole=flow.total;
    if split {
        let said=flow.parts.iter().map(|part|format!("{} {}",part.label,share(part.amount,whole))).collect::<Vec<_>>().join(", ");
        write!(out,"<div class=\"stack\" role=\"img\" aria-label=\"{}\">",escape(&said)).expect("string write");
        for (index,part) in flow.parts.iter().enumerate() {
            write!(out,"<span data-series=\"{}\" data-category=\"{}\" style=\"flex-grow:{}\" title=\"{}: {} col ({})\"></span>",index+1,escape(&part.label),part.amount,escape(&part.label),grouped(part.amount),share(part.amount,whole)).expect("string write");
        }
        out.push_str("</div>");
    }
    out.push_str("<ul class=\"legend\">");
    for (index,part) in flow.parts.iter().enumerate() {
        let key=if split {format!("<i data-series=\"{}\" data-category=\"{}\" aria-hidden=\"true\"></i>",index+1,escape(&part.label))} else {String::new()};
        write!(out,"<li>{key}<span>{}</span><b>{} col</b><small>{}</small></li>",escape(&part.label),grouped(part.amount),share(part.amount,whole)).expect("string write");
    }
    out.push_str("</ul>");
    out
}

/// A line through a stock's weekly prices in one town, drawn on the scale of the lowest
/// and highest price any town charged for that stock, ending on a dot at this week's.
fn spark(prices:&[u32],low:u32,high:u32,said:&str)->String {
    let (width,height,pad,radius)=(72i64,24i64,5i64,4i64);
    let span=i64::from(high-low);
    let last=i64::try_from(prices.len()).expect("weeks fit")-1;
    let at=|index:usize,price:u32|{
        let x=if last==0 {width-pad} else {pad+mul_div(i64::try_from(index).expect("weeks fit"),width-2*pad,last)};
        let y=if span==0 {height/2} else {pad+mul_div(i64::from(high-price),height-2*pad,span)};
        (x,y)
    };
    let points=prices.iter().enumerate().map(|(index,price)|{let (x,y)=at(index,*price);format!("{x},{y}")}).collect::<Vec<_>>().join(" ");
    let (x,y)=at(prices.len()-1,*prices.last().expect("a market has a price for the first week"));
    format!("<svg class=\"spark\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" role=\"img\" aria-label=\"{said}\"><title>{said}</title><polyline points=\"{points}\"/><circle cx=\"{x}\" cy=\"{y}\" r=\"{radius}\"/></svg>",said=escape(said))
}

/// What a later moment's economy added to an earlier one's: every count and flow as the
/// difference, the purses as they stood at each end, and the prices of the weeks between.
fn since(now:&Economy,then:&Economy)->Economy {
    let less=|line:&economy::Count,known:&[economy::Count]|economy::Count {label:line.label.clone(),amount:line.amount.saturating_sub(known.iter().find(|known|known.label==line.label).map_or(0,|known|known.amount))};
    let flow=|now:&economy::Flow,then:&economy::Flow|economy::Flow {total:now.total.saturating_sub(then.total),parts:now.parts.iter().map(|part|less(part,&then.parts)).filter(|part|part.amount>0).collect()};
    Economy {
        tallies:now.tallies.iter().map(|tally|economy::Tally {title:tally.title,counts:tally.counts,lines:tally.lines.iter().map(|line|less(line,then.tallies.iter().find(|known|known.title==tally.title).map_or(&[][..],|known|&known.lines))).collect()}).collect(),
        spent:flow(&now.spent,&then.spent),earned:flow(&now.earned,&then.earned),
        began_with:then.held,held:now.held,estates_held:now.estates_held,
        markets:now.markets.iter().map(|market|{
            let weeks=then.markets.iter().find(|known|known.location==market.location).and_then(|known|known.stocks.first()).map_or(0,|(_,prices)|prices.len().saturating_sub(1));
            economy::Market {location:market.location,stocks:market.stocks.iter().map(|(stock,prices)|(*stock,prices[weeks.min(prices.len().saturating_sub(1))..].to_vec())).collect()}
        }).collect(),
    }
}

impl Ctx<'_> {
    pub(super) fn economy(&self)->&Economy {self.economy.get_or_init(||economy::economy(&self.saved.world,&self.saved.content))}
    /// Each town's price for a unit of each stock: a row to a stock, a column to a town.
    fn prices(&self,economy:&Economy)->String {
        let Some(first)=economy.markets.first() else {return String::new();};
        let weeks=first.stocks.first().map_or(0,|(_,prices)|prices.len());
        let mut out=format!("<article class=\"econ\"><h3>Town prices for stock</h3><p class=\"field-by\">{} for a unit in a shop, before haggling, over {weeks} week{}; the figure is this week's.</p><table class=\"prices\"><thead><tr><td></td>",self.mention_as(Word::Col,"Col"),if weeks==1 {""} else {"s"});
        for market in &economy.markets {write!(out,"<th scope=\"col\">{}</th>",self.mention(Ref::Location(market.location))).expect("string write");}
        out.push_str("</tr></thead><tbody>");
        for (row,(stock,_)) in first.stocks.iter().enumerate() {
            let all=||economy.markets.iter().flat_map(|market|market.stocks[row].1.iter().copied());
            let (low,high)=(all().min().expect("a market has prices"),all().max().expect("a market has prices"));
            write!(out,"<tr><th scope=\"row\">{}</th>",stock.name()).expect("string write");
            for market in &economy.markets {
                let prices=&market.stocks[row].1;
                let said=format!("{} in {}, week by week: {}",stock.name(),self.label(Ref::Location(market.location)),prices.iter().map(u32::to_string).collect::<Vec<_>>().join(", "));
                write!(out,"<td>{}<span class=\"bar-value\">{}</span></td>",spark(prices,low,high,&said),prices.last().expect("a market has a price for the first week")).expect("string write");
            }
            out.push_str("</tr>");
        }
        out.push_str("</tbody></table></article>");
        out
    }
    /// The economy as a section of the story, or nothing in a world where nothing changed hands.
    pub(super) fn economy_section(&self,anchor:&str)->String {
        let economy=self.economy();
        if economy.is_quiet() {return String::new();}
        let col=self.mention(Word::Col);
        // One economy as its sentence and its cards: `began` says what the purses' first figure is of.
        let told=|economy:&Economy,began:&str,entered:&str|{
            let mut out=format!("<p class=\"note\">{began} {} {col} in its purses. {} more came in and {} went out for good; purses hold {}, including {} in estates.</p><div class=\"econ-grid\">",
                grouped(economy.began_with),grouped(economy.earned.total),grouped(economy.spent.total),grouped(economy.held),grouped(economy.estates_held));
            for tally in &economy.tallies {out.push_str(&bars(tally));}
            if economy.spent.total>0 {write!(out,"<article class=\"econ\"><h3>Where the col went</h3><p class=\"field-by\">{} {col} paid to shops, inns, landlords and stations: none of it came back.</p>{}</article>",grouped(economy.spent.total),parts(&economy.spent,true)).expect("string write");}
            if economy.earned.total>0 {write!(out,"<article class=\"econ\"><h3>Where the col came from</h3><p class=\"field-by\">{} {col} that entered the world {entered}.</p>{}</article>",grouped(economy.earned.total),parts(&economy.earned,false)).expect("string write");}
            out.push_str(&self.prices(economy));
            out.push_str("</div>");out
        };
        let mut out=format!("<section id=\"{anchor}\" class=\"economy\"><p class=\"label\">The world at work</p><h2>Economy</h2>");
        // A later tab tells the stretch since the floor before fell, and keeps the whole run behind a disclosure.
        match &self.before {
            Some(before)=>write!(out,"{}<details class=\"more\"><summary>The whole run</summary>{}</details>",told(&since(economy,&before.economy),&format!("When floor {} fell the world had",before.floor),"since then"),told(economy,"The world began with","after its first day")).expect("string write"),
            None=>out.push_str(&told(economy,"The world began with","after its first day")),
        }
        out.push_str("</section>");
        out
    }
}

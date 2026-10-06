//! The economy at a glance: a small section of plain bars and lines under the board.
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
use super::{escape,grouped,Tab};

/// The page address of the section in a tab: bare in the last tab, under the tab's name in an earlier one.
pub(super) fn anchor(tab:&Tab)->String {if tab.last {"economy".into()} else {format!("{}/economy",tab.key)}}

/// The section's place among the guide's links into the story, where there is one.
pub(super) fn nav(ctx:&Ctx,tab:&Tab)->String {
    if ctx.economy().is_quiet() {return String::new();}
    let anchor=anchor(tab);
    format!("<li><a href=\"#{anchor}\" data-chapter=\"{anchor}\">The economy at a glance</a></li>")
}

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
    // The parts together: the world's total, or more than it where the records disagree.
    let whole=flow.total+flow.over;
    if split {
        let said=flow.parts.iter().map(|part|format!("{} {}",part.label,share(part.amount,whole))).collect::<Vec<_>>().join(", ");
        write!(out,"<div class=\"stack\" role=\"img\" aria-label=\"{}\">",escape(&said)).expect("string write");
        for (index,part) in flow.parts.iter().enumerate() {
            write!(out,"<span data-series=\"{}\" style=\"flex-grow:{}\" title=\"{}: {} col ({})\"></span>",index+1,part.amount,escape(&part.label),grouped(part.amount),share(part.amount,whole)).expect("string write");
        }
        out.push_str("</div>");
    }
    out.push_str("<ul class=\"legend\">");
    for (index,part) in flow.parts.iter().enumerate() {
        let key=if split {format!("<i data-series=\"{}\" aria-hidden=\"true\"></i>",index+1)} else {String::new()};
        write!(out,"<li>{key}<span>{}</span><b>{} col</b><small>{}</small></li>",escape(&part.label),grouped(part.amount),share(part.amount,whole)).expect("string write");
    }
    out.push_str("</ul>");
    if flow.over>0 {write!(out,"<p class=\"field-by\">The records disagree: these parts come to {} col more than the {} the world counted.</p>",grouped(flow.over),grouped(flow.total)).expect("string write");}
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
        let mut out=format!("<section id=\"{anchor}\" class=\"economy\"><p class=\"label\">The world at work</p><h2>The economy at a glance</h2><p class=\"note\">The world began with {} {col} in its purses. {} more came in and {} went out for good; the living hold {}.</p><div class=\"econ-grid\">",
            grouped(economy.began_with),grouped(economy.earned.total),grouped(economy.spent.total),grouped(economy.held));
        for tally in &economy.tallies {out.push_str(&bars(tally));}
        if economy.spent.total>0 {write!(out,"<article class=\"econ\"><h3>Where the col went</h3><p class=\"field-by\">{} {col} paid to shops, inns, landlords and stations: none of it came back.</p>{}</article>",grouped(economy.spent.total),parts(&economy.spent,true)).expect("string write");}
        if economy.earned.total>0 {write!(out,"<article class=\"econ\"><h3>Where the col came from</h3><p class=\"field-by\">{} {col} that entered the world after its first day.</p>{}</article>",grouped(economy.earned.total),parts(&economy.earned,false)).expect("string write");}
        out.push_str(&self.prices(economy));
        out.push_str("</div></section>");
        out
    }
}

//! What a person holds, needs and can spare of the bulk stocks and of a bill's parts,
//! reckoned from their own view. Resolvers and decisions share these.
use a2_base::ids::*;
use a2_base::fixed::mul_div;
use a2_base::Stock;
use a2_content::runtime::FactName;
use a2_content::{ItemKind, Need};
use a2_content::Content;
use a2_protocol::{CommitmentState, Good, ObligationDuty, ObligationState};
use crate::view::AgentView;

/// How many of a thing someone holds as the thing itself: what the pantry has of an
/// ingredient at any grade, and otherwise the stack.
fn held_items(view:&AgentView<'_>,content:&Content,kind:ItemKindId)->u32 {
    if content.items.get(kind.index()).is_some_and(|item|item.kind==ItemKind::Ingredient) {return view.me.larder.pantry.iter().filter(|held|held.kind==kind).map(|held|u32::from(held.qty)).sum();}
    view.me.inventory.iter().filter(|entry|entry.kind==kind).map(|entry|u32::from(entry.qty)).sum()
}
/// What someone still lacks of each line of a bill, in the bill's order and counted in
/// the line's own thing. Bulk is paid from its stock by its worth, and two lines of one
/// stock are owed together.
pub fn bill_short(view:&AgentView<'_>,content:&Content,needs:&[(ItemKindId,u16)])->Vec<(ItemKindId,u16)> {
    let mut left=view.me.making.stocks.map(u32::from);
    needs.iter().filter_map(|&(kind,qty)|{
        let missing=match content.need(kind,qty) {
            Need::Stock(stock,amount)=>{
                let paid=left[stock.index()].min(u32::from(amount));
                left[stock.index()]-=paid;
                let worth=i64::from(content.material(kind).expect("bulk has a worth").worth.max(1));
                u32::try_from(mul_div(i64::from(u32::from(amount)-paid)+worth-1,1,worth)).expect("no more than was asked")
            },
            Need::Items(..)=>u32::from(qty).saturating_sub(held_items(view,content,kind)),
        };
        (missing>0).then(||(kind,u16::try_from(missing).expect("no more than was asked")))
    }).collect()
}
/// What is handed over to pay `qty` of `kind`: so much of its stock where it is bulk,
/// and otherwise the things themselves.
pub fn good_for(content:&Content,kind:ItemKindId,qty:u16)->Good {
    match content.need(kind,qty) {Need::Stock(stock,amount)=>Good::Stock {stock,amount},Need::Items(..)=>Good::Items {kind,qty}}
}
/// What a unit of a stock costs someone and what it fetches them: the prices of the
/// town they stand in, or else the last price they carried away from one, or else what
/// the first town of the pack ordinarily charges.
pub fn stock_worth(view:&AgentView<'_>,content:&Content,stock:Stock)->(u32,u32) {
    if let Some(market)=&view.here.life.market {return (market.buy[stock.index()],market.sell[stock.index()]);}
    let remembered=content.runtime.fact(FactName::StockPrice).and_then(|kind|view.beliefs.iter().filter(|held|held.fact.kind==kind&&held.fact.b==stock.index() as u32).max_by_key(|held|(held.learned,held.fact.a)))
        .and_then(|held|u32::try_from(held.value).ok());
    let charged=remembered.or_else(||content.stock_markets.first().map(|market|u32::from(market.prices[stock.index()]))).unwrap_or(0);
    (charged,u32::try_from(mul_div(i64::from(charged),1000-i64::from(content.materials_rules.stock_spread),1000)).expect("a price fits"))
}
/// The units of each stock a bill comes to.
pub fn bill_stocks(content:&Content,needs:&[(ItemKindId,u16)])->[u32;5] {
    let mut owed=[0u32;5];
    for &(kind,qty) in needs {if let Need::Stock(stock,amount)=content.need(kind,qty) {owed[stock.index()]+=u32::from(amount);}}
    owed
}
/// Whether someone deals in bulk for a living: they buy it of whoever brings it in to
/// sell on to whoever will burn it.
pub fn deals_in_bulk(view:&AgentView<'_>,content:&Content)->bool {
    content.runtime.career(a2_content::runtime::CareerName::Merchant).is_some_and(|career|view.mind.career==Some(career))
}
/// What a unit of a stock changes hands for between two people, where a shop charges
/// `buy` for it and pays `sell`. Whoever will burn it pays the holder as much under the
/// shop's price as a maker asks for their own work, and a dealer who means to sell it on
/// pays whoever brings it in that same part of the shop's price over what the shop would
/// have paid: the bringer and the burner both do better than at the counter, and what
/// lies between is the dealer's.
pub fn bulk_price(content:&Content,buy:u32,sell:u32,to_dealer:bool)->u32 {
    let under=i64::from(content.crafting.maker_discount.min(1000));
    let price=if to_dealer {i64::from(sell)+mul_div(i64::from(buy),1000-under,1000)}else{mul_div(i64::from(buy),under,1000)};
    u32::try_from(price.max(1)).expect("a price fits")
}
/// The units of each stock someone has a use for themself: what the next tempering of
/// their weapon asks for, or what they have promised to hand over and the work they
/// have taken on, whichever is more, and beside that what a maker lays by for their craft.
pub fn stock_needed(view:&AgentView<'_>,content:&Content)->[u32;5] {
    let fuel=|recipe:Option<&a2_content::RecipeDef>|{let mut asked=[0u32;5];for &(stock,amount) in recipe.map_or(&[][..],|recipe|recipe.fuel.as_slice()) {asked[stock.index()]+=u32::from(amount);}asked};
    let own=fuel(crate::craft::next_tempering(view,content));
    let mut owed=[0u32;5];
    for commitment in view.commitments.iter().filter(|commitment|matches!(commitment.state,CommitmentState::Proposed|CommitmentState::Accepted|CommitmentState::Active)) {
        for duty in commitment.obligations.iter().filter(|duty|duty.player==view.me.id&&duty.state==ObligationState::Pending) {
            match &duty.duty {
                ObligationDuty::Give {goods}=>for good in &goods.goods {if let Good::Stock {stock,amount}=good {owed[stock.index()]+=u32::from(*amount);}},
                ObligationDuty::Make {recipe,..} if commitment.state!=CommitmentState::Proposed=>for (owed,asked) in owed.iter_mut().zip(fuel(content.recipes.get(recipe.index()))) {*owed+=asked;},
                _=>{},
            }
        }
    }
    let craft=crate::craft::craft_stocks(view,content);
    std::array::from_fn(|stock|own[stock].max(owed[stock])+craft[stock])
}
/// The units of each stock someone keeps back from a shop: what they have a use for, and
/// for a dealer all of it, since a shop pays less for it than anyone else would.
pub fn stock_kept(view:&AgentView<'_>,content:&Content)->[u32;5] {
    if deals_in_bulk(view,content) {return [u32::MAX;5];}
    stock_needed(view,content)
}
/// The units of each stock someone holds beyond what they keep back from a shop.
pub fn stock_spare(view:&AgentView<'_>,content:&Content)->[u32;5] {
    let kept=stock_kept(view,content);
    std::array::from_fn(|stock|u32::from(view.me.making.stocks[stock]).saturating_sub(kept[stock]))
}
/// The units of each stock someone holds beyond what they have a use for: what another
/// person may have of them.
pub fn stock_to_part_with(view:&AgentView<'_>,content:&Content)->[u32;5] {
    let needed=stock_needed(view,content);
    std::array::from_fn(|stock|u32::from(view.me.making.stocks[stock]).saturating_sub(needed[stock]))
}


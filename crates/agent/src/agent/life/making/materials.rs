//! What bulk, keys, books and chests would have a person do now: read what they hold
//! and can follow, pass on a book they have no more use for, take an errand worth
//! taking, go after a key they have promised or want, ask a hunter for one, walk to a
//! chest they know of and can open, and teach what they know.

use a2_base::ids::*;
use a2_base::SimTime;
use a2_content::runtime::{CareerName, Condition, FactName, SkillName, TraitName};
use a2_content::stats::Stat;
use a2_content::{BookDef, Content, ItemKind, Origin};
use a2_protocol::{Act, Action, Bundle, CommitmentState, CommitmentStatus, Good, ObligationDuty, ObligationState, Proposal, Window};
use crate::agent::life::Candidate;
use crate::agent::{belief, bill_short, bulk_price, can_propose, deals_in_bulk, fact_kind, now, occupation_of, risk, route, stock_to_part_with, trait_value, uncommitted_col, Deliberation};
use crate::view::AgentView;

fn proficiency(view:&AgentView<'_>,skill:SkillId)->Option<u16> {view.me.skills.iter().find(|held|held.skill==skill).map(|held|held.proficiency.get())}
fn follows(view:&AgentView<'_>,book:&BookDef)->bool {book.craft.is_none_or(|craft|proficiency(view,craft).is_some_and(|held|held>=book.min_proficiency))}
fn knows(view:&AgentView<'_>,recipe:RecipeId)->bool {view.me.making.recipes.binary_search(&recipe).is_ok()}
fn teaches_new(view:&AgentView<'_>,book:&BookDef)->bool {book.teaches.iter().any(|recipe|!knows(view,*recipe))}
fn holds(view:&AgentView<'_>,kind:ItemKindId)->u32 {view.me.inventory.iter().filter(|entry|entry.kind==kind).map(|entry|u32::from(entry.qty)).sum()}
fn leans(view:&AgentView<'_>,content:&Content,name:TraitName)->bool {trait_value(view,content,name)>=i32::from(content.materials_rules.leaning)}
/// What a book is worth between two people: what a shop asks for it, or failing that
/// what the item itself is priced at.
pub(in crate::agent) fn book_worth(content:&Content,book:&BookDef)->u32 {
    let item=&content.items[book.item.index()];
    u32::from(book.price.unwrap_or(0)).max(u32::from(item.buy_price)).max(u32::from(item.sell_price))
}
/// Whether someone is believed to practise a craft: known to be good enough at it for
/// `floor`, or known to follow a career that keeps the craft slotted.
fn practises(view:&AgentView<'_>,content:&Content,player:PlayerId,craft:SkillId,floor:u16)->bool {
    belief(view,content,FactName::PlayerSkill,player.0,u32::from(craft.0)).is_some_and(|held|held.value>0&&held.value>=i32::from(floor))
        ||occupation_of(view,player).is_some_and(|career|content.careers[career.index()].slot==Some(craft))
}
fn refused_me(view:&AgentView<'_>,player:PlayerId)->bool {
    view.relationships.with(player).is_some_and(|edge|edge.memories.iter().any(|memory|memory.class.refused_my_proposal))
}
fn friend(view:&AgentView<'_>,player:PlayerId)->bool {view.relationships.is_friend(player)}
fn open(commitment:&CommitmentStatus)->bool {matches!(commitment.state,CommitmentState::Proposed|CommitmentState::Accepted|CommitmentState::Active)}
/// The keys the person's next tempering asks for, as their weapon stands: those its
/// recipe names, and where it is work that asks for one of the floor's tempering keys
/// and they carry none, each of those, since any one of them will do.
fn tempering(view:&AgentView<'_>,content:&Content)->Vec<(ItemKindId,u16)> {
    let Some(recipe)=crate::agent::craft::next_tempering(view,content) else {return Vec::new();};
    let (mut keys,any)=(recipe.keys.clone(),content.tempering_keys());
    if content.asks_tempering_key(recipe)&&!any.iter().any(|key|holds(view,*key)>0) {keys.extend(any.into_iter().map(|key|(key,1)));}
    keys
}
/// Whether the person means to temper their weapon: only then is its bill worth buying toward.
fn means_to_temper(view:&AgentView<'_>,content:&Content)->bool {
    view.mind.goals.iter().any(|goal|content.runtime.goal_complete(goal.kind)==Condition::WeaponPlusAtLeast)
}

/// What a lesson is worth to whoever is offered it: something for a recipe they could
/// follow and do not know, by what its book would cost them, less the fee.
pub(in crate::agent) fn lesson_value(view:&AgentView<'_>,content:&Content,recipe:RecipeId,fee:u32,from:Option<PlayerId>)->i32 {
    let Some(def)=content.recipes.get(recipe.index()) else {return content.agent_scoring.lesson_refused_value;};
    // A home recipe from family is theirs to cook, craft or none.
    let handed=content.home_recipe(def)&&from.is_some_and(|from|super::family::family(view,from));
    let able=handed||match content.book_of(recipe) {Some(book)=>follows(view,book),None=>proficiency(view,def.craft).is_some()};
    if knows(view,recipe)||!able||fee>uncommitted_col(view) {return content.agent_scoring.lesson_refused_value;}
    let worth=content.book_of(recipe).map_or(u32::from(content.materials_rules.lesson_fee),|book|book_worth(content,book));
    i32::try_from((i64::from(worth)-i64::from(fee)).clamp(-i64::from(content.agent_scoring.lesson_surplus_limit),i64::from(content.agent_scoring.lesson_surplus_limit))).expect("clamped")+content.agent_scoring.lesson_surplus_bonus
}
/// What the loan of a book is worth to whoever is offered it: a good deal if they
/// could read it and learn from it, and nothing they want otherwise.
pub(in crate::agent) fn loan_value(view:&AgentView<'_>,content:&Content,item:ItemId)->i32 {
    let offered=view.commitments.iter().flat_map(|commitment|&commitment.offered_items).find(|offered|offered.item==item).map(|offered|offered.kind);
    match offered.and_then(|kind|content.book(kind)) {Some(book) if follows(view,book)&&teaches_new(view,book)=>content.agent_scoring.useful_book_loan_value,_=>content.agent_scoring.unwanted_book_loan_value}
}

pub(super) fn candidates(view:&Deliberation,content:&Content)->Vec<Candidate> {
    let mut offered=Vec::new();
    // A pack that has no rules for any of this has nothing to do about it.
    if content.materials_rules.third_slot_level==0&&content.books.is_empty()&&content.keys.is_empty()&&content.chests.is_empty()&&content.stock_markets.is_empty()&&content.errands.is_empty() {return offered;}
    books(view,content,&mut offered);
    third_slot(view,content,&mut offered);
    errands(view,content,&mut offered);
    buy_stock(view,content,&mut offered);
    sell_bulk(view,content,&mut offered);
    keys(view,content,&mut offered);
    chests(view,content,&mut offered);
    teach(view,content,&mut offered);
    offered
}

/// A book in hand that can be followed is read. One that cannot be used, or has been
/// read, or is a second copy, is the holder's to dispose of as they are inclined: the
/// greedy sell it, the warm lend it to a friend, the curious copy what may be copied,
/// and anyone sells a copy they have no need of or a read book any shop could replace.
/// What is left is a book the world holds a counted few of, and that is kept.
fn books(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    if content.books.is_empty() {return;}
    let safe=content.locations[view.me.location.index()].safe;
    let mut last=None;
    for entry in view.me.inventory.iter() {
        let (Some(item),Some(book))=(entry.item,content.book(entry.kind)) else {continue;};
        if follows(view,book)&&teaches_new(view,book) {offered.push(Candidate {score:content.agent_scoring.read_book_priority,acts:vec![Act::Read {item}],action:None});return;}
        // One copy of a kind is enough to decide about at a time.
        if last.replace(entry.kind)==Some(entry.kind) {continue;}
        // Lent to them: it goes back when the loan settles, and is not theirs to pass on.
        if view.commitments.iter().any(|commitment|open(commitment)&&matches!(commitment.proposal,Proposal::Loan {item:lent,..} if lent==item)) {continue;}
        let Some(craft)=book.craft else {continue;};
        let spare=holds(view,entry.kind)>1;
        // A book for a craft they practise but cannot follow yet is kept until they can.
        if !spare&&proficiency(view,craft).is_some()&&teaches_new(view,book) {continue;}
        let reader=view.here.players.iter().map(|player|player.player).filter(|player|*player!=view.me.id&&!refused_me(view,*player))
            .find(|player|practises(view,content,*player,craft,book.min_proficiency));
        // A book of which any number exist is, once read, only a thing to sell, unless a friend could use it.
        let done=book.copies.is_none()&&!teaches_new(view,book);
        let lends=leans(view,content,TraitName::Sociability)&&safe&&reader.is_some_and(|player|friend(view,player));
        if (spare||leans(view,content,TraitName::Greed)||done&&!lends)&&let Some(buyer)=reader {
            let price=u32::try_from(a2_base::fixed::mul_div(i64::from(book_worth(content,book)),i64::from(content.materials_rules.book_resale),1000).max(1)).expect("a price fits");
            let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Item {item}]},want:Bundle {goods:vec![Good::Col {amount:price}]},at:view.me.location,window:crate::agent::window(view,content)};
            if can_propose(view,content,buyer,&proposal) {offered.push(Candidate {score:content.agent_scoring.pass_on_book_priority,acts:vec![Act::Propose {to:buyer,proposal,via:None}],action:None});return;}
        } else if lends&&let Some(borrower)=reader {
            let proposal=Proposal::Loan {item,at:view.me.location,window:Window {start:now(view),end:now(view).plus_minutes(u32::from(content.materials_rules.loan_minutes))}};
            if can_propose(view,content,borrower,&proposal) {offered.push(Candidate {score:content.agent_scoring.pass_on_book_priority,acts:vec![Act::Propose {to:borrower,proposal,via:None}],action:None});return;}
        } else if leans(view,content,TraitName::Curiosity)&&safe&&!spare&&book.copies.is_none()&&!teaches_new(view,book)
            &&let Some(page)=content.items.iter().find(|kind|kind.kind==ItemKind::Page)&&holds(view,page.id)>0 {
            // Someone who has read a book and has the patience makes a second copy of it.
            offered.push(Candidate {score:content.agent_scoring.pass_on_book_priority,acts:Vec::new(),action:Some(Action::CopyGuide {item})});return;
        }
    }
    // A shop's book for a craft they practise, which would teach them something, is worth a share of what they have to spare.
    // The book of the craft they live by is worth all of it: without it they have no trade.
    let spare=crate::agent::life::means(view,content).spare();
    let budget=u32::try_from(a2_base::fixed::mul_div(i64::from(spare),i64::from(content.materials_rules.purchase_share),1000)).expect("no more than is held");
    let trade=crate::agent::craft::own_craft(view,content);
    for vendor in &view.here.vendors {
        for quote in &vendor.stock {
            let Some(book)=content.book(quote.kind) else {continue;};
            if book.craft.is_none()||!follows(view,book)||!teaches_new(view,book)||quote.buy_price>(if book.craft==trade {spare} else {budget})||holds(view,quote.kind)>0 {continue;}
            offered.push(Candidate {score:content.agent_scoring.buy_book_priority,acts:vec![Act::Buy {vendor:vendor.vendor,item:quote.kind,qty:1}],action:None});return;
        }
    }
}

/// The third slot goes to the craft of a book in hand, or to Searching for someone who
/// knows of a chest or is curious by nature, or to Gardening for someone with a garden of
/// their own to work. Anyone else keeps it free.
fn third_slot(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    let opens=content.materials_rules.third_slot_level;
    if opens==0||view.me.level<opens||view.me.skills.iter().any(|held|held.slot==2) {return;}
    let free=|skill:SkillId|proficiency(view,skill).is_none();
    let craft=view.me.inventory.iter().filter(|entry|entry.item.is_some()).filter_map(|entry|content.book(entry.kind)).filter_map(|book|book.craft).find(|craft|free(*craft));
    let searching=content.runtime.skill(SkillName::Searching).filter(|skill|free(*skill)).filter(|_|known_chests(view,content).next().is_some()||leans(view,content,TraitName::Curiosity));
    let gardening=content.runtime.skill(SkillName::Gardening).filter(|skill|free(*skill)).filter(|_|view.me.making.plots.iter().any(|plot|plot.rent==0));
    if let Some(skill)=craft.or(searching).or(gardening) {offered.push(Candidate {score:content.agent_scoring.third_skill_slot_priority,acts:vec![Act::SetSkillSlot {slot:2,skill}],action:None});}
}

/// The keys the person is after for themself and does not hold: for the next tempering
/// of their weapon, for a quest they have taken, or for a piece their own craft would
/// make if they had it.
fn wanted_keys<'a>(view:&'a AgentView<'_>,content:&'a Content)->impl Iterator<Item=(ItemKindId,u16)>+'a {
    tempering(view,content).into_iter().filter(|_|means_to_temper(view,content)).chain(view.me.quests.iter().filter(|quest|quest.accepted&&!quest.completed).map(|quest|(quest.needs.kind,quest.needs.qty)))
        .chain(crate::agent::craft::craft_keys(view,content))
        .filter(|(kind,qty)|content.key(*kind).is_some()&&holds(view,*kind)<u32::from(*qty))
}

/// An errand offered here is taken by whoever already holds what it asks, or wants
/// what it gives: a book they could learn from, or a key they are after.
fn errands(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    if content.errands.is_empty() {return;}
    for quest in view.here.quest_givers.iter().filter(|quest|!quest.accepted&&!quest.completed) {
        let Some(errand)=content.errand(quest.quest) else {continue;};
        let learns=errand.reward_book.and_then(|book|content.book(book)).is_some_and(|book|book.craft.is_some_and(|craft|proficiency(view,craft).is_some())&&teaches_new(view,book));
        let sought=errand.reward_key.is_some_and(|key|wanted_keys(view,content).any(|(wanted,_)|wanted==key));
        // Anyone else does it for what it pays, if they hold what it asks and a shop would give less for that.
        let asked:u64=errand.needs.iter().map(|&(kind,qty)|match crate::agent::good_for(content,kind,qty) {Good::Stock {stock,amount}=>u64::from(crate::agent::stock_worth(view,content,stock).1)*u64::from(amount),_=>u64::from(content.items[kind.index()].sell_price)*u64::from(qty)}).sum();
        let pays=u64::from(errand.reward_col)+[errand.reward_book,errand.reward_key,errand.reward_ingredient].into_iter().flatten().map(|kind|u64::from(content.items[kind.index()].sell_price)).sum::<u64>();
        if learns||sought||pays>asked&&bill_short(view,content,&errand.needs).is_empty() {offered.push(Candidate {score:content.agent_scoring.take_errand_priority,acts:vec![Act::TakeQuest {quest:quest.quest}],action:None});return;}
    }
}

/// The units of a stock the person's pack still has room for, as they know their own
/// pack: what is left of the place their holding of it has begun, and a place's worth
/// for every place still free.
fn bulk_room(view:&Deliberation,content:&Content,stock:a2_base::Stock)->u32 {
    let per=u32::from(content.household.places.stock);
    if content.apothecary.pack_places==0||per==0 {return u32::MAX;}
    let held=u32::from(view.me.making.stocks[stock.index()]);
    (held.div_ceil(per)*per-held).saturating_add(u32::from(view.me.pack.places.saturating_sub(view.me.pack.used)).saturating_mul(per))
}

/// Someone who means to temper their weapon and is short only of bulk buys the rest by
/// the unit where a town sells it, out of a share of what they have to spare.
fn buy_stock(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    let (Some(market),Some(vendor))=(&view.here.life.market,view.here.vendors.first()) else {return;};
    let budget=a2_base::fixed::mul_div(i64::from(crate::agent::life::means(view,content).spare()),i64::from(content.materials_rules.purchase_share),1000);
    let tempering=crate::agent::craft::next_tempering(view,content).filter(|_|means_to_temper(view,content)).map(|recipe|crate::agent::craft::shortfall(view,content,recipe)).filter(|short|short.other==0&&short.total()>0);
    // Whoever deals in bulk and is here is asked first: they ask less than the shop does.
    // One ask is out at a time, and after an ask that came to nothing the shop will do.
    let wanted=tempering.or_else(||crate::agent::craft::fuel_wanted(view,content).map(|recipe|crate::agent::craft::shortfall(view,content,recipe))).and_then(|short|short.stock());
    let asking=|commitment:&CommitmentStatus|commitment.proposer==view.me.id&&open(commitment)&&matches!(&commitment.proposal,Proposal::Exchange {want,..} if want.goods.iter().any(|good|matches!(good,Good::Stock {..})));
    if view.commitments.iter().any(asking) {return;}
    if let Some((stock,missing))=wanted&&view.failures.is_empty()&&!deals_in_bulk(view,content)&&let Some(dealer)=dealer_here(view,content) {
        let each=i64::from(bulk_price(content,market.buy[stock.index()],market.sell[stock.index()],false));
        let amount=i64::from(missing).min(budget/each).min(i64::from(bulk_room(view,content,stock)));
        if let Ok(amount)=u16::try_from(amount)&&amount>0 {
            let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount:u32::try_from(each*i64::from(amount)).expect("a price fits")}]},want:Bundle {goods:vec![Good::Stock {stock,amount}]},at:view.me.location,window:crate::agent::window(view,content)};
            if can_propose(view,content,dealer,&proposal) {offered.push(Candidate {score:content.agent_scoring.ask_stock_dealer_priority,acts:vec![Act::Propose {to:dealer,proposal,via:None}],action:None});return;}
        }
    }
    if let Some(short)=tempering {
        let mut cost=0u64;let mut acts=Vec::new();
        for stock in a2_base::Stock::ALL.iter().copied().filter(|stock|short.fuel[stock.index()]>0) {
            let Ok(amount)=u16::try_from(short.fuel[stock.index()]) else {return;};
            cost+=u64::from(market.buy[stock.index()])*u64::from(amount);
            acts.push(Act::BuyStock {vendor:vendor.vendor,stock,amount});
        }
        if i64::try_from(cost).is_ok_and(|cost|cost<=budget) {offered.push(Candidate {score:content.agent_scoring.buy_stock_priority,acts,action:None});}
        return;
    }
    // A maker lays in what the next piece worth making is short of, a stock at a time and
    // as far as the share runs: fuel bought a little each day is still a piece made.
    let Some(short)=crate::agent::craft::fuel_wanted(view,content).map(|recipe|crate::agent::craft::shortfall(view,content,recipe)) else {return;};
    let Some((stock,missing))=short.stock() else {return;};
    let price=i64::from(market.buy[stock.index()]);
    if price<=0 {return;}
    let amount=i64::from(missing).min(budget/price).min(i64::from(bulk_room(view,content,stock)));
    if let Ok(amount)=u16::try_from(amount)&&amount>0 {offered.push(Candidate {score:content.agent_scoring.buy_stock_priority,acts:vec![Act::BuyStock {vendor:vendor.vendor,stock,amount}],action:None});}
}

/// Someone here who is believed to deal in bulk for a living and has not turned the person down.
fn dealer_here(view:&AgentView<'_>,content:&Content)->Option<PlayerId> {
    let merchant=content.runtime.career(CareerName::Merchant)?;
    view.here.players.iter().map(|seen|seen.player).filter(|player|*player!=view.me.id&&!refused_me(view,*player))
        .filter(|player|occupation_of(view,*player)==Some(merchant)).min()
}
/// Whether someone is believed to follow a craft that burns a stock.
fn burns(view:&AgentView<'_>,content:&Content,player:PlayerId,stock:a2_base::Stock)->bool {
    occupation_of(view,player).and_then(|career|content.careers[career.index()].slot)
        .is_some_and(|craft|content.recipes.iter().any(|recipe|recipe.craft==craft&&!content.bespoke(recipe)&&recipe.fuel.iter().any(|(asked,_)|*asked==stock)))
}

/// Bulk a person has no use for goes to another person before it goes to a shop, in a
/// safe place and a small load at a time: to a maker here whose craft burns it, or else,
/// from anyone who is not a dealer themself, to a dealer here. One offer is out at a time.
fn sell_bulk(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    if content.stock_markets.is_empty()||!content.locations[view.me.location.index()].safe||!view.failures.is_empty() {return;}
    let offering=|commitment:&CommitmentStatus|commitment.proposer==view.me.id&&open(commitment)&&matches!(&commitment.proposal,Proposal::Exchange {give,..} if give.goods.iter().any(|good|matches!(good,Good::Stock {..})));
    if view.commitments.iter().any(offering) {return;}
    let dealer=if deals_in_bulk(view,content) {None} else {dealer_here(view,content)};
    // A small load is what goes to one place of a pack.
    let load=u32::from(content.household.places.stock.max(1));
    for (stock,spare) in a2_base::Stock::ALL.iter().copied().zip(stock_to_part_with(view,content)).filter(|(_,spare)|*spare>0) {
        let (buy,sell)=crate::agent::stock_worth(view,content,stock);
        let maker=view.here.players.iter().map(|seen|seen.player).filter(|player|*player!=view.me.id&&!refused_me(view,*player)&&burns(view,content,*player,stock)).min();
        let Some((to,each))=maker.map(|maker|(maker,bulk_price(content,buy,sell,false))).or_else(||dealer.map(|dealer|(dealer,bulk_price(content,buy,sell,true)))) else {continue;};
        let amount=u16::try_from(spare.min(load)).expect("a small load");
        let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Stock {stock,amount}]},want:Bundle {goods:vec![Good::Col {amount:each*u32::from(amount)}]},at:view.me.location,window:crate::agent::window(view,content)};
        if can_propose(view,content,to,&proposal) {offered.push(Candidate {score:content.agent_scoring.sell_bulk_stock_priority,acts:vec![Act::Propose {to,proposal,via:None}],action:None});return;}
    }
}

/// Where a key is believed to come from, if it is somewhere the person would go and knows the way to.
fn source(view:&Deliberation,content:&Content,key:ItemKindId)->Option<LocationId> {
    let held=belief(view,content,FactName::KeySource,u32::from(key.0),0)?;
    let location=LocationId(u16::try_from(held.value).ok()?);
    (location.index()<content.locations.len()&&risk(view,content,location)<=0&&route(view,content,location).is_some()).then_some(location)
}
/// The keys this person has promised and does not hold, each with the promise.
fn promised<'a>(view:&'a AgentView<'_>,content:&'a Content)->impl Iterator<Item=(&'a CommitmentStatus,ItemKindId)>+'a {
    view.commitments.iter().filter(|commitment|matches!(commitment.state,CommitmentState::Accepted|CommitmentState::Active)).flat_map(move |commitment|{
        commitment.obligations.iter().filter(|duty|duty.player==view.me.id&&duty.state==ObligationState::Pending).filter_map(|duty|match &duty.duty {ObligationDuty::Give {goods}=>Some(goods),_=>None})
            .flat_map(|bundle|&bundle.goods).filter_map(move |good|match good {Good::Items {kind,qty} if content.key(*kind).is_some()&&holds(view,*kind)<u32::from(*qty)=>Some((commitment,*kind)),_=>None})
    })
}
/// Whether the person could be asked for a key they do not hold: they know where it
/// comes from and would go there.
pub(in crate::agent) fn could_hunt(view:&Deliberation,content:&Content,key:ItemKindId)->bool {source(view,content,key).is_some()}
/// What is done at the place a key comes from to get one: a search where it lies
/// about, a hunt where something carries it.
fn seek(content:&Content,key:ItemKindId)->Action {
    if matches!(content.key(key).map(|def|def.from),Some(Origin::Find(_)|Origin::Chest(_))) {Action::Explore} else {Action::Hunt {hours:content.materials_rules.hunt_hours}}
}

fn keys(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    if content.keys.is_empty() {return;}
    // A key promised and not yet in hand is gone for where it is to be had, until
    // there is no longer time to get it there: then the promise is given back.
    for (commitment,key) in promised(view,content) {
        let Some(window)=&commitment.window else {continue;};
        let back=commitment.location.and_then(|at|route(view,content,at)).map(|(_,minutes)|minutes);
        let Some(from)=source(view,content,key) else {continue;};
        let there=route(view,content,from);
        // With no known way back there is no time left to speak of, so the promise is late without a time being computed.
        let late=back.is_none_or(|back|now(view).plus_minutes(back+u32::from(content.materials_rules.hunt_hours)*60)>=window.start);
        if late||there.is_none() {
            if now(view)<window.start {offered.push(Candidate {score:content.agent_scoring.withdraw_materials_priority,acts:vec![Act::Withdraw {commitment:commitment.id}],action:None});}
            continue;
        }
        let action=if from!=view.me.location {Action::Travel {to:there.expect("checked").0}} else {seek(content,key)};
        offered.push(Candidate {score:content.agent_scoring.fill_key_order_priority,acts:Vec::new(),action:Some(action)});
        return;
    }
    let Some((key,qty))=wanted_keys(view,content).next() else {return;};
    // A key wanted for themself and lying about the place they stand in is searched for.
    // One that something carries is hunted as anything else is, by the plan that brought them.
    if source(view,content,key)==Some(view.me.location)&&matches!(seek(content,key),Action::Explore) {offered.push(Candidate {score:content.agent_scoring.seek_key_priority,acts:Vec::new(),action:Some(Action::Explore)});return;}
    // One they would go for themself is left to the plan that takes them there. Any other
    // is asked of someone who is here, to be brought by a day agreed: a known hunter
    // first, and failing that, if the person can say where it is to be had, whoever
    // here is most able and has not turned them down.
    if source(view,content,key).is_some()||!content.locations[view.me.location.index()].safe {return;}
    let asked=|commitment:&CommitmentStatus|matches!(&commitment.proposal,Proposal::Exchange {want,..} if want.goods.iter().any(|good|matches!(good,Good::Items {kind,..} if *kind==key)));
    if view.commitments.iter().any(|commitment|commitment.proposer==view.me.id&&open(commitment)&&asked(commitment)) {return;}
    let hunter=content.runtime.career(CareerName::Hunter);
    let hunts=|player:PlayerId|hunter.is_some()&&occupation_of(view,player)==hunter;
    let known=belief(view,content,FactName::KeySource,u32::from(key.0),0);
    let Some(to)=view.here.players.iter().filter(|player|player.player!=view.me.id&&!refused_me(view,player.player)&&(hunts(player.player)||known.is_some()&&player.level>=view.me.level))
        .min_by_key(|player|(!hunts(player.player),std::cmp::Reverse(player.level),player.player)).map(|player|player.player) else {return;};
    let item=&content.items[key.index()];
    let short=qty-u16::try_from(holds(view,key)).expect("fewer than are wanted");
    let each=a2_base::fixed::mul_div(i64::from(item.buy_price.max(item.sell_price)),i64::from(content.materials_rules.order_markup),1000).max(i64::from(content.materials_rules.order_offer));
    let price=u32::try_from(each*i64::from(short)).expect("a price fits");
    if price==0||price>crate::agent::life::means(view,content).spare() {return;}
    let start=SimTime(now(view).0+u32::from(content.materials_rules.order_days)*a2_base::time::MINUTES_PER_DAY);
    let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount:price}]},want:Bundle {goods:vec![Good::Items {kind:key,qty:short}]},at:view.me.location,window:Window {start,end:start.plus_minutes(u32::from(content.tuning.max_episode_minutes))}};
    if !can_propose(view,content,to,&proposal) {return;}
    // Whoever is asked is told where it is to be had, if the asker knows.
    let mut acts=Vec::new();
    if let Some(known)=known {acts.push(Act::Tell {to,facts:vec![a2_protocol::Assertion {cite_source:true,fact:known.fact.clone(),value:None}],incidents:Vec::new(),via:None});}
    acts.push(Act::Propose {to,proposal,via:None});
    offered.push(Candidate {score:content.agent_scoring.place_key_order_priority,acts,action:None});
}

/// The chests this person believes are still to be opened.
fn known_chests<'a>(view:&'a AgentView<'_>,content:&'a Content)->impl Iterator<Item=&'a a2_content::ChestDef>+'a {
    let kind=fact_kind(content,FactName::ChestUnopened).filter(|_|!content.chests.is_empty());
    kind.into_iter().flat_map(move |kind|view.beliefs.of_kind(kind)).filter(move |held|held.value==1&&held.confidence.get()>=content.tuning.assumption_confidence).filter_map(|held|content.chests.get(held.fact.a as usize))
}
/// A chest known of and within the person's skill is walked to and opened.
fn chests(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    if content.chests.is_empty() {return;}
    let Some(skill)=content.runtime.skill(SkillName::Searching) else {return;};
    let reach=a2_base::fixed::mul_div(i64::from(proficiency(view,skill).unwrap_or(0)),i64::from(view.stat(content,Stat::Reach(skill),1000).max(0)),1000).min(1000);
    let nearest=known_chests(view,content).filter(|chest|i64::from(chest.searching_min)<=reach&&risk(view,content,chest.location)<=0)
        .filter_map(|chest|route(view,content,chest.location).map(|(first,minutes)|(minutes,chest.id,chest.location,first))).min();
    if let Some((_,_,location,first))=nearest {
        let action=if location==view.me.location {Action::Explore} else {Action::Travel {to:first}};
        offered.push(Candidate {score:content.agent_scoring.open_chest_priority,acts:Vec::new(),action:Some(action)});
    }
}

/// Someone who knows a recipe that no shop's book teaches offers it to a practitioner
/// of its craft who is here: for nothing to a friend, for the going fee to anyone else.
fn teach(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    if view.me.making.recipes.is_empty()||!content.locations[view.me.location.index()].safe {return;}
    // The recipes no shop's book teaches, each with the proficiency its book asks, looked up
    // once for every pupil here.
    let lessons:Vec<(RecipeId,u16)>=view.me.making.recipes.iter().filter_map(|&recipe|{let book=content.book_of(recipe);book.is_none_or(|book|book.price.is_none()).then(||(recipe,book.map_or(0,|book|book.min_proficiency)))}).collect();
    if lessons.is_empty() {return;}
    let taught=|pupil:PlayerId,recipe:RecipeId|view.commitments.iter().any(|commitment|commitment.recipient==pupil&&matches!(commitment.proposal,Proposal::Lesson {recipe:known,..} if known==recipe));
    // Someone whose own offer of a lesson is waiting on an answer is answered, not offered one in the same breath:
    // two who could each teach the other would otherwise wake each other with offers for as long as both refused.
    let offering=|player:PlayerId|view.inbox.iter().any(|message|message.from==player&&matches!(message.content,a2_protocol::MessageContent::Proposal(Proposal::Lesson {..})));
    // Whoever has just refused a lesson is not offered another in the next breath. The memory of a
    // refusal is the lasting guard, but a relationship keeps only its strongest few memories and a
    // refusal is among the weakest, so among warmer ones it is not kept; the refused offer itself is
    // still among the teacher's commitments. Offered one recipe after another to someone sharing
    // their wait, each offer woke them both and each refusal was answered with the next recipe.
    let refused_a_lesson=|player:PlayerId|view.commitments.iter().any(|commitment|commitment.recipient==player&&commitment.state==CommitmentState::Refused&&matches!(commitment.proposal,Proposal::Lesson {..}));
    for pupil in view.here.players.iter().map(|player|player.player).filter(|player|*player!=view.me.id&&!refused_me(view,*player)&&!refused_a_lesson(*player)&&!offering(*player)) {
        let Some(&(recipe,_))=lessons.iter().find(|&&(recipe,floor)|practises(view,content,pupil,content.recipes[recipe.index()].craft,floor)&&!taught(pupil,recipe)) else {continue;};
        let fee=if friend(view,pupil) {0} else {u32::from(content.materials_rules.lesson_fee)};
        let proposal=Proposal::Lesson {recipe,fee,at:view.me.location,window:Window {start:now(view),end:now(view).plus_minutes(u32::from(content.materials_rules.lesson_minutes))}};
        if can_propose(view,content,pupil,&proposal) {offered.push(Candidate {score:content.agent_scoring.teach_recipe_priority,acts:vec![Act::Propose {to:pupil,proposal,via:None}],action:None});return;}
    }
}

#[cfg(test)]
mod tests {
    const READ:i32=a2_base::calibration::CALIBRATION.agent_scoring.read_book_priority;
    const THIRD_SLOT:i32=a2_base::calibration::CALIBRATION.agent_scoring.third_skill_slot_priority;
    const WITHDRAW:i32=a2_base::calibration::CALIBRATION.agent_scoring.withdraw_materials_priority;
    const TAKE_ERRAND:i32=a2_base::calibration::CALIBRATION.agent_scoring.take_errand_priority;
    const BUY_BOOK:i32=a2_base::calibration::CALIBRATION.agent_scoring.buy_book_priority;
    const BUY_STOCK:i32=a2_base::calibration::CALIBRATION.agent_scoring.buy_stock_priority;
    const ASK_DEALER:i32=a2_base::calibration::CALIBRATION.agent_scoring.ask_stock_dealer_priority;
    const SELL_BULK:i32=a2_base::calibration::CALIBRATION.agent_scoring.sell_bulk_stock_priority;
    const FILL_ORDER:i32=a2_base::calibration::CALIBRATION.agent_scoring.fill_key_order_priority;
    const OPEN_CHEST:i32=a2_base::calibration::CALIBRATION.agent_scoring.open_chest_priority;
    const PLACE_ORDER:i32=a2_base::calibration::CALIBRATION.agent_scoring.place_key_order_priority;
    const PASS_ON_BOOK:i32=a2_base::calibration::CALIBRATION.agent_scoring.pass_on_book_priority;
    use super::*;
    use a2_base::{Permille, Stock};
    use a2_content::CareerDef;
    use crate::agent::life::fixtures::*;
    use a2_protocol::*;

    fn pack()->Content { materials_pack() }
    fn scene()->Scene { Scene::new(pack()) }
    /// What making offers from the observer's subjective status.
    fn offered(scene:&Scene,id:PlayerId)->Vec<Candidate> {
        let seen=scene.observation(id);let view=AgentView::from_observation(&seen);
        candidates(&Deliberation::new(&view,&scene.content),&scene.content)
    }
    fn best(scene:&Scene,id:PlayerId)->Option<Candidate> {offered(scene,id).into_iter().max_by_key(|candidate|candidate.score)}
    fn smith(scene:&mut Scene,id:PlayerId,proficiency:i32) {
        let skills=&mut scene.observers[id.index()].me.skills;skills.retain(|held|held.slot!=1);
        skills.push(SkillStatus {slot:1,skill:SMITHING,proficiency:Permille::new(proficiency)});
    }
    fn believe(scene:&mut Scene,id:PlayerId,name:FactName,a:u32,b:u32,value:i32) { scene.believe(id,name,a,b,value); }
    #[test]
    fn a_practitioner_buys_the_shop_s_book_reads_it_and_then_has_no_more_to_do_with_it() {
        let mut scene=scene();let me=PlayerId(0);
        assert!(offered(&scene,me).is_empty(),"someone who practises no craft has no use for the shop's book");
        smith(&mut scene,me,0);
        // The errand that pays in the same book is done with here: only the shop is left to get it from.
        scene.mark_task(me,scene.content.errand_quest(ErrandId(0)),true);
        scene.observers[me.index()].me.col=480;
        assert_eq!(offered(&scene,me),[Candidate {score:BUY_BOOK,acts:vec![Act::Buy {vendor:VendorId(0),item:PRIMER,qty:1}],action:None}]);
        scene.observers[me.index()].me.col=400;
        assert!(offered(&scene,me).is_empty(),"it costs more than the share of their col they would put into a book");
        let book=scene.hold_unique(me,PRIMER);
        assert_eq!(offered(&scene,me),[Candidate {score:READ,acts:vec![Act::Read {item:book}],action:None}]);
        scene.learn_recipe(me,BLADE);
        assert!(offered(&scene,me).is_empty(),"read, and nobody here to pass it to");
    }

    #[test]
    fn a_second_copy_is_offered_to_someone_known_to_practise_the_craft_and_a_counted_book_is_not_copied() {
        let mut scene=scene();let (me,reader)=(PlayerId(0),PlayerId(1));
        let (first,_second)=(scene.hold_unique(me,IRONWORK),scene.hold_unique(me,IRONWORK));
        scene.hold_stack(me,PAGE,3);
        assert!(offered(&scene,me).is_empty(),"nobody here is known to practise smithing");
        believe(&mut scene,me,FactName::PlayerSkill,reader.0,u32::from(SMITHING.0),350);
        let Some(Candidate {score:PASS_ON_BOOK,acts,action:None})=best(&scene,me) else {panic!("the spare copy is offered: {:?}",offered(&scene,me));};
        let [Act::Propose {to,proposal:Proposal::Exchange {give,want,..},..}]=&acts[..] else {panic!("it is offered for col");};
        assert_eq!((*to,&give.goods[..],&want.goods[..]),(reader,&[Good::Item {item:first}][..],&[Good::Col {amount:48}][..]),"six tenths of what it is priced at");
        // Someone not known to be good enough for it is not offered it.
        believe(&mut scene,me,FactName::PlayerSkill,reader.0,u32::from(SMITHING.0),200);
        assert!(offered(&scene,me).is_empty());
    }

    #[test]
    fn the_third_slot_goes_to_the_craft_of_a_book_in_hand_once_it_opens() {
        let mut scene=scene();let me=PlayerId(0);
        scene.hold_unique(me,PRIMER);
        scene.observers[me.index()].me.level=5;
        assert!(offered(&scene,me).is_empty());
        scene.observers[me.index()].me.level=6;
        assert_eq!(best(&scene,me),Some(Candidate {score:THIRD_SLOT,acts:vec![Act::SetSkillSlot {slot:2,skill:SMITHING}],action:None}));
    }

    #[test]
    fn an_errand_is_taken_by_whoever_would_learn_from_what_it_gives() {
        let mut scene=scene();let me=PlayerId(0);
        scene.observers[me.index()].me.col=0;
        let errand=scene.content.errand_quest(ErrandId(0));
        let taken=[Candidate {score:TAKE_ERRAND,acts:vec![Act::TakeQuest {quest:errand}],action:None}];
        scene.add_stock(me,Stock::Hide,9);
        assert!(offered(&scene,me).is_empty(),"they could not use the book and do not hold what is asked");
        // Holding it all, anyone does it for what it pays over what a shop would give for the hides.
        scene.add_stock(me,Stock::Hide,1);
        assert_eq!(offered(&scene,me),taken);
        scene.observers[me.index()].me.making.stocks=[0;5];
        smith(&mut scene,me,0);
        assert_eq!(offered(&scene,me),taken,"someone who would learn from the book takes it before they hold a single hide");
        scene.mark_task(me,errand,false);
        assert!(offered(&scene,me).is_empty(),"it is taken once");
    }

    #[test]
    fn two_who_could_each_teach_the_other_do_not_offer_lessons_back_and_forth() {
        let mut scene=scene();let (me,other)=(PlayerId(0),PlayerId(1));
        smith(&mut scene,me,500);smith(&mut scene,other,500);scene.learn_recipe(me,FALCHION);scene.learn_recipe(other,FALCHION);
        believe(&mut scene,me,FactName::PlayerSkill,other.0,u32::from(SMITHING.0),500);
        let offers_a_lesson=|scene:&Scene|offered(scene,me).iter().any(|candidate|matches!(&candidate.acts[..],[Act::Propose {to,proposal:Proposal::Lesson {..},..}] if *to==other));
        assert!(offers_a_lesson(&scene),"what no shop's book teaches is offered to a practitioner who is here");
        // The other has just offered them one. It is theirs to answer; they offer nothing back while it waits.
        scene.offered_lesson(other,me,Proposal::Lesson {recipe:FALCHION,fee:60,at:LocationId(0),window:Window {start:scene.time,end:scene.time.plus_minutes(60)}});
        assert!(!offers_a_lesson(&scene));
    }

    #[test]
    fn whoever_refused_a_lesson_is_not_offered_another_though_the_refusal_is_not_remembered() {
        let mut scene=scene();let (me,other)=(PlayerId(0),PlayerId(1));
        smith(&mut scene,me,500);smith(&mut scene,other,500);scene.learn_recipe(me,FALCHION);scene.learn_recipe(me,BLADE);
        // Neither recipe is in a book a shop sells: both are the teacher's to offer.
        scene.content.books.iter_mut().for_each(|book|book.price=None);
        believe(&mut scene,me,FactName::PlayerSkill,other.0,u32::from(SMITHING.0),500);
        let offers_a_lesson=|scene:&Scene|offered(scene,me).iter().any(|candidate|matches!(&candidate.acts[..],[Act::Propose {to,proposal:Proposal::Lesson {..},..}] if *to==other));
        assert!(offers_a_lesson(&scene));
        // One recipe offered and refused, and the relationship too full of warmer memories to keep the refusal.
        let refused=Proposal::Lesson {recipe:FALCHION,fee:60,at:LocationId(0),window:Window {start:scene.time,end:scene.time.plus_minutes(60)}};
        scene.observers[me.index()].commitments=vec![CommitmentStatus {id:CommitmentId(0),proposer:me,recipient:other,proposal:refused,state:CommitmentState::Refused,obligations:Vec::new(),offered_items:Vec::new(),window:None,location:Some(LocationId(0))}];
        assert!(!offers_a_lesson(&scene),"the other recipe is not offered in its place");
    }

    /// The fixture with a hunter's career and the facts by which one is known.
    fn hunting_scene()->Scene {
        let mut content=pack();
        content.careers.push(CareerDef {id:CareerId(0),name:"hunter".into(),slot:None,goals:Vec::new(),considerations:Vec::new(),settled:None});
        content.quests.push(a2_content::QuestDef {id:QuestId(0),name:"wanted".into(),location:TOWN,needs:AMBER,quantity:1,reward:ItemKindId(0),teaches:Vec::new()});
        Scene::new(content)
    }

    #[test]
    fn a_key_wanted_is_ordered_of_a_hunter_and_the_hunter_goes_for_it_until_it_is_too_late() {
        let mut scene=hunting_scene();let (customer,hunter)=(PlayerId(0),PlayerId(1));
        scene.observers[customer.index()].me.col=1000;
        scene.mark_task(customer,QuestId(0),false);
        assert!(offered(&scene,customer).is_empty(),"nobody here is known to hunt for a living");
        scene.know_occupation(customer,hunter,CareerId(0));
        let Some(Candidate {score:PLACE_ORDER,acts,action:None})=best(&scene,customer) else {panic!("an order is placed: {:?}",offered(&scene,customer));};
        let [Act::Propose {to,proposal,..}]=&acts[..] else {panic!("it is proposed");};
        let Proposal::Exchange {give,want,at,window}=proposal else {panic!("an order is an exchange");};
        assert_eq!((*to,&give.goods[..],&want.goods[..],*at),(hunter,&[Good::Col {amount:360}][..],&[Good::Items {kind:AMBER,qty:1}][..],TOWN),"three times its price, which is more than the least an order offers");
        assert_eq!(window.start.0,scene.time.0+2*1440,"due in two days");
        scene.exchange(customer,hunter,proposal.clone(),false);
        assert!(offered(&scene,customer).is_empty(),"it is asked for once");
        scene.exchange(customer,hunter,proposal.clone(),true);
        // The hunter does nothing about it until they know where it is to be had.
        assert!(offered(&scene,hunter).is_empty());
        believe(&mut scene,hunter,FactName::KeySource,u32::from(AMBER.0),0,i32::from(HOLLOW.0));
        assert_eq!(best(&scene,hunter),Some(Candidate {score:FILL_ORDER,acts:Vec::new(),action:Some(Action::Travel {to:HOLLOW})}));
        scene.observers[hunter.index()].me.location=HOLLOW;
        assert_eq!(best(&scene,hunter),Some(Candidate {score:FILL_ORDER,acts:Vec::new(),action:Some(Action::Explore)}),"it lies about the place: it is searched for");
        // With no time left to find one and be back, the promise is given back before it is broken.
        let commitment=scene.observers[hunter.index()].commitments.last().unwrap().id;
        scene.time=a2_base::SimTime(window.start.0-60);
        assert_eq!(best(&scene,hunter),Some(Candidate {score:WITHDRAW,acts:vec![Act::Withdraw {commitment}],action:None}));
        // In hand, there is nothing more to do but bring it.
        scene.time=a2_base::SimTime(window.start.0-1000);
        scene.hold_stack(hunter,AMBER,1);
        assert!(offered(&scene,hunter).is_empty());
    }

    #[test]
    fn a_key_promised_for_a_place_there_is_no_known_way_back_to_is_given_back() {
        let mut scene=hunting_scene();let (customer,hunter)=(PlayerId(0),PlayerId(1));
        scene.observers[customer.index()].me.col=1000;
        scene.mark_task(customer,QuestId(0),false);
        scene.know_occupation(customer,hunter,CareerId(0));
        let Some(Candidate {score:PLACE_ORDER,acts,..})=best(&scene,customer) else {panic!("an order is placed");};
        let [Act::Propose {proposal,..}]=&acts[..] else {panic!("it is proposed");};
        scene.exchange(customer,hunter,proposal.clone(),true);
        believe(&mut scene,hunter,FactName::KeySource,u32::from(AMBER.0),0,i32::from(HOLLOW.0));
        scene.observers[hunter.index()].me.location=HOLLOW;
        // Where it is to be had is here, but the way back to where it is owed is not known: there is
        // no time left to speak of, and the promise is given back while there is still a day to give it.
        scene.content.edges.iter_mut().for_each(|edge|edge.hidden=true);
        // Any time but the first minute: a far-off arrival would overflow the clock.
        scene.time=a2_base::SimTime(600);
        let commitment=scene.observers[hunter.index()].commitments.last().unwrap().id;
        assert_eq!(best(&scene,hunter),Some(Candidate {score:WITHDRAW,acts:vec![Act::Withdraw {commitment}],action:None}));
    }
    #[test]
    fn someone_who_knows_where_a_key_is_had_and_not_the_way_asks_the_ablest_person_here_and_tells_them() {
        let mut content=pack();
        content.edges[1].hidden=true;
        content.quests.push(a2_content::QuestDef {id:QuestId(0),name:"wanted".into(),location:TOWN,needs:AMBER,quantity:1,reward:ItemKindId(0),teaches:Vec::new()});
        let mut scene=Scene::new(content);
        let (customer,weaker,abler)=(PlayerId(0),PlayerId(1),PlayerId(2));
        scene.observers[customer.index()].me.col=1000;scene.observers[customer.index()].me.level=3;scene.observers[weaker.index()].me.level=2;scene.observers[abler.index()].me.level=5;
        scene.mark_task(customer,QuestId(0),false);
        assert!(offered(&scene,customer).is_empty(),"they do not know where it is had, and nobody here is known to hunt");
        believe(&mut scene,customer,FactName::KeySource,u32::from(AMBER.0),0,i32::from(HOLLOW.0));
        let [Candidate {score:PLACE_ORDER,acts,action:None}]=&offered(&scene,customer)[..] else {panic!("an order is placed: {:?}",offered(&scene,customer));};
        let [Act::Tell {to:told,facts,..},Act::Propose {to:asked,proposal:Proposal::Exchange {want,..},..}]=&acts[..] else {panic!("they say where it is had and ask for it: {acts:?}");};
        assert_eq!((*told,*asked,&want.goods[..]),(abler,abler,&[Good::Items {kind:AMBER,qty:1}][..]));
        assert_eq!((facts[0].fact.a,facts[0].value),(u32::from(AMBER.0),None));
        // Whoever knows the way goes themself and asks nobody.
        scene.content.edges[1].hidden=false;
        assert!(offered(&scene,customer).iter().all(|candidate|candidate.score!=PLACE_ORDER));
    }

    /// The fixture with the callings a town's trades are known by: a hunter, a smith and
    /// a dealer in bulk. A plain blade burns six of metal, and a stall holds three of a thing.
    fn trading_scene()->Scene {
        let mut content=pack();
        for (id,name,slot) in [(0,"hunter",None),(1,"smith",Some(SMITHING)),(2,"merchant",None)] {content.careers.push(CareerDef {id:CareerId(id),name:name.into(),slot,goals:Vec::new(),considerations:Vec::new(),settled:None});}
        content.crafting.stock_pieces=3;content.crafting.maker_discount=800;
        // Ten units of bulk go to a place of a pack, which is also what a small load is.
        content.household.places.stock=10;
        content.recipes[BLADE.index()].fuel=vec![(Stock::Metal,6)];
        Scene::new(content)
    }
    fn calling(scene:&mut Scene,id:PlayerId,career:u16) {scene.observers[id.index()].mind.career=Some(CareerId(career));}
    fn proposed(candidate:&Candidate)->(PlayerId,Vec<Good>,Vec<Good>) {
        let [Act::Propose {to,proposal:Proposal::Exchange {give,want,..},..}]=&candidate.acts[..] else {panic!("an exchange is proposed: {candidate:?}");};
        (*to,give.goods.clone(),want.goods.clone())
    }

    fn with_living_reserve(mut scene:Scene)->Scene {
        let item=ItemKindId(u16::try_from(scene.content.items.len()).unwrap());
        scene.content.items.push(a2_content::ItemKindDef {id:item,name:"plain meal".into(),kind:ItemKind::Food,rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:3,sell_price:1,weapon_type:None, armor_slot: None});
        scene.content.vendors[0].stock.push(a2_content::VendorStockDef {item,price:3});
        scene.content.leisure.day.keep_days=3;scene.content.leisure.day.meals_a_day=2;
        scene.content.resolve_runtime().unwrap();scene
    }

    #[test]
    fn a_later_optional_fee_cannot_spend_the_reserve_kept_by_a_book_purchase() {
        let mut scene=with_living_reserve(trading_scene());let me=PlayerId(0);
        scene.content.books.iter_mut().find(|book|book.item==PRIMER).unwrap().price=Some(220);
        let mut seen=scene.observation(me);seen.me.col=300;
        seen.here.life.leisure.pastimes.push(PastimeOffer {pastime:PastimeId(0),fee:40,comfort:0});
        let view=AgentView::from_observation(&seen);let view=Deliberation::new(&view,&scene.content);
        let buy=Act::Buy {vendor:VendorId(0),item:PRIMER,qty:1};
        let offers=vec![(crate::instrumentation::Stage::MakingChoice,Candidate {score:600,acts:vec![buy.clone()],action:None}),
            (crate::instrumentation::Stage::LifeChoice,Candidate {score:500,acts:Vec::new(),action:Some(Action::Relax {pastime:PastimeId(0),hours:1})})];
        let (acts,action)=crate::agent::life::choose_counted(offers,8,300,true,
            |act|crate::agent::life::cost(&view,act),|action,acts|crate::agent::life::action_cost(&view,&scene.content,action,acts),
            |chosen,candidate|crate::agent::life::investment_keep(&view,&scene.content,chosen.iter().chain(&candidate.acts)),
            |chosen,candidate|crate::agent::life::purchases_fit(&view,&scene.content,chosen.iter().chain(candidate)),None);
        assert_eq!(acts,[buy]);
        assert_eq!(action,None,"forty col of later leisure would leave only forty, below the forty-eight living reserve");
    }

    #[test]
    fn occupational_books_use_the_full_spare_after_configured_bed_and_board() {
        let mut scene=with_living_reserve(trading_scene());let me=PlayerId(0);
        smith(&mut scene,me,0);calling(&mut scene,me,1);
        scene.mark_task(me,scene.content.errand_quest(ErrandId(0)),true);
        let seen=scene.observation(me);let view=AgentView::from_observation(&seen);
        let keep=crate::agent::life::means(&Deliberation::new(&view,&scene.content),&scene.content).keep;assert_eq!(keep,48);
        scene.observers[me.index()].me.col=240+keep-1;
        assert!(offered(&scene,me).iter().all(|offer|!offer.acts.iter().any(|act|matches!(act,Act::Buy {item:PRIMER,..}))),"learning the trade does not spend the configured living reserve");
        scene.observers[me.index()].me.col=240+keep;
        assert!(offered(&scene,me).iter().any(|offer|offer.acts==[Act::Buy {vendor:VendorId(0),item:PRIMER,qty:1}]),"the occupational book may use the whole discretionary purse");
        scene.observers[me.index()].mind.career=None;
        assert!(offered(&scene,me).iter().all(|offer|!offer.acts.iter().any(|act|matches!(act,Act::Buy {item:PRIMER,..}))),"a hobby still uses only its authored share of spare");
    }

    #[test]
    fn craft_fuel_purchase_share_is_taken_after_living_costs() {
        let mut scene=with_living_reserve(trading_scene());let me=PlayerId(0);
        smith(&mut scene,me,0);calling(&mut scene,me,1);scene.learn_recipe(me,BLADE);
        let seen=scene.observation(me);let view=AgentView::from_observation(&seen);
        let keep=crate::agent::life::means(&Deliberation::new(&view,&scene.content),&scene.content).keep;
        let price=seen.here.life.market.as_ref().unwrap().buy[Stock::Metal.index()];
        scene.observers[me.index()].me.col=keep+price*2-1;
        assert!(offered(&scene,me).iter().all(|offer|!offer.acts.iter().any(|act|matches!(act,Act::BuyStock {..}))),"the half-share cannot buy one bar until spare covers two");
        scene.observers[me.index()].me.col=keep+price*2;
        assert!(offered(&scene,me).iter().any(|offer|offer.acts==[Act::BuyStock {vendor:VendorId(0),stock:Stock::Metal,amount:1}]));
    }

    #[test]
    fn occupational_book_selection_keeps_queued_food_and_the_rest_fee() {
        let mut scene=with_living_reserve(trading_scene());let me=PlayerId(0);
        smith(&mut scene,me,0);calling(&mut scene,me,1);
        scene.mark_task(me,scene.content.errand_quest(ErrandId(0)),true);
        let meal=scene.content.items.iter().find(|item|item.kind==ItemKind::Food).unwrap().id;
        let check=|scene:&Scene,wallet|{
            let mut seen=scene.observation(me);seen.me.col=wallet;seen.here.inn=Some(InnQuote {fee:10,minutes:360});
            let view=AgentView::from_observation(&seen);let view=Deliberation::new(&view,&scene.content);
            let mut acts=vec![Act::Buy {vendor:VendorId(0),item:meal,qty:1}];
            crate::agent::life::upkeep_reserving(&view,&scene.content,&mut acts,&Action::Rest {hours:6});acts
        };
        assert!(!check(&scene,288).iter().any(|act|matches!(act,Act::Buy {item:PRIMER,..})),"the queued three-col meal and ten-col rest leave too little spare for the book");
        assert!(check(&scene,301).iter().any(|act|matches!(act,Act::Buy {item:PRIMER,..})),"after the book, queued meal and actual rest fee, all forty-eight living col remain");
    }

    #[test]
    fn whoever_lives_by_a_craft_puts_their_whole_purse_into_its_book() {
        let mut scene=trading_scene();let me=PlayerId(0);
        smith(&mut scene,me,0);
        scene.mark_task(me,scene.content.errand_quest(ErrandId(0)),true);
        scene.observers[me.index()].me.col=240;
        assert!(offered(&scene,me).is_empty(),"a book that costs all they have is too much to put into a pastime");
        calling(&mut scene,me,1);
        assert_eq!(offered(&scene,me),[Candidate {score:BUY_BOOK,acts:vec![Act::Buy {vendor:VendorId(0),item:PRIMER,qty:1}],action:None}]);
    }

    #[test]
    fn a_maker_lays_in_the_fuel_the_next_piece_lacks_and_asks_a_dealer_before_the_shop() {
        let mut scene=trading_scene();let (me,dealer)=(PlayerId(0),PlayerId(1));
        smith(&mut scene,me,0);calling(&mut scene,me,1);scene.learn_recipe(me,BLADE);
        scene.observers[me.index()].me.col=200;
        let price=scene.observation(me).here.life.market.unwrap().buy[Stock::Metal.index()];
        let amount=u16::try_from((100/price).min(6)).unwrap();
        assert_eq!(offered(&scene,me),[Candidate {score:BUY_STOCK,acts:vec![Act::BuyStock {vendor:VendorId(0),stock:Stock::Metal,amount}],action:None}],"as much of the six as half their purse runs to");
        // Someone here known to deal in bulk is asked first, for a fifth less than the shop asks.
        scene.know_occupation(me,dealer,CareerId(2));
        let each=price*4/5;
        let asked=u16::try_from((100/each).min(6)).unwrap();
        let [ask]=&offered(&scene,me)[..] else {panic!("one thing is offered: {:?}",offered(&scene,me));};
        assert_eq!((ask.score,proposed(ask)),(ASK_DEALER,(dealer,vec![Good::Col {amount:each*u32::from(asked)}],vec![Good::Stock {stock:Stock::Metal,amount:asked}])));
        // With the metal in hand there is nothing to buy, and none of it is to spare.
        scene.add_stock(me,Stock::Metal,6);
        assert!(offered(&scene,me).is_empty());
    }

    #[test]
    fn a_maker_orders_the_key_a_recipe_they_know_asks_for() {
        let mut scene=trading_scene();let (maker,hunter)=(PlayerId(0),PlayerId(1));
        smith(&mut scene,maker,400);calling(&mut scene,maker,1);
        scene.observers[maker.index()].me.col=1000;
        scene.know_occupation(maker,hunter,CareerId(0));
        assert!(offered(&scene,maker).iter().all(|candidate|candidate.score!=PLACE_ORDER),"they know no recipe that asks for a key");
        scene.learn_recipe(maker,FALCHION);
        let order=offered(&scene,maker).into_iter().find(|candidate|candidate.score==PLACE_ORDER).expect("the key is ordered of the hunter");
        let (to,give,want)=proposed(&order);
        assert_eq!((to,give,want),(hunter,vec![Good::Col {amount:360}],vec![Good::Items {kind:AMBER,qty:1}]));
    }

    #[test]
    fn bulk_to_spare_is_offered_to_a_maker_who_burns_it_and_else_to_a_dealer() {
        let mut scene=trading_scene();let (me,other)=(PlayerId(0),PlayerId(1));
        scene.add_stock(me,Stock::Metal,20);
        assert!(offered(&scene,me).is_empty(),"nobody here is known to have a use for it");
        let market=scene.observation(me).here.life.market.unwrap();
        let (buy,sell)=(market.buy[Stock::Metal.index()],market.sell[Stock::Metal.index()]);
        // Four of the twenty are kept for their own tempering; a small load of the rest is offered.
        scene.know_occupation(me,other,CareerId(2));
        let [offer]=&offered(&scene,me)[..] else {panic!("one thing is offered: {:?}",offered(&scene,me));};
        assert_eq!((offer.score,proposed(offer)),(SELL_BULK,(other,vec![Good::Stock {stock:Stock::Metal,amount:10}],vec![Good::Col {amount:(sell+buy/5)*10}])),"a dealer pays a fifth of the shop's price over what the shop would");
        scene.know_occupation(me,other,CareerId(1));
        let [offer]=&offered(&scene,me)[..] else {panic!("one thing is offered: {:?}",offered(&scene,me));};
        assert_eq!(proposed(offer),(other,vec![Good::Stock {stock:Stock::Metal,amount:10}],vec![Good::Col {amount:(buy*4/5)*10}]),"a smith, who burns metal, pays a fifth under the shop");
        // A dealer sells to whoever burns it, and never to another dealer; nor is any of it to spare for a shop.
        calling(&mut scene,me,2);
        let seen=scene.observation(me);let view=AgentView::from_observation(&seen);
        assert_eq!((a2_model::stock::stock_spare(&view,&scene.content)[Stock::Metal.index()],a2_model::stock::stock_to_part_with(&view,&scene.content)[Stock::Metal.index()]),(0,16));
        assert_eq!(offered(&scene,me).len(),1);
        scene.know_occupation(me,other,CareerId(2));
        assert!(offered(&scene,me).is_empty());
    }

    #[test]
    fn a_dealer_carries_a_load_to_the_town_that_pays_enough_more_for_it() {
        let mut content=pack();
        for (id,name,slot) in [(0,"hunter",None),(1,"smith",Some(SMITHING)),(2,"merchant",None)] {content.careers.push(CareerDef {id:CareerId(id),name:name.into(),slot,goals:Vec::new(),considerations:Vec::new(),settled:None});}
        content.crafting.maker_discount=800;
        // The hollow is made a second town that deals in bulk, and pays half as much again for hide and a tenth more for metal.
        content.locations[HOLLOW.index()].safe=true;
        content.stock_markets.push(a2_content::StockMarketDef {location:HOLLOW,prices:[30,37,10,26,32]});
        let mut scene=Scene::new(content);
        let me=PlayerId(0);
        let carried=|scene:&Scene|{let seen=scene.observation(me);let view=AgentView::from_observation(&seen);crate::agent::routes::dearest_stock_town(&Deliberation::new(&view,&scene.content),&scene.content)};
        scene.add_stock(me,Stock::Hide,24);
        assert_eq!(carried(&scene),None,"someone who does not deal in bulk carries none about");
        calling(&mut scene,me,2);
        assert_eq!(carried(&scene),Some(HOLLOW),"twenty hides beyond their own four fetch half as much again there");
        scene.observers[me.index()].me.making.stocks=[4,24,0,0,0];
        assert_eq!(carried(&scene),None,"a tenth more for the metal is not worth the road");
        // What they last paid there is believed before what the town ordinarily charges.
        believe(&mut scene,me,FactName::StockPrice,u32::from(HOLLOW.0),Stock::Metal.index() as u32,60);
        assert_eq!(carried(&scene),Some(HOLLOW));
        scene.observers[me.index()].me.location=HOLLOW;
        assert_eq!(carried(&scene),None,"nowhere pays more than where they stand");
    }

    #[test]
    fn a_chest_known_of_is_walked_to_by_whoever_can_open_it() {
        let mut scene=scene();let me=PlayerId(0);
        believe(&mut scene,me,FactName::ChestUnopened,0,0,1);
        assert!(offered(&scene,me).is_empty(),"it is beyond them");
        scene.observers[me.index()].me.skills.push(SkillStatus {slot:1,skill:SEARCHING,proficiency:Permille::new(300)});
        assert_eq!(best(&scene,me),Some(Candidate {score:OPEN_CHEST,acts:Vec::new(),action:Some(Action::Travel {to:HOLLOW})}));
        scene.observers[me.index()].me.location=HOLLOW;
        assert_eq!(best(&scene,me),Some(Candidate {score:OPEN_CHEST,acts:Vec::new(),action:Some(Action::Explore)}));
        believe(&mut scene,me,FactName::ChestUnopened,0,0,0);
        assert!(offered(&scene,me).is_empty(),"someone has been there first");
    }

    #[test]
    fn bulk_is_kept_for_the_next_tempering_and_what_is_promised_and_the_rest_is_to_spare() {
        let mut scene=scene();let me=PlayerId(0);
        scene.add_stock(me,Stock::Hide,9);scene.add_stock(me,Stock::Metal,3);scene.add_stock(me,Stock::Bone,5);
        let seen=scene.observation(me);let view=AgentView::from_observation(&seen);
        assert_eq!(a2_model::stock::stock_kept(&view,&scene.content),[4,4,0,0,0],"the next tempering asks four hides and a lump of iron");
        assert_eq!(a2_model::stock::stock_spare(&view,&scene.content),[5,0,0,0,5]);
    }
}

//! What the world is made of: bulk that is only ever a number, the town price of it,
//! keys and what a fight must leave of a body to yield one, and the chests of a place.

use crate::receipt::Receipt;
use a2_base::ids::*;
use a2_base::fixed::mul_div;
use a2_base::{Permille, Stock};
use a2_battle::{Carryover, Order};
use a2_content::runtime::{FactName, SkillName};
use a2_content::{DishDef, HarvestDef, HarvestState, ItemKind, KeyDef, Need, Origin};
use a2_protocol::{Failure, Good, StockQuotes};
use crate::rng::{stream, RngTag};
use a2_content::DrawKind;
use crate::chance::Odds;
use crate::state::*;
use crate::World;
pub use a2_model::stock::{bill_short, good_for, stock_worth, bill_stocks, deals_in_bulk, bulk_price, stock_needed, stock_kept, stock_spare, stock_to_part_with};


/// How a creature's body ended a fight, as a harvest asks about it: the part itself
/// crippled or worse, and the part gone with or without what it grew from.
fn part_state(body:&a2_battle::pack::BodyPlanDef,carry:&Carryover,part:usize)->(bool,bool) {
    let broken=carry.broken.iter().any(|known|known.index()==part);
    let mut gone=false;let mut at=Some(part);
    while let Some(index)=at {
        gone|=carry.injuries.iter().any(|injury|injury.wound.is_none()&&injury.part.index()==index);
        at=body.parts[index].parent.map(|parent|parent.index());
    }
    (broken,gone)
}

// ── What a person can tell of their own holdings, from what they are shown ──

/// What a person has a use for the price of beyond what they carry, worked out once for
/// a shop's whole board: the kinds of thing the methods for their goals buy at a shop,
/// and the things and groups of things the recipes they know are made from.
pub(crate) struct Shopping { kinds:u32, asked:Vec<ItemKindId>, grouped:Vec<ItemKindId> }
impl Shopping {
    fn bit(kind:ItemKind)->u32 {1<<ItemKind::ALL.iter().position(|known|*known==kind).expect("every kind of item is listed")}
    fn wants(&self,kind:ItemKind)->bool {self.kinds&Self::bit(kind)!=0}
}
impl World {
    /// What `id` is out to buy and makes from: for each goal they hold, what a method for
    /// it buys; for each recipe they know, what it asks for.
    pub(crate) fn shopping(&self,id:PlayerId)->Shopping {
        use a2_content::runtime::{StepArgument,VerbName};
        let (mut asked,mut groups)=(Vec::new(),Vec::new());
        for recipe in &self.players[id.index()].making.recipes {
            let recipe=&self.content.recipes[recipe.index()];
            asked.extend(recipe.keys.iter().map(|(key,_)|*key));
            for (need,_) in &recipe.ingredients {match need {a2_content::IngredientNeed::Item(item)=>asked.push(*item),a2_content::IngredientNeed::AnyOf(group)=>if !groups.contains(group) {groups.push(*group);}}}
        }
        let mut kinds=0;
        for goal in self.players[id.index()].mind.goals.iter() {
            for &method in &self.content.goals[goal.kind.index()].methods {
                for (index,step) in self.content.methods[method.index()].steps.iter().enumerate() {
                    let a2_content::StepOperator::Verb(verb)=step.operator else {continue;};
                    if self.content.runtime.verb_name(verb)!=Some(VerbName::Buy) {continue;}
                    // A buy that names nothing buys a page; what a craft is short of is known by its recipes.
                    kinds|=match self.content.runtime.step(method,index).argument.unwrap_or(StepArgument::Page) {
                        StepArgument::Page=>Shopping::bit(ItemKind::Page),StepArgument::Remedy=>Shopping::bit(ItemKind::Consumable),StepArgument::Material=>Shopping::bit(ItemKind::Material),
                        StepArgument::Weapon=>Shopping::bit(ItemKind::Weapon),StepArgument::Armor=>Shopping::bit(ItemKind::Armor),_=>0,
                    };
                }
            }
        }
        let mut grouped:Vec<ItemKindId>=groups.iter().flat_map(|group| match self.content.runtime.ingredients_of_group(*group,self.content.ingredients.len()) {
            Some(items)=>items.to_vec(),
            None=>self.content.ingredients.iter().filter(|def|def.group==Some(*group)).map(|def|def.item).collect(),
        }).collect();
        grouped.sort_unstable();grouped.dedup();
        asked.sort_unstable();asked.dedup();
        Shopping {kinds,asked,grouped}
    }
    /// Whether what a shop charges for a kind of thing is carried away by `id` as a fact.
    /// It is for what they have a use for and nothing else: a kind they carry, which they
    /// trade in, use up or would sell (what they wear and wield is not carried); a kind a
    /// recipe they know is made from; and a kind they are out to buy, which of arms and
    /// armor is only a piece better than their own that they would wield. Bulk has one
    /// price to a stock and a town, kept by whoever traded in it. Every other price is
    /// read from the shop by whoever stands in it.
    pub(crate) fn price_is_kept(&self,id:PlayerId,shopping:&Shopping,item:ItemKindId)->bool {
        let (content,player,def)=(&self.content,&self.players[id.index()],&self.content.items[item.index()]);
        if content.material(item).is_some() {return false;}
        let kind_of=|held:&ItemId|self.items[held.index()].kind;
        let worn=|held:&ItemId|player.weapon==Some(*held)||player.armor.contains(*held);
        if player.inventory.get(&item).is_some_and(|held|*held>0)||player.unique_items.iter().any(|held|kind_of(held)==item&&!worn(held))||player.larder.pantry.iter().any(|held|held.kind==item)||player.apothecary.belt.iter().any(|(held,_)|*held==item) {return true;}
        if shopping.asked.binary_search(&item).is_ok()||shopping.grouped.binary_search(&item).is_ok() {return true;}
        if !shopping.wants(def.kind) {return false;}
        match def.kind {
            // A weapon of the type they fight with that is better than the one in their hand, as that one has been tempered.
            ItemKind::Weapon=>{
                let own=crate::sheet::starting_weapon_type(content,player.sheet.traits.iter().copied());
                let held=player.weapon.map_or(0,|weapon|{let piece=&self.items[weapon.index()];let kind=&content.items[piece.kind.index()];u32::from(kind.attack)+u32::from(kind.per_plus)*u32::from(piece.plus)});
                def.weapon_type==own&&u32::from(def.attack)>held
            }
            // Better protection for the same body slot; armor in another slot fills a separate need.
            ItemKind::Armor=>def.defense>player.armor.iter().chain(&player.unique_items).map(|held|&content.items[kind_of(held).index()]).filter(|held|held.kind==ItemKind::Armor&&held.armor_slot==def.armor_slot).map(|held|held.defense).max().unwrap_or(0),
            _=>true,
        }
    }
}
impl World {
    /// The units of a stock someone's pack still has room for.
    pub fn bulk_room(&self,id:PlayerId,stock:Stock)->u32 {crate::life::apothecary::bulk_room(&self.content,&self.players[id.index()],stock)}
    /// Gives someone as much of `amount` of a stock as they can still carry, and says how much that was.
    pub fn gain_stock(&mut self,id:PlayerId,stock:Stock,amount:u16,source:Option<crate::ledger::Source>)->u16 {
        let taken=u16::try_from(u32::from(amount).min(self.bulk_room(id,stock)).min(u32::from(u16::MAX-self.players[id.index()].making.stocks[stock.index()]))).expect("no more than was offered");
        self.players[id.index()].making.stocks[stock.index()]+=taken;
        if let Some(source)=source {self.ledger.stock_source(stock,source,u64::from(taken));}
        taken
    }
    /// How much someone holds toward a need for `qty` of `kind`: units of its stock for
    /// bulk, what the pantry has of it at any grade for an ingredient, and otherwise the stack.
    pub fn held_of(&self,id:PlayerId,kind:ItemKindId)->u32 {
        let player=&self.players[id.index()];
        match self.content.need(kind,1) {
            Need::Stock(stock,_)=>u32::from(player.making.stocks[stock.index()]),
            Need::Items(..) if self.content.items[kind.index()].kind==ItemKind::Ingredient=>player.larder.pantry.iter().filter(|held|held.kind==kind).map(|held|u32::from(held.qty)).sum(),
            Need::Items(..)=>u32::from(player.inventory.get(&kind).copied().unwrap_or(0)),
        }
    }
    pub fn holds_need(&self,id:PlayerId,kind:ItemKindId,qty:u16)->bool {
        match self.content.need(kind,qty) {Need::Stock(stock,amount)=>self.players[id.index()].making.stocks[stock.index()]>=amount,Need::Items(..)=>self.held_of(id,kind)>=u32::from(qty)}
    }
    /// Whether someone holds everything a bill asks for at once: two lines that are
    /// bulk of one stock are owed together.
    pub fn holds_bill(&self,id:PlayerId,needs:&[(ItemKindId,u16)])->bool {
        let mut owed=[0u32;5];
        for &(kind,qty) in needs {
            match self.content.need(kind,qty) {Need::Stock(stock,amount)=>owed[stock.index()]+=u32::from(amount),Need::Items(..)=>if self.held_of(id,kind)<u32::from(qty) {return false;}}
        }
        owed.iter().zip(&self.players[id.index()].making.stocks).all(|(owed,held)|*owed<=u32::from(*held))
    }
    /// Takes everything a bill asks for, or nothing if they are short of any of it.
    pub fn pay_bill(&mut self,id:PlayerId,needs:&[(ItemKindId,u16)],loss:crate::ledger::Loss)->Result<(),Failure> {
        if !self.holds_bill(id,needs) {return Err(Failure::MissingItems);}
        for &(kind,qty) in needs {self.pay_need(id,kind,qty, loss)?;}
        Ok(())
    }
    /// Takes what a need for `qty` of `kind` comes to, the poorest of an ingredient
    /// first, or nothing if they are short.
    pub fn pay_need(&mut self,id:PlayerId,kind:ItemKindId,qty:u16,loss:crate::ledger::Loss)->Result<(),Failure> {
        if !self.holds_need(id,kind,qty) {return Err(Failure::MissingItems);}
        match self.content.need(kind,qty) {
            Need::Stock(stock,amount)=>self.spend_stock(id,stock,amount, Some(loss)),
            Need::Items(..) if self.content.items[kind.index()].kind==ItemKind::Ingredient=>{
                let mut owed=qty;
                while owed>0 {
                    let held=self.players[id.index()].larder.pantry.iter().find(|held|held.kind==kind).expect("checked that the pantry holds enough").clone();
                    let taken=held.qty.min(owed);
                    self.take_graded(id,kind,held.grade,taken, Some(loss))?;owed-=taken;
                }
                Ok(())
            },
            Need::Items(..)=>self.consume(id,kind,qty, Some(loss)),
        }
    }

    // ── The town price of bulk ──────────────────────────────────────────────

    /// What the shops of a place charge for a unit of a stock this week, before anyone
    /// haggles. The week's price is drawn once for the town and the stock.
    pub fn stock_price(&self,location:LocationId,stock:Stock)->Option<u32> {self.stock_price_in_week(location,stock,calendar_week(self.time))}
    /// The same price in a given calendar week. A week's draw depends on nothing but
    /// the week, so the price of a week gone by can be asked for again.
    fn stock_price_in_week(&self,location:LocationId,stock:Stock,week:u32)->Option<u32> {
        let base=i64::from(self.content.stock_market(location)?.prices[stock.index()]);
        let swing=u32::from(self.content.materials_rules.stock_swing);
        let drawn=stream(self.seed,RngTag::Market,u64::from(location.0)*8+stock.index() as u64,u64::from(week)).range(0,2*swing+1);
        Some(u32::try_from(mul_div(base,1000+i64::from(drawn)-i64::from(swing),1000).max(1)).expect("a price fits"))
    }
    /// What the shops of a place charged for a unit of a stock in each calendar week the
    /// world has seen, the first week first and this week last.
    pub fn stock_prices_by_week(&self,location:LocationId,stock:Stock)->Option<Vec<u32>> {
        (0..=calendar_week(self.time)).map(|week|self.stock_price_in_week(location,stock,week)).collect()
    }
    /// What a shop pays for a unit it would charge `price` for.
    fn stock_buyback(&self,price:u32)->u32 {u32::try_from(mul_div(i64::from(price),1000-i64::from(self.content.materials_rules.stock_spread),1000)).expect("a price fits")}
    pub(crate) fn observe_market(&self,player:&Player)->Option<StockQuotes> {
        let location=player.body.location;
        self.content.stock_market(location)?;
        let price=|stock:usize|self.stock_price(location,Stock::ALL[stock]).expect("the town has a market");
        // All ten prices use the same frozen haggling value. Its first evaluation
        // follows the first base price, preserving missing-market and price failures.
        let haggle=std::cell::OnceCell::new();
        let quote=|price,sign|crate::conditions::haggled(price,*haggle.get_or_init(||self.stat(player.id,a2_content::stats::Stat::Haggle,0)),self.content.tuning.haggle_step,sign);
        Some(StockQuotes {buy:std::array::from_fn(|stock|quote(price(stock),-1)),sell:std::array::from_fn(|stock|quote(self.stock_buyback(price(stock)),1))})
    }
    fn market_at(&self,id:PlayerId,vendor:VendorId)->Result<LocationId,Failure> {
        let location=self.players[id.index()].body.location;
        let shop=self.content.vendors.get(vendor.index()).ok_or(Failure::TargetUnavailable)?;
        if shop.location!=location {return Err(Failure::NotAtLocation);}
        if self.content.stock_market(location).is_none() {return Err(Failure::NotAllowedHere);}
        Ok(location)
    }
    pub(crate) fn buy_stock(&mut self,id:PlayerId,vendor:VendorId,stock:Stock,amount:u16)->Result<(),Failure> {
        if amount==0 {return Err(Failure::InvalidParams);}
        let location=self.market_at(id,vendor)?;
        let unit=self.vendor_charge(id,self.stock_price(location,stock).expect("the town has a market"));
        let cost=unit.checked_mul(u32::from(amount)).filter(|cost|*cost<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
        if self.players[id.index()].wallet<cost {return Err(Failure::InsufficientCol);}
        if self.bulk_room(id,stock)<u32::from(amount) {
            let shelf=&mut self.players[id.index()].apothecary.shelf;shelf.left=shelf.left.saturating_add(1);
            return Err(Failure::NoRoom);
        }
        self.add_stock(id,stock,amount, Some(crate::ledger::Source::Bought))?;
        self.players[id.index()].wallet-=cost;self.money_sinks+=u64::from(cost);self.ledger.money_sink(crate::ledger::MoneySink::BulkStock,u64::from(cost));self.ledger.stock_bought(stock,u64::from(cost));
        self.note_spent(id,ItemKind::Material,cost);
        self.remember_price(id,location,stock);
        self.record(Receipt::Buy {buyer:id,purchase:None,price:i32::try_from(cost).expect("price fits")},location);
        Ok(())
    }
    pub(crate) fn sell_stock(&mut self,id:PlayerId,vendor:VendorId,stock:Stock,amount:u16)->Result<(),Failure> {
        if amount==0 {return Err(Failure::InvalidParams);}
        let location=self.market_at(id,vendor)?;
        let unit=self.vendor_payment(id,self.stock_buyback(self.stock_price(location,stock).expect("the town has a market")));
        let paid=unit.checked_mul(u32::from(amount)).filter(|paid|*paid<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
        let balance=self.players[id.index()].wallet.checked_add(paid).ok_or(Failure::InvalidParams)?;
        self.spend_stock(id,stock,amount, Some(crate::ledger::Loss::Sold))?;
        self.players[id.index()].wallet=balance;self.money_sources+=u64::from(paid);self.ledger.money_source(crate::ledger::MoneySource::StockSales,u64::from(paid));self.ledger.stock_sold(stock,u64::from(paid));self.note_group_earnings(id,paid);
        self.note_earned(id,ItemKind::Material,paid);
        self.note_hide_sold(id,stock,amount,paid);
        self.remember_price(id,location,stock);
        self.record(Receipt::Sell {seller:id,sale:None,price:i32::try_from(paid).expect("price fits")},location);
        Ok(())
    }
    /// Buys bulk a shop sells by the piece, at the shop's price for it. What is bought is
    /// never a thing: it is so much more of its stock.
    pub(crate) fn buy_bulk(&mut self,id:PlayerId,vendor:VendorId,item:ItemKindId,qty:u16)->Result<(),Failure> {
        if qty==0 {return Err(Failure::InvalidParams);}
        let location=self.players[id.index()].body.location;
        let shop=self.content.vendors.get(vendor.index()).ok_or(Failure::TargetUnavailable)?;
        if shop.location!=location {return Err(Failure::NotAtLocation);}
        let price=shop.stock.iter().find(|line|line.item==item).ok_or(Failure::MissingItems)?.price;
        let cost=self.vendor_charge(id,u32::from(price)).checked_mul(u32::from(qty)).filter(|cost|*cost<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
        if self.players[id.index()].wallet<cost {return Err(Failure::InsufficientCol);}
        let Need::Stock(stock,amount)=self.content.need(item,qty) else {unreachable!("only bulk is bought as bulk");};
        self.add_stock(id,stock,amount, Some(crate::ledger::Source::Converted))?;self.ledger.item_source(item,crate::ledger::Source::Bought,u64::from(qty));self.ledger.item_loss(item,crate::ledger::Loss::ConvertedToStock,u64::from(qty));
        self.players[id.index()].wallet-=cost;self.money_sinks+=u64::from(cost);self.ledger.money_sink(crate::ledger::MoneySink::BulkStock,u64::from(cost));self.ledger.item_bought(item,u64::from(cost));
        self.note_spent(id,ItemKind::Material,cost);
        self.record(Receipt::Buy {buyer:id,purchase:None,price:i32::try_from(cost).expect("price fits")},location);
        Ok(())
    }
    /// Anyone standing in a town sees what it charges. Only someone who traded a stock
    /// there carries the price away with them, as the one thing they know of it elsewhere.
    pub(crate) fn remember_price(&mut self,id:PlayerId,location:LocationId,stock:Stock) {
        let Some(kind)=self.content.runtime.fact(FactName::StockPrice) else {return;};
        let key=FactKey {kind,a:u32::from(location.0),b:stock.index() as u32};
        if let Some(value)=self.truth(&key) {self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
    }

    // ── Drops ───────────────────────────────────────────────────────────────

    /// Takes a drop that is never a thing: bulk goes to the stock of whoever's turn it
    /// is and can carry it, by its worth, and an ingredient into their pantry at the
    /// grade it fell at. Says whether the drop was one of those.
    pub(crate) fn store_drop(&mut self,members:&[PlayerId],kind:ItemKindId)->bool {
        if let Some(material)=self.content.material(kind) {
            let (stock,worth)=(material.stock,material.worth);self.ledger.item_source(kind,crate::ledger::Source::Dropped,1);
            let content=self.content.clone();
            if let Some(owner)=self.loot_owner(members,|player|crate::life::apothecary::bulk_room(&content,player,stock)>0&&player.making.stocks[stock.index()]<u16::MAX)&&self.gain_stock(owner,stock,worth, Some(crate::ledger::Source::Converted))>0 {
                self.ledger.item_loss(kind,crate::ledger::Loss::ConvertedToStock,1);let taken=&mut self.players[owner.index()].making.taken;
                match taken.iter_mut().find(|(known,_)|*known==kind) {Some((_,count))=>*count=count.saturating_add(1),None=>taken.push((kind,1))}
            } else {self.ledger.item_loss(kind,crate::ledger::Loss::Discarded,1);if let Some(&first)=members.first() {self.left_behind(first,self.players[first.index()].body.location,kind);}}
            return true;
        }
        if self.content.ingredient(kind).is_some() {
            self.ledger.item_source(kind,crate::ledger::Source::Dropped,1);
            let shares=self.content.materials_rules.game_grades;
            // Whoever's turn it is takes it if their pantry has a place for one more kind of
            // thing. Its grade is drawn for them, the kind, the episode and how many they hold.
            let content=self.content.clone();
            let Some(owner)=self.loot_owner(members,|player|player.larder.pantry.len()<crate::life::MAX_PANTRY&&crate::life::apothecary::pack_free(&content,player)>0) else {self.ledger.item_loss(kind,crate::ledger::Loss::Discarded,1);
                if let Some(&first)=members.first() {self.left_behind(first,self.players[first.index()].body.location,kind);}
                return true;
            };
            let held:u64=self.players[owner.index()].larder.pantry.iter().filter(|held|held.kind==kind).map(|held|u64::from(held.qty)).sum();
            let roll=self.chance(DrawKind::GameGrade,owner,1<<63|u64::from(kind.0)<<32|u64::from(owner.0),u64::from(self.next_episode)<<20|held,Odds::range(0,1000)).value;
            let mut reached=0u32;
            let grade=shares.iter().position(|share|{reached+=u32::from(*share);roll<reached}).map_or(1,|index|u8::try_from(index+1).expect("five grades"));
            self.add_graded(owner,kind,grade,1, None).expect("whoever takes it has room for it");
            return true;
        }
        false
    }

    /// Whether the body a creature left meets a harvest's condition.
    fn harvest_met(&self,monster:MonsterId,harvest:&HarvestDef,carry:&Carryover)->bool {
        let Some(species)=self.links.monsters.get(monster.index()).copied().flatten() else {return false;};
        let body=&self.battle.bodies[self.battle.species[species.index()].body.index()];
        let Some(part)=body.parts.iter().position(|part|part.name==harvest.part) else {return false;};
        let (broken,gone)=part_state(body,carry,part);
        match harvest.state {HarvestState::Intact=>!broken&&!gone,HarvestState::Broken=>broken||gone,HarvestState::Severed=>gone}
    }
    /// Whether a creature that fell as `carry` shows may yield `kind` at all: anything
    /// but a key always may, and a key only from a body left as its harvest asks.
    pub(crate) fn body_yields(&self,monster:MonsterId,kind:ItemKindId,carry:&Carryover)->bool {
        self.content.key(kind).and_then(|key|key.harvest.as_ref()).is_none_or(|harvest|self.harvest_met(monster,harvest,carry))
    }
    /// The keys one fallen creature gives up beyond what its drop table lists, each
    /// judged by that creature's own body, and a note of any that someone there wanted
    /// and the fight spoiled.
    pub(crate) fn key_drops(&mut self,winners:&[PlayerId],location:LocationId,monster:MonsterId,carry:&Carryover,rng:&mut crate::chance::ChanceStream,spoiled:&mut Vec<ItemKindId>) {
        let content=self.content.clone();
        let listed=|kind:ItemKindId|content.monsters[monster.index()].drops.iter().any(|drop|drop.item==kind);
        for key in content.keys.iter().filter(|key|key.from==Origin::Drop(monster)) {
            if !self.body_yields(monster,key.item,carry) {
                if !spoiled.contains(&key.item)&&winners.iter().any(|member|self.wants_key(*member,key.item).is_some()) {spoiled.push(key.item);}
                continue;
            }
            if !listed(key.item)&&rng.roll(self,DrawKind::DropItem,winners[0],key.chance) {self.combat_drop(winners,location,key.item,None);}
        }
    }
    /// The keys given up by the creatures that fell fighting beside a boss, each judged by
    /// its own body as a creature met in the field is.
    pub(crate) fn guard_keys(&mut self,winners:&[PlayerId],location:LocationId,monster:MonsterId,guard:&[Carryover],episode:EpisodeId) {
        if !self.content.keys.iter().any(|key|key.from==Origin::Drop(monster)) {return;}
        let mut rng=self.chance_stream(RngTag::Drop,2<<62|u64::from(monster.0),u64::from(episode.0));
        let mut spoiled=Vec::new();
        for fallen in guard.iter().filter(|carry|carry.status==a2_battle::LifeState::Dead) {self.key_drops(winners,location,monster,fallen,&mut rng,&mut spoiled);}
        self.note_spoiled(winners,location,&spoiled);
    }
    pub(crate) fn note_spoiled(&mut self,winners:&[PlayerId],location:LocationId,spoiled:&[ItemKindId]) {
        for &kind in spoiled {
            let Some(&wanted_by)=winners.iter().find(|member|self.wants_key(**member,kind).is_some()) else {continue;};
            self.record(Receipt::HarvestSpoiled {harvester:wanted_by,material_kind:kind},location);
        }
    }

    // ── Keys ────────────────────────────────────────────────────────────────

    /// The keys the next tempering of someone's weapon asks for: those its recipe names,
    /// and where it is work that asks for one of the floor's tempering keys and they carry
    /// none, each of those, since any one of them will do. Nothing for an empty hand or a
    /// weapon that can take no more.
    pub(crate) fn tempering_asks(&self,id:PlayerId)->Vec<(ItemKindId,u16)> {
        let player=&self.players[id.index()];
        let Some(weapon)=player.weapon.map(|weapon|&self.items[weapon.index()]) else {return Vec::new();};
        let Some(recipe)=weapon.plus.checked_add(1).filter(|plus|u16::from(*plus)<=self.content.max_plus(weapon.kind,weapon.grade)).and_then(|plus|self.content.tempering(plus)) else {return Vec::new();};
        let (mut keys,any)=(recipe.keys.clone(),self.content.tempering_keys());
        if self.content.asks_tempering_key(recipe)&&!any.iter().any(|key|player.inventory.get(key).copied().unwrap_or(0)>0) {keys.extend(any.into_iter().map(|key|(key,1)));}
        keys
    }
    /// Whether someone is after a key they do not yet hold enough of, and the order
    /// they would fill with it if that is why: a key promised to someone, asked for by
    /// a quest they have taken, or wanted for the next tempering of their weapon or by
    /// a recipe they may follow: one they know, or the trade of a craft they have slotted.
    pub fn wants_key(&self,id:PlayerId,kind:ItemKindId)->Option<Option<CommitmentId>> {
        let player=&self.players[id.index()];
        let held=player.inventory.get(&kind).copied().unwrap_or(0);
        for cid in &player.standing.commitments {
            let commitment=&self.standing.commitments.get(cid.index()).expect("commitment ID is valid");
            if commitment.phase!=CPhase::Open {continue;}
            let promised:u32=commitment.obligations.iter().filter(|duty|duty.who==id&&duty.status==OStatus::Pending).filter_map(|duty|match &duty.duty {Duty::Give(bundle)=>Some(bundle),_=>None})
                .flat_map(|bundle|&bundle.goods).filter_map(|good|match good {Good::Items {kind:asked,qty} if *asked==kind=>Some(u32::from(*qty)),_=>None}).sum();
            if promised>u32::from(held) {return Some(Some(*cid));}
        }
        let asked_by_quest=player.quests.iter().any(|quest|match self.content.errand(*quest) {
            Some(errand)=>errand.needs.iter().any(|(asked,qty)|*asked==kind&&*qty>held),
            None=>self.content.quests.get(quest.index()).is_some_and(|quest|quest.needs==kind&&quest.quantity>held),
        });
        let tempering=self.tempering_asks(id).iter().any(|(asked,qty)|*asked==kind&&*qty>held);
        let names=|recipe:&a2_content::RecipeDef|recipe.keys.iter().any(|(asked,qty)|*asked==kind&&*qty>held);
        let recipe=player.making.recipes.iter().any(|recipe|names(&self.content.recipes[recipe.index()]))
            ||self.content.recipes.iter().any(|recipe|player.slots.contains(&Some(recipe.craft))&&names(recipe)&&self.content.trade_recipe(recipe));
        (asked_by_quest||tempering||recipe).then_some(None)
    }
    /// Who among `members` a key should go to before anyone's turn is asked: the first
    /// who is after it and can carry it.
    pub(crate) fn key_seeker(&self,members:&[PlayerId],kind:ItemKindId)->Option<PlayerId> {
        self.content.key(kind)?;
        members.iter().copied().find(|member|{let player=&self.players[member.index()];self.wants_key(*member,kind).is_some()&&(player.inventory.contains_key(&kind)||i64::try_from(player.inventory.len()).expect("stacks fit")<MAX_STACK_KINDS)})
    }
    /// A key has come into someone's hands. They now know where it comes from, and the
    /// taking is told with the order it fills, if it fills one.
    pub fn key_gained(&mut self,id:PlayerId,kind:ItemKindId,location:LocationId) {
        if self.content.key(kind).is_none() {return;}
        // The order is asked after the key is held, so it is found by what is still pending of it.
        let order=self.players[id.index()].standing.commitments.iter().copied().find(|cid|{let commitment=&self.standing.commitments.get(cid.index()).expect("commitment ID is valid");commitment.phase==CPhase::Open&&commitment.obligations.iter().any(|duty|duty.who==id&&duty.status==OStatus::Pending&&matches!(&duty.duty,Duty::Give(bundle) if bundle.goods.iter().any(|good|matches!(good,Good::Items {kind:asked,..} if *asked==kind))))});
        self.record(Receipt::KeyTaken {finder:id,order:(order),key_kind:kind},location);
        self.learn_key_source(id,kind,Source::Observed,Permille::ONE);
    }
    pub(crate) fn learn_key_source(&mut self,id:PlayerId,kind:ItemKindId,source:Source,confidence:Permille) {
        let Some(fact)=self.content.runtime.fact(FactName::KeySource) else {return;};
        let key=FactKey {kind:fact,a:u32::from(kind.0),b:0};
        let Some(value)=self.truth(&key) else {return;};
        let hops=u8::from(source!=Source::Observed);
        self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value,confidence,source,hops,learned:self.time,contested:false});
    }
    /// A town's smith says what the next tempering of a weapon asks for, and of a key it
    /// asks for, where one is to be had: each day, to whoever is in a town that has a
    /// smith and carries a weapon whose next tempering asks for a key.
    pub(crate) fn smiths_say_what_a_tempering_needs(&mut self) {
        if self.content.keys.is_empty() {return;}
        let content=self.content.clone();
        for index in 0..self.players.len() {
            let player=&self.players[index];
            if !player.is_alive()||!content.vendors.iter().any(|vendor|vendor.smith&&vendor.location==player.body.location) {continue;}
            let id=player.id;
            for (kind,_) in self.tempering_asks(id) {self.learn_key_source(id,kind,Source::Observed,Permille::ONE);}
        }
    }
    /// Where a key is to be had: where what carries it is met, or where it lies.
    pub(crate) fn key_source(&self,key:&KeyDef)->Option<LocationId> {
        match key.from {
            // Something met in the field is had where it is met; a boss's guard, in the boss's room.
            Origin::Drop(monster)=>self.content.locations.iter().find(|location|location.encounter_table.is_some_and(|table|self.content.encounter_tables[table.index()].groups.iter().any(|group|group.monster==monster))).map(|location|location.id)
                .or_else(||self.content.bosses.iter().find(|boss|boss.sentinel==monster).map(|boss|boss.location)),
            Origin::Forage(location)|Origin::Find(location)=>Some(location),
            Origin::BossPart(boss)|Origin::BossReward(boss)=>Some(self.content.bosses[boss.index()].location),
            Origin::Fish(water)=>Some(self.content.waters[water.index()].location),
            Origin::Game(game)=>Some(self.content.game[game.index()].location),
            Origin::Quest(errand)=>Some(self.content.errands[errand.index()].giver),
            Origin::Chest(chest)=>Some(self.content.chests[chest.index()].location),
            Origin::Shop(vendor)=>vendor.map(|vendor|self.content.vendors[vendor.index()].location),
            // What is grown is had wherever a garden is: nowhere in particular.
            Origin::Garden=>None,
        }
    }
    /// What a party's leader tells it about how to fight creatures of `body`: nothing,
    /// unless someone in the party is after a key those creatures carry and the leader
    /// knows what the key needs. Then the part is gone for if it must be broken or
    /// taken off, and the blows are sent to the largest other part if it must be left whole.
    pub(crate) fn harvest_orders(&self,party:&[PlayerId],from:Origin,body:a2_battle::BodyPlanId)->Vec<Order> {
        let Some(&first)=party.first() else {return Vec::new();};
        let leader=self.group_leader(first).filter(|leader|party.contains(leader)).unwrap_or(first);
        let Some(fact)=self.content.runtime.fact(FactName::KeySource) else {return Vec::new();};
        let body=&self.battle.bodies[body.index()];
        for key in self.content.keys.iter().filter(|key|key.from==from) {
            let Some(harvest)=&key.harvest else {continue;};
            if !party.iter().any(|member|self.wants_key(*member,key.item).is_some()) {continue;}
            let known=FactKey {kind:fact,a:u32::from(key.item.0),b:0};
            if self.players[leader.index()].beliefs.binary_search_by_key(&known,|belief|belief.key).is_err() {continue;}
            let Some(part)=body.parts.iter().position(|part|part.name==harvest.part) else {continue;};
            let related=|other:usize|{let above=|mut at:usize,of:usize|{while let Some(parent)=body.parts[at].parent {at=parent.index();if at==of {return true;}}false};other==part||above(other,part)||above(part,other)};
            let aim=match harvest.state {
                HarvestState::Broken|HarvestState::Severed=>Some(part),
                HarvestState::Intact=>(0..body.parts.len()).filter(|other|!related(*other)).max_by_key(|other|(body.parts[*other].weight,std::cmp::Reverse(*other))),
            };
            if let Some(aim)=aim {return vec![Order::FocusPart(body.parts[aim].name_tag)];}
        }
        Vec::new()
    }
    pub(crate) fn monster_orders(&self,party:&[PlayerId],monster:MonsterId)->Vec<Order> {
        if self.content.keys.is_empty() {return Vec::new();}
        let Some(species)=self.links.monsters.get(monster.index()).copied().flatten() else {return Vec::new();};
        self.harvest_orders(party,Origin::Drop(monster),self.battle.species[species.index()].body)
    }

    // ── Chests, and what lies about a place ─────────────────────────────────

    /// Gives someone a thing of its own, or leaves it lying where they stand if they
    /// can carry no more.
    pub(crate) fn hand_unique(&mut self,id:PlayerId,kind:ItemKindId,source:crate::ledger::Source)->ItemId {
        let item=self.create_item(kind,id, source);
        if self.players[id.index()].unique_items.len()>16 {self.transfer_item(item,ItemOwner::Location(self.players[id.index()].body.location));}
        item
    }
    /// Gives someone a key by the stack, if they can carry another kind of thing.
    pub(crate) fn hand_key(&mut self,id:PlayerId,kind:ItemKindId,location:LocationId,source:crate::ledger::Source)->bool {
        if self.hand_items(id,kind,1,source)==0 {return false;}
        self.key_gained(id,kind,location);
        true
    }
    pub(crate) fn hand_items(&mut self,id:PlayerId,kind:ItemKindId,quantity:u16,source:crate::ledger::Source)->u16 {
        let player=&self.players[id.index()];
        let held=player.inventory.get(&kind).copied().unwrap_or(0);
        let room=if player.inventory.contains_key(&kind)||i64::try_from(player.inventory.len()).expect("stacks fit")<MAX_STACK_KINDS {u16::MAX-held}else{0};
        let accepted=quantity.min(room);
        if accepted>0 {
            *self.players[id.index()].inventory.entry(kind).or_default()+=accepted;
            self.tuning_good_added(id,crate::tuning_trace::TraceGood::Items(kind),accepted,Some(source));
        }
        self.ledger.item_source(kind,source,u64::from(quantity));
        if accepted<quantity {self.ledger.item_loss(kind,crate::ledger::Loss::Discarded,u64::from(quantity-accepted));}
        accepted
    }
    pub(crate) fn search_place(&mut self,id:PlayerId,location:LocationId,episode:EpisodeId) {
        let content=self.content.clone();
        let mut rng=self.chance_stream(RngTag::Chest,u64::from(id.0),u64::from(episode.0));
        // What is found lying about: a key of the place, and a book someone fell with.
        for key in content.keys.iter().filter(|key|key.from==Origin::Find(location)) {
            if rng.roll(self,DrawKind::FindKey,id,key.chance) {self.hand_key(id,key.item,location, crate::ledger::Source::Found);}
        }
        let lying:Vec<ItemId>=self.items.iter().filter(|item|item.owner==ItemOwner::Location(location)&&content.items[item.kind.index()].kind==ItemKind::Book).map(|item|item.id).collect();
        for item in lying {if self.players[id.index()].unique_items.len()<16 {self.transfer_item(item,ItemOwner::Player(id));self.record(Receipt::BookFound {finder:id,book:item,recovered:1},location);}}
        if rng.roll(self,DrawKind::BookNotice,id,Permille::new(i32::from(content.materials_rules.chest_notice))) {self.find_book(id,location);}
        let Some(fact)=content.runtime.fact(FactName::ChestUnopened) else {return;};
        let searching=self.reach(id,SkillName::Searching);
        for chest in content.chests.iter().filter(|chest|chest.location==location) {
            let key=FactKey {kind:fact,a:u32::from(chest.id.0),b:0};
            let believed=self.players[id.index()].beliefs.binary_search_by_key(&key,|belief|belief.key).ok().map(|at|self.players[id.index()].beliefs[at].value);
            if self.chests[chest.id.index()].opened_by.is_some() {
                // Someone who came for it learns better; nobody else learns that it ever was.
                if believed==Some(1) {
                    self.record(Receipt::ChestEmpty {finder:id,chest:chest.id},location);
                    self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:0,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
                }
                continue;
            }
            let noticed=rng.roll(self,DrawKind::ChestNotice,id,Permille::new(i32::from(content.materials_rules.chest_notice)+i32::from(searching)));
            if believed!=Some(1)&&!noticed {continue;}
            if searching<chest.searching_min {
                self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
                continue;
            }
            self.chests[chest.id.index()].opened_by=Some(id);
            // A chest holds every copy of its book that the world has.
            let copies=chest.book.and_then(|book|content.book(book)).and_then(|book|book.copies).unwrap_or(1);
            let mut book=None;
            if let Some(kind)=chest.book {for _ in 0..copies.max(1) {book=Some(self.hand_unique(id,kind, crate::ledger::Source::Found));}}
            self.record(Receipt::ChestOpened {opener:id,find:(book),chest:chest.id},location);
            if let Some(gear)=chest.gear {self.hand_unique(id,gear, crate::ledger::Source::Found);}
            if let Some(found)=chest.key {self.hand_key(id,found,location, crate::ledger::Source::Found);}
            for reward in &chest.items {self.hand_items(id,reward.item,reward.quantity,crate::ledger::Source::Found);}
            self.players[id.index()].wallet=self.players[id.index()].wallet.checked_add(chest.col).expect("wallet fits");self.money_sources+=u64::from(chest.col);self.ledger.money_source(crate::ledger::MoneySource::Chest,u64::from(chest.col));self.note_group_earnings(id,chest.col);
            self.find_favourite_in_chest(id,&mut rng);
            if believed.is_some() {self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:0,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
        }
    }
    /// Now and then, whatever else a chest held, it also held a genuine dish of home: some
    /// person's favourite, whose it is nobody's doing but luck's.
    pub(crate) fn find_favourite_in_chest(&mut self,id:PlayerId,rng:&mut crate::chance::ChanceStream) {
        let content=self.content.clone();
        let Some(fare)=content.fare.as_ref() else {return;};
        let genuine:Vec<&DishDef>=content.dishes.iter().filter(|dish|dish.genuine).collect();
        if genuine.is_empty()||!rng.roll(self,DrawKind::ChestFavourite,id,Permille::new(i32::from(fare.favourite_odds))) {return;}
        let pick=rng.range(self,DrawKind::ChestFavourite,id,0,genuine.len() as u32) as usize;
        self.add_graded(id,genuine[pick].item,fare.fine_grade,1,Some(crate::ledger::Source::Found)).expect("a genuine dish is food a chest can hold");
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use a2_content::runtime::ChronicleName;
    use super::*;
    use a2_base::SimTime;
    use a2_content::*;
    use a2_protocol::{Act, Action, Bundle, Proposal, Turn, Window};

    pub(crate) const TOWN:LocationId=LocationId(0);
    pub(crate) const HOLLOW:LocationId=LocationId(2);
    pub(crate) const HIDE:ItemKindId=ItemKindId(2);
    pub(crate) const IRON:ItemKindId=ItemKindId(3);
    pub(crate) const AMBER:ItemKindId=ItemKindId(4);
    pub(crate) const IRONWORK:ItemKindId=ItemKindId(5);
    pub(crate) const PAGE:ItemKindId=ItemKindId(6);
    pub(crate) const MEAT:ItemKindId=ItemKindId(7);
    pub(crate) const PRIMER:ItemKindId=ItemKindId(8);
    pub(crate) const SMITHING:SkillId=SkillId(1);
    pub(crate) const SEARCHING:SkillId=SkillId(2);
    pub(crate) const FALCHION:RecipeId=RecipeId(0);
    pub(crate) const BLADE:RecipeId=RecipeId(1);
    pub(crate) const TEMPER:RecipeId=RecipeId(2);

    /// The shared fixture with something of everything bulk, keys, books and chests
    /// have: two kinds of bulk, a key found in a hollow, a chest there holding both
    /// copies of a book that asks for the key, a primer a shop sells, an errand that
    /// pays in the primer, and a town that trades in bulk.
    pub(crate) fn pack()->Content {
        let mut content=crate::tests::fixture();
        content.population.count=3;content.names.push("Three".into());
        content.tuning.copy_guide_minutes=30;
        let field=content.locations[1].clone();
        content.locations.push(LocationDef {id:HOLLOW,name:"Hollow".into(),..field});
        content.edges.push(EdgeDef {id:EdgeId(1),from:TOWN,to:HOLLOW,minutes:30,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
        let thing=|id:ItemKindId,name:&str,kind:ItemKind,sell:u32|ItemKindDef {id,name:name.into(),kind,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:sell*2,sell_price:sell,weapon_type:None, armor_slot:if kind==a2_content::ItemKind::Armor {Some(a2_base::ArmorSlot::Torso)}else{None}};
        content.items.extend([thing(HIDE,"Boar Hide",ItemKind::Material,5),thing(IRON,"Kobold Iron",ItemKind::Material,20),thing(AMBER,"Hollow Amber",ItemKind::Key,60),thing(IRONWORK,"Kobold Ironwork",ItemKind::Book,40),
            thing(PAGE,"Blank Page",ItemKind::Page,2),thing(MEAT,"Boar Meat",ItemKind::Ingredient,3),thing(PRIMER,"The Apprentice's Hammer",ItemKind::Book,30)]);
        content.materials=vec![MaterialDef {item:HIDE,stock:Stock::Hide,worth:1},MaterialDef {item:IRON,stock:Stock::Metal,worth:4}];
        content.keys.push(KeyDef {item:AMBER,from:Origin::Find(HOLLOW),harvest:None,chance:Permille::ONE});
        content.ingredients.push(IngredientDef {item:MEAT,group:Some(FoodGroup::RedMeat),from:Origin::Drop(MonsterId(0))});
        let recipe=|id:RecipeId,name:&str,keys:Vec<(ItemKindId,u16)>|RecipeDef {id,name:name.into(),craft:SMITHING,station:Station::Forge,tier:ItemRarity::Common,makes:Made::Part(Part::Fittings),quantity:1,difficulty:0,minutes:30,fuel:Vec::new(),parts:Vec::new(),keys,ingredients:Vec::new(),servings:None,batch_days:0,ages:false,needs_cask:false};
        content.recipes=vec![recipe(FALCHION,"a fang-edged falchion",vec![(AMBER,1)]),recipe(BLADE,"a plain blade",Vec::new())];
        content.books=vec![BookDef {item:IRONWORK,craft:Some(SMITHING),teaches:vec![FALCHION],facts:Vec::new(),min_proficiency:300,from:Origin::Chest(ChestId(0)),copies:Some(2),price:None},
            BookDef {item:PRIMER,craft:Some(SMITHING),teaches:vec![BLADE],facts:Vec::new(),min_proficiency:0,from:Origin::Shop(Some(VendorId(0))),copies:None,price:Some(240)}];
        content.chests.push(ChestDef {id:ChestId(0),name:"root-cache".into(),location:HOLLOW,describe:String::new(),searching_min:300,book:Some(IRONWORK),key:Some(AMBER),gear:None,items:vec![ChestItem {item:HIDE,quantity:2}],col:250});
        content.errands.push(ErrandDef {id:ErrandId(0),name:"hides".into(),title:"Hides for the Tanner".into(),giver:TOWN,summary:String::new(),needs:vec![(HIDE,10)],reward_book:Some(PRIMER),reward_ingredient:None,reward_key:None,reward_col:40});
        content.stock_markets.push(StockMarketDef {location:TOWN,prices:[20,34,10,26,32]});
        content.materials_rules=MaterialsDef {stock_spread:750,stock_swing:150,game_grades:[0,1000,0,0,0],third_slot_level:6,chest_notice:1000,lesson_minutes:60,lesson_fee:60,loan_minutes:120,
            order_days:2,order_markup:3000,order_offer:300,book_resale:600,purchase_share:500,hunt_hours:2,leaning:600,errand_grade:3,apprenticeship:Default::default()};
        // The first tempering: four hides and a bar of iron, as so much of their stocks.
        content.recipes.push(RecipeDef {makes:Made::Tempering {plus:1,success:Permille::ONE},fuel:vec![(Stock::Hide,4),(Stock::Metal,4)],..recipe(TEMPER,"a first tempering",Vec::new())});
        for (name,args,value) in [("stock-price",vec![FactType::Location,FactType::Stock],FactType::Col),("key-source",vec![FactType::Item],FactType::Location),("chest-unopened",vec![FactType::Chest],FactType::Bool),("player-skill",vec![FactType::Player,FactType::Skill],FactType::Proficiency)] {
            content.facts.push(FactKindDef {id:FactKindId(u16::try_from(content.facts.len()).unwrap()),name:name.into(),args,value,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:10,lie_allowed:true,truth:Some(name.into()),track:false,floor:1,cap:16});
        }
        for name in ["key-taken","harvest-spoiled","chest-opened","chest-empty","book-read","book-bought","book-sold","book-lent","book-returned","book-copied","book-found","book-lost","lesson-given","last-reader-died","guide-copied"] {
            if content.chronicle_kinds.iter().any(|kind|kind.name==name) {continue;}
            content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});
        }
        // What a person weighing a journey reads: nobody in this world is put off by a place they do not know.
        for name in ["risk-levels-by-boldness","uncertainty-danger-by-travel-minutes"] {content.curves.push(CurveDef {id:CurveId(u16::try_from(content.curves.len()).unwrap()),name:name.into(),curve:a2_base::Curve::new(&[(0,0),(1000,0)]).unwrap()});}
        for name in ["taught-me","commitment-kept","commitment-broken","fair-trade","refused-my-proposal","withdrew-in-advance"] {
            content.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:name.into(),trust:0,affinity:0,respect:100,familiarity:10,memory:false});
        }
        content
    }
    #[test]
    fn a_makers_known_recipe_reserves_its_key_before_the_loot_turn() {
        let mut content=pack();
        content.careers.push(CareerDef {id:CareerId(0),name:"smith".into(),slot:Some(SMITHING),goals:Vec::new(),considerations:Vec::new(),settled:None});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        let maker=PlayerId(0);
        world.players[maker.index()].slots[1]=Some(SMITHING);
        world.players[maker.index()].proficiency.insert(SMITHING,Permille::new(400));
        world.players[maker.index()].mind.career=Some(CareerId(0));
        world.learn_recipe(maker,FALCHION);
        assert_eq!(world.wants_key(maker,AMBER),Some(None),"one that falls to them in a fight is theirs before anyone's turn");
    }

    pub(crate) fn world()->World {let mut world=World::new(&pack(),&a2_battle::BattlePack::default(),7);world.queue.clear();world}
    pub(crate) fn act(world:&mut World,id:PlayerId,act:Act)->Result<(),Failure> {
        let report=world.apply(id,Turn {acts:vec![act],action:Action::Wait {minutes:1}});
        // The wait is only there to carry the act: the next one is not kept waiting for it.
        world.players[id.index()].activity=None;world.queue.clear();
        report.act_failures.first().map_or(Ok(()),|(_,failure)|Err(failure.clone()))
    }
    pub(crate) fn told(world:&World,name:ChronicleName)->Vec<&ChronicleEvent> {let kind=world.content.runtime.chronicle(name).unwrap();world.chronicle.iter().filter(|event|event.kind==kind).collect()}

    #[test]
    fn haggle_market_quotes_match_individual_prices_and_preserve_missing_market() {
        use a2_content::stats::{ModifierDef,ModifierKind,Stat};
        let mut world=world();
        let kind=ConditionId(u16::try_from(world.content.conditions.len()).unwrap());
        {let content=std::sync::Arc::make_mut(&mut world.content);content.tuning.haggle_step=15;
            content.conditions.push(a2_content::ConditionDef {id:kind,name:"haggling-test".into(),title:String::new(),slot:None,describe:String::new(),lasts_minutes:600,graded:true,modifiers:Vec::new(),in_a_fight:None,then:None});
            content.nerve.levels=[20,40,60,80,100].into_iter().map(|at|a2_content::NerveLevelDef {at,title:String::new(),modifiers:vec![ModifierDef {stat:Stat::Haggle,kind:ModifierKind::Flat,amount:-1,per_level:false}]}).collect();
            // The runtime indexes every condition, so one added here is indexed before it is held.
            content.resolve_runtime().unwrap();
        }
        world.players[0].conditions=vec![ActiveCondition {kind,grade:1,until:a2_base::SimTime(600)}];
        for (flat,scale) in [(-3,0),(3,125),(0,-1500)] {
            std::sync::Arc::make_mut(&mut world.content).conditions[kind.index()].modifiers=vec![ModifierDef {stat:Stat::Haggle,kind:ModifierKind::Flat,amount:flat,per_level:true},ModifierDef {stat:Stat::Haggle,kind:ModifierKind::Scale,amount:scale,per_level:true}];
            for grade in [1,5] {for stress in [0,55,100] {
                world.players[0].conditions[0].grade=grade;world.players[0].nerve.stress=stress;
                let player=&world.players[0];let quotes=world.observe_market(player).unwrap();
                for stock in Stock::ALL {
                    let price=world.stock_price(player.body.location,*stock).unwrap();
                    assert_eq!(quotes.buy[stock.index()],world.vendor_charge(player.id,price));
                    assert_eq!(quotes.sell[stock.index()],world.vendor_payment(player.id,world.stock_buyback(price)));
                }
            }}
        }
        std::sync::Arc::make_mut(&mut world.content).conditions[kind.index()].modifiers=vec![ModifierDef {stat:Stat::Haggle,kind:ModifierKind::Flat,amount:i16::MAX,per_level:true},ModifierDef {stat:Stat::Haggle,kind:ModifierKind::Scale,amount:i16::MAX,per_level:true}];
        world.players[0].conditions[0].grade=u8::MAX;world.players[0].body.location=HOLLOW;
        assert_eq!(world.observe_market(&world.players[0]),None);
        world.players[0].body.location=TOWN;
        let panic_text=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|text|(*text).to_owned())).unwrap();
        let expected=panic_text(std::panic::catch_unwind(||world.vendor_charge(PlayerId(0),world.stock_price(TOWN,Stock::Hide).unwrap())).unwrap_err());
        let actual=panic_text(std::panic::catch_unwind(||world.observe_market(&world.players[0])).unwrap_err());
        assert_eq!(actual,expected);
    }

    #[test]
    fn a_material_drop_converts_the_raw_piece_into_only_the_stock_that_fits() {
        let mut world=world();let me=PlayerId(0);world.add_stock(me,Stock::Metal,u16::MAX-2,Some(crate::ledger::Source::Birth)).unwrap();
        world.combat_drop(&[me],HOLLOW,IRON,None);
        assert_eq!(world.ledger.items[IRON.index()].sources[crate::ledger::Source::Dropped as usize],1);assert_eq!(world.ledger.items[IRON.index()].losses[crate::ledger::Loss::ConvertedToStock as usize],1);
        assert_eq!(world.ledger.stocks[Stock::Metal.index()].sources[crate::ledger::Source::Converted as usize],2);assert_eq!(world.ledger_holdings().items[IRON.index()],0);
        world.validate_invariants().unwrap();
    }
    #[test]
    fn a_drop_of_bulk_is_stock_by_its_worth_and_is_never_a_thing() {
        let mut world=world();let me=PlayerId(0);
        for _ in 0..3 {world.combat_drop(&[me],HOLLOW,HIDE,None);}
        world.combat_drop(&[me],HOLLOW,IRON,None);
        let player=&world.players[me.index()];
        assert_eq!((player.making.stocks[Stock::Hide.index()],player.making.stocks[Stock::Metal.index()]),(3,4));
        assert!(!player.inventory.contains_key(&HIDE)&&!player.inventory.contains_key(&IRON));
        assert_eq!(player.making.taken,[(HIDE,3),(IRON,1)],"the names are kept for the telling of the episode");
        // What cannot be carried is left where it fell: a pack with no place free takes only
        // what goes in beside what it already holds of a stock.
        world.add_stock(me,Stock::Hide,55,Some(crate::ledger::Source::Birth)).unwrap();world.spend_stock(me,Stock::Metal,4,Some(crate::ledger::Loss::Discarded)).unwrap();
        {let content=std::sync::Arc::make_mut(&mut world.content);content.household.places=a2_content::PlacesDef {stack:10,stock:20,parts:5,remedy:3};content.apothecary.pack_places=1;}
        let full=u16::try_from(world.pack_used(me)).unwrap();
        std::sync::Arc::make_mut(&mut world.content).apothecary.pack_places=full;
        world.combat_drop(&[me],HOLLOW,IRON,None);
        assert_eq!((world.players[me.index()].making.stocks,world.players[me.index()].apothecary.shelf.left),([58,0,0,0,0],1),"iron would begin a place the pack does not have");
        for _ in 0..3 {world.combat_drop(&[me],HOLLOW,HIDE,None);}
        assert_eq!(world.players[me.index()].making.stocks,[60,0,0,0,0],"the third place of hide had room for two units more");
        world.validate_invariants().unwrap();
        std::sync::Arc::make_mut(&mut world.content).apothecary.pack_places=0;
        // An ingredient goes to the pantry at the grade it fell at.
        world.combat_drop(&[me],HOLLOW,MEAT,None);
        assert_eq!(world.players[me.index()].larder.pantry.iter().map(|held|(held.kind,held.grade,held.qty)).collect::<Vec<_>>(),[(MEAT,2,1)]);
    }

    #[test]
    fn the_trade_of_a_slotted_craft_asks_for_its_keys_as_a_recipe_learned_does() {
        let mut content=pack();
        // A recipe no book teaches is the craft's own trade.
        let mut charm=content.recipes[BLADE.index()].clone();
        charm.id=RecipeId(3);charm.name="a charm".into();charm.keys=vec![(AMBER,1)];
        content.recipes.push(charm);
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        let me=PlayerId(0);
        assert_eq!(world.wants_key(me,AMBER),None,"someone without the craft has no use for it");
        world.players[me.index()].slots[1]=Some(SMITHING);
        assert_eq!(world.wants_key(me,AMBER),Some(None));
        world.players[me.index()].inventory.insert(AMBER,1);
        assert_eq!(world.wants_key(me,AMBER),None,"one is enough");
    }

    #[test]
    fn between_two_people_bulk_goes_for_less_than_a_shop_asks_and_more_than_it_pays() {
        let mut content=pack();
        content.crafting.maker_discount=800;
        assert_eq!((bulk_price(&content,20,5,false),bulk_price(&content,20,5,true)),(16,9),"whoever burns it pays a fifth under the shop; a dealer pays a fifth of the shop's price over what the shop would");
        assert_eq!(bulk_price(&content,1,0,true),1,"never for nothing");
    }

    #[test]
    fn a_town_buys_and_sells_bulk_by_the_unit_at_its_price_for_the_week() {
        let mut world=world();let me=PlayerId(0);let vendor=VendorId(0);
        let price=world.stock_price(TOWN,Stock::Hide).unwrap();
        assert!((17..=23).contains(&price),"the week's price is within the swing of the ordinary one: {price}");
        assert_eq!(world.stock_price(TOWN,Stock::Hide),Some(price));
        assert_eq!(world.stock_price(HOLLOW,Stock::Hide),None);
        let before=world.players[me.index()].wallet;
        act(&mut world,me,Act::BuyStock {vendor,stock:Stock::Hide,amount:6}).unwrap();
        assert_eq!((world.players[me.index()].making.stocks[0],world.players[me.index()].wallet),(6,before-6*price));
        act(&mut world,me,Act::SellStock {vendor,stock:Stock::Hide,amount:4}).unwrap();
        let paid=price*250/1000;
        assert_eq!((world.players[me.index()].making.stocks[0],world.players[me.index()].wallet),(2,before-6*price+4*paid),"a shop pays a quarter of what it charges");
        // What went over the counter is counted as material, each way.
        let dealings=world.players[me.index()].making.dealings;
        assert_eq!((dealings.spent_on(ItemKind::Material),dealings.earned_from(ItemKind::Material),dealings.spent.iter().sum::<u32>(),dealings.earned.iter().sum::<u32>()),(6*price,4*paid,6*price,4*paid));
        assert_eq!(act(&mut world,me,Act::SellStock {vendor,stock:Stock::Hide,amount:3}),Err(Failure::MissingItems));
        assert_eq!(act(&mut world,me,Act::BuyStock {vendor,stock:Stock::Metal,amount:0}),Err(Failure::InvalidParams));
        assert_eq!(act(&mut world,me,Act::BuyStock {vendor,stock:Stock::Wood,amount:100}),Err(Failure::InsufficientCol));
        world.players[me.index()].wallet=100_000;
        // A pack of four places has no room for five places of wood.
        {let content=std::sync::Arc::make_mut(&mut world.content);content.household.places=a2_content::PlacesDef {stack:10,stock:20,parts:5,remedy:3};content.apothecary.pack_places=4;}
        assert_eq!(act(&mut world,me,Act::BuyStock {vendor,stock:Stock::Wood,amount:100}),Err(Failure::NoRoom),"more than can be carried");
        std::sync::Arc::make_mut(&mut world.content).apothecary.pack_places=0;
        // Whoever traded a stock carries its price away; what was only seen is not kept.
        let fact=world.content.runtime.fact(FactName::StockPrice).unwrap();
        let known:Vec<_>=world.players[me.index()].beliefs.iter().filter(|belief|belief.key.kind==fact).map(|belief|(belief.key.a,belief.key.b,belief.value)).collect();
        assert_eq!(known,[(0,0,i32::try_from(price).unwrap())]);
        let seen=world.observe(me).here.life.market.unwrap();
        assert_eq!((seen.buy[0],seen.sell[0]),(price,paid));
        // Away from a market there is nothing to trade with.
        world.players[me.index()].body.location=HOLLOW;
        assert_eq!(act(&mut world,me,Act::SellStock {vendor,stock:Stock::Hide,amount:1}),Err(Failure::NotAtLocation));
        assert!(world.observe(me).here.life.market.is_none());
        assert_eq!(world.money_sources+u64::from(world.content.population.wallet)*3+100_000-u64::from(before-6*price+4*paid),world.players.iter().map(|player|u64::from(player.wallet)).sum::<u64>()+world.money_sinks,"col is conserved");
    }

    #[test]
    fn the_price_of_a_week_gone_by_can_be_asked_for_again() {
        let mut world=world();
        let first=world.stock_price(TOWN,Stock::Hide).unwrap();
        assert_eq!(world.stock_prices_by_week(TOWN,Stock::Hide),Some(vec![first]));
        assert_eq!(world.stock_prices_by_week(HOLLOW,Stock::Hide),None,"a place with no market has no prices");
        // Two weeks on there are three weeks of prices: the first as it was, and the last this week's.
        world.time=a2_base::SimTime(15*1440);
        let weeks=world.stock_prices_by_week(TOWN,Stock::Hide).unwrap();
        assert_eq!((weeks.len(),weeks[0],weeks[2]),(3,first,world.stock_price(TOWN,Stock::Hide).unwrap()));
        assert!(weeks.iter().all(|price|(17..=23).contains(price)),"every week's price is within the swing: {weeks:?}");
    }

    #[test]
    fn a_bill_is_paid_from_stock_whole_or_not_at_all() {
        let mut world=world();let me=PlayerId(0);
        let bill=vec![(HIDE,4),(IRON,1)];
        world.add_stock(me,Stock::Hide,4, Some(crate::ledger::Source::Birth)).unwrap();world.add_stock(me,Stock::Metal,3, Some(crate::ledger::Source::Birth)).unwrap();
        assert!(!world.holds_bill(me,&bill));
        assert_eq!(world.pay_bill(me,&bill, crate::ledger::Loss::Used),Err(Failure::MissingItems));
        assert_eq!(world.players[me.index()].making.stocks,[4,3,0,0,0],"a refusal takes nothing");
        // What a person is shown of themself says the same, in the bill's own things.
        assert_eq!(bill_short(&crate::view::AgentView::from_observation(&world.observe(me)),&world.content,&bill),[(IRON,1)]);
        world.add_stock(me,Stock::Metal,2, Some(crate::ledger::Source::Birth)).unwrap();
        assert!(bill_short(&crate::view::AgentView::from_observation(&world.observe(me)),&world.content,&bill).is_empty());
        world.pay_bill(me,&bill, crate::ledger::Loss::Used).unwrap();
        assert_eq!(world.players[me.index()].making.stocks,[0,1,0,0,0]);
        // Two lines of one stock are owed together.
        world.add_stock(me,Stock::Hide,5, Some(crate::ledger::Source::Birth)).unwrap();
        assert!(world.holds_bill(me,&[(HIDE,5)])&&!world.holds_bill(me,&[(HIDE,3),(HIDE,3)]));
        assert_eq!(bill_short(&crate::view::AgentView::from_observation(&world.observe(me)),&world.content,&[(HIDE,3),(HIDE,3)]),[(HIDE,1)]);
    }

    #[test]
    fn bulk_changes_hands_as_stock_and_never_as_things() {
        let mut world=world();let (seller,buyer)=(PlayerId(0),PlayerId(1));
        world.add_stock(seller,Stock::Hide,8, Some(crate::ledger::Source::Birth)).unwrap();
        let window=Window {start:world.time,end:SimTime(world.time.0+60)};
        let offer=|goods|Proposal::Exchange {give:Bundle {goods},want:Bundle {goods:vec![Good::Col {amount:40}]},at:TOWN,window:window.clone()};
        assert_eq!(world.propose(seller,buyer,offer(vec![Good::Items {kind:HIDE,qty:8}]),None),Err(Failure::InvalidParams),"a hide is not a thing to hand over");
        assert_eq!(world.propose(seller,buyer,offer(vec![Good::Stock {stock:Stock::Hide,amount:9}]),None),Err(Failure::MissingItems));
        world.players[buyer.index()].making.stocks=[0,55,0,0,0];
        // Three places of iron fill a pack of three: there is none for hide.
        {let content=std::sync::Arc::make_mut(&mut world.content);content.household.places=a2_content::PlacesDef {stack:10,stock:20,parts:5,remedy:3};content.apothecary.pack_places=3;}
        assert_eq!(world.propose(seller,buyer,offer(vec![Good::Stock {stock:Stock::Hide,amount:8}]),None),Err(Failure::InvalidParams),"the buyer could not carry it away");
        std::sync::Arc::make_mut(&mut world.content).apothecary.pack_places=0;
        world.players[buyer.index()].making.stocks=[0;5];
        world.propose(seller,buyer,offer(vec![Good::Stock {stock:Stock::Hide,amount:8}]),None).unwrap();
        let message=*world.players[buyer.index()].standing.inbox.last().unwrap();world.reply(buyer,message,true).unwrap();
        world.settle_commitments(seller);
        assert_eq!((world.players[seller.index()].making.stocks[0],world.players[buyer.index()].making.stocks[0]),(0,8));
        assert_eq!((world.players[seller.index()].wallet,world.players[buyer.index()].wallet),(340,260));
        assert_eq!(told(&world,ChronicleName::FairTrade).iter().map(|event|(event.actors.clone(),event.value)).collect::<Vec<_>>(),[(vec![seller,buyer],40)],"the deal is told by the col that changed hands");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_chest_is_learned_of_by_the_unskilled_opened_once_and_found_empty_by_whoever_comes_late() {
        let mut world=world();let (novice,scout,late)=(PlayerId(0),PlayerId(1),PlayerId(2));
        let fact=world.content.runtime.fact(FactName::ChestUnopened).unwrap();
        let believes=|world:&World,id:PlayerId|world.players[id.index()].beliefs.iter().find(|belief|belief.key.kind==fact).map(|belief|belief.value);
        // A key of the place is found by anyone who searches it; the chest asks for skill.
        world.search_place(novice,HOLLOW,EpisodeId(1));
        assert_eq!(world.players[novice.index()].inventory.get(&AMBER),Some(&1));
        assert_eq!(believes(&world,novice),Some(1),"it is there, and beyond them");
        assert_eq!(world.chests[0].opened_by,None);
        world.players[late.index()].beliefs=world.players[novice.index()].beliefs.clone();
        world.players[scout.index()].slots[1]=Some(SEARCHING);world.players[scout.index()].proficiency.insert(SEARCHING,Permille::new(400));
        let before=world.players[scout.index()].wallet;
        world.search_place(scout,HOLLOW,EpisodeId(2));
        assert_eq!(world.chests[0].opened_by,Some(scout));
        let held:Vec<ItemKindId>=world.players[scout.index()].unique_items.iter().map(|item|world.items[item.index()].kind).filter(|kind|*kind==IRONWORK).collect();
        assert_eq!(held.len(),2,"the chest held every copy the world has");
        assert_eq!(world.players[scout.index()].wallet,before+250);
        assert_eq!(world.players[scout.index()].inventory.get(&AMBER),Some(&2),"one found lying, one from the chest");
        assert_eq!(world.players[scout.index()].inventory.get(&HIDE),Some(&2),"the counted material reward is added to their inventory");
        assert_eq!(told(&world,ChronicleName::ChestOpened).len(),1);
        // It is not opened twice, and whoever came for it learns better.
        world.search_place(scout,HOLLOW,EpisodeId(3));
        assert_eq!(told(&world,ChronicleName::ChestOpened).len(),1);
        assert_eq!(world.truth(&FactKey {kind:fact,a:0,b:0}),Some(0));
        world.search_place(late,HOLLOW,EpisodeId(4));
        assert_eq!(believes(&world,late),Some(0));
        assert_eq!(told(&world,ChronicleName::ChestEmpty).iter().map(|event|event.actors.clone()).collect::<Vec<_>>(),[vec![late]]);
        world.search_place(late,HOLLOW,EpisodeId(5));
        assert_eq!(told(&world,ChronicleName::ChestEmpty).len(),1,"the walk for nothing is told once");
        // A key in hand teaches where it comes from, and its taking is told.
        let source=world.content.runtime.fact(FactName::KeySource).unwrap();
        assert!(world.players[novice.index()].beliefs.iter().any(|belief|belief.key==(FactKey {kind:source,a:u32::from(AMBER.0),b:0})&&belief.value==i32::from(HOLLOW.0)));
        assert!(told(&world,ChronicleName::KeyTaken).len()>=3);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_key_may_be_ordered_before_it_exists_and_its_taking_is_told_with_the_order() {
        let mut world=world();let (customer,hunter)=(PlayerId(0),PlayerId(1));
        let due=Window {start:SimTime(world.time.0+2*1440),end:SimTime(world.time.0+2*1440+360)};
        let order=|window:Window|Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount:180}]},want:Bundle {goods:vec![Good::Items {kind:AMBER,qty:1}]},at:TOWN,window};
        assert_eq!(world.propose(customer,hunter,order(Window {start:world.time,end:SimTime(world.time.0+60)}),None),Err(Failure::MissingItems),"a key for now has to be in hand");
        world.propose(customer,hunter,order(due.clone()),None).unwrap();
        let message=*world.players[hunter.index()].standing.inbox.last().unwrap();world.reply(hunter,message,true).unwrap();
        let commitment=*world.players[hunter.index()].standing.commitments.last().unwrap();
        assert_eq!(world.wants_key(hunter,AMBER),Some(Some(commitment)),"it is the hunter's to find");
        assert_eq!(world.wants_key(customer,AMBER),None);
        world.players[hunter.index()].body.location=HOLLOW;
        world.search_place(hunter,HOLLOW,EpisodeId(1));
        let taken=told(&world,ChronicleName::KeyTaken);
        assert_eq!(taken.iter().map(|event|(event.actors.clone(),event.commitment,event.value)).collect::<Vec<_>>(),[(vec![hunter],Some(commitment),i32::from(AMBER.0))]);
        assert_eq!(world.wants_key(hunter,AMBER),None);
        // Brought to the place on the day, it is the customer's, who now knows where it came from.
        world.players[hunter.index()].body.location=TOWN;world.move_clock(due.start);
        world.settle_commitments(hunter);
        assert_eq!((world.players[customer.index()].inventory.get(&AMBER),world.players[hunter.index()].inventory.get(&AMBER).copied().unwrap_or(0)),(Some(&1),0));
        assert_eq!((world.players[customer.index()].wallet,world.players[hunter.index()].wallet),(120,480));
        let source=world.content.runtime.fact(FactName::KeySource).unwrap();
        assert!(world.players[customer.index()].beliefs.iter().any(|belief|belief.key.kind==source&&belief.source==Source::Told(hunter)));
        world.validate_invariants().unwrap();
    }

    /// How a creature of `parts` left a fight: these parts crippled, and these gone.
    fn fallen(broken:&[usize],gone:&[usize])->Carryover {
        let part=|index:&usize|a2_battle::PartId(u8::try_from(*index).unwrap());
        Carryover {lost_equipment:Vec::new(),stabilized_ticks:0,next_injury:0,equipment:Vec::new(),nerve_armed:0,nerve_reprieve_ticks:0,actor:a2_battle::ActorId(1),vitality:0,vitality_max:100,vitality_start:100,blood:0,gauges:Vec::new(),
            injuries:gone.iter().enumerate().map(|(id,index)|a2_battle::Injury {id:a2_battle::InjuryInstanceId(u32::try_from(id).unwrap()),origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0,part:part(index),wound:None,severity:3,permanent:true,treated:false,prosthetic:None}).collect(),
            integrity:Vec::new(),dropped:Vec::new(),broken:broken.iter().map(part).collect(),consumed:Vec::new(),proficiency:Vec::new(),alive:false,status:a2_battle::LifeState::Dead,statuses:Vec::new(),kills:0}
    }

    #[test]
    fn a_key_falls_only_from_a_body_the_fight_left_as_its_harvest_asks_and_a_party_fights_for_it() {
        const BOAR:MonsterId=MonsterId(0);
        let battle=crate::combat::tests::battle_pack();
        let mut content=crate::combat::tests::fixture_content(2);
        let body={let links=crate::bridge::Links::new(&content,battle);&battle.bodies[battle.species[links.monsters[BOAR.index()].expect("the boar has a fighting side").index()].body.index()]};
        // A part with something below it, and the part below: taking the first off takes the second with it.
        let leaf=body.parts.iter().position(|part|part.parent.is_some_and(|parent|body.parts[parent.index()].parent.is_some())).or_else(||body.parts.iter().position(|part|part.parent.is_some())).expect("a body has more than a trunk");
        let above=body.parts[leaf].parent.unwrap().index();
        let other=(0..body.parts.len()).find(|index|*index!=leaf&&*index!=above&&body.parts[*index].parent.map(|parent|parent.index())!=Some(leaf)).expect("a body has a third part");
        let key=|raw:u16,state:HarvestState|{let id=ItemKindId(raw);(ItemKindDef {id,name:format!("key-{raw}"),kind:ItemKind::Key,rarity:ItemRarity::Rare,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:50,weapon_type:None, armor_slot:None},
            KeyDef {item:id,from:Origin::Drop(BOAR),harvest:Some(HarvestDef {part:body.parts[leaf].name.clone(),state}),chance:Permille::ONE})};
        let (intact,broken,severed)=(ItemKindId(4),ItemKindId(5),ItemKindId(6));
        for (item,def) in [key(4,HarvestState::Intact),key(5,HarvestState::Broken),key(6,HarvestState::Severed)] {content.items.push(item);content.keys.push(def);}
        content.facts.push(FactKindDef {id:FactKindId(0),name:"key-source".into(),args:vec![FactType::Item],value:FactType::Location,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:10,lie_allowed:true,truth:Some("key-source".into()),track:false,floor:1,cap:16});
        for name in ["key-taken","harvest-spoiled"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        let mut world=crate::combat::tests::world_of(&content);
        let yields=|world:&World,carry:&Carryover|[intact,broken,severed].map(|kind|world.body_yields(BOAR,kind,carry));
        assert_eq!(yields(&world,&fallen(&[],&[])),[true,false,false],"left alone, the part is whole");
        assert_eq!(yields(&world,&fallen(&[other],&[])),[true,false,false],"what happened elsewhere on the body does not count");
        assert_eq!(yields(&world,&fallen(&[leaf],&[])),[false,true,false],"smashed is not taken off");
        assert_eq!(yields(&world,&fallen(&[leaf],&[leaf])),[false,true,true]);
        assert_eq!(yields(&world,&fallen(&[],&[above])),[false,true,true],"gone with what it grew from");
        assert!(world.body_yields(BOAR,ItemKindId(1),&fallen(&[leaf],&[leaf])),"anything but a key falls from any body");
        // Each fallen creature is judged by its own body, and a key it yields goes to whoever is after it.
        let (leader,seeker)=(PlayerId(0),PlayerId(1));
        world.players[seeker.index()].quests.push(QuestId(0));
        std::sync::Arc::make_mut(&mut world.content).quests.push(QuestDef {id:QuestId(0),name:"wanted".into(),location:LocationId(0),needs:severed,quantity:1,reward:ItemKindId(0),teaches:Vec::new()});
        assert_eq!((world.wants_key(seeker,severed),world.wants_key(leader,severed)),(Some(None),None));
        let mut rng=world.chance_stream(RngTag::Drop,0,0);let mut spoiled=Vec::new();
        world.key_drops(&[leader,seeker],LocationId(0),BOAR,&fallen(&[leaf],&[]),&mut rng,&mut spoiled);
        assert_eq!(spoiled,[severed],"someone there wanted what this body could no longer give");
        assert_eq!((world.players[leader.index()].inventory.get(&broken).copied().unwrap_or(0)+world.players[seeker.index()].inventory.get(&broken).copied().unwrap_or(0),world.players[seeker.index()].inventory.get(&severed)),(1,None));
        world.note_spoiled(&[leader,seeker],LocationId(0),&spoiled);
        assert_eq!(told(&world,ChronicleName::HarvestSpoiled).iter().map(|event|(event.actors.clone(),event.value)).collect::<Vec<_>>(),[(vec![seeker],i32::from(severed.0))]);
        world.key_drops(&[leader,seeker],LocationId(0),BOAR,&fallen(&[leaf],&[leaf]),&mut rng,&mut Vec::new());
        assert_eq!(world.players[seeker.index()].inventory.get(&severed),Some(&1),"it went to the one who wanted it, whoever's turn it was");
        // The leader says how to fight for it only once they know what the key needs.
        world.players[seeker.index()].inventory.remove(&severed);
        assert!(world.monster_orders(&[leader,seeker],BOAR).is_empty(),"the leader does not know what it takes");
        world.learn_key_source(leader,severed,Source::Told(seeker),Permille::ONE);
        assert_eq!(world.monster_orders(&[leader,seeker],BOAR),[Order::FocusPart(body.parts[leaf].name_tag)]);
        world.players[seeker.index()].quests.clear();
        assert!(world.monster_orders(&[leader,seeker],BOAR).is_empty(),"nobody is after it now");
        // A part to be left whole sends the blows to the largest part that is neither it nor joined to it.
        world.players[seeker.index()].quests.push(QuestId(0));std::sync::Arc::make_mut(&mut world.content).quests[0].needs=intact;
        world.learn_key_source(leader,intact,Source::Told(seeker),Permille::ONE);
        let [Order::FocusPart(aimed)]=world.monster_orders(&[leader,seeker],BOAR)[..] else {panic!("one order is given");};
        let aimed=body.parts.iter().position(|part|part.name_tag==aimed).unwrap();
        assert!(aimed!=leaf&&aimed!=above&&body.parts[aimed].parent.map(|parent|parent.index())!=Some(leaf));
    }

    #[test]
    fn every_key_of_the_shipped_pack_can_be_had_and_every_harvest_names_a_part_its_creature_has() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content=a2_cardinal::compile(&directory).unwrap();
        let world=World::new(&content,crate::combat::tests::battle_pack(),1);
        assert!(!content.keys.is_empty()&&!content.materials.is_empty()&&!content.chests.is_empty(),"the shipped pack has keys, bulk and chests");
        for key in &content.keys {
            let name=&content.items[key.item.index()].name;
            assert!(world.key_source(key).is_some(),"{name} comes from somewhere a person can go");
            let body=match key.from {
                Origin::Drop(monster)=>{
                    assert!(!content.monsters[monster.index()].drops.iter().any(|drop|drop.item==key.item),"{name} has one way into the world, not also a plain drop");
                    let species=world.links.monsters[monster.index()].unwrap_or_else(||panic!("what carries {name} has a fighting side"));
                    &world.battle.bodies[world.battle.species[species.index()].body.index()]
                },
                Origin::BossPart(boss)=>{
                    let mapping=world.battle.bridge.as_ref().and_then(|bridge|bridge.bosses.iter().find(|mapped|mapped.mirrors==content.bosses[boss.index()].name)).unwrap_or_else(||panic!("the boss {name} is taken from has a fighting side"));
                    &world.battle.bodies[world.battle.species[mapping.species.index()].body.index()]
                },
                Origin::BossReward(boss)=>{
                    assert_eq!(content.bosses[boss.index()].reward,key.item,"{name} is the direct reward of its boss");
                    continue;
                },
                _=>{assert!(key.harvest.is_none(),"{name} is not taken from a body");continue;},
            };
            if let Some(harvest)=&key.harvest {assert!(body.parts.iter().any(|part|part.name==harvest.part),"{name} is taken from the {}, which its creature's body has",harvest.part);}
        }
        // Nothing that is bulk is asked for as a thing a person could hold, and every town that trades prices every stock.
        for material in &content.materials {assert!(material.worth>0,"{} is worth something",content.items[material.item.index()].name);}
        assert!(content.stock_markets.iter().all(|market|content.locations[market.location.index()].safe));
        for chest in &content.chests {assert!(matches!(content.locations[chest.location.index()].kind,LocationKind::Field|LocationKind::Labyrinth),"{} stands where a search can be made",chest.name);}
    }

    #[test]
    fn a_town_s_smith_says_where_the_key_a_tempering_asks_for_is_had() {
        let mut content=pack();
        content.vendors[0].smith=true;
        content.recipes[TEMPER.index()].keys.push((AMBER,1));
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        let (armed,away,unarmed)=(PlayerId(0),PlayerId(1),PlayerId(2));
        world.players[away.index()].body.location=HOLLOW;
        if let Some(weapon)=world.players[unarmed.index()].weapon.take() {world.transfer_item(weapon,ItemOwner::Destroyed);}
        let source=world.content.runtime.fact(FactName::KeySource).unwrap();
        let knows=|world:&World,id:PlayerId|world.players[id.index()].beliefs.iter().any(|belief|belief.key==(FactKey {kind:source,a:u32::from(AMBER.0),b:0})&&belief.value==i32::from(HOLLOW.0));
        world.day_making();
        assert_eq!([armed,away,unarmed].map(|id|knows(&world,id)),[true,false,false],"only someone there with a weapon to temper is told");
    }

    #[test]
    fn a_shop_that_lists_bulk_sells_it_as_stock_and_nobody_is_told_its_price_as_a_fact() {
        let mut content=pack();
        content.vendors[0].stock.push(VendorStockDef {item:IRON,price:150});
        content.facts.push(FactKindDef {id:FactKindId(u16::try_from(content.facts.len()).unwrap()),name:"vendor-price".into(),args:vec![FactType::Location,FactType::Item],value:FactType::Col,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:Some("vendor-price".into()),track:false,floor:1,cap:16});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        let me=PlayerId(0);
        act(&mut world,me,Act::Buy {vendor:VendorId(0),item:IRON,qty:2}).unwrap();
        assert_eq!((world.players[me.index()].making.stocks[Stock::Metal.index()],world.players[me.index()].inventory.get(&IRON),world.players[me.index()].wallet),(8,None,0));
        // They carry a potion too, so they have a use for the price of each of the two things the shop lists.
        world.players[me.index()].inventory.insert(ItemKindId(1),1);
        world.observe_facts(me);
        let fact=world.content.runtime.fact(FactName::VendorPrice).unwrap();
        let priced:Vec<u32>=world.players[me.index()].beliefs.iter().filter(|belief|belief.key.kind==fact).map(|belief|belief.key.b).collect();
        assert_eq!(priced,[1],"only what is sold as a thing");
    }

    #[test]
    fn a_shops_price_is_carried_away_only_by_someone_with_a_use_for_the_thing() {
        let mut content=pack();
        let fact=FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(FactKindDef {id:fact,name:"vendor-price".into(),args:vec![FactType::Location,FactType::Item],value:FactType::Col,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:Some("vendor-price".into()),track:false,floor:1,cap:16});
        // A shop with a potion, a sword better than the one everyone starts with and one worse, an axe of another kind of fighting, a coat, pages, a key and bulk.
        let (potion,sword,dull,axe,coat)=(ItemKindId(1),ItemKindId(9),ItemKindId(10),ItemKindId(11),ItemKindId(12));
        let piece=|id:ItemKindId,name:&str,kind:ItemKind,attack:u16,defense:u16,weapon_type|ItemKindDef {id,name:name.into(),kind,rarity:ItemRarity::Common,attack,defense,per_plus:4,max_plus:6,durability:100,heal:0,buy_price:100,sell_price:25,weapon_type, armor_slot:if kind==a2_content::ItemKind::Armor {Some(a2_base::ArmorSlot::Torso)}else{None}};
        content.items.extend([piece(sword,"Sword",ItemKind::Weapon,30,0,None),piece(dull,"Dull Sword",ItemKind::Weapon,10,0,None),piece(axe,"Axe",ItemKind::Weapon,40,0,Some(WeaponTypeId(7))),piece(coat,"Coat",ItemKind::Armor,0,5,None)]);
        content.vendors[0].stock=[potion,sword,dull,axe,coat,PAGE,AMBER,IRON].into_iter().map(|item|VendorStockDef {item,price:60}).collect();
        // A goal for each kind of thing a method buys at a shop.
        let buy=VerbId(u16::try_from(content.verbs.len()).unwrap());
        content.verbs.push(VerbDef {id:buy,name:"buy".into(),kind:VerbKind::Act,resolver:"buy".into(),describe:String::new(),min_minutes:0,max_minutes:0,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
        let first=content.goals.len();
        for (offset,argument) in ["weapon","armor","remedy","page"].into_iter().enumerate() {
            let (goal,method)=(GoalKindId(u16::try_from(first+offset).unwrap()),MethodId(u16::try_from(content.methods.len()).unwrap()));
            content.goals.push(GoalDef {id:goal,name:format!("get-{argument}"),complete:"ongoing".into(),abandon_after_failures:0,abandon_if:Vec::new(),methods:vec![method]});
            content.methods.push(MethodDef {says: String::new(), id:method,name:format!("buy-{argument}"),goal,min_minutes:0,considerations:Vec::new(),steps:vec![StepDef {operator:StepOperator::Verb(buy),selector:None,argument:Some(argument.into()),until:None}]});
        }
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        let me=PlayerId(0);
        let after=|world:&mut World,goal:Option<usize>|->Vec<ItemKindId> {
            world.players[me.index()].mind.goals=goal.into_iter().map(|offset|a2_protocol::GoalStatus {kind:GoalKindId(u16::try_from(first+offset).unwrap()),origin:a2_protocol::GoalOrigin::Event(EventId(0)),target:0,priority:1,progress:Permille::ZERO,failures:0,abandonment:Vec::new(),created:world.time}).collect();
            world.players[me.index()].beliefs.clear();world.observe_facts(me);
            world.players[me.index()].beliefs.iter().filter(|belief|belief.key.kind==fact).map(|belief|ItemKindId(u16::try_from(belief.key.b).unwrap())).collect()
        };
        assert_eq!(after(&mut world,None),[],"someone with no use for any of it carries no price away");
        assert_eq!(world.observe(me).here.vendors[0].stock.len(),9,"and reads the whole board while they stand before it: the eight things and the shop's book");
        // What they hold, they trade in or would sell.
        world.players[me.index()].inventory.insert(potion,1);
        assert_eq!(after(&mut world,None),[potion]);
        world.players[me.index()].inventory.clear();
        // What a recipe they know is made from.
        world.learn_recipe(me,FALCHION);
        assert_eq!(after(&mut world,None),[AMBER]);
        world.players[me.index()].making.recipes.clear();
        // What they are out to buy: of weapons, one of the kind they fight with that is better than the one in their hand.
        assert_eq!(after(&mut world,Some(0)),[sword],"not the worse sword, and not the axe they would not wield");
        let held=world.players[me.index()].weapon.unwrap();world.items[held.index()].plus=3;
        assert_eq!(after(&mut world,Some(0)),[],"tempered three times, the one in their hand is the better");
        // Of armor, one that covers more than what they own.
        assert_eq!(after(&mut world,Some(1)),[coat]);
        let owned=world.create_item(coat,me, crate::ledger::Source::Birth);world.players[me.index()].armor.torso=Some(owned);
        assert_eq!(after(&mut world,Some(1)),[]);
        assert_eq!(after(&mut world,Some(2)),[potion]);
        assert_eq!(after(&mut world,Some(3)),[PAGE]);
        // The goals above were set by hand and nothing adopted them; the world is checked as it stands without them.
        world.players[me.index()].mind.goals.clear();
        world.validate_invariants().unwrap();
    }
}

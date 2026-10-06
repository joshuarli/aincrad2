//! What the world is made of: bulk that is only ever a number, the town price of it,
//! keys and what a fight must leave of a body to yield one, and the chests of a place.

use a2_base::ids::*;
use a2_base::fixed::mul_div;
use a2_base::{Permille, Stock};
use a2_battle::{Carryover, Order};
use a2_content::runtime::{ChronicleName, FactName, SkillName};
use a2_content::stats::Stat;
use a2_content::{HarvestDef, HarvestState, ItemKind, KeyDef, Need, Origin};
use a2_protocol::{Failure, Good, StockQuotes};
use crate::rng::{stream, RngTag};
use crate::state::*;
use crate::World;

/// The units of bulk a person can carry: what anyone can, more or fewer by their carry.
/// A pack that says nothing of loads does not bound them.
pub(crate) fn bulk_capacity(content:&a2_content::Content,player:&Player)->u32 {
    let rules=&content.materials_rules;
    if rules.carry_base==0&&rules.carry_per_point==0 {return u32::MAX;}
    let units=i64::from(rules.carry_base)+i64::from(crate::conditions::player_stat(content,player,Stat::Carry,0))*i64::from(rules.carry_per_point);
    u32::try_from(units.max(0)).expect("a load fits")
}
pub(crate) fn bulk_held(player:&Player)->u32 {player.making.stocks.iter().map(|held|u32::from(*held)).sum()}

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

impl World {
    pub fn bulk_room(&self,id:PlayerId)->u32 {let player=&self.players[id.index()];bulk_capacity(&self.content,player).saturating_sub(bulk_held(player))}
    /// Gives someone as much of `amount` of a stock as they can still carry, and says how much that was.
    pub fn gain_stock(&mut self,id:PlayerId,stock:Stock,amount:u16)->u16 {
        let taken=u16::try_from(u32::from(amount).min(self.bulk_room(id)).min(u32::from(u16::MAX-self.players[id.index()].making.stocks[stock.index()]))).expect("no more than was offered");
        self.players[id.index()].making.stocks[stock.index()]+=taken;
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
    pub fn pay_bill(&mut self,id:PlayerId,needs:&[(ItemKindId,u16)])->Result<(),Failure> {
        if !self.holds_bill(id,needs) {return Err(Failure::MissingItems);}
        for &(kind,qty) in needs {self.pay_need(id,kind,qty)?;}
        Ok(())
    }
    /// Takes what a need for `qty` of `kind` comes to, the poorest of an ingredient
    /// first, or nothing if they are short.
    pub fn pay_need(&mut self,id:PlayerId,kind:ItemKindId,qty:u16)->Result<(),Failure> {
        if !self.holds_need(id,kind,qty) {return Err(Failure::MissingItems);}
        match self.content.need(kind,qty) {
            Need::Stock(stock,amount)=>self.spend_stock(id,stock,amount),
            Need::Items(..) if self.content.items[kind.index()].kind==ItemKind::Ingredient=>{
                let mut owed=qty;
                while owed>0 {
                    let held=self.players[id.index()].larder.pantry.iter().find(|held|held.kind==kind).expect("checked that the pantry holds enough").clone();
                    let taken=held.qty.min(owed);
                    self.take_graded(id,kind,held.grade,taken)?;owed-=taken;
                }
                Ok(())
            },
            Need::Items(..)=>self.consume(id,kind,qty),
        }
    }

    // ── The town price of bulk ──────────────────────────────────────────────

    /// What the shops of a place charge for a unit of a stock this week, before anyone
    /// haggles. The week's price is drawn once for the town and the stock.
    pub fn stock_price(&self,location:LocationId,stock:Stock)->Option<u32> {
        let base=i64::from(self.content.stock_market(location)?.prices[stock.index()]);
        let swing=u32::from(self.content.materials_rules.stock_swing);
        let week=u64::from(calendar_week(self.time));
        let drawn=stream(self.seed,RngTag::Market,u64::from(location.0)*8+stock.index() as u64,week).range(0,2*swing+1);
        Some(u32::try_from(mul_div(base,1000+i64::from(drawn)-i64::from(swing),1000).max(1)).expect("a price fits"))
    }
    /// What a shop pays for a unit it would charge `price` for.
    fn stock_buyback(&self,price:u32)->u32 {u32::try_from(mul_div(i64::from(price),1000-i64::from(self.content.materials_rules.stock_spread),1000)).expect("a price fits")}
    pub(crate) fn observe_market(&self,player:&Player)->Option<StockQuotes> {
        let location=player.body.location;
        self.content.stock_market(location)?;
        let price=|stock:usize|self.stock_price(location,Stock::ALL[stock]).expect("the town has a market");
        Some(StockQuotes {buy:std::array::from_fn(|stock|self.vendor_charge(player.id,price(stock))),sell:std::array::from_fn(|stock|self.vendor_payment(player.id,self.stock_buyback(price(stock))))})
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
        if self.bulk_room(id)<u32::from(amount) {return Err(Failure::InvalidParams);}
        self.add_stock(id,stock,amount)?;
        self.players[id.index()].wallet-=cost;self.money_sinks+=u64::from(cost);
        self.remember_price(id,location,stock);
        self.record(ChronicleName::Buy,vec![id],location,None,None,i32::try_from(cost).expect("price fits"));
        Ok(())
    }
    pub(crate) fn sell_stock(&mut self,id:PlayerId,vendor:VendorId,stock:Stock,amount:u16)->Result<(),Failure> {
        if amount==0 {return Err(Failure::InvalidParams);}
        let location=self.market_at(id,vendor)?;
        let unit=self.vendor_payment(id,self.stock_buyback(self.stock_price(location,stock).expect("the town has a market")));
        let paid=unit.checked_mul(u32::from(amount)).filter(|paid|*paid<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
        let balance=self.players[id.index()].wallet.checked_add(paid).ok_or(Failure::InvalidParams)?;
        self.spend_stock(id,stock,amount)?;
        self.players[id.index()].wallet=balance;self.money_sources+=u64::from(paid);
        self.remember_price(id,location,stock);
        self.record(ChronicleName::Sell,vec![id],location,None,None,i32::try_from(paid).expect("price fits"));
        Ok(())
    }
    /// Anyone standing in a town sees what it charges. Only someone who traded a stock
    /// there carries the price away with them, as the one thing they know of it elsewhere.
    fn remember_price(&mut self,id:PlayerId,location:LocationId,stock:Stock) {
        let Some(kind)=self.content.runtime.fact(FactName::StockPrice) else {return;};
        let key=FactKey {kind,a:u32::from(location.0),b:stock.index() as u32};
        if let Some(value)=self.truth(&key) {self.learn(id,Belief {key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
    }

    // ── Drops ───────────────────────────────────────────────────────────────

    /// Takes a drop that is never a thing: bulk goes to the stock of whoever's turn it
    /// is and can carry it, by its worth, and an ingredient into their pantry at the
    /// grade it fell at. Says whether the drop was one of those.
    pub(crate) fn store_drop(&mut self,members:&[PlayerId],kind:ItemKindId)->bool {
        if let Some(material)=self.content.material(kind) {
            let (stock,worth)=(material.stock,material.worth);
            let content=self.content.clone();
            if let Some(owner)=self.loot_owner(members,|player|bulk_capacity(&content,player)>bulk_held(player)&&player.making.stocks[stock.index()]<u16::MAX) {
                if self.gain_stock(owner,stock,worth)>0 {
                    let taken=&mut self.players[owner.index()].making.taken;
                    match taken.iter_mut().find(|(known,_)|*known==kind) {Some((_,count))=>*count=count.saturating_add(1),None=>taken.push((kind,1))}
                }
            }
            return true;
        }
        if self.content.ingredient(kind).is_some() {
            let shares=self.content.materials_rules.game_grades;
            // Whoever's turn it is takes it if their pantry has a place for one more kind of
            // thing. Its grade is drawn for them, the kind, the episode and how many they hold.
            let Some(owner)=self.loot_owner(members,|player|player.larder.pantry.len()<crate::life::MAX_PANTRY) else {return true;};
            let held:u64=self.players[owner.index()].larder.pantry.iter().filter(|held|held.kind==kind).map(|held|u64::from(held.qty)).sum();
            let roll=stream(self.seed,RngTag::Drop,1<<63|u64::from(kind.0)<<32|u64::from(owner.0),u64::from(self.next_episode)<<20|held).range(0,1000);
            let mut reached=0u32;
            let grade=shares.iter().position(|share|{reached+=u32::from(*share);roll<reached}).map_or(1,|index|u8::try_from(index+1).expect("five grades"));
            self.add_graded(owner,kind,grade,1).expect("whoever takes it has room for it");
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
    pub(crate) fn key_drops(&mut self,winners:&[PlayerId],location:LocationId,monster:MonsterId,carry:&Carryover,rng:&mut a2_base::rng::Pcg32,spoiled:&mut Vec<ItemKindId>) {
        let content=self.content.clone();
        let listed=|kind:ItemKindId|content.monsters[monster.index()].drops.iter().any(|drop|drop.item==kind);
        for key in content.keys.iter().filter(|key|key.from==Origin::Drop(monster)) {
            if !self.body_yields(monster,key.item,carry) {
                if !spoiled.contains(&key.item)&&winners.iter().any(|member|self.wants_key(*member,key.item).is_some()) {spoiled.push(key.item);}
                continue;
            }
            if !listed(key.item)&&rng.roll(key.chance) {self.combat_drop(winners,location,key.item,None);}
        }
    }
    pub(crate) fn note_spoiled(&mut self,winners:&[PlayerId],location:LocationId,spoiled:&[ItemKindId]) {
        for &kind in spoiled {
            let Some(&wanted_by)=winners.iter().find(|member|self.wants_key(**member,kind).is_some()) else {continue;};
            self.record(ChronicleName::HarvestSpoiled,vec![wanted_by],location,None,None,i32::from(kind.0));
        }
    }

    // ── Keys ────────────────────────────────────────────────────────────────

    /// Whether someone is after a key they do not yet hold enough of, and the order
    /// they would fill with it if that is why: a key promised to someone, asked for by
    /// a quest they have taken, or wanted for the next tempering of their weapon or by
    /// a recipe they know.
    pub fn wants_key(&self,id:PlayerId,kind:ItemKindId)->Option<Option<CommitmentId>> {
        let player=&self.players[id.index()];
        let held=player.inventory.get(&kind).copied().unwrap_or(0);
        for cid in &player.commitments {
            let commitment=&self.commitments[cid.index()];
            if commitment.phase!=CPhase::Open {continue;}
            let promised:u32=commitment.obligations.iter().filter(|duty|duty.who==id&&duty.status==OStatus::Pending).filter_map(|duty|match &duty.duty {Duty::Give(bundle)=>Some(bundle),_=>None})
                .flat_map(|bundle|&bundle.goods).filter_map(|good|match good {Good::Items {kind:asked,qty} if *asked==kind=>Some(u32::from(*qty)),_=>None}).sum();
            if promised>u32::from(held) {return Some(Some(*cid));}
        }
        let asked_by_quest=player.quests.iter().any(|quest|match self.content.errand(*quest) {
            Some(errand)=>errand.needs.iter().any(|(asked,qty)|*asked==kind&&*qty>held),
            None=>self.content.quests.get(quest.index()).is_some_and(|quest|quest.needs==kind&&quest.quantity>held),
        });
        let tempering=player.weapon.and_then(|weapon|self.content.upgrades.iter().find(|upgrade|upgrade.plus==u16::from(self.items[weapon.index()].plus)+1)).is_some_and(|upgrade|upgrade.needs.iter().any(|(asked,qty)|*asked==kind&&*qty>held));
        let recipe=player.making.recipes.iter().any(|recipe|self.content.recipes[recipe.index()].keys.iter().any(|(asked,qty)|*asked==kind&&*qty>held));
        (asked_by_quest||tempering||recipe).then_some(None)
    }
    /// Who among `members` a key should go to before anyone's turn is asked: the first
    /// who is after it and can carry it.
    pub(crate) fn key_seeker(&self,members:&[PlayerId],kind:ItemKindId)->Option<PlayerId> {
        if self.content.key(kind).is_none() {return None;}
        members.iter().copied().find(|member|{let player=&self.players[member.index()];self.wants_key(*member,kind).is_some()&&(player.inventory.contains_key(&kind)||player.inventory.len()<crate::conditions::stack_kinds(&self.content,player))})
    }
    /// A key has come into someone's hands. They now know where it comes from, and the
    /// taking is told with the order it fills, if it fills one.
    pub fn key_gained(&mut self,id:PlayerId,kind:ItemKindId,location:LocationId) {
        if self.content.key(kind).is_none() {return;}
        // The order is asked after the key is held, so it is found by what is still pending of it.
        let order=self.players[id.index()].commitments.iter().copied().find(|cid|{let commitment=&self.commitments[cid.index()];commitment.phase==CPhase::Open&&commitment.obligations.iter().any(|duty|duty.who==id&&duty.status==OStatus::Pending&&matches!(&duty.duty,Duty::Give(bundle) if bundle.goods.iter().any(|good|matches!(good,Good::Items {kind:asked,..} if *asked==kind))))});
        self.record(ChronicleName::KeyTaken,vec![id],location,None,order,i32::from(kind.0));
        self.learn_key_source(id,kind,Source::Observed,Permille::ONE);
    }
    pub(crate) fn learn_key_source(&mut self,id:PlayerId,kind:ItemKindId,source:Source,confidence:Permille) {
        let Some(fact)=self.content.runtime.fact(FactName::KeySource) else {return;};
        let key=FactKey {kind:fact,a:u32::from(kind.0),b:0};
        let Some(value)=self.truth(&key) else {return;};
        let hops=u8::from(source!=Source::Observed);
        self.learn(id,Belief {key,value,confidence,source,hops,learned:self.time,contested:false});
    }
    /// Where a key is to be had: where what carries it is met, or where it lies.
    pub(crate) fn key_source(&self,key:&KeyDef)->Option<LocationId> {
        match key.from {
            Origin::Drop(monster)=>self.content.locations.iter().find(|location|location.encounter_table.is_some_and(|table|self.content.encounter_tables[table.index()].groups.iter().any(|group|group.monster==monster))).map(|location|location.id),
            Origin::Forage(location)|Origin::Find(location)=>Some(location),
            Origin::BossPart(boss)=>Some(self.content.bosses[boss.index()].location),
            Origin::Fish(water)=>Some(self.content.waters[water.index()].location),
            Origin::Quest(errand)=>Some(self.content.errands[errand.index()].giver),
            Origin::Chest(chest)=>Some(self.content.chests[chest.index()].location),
            Origin::Shop(vendor)=>vendor.map(|vendor|self.content.vendors[vendor.index()].location),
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
    pub(crate) fn hand_unique(&mut self,id:PlayerId,kind:ItemKindId)->ItemId {
        let item=self.create_item(kind,id);
        if self.players[id.index()].unique_items.len()>16 {self.transfer_item(item,ItemOwner::Location(self.players[id.index()].body.location));}
        item
    }
    /// Gives someone a key by the stack, if they can carry another kind of thing.
    pub(crate) fn hand_key(&mut self,id:PlayerId,kind:ItemKindId,location:LocationId)->bool {
        let player=&self.players[id.index()];
        if !player.inventory.contains_key(&kind)&&player.inventory.len()>=crate::conditions::stack_kinds(&self.content,player)||player.inventory.get(&kind).is_some_and(|held|*held==u16::MAX) {return false;}
        *self.players[id.index()].inventory.entry(kind).or_default()+=1;
        self.key_gained(id,kind,location);
        true
    }
    pub(crate) fn search_place(&mut self,id:PlayerId,location:LocationId,episode:EpisodeId) {
        let content=self.content.clone();
        let mut rng=stream(self.seed,RngTag::Chest,u64::from(id.0),u64::from(episode.0));
        // What is found lying about: a key of the place, and a book someone fell with.
        for key in content.keys.iter().filter(|key|key.from==Origin::Find(location)) {
            if rng.roll(key.chance) {self.hand_key(id,key.item,location);}
        }
        let lying:Vec<ItemId>=self.items.iter().filter(|item|item.owner==ItemOwner::Location(location)&&content.items[item.kind.index()].kind==ItemKind::Book).map(|item|item.id).collect();
        for item in lying {if self.players[id.index()].unique_items.len()<16 {self.transfer_item(item,ItemOwner::Player(id));}}
        let Some(fact)=content.runtime.fact(FactName::ChestUnopened) else {return;};
        let searching=self.reach(id,SkillName::Searching);
        for chest in content.chests.iter().filter(|chest|chest.location==location) {
            let key=FactKey {kind:fact,a:u32::from(chest.id.0),b:0};
            let believed=self.players[id.index()].beliefs.binary_search_by_key(&key,|belief|belief.key).ok().map(|at|self.players[id.index()].beliefs[at].value);
            if self.chests[chest.id.index()].opened_by.is_some() {
                // Someone who came for it learns better; nobody else learns that it ever was.
                if believed==Some(1) {
                    self.record(ChronicleName::ChestEmpty,vec![id],location,None,None,i32::from(chest.id.0));
                    self.learn(id,Belief {key,value:0,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
                }
                continue;
            }
            let noticed=rng.roll(Permille::new(i32::from(content.materials_rules.chest_notice)+i32::from(searching)));
            if believed!=Some(1)&&!noticed {continue;}
            if searching<chest.searching_min {
                self.learn(id,Belief {key,value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
                continue;
            }
            self.chests[chest.id.index()].opened_by=Some(id);
            let book=chest.book.map(|book|self.hand_unique(id,book));
            self.record(ChronicleName::ChestOpened,vec![id],location,book,None,i32::from(chest.id.0));
            if let Some(gear)=chest.gear {self.hand_unique(id,gear);}
            if let Some(found)=chest.key {self.hand_key(id,found,location);}
            self.players[id.index()].wallet=self.players[id.index()].wallet.checked_add(chest.col).expect("wallet fits");self.money_sources+=u64::from(chest.col);
            if believed.is_some() {self.learn(id,Belief {key,value:0,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
        }
    }
}

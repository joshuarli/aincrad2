//! Shared validation and episode resolution for all controller kinds.
use a2_base::ids::*;
use a2_base::{Permille,SimTime};
use a2_base::fixed::mul_div;
use a2_content::ItemKind;
use a2_content::runtime::{ChronicleName, DriftName, FactName, MemoryName, RelRuleName, SkillName, VerbName};
use a2_content::stats::Stat;
use a2_protocol::*;
use crate::state::*;
use crate::rng::{stream,RngTag};
use crate::World;

// Beliefs retain the player's sorted unique key order, so exact key/value
// membership can use binary search without changing learned-fact ordering.
struct EpisodeBefore {id:PlayerId,event_start:usize,col:u32,xp:u32,level:u8,inventory:std::collections::BTreeMap<ItemKindId,u16>,beliefs:Vec<(FactKey,i32)>}


impl World {
    pub fn apply(&mut self,id:PlayerId,turn:Turn)->TurnReport {
        if self.ended.is_some()||!self.players.get(id.index()).is_some_and(Player::is_alive){return TurnReport {act_failures:Vec::new(),action_failure:Some(Failure::InvalidParams)};}
        // In the middle of a fight there is one thing to do: choose. Nothing else is done
        // while it waits, and the choice is checked against what was offered.
        if self.pending_battle.as_ref().is_some_and(|waiting|waiting.player==id) {
            let act_failures=(0..turn.acts.len()).map(|index|(u8::try_from(index).expect("acts fit"),Failure::NotAllowedHere)).collect();
            let action_failure=match &turn.action {Action::BattleMove {option,aim}=>self.battle_move(*option,aim.as_deref()).err(),_=>Some(Failure::NotAllowedHere)};
            return TurnReport {act_failures,action_failure};
        }
        if turn.acts.len()>MAX_ACTS_PER_TURN||self.players[id.index()].activity.is_some()&&self.group_leader(id).is_none_or(|leader|leader==id){
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            self.players[id.index()].failures=vec![Failure::InvalidParams];
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            return TurnReport {act_failures:Vec::new(),action_failure:Some(Failure::InvalidParams)};}
        self.players[id.index()].failures.clear();
        let mut report=TurnReport {act_failures:Vec::new(),action_failure:None};
        for (index,act) in turn.acts.into_iter().enumerate() {if let Err(failure)=self.apply_act(id,act) {self.players[id.index()].failures.push(failure.clone());report.act_failures.push((u8::try_from(index).expect("bounded acts"),failure));}}
        if self.parties.iter().any(|party|party.pending_members.contains(&id))||self.group_leader(id).is_some_and(|leader|leader!=id) {
            let failure=match turn.action {Action::Wait {minutes} if minutes>0=>None,Action::Wait {..}=>Some(Failure::InvalidParams),_=>Some(Failure::NotAllowedHere)};
            if let Some(failure)=failure {self.players[id.index()].failures.push(failure.clone());report.action_failure=Some(failure);}
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            return report;
        }
        if let Err(failure)=self.start_action(id,turn.action) {self.players[id.index()].failures.push(failure.clone());report.action_failure=Some(failure);}
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        report
    }
    fn validate_via(&self,id:PlayerId,via:Option<StoryletId>,act:&Act)->Result<Option<Opportunity>,Failure> {
        if let Some(via)=via {
            let view=self.observe_view_minding(id,self.players[id.index()].mind.clone());
            let offer=crate::storylet::matching_offer_view(&view,&self.content,self.seed,via,act,|offer|self.offer_available(offer)).ok_or(Failure::InvalidParams)?;
            return Ok(Some(offer));
        }
        Ok(None)
    }
    fn apply_act(&mut self,id:PlayerId,act:Act)->Result<(),Failure> {
        let location=self.players[id.index()].body.location;
        let retired=match &act {Act::Buy {vendor,item,..}|Act::Sell {vendor,item,..}=>self.content.is_retired(*vendor)||self.content.is_retired(*item),Act::BuyStock {vendor,..}|Act::SellStock {vendor,..}=>self.content.is_retired(*vendor),Act::TakeQuest {quest}|Act::TurnIn {quest}=>self.content.is_retired(*quest),Act::Use {kind}=>self.content.is_retired(*kind),Act::SetSkillSlot {skill,..}=>self.content.is_retired(*skill),Act::NpcService {vendor,..}=>self.content.is_retired(*vendor),Act::AnnounceRaid {boss,at,..}=>self.content.is_retired(*boss)||self.content.is_retired(*at),Act::Tell {facts,..}=>facts.iter().any(|f|self.content.is_retired(f.fact.kind)),_=>false};if retired{return Err(Failure::TargetUnavailable);}
        match act.clone() {
            Act::Buy {vendor,item,qty} if self.content.material(item).is_some()=>self.buy_bulk(id,vendor,item,qty)?,
            Act::Buy {vendor,item,qty}=>{if let Some(bought)=self.buy_fare(id,vendor,item,qty) {return bought;}
            if qty==0{return Err(Failure::InvalidParams);}let v=self.content.vendors.get(vendor.index()).ok_or(Failure::TargetUnavailable)?;if v.location!=location{return Err(Failure::NotAtLocation);}let price=v.stock.iter().find(|s|s.item==item).map(|s|s.price).or_else(||self.shop_book_price(vendor,item)).ok_or(Failure::MissingItems)?;let cost=self.vendor_charge(id,u32::from(price)).checked_mul(u32::from(qty)).filter(|cost|*cost<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
        if self.players[id.index()].wallet<cost{return Err(Failure::InsufficientCol);}let kind=self.content.items[item.index()].kind;if matches!(kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Guide|ItemKind::Book) {if self.players[id.index()].unique_items.len()+usize::from(qty)>16{return Err(Failure::InvalidParams);}}else if !self.players[id.index()].inventory.contains_key(&item)&&self.players[id.index()].inventory.len()>=crate::conditions::stack_kinds(&self.content,&self.players[id.index()]){return Err(Failure::InvalidParams);}
        if !matches!(kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Guide|ItemKind::Book)&&self.players[id.index()].inventory.get(&item).copied().unwrap_or(0).checked_add(qty).is_none(){return Err(Failure::InvalidParams);}self.players[id.index()].wallet-=cost;self.money_sinks+=u64::from(cost);if matches!(kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Guide|ItemKind::Book){for _ in 0..qty{let bought=self.create_item(item,id);self.note_book_bought(id,bought);}}else {let count=self.players[id.index()].inventory.entry(item).or_default();*count=count.checked_add(qty).ok_or(Failure::InvalidParams)?;}self.record(ChronicleName::Buy,vec![id],location,None,None,i32::try_from(cost).expect("price fits"));}
            // What is kept graded in the pantry is sold from there, unless some of its kind is carried loose.
            Act::Sell {vendor,item,qty} if !self.players[id.index()].inventory.contains_key(&item)&&self.players[id.index()].larder.pantry.iter().any(|held|held.kind==item)=>self.sell_graded(id,vendor,item,qty)?,
            Act::Sell {vendor,item,qty}=>{
                if qty==0{return Err(Failure::InvalidParams);}
                let v=self.content.vendors.get(vendor.index()).ok_or(Failure::TargetUnavailable)?;
                if v.location!=location{return Err(Failure::NotAtLocation);}
                let definition=self.content.items.get(item.index()).ok_or(Failure::MissingItems)?;
                let price=self.vendor_payment(id,u32::from(definition.sell_price)).checked_mul(u32::from(qty)).filter(|price|*price<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
                let balance=self.players[id.index()].wallet.checked_add(price).ok_or(Failure::InvalidParams)?;
                if matches!(definition.kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Guide|ItemKind::Book){
                    let instances:Vec<_>=self.players[id.index()].unique_items.iter().copied().filter(|item_id|self.items[item_id.index()].kind==item&&self.players[id.index()].weapon!=Some(*item_id)&&self.players[id.index()].armor!=Some(*item_id)).take(usize::from(qty)).collect();
                    if instances.len()!=usize::from(qty){return Err(Failure::MissingItems);}
                    for instance in instances{self.transfer_item(instance,ItemOwner::Destroyed);}
                }else{self.consume(id,item,qty)?;}
                self.players[id.index()].wallet=balance;self.money_sources+=u64::from(price);
                self.record(ChronicleName::Sell,vec![id],location,None,None,i32::try_from(price).expect("validated price fits"));
            }
            Act::TakeQuest {quest} if self.content.errand(quest).is_some()=>self.take_errand(id,quest)?,
            Act::TurnIn {quest} if self.content.errand(quest).is_some()=>self.turn_in_errand(id,quest)?,
            Act::TakeQuest {quest}=>{let q=self.content.quests.get(quest.index()).ok_or(Failure::TargetUnavailable)?;if q.location!=location{return Err(Failure::NotAtLocation);}
                if self.players[id.index()].completed_quests.contains(&quest)||self.players[id.index()].quests.contains(&quest){return Err(Failure::InvalidParams);}
                let teachings:Vec<_>=q.teaches.iter().map(|fact|{let key=FactKey {kind:fact.kind,a:fact.a,b:fact.b};let value=self.truth(&key).expect("quest teaching requires authored truth");Belief {key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false}}).collect();
                let asked=q.needs;
                self.players[id.index()].quests.push(quest);self.players[id.index()].quests.sort();
                self.record(ChronicleName::QuestTaken,vec![id],location,None,None,i32::from(quest.0));for belief in teachings{self.learn(id,belief);}
                // Whoever asks for a key says where one is to be had.
                self.learn_key_source(id,asked,Source::Observed,Permille::ONE);
            }
            Act::TurnIn {quest}=>{let q=self.content.quests.get(quest.index()).ok_or(Failure::TargetUnavailable)?.clone();if q.location!=location{return Err(Failure::NotAtLocation);}
        if !self.players[id.index()].quests.contains(&quest){return Err(Failure::InvalidParams);}
        if self.players[id.index()].unique_items.len()>=16{return Err(Failure::InvalidParams);}self.pay_need(id,q.needs,q.quantity)?;self.players[id.index()].quests.retain(|q|*q!=quest);self.players[id.index()].completed_quests.push(quest);self.players[id.index()].completed_quests.sort();let item=self.create_item(q.reward,id);self.record(ChronicleName::QuestCompleted,vec![id],location,Some(item),None,i32::from(quest.0));}
            Act::Equip {item}=>{let instance=self.items.get(item.index()).ok_or(Failure::MissingItems)?;if instance.owner!=ItemOwner::Player(id){return Err(Failure::MissingItems);}match self.content.items[instance.kind.index()].kind {ItemKind::Weapon=>self.players[id.index()].weapon=Some(item),ItemKind::Armor=>self.players[id.index()].armor=Some(item),_=>return Err(Failure::InvalidParams)}}
            Act::Use {kind}=>{let definition=self.content.items.get(kind.index()).ok_or(Failure::MissingItems)?;if definition.kind!=ItemKind::Consumable{return Err(Failure::InvalidParams);}let heal=u32::from(definition.heal);self.consume(id,kind,1)?;self.players[id.index()].body.hp=self.players[id.index()].body.hp.saturating_add(heal).min(self.players[id.index()].body.hp_max);}
            Act::Read {item} if self.items.get(item.index()).is_some_and(|held|held.owner==ItemOwner::Player(id)&&self.content.items[held.kind.index()].kind==ItemKind::Book)=>self.read_book(id,item)?,
            Act::Read {item}=>{let instance=self.items.get(item.index()).ok_or(Failure::MissingItems)?;if instance.owner!=ItemOwner::Player(id)||self.content.items[instance.kind.index()].kind!=ItemKind::Guide{return Err(Failure::MissingItems);}for mut belief in instance.facts.clone(){belief.source=Source::Book(item);belief.learned=self.time;belief.confidence=Permille::new(i32::from(self.content.tuning.confidence_tell));belief.hops=belief.hops.saturating_add(1);self.learn(id,belief);}self.record(ChronicleName::GuideRead,vec![id],location,Some(item),None,0);}
            Act::SetSkillSlot {slot,skill}=>{if slot>=3||skill.index()>=self.content.skills.len(){return Err(Failure::InvalidParams);}let third=self.content.materials_rules.third_slot_level;let p=&mut self.players[id.index()];
        // The third slot opens with experience, in a pack that has one.
        if slot==2&&(third==0||p.body.level<third){return Err(Failure::InvalidParams);}
        if p.slots.iter().enumerate().any(|(other,s)|other!=usize::from(slot)&&*s==Some(skill)){return Err(Failure::InvalidParams);}
        if let Some(old)=p.slots[usize::from(slot)] && old!=skill{p.proficiency.insert(old,Permille::ZERO);}p.slots[usize::from(slot)]=Some(skill);p.proficiency.entry(skill).or_insert(Permille::ZERO);self.observe_own_skills(id);}
            Act::SetPolicy {policy}=>{if policy.tavern_talk>4{return Err(Failure::InvalidParams);}self.players[id.index()].policy=policy;}
            Act::Tell {to,facts,via}=>{let offer=self.validate_via(id,via,&act)?;if !self.social_can_talk(id,to){return Err(Failure::TargetUnavailable);}let mut selected=Vec::new();for assertion in facts {if !crate::social::valid_fact(&self.content,&assertion.fact){return Err(Failure::InvalidParams);}let key=FactKey::from(&assertion.fact);let kind=self.content.facts.get(key.kind.index()).ok_or(Failure::InvalidParams)?;let held=self.players[id.index()].beliefs.iter().find(|b|b.key==key).ok_or(Failure::InvalidParams)?;let value=assertion.value.unwrap_or(held.value);if !self.valid_assertion_value(kind.value,value){return Err(Failure::InvalidParams);}
                if value!=held.value&&!kind.lie_allowed{return Err(Failure::LieNotAllowed);}let mut belief=held.clone();belief.value=value;selected.push((belief,value!=held.value));}
                let contact=!selected.is_empty();
                for (belief,lie) in selected {self.tell_fact(id,to,belief);if lie {self.record(ChronicleName::Lie,vec![id,to],location,None,None,0);}}
                if contact {let event=self.record(ChronicleName::Conversation,vec![id,to],location,None,None,0);self.relation_effect(id,to,RelRuleName::Conversation,event,None);self.relation_effect(to,id,RelRuleName::Conversation,event,None);}
                self.consume_storylet(offer);}
            Act::Propose {to,proposal,via}=>{let offer=self.validate_via(id,via,&act)?;self.propose(id,to,proposal,via)?;self.consume_storylet(offer);}
            Act::AnnounceRaid {boss,at,window}=>self.announce_raid(id,boss,at,window)?,
            Act::Reply {message,accept}=>{self.reply(id,message,accept)?;if accept {self.promised(id,message);}}
            Act::Withdraw {commitment}=>self.withdraw(id,commitment)?,
            Act::LeaveParty=>self.leave_party(id),
            Act::Consume {kind,grade}=>self.eat_or_drink(id,kind,grade)?,
            Act::Rent {dwelling}=>self.rent(id,dwelling)?,
            Act::MoveOut=>self.move_out(id)?,
            Act::Furnish {item}=>self.furnish(id,item)?,
            Act::Stow {goods}=>self.stow(id,&goods)?,
            Act::Take {goods}=>self.take_stowed(id,&goods)?,
            Act::NameHeir {heir}=>self.name_heir(id,heir)?,
            Act::Collect {batch}=>self.collect(id,batch)?,
            Act::BuyStock {vendor,stock,amount}=>self.buy_stock(id,vendor,stock,amount)?,
            Act::SellStock {vendor,stock,amount}=>self.sell_stock(id,vendor,stock,amount)?,
            Act::NpcService {vendor,service,item}=>{let v=self.content.vendors.get(vendor.index()).ok_or(Failure::TargetUnavailable)?;if v.location!=location{return Err(Failure::NotAtLocation);}
        if !v.smith&&matches!(service,NpcService::Upgrade {..}){return Err(Failure::NotAllowedHere);}let instance=self.items.get(item.index()).ok_or(Failure::MissingItems)?;if instance.owner!=ItemOwner::Player(id){return Err(Failure::MissingItems);}
        let kind=self.content.items[instance.kind.index()].kind;
        // A shop mends whatever wears; only a blade can be tempered further.
        if !(kind==ItemKind::Weapon||(kind==ItemKind::Armor&&matches!(service,NpcService::Repair)&&self.content.items[instance.kind.index()].durability>0)){return Err(Failure::InvalidParams);}match service {NpcService::Repair=>{let fee=u32::from(self.content.tuning.npc_repair_fee);self.pay_sink(id,fee)?;self.mend_item(item,None);self.record(ChronicleName::Repair,vec![id],location,Some(item),None,0);},NpcService::Upgrade {plus}=>{self.validate_upgrade(id,item,plus,false)?;let fee=u32::from(self.content.tuning.npc_upgrade_fee);if self.players[id.index()].wallet<fee{return Err(Failure::InsufficientCol);}self.pay_sink(id,fee)?;self.upgrade_attempt(id,item,plus,None,true)?;}}}
        }
        Ok(())
    }
    fn valid_assertion_value(&self,kind:a2_content::FactType,value:i32)->bool {
        use a2_content::FactType;
        let index=usize::try_from(value).ok();
        match kind {
            FactType::Bool=>matches!(value,0|1),
            FactType::Opinion=>(-1000..=1000).contains(&value),
            FactType::Proficiency=>(0..=1000).contains(&value),
            FactType::Location=>index.is_some_and(|i|i<self.content.locations.len()&&!self.content.is_retired(LocationId(u16::try_from(i).expect("location fits")))),
            FactType::Item=>index.is_some_and(|i|i<self.content.items.len()),
            FactType::Boss=>index.is_some_and(|i|i<self.content.bosses.len()),
            FactType::Monster=>index.is_some_and(|i|i<self.content.monsters.len()),
            FactType::Water=>index.is_some_and(|i|i<self.content.waters.len()),
            FactType::Stock=>index.is_some_and(|i|i<a2_base::Stock::ALL.len()),
            FactType::Chest=>index.is_some_and(|i|i<self.content.chests.len()),
            FactType::Player=>index.is_some_and(|i|i<self.players.len()),
            FactType::Skill=>index.is_some_and(|i|i<self.content.skills.len()),
            FactType::Quest=>index.is_some_and(|i|i<self.content.quests.len()),
            FactType::Pattern=>index.is_some_and(|i|i<self.content.patterns.len()),
            FactType::Occupation=>index.is_some_and(|i|i<self.content.careers.len()),
            FactType::Phase=>value>0&&self.content.bosses.iter().filter(|b|!self.content.is_retired(b.id)).any(|b|index.is_some_and(|i|i<=b.phases.len())),
            FactType::Aspect=>value>=0,
            FactType::Level=>(0..=i32::from(u16::MAX)).contains(&value),
            FactType::Minutes|FactType::Yield|FactType::Col|FactType::Time|FactType::Power=>value>=0,
        }
    }
    fn consume_storylet(&mut self,offer:Option<Opportunity>){
        if let Some(offer)=offer {
            let id=offer.storylet;let cooldown=self.content.storylets[id.index()].cooldown_minutes;
            let mut cast=[u32::MAX;4];for (slot,player) in offer.cast.iter().take(4).enumerate(){cast[slot]=player.0;}
            self.storylet_cooldowns.insert((id,cast),SimTime(self.time.0.checked_add(u32::from(cooldown)).expect("time fits")));
            let actors:Vec<_>=offer.cast.to_vec();let actor=actors[0];
            let event=self.record(ChronicleName::StoryletOffer,actors.clone(),self.players[actor.index()].body.location,None,None,i32::from(id.0));
            self.stories.push(StoryMatch {storylet:id,time:self.time,actors,event});
        }
    }
    pub(crate) fn consume(&mut self,id:PlayerId,kind:ItemKindId,qty:u16)->Result<(),Failure>{let p=&mut self.players[id.index()];let count=p.inventory.get_mut(&kind).ok_or(Failure::MissingItems)?;if *count<qty{return Err(Failure::MissingItems);}*count-=qty;if *count==0 {
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.players[id.index()].inventory.remove(&kind);}Ok(())}
    fn pay_sink(&mut self,id:PlayerId,col:u32)->Result<(),Failure>{if self.players[id.index()].wallet<col{return Err(Failure::InsufficientCol);}self.players[id.index()].wallet-=col;self.money_sinks+=u64::from(col);Ok(())}
    pub(crate) fn group_leader(&self,id:PlayerId)->Option<PlayerId>{if let Some(raid)=self.players[id.index()].raid && self.raids[raid.index()].active{return Some(self.raids[raid.index()].leader);}self.players[id.index()].party.and_then(|party|(self.parties[party.index()].active&&!self.parties[party.index()].suspended).then_some(self.parties[party.index()].leader))}
    pub(crate) fn group_members(&self,id:PlayerId)->Vec<PlayerId>{if let Some(raid)=self.players[id.index()].raid && self.raids[raid.index()].active{return self.raids[raid.index()].members.iter().copied().filter(|p|self.players[p.index()].is_alive()).collect();}
        if let Some(party)=self.players[id.index()].party && self.parties[party.index()].active&&!self.parties[party.index()].suspended{return self.parties[party.index()].members.iter().copied().filter(|p|self.players[p.index()].is_alive()).collect();}vec![id]}
    fn start_action(&mut self,id:PlayerId,action:Action)->Result<(),Failure>{
        let p=&self.players[id.index()];let location=p.body.location;let safe=self.content.locations[location.index()].safe;
        let duration=match &action {
            Action::Travel {to}=>{if to.index()>=self.content.locations.len()||self.content.is_retired(*to){return Err(Failure::UnknownRoute);}let edge=self.content.edges.iter().find(|e|(e.from==location&&e.to==*to)||(e.to==location&&e.from==*to)).ok_or(Failure::UnknownRoute)?;if edge.hidden&&!self.knows_route(id,location,*to){return Err(Failure::UnknownRoute);}u32::from(edge.minutes)},
            Action::Rest {hours}=>{if !safe{return Err(Failure::NotAllowedHere);}
        if *hours==0||*hours>6{return Err(Failure::InvalidParams);}u32::from(*hours)*60},
            Action::Hunt {hours}=>{if safe||self.content.locations[location.index()].encounter_table.is_none(){return Err(Failure::NotAllowedHere);}
        if *hours==0||*hours>6{return Err(Failure::InvalidParams);}u32::from(*hours)*60},
            Action::Explore=>{if safe||!matches!(self.content.locations[location.index()].kind,a2_content::LocationKind::Field|a2_content::LocationKind::Labyrinth){return Err(Failure::NotAllowedHere);}u32::from(self.content.tuning.explore_minutes)},
            Action::HangOut {slot}=>{let (_,end)=self.content.locations[location.index()].tavern_sessions.get(usize::from(*slot)).ok_or(Failure::NotAllowedHere)?;let now=self.time.minute_of_day();let end=u32::from(*end);if now>end{return Err(Failure::InvalidParams);}end-now},
            Action::Upgrade {item,plus,commission}=>{if let Some(cid)=commission {self.validate_commission(id,*cid,*item,*plus)?;}
        if !safe{return Err(Failure::NotAllowedHere);}self.validate_upgrade(id,*item,*plus,true)?;u32::from(self.content.tuning.upgrade_minutes)},
            Action::Repair {item}=>{if !safe{return Err(Failure::NotAllowedHere);}
        if !self.has_skill(id,SkillName::Smithing){return Err(Failure::MissingSkill);}
        if !self.items.get(item.index()).is_some_and(|i|i.owner==ItemOwner::Player(id)&&matches!(self.content.items[i.kind.index()].kind,ItemKind::Weapon|ItemKind::Armor)&&self.content.items[i.kind.index()].durability>0){return Err(Failure::MissingItems);}u32::from(self.content.tuning.repair_minutes)},
            Action::WriteGuide {facts}=>{if !safe{return Err(Failure::NotAllowedHere);}
        if facts.is_empty()||facts.len()>16{return Err(Failure::InvalidParams);}
        if p.unique_items.len()>=16{return Err(Failure::InvalidParams);}let page=self.content.items.iter().find(|i|i.kind==ItemKind::Page).ok_or(Failure::MissingItems)?.id;if p.inventory.get(&page).copied().unwrap_or(0)==0{return Err(Failure::MissingItems);}for fact in facts {if !p.beliefs.iter().any(|b|b.key==FactKey::from(fact)){return Err(Failure::InvalidParams);}}u32::from(self.content.tuning.write_guide_minutes)},
            Action::CopyGuide {item}=>{if !safe{return Err(Failure::NotAllowedHere);}
        if p.unique_items.len()>=16{return Err(Failure::InvalidParams);}
        if !self.items.get(item.index()).is_some_and(|i|i.owner==ItemOwner::Player(id)&&matches!(self.content.items[i.kind.index()].kind,ItemKind::Guide|ItemKind::Book)){return Err(Failure::MissingItems);}
        if !self.may_copy(self.items[item.index()].kind){return Err(Failure::NotAllowedHere);}let page=self.content.items.iter().find(|i|i.kind==ItemKind::Page).ok_or(Failure::MissingItems)?.id;if p.inventory.get(&page).copied().unwrap_or(0)==0{return Err(Failure::MissingItems);}u32::from(self.content.tuning.copy_guide_minutes)},
            Action::FightBoss=>{let boss=self.content.bosses.iter().find(|b|b.location==location).ok_or(Failure::NotAllowedHere)?;if self.bosses[boss.id.index()].engaged_by.is_some(){return Err(Failure::BossEngaged);}let verb=self.content.runtime.verb(VerbName::FightBoss).map(|kind|&self.content.verbs[kind.index()]).expect("fight-boss requires an authored verb definition");u32::from(verb.max_minutes.min(self.content.tuning.max_episode_minutes))},
            Action::Wait {minutes}=>{if *minutes==0{return Err(Failure::InvalidParams);}u32::from(*minutes).min(u32::from(self.content.tuning.max_episode_minutes))},
            Action::Treat {patient}=>{if !safe{return Err(Failure::NotAllowedHere);}self.treatable(id,*patient)?;self.verb_minutes(VerbName::Treat)},
            Action::RestToHeal {hours}=>{if !safe{return Err(Failure::NotAllowedHere);}
        if *hours==0||*hours>6{return Err(Failure::InvalidParams);}u32::from(*hours)*60},
            Action::CraftProsthetic {patient,part}=>{if !safe{return Err(Failure::NotAllowedHere);}self.fittable(id,*patient,*part)?;self.verb_minutes(VerbName::CraftProsthetic)},
            // A move in a fight is answered where the fight is waiting, never begun as an episode.
            Action::BattleMove {..}=>return Err(Failure::NotAllowedHere),
            Action::Make {recipe,item,commission}=>self.start_make(id,*recipe,*item,*commission)?,
            Action::Fish {water,hours}=>self.start_fish(id,*water,*hours)?,
            Action::Relax {pastime,hours}=>self.start_relax(id,*pastime,*hours)?,
        };
        if duration==0 {return Err(Failure::InvalidParams);}
        let verb_name=match &action {Action::Travel {..}=>VerbName::Travel,Action::Rest {..}=>VerbName::Rest,Action::Hunt {..}=>VerbName::Hunt,Action::Explore=>VerbName::Explore,Action::HangOut {..}=>VerbName::HangOut,Action::Upgrade {..}=>VerbName::Upgrade,Action::Repair {..}=>VerbName::Repair,Action::WriteGuide {..}=>VerbName::WriteGuide,Action::CopyGuide {..}=>VerbName::CopyGuide,Action::FightBoss=>VerbName::FightBoss,Action::Wait {..}=>VerbName::Wait,Action::Treat {..}=>VerbName::Treat,Action::RestToHeal {..}=>VerbName::RestToHeal,Action::CraftProsthetic {..}=>VerbName::CraftProsthetic,Action::BattleMove {..}=>unreachable!("refused above"),Action::Make {..}=>VerbName::Make,Action::Fish {..}=>VerbName::Fish,Action::Relax {..}=>VerbName::Relax};
        if let Some(verb)=self.content.runtime.verb(verb_name).map(|kind|&self.content.verbs[kind.index()]) && (duration<u32::from(verb.min_minutes)||duration>u32::from(verb.max_minutes)){return Err(Failure::InvalidParams);}
        // The verb's bounds are on the work; how long the work takes is the worker's own pace.
        let duration=if matches!(action,Action::Explore) {self.paced_minutes(id,SkillName::Searching,duration)}else{duration};
        let full_duration=duration;

        let mut duration=duration.min(u32::from(self.content.tuning.max_episode_minutes));
        // Honor the earliest leave-by time from each member's own known routes.
        // Travel already covers this edge; only the remaining route consumes deadline slack.
        let after_location=match &action {Action::Travel {to}=>*to,_=>location};
        for member in self.group_members(id) {
            for cid in &self.players[member.index()].commitments {
                let c=&self.commitments[cid.index()];if c.phase!=CPhase::Open||c.window.start<=self.time{continue;}
                let Some(target)=c.location else{continue;};let Some(travel)=self.believed_travel(member,after_location,target) else{continue;};
                let leave=c.window.start.0.saturating_sub(travel);let slack=leave.saturating_sub(self.time.0);
                // Waiting may knowingly miss a promise; it must still advance elapsed time.
                if slack==0&&matches!(action,Action::Wait {..}){continue;}
                duration=duration.min(slack);
            }
        }
        if duration==0{return Err(Failure::InvalidParams);}
        if duration<full_duration&&matches!(action,Action::Travel {..}|Action::Upgrade {..}|Action::Repair {..}|Action::WriteGuide {..}|Action::CopyGuide {..}|Action::FightBoss|Action::Treat {..}|Action::CraftProsthetic {..}){return Err(Failure::InvalidParams);}
        if matches!(action,Action::Rest{..}|Action::RestToHeal{..}) {let members=self.group_members(id);let price=u32::from(self.content.locations[location.index()].inn_price);let paying:Vec<_>=members.into_iter().filter(|member|self.players[member.index()].last_inn.is_none_or(|time|self.time.0-time.0>=u32::from(self.content.tuning.inn_stay_minutes))).collect();if paying.iter().any(|member|self.players[member.index()].wallet<price){return Err(Failure::InsufficientCol);}for member in paying{self.pay_sink(member,price)?;self.players[member.index()].last_inn=Some(self.time);}}
        if matches!(action,Action::FightBoss){let boss=self.content.bosses.iter().find(|b|b.location==location).expect("validated").id;self.bosses[boss.index()].engaged_by=Some(id);self.bosses[boss.index()].attempts+=1;}
        let ends=SimTime(self.time.0.checked_add(duration).expect("episode time fits"));let episode=EpisodeId(self.next_episode);self.next_episode=self.next_episode.checked_add(1).expect("episodes exhausted");
        let members=self.group_members(id);for member in &members {
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            let p=&mut self.players[member.index()];p.wake_gen=p.wake_gen.checked_add(1).expect("wake generations exhausted");p.episode_damage=0;p.episode_potions=0;p.making.taken.clear();p.activity=Some(Activity {id:episode,action:action.clone(),started:self.time,ends,attribution:Default::default()});}
        let generation=self.players[id.index()].wake_gen;if let Action::HangOut {slot}=action {let exists=self.queue.iter().any(|(&(time,_),event)|time==ends&&matches!(event,EventKind::TavernSession {location:l,slot:s} if *l==location&&*s==slot));if !exists{self.schedule(ends,EventKind::TavernSession {location,slot});}}else{self.schedule(ends,EventKind::Wake {player:id,generation});}
        Ok(())
    }
    /// Takes one choice in the fight that is waiting: an offered option, aimed only where the
    /// option allows. The episode the fight belongs to ends again from its start with it.
    pub(crate) fn battle_move(&mut self,option:u16,aim:Option<&str>)->Result<(),Failure> {
        let waiting=self.pending_battle.as_ref().expect("checked by the caller");
        let legal=*waiting.view.legal.get(usize::from(option)).ok_or(Failure::InvalidParams)?;
        let aim=match aim {
            None=>None,
            Some(name)=>{
                let tag=self.battle.tag(name).ok_or(Failure::InvalidParams)?;
                if !self.battle_aims(&waiting.view,legal).contains(&tag) {return Err(Failure::InvalidParams);}
                Some(tag)
            }
        };
        let targets=legal.target.map_or(a2_battle::TargetSpec::SelfOnly,|target|a2_battle::TargetSpec::Actors(vec![target]));
        let input=BattleInput {episode:waiting.episode,index:waiting.index,actor:waiting.actor,intent:a2_battle::ActionIntent {ability:legal.ability,targets,aim,stance:None}};
        self.battle_inputs.push(input);self.pending_battle=None;
        Ok(())
    }
    /// The kinds of part an offered blow may be aimed at: those its target's body has, when the technique can be aimed at all.
    pub(crate) fn battle_aims(&self,view:&a2_battle::CombatView,legal:a2_battle::LegalIntent)->Vec<a2_battle::TagId> {
        let pack=&self.battle;
        if !pack.abilities[legal.ability.index()].aimable {return Vec::new();}
        let Some(target)=legal.target.and_then(|target|view.other(target)) else {return Vec::new();};
        let body=&pack.bodies[pack.species[target.species.index()].body.index()];
        let mut tags:Vec<_>=body.parts.iter().flat_map(|part|part.tags.iter().copied()).collect();tags.sort();tags.dedup();tags
    }
    /// What sleep restores: breath and blood, by the time spent.
    fn rest(&mut self,members:&[PlayerId],minutes:u32) {
        for &member in members {let (rest,recovery)=(self.rate(member,Stat::RestRate),self.rate(member,Stat::HpRecovery));let p=&mut self.players[member.index()];let recovered=mul_div(i64::from(minutes)*i64::from(self.content.tuning.rest_fatigue_per_hour),rest,60_000);p.body.fatigue=u16::try_from((i64::from(p.body.fatigue)-recovered).max(0)).expect("fatigue fits");let heal=mul_div(i64::from(p.body.hp_max)*i64::from(minutes),recovery,i64::from(self.content.tuning.rest_full_hp_minutes)*1000);p.body.hp=u32::try_from((i64::from(p.body.hp)+heal).min(i64::from(p.body.hp_max))).expect("hp fits");}
    }
    /// What an authored verb of fixed length takes.
    fn verb_minutes(&self,name:VerbName)->u32 {let id=self.content.runtime.verb(name).unwrap_or_else(||panic!("{} requires an authored verb definition",name.name()));u32::from(self.content.verbs[id.index()].min_minutes)}
    /// Whether `healer` can tend `patient` now: together, and something on the patient wants tending.
    fn treatable(&self,healer:PlayerId,patient:PlayerId)->Result<(),Failure> {
        let other=self.players.get(patient.index()).ok_or(Failure::TargetUnavailable)?;
        if !other.is_alive()||other.body.location!=self.players[healer.index()].body.location {return Err(Failure::TargetUnavailable);}
        if !other.injuries.iter().any(|injury|injury.untended(&self.battle)) {return Err(Failure::InvalidParams);}
        Ok(())
    }
    /// Sets and dresses everything on the patient that wanted it. From now each such wound
    /// mends in its authored days, where untended it would have taken longer.
    fn complete_treat(&mut self,healer:PlayerId,patient:PlayerId)->Result<(),Failure> {
        self.treatable(healer,patient)?;
        let (now,location)=(self.time,self.players[healer.index()].body.location);
        let mut tended=0i32;
        for at in 0..self.players[patient.index()].injuries.len() {
            let injury=self.players[patient.index()].injuries[at];
            if !injury.untended(&self.battle) {continue;}
            let days=u32::from(self.battle.wounds[usize::from(injury.wound.expect("untended wounds are wounds"))].heal_days);
            let set=SimTime(now.0.saturating_add(days.saturating_mul(1440)));
            let known=&mut self.players[patient.index()].injuries[at];
            known.treated=true;known.mends=Some(known.mends.map_or(set,|mends|mends.min(set)));
            tended+=1;
        }
        let actors=if healer==patient {vec![healer]}else{vec![healer,patient]};
        let event=self.record(ChronicleName::Treated,actors,location,None,None,tended);
        if healer!=patient {self.relation_effect(patient,healer,RelRuleName::TreatedMe,event,None);}
        Ok(())
    }
    /// Bed rest: every wound that is mending mends that much sooner, and the nerves settle.
    /// Returns how many wounds it helped.
    fn convalesce(&mut self,id:PlayerId,minutes:u32)->u16 {
        let Some(bridge)=self.battle.bridge.as_ref() else {return 0;};
        let gained=u32::try_from(mul_div(i64::from(minutes)*i64::from(bridge.convalesce.max(0)),self.rate(id,Stat::MendingRate),60_000)).expect("mending fits");
        let eased=u16::try_from(mul_div(i64::from(minutes)*i64::from(bridge.convalesce_stress.max(0)),self.rate(id,Stat::StressFade),60_000)).expect("ease fits");
        let (now,pack)=(self.time,&self.battle);
        let player=&mut self.players[id.index()];
        let mut helped=0;
        for injury in &mut player.injuries {
            // A bone nobody has set does not knit faster for lying still.
            if injury.untended(pack) {continue;}
            if let Some(mends)=injury.mends {injury.mends=Some(SimTime(mends.0.saturating_sub(gained).max(now.0)));helped+=1;}
        }
        player.stress=player.stress.saturating_sub(eased);
        player.injuries.retain(|injury|injury.mends.is_none_or(|mends|mends>now));
        helped
    }
    /// Whether `smith` can make and fit a part for `patient` now, and the kind of thing it would be.
    fn fittable(&self,smith:PlayerId,patient:PlayerId,part:u8)->Result<ItemKindId,Failure> {
        if !self.has_skill(smith,SkillName::Smithing) {return Err(Failure::MissingSkill);}
        let other=self.players.get(patient.index()).ok_or(Failure::TargetUnavailable)?;
        if !other.is_alive()||other.body.location!=self.players[smith.index()].body.location {return Err(Failure::TargetUnavailable);}
        if !other.injuries.iter().any(|injury|injury.part==part&&injury.bare_loss()) {return Err(Failure::InvalidParams);}
        let kind=self.links.prosthetic_for(&self.battle,part).ok_or(Failure::InvalidParams)?;
        if other.unique_items.len()>=16 {return Err(Failure::InvalidParams);}
        Ok(kind)
    }
    /// Makes the part, fits it, and takes the fee, or as much of it as the patient has: a
    /// smith does not leave someone one-handed over what they cannot pay. The thing made is
    /// the patient's, and remembers its maker.
    fn complete_prosthetic(&mut self,smith:PlayerId,patient:PlayerId,part:u8)->Result<(),Failure> {
        let kind=self.fittable(smith,patient,part)?;
        let location=self.players[smith.index()].body.location;
        if smith!=patient {let fee=u32::from(self.content.tuning.prosthetic_fee).min(self.players[patient.index()].wallet);self.players[patient.index()].wallet-=fee;self.players[smith.index()].wallet=self.players[smith.index()].wallet.checked_add(fee).expect("wallet fits");}
        let item=self.create_item(kind,patient);
        self.items[item.index()].maker=Some(smith);
        let worn=self.players[patient.index()].injuries.iter_mut().find(|injury|injury.part==part&&injury.bare_loss()).expect("checked fittable");
        worn.prosthetic=Some(item);
        self.grow_skill(smith,SkillName::Smithing,self.content.tuning.smithing_skill_gain);
        let actors=if smith==patient {vec![smith]}else{vec![smith,patient]};
        let event=self.record(ChronicleName::ProstheticMade,actors,location,Some(item),None,i32::from(part));
        if smith!=patient {self.relation_effect(patient,smith,RelRuleName::MadeMyLimb,event,None);}
        Ok(())
    }
    fn believed_travel(&self,id:PlayerId,from:LocationId,to:LocationId)->Option<u32> {
        if from==to{return Some(0);}
        let mut view=self.observe_state(id);
        if from!=view.me.location {view.me.location=from;view.here.routes.clear();}
        crate::agent::travel_minutes(&view,&self.content,to)
    }
    pub(crate) fn has_skill(&self,id:PlayerId,name:SkillName)->bool {self.content.runtime.skill(name).map(|kind|&self.content.skills[kind.index()]).is_some_and(|s|self.players[id.index()].slots.contains(&Some(s.id)))}
    pub(crate) fn skill(&self,id:PlayerId,name:SkillName)->u16 {self.content.runtime.skill(name).map(|kind|&self.content.skills[kind.index()]).and_then(|s|self.players[id.index()].proficiency.get(&s.id)).map_or(0,|p|p.get())}
    pub(crate) fn grow_skill(&mut self,id:PlayerId,name:SkillName,gain:u16){let Some(skill)=self.content.runtime.skill(name)else{return;};if self.players[id.index()].slots.contains(&Some(skill)){let learns=self.rate(id,Stat::ProficiencyGain(skill));let prof=self.players[id.index()].proficiency.entry(skill).or_insert(Permille::ZERO);let room=1000-i64::from(prof.get());let addition=mul_div(i64::from(gain)*learns,room,1_000_000).min(room);*prof=Permille::new(i32::from(prof.get())+i32::try_from(addition).expect("gain fits"));}}
    pub(crate) fn complete_episode(&mut self,id:PlayerId) {
        let Some(activity)=self.players[id.index()].activity.clone()else{return;};
        let members=self.group_members(id);let minutes=self.time.0-activity.started.0;
        let before:Vec<_>=members.iter().map(|&id|{let p=&self.players[id.index()];EpisodeBefore {id,event_start:self.chronicle.len(),col:p.wallet,xp:p.body.xp,level:p.body.level,inventory:p.inventory.clone(),beliefs:p.beliefs.iter().map(|b|(b.key,b.value)).collect()}}).collect();
        let mut wins=0u16;let location=self.players[id.index()].body.location;
        match activity.action.clone(){
            Action::Travel {to}=>{let edge=self.content.edges.iter().find(|e|(e.from==location&&e.to==to)||(e.to==location&&e.from==to)).expect("travel route validated").clone();if edge.encounter_rate>0{let encounter=self.encounters(id,to,minutes,edge.encounter_rate,activity.id);wins=encounter.wins;if encounter.retreated {for &member in &members{self.fatigue(member,minutes,self.content.tuning.travel_fatigue);}self.record(ChronicleName::Travel,members.clone(),location,None,None,i32::try_from(minutes).expect("duration fits"));return self.finish_episode(id,activity,minutes,wins,before);}}for &member in &members {if !self.players[member.index()].is_alive(){continue;}self.players[member.index()].body.location=to;if !self.players[member.index()].visited.contains(&to){self.players[member.index()].visited.push(to);self.players[member.index()].visited.sort();}self.fatigue(member,minutes,self.content.tuning.travel_fatigue);self.discover(member,to,true);self.observe_facts(member);self.settle_commitments(member);}self.record(ChronicleName::TravelArrived,members.clone(),to,None,None,i32::try_from(minutes).expect("duration fits"));},
            Action::Rest {..}=>{self.rest(&members,minutes);self.record(ChronicleName::Rest,members.clone(),location,None,None,i32::try_from(minutes).expect("duration fits"));},
            Action::Hunt {..}=>{let encounter=self.encounters(id,location,minutes,self.content.locations[location.index()].encounters_per_hour,activity.id);wins=encounter.wins;if let Some(party)=self.players[id.index()].party{self.parties[party.index()].hunts+=1;self.record(ChronicleName::PartyHunt,members.clone(),location,None,None,i32::from(wins));}for &member in &members {if self.players[member.index()].is_alive(){self.fatigue(member,minutes,self.content.tuning.hunt_fatigue);self.grow_searching_for_episode(member,minutes,encounter.danger_share);self.observe_facts(member);}}self.record(ChronicleName::Hunt,members.clone(),location,None,None,i32::from(wins));},
            Action::Explore=>{let encounter=self.encounters(id,location,minutes,self.content.locations[location.index()].encounters_per_hour,activity.id);wins=encounter.wins;for &member in &members {if !self.players[member.index()].is_alive(){continue;}self.fatigue(member,minutes,self.content.tuning.explore_fatigue);if !encounter.retreated {if !self.players[member.index()].explored_locations.contains(&location){self.players[member.index()].explored_locations.push(location);self.players[member.index()].explored_locations.sort();}self.explore(member,activity.id);self.life_explore(member,location,activity.id);}self.grow_searching_for_episode(member,minutes,encounter.danger_share);self.observe_facts(member);}self.record(ChronicleName::Explore,members.clone(),location,None,None,0);},
            Action::Upgrade {item,plus,commission}=>{if let Err(failure)=self.upgrade_attempt(id,item,plus,commission,false){self.players[id.index()].failures.push(failure);}},
            Action::Repair {item}=>{if self.items[item.index()].owner!=ItemOwner::Player(id){self.players[id.index()].failures.push(Failure::MissingItems);}else{self.mend_item(item,Some(id));self.grow_skill(id,SkillName::Smithing,self.content.tuning.smithing_skill_gain);self.record(ChronicleName::Repair,vec![id],location,Some(item),None,0);}},
            Action::Treat {patient}=>{if let Err(failure)=self.complete_treat(id,patient){self.players[id.index()].failures.push(failure);}},
            Action::RestToHeal {..}=>{
                self.rest(&members,minutes);
                for &member in &members {let eased=self.convalesce(member,minutes);self.record(ChronicleName::Convalesced,vec![member],location,None,None,i32::from(eased));}
            },
            Action::CraftProsthetic {patient,part}=>{if let Err(failure)=self.complete_prosthetic(id,patient,part){self.players[id.index()].failures.push(failure);}},
            Action::WriteGuide {facts}=>{
                let result=self.complete_write_guide(id,&facts);if let Err(failure)=result{self.players[id.index()].failures.push(failure);}
            },
            Action::CopyGuide {item}=>{
                let result=self.complete_copy_guide(id,item);if let Err(failure)=result{self.players[id.index()].failures.push(failure);}
            },
            Action::HangOut {slot}=>self.gossip(location,slot),
            Action::FightBoss=>self.attempt_boss(id,activity.id),
            Action::Wait {..}=>{},
            Action::BattleMove {..}=>unreachable!("a move in a fight is never an episode"),
            Action::Make {recipe,item,commission}=>{if let Err(failure)=self.complete_make(id,recipe,item,commission){self.players[id.index()].failures.push(failure);}},
            Action::Fish {water,..}=>{if let Err(failure)=self.complete_fish(id,water,minutes){self.players[id.index()].failures.push(failure);}},
            Action::Relax {pastime,..}=>{if let Err(failure)=self.complete_relax(id,pastime,minutes){self.players[id.index()].failures.push(failure);}},
        }
        self.finish_episode(id,activity,minutes,wins,before);
    }
    fn complete_write_guide(&mut self,id:PlayerId,facts:&[FactRef])->Result<(),Failure> {
        if self.players[id.index()].unique_items.len()>=16{return Err(Failure::InvalidParams);}
        let selected:Result<Vec<_>,_>=facts.iter().map(|fact|self.players[id.index()].beliefs.iter().find(|b|b.key==FactKey::from(fact)).cloned().ok_or(Failure::InvalidParams)).collect();
        let selected=selected?;let page=self.content.items.iter().find(|i|i.kind==ItemKind::Page).expect("page definition").id;let guide=self.content.items.iter().find(|i|i.kind==ItemKind::Guide).expect("guide definition").id;
        self.consume(id,page,1)?;let item=self.create_item(guide,id);self.items[item.index()].facts=selected;self.items[item.index()].author=Some(id);
        self.record(ChronicleName::GuideWritten,vec![id],self.players[id.index()].body.location,Some(item),None,0);Ok(())
    }
    fn complete_copy_guide(&mut self,id:PlayerId,item:ItemId)->Result<(),Failure> {
        if self.players[id.index()].unique_items.len()>=16{return Err(Failure::InvalidParams);}
        let original=self.items.get(item.index()).filter(|i|i.owner==ItemOwner::Player(id)&&matches!(self.content.items[i.kind.index()].kind,ItemKind::Guide|ItemKind::Book)).cloned().ok_or(Failure::MissingItems)?;
        let page=self.content.items.iter().find(|i|i.kind==ItemKind::Page).expect("page definition").id;self.consume(id,page,1)?;
        let copy=self.create_item(original.kind,id);self.items[copy.index()].facts=original.facts;self.items[copy.index()].author=original.author;self.items[copy.index()].maker=Some(id);
        let told=if self.content.items[original.kind.index()].kind==ItemKind::Book {ChronicleName::BookCopied} else {ChronicleName::GuideCopied};
        self.record(told,vec![id],self.players[id.index()].body.location,Some(copy),None,0);Ok(())
    }
    fn finish_episode(&mut self,id:PlayerId,activity:Activity,minutes:u32,wins:u16,before:Vec<EpisodeBefore>) {
        let members:Vec<_>=before.iter().map(|p|p.id).collect();
        for prior in before {
            let member=prior.id;let p=&self.players[member.index()];
            let hp=mul_div(i64::from(p.body.hp),1000,i64::from(p.body.hp_max));
            if p.is_alive()&&p.episode_damage>0&&hp<i64::from(self.content.tuning.narrow_survival_hp_threshold) {self.own_shock(member,ChronicleName::NearDeath,i32::try_from(hp).expect("HP fraction fits"));self.apply_drift(member,DriftName::NarrowSurvival);}
            let p=&mut self.players[member.index()];crate::cognition_metrics::record_episode(&mut p.cognition,&activity,self.time,&p.mind,&self.content);let p=&self.players[member.index()];let unit=u32::from(self.content.tuning.xp_per_level);let total_before=u32::from(prior.level-1)*unit+prior.xp;let total_after=u32::from(p.body.level-1)*unit+p.body.xp;
            let loot=p.inventory.iter().filter_map(|(&kind,&quantity)|{let gain=quantity.saturating_sub(prior.inventory.get(&kind).copied().unwrap_or(0));(gain>0).then_some(InventoryEntry {item:None,kind,qty:gain,plus:0,durability:0})}).chain(p.making.taken.iter().map(|&(kind,qty)|InventoryEntry {item:None,kind,qty,plus:0,durability:0})).collect();
            let learned=p.beliefs.iter().filter(|b|prior.beliefs.binary_search(&(b.key,b.value)).is_err()).map(|b|self.belief_status(b)).collect();
            let outcome=ActionOutcome {action:activity.action.clone(),minutes,encounters_won:wins,damage_taken:p.episode_damage,potions_used:p.episode_potions,col:i32::try_from(i64::from(p.wallet)-i64::from(prior.col)).expect("wallet difference fits"),xp:total_after.saturating_sub(total_before),loot,learned,events:self.chronicle[prior.event_start..].iter().filter(|event|event.actors.contains(&member)&&!self.truth_diagnostic(event.kind)).map(|event|self.content.chronicle_kinds[event.kind.index()].name.clone()).collect()};
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            self.players[member.index()].activity=None;
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            self.players[member.index()].last_outcome=Some(outcome);
        }
        let mut survivors:Vec<_>=members.into_iter().filter(|id|self.players[id.index()].is_alive()).collect();if let Some(party)=self.players[id.index()].party{survivors.extend(self.activate_party_joins(party));survivors.sort();survivors.dedup();}
        if let Some(party)=self.players[id.index()].party{let living:Vec<_>=self.parties[party.index()].members.iter().copied().filter(|p|self.players[p.index()].is_alive()).collect();
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            self.parties[party.index()].members=living.clone();if living.len()<2{self.parties[party.index()].active=false;for member in living{self.players[member.index()].party=None;}}else if !self.players[self.parties[party.index()].leader.index()].is_alive(){self.parties[party.index()].leader=living[0];}}
        if let Some(raid)=self.players[id.index()].raid && let Some(leader)=survivors.first().copied() && !self.players[self.raids[raid.index()].leader.index()].is_alive(){self.raids[raid.index()].leader=leader;}
        let mut decisions=survivors;decisions.sort_by_key(|&player|(self.group_leader(player).is_some_and(|leader|leader!=player),player));for &member in &decisions{self.settle_commitments(member);}self.decision_queue.retain(|player|!decisions.contains(player));self.decision_queue.splice(0..0,decisions);
    }
    fn grow_searching_for_episode(&mut self,id:PlayerId,minutes:u32,share:u16){let gain=mul_div(i64::from(self.content.tuning.searching_skill_gain)*i64::from(minutes),i64::from(share),60_000).min(1000);self.grow_skill(id,SkillName::Searching,u16::try_from(gain).expect("searching gain fits"));}
    pub(crate) fn fatigue(&mut self,id:PlayerId,minutes:u32,per_hour:u16){let extra=mul_div(i64::from(minutes)*i64::from(per_hour),self.rate(id,Stat::FatigueRate),60_000);let p=&mut self.players[id.index()];p.body.fatigue=u16::try_from((i64::from(p.body.fatigue)+extra).min(1000)).expect("fatigue fits");}
    fn validate_upgrade(&self,id:PlayerId,item:ItemId,plus:u8,skill:bool)->Result<(),Failure>{if skill&&!self.has_skill(id,SkillName::Smithing){return Err(Failure::MissingSkill);}let instance=self.items.get(item.index()).ok_or(Failure::MissingItems)?;let kind=&self.content.items[instance.kind.index()];if instance.owner!=ItemOwner::Player(id){return Err(Failure::MissingItems);}
        if kind.kind!=ItemKind::Weapon||plus!=instance.plus+1||u16::from(plus)>kind.max_plus{return Err(Failure::InvalidParams);}let upgrade=self.content.upgrades.iter().find(|u|u.plus==u16::from(plus)).ok_or(Failure::InvalidParams)?;if !self.holds_bill(id,&upgrade.needs){return Err(Failure::MissingItems);}Ok(())}
    fn validate_commission(&self,id:PlayerId,cid:CommitmentId,item:ItemId,plus:u8)->Result<(),Failure> {let c=self.commitments.get(cid.index()).ok_or(Failure::InvalidParams)?;if c.phase!=CPhase::Open||!c.obligations.iter().any(|o|o.who==id&&o.status==OStatus::Pending&&matches!(o.duty,Duty::Upgrade {item:i,plus:p} if i==item&&p==plus)){return Err(Failure::InvalidParams);}Ok(())}
    // A gain of one whole proficiency already saturates every starting value.
    // Widen authored products before that cap so large valid multipliers remain safe.
    fn upgrade_attempt(&mut self,id:PlayerId,item:ItemId,plus:u8,commission:Option<CommitmentId>,npc:bool)->Result<(),Failure>{self.validate_upgrade(id,item,plus,!npc)?;if let Some(cid)=commission{self.validate_commission(id,cid,item,plus)?;}let upgrade=self.content.upgrades.iter().find(|u|u.plus==u16::from(plus)).expect("upgrade validated").clone();self.pay_bill(id,&upgrade.needs)?;let multiplier=if npc {i64::from(self.content.tuning.npc_success_multiplier)}else{i64::from(self.content.tuning.player_upgrade_success_base)+mul_div(i64::from(self.skill(id,SkillName::Smithing)),1,i64::from(self.content.tuning.player_upgrade_skill_divisor))};let chance=Permille::new(i32::try_from(mul_div(i64::from(upgrade.base_success.get()),multiplier,1000)).expect("chance fits"));let success=stream(self.seed,RngTag::Upgrade,u64::from(item.0),u64::from(self.next_episode)).roll(chance);if success{self.items[item.index()].plus=plus;if !npc{self.items[item.index()].maker=Some(id);}}let history=&mut self.items[item.index()].upgrades;if history.len()>=16{history.remove(0);}history.push((self.time,id,plus,success));if !npc{let multiplier=if success{self.content.tuning.smithing_success_gain_multiplier}else{1};let gain=u64::from(self.content.tuning.smithing_skill_gain)*u64::from(plus)*u64::from(multiplier);self.grow_skill(id,SkillName::Smithing,u16::try_from(gain.min(1000)).expect("bounded proficiency gain"));}let mut actors=vec![id];if let Some(cid)=commission{let customer=self.commitments[cid.index()].created_by;if customer!=id{actors.push(customer);}}self.record(if npc{ChronicleName::NpcUpgrade}else{ChronicleName::Upgrade},actors,self.players[id.index()].body.location,Some(item),commission,if success{i32::from(plus)}else{-i32::from(plus)});if let Some(cid)=commission {let indices:Vec<_>=self.commitments[cid.index()].obligations.iter().enumerate().filter(|(_,o)|o.who==id&&o.status==OStatus::Pending&&matches!(o.duty,Duty::Upgrade {item:i,..} if i==item)).map(|(i,_)|i).collect();for index in indices{self.terminal_obligation(cid,index,OStatus::Met);}self.settle_commitments(id);}Ok(())}
    fn discover(&mut self,id:PlayerId,location:LocationId,physical:bool){let first=!self.locations[location.index()].discovered;self.locations[location.index()].discovered=true;let kind=self.content.runtime.fact(FactName::LocationExists);if let Some(kind)=kind{self.learn(id,Belief {key:FactKey {kind,a:u32::from(location.0),b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
        if physical&&!self.players[id.index()].rewarded_discoveries.contains(&location){self.players[id.index()].rewarded_discoveries.push(location);self.players[id.index()].rewarded_discoveries.sort();self.gain_xp(id,u32::from(self.content.tuning.discovery_xp));}
        if first {self.record(ChronicleName::Discovery,vec![id],location,None,None,0);}}
    pub(crate) fn explore(&mut self,id:PlayerId,episode:EpisodeId){let location=self.players[id.index()].body.location;let edges:Vec<_>=self.content.edges.iter().filter(|e|e.hidden&&(e.from==location||e.to==location)).cloned().collect();let searching=self.reach(id,SkillName::Searching);for edge in edges {let target=if edge.from==location{edge.to}else{edge.from};let difficulty=self.content.locations[target.index()].difficulty;let chance=Permille::new(i32::from(searching)+1000-i32::from(difficulty));if stream(self.seed,RngTag::Encounter,u64::from(id.0),u64::from(episode.0)+u64::from(edge.id.0)).roll(chance){self.discover(id,target,true);if let Some(kind)=self.content.runtime.fact(FactName::Route){self.learn(id,Belief {key:FactKey {kind,a:u32::from(location.0),b:u32::from(target.0)},value:i32::from(edge.minutes),confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}}}}
    pub(crate) fn gain_xp(&mut self,id:PlayerId,xp:u32)->u32{let xp=u32::try_from(mul_div(i64::from(xp),self.rate(id,Stat::XpGain),1000)).expect("xp fits");let p=&mut self.players[id.index()];p.body.xp=p.body.xp.checked_add(xp).expect("xp overflow");let unit=u32::from(self.content.tuning.xp_per_level);assert!(unit>0,"playable content must define XP per level");while p.body.xp>=unit {p.body.xp-=unit;p.body.level=p.body.level.checked_add(1).expect("level overflow");let before=p.body.hp_max;p.body.hp_max=u32::from(self.content.tuning.hp_base)+u32::from(self.content.tuning.hp_per_level)*u32::from(p.body.level);p.body.hp+=p.body.hp_max-before;}xp}
    pub(crate) fn apply_drift(&mut self,id:PlayerId,name:DriftName){if let Some(rule)=self.content.runtime.drift(name).map(|kind|&self.content.drift[kind.index()]){for &(trait_id,delta) in &rule.changes {let drift=self.players[id.index()].pending_drift.entry(trait_id).or_default();*drift=drift.saturating_add(delta);}}}
    pub(crate) fn own_shock(&mut self,id:PlayerId,name:ChronicleName,value:i32) {
        let event=self.record(name,vec![id],self.players[id.index()].body.location,None,None,value);
        self.players[id.index()].mind.recent_shock=Some(ShockStatus {event,time:self.time});
    }
    pub(crate) fn apply_pending_drift(&mut self,id:PlayerId) {
        let day=self.time.day();let threshold=i32::from(self.content.tuning.trait_drift_significance);
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        let player=&mut self.players[id.index()];
        let elapsed=usize::try_from(day.saturating_sub(player.drift_week_day).min(7)).expect("week fits");
        for week in player.drift_week.values_mut() {week.changes.rotate_left(elapsed);week.changes[7-elapsed..].fill(0);if week.changes.iter().map(|&delta|i32::from(delta)).sum::<i32>().abs()<=threshold{week.above_threshold=false;}}
        player.drift_week_day=day;
        let pending=std::mem::take(&mut player.pending_drift);let limit=i32::from(self.content.tuning.trait_drift_limit);let mut beats=Vec::new();
        for (trait_id,delta) in pending {
            let old=player.trait_drift.get(&trait_id).copied().unwrap_or_default();let drift=a2_base::Signed::new((i32::from(old.get())+i32::from(delta)).clamp(-limit,limit));player.trait_drift.insert(trait_id,drift);
            let base=player.base_traits[&trait_id];let effective=Permille::new(i32::from(base.get())+i32::from(drift.get()));let change=i16::try_from(i32::from(effective.get())-i32::from(player.traits[&trait_id].get())).expect("trait change fits");player.traits.insert(trait_id,effective);
            if change==0{continue;}
            let week=player.drift_week.entry(trait_id).or_default();week.changes[6]=week.changes[6].checked_add(change).expect("daily trait change fits");let total=week.changes.iter().map(|&delta|i32::from(delta)).sum::<i32>();let above=threshold>0&&total.abs()>threshold;
            if above&&!week.above_threshold {beats.push((trait_id,total));}week.above_threshold=above;
        }
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        let player=&mut self.players[id.index()];
        player.mind.traits=player.traits.iter().map(|(&id,&value)|TraitStatus {kind:id,value}).collect();
        for (trait_id,total) in beats {
            let mut causes=Vec::new();
            if let Some(shock)=self.players[id.index()].mind.recent_shock.as_ref() && day.saturating_sub(shock.time.day())<7 {
                let kind=self.content.runtime.chronicle_name(self.chronicle[shock.event.index()].kind);let rule=if kind==Some(ChronicleName::NearDeath){DriftName::NarrowSurvival}else{DriftName::WealthLoss};
                if self.content.runtime.drift(rule).is_some_and(|id|self.content.drift[id.index()].changes.iter().any(|&(kind,_)|kind==trait_id)){causes.push(shock.event);}
            }
            for memory in self.players[id.index()].relations.iter().flat_map(|relation|&relation.memories).filter(|memory|day.saturating_sub(memory.day)<7) {
                let rule=match self.content.runtime.memory_name(memory.kind) {Some(MemoryName::CommitmentBroken|MemoryName::MisinformedMe)=>Some(DriftName::Betrayed),Some(MemoryName::Saved)=>Some(DriftName::Saved),Some(MemoryName::PartyMemberDied)=>Some(DriftName::PartyMemberDied),_=>None};
                if rule.and_then(|name|self.content.runtime.drift(name)).is_some_and(|id|self.content.drift[id.index()].changes.iter().any(|&(kind,_)|kind==trait_id)){causes.push(memory.event);}
            }
            causes.sort();causes.dedup();causes.reverse();causes.truncate(2);
            let event=self.record(ChronicleName::TraitDrift,vec![id],self.players[id.index()].body.location,None,None,total);self.chronicle[event.index()].reasons=vec![Reason {reference:ReasonRef::Trait(trait_id),weight:total}];self.chronicle[event.index()].reasons.extend(causes.into_iter().map(|event|Reason {reference:ReasonRef::Event(event),weight:total.abs()}));
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_content::{FactKindDef, FactType};

    #[test]
    fn episode_reports_only_new_or_changed_belief_values_in_key_order() {
        let mut content=crate::tests::fixture();
        for raw in 0..5 {
            content.facts.push(FactKindDef {id:FactKindId(raw),name:format!("news-{raw}"),args:Vec::new(),value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:0,cap:40});
        }
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        let player=PlayerId(0);
        let belief=|raw,value,source|Belief {key:FactKey {kind:FactKindId(raw),a:0,b:0},value,confidence:Permille::new(600),source,hops:0,learned:SimTime(0),contested:false};
        for (raw,value) in [(0,7),(1,9),(3,11)] {world.learn(player,belief(raw,value,Source::Observed));}
        let p=&world.players[player.index()];
        let before=EpisodeBefore {id:player,event_start:world.chronicle.len(),col:p.wallet,xp:p.body.xp,level:p.body.level,inventory:p.inventory.clone(),beliefs:p.beliefs.iter().map(|b|(b.key,b.value)).collect()};
        for (raw,value) in [(4,13),(1,17),(2,19),(0,7)] {world.learn(player,belief(raw,value,Source::Observed));}
        world.time=SimTime(30);
        let activity=Activity {id:EpisodeId(0),action:Action::Wait {minutes:30},started:SimTime(0),ends:world.time,attribution:Default::default()};
        world.players[player.index()].activity=Some(activity.clone());
        world.finish_episode(player,activity,30,0,vec![before]);
        let learned=&world.players[player.index()].last_outcome.as_ref().unwrap().learned;
        assert_eq!(learned.iter().map(|b|(b.fact.kind,b.value)).collect::<Vec<_>>(),vec![(FactKindId(1),17),(FactKindId(2),19),(FactKindId(4),13)]);
    }
}

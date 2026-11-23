//! Shared validation and episode resolution for all controller kinds.
use crate::receipt::Receipt;
use a2_base::ids::*;
use a2_base::{Permille,SimTime};
use a2_base::fixed::{mul_div,mul_div_wide};
use a2_content::ItemKind;
use a2_content::runtime::{ChronicleName, DriftName, MemoryName, RelRuleName, SkillName, VerbName};
use a2_content::stats::Stat;
use a2_protocol::*;
use crate::state::*;
use crate::rng::RngTag;
use a2_content::DrawKind;
use crate::chance::Odds;
use crate::World;
use crate::tuning_trace::{TuningEvent,SkillLearningSource,EpisodeEnd};

// Inventory and beliefs retain the player's sorted unique key order, so frozen
// lookups use contiguous storage without changing loot or learned-fact ordering.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct EpisodeBefore {pub id:PlayerId,pub event_start:u32,pub col:u32,pub xp:u32,pub level:u8,pub inventory:Vec<(ItemKindId,u16)>,pub beliefs:Vec<(FactKey,i32)>}


impl World {
    /// Bounds only operations with a quote shared with their resolver; other bounded spending fails explicitly.
    pub fn external_turn_debit_quote(&self,id:PlayerId,turn:&Turn)->Result<u32,String> {
        let mut total=0u32;
        for (index,act) in turn.acts.iter().enumerate() {
            if matches!(act,Act::Buy {..})&&turn.acts[..index].iter().any(|prior|!matches!(prior,Act::Sell {..}|Act::Buy {..})) {return Err("bounded purchase cannot follow a price-affecting instant act".into());}
            let debit=match act {
                Act::Buy {vendor,item,qty}=>{
                    let definition=self.content.items.get(item.index()).ok_or("unknown item")?;
                    if self.content.material(*item).is_some()||matches!(definition.kind,ItemKind::Food|ItemKind::Drink|ItemKind::Ingredient)||self.dwellings.iter().any(|dwelling|!dwelling.sale.is_empty()) {return Err("bounded spending does not support bulk, fares, or estate purchases".into());}
                    let shop=self.content.vendors.get(vendor.index()).ok_or("unknown vendor")?;
                    let price=shop.stock.iter().find(|stock|stock.item==*item).ok_or("bounded purchase has no shop quote")?.price;
                    self.vendor_charge(id,u32::from(price)).checked_mul(u32::from(*qty)).ok_or("purchase quote overflow")?
                }
                Act::GivePurse {amount}|Act::PostBounty {amount,..}=>*amount,
                Act::AttackPlayer {..}|Act::Propose {proposal:Proposal::Duel {..},..}=>0,
                Act::Equip {..}|Act::Use {..}|Act::Consume {..}|Act::Read {..}|Act::SetSkillSlot {..}|Act::Tell {..}|Act::Withdraw {..}|Act::LeaveParty|Act::AskTurnBack|Act::SetSupportAvailability {..}|Act::SetRomanticPreference {..}|Act::Light {..}|Act::ThrowTreat {..}|Act::Sell {..}=>0,
                _=>return Err("instant act has no bounded spending quote".into()),
            };
            total=total.checked_add(debit).ok_or("turn spending quote overflow")?;
        }
        let action=match &turn.action {
            Action::Wait {..}|Action::Hunt {..}|Action::Explore|Action::FightBoss|Action::BattleMove {..}|Action::Forage {..}|Action::Stalk {..}=>0,
            Action::Rest {..}|Action::RestToHeal {..}=>self.lodging_quote(&self.players[id.index()]).map_or(0,|quote|quote.fee),
            Action::Travel {to}=>{let edge=self.edge_between(self.players[id.index()].body.location,*to).ok_or("unknown route")?;if edge.minutes==0 {self.content.hub_travel_fee(self.players[id.index()].body.location,*to).unwrap_or(0)}else{0}},
            _=>return Err("activity has no bounded spending quote".into()),
        };
        total.checked_add(action).ok_or_else(||"turn spending quote overflow".into())
    }
    /// Standing doctrine uses the same policy resolver as a controller turn.
    pub fn apply_external_policy(&mut self,id:PlayerId,policy:Policy)->Result<(),Failure> {self.apply_act(id,Act::SetPolicy {policy})}
    pub fn apply(&mut self,id:PlayerId,turn:Turn)->TurnReport {
        self.apply_scoped(id,turn,crate::company_effects::TurnScope::Ordinary)
    }
    pub(crate) fn apply_scoped(&mut self,id:PlayerId,turn:Turn,scope:crate::company_effects::TurnScope)->TurnReport {
        crate::allocation::phase(crate::allocation::Phase::Apply, || self.apply_measured(id,turn,scope))
    }
    fn apply_measured(&mut self,id:PlayerId,turn:Turn,scope:crate::company_effects::TurnScope)->TurnReport {
        // A finished run is immutable; rejected requests after its end are no part of it.
        if self.ended.is_some() {return self.apply_turn(id,turn,scope);}
        let gate=crate::instrumentation::action_gate(self,id,&turn.action);
        let route=if self.tuning_trace.is_some() {match &turn.action {Action::Travel {to}=>self.players.get(id.index()).map(|player|(player.body.location,*to)),_=>None}}else{None};
        let report=self.apply_turn(id,turn,scope);
        if self.company_action_is_pending(id) {
            self.company_work.as_mut().expect("pending actions belong to company work").set_deferred_action_gate(id,gate);
            return report;
        }
        if report.action_failure.is_none()&&let Some((from,to))=route {self.tuning_route_used(id,from,to);}
        let result=report.action_failure.as_ref().map_or(Ok(()),|failure|Err(crate::instrumentation::Reason::from(failure)));
        self.tallies.note(crate::instrumentation::Stage::ResolverAction,None,result);
        if let Some((stage,boss))=gate {self.tallies.note(stage,boss,result);}
        report
    }
    fn start_action_counting_debits(&mut self,id:PlayerId,action:Action)->Result<(),Failure> {
        let purses:Vec<_>=self.group_members(id).into_iter().map(|member|(member,self.players[member.index()].wallet,self.wallet_debits[member.index()])).collect();
        let result=self.start_action(id,action);
        for (member,purse,before) in purses {self.complete_debit_capture(member,purse,before);}
        result
    }
    fn apply_turn(&mut self,id:PlayerId,turn:Turn,scope:crate::company_effects::TurnScope)->TurnReport {
        if self.ended.is_some()||!self.players.get(id.index()).is_some_and(Player::is_alive){return TurnReport {act_failures:Vec::new(),action_failure:Some(Failure::InvalidParams)};}
        // In the middle of a fight there is one thing to do: choose. Nothing else is done
        // while it waits, and the choice is checked against what was offered.
        if self.pending_battle.as_ref().is_some_and(|waiting|waiting.player==id) {
            let act_failures=(0..turn.acts.len()).map(|index|(u8::try_from(index).expect("acts fit"),Failure::NotAllowedHere)).collect();
            let action_failure=match &turn.action {Action::BattleMove {option,instance,target,aim}=>self.battle_move(*option,*instance,*target,aim.as_deref()).err(),_=>Some(Failure::NotAllowedHere)};
            return TurnReport {act_failures,action_failure};
        }
        if turn.acts.len()<=MAX_ACTS_PER_TURN&&(scope==crate::company_effects::TurnScope::WithdrawOnly||self.players[id.index()].romance.episode.is_some()&&turn.acts.iter().any(|act|matches!(act,Act::Withdraw {..}))) {
            let mut report=TurnReport {act_failures:Vec::new(),action_failure:None};
            let mut acts=turn.acts.into_iter().enumerate();
            while let Some((index,act))=acts.next() {
                let first_effect=self.company_effect_count();
                let result=if matches!(act,Act::Withdraw {..}) {self.apply_act(id,act)}else {Err(Failure::NotAllowedHere)};
                if let Err(failure)=result {report.act_failures.push((u8::try_from(index).expect("bounded acts"),failure));}
                if self.company_operation_deferred_since(id,first_effect) {
                    self.suspend_company_turn(id,Turn {acts:acts.map(|(_,act)|act).collect(),action:turn.action},crate::company_effects::TurnScope::WithdrawOnly);return report;
                }
            }
            if self.players[id.index()].activity.is_none() {report.action_failure=self.start_action_counting_debits(id,turn.action).err();}else {report.action_failure=Some(Failure::NotAllowedHere);}
            return report;
        }
        if turn.acts.len()>MAX_ACTS_PER_TURN||self.players[id.index()].activity.is_some()&&self.group_leader(id).is_none_or(|leader|leader==id){
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            self.players[id.index()].failures=vec![Failure::InvalidParams];
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            return TurnReport {act_failures:Vec::new(),action_failure:Some(Failure::InvalidParams)};}
        self.players[id.index()].failures.clear();
        let mut report=TurnReport {act_failures:Vec::new(),action_failure:None};
        let mut acts=turn.acts.into_iter().enumerate();
        while let Some((index,act))=acts.next() {
            let first_effect=self.company_effect_count();
            if let Err(failure)=self.apply_act(id,act) {self.players[id.index()].failures.push(failure.clone());report.act_failures.push((u8::try_from(index).expect("bounded acts"),failure));}
            if self.violence.pending.is_some()||self.encounter_for(id).is_some()||!self.players[id.index()].is_alive() {return report;}
            if self.company_operation_deferred_since(id,first_effect) {
                self.suspend_company_turn(id,Turn {acts:acts.map(|(_,act)|act).collect(),action:turn.action},crate::company_effects::TurnScope::Ordinary);
                return report;
            }
        }
        self.file_waiting_parties();
        if self.waiting_to_join(id)||self.group_leader(id).is_some_and(|leader|leader!=id) {
            let failure=match turn.action {Action::Wait {minutes} if minutes>0=>{
                // A follower's wait acknowledges the company rather than starting
                // its own episode. An idle company must still let them review it.
                if self.players[id.index()].activity.is_none() {
                    let cap=self.content.tuning.max_episode_minutes;assert!(cap>0,"idle group review interval must be positive");
                    let duration=u32::from(minutes.min(cap));
                    self.players[id.index()].wake_gen=self.players[id.index()].wake_gen.checked_add(1).expect("wake generations exhausted");
                    let generation=self.players[id.index()].wake_gen;self.schedule(self.time.plus_minutes(duration),EventKind::Wake {player:id,generation});
                }
                None
            },Action::Wait {..}=>Some(Failure::InvalidParams),_=>Some(Failure::NotAllowedHere)};
            if let Some(failure)=failure {self.players[id.index()].failures.push(failure.clone());report.action_failure=Some(failure);}
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            return report;
        }
        if let Err(failure)=self.start_action_counting_debits(id,turn.action) {self.players[id.index()].failures.push(failure.clone());report.action_failure=Some(failure);}
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        report
    }
    fn validate_via(&self,id:PlayerId,via:Option<StoryletId>,act:&Act)->Result<Option<Opportunity>,Failure> {
        if let Some(via)=via {
            let mut view=self.observe_view_minding(id,self.players[id.index()].mind.status());
            if matches!(act,Act::Propose {to:PlayerId(26),proposal:Proposal::RaidSignup {boss:BossId(37)},..})
                && Self::hidden_notice_follow() && let Some(peer)=self.hidden_notice_peer(id,&view) {
                let players=&mut view.here.to_mut().players;
                let at=players.binary_search_by_key(&peer.player,|p|p.player).expect_err("organizer was omitted");
                players.insert(at,peer);
            }
            let offer=crate::storylet::matching_offer_view(&view,&self.content,self.seed,via,act,|offer|self.offer_available(offer)).ok_or(Failure::InvalidParams)?;
            return Ok(Some(offer));
        }
        Ok(None)
    }
    pub(crate) fn apply_act(&mut self,id:PlayerId,act:Act)->Result<(),Failure> {
        if self.company_work.is_some()&&let Act::Buy {vendor,item,qty}=&act
            &&*qty>0
            &&self.content.items.get(item.index()).is_some_and(|kind|self.content.material(*item).is_none()&&!(self.content.fare.is_some()&&matches!(kind.kind,ItemKind::Food|ItemKind::Drink|ItemKind::Ingredient)))
            &&self.estate_stock(id,*vendor,*item) {
            let claim=crate::company_effects::PurchaseClaim {person:id,place:self.players[id.index()].body.location,vendor:*vendor,item:*item,qty:*qty};
            self.company_work.as_mut().expect("company work is active").purchases.push(claim);
            return Ok(());
        }
        if self.company_work.is_some()&&match &act {
            Act::Lift {..}|Act::Steal {..}|Act::Rob {..}|Act::Accuse {..}|Act::AnswerPosting {..}|Act::AttackPlayer {..}|Act::PostBounty {..}
                |Act::NameMoment {..}|Act::GiveKeepsake {..}|Act::GiveGift {..}|Act::ThrowTreat {..}|Act::EnterCookOff {..}
                |Act::Propose {..}|Act::Reply {..}|Act::Withdraw {..}|Act::LeaveParty|Act::AskTurnBack|Act::AnnounceRaid {..}
                |Act::Order {..}|Act::KeepTavern|Act::LeaveTavern|Act::TavernCredit {..}|Act::RunTab {..}|Act::TavernGuild {..}
                |Act::PostRumours {..}|Act::BuyRumour {..}|Act::MakeSong {..}|Act::Review {..}
                |Act::Separate|Act::TellAffair {..}|Act::AccuseAffair {..}|Act::AnswerAccusation {..}
                |Act::AdmitFabrication {..}|Act::EndApprenticeship {..}|Act::GuildConstitution {..}|Act::GuildAttackOrder {..}
                |Act::SetGuildCombatOrder {..}|Act::GuildBounty {..}|Act::RegisterGuild {..}|Act::RaiseGuildLevel
                |Act::LetGo {..}|Act::Appoint {..}|Act::GuildPolicy {..}|Act::NameGuildHeir {..}|Act::LeaseHall {..}
                |Act::Pool {..}|Act::BuildWork {..}|Act::ChooseStandard {..}|Act::FormSquad {..}|Act::SetAim {..}
                |Act::GuildOrder {..}|Act::CallMeeting {..}|Act::GuildVote {..}|Act::GuildSchism {..}|Act::SetStance {..}
                |Act::CastOut {..}|Act::FoundBand {..}|Act::LeaveGroup {..}|Act::GroupPolicy {..}|Act::GivePurse {..}
                |Act::PayFromPurse {..}|Act::GroupStow {..}|Act::GroupTake {..}=>true,
            Act::Use {on:Some(person),..}=>self.is_outsider(*person),
            _=>false,
        } {self.defer_effect(crate::company_effects::Effect::Act {person:id,act});return Ok(());}
        let gate=crate::instrumentation::act_gate(&act).map(|(stage,boss)|(stage,boss.filter(|boss|boss.index()<self.bosses.len())));
        let purse=self.players[id.index()].wallet;let before=self.wallet_debits[id.index()];
        let scene_target=self.scene_target_for_act(id,&act);
        let result=self.resolve_act(id,act);
        self.complete_debit_capture(id,purse,before);
        if result.is_ok() {self.realise_scene_target(id,scene_target);}
        let outcome=result.as_ref().map(|_|()).map_err(crate::instrumentation::Reason::from);
        self.tallies.note(crate::instrumentation::Stage::ResolverAct,None,outcome);
        if let Some((stage,boss))=gate&&stage!=crate::instrumentation::Stage::BossCalled {self.tallies.note(stage,boss,outcome);}
        result
    }
    fn resolve_act(&mut self,id:PlayerId,act:Act)->Result<(),Failure> {
        self.gate_scene_act(id,&act)?;
        let location=self.players[id.index()].body.location;
        if self.criminal_mark(id)!=Mark::Clear&&self.content.locations[location.index()].kind==a2_content::LocationKind::Town&&matches!(act,Act::Buy {..}|Act::Sell {..}|Act::BuyStock {..}|Act::SellStock {..}|Act::NpcService {..}|Act::AnnounceRaid {..}|Act::PostBounty {..}) {return Err(Failure::NotAllowedHere);}
        let retired=match &act {Act::Buy {vendor,item,..}|Act::Sell {vendor,item,..}=>self.content.is_retired(*vendor)||self.content.is_retired(*item),Act::BuyStock {vendor,..}|Act::SellStock {vendor,..}=>self.content.is_retired(*vendor),Act::TakeQuest {quest}|Act::TurnIn {quest}=>self.content.is_retired(*quest),Act::Use {kind,..}=>self.content.is_retired(*kind),Act::SetSkillSlot {skill,..}=>self.content.is_retired(*skill),Act::NpcService {vendor,..}=>self.content.is_retired(*vendor),Act::AnnounceRaid {boss,at,..}=>self.content.is_retired(*boss)||self.content.is_retired(*at),Act::Tell {facts,..}=>facts.iter().any(|f|self.content.is_retired(f.fact.kind)),_=>false};if retired{return Err(Failure::TargetUnavailable);}
        match act.clone() {
            Act::SetSupportAvailability {available}=>{if self.players[id.index()].nerve.course.support_available!=available {self.players[id.index()].nerve.course.support_available=available;self.record(Receipt::SupportAvailabilityChanged {who:id,available:i32::from(available)},location);}},
            Act::SetRomanticPreference {preference}=>{if self.players[id.index()].romance.preference!=preference {self.players[id.index()].romance.preference=preference;self.record(Receipt::RomanticPreferenceChanged {who:id,preference:preference as i32},location);}},
            Act::Separate=>self.separate(id)?,
            Act::TellAffair {to,accused,lover,claim}=>self.tell_affair(id,to,accused,lover,claim)?,
            Act::AccuseAffair {accused,lover}=>self.accuse_affair(id,accused,lover)?,
            Act::AnswerAccusation {to,lover,confess}=>self.answer_accusation(id,to,lover,confess)?,
            Act::AdmitFabrication {to,fact}=>self.admit_fabrication(id,to,(&fact).into())?,
            Act::ForgiveIncident {incident}=>self.forgive_incident(id,incident)?,
            Act::Lift {from,goods}=>self.lift(id,from,goods)?,
            Act::Steal {target,goods}=>self.steal(id,target,goods)?,
            Act::Rob {from,goods}=>self.rob(id,from,goods)?,
            Act::Accuse {person,fact}=>self.accuse(id,person,fact)?,
            Act::AnswerPosting {posting,facts}=>self.answer_posting(id,posting,facts)?,
            Act::AttackPlayer {target,situation}=>self.attack_player(id,target,situation)?,
            Act::PostBounty {target,amount}=>self.post_bounty(id,target,amount)?,
            Act::NameMoment {moment,name}=>self.name_moment(id,moment,&name)?,
            Act::GiveKeepsake {item,to}=>self.give_keepsake(id,item,to)?,
            Act::GiveGift {gift,to}=>self.give_gift(id,gift,to)?,
            Act::EnterCookOff {kind,grade}=>self.enter_cook_off(id,kind,grade)?,
            Act::ThrowTreat {monster,kind,grade}=>self.throw_treat(id,monster,kind,grade)?,
            Act::AskTurnBack=>self.ask_turn_back(id)?,
            Act::Light {kind}=>self.light_nerve(id,kind)?,
            Act::Buy {vendor,item,qty} if self.content.material(item).is_some()=>self.buy_bulk(id,vendor,item,qty)?,
            Act::Buy {vendor,item,qty}=>{if let Some(bought)=self.buy_fare(id,vendor,item,qty) {return bought;}
            if let Some(bought)=self.buy_estate(id,vendor,item,qty){return bought;}
            if let Some(bought)=self.buy_remedy(id,vendor,item,qty) {return bought;}
        if qty==0{return Err(Failure::InvalidParams);}let v=self.content.vendors.get(vendor.index()).ok_or(Failure::TargetUnavailable)?;if v.location!=location{return Err(Failure::NotAtLocation);}let price=v.stock.iter().find(|s|s.item==item).map(|s|s.price).or_else(||self.shop_book_price(vendor,item)).ok_or(Failure::MissingItems)?;let cost=self.vendor_charge(id,u32::from(price)).checked_mul(u32::from(qty)).filter(|cost|*cost<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
        if self.players[id.index()].wallet<cost{return Err(Failure::InsufficientCol);}let kind=self.content.items[item.index()].kind;if matches!(kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Guide|ItemKind::Book) {if self.players[id.index()].unique_items.len()+usize::from(qty)>16{return Err(Failure::InvalidParams);}if u32::from(qty)>crate::life::apothecary::pack_free(&self.content,&self.players[id.index()]){return Err(Failure::NoRoom);}}else if !self.players[id.index()].inventory.contains_key(&item)&&i64::try_from(self.players[id.index()].inventory.len()).expect("stacks fit")>=MAX_STACK_KINDS{return Err(Failure::InvalidParams);}else if !crate::life::apothecary::fits(&self.content,&self.players[id.index()],&a2_protocol::Good::Items {kind:item,qty}){return Err(Failure::NoRoom);}
        if !matches!(kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Guide|ItemKind::Book)&&self.players[id.index()].inventory.get(&item).copied().unwrap_or(0).checked_add(qty).is_none(){return Err(Failure::InvalidParams);}self.players[id.index()].wallet-=cost;self.money_sinks+=u64::from(cost);self.ledger.money_sink(crate::ledger::bought_kind(kind),u64::from(cost));self.ledger.item_bought(item,u64::from(cost));self.note_spent(id,kind,cost);
        // A purchase of something that is one of a kind names it (the last, of several), so the thing's own history begins at the counter.
        let mut piece=None;
        if matches!(kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Guide|ItemKind::Book){for _ in 0..qty{let bought=self.create_item(item,id, crate::ledger::Source::Bought);self.note_book_bought(id,bought);piece=Some(bought);}}else {let count=self.players[id.index()].inventory.entry(item).or_default();*count=count.checked_add(qty).ok_or(Failure::InvalidParams)?;self.ledger.item_source(item,crate::ledger::Source::Bought,u64::from(qty));self.tuning_good_added(id,crate::tuning_trace::TraceGood::Items(item),qty,Some(crate::ledger::Source::Bought));}self.record(Receipt::Buy {buyer:id,purchase:(piece),price:i32::try_from(cost).expect("price fits")},location);}
            // What is kept graded in the pantry is sold from there, unless some of its kind is carried loose.
            Act::Sell {vendor,item,qty} if !self.players[id.index()].inventory.contains_key(&item)&&self.players[id.index()].larder.pantry.iter().any(|held|held.kind==item)=>self.sell_graded(id,vendor,item,qty)?,
            Act::Sell {vendor,item,qty}=>{
                if qty==0{return Err(Failure::InvalidParams);}
                let v=self.content.vendors.get(vendor.index()).ok_or(Failure::TargetUnavailable)?;
                if v.location!=location{return Err(Failure::NotAtLocation);}
                let definition=self.content.items.get(item.index()).ok_or(Failure::MissingItems)?;
                let unique=matches!(definition.kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Guide|ItemKind::Book);
                let instances:Vec<_>=if unique {self.players[id.index()].unique_items.iter().copied().filter(|piece|self.items[piece.index()].kind==item&&self.players[id.index()].weapon!=Some(*piece)&&!self.players[id.index()].armor.contains(*piece)).take(usize::from(qty)).collect()}else{Vec::new()};
                if unique&&instances.len()!=usize::from(qty) {return Err(Failure::MissingItems);}
                let price=if unique {instances.iter().try_fold(0u32,|total,piece|total.checked_add(self.npc_sale_item_price(id,*piece)))}else{self.npc_sale_unit_price(id,item).checked_mul(u32::from(qty))}.filter(|price|*price<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
                let balance=self.players[id.index()].wallet.checked_add(price).ok_or(Failure::InvalidParams)?;
                // A sale of something that is one of a kind names it (the first, of several): its history ends at the counter.
                let mut piece=None;
                if unique {
                    piece=instances.first().copied();
                    for instance in instances {if self.items[instance.index()].maker.is_some() {self.tallies.note(crate::instrumentation::Stage::MadeSold,None,Ok(()));}self.destroy_item(instance,crate::ledger::Loss::Sold);}
                }else{self.consume(id,item,qty, Some(crate::ledger::Loss::Sold))?;}
                self.players[id.index()].wallet=balance;self.money_sources+=u64::from(price);self.ledger.money_source(crate::ledger::MoneySource::ItemSales,u64::from(price));self.ledger.item_sold(item,u64::from(price));self.note_group_earnings(id,price);
                self.tallies.note_amount(crate::instrumentation::Stage::ItemsSold,None,Ok(()),u64::from(qty));
                self.note_earned(id,self.content.items[item.index()].kind,price);
                self.record(Receipt::Sell {seller:id,sale:(piece),price:i32::try_from(price).expect("validated price fits")},location);
            }
            Act::TakeQuest {quest} if self.content.errand(quest).is_some()=>self.take_errand(id,quest)?,
            Act::TurnIn {quest} if self.content.errand(quest).is_some()=>self.turn_in_errand(id,quest)?,
            Act::TakeQuest {quest}=>{let q=self.content.quests.get(quest.index()).ok_or(Failure::TargetUnavailable)?;if q.location!=location{return Err(Failure::NotAtLocation);}
                if self.players[id.index()].completed_quests.contains(&quest)||self.players[id.index()].quests.contains(&quest){return Err(Failure::InvalidParams);}
                let teachings:Vec<_>=q.teaches.iter().map(|fact|{let key=FactKey {kind:fact.kind,a:fact.a,b:fact.b};let value=self.truth(&key).expect("quest teaching requires authored truth");Belief {learned_event:None,origin:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false}}).collect();
                let asked=q.needs;
                self.players[id.index()].quests.push(quest);self.players[id.index()].quests.sort();
                self.record(Receipt::QuestTaken {quester:id,quest},location);for belief in teachings{self.learn(id,belief);}
                // Whoever asks for a key says where one is to be had.
                self.learn_key_source(id,asked,Source::Observed,Permille::ONE);
            }
            Act::TurnIn {quest}=>{let q=self.content.quests.get(quest.index()).ok_or(Failure::TargetUnavailable)?.clone();if q.location!=location{return Err(Failure::NotAtLocation);}
        if !self.players[id.index()].quests.contains(&quest){return Err(Failure::InvalidParams);}
        if self.players[id.index()].unique_items.len()>=16{return Err(Failure::InvalidParams);}self.pay_need(id,q.needs,q.quantity, crate::ledger::Loss::Quest)?;self.players[id.index()].quests.retain(|q|*q!=quest);self.players[id.index()].completed_quests.push(quest);self.players[id.index()].completed_quests.sort();let item=self.create_item(q.reward,id, crate::ledger::Source::Quest);self.record(Receipt::QuestCompleted {quester:id,reward:Some(item),quest},location);}
            Act::Equip {item}=>{let instance=self.items.get(item.index()).ok_or(Failure::MissingItems)?;if instance.owner!=ItemOwner::Player(id){return Err(Failure::MissingItems);}let made=instance.maker.is_some();let previous=match self.content.items[instance.kind.index()].kind {ItemKind::Weapon=>self.players[id.index()].weapon,ItemKind::Armor=>self.content.items[instance.kind.index()].armor_slot.and_then(|slot|self.players[id.index()].armor.get(slot)),_=>None};match self.content.items[instance.kind.index()].kind {ItemKind::Weapon=>self.players[id.index()].weapon=Some(item),ItemKind::Armor=>{let slot=self.content.items[instance.kind.index()].armor_slot.expect("armor has an authored slot");self.players[id.index()].armor.set(slot,Some(item));},_=>return Err(Failure::InvalidParams)}self.players[id.index()].fighting.equipment.retain(|(held,_)|*held!=item&&Some(*held)!=previous);if made {self.tallies.note(crate::instrumentation::Stage::MadeEquipped,None,Ok(()));}self.tuning_item_used(id,item);}
            Act::Use {kind,grade,on}=>self.use_remedy(id,kind,grade,on)?,
            Act::Belt {places}=>self.hang_belt(id,&places)?,
            Act::Practise {open}=>self.keep_practice(id,open)?,
            Act::EndApprenticeship {with}=>self.end_apprenticeship(id,with)?,
            Act::OpenCounter {kind,menu}=>self.open_counter(id,kind,&menu)?,
            Act::PostMenu {menu}=>self.post_menu(id,&menu)?,
            Act::CloseCounter=>self.close_own_counter(id)?,
            Act::Order {keeper,kind,grade}=>self.order(id,keeper,kind,grade)?,
            Act::PostRumours {rumours}=>self.post_rumours(id,&rumours)?,
            Act::BuyRumour {keeper,fact}=>self.buy_rumour(id,keeper,&fact)?,
            Act::MakeSong {subject,deed}=>self.make_song(id,subject,deed)?,
            Act::Review {keeper}=>self.review(id,keeper)?,
            Act::Read {item} if self.items.get(item.index()).is_some_and(|held|held.owner==ItemOwner::Player(id)&&self.content.items[held.kind.index()].kind==ItemKind::Book)=>self.read_book(id,item)?,
            Act::Read {item}=>{let instance=self.items.get(item.index()).ok_or(Failure::MissingItems)?;if instance.owner!=ItemOwner::Player(id)||self.content.items[instance.kind.index()].kind!=ItemKind::Guide{return Err(Failure::MissingItems);}let facts=instance.facts.clone();let read=self.record(Receipt::GuideRead {reader:id,guide:item},location);for mut belief in facts{belief.evidence.observed_remainder=0;belief.source=Source::Book(item);belief.learned=self.time;belief.confidence=Permille::new(i32::from(self.content.tuning.confidence_tell));belief.hops=belief.hops.saturating_add(1);self.learn_with_causes(id,belief,&[read]);}}
            Act::SetSkillSlot {slot,skill}=>{if slot>=3||skill.index()>=self.content.skills.len(){return Err(Failure::InvalidParams);}let third=self.content.materials_rules.third_slot_level;let p=&mut self.players[id.index()];
        // The third slot opens with experience, in a pack that has one.
        if slot==2&&(third==0||p.body.level<third){return Err(Failure::InvalidParams);}
        if p.slots.iter().enumerate().any(|(other,s)|other!=usize::from(slot)&&*s==Some(skill)){return Err(Failure::InvalidParams);}
        let before=p.slots[usize::from(slot)];let reset_proficiency=before.filter(|old|*old!=skill).map(|old|p.proficiency.get(&old).map_or(0,|known|known.get()));
        if let Some(old)=before && old!=skill{p.proficiency.insert(old,Permille::ZERO);}p.slots[usize::from(slot)]=Some(skill);p.proficiency.entry(skill).or_insert(Permille::ZERO);
        if self.tuning_trace.is_some() {self.tuning_event(TuningEvent::SkillSlotChanged {time:self.time,player:id,slot,before,after:skill,reset_proficiency});}self.observe_own_skills(id);}
            Act::SetPolicy {policy}=>{if policy.tavern_talk>4{return Err(Failure::InvalidParams);}self.players[id.index()].policy=policy;}
            Act::Tell {to,facts,incidents,via}=>{let offer=self.validate_via(id,via,&act)?;if !self.social_can_talk(id,to){return Err(Failure::TargetUnavailable);}let mut selected=Vec::new();for assertion in facts {if !self.valid_world_fact(&assertion.fact){return Err(Failure::InvalidParams);}let key=FactKey::from(&assertion.fact);let kind=self.content.facts.get(key.kind.index()).ok_or(Failure::InvalidParams)?;let held=self.knowledge_of(id,&key).ok_or(Failure::InvalidParams)?;let value=assertion.value.unwrap_or(held.value);if !self.valid_assertion_value(kind.value,value){return Err(Failure::InvalidParams);}
                if value!=held.value&&!kind.lie_allowed{return Err(Failure::LieNotAllowed);}let lie=value!=held.value;let mut belief=held;belief.value=value;
                if lie {belief.evidence=Default::default();belief.source=Source::Told(id);belief.learned=self.time;belief.origin=Some(a2_protocol::EvidenceId {actor:id,at:self.time});}
                if !assertion.cite_source {if belief.origin.is_none()&&belief.source==Source::Observed {belief.origin=Some(a2_protocol::EvidenceId {actor:id,at:belief.learned});}belief.evidence.known_origin=None;belief.evidence.observed_at=None;belief.evidence.support=[None;4];}
                selected.push((belief,lie));}
                // An incident is told by whoever holds it and still takes it to be so. Naming another doer is a lie,
                // open only for the kinds of act a person can be falsely charged with, and of a person who exists
                // and is not the one it was done to.
                let mut said=Vec::new();
                for assertion in incidents {
                    let key=(assertion.incident.kind,assertion.incident.doer,assertion.incident.target,assertion.incident.day);
                    let kind=self.content.incidents.get(key.0.index()).ok_or(Failure::InvalidParams)?;
                    let held=self.players[id.index()].incidents.get(key).filter(|held|held.status!=IncidentStatus::Withdrawn).cloned().ok_or(Failure::InvalidParams)?;
                    let named=assertion.doer.filter(|doer|*doer!=held.doer);
                    if named.is_some()&&!kind.lie_allowed {return Err(Failure::LieNotAllowed);}
                    if named.is_some_and(|doer|doer.index()>=self.players.len()||held.target==Some(doer)) {return Err(Failure::InvalidParams);}
                    said.push((held,named));}
                // The talk names each lie told in it as a cause, and a record holds only so many.
                let false_words=selected.iter().filter(|(_,lie)|*lie).count()+said.iter().filter(|(_,named)|named.is_some()).count();
                if false_words>crate::receipt::MAX_DIRECT_CAUSES {return Err(Failure::InvalidParams);}
                let lies:Vec<EventId>=(0..false_words).map(|_|self.record(Receipt::Lie {liar:id,listener:to},location)).collect();
                let lied=lies.last().copied();
                // What is said is taken to be held by both once the two know each other, which the conversation below ensures.
                let said_facts:Vec<(FactKey,i32)>=selected.iter().map(|(belief,_)|(belief.key,belief.value)).collect();
                let said_acts:Vec<a2_protocol::IncidentRef>=said.iter().map(|(held,named)|a2_protocol::IncidentRef {kind:held.kind,doer:named.unwrap_or(held.doer),target:held.target,day:held.day}).collect();
                // Whatever was asserted, the two have spoken: one that asserts nothing is an introduction. They know each other the better for it, and pass on what they know of people.
                // The talk is recorded before what it carries, so that each thing heard in it is learned at an event its
                // hearer knows of. A lie is known to its teller alone: the hearer's learning names the talk, never the lie.
                let event=self.record_with_causes(Receipt::Conversation {speaker:id,partner:to},location,None,lies.into_iter().map(crate::receipt::event_reason).collect(),None);
                for (belief,_) in selected {self.break_silence(id,belief.key);self.tell_fact_with_cause(id,to,belief,Some(event));}
                // Saying the act aloud breaks a silence bought about its deed, as saying the deed would.
                for (held,named) in said {if let Some(deed)=self.incident_deed_key(&held) {self.break_silence(id,deed);}self.tell_incident(id,to,held,named,Some(event));}
                self.relation_effect(id,to,RelRuleName::Conversation,event,None);self.relation_effect(to,id,RelRuleName::Conversation,event,None);
                for (key,value) in said_facts {self.presume_told_fact(id,to,key,value);}
                for incident in said_acts {self.presume_told_incident(id,to,incident);}
                self.exchange_news(id,to);
                self.consume_storylet(offer);if let Some(event)=lied {self.harm_strain(id,self.content.crime.lie_strain,event);}}
            Act::Propose {to,proposal,via}=>{let offer=self.validate_via(id,via,&act)?;self.propose(id,to,proposal,via)?;self.consume_storylet(offer);}
            Act::AnnounceRaid {boss,at,window}=>self.announce_raid(id,boss,at,window)?,
            Act::Reply {message,accept}=>{self.reply(id,message,accept)?;if accept {self.promised(id,message);}}
            Act::Withdraw {commitment}=>self.withdraw(id,commitment)?,
            Act::GuildConstitution {rule}=>self.guild_constitution(id,rule)?,
            Act::GuildAttackOrder {to,target}=>self.propose_guild_attack_order(id,to,target,None)?,
            Act::SetGuildCombatOrder {order}=>self.set_guild_combat_order(id,order)?,
            Act::GuildBounty {target,amount}=>self.guild_bounty(id,target,amount)?,
            Act::RegisterGuild {rule}=>self.register_guild(id,rule)?,
            Act::RaiseGuildLevel=>self.raise_guild_level(id)?,
            Act::LetGo {member}=>self.let_go(id,member)?,
            Act::Appoint {member,power}=>self.appoint_guild(id,member,power)?,
            Act::GuildPolicy {probation_days,open_admission,shelter}=>self.set_guild_policy(id,probation_days,open_admission,shelter)?,
            Act::NameGuildHeir {heir}=>self.name_guild_heir(id,heir)?,
            Act::LeaseHall {dwelling}=>self.lease_guild_hall(id,dwelling)?,
            Act::Pool {facts}=>self.pool_guild_facts(id,&facts)?,
            Act::ConsultPool=>self.consult_guild_pool(id)?,
            Act::BuildWork {work,hall}=>self.build_work(id,work,hall)?,
            Act::ChooseStandard {standard,replace}=>self.choose_standard(id,standard,replace)?,
            Act::FormSquad {captain,members}=>self.form_squad(id,captain,members)?,
            Act::SetAim {aim}=>self.set_guild_aim(id,aim)?,
            Act::GuildOrder {to,at,window}=>self.guild_order(id,to,at,window)?,
            Act::CallMeeting {challenger}=>self.call_guild_meeting(id,challenger)?,
            Act::GuildVote {support}=>self.guild_vote(id,support)?,
            Act::GuildSchism {members}=>self.guild_schism(id,&members)?,
            Act::SetStance {group,stance,until}=>self.set_guild_stance(id,group,stance,until)?,
            Act::CastOut {member}=>self.cast_out(id,member)?,
            Act::FoundBand {to}=>self.propose(id,to,a2_protocol::Proposal::Membership,None)?,
            Act::LeaveGroup {reason}=>{if matches!(reason,a2_protocol::GroupLeaveReason::Death|a2_protocol::GroupLeaveReason::Dismissed|a2_protocol::GroupLeaveReason::Dissolved){return Err(Failure::InvalidParams);}self.leave_group(id,reason)?;},
            Act::GroupPolicy {dues,loot}=>self.group_policy(id,dues,loot)?,
            Act::GivePurse {amount}=>self.give_purse(id,amount)?,
            Act::PayFromPurse {to,amount}=>self.pay_from_purse(id,to,amount)?,
            Act::GroupStow {goods}=>self.group_stow(id,&goods)?,
            Act::GroupTake {goods}=>self.group_take(id,&goods)?,
            Act::LeaveParty=>self.leave_party(id),
            Act::Consume {kind,grade}=>self.eat_or_drink(id,kind,grade)?,
            Act::Rent {dwelling}=>self.rent(id,dwelling)?,
            Act::MoveOut=>self.move_out(id)?,
            Act::KeepTavern=>self.keep_tavern(id)?,
            Act::LeaveTavern=>self.leave_tavern(id)?,
            Act::TavernCredit {patrons}=>self.tavern_credit(id,patrons)?,
            Act::RunTab {amount}=>self.run_tab(id,amount)?,
            Act::TavernGuild {guild}=>self.tavern_guild(id,guild)?,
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
        if !(kind==ItemKind::Weapon||(kind==ItemKind::Armor&&matches!(service,NpcService::Repair)&&self.content.items[instance.kind.index()].durability>0)){return Err(Failure::InvalidParams);}match service {NpcService::Repair=>{let fee=u32::from(self.content.tuning.npc_repair_fee);self.pay_sink(id,fee, crate::ledger::MoneySink::Repair)?;self.ledger.service(crate::ledger::Service::Repair,u64::from(fee));self.mend_item(item,None);self.record(Receipt::Repair {owner:id,piece:item,service:crate::world::MENDED_AT_A_SHOP},location);},NpcService::Upgrade {plus}=>self.temper_at_shop(id,item,plus)?}}
        }
        Ok(())
    }
    pub(crate) fn valid_assertion_value(&self,kind:a2_content::FactType,value:i32)->bool {
        use a2_content::FactType;
        let index=usize::try_from(value).ok();
        match kind {
            FactType::Group=>index.is_some_and(|index|index<self.groups.len()),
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
            FactType::Trap=>index.is_some_and(|i|i<self.content.traps.len()),
            FactType::Room=>index.is_some_and(|i|i<self.content.hidden_rooms.len()),
            FactType::Deed=>index.is_some_and(|i|i<self.content.deeds.len()),
            FactType::Dwelling=>index.is_some_and(|i|i<self.content.dwellings.len()),
            FactType::Moment=>index.is_some_and(|i|i<self.content.moments.len()),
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
            // An offer that asked the actor to hold an impression of someone in its cast was made because they hold it.
            let held:Vec<a2_protocol::Reason>=self.content.runtime.storylet(id).roles.iter().zip(actors.iter().skip(1)).flat_map(|(role,about)|role.impressions.iter().map(|impression|a2_protocol::Reason {reference:a2_protocol::ReasonRef::Impression {impression:*impression,about:*about},weight:1000})).collect();
            // The chronicle is the record of who used which offer; nothing else keeps one.
            let location=self.players[actor.index()].body.location;
            let receipt={let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::StoryletOffer {offerer:receipt_actors.next().expect("receipt requires offerer"),cast:receipt_actors.by_ref().collect(),storylet:id};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt};
            if held.is_empty() {self.record(receipt,location);} else {self.record_holding(receipt,location,actor,held);}
        }
    }
    pub(crate) fn consume(&mut self,id:PlayerId,kind:ItemKindId,qty:u16,loss:Option<crate::ledger::Loss>)->Result<(),Failure>{let p=&mut self.players[id.index()];let count=p.inventory.get_mut(&kind).ok_or(Failure::MissingItems)?;if *count<qty{return Err(Failure::MissingItems);}*count-=qty;if *count==0 {
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.players[id.index()].inventory.remove(&kind);}self.tuning_good_removed(id,crate::tuning_trace::TraceGood::Items(kind),qty,loss);if let Some(loss)=loss {self.ledger.item_loss(kind,loss,u64::from(qty));}Ok(())}
    fn complete_debit_capture(&mut self,id:PlayerId,purse:u32,before:u64) {
        let accounted=self.wallet_debits[id.index()].checked_sub(before).expect("resolver debits never decrease");
        let debit=u64::from(purse.saturating_sub(self.players[id.index()].wallet));
        self.wallet_debits[id.index()]=self.wallet_debits[id.index()].checked_add(debit.saturating_sub(accounted)).expect("resolver debit counter exhausted");
    }
    pub(crate) fn pay_sink(&mut self,id:PlayerId,col:u32,sink:crate::ledger::MoneySink)->Result<(),Failure>{if self.players[id.index()].wallet<col{return Err(Failure::InsufficientCol);}self.players[id.index()].wallet-=col;self.wallet_debits[id.index()]=self.wallet_debits[id.index()].checked_add(u64::from(col)).expect("resolver debit counter exhausted");self.money_sinks+=u64::from(col);self.ledger.money_sink(sink,u64::from(col));Ok(())}
    pub(crate) fn group_leader(&self,id:PlayerId)->Option<PlayerId>{if let Some(raid)=self.players[id.index()].raid && self.raids[raid.index()].active{return Some(self.raids[raid.index()].leader);}self.players[id.index()].party.and_then(|party|(self.parties[party.index()].active&&!self.parties[party.index()].suspended).then_some(self.parties[party.index()].leader))}
    pub(crate) fn group_members(&self,id:PlayerId)->Vec<PlayerId>{if let Some(raid)=self.players[id.index()].raid && self.raids[raid.index()].active{return self.raids[raid.index()].members.iter().copied().filter(|p|self.players[p.index()].is_alive()).collect();}
        if let Some(party)=self.players[id.index()].party && self.parties[party.index()].active&&!self.parties[party.index()].suspended{return self.parties[party.index()].members.iter().copied().filter(|p|self.players[p.index()].is_alive()).collect();}vec![id]}
    fn start_action(&mut self,id:PlayerId,action:Action)->Result<(),Failure>{
        if self.encounter_for(id).is_some() {return Err(Failure::NotAllowedHere);}
        if !self.group_activity_authorized(id,&action) {return Err(Failure::NotAllowedHere);}
        if self.live_encounters&&matches!(action,Action::Hunt {..}|Action::Travel {..}|Action::Explore|Action::FightBoss)&&self.group_members(id).iter().any(|member|self.encounter_for(*member).is_some()||self.players[member.index()].activity.is_some()) {return Err(Failure::NotAllowedHere);}
        if let Action::Relationship {commitment}=action {return self.start_romantic(id,commitment);}
        if self.players[id.index()].romance.episode.is_some()&&!matches!(action,Action::Wait {..}) {return Err(Failure::NotAllowedHere);}
        let p=&self.players[id.index()];let location=p.body.location;let safe=self.content.locations[location.index()].safe;
        let mut members=self.picnic_members(id,&action);
        if matches!(&action,Action::HangOut {..}) {members.retain(|member|self.players[member.index()].body.location==location);}
        if let Action::Travel {to}=&action && (to.index()>=self.content.locations.len()||self.content.is_retired(*to)) {return Err(Failure::UnknownRoute);}
        if matches!(action,Action::Travel {to} if self.content.locations[to.index()].kind==a2_content::LocationKind::Town)&&self.group_members(id).iter().any(|member|self.criminal_mark(*member)!=Mark::Clear) {return Err(Failure::NotAllowedHere);}
        if self.criminal_mark(id)!=Mark::Clear {
            if self.content.locations[location.index()].kind==a2_content::LocationKind::Town&&matches!(action,Action::Rest {..}|Action::RestToHeal {..}|Action::HangOut {..}|Action::Relax {..}|Action::Treat {care:Care::Town,..}) {return Err(Failure::NotAllowedHere);}
            if let Action::Treat {care:Care::Medic {medic},..}=action&& !self.group_members(id).contains(&medic)&&!p.group.is_some_and(|group|self.players.get(medic.index()).is_some_and(|other|other.group==Some(group))) {return Err(Failure::NotAllowedHere);}
        }
        let collapsed=p.nerve.course.collapse_until>self.time.day();
        if collapsed&&!matches!(action,Action::Rest {..}|Action::RestToHeal {..}|Action::Wait {..}) {return Err(Failure::NotAllowedHere);}
        if self.nerve_level(id)>=4&&matches!(action,Action::FightBoss) {return Err(Failure::NotAllowedHere);}
        if matches!(action,Action::Travel {to} if self.depth_of(to)>0)&&self.nerve_mark(id,a2_content::NerveEffect::NeverDungeon) {return Err(Failure::NotAllowedHere);}
        if safe&&self.withdrawn(p)&&p.nerve.course.wandering_until<=self.time.day()&&matches!(action,Action::Travel {to} if self.content.locations.get(to.index()).is_some_and(|place|!place.safe)) {return Err(Failure::NotAllowedHere);}
        // A bedridden person cannot obey the urge to leave town until they can walk again.
        if !collapsed&&p.nerve.course.wandering_until>self.time.day() {if safe&&!matches!(action,Action::Travel {to} if self.content.locations.get(to.index()).is_some_and(|place|!place.safe))||!safe&&matches!(action,Action::Travel {to} if self.content.locations.get(to.index()).is_some_and(|place|place.safe)) {return Err(Failure::NotAllowedHere);}}
        let duration=match &action {
            Action::Relationship {..}=>unreachable!("shared episode resolved separately"),
            Action::CareForSpouse=>{self.can_care_spouse(id)?;u32::from(self.content.relationships.care_minutes)},
            Action::Picnic {moment,food,grade,with}=>self.start_picnic(id,*moment,*food,*grade,*with)?,
            Action::Confide {to}=>{self.can_confide(id,*to)?;u32::from(self.content.social_minutes(VerbName::Confide))},
            Action::KeepWake {dead}=>{self.can_keep_wake(id,*dead)?;u32::from(self.content.social_minutes(VerbName::KeepWake))},
            Action::Travel {to}=>{let edge=self.edge_between(location,*to).ok_or(Failure::UnknownRoute)?;if edge.hidden&&!self.knows_route(id,location,*to){return Err(Failure::UnknownRoute);}
                // A way that has not opened is not walked, whoever believes it has.
                if !self.edge_open(edge){return Err(Failure::RouteBarred);}u32::from(edge.minutes)},
            Action::Rest {hours}=>{if !safe&&self.depth_of(location)==0{return Err(Failure::NotAllowedHere);}
        if *hours==0||*hours>6{return Err(Failure::InvalidParams);}u32::from(*hours)*60},
            Action::Hunt {hours}=>{if safe||self.content.locations[location.index()].encounter_table.is_none(){return Err(Failure::NotAllowedHere);}
        if *hours==0||*hours>6{return Err(Failure::InvalidParams);}u32::from(*hours)*60},
            Action::Explore=>{let kind=self.content.locations[location.index()].kind;if safe||!matches!(kind,a2_content::LocationKind::Field|a2_content::LocationKind::Labyrinth){return Err(Failure::NotAllowedHere);}u32::from(self.content.tuning.exploration_minutes(kind))},
            Action::HangOut {slot}=>{let (_,end)=self.content.locations[location.index()].tavern_sessions.get(usize::from(*slot)).ok_or(Failure::NotAllowedHere)?;
                // A guild's house turns away whoever belongs to a guild that feuds with it.
                if self.tavern_at(location).is_some_and(|tavern|self.barred_from(tavern,id)) {return Err(Failure::NotAllowedHere);}
                let now=self.time.minute_of_day();let end=u32::from(*end);if now>end{return Err(Failure::InvalidParams);}end-now},
            Action::Repair {item}=>{if !safe{return Err(Failure::NotAllowedHere);}
        if !self.has_skill(id,SkillName::Smithing){return Err(Failure::MissingSkill);}
        if !self.items.get(item.index()).is_some_and(|i|i.owner==ItemOwner::Player(id)&&matches!(self.content.items[i.kind.index()].kind,ItemKind::Weapon|ItemKind::Armor)&&self.content.items[i.kind.index()].durability>0){return Err(Failure::MissingItems);}u32::from(self.content.tuning.repair_minutes)},
            Action::WriteGuide {facts}=>{if !safe{return Err(Failure::NotAllowedHere);}
        if facts.is_empty()||facts.len()>16{return Err(Failure::InvalidParams);}
        if p.unique_items.len()>=16{return Err(Failure::InvalidParams);}let page=self.content.items.iter().find(|i|i.kind==ItemKind::Page).ok_or(Failure::MissingItems)?.id;if p.inventory.get(&page).copied().unwrap_or(0)==0{return Err(Failure::MissingItems);}for fact in facts {if self.knowledge_of(id,&FactKey::from(fact)).is_none(){return Err(Failure::InvalidParams);}}u32::from(self.content.tuning.write_guide_minutes)},
            Action::CopyGuide {item}=>{if !safe{return Err(Failure::NotAllowedHere);}
        if p.unique_items.len()>=16{return Err(Failure::InvalidParams);}
        if !self.items.get(item.index()).is_some_and(|i|i.owner==ItemOwner::Player(id)&&matches!(self.content.items[i.kind.index()].kind,ItemKind::Guide|ItemKind::Book)){return Err(Failure::MissingItems);}
        if !self.may_copy(self.items[item.index()].kind){return Err(Failure::NotAllowedHere);}let page=self.content.items.iter().find(|i|i.kind==ItemKind::Page).ok_or(Failure::MissingItems)?.id;if p.inventory.get(&page).copied().unwrap_or(0)==0{return Err(Failure::MissingItems);}u32::from(self.content.tuning.copy_guide_minutes)},
            Action::FightBoss=>{let boss=self.content.bosses.iter().find(|b|b.location==location&&!self.content.is_retired(b.id)).ok_or(Failure::NotAllowedHere)?;
                // What has fallen is not fought again, and being refused is how anyone standing here learns it.
                if self.bosses[boss.id.index()].fallen.is_some(){let fallen=boss.id;self.learn_fallen(id,fallen);return Err(Failure::BossFallen);}
                if self.bosses[boss.id.index()].engaged_by.is_some(){return Err(Failure::BossEngaged);}let verb=self.content.runtime.verb(VerbName::FightBoss).map(|kind|&self.content.verbs[kind.index()]).expect("fight-boss requires an authored verb definition");u32::from(verb.max_minutes.min(self.content.tuning.max_episode_minutes))},
            Action::Wait {minutes}=>{if *minutes==0{return Err(Failure::InvalidParams);}u32::from(*minutes).min(u32::from(self.content.tuning.max_episode_minutes))},
            Action::Treat {patient,care}=>self.start_treat(id,*patient,*care)?,
            Action::Forage {hours}=>self.start_forage(id,*hours)?,
            Action::RestToHeal {hours}=>{if !safe{return Err(Failure::NotAllowedHere);}
        if *hours==0||*hours>6{return Err(Failure::InvalidParams);}u32::from(*hours)*60},
            // A move in a fight is answered where the fight is waiting, never begun as an episode.
            Action::BattleMove {..}=>return Err(Failure::NotAllowedHere),
            Action::Make {recipe,item,patient,commission}=>self.start_make(id,*recipe,*item,*patient,*commission)?,
            Action::Fish {water,hours}=>self.start_fish(id,*water,*hours)?,
            Action::Stalk {hours}=>self.start_stalk(id,*hours)?,
            Action::Relax {pastime,hours}=>self.start_relax(id,*pastime,*hours)?,
            Action::Garden {plot,work}=>self.start_garden(id,*plot,*work)?,
            Action::KeepCounter {hours}=>self.start_keep_counter(id,*hours)?,
        };
        let fee=match &action {Action::Travel {to} if duration==0=>self.content.hub_travel_fee(location,*to),_=>None};
        if duration==0&&fee.is_none() {return Err(Failure::InvalidParams);}
        let verb_name=match &action {Action::Travel {..}=>VerbName::Travel,Action::Rest {..}=>VerbName::Rest,Action::Hunt {..}=>VerbName::Hunt,Action::Explore=>VerbName::Explore,Action::HangOut {..}=>VerbName::HangOut,Action::Repair {..}=>VerbName::Repair,Action::WriteGuide {..}=>VerbName::WriteGuide,Action::CopyGuide {..}=>VerbName::CopyGuide,Action::FightBoss=>VerbName::FightBoss,Action::Wait {..}=>VerbName::Wait,Action::Treat {..}=>VerbName::Treat,Action::Forage {..}=>VerbName::Forage,Action::RestToHeal {..}=>VerbName::RestToHeal,Action::BattleMove {..}=>unreachable!("refused above"),Action::Make {..}=>VerbName::Make,Action::Fish {..}=>VerbName::Fish,Action::Confide {..}=>VerbName::Confide,Action::KeepWake {..}=>VerbName::KeepWake,Action::Relax {..}=>VerbName::Relax,Action::Relationship {..}=>VerbName::Relationship,Action::CareForSpouse=>VerbName::CareForSpouse,Action::Picnic {..}=>VerbName::Picnic,Action::Stalk {..}=>VerbName::Stalk,Action::Garden {..}=>VerbName::Garden,Action::KeepCounter {..}=>VerbName::KeepCounter};
        if let Some(verb)=self.content.runtime.verb(verb_name).map(|kind|&self.content.verbs[kind.index()]) && !matches!(action,Action::Treat {..}) && (duration<u32::from(verb.min_minutes)||duration>u32::from(verb.max_minutes)){return Err(Failure::InvalidParams);}
        // The verb's bounds are on the work; how long the work takes is the worker's own pace.
        let duration=if matches!(action,Action::Explore) {self.paced_minutes(id,SkillName::Searching,duration)}else{duration};
        let full_duration=duration;

        // A piece of work is one sitting however long its recipe is; everything else ends with the episode.
        let mut duration=if matches!(action,Action::Make {..}) {duration}else{duration.min(u32::from(self.content.tuning.max_episode_minutes))};
        // Honor the earliest leave-by time from each member's own known routes.
        // Travel already covers this edge; only the remaining route consumes deadline slack.
        let after_location=match &action {Action::Travel {to}=>*to,_=>location};
        for &member in &members {
            for cid in &self.players[member.index()].standing.commitments {
                let c=&self.standing.commitments.get(cid.index()).expect("commitment ID is valid");if c.phase!=CPhase::Open||c.window.start<=self.time{continue;}
                let Some(target)=c.location else{continue;};let Some(travel)=self.believed_travel(member,after_location,target) else{continue;};
                let leave=c.window.start.0.saturating_sub(travel);let slack=leave.saturating_sub(self.time.0);
                // Waiting may knowingly miss a promise; it must still advance elapsed time.
                if slack==0&&matches!(action,Action::Wait {..}){continue;}
                duration=duration.min(slack);
            }
        }
        if duration==0&&fee.is_none(){return Err(Failure::InvalidParams);}
        if duration<full_duration&&matches!(action,Action::Travel {..}|Action::Make {..}|Action::Repair {..}|Action::WriteGuide {..}|Action::CopyGuide {..}|Action::FightBoss|Action::Treat {..}|Action::Picnic {..}){return Err(Failure::InvalidParams);}
        // Every living member pays their own fare. Validate the whole group before
        // charging anyone so one short purse cannot leave a partially paid journey.
        if let Some(fee)=fee {
            let members=self.group_members(id);
            if members.iter().any(|member|self.players[member.index()].body.location!=location) {return Err(Failure::NotAtLocation);}
            if members.iter().any(|member|self.players[member.index()].wallet<fee) {return Err(Failure::InsufficientCol);}
        }
        if matches!(action,Action::Travel {..})&&self.violence_innate(id,a2_content::runtime::TraitName::Selfless) {
            let view=self.observe_view_minding(id,self.players[id.index()].mind.status());
            if view.here.players.iter().any(|seen|seen.hurt.bleeding||seen.hurt.infection>0) {
                let cause=self.cause_named("passed-by-trouble").expect("a selfless departure has an authored stress cause");
                self.strain_by(id,cause,i64::from(self.content.violence.passing_strain));
                if self.violence.pending.is_some() {return Ok(());}
            }
        }
        if let Some(fee)=fee {for member in self.group_members(id) {self.pay_sink(member,fee,crate::ledger::MoneySink::Service).expect("group fare validated");}}

        if safe&&matches!(action,Action::Rest{..}|Action::RestToHeal{..}) {let members=self.group_members(id);self.take_beds(&members)?;}
        if matches!(action,Action::FightBoss){
            let boss=self.content.bosses.iter().find(|b|b.location==location&&!self.content.is_retired(b.id)).expect("validated").id;
            // Recovery requires uninterrupted time alone. A prior attempt's reset
            // must not restore HP or release the room during this accepted episode.
            self.unschedule(|event|matches!(event,EventKind::BossReset {boss:pending} if *pending==boss));
            self.bosses[boss.index()].engaged_by=Some(id);self.bosses[boss.index()].attempts+=1;
        }
        let ends=SimTime(self.time.0.checked_add(duration).expect("episode time fits"));let episode=EpisodeId(self.next_episode);self.next_episode=self.next_episode.checked_add(1).expect("episodes exhausted");
        self.episode_started_for(episode,&members);
        // Whoever goes out, to bed or after game leaves the table: what they did not eat there is lost.
        if Self::leaves_the_table(&action) {for &member in &members {self.end_sitting(member);}}
        // Whoever travels goes from the counter they keep.
        if matches!(action,Action::Travel {..}) {self.counters_left(&members);}
        if let Action::Travel {to}=&action && self.content.locations[location.index()].safe && !self.content.locations[to.index()].safe {self.guild_provision_company(&members);for &member in &members {self.departed(member);self.departed_with_kit(member);self.departed_fed(member);}self.begin_expedition(id,&members,location);}
        // Anyone still counted out who stands in a safe place and is not leaving it is home.
        else if safe {for &member in &members {self.expedition_home(member);}}
        for member in &members {
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            if !crate::scene::movement_allowed(Some(&action)) {self.stop_scene_motion(*member,a2_base::SimInstant::from(self.time));}
            if let Some(prior)=self.players[member.index()].activity.clone() {self.episode_ended(*member,&prior,EpisodeEnd::Interrupted,None);}
            let p=&mut self.players[member.index()];p.wake_gen=p.wake_gen.checked_add(1).expect("wake generations exhausted");p.episode_damage=0;p.episode_remedies=0;p.making.taken.clear();p.activity=Some(Activity {id:episode,action:action.clone(),started:self.time,ends,attribution:Default::default(),expedition:p.expedition});}
        for &member in &members {self.activity_changed(member);}
        for &member in &members {self.realise_scene_activity(member);}
        for &member in &members {self.begin_shift(member,&action,duration);}
        if matches!(action,Action::Treat {care:a2_protocol::Care::Medic {..},..}) {self.medic_course_started(&members);}
        for &member in &members {self.tuning_episode_started(member);}
        self.begin_live_episode(id);
        let generation=self.players[id.index()].wake_gen;if let Action::HangOut {slot}=action {let exists=self.queue.range((ends,0)..=(ends,u64::MAX)).any(|(_,event)|matches!(event,EventKind::TavernSession {location:l,slot:s} if *l==location&&*s==slot));if !exists{self.schedule(ends,EventKind::TavernSession {location,slot});}}else{self.schedule(ends,EventKind::Wake {player:id,generation});}
        Ok(())
    }
    /// Takes one choice in the fight that is waiting: an offered option, aimed only where the
    /// option allows. The episode the fight belongs to ends again from its start with it.
    pub(crate) fn battle_intent_for(&self,waiting:&PendingBattle,option:u32,instance:u32,target:Option<u16>,aim:Option<&str>)->Result<a2_battle::ActionIntent,Failure> {
        let request=self.battle_request(waiting);
        let offered=request.options.get(usize::try_from(option).map_err(|_|Failure::InvalidParams)?).ok_or(Failure::InvalidParams)?;
        if !offered.sources.iter().any(|source|source.instance==instance)||!request.target_groups[offered.target_group as usize].iter().any(|offered|offered.actor==target) {return Err(Failure::InvalidParams);}
        let legal=waiting.view.legal_intent(a2_battle::AbilityInstanceId(instance),target.map(a2_battle::ActorId)).ok_or(Failure::InvalidParams)?;
        let aim=match aim {
            None=>None,
            Some(name)=>{
                let tag=self.battle.tag(name).ok_or(Failure::InvalidParams)?;
                if !self.battle_aims(&waiting.view,legal).contains(&tag) {return Err(Failure::InvalidParams);}
                Some(tag)
            }
        };
        let targets=legal.target.map_or(a2_battle::TargetSpec::SelfOnly,|target|{
            let body=waiting.view.other(target).map(|seen|&self.battle.bodies[self.battle.species[seen.species.index()].body.index()]);
            let part=waiting.view.part_choices(legal.instance,target).iter().copied().find(|part|body.is_some_and(|body|aim==Some(body.parts[part.index()].name_tag)));
            part.map_or_else(||a2_battle::TargetSpec::Actors(vec![target]),|part|a2_battle::TargetSpec::Part {actor:target,part})
        });
        Ok(a2_battle::ActionIntent {instance:legal.instance,generation:legal.generation,ability:legal.ability,targets,aim,stance:None})
    }
    pub(crate) fn battle_move(&mut self,option:u32,instance:u32,target:Option<u16>,aim:Option<&str>)->Result<(),Failure> {
        let waiting=self.pending_battle.as_ref().expect("checked by the caller");
        let intent=self.battle_intent_for(waiting,option,instance,target,aim)?;
        let input=BattleInput {episode:waiting.episode,index:waiting.index,actor:waiting.actor,intent};
        self.battle_inputs.push(input);self.pending_battle=None;
        if self.violence.pending.is_some() {self.resume_player_violence();}
        Ok(())
    }
    /// The kinds of part an offered blow may be aimed at: those its target's body has, when the technique can be aimed at all.
    pub(crate) fn battle_aims(&self,view:&a2_battle::CombatView,legal:a2_battle::LegalIntent)->Vec<a2_battle::TagId> {
        let pack=&self.battle;
        if !pack.abilities[legal.ability.index()].aimable {return Vec::new();}
        let Some(target)=legal.target.and_then(|target|view.other(target)) else {return Vec::new();};
        let body=&pack.bodies[pack.species[target.species.index()].body.index()];
        let mut tags:Vec<_>=view.part_choices(legal.instance,target.id).iter().flat_map(|part|body.parts[part.index()].tags.iter().copied()).collect();tags.sort();tags.dedup();tags
    }
    /// Sleep restores fatigue and vitality according to the time spent and the bed.
    fn rest(&mut self,members:&[PlayerId],minutes:u32) {
        for &member in members {
            if self.encounter_for(member).is_some() {continue;}
            if !self.players[member.index()].is_alive() {continue;}
            let before=self.players[member.index()].body.hp;
            let minutes=minutes.checked_sub(self.blocked_rest_minutes(member,minutes)).expect("blocked rest is within the episode");
            let bed=self.bed_rest(member);
            let (rest,recovery)=(mul_div(self.rate(member,Stat::RestRate),bed,1000),mul_div(self.rate(member,Stat::HpRecovery),bed,1000));
            let p=&mut self.players[member.index()];
            let recovered=mul_div(i64::from(minutes)*i64::from(self.content.tuning.rest_fatigue_per_hour),rest,60_000);
            p.body.fatigue=u16::try_from((i64::from(p.body.fatigue)-recovered).max(0)).expect("fatigue fits");
            let work=i64::from(p.body.hp_max)*i64::from(minutes);
            let divisor=i64::from(self.content.tuning.rest_full_hp_minutes)*1000;
            assert!(divisor>0,"rest healing divisor must be positive");
            // Recovery is capped by maximum HP only after this exact rounded amount.
            let heal=mul_div_wide(work,recovery,divisor);
            p.body.hp=u32::try_from((i64::from(p.body.hp)+heal).min(i64::from(p.body.hp_max))).expect("hp fits");
            self.awaken_after_vitality_recovery(member,before);
        }
    }
    /// Combat interrupts unfinished atomic work. Rest earned before admission is
    /// applied once; the old completion cannot later heal or produce an output.
    pub(crate) fn interrupt_activity_for_live_combat(&mut self,id:PlayerId) {
        let Some(activity)=self.players[id.index()].activity.clone() else {return;};
        let elapsed=self.time.0.checked_sub(activity.started.0).expect("activity precedes encounter admission");
        if matches!(activity.action,Action::Rest {..}|Action::RestToHeal {..}) {
            self.rest(&[id],elapsed);self.slept(&[id],elapsed);
            if matches!(activity.action,Action::RestToHeal {..}) {self.convalesce(id,elapsed);}
        }
        self.current_episode_ended(id,EpisodeEnd::Interrupted);
        self.players[id.index()].activity=None;self.activity_changed(id);
        self.players[id.index()].wake_gen=self.players[id.index()].wake_gen.checked_add(1).expect("wake generation fits");
        self.decision_queue.retain(|player|*player!=id);
        self.tuning_activity_state(id);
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
        for injury in &mut player.fighting.injuries {
            // A bone nobody has set does not knit faster for lying still.
            if injury.untended(pack) {continue;}
            if let Some(mends)=injury.mends {injury.mends=Some(SimTime(mends.0.saturating_sub(gained).max(now.0)));helped+=1;}
        }
        player.fighting.injuries.retain(|injury|injury.infected||injury.mends.is_none_or(|mends|mends>now));
        self.ease_nerve_from(id,eased,self.cause_named("rest"));
        helped
    }
    fn believed_travel(&self,id:PlayerId,from:LocationId,to:LocationId)->Option<u32> {
        if from==to{return Some(0);}
        let mut view=self.observe_view_minding(id,self.players[id.index()].mind.status());
        if from!=view.me.location {view.me.location=from;view.here.to_mut().routes.clear();}
        crate::agent::travel_minutes_view(&view,&self.content,to)
    }
    pub(crate) fn has_skill(&self,id:PlayerId,name:SkillName)->bool {self.content.runtime.skill(name).map(|kind|&self.content.skills[kind.index()]).is_some_and(|s|self.players[id.index()].slots.contains(&Some(s.id)))}
    pub(crate) fn skill(&self,id:PlayerId,name:SkillName)->u16 {self.content.runtime.skill(name).map(|kind|&self.content.skills[kind.index()]).and_then(|s|self.players[id.index()].proficiency.get(&s.id)).map_or(0,|p|p.get())}
    pub(crate) fn grow_skill(&mut self,id:PlayerId,name:SkillName,gain:u16,source:SkillLearningSource,practice_minutes:Option<u32>){if let Some(skill)=self.content.runtime.skill(name) {self.grow_skill_id(id,skill,gain,source,practice_minutes);}}
    /// Practice at a slotted skill: the gain, by how fast this person learns it, of what is left to learn.
    /// A part of a point counts as a point: rounded down, the small gains of someone practising
    /// on what is beneath them came to nothing however long they kept at it.
    pub(crate) fn grow_skill_id(&mut self,id:PlayerId,skill:SkillId,gain:u16,source:SkillLearningSource,practice_minutes:Option<u32>){self.grow_skill_capped(id,skill,gain,source,practice_minutes,1000);}
    pub(crate) fn grow_skill_capped(&mut self,id:PlayerId,skill:SkillId,gain:u16,source:SkillLearningSource,practice_minutes:Option<u32>,ceiling:u16){
        if !self.players[id.index()].slots.contains(&Some(skill)) {return;}
        let learns=self.rate(id,Stat::ProficiencyGain(skill));
        let prof=self.players[id.index()].proficiency.entry(skill).or_insert(Permille::ZERO);let before=prof.get();
        let room=1000-i64::from(before);let addition=a2_base::fixed::ceil_div(i64::from(gain)*learns.max(0)*room,1_000_000).min(room);
        *prof=Permille::new((i32::from(before)+i32::try_from(addition).expect("gain fits")).min(i32::from(ceiling)));let after=prof.get();
        if self.tuning_trace.is_some() {self.tuning_event(TuningEvent::SkillGain {time:self.time,player:id,skill,before,after,source,practice_minutes});}
    }
    pub(crate) fn complete_episode(&mut self,id:PlayerId) {
        if self.defer_live_episode_completion(id) {return;}
        let Some(activity)=self.players[id.index()].activity.clone()else{return;};
        if self.company_work.is_some()&&match &activity.action {
            Action::Relationship {..}|Action::CareForSpouse=>true,
            Action::Treat {patient,care}=>self.is_outsider(*patient)||matches!(care,Care::Medic {medic} if self.is_outsider(*medic)),
            Action::Confide {to}=>self.is_outsider(*to),
            _=>false,
        } {self.defer_effect(crate::company_effects::Effect::CompleteEpisode {person:id});return;}
        if let Some(episode)=self.live_episodes.iter().find(|episode|episode.activity.id==activity.id&&episode.finished_work.is_some()).cloned() {return self.finish_episode(id,activity,episode.finished_work.expect("completed work recorded"),episode.wins,episode.before);}
        if let Action::Relationship {commitment}=activity.action {self.complete_romantic(commitment);return;}
        let members:Vec<_>=self.picnic_members(id,&activity.action).into_iter().filter(|member|self.players[member.index()].activity.as_ref().is_some_and(|held|held.id==activity.id)).collect();let minutes=self.live_work_minutes(activity.id).unwrap_or(self.time.0-activity.started.0);
        let before:Vec<_>=self.live_episodes.iter().find(|episode|episode.activity.id==activity.id).map_or_else(||members.iter().map(|&id|{let p=&self.players[id.index()];EpisodeBefore {id,event_start:u32::try_from(self.chronicle.len()).expect("chronicle fits"),col:p.wallet,xp:p.body.xp,level:p.body.level,inventory:p.inventory.iter().map(|(&kind,&qty)|(kind,qty)).collect(),beliefs:p.beliefs.iter().map(|b|(b.key,b.value)).collect()}}).collect(),|episode|episode.before.clone());
        let mut wins=0u16;let location=self.players[id.index()].body.location;
        self.nerve_party_choice(id,&activity.action);
        match activity.action.clone(){
            Action::Travel {to}=>{let edge=self.edge_between(location,to).expect("travel route validated").clone();if edge.encounter_rate>0{let encounter=self.encounters(id,to,minutes,edge.encounter_rate,activity.id);wins=encounter.wins;if encounter.retreated {if self.content.runtime.floor_of(to)>self.content.runtime.floor_of(location) {for member in &members {self.tallies.note(crate::instrumentation::Stage::AscentArrival,None,Err(if self.players[member.index()].is_alive() {crate::instrumentation::Reason::Fled}else{crate::instrumentation::Reason::Dead}));}}for &member in &members{self.guild_travel_fatigue(member,minutes,&members);}self.record_with_decision(Receipt::Travel {travelers:members.iter().copied().collect(),minutes:i32::try_from(minutes).expect("duration fits")},location,id);
                // Driven back before they were out of a safe place: that is the whole of the outing.
                if self.content.locations[location.index()].safe {for &member in &members {self.expedition_home(member);}}
                return self.finish_episode(id,activity,minutes,wins,before);}}
                let mut first_steps=false;for &member in &members {if !self.players[member.index()].is_alive(){continue;}self.place_player(member,to);self.end_sitting(member);self.players[member.index()].larder.countryside.pending_treat=None;if !self.players[member.index()].map.been(to){first_steps=true;}self.guild_travel_fatigue(member,minutes,&members);self.chart_way(member,&edge);self.discover(member,to);self.observe_facts(member);self.settle_commitments(member);if self.content.locations[to.index()].safe&&!self.content.locations[location.index()].safe {self.returned(member,location);}}let arrived=self.record_with_decision(Receipt::TravelArrived {travelers:members.iter().copied().collect(),minutes:i32::try_from(minutes).expect("duration fits")},to,id);if self.content.runtime.floor_of(to)>self.content.runtime.floor_of(location) {for member in &members {self.tallies.note(crate::instrumentation::Stage::AscentArrival,None,if self.players[member.index()].is_alive() {Ok(())}else{Err(crate::instrumentation::Reason::Dead)});}}
                if let Some(raid)=self.players[id.index()].raid&&self.raids[raid.index()].active&&self.content.bosses[self.raids[raid.index()].boss.index()].location==to {self.tallies.note(crate::instrumentation::Stage::BossRoom,Some(self.raids[raid.index()].boss),Ok(()));}
                self.arrive(&members,to);
                self.expedition_arrived(&members,to);
                // Coming to a wild place one of them had never stood in is told as that.
                if first_steps&&!self.content.locations[to.index()].safe {for outing in self.outings_of(&members) {self.expedition_first_steps(outing,arrived);}}
                // What the place has waiting for whoever walks in: its traps, and what chance brings.
                if !self.content.locations[to.index()].safe {self.walk_into(&members,to,activity.id);}
                if self.content.locations[to.index()].safe {for &member in &members {self.expedition_home(member);if self.players[member.index()].is_alive() {self.read_raid_board(member);}}}},
            Action::Relationship {..}=>unreachable!("shared episode completed separately"),
            Action::CareForSpouse=>{let result=self.care_spouse(id);self.note_completion(&result);if let Err(failure)=result {self.players[id.index()].failures.push(failure);}},
            Action::Picnic {moment,food,grade,with}=>{let result=self.complete_picnic(id,moment,food,grade,with);self.note_completion(&result);if let Err(failure)=result {self.players[id.index()].failures.push(failure);}},
            Action::Confide {to}=>{let result=self.complete_confide(id,to);self.note_completion(&result);if let Err(failure)=result {self.players[id.index()].failures.push(failure);}},
            Action::KeepWake {dead}=>{let result=self.complete_wake(id,dead);self.note_completion(&result);if let Err(failure)=result {self.players[id.index()].failures.push(failure);}},
            Action::Rest {..}=>{if self.depth_of(location)>0 {self.camp_nerve(&members,location,minutes);} else {self.rest(&members,minutes);}self.slept(&members,minutes);self.record_with_decision(Receipt::Rest {resters:members.iter().copied().collect(),minutes:i32::try_from(minutes).expect("duration fits")},location,id);},
            Action::Hunt {..}=>{
                // Encounters can dissolve a raid and restore its suspended parties.
                // Its hunters still belong to the raid episode, not the retained party.
                let hunted_in_raid=self.players[id.index()].raid.is_some_and(|raid|self.raids[raid.index()].active);
                let encounter=self.encounters(id,location,minutes,self.content.locations[location.index()].encounters_per_hour,activity.id);wins=encounter.wins;
                let hunting_party=self.players[id.index()].party.filter(|party|!hunted_in_raid&&self.parties[party.index()].active&&!self.parties[party.index()].suspended);
                if let Some(party)=hunting_party {self.parties[party.index()].hunts+=1;self.record_with_decision(Receipt::PartyHunt {members:members.iter().copied().collect(),wins:i32::from(wins)},location,id);}
                for &member in &members {if self.players[member.index()].is_alive(){self.fatigue(member,minutes,self.content.tuning.hunt_fatigue);self.grow_searching_for_episode(member,minutes,encounter.danger_share,SkillLearningSource::HuntingSearch);self.observe_facts(member);}}
                if hunting_party.is_none() {self.record_with_decision(Receipt::HuntEpisode {hunters:members.iter().copied().collect(),wins:i32::from(wins)},location,id);}},
            Action::Explore=>{let encounter=self.encounters(id,location,minutes,self.content.locations[location.index()].encounters_per_hour,activity.id);wins=encounter.wins;for &member in &members {if !self.players[member.index()].is_alive(){continue;}self.fatigue(member,minutes,self.content.tuning.explore_fatigue);if !encounter.retreated {if !self.players[member.index()].explored_locations.contains(&location){self.players[member.index()].explored_locations.push(location);self.players[member.index()].explored_locations.sort();}self.explore(member,activity.id);self.life_explore(member,location,activity.id);}
                // Searching a place is what teaches searching, whatever was met there: all of the time counts. Driven off, only what the fight taught does.
                self.grow_searching_for_episode(member,minutes,if encounter.retreated {encounter.danger_share}else{1000},SkillLearningSource::Exploration);self.observe_facts(member);}
                // A place searched without being driven off gives up its traps and its hidden rooms to those with the eye for them.
                if !encounter.retreated {self.search_dungeon(&members,location,activity.id);}
                self.record_with_decision(Receipt::Explore {explorers:members.iter().copied().collect()},location,id);},
            Action::Repair {item}=>{if self.items[item.index()].owner!=ItemOwner::Player(id){self.note_completion(&Err(Failure::MissingItems));self.players[id.index()].failures.push(Failure::MissingItems);}else{self.note_completion(&Ok(()));self.mend_item(item,Some(id));let craft=self.content.runtime.skill(SkillName::Smithing).expect("repair needs smithing");let tier=self.content.items[self.items[item.index()].kind.index()].rarity;self.grow_craft(id,craft,tier,self.content.tuning.smithing_skill_gain,SkillLearningSource::Repair,Some(minutes));self.record(Receipt::Repair {owner:id,piece:item,service:crate::world::MENDED_BY_HAND},location);}},
            Action::Treat {patient,care}=>{let result=self.complete_treat(id,patient,care);self.tallies.note(crate::instrumentation::Stage::TreatmentCompleted,None,result.as_ref().map(|_|()).map_err(crate::instrumentation::Reason::from));self.note_completion(&result);if let Err(failure)=result{self.players[id.index()].failures.push(failure);}},
            Action::Forage {..}=>{wins=self.complete_forage(id,minutes,activity.id,&members);},
            Action::Stalk {..}=>{wins=self.complete_stalk(id,minutes,activity.id,&members);},
            Action::RestToHeal {..}=>{
                self.rest(&members,minutes);self.slept(&members,minutes);
                for &member in &members {let eased=self.convalesce(member,minutes);self.record(Receipt::Convalesced {patient:member,stress_eased:i32::from(eased)},location);}
            },
            Action::WriteGuide {facts}=>{
                let result=self.complete_write_guide(id,&facts);self.note_completion(&result);if let Err(failure)=result{self.players[id.index()].failures.push(failure);}
            },
            Action::CopyGuide {item}=>{
                let result=self.complete_copy_guide(id,item);self.note_completion(&result);if let Err(failure)=result{self.players[id.index()].failures.push(failure);}
            },
            Action::HangOut {slot}=>self.gossip(location,slot),
            Action::FightBoss=>if self.live_episode_outcome(activity.id).is_none() {self.attempt_boss(id,activity.id);},
            Action::Wait {..}=>{},
            Action::BattleMove {..}=>unreachable!("a move in a fight is never an episode"),
            Action::Make {recipe,item,patient,commission}=>{let result=self.complete_make(id,recipe,item,patient,commission);if result.is_ok() {self.tuning_recipe_used(id,recipe);}self.tallies.note(crate::instrumentation::Stage::MakingOutput,None,result.as_ref().map(|_|()).map_err(crate::instrumentation::Reason::from));self.note_completion(&result);if let Err(failure)=result{self.players[id.index()].failures.push(failure);}},
            Action::Fish {water,..}=>{let result=self.complete_fish(id,water,minutes);self.note_completion(&result);if let Err(failure)=result{self.players[id.index()].failures.push(failure);}},
            Action::Relax {pastime,..}=>{let result=self.complete_relax(id,pastime,minutes);self.note_completion(&result);if let Err(failure)=result{self.players[id.index()].failures.push(failure);}},
            Action::Garden {plot,work}=>{let result=self.complete_garden(id,plot,work,minutes);self.note_completion(&result);if let Err(failure)=result{self.players[id.index()].failures.push(failure);}},
            Action::KeepCounter {..}=>{let planned=activity.ends.0-activity.started.0;self.end_shift(id,planned);self.fatigue(id,minutes,self.content.runtime.verb(VerbName::KeepCounter).map_or(0,|verb|self.content.verbs[verb.index()].fatigue_per_hour));},
        }
        self.complete_whimsy(&members,&activity.action,activity.id);
        if self.depth_of(location)>0&&!matches!(activity.action,Action::Rest {..}) {self.dungeon_nerve(&members,location,minutes);}
        if self.content.locations[location.index()].safe&&!matches!(activity.action,Action::Travel {..}) {
            for &member in &members {if self.players[member.index()].is_alive(){self.read_raid_board(member);}}
        }
        self.finish_episode(id,activity,minutes,wins,before);
    }
    fn note_completion(&mut self,result:&Result<(),Failure>) {self.tallies.note(crate::instrumentation::Stage::ResolverCompletion,None,result.as_ref().map(|_|()).map_err(crate::instrumentation::Reason::from));}
    fn complete_write_guide(&mut self,id:PlayerId,facts:&[FactRef])->Result<(),Failure> {
        if self.players[id.index()].unique_items.len()>=16{return Err(Failure::InvalidParams);}
        let selected:Result<Vec<_>,_>=facts.iter().map(|fact|self.knowledge_of(id,&FactKey::from(fact)).ok_or(Failure::InvalidParams)).collect();
        // A page holds what its author believes, not the occasion on which they came to believe it.
        let mut selected=selected?;for belief in &mut selected {belief.learned_event=None;}
        let page=self.content.items.iter().find(|i|i.kind==ItemKind::Page).expect("page definition").id;let guide=self.content.items.iter().find(|i|i.kind==ItemKind::Guide).expect("guide definition").id;
        self.consume(id,page,1, Some(crate::ledger::Loss::Recipe))?;let item=self.create_item(guide,id, crate::ledger::Source::Made);self.items[item.index()].facts=selected;self.items[item.index()].author=Some(id);
        self.record(Receipt::GuideWritten {author:id,guide:item},self.players[id.index()].body.location);Ok(())
    }
    fn complete_copy_guide(&mut self,id:PlayerId,item:ItemId)->Result<(),Failure> {
        if self.players[id.index()].unique_items.len()>=16{return Err(Failure::InvalidParams);}
        let original=self.items.get(item.index()).filter(|i|i.owner==ItemOwner::Player(id)&&matches!(self.content.items[i.kind.index()].kind,ItemKind::Guide|ItemKind::Book)).cloned().ok_or(Failure::MissingItems)?;
        let page=self.content.items.iter().find(|i|i.kind==ItemKind::Page).expect("page definition").id;self.consume(id,page,1, Some(crate::ledger::Loss::Recipe))?;
        let copy=self.create_item(original.kind,id, crate::ledger::Source::Made);self.items[copy.index()].facts=original.facts;self.items[copy.index()].author=original.author;self.items[copy.index()].maker=Some(id);
        let receipt=if self.content.items[original.kind.index()].kind==ItemKind::Book {Receipt::BookCopied {copyist:id,copy}} else {Receipt::GuideCopied {copyist:id,copy}};
        self.record(receipt,self.players[id.index()].body.location);Ok(())
    }
    fn finish_episode(&mut self,id:PlayerId,activity:Activity,minutes:u32,wins:u16,before:Vec<EpisodeBefore>) {
        if self.defer_live_episode_completion(id) {
            let continuation=self.live_episodes.iter_mut().find(|episode|episode.activity.id==activity.id).expect("interrupted activity continuation exists");
            continuation.finished_work=Some(minutes);return;
        }
        let before:Vec<_>=before.into_iter().filter(|prior|self.players[prior.id.index()].activity.as_ref().is_some_and(|held|held.id==activity.id)).collect();
        let reported_minutes=if self.live_episode_outcome(activity.id).is_some() {self.time.0-activity.started.0} else {minutes};
        self.live_episodes.retain(|episode|episode.activity.id!=activity.id);
        self.active_encounters.retain(|encounter|encounter.id.episode!=activity.id);
        let members:Vec<_>=before.iter().map(|p|p.id).collect();
        // Instant fares were charged before the activity began. Include that
        // payment in the outcome even though completion took no elapsed time.
        let fare=match activity.action {Action::Travel {..} if activity.ends==activity.started=>u32::from(self.content.tuning.gate_fee),_=>0};
        for prior in before {
            let member=prior.id;let p=&self.players[member.index()];
            let hp=mul_div(i64::from(p.body.hp),1000,i64::from(p.body.hp_max));
            if p.is_alive()&&p.episode_damage>0&&hp<i64::from(self.content.tuning.narrow_survival_hp_threshold) {self.own_shock(member,ChronicleName::NearDeath,i32::try_from(hp).expect("HP fraction fits"));self.apply_drift(member,DriftName::NarrowSurvival);self.strain(member,a2_content::stats::StressCauseName::NearDeath);}
            let p=&mut self.players[member.index()];crate::cognition_metrics::record_episode(&mut p.cognition,&activity,self.time,&p.mind,&self.content);let p=&self.players[member.index()];let total_before=self.content.tuning.total_xp(prior.level,prior.xp);let total_after=self.content.tuning.total_xp(p.body.level,p.body.xp);
            let loot=p.inventory.iter().filter_map(|(&kind,&quantity)|{let gain=quantity.saturating_sub(prior.inventory.binary_search_by_key(&kind,|(kind,_)|*kind).map_or(0,|index|prior.inventory[index].1));(gain>0).then_some(InventoryEntry {item:None,kind,qty:gain,plus:0,durability:0,grade:0})}).chain(p.making.taken.iter().map(|&(kind,qty)|InventoryEntry {item:None,kind,qty,plus:0,durability:0,grade:0})).collect();
            // Both sets are in key order, so one walk through each finds what is new or changed.
            let mut held=prior.beliefs.iter().peekable();
            let learned=p.beliefs.iter().filter(|b|{while held.next_if(|(key,_)|*key<b.key).is_some() {} held.peek().is_none_or(|&&(key,value)|(key,value)!=(b.key,b.value))}).map(|b|self.belief_status(b)).collect();
            let outcome=ActionOutcome {action:activity.action.clone(),minutes:reported_minutes,encounters_won:wins,damage_taken:p.episode_damage,remedies_used:p.episode_remedies,col:i32::try_from(i64::from(p.wallet)-i64::from(prior.col)-i64::from(fare)).expect("wallet difference fits"),xp:u32::try_from(total_after.checked_sub(total_before).expect("XP cannot decrease")).expect("episode XP fits"),loot,learned,events:self.chronicle.range(usize::try_from(prior.event_start).expect("chronicle fits")..).filter(|event|self.event_known(event,member)&&!self.truth_diagnostic(event.kind)).map(|event|self.content.chronicle_kinds[event.kind.index()].name.clone()).collect()};
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            self.players[member.index()].last_outcome=Some(outcome.clone());
            self.episode_ended(member,&activity,EpisodeEnd::Completed,Some(outcome));
            self.players[member.index()].activity=None;self.activity_changed(member);self.tuning_activity_state(member);self.tuning_nerve_state(member);
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        }
        let mut survivors:Vec<_>=members.into_iter().filter(|id|self.players[id.index()].is_alive()).collect();if let Some(party)=self.players[id.index()].party{if self.company_work.is_some() {self.defer_effect(crate::company_effects::Effect::ActivateParty {party});} else {survivors.extend(self.activate_party_joins(party));}survivors.sort();survivors.dedup();}
        if let Some(party)=self.players[id.index()].party{let living:Vec<_>=self.parties[party.index()].members.iter().copied().filter(|p|self.players[p.index()].is_alive()).collect();
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            self.parties[party.index()].members=living.clone();if living.len()<2{self.parties[party.index()].active=false;for member in living{self.players[member.index()].party=None;}}else if !self.players[self.parties[party.index()].leader.index()].is_alive(){self.parties[party.index()].leader=living[0];}}
        if let Some(raid)=self.players[id.index()].raid && let Some(leader)=survivors.first().copied() && !self.players[self.raids[raid.index()].leader.index()].is_alive(){self.raids[raid.index()].leader=leader;}
        let mut decisions=survivors;decisions.sort_by_key(|&player|(self.group_leader(player).is_some_and(|leader|leader!=player),player));for &member in &decisions{self.settle_commitments(member);}self.decision_queue.retain(|player|!decisions.contains(player));self.decision_queue.splice(0..0,decisions);
    }
    fn grow_searching_for_episode(&mut self,id:PlayerId,minutes:u32,share:u16,source:SkillLearningSource){let gain=mul_div(i64::from(self.content.tuning.searching_skill_gain)*i64::from(minutes),i64::from(share),60_000).min(1000);self.grow_skill(id,SkillName::Searching,u16::try_from(gain).expect("searching gain fits"),source,Some(minutes));}
    pub(crate) fn fatigue(&mut self,id:PlayerId,minutes:u32,per_hour:u16){let work=i64::from(minutes)*i64::from(per_hour);let extra=mul_div_wide(work,self.rate(id,Stat::FatigueRate),60_000);let p=&mut self.players[id.index()];p.body.fatigue=u16::try_from((i64::from(p.body.fatigue)+extra).min(1000)).expect("fatigue fits");}
    /// What finding a place is worth to whoever reaches it or the way to it, once each. Their map is drawn by whoever calls.
    fn discover(&mut self,id:PlayerId,location:LocationId){let first=!self.locations[location.index()].discovered;self.locations[location.index()].discovered=true;
        if !self.players[id.index()].rewarded_discoveries.contains(&location){self.players[id.index()].rewarded_discoveries.push(location);self.players[id.index()].rewarded_discoveries.sort();self.gain_xp(id,u32::from(self.content.tuning.discovery_xp));}
        if first {self.record(Receipt::Discovery {explorer:id},location);}}
    pub(crate) fn explore(&mut self,id:PlayerId,episode:EpisodeId){let searching=self.reach(id,SkillName::Searching);self.search_ways(id,episode,RngTag::Encounter,searching,1000);}
    /// Looks for each hidden way out of where `id` stands, with `reach` of whatever skill
    /// finds it and `share` permille of what an explorer's chance would be. Returns the
    /// places it led to whose way this person did not know.
    pub(crate) fn search_ways(&mut self,id:PlayerId,episode:EpisodeId,tag:RngTag,reach:u16,share:i64)->Vec<LocationId>{let mut found=Vec::new();let location=self.players[id.index()].body.location;let edges:Vec<_>=self.content.edges.iter().filter(|e|e.hidden&&(e.from==location||e.to==location)&&self.edge_open(e)).cloned().collect();for edge in edges {let target=if edge.from==location{edge.to}else{edge.from};let difficulty=edge.difficulty.max(self.content.locations[target.index()].difficulty);let chance=i32::from(reach)+1000-i32::from(difficulty);let chance=Permille::new(if share==1000 {chance} else {i32::try_from(mul_div(i64::from(chance.max(0)),share,1000).min(1000)).expect("clamped")});if self.chance(match tag {RngTag::Encounter=>DrawKind::Route,RngTag::Forage=>DrawKind::ForageRoute,_=>panic!("unsupported route search stream")},id,u64::from(id.0),u64::from(episode.0)+u64::from(edge.id.0),Odds::roll(chance)).happened(){if !self.knows_route(id,location,target) {found.push(target);}self.discover(id,target);self.chart_way(id,&edge);}}found}
    // Awards are scaled once, then spent against the cost of each crossed level. The
    // wide intermediate also permits an award larger than the remaining XP slot.
    pub(crate) fn gain_xp(&mut self,id:PlayerId,xp:u32)->u32 {
        let xp=u32::try_from(mul_div(i64::from(xp),self.rate(id,Stat::XpGain),1000)).expect("xp fits");
        let tuning=&self.content.tuning;
        let multiplier=u32::from(self.content.cast_combat_multiplier(id).get());
        let p=&mut self.players[id.index()];
        let level_before=p.body.level;
        let mut remaining=u64::from(p.body.xp)+u64::from(xp);
        loop {
            let cost=u64::from(tuning.xp_to_next(p.body.level));
            if remaining<cost {break;}
            remaining-=cost;
            p.body.level=p.body.level.checked_add(1).expect("level overflow");
            let before=p.body.hp_max;
            p.body.hp_max=tuning.hp_at_level(p.body.level).checked_mul(multiplier).expect("level HP fits");
            p.body.hp=p.body.hp.checked_add(p.body.hp_max.checked_sub(before).expect("maximum HP cannot decrease on level gain")).expect("HP fits");
        }
        p.body.xp=u32::try_from(remaining).expect("remainder XP fits");
        let level_after=p.body.level;
        if self.tuning_trace.is_some() {
            self.tuning_event(TuningEvent::XpGain {time:self.time,player:id,location:self.players[id.index()].body.location,xp,level_before,level_after});
            self.tuning_nerve_state(id);
        }
        xp
    }
    pub(crate) fn apply_drift(&mut self,id:PlayerId,name:DriftName){if let Some(rule)=self.content.runtime.drift(name).map(|kind|&self.content.drift[kind.index()]){for &(trait_id,delta) in &rule.changes {let drift=self.players[id.index()].pending_drift.entry(trait_id).or_default();*drift=drift.saturating_add(delta);}}}
    pub(crate) fn own_shock(&mut self,id:PlayerId,name:ChronicleName,value:i32) {
        let causes=if name==ChronicleName::NearDeath {self.players[id.index()].activity.as_ref().and_then(|activity|activity.attribution.harm).into_iter().map(|event|Reason {reference:ReasonRef::Event(event),weight:1000}).collect()}else{Vec::new()};
        let receipt=match name {
            ChronicleName::NearDeath=>Receipt::NearDeath {survivor:id,hp_share:value},
            ChronicleName::WealthLoss=>Receipt::WealthLoss {who:id,loss:value},
            _=>unreachable!("a career shock is narrow survival or lost wealth"),
        };
        let event=self.record_with_causes(receipt,self.players[id.index()].body.location,None,causes,None);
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
            let reasons=causes.into_iter().map(|event|Reason {reference:ReasonRef::Event(event),weight:total.abs()}).collect();
            self.record_with_causes(Receipt::TraitDrift {who:id,change:total,r#trait:trait_id},self.players[id.index()].body.location,Some(Vec::new()),reasons,None);
        }
    }

}

#[cfg(test)]
mod tests {
    #[test]
    fn authored_owner_settings_use_shared_acts_and_private_idempotent_receipts() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content=a2_cardinal::compile(&root).unwrap();let battle=a2_cardinal::battle::compile_battle(&root).unwrap();
        for controller in [crate::state::Controller::Heuristic,crate::state::Controller::External(1)] {
            let mut world=World::new(&content,&battle,42);let who=PlayerId(0);world.players[0].controller=controller;
            for name in ["set-support-availability","set-romantic-preference"] {assert!(content.verbs.iter().any(|verb|verb.name==name));}
            world.apply_act(who,Act::SetSupportAvailability {available:false}).unwrap();
            world.apply_act(who,Act::SetRomanticPreference {preference:a2_protocol::RomanticPreference::None}).unwrap();
            let observed=world.observe(who);assert!(!observed.me.nerve.support_available);assert_eq!(observed.me.romance.preference,a2_protocol::RomanticPreference::None);
            let count=world.chronicle.len();world.apply_act(who,Act::SetSupportAvailability {available:false}).unwrap();world.apply_act(who,Act::SetRomanticPreference {preference:a2_protocol::RomanticPreference::None}).unwrap();assert_eq!(world.chronicle.len(),count);
            for event in world.chronicle.iter().filter(|event|matches!(content.runtime.chronicle_name(event.kind),Some(a2_content::runtime::ChronicleName::SupportAvailabilityChanged|a2_content::runtime::ChronicleName::RomanticPreferenceChanged))) {assert!(world.event_known(event,who));assert!(!world.event_known(event,PlayerId(1)));assert!(!world.event_witness_allowed(event,PlayerId(1)));}
            let restored=World::restore(&content,&battle,&world.snapshot()).unwrap();assert_eq!(world.hash(),restored.hash());assert_eq!(world.observe(who),restored.observe(who));
        }
    }

    use super::*;
    use a2_content::{FactKindDef, FactType};

    #[test]
    fn completing_a_former_group_episode_preserves_replacement_work() {
        for resolve in [false,true] {
            let content=crate::tests::fixture();
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
            world.queue.clear();world.enable_lifecycle_capture();world.live_encounters=true;
            let activity=Activity {id:EpisodeId(0),action:Action::Rest {hours:1},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None};
            for player in world.players.iter_mut().take(2) {player.activity=Some(activity.clone());player.body.hp=100;player.body.fatigue=600;}
            let before=(0..2).map(|raw|{let id=PlayerId(raw);let p=&world.players[id.index()];EpisodeBefore {id,event_start:u32::try_from(world.chronicle.len()).unwrap(),col:p.wallet,xp:p.body.xp,level:p.body.level,inventory:p.inventory.iter().map(|(&kind,&qty)|(kind,qty)).collect(),beliefs:p.beliefs.iter().map(|b|(b.key,b.value)).collect()}}).collect();
            world.time=SimTime(60);
            let replacement=Activity {id:EpisodeId(1),action:Action::Hunt {hours:2},started:world.time,ends:SimTime(180),attribution:Default::default(),expedition:None};
            world.players[1].activity=Some(replacement.clone());world.next_episode=2;
            world.begin_live_episode(PlayerId(1));
            let generation=world.players[1].wake_gen;
            world.schedule(replacement.ends,EventKind::Wake {player:PlayerId(1),generation});
            let continuation=world.live_episodes.clone();let queue=world.queue.clone();
            world.parties.push(Party {id:PartyId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],pending_members:Vec::new(),active:true,suspended:false,hunts:0,loot_cursor:0});
            for player in world.players.iter_mut().take(2) {player.party=Some(PartyId(0));}
            let replacement_player=world.players[1].clone();
            if resolve {world.complete_episode(PlayerId(0));} else {world.finish_episode(PlayerId(0),activity,60,0,before);}
            assert_eq!(world.players[1].activity,Some(replacement));
            assert_eq!(world.players[1],replacement_player);
            assert_eq!(world.live_episodes,continuation);assert_eq!(world.queue,queue);
            assert!(world.players[0].activity.is_none());
            assert_eq!(world.players[0].last_outcome.as_ref().unwrap().minutes,60);
            if resolve {assert!(world.players[0].body.hp>100);assert!(world.players[0].body.fatigue<600);}
            assert_eq!(world.decision_queue,vec![PlayerId(0)]);
            let transitions=world.take_episode_transitions();
            assert_eq!(transitions.len(),1);assert_eq!(transitions[0].player,PlayerId(0));assert_eq!(transitions[0].episode,EpisodeId(0));
        }
    }

    #[test]
    fn believed_travel_preserves_routes_from_the_projected_origin() {
        let mut content=crate::tests::fixture();
        let mut unseen=content.locations[1].clone();unseen.id=LocationId(2);unseen.name="Unseen".into();content.locations.push(unseen);
        content.facts=vec![FactKindDef {id:FactKindId(0),name:"route".into(),args:vec![FactType::Location,FactType::Location],value:FactType::Minutes,secrecy:Permille::ZERO,news:Permille::ZERO,decay_per_day:0,price:0,lie_allowed:false,truth:Some("route".into()),track:false,floor:0,cap:256}];
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
        world.players[0].map=crate::map::Map::default();world.players[0].map.stand_in(LocationId(0));
        world.players[0].beliefs=vec![crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::FactKey {kind:FactKindId(0),a:0,b:1},value:20,confidence:Permille::ONE,source:crate::Source::Observed,hops:0,learned:SimTime::ZERO,contested:false}];
        for from in 0..3 {for to in 0..3 {
            let expected=if from==to {Some(0)}else if from<2&&to<2 {Some(20)}else{None};
            assert_eq!(world.believed_travel(PlayerId(0),LocationId(from),LocationId(to)),expected);
        }}
        world.players[0].beliefs.clear();
        assert_eq!(world.believed_travel(PlayerId(0),LocationId(0),LocationId(1)),Some(20),"a visible route is perceived");
        assert_eq!(world.believed_travel(PlayerId(0),LocationId(1),LocationId(0)),None,"a foreign origin cannot reuse the current perception");
    }

    #[test]
    fn dreams_allow_daytime_and_overnight_body_recovery() {
        let content=crate::tests::fixture();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        let player=PlayerId(0);
        world.players[player.index()].nerve.course.poor_sleep_until=8;
        for end in [SimTime(720),SimTime(1080)] {
            world.time=end;
            let body=&mut world.players[player.index()].body;
            body.hp=100;body.hp_max=200;body.fatigue=600;
            world.rest(&[player],360);
            assert!(world.players[player.index()].body.hp>100,"dreams do not prevent wounds recovering");
            assert!(world.players[player.index()].body.fatigue<600,"poor sleep still gives some rest");
        }
    }

    #[test]
    fn bad_night_blocks_only_its_night_and_splits_recovery_at_both_boundaries() {
        let mut content=crate::tests::fixture();
        content.leisure.day.wake=360;content.leisure.day.night_from=1380;
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        let player=PlayerId(0);
        world.players[player.index()].nerve.course.no_rest_until=SimTime(720);
        for (end,minutes,recovered) in [(240,120,120),(480,120,0),(360,120,60),(780,120,60),(2160,360,360)] {
            world.time=SimTime(end);
            let body=&mut world.players[player.index()].body;
            body.hp=10;body.hp_max=200;body.fatigue=900;
            let mut ordinary=world.clone();
            ordinary.players[player.index()].nerve.course.no_rest_until=SimTime::ZERO;
            assert_eq!(world.blocked_rest_minutes(player,minutes),minutes-recovered);
            world.rest(&[player],minutes);
            ordinary.rest(&[player],recovered);
            assert_eq!((world.players[player.index()].body.hp,world.players[player.index()].body.fatigue),(ordinary.players[player.index()].body.hp,ordinary.players[player.index()].body.fatigue));
        }
    }

    #[test]
    fn progression_episode_receipts_and_passive_trace_conserve_nonlinear_xp() {
        let content=crate::tests::fixture();
        let mut plain=World::new(&content,&a2_battle::BattlePack::default(),7);
        let mut traced=plain.clone();
        traced.enable_tuning_trace().unwrap();
        for world in [&mut plain,&mut traced] {
            assert!(world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
            let p=&world.players[0];
            let before=EpisodeBefore {id:PlayerId(0),event_start:u32::try_from(world.chronicle.len()).expect("chronicle fits"),col:p.wallet,xp:p.body.xp,level:p.body.level,inventory:p.inventory.iter().map(|(&kind,&qty)|(kind,qty)).collect(),beliefs:p.beliefs.iter().map(|b|(b.key,b.value)).collect()};
            world.gain_xp(PlayerId(0),3500);
            world.time=SimTime(60);
            let activity=world.players[0].activity.clone().unwrap();
            world.finish_episode(PlayerId(0),activity,60,0,vec![before]);
            assert_eq!(world.players[0].last_outcome.as_ref().unwrap().xp,3500);
            assert_eq!((world.players[0].body.level,world.players[0].body.xp),(4,28));
        }
        assert_eq!(plain.hash(),traced.hash());
        let events=traced.finish_tuning_trace();
        assert!(events.iter().any(|event|matches!(event,TuningEvent::Episode {player:PlayerId(0),xp:Some(3500),..})));
        assert!(events.iter().any(|event|matches!(event,TuningEvent::XpGain {xp:3500,level_before:1,level_after:4,..})));
    }

    #[test]
    fn episode_reports_inventory_gains_in_kind_order_without_losses_or_unchanged_stacks() {
        let mut content=crate::tests::fixture();
        for raw in 2..5 {let mut item=content.items[1].clone();item.id=ItemKindId(raw);item.name=format!("Supply {raw}");content.items.push(item);}
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);let player=PlayerId(0);
        world.players[0].inventory=std::collections::BTreeMap::from([(ItemKindId(1),4),(ItemKindId(2),8),(ItemKindId(3),6)]);
        let p=&world.players[0];
        let before=EpisodeBefore {id:player,event_start:u32::try_from(world.chronicle.len()).expect("chronicle fits"),col:p.wallet,xp:p.body.xp,level:p.body.level,inventory:p.inventory.iter().map(|(&kind,&qty)|(kind,qty)).collect(),beliefs:p.beliefs.iter().map(|b|(b.key,b.value)).collect()};
        world.players[0].inventory=std::collections::BTreeMap::from([(ItemKindId(1),7),(ItemKindId(3),6),(ItemKindId(4),2)]);
        world.players[0].making.taken=vec![(ItemKindId(2),1)];world.time=SimTime(30);
        let activity=Activity {id:EpisodeId(0),action:Action::Wait {minutes:30},started:SimTime::ZERO,ends:world.time,attribution:Default::default(),expedition:None};
        world.players[0].activity=Some(activity.clone());world.finish_episode(player,activity,30,0,vec![before]);
        let loot=&world.players[0].last_outcome.as_ref().unwrap().loot;
        assert_eq!(loot.iter().map(|held|(held.kind,held.qty)).collect::<Vec<_>>(),vec![(ItemKindId(1),3),(ItemKindId(4),2),(ItemKindId(2),1)]);
    }

    #[test]
    fn episode_reports_only_new_or_changed_belief_values_in_key_order() {
        let mut content=crate::tests::fixture();
        for raw in 0..5 {
            content.facts.push(FactKindDef {id:FactKindId(raw),name:format!("news-{raw}"),args:Vec::new(),value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:0,cap:40});
        }
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        let player=PlayerId(0);
        let belief=|raw,value,source|Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind:FactKindId(raw),a:0,b:0},value,confidence:Permille::new(600),source,hops:0,learned:SimTime(0),contested:false};
        for (raw,value) in [(0,7),(1,9),(3,11)] {world.learn(player,belief(raw,value,Source::Observed));}
        let p=&world.players[player.index()];
        let before=EpisodeBefore {id:player,event_start:u32::try_from(world.chronicle.len()).expect("chronicle fits"),col:p.wallet,xp:p.body.xp,level:p.body.level,inventory:p.inventory.iter().map(|(&kind,&qty)|(kind,qty)).collect(),beliefs:p.beliefs.iter().map(|b|(b.key,b.value)).collect()};
        for (raw,value) in [(4,13),(1,17),(2,19),(0,7)] {world.learn(player,belief(raw,value,Source::Observed));}
        world.time=SimTime(30);
        let activity=Activity {id:EpisodeId(0),action:Action::Wait {minutes:30},started:SimTime(0),ends:world.time,attribution:Default::default(),expedition:None};
        world.players[player.index()].activity=Some(activity.clone());
        world.finish_episode(player,activity,30,0,vec![before]);
        let learned=&world.players[player.index()].last_outcome.as_ref().unwrap().learned;
        assert_eq!(learned.iter().map(|b|(b.fact.kind,b.value)).collect::<Vec<_>>(),vec![(FactKindId(1),17),(FactKindId(2),19),(FactKindId(4),13)]);
    }
}

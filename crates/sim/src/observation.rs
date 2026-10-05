//! Builds the same subjective view for every controller.
use a2_base::ids::*;
use a2_protocol::*;
use crate::state::*;
use crate::World;

impl World {
    pub(crate) fn named_player(&self,id:PlayerId)->NamedPlayer {NamedPlayer {id,name:self.content.names[self.players[id.index()].name.index()].clone()}}
    pub(crate) fn named_location(&self,id:LocationId)->NamedLocation {NamedLocation {id,name:self.content.locations[id.index()].name.clone()}}
    pub(crate) fn named_item(&self,id:ItemKindId)->NamedItemKind {NamedItemKind {id,name:self.content.items[id.index()].name.clone()}}
    /// The fight that is waiting, as the one who must choose sees it: their own state
    /// exactly, everyone else as they perceive them, and what they may do, all by name.
    /// Built from the view the engine gave their decision and from nothing else.
    fn battle_request(&self,waiting:&PendingBattle)->BattleRequest {
        let (pack,view)=(&self.battle,&*waiting.view);
        // People hold the first seats of a fight; anyone beyond them is what was met.
        let name=|actor:a2_battle::ActorId|waiting.party.get(usize::from(actor.0)).map_or_else(String::new,|id|self.named_player(*id).name);
        let parts=|species:a2_battle::SpeciesId,hurt:&mut dyn Iterator<Item=(usize,a2_battle::Condition)>|{
            let body=&pack.bodies[pack.species[species.index()].body.index()];
            hurt.filter_map(|(part,condition)|{let condition=match condition {a2_battle::Condition::Sound=>return None,a2_battle::Condition::Wounded=>BattleCondition::Wounded,a2_battle::Condition::Crippled=>BattleCondition::Crippled,a2_battle::Condition::Gone=>BattleCondition::Gone};Some(BattlePart {name:body.parts[part].name.clone(),condition})}).collect::<Vec<_>>()
        };
        let other=|seen:&a2_battle::perception::Perceived|BattleOther {actor:seen.id.0,name:name(seen.id),kind:pack.species[seen.species.index()].name.clone(),health:seen.health,health_bands:pack.rules.health_bands,
            out:seen.life!=Some(a2_battle::LifeState::Active),distance:seen.distance,engaged_with_me:seen.engaged_with_me,guarding:seen.guarding,open:seen.open||seen.helpless,
            hurt_parts:parts(seen.species,&mut seen.injuries.iter().map(|(part,condition)|(part.index(),*condition)))};
        let me=BattleSelf {
            gauges:view.me.gauges.iter().enumerate().filter(|(_,(_,max))|*max>0).map(|(gauge,&(current,maximum))|BattleGauge {name:pack.gauges[gauge].name.clone(),current,maximum}).collect(),
            statuses:view.me.statuses.iter().map(|(status,_)|pack.statuses[status.index()].name.clone()).collect(),
            hurt_parts:parts(view.me.species,&mut view.me.parts.iter().copied().enumerate()),
            morale:format!("{:?}",view.me.morale).to_lowercase(),band:view.me.band};
        let options=view.legal.iter().map(|legal|BattleOption {ability:pack.abilities[legal.ability.index()].name.clone(),target:legal.target.map(|target|target.0),aims:self.battle_aims(view,*legal).into_iter().map(|tag|pack.tags[tag.index()].clone()).collect()}).collect();
        let intents=view.intents.iter().map(|intent|BattleIntent {source:intent.source.0,cue:pack.cues[intent.cue.index()].name.clone(),specificity:intent.specificity,ability:intent.ability.map(|ability|pack.abilities[ability.index()].name.clone()),lands_in:intent.eta.map(|eta|eta.saturating_sub(view.now)),at_me:intent.at_me}).collect();
        BattleRequest {encounter:waiting.index,actor:waiting.actor,tick:view.now,me,allies:view.allies.iter().map(other).collect(),enemies:view.enemies.iter().map(other).collect(),intents,options}
    }
    /// A person's own injuries in the battle pack's words: the body is theirs to know.
    fn injury_statuses(&self,player:&Player)->Vec<InjuryStatus> {
        let Some(bridge)=self.battle.bridge.as_ref() else {return Vec::new();};
        let body=&self.battle.bodies[self.battle.species[bridge.player_species.index()].body.index()];
        player.injuries.iter().map(|injury|{
            let wound=injury.wound.map(|wound|&self.battle.wounds[usize::from(wound)]);
            InjuryStatus {part:injury.part,part_name:body.parts[usize::from(injury.part)].name.clone(),wound:wound.map(|def|def.name.clone()),severity:injury.severity,permanent:injury.permanent,
                needs_treatment:wound.is_some_and(|def|def.needs_treatment),treated:injury.treated,prosthetic:injury.prosthetic,mends:injury.mends}
        }).collect()
    }
    fn equipment(&self,id:ItemId)->EquipmentStatus {let item=&self.items[id.index()];EquipmentStatus {item:id,kind:self.named_item(item.kind),plus:item.plus,durability:item.durability}}
    pub(crate) fn belief_status(&self,b:&Belief)->BeliefStatus {let source=match b.source {Source::Observed=>BeliefSource::Observed,Source::Innate=>BeliefSource::Beta,Source::Told(p)=>BeliefSource::Told {source:self.named_player(p)},Source::Book(item)=>BeliefSource::Guide {author:self.named_player(self.items[item.index()].author.expect("guide author")),item}};BeliefStatus {fact:b.key.into(),text:self.content.facts[b.key.kind.index()].name.clone(),value:b.value,confidence:b.confidence,source,learned:b.learned,last_confirmed:b.learned,hops:b.hops}}
    pub fn observe(&self,id:PlayerId)->Observation {let mut view=self.observe_state(id);if view.me.alive&&view.run_end.is_none(){view.opportunities=self.offer_opportunities(&view);}view}
    pub(crate) fn observe_state(&self,id:PlayerId)->Observation {self.observe_minding(id,self.players[id.index()].mind.clone())}
    /// The view of `id` around a mind handed in. A decision takes the player's mind out for
    /// its own view and puts it back before the turn is applied, so that deciding copies
    /// the mind once (in the review) and not once per place it is looked at.
    pub(crate) fn observe_minding(&self,id:PlayerId,mind:MindStatus)->Observation {
        let player=&self.players[id.index()];let location=player.body.location;
        let mut inventory:Vec<InventoryEntry>=player.inventory.iter().map(|(&kind,&qty)|InventoryEntry {item:None,kind:self.named_item(kind),qty,plus:0,durability:0}).collect();
        inventory.extend(player.unique_items.iter().map(|&id|{let item=&self.items[id.index()];InventoryEntry {item:Some(id),kind:self.named_item(item.kind),qty:1,plus:item.plus,durability:item.durability}}));
        let party=player.party.map(|id|{let party=&self.parties[id.index()];PartyStatus {id,suspended:party.suspended,next_action:self.players[party.leader.index()].activity.as_ref().map(|a|a.action.clone()),leader:self.named_player(party.leader),members:party.members.iter().map(|&id|self.named_player(id)).collect()}});
        let raid=player.raid.map(|id|{let raid=&self.raids[id.index()];RaidStatus {id,boss:NamedBoss {id:raid.boss,name:self.content.bosses[raid.boss.index()].name.clone()},leader:self.named_player(raid.leader),members:raid.members.iter().map(|&id|self.named_player(id)).collect(),next_action:self.players[raid.leader.index()].activity.as_ref().map(|a|a.action.clone())}});
        let me=SelfStatus {knowledge_sales_this_week:if player.knowledge_sales.week==calendar_week(self.time) {player.knowledge_sales.count}else{0},id,name:self.named_player(id).name,alive:player.is_alive(),level:player.body.level,xp:player.body.xp,xp_next:u32::from(self.content.tuning.xp_per_level),hp:player.body.hp,hp_max:player.body.hp_max,fatigue:player.body.fatigue,col:player.wallet,location:self.named_location(location),visited_locations:player.visited.iter().map(|&id|self.named_location(id)).collect(),explored_locations:player.explored_locations.iter().map(|&id|self.named_location(id)).collect(),weapon:player.weapon.map(|id|self.equipment(id)),armor:player.armor.map(|id|self.equipment(id)),injuries:self.injury_statuses(player),stress:player.stress,stress_shaken:self.battle.bridge.as_ref().map_or(u16::MAX,|bridge|u16::try_from(bridge.stress_shaken.max(0)).expect("threshold fits")),skills:player.slots.iter().enumerate().filter_map(|(slot,id)|id.map(|id|SkillStatus {slot:u8::try_from(slot).expect("slot fits"),skill:NamedSkill {id,name:self.content.skills[id.index()].name.clone()},proficiency:player.proficiency[&id]})).collect(),inventory,party,raid,quests:player.quests.iter().chain(&player.completed_quests).copied().collect::<std::collections::BTreeSet<_>>().into_iter().map(|id|self.quest_status(&self.content.quests[id.index()],player)).collect(),policy:player.policy.clone()};
        let mut here=LocalPerception {location:self.named_location(location),inn:self.inn_quote(player),players:self.players.iter().filter(|p|p.id!=id&&p.is_alive()&&p.body.location==location&&!matches!(p.activity.as_ref().map(|a|&a.action),Some(Action::Travel{..}))).map(|p|PerceivedPlayer {party:p.party,raid:p.raid,player:self.named_player(p.id),level:p.body.level,weapon:p.weapon.map(|id|self.equipment(id)),missing_parts:p.injuries.iter().filter(|injury|injury.bare_loss()).map(|injury|injury.part).collect()}).collect(),
            vendors:self.content.vendors.iter().filter(|v|v.location==location&&!self.content.is_retired(v.id)).map(|v|self.vendor_status(v,player)).collect(),
            quest_givers:self.content.quests.iter().filter(|q|q.location==location&&!self.content.is_retired(q.id)).map(|q|self.quest_status(q,player)).collect(),
            landmarks:if self.content.locations[location.index()].monument {vec!["monument-of-life".into()]}else{Vec::new()},
            routes:self.content.edges.iter().filter_map(|edge|{if self.content.is_retired(edge.id){return None;}let to=if edge.from==location {edge.to}else if edge.to==location {edge.from}else{return None;};if edge.hidden&&!self.knows_route(id,location,to){return None;}Some(RouteStatus {to:self.named_location(to),minutes:edge.minutes})}).collect()};
        if !player.is_alive(){here.inn=None;here.players.clear();here.vendors.clear();here.quest_givers.clear();here.landmarks.clear();here.routes.clear();}
        let inbox=player.inbox.iter().filter_map(|id|{let m=&self.messages[id.index()];if m.read{return None;}let c=&self.commitments[m.commitment.index()];Some(InboxMessage {id:*id,from:self.named_player(m.from),time:m.created,content:MessageContent::Proposal(c.proposal.clone()),via:c.via.map(|id|NamedStorylet {id,name:self.content.storylets[id.index()].name.clone()})})}).collect();
        let commitments=player.commitments.iter().map(|id|{let c=&self.commitments[id.index()];let state=match c.phase {CPhase::Proposed=>CommitmentState::Proposed,CPhase::Refused=>CommitmentState::Refused,CPhase::Expired=>CommitmentState::Expired,CPhase::Open=>CommitmentState::Active,CPhase::Closed=>if c.obligations.iter().any(|o|matches!(o.status,OStatus::Broken(_))){CommitmentState::Broken}else if c.obligations.iter().any(|o|o.status==OStatus::Withdrawn){CommitmentState::Withdrawn}else{CommitmentState::Kept}};CommitmentStatus {id:*id,proposer:self.named_player(c.created_by),recipient:self.named_player(c.recipient),proposal:c.proposal.clone(),state,offered_items:self.offered_items(c),window:Some(c.window.clone()),location:c.location.map(|id|self.named_location(id)),obligations:c.obligations.iter().map(|o|ObligationStatus {player:self.named_player(o.who),duty:match &o.duty {Duty::BePresent=>ObligationDuty::Attend,Duty::Give(b)=>ObligationDuty::Give {goods:b.clone()},Duty::Upgrade {item,plus}=>ObligationDuty::Upgrade {item:*item,plus:*plus},Duty::ReturnItem(item)=>ObligationDuty::Return {item:*item},Duty::Pay(amount)=>ObligationDuty::Give {goods:Bundle {goods:vec![Good::Col {amount:*amount}]}}},state:match o.status {OStatus::Pending=>ObligationState::Pending,OStatus::Met=>ObligationState::Kept,OStatus::Broken(_)=>ObligationState::Broken,OStatus::Withdrawn=>ObligationState::Withdrawn,OStatus::Void=>ObligationState::Cancelled}}).collect()}}).collect();
        let relationships=player.relations.iter().map(|r|RelationshipStatus {player:self.named_player(r.to),familiarity:r.familiarity,affinity:r.affinity.get(),trust:r.trust.get(),respect:i16::try_from(r.respect.get()).expect("respect fits"),friend:r.friend,memories:r.memories.iter().map(|m|MemoryStatus {kind:self.content.memory_kinds[m.kind.index()].name.clone(),event:m.event,time:self.chronicle.get(m.event.index()).expect("relationship memory references a recorded event").time,weight:m.magnitude,text:self.content.memory_kinds[m.kind.index()].name.clone()}).collect()}).collect();
        Observation {protocol:PROTOCOL_VERSION,run_end:self.ended.as_ref().map(|end|match end {EndReason::FloorCleared {..}=>RunEnd::FloorCleared,EndReason::AllDead=>RunEnd::AllDead,EndReason::Stalled=>RunEnd::Stalled}),time:Clock {day:self.time.day(),minute_of_day:self.time.minute_of_day()},me,mind,here,last_outcome:player.last_outcome.clone(),beliefs:player.beliefs.iter().map(|b|self.belief_status(b)).collect(),relationships,inbox,commitments,opportunities:Vec::new(),failures:player.failures.clone(),battle:self.pending_battle.as_ref().filter(|waiting|waiting.player==id).map(|waiting|self.battle_request(waiting))}
    }
    fn quest_status(&self,quest:&a2_content::QuestDef,player:&Player)->QuestStatus {
        QuestStatus {quest:NamedQuest {id:quest.id,name:quest.name.clone()},description:quest.name.clone(),location:self.named_location(quest.location),needs:ItemRequirement {kind:self.named_item(quest.needs),qty:quest.quantity},reward:self.named_item(quest.reward),accepted:player.quests.contains(&quest.id),completed:player.completed_quests.contains(&quest.id)}
    }
    fn offered_items(&self,commitment:&Commitment)->Vec<OfferedItem> {
        if !matches!(commitment.phase,CPhase::Proposed|CPhase::Open){return Vec::new();}
        let proposal=&commitment.proposal;
        let bundles:Vec<&Bundle>=match proposal {
            Proposal::Exchange {give,want,..}=>vec![give,want],
            Proposal::Commission {materials,payment,..}=>vec![materials,payment],
            Proposal::Escort {payment,..}=>vec![payment],
            _=>Vec::new(),
        };
        let mut ids:std::collections::BTreeSet<_>=bundles.into_iter().flat_map(|bundle|&bundle.goods).filter_map(|good|if let Good::Item {item}=good{Some(*item)}else{None}).collect();
        if let Proposal::Commission {item,..}=proposal{ids.insert(*item);}
        ids.into_iter().map(|id|{
            let item=&self.items[id.index()];
            OfferedItem {item:id,kind:self.named_item(item.kind),plus:item.plus,durability:item.durability,facts:item.facts.iter().map(|belief|belief.key).collect::<std::collections::BTreeSet<_>>().into_iter().map(Into::into).collect(),author:item.author.map(|id|self.named_player(id))}
        }).collect()
    }
    fn inn_quote(&self,player:&Player)->Option<InnQuote> {
        let location=&self.content.locations[player.body.location.index()];if !location.safe{return None;}
        let duration=u32::from(self.content.tuning.inn_stay_minutes);
        let covered=player.last_inn.map(|paid|duration.saturating_sub(self.time.0-paid.0)).unwrap_or(0);
        Some(InnQuote {fee:if covered>0{0}else{u32::from(location.inn_price)},minutes:u16::try_from(if covered>0{covered}else{duration}).expect("inn duration fits")})
    }
    fn vendor_status(&self,vendor:&a2_content::VendorDef,player:&Player)->VendorStatus {
        let kinds:std::collections::BTreeSet<_>=player.inventory.keys().copied().chain(player.unique_items.iter().map(|id|self.items[id.index()].kind)).collect();
        let buyback=kinds.into_iter().map(|kind|BuybackQuote {kind:self.named_item(kind),unit_price:u32::from(self.content.items[kind.index()].sell_price)}).collect();
        let mut services=Vec::new();
        for &item in &player.unique_items {
            let instance=&self.items[item.index()];let definition=&self.content.items[instance.kind.index()];
            let wears=definition.durability>0&&matches!(definition.kind,a2_content::ItemKind::Weapon|a2_content::ItemKind::Armor);
            if wears {services.push(NpcServiceQuote::Repair {item,fee:u32::from(self.content.tuning.npc_repair_fee)});}
            if definition.kind!=a2_content::ItemKind::Weapon{continue;}
            if vendor.smith&&let Some(plus)=instance.plus.checked_add(1)&&u16::from(plus)<=definition.max_plus&&let Some(recipe)=self.content.upgrades.iter().find(|recipe|recipe.plus==u16::from(plus)) {
                let chance=a2_base::fixed::mul_div(i64::from(recipe.base_success.get()),i64::from(self.content.tuning.npc_success_multiplier),1000);
                services.push(NpcServiceQuote::Upgrade {item,plus,fee:u32::from(self.content.tuning.npc_upgrade_fee),needs:recipe.needs.iter().map(|&(kind,qty)|ItemRequirement {kind:self.named_item(kind),qty}).collect(),success:a2_base::Permille::new(i32::try_from(chance).expect("chance fits"))});
            }
        }
        VendorStatus {vendor:NamedVendor {id:vendor.id,name:vendor.name.clone()},stock:vendor.stock.iter().map(|stock|VendorStock {kind:self.named_item(stock.item),buy_price:u32::from(stock.price),sell_price:u32::from(self.content.items[stock.item.index()].sell_price)}).collect(),buyback,services}
    }
    pub(crate) fn knows_route(&self,player:PlayerId,from:LocationId,to:LocationId)->bool {self.players[player.index()].beliefs.iter().any(|b|self.content.facts[b.key.kind.index()].name=="route"&&((b.key.a==u32::from(from.0)&&b.key.b==u32::from(to.0))||(b.key.b==u32::from(from.0)&&b.key.a==u32::from(to.0)))&&b.confidence>a2_base::Permille::ZERO)}
    pub fn journal(&self,player:PlayerId)->Vec<JournalEntry> {
        self.chronicle.iter().filter(|event|event.actors.contains(&player)&&!self.truth_diagnostic(event.kind)).map(|event|{
            let kind=&self.content.chronicle_kinds[event.kind.index()];
            let names:Vec<_>=event.actors.iter().map(|&id|self.named_player(id).name).collect();
            let location=&self.content.locations[event.location.index()].name;
            let reasons=if event.actors.first()==Some(&player){event.reasons.clone()}else{Vec::new()};
            let mut text=kind.template.replace("{actors}",&names.join(", ")).replace("{player}",&names.join(", ")).replace("{location}",location).replace("{loc}",location).replace("{value}",&event.value.to_string());
            for (index,name) in names.iter().enumerate(){text=text.replace(&format!("{{p{index}}}"),name);}
            if let Some(id)=event.item{text=text.replace("{item}",&self.content.items[self.items[id.index()].kind.index()].name);}
            text=text.replace("{reasons}",&reasons.iter().map(journal_reason).collect::<Vec<_>>().join(", "));
            if matches!(kind.name.as_str(),"goal-adopted"|"goal-abandoned"|"goal-achieved") {let goal=usize::try_from(event.value).ok().and_then(|id|self.content.goals.get(id)).expect("goal chronicle requires a valid goal ID");text=text.replace("{goal}",&goal.name);}
            assert!(!text.contains('{')&&!text.contains('}'),"unresolved chronicle template {}",kind.name);
            JournalEntry {event:event.id,time:event.time,kind:NamedChronicleKind {id:kind.id,name:kind.name.clone()},text,participants:event.actors.iter().map(|&id|self.named_player(id)).collect(),reasons}
        }).collect()
    }
    pub(crate) fn offer_available(&self,offer:&Opportunity)->bool {
        let mut cast=[u32::MAX;4];for (slot,player) in offer.cast.iter().take(4).enumerate(){cast[slot]=player.id.0;}
        self.storylet_cooldowns.get(&(offer.storylet.id,cast)).is_none_or(|until|*until<=self.time)
    }
    pub(crate) fn offer_opportunities(&self,view:&Observation)->Vec<Opportunity> {
        crate::storylet::offers(view,&self.content,self.seed).into_iter().filter(|offer|self.offer_available(offer)).collect()
    }
}

fn journal_reason(reason:&Reason)->String {
    let description=match &reason.reference {
        ReasonRef::Consideration {name,..}=>name.clone(),
        ReasonRef::Belief(fact)=>format!("belief {}({},{})",fact.kind.0,fact.a,fact.b),
        ReasonRef::Memory {about,slot}=>format!("memory of {} (slot {})",about.name,slot),
        ReasonRef::Commitment(id)=>format!("commitment {}",id.0),
        ReasonRef::Event(id)=>format!("event {}",id.0),
        ReasonRef::Trait(kind)=>kind.name.clone(),
    };
    format!("{description} {:+}",reason.weight)
}

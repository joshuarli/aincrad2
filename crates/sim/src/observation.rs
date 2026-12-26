//! Builds the same subjective view for every controller.
use a2_base::ids::*;
use a2_content::runtime::{CurveName,FactName};
use a2_protocol::*;
use crate::state::*;
use crate::World;


pub(crate) fn drawn_positions(count:usize,quota:usize,rng:impl FnOnce()->a2_base::rng::Pcg32)->Vec<usize> {
    if count<=quota {return (0..count).collect();}
    if quota==0 {return Vec::new();}
    let mut rng=rng();
    let total=u32::try_from(count).expect("drawn company fits");
    let mut result=Vec::with_capacity(quota);
    if quota<=64 {
        let mut displaced=[(0usize,0usize);64];
        let mut len=0usize;
        for slot in 0..quota {
            let selected=usize::try_from(rng.range(u32::try_from(slot).expect("drawn slot fits"),total)).expect("draw fits");
            let here=if let Some(pos)=displaced[..len].iter().position(|(k,_)|*k==slot) {
                let val=displaced[pos].1;
                len-=1;
                displaced[pos]=displaced[len];
                val
            } else {slot};
            if selected==slot {
                result.push(here);
            } else if let Some(pos)=displaced[..len].iter().position(|(k,_)|*k==selected) {
                let there=displaced[pos].1;
                displaced[pos].1=here;
                result.push(there);
            } else {
                displaced[len]=(selected,here);
                len+=1;
                result.push(selected);
            }
        }
    } else {
        let mut displaced:Vec<(usize,usize)>=Vec::with_capacity(quota);
        for slot in 0..quota {
            let selected=usize::try_from(rng.range(u32::try_from(slot).expect("drawn slot fits"),total)).expect("draw fits");
            let here=if let Some(pos)=displaced.iter().position(|(k,_)|*k==slot) {
                displaced.swap_remove(pos).1
            } else {slot};
            if selected==slot {
                result.push(here);
            } else if let Some(pos)=displaced.iter().position(|(k,_)|*k==selected) {
                let there=displaced[pos].1;
                displaced[pos].1=here;
                result.push(there);
            } else {
                displaced.push((selected,here));
                result.push(selected);
            }
        }
    }
    result
}

/// What the pack says of each place today, the same for whoever looks: what each shop has on its shelves, with what is asked
/// for it and what is paid for its like before anybody haggles, and which plots lie where.
pub(crate) struct Fixtures {
    pub(crate) shelves:Vec<Vec<(ItemKindId,u32,u32)>>,
    /// The plots anybody may work, by place, and those of a home, by home; each list in plot order.
    pub(crate) commons:Vec<Vec<PlotId>>,pub(crate) gardens:Vec<Vec<PlotId>>,
}
/// They rest on the pack itself, held so that no other can take its place unseen, and on the day.
pub(crate) type KeptFixtures=crate::kept::Kept<(std::sync::Arc<a2_content::Content>,u32),std::sync::Arc<Fixtures>>;

impl World {
    pub(crate) fn fixtures(&self)->std::sync::Arc<Fixtures> {
        let today=self.time.day();
        self.fixtures.answer(|(pack,day)|std::sync::Arc::ptr_eq(pack,&self.content)&&*day==today,||{
            let content=&self.content;
            // A shop's books are for sale beside what it stocks.
            let shelves=content.vendors.iter().map(|vendor|vendor.stock.iter().map(|stock|(stock.item,stock.price)).chain(content.books_sold(vendor.id).filter(|(book,_)|!vendor.stock.iter().any(|stock|stock.item==book.item)).map(|(book,price)|(book.item,price)))
                .map(|(item,price)|(item,self.shelf_price(item,u32::from(price)),u32::from(content.items[item.index()].sell_price))).collect()).collect();
            let (mut commons,mut gardens)=(vec![Vec::new();content.locations.len()],vec![Vec::new();content.dwellings.len()]);
            for plot in &content.garden.plots {
                match plot.holder {
                    a2_content::PlotHolder::Town {..}|a2_content::PlotHolder::Commons=>{if plot.location.index()>=commons.len() {commons.resize_with(plot.location.index()+1,Vec::new);}commons[plot.location.index()].push(plot.id);}
                    a2_content::PlotHolder::Dwelling(home)=>{if home.index()>=gardens.len() {gardens.resize_with(home.index()+1,Vec::new);}gardens[home.index()].push(plot.id);}
                }
            }
            ((std::sync::Arc::clone(content),today),std::sync::Arc::new(Fixtures {shelves,commons,gardens}))
        })
    }
    /// What a player is called. A view carries who, never what they are called: whoever shows
    /// a view to a person asks for the name then.
    pub fn player_name(&self,id:PlayerId)->&str {&self.content.names[self.players[id.index()].name.index()]}
    /// The fight that is waiting, as the one who must choose sees it: their own state
    /// exactly, everyone else as they perceive them, and what they may do, all by name.
    /// Built from the view the engine gave their decision and from nothing else.
    pub(crate) fn battle_request(&self,waiting:&PendingBattle)->BattleRequest {
        let (pack,view)=(&self.battle,&*waiting.view);
        // People hold the first seats of a fight; anyone beyond them is what was met.
        let name=|actor:a2_battle::ActorId|waiting.party.get(usize::from(actor.0)).map_or_else(String::new,|id|self.player_name(*id).to_owned());
        let parts=|body:a2_battle::BodyPlanId,hurt:&mut dyn Iterator<Item=(usize,a2_battle::Condition)>|{
            let body=&pack.bodies[body.index()];
            hurt.filter_map(|(part,condition)|{let condition=match condition {a2_battle::Condition::Sound=>return None,a2_battle::Condition::Wounded=>BattleCondition::Wounded,a2_battle::Condition::Crippled=>BattleCondition::Crippled,a2_battle::Condition::Gone=>BattleCondition::Gone};Some(BattlePart {name:body.parts[part].name.clone(),condition})}).collect::<Vec<_>>()
        };
        let other=|seen:&a2_battle::perception::Perceived|BattleOther {visible:seen.visible,postures:seen.postures.iter().map(|(clock,part,phase)|BattleSourcePosture {clock:*clock,part:part.map(|part|part.0),phase:format!("{phase:?}").to_lowercase()}).collect(),actor:seen.id.0,name:name(seen.id),kind:pack.species[seen.species.index()].name.clone(),health:seen.health,health_bands:pack.rules.health_bands,
            out:seen.life.is_some_and(|life|life!=a2_battle::LifeState::Active),distance:seen.distance,engaged_with_me:seen.engaged_with_me,guarding:seen.guarding,open:seen.open||seen.helpless,
            hurt_parts:parts(pack.species[seen.species.index()].body,&mut seen.injuries.iter().map(|(part,condition)|(part.index(),*condition)))};
        let order_kind=|order|match order {a2_battle::Order::FocusTarget(actor)=>a2_protocol::BattleOrderKind::FocusTarget(actor.0),a2_battle::Order::FocusPart(tag)=>a2_protocol::BattleOrderKind::FocusPart(pack.tags[tag.index()].clone()),a2_battle::Order::RetreatAt(share)=>a2_protocol::BattleOrderKind::RetreatAt(share),a2_battle::Order::HoldRear=>a2_protocol::BattleOrderKind::HoldRear};
        let me=BattleSelf {clock:view.me.clock,
            order_scope:match view.me.order_scope {a2_battle::OrderScope::Side=>a2_protocol::BattleOrderScope::Side,a2_battle::OrderScope::Recipients=>a2_protocol::BattleOrderScope::Recipients},
            orders:view.me.orders.iter().map(|order|a2_protocol::BattleOrder {by:None,kind:order_kind(*order),authority:1000}).chain(view.me.scoped_orders.iter().map(|command|a2_protocol::BattleOrder {by:Some(command.by.0),kind:order_kind(command.order),authority:u16::try_from(command.authority).expect("command authority bounded")})).collect(),
            incoming_switch:view.me.incoming_switch.map(|actor|actor.0),switch_enemy:view.me.switch_enemy.map(|actor|actor.0),
            gauges:view.me.gauges.iter().enumerate().filter(|(_,(_,max))|*max>0).map(|(gauge,&(current,maximum))|BattleGauge {name:pack.gauges[gauge].name.clone(),current,maximum}).collect(),
            statuses:view.me.statuses.iter().map(|(status,_)|pack.statuses[status.index()].name.clone()).collect(),
            part_statuses:view.me.part_statuses.iter().map(|status|BattlePartStatus {name:pack.statuses[status.status.index()].name.clone(),part:status.part.0,part_name:pack.bodies[view.me.body.index()].parts[status.part.index()].name.clone(),stacks:status.stacks,ends_in:(status.until!=0).then(||status.until.saturating_sub(view.now))}).collect(),
            hurt_parts:parts(view.me.body,&mut view.me.parts.iter().copied().enumerate()),
            morale:format!("{:?}",view.me.morale).to_lowercase(),band:view.me.band};
        let mut options:Vec<BattleOption>=Vec::new();
        let mut option_keys:std::collections::BTreeMap<(a2_battle::AbilityId,u32,Option<u32>),usize>=std::collections::BTreeMap::new();
        let mut target_keys:std::collections::BTreeMap<(u32,Option<u32>,bool),u32>=std::collections::BTreeMap::new();
        let mut target_groups:Vec<Vec<BattleOptionTarget>>=Vec::new();
        for choice in &view.legal.sources {
            let source=choice.source;
            let detail=a2_protocol::BattleAbilitySource {instance:source.instance.0,generation:source.generation.0,clock:source.clock,part:source.part.map(|part|part.0),part_name:source.part.map(|part|pack.bodies[view.me.body.index()].parts[part.index()].name.clone()),hands:source.hands};
            let key=(choice.ability,choice.group,choice.anatomy);
            if let Some(&index)=option_keys.get(&key) {options[index].sources.push(detail);continue;}
            let target_key=(choice.group,choice.anatomy,pack.abilities[choice.ability.index()].aimable);
            let target_group=if let Some(&group)=target_keys.get(&target_key) {group}else {
            let targets=view.legal.groups[choice.group as usize].targets.iter().map(|target| {
                let legal=a2_battle::LegalIntent {instance:source.instance,generation:source.generation,source,ability:choice.ability,target:*target};
                BattleOptionTarget {actor:target.map(|target|target.0),parts:target.into_iter().flat_map(|actor|view.part_choices(source.instance,*actor).iter().map(move |part|BattleTargetPart {id:part.0,name:pack.bodies[pack.species[view.other(*actor).expect("anatomy target is perceived").species.index()].body.index()].parts[part.index()].name.clone()})).collect(),aims:self.battle_aims(view,legal).into_iter().map(|tag|pack.tags[tag.index()].clone()).collect()}
            }).collect();
            let group=u32::try_from(target_groups.len()).expect("target groups cannot exceed the bounded source domain");target_groups.push(targets);target_keys.insert(target_key,group);group
            };
            option_keys.insert(key,options.len());options.push(BattleOption {ability:pack.abilities[choice.ability.index()].name.clone(),sources:vec![detail],target_group});
        }

        let intents=view.intents.iter().map(|intent|BattleIntent {detail:intent.detail.map(|source|a2_protocol::BattleObservedActionSource {clock:source.clock,part:source.part.map(|part|part.0),hands:source.hands}),clock:intent.clock,source:intent.source.0,cue:pack.cues[intent.cue.index()].name.clone(),specificity:intent.specificity,ability:intent.ability.map(|ability|pack.abilities[ability.index()].name.clone()),lands_in:intent.eta.map(|eta|eta.saturating_sub(view.now)),at_me:intent.at_me}).collect();
        BattleRequest {encounter:waiting.index,actor:waiting.actor,tick:view.now,me,allies:view.allies.iter().map(other).collect(),enemies:view.enemies.iter().map(other).collect(),intents,target_groups,options}
    }
    /// A person's own injuries in the battle pack's words: the body is theirs to know.
    fn injury_statuses(&self,player:&Player)->Vec<InjuryStatus> {
        let Some(bridge)=self.battle.bridge.as_ref() else {return Vec::new();};
        let body=&self.battle.bodies[self.battle.species[bridge.player_species.index()].body.index()];
        player.fighting.injuries.iter().map(|injury|{
            let wound=injury.wound.map(|wound|&self.battle.wounds[usize::from(wound)]);
            InjuryStatus {part:injury.part,part_name:body.parts[usize::from(injury.part)].name.clone(),wound:wound.map(|def|def.name.clone()),severity:injury.severity,permanent:injury.permanent,
                needs_treatment:wound.is_some_and(|def|def.needs_treatment),treated:injury.treated,support_until:self.support_until(injury,player.id),open:injury.open(self.time),dressing:injury.dressing,infected:injury.infected,severable:body.parts[usize::from(injury.part)].severable,prosthetic:injury.prosthetic,limb:if injury.bare_loss() {self.links.prosthetic_for(&self.battle,injury.part)}else{None},mends:injury.mends}
        }).collect()
    }
    fn equipment(&self,id:ItemId)->EquipmentStatus {let item=&self.items[id.index()];EquipmentStatus {item:id,kind:item.kind,plus:item.plus,durability:item.durability,grade:item.grade}}
    pub(crate) fn belief_status(&self,b:&Belief)->BeliefStatus {let source=match b.source {Source::Observed=>BeliefSource::Observed,Source::Registry(location)=>BeliefSource::Registry {location},Source::Told(p)=>BeliefSource::Told {source:p},Source::Book(item)=>self.items[item.index()].author.map_or(BeliefSource::Observed,|author|BeliefSource::Guide {author,item})};BeliefStatus {retained_confidence:b.confidence,evidence:b.evidence.to_status(),fact:b.key.into(),value:b.value,confidence:b.confidence,source,learned:b.learned,last_confirmed:b.evidence.observed_at().unwrap_or(b.learned),hops:b.hops}}
    pub fn observe(&self,id:PlayerId)->Observation {let mut view=self.observe_state(id);if view.me.alive&&view.run_end.is_none(){view.opportunities=self.offer_opportunities(&view);}view}
    pub(crate) fn observe_state(&self,id:PlayerId)->Observation {self.observe_minding(id,self.players[id.index()].mind.status())}
    // Departed travelers disappear from local company, but people sharing their
    // leader's current travel can still see each other. Membership alone supplies
    // no presence: the group, location, episode, destination and timing must agree.
    fn traveling_together(&self,observer:&Player,candidate:&Player)->bool {
        let Some(activity)=observer.activity.as_ref().filter(|activity|matches!(activity.action,Action::Travel {..})) else {return false;};
        let group=observer.raid.and_then(|id| {
            let raid=&self.raids[id.index()];raid.active.then_some((raid.leader,&raid.members,candidate.raid==Some(id)))
        }).or_else(||observer.party.and_then(|id| {
            let party=&self.parties[id.index()];(party.active&&!party.suspended).then_some((party.leader,&party.members,candidate.party==Some(id)))
        }));
        let Some((leader,members,same_group))=group else {return false;};
        let shares_episode=|member:&Player|member.is_alive()&&member.body.location==observer.body.location&&member.activity.as_ref().is_some_and(|held|
            held.id==activity.id&&held.action==activity.action&&held.started==activity.started&&held.ends==activity.ends);
        same_group&&members.contains(&observer.id)&&members.contains(&candidate.id)&&shares_episode(candidate)&&shares_episode(&self.players[leader.index()])
    }
    pub(crate) fn attended_players(&self,observer:&Player)->Vec<PlayerId> {
        if !observer.is_alive() {return Vec::new();}
        let mut required:Vec<PlayerId>=Vec::new();
        if let Some(spouse)=self.spouse(observer.id) {required.push(spouse);}
        if let Some(party)=observer.party.map(|id|&self.parties[id.index()]).filter(|party|party.active&&!party.suspended) {
            required.extend(party.members.iter().copied());
        }
        if let Some(raid)=observer.raid.map(|id|&self.raids[id.index()]).filter(|raid|raid.active) {
            required.extend(raid.members.iter().copied());
        }
        required.extend(observer.relations.iter().filter(|relation|relation.friend).map(|friend|friend.to));
        let mut commitments=self.standing.commitments.reader();
        for id in observer.standing.commitments.iter().copied().chain(observer.group.map(|member|member.commitment)) {
            if !self.standing.commitments.is_pending(id.index()).expect("commitment ID is valid") {continue;}
            let commitment=commitments.get(id.index()).expect("commitment ID is valid");
            if !matches!(commitment.phase,CPhase::Proposed|CPhase::Open) {continue;}
            required.push(commitment.created_by);required.push(commitment.recipient);
            required.extend(commitment.obligations.iter().map(|obligation|obligation.who));
        }
        for id in &observer.standing.inbox {
            let message=&self.standing.messages[id.index()];
            if !message.read {required.push(message.from);}
        }
        required.sort_unstable();required.dedup();
        let travelling=matches!(observer.activity.as_ref().map(|activity|&activity.action),Some(Action::Travel {..}));
        let (mut attended_ids,strangers)=if travelling {self.company_met_on_the_road(observer,&required)} else {self.company_settled_here(observer,&required)};
        let curve=self.content.runtime.curve(CurveName::LocalAttentionStrangers).expect("local attention curve exists");
        let company=i32::try_from(attended_ids.len()+strangers.len()).expect("local company fits");
        let quota=usize::try_from(self.content.curves[curve.index()].curve.eval(company)).expect("local stranger attention must be nonnegative");
        let drawn=drawn_positions(strangers.len(),quota,||crate::rng::stream(self.seed,crate::rng::RngTag::LocalAttention,u64::from(observer.id.0),u64::from(self.time.day())));
        attended_ids.extend(drawn.into_iter().map(|position|strangers.nth(position)));attended_ids.sort_unstable();attended_ids
    }
    /// A travelling observer's company: anyone alive at their location who is not on the road, or who travels with them.
    fn company_met_on_the_road(&self,observer:&Player,required:&[PlayerId])->(Vec<PlayerId>,Strangers<'_>) {
        let mut attended_ids=Vec::new();let mut strangers=Vec::new();
        for &candidate_id in self.players_at(observer.body.location).iter() {
            let candidate=&self.players[candidate_id.index()];
            if candidate.id==observer.id||!candidate.is_alive()
                ||matches!(candidate.activity.as_ref().map(|activity|&activity.action),Some(Action::Travel {..}))&&!self.traveling_together(observer,candidate) {continue;}
            let same_group=observer.group.is_some_and(|member|candidate.group.is_some_and(|other|other.group==member.group));
            if required.binary_search(&candidate.id).is_ok()||same_group {attended_ids.push(candidate.id);}else{strangers.push(candidate.id);}
        }
        (attended_ids,Strangers::Listed(strangers))
    }
    /// A settled observer's company: everyone settled at their location. Those they must attend to are found by name,
    /// and the rest are left in place, to be counted and drawn from by position.
    fn company_settled_here(&self,observer:&Player,required:&[PlayerId])->(Vec<PlayerId>,Strangers<'_>) {
        let settled=self.settled_at(observer.body.location);
        let present=|id:&PlayerId|*id!=observer.id&&settled.binary_search(id).is_ok();
        let mut attended_ids:Vec<PlayerId>=required.iter().copied().filter(present).collect();
        if let Some(member)=observer.group {
            attended_ids.extend(self.groups[member.group.index()].members.iter().copied().filter(|id|present(id)&&self.players[id.index()].group.is_some_and(|other|other.group==member.group)));
        }
        attended_ids.sort_unstable();attended_ids.dedup();
        let mut passed_over:Vec<usize>=attended_ids.iter().chain(std::iter::once(&observer.id)).filter_map(|id|settled.binary_search(id).ok()).collect();
        passed_over.sort_unstable();
        (attended_ids,Strangers::Among {settled,passed_over})
    }
    fn party_status(&self,player:&Player)->Option<PartyStatus> {player.party.map(|id|{let party=&self.parties[id.index()];PartyStatus {id,suspended:party.suspended,next_action:self.players[party.leader.index()].activity.as_ref().map(|a|a.action.clone()),leader:party.leader,members:party.members.clone()}})}
    fn raid_status(&self,player:&Player)->Option<RaidStatus> {player.raid.map(|id|{let raid=&self.raids[id.index()];RaidStatus {id,boss:raid.boss,leader:raid.leader,members:raid.members.clone(),next_action:self.players[raid.leader.index()].activity.as_ref().map(|a|a.action.clone())}})}
    fn commitments_seen(&self,id:PlayerId)->Vec<CommitmentStatus> {
        let mut reader=self.standing.commitments.reader();
        self.guild_observed_commitments(id).into_iter().map(|id|self.standing.commitments.seen(&mut reader,id.index(),|commitment|self.commitment_status(commitment))).collect()
    }
    /// The view of `id` around a mind handed in. A decision takes the player's mind out for
    /// its own view and puts it back before the turn is applied, so that deciding copies
    /// the mind once (in the review) and not once per place it is looked at.
    pub(crate) fn observe_projection(&self,id:PlayerId,mind:MindStatus)->Observation {
        crate::allocation::phase(crate::allocation::Phase::View, || {
        let player=&self.players[id.index()];let location=player.body.location;
        let (party,raid)=(self.party_status(player),self.raid_status(player));
        let mut quests:Vec<_>=player.quests.iter().chain(&player.completed_quests).copied().collect();
        quests.sort_unstable();quests.dedup();
        let me=SelfStatus {mark:player.renown.mark,romance:self.observe_romance(id),incidents:Vec::new(),impressions:Vec::new(),fame_rung:self.fame_rung(id),registry:self.observe_registry(location),whimsy:self.observe_whimsy(player),keeps:self.observe_kept_tavern(player),group:self.observe_group(id),nerve:self.observe_nerve(id),medicine:self.observe_medicine(player),counter:self.observe_counter(player),making:self.observe_making(player),larder:self.observe_larder(player),pack:self.observe_pack(player),home:self.observe_home(player),heir:player.home.heir,leisure:self.observe_leisure(player),knowledge_sales_this_week:if player.knowledge_sales.week==calendar_week(self.time) {player.knowledge_sales.count}else{0},id,gender:player.gender,name:String::new(),alive:player.is_alive(),level:player.body.level,xp:player.body.xp,xp_next:self.content.tuning.xp_to_next(player.body.level),hp:player.body.hp,hp_max:player.body.hp_max,fatigue:player.body.fatigue,col:player.wallet,location,explored_locations:Vec::new(),weapon:player.weapon.map(|id|self.equipment(id)),armor:ArmorStatus {head:player.armor.head.map(|id|self.equipment(id)),torso:player.armor.torso.map(|id|self.equipment(id)),arms:player.armor.arms.map(|id|self.equipment(id)),legs:player.armor.legs.map(|id|self.equipment(id)),shield:player.armor.shield.map(|id|self.equipment(id))},injuries:self.injury_statuses(player),stress:player.nerve.stress,stress_shaken:if self.content.nerve.levels.len()==5 {self.nerve_threshold(id,2)} else {self.battle.bridge.as_ref().map_or(u16::MAX,|bridge|u16::try_from(self.stat(id,a2_content::stats::Stat::ShakenAt,bridge.stress_shaken).max(0)).expect("threshold fits"))},conditions:player.conditions.iter().map(|held|ConditionStatus {kind:held.kind,grade:held.grade,until:held.until}).collect(),habits:player.habits.iter().map(|known|HabitStatus {kind:known.kind,level:known.level}).collect(),sheet:crate::view::SheetView::of(&player.sheet).status(false),skills:Vec::new(),inventory:Vec::new(),party,raid,quests:quests.into_iter().map(|id|self.task_status(id,player)).collect(),policy:player.policy.clone()};
        // Whom the person attends to is read once for the crime board and the company alike.
        let attended=self.attended_players(player);
        let mut routes=Vec::new();let mut barred=Vec::new();
        let mut take_way=|edge:&a2_content::EdgeDef| {
            let to=if edge.from==location {edge.to}else if edge.to==location {edge.from}else{return;};
            if self.content.is_retired(edge.id) {return;}
            let open=self.edge_open(edge);
            if !open {
                if !edge.hidden {
                    barred.push(BarredRoute {to,by:match edge.opens {a2_content::Opens::Fallen(boss)=>Some(boss),_=>None}});
                }
                return;
            }
            if edge.hidden&&!self.knows_route(id,location,to) {return;}
            routes.push(RouteStatus {fee:if edge.minutes==0 {self.content.hub_travel_fee(location,to).expect("instant routes connect floor hubs")}else{0},to,minutes:edge.minutes});
        };
        match self.content.runtime.edges_at(location,self.content.edges.len()) {
            Some(ids)=>for edge in ids.iter().map(|id|&self.content.edges[id.index()]) {take_way(edge);},
            None=>for edge in &self.content.edges {take_way(edge);},
        }
        let show_vendors=player.is_alive()&&!(player.renown.mark!=Mark::Clear&&self.content.locations[location.index()].kind==a2_content::LocationKind::Town);
        let vendors=if show_vendors {
            let haggle=std::cell::OnceCell::new();
            let buyback=std::cell::OnceCell::new();
            let fixtures=self.fixtures();
            let build=|v:&a2_content::VendorDef|self.vendor_status_shared(v,&fixtures.shelves[v.id.index()],player,&haggle,&buyback);
            match self.content.runtime.vendors_at(location,self.content.vendors.len()) {
                Some(ids)=>ids.iter().map(|id|&self.content.vendors[id.index()]).filter(|v|!self.content.is_retired(v.id)).map(build).collect(),
                None=>self.content.vendors.iter().filter(|v|v.location==location&&!self.content.is_retired(v.id)).map(build).collect(),
            }
        } else {Vec::new()};
        let mut here=LocalPerception {crime:self.subjective_crime_among(id,&attended),location,inn:self.lodging_quote(player),players:attended.into_iter().map(|id|&self.players[id.index()]).map(|p|PerceivedPlayer {mark:p.renown.mark,rank:p.group.map(|_|self.guild_rank(p.id)),spouse:self.spouse(p.id),group:p.group.map(|member|member.group),asked_turnback:p.nerve.course.asked_turnback,nerve_band:match self.nerve_level(p.id) {0..=2=>0,3=>1,_=>2},party:p.party,raid:p.raid,player:p.id,gender:p.gender,age:p.sheet.age,level:p.body.level,weapon:p.weapon.map(|id|self.equipment(id)),missing_parts:p.fighting.injuries.iter().filter(|injury|injury.bare_loss()).filter_map(|injury|self.links.prosthetic_for(&self.battle,injury.part)).collect(),hurt:self.observe_hurt(p)}).collect(),
            vendors,
            quest_givers:self.content.quests_at(location).iter().copied().filter(|quest|!self.content.is_retired(*quest)).chain(self.errands_at(location)).map(|quest|self.task_status(quest,player)).collect(),
            landmarks:if self.content.locations[location.index()].monument {vec!["monument-of-life".into()]}else{Vec::new()},life:self.observe_life_here(player),routes,barred};
        if !player.is_alive(){here.inn=None;here.players.clear();here.vendors.clear();here.quest_givers.clear();here.landmarks.clear();here.routes.clear();here.barred.clear();}
        if player.renown.mark!=Mark::Clear&&self.content.locations[location.index()].kind==a2_content::LocationKind::Town {
            here.inn=None;here.vendors.clear();here.life.care.healer=None;
            here.life.care.practices.retain(|practice| {
                let medic=&self.players[practice.medic.index()];
                player.party.is_some_and(|party|medic.party==Some(party))||player.group.is_some_and(|member|medic.group.is_some_and(|other|other.group==member.group))
            });
        }
        let mut commitments_reader=self.standing.commitments.reader();
        let inbox=player.standing.inbox.iter().filter_map(|id|{let m=&self.standing.messages[id.index()];if m.read{return None;}let c=commitments_reader.get(m.commitment.index()).expect("commitment ID is valid");Some(InboxMessage {id:*id,from:m.from,time:m.created,content:MessageContent::Proposal(c.proposal.clone()),via:c.via,appeal:m.appeal})}).collect();
        let commitments=self.commitments_seen(player.id);
        Observation {protocol:PROTOCOL_VERSION,run_end:self.ended.as_ref().map(|end|match end {EndReason::FloorCleared {..}=>RunEnd::FloorCleared,EndReason::AllDead=>RunEnd::AllDead,EndReason::Stalled=>RunEnd::Stalled}),time:Clock {day:self.time.day(),minute_of_day:self.time.minute_of_day()},me,mind,here,last_outcome:player.last_outcome.clone(),map:MapStatus::default(),beliefs:Vec::new(),relationships:Vec::new(),inbox,commitments,opportunities:Vec::new(),failures:player.failures.clone(),battle:self.pending_battle.as_ref().filter(|waiting|waiting.player==id).map(|waiting|self.battle_request(waiting))}
        })
    }
    pub(crate) fn observe_minding(&self,id:PlayerId,mind:MindStatus)->Observation {
        self.observe_view_minding(id,mind).into_observation()
    }
    pub(crate) fn observe_view_minding(&self,id:PlayerId,mind:MindStatus)->crate::view::AgentView<'_> {
        self.borrow_projection(id,self.observe_projection(id,mind))
    }
    pub(crate) fn borrow_projection(&self,id:PlayerId,projection:Observation)->crate::view::AgentView<'_> {
        let player=&self.players[id.index()];
        crate::view::AgentView::borrowed(projection,crate::view::Own {retrieval_share:self.retrieval_share(player.id),name:player.name,map:&player.map,beliefs:&player.beliefs,incidents:player.incidents.held(),impressions:&player.impressions,relations:&player.relations,sheet:&player.sheet,slots:&player.slots,proficiency:&player.proficiency,inventory:&player.inventory,unique_items:&player.unique_items,explored_locations:&player.explored_locations},&self.content,&self.items,&self.chronicle)
    }
    pub(crate) fn borrow_frozen_projection<'a>(&'a self,id:PlayerId,projection:&'a Observation,mind:MindStatus)->crate::view::AgentView<'a> {
        let player=&self.players[id.index()];
        crate::view::AgentView::borrowed_projection(projection,mind,crate::view::Own {retrieval_share:self.retrieval_share(player.id),name:player.name,map:&player.map,beliefs:&player.beliefs,incidents:player.incidents.held(),impressions:&player.impressions,relations:&player.relations,sheet:&player.sheet,slots:&player.slots,proficiency:&player.proficiency,inventory:&player.inventory,unique_items:&player.unique_items,explored_locations:&player.explored_locations},&self.content,&self.items,&self.chronicle)
    }
    /// Minimal projection containing only the fields read by `travel_minutes_view`
    /// (`me.location`, `me.col`, `me.leisure`, and `here.routes` when `from` is the player's location).
    pub(crate) fn observe_routes_only(&self,id:PlayerId,from:LocationId)->Observation {
        let player=&self.players[id.index()];
        let location=player.body.location;
        let mut routes=Vec::new();
        if player.is_alive()&&from==location {
            let mut take_way=|edge:&a2_content::EdgeDef| {
                let to=if edge.from==location {edge.to}else if edge.to==location {edge.from}else{return;};
                if self.content.is_retired(edge.id)||!self.edge_open(edge) {return;}
                if edge.hidden&&!self.knows_route(id,location,to) {return;}
                routes.push(RouteStatus {fee:if edge.minutes==0 {self.content.hub_travel_fee(location,to).expect("instant routes connect floor hubs")}else{0},to,minutes:edge.minutes});
            };
            match self.content.runtime.edges_at(location,self.content.edges.len()) {
                Some(ids)=>for edge in ids.iter().map(|id|&self.content.edges[id.index()]) {take_way(edge);},
                None=>for edge in &self.content.edges {take_way(edge);},
            }
        }
        let me=SelfStatus {mark:player.renown.mark,romance:Default::default(),incidents:Vec::new(),impressions:Vec::new(),fame_rung:a2_protocol::FameRung::Unknown,registry:None,whimsy:Default::default(),keeps:None,group:None,nerve:Default::default(),medicine:Default::default(),counter:None,making:Default::default(),larder:Default::default(),pack:Default::default(),home:None,heir:None,leisure:self.observe_leisure(player),knowledge_sales_this_week:0,id,gender:player.gender,name:String::new(),alive:player.is_alive(),level:player.body.level,xp:player.body.xp,xp_next:0,hp:player.body.hp,hp_max:player.body.hp_max,fatigue:player.body.fatigue,col:player.wallet,location:from,explored_locations:Vec::new(),weapon:None,armor:Default::default(),injuries:Vec::new(),stress:player.nerve.stress,stress_shaken:u16::MAX,conditions:Vec::new(),habits:Vec::new(),sheet:SheetStatus {background:player.sheet.background,age:player.sheet.age,comfort_food:player.sheet.comfort_food,budget:0,traits:Vec::new()},skills:Vec::new(),inventory:Vec::new(),party:None,raid:None,quests:Vec::new(),policy:player.policy.clone()};
        let here=LocalPerception {crime:Default::default(),location:from,inn:None,players:Vec::new(),vendors:Vec::new(),quest_givers:Vec::new(),landmarks:Vec::new(),life:LocalLife {tavern:None,soup_kitchens:Vec::new(),counters:Vec::new(),care:Default::default(),weather:a2_base::Weather::Clear,waters:Vec::new(),market:None,housing:Default::default(),stations:Vec::new(),leisure:Default::default(),game:Vec::new(),songs:Vec::new()},routes,barred:Vec::new()};
        Observation {protocol:PROTOCOL_VERSION,run_end:None,time:Clock {day:self.time.day(),minute_of_day:self.time.minute_of_day()},me,mind:Default::default(),here,last_outcome:None,map:MapStatus::default(),beliefs:Vec::new(),relationships:Vec::new(),inbox:Vec::new(),commitments:Vec::new(),opportunities:Vec::new(),failures:Vec::new(),battle:None}
    }
    /// Someone standing by, by what is known of them without looking them over: their wounds, their bearing, what they carry and who they are to others are left out.
    fn recognized(&self,p:&Player)->PerceivedPlayer {
        PerceivedPlayer {mark:p.renown.mark,rank:None,spouse:None,group:p.group.map(|member|member.group),asked_turnback:false,nerve_band:0,party:p.party,raid:p.raid,player:p.id,gender:p.gender,age:p.sheet.age,level:p.body.level,weapon:None,missing_parts:Vec::new(),hurt:Default::default()}
    }
    /// The view of `id` with only what matching an offer reads of it: who is near, what is promised, held and known, the ways out and what a
    /// town pays for materials. `storylet::matches_on_offer_look` says which storylets are matched on it; any other needs a whole look.
    pub(crate) fn observe_for_offer(&self,id:PlayerId,mind:MindStatus)->Observation {
        let player=&self.players[id.index()];
        let mut view=self.observe_routes_only(id,player.body.location);
        view.mind=mind;view.commitments=self.commitments_seen(id);
        let me=&mut view.me;
        me.party=self.party_status(player);me.raid=self.raid_status(player);me.weapon=player.weapon.map(|id|self.equipment(id));me.nerve=self.observe_nerve(id);
        me.making=MakingStatus {stocks:player.making.stocks,parts:player.making.parts,recipes:player.making.recipes.clone(),..Default::default()};
        let here=&mut view.here;
        here.players=self.attended_players(player).into_iter().map(|id|self.recognized(&self.players[id.index()])).collect();
        here.life.weather=self.weather;here.life.market=self.observe_market(player);
        view
    }
    /// A commitment as its parties see it. Of one that is over this is all from the record: only what is still offered is looked at.
    fn commitment_status(&self,c:&Commitment)->CommitmentStatus {
        let state=match c.phase {CPhase::Proposed=>CommitmentState::Proposed,CPhase::Refused=>CommitmentState::Refused,CPhase::Expired=>CommitmentState::Expired,CPhase::Open=>CommitmentState::Active,CPhase::Closed=>if c.obligations.iter().any(|o|matches!(o.status,OStatus::Broken(_))){CommitmentState::Broken}else if c.obligations.iter().any(|o|o.status==OStatus::Withdrawn){CommitmentState::Withdrawn}else{CommitmentState::Kept}};CommitmentStatus {id:c.id,proposer:c.created_by,recipient:c.recipient,proposal:c.proposal.clone(),state,offered_items:self.offered_items(c),window:Some(c.window.clone()),location:c.location,obligations:c.obligations.iter().map(|o|ObligationStatus {player:o.who,duty:match &o.duty {Duty::GuildBacking {group,challenger}=>ObligationDuty::GuildBacking {group:*group,challenger:*challenger},Duty::GuildPact {group}=>ObligationDuty::GuildPact {group:*group},Duty::Membership(group)=>ObligationDuty::Membership {group:*group},Duty::Dues {group,amount}=>ObligationDuty::Dues {group:*group,amount:*amount},Duty::BePresent=>ObligationDuty::Attend,Duty::Give(b)=>ObligationDuty::Give {goods:b.clone()},Duty::Make {recipe,item}=>ObligationDuty::Make {recipe:*recipe,item:*item},Duty::Deliver=>ObligationDuty::Deliver,Duty::ReturnItem(item)=>ObligationDuty::Return {item:*item},Duty::Pay(amount)=>ObligationDuty::Give {goods:Bundle {goods:vec![Good::Col {amount:*amount}]}}},state:match o.status {OStatus::Pending=>ObligationState::Pending,OStatus::Met=>ObligationState::Kept,OStatus::Broken(_)=>ObligationState::Broken,OStatus::Withdrawn=>ObligationState::Withdrawn,OStatus::Void=>ObligationState::Cancelled}}).collect()}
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
        let mut ids:Vec<_>=bundles.into_iter().flat_map(|bundle|&bundle.goods).filter_map(|good|if let Good::Item {item}=good{Some(*item)}else{None}).collect();
        if let Proposal::Commission {item:Some(item),..}|Proposal::Loan {item,..}=proposal{ids.push(*item);}
        ids.sort_unstable();ids.dedup();
        ids.into_iter().map(|id|{
            let item=&self.items[id.index()];
            let mut facts:Vec<_>=item.facts.iter().map(|belief|belief.key).collect();facts.sort_unstable();facts.dedup();
            OfferedItem {item:id,kind:item.kind,plus:item.plus,durability:item.durability,facts:facts.into_iter().map(Into::into).collect(),author:item.author}
        }).collect()
    }
    #[cfg(test)]
    fn vendor_status(&self,vendor:&a2_content::VendorDef,player:&Player)->VendorStatus {
        self.vendor_status_shared(vendor,&self.fixtures().shelves[vendor.id.index()],player,&std::cell::OnceCell::new(),&std::cell::OnceCell::new())
    }
    fn vendor_status_shared(&self,vendor:&a2_content::VendorDef,shelf:&[(ItemKindId,u32,u32)],player:&Player,haggle:&std::cell::OnceCell<i32>,buyback_cache:&std::cell::OnceCell<Vec<BuybackQuote>>)->VendorStatus {
        // Every price quoted is this person's own: what the vendor would charge or pay them.
        // The player is frozen for all quotes. Evaluate haggling at the first price
        // so an empty quote list does not read stats or introduce a failure.
        let quote=|price,sign|crate::conditions::haggled(price,*haggle.get_or_init(||self.stat(player.id,a2_content::stats::Stat::Haggle,0)),self.content.tuning.haggle_step,sign);
        // What the vendor pays is haggled by the same points, read once for every quote.
        let sale=|kind|self.npc_sale_unit_price_haggled(player.id,kind,*haggle.get_or_init(||self.stat(player.id,a2_content::stats::Stat::Haggle,0)));
        let buyback=buyback_cache.get_or_init(|| {
            let mut kinds:Vec<_>=player.inventory.keys().copied().chain(player.unique_items.iter().map(|id|self.items[id.index()].kind)).collect();
            kinds.sort_unstable();kinds.dedup();
            kinds.into_iter().map(|kind|BuybackQuote {kind,unit_price:sale(kind)}).collect()
        }).clone();
        let mut services=Vec::new();
        for &item in &player.unique_items {
            let instance=&self.items[item.index()];let definition=&self.content.items[instance.kind.index()];
            let wears=definition.durability>0&&matches!(definition.kind,a2_content::ItemKind::Weapon|a2_content::ItemKind::Armor);
            if wears {services.push(NpcServiceQuote::Repair {item,fee:u32::from(self.content.tuning.npc_repair_fee)});}
            if definition.kind!=a2_content::ItemKind::Weapon{continue;}
            // A shop's smith quotes only the tempering it would do: nothing rare, and nothing past what the piece can take.
            if vendor.smith&&let Some(plus)=instance.plus.checked_add(1)&&let Ok(recipe)=self.shop_tempering(player.id,item,plus)&&let a2_content::Made::Tempering {success,..}=recipe.makes {
                let chance=a2_base::fixed::mul_div(i64::from(success.get()),i64::from(self.content.tuning.npc_success_multiplier),1000);
                services.push(NpcServiceQuote::Upgrade {item,plus,fee:u32::from(self.content.tuning.npc_upgrade_fee),recipe:recipe.id,success:a2_base::Permille::new(i32::try_from(chance).expect("chance fits"))});
            }
        }
        VendorStatus {vendor:vendor.id,stock:shelf.iter().map(|&(item,asked,paid)|VendorStock {kind:item,buy_price:quote(asked,-1),sell_price:if player.renown.mark==Mark::Clear {quote(paid,1)}else{sale(item)}}).collect(),buyback,services}
    }
    /// Whether a person has any notion of a way between two places: it is on their map, or they believe in one.
    pub(crate) fn knows_route(&self,player:PlayerId,from:LocationId,to:LocationId)->bool {if self.edge_between(from,to).is_some_and(|edge|self.players[player.index()].map.has_way(edge.id)){return true;}let Some(kind)=self.content.runtime.fact(FactName::Route) else{return false;};self.players[player.index()].beliefs.iter().any(|b|b.key.kind==kind&&((b.key.a==u32::from(from.0)&&b.key.b==u32::from(to.0))||(b.key.b==u32::from(from.0)&&b.key.a==u32::from(to.0)))&&b.confidence>a2_base::Permille::ZERO)}
    /// An event told in its kind's words, short of its reasons: the place, the words only
    /// some kinds of event have, each role by the names of who filled it, and each typed
    /// field by what it names. `{reasons}` is left for whoever tells it, since not everyone
    /// may know them. This is the one reading of a chronicle template; a journal and a
    /// history both say an event through it.
    pub fn event_words(&self,event:&ChronicleEvent)->String {
        let kind=&self.content.chronicle_kinds[event.kind.index()];let content=&self.content;
        // A world with no words tells an event as its kind's name.
        let Some(sentence)=self.telling.sentence(kind.id) else {return kind.name.clone();};
        let mut text=Self::counted_nouns(kind,event,Self::optional_clauses(sentence,kind,event));
        text=text.replace("{loc}",&content.locations[event.location.index()].name);
        let mut actors=event.actors.iter().map(|&id|self.player_name(id));
        for role in &kind.schema.roles {
            let said=match role.value_type {
                a2_content::ChronicleValueType::Group {..}=>{
                    let names:Vec<&str>=actors.by_ref().collect();
                    Self::people_listed(&names)
                }
                // An optional role nobody filled is the world's own doing.
                _=>actors.next().unwrap_or("nobody").to_owned(),
            };
            text=text.replace(&format!("{{{}}}",role.name),&said);
        }
        // A kind's own words are words for its first number, so they are read before that field
        // is said as what it plainly names, and after every other field is.
        let fields=|text:&mut String,first:bool|for field in kind.schema.fields.iter().filter(|field|first==(field.slot==a2_content::ChronicleFieldSlot::Value)) {
            // A number the pack gives words for, one value at a time (`item-transferred-destination-3`), is told in them.
            let counted=|raw:i32|self.number_words(&kind.name,&field.name,raw).unwrap_or_else(||a2_base::prose::grouped(i64::from(raw)));
            let typed=|raw:i32|if kind.name=="group-loot-changed"&&field.name=="policy" {a2_base::GroupLoot::ALL[usize::try_from(raw).expect("loot code is nonnegative")].name().replace('-'," ")}else if kind.name=="group-left"&&field.name=="reason" {a2_protocol::GroupLeaveReason::ALL[usize::try_from(raw).expect("departure code is nonnegative")].words().to_owned()}else if kind.name=="crop-lost"&&field.name=="cause" {a2_content::CropLoss::ALL[usize::try_from(raw).expect("a loss is nonnegative")].words().to_owned()}else {match field.value_type {
                // An offer is told in its own sentence, with the people who made it in its places.
                a2_content::ChronicleValueType::Id(a2_content::ChronicleDomain::Storylet)=>self.offer_words(raw,&event.actors).or_else(||self.domain_words(a2_content::ChronicleDomain::Storylet,raw)).unwrap_or_else(||panic!("chronicle `{}` field `{}` names an unknown storylet id {raw}",kind.name,field.name)),
                a2_content::ChronicleValueType::Id(domain)=>self.domain_words(domain,raw).unwrap_or_else(||panic!("chronicle `{}` field `{}` names an unknown {} id {raw}",kind.name,field.name,domain.name())),
                _=>counted(raw),
            }};
            let said=match field.slot {
                a2_content::ChronicleFieldSlot::Item|a2_content::ChronicleFieldSlot::ItemKind=>event.item.map(|item|content.items[self.items[item.index()].kind.index()].name.clone()),
                a2_content::ChronicleFieldSlot::Commitment=>event.commitment.map(|id|self.promise_words(id)),
                a2_content::ChronicleFieldSlot::Fact=>event.fact.map(|fact|self.fact_words(fact)),
                a2_content::ChronicleFieldSlot::Value=>Some(typed(event.value)),
                a2_content::ChronicleFieldSlot::Second=>event.second.map(typed),
            };
            // A template may only name an optional field in words that read without it.
            *text=text.replace(&format!("{{{}}}",field.name),&said.unwrap_or_else(||"nothing".to_owned()));
        };
        fields(&mut text,false);
        if text.contains("{injury}") {text=text.replace("{injury}",&crate::bridge::injury_words(&self.battle,event.value));}
        let named=|value:i32|usize::try_from(value).expect("a chronicle id is nonnegative");
        if text.contains("{fish}") {text=text.replace("{fish}",&content.items[named(event.value)].name);}
        if text.contains("{trap}") {text=text.replace("{trap}",&content.traps.get(named(event.value)).and_then(|trap|content.trap_kind(trap.kind)).map_or_else(||"trap".to_owned(),|kind|kind.title.to_lowercase()));}
        if text.contains("{room}") {text=text.replace("{room}",&content.hidden_rooms[named(event.value)].name.replace('-'," "));}
        if text.contains("{recipe}") {text=text.replace("{recipe}",&content.recipe_word(event.value));}
        for (token,scale) in [("{gear-grade}",a2_content::runtime::ScaleName::GearGrade),("{fare-grade}",a2_content::runtime::ScaleName::FareGrade)] {if text.contains(token) {text=text.replace(token,content.grade_word(scale,event.value));}}
        crate::life::leisure_words(content,&mut text,event.value);
        crate::life::lots::lot_words(self,event,&mut text);
        text=self.making_words(event,text);
        fields(&mut text,true);
        // A number said without its sign (`{+plus}`), for a clause that has already said which way it went.
        for field in kind.schema.fields.iter().filter(|field|field.value_type==a2_content::ChronicleValueType::Number) {
            let raw=match field.slot {a2_content::ChronicleFieldSlot::Value=>Some(event.value),a2_content::ChronicleFieldSlot::Second=>event.second,_=>None};
            if let Some(raw)=raw {
                text=text.replace(&format!("{{+{}}}",field.name),&a2_base::prose::grouped(i64::from(raw.unsigned_abs())));
            }
        }
        text=text.replace("{value}",&a2_base::prose::grouped(i64::from(event.value)));
        if let Some(id)=event.item{text=text.replace("{item}",&content.items[self.items[id.index()].kind.index()].name);}
        // A template cannot know the sound of the noun it is given, so "a" is settled here.
        a2_base::prose::agree_articles(&text)
    }
    /// The kind's template with each clause `{?name, words}` kept as `, words` when what it
    /// names is there and left out when it is not, and each clause `{!name words}` kept when
    /// it is not, so that a sentence need not say that nothing happened ("easing 0 points of
    /// strain") or that someone was nobody. A number is there when it is not zero; an optional
    /// role, item, promise, fact or second number when the event recorded it. `{>name words}`
    /// and `{<name words}` are kept for a number above and below zero, so that a gain and a
    /// loss are not told in one breath. A clause may hold clauses of its own.
    pub fn optional_clauses(sentence:&str,kind:&a2_content::ChronicleKindDef,event:&ChronicleEvent)->String {
        let mut rest=sentence;let mut text=String::with_capacity(rest.len());
        while let Some(open)=["{?","{!","{<","{>"].iter().filter_map(|opener|rest.find(opener)).min() {
            text.push_str(&rest[..open]);
            let sign=rest[open+1..].chars().next().expect("an opener was found");
            let tail=&rest[open+2..];
            let name_end=tail.find(|letter:char|!(letter.is_ascii_alphanumeric()||letter=='-'||letter=='_')).unwrap_or_else(||panic!("chronicle `{}` has an unclosed optional clause",kind.name));
            let name=&tail[..name_end];
            // The clause runs to the brace that closes it; the fields it names are in braces of their own.
            let (mut depth,mut close)=(1usize,None);
            for (at,letter) in tail[name_end..].char_indices() {
                match letter {'{'=>depth+=1,'}'=>{depth-=1;if depth==0 {close=Some(name_end+at);break;}},_=>{}}
            }
            let close=close.unwrap_or_else(||panic!("chronicle `{}` has an unclosed optional clause",kind.name));
            let field=kind.schema.fields.iter().find(|field|field.name==name);
            // The number a `<` or `>` clause tells the sign of.
            let number=field.and_then(|field|match field.slot {a2_content::ChronicleFieldSlot::Value=>Some(event.value),a2_content::ChronicleFieldSlot::Second=>Some(event.second.unwrap_or(0)),_=>None});
            let there=match sign {
                '<'=>number.unwrap_or_else(||panic!("chronicle `{}` clause `{name}` is not a number field",kind.name))<0,
                '>'=>number.unwrap_or_else(||panic!("chronicle `{}` clause `{name}` is not a number field",kind.name))>0,
                _=>{
                    let present=if let Some(at)=kind.schema.roles.iter().position(|role|role.name==name) {
                        event.actors.len()>at
                    } else {
                        let field=field.unwrap_or_else(||panic!("chronicle `{}` clause names no role or field `{name}`",kind.name));
                        match field.slot {
                            a2_content::ChronicleFieldSlot::Value=>event.value!=0,
                            // A second that names something (a home, a cause) is there when it was recorded, whatever its number: the first of anything is 0.
                            a2_content::ChronicleFieldSlot::Second=>event.second.is_some_and(|number|number!=0||matches!(field.value_type,a2_content::ChronicleValueType::Id(_))),
                            a2_content::ChronicleFieldSlot::Item|a2_content::ChronicleFieldSlot::ItemKind=>event.item.is_some(),
                            a2_content::ChronicleFieldSlot::Commitment=>event.commitment.is_some(),
                            a2_content::ChronicleFieldSlot::Fact=>event.fact.is_some(),
                        }
                    };
                    present==(sign=='?')
                }
            };
            if there {text.push_str(&Self::optional_clauses(&tail[name_end..close],kind,event));}
            rest=&tail[close+1..];
        }
        text.push_str(rest);text
    }
    /// Each `{#field one|many}` in `text` said as the number and the noun that agrees with
    /// it: "1 fight", "2 fights". `value` names the event's first number whatever the kind
    /// calls it.
    pub fn counted_nouns(kind:&a2_content::ChronicleKindDef,event:&ChronicleEvent,text:String)->String {
        let mut rest=text.as_str();let mut out=String::with_capacity(rest.len());
        while let Some(open)=rest.find("{#") {
            out.push_str(&rest[..open]);
            let close=open+rest[open..].find('}').unwrap_or_else(||panic!("chronicle `{}` has an unclosed counted noun",kind.name));
            let (name,words)=rest[open+2..close].split_once(' ').unwrap_or_else(||panic!("chronicle `{}` counted noun needs a field and its words",kind.name));
            let (one,many)=words.split_once('|').unwrap_or_else(||panic!("chronicle `{}` counted noun `{name}` needs a singular and a plural",kind.name));
            let number=if name=="value" {event.value} else {
                let field=kind.schema.fields.iter().find(|field|field.name==name).unwrap_or_else(||panic!("chronicle `{}` counted noun names no field `{name}`",kind.name));
                match field.slot {a2_content::ChronicleFieldSlot::Value=>event.value,a2_content::ChronicleFieldSlot::Second=>event.second.unwrap_or(0),_=>panic!("chronicle `{}` counted noun `{name}` is not a number field",kind.name)}
            };
            out.push_str(&format!("{number} {}",if number==1 {one} else {many}));
            rest=&rest[close+1..];
        }
        out.push_str(rest);out
    }
    pub fn journal(&self,player:PlayerId)->Vec<JournalEntry> {self.journal_from(player,0)}
    /// What the player knows of the events recorded since there were `from` of them.
    pub fn journal_from(&self,player:PlayerId,from:usize)->Vec<JournalEntry> {
        let mut causes=self.chronicle.reader();
        self.chronicle.held(from..).filter(|event|self.event_known(event,player)&&!self.truth_diagnostic(event.kind)).map(|event|{let event=event.as_ref();
            let kind=&self.content.chronicle_kinds[event.kind.index()];
            // A person's reasons are their own: only whoever an event is first of reads them.
            // A reason may point at the event that moved them; the pointer is an index into the whole record,
            // so it is shown only when the reader knows that event.
            let reasons=if event.actors.first()==Some(&player){event.reasons.iter().filter(|reason|match &reason.reference {ReasonRef::Event(cause)=>self.event_known(causes.get(cause.index()).expect("a recorded cause is held"),player),_=>true}).cloned().collect()}else{Vec::new()};
            let said:Vec<_>=reasons.iter().filter_map(|reason|self.journal_reason(reason)).collect();let words=self.event_words(event);
            let text=if said.is_empty() {Self::without_reasons(&words)} else {words.replace("{reasons}",&said.join(", "))};
            assert!(!text.contains('{')&&!text.contains('}'),"unresolved chronicle template {}: {text}",kind.name);
            JournalEntry {event:event.id,time:event.time,kind:kind.id,text,participants:event.actors.clone(),reasons}
        }).collect()
    }
    /// A kind's sentence as it is told when there are no reasons to give: the colon or the
    /// brackets that would have introduced them are gone with them.
    pub fn without_reasons(sentence:&str)->String {sentence.replace(" ({reasons})","").replace(": {reasons}","")}
    /// What the player knows of the events since `day` began.
    pub fn journal_since(&self,player:PlayerId,day:u32)->Vec<JournalEntry> {
        // The first resident event of the day, unless the day began among the sealed ones.
        let from=self.chronicle.partition_point(|event|event.time.day()<day);
        let from=if self.chronicle.is_sealed()&&from==self.chronicle.first_recent() {0} else {from};
        let mut told=self.journal_from(player,from);told.retain(|entry|entry.time.day()>=day);told
    }
    pub(crate) fn offer_available(&self,offer:&Opportunity)->bool {!self.offer_rests(offer.storylet,&offer.cast)}
    /// Whether a storylet was taken up with this cast too short a while ago to be offered to it again.
    pub(crate) fn offer_rests(&self,storylet:StoryletId,with:&[PlayerId])->bool {
        let mut cast=[u32::MAX;4];for (slot,player) in with.iter().take(4).enumerate(){cast[slot]=player.0;}
        self.storylet_cooldowns.get(&(storylet,cast)).is_some_and(|until|*until>self.time)
    }
    pub(crate) fn offer_opportunities(&self,view:&Observation)->Vec<Opportunity> {
        self.offer_opportunities_view(&crate::view::AgentView::from_observation(view))
    }
    pub(crate) fn offer_opportunities_view(&self,view:&crate::view::AgentView<'_>)->Vec<Opportunity> {
        crate::storylet::offers_view(view,&self.content,self.seed).into_iter().filter(|offer|self.offer_available(offer)).map(|offer|self.offered_in_words(offer)).collect()
    }
    pub(crate) fn counted_offer_opportunities_view_cached(&self,view:&crate::view::AgentView<'_>,diagnostics:&crate::instrumentation::DecisionTallies,cache:&crate::agent::DeliberationCache)->Vec<Opportunity> {
        let counted=|rests:bool|{diagnostics.note(crate::instrumentation::Stage::OfferCooldown,None,if rests {Err(crate::instrumentation::Reason::Duplicate)}else{Ok(())});rests};
        crate::storylet::offers_counted_view_cached(view,&self.content,self.seed,diagnostics,cache,&|storylet,cast|self.offer_rests(storylet,cast)&&counted(true)).into_iter().filter(|offer|!counted(self.offer_rests(offer.storylet,&offer.cast))).map(|offer|self.offered_in_words(offer)).collect()
    }
    /// An offer as it is shown: its description is the words of the template its storylet presents itself as,
    /// or that template's name where the world has no words.
    fn offered_in_words(&self,mut offer:Opportunity)->Opportunity {
        if let Some(template)=self.telling.template(&offer.description) {offer.description=template.text.clone();}
        offer
    }
    /// A reason as its own person reads it. One that only points at another event has no words here.
    fn journal_reason(&self,reason:&Reason)->Option<String> {
        let description=match &reason.reference {
            ReasonRef::Consideration {name,..}=>name.clone(),
            ReasonRef::Belief(fact)=>format!("belief {}({},{})",fact.kind.0,fact.a,fact.b),
            ReasonRef::Memory {about,slot}=>format!("memory of {} (slot {})",self.player_name(*about),slot),
            ReasonRef::Commitment(id)=>format!("commitment {}",id.0),
            ReasonRef::Event(_)=>return None,
            ReasonRef::Trait(kind)=>self.content.traits[kind.index()].name.clone(),
            ReasonRef::Appeal(by)=>format!("how {} put it",self.player_name(*by)),
            ReasonRef::Condition(kind)=>format!("being {}",self.content.conditions[kind.index()].title.to_lowercase()),
            ReasonRef::Impression {impression,about}=>format!("holding {} to be {}",self.player_name(*about),self.content.impressions[impression.index()].says),
            ReasonRef::ExpectedAnswer {of,..}=>format!("how {} had answered them before",self.player_name(*of)),
        };
        Some(format!("{description} {:+}",reason.weight))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;

    #[test]
    fn battle_projection_preserves_local_status_and_observed_source_boundaries() {
        use a2_battle::{AbilityId, AbilityInstanceId, ActorId, BodyPlanId, CueId, SourceGeneration, PartId, StatusId};
        use a2_battle::perception::{CombatView, LegalIntent, ObservedIntent, PartStatus};
        use a2_battle::record::{ActionSource, Condition};
        let mut world=crate::combat::tests::fixture(1);
        let species=world.battle.bridge.as_ref().unwrap().player_species;
        let mut body=world.battle.bodies[world.battle.species[species.index()].body.index()].clone();
        body.parts[0].name="own mounted part".into();
        let actual_body=BodyPlanId(u16::try_from(world.battle.bodies.len()).unwrap());
        std::sync::Arc::make_mut(&mut world.battle).bodies.push(body.clone());
        let source=ActionSource {instance:AbilityInstanceId(7),generation:SourceGeneration(0),clock:2,part:Some(PartId(0)),hands:2};
        let mut view=CombatView {now:10,..CombatView::default()};
        view.me.species=species;view.me.body=actual_body;
        view.me.parts=vec![Condition::Sound;body.parts.len()];view.me.parts[0]=Condition::Wounded;
        view.me.part_statuses=vec![PartStatus {status:StatusId(0),part:PartId(0),stacks:2,until:17},PartStatus {status:StatusId(0),part:PartId(1),stacks:1,until:0}];
        view.legal=vec![LegalIntent {instance:source.instance,generation:source.generation,source,ability:AbilityId(0),target:None}].try_into().unwrap();
        let observed=ObservedIntent {source:ActorId(1),detail:Some(source.observed()),clock:Some(source.clock),cue:CueId(0),specificity:3,ability:Some(AbilityId(0)),at_me:true,eta:Some(20),timed:10,seen:10};
        view.intents=vec![observed,ObservedIntent {detail:Some(a2_battle::record::ObservedActionSource {part:None,..source.observed()}),..observed},ObservedIntent {detail:None,clock:None,specificity:1,ability:None,..observed}];
        let waiting=PendingBattle {player:PlayerId(0),episode:EpisodeId(0),index:0,actor:0,view:Box::new(view),party:vec![PlayerId(0)]};
        let request=world.battle_request(&waiting);
        assert!(request.me.statuses.is_empty(),"local status facts stay out of body status predicates");
        assert_eq!((request.me.part_statuses[0].part_name.as_str(),request.me.part_statuses[0].stacks,request.me.part_statuses[0].ends_in),("own mounted part",2,Some(7)));
        assert_eq!(request.me.part_statuses[1].ends_in,None);
        assert_eq!(request.me.hurt_parts[0].name,"own mounted part");
        let own=&request.options[0].sources[0];
        assert_eq!((own.instance,own.generation,own.clock,own.part,own.hands),(7,0,2,Some(0),2));
        assert_eq!(own.part_name.as_deref(),Some("own mounted part"));
        let remote=request.intents[0].detail.as_ref().unwrap();
        // Exhaustive projection shape: adding a private inventory field breaks this check.
        let a2_protocol::BattleObservedActionSource {clock,part,hands}=remote;
        assert_eq!((*clock,*part,*hands),(2,Some(0),2));
        assert_eq!(request.intents[1].detail.as_ref().unwrap().part,None);
        assert_eq!(request.intents[2].detail,None,"causal identity cannot recover an unread source");
        assert_eq!(request.intents[2].clock,None,"a concealed source has no public clock identity");
    }

    #[test]
    fn maximum_owned_offers_share_targets_and_submit_the_exact_large_instance() {
        use a2_battle::{ids::*,pack::*,setup::*,Battle,Step,TargetSpec};
        use a2_battle::perception::{LegalGroup,Perceived};
        let mut world=crate::combat::tests::fixture(2);
        let species=world.battle.bridge.as_ref().unwrap().player_species;let body=world.battle.species[species.index()].body;
        let mounted=world.battle.bodies[body.index()].parts.iter().position(|part|!part.slots.is_empty()).unwrap();let slot=world.battle.bodies[body.index()].parts[mounted].slots[0];
        let pack=std::sync::Arc::make_mut(&mut world.battle);pack.rules.opening_ticks=0;pack.core.flee=None;pack.core.surrender=None;pack.species[species.index()].equipment.clear();pack.species[species.index()].abilities.clear();
        let family=FamilyId(u8::try_from(pack.families.len()).unwrap());let first=u16::try_from(pack.abilities.len()).unwrap();
        let abilities:Vec<_>=(0..300).map(|at|AbilityId(first+at)).collect();
        for (at,&id) in abilities.iter().enumerate() {assert_eq!(id.index(),pack.abilities.len());pack.abilities.push(AbilityDef {name:format!("bounded-source-{at}"),target:TargetKind::Enemy,startup:1,recovery:100,cooldown:100,charges:3,effects:vec![Effect::Damage(DamageSpec {power:Power::Weapon,scale:1000,accuracy:10000,channel:Some(ChannelId(0)),penetration:0,unavoidable:false,guard_damage:0,local_tissues:Vec::new(),local_tags:Vec::new(),on_hit:Vec::new(),on_contact:Vec::new(),on_guard:Vec::new(),on_miss:Vec::new()})],..Default::default()});}
        pack.families.push(FamilyDef {name:"bounded-source-family".into(),abilities});let equipment=EquipmentId(u16::try_from(pack.equipment.len()).unwrap());
        pack.equipment.push(EquipmentDef {name:"bounded-source-piece".into(),slot,kind:EquipKind::Weapon(WeaponDef {family,power:100,hands:0,channel:ChannelId(0),..Default::default()}),integrity:100,natural:true,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),mirrors:None});
        world.battle_fp=world.battle.fingerprint();
        let mut actors:Vec<_>=(0..2).map(|raw|{let mut actor=world.combatant(PlayerId(raw),ActorId(raw as u16),false,&[]);actor.side=SideId(raw as u8);actor}).collect();
        for actor in &mut actors {actor.equipment.clear();actor.build=Build::default();actor.consumables.clear();actor.qualities.clear();}
        actors[0].equipment=(0..256).map(|raw|Equipped {equipment,slot,part:Some(PartId(mounted as u8)),quality:if raw==255 {1500}else{500},integrity:100,provenance:raw,visor_open:false}).collect();
        let setup=Setup {seed:7,limits:Limits {max_events:5000,max_ticks:3},arena:Arena {bands:1,..Default::default()},sides:vec![SideSetup {id:SideId(0),objective:Objective::Kill,orders:Vec::new()},SideSetup {id:SideId(1),objective:Objective::Kill,orders:Vec::new()}],combatants:actors,script:Vec::new(),opening:None};
        let mut battle=Battle::try_new(&world.battle,&setup,Recorder::Log).unwrap();let Step::Need(choice)=battle.advance() else {panic!("first actor chooses");};assert_eq!(choice.actor,ActorId(0));
        let selected=choice.view.legal_intent(AbilityInstanceId(76799),Some(ActorId(1))).unwrap();assert_eq!(battle.state().actors[0].abilities[selected.instance.index()].via,Some(255));
        let power=world.battle.core.power.map_or(1000,|stat|battle.state().actors[0].stats[stat.index()]);let expected_force=a2_battle::num::pm(a2_battle::num::pm(150,power),world.battle.species[species.index()].damage_scale);
        let native_snapshot=battle.snapshot();let mut view=choice.view;
        view.anatomy.clear();for source in &mut view.legal.sources {source.group=if source.ability==world.battle.core.wait {1}else{0};source.anatomy=None;}
        view.legal.groups=vec![LegalGroup {targets:(1..=u16::MAX).map(|raw|Some(ActorId(raw))).collect()},LegalGroup {targets:vec![None]}];
        let other=view.enemies[0].clone();view.enemies=(1..=u16::MAX).map(|raw|Perceived {id:ActorId(raw),..other.clone()}).collect();view.allies.clear();view.validate(&world.battle).unwrap();assert!(view.legal.len()>u64::from(u32::MAX));
        world.pending_battle=Some(PendingBattle {player:PlayerId(0),episode:EpisodeId(0),index:0,actor:0,view:Box::new(view),party:vec![PlayerId(0),PlayerId(1)]});
        let request=world.battle_request(world.pending_battle.as_ref().unwrap());assert_eq!(request.target_groups.len(),2);assert_eq!(request.target_groups.iter().map(Vec::len).sum::<usize>(),usize::from(u16::MAX)+1);assert_eq!(request.options.iter().map(|option|option.sources.len()).sum::<usize>(),76801);
        let option=request.options.iter().position(|option|option.sources.iter().any(|source|source.instance==76799)).unwrap();
        assert_eq!(world.battle_move(u32::try_from(option).unwrap(),76799,Some(1),None),Ok(()));let input=world.battle_inputs.last().unwrap();assert_eq!(input.intent.instance,selected.instance);assert_eq!(input.intent.targets,TargetSpec::Actors(vec![ActorId(1)]));
        let mut resumed=Battle::restore(&world.battle,&native_snapshot);resumed.submit(ActorId(0),input.intent.clone()).unwrap();assert_eq!(resumed.state().actors[0].abilities[selected.instance.index()].ready_at,100);
        let outcome=resumed.run(&mut a2_battle::Doctrine::new(&world.battle));assert_eq!(outcome.impacts[0].force,expected_force,"the submitted large selector retains its actual equipment power and the person's strength");
    }

    fn shipped_kind_with(name:&str)->a2_content::ChronicleKindDef {
        a2_content::ChronicleKindDef {id:a2_base::ids::ChronicleKindId(0),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:Vec::new()}
    }
    fn event_with(value:i32,second:Option<i32>)->ChronicleEvent {
        ChronicleEvent {id:a2_base::ids::EventId(0),time:SimTime(0),kind:a2_base::ids::ChronicleKindId(0),actors:Vec::new(),location:a2_base::ids::LocationId(0),reasons:Vec::new(),item:None,commitment:None,value,expedition:None,fact:None,second}
    }

    #[test]
    fn a_clause_is_told_only_when_its_number_is_not_zero() {
        let kind=shipped_kind_with("moment-found");
        let sentence=crate::tests::shipped_sentence("moment-found");
        let told=|eased|World::counted_nouns(&kind,&event_with(0,Some(eased)),World::optional_clauses(&sentence,&kind,&event_with(0,Some(eased))));
        assert!(!told(0).contains("easing")&&told(0).ends_with("{moment}."),"nothing eased is not told: {}",told(0));
        assert!(told(1).ends_with("{moment}, easing 1 point of strain."),"{}",told(1));
        assert!(told(40).ends_with("{moment}, easing 40 points of strain."),"{}",told(40));
    }

    #[test]
    fn a_counted_noun_agrees_with_its_number() {
        let kind=shipped_kind_with("hunt-episode");
        let sentence=crate::tests::shipped_sentence("hunt-episode");
        let told=|wins|World::counted_nouns(&kind,&event_with(wins,None),World::optional_clauses(&sentence,&kind,&event_with(wins,None)));
        assert!(told(1).contains("winning 1 fight ("),"{}",told(1));
        assert!(told(0).contains("winning 0 fights ("),"{}",told(0));
        assert!(told(7).contains("winning 7 fights ("),"{}",told(7));
    }

    fn haggling_world(flat:i16,scale:i16)->World {
        use a2_content::stats::{ModifierDef,ModifierKind,Stat};
        let mut world=crate::life::making::materials::tests::world();
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.tuning.haggle_step=15;
        let kind=ConditionId(u16::try_from(content.conditions.len()).unwrap());
        content.conditions.push(a2_content::ConditionDef {id:kind,name:"haggling-test".into(),title:String::new(),slot:None,describe:String::new(),lasts_minutes:600,graded:true,modifiers:vec![ModifierDef {stat:Stat::Haggle,kind:ModifierKind::Flat,amount:flat,per_level:true},ModifierDef {stat:Stat::Haggle,kind:ModifierKind::Scale,amount:scale,per_level:true}],in_a_fight:None,then:None});
        content.nerve.levels=[20,40,60,80,100].into_iter().map(|at|a2_content::NerveLevelDef {at,title:String::new(),modifiers:vec![ModifierDef {stat:Stat::Haggle,kind:ModifierKind::Flat,amount:-1,per_level:false},ModifierDef {stat:Stat::Haggle,kind:ModifierKind::Scale,amount:-100,per_level:false}]}).collect();
        // The runtime indexes every condition, so one added here is indexed before it is held.
        content.resolve_runtime().unwrap();
        world.players[0].conditions=vec![ActiveCondition {kind,grade:1,until:SimTime(600)}];
        world
    }

    fn panic_text(panic:Box<dyn std::any::Any+Send>)->String {
        panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|text|(*text).to_owned())).expect("price failures carry a message")
    }

    #[test]
    fn haggle_vendor_quotes_match_individual_prices_with_conditions_and_strain() {
        for (flat,scale) in [(-3,0),(3,125),(0,-1500)] {
            let mut world=haggling_world(flat,scale);
            for grade in [1,5] {for stress in [0,55,100] {
                world.players[0].conditions[0].grade=grade;world.players[0].nerve.stress=stress;
                let player=&world.players[0];
                for vendor in &world.content.vendors {
                    let quotes=world.vendor_status(vendor,player);
                    assert!(!quotes.stock.is_empty());assert!(!quotes.buyback.is_empty());
                    for quote in quotes.buyback {
                        assert_eq!(quote.unit_price,world.vendor_payment(player.id,u32::from(world.content.items[quote.kind.index()].sell_price)));
                    }
                    for quote in quotes.stock {
                        let price=vendor.stock.iter().find(|stock|stock.item==quote.kind).map(|stock|stock.price)
                            .or_else(||world.content.books_sold(vendor.id).find(|(book,_)|book.item==quote.kind).map(|(_,price)|price)).unwrap();
                        assert_eq!(quote.buy_price,world.vendor_charge(player.id,world.shelf_price(quote.kind,u32::from(price))));
                        assert_eq!(quote.sell_price,world.vendor_payment(player.id,u32::from(world.content.items[quote.kind.index()].sell_price)));
                    }
                }
            }}
        }
    }

    #[test]
    fn haggle_empty_vendor_quotes_preserve_lazy_stat_failures() {
        let mut world=haggling_world(i16::MAX,i16::MAX);world.players[0].conditions[0].grade=u8::MAX;
        let expected=panic_text(std::panic::catch_unwind(||world.vendor_charge(PlayerId(0),100)).unwrap_err());
        {let content=std::sync::Arc::make_mut(&mut world.content);content.vendors[0].stock.clear();content.books.clear();}
        world.players[0].inventory.clear();world.players[0].unique_items.clear();
        let quotes=world.vendor_status(&world.content.vendors[0],&world.players[0]);
        assert!(quotes.stock.is_empty()&&quotes.buyback.is_empty());
        std::sync::Arc::make_mut(&mut world.content).vendors[0].stock.push(a2_content::VendorStockDef {item:ItemKindId(0),price:100});
        let actual=panic_text(std::panic::catch_unwind(||world.vendor_status(&world.content.vendors[0],&world.players[0])).unwrap_err());
        assert_eq!(actual,expected);
    }

    fn traveling_party()->World {
        let mut content=crate::tests::fixture();content.population.count=5;
        content.names=(0..5).map(|raw|format!("Traveler {raw}")).collect();
        content.bosses.push(a2_content::BossDef {id:BossId(0),name:"Boss".into(),location:LocationId(1),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:10,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:2});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        for member in [PlayerId(1),PlayerId(2)] {world.join_party(PlayerId(0),member).unwrap();}
        let travel=Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}};
        assert!(world.apply(PlayerId(3),travel.clone()).action_failure.is_none());
        assert!(world.apply(PlayerId(0),travel).action_failure.is_none());world
    }

    fn visible(world:&World,observer:PlayerId)->Vec<PlayerId> {
        let owned=world.observe_state(observer);
        let borrowed=world.observe_view_minding(observer,world.players[observer.index()].mind.status());
        assert_eq!(borrowed.into_observation(),owned,"both controller views perceive the same company");
        owned.here.players.iter().map(|player|player.player).collect()
    }

    fn crowd_content(quota:i32)->a2_content::Content {
        let mut content=crate::tests::fixture();content.population.count=80;
        content.names=(0..80).map(|raw|format!("Neighbor {raw}")).collect();
        let curve=content.curves.iter_mut().find(|curve|curve.name==CurveName::LocalAttentionStrangers.name()).unwrap();
        curve.curve=a2_base::Curve::new(&[(0,quota),(80,quota)]).unwrap();content
    }

    #[test]
    fn crowd_attention_is_bounded_sorted_and_reproducible_without_mutation() {
        for quota in [0,3,32,100] {
            let content=crowd_content(quota);let battle=a2_battle::BattlePack::default();
            let mut world=World::new(&content,&battle,7);let snapshot=world.snapshot();
            let attended=visible(&world,PlayerId(0));
            assert_eq!(attended.len(),usize::try_from(quota).unwrap().min(79));
            assert!(attended.windows(2).all(|pair|pair[0]<pair[1]),"attention contains each peer once in ascending ID order");
            assert_eq!(attended,visible(&world,PlayerId(0)));
            assert_eq!(world.snapshot(),snapshot,"projecting attention consumes no simulation state");
            let restored=World::restore(&content,&battle,&snapshot).unwrap();
            assert_eq!(attended,visible(&restored,PlayerId(0)),"snapshots regenerate the same attention");
            assert_eq!(attended,visible(&World::new(&content,&battle,7),PlayerId(0)),"fresh runs regenerate the same attention");
            world.time=SimTime(60);
            assert_eq!(attended,visible(&world,PlayerId(0)),"unchanged company stays attended to within the day");
        }
    }

    #[test]
    fn mandatory_local_peers_survive_a_zero_stranger_quota() {
        let mut content=crowd_content(0);content.bands.names=vec!["Company".into()];
        for name in ["band-founded","group-joined"] {
            content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});
        }
        content.bosses.push(a2_content::BossDef {id:BossId(0),name:"Boss".into(),location:LocationId(1),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:10,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:2});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        world.join_party(PlayerId(0),PlayerId(1)).unwrap();
        world.raids.push(Raid {id:RaidId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(2)],active:true,muster:None,loot_cursor:0,boss:BossId(0)});
        for player in [PlayerId(0),PlayerId(2)] {world.players[player.index()].raid=Some(RaidId(0));}
        world.propose_membership(PlayerId(0),PlayerId(3),None).unwrap();
        let message=world.players[3].standing.inbox[0];world.reply(PlayerId(3),message,true).unwrap();
        world.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(4),familiarity:a2_base::Permille::ONE,trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(0),respect:a2_base::Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
        let meet=Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(60),end:SimTime(120)}};
        world.propose(PlayerId(0),PlayerId(5),meet.clone(),None).unwrap();
        let message=world.players[5].standing.inbox[0];world.reply(PlayerId(5),message,true).unwrap();
        world.propose(PlayerId(6),PlayerId(0),meet.clone(),None).unwrap();
        world.propose(PlayerId(0),PlayerId(7),meet,None).unwrap();
        assert_eq!(visible(&world,PlayerId(0)),(1..=7).map(PlayerId).collect::<Vec<_>>(),"party, raid, band, friend, active promise, inbox and outgoing proposal peers are retained");
        world.players[4].body.location=LocationId(1);
        let travel=Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}};
        assert_eq!(world.apply(PlayerId(3),travel.clone()).action_failure,None);
        assert_eq!(world.apply(PlayerId(5),travel).action_failure,None);
        world.players[7].life=Life::Dead {at:SimTime::ZERO,event:EventId(0)};
        assert_eq!(visible(&world,PlayerId(0)),vec![PlayerId(1),PlayerId(2),PlayerId(6)],"mandatory roles reveal neither remote friends nor unrelated travelers nor dead peers");
    }

    #[test]
    fn friends_are_retained_beyond_the_stranger_quota() {
        let content=crowd_content(32);let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        world.players[0].relations=(1..=40).map(|raw|Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(raw),familiarity:a2_base::Permille::ONE,trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(0),respect:a2_base::Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None}).collect();
        let attended=visible(&world,PlayerId(0));
        assert_eq!(attended.len(),72);
        assert!((1..=40).all(|raw|attended.binary_search(&PlayerId(raw)).is_ok()));
    }

    #[test]
    fn suspended_party_members_need_another_attention_role() {
        let content=crowd_content(0);let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        world.join_party(PlayerId(0),PlayerId(1)).unwrap();
        assert_eq!(visible(&world,PlayerId(0)),vec![PlayerId(1)]);
        world.parties[0].suspended=true;
        assert_eq!(visible(&world,PlayerId(0)),Vec::<PlayerId>::new(),"a suspended party does not compel attention to its local members");
        world.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(1),familiarity:a2_base::Permille::ONE,trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(0),respect:a2_base::Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
        assert_eq!(visible(&world,PlayerId(0)),vec![PlayerId(1)],"friendship still compels attention while a party is suspended");
        world.players[0].relations[0].friend=false;
        let meet=Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(60),end:SimTime(120)}};
        world.propose(PlayerId(0),PlayerId(1),meet,None).unwrap();
        let message=world.players[1].standing.inbox[0];world.reply(PlayerId(1),message,true).unwrap();
        assert_eq!(visible(&world,PlayerId(0)),vec![PlayerId(1)],"an active commitment still compels attention while a party is suspended");
    }

    #[test]
    fn traveling_party_members_see_their_shared_cohort_and_hide_other_travelers() {
        let world=traveling_party();
        assert_eq!(visible(&world,PlayerId(0)),vec![PlayerId(1),PlayerId(2),PlayerId(4)]);
        assert_eq!(visible(&world,PlayerId(1)),vec![PlayerId(0),PlayerId(2),PlayerId(4)]);
        assert_eq!(visible(&world,PlayerId(2)),vec![PlayerId(0),PlayerId(1),PlayerId(4)]);
        assert_eq!(visible(&world,PlayerId(3)),vec![PlayerId(4)],"an unrelated traveler cannot see the departing party");
        assert_eq!(visible(&world,PlayerId(4)),Vec::<PlayerId>::new(),"someone staying behind cannot see departed travelers");
    }

    #[test]
    fn traveling_party_visibility_requires_the_same_present_active_episode() {
        let world=traveling_party();
        for mismatch in 0..6 {
            let mut changed=world.clone();
            match mismatch {
                0=>changed.players[2].activity.as_mut().unwrap().id=EpisodeId(99),
                1=>changed.players[2].activity.as_mut().unwrap().action=Action::Travel {to:LocationId(0)},
                2=>changed.players[2].activity.as_mut().unwrap().started=SimTime(1),
                3=>changed.players[2].activity.as_mut().unwrap().ends=SimTime(21),
                4=>changed.players[2].body.location=LocationId(1),
                5=>changed.players[2].party=None,
                _=>unreachable!(),
            }
            assert_eq!(visible(&changed,PlayerId(0)),vec![PlayerId(1),PlayerId(4)],"mismatch {mismatch} cannot supply a traveling companion");
        }
        let mut changed=world.clone();changed.parties[0].suspended=true;
        assert_eq!(visible(&changed,PlayerId(0)),vec![PlayerId(4)]);
        changed.parties[0].suspended=false;changed.parties[0].active=false;
        assert_eq!(visible(&changed,PlayerId(0)),vec![PlayerId(4)]);
        let mut changed=world;changed.players[0].activity=None;
        assert_eq!(visible(&changed,PlayerId(0)),vec![PlayerId(4)],"a shared roster alone cannot establish traveling together");
    }

    #[test]
    fn traveling_raid_members_see_the_active_raid_with_their_party_suspended() {
        let mut world=traveling_party();world.parties[0].suspended=true;
        world.raids.push(Raid {id:RaidId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1),PlayerId(2)],active:true,muster:None,loot_cursor:0,boss:BossId(0)});
        for player in world.players.iter_mut().take(3) {player.raid=Some(RaidId(0));}
        assert_eq!(visible(&world,PlayerId(0)),vec![PlayerId(1),PlayerId(2),PlayerId(4)]);
        assert_eq!(visible(&world,PlayerId(1)),vec![PlayerId(0),PlayerId(2),PlayerId(4)]);
        world.players[2].activity.as_mut().unwrap().id=EpisodeId(99);
        assert_eq!(visible(&world,PlayerId(1)),vec![PlayerId(0),PlayerId(4)],"the active raid also requires matching episode identity");
        world.raids[0].active=false;
        assert_eq!(visible(&world,PlayerId(1)),vec![PlayerId(4)],"a suspended party cannot replace an inactive raid");
    }

    #[test]
    fn drawn_positions_matches_full_fisher_yates_across_randomized_draws() {
        let mut meta=a2_base::rng::Pcg32::new(0x4452_4157_504f_5301,1);
        for case in 0..250 {
            let count=usize::try_from(meta.range(0,160)).unwrap();
            let quota=match case%5 {
                0=>0,
                1=>usize::try_from(meta.range(1,16)).unwrap(),
                2=>usize::try_from(meta.range(58,72)).unwrap(), // crosses stack/heap threshold 64
                3=>count.saturating_add(3),
                _=>usize::try_from(meta.range(0,160)).unwrap(),
            };
            let seed=u64::from(meta.range(0,u32::MAX))<<32 | u64::from(meta.range(0,u32::MAX));
            let fast=drawn_positions(count,quota,||a2_base::rng::Pcg32::new(seed,1));
            let reference=if count<=quota {
                (0..count).collect::<Vec<_>>()
            } else {
                let mut pool:Vec<usize>=(0..count).collect();
                let mut rng=a2_base::rng::Pcg32::new(seed,1);
                let total=u32::try_from(count).unwrap();
                for slot in 0..quota {
                    let selected=usize::try_from(rng.range(u32::try_from(slot).unwrap(),total)).unwrap();
                    pool.swap(slot,selected);
                }
                pool.truncate(quota);
                pool
            };
            assert_eq!(fast,reference,"mismatch case={case} count={count} quota={quota}");
        }
    }
}

/// The strangers in someone's company in id order: listed, or everyone settled at a place less those passed over.
enum Strangers<'a> {Listed(Vec<PlayerId>),Among {settled:std::borrow::Cow<'a,[PlayerId]>,passed_over:Vec<usize>}}
impl Strangers<'_> {
    fn len(&self)->usize {match self {Self::Listed(listed)=>listed.len(),Self::Among {settled,passed_over}=>settled.len()-passed_over.len()}}
    /// The stranger at `position` in id order.
    fn nth(&self,position:usize)->PlayerId {
        match self {
            Self::Listed(listed)=>listed[position],
            Self::Among {settled,passed_over}=>{let mut at=position;for &skipped in passed_over {if skipped<=at {at+=1;}else{break;}}settled[at]}
        }
    }
}

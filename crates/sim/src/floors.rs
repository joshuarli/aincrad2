//! The climb: which ways have opened, what a boss's fall changes beyond its fight, who
//! first stood on a floor, and when a run is over.
use crate::receipt::Receipt;
use a2_base::ids::*;
use a2_base::{Permille,SimTime};
use a2_content::{EdgeDef,Opens};
use a2_content::runtime::{ChronicleName,FactName};
use a2_protocol::{Action,Proposal};
use crate::state::*;
use crate::World;

impl World {
    /// The floors of the pack as a run begins: the one people start on is open and has
    /// been stood on, by nobody in particular.
    pub(crate) fn first_floors(content:&a2_content::Content)->Vec<FloorState> {
        let start=content.runtime.floor_of(content.population.start);
        let from_start=Some(Opening {at:SimTime::ZERO,by:None});
        content.floors.iter().map(|floor|if floor.number==start {FloorState {opened:from_start,reached:from_start}} else {FloorState::default()}).collect()
    }
    /// Floors are numbered from one as they are held, but for a pack that leaves some out.
    fn floor_index(&self,number:u8)->Option<usize> {
        let floors=&self.content.floors;
        usize::from(number).checked_sub(1).filter(|&index|floors.get(index).is_some_and(|floor|floor.number==number)).or_else(||floors.iter().position(|floor|floor.number==number))
    }
    /// Whether a way can be walked now.
    pub(crate) fn edge_open(&self,edge:&EdgeDef)->bool {
        // A capped run keeps authored IDs and edges, but excludes upper floors from
        // its runtime floor index. Their routes stay closed even after the final clear.
        if !self.content.floors.is_empty()&&[edge.from,edge.to].iter().any(|location|self.content.runtime.floor_of(*location)==0) {return false;}
        if edge.minutes==0&&self.content.hub_travel_fee(edge.from,edge.to).is_some() {
            return [edge.from,edge.to].iter().all(|location|self.floor_index(self.content.runtime.floor_of(*location)).is_some_and(|index|self.floors[index].opened.is_some()));
        }
        match edge.opens {
            Opens::Always=>true,
            Opens::Fallen(boss)=>self.bosses[boss.index()].fallen.is_some(),
            Opens::Reached(floor)=>self.floor_index(floor).is_some_and(|index|self.floors[index].reached.is_some()),
        }
    }
    /// The way between two places, if the pack has one.
    pub(crate) fn edge_between(&self,a:LocationId,b:LocationId)->Option<&EdgeDef> {
        let joins=|edge:&&EdgeDef|!self.content.is_retired(edge.id)&&((edge.from==a&&edge.to==b)||(edge.to==a&&edge.from==b));
        // Only the ways that touch the one place are read where the pack lists them, in the pack's order.
        match self.content.runtime.edges_at(a,self.content.edges.len()) {
            Some(touching)=>touching.iter().map(|id|&self.content.edges[id.index()]).find(joins),
            None=>self.content.edges.iter().find(joins),
        }
    }
    /// The boss whose fall ends the run: the highest floor's, or in a pack that names no
    /// floors any boss that does not merely stand in a way.
    pub(crate) fn ends_run(&self,boss:BossId)->bool {
        if self.content.tuning.final_boss_ends_run==0 {return false;}
        if self.content.floors.is_empty() {return !self.content.bosses[boss.index()].field;}
        self.content.floors.iter().rev().find_map(|floor|floor.boss)==Some(boss)
    }
    /// What `player` now knows for having seen it: that `boss` has fallen.
    pub(crate) fn learn_fallen(&mut self,player:PlayerId,boss:BossId) {
        let Some(kind)=self.content.runtime.fact(FactName::BossFallen) else {return;};
        self.learn(player,Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind,a:u32::from(boss.0),b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
    }
    /// What the survivors of a company `boss` turned back now know: that it asks more than
    /// the highest level among them, or among any company they saw it turn back before.
    pub(crate) fn learn_turned_back(&mut self,members:&[PlayerId],living:&[PlayerId],boss:BossId,retreat:EventId) {
        let Some(kind)=self.content.runtime.fact(FactName::BossTurnedBack) else {return;};
        let key=FactKey {kind,a:u32::from(boss.0),b:0};
        let Some(highest)=members.iter().map(|member|i32::from(self.players[member.index()].body.level)).max() else {return;};
        for &member in living {
            let held=self.players[member.index()].beliefs.iter().find(|belief|belief.key==key).map_or(0,|belief|belief.value);
            self.learn_with_causes(member,Belief {learned_event:None,evidence:Default::default(),key,value:highest.max(held),confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[retreat]);
        }
    }
    /// The bosses whose fall is plain to anyone standing at `location`: one whose room this
    /// is, one that barred a way out of here that now stands open, and, where a gate out of
    /// here has opened, every boss whose floor lies below the one it was opened from. The
    /// gates of a floor's hub are the talk of every safe place on that floor.
    pub(crate) fn fallen_seen_from(&self,location:LocationId)->Vec<BossId> {
        let mut seen:Vec<BossId>=self.content.bosses.iter().filter(|boss|boss.location==location&&self.bosses[boss.id.index()].fallen.is_some()).map(|boss|boss.id).collect();
        let hub=self.content.locations[location.index()].safe.then(||self.content.runtime.floor_hub(self.content.runtime.floor_of(location))).flatten();
        let touches=|edge:&EdgeDef,place:LocationId|edge.from==place||edge.to==place;
        let plain=|edge:&EdgeDef|touches(edge,location)||edge.minutes==0&&hub.is_some_and(|hub|touches(edge,hub));
        // The ways of this place and of its floor's hub, which may name one twice: what is seen is made unique below.
        let known=|place:LocationId|self.content.runtime.edges_at(place,self.content.edges.len());
        let near=match (known(location),hub.map(known)) {(Some(here),None)=>Some((here,&[][..])),(Some(here),Some(Some(hub)))=>Some((here,hub)),_=>None};
        let all=near.is_none().then(||self.content.edges.iter()).into_iter().flatten();
        for edge in all.chain(near.into_iter().flat_map(|(here,hub)|here.iter().chain(hub)).map(|id|&self.content.edges[id.index()])).filter(|edge|plain(edge)&&!self.content.is_retired(edge.id)&&self.edge_open(edge)) {
            match edge.opens {
                Opens::Always=>{},
                Opens::Fallen(boss)=>seen.push(boss),
                Opens::Reached(floor)=>seen.extend(self.content.floors.iter().filter(|below|below.number<floor).filter_map(|below|below.boss).filter(|boss|self.bosses[boss.index()].fallen.is_some())),
            }
        }
        seen.sort();seen.dedup();seen
    }
    /// Everything a boss's fall changes beyond the fight it fell in. It stays fallen: the
    /// time it was to recover in is forgotten, and every call and every company still
    /// gathered against it is over. Where it completed a floor the way up stands open,
    /// and where that was the highest floor a laboratory run is over. Live realms
    /// keep their surviving inhabitants after securing the authored frontier.
    pub(crate) fn boss_fell(&mut self,boss:BossId,by:PlayerId) {
        self.bosses[boss.index()].fallen=Some((self.time,by));self.bosses[boss.index()].engaged_by=None;
        self.unschedule(|event|matches!(event,EventKind::BossReset {boss:pending} if *pending==boss));
        let calls:Vec<CommitmentId>=self.standing.commitments.live_records().filter(|c|matches!(c.proposal,Proposal::RaidSignup {boss:called} if called==boss)&&matches!(c.phase,CPhase::Proposed|CPhase::Open)).map(|c|c.id).collect();
        for id in calls {
            if self.standing.commitments.get(id.index()).expect("commitment ID is valid").phase==CPhase::Proposed {let commitment=self.standing.commitments.get_mut(id.index()).expect("proposed commitment remains mutable");commitment.phase=CPhase::Expired;for duty in &mut commitment.obligations {duty.status=OStatus::Void;}continue;}
            for index in 0..self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations.len() {self.terminal_obligation(id,index,OStatus::Void);}
            self.standing.commitments.get_mut(id.index()).expect("transitioned commitment remains mutable").phase=CPhase::Closed;
        }
        let gathered:Vec<RaidId>=self.raids.iter().filter(|raid|raid.active&&raid.boss==boss).map(|raid|raid.id).collect();
        for raid in gathered {
            let members=self.raids[raid.index()].members.clone();
            self.dissolve_raid(raid);
            // Whoever was following the raid's leader somewhere finishes that on their own.
            for member in members {if self.players[member.index()].is_alive()&&!matches!(self.players[member.index()].activity.as_ref().map(|activity|&activity.action),Some(Action::FightBoss)) {self.reschedule_group_episode(member);}}
        }
        if let Some(index)=self.content.floors.iter().position(|floor|floor.boss==Some(boss)) && let Some(above)=self.floors.get_mut(index+1) && above.opened.is_none() {above.opened=Some(Opening {at:self.time,by:Some(by)});}
        if self.ends_run(boss) {self.finish(EndReason::FloorCleared {boss});}
    }
    /// A group has come to stand at `location`. If nobody had stood on its floor before,
    /// the first of them is who reached it, and the gates up to it open for everyone.
    pub(crate) fn arrive(&mut self,members:&[PlayerId],location:LocationId) {
        let Some(index)=self.floor_index(self.content.runtime.floor_of(location)) else {return;};
        if self.floors[index].reached.is_some() {return;}
        let Some(&first)=members.iter().find(|member|self.players[member.index()].is_alive()) else {return;};
        self.floors[index].reached=Some(Opening {at:self.time,by:Some(first)});
        // A floor stood on has a way up to it, however it was come by.
        if self.floors[index].opened.is_none() {self.floors[index].opened=Some(Opening {at:self.time,by:Some(first)});}
        let living:Vec<PlayerId>=members.iter().copied().filter(|member|self.players[member.index()].is_alive()).collect();
        if self.content.runtime.chronicle(ChronicleName::FloorReached).is_some() {self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(living).into_iter();let receipt=Receipt::FloorReached {pioneer:receipt_actors.next().expect("receipt requires pioneer"),companions:receipt_actors.by_ref().collect(),floor:i32::from(self.content.floors[index].number)};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);}
    }
    /// Whether the front has stood still too long: the lowest floor whose boss still
    /// stands has been open for as many days as the pack allows a floor.
    pub(crate) fn front_stalled(&self)->bool {
        let Some(front)=self.content.floors.iter().position(|floor|floor.boss.is_none_or(|boss|self.bosses[boss.index()].fallen.is_none())) else {return false;};
        let allowed=if front==0 {self.content.tuning.stall_days_first} else {self.content.tuning.stall_days};
        // A floor nobody can reach yet is waited for by the floor below, which has fallen.
        let Some(opened)=self.floors[front].opened else {return false;};
        allowed>0&&self.time.day().saturating_sub(opened.at.day())>=u32::from(allowed)
    }
    pub(crate) fn validate_floors(&self)->Result<(),String> {
        if self.floors.len()!=self.content.floors.len()||self.bosses.len()!=self.content.bosses.len() {return Err("floor or boss table does not match the pack".into());}
        for (boss,state) in self.content.bosses.iter().zip(&self.bosses) {
            if let Some((at,by))=state.fallen && (at>self.time||by.index()>=self.players.len()||state.engaged_by.is_some()) {return Err("fallen boss state violated".into());}
            if state.fallen.is_some()&&(self.queue.values().any(|event|matches!(event,EventKind::BossReset {boss:pending} if *pending==boss.id))||self.raids.iter().any(|raid|raid.active&&raid.boss==boss.id)) {return Err("a fallen boss is still waited for".into());}
        }
        for (index,(floor,state)) in self.content.floors.iter().zip(&self.floors).enumerate() {
            if state.reached.is_some()&&state.opened.is_none() {return Err("a floor was stood on before it opened".into());}
            if state.opened.zip(state.reached).is_some_and(|(opened,reached)|reached.at<opened.at) {return Err("a floor was stood on before it opened".into());}
            // The floor above is open exactly when this one's boss has fallen, unless someone got there another way.
            if let Some(boss)=floor.boss && let Some(above)=self.floors.get(index+1) && self.bosses[boss.index()].fallen.is_some()&&above.opened.is_none() {return Err("a cleared floor did not open the next".into());}
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use a2_content::*;
    use a2_protocol::{BarredRoute,Failure,Turn,Window};
    use crate::boss::tests::{briefed,chamber,company,raid,TRUE_PLAN};

    const LORD:BossId=BossId(0);
    const KING:BossId=BossId(1);
    const ROOM:LocationId=LocationId(0);
    const BELOW:LocationId=LocationId(1);
    const ABOVE:LocationId=LocationId(2);
    const THRONE:LocationId=LocationId(3);
    const ROUTE:FactKindId=FactKindId(1);
    const FALLEN:FactKindId=FactKindId(2);

    /// Two floors: the lord's room with the town below it, and above them a town with a
    /// throne room and a boss of its own. A stair runs from the lord's room to the upper
    /// town and a gate from the lower town, and `count` seasoned fighters stand before the lord.
    pub(crate) fn tower(count:u16)->World {
        let mut world=chamber(count);
        let content=std::sync::Arc::make_mut(&mut world.content);
        let place=|id:LocationId,name:&str,kind,safe|LocationDef {id,name:name.into(),kind,safe,level_min:1,level_max:1,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:vec![],monument:false};
        content.locations.extend([place(BELOW,"town below",LocationKind::Town,true),place(ABOVE,"town above",LocationKind::Town,true),place(THRONE,"throne",LocationKind::Boss,false)]);
        let way=|id,from,to,opens|EdgeDef {id:EdgeId(id),from,to,minutes:30,hidden:false,encounter_rate:0,difficulty:0,opens};
        content.edges=vec![way(0,BELOW,ROOM,Opens::Always),way(1,ROOM,ABOVE,Opens::Fallen(LORD)),way(2,BELOW,ABOVE,Opens::Reached(2)),way(3,ABOVE,THRONE,Opens::Always)];
        let mut king=content.bosses[0].clone();king.id=KING;king.name="King above".into();king.location=THRONE;content.bosses.push(king);
        for boss in &mut content.bosses {boss.raid_min_level=1;boss.raid_min_size=2;}
        let floor=|number,locations:&[LocationId],boss|FloorDef {number,locations:locations.to_vec(),monsters:Vec::new(),boss:Some(boss),items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
        content.floors=vec![floor(1,&[ROOM,BELOW],LORD),floor(2,&[ABOVE,THRONE],KING)];
        let fact=|id:FactKindId,name:&str,args:Vec<FactType>,value|FactKindDef {id,name:name.into(),args,value,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some(name.into()),track:false,floor:0,cap:1000};
        content.facts.extend([fact(ROUTE,"route",vec![FactType::Location,FactType::Location],FactType::Minutes),fact(FALLEN,"boss-fallen",vec![FactType::Boss],FactType::Bool),fact(FactKindId(3),"raid-meeting",vec![FactType::Boss,FactType::Player],FactType::Time),fact(FactKindId(4),"raid-meeting-location",vec![FactType::Boss,FactType::Player],FactType::Location)]);
        for name in ["floor-reached","travel-arrived","raid-announced","commitment-void"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        content.tuning.max_episode_minutes=240;
        content.resolve_runtime().unwrap();
        for _ in 0..3 {world.locations.push(LocationState {pool:0,replenished:SimTime::ZERO,discovered:true});}
        world.bosses[0].engaged_by=None;
        let hp=world.bosses[0].hp;world.bosses.push(BossState {life:a2_battle::LifeState::Active,blood:None,stabilized_ticks:0,contribution:Vec::new(),origins:Vec::new(),next_injury:0,injured_at:SimTime::ZERO,guards:Vec::new(),killer:None,equipment_kept:false,injuries:Vec::new(),gear:Vec::new(),extracted:Vec::new(),hp,phase:0,engaged_by:None,attempts:0,fallen:None});
        world.tallies=crate::instrumentation::Tallies::new(world.bosses.len());
        world.floors=crate::shared::Shared::from(World::first_floors(&world.content));
        world.links=crate::shared::Shared::from(crate::bridge::Links::new(&world.content,&world.battle));
        world
    }
    /// Fells `boss` as a won fight leaves it: dead at no vitality, then fallen to `by`.
    /// A fallen boss that still stands is not a state any fight leaves, and a snapshot refuses it.
    fn slay(world:&mut World,boss:BossId,by:PlayerId) {let state=&mut world.bosses[boss.index()];state.hp=0;state.life=a2_battle::LifeState::Dead;world.boss_fell(boss,by);}
    fn walk(world:&mut World,who:PlayerId,to:LocationId)->Option<Failure> {world.apply(who,Turn {acts:Vec::new(),action:Action::Travel {to}}).action_failure}
    /// Brings `who` to the end of what they are doing, `minutes` on, without anyone deciding anything.
    fn finish(world:&mut World,who:PlayerId,minutes:u32) {world.time=SimTime(world.time.0+minutes);world.complete_episode(who);}
    fn route(world:&World,a:LocationId,b:LocationId)->Option<i32> {world.truth(&FactKey {kind:world.content.runtime.fact(FactName::Route).unwrap(),a:u32::from(a.0),b:u32::from(b.0)})}
    fn holds_fallen(world:&World,who:PlayerId,boss:BossId)->bool {world.players[who.index()].beliefs.iter().any(|belief|belief.key==FactKey {kind:FALLEN,a:u32::from(boss.0),b:0}&&belief.value==1)}
    fn kinds(world:&World,name:&str)->usize {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).count()}

    fn hub_world()->(World,Vec<LocationId>) {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=2;content.population.cast=false;content.resolve_runtime().unwrap();
        let hubs=content.floors.iter().map(|floor|*floor.locations.iter().find(|location|content.locations[location.index()].safe).unwrap()).collect();
        (World::new(&content,&a2_cardinal::battle::compile_battle(&directory).unwrap(),1),hubs)
    }

    #[test]
    fn an_open_gate_is_known_in_every_safe_place_of_its_floor_and_nowhere_wilder() {
        let (mut world,hubs)=hub_world();
        let below:Vec<_>=world.content.floors[..2].iter().filter_map(|floor|floor.boss).collect();
        slay(&mut world,below[0],PlayerId(0));
        let on_first=|safe:bool|{let content=&world.content;content.floors[0].locations.iter().copied().filter(|place|*place!=hubs[0]&&content.locations[place.index()].safe==safe).collect::<Vec<_>>()};
        let (towns,wilds)=(on_first(true),on_first(false));
        assert!(!towns.is_empty()&&!wilds.is_empty());
        assert!(towns.iter().all(|town|!world.fallen_seen_from(*town).contains(&below[1])),"no gate to the third floor has opened");
        slay(&mut world,below[1],PlayerId(0));
        for town in &towns {let seen=world.fallen_seen_from(*town);assert!(below.iter().all(|boss|seen.contains(boss)),"{}",world.content.locations[town.index()].name);}
        for wild in &wilds {assert!(!world.fallen_seen_from(*wild).contains(&below[1]),"{}",world.content.locations[wild.index()].name);}
    }

    #[test]
    fn capped_floors_keep_routes_to_excluded_floors_closed_after_the_final_clear() {
        for highest in [1,2,3] {
            let (mut world,hubs)=hub_world();
            let content=std::sync::Arc::make_mut(&mut world.content);
            content.floors.truncate(highest);
            content.resolve_runtime().unwrap();
            world.floors.truncate(highest);
            let bosses:Vec<_>=world.content.floors.iter().filter_map(|floor|floor.boss).collect();
            for boss in bosses {slay(&mut world,boss,PlayerId(0));}
            let excluded:Vec<_>=world.content.edges.iter().filter(|edge|[edge.from,edge.to].iter().any(|location|world.content.runtime.floor_of(*location)==0)).cloned().collect();
            assert!(excluded.iter().any(|edge|edge.minutes==0)&&excluded.iter().any(|edge|edge.minutes>0));
            let observed=world.observe(PlayerId(0));
            assert!(observed.here.routes.iter().all(|route|world.content.runtime.floor_of(route.to)>0));
            for edge in excluded {assert!(!world.edge_open(&edge),"cap {highest} opened excluded route {}",edge.id.0);}
            for route in &observed.here.routes {
                if route.minutes==0 {assert_eq!(route.fee,u32::from(world.content.tuning.gate_fee));assert!(hubs[..highest].contains(&route.to));}
            }
        }
    }

    #[test]
    fn hub_travel_unlocks_with_the_floor_and_finishes_at_the_same_time() {
        let (mut world,hubs)=hub_world();let first=PlayerId(0);let at=world.time;let wallet=world.players[0].wallet;
        world.players[0].controller=Controller::External(0);
        assert_eq!(walk(&mut world,first,hubs[1]),Some(Failure::RouteBarred));
        {let boss=world.content.floors[0].boss.unwrap();slay(&mut world,boss,first);}
        world.enable_tuning_trace().unwrap();
        assert!(world.floors[1].reached.is_none());
        let quote=world.observe(first).here.routes.into_iter().find(|route|route.to==hubs[1]).unwrap();assert_eq!((quote.minutes,quote.fee),(0,5));
        assert_eq!(route(&world,hubs[0],hubs[1]),Some(0));
        assert_eq!(walk(&mut world,first,hubs[1]),None);
        assert_eq!(world.players[0].body.location,hubs[0],"the scheduler applies the arrival");
        assert_eq!(world.players[0].activity.as_ref().unwrap().ends,at);
        let mut restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        world.run_until(at);
        restored.run_until(at);assert_eq!(restored.hash(),world.hash(),"a saved pending teleport charges no second fare");
        assert_eq!(world.time,at);assert_eq!(world.players[0].body.location,hubs[1]);
        assert_eq!(world.players[0].wallet,wallet-5);
        assert_eq!(world.players[0].last_outcome.as_ref().unwrap().minutes,0);
        assert_eq!(world.players[0].last_outcome.as_ref().unwrap().col,-5);
        assert!(world.take_tuning_trace().iter().any(|event|matches!(event,crate::tuning_trace::TuningEvent::Episode {player,action:Action::Travel {..},start,end,col:Some(-5),..} if *player==first&&start==end)));
        world.validate_invariants().unwrap();world.ledger.validate(&world.ledger_holdings()).unwrap();
        let saved=world.snapshot();let restored=World::restore(&world.content,&world.battle,&saved).unwrap();assert_eq!(restored.hash(),world.hash());
    }

    #[test]
    fn hub_travel_charges_each_member_and_refuses_an_unaffordable_group_atomically() {
        let (mut world,hubs)=hub_world();let first=PlayerId(0);let second=PlayerId(1);
        world.join_party(first,second).unwrap();{let boss=world.content.floors[0].boss.unwrap();slay(&mut world,boss,first);}
        let cost=world.players[1].wallet-4;world.pay_sink(second,cost,crate::ledger::MoneySink::Service).unwrap();
        let before=world.ledger.clone();let wallets=world.players.iter().map(|player|player.wallet).collect::<Vec<_>>();
        assert_eq!(walk(&mut world,first,hubs[1]),Some(Failure::InsufficientCol));
        assert_eq!(world.ledger,before);assert_eq!(world.players.iter().map(|player|player.wallet).collect::<Vec<_>>(),wallets);
        assert!(world.players.iter().all(|player|player.activity.is_none()&&player.body.location==hubs[0]));
        world.ledger.validate(&world.ledger_holdings()).unwrap();
        let (mut world,hubs)=hub_world();world.join_party(first,second).unwrap();{let boss=world.content.floors[0].boss.unwrap();slay(&mut world,boss,first);}
        let wallets=world.players.iter().map(|player|player.wallet).collect::<Vec<_>>();let sinks=world.money_sinks;
        assert_eq!(walk(&mut world,first,hubs[1]),None);world.complete_episode(first);
        for (player,wallet) in world.players.iter().zip(wallets) {assert_eq!(player.wallet,wallet-5);assert_eq!(player.body.location,hubs[1]);}
        assert_eq!(world.money_sinks,sinks+10);world.validate_invariants().unwrap();world.ledger.validate(&world.ledger_holdings()).unwrap();
    }

    #[test]
    fn hub_travel_trace_enabled_after_payment_excludes_the_already_paid_fare() {
        let (mut world,hubs)=hub_world();let first=PlayerId(0);
        {let boss=world.content.floors[0].boss.unwrap();slay(&mut world,boss,first);}
        assert_eq!(walk(&mut world,first,hubs[1]),None);let paid=world.players[0].wallet;let at=world.time;
        world.enable_tuning_trace().unwrap();world.complete_episode(first);
        assert_eq!(world.time,at);assert_eq!(world.players[0].wallet,paid);
        assert_eq!(world.players[0].last_outcome.as_ref().unwrap().col,-5);
        let events=world.take_tuning_trace();
        let trace=events.iter().find(|event|matches!(event,crate::tuning_trace::TuningEvent::Episode {player,action:Action::Travel {..},..} if *player==first)).unwrap();
        assert!(matches!(trace,crate::tuning_trace::TuningEvent::Episode {col:Some(0),start,end,..} if start==end),"{trace:?}");
    }

    #[test]
    fn hub_travel_skips_open_floors_and_does_not_connect_other_safe_places() {
        let (mut world,hubs)=hub_world();let first=PlayerId(0);
        for floor in 0..2 {let boss=world.content.floors[floor].boss.unwrap();slay(&mut world,boss,first);}
        assert_eq!(walk(&mut world,first,hubs[2]),None);world.complete_episode(first);
        assert_eq!(world.players[0].body.location,hubs[2]);assert_eq!(world.players[0].last_outcome.as_ref().unwrap().minutes,0);
        assert_eq!(walk(&mut world,first,hubs[0]),None);world.complete_episode(first);
        assert_eq!(world.players[0].body.location,hubs[0]);
        assert_eq!(walk(&mut world,first,hubs[0]),Some(Failure::UnknownRoute));
        let other=*world.content.floors[0].locations.iter().find(|location|**location!=hubs[0]&&world.content.locations[location.index()].safe).unwrap();
        let at=world.time;let wallet=world.players[0].wallet;
        world.players[0].body.location=other;
        assert_eq!(walk(&mut world,first,hubs[1]),Some(Failure::UnknownRoute));
        assert_eq!(world.time,at);assert_eq!(world.players[0].wallet,wallet);
        let same_floor=world.content.edges.iter().find(|edge|(edge.from==other||edge.to==other)&&world.content.runtime.floor_of(edge.from)==world.content.runtime.floor_of(edge.to)).unwrap().clone();
        let to=if same_floor.from==other {same_floor.to}else{same_floor.from};
        assert_eq!(walk(&mut world,first,to),None);assert!(world.players[0].activity.as_ref().unwrap().ends>world.time);assert_eq!(world.players[0].wallet,wallet);
    }

    #[test]
    fn hub_travel_arrivals_keep_scheduler_sequence_order_at_the_current_minute() {
        let (mut world,hubs)=hub_world();let (first,second)=(PlayerId(0),PlayerId(1));let at=world.time;
        world.setup_external(first,0).unwrap();world.setup_external(second,1).unwrap();world.queue.clear();world.decision_queue.clear();
        {let boss=world.content.floors[0].boss.unwrap();slay(&mut world,boss,first);}let sequence=world.seq;
        assert_eq!(walk(&mut world,first,hubs[1]),None);assert_eq!(walk(&mut world,second,hubs[1]),None);
        assert!(matches!(world.queue.get(&(at,sequence+1)),Some(EventKind::Wake {player,..}) if *player==first));
        assert!(matches!(world.queue.get(&(at,sequence+2)),Some(EventKind::Wake {player,..}) if *player==second));
        world.run_until(at);
        assert_eq!(world.players[0].body.location,hubs[1]);assert_eq!(world.players[1].body.location,hubs[0]);
        assert_eq!(world.pending.as_ref().unwrap().player,first);assert_eq!(world.time,at);
        assert_eq!(world.submit_external(first,Turn {acts:Vec::new(),action:Action::Wait {minutes:1}}).action_failure,None);
        world.run_until(at);assert_eq!(world.players[1].body.location,hubs[1]);assert_eq!(world.time,at);
        let travelers:Vec<_>=world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::TravelArrived)).map(|event|event.actors[0]).collect();
        assert_eq!(travelers,vec![first,second]);
    }

    #[test]
    fn a_closed_route_is_not_walked_not_offered_and_not_true_until_it_opens() {
        let mut world=tower(2);let (first,second)=(PlayerId(0),PlayerId(1));
        assert_eq!(walk(&mut world,first,ABOVE),Some(Failure::RouteBarred));
        let seen=world.observe(first).here;
        assert!(seen.routes.iter().all(|way|way.to!=ABOVE),"a shut stair is no way out");
        assert_eq!(seen.barred,vec![BarredRoute {to:ABOVE,by:Some(LORD)}]);
        assert_eq!((route(&world,ROOM,ABOVE),route(&world,BELOW,ABOVE)),(None,None));
        world.observe_facts(first);
        assert!(world.players[0].beliefs.iter().all(|belief|belief.key!=FactKey {kind:ROUTE,a:0,b:2}),"nobody comes to believe in a way by standing at its shut door");
        assert!(world.players[0].map.shut(EdgeId(1))&&!world.players[0].map.open(EdgeId(1)),"their map shows the stair, and shows it barred");
        // The lord falls: the stair is a way for whoever stands at its foot, and the gate below is still shut.
        slay(&mut world,LORD,first);
        assert_eq!(world.ended,None,"a lower floor's clear ends nothing");
        assert_eq!((route(&world,ROOM,ABOVE),route(&world,BELOW,ABOVE)),(Some(30),None));
        assert!(world.observe(first).here.routes.iter().any(|way|way.to==ABOVE)&&world.observe(first).here.barred.is_empty());
        assert_eq!(walk(&mut world,first,ABOVE),None);
        finish(&mut world,first,30);
        assert_eq!(world.players[0].body.location,ABOVE);
        assert_eq!(world.floors[1],FloorState {opened:Some(Opening {at:SimTime::ZERO,by:Some(first)}),reached:Some(Opening {at:SimTime(30),by:Some(first)})});
        assert_eq!(kinds(&world,"floor-reached"),1);
        assert_eq!(route(&world,BELOW,ABOVE),Some(30),"the gate opens for everyone once someone has stood above");
        world.validate_floors().unwrap();
        // Someone who walks down to the lower town finds the gate open, and knows from it what must have fallen.
        assert_eq!(walk(&mut world,second,BELOW),None);finish(&mut world,second,30);
        assert!(holds_fallen(&world,second,LORD),"an open gate says the floor below it was cleared");
        assert_eq!(kinds(&world,"floor-reached"),1,"a floor is first stood on once");
    }

    #[test]
    fn a_fallen_boss_is_not_fought_or_called_against_again_and_whoever_tries_learns_why() {
        let mut world=tower(3);let (first,second)=(PlayerId(0),PlayerId(1));
        let window=Window {start:SimTime(60),end:SimTime(120)};
        // A call stands against the lord, a raid has gathered, and an earlier attempt left him recovering.
        world.players[first.index()].body.location=BELOW;
        world.announce_raid(first,LORD,BELOW,window.clone()).unwrap();
        raid(&mut world,&TRUE_PLAN);
        world.schedule(SimTime(500),EventKind::BossReset {boss:LORD});
        slay(&mut world,LORD,first);
        assert!(world.queue.values().all(|event|!matches!(event,EventKind::BossReset {..})),"what has fallen does not recover");
        assert!(!world.raids[0].active&&world.players.iter().all(|player|player.raid.is_none()),"a raid against it is over");
        assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Closed);assert!(world.standing.commitments.get(0).expect("commitment ID is valid").obligations.iter().all(|duty|duty.status==OStatus::Void),"nobody is held to a muster against it");
        assert!(!holds_fallen(&world,second,LORD));
        assert_eq!(world.apply(second,Turn {acts:Vec::new(),action:Action::FightBoss}).action_failure,Some(Failure::BossFallen));
        assert!(holds_fallen(&world,second,LORD),"being refused at the door is how they learn it");
        world.players[2].body.location=BELOW;
        assert_eq!(world.announce_raid(PlayerId(2),LORD,BELOW,window),Err(Failure::BossFallen));
        assert!(holds_fallen(&world,PlayerId(2),LORD));
        assert_eq!(world.bosses[0].attempts,1,"no attempt was begun");
        assert_eq!(world.bosses[0].fallen,Some((SimTime::ZERO,first)));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_floor_bosss_fall_in_a_fight_opens_the_stair_and_only_the_highest_ends_the_run() {
        let mut start=tower(3);briefed(&mut start);company(&mut start);
        let world=(0..200).find_map(|episode|{let mut trial=start.clone();trial.bosses[0].engaged_by=Some(PlayerId(0));trial.attempt_boss(PlayerId(0),EpisodeId(episode));trial.bosses[0].fallen.is_some().then_some(trial)}).expect("some seeded attempt fells the lord");
        let (at,winner)=world.bosses[0].fallen.unwrap();
        assert_eq!(world.ended,None);
        assert_eq!(world.floors[1],FloorState {opened:Some(Opening {at,by:Some(winner)}),reached:None});
        for player in world.players.iter().filter(|player|player.is_alive()) {
            assert!(holds_fallen(&world,player.id,LORD));
            assert!(player.map.open(EdgeId(1)),"whoever saw it fall sees the stair open");
        }
        world.validate_invariants().unwrap();
        let mut world=world;let survivor=world.players.iter().find(|player|player.is_alive()).unwrap().id;
        slay(&mut world,KING,survivor);
        assert_eq!(world.ended,Some(EndReason::FloorCleared {boss:KING}));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_raid_musters_in_a_safe_place_on_its_bosss_floor_once_that_floor_is_open() {
        let mut world=tower(2);let caller=PlayerId(0);
        let window=Window {start:SimTime(60),end:SimTime(120)};
        assert_eq!(world.announce_raid(caller,KING,ABOVE,window.clone()),Err(Failure::RouteBarred),"nobody is called to a floor that cannot be reached");
        slay(&mut world,LORD,caller);
        assert_eq!(world.announce_raid(caller,KING,BELOW,window.clone()),Err(Failure::NotAllowedHere),"a town on another floor is not where this raid gathers");
        assert_eq!(world.announce_raid(caller,KING,THRONE,window.clone()),Err(Failure::NotAllowedHere),"nor is anywhere unsafe");
        world.players[caller.index()].body.location=ABOVE;
        assert_eq!(world.announce_raid(caller,KING,ABOVE,window),Ok(()));
        assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").location,Some(ABOVE));
    }

    #[test]
    fn a_front_that_stands_still_too_long_ends_the_run_as_stalled() {
        let mut world=tower(2);
        {let tuning=&mut std::sync::Arc::make_mut(&mut world.content).tuning;tuning.stall_days_first=3;tuning.stall_days=2;}
        let stalled_on=|world:&World,day:u32|{let mut later=world.clone();later.time=SimTime(day*1440);later.front_stalled()};
        assert_eq!((stalled_on(&world,2),stalled_on(&world,3)),(false,true),"the first floor may stand three days");
        // A floor cleared on the first day gives the next its own, shorter, time from the day it opened.
        world.time=SimTime(1440);slay(&mut world,LORD,PlayerId(0));
        assert_eq!((stalled_on(&world,2),stalled_on(&world,3)),(false,true));
        // Once the highest has fallen nothing is waited for.
        world.ended=None;world.bosses[1].fallen=Some((SimTime(1440),PlayerId(0)));
        assert!(!stalled_on(&world,300));
    }
}

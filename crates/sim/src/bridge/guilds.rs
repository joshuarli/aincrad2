//! Frozen company support enters the engine; completed fights retain its provenance.
use super::*;
use a2_battle::{Order,OrderScope,Outcome,ScopedOrder};
use a2_protocol::{GuildCombatOrder,GuildPower,GuildStandard};

const COMBAT_STANDARDS:[GuildStandard;8]=[
    GuildStandard::ShieldWall,GuildStandard::SwitchDrill,GuildStandard::NoOneLeftBehind,
    GuildStandard::ScoutsEyes,GuildStandard::OneVoice,GuildStandard::IronDiscipline,
    GuildStandard::Fellowship,GuildStandard::Hunters,
];

impl World {
    /// The first entries correspond to the supplied people. Membership does not
    /// itself confer command authority, and enemies never activate mutual support.
    pub(crate) fn prepare_guild_support(&self,setup:&mut Setup,party:&[PlayerId]) {
        assert!(party.len()<=setup.combatants.len(),"people have entering combatants");
        assert!(party.iter().enumerate().all(|(at,id)|!party[..at].contains(id)),"each person enters once");
        let mirrors:Vec<_>=self.content.guilds.standards.iter().filter_map(|standard|standard.condition).map(|condition|self.links.conditions[condition.index()].expect("a combat standard has its battle mirror")).collect();
        for actor in setup.combatants.iter_mut().take(party.len()) {
            actor.start_statuses.retain(|(status,_)|!mirrors.contains(status));
        }
        let mut sides:Vec<_>=setup.combatants.iter().take(party.len()).map(|actor|actor.side).collect();sides.sort();sides.dedup();
        for side in sides {
            let members:Vec<_>=party.iter().enumerate().filter(|(slot,_)|setup.combatants[*slot].side==side).map(|(_,person)|*person).collect();
            // A published issuer remains scoped even when no squad mate or target
            // is present. An ordinary guild member leading a party remains side-wide.
            for &person in &members {
                let Some(member)=self.players[person.index()].group else {continue;};
                let guild=&self.groups[member.group.index()].guild;
                let issuer=self.content.tuning.withhold_combat_support==0&&guild.level>=3&&guild.combat_commands.iter().any(|command|command.issuer==person&&command.expires>self.time&&match command.squad {
                    None=>self.guild_power(person,GuildPower::Marshal)==Ok(member.group),
                    Some(captain)=>captain==person&&guild.squads.iter().any(|squad|squad.captain==captain),
                });
                if issuer {let slot=party.iter().position(|held|*held==person).expect("issuer entered");setup.combatants[slot].order_scope=OrderScope::Recipients;}
            }
            for support in self.guild_battle_support(&members) {
                let slot=party.iter().position(|person|*person==support.person).expect("supported member entered");
                for condition in support.conditions {
                    let status=self.links.conditions[condition.index()].expect("a combat standard has its battle mirror");
                    if !setup.combatants[slot].start_statuses.iter().any(|(held,_)|*held==status) {setup.combatants[slot].start_statuses.push((status,1));}
                }
                assert!(support.standards.iter().all(|standard|self.content.guilds.standards.get(*standard as usize).is_some()),"support names authored standards");
                if let (Some(commander),Some(command))=(support.commander,support.order) {
                    let issuer=party.iter().position(|person|*person==commander).expect("command issuer entered");
                    assert_eq!(setup.combatants[issuer].side,side,"command issuer entered on the same side");
                    setup.combatants[issuer].order_scope=OrderScope::Recipients;
                    let order=match command {
                        GuildCombatOrder::FocusTarget=>setup.combatants.iter().filter(|actor|actor.side!=side).map(|actor|actor.id).min().map(Order::FocusTarget),
                        GuildCombatOrder::HoldRear=>Some(Order::HoldRear),
                        GuildCombatOrder::RetreatAt(share)=>Some(Order::RetreatAt(i32::from(share.get()))),
                    };
                    if let Some(order)=order {
                        let by=setup.combatants[issuer].id;
                        let authority=self.guild_command_authority(support.person,commander).clamp(0,1000);
                        let orders=&mut setup.combatants[slot].orders;orders.retain(|held|held.by!=by);orders.push(ScopedOrder {by,order,authority});orders.sort_by_key(|held|held.by);
                    }
                }
                if support.heartened>0&&let Some(morale)=self.battle.core.morale {
                    let entered=a2_battle::Battle::new(&self.battle,setup,a2_battle::Recorder::Log);
                    let id=setup.combatants[slot].id;
                    let start=entered.log().events.iter().find_map(|event|match event.kind {a2_battle::EventKind::GaugeChanged {actor,gauge,from,..} if actor==id&&gauge==morale=>Some(from),_=>None}).unwrap_or_else(||entered.state().actors.iter().find(|actor|actor.id==id).expect("supported member entered").gauges[morale.index()].cur);
                    let actor=&mut setup.combatants[slot];actor.start_gauges.retain(|(gauge,_)|*gauge!=morale);actor.start_gauges.push((morale,start+i32::from(support.heartened)));
                }
            }
        }
    }

    /// Entering statuses prove which standards were carried, even if a nerve
    /// outcome has since ended membership or a casualty has changed the roster.
    pub(crate) fn complete_guild_support(&mut self,setup:&Setup,party:&[PlayerId],outcome:&Outcome) {
        assert!(party.len()<=setup.combatants.len(),"people have entering combatants");
        for (slot,&person) in party.iter().enumerate() {
            let entered=&setup.combatants[slot];let Some(company)=entered.company else {continue;};
            // An order reaches a fighter who gives its issuer no authority as well; only the first can bind them.
            for command in &entered.orders {self.tallies.note(crate::instrumentation::Stage::GuildOrderCarried,None,if command.authority>0 {Ok(())}else{Err(crate::instrumentation::Reason::Distrusted)});}
            let group=GroupId(company.0);
            let Some(other)=party.iter().enumerate().filter(|(other_slot,_)|*other_slot!=slot&&setup.combatants[*other_slot].side==entered.side&&setup.combatants[*other_slot].company==Some(company)).map(|(_,person)|*person).min() else {continue;};
            let alive=outcome.carryover.iter().find(|carry|carry.actor==entered.id).expect("completed combatant has carryover").alive;
            for standard in COMBAT_STANDARDS {
                let Some(condition)=self.content.guilds.standards.get(standard as usize).and_then(|definition|definition.condition) else {continue;};
                let status=self.links.conditions[condition.index()].expect("a combat standard has its battle mirror");
                if !entered.start_statuses.iter().any(|(held,_)|*held==status) {continue;}
                self.guild_event(person,group,17,Some(other),standard as i32);
                if standard==GuildStandard::Fellowship&&alive {self.apply_condition(person,condition,1);}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille,Signed};
    use a2_content::runtime::ChronicleName;
    use crate::state::Relationship;

    fn company()->World {
        static PACK:std::sync::OnceLock<(Content,BattlePack)>=std::sync::OnceLock::new();
        let (content,battle)=PACK.get_or_init(||{let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");(a2_cardinal::compile(&root).unwrap(),a2_cardinal::battle::compile_battle(&root).unwrap())});
        let mut content=content.clone();content.population.count=4;for background in &mut content.backgrounds {background.grants.clear();}
        let mut world=World::new(&content,battle,71);
        let town=world.content.locations.iter().find(|location|location.safe).unwrap().id;
        for player in &mut world.players {player.activity=None;player.body.location=town;player.conditions.clear();player.sheet.traits.clear();player.sheet.budget=u8::try_from(a2_content::sheet::cost(&world.content,&player.sheet)).unwrap();}
        crate::guilds::tests::accept(&mut world,PlayerId(0),PlayerId(1));crate::guilds::tests::accept(&mut world,PlayerId(0),PlayerId(2));
        world.groups[0].guild.level=3;world.charter(GroupId(0));world.groups[0].guild.standards=vec![GuildStandard::ShieldWall,GuildStandard::Fellowship];world
    }
    fn setup(world:&World,party:&[PlayerId])->Setup {world.encounter_setup(party,world.content.monsters[0].id,1,EpisodeId(0),0)}
    fn standard(world:&World,kind:GuildStandard)->StatusId {world.links.conditions[world.content.guilds.standards[kind as usize].condition.unwrap().index()].unwrap()}

    #[test]
    fn guild_bridge_qualifies_each_side_and_never_counts_enemy_or_outsider_members() {
        let world=company();let party=[PlayerId(0),PlayerId(1),PlayerId(3)];let mut together=setup(&world,&party);
        world.prepare_guild_support(&mut together,&party);let shield=standard(&world,GuildStandard::ShieldWall);
        assert!(together.combatants[..2].iter().all(|actor|actor.start_statuses.contains(&(shield,1))));assert!(!together.combatants[2].start_statuses.contains(&(shield,1)));
        assert!(together.combatants[..3].iter().all(|actor|actor.order_scope==OrderScope::Side&&actor.orders.is_empty()));
        let pair=[PlayerId(0),PlayerId(1)];let mut opposed=setup(&world,&pair);opposed.combatants[1].side=MONSTERS;
        world.prepare_guild_support(&mut opposed,&pair);assert!(opposed.combatants[..2].iter().all(|actor|!actor.start_statuses.contains(&(shield,1))&&actor.orders.is_empty()));
        let solo=[PlayerId(0)];let mut alone=setup(&world,&solo);alone.combatants[0].start_statuses.push((shield,1));world.prepare_guild_support(&mut alone,&solo);
        assert!(!alone.combatants[0].start_statuses.contains(&(shield,1)),"a carried earlier standard cannot activate a lone member");
    }

    #[test]
    fn guild_bridge_scopes_captain_orders_and_retains_personal_zero_regard() {
        let mut world=company();world.join_party(PlayerId(1),PlayerId(0)).unwrap();world.form_squad(PlayerId(0),PlayerId(1),vec![PlayerId(0),PlayerId(1)]).unwrap();world.set_guild_combat_order(PlayerId(1),GuildCombatOrder::HoldRear).unwrap();
        world.players[0].relations.retain(|edge|edge.to!=PlayerId(1));world.players[0].relations.push(Relationship {reliability:[0;4],routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),to:PlayerId(1),fights:0,familiarity:Permille::ZERO,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:false,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
        let party=[PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3)];let mut fight=setup(&world,&party);world.prepare_guild_support(&mut fight,&party);
        assert_eq!(fight.combatants[0].orders,vec![ScopedOrder {by:ActorId(1),order:Order::HoldRear,authority:0}]);assert_eq!(fight.combatants[1].order_scope,OrderScope::Recipients);
        assert!(fight.combatants[2].orders.is_empty()&&fight.combatants[3].orders.is_empty());assert_eq!(fight.combatants[0].order_scope,OrderScope::Side);
        world.players[0].relations.iter_mut().find(|edge|edge.to==PlayerId(1)).unwrap().respect=Permille::new(450);
        let mut respected=setup(&world,&party);world.prepare_guild_support(&mut respected,&party);assert_eq!(respected.combatants[0].orders[0].authority,450);
        let empty=[PlayerId(1)];let mut absent=setup(&world,&empty);world.prepare_guild_support(&mut absent,&empty);
        assert_eq!(absent.combatants[0].order_scope,OrderScope::Recipients);assert!(absent.combatants[0].orders.is_empty());
        world.set_guild_combat_order(PlayerId(1),GuildCombatOrder::FocusTarget).unwrap();let mut no_target=setup(&world,&party);no_target.combatants.truncate(party.len());world.prepare_guild_support(&mut no_target,&party);
        assert_eq!(no_target.combatants[1].order_scope,OrderScope::Recipients);assert!(no_target.combatants.iter().all(|actor|actor.orders.is_empty()),"absence of a foe cannot create a side-wide fallback");
        // Withheld, the company enters with neither its standards nor its orders, and nobody is made a recipient.
        std::sync::Arc::make_mut(&mut world.content).tuning.withhold_combat_support=1;
        let mut bare=setup(&world,&party);world.prepare_guild_support(&mut bare,&party);
        let shield=standard(&world,GuildStandard::ShieldWall);
        assert!(bare.combatants.iter().all(|actor|actor.orders.is_empty()&&actor.order_scope==OrderScope::Side&&!actor.start_statuses.contains(&(shield,1))));
    }

    #[test]
    fn guild_bridge_completion_uses_frozen_support_and_grants_only_surviving_fellowship() {
        let mut world=company();let party=[PlayerId(0),PlayerId(1)];let mut fight=setup(&world,&party);world.prepare_guild_support(&mut fight,&party);fight.limits.max_ticks=2;
        fight.script=[world.battle.core.vitality,world.battle.core.blood.expect("people have blood")].into_iter().map(|gauge|a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(1),action:a2_battle::ScriptAction::Effect(ActorId(1),a2_battle::pack::Effect::Gauge {gauge,amount:a2_battle::expr::Quantity::Const(-10000),share:false,who:a2_battle::pack::Who::Target})}).collect();
        let outcome=a2_battle::resolve(&world.battle,&fight,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);assert!(!outcome.carryover.iter().find(|carry|carry.actor==ActorId(1)).unwrap().alive);
        // One fighter holds an order from an issuer they give no authority, the other from one they do.
        fight.combatants[0].orders.push(ScopedOrder {by:ActorId(1),order:Order::HoldRear,authority:0});fight.combatants[1].orders.push(ScopedOrder {by:ActorId(0),order:Order::HoldRear,authority:300});
        world.leave_group(PlayerId(0),a2_protocol::GroupLeaveReason::Company).unwrap();world.complete_guild_support(&fight,&party,&outcome);
        let carried=world.tallies.count(crate::instrumentation::Stage::GuildOrderCarried);assert_eq!((carried.attempts,carried.passed,carried.refused(crate::instrumentation::Reason::Distrusted)),(2,1,1));
        let fellowship=world.content.guilds.standards[GuildStandard::Fellowship as usize].condition.unwrap();
        assert_eq!(world.players[0].conditions.iter().map(|held|held.kind).collect::<Vec<_>>(),vec![fellowship]);assert!(world.players[1].conditions.is_empty());
        let used:Vec<_>=world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::GuildStandardUsed)).collect();assert_eq!(used.len(),4);assert!(used.iter().all(|event|event.value==0));
    }
}

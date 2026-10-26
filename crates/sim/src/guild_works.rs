//! Hall services and standing companies retain the same location and consent rules as ordinary life.
use a2_base::{fixed::mul_div,ids::*,Station};
use a2_protocol::{Failure,GuildAim,GuildBuiltWork,GuildCombatOrder,GuildPower,GuildSquad,GuildStandard,GuildWork,Proposal,Window};
use crate::{World,state::{Duty,Obligation,OStatus}};

pub(crate) struct GuildBattleSupport {
    pub person:PlayerId,pub conditions:Vec<ConditionId>,pub standards:Vec<GuildStandard>,pub commander:Option<PlayerId>,pub order:Option<GuildCombatOrder>,pub heartened:i16,
}

#[cfg(test)] mod tests {
    use super::*;
    use a2_content::guilds::{GuildLevel,GuildStandardDef,GuildWorkDef};
    const LEADER:PlayerId=PlayerId(0);
    const MEMBER:PlayerId=PlayerId(1);
    fn hall()->World {
        let mut world=crate::guilds::tests::world();
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.guilds.levels=(0..6).map(|_|GuildLevel {members:48,officers:6,standards:5,works:10,..Default::default()}).collect();
        content.guilds.works=(0..15).map(|_|GuildWorkDef {cost:20,upkeep:5,effect:2,..Default::default()}).collect();
        content.guilds.standards=(0..12).map(|_|GuildStandardDef {cost:10,cooldown_days:7,..Default::default()}).collect();
        content.dwellings.push(a2_content::DwellingDef {id:DwellingId(0),name:"Hall".into(),location:LocationId(0),rung:a2_content::DwellingRung::Lease,rent_weekly:Some(5),price:None,beds:6,comfort:2,features:Vec::new(),furnish_slots:10,describe:String::new(),drawback:String::new()});
        for name in ["guild-work-built","guild-work-dark","guild-work-lit","guild-standard-chosen","guild-squad-formed","guild-aim-set","guild-order-given"] {
            content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:450,schema:crate::tests::shipped_schema(name),consequences:Vec::new(),magnitude_curve:None});
        }
        content.resolve_runtime().unwrap();world.dwellings.push(Default::default());
        crate::guilds::tests::accept(&mut world,LEADER,MEMBER);
        world.groups[0].guild.level=3;world.charter(GroupId(0));world.groups[0].guild.halls.push(DwellingId(0));world.groups[0].purse=100;
        world
    }
    #[test] fn hall_beds_and_stations_stop_at_the_door_and_go_dark_without_upkeep() {
        let mut world=hall();let group=GroupId(0);
        std::sync::Arc::make_mut(&mut world.content).guilds.works[GuildWork::Forge as usize].station=Some(Station::Forge);
        world.build_work(LEADER,GuildWork::Dormitory,DwellingId(0)).unwrap();
        world.build_work(LEADER,GuildWork::Forge,DwellingId(0)).unwrap();
        assert_eq!(world.bed_for(&world.players[MEMBER.index()]),(crate::life::home::Bed::Home,0));
        assert_eq!(world.station(MEMBER,Station::Forge).map(|station|(station.fee,station.shift)),Some((0,2)));
        world.players[MEMBER.index()].body.location=LocationId(1);
        assert_eq!(world.guild_work_effect(MEMBER,GuildWork::Dormitory),0);
        assert!(world.station(MEMBER,Station::Forge).is_none());
        world.groups[0].purse=0;world.weekly_guild_works(group);
        assert!(world.groups[0].guild.works.iter().all(|work|!work.lit));
        world.groups[0].purse=5;world.weekly_guild_works(group);
        assert!(world.groups[0].guild.works[0].lit);assert!(!world.groups[0].guild.works[1].lit);
    }
    #[test] fn construction_and_standard_changes_validate_before_spending() {
        let mut world=hall();let before=world.snapshot();
        assert_eq!(world.build_work(MEMBER,GuildWork::Dormitory,DwellingId(0)),Err(Failure::InvalidParams));
        assert_eq!(world.snapshot(),before);
        world.choose_standard(LEADER,GuildStandard::ShieldWall,None).unwrap();
        let before=world.snapshot();
        assert_eq!(world.choose_standard(LEADER,GuildStandard::Hunters,Some(GuildStandard::ShieldWall)),Err(Failure::InvalidParams));
        assert_eq!(world.snapshot(),before);
        world.time=world.time.plus_minutes(7*a2_base::time::MINUTES_PER_DAY);
        world.choose_standard(LEADER,GuildStandard::Hunters,Some(GuildStandard::ShieldWall)).unwrap();
        assert_eq!(world.groups[0].guild.standards,[GuildStandard::Hunters]);
    }
    #[test] fn standards_need_two_members_and_preserve_input_order() {
        let mut world=hall();world.choose_standard(LEADER,GuildStandard::ShieldWall,None).unwrap();
        assert!(world.guild_battle_support(&[LEADER,MEMBER]).iter().all(|entry|entry.commander.is_none()&&entry.order.is_none()));
        world.set_guild_combat_order(LEADER,GuildCombatOrder::HoldRear).unwrap();
        assert!(world.guild_battle_support(&[LEADER]).is_empty());
        assert!(world.guild_battle_support(&[LEADER,PlayerId(2)]).is_empty());
        let support=world.guild_battle_support(&[MEMBER,LEADER,PlayerId(2)]);
        assert_eq!(support.iter().map(|entry|entry.person).collect::<Vec<_>>(),[MEMBER,LEADER]);
        assert!(support.iter().all(|entry|entry.standards==[GuildStandard::ShieldWall]&&entry.commander==Some(LEADER)&&entry.order==Some(GuildCombatOrder::HoldRear)));
        world.time=world.groups[0].guild.combat_commands[0].expires;
        assert!(world.guild_battle_support(&[LEADER,MEMBER]).iter().all(|entry|entry.commander.is_none()&&entry.order.is_none()));
    }
    #[test] fn a_lit_trophy_hall_heartens_a_joint_boss_company_away_from_the_hall() {
        let mut world=hall();
        world.build_work(LEADER,GuildWork::TrophyHall,DwellingId(0)).unwrap();world.groups[0].guild.prestige=100;
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.bosses.push(a2_content::BossDef {id:BossId(0),name:"Lord".into(),location:LocationId(1),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:100,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:0});
        let room=content.bosses[0].location;
        for who in [LEADER,MEMBER] {world.players[who.index()].body.location=room;assert_eq!(world.guild_work_effect(who,GuildWork::TrophyHall),0);}
        let support=world.guild_battle_support(&[LEADER,MEMBER,PlayerId(2)]);
        assert_eq!(support.iter().map(|entry|(entry.person,entry.heartened)).collect::<Vec<_>>(),[(LEADER,2),(MEMBER,2)]);
        assert!(world.guild_battle_support(&[LEADER]).is_empty());assert!(world.guild_battle_support(&[LEADER,PlayerId(2)]).is_empty());
        world.groups[0].guild.works[0].lit=false;
        assert!(world.guild_battle_support(&[LEADER,MEMBER]).iter().all(|entry|entry.heartened==0));
        world.groups[0].guild.works[0].lit=true;world.groups[0].guild.prestige=0;
        assert!(world.guild_battle_support(&[LEADER,MEMBER]).iter().all(|entry|entry.heartened==0));
    }
    #[test] fn the_cellar_keeps_drink_and_the_vault_keeps_other_goods() {
        let mut world=hall();let group=GroupId(0);let item=world.players[0].weapon.unwrap();
        let kind=world.items[item.index()].kind;
        world.build_work(LEADER,GuildWork::Cellar,DwellingId(0)).unwrap();
        let goods=[a2_protocol::Good::Item {item}];
        assert_eq!(world.guild_store_used(group,goods.iter()),1);
        std::sync::Arc::make_mut(&mut world.content).items[kind.index()].kind=a2_content::ItemKind::Drink;
        assert_eq!(world.guild_store_used(group,goods.iter()),0);
        assert_eq!(world.guild_store_places(group),u32::from(world.content.bands.store_places));
        world.build_work(LEADER,GuildWork::Vault,DwellingId(0)).unwrap();
        assert_eq!(world.guild_store_places(group),u32::from(world.content.bands.store_places)+2);
        world.groups[0].purse=0;world.weekly_guild_works(group);
        assert_eq!(world.guild_store_used(group,goods.iter()),1);
    }
    #[test] fn squads_require_prior_party_consent_and_reform_without_taking_other_parties() {
        let mut world=hall();
        assert_eq!(world.form_squad(LEADER,LEADER,vec![LEADER,MEMBER]),Err(Failure::InvalidParams));
        world.join_party(LEADER,MEMBER).unwrap();
        world.form_squad(LEADER,LEADER,vec![MEMBER,LEADER]).unwrap();
        world.leave_party(MEMBER);world.leave_party(LEADER);
        for person in &mut world.players {person.activity=None;}
        world.daily_guild_squads();assert_eq!(world.players[0].party,world.players[1].party);assert!(world.players[0].party.is_some());
        world.leave_party(MEMBER);world.leave_party(LEADER);
        for person in &mut world.players {person.activity=None;}
        world.join_party(PlayerId(2),MEMBER).unwrap();let elsewhere=world.players[1].party;
        world.daily_guild_squads();assert_eq!(world.players[1].party,elsewhere);assert!(world.players[0].party.is_none());
    }
    #[test] fn an_order_can_be_refused_or_kept_as_a_members_own_commitment() {
        let mut world=hall();
        let window=Window {start:world.time,end:world.time.plus_minutes(60)};
        world.guild_order(LEADER,MEMBER,LocationId(0),window.clone()).unwrap();
        let refused=world.standing.commitments.last().unwrap().id;
        let message=*world.players[1].standing.inbox.last().unwrap();world.reply(MEMBER,message,false).unwrap();
        assert_eq!(world.standing.commitments.get(refused.index()).expect("commitment ID is valid").phase,crate::state::CPhase::Refused);
        world.guild_order(LEADER,MEMBER,LocationId(0),window).unwrap();
        let kept=world.standing.commitments.last().unwrap().id;
        let message=*world.players[1].standing.inbox.last().unwrap();world.reply(MEMBER,message,true).unwrap();world.settle_commitments(MEMBER);
        assert_eq!(world.standing.commitments.get(kept.index()).expect("commitment ID is valid").phase,crate::state::CPhase::Closed);
        assert!(world.standing.commitments.get(kept.index()).expect("commitment ID is valid").obligations.iter().all(|obligation|obligation.who==MEMBER&&obligation.status==OStatus::Met));
        assert!(world.players[1].group.is_some());
    }
    #[test] fn the_mess_uses_real_store_food_and_feeds_only_members_at_the_hall() {
        let mut world=hall();
        let content=std::sync::Arc::make_mut(&mut world.content);
        let table=crate::life::larder::fixture::lay(content);
        // What the common table is laid with keeps: no cooked serving is stored.
        content.dishes.iter_mut().find(|dish|dish.item==table.bread).unwrap().keeps=true;content.resolve_runtime().unwrap();
        world=World::new(&world.content,&a2_battle::BattlePack::default(),7);
        crate::guilds::tests::accept(&mut world,LEADER,MEMBER);
        world.groups[0].guild.level=3;world.charter(GroupId(0));world.groups[0].guild.halls.push(DwellingId(0));world.groups[0].purse=100;
        world.build_work(LEADER,GuildWork::Mess,DwellingId(0)).unwrap();
        world.add_graded(LEADER,table.bread,2,2,Some(crate::ledger::Source::Birth)).unwrap();
        world.group_stow(LEADER,&a2_protocol::Bundle {goods:vec![a2_protocol::Good::Graded {kind:table.bread,grade:2,qty:2}]}).unwrap();
        for person in &mut world.players {person.larder.ate_today=false;}
        for who in [LEADER,MEMBER] {world.apply_condition(who,table.hungry,1);}
        world.players[1].body.location=LocationId(1);
        world.daily_guild_halls();
        assert!(world.players[0].larder.ate_today);assert!(!world.players[1].larder.ate_today);
        assert!(world.players[0].conditions.iter().any(|condition|condition.kind==table.fed));assert!(world.players[1].conditions.iter().any(|condition|condition.kind==table.hungry));
        assert_eq!(world.groups[0].store[0].good,a2_protocol::Good::Graded {kind:table.bread,grade:2,qty:1});
        let taking=world.groups[0].ledger.last().unwrap();assert_eq!(taking.who,LEADER);assert_eq!(taking.counterparty,Some(LEADER));
        world.daily_guild_halls();assert_eq!(world.groups[0].store[0].good,a2_protocol::Good::Graded {kind:table.bread,grade:2,qty:1});
        world.players[0].larder.ate_today=false;world.players[0].larder.pantry.push(a2_protocol::Graded {kind:table.bread,grade:2,qty:u16::MAX});
        world.daily_guild_halls();assert_eq!(world.groups[0].store[0].good,a2_protocol::Good::Graded {kind:table.bread,grade:2,qty:1});
    }
    #[test] fn the_hall_table_serves_a_members_pot_before_the_store_and_only_at_the_hall() {
        let mut world=hall();
        let content=std::sync::Arc::make_mut(&mut world.content);
        let table=crate::life::larder::fixture::lay(content);
        content.dishes.iter_mut().find(|dish|dish.item==table.bread).unwrap().keeps=true;content.resolve_runtime().unwrap();
        world=World::new(&world.content,&a2_battle::BattlePack::default(),7);
        crate::guilds::tests::accept(&mut world,LEADER,MEMBER);
        world.groups[0].guild.level=3;world.charter(GroupId(0));world.groups[0].guild.halls.push(DwellingId(0));
        world.groups[0].guild.rule=Some(a2_protocol::GuildRule::Founder);world.give_purse(LEADER,100).unwrap();
        world.build_work(LEADER,GuildWork::Mess,DwellingId(0)).unwrap();
        // Bread that keeps in the store, and the leader's pot of chowder cooked for the table.
        world.add_graded(LEADER,table.bread,2,1,Some(crate::ledger::Source::Birth)).unwrap();
        world.group_stow(LEADER,&a2_protocol::Bundle {goods:vec![a2_protocol::Good::Graded {kind:table.bread,grade:2,qty:1}]}).unwrap();
        world.add_graded(LEADER,table.chowder,3,2,Some(crate::ledger::Source::Birth)).unwrap();
        world.players[0].larder.ate_today=true;world.apply_condition(LEADER,table.fed,3);
        world.players[1].larder.ate_today=false;world.apply_condition(MEMBER,table.hungry,1);
        // Away from the hall, nothing is laid for the member.
        let away=world.players[1].body.location;world.players[1].body.location=LocationId(1);
        world.daily_guild_halls();
        assert!(!world.players[1].larder.ate_today);
        world.players[1].body.location=away;
        world.daily_guild_halls();
        assert!(world.players[1].larder.ate_today&&world.players[1].conditions.iter().any(|held|held.kind==table.fed));
        assert_eq!(world.players[1].larder.tally.hall_meals,1,"from the pot");
        assert_eq!(world.players[0].larder.pantry.iter().find(|held|held.kind==table.chowder).map(|held|held.qty),Some(1));
        assert_eq!(world.groups[0].store[0].good,a2_protocol::Good::Graded {kind:table.bread,grade:2,qty:1},"the store is left for when there is no pot");
        world.validate_invariants().unwrap();
    }
    #[test] fn a_mess_meal_is_eaten_at_the_table_with_a_full_pack() {
        let mut world=hall();
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.household.places.stack=10;
        let table=crate::life::larder::fixture::lay(content);
        // What the common table is laid with keeps: no cooked serving is stored.
        content.dishes.iter_mut().find(|dish|dish.item==table.bread).unwrap().keeps=true;content.resolve_runtime().unwrap();
        world=World::new(&world.content,&a2_battle::BattlePack::default(),7);
        crate::guilds::tests::accept(&mut world,LEADER,MEMBER);
        world.groups[0].guild.level=3;world.charter(GroupId(0));world.groups[0].guild.halls.push(DwellingId(0));
        world.groups[0].guild.rule=Some(a2_protocol::GuildRule::Founder);
        world.give_purse(LEADER,100).unwrap();
        world.build_work(LEADER,GuildWork::Mess,DwellingId(0)).unwrap();
        world.add_graded(LEADER,table.bread,2,1,Some(crate::ledger::Source::Birth)).unwrap();
        world.group_stow(LEADER,&a2_protocol::Bundle {goods:vec![a2_protocol::Good::Graded {kind:table.bread,grade:2,qty:1}]}).unwrap();
        world.add_graded(LEADER,table.chowder,2,1,Some(crate::ledger::Source::Birth)).unwrap();
        let used=world.pack_used(LEADER);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.apothecary.pack_places=u16::try_from(used).unwrap();content.apothecary.pack_per_carry=0;
        world.players[0].larder.ate_today=false;
        world.players[1].body.location=LocationId(1);
        let pantry=world.players[0].larder.pantry.clone();
        assert_eq!(crate::life::apothecary::pack_free(&world.content,&world.players[0]),0);
        let serving=a2_protocol::Good::Graded {kind:table.bread,grade:2,qty:1};
        assert!(!crate::life::apothecary::fits_all(&world.content,&world.players[0],[&serving]));
        world.daily_guild_halls();
        assert!(world.players[0].larder.ate_today);
        assert!(world.groups[0].store.is_empty());
        assert_eq!(world.players[0].larder.pantry,pantry);
        assert_eq!(world.pack_used(LEADER),used);
        let taking=world.groups[0].ledger.last().unwrap();
        assert_eq!((taking.who,taking.counterparty,taking.good.as_ref()),(LEADER,Some(LEADER),Some(&serving)));
        assert_eq!(world.ledger.items[table.bread.index()].losses[crate::ledger::Loss::Eaten as usize],1);
        world.ledger.validate(&world.ledger_holdings()).unwrap();
        world.validate_invariants().unwrap();
    }
    #[test] fn quartermaster_issues_real_draughts_before_a_joint_departure_without_remote_supply() {
        let mut world=hall();let kind=ItemKindId(1);
        world.groups[0].purse=0;world.give_purse(LEADER,100).unwrap();world.groups[0].guild.rule=Some(a2_protocol::GuildRule::Founder);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.apothecary.belt_places=2;
        content.remedies.push(a2_content::RemedyDef {item:kind,kind:a2_content::RemedyKind::QuickDraught,potency:1000,heals:150,eases:0,condition:None});
        content.guilds.standards[GuildStandard::Quartermaster as usize].effect=1;
        world.groups[0].guild.standards.push(GuildStandard::Quartermaster);
        world.add_graded(LEADER,kind,2,2,Some(crate::ledger::Source::Birth)).unwrap();
        world.group_stow(LEADER,&a2_protocol::Bundle {goods:vec![a2_protocol::Good::Graded {kind,grade:2,qty:2}]}).unwrap();
        let before=world.snapshot();world.guild_provision_company(&[LEADER]);assert_eq!(world.snapshot(),before);
        world.players[0].body.location=LocationId(1);world.players[1].body.location=LocationId(1);
        let before=world.snapshot();world.guild_provision_company(&[LEADER,MEMBER]);assert_eq!(world.snapshot(),before);
        world.players[0].body.location=LocationId(0);world.players[1].body.location=LocationId(0);
        world.join_party(LEADER,MEMBER).unwrap();
        // A standard whose supply is nothing issues nothing, and counts nothing.
        let mut unsupplied=world.clone();std::sync::Arc::make_mut(&mut unsupplied.content).guilds.standards[GuildStandard::Quartermaster as usize].effect=0;
        let before=unsupplied.snapshot();unsupplied.guild_provision_company(&[LEADER,MEMBER]);assert_eq!(unsupplied.snapshot(),before);
        let report=world.apply(LEADER,a2_protocol::Turn {acts:Vec::new(),action:a2_protocol::Action::Travel {to:LocationId(1)}});
        assert_eq!(report.action_failure,None);
        assert!(world.groups[0].store.is_empty());
        for who in [LEADER,MEMBER] {assert_eq!(world.players[who.index()].apothecary.belt,[(kind,2)]);assert!(world.players[who.index()].larder.pantry.iter().any(|held|held.kind==kind&&held.qty==1));}
        let takers:Vec<_>=world.groups[0].ledger.iter().filter(|entry|entry.kind==crate::guilds::LedgerKind::Taken).map(|entry|entry.who).collect();assert_eq!(takers,[LEADER,MEMBER]);
        assert_eq!(world.tallies.count(crate::instrumentation::Stage::QuartermasterIssue).passed,2);
        world.validate_invariants().unwrap();
    }
    #[test] fn a_sheltering_guild_can_take_the_blood_oath_before_it_is_marked_red() {
        let mut world=hall();let before=world.snapshot();
        assert_eq!(world.choose_standard(LEADER,GuildStandard::BloodOath,None),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
        world.groups[0].guild.shelter=true;assert!(!world.groups[0].guild.red);
        world.choose_standard(LEADER,GuildStandard::BloodOath,None).unwrap();
        assert_eq!(world.groups[0].guild.standards,[GuildStandard::BloodOath]);
    }
}

impl World {
    pub(crate) fn build_work(&mut self,who:PlayerId,work:GuildWork,hall:DwellingId)->Result<(),Failure> {
        let group=self.guild_power(who,GuildPower::Steward)?;
        let state=&self.groups[group.index()].guild;
        let level=self.content.guilds.levels.get(usize::from(state.level)).ok_or(Failure::InvalidParams)?;
        let def=self.content.guilds.works.get(work as usize).ok_or(Failure::InvalidParams)?;
        if !state.halls.contains(&hall)||state.works.iter().any(|held|held.kind==work)||state.works.len()>=usize::from(level.works) {return Err(Failure::InvalidParams);}
        if self.players[who.index()].body.location!=self.content.dwellings[hall.index()].location {return Err(Failure::NotAtLocation);}
        self.guild_charge(group,who,def.cost)?;
        self.groups[group.index()].guild.works.push(GuildBuiltWork {kind:work,hall,built:self.time,lit:true});
        self.guild_event(who,group,10,None,work as i32);Ok(())
    }
    pub(crate) fn choose_standard(&mut self,who:PlayerId,standard:GuildStandard,replace:Option<GuildStandard>)->Result<(),Failure> {
        let group=self.leader_group(who)?;let state=&self.groups[group.index()].guild;
        let level=self.content.guilds.levels.get(usize::from(state.level)).ok_or(Failure::InvalidParams)?;
        let def=self.content.guilds.standards.get(standard as usize).ok_or(Failure::InvalidParams)?;
        if state.level==0||state.standards.contains(&standard)||replace.is_some_and(|old|!state.standards.contains(&old))||replace.is_none()&&state.standards.len()>=usize::from(level.standards) {return Err(Failure::InvalidParams);}
        if state.standards_changed.is_some_and(|at|self.time<at.plus_minutes(u32::from(def.cooldown_days)*a2_base::time::MINUTES_PER_DAY)) {return Err(Failure::InvalidParams);}
        if standard==GuildStandard::BloodOath&&!state.shelter {return Err(Failure::InvalidParams);}
        self.guild_charge(group,who,def.cost)?;
        let state=&mut self.groups[group.index()].guild;
        if let Some(old)=replace {state.standards.retain(|held|*held!=old);}
        state.standards.push(standard);state.standards.sort_by_key(|held|*held as usize);state.standards_changed=Some(self.time);
        self.guild_event(who,group,13,None,standard as i32);Ok(())
    }
    /// A standing squad records a party its members already agreed to join. Appointment
    /// cannot conscript a member into a new party or cancel somebody else's plans.
    pub(crate) fn form_squad(&mut self,who:PlayerId,captain:PlayerId,mut members:Vec<PlayerId>)->Result<(),Failure> {
        let group=self.guild_power(who,GuildPower::Marshal)?;
        let state=&self.groups[group.index()];
        if state.guild.level<2||state.guild.squads.len()>=8||!(2..=6).contains(&members.len()) {return Err(Failure::InvalidParams);}
        members.sort();
        if !members.contains(&captain)||members.windows(2).any(|pair|pair[0]==pair[1])||members.iter().any(|member|!state.members.contains(member)||state.guild.squads.iter().any(|squad|squad.members.contains(member))) {return Err(Failure::InvalidParams);}
        let party=self.players[captain.index()].party.ok_or(Failure::InvalidParams)?;
        if self.parties[party.index()].leader!=captain||!self.parties[party.index()].active||members.iter().any(|member|self.players[member.index()].party!=Some(party)||self.players[member.index()].raid.is_some()) {return Err(Failure::InvalidParams);}
        self.groups[group.index()].guild.squads.push(GuildSquad {captain,members});
        self.groups[group.index()].guild.squads.sort_by_key(|squad|squad.captain);
        self.guild_event(who,group,14,Some(captain),0);Ok(())
    }
    pub(crate) fn set_guild_aim(&mut self,who:PlayerId,aim:Option<GuildAim>)->Result<(),Failure> {
        let group=self.leader_group(who)?;
        if self.groups[group.index()].guild.level==0||aim.as_ref().is_some_and(|aim|match aim {
            GuildAim::Boss(id)=>id.index()>=self.content.bosses.len(),GuildAim::Chart(id)=>id.index()>=self.content.locations.len(),
            GuildAim::Purse(amount)=>*amount==0,GuildAim::Recruits(count)=>*count==0||usize::from(*count)>48,
        }) {return Err(Failure::InvalidParams);}
        if self.groups[group.index()].guild.aim==aim {return Err(Failure::InvalidParams);}
        let detail=match &aim {None=>0,Some(GuildAim::Boss(_))=>1,Some(GuildAim::Chart(_))=>2,Some(GuildAim::Purse(_))=>3,Some(GuildAim::Recruits(_))=>4};
        self.groups[group.index()].guild.aim=aim;self.guild_event(who,group,15,None,detail);Ok(())
    }
    pub(crate) fn guild_order(&mut self,who:PlayerId,to:PlayerId,at:LocationId,window:Window)->Result<(),Failure> {
        let group=self.member_group(who)?;let state=&self.groups[group.index()];
        let captain=state.guild.squads.iter().any(|squad|squad.captain==who&&squad.members.contains(&to));
        if state.guild.level==0||!state.members.contains(&to)||who==to||(!captain&&self.guild_power(who,GuildPower::Marshal).is_err()) {return Err(Failure::InvalidParams);}
        if at.index()>=self.locations.len()||window.start<self.time||window.end<=window.start||!self.social_can_talk(who,to) {return Err(Failure::InvalidParams);}
        let obligations=vec![Obligation {who:to,duty:Duty::BePresent,status:OStatus::Pending}];
        self.commit_proposal(who,to,Proposal::GuildOrder {at,window:window.clone()},(window,Some(at),obligations),None)?;
        self.guild_event(who,group,16,Some(to),i32::from(at.0));Ok(())
    }
    /// Upkeep follows construction order. Unpaid rooms become dark; the same weekly
    /// service payment restores them when the purse can support them again.
    pub(crate) fn weekly_guild_works(&mut self,group:GroupId) {
        if self.groups[group.index()].guild.level==0||self.groups[group.index()].guild.works.is_empty() {return;}
        let Some(who)=self.groups[group.index()].leader else {return;};
        let limit=self.content.guilds.levels[usize::from(self.groups[group.index()].guild.level)].works;
        for index in 0..self.groups[group.index()].guild.works.len() {
            let work=self.groups[group.index()].guild.works[index].clone();
            let upkeep=self.content.guilds.works[work.kind as usize].upkeep;
            let maintained=index<usize::from(limit)&&self.groups[group.index()].guild.halls.contains(&work.hall)&&self.guild_charge(group,who,upkeep).is_ok();
            if maintained!=work.lit {
                self.groups[group.index()].guild.works[index].lit=maintained;
                self.guild_event(who,group,if maintained {12}else{11},None,work.kind as i32);
            }
        }
    }
    pub(crate) fn daily_guild_squads(&mut self) {
        let squads:Vec<_>=self.groups.iter().filter(|group|group.dissolved.is_none()&&group.guild.level>=2).flat_map(|group|group.guild.squads.iter().cloned().map(move |squad|(group.id,squad))).collect();
        for (group,squad) in squads {
            let leader=&self.players[squad.captain.index()];
            if !leader.is_alive()||!leader.group.is_some_and(|member|member.group==group)||leader.raid.is_some()||leader.activity.is_some()||leader.party.is_some_and(|party|self.parties[party.index()].leader!=squad.captain||self.parties[party.index()].suspended) {continue;}
            let at=leader.body.location;
            for member in squad.members.iter().copied().filter(|member|*member!=squad.captain) {
                let person=&self.players[member.index()];
                if !person.is_alive()||!person.group.is_some_and(|held|held.group==group)||person.body.location!=at||person.party.is_some()||person.raid.is_some()||person.activity.is_some()||self.waiting_to_join(member) {continue;}
                if self.players[squad.captain.index()].party.is_some_and(|party|self.parties[party.index()].members.len()+self.parties[party.index()].pending_members.len()>=6) {continue;}
                self.join_party(squad.captain,member).expect("available standing squad member can rejoin");
            }
        }
    }
    pub(crate) fn guild_work_effect(&self,who:PlayerId,kind:GuildWork)->i16 {
        let person=&self.players[who.index()];let Some(member)=person.group else {return 0;};
        self.groups[member.group.index()].guild.works.iter().find(|work|work.kind==kind&&work.lit&&self.content.dwellings[work.hall.index()].location==person.body.location).map_or(0,|_|self.content.guilds.works[kind as usize].effect)
    }
    pub(crate) fn guild_station(&self,who:PlayerId,station:Station)->Option<crate::life::home::StationAccess> {
        let person=&self.players[who.index()];let member=person.group?;
        self.groups[member.group.index()].guild.works.iter().find(|work|work.lit&&self.content.dwellings[work.hall.index()].location==person.body.location&&self.content.guilds.works[work.kind as usize].station==Some(station)).map(|work|crate::life::home::StationAccess {fee:0,shift:i8::try_from(self.content.guilds.works[work.kind as usize].effect).expect("station grade shift fits")})
    }
    pub(crate) fn guild_store_places(&self,group:GroupId)->u32 {
        u32::from(self.content.bands.store_places)+self.groups[group.index()].guild.works.iter().filter(|work|work.lit&&work.kind==GuildWork::Vault).map(|work|u32::try_from(self.content.guilds.works[work.kind as usize].effect.max(0)).expect("storage fits")).sum::<u32>()
    }
    pub(crate) fn guild_store_used<'a>(&self,group:GroupId,goods:impl Iterator<Item=&'a a2_protocol::Good>)->u32 {
        let cellar=self.groups[group.index()].guild.works.iter().filter(|work|work.lit&&work.kind==GuildWork::Cellar).map(|work|u32::try_from(self.content.guilds.works[work.kind as usize].effect.max(0)).expect("cellar fits")).sum::<u32>();
        let (mut drink,mut other)=(0u32,0u32);
        for good in goods {
            let kind=match good {a2_protocol::Good::Items {kind,..}|a2_protocol::Good::Graded {kind,..}=>Some(*kind),a2_protocol::Good::Item {item}=>self.items.get(item.index()).map(|held|held.kind),_=>None};
            let places=crate::life::home::places(&self.content,good);
            if kind.is_some_and(|kind|self.content.items[kind.index()].kind==a2_content::ItemKind::Drink) {drink+=places;} else {other+=places;}
        }
        other+drink.saturating_sub(cellar)
    }
    /// A shared meal uses real servings: a member's pot cooked for the hall's table first, and
    /// then the common store's food that keeps. It is laid for members at the hall who have not
    /// eaten today or whose last meal has worn off. A room without food supplies no fed
    /// condition, and a member away from the hall receives nothing.
    pub(crate) fn daily_guild_halls(&mut self) {
        let fed=self.content.fare.as_ref().map(|fare|fare.fed);
        for raw in 0..self.players.len() {
            let who=PlayerId(u32::try_from(raw).expect("player fits"));
            if !self.players[raw].is_alive() {continue;}
            let Some(member)=self.players[raw].group else {continue;};
            let mess=self.guild_work_effect(who,GuildWork::Mess).max(0);
            let wants=!self.players[raw].larder.ate_today||fed.is_some_and(|fed|!self.players[raw].conditions.iter().any(|held|held.kind==fed));
            if mess>0&&wants&&self.time.day()>=self.players[raw].nerve.course.unfed_until {
                if self.serve_from_hall_pot(who,member.group).is_some()||self.serve_from_store(who,member.group,who).is_some() {
                    if self.groups[member.group.index()].members.iter().any(|&other|other!=who&&self.players[other.index()].body.location==self.players[raw].body.location) {self.ease_nerve(who,u16::try_from(mess).expect("meal ease fits"));}
                }
            }
        }
        // The members fed, a soup kitchen lays its places for those outside the guild in want.
        self.soup_kitchens();
    }
    /// One serving of the common store's food (which keeps) handed by `server` to `diner` at the
    /// hall and eaten there, if there is a serving neither knows to harm and room for it. The
    /// serving is eaten before this ends, so it leaves no carried food and a full pack cannot
    /// block supper. Says what was eaten.
    pub(crate) fn serve_from_store(&mut self,diner:PlayerId,group:GroupId,server:PlayerId)->Option<ItemKindId> {
        let meal=self.groups[group.index()].store.iter().find_map(|lot|match lot.good {
            a2_protocol::Good::Graded {kind,grade,qty} if qty>0&&self.content.items[kind.index()].kind==a2_content::ItemKind::Food
                // Nothing is served that the one serving or the one fed knows to harm, so eating it cannot be refused.
                &&self.refuse_harmful_food(server,kind).is_ok()&&self.refuse_harmful_food(diner,kind).is_ok()&&self.refuse_harm_to_company(diner,kind).is_ok()=>Some((kind,grade)),
            _=>None,
        })?;
        let (kind,grade)=meal;
        let good=a2_protocol::Good::Graded {kind,grade,qty:1};
        let pantry=&self.players[diner.index()].larder.pantry;
        let room=pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(pantry.len()<crate::life::larder::MAX_PANTRY,|held|held.qty<u16::MAX);
        if !room {return None;}
        let mut store=self.groups[group.index()].store.clone();
        let drawn=crate::life::home::draw(&mut store,diner,&good).expect("the meal is in the store");
        self.receive(diner,&good).expect("the meal fits");
        self.groups[group.index()].store=store;
        for (of,good) in drawn {
            self.tuning_store_take(diner,crate::tuning_trace::TraceStore::Group(group),of,&good);
            let held=&mut self.groups[group.index()];
            held.note(self.time,diner,crate::guilds::LedgerKind::Taken,0,None);
            let entry=held.ledger.last_mut().expect("the meal has a taking");entry.counterparty=Some(of);entry.good=Some(good);
        }
        self.eat_or_drink(diner,kind,grade).expect("a serving of food is edible");
        Some(kind)
    }
    /// Each guild is counted separately: an outsider never activates a lone member's
    /// standard, while two members can benefit beside people from other guilds.
    pub(crate) fn guild_battle_support(&self,members:&[PlayerId])->Vec<GuildBattleSupport> {
        members.iter().filter_map(|&person|{
            let group=self.players[person.index()].group?.group;let state=&self.groups[group.index()].guild;
            if state.level==0||members.iter().filter(|&&other|self.players[other.index()].group.is_some_and(|held|held.group==group)).count()<2 {return None;}
            // Withheld, the company enters a fight without its standards or orders; hearts still lift.
            let withheld=self.content.tuning.withhold_combat_support!=0;
            let standards=if withheld {Vec::new()}else{state.standards.clone()};let mut conditions:Vec<_>=standards.iter().filter_map(|standard|self.content.guilds.standards[*standard as usize].condition).collect();conditions.sort();conditions.dedup();
            let command=if state.level>=3&&!withheld {
                state.combat_commands.iter().filter(|command|command.expires>self.time&&members.contains(&command.issuer)&&match command.squad {
                    Some(captain)=>captain==command.issuer&&state.squads.iter().any(|squad|squad.captain==captain&&squad.members.contains(&person)),
                    None=>self.guild_power(command.issuer,GuildPower::Marshal).is_ok(),
                }).max_by_key(|command|(command.squad.is_some(),command.expires,std::cmp::Reverse(command.issuer)))
            } else {None};
            let commander=command.map(|command|command.issuer);let order=command.map(|command|command.order);
            // Displayed victories hearten the guild's company wherever it fights.
            let heartened=if state.prestige>0&&state.works.iter().any(|work|work.kind==GuildWork::TrophyHall&&work.lit) {self.content.guilds.works[GuildWork::TrophyHall as usize].effect.max(0)}else{0};
            Some(GuildBattleSupport {person,conditions,standards,commander,order,heartened})
        }).collect()
    }
    /// A company draws its field supply while physically leaving the common store.
    /// Scarce lots are issued in ascending member order; nothing moves from a remote hall.
    pub(crate) fn guild_provision_company(&mut self,members:&[PlayerId]) {
        let mut recipients=members.to_vec();recipients.sort();recipients.dedup();
        for who in recipients.iter().copied() {
            let Some(member)=self.players[who.index()].group else {continue;};
            let group=&self.groups[member.group.index()];
            if group.guild.level==0||!group.guild.standards.contains(&GuildStandard::Quartermaster)
                ||self.players[who.index()].body.location!=group.address||self.guild_rank(who)==a2_protocol::GuildRank::Recruit
                ||recipients.iter().filter(|person|self.players[person.index()].is_alive()&&self.players[person.index()].body.location==group.address&&self.players[person.index()].group.is_some_and(|held|held.group==member.group)).count()<2 {continue;}
            let draught=|kind|matches!(self.content.remedy_kind(kind),Some(a2_content::RemedyKind::QuickDraught|a2_content::RemedyKind::SlowDraught));
            let player=&self.players[who.index()];
            if player.apothecary.belt.iter().any(|&(kind,grade)|draught(kind)&&player.larder.pantry.iter().any(|held|(held.kind,held.grade)==(kind,grade)&&held.qty>0)) {continue;}
            let mut belt:Vec<_>=player.apothecary.belt.iter().filter(|&&(kind,grade)|!draught(kind)&&player.larder.pantry.iter().any(|held|(held.kind,held.grade)==(kind,grade)&&held.qty>0)).map(|&(kind,grade)|a2_protocol::BeltPlace {kind,grade}).collect();
            if belt.len()>=usize::from(self.content.apothecary.belt_places).min(a2_content::MAX_BELT) {continue;}
            let units=u16::try_from(self.content.guilds.standards[GuildStandard::Quartermaster as usize].effect.max(0)).expect("authored supply fits");
            let lot=group.store.iter().filter_map(|lot|match lot.good {a2_protocol::Good::Graded {kind,grade,qty} if draught(kind)&&qty>0=>Some((kind,grade,qty)),_=>None}).min_by_key(|&(kind,grade,_)|(kind,std::cmp::Reverse(grade)));
            let Some((kind,grade,qty))=lot else {self.tallies.note(crate::instrumentation::Stage::QuartermasterIssue,None,Err(crate::instrumentation::Reason::MissingItems));continue;};let qty=qty.min(units);if qty==0 {continue;}
            let good=a2_protocol::Good::Graded {kind,grade,qty};
            let pantry_room=player.larder.pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(player.larder.pantry.len()<crate::life::larder::MAX_PANTRY,|held|held.qty.checked_add(qty).is_some());
            if !pantry_room||!crate::life::apothecary::fits_all(&self.content,player,[&good]) {self.tallies.note(crate::instrumentation::Stage::QuartermasterIssue,None,Err(crate::instrumentation::Reason::NoRoom));continue;}
            self.group_take(who,&a2_protocol::Bundle {goods:vec![good]}).expect("physical supply and pack validated");
            belt.push(a2_protocol::BeltPlace {kind,grade});self.hang_belt(who,&belt).expect("issued draught fits its belt place");
            self.tallies.note(crate::instrumentation::Stage::QuartermasterIssue,None,Ok(()));
        }
    }
    /// Rank admits the command; its weight is only the recipient's own held respect.
    pub(crate) fn guild_command_authority(&self,person:PlayerId,commander:PlayerId)->i32 {
        self.players[person.index()].relations.iter().find(|edge|edge.to==commander).map_or(0,|edge|i32::from(edge.respect.get()))
    }
    pub(crate) fn guild_lesson_minutes(&self,who:PlayerId)->u32 {
        u32::try_from(mul_div(i64::from(self.content.materials_rules.lesson_minutes),1000,1000+i64::from(self.guild_work_effect(who,GuildWork::Library).max(0)))).expect("lesson fits")
    }
}

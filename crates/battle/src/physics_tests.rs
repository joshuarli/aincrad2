use crate::{Battle, ids::*, pack::*, setup::*, engine::Ctx};

// A two-person fight with one body part and one worn armor piece keeps each
// physical effect measurable without unrelated equipment or doctrine choices.
fn pack() -> BattlePack {
    BattlePack {
        rules:Rules {rate_min:1,rate_max:2000,crit_margin:2000,upkeep_ticks:10,opening_ticks:10,tempo_tide_bound:1000,tempo_tide_surging:500,tempo_tide_pressing:100,nerve_pressed_strain:5,..Default::default()},
        core:Core {vitality:GaugeId(0),stress:Some(GaugeId(1)),fleet:Some(StatId(0)),..Default::default()},
        tags:vec!["body".into()],slots:vec!["armor".into()],
        stats:vec![StatDef {base:1000,min:1,max:2000,..Default::default()}],stat_order:vec![StatId(0)],
        gauges:vec![GaugeDef {max_base:1000,start:1000,..Default::default()},GaugeDef {max_base:1000,..Default::default()}],
        bodies:vec![BodyPlanDef {parts:vec![PartDef {weight:1,integrity:10_000,vital_share:1000,tags:vec![TagId(0)],slots:vec![EquipSlot(0)],..Default::default()}],wounded_at:400,crippled_at:800,engage:1,..Default::default()}],
        species:vec![SpeciesDef {bulk:1000,gauges:vec![GaugeId(1)],..Default::default()}],
        channels:vec![ChannelDef {sever_at:1000,..Default::default()}],
        abilities:vec![AbilityDef {target:TargetKind::Own,intents:vec![IntentKind::Idle],..Default::default()}],
        doctrines:vec![DoctrineDef::default()],
        equipment:vec![EquipmentDef {name:"armor".into(),slot:EquipSlot(0),kind:EquipKind::Armor(ArmorDef {covers:vec![(TagId(0),1000)],protection:vec![(ChannelId(0),100)],..Default::default()}),integrity:100,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),natural:false,mirrors:None}],
        ..Default::default()
    }
}
fn setup() -> Setup {
    Setup {
        seed:7,limits:Limits {max_events:100,max_ticks:100},arena:Arena {bands:1,..Default::default()},
        sides:(0..2).map(|raw|SideSetup {id:SideId(raw),objective:Objective::Kill,orders:Vec::new()}).collect(),
        combatants:(0..2).map(|raw|CombatantSetup {
            order_scope:Default::default(),orders:Vec::new(),company:None,id:ActorId(u16::from(raw)),side:SideId(raw),species:SpeciesId(0),body:BodyPlanId(0),attributes:Vec::new(),build:Default::default(),
            equipment:if raw==1 {vec![Equipped {visor_open:false,part:None,slot:EquipSlot(0),equipment:EquipmentId(0),integrity:50,quality:1000,provenance:0}]} else {Vec::new()},
            consumables:Vec::new(),qualities:Vec::new(),injuries:Vec::new(),start_shares:Vec::new(),start_gauges:Vec::new(),start_statuses:Vec::new(),knowledge:Vec::new(),bonds:Vec::new(),nerve:None,
            doctrine:DoctrineId(0),placement:Placement {band:0,slot:0,..Default::default()},leader:false,retreat_below:0,potion_below:0,
        }).collect(),script:Vec::new(),opening:None,
    }
}
fn context(battle:&Battle<'_>) -> Ctx {
    Ctx {actor:0,ability:None,via:None,aim:None,part:None,contact:None,cause:battle.st.root,depth:0,counter:0,quality:1000}
}

#[test]
fn packed_armor_wear_floor_changes_damage_through_worn_armor() {
    let mut pack=pack();
    let delivered=|pack:&BattlePack| {
        let mut battle=Battle::new(pack,&setup(),Recorder::Full);
        let spec=DamageSpec {guard_damage:0,local_tissues:Vec::new(),local_tags:Vec::new(),on_contact:Vec::new(),on_guard:Vec::new(),power:Power::Fixed(100),scale:1000,channel:Some(ChannelId(0)),accuracy:1000,penetration:0,unavoidable:false,on_hit:Vec::new()};
        battle.strike(&spec,context(&battle),1).delivered
    };
    assert_eq!(delivered(&pack),25);
    pack.battle_physics.armor_worn_protection_floor=200;
    assert_eq!(delivered(&pack),40);
}

#[test]
fn packed_fleet_sensitivity_changes_whether_a_pursuer_catches_the_fugitive() {
    let mut pack=pack();pack.rules.flee_edge=-80;
    let leaving=|pack:&BattlePack| {
        let mut battle=Battle::new(pack,&setup(),Recorder::Log);
        battle.st.actors[0].stats[0]=1500;
        battle.st.actors[0].engaged=vec![1];battle.st.actors[1].engaged=vec![0];
        battle.apply_effect(&Effect::Leave(Leave::Flee),context(&battle),0);
        battle.st.actors[0].life
    };
    assert_eq!(leaving(&pack),LifeState::Active);
    pack.battle_physics.flee_fleet_weight=200;
    assert_eq!(leaving(&pack),LifeState::Fled);
}

#[test]
fn packed_pressed_threshold_changes_stress_from_low_vitality() {
    let mut pack=pack();
    let stressed=|pack:&BattlePack| {
        let mut battle=Battle::new(pack,&setup(),Recorder::Log);
        battle.st.actors[0].gauges[0].cur=150;
        battle.tempo_upkeep(0,battle.st.root);
        battle.st.actors[0].gauges[1].cur
    };
    assert_eq!(stressed(&pack),0);
    pack.battle_physics.pressed_stress_vitality_below=200;
    assert_eq!(stressed(&pack),5);
}

#[test]
fn packed_narrow_capacity_changes_whether_another_melee_attacker_can_join() {
    let mut pack=pack();
    pack.bodies[0].engage=3;
    pack.core.ground[crate::tempo::Ground::Narrow.index()]=Some(0);
    pack.zone_tags.push(ZoneTagDef::default());
    pack.abilities.push(AbilityDef {target:TargetKind::Enemy,reach:Some(0),intents:vec![IntentKind::Damage],..Default::default()});
    pack.species[0].abilities.push(AbilityId(1));
    let target_is_legal=|pack:&BattlePack,narrow:bool| {
        let mut setup=setup();
        let mut joining=setup.combatants[0].clone();joining.id=ActorId(2);
        setup.combatants.push(joining);
        if narrow {setup.arena.zones.push(ZoneDef {id:ZoneId(0),from:0,to:0,features:Vec::new(),states:vec![0]});}
        let mut battle=Battle::new(pack,&setup,Recorder::Log);
        battle.engage(0,1,battle.st.root);
        let mut legal=Vec::new();battle.legal(2,0,&mut legal);
        let joins=legal.iter().any(|intent|intent.ability==AbilityId(1)&&intent.target==Some(ActorId(1)));
        legal.clear();battle.legal(0,0,&mut legal);
        let stays=legal.iter().any(|intent|intent.ability==AbilityId(1)&&intent.target==Some(ActorId(1)));
        (joins,stays)
    };
    pack.battle_physics.narrow_melee_capacity=1;
    assert_eq!(target_is_legal(&pack,true),(false,true));
    assert_eq!(target_is_legal(&pack,false),(true,true));
    pack.battle_physics.narrow_melee_capacity=2;
    assert_eq!(target_is_legal(&pack,true),(true,true));
    pack.bodies[0].engage=1;
    assert_eq!(target_is_legal(&pack,true),(false,true));
}

//! Behavioral checks for the shared resolver and lockstep boundary.
use crate::receipt::Receipt;
use a2_content::runtime::*;
use a2_base::ids::*;
use a2_base::{Permille,SimTime};
use a2_content::*;
use a2_protocol::*;
use crate::{World,EventKind,Controller,EndReason};

/// The schema the shipped pack authors for a chronicle kind, so a hand-built fixture
/// records its events under the same contract a real run does.
pub(crate) fn shipped_pack()->&'static Content {
    static PACK:std::sync::OnceLock<Content>=std::sync::OnceLock::new();
    PACK.get_or_init(||a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap())
}
/// The sentence the shipped telling pack gives a chronicle kind.
pub(crate) fn shipped_sentence(name:&str)->String {
    static TELLING:std::sync::OnceLock<a2_content::telling::TellingPack>=std::sync::OnceLock::new();
    let telling=TELLING.get_or_init(||a2_cardinal::telling::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),shipped_pack()).unwrap());
    telling.sentence(shipped_kind(name).id).unwrap_or_else(||panic!("the shipped telling pack has no sentence for `{name}`")).to_owned()
}
fn shipped_kind(name:&str)->&'static ChronicleKindDef {
    let pack=shipped_pack();
    pack.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap_or_else(||panic!("the shipped pack declares no chronicle kind `{name}`"))
}
pub(crate) fn shipped_consequences(name:&str)->Vec<ChronicleConsequence> {shipped_kind(name).consequences.clone()}
pub(crate) fn shipped_schema(name:&str)->ChronicleSchemaDef {shipped_kind(name).schema.clone()}
/// Puts a sentence to each named kind of the world, leaving every other kind told by its name.
pub(crate) fn tell(world:&mut World,sentences:&[(&str,&str)]) {
    let kinds=&world.content.chronicle_kinds;
    let mut pack=(*world.telling).clone();
    pack.world_fingerprint=world.content_fp;
    if pack.words.sentences.len()!=kinds.len() {pack.words.sentences=kinds.iter().map(|kind|kind.name.clone()).collect();}
    for (name,text) in sentences {
        let at=kinds.iter().position(|kind|kind.name==*name).unwrap_or_else(||panic!("the world has no kind {name}"));
        pack.words.sentences[at]=(*text).into();
    }
    world.telling=std::sync::Arc::new(pack);
}
pub(crate) fn empty_content(name:&str)->Content {
    let mut content=Content::empty(name);
    content.encounter_frequency=a2_base::calibration::Calibration::default().supplies.encounter_frequency;
    static PACK:std::sync::OnceLock<Content>=std::sync::OnceLock::new();
    content.chance_rules=PACK.get_or_init(||a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap()).chance_rules.clone();
    content.stress_causes=PACK.get().expect("loaded pack").stress_causes.clone();
    let mut attention=PACK.get().expect("loaded pack").curves.iter().find(|curve|curve.name==CurveName::LocalAttentionStrangers.name()).expect("shipped local attention curve").clone();
    attention.id=CurveId(0);content.curves.push(attention);
    content
}
pub(crate) fn fixture()->Content {
    let mut c=empty_content("fixture");
    c.tuning.player_upgrade_success_base=500;c.tuning.player_upgrade_skill_divisor=2;c.tuning.smithing_success_gain_multiplier=2;c.tuning.conflicting_evidence_divisor=2;c.tuning.misinformation_trust_divisor=5;c.tuning.encounter_group_danger_after=2;c.tuning.encounter_group_danger_cap=2;
    c.tuning.hp_base=200;c.tuning.hp_per_level=40;c.tuning.xp_first_level=1000;c.tuning.xp_growth=1150;c.tuning.encounter_xp=1000;c.tuning.max_episode_minutes=360;
    c.tuning.rest_full_hp_minutes=360;c.tuning.rest_fatigue_per_hour=150;
    c.tuning.belief_limit=256;c.tuning.relationship_limit=64;c.tuning.confidence_tell=600;
    c.tuning.default_potion_below=350;c.tuning.default_retreat_below=250;
    c.tuning.trait_drift_limit=200;
    c.population.gender_weights=vec![(a2_base::Gender::Man,1),(a2_base::Gender::Woman,1)];c.population.count=2;c.population.wallet=300;c.population.start=LocationId(0);
    c.population.weapon=ItemKindId(0);
    c.population.combat_skill=SkillId(0);c.names=vec!["One".into(),"Two".into()];c.give_blank_background();
    c.locations=vec![LocationDef {id:LocationId(0),name:"Town".into(),kind:LocationKind::Town,safe:true,level_min:0,level_max:0,hidden:false,difficulty:0,inn_price:10,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:Vec::new(),monument:false},LocationDef {id:LocationId(1),name:"Field".into(),kind:LocationKind::Field,safe:false,level_min:1,level_max:3,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:Vec::new(),monument:false}];
    c.edges=vec![EdgeDef {id:EdgeId(0),from:LocationId(0),to:LocationId(1),minutes:20,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always}];
    c.items=vec![ItemKindDef {id:ItemKindId(0),name:"Weapon".into(),kind:ItemKind::Weapon, rarity:a2_content::ItemRarity::Common,attack:20,defense:0,per_plus:4,max_plus:6,durability:100,heal:0,buy_price:100,sell_price:25, weapon_type: None, armor_slot:None},ItemKindDef {id:ItemKindId(1),name:"Potion".into(),kind:ItemKind::Consumable, rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:150,buy_price:50,sell_price:12, weapon_type: None, armor_slot:None}];
    c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:"proposal-commercial-by-greed".into(),curve:a2_base::Curve::new(&[(0,0),(1000,0)]).unwrap()});c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:"proposal-exchange-surplus".into(),curve:a2_base::Curve::new(&[(-1000,-1000),(0,0),(1000,1000)]).unwrap()});
    for (name,points) in [("gossip-worth-by-price",vec![(0,0),(40,2000),(120,6000)]),("gossip-stake-by-relevance",vec![(0,0),(1000,2000)])] {c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:name.into(),curve:a2_base::Curve::new(&points).unwrap()});}
    c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:"trust-factor".into(),curve:a2_base::Curve::new(&[(-1000,0),(0,600),(1000,1000)]).unwrap()});
    c.rel_rules.push(RelRuleDef {id:RelRuleId(0),name:"conversation".into(),trust:0,affinity:10,respect:0,familiarity:10,memory:false});
    c.skills=vec![SkillDef {id:SkillId(0),name:"combat".into()},SkillDef {id:SkillId(1),name:"smithing".into()},SkillDef {id:SkillId(2),name:"searching".into()}];
    c.vendors=vec![VendorDef {id:VendorId(0),name:"Vendor".into(),location:LocationId(0),smith:false,stock:vec![VendorStockDef {item:ItemKindId(1),price:50}]}];
    for name in ["wrong-belief-use","misinformation-harm","misinformation-attribution-unknown","goal-achieved","goal-adopted","goal-abandoned","quest-completed","discovery","explore","storylet-offer","quest-taken","hunt","hunt-episode","rest","run-ended","commitment-void","item-transferred","buy","sell","travel","travel-arrived","party-hunt","career-change","intention-change","commitment-proposed","commitment-kept","commitment-broken","commitment-withdrawn","commitment-refused","fair-trade","party-formed","party-left","raid-formed","raid-announced","conversation","misinformed","fact-sold","death","loot-after-death","retreated","flight","lasting-injury","saved","abandoned","friendly-fire","mercy","surrender"] {let id=ChronicleKindId(u16::try_from(c.chronicle_kinds.len()).unwrap());c.chronicle_kinds.push(ChronicleKindDef {id,name:name.into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
    craft_training(&mut c);
    c
}
fn craft_training(c:&mut Content) {
    for (name,points) in [("craft-practice-by-tier",vec![(0,125),(1,250),(2,500),(3,1000),(4,1000),(5,1000)]),("craft-training-ceiling-by-tier",vec![(0,200),(1,400),(2,650),(3,1000),(4,1000),(5,1000)])] {if !c.curves.iter().any(|curve|curve.name==name) {c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:name.into(),curve:a2_base::Curve::new(&points).unwrap()});}}
}
/// Gives a fixture what making needs: what a grade is worth, every station free to anyone
/// at `town` and a fire wherever there is no town, and the kinds making may record.
pub(crate) fn workshop(c:&mut Content,town:LocationId) {
    craft_training(c);
    use a2_content::{CraftingDef,Station,StationPlace,StationRule,TownDef};
    c.crafting=CraftingDef {grade_step:150,input_bonus:1,quality_per_grade:60,practice_gain:20,age_days:3,age_cap:4,work_out_margin:300,work_out_minutes:3000,take_apart_base:300,take_apart_floor:50,npc_tier:None,maker_discount:800,stock_pieces:3,collect_urgency:400,cook_urgency:300,campfire_cap:5,public_kitchen_cap:5,home_kitchen_cap:5,
        stations:Station::ALL.iter().map(|&station|if station==Station::Campfire {StationRule {station,place:StationPlace::Wild,fee:None}}else{StationRule {station,place:StationPlace::Town,fee:Some(0)}}).collect()};
    c.towns.push(TownDef {location:town,tavern:String::new(),describe:String::new(),house_dish:ItemKindId(0),house_drink:ItemKindId(0),bathhouse_fee:None,brewhouse:false,kitchen_fee:0,market_day:None,grocer_lacks:Vec::new(),rooms:0});
    for name in ["upgrade","npc-upgrade","repair","prosthetic-made","recipe-first","made-rare","masterwork","made-to-order","batch-laid","batch-opened","brewery-opened","vintage-laid","batch-spoiled","batch-inherited","recipe-worked-out","taken-apart","finest-yet"] {
        if !c.chronicle_kinds.iter().any(|kind|kind.name==name) {c.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(c.chronicle_kinds.len()).unwrap()),name:name.into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
    }
}
/// Adds a recipe of an hour's work that asks for nothing, and says which it is.
pub(crate) fn recipe(c:&mut Content,craft:SkillId,station:a2_content::Station,makes:a2_content::Made)->RecipeId {
    let id=RecipeId(u16::try_from(c.recipes.len()).unwrap());
    c.recipes.push(a2_content::RecipeDef {id,name:format!("recipe-{}",id.0),craft,station,tier:a2_content::ItemRarity::Common,makes,quantity:1,difficulty:0,minutes:60,fuel:Vec::new(),parts:Vec::new(),keys:Vec::new(),ingredients:Vec::new(),servings:None,batch_days:0,ages:false,needs_cask:false});
    id
}
mod causal_links;
fn wait(minutes:u16)->Turn {Turn {acts:Vec::new(),action:Action::Wait {minutes}}}

#[test]
fn raid_boss_action_uses_authored_duration_within_the_global_episode_cap() {
    for cap in [360,120] {
        for controller in [Controller::Heuristic,Controller::External(0)] {
            let mut c=fixture();c.tuning.max_episode_minutes=cap;
            c.locations[0].kind=LocationKind::Boss;c.locations[0].safe=false;
            c.verbs.push(VerbDef {id:VerbId(0),name:"fight-boss".into(),kind:VerbKind::Action,resolver:"fight-boss".into(),describe:"Fight".into(),min_minutes:1,max_minutes:180,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
            c.bosses.push(BossDef {id:BossId(0),name:"Boss".into(),location:LocationId(0),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:1,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:2});
            let mut w=World::new(&c,&a2_battle::BattlePack::default(),1);w.players[0].controller=controller;
            w.raids.push(crate::state::Raid {id:RaidId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],active:true,muster:None,boss:BossId(0),loot_cursor:0});
            for player in &mut w.players {player.raid=Some(RaidId(0));}
            let report=w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::FightBoss});
            assert_eq!(report.action_failure,None);assert!(report.act_failures.is_empty());
            assert_eq!(w.bosses[0].engaged_by,Some(PlayerId(0)));assert_eq!(w.bosses[0].attempts,1);
            let leader=w.players[0].activity.as_ref().unwrap();
            assert_eq!(leader.ends,SimTime(u32::from(cap.min(180))));
            assert_eq!(w.players[1].activity.as_ref().unwrap().id,leader.id);
            assert_eq!(w.players[1].activity.as_ref().unwrap().ends,leader.ends);
        }
    }
}

fn tell_contact_fixture()->World {
    let mut c=fixture();c.tuning.hop_decay=1000;
    c.facts.push(FactKindDef {id:FactKindId(0),name:"news".into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:1,cap:40});
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),1);
    w.players[0].beliefs=(0..2).map(|location|crate::state::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::FactKey {kind:FactKindId(0),a:location,b:0},value:i32::try_from(location+1).unwrap(),confidence:Permille::ONE,source:crate::state::Source::Observed,hops:0,learned:SimTime::ZERO,contested:false}).collect();
    w
}

#[test]
fn successful_multifact_tell_records_one_contact_in_each_direction() {
    let mut w=tell_contact_fixture();w.time=SimTime(1440);
    let facts=w.players[0].beliefs.iter().map(|belief|Assertion {cite_source:true,fact:belief.key.into(),value:None}).collect();
    let report=w.apply(PlayerId(0),Turn {acts:vec![Act::Tell {to:PlayerId(1),facts,incidents:Vec::new(),via:None}],action:Action::Wait {minutes:10}});
    assert!(report.act_failures.is_empty());assert_eq!(report.action_failure,None);
    assert_eq!(w.players[1].beliefs.len(),2);
    for (from,to) in [(0,1),(1,0)] {
        let edge=w.players[from].relations.iter().find(|edge|edge.to==PlayerId(to)).unwrap();
        assert_eq!(edge.familiarity.get(),10);assert_eq!(edge.affinity.get(),10);assert_eq!(edge.last_contact,w.time.day());
    }
    let contacts:Vec<_>=w.chronicle.iter().filter(|event|w.content.chronicle_kinds[event.kind.index()].name=="conversation").collect();
    assert_eq!(contacts.len(),1);assert_eq!(contacts[0].actors,vec![PlayerId(0),PlayerId(1)]);
}

#[test]
fn an_invalid_tell_shares_nothing_and_one_that_asserts_nothing_is_an_introduction() {
    for invalid in [true,false] {
        let mut w=tell_contact_fixture();
        let facts=if invalid {vec![Assertion {cite_source:true,fact:w.players[0].beliefs[0].key.into(),value:None},Assertion {cite_source:true,fact:w.players[0].beliefs[1].key.into(),value:Some(3)}]}else{Vec::new()};
        let report=w.apply(PlayerId(0),Turn {acts:vec![Act::Tell {to:PlayerId(1),facts,incidents:Vec::new(),via:None}],action:Action::Wait {minutes:10}});
        assert_eq!(report.act_failures,if invalid {vec![(0,Failure::LieNotAllowed)]}else{Vec::new()});
        assert_eq!(report.action_failure,None);assert!(w.players[1].beliefs.is_empty());
        if invalid {assert!(w.players.iter().all(|player|player.relations.is_empty()));assert!(w.chronicle.is_empty());continue;}
        // With nothing asserted the two have still spoken: each knows the other a little, and where they stood.
        let contacts:Vec<_>=w.chronicle.iter().filter(|event|w.content.chronicle_kinds[event.kind.index()].name=="conversation").collect();
        assert_eq!(contacts.len(),1);assert_eq!(contacts[0].actors,vec![PlayerId(0),PlayerId(1)]);
        for (holder,of) in [(0,PlayerId(1)),(1,PlayerId(0))] {let known=&w.players[holder].relations[0];assert_eq!((known.to,known.seen,known.dead),(of,Some(a2_protocol::Sighting {at:LocationId(0),time:w.time}),false));}
    }
}

#[test]
fn authored_upgrade_success_and_skill_rewards_control_shared_resolver_outcomes() {
    for (base,multiplier,expected_plus,expected_skill) in [(0,3,0,30),(1000,3,1,90),(1000,u16::MAX,1,1000)] {
        let mut c=fixture();c.population.count=1;c.tuning.smithing_skill_gain=30;c.items[0].rarity=a2_content::ItemRarity::Rare;workshop(&mut c,LocationId(0));
        let key=ItemKindId(u16::try_from(c.items.len()).unwrap());let mut kind=c.items[1].clone();kind.id=key;kind.name="Tempering key".into();kind.kind=ItemKind::Key;kind.rarity=a2_content::ItemRarity::Rare;kind.heal=0;c.items.push(kind);c.floor_lives.push(FloorLifeDef {floor:1,weather:Vec::new(),weather_note:String::new(),scarce:None,tempering_keys:vec![key]});
        c.tuning.player_upgrade_success_base=base;c.tuning.player_upgrade_skill_divisor=2;c.tuning.smithing_success_gain_multiplier=multiplier;
        let temper=recipe(&mut c,SkillId(1),a2_content::Station::Forge,a2_content::Made::Tempering {plus:1,success:Permille::ONE});
        c.recipes[temper.index()].tier=a2_content::ItemRarity::Rare;
        let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.players[0].slots[1]=Some(SkillId(1));w.players[0].inventory.insert(key,1);w.ledger.item_source(key,crate::ledger::Source::Birth,1);w.learn_recipe(PlayerId(0),temper);w.setup_external(PlayerId(0),0).unwrap();w.run_until(SimTime::ZERO);
        let item=w.players[0].weapon.unwrap();let report=w.submit_external(PlayerId(0),Turn {acts:Vec::new(),action:Action::Make {recipe:temper,item:Some(item),patient:None,commission:None}});
        assert!(report.act_failures.is_empty());assert_eq!(report.action_failure,None);w.run_until(SimTime(60));
        assert_eq!(w.items[item.index()].plus,expected_plus);assert_eq!(w.items[item.index()].maker,if expected_plus==0 {None}else{Some(PlayerId(0))});
        assert_eq!(w.players[0].proficiency[&SkillId(1)].get(),expected_skill);
    }
}

#[test]
fn scheduler_order_and_generation_cancel_stale_wakes() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),1);
    w.queue.clear();w.players[0].wake_gen=2;
    w.schedule(SimTime(10),EventKind::Wake {player:PlayerId(0),generation:1});
    w.schedule(SimTime(20),EventKind::Wake {player:PlayerId(0),generation:2});
    w.setup_external(PlayerId(0),0).unwrap();w.setup_external(PlayerId(1),1).unwrap();
    w.run_until(SimTime(10));assert!(w.pending_decision().is_none());
    w.run_until(SimTime(20));assert_eq!(w.pending_decision().unwrap().player,PlayerId(0));
}

#[test]
fn partial_party_raid_formation_preserves_nonattendees_episode_wakes() {
    for (attending,action) in [(vec![PlayerId(0)],Action::Wait {minutes:60}),(vec![PlayerId(1)],Action::Wait {minutes:60}),(vec![PlayerId(0),PlayerId(1)],Action::Wait {minutes:60}),(vec![PlayerId(0)],Action::HangOut {slot:0})] {
        let mut c=fixture();c.population.count=4;c.names.extend(["Three".into(),"Four".into()]);c.locations[0].tavern_sessions=vec![(1080,1140)];
        c.commitment_kinds.push(CommitmentKindDef {name:"raid-sign-up".into(),grace_minutes:0});
        c.rel_rules.push(RelRuleDef {id:RelRuleId(1),name:"commitment-kept".into(),trust:0,affinity:0,respect:0,familiarity:0,memory:false});
        c.bosses.push(BossDef {id:BossId(0),name:"Boss".into(),location:LocationId(1),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:1,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:2});
        let mut w=World::new(&c,&a2_battle::BattlePack::default(),1);w.queue.clear();
        w.join_party(PlayerId(0),PlayerId(1)).unwrap();w.join_party(PlayerId(0),PlayerId(2)).unwrap();w.queue.clear();
        for raw in 0..4 {w.setup_external(PlayerId(raw),u16::try_from(raw).unwrap()).unwrap();}
        let commitment=crate::Commitment {receipt:None,id:CommitmentId(0),created:w.time,created_by:PlayerId(3),recipient:PlayerId(3),proposal:Proposal::RaidSignup {boss:BossId(0)},window:Window {start:SimTime(60),end:SimTime(90)},location:Some(LocationId(0)),obligations:std::iter::once(PlayerId(3)).chain(attending.iter().copied()).map(|who|crate::Obligation {who,duty:crate::Duty::BePresent,status:crate::OStatus::Pending}).collect(),phase:crate::CPhase::Open,via:None};
        w.standing.commitments.push(commitment);for player in std::iter::once(PlayerId(3)).chain(attending.iter().copied()) {w.players[player.index()].standing.commitments.push(CommitmentId(0));}
        // The meeting was scheduled before the party's same-minute completion.
        w.schedule(SimTime(60),EventKind::CommitmentWindowOpen {id:CommitmentId(0)});
        assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:action.clone()}).action_failure,None);
        assert_eq!(w.apply(PlayerId(3),wait(60)).action_failure,None);
        let nonattendees:Vec<_>=(0..3).map(PlayerId).filter(|player|!attending.contains(player)).collect();
        w.run_until(SimTime(61));
        while let Some(player)=w.pending_decision().map(|pending|pending.player) {
            assert_eq!(w.submit_external(player,wait(360)).action_failure,None);w.run_until(SimTime(61));
        }
        assert_eq!(w.time,SimTime(61));assert!(w.parties[0].suspended);
        for player in nonattendees {
            let p=&w.players[player.index()];let outcome=p.last_outcome.as_ref().expect("nonattendee completes the retained episode");
            assert_eq!(outcome.action,action);assert_eq!(outcome.minutes,60);assert_eq!(p.cognition.waking_minutes,60);
            assert!(p.activity.as_ref().is_some_and(|activity|activity.started==SimTime(60)&&activity.ends> w.time));assert_eq!(p.raid,None);
        }
        w.validate_invariants().unwrap();
    }
}

#[test]
fn living_activity_may_end_now_but_cannot_be_overdue() {
    let mut w=World::new(&fixture(),&a2_battle::BattlePack::default(),1);w.queue.clear();assert_eq!(w.apply(PlayerId(0),wait(60)).action_failure,None);w.queue.clear();
    w.time=SimTime(60);w.validate_invariants().unwrap();w.time=SimTime(61);
    assert_eq!(w.validate_invariants(),Err("living player 0 activity Wait { minutes: 60 } ended at 60 before minute 61".into()));
}

#[test]
fn a_boss_authored_without_phases_stands_valid_at_its_only_phase() {
    let mut c=fixture();
    c.bosses.push(BossDef {id:BossId(0),name:"Boss".into(),location:LocationId(1),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:10,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:2});
    let w=World::new(&c,&a2_battle::BattlePack::default(),1);
    assert_eq!(w.bosses[0].phase,0);
    w.validate_invariants().unwrap();
}

#[test]
fn invalid_act_has_no_effect_and_later_acts_continue() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),2);
    let turn=Turn {acts:vec![Act::Buy {vendor:VendorId(0),item:ItemKindId(1),qty:100},Act::Buy {vendor:VendorId(0),item:ItemKindId(1),qty:1}],action:Action::Wait {minutes:10}};
    let report=w.apply(PlayerId(0),turn);
    assert_eq!(report.act_failures,vec![(0,Failure::InsufficientCol)]);
    assert_eq!(w.players[0].wallet,250);assert_eq!(w.players[0].larder.pantry.iter().map(|held|(held.kind,held.qty)).collect::<Vec<_>>(),[(ItemKindId(1),1)]);
    w.validate_invariants().unwrap();
}

#[test]
fn replacing_a_skill_resets_only_removed_proficiency() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),2);
    w.players[0].proficiency.insert(SkillId(0),Permille::new(400));
    let report=w.apply(PlayerId(0),Turn {acts:vec![Act::SetSkillSlot {slot:0,skill:SkillId(1)}],action:Action::Wait {minutes:10}});
    assert!(report.act_failures.is_empty());assert_eq!(w.players[0].proficiency[&SkillId(0)],Permille::ZERO);
    assert_eq!(w.players[0].slots,[Some(SkillId(1)),None,None]);
}

#[test]
fn external_lockstep_retry_and_snapshot_replay_preserve_hash() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);for id in 0..2 {w.setup_external(PlayerId(id),u16::try_from(id+7).unwrap()).unwrap();}
    let initial=w.snapshot();let first=w.advance_until_external().unwrap();let frozen=w.time;
    w.run_until(SimTime(100));assert_eq!(w.time,frozen);
    let invalid=w.submit_external(first,Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(99)}});assert_eq!(invalid.action_failure,Some(Failure::UnknownRoute));
    assert_eq!(w.pending_decision().unwrap().attempt,1);
    let _=w.submit_external(first,wait(10));let second=w.advance_until_external().unwrap();assert_ne!(first,second);let _=w.submit_external(second,wait(10));
    // Keep the next decisions beyond the replay window so the recorded input is complete.
    w.run_until(SimTime(9));let inputs=w.input_log.clone();let restored=World::replay_from_snapshot(&c,&a2_battle::BattlePack::default(),&initial,&inputs,SimTime(9)).unwrap();
    assert_eq!(w.hash(),restored.hash());assert!(matches!(restored.players[0].controller,Controller::External(7)));
}

#[test]
fn snapshot_version_and_content_mismatch_are_rejected() {
    let c=fixture();let w=World::new(&c,&a2_battle::BattlePack::default(),3);let mut snapshot=w.snapshot();snapshot[4]=99;
    assert!(World::restore(&c,&a2_battle::BattlePack::default(),&snapshot).unwrap_err().contains("format"));
    let mut changed=c.clone();changed.population.wallet+=1;assert!(World::restore(&changed,&a2_battle::BattlePack::default(),&w.snapshot()).unwrap_err().contains("fingerprint"));
}

#[test]
fn finite_run_cap_is_a_harness_decision() {let c=Content::empty("empty");let mut w=World::new(&c,&a2_battle::BattlePack::default(),1);w.run_until(SimTime(365*1440));assert_eq!(w.ended,None);w.finish_stalled();assert_eq!(w.ended,Some(EndReason::Stalled));}

#[test]
fn group_rest_charges_each_members_inn_and_prevalidates_all_fees() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.join_party(PlayerId(0),PlayerId(1)).unwrap();
    w.players[1].wallet=5;w.money_initial=305;
    let failed=w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Rest {hours:1}});
    assert_eq!(failed.action_failure,Some(Failure::InsufficientCol));assert_eq!(w.players[0].wallet,300);assert_eq!(w.players[1].wallet,5);assert_eq!(w.money_sinks,0);
    w.players[1].wallet=300;w.money_initial=600;
    let applied=w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Rest {hours:1}});
    assert_eq!(applied.action_failure,None);assert_eq!(w.players[0].wallet,290);assert_eq!(w.players[1].wallet,290);assert_eq!(w.money_sinks,20);w.validate_invariants().unwrap();
}

#[test]
fn obligations_cannot_make_travel_complete_in_less_than_route_time() {
    let mut c=fixture();c.facts=vec![FactKindDef {id:FactKindId(0),name:"route".into(),args:vec![FactType::Location,FactType::Location],value:FactType::Minutes,secrecy:Permille::ZERO,news:Permille::ZERO,decay_per_day:0,price:0,lie_allowed:false,truth:Some("route".into()),track:false,floor:0,cap:256}];let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);
    w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(10),end:SimTime(30)}},None).unwrap();
    w.reply(PlayerId(1),MessageId(0),true).unwrap();
    let applied=w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}});
    assert_eq!(applied.action_failure,Some(Failure::InvalidParams));assert_eq!(w.players[0].body.location,LocationId(0));assert!(w.players[0].activity.is_none());
}

#[test]
fn terminal_run_voids_every_pending_obligation_once() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);
    w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(1),window:Window {start:SimTime(50),end:SimTime(80)}},None).unwrap();
    w.reply(PlayerId(1),MessageId(0),true).unwrap();w.finish_stalled();
    assert!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations.iter().all(|o|o.status==crate::OStatus::Void));let count=w.chronicle.len();w.finish_stalled();assert_eq!(w.chronicle.len(),count);
}

#[test]
fn explicit_use_consumes_a_stack_and_has_identical_validation_for_every_controller() {
    let mut c=fixture();c.items[1].heal=0;
    c.remedies.push(a2_content::RemedyDef {item:ItemKindId(1),kind:a2_content::RemedyKind::QuickDraught,potency:1000,heals:150,eases:0,condition:None});
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.setup_external(PlayerId(1),7).unwrap();
    for raw in 0..2 {let id=PlayerId(raw);w.add_graded(id,ItemKindId(1),2,2, Some(crate::ledger::Source::Birth)).unwrap();w.players[id.index()].body.hp=30;let report=w.apply(id,Turn {acts:vec![Act::Use {kind:ItemKindId(1),grade:2,on:None}],action:Action::Wait {minutes:10}});assert_eq!(report.act_failures,Vec::new());assert_eq!(w.players[id.index()].body.hp,180);assert_eq!(w.players[id.index()].larder.pantry[0].qty,1);}
}

#[test]
fn selling_unique_gear_selects_lowest_unequipped_item_and_keeps_equipment() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);let first=w.create_item(ItemKindId(0),PlayerId(0), crate::ledger::Source::Birth);let second=w.create_item(ItemKindId(0),PlayerId(0), crate::ledger::Source::Birth);
    let equipped=w.players[0].weapon.unwrap();let result=w.apply(PlayerId(0),Turn {acts:vec![Act::Sell {vendor:VendorId(0),item:ItemKindId(0),qty:1}],action:Action::Wait {minutes:10}});
    assert_eq!(result.act_failures,Vec::new());assert_eq!(w.items[first.index()].owner,crate::ItemOwner::Destroyed);assert_eq!(w.items[second.index()].owner,crate::ItemOwner::Player(PlayerId(0)));assert_eq!(w.players[0].weapon,Some(equipped));assert_eq!(w.players[0].wallet,325);w.validate_invariants().unwrap();
    // The sale names the piece that went over the counter, and a purchase the piece that came back over it.
    let told=|w:&World,name:&str|w.chronicle.iter().rev().find(|event|c.chronicle_kinds[event.kind.index()].name==name).map(|event|event.item);
    assert_eq!(told(&w,"sell"),Some(Some(first)));
    std::sync::Arc::make_mut(&mut w.content).vendors[0].stock.push(VendorStockDef {item:ItemKindId(0),price:100});
    // Someone who is not in the middle of anything buys.
    assert_eq!(w.apply(PlayerId(1),Turn {acts:vec![Act::Buy {vendor:VendorId(0),item:ItemKindId(0),qty:1},Act::Buy {vendor:VendorId(0),item:ItemKindId(1),qty:1}],action:Action::Wait {minutes:10}}).act_failures,Vec::new());
    let bought=w.items.last().unwrap().id;
    let buys:Vec<_>=w.chronicle.iter().filter(|event|c.chronicle_kinds[event.kind.index()].name=="buy").map(|event|event.item).collect();
    assert_eq!(buys,[Some(bought),None],"a draught is bought by the count and names nothing");
}

#[test]
fn journal_renders_names_and_locations_without_another_participants_private_reasons() {
    let c=fixture();
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);tell(&mut w,&[("conversation","{speaker} talked to {partner} at {loc}: {reasons}.")]);let event=w.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(1)},LocationId(0));w.chronicle[event.index()].reasons=vec![Reason {reference:ReasonRef::Consideration {id:ConsiderationId(0),name:"private-plan".into()},weight:100}];
    let owner=w.journal(PlayerId(0));let other=w.journal(PlayerId(1));assert!(owner[0].text.contains("private-plan +100"));assert!(!other[0].text.contains("private-plan"));assert!(other[0].reasons.is_empty());assert!(other[0].text.contains("Town"));assert!(!other[0].text.contains('{'));
}

#[test]
fn rest_completion_records_recovery_and_terminal_observation_has_no_local_players() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.queue.clear();w.players[0].body.hp=10;w.players[0].body.fatigue=300;
    let applied=w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Rest {hours:1}});assert_eq!(applied.action_failure,None);
    let duplicate=w.apply(PlayerId(0),wait(10));assert_eq!(duplicate.action_failure,Some(Failure::InvalidParams));
    w.time=SimTime(60);w.complete_episode(PlayerId(0));assert_eq!(w.players[0].body.hp,50);assert_eq!(w.players[0].body.fatigue,150);assert_eq!(w.chronicle.iter().filter(|e|c.chronicle_kinds[e.kind.index()].name=="rest").count(),1);assert_eq!(w.players[0].last_outcome.as_ref().unwrap().events,vec!["rest".to_owned()]);
    w.finish_stalled();assert_eq!(w.observe(PlayerId(0)).run_end,Some(RunEnd::Stalled));w.players[0].life=crate::Life::Dead {at:w.time,event:EventId(0)};w.players[0].body.hp=0;assert!(w.observe(PlayerId(0)).here.players.is_empty());
}

#[test]
fn searching_grows_per_hunting_hour_and_stops_for_trivial_monsters() {
    let mut c=fixture();c.tuning.party_xp=vec![1000];c.tuning.xp_danger=vec![(-3,0),(0,200)];c.tuning.searching_skill_gain=50;
    let kind=ChronicleKindId(u16::try_from(c.chronicle_kinds.len()).unwrap());
    c.chronicle_kinds.push(ChronicleKindDef {id:kind,name:"fight-fought".into(),significance:10,magnitude_curve:None,schema:shipped_schema("fight-fought"),consequences:shipped_consequences("fight-fought")});
    c.locations[1].encounter_table=Some(EncounterTableId(0));c.locations[1].encounters_per_hour=1;c.locations[1].spawn_pool=10;
    c.monsters=vec![MonsterDef {id:MonsterId(0),name:"Frenzy Boar".into(),level:1,col_min:0,col_max:0,drops:Vec::new()}];c.encounter_tables=vec![EncounterTableDef {id:EncounterTableId(0),name:"Targets".into(),groups:vec![EncounterGroupDef {monster:MonsterId(0),count:1,weight:1}]}];
    let mut w=World::new(&c,crate::combat::tests::battle_pack(),3);w.queue.clear();w.players[0].body.location=LocationId(1);w.players[0].slots[1]=Some(SkillId(2));w.players[0].proficiency.insert(SkillId(2),Permille::ZERO);
    let first=w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Hunt {hours:1}});assert_eq!(first.action_failure,None);w.time=SimTime(60);w.complete_episode(PlayerId(0));assert_eq!(w.players[0].proficiency[&SkillId(2)].get(),10);
    w.players[0].body.level=4;w.players[0].body.hp_max=360;let second=w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Hunt {hours:2}});assert_eq!(second.action_failure,None);w.time=SimTime(180);w.complete_episode(PlayerId(0));assert_eq!(w.players[0].proficiency[&SkillId(2)].get(),10);assert_eq!(w.players[0].last_outcome.as_ref().unwrap().encounters_won,2);
}

#[test]
fn every_player_starts_with_the_authored_trait_ranges() {
    let mut c=fixture();c.traits=vec![TraitDef::axis(TraitId(0),"boldness"),TraitDef::axis(TraitId(1),"loyalty")];c.population.trait_ranges=vec![(TraitId(0),100,100,100),(TraitId(1),500,500,500)];
    let w=World::new(&c,&a2_battle::BattlePack::default(),3);for player in &w.players {assert_eq!(player.traits.len(),2);assert_eq!(player.traits[&TraitId(0)].get(),100);assert_eq!(player.traits[&TraitId(1)].get(),500);assert_eq!(player.base_traits,player.traits);}
}

#[test]
fn taking_a_quest_teaches_only_its_authored_truth_keys() {
    let mut c=fixture();c.facts=vec![FactKindDef {id:FactKindId(0),name:"location-exists".into(),args:vec![FactType::Location],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("location-exists".into()),track:false,floor:0,cap:256}];
    c.quests=vec![QuestDef {id:QuestId(0),name:"Find a source".into(),location:LocationId(0),needs:ItemKindId(1),quantity:1,reward:ItemKindId(0),teaches:vec![QuestFactDef {kind:FactKindId(0),a:1,b:0}]}];
    // The way there is one nobody sees from the town, so the place is not on anyone's map and what the quest says of it is news.
    c.edges[0].hidden=true;
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.players[0].beliefs.clear();let result=w.apply(PlayerId(0),Turn {acts:vec![Act::TakeQuest {quest:QuestId(0)}],action:Action::Wait {minutes:10}});assert!(result.act_failures.is_empty());assert_eq!(w.players[0].quests,vec![QuestId(0)]);assert_eq!(w.players[0].beliefs.len(),1);let belief=&w.players[0].beliefs[0];assert_eq!(belief.key,crate::FactKey {kind:FactKindId(0),a:1,b:0});assert_eq!(belief.value,1);assert_eq!(belief.confidence,Permille::ONE);assert_eq!(belief.source,crate::Source::Observed);
}

#[test]
fn successful_offer_logs_full_cast_once_and_mismatched_offer_has_no_story_effect() {
    let mut c=fixture();c.population.count=4;c.names.extend(["Three".into(),"Four".into()]);c.tuning.gossip_facts=3;
    c.facts=vec![FactKindDef {id:FactKindId(0),name:"location-exists".into(),args:vec![FactType::Location],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("location-exists".into()),track:false,floor:0,cap:256}];
    c.storylets=vec![StoryletDef {id:StoryletId(0),name:"News for a group".into(),roles:(0..3).map(|index|StoryletRoleDef {name:format!("listener-{index}"),selector:"nearby-player".into(),requires:Vec::new()}).collect(),requires:Vec::new(),considerations:Vec::new(),verb:None,offer:Some(OfferKind::ShareFacts),window_minutes:60,quantity:0,price_multiplier:1000,base_price:0,weight:1,cooldown_minutes:60,present:"News".into()}];
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);let offer=w.observe(PlayerId(0)).opportunities.into_iter().next().unwrap();assert_eq!(offer.cast.len(),4);let mut invalid=w.clone();
    let mut mismatched=offer.act.clone();if let Act::Tell {facts,..}=&mut mismatched{facts[0].value=Some(0);}else{panic!("expected tell offer");}
    let failure=invalid.apply(PlayerId(0),Turn {acts:vec![mismatched],action:Action::Wait {minutes:10}});assert_eq!(failure.act_failures,vec![(0,Failure::InvalidParams)]);assert!(invalid.storylet_cooldowns.is_empty());
    let report=w.apply(PlayerId(0),Turn {acts:vec![offer.act.clone()],action:Action::Wait {minutes:10}});assert!(report.act_failures.is_empty());let used:Vec<_>=w.chronicle.iter().filter(|event|event.kind==c.chronicle_kinds.iter().find(|kind|kind.name=="storylet-offer").unwrap().id).collect();assert_eq!(used.len(),1);assert_eq!(used[0].actors,offer.cast);
    let mut cast=[u32::MAX;4];for (slot,player) in offer.cast.iter().enumerate(){cast[slot]=player.0;}assert_eq!(w.storylet_cooldowns[&(StoryletId(0),cast)],SimTime(60));assert!(!w.observe(PlayerId(0)).opportunities.iter().any(|candidate|candidate.cast==offer.cast));
}

#[test]
fn daily_cleanup_preserves_offer_availability_at_the_expiry_boundary() {
    let c=fixture();let mut world=World::new(&c,&a2_battle::BattlePack::default(),3);world.queue.clear();world.decision_queue.clear();
    let offer=Opportunity {storylet:StoryletId(0),cast:vec![PlayerId(0),PlayerId(1)],act:Act::Tell {to:PlayerId(1),facts:Vec::new(),incidents:Vec::new(),via:Some(StoryletId(0))},description:"news".into()};
    let expired=(StoryletId(0),[0,1,u32::MAX,u32::MAX]);let active=(StoryletId(1),[0,1,u32::MAX,u32::MAX]);
    world.storylet_cooldowns.insert(expired,SimTime(360));world.storylet_cooldowns.insert(active,SimTime(361));
    world.time=SimTime(359);assert!(!world.offer_available(&offer));world.time=SimTime(360);assert!(world.offer_available(&offer));
    let mut active_offer=offer.clone();active_offer.storylet=StoryletId(1);assert!(!world.offer_available(&active_offer));
    world.schedule(SimTime(360),EventKind::DayStart);world.run_until(SimTime(360));
    assert!(!world.storylet_cooldowns.contains_key(&expired));assert_eq!(world.storylet_cooldowns.get(&active),Some(&SimTime(361)));
    assert!(world.offer_available(&offer));assert!(!world.offer_available(&active_offer));
}

#[test]
fn obligation_leave_by_allows_travel_toward_the_meeting() {
    let mut c=fixture();c.facts=vec![FactKindDef {id:FactKindId(0),name:"route".into(),args:vec![FactType::Location,FactType::Location],value:FactType::Minutes,secrecy:Permille::ZERO,news:Permille::ZERO,decay_per_day:0,price:0,lie_allowed:false,truth:Some("route".into()),track:false,floor:0,cap:256}];
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(1),window:Window {start:SimTime(30),end:SimTime(90)}},None).unwrap();w.reply(PlayerId(1),MessageId(0),true).unwrap();
    let report=w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}});assert_eq!(report.action_failure,None);assert_eq!(w.players[0].activity.as_ref().unwrap().ends,SimTime(20));
}

#[test]
fn waiting_at_a_passed_leave_by_keeps_time_moving_for_both_controllers() {
    let mut c=fixture();c.facts=vec![FactKindDef {id:FactKindId(0),name:"route".into(),args:vec![FactType::Location,FactType::Location],value:FactType::Minutes,secrecy:Permille::ZERO,news:Permille::ZERO,decay_per_day:0,price:0,lie_allowed:false,truth:Some("route".into()),track:false,floor:0,cap:256}];
    for external in [false,true] {let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);if external{w.setup_external(PlayerId(0),0).unwrap();}w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(1),window:Window {start:SimTime(30),end:SimTime(90)}},None).unwrap();w.reply(PlayerId(1),MessageId(0),true).unwrap();w.time=SimTime(10);assert_eq!(w.apply(PlayerId(0),wait(30)).action_failure,None);assert_eq!(w.players[0].activity.as_ref().unwrap().ends,SimTime(40));}
}

#[test]
fn terminal_world_rejects_turns_without_mutation_or_new_offers() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.finish_stalled();let before=w.hash();let report=w.apply(PlayerId(0),Turn {acts:vec![Act::Buy {vendor:VendorId(0),item:ItemKindId(1),qty:1}],action:Action::Wait {minutes:10}});assert_eq!(report.action_failure,Some(Failure::InvalidParams));assert_eq!(w.hash(),before);assert!(w.observe(PlayerId(0)).opportunities.is_empty());
}

#[test]
fn discovering_an_adjacent_hidden_location_does_not_mark_it_visited() {
    let mut c=fixture();c.tuning.discovery_xp=10;c.tuning.explore_minutes=60;let mut hidden=c.locations[1].clone();hidden.id=LocationId(2);hidden.name="Hidden place".into();hidden.hidden=true;c.locations.push(hidden);c.edges.push(EdgeDef {id:EdgeId(1),from:LocationId(1),to:LocationId(2),minutes:20,hidden:true,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.queue.clear();assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}}).action_failure,None);w.time=SimTime(20);w.complete_episode(PlayerId(0));assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Explore}).action_failure,None);w.time=SimTime(80);w.complete_episode(PlayerId(0));
    assert!(w.locations[2].discovered);assert_eq!(w.players[0].body.xp,20);assert_eq!(w.observe(PlayerId(0)).map.places.clone(),vec![LocationId(0),LocationId(1)]);assert_eq!(w.observe(PlayerId(0)).me.explored_locations.clone(),vec![LocationId(1)]);
}

#[test]
fn local_quotes_cover_owned_goods_services_and_actual_inn_coverage() {
    let mut c=fixture();c.vendors[0].smith=true;c.tuning.npc_repair_fee=10;c.tuning.npc_upgrade_fee=30;c.tuning.npc_success_multiplier=500;workshop(&mut c,LocationId(0));let temper=recipe(&mut c,SkillId(1),a2_content::Station::Forge,a2_content::Made::Tempering {plus:1,success:Permille::new(600)});
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.players[0].inventory.insert(ItemKindId(1),2);let view=w.observe(PlayerId(0));assert_eq!(view.here.inn,Some(InnQuote {fee:10,minutes:1080}));let vendor=&view.here.vendors[0];assert_eq!(vendor.buyback.iter().map(|quote|(quote.kind,quote.unit_price)).collect::<Vec<_>>(),vec![(ItemKindId(0),25),(ItemKindId(1),12)]);let weapon=w.players[0].weapon.unwrap();assert_eq!(vendor.services,vec![NpcServiceQuote::Repair {item:weapon,fee:10},NpcServiceQuote::Upgrade {item:weapon,plus:1,fee:30,recipe:temper,success:Permille::new(300)}]);
    assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Rest {hours:1}}).action_failure,None);w.time=SimTime(60);assert_eq!(w.observe(PlayerId(0)).here.inn,Some(InnQuote {fee:0,minutes:1020}));w.players[0].body.location=LocationId(1);let outside=w.observe(PlayerId(0));assert!(outside.here.inn.is_none());assert!(outside.here.vendors.is_empty());
}

#[test]
fn accepted_quest_requirements_remain_known_away_from_the_giver() {
    let mut c=fixture();c.quests=vec![QuestDef {id:QuestId(0),name:"Known task".into(),location:LocationId(0),needs:ItemKindId(1),quantity:2,reward:ItemKindId(0),teaches:Vec::new()},QuestDef {id:QuestId(1),name:"Unaccepted task".into(),location:LocationId(0),needs:ItemKindId(1),quantity:1,reward:ItemKindId(0),teaches:Vec::new()}];
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.queue.clear();w.players[0].inventory.insert(ItemKindId(1),2);let result=w.apply(PlayerId(0),Turn {acts:vec![Act::TakeQuest {quest:QuestId(0)}],action:Action::Travel {to:LocationId(1)}});assert_eq!(result.action_failure,None);assert!(result.act_failures.is_empty());w.time=SimTime(20);w.complete_episode(PlayerId(0));
    let view=w.observe(PlayerId(0));assert!(view.here.quest_givers.is_empty());assert_eq!(view.me.quests.len(),1);let quest=&view.me.quests[0];assert_eq!(quest.quest,QuestId(0));assert_eq!(quest.location,LocationId(0));assert_eq!(quest.needs,ItemRequirement {kind:ItemKindId(1),qty:2});assert_eq!(quest.reward,ItemKindId(0));assert!(quest.accepted);assert!(!quest.completed);assert!(w.observe(PlayerId(1)).me.quests.is_empty());
    assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(0)}}).action_failure,None);w.time=SimTime(40);w.complete_episode(PlayerId(0));let completed=w.apply(PlayerId(0),Turn {acts:vec![Act::TurnIn {quest:QuestId(0)}],action:Action::Travel {to:LocationId(1)}});assert!(completed.act_failures.is_empty());assert_eq!(completed.action_failure,None);w.time=SimTime(60);w.complete_episode(PlayerId(0));let remembered=w.observe(PlayerId(0));assert!(remembered.here.quest_givers.is_empty());assert_eq!(remembered.me.quests.len(),1);assert!(remembered.me.quests[0].completed);assert!(!remembered.me.quests[0].accepted);
}

#[test]
fn a_proposal_reveals_only_explicit_unique_goods_and_guide_fact_keys() {
    let mut c=fixture();let mut guide=c.items[0].clone();guide.id=ItemKindId(2);guide.name="Guide".into();guide.kind=ItemKind::Guide;c.items.push(guide);c.facts=vec![FactKindDef {id:FactKindId(0),name:"location-exists".into(),args:vec![FactType::Location],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("location-exists".into()),track:false,floor:0,cap:256}];
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);let guide=w.create_item(ItemKindId(2),PlayerId(0), crate::ledger::Source::Birth);let key=crate::FactKey {kind:FactKindId(0),a:1,b:0};w.items[guide.index()].author=Some(PlayerId(0));w.items[guide.index()].facts=vec![crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:crate::Source::Observed,hops:0,learned:w.time,contested:false}];let private_weapon=w.create_item(ItemKindId(0),PlayerId(0), crate::ledger::Source::Birth);
    w.propose(PlayerId(0),PlayerId(1),Proposal::Exchange {give:Bundle {goods:vec![Good::Item {item:guide}]},want:Bundle {goods:vec![Good::Col {amount:10}]},at:LocationId(0),window:Window {start:SimTime(10),end:SimTime(60)}},None).unwrap();
    let view=w.observe(PlayerId(1));assert_eq!(view.commitments[0].offered_items,vec![OfferedItem {item:guide,kind:ItemKindId(2),plus:0,durability:100,facts:vec![key.into()],author:Some(PlayerId(0))}]);assert!(!view.commitments[0].offered_items.iter().any(|item|item.item==private_weapon));assert!(!view.beliefs.iter().any(|belief|belief.fact==key.into()));assert_eq!(w.items[guide.index()].owner,crate::ItemOwner::Player(PlayerId(0)));
}

#[test]
fn completed_proposals_do_not_reveal_later_changes_to_transferred_items() {
    let mut c=fixture();for name in ["commitment-kept","fair-trade"]{c.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(c.rel_rules.len()).unwrap()),name:name.into(),trust:0,affinity:0,respect:0,familiarity:0,memory:false});}c.population.count=3;c.names.push("Three".into());let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);let item=w.create_item(ItemKindId(0),PlayerId(0), crate::ledger::Source::Birth);
    w.propose(PlayerId(0),PlayerId(1),Proposal::Exchange {give:Bundle {goods:vec![Good::Item {item}]},want:Bundle {goods:vec![Good::Col {amount:10}]},at:LocationId(0),window:Window {start:SimTime(10),end:SimTime(60)}},None).unwrap();w.reply(PlayerId(1),MessageId(0),true).unwrap();w.time=SimTime(10);w.open_commitment(CommitmentId(0));assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,crate::CPhase::Closed);assert_eq!(w.items[item.index()].owner,crate::ItemOwner::Player(PlayerId(1)));
    w.transfer_item(item,crate::ItemOwner::Player(PlayerId(2)));w.players[2].body.location=LocationId(1);w.items[item.index()].plus=5;w.items[item.index()].durability=7;
    let view=w.observe(PlayerId(0));assert!(view.commitments[0].offered_items.is_empty());assert!(!view.me.inventory.iter().any(|owned|owned.item==Some(item)));
}

#[test]
fn dungeon_exploration_uses_half_the_field_time_through_the_shared_resolver() {
    let shipped=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    for (kind,minutes) in [(LocationKind::Field,120),(LocationKind::Labyrinth,60)] {
        let mut c=fixture();c.tuning=shipped.tuning.clone();c.locations[1].kind=kind;
        let mut verb=shipped.verbs.iter().find(|verb|verb.name=="explore").unwrap().clone();verb.id=VerbId(0);c.verbs.push(verb);
        let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.queue.clear();w.players[0].body.location=LocationId(1);
        assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Explore}).action_failure,None);
        let ends=w.players[0].activity.as_ref().unwrap().ends;
        assert_eq!(ends.0-w.time.0,minutes,"the authored base duration differs only in dungeons");
        w.time=ends;w.complete_episode(PlayerId(0));
        assert_eq!(w.observe(PlayerId(0)).me.explored_locations,vec![LocationId(1)]);
    }
}

#[test]
fn searching_a_place_teaches_searching_for_all_the_time_spent_though_nothing_was_fought() {
    let mut c=fixture();c.tuning.explore_minutes=120;c.tuning.searching_skill_gain=20;
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.queue.clear();
    w.players[0].body.location=LocationId(1);w.players[0].slots[1]=Some(SkillId(2));w.players[0].proficiency.insert(SkillId(2),Permille::ZERO);
    assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Explore}).action_failure,None);
    let ends=w.players[0].activity.as_ref().unwrap().ends;let minutes=ends.0-w.time.0;
    w.time=ends;w.complete_episode(PlayerId(0));
    assert_eq!(w.players[0].explored_locations,vec![LocationId(1)]);
    assert_eq!(u32::from(w.players[0].proficiency[&SkillId(2)].get()),20*minutes/60,"twenty points an hour from nothing, with no fight to measure it by");
}

#[test]
fn visits_and_pending_searches_do_not_imply_completed_exploration() {
    let mut c=fixture();c.tuning.explore_minutes=60;let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.queue.clear();w.join_party(PlayerId(0),PlayerId(1)).unwrap();
    assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}}).action_failure,None);w.time=SimTime(20);w.complete_episode(PlayerId(0));for player in [PlayerId(0),PlayerId(1)]{let view=w.observe(player);assert!(view.map.places.contains(&LocationId(1)));assert!(view.me.explored_locations.is_empty());}
    assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Explore}).action_failure,None);assert!(w.observe(PlayerId(0)).me.explored_locations.is_empty());w.time=SimTime(80);w.complete_episode(PlayerId(0));
    for player in [PlayerId(0),PlayerId(1)]{assert_eq!(w.observe(player).me.explored_locations.clone(),vec![LocationId(1)]);}
    assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Explore}).action_failure,None);w.time=SimTime(140);w.complete_episode(PlayerId(0));assert_eq!(w.players[0].explored_locations,vec![LocationId(1)]);
}

#[test]
fn external_retry_exhaustion_preserves_rejection_when_fallback_wait_completes() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.setup_external(PlayerId(0),0).unwrap();w.setup_external(PlayerId(1),1).unwrap();let player=w.advance_until_external().unwrap();assert_eq!(player,PlayerId(0));
    for _ in 0..3 {let report=w.submit_external(player,Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(99)}});assert_eq!(report.action_failure,Some(Failure::UnknownRoute));}
    let metrics=&w.players[player.index()].cognition;assert_eq!((metrics.turn_attempts,metrics.rejected_actions,metrics.rejected_acts,metrics.retry_fallbacks),(3,3,0,1));
    assert_eq!(w.observe(player).failures,vec![Failure::UnknownRoute]);assert_eq!(w.players[0].activity.as_ref().unwrap().action,Action::Wait {minutes:30});let other=w.advance_until_external().unwrap();assert_eq!(other,PlayerId(1));assert_eq!(w.submit_external(other,wait(60)).action_failure,None);assert_eq!(w.advance_until_external(),Some(player));
    let view=w.observe(player);assert_eq!(view.failures,vec![Failure::UnknownRoute]);assert_eq!(view.last_outcome.as_ref().unwrap().action,Action::Wait {minutes:30});assert_eq!(view.last_outcome.as_ref().unwrap().minutes,30);
}

#[test]
fn rejected_retry_wait_keeps_a_wandering_external_player_scheduled() {
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);
    w.setup_external(PlayerId(0),0).unwrap();w.setup_external(PlayerId(1),1).unwrap();
    w.players[0].nerve.course.wandering_until=2;
    let player=w.advance_until_external().unwrap();assert_eq!(player,PlayerId(0));
    for _ in 0..3 {let report=w.submit_external(player,Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(99)}});assert_eq!(report.action_failure,Some(Failure::UnknownRoute));}
    assert!(w.players[0].activity.is_none());
    assert_eq!(w.observe(player).failures,vec![Failure::UnknownRoute]);
    assert!(w.queue.iter().any(|((at,_),event)|*at==SimTime(30)&&matches!(event,EventKind::Wake {player:pending,generation} if *pending==player&&*generation==w.players[player.index()].wake_gen)));
    let other=w.advance_until_external().unwrap();assert_eq!(other,PlayerId(1));
    assert_eq!(w.submit_external(other,wait(60)).action_failure,None);
    assert_eq!(w.advance_until_external(),Some(player));assert_eq!(w.time,SimTime(30));
    assert_eq!(w.observe(player).failures,vec![Failure::UnknownRoute]);
}

#[test]
fn rejected_retry_wait_keeps_a_wandering_native_player_scheduled() {
    let c=false_route_plan_fixture();let mut w=misinformed_route_world(&c);
    w.players[0].nerve.course.wandering_until=2;w.run_until(SimTime::ZERO);
    assert_eq!(w.players[0].cognition.retry_fallbacks,1);
    assert!(w.players[0].activity.is_none());
    assert_eq!(w.observe(PlayerId(0)).failures,vec![Failure::NotAllowedHere]);
    assert!(w.queue.iter().any(|((at,_),event)|*at==SimTime(30)&&matches!(event,EventKind::Wake {player:PlayerId(0),generation} if *generation==w.players[0].wake_gen)));
    w.run_until(SimTime(30));assert_eq!(w.players[0].cognition.retry_fallbacks,2);
    assert_eq!(w.observe(PlayerId(0)).failures,vec![Failure::NotAllowedHere]);
}

#[test]
fn followers_acknowledge_with_wait_or_leave_before_an_independent_action() {
    for external in [false,true] {let mut c=fixture();c.locations[1].encounter_table=Some(EncounterTableId(0));c.encounter_tables=vec![EncounterTableDef {id:EncounterTableId(0),name:"Field encounters".into(),groups:vec![EncounterGroupDef {monster:MonsterId(0),count:1,weight:1}]}];c.monsters=vec![MonsterDef {id:MonsterId(0),name:"Field creature".into(),level:1,col_min:0,col_max:0,drops:Vec::new()}];let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.players[0].body.location=LocationId(1);w.players[1].body.location=LocationId(1);w.join_party(PlayerId(0),PlayerId(1)).unwrap();if external{w.setup_external(PlayerId(1),0).unwrap();}
        assert_eq!(w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Hunt {hours:1}}).action_failure,None);let activity=w.players[1].activity.clone();
        let refused=w.apply(PlayerId(1),Turn {acts:Vec::new(),action:Action::Hunt {hours:1}});assert_eq!(refused.action_failure,Some(Failure::NotAllowedHere));assert_eq!(w.players[1].activity,activity);assert_eq!(w.observe(PlayerId(1)).failures,vec![Failure::NotAllowedHere]);
        assert_eq!(w.apply(PlayerId(1),wait(30)).action_failure,None);assert_eq!(w.players[1].activity,activity);
        let independent=w.apply(PlayerId(1),Turn {acts:vec![Act::LeaveParty],action:Action::Hunt {hours:1}});assert_eq!(independent.action_failure,None);assert!(independent.act_failures.is_empty());assert_eq!(w.players[1].party,None);assert_ne!(w.players[1].activity,activity);
    }
}

#[test]
fn heuristic_retry_exhaustion_keeps_the_failure_after_waiting() {
    let c=false_route_plan_fixture();
    let mut w=misinformed_route_world(&c);w.run_until(SimTime(0));let metrics=&w.players[0].cognition;assert_eq!((metrics.turn_attempts,metrics.rejected_actions,metrics.rejected_acts,metrics.retry_fallbacks),(3,3,0,1));assert_eq!(w.players[0].activity.as_ref().unwrap().action,Action::Wait {minutes:30});assert_eq!(w.observe(PlayerId(0)).failures,vec![Failure::UnknownRoute]);w.run_until(SimTime(30));let view=w.observe(PlayerId(0));assert_eq!(view.failures,vec![Failure::UnknownRoute]);assert_eq!(view.last_outcome.as_ref().unwrap().action,Action::Wait {minutes:30});assert_eq!(view.last_outcome.as_ref().unwrap().minutes,30);
}

fn persistent_plan_fixture()->Content {
    let mut c=fixture();c.tuning.emergency_hp=200;c.tuning.emergency_fatigue=800;
    for name in ["risk-levels-by-boldness","policy-potion-by-boldness","policy-retreat-by-boldness","policy-talk-by-sociability","policy-share-by-greed"] {c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:name.into(),curve:a2_base::Curve::new(&[(0,0),(1000,0)]).unwrap()});}
    c.careers=vec![CareerDef {id:CareerId(0),name:"Practice".into(),slot:None,goals:vec![(GoalKindId(0),600)],considerations:Vec::new(),settled:None}];c.goals=vec![GoalDef {id:GoalKindId(0),name:"level-up".into(),complete:"level-at-least".into(),abandon_after_failures:100,abandon_if:Vec::new(),methods:vec![MethodId(0)]}];c.verbs=vec![VerbDef {id:VerbId(0),name:"hunt".into(),kind:VerbKind::Action,resolver:"hunt".into(),describe:"Hunt".into(),min_minutes:60,max_minutes:60,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()}];c.methods=vec![MethodDef {says: String::new(), id:MethodId(0),name:"Invalid safe-town hunting plan".into(),goal:GoalKindId(0),min_minutes:60,considerations:Vec::new(),steps:vec![StepDef {operator:StepOperator::Verb(VerbId(0)),selector:None,argument:None,until:None}]}];
    c
}

fn false_route_plan_fixture()->Content {
    let mut c=persistent_plan_fixture();c.edges.clear();c.verbs[0].name="travel".into();c.verbs[0].resolver="travel".into();c.verbs[0].min_minutes=20;c.verbs[0].max_minutes=20;c.methods[0].name="Travel to a believed training field".into();c.methods[0].steps[0].selector=Some("best-hunting-zone".into());
    for (name,args,value) in [("location-exists",vec![FactType::Location],FactType::Bool),("route",vec![FactType::Location,FactType::Location],FactType::Minutes),("zone-danger",vec![FactType::Location],FactType::Level)] {c.facts.push(FactKindDef {id:FactKindId(u16::try_from(c.facts.len()).unwrap()),name:name.into(),args,value,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:Some(name.into()),track:false,floor:100,cap:40});}c
}

fn misinformed_route_world(content:&Content)->World {
    let mut world=World::new(content,&a2_battle::BattlePack::default(),3);
    for (kind,a,b,value) in [(FactKindId(0),1,0,1),(FactKindId(1),0,1,20),(FactKindId(2),1,0,1)] {world.learn(PlayerId(0),crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::FactKey {kind,a,b},value,confidence:Permille::ONE,source:crate::Source::Told(PlayerId(1)),hops:1,learned:SimTime::ZERO,contested:false});}world
}

#[test]
fn actual_goal_lifecycle_is_chronicled_without_mistaking_success_for_abandonment() {
    let mut c=persistent_plan_fixture();c.verbs[0].name="wait".into();c.verbs[0].resolver="wait".into();c.verbs[0].min_minutes=30;c.verbs[0].max_minutes=30;
    let curve=CurveId(u16::try_from(c.curves.len()).unwrap());c.curves.push(CurveDef {id:curve,name:"Observed level appeal".into(),curve:a2_base::Curve::new(&[(0,0),(1000,1000)]).unwrap()});c.considerations=vec![ConsiderationDef {says: String::new(), id:ConsiderationId(0),name:"Level experience".into(),input:"level".into(),argument:None,curve,weight:1000}];c.careers[0].considerations=vec![WeightedConsideration {consideration:ConsiderationId(0),gate:false}];
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);tell(&mut w,&[("goal-adopted","{seeker} {goal}: {reasons}."),("goal-abandoned","{seeker} {goal}: {reasons}."),("goal-achieved","{seeker} {goal}: {reasons}.")]);w.run_until(SimTime(0));assert_eq!(w.chronicle.iter().filter(|event|event.actors==vec![PlayerId(0)]&&c.chronicle_kinds[event.kind.index()].name=="goal-adopted").count(),1);
    w.gain_xp(PlayerId(0),1000);w.run_until(SimTime(30));let goals:Vec<_>=w.chronicle.iter().filter(|event|event.actors==vec![PlayerId(0)]&&c.chronicle_kinds[event.kind.index()].name.starts_with("goal-")).collect();assert_eq!(goals.iter().map(|event|c.chronicle_kinds[event.kind.index()].name.as_str()).collect::<Vec<_>>(),vec!["goal-adopted","goal-achieved"]);assert!(goals.iter().all(|event|event.value==i32::from(GoalKindId(0).0)));assert!(goals.iter().all(|event|event.reasons.iter().any(|reason|matches!(reason.reference,ReasonRef::Consideration {id:ConsiderationId(0),..}))));
    let journal=w.journal(PlayerId(0));let achieved=journal.iter().find(|entry|w.content.chronicle_kinds[entry.kind.index()].name=="goal-achieved").unwrap();assert!(achieved.text.contains("level-up"));assert!(achieved.text.contains("Level experience"));assert!(!achieved.text.contains('{'));
    let mut failures=false_route_plan_fixture();failures.goals[0].abandon_after_failures=1;let mut abandoned=misinformed_route_world(&failures);abandoned.run_until(SimTime(0));let events:Vec<_>=abandoned.chronicle.iter().filter(|event|event.actors==vec![PlayerId(0)]&&failures.chronicle_kinds[event.kind.index()].name.starts_with("goal-")).map(|event|failures.chronicle_kinds[event.kind.index()].name.as_str()).collect();assert_eq!(events,vec!["goal-adopted","goal-abandoned"]);
}

fn shock_fixture()->Content {
    let mut c=fixture();c.tuning.narrow_survival_hp_threshold=100;c.tuning.wealth_loss_threshold=500;c.tuning.trait_drift_significance=100;
    c.traits=vec![TraitDef::axis(TraitId(0),"boldness"),TraitDef::axis(TraitId(1),"greed")];c.population.trait_ranges=vec![(TraitId(0),500,500,500),(TraitId(1),500,500,500)];
    c.drift=vec![DriftRuleDef {id:DriftRuleId(0),name:"narrow-survival".into(),changes:vec![(TraitId(0),-50)]},DriftRuleDef {id:DriftRuleId(1),name:"wealth-loss".into(),changes:vec![(TraitId(1),40)]}];
    for name in ["near-death","wealth-loss","trait-drift"] {c.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(c.chronicle_kinds.len()).unwrap()),name:name.into(),significance:100,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}c
}

#[test]
fn fresh_episode_harm_queues_a_private_survival_shock_once() {
    let c=shock_fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);assert_eq!(w.apply(PlayerId(0),wait(30)).action_failure,None);w.players[0].body.hp=20;w.players[0].episode_damage=220;w.time=SimTime(30);w.complete_episode(PlayerId(0));
    let shock=w.observe(PlayerId(0)).mind.recent_shock.unwrap();assert_eq!(c.chronicle_kinds[w.chronicle[shock.event.index()].kind.index()].name,"near-death");assert_eq!(w.players[0].pending_drift[&TraitId(0)],-50);assert!(w.observe(PlayerId(1)).mind.recent_shock.is_none());
    assert_eq!(w.apply(PlayerId(0),wait(30)).action_failure,None);w.time=SimTime(60);w.complete_episode(PlayerId(0));assert_eq!(w.players[0].pending_drift[&TraitId(0)],-50);assert_eq!(w.chronicle.iter().filter(|event|c.chronicle_kinds[event.kind.index()].name=="near-death").count(),1);
}

#[test]
fn weekly_drift_logs_only_actual_threshold_crossings_and_restores() {
    let c=shock_fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.queue.clear();
    for day in 0..5 {w.move_clock(SimTime(day*1440));w.apply_drift(PlayerId(0),DriftName::NarrowSurvival);w.apply_pending_drift(PlayerId(0));}
    assert_eq!(w.players[0].traits[&TraitId(0)].get(),300);let events:Vec<_>=w.chronicle.iter().filter(|event|c.chronicle_kinds[event.kind.index()].name=="trait-drift").collect();assert_eq!(events.len(),1);assert_eq!(events[0].value,-150);
    let restored=World::restore(&c,&a2_battle::BattlePack::default(),&w.snapshot()).unwrap();assert_eq!(w.hash(),restored.hash());w.time=SimTime(12*1440);w.apply_pending_drift(PlayerId(0));assert!(!w.players[0].drift_week[&TraitId(0)].above_threshold);assert_eq!(w.players[0].drift_week[&TraitId(0)].changes,[0;7]);
}

#[test]
fn weekly_wealth_loss_triggers_once_until_recovery() {
    let c=shock_fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.setup_external(PlayerId(0),0).unwrap();w.setup_external(PlayerId(1),1).unwrap();assert_eq!(w.advance_until_external(),Some(PlayerId(0)));
    assert_eq!(w.submit_external(PlayerId(0),Turn {acts:vec![Act::Buy {vendor:VendorId(0),item:ItemKindId(1),qty:3}],action:Action::Wait {minutes:360}}).action_failure,None);w.time=SimTime(1440);
    w.review_wealth(PlayerId(0));let shock=w.observe(PlayerId(0)).mind.recent_shock.unwrap();assert_eq!(c.chronicle_kinds[w.chronicle[shock.event.index()].kind.index()].name,"wealth-loss");assert_eq!(w.players[0].pending_drift[&TraitId(1)],40);w.review_wealth(PlayerId(0));assert_eq!(w.players[0].pending_drift[&TraitId(1)],40);
    w.players[0].wallet=300;w.review_wealth(PlayerId(0));w.players[0].wallet=150;w.review_wealth(PlayerId(0));assert_eq!(w.players[0].pending_drift[&TraitId(1)],80);
}

#[test]
fn external_daily_observation_contains_applied_drift_before_input() {
    let c=shock_fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.queue.clear();w.setup_external(PlayerId(0),0).unwrap();w.setup_external(PlayerId(1),1).unwrap();w.players[0].last_review_day=0;w.apply_drift(PlayerId(0),DriftName::NarrowSurvival);w.schedule(SimTime(1440),EventKind::Wake {player:PlayerId(0),generation:0});
    assert_eq!(w.advance_until_external(),Some(PlayerId(0)));let view=w.observe(PlayerId(0));assert_eq!(view.mind.traits.iter().find(|trait_|trait_.kind==TraitId(0)).unwrap().value.get(),450);assert!(w.players[0].pending_drift.is_empty());assert!(w.input_log.is_empty());
}

fn profession_facts()->Vec<FactKindDef> {
    vec![FactKindDef {id:FactKindId(0),name:"player-skill".into(),args:vec![FactType::Player,FactType::Skill],value:FactType::Proficiency,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:15,price:0,lie_allowed:false,truth:Some("player-skill".into()),track:false,floor:100,cap:40}]
}

#[test]
fn a_chosen_profession_is_said_in_an_introduction_and_kept_of_the_speaker_without_mind_access() {
    let mut c=persistent_plan_fixture();c.facts=profession_facts();c.verbs[0].name="wait".into();c.verbs[0].resolver="wait".into();c.verbs[0].min_minutes=30;c.verbs[0].max_minutes=30;
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.setup_external(PlayerId(1),0).unwrap();w.run_until(SimTime(0));
    assert_eq!(w.observe(PlayerId(0)).mind.career,Some(CareerId(0)));assert!(w.observe(PlayerId(1)).relationships.is_empty(),"nobody knows what a stranger does");
    let private_mind=w.players[1].mind.clone();w.time=SimTime(30);w.complete_episode(PlayerId(0));let report=w.apply(PlayerId(0),Turn {acts:vec![Act::Tell {to:PlayerId(1),facts:Vec::new(),incidents:Vec::new(),via:None}],action:Action::Wait {minutes:30}});assert!(report.act_failures.is_empty());assert_eq!(report.action_failure,None);assert_eq!(w.players[1].mind,private_mind);
    let receiver=w.observe(PlayerId(1));let [known]=&receiver.relationships[..] else {panic!("they know the one who spoke: {:?}",receiver.relationships);};
    assert_eq!((known.player,known.occupation,known.seen,known.dead),(PlayerId(0),Some(CareerId(0)),Some(a2_protocol::Sighting {at:LocationId(0),time:SimTime(30)}),false));
    assert!(receiver.beliefs.iter().all(|belief|belief.fact.a!=0),"what someone does is no belief: {:?}",receiver.beliefs);
}

#[test]
fn either_controller_can_observe_and_tell_its_own_slotted_skill() {
    for external in [false,true] {let mut c=fixture();c.facts=profession_facts();c.tuning.hop_decay=1000;let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);if external{w.setup_external(PlayerId(0),0).unwrap();}let receiver_mind=w.players[1].mind.clone();let fact=FactRef {kind:FactKindId(0),a:0,b:1};
        let report=w.apply(PlayerId(0),Turn {acts:vec![Act::SetSkillSlot {slot:1,skill:SkillId(1)},Act::Tell {to:PlayerId(1),facts:vec![Assertion {cite_source:true,fact:fact.clone(),value:None}],incidents:Vec::new(),via:None}],action:Action::Wait {minutes:30}});assert!(report.act_failures.is_empty());assert_eq!(report.action_failure,None);let self_view=w.observe(PlayerId(0));assert!(self_view.beliefs.iter().any(|belief|belief.fact==fact&&belief.value==0&&belief.source==BeliefSource::Observed));assert!(w.observe(PlayerId(1)).beliefs.iter().any(|belief|belief.fact==fact&&belief.value==0));assert_eq!(w.players[1].mind,receiver_mind);
    }
}

#[test]
fn perceived_group_membership_stays_local_and_ignores_dead_players() {
    let mut c=fixture();c.population.count=4;c.names=vec!["One".into(),"Two".into(),"Three".into(),"Four".into()];let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);w.join_party(PlayerId(0),PlayerId(1)).unwrap();w.join_party(PlayerId(2),PlayerId(3)).unwrap();w.players[2].body.location=LocationId(1);w.players[3].life=crate::Life::Dead {at:SimTime::ZERO,event:EventId(0)};w.players[3].body.hp=0;
    let view=w.observe(PlayerId(0));assert_eq!(view.here.players.len(),1);assert_eq!(view.here.players[0].player,PlayerId(1));assert_eq!(view.here.players[0].party,Some(PartyId(0)));assert_eq!(view.here.players[0].raid,None);
    w.players[1].body.location=LocationId(1);assert!(w.observe(PlayerId(0)).here.players.is_empty());
}

#[test]
fn relationship_memory_uses_its_actual_event_minute_without_other_private_history() {
    let mut c=fixture();c.population.count=3;c.names.push("Three".into());c.memory_kinds=vec![MemoryKindDef {id:MemoryKindId(0),name:"misinformed-me".into()}];c.rel_rules=vec![RelRuleDef {id:RelRuleId(0),name:"misinformed-me".into(),trust:-160,affinity:0,respect:0,familiarity:10,memory:true}];
    c.facts=vec![FactKindDef {id:FactKindId(0),name:"news".into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:1,cap:40}];
    let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);
    w.time=SimTime(431);let wrong=crate::FactKey {kind:FactKindId(0),a:0,b:0};let witnessed=w.record(Receipt::Misinformed {learner:PlayerId(0),teller:PlayerId(1),what:wrong,confidence:600,actual:0},LocationId(0));w.relation_effect(PlayerId(0),PlayerId(1),RelRuleName::MisinformedMe,witnessed,None);
    w.time=SimTime(453);let private=w.record(Receipt::Misinformed {learner:PlayerId(1),teller:PlayerId(2),what:wrong,confidence:600,actual:0},LocationId(0));w.relation_effect(PlayerId(1),PlayerId(2),RelRuleName::MisinformedMe,private,None);
    let view=w.observe(PlayerId(0));let memory=&view.relationships[0].memories[0];assert_eq!(memory.event,witnessed);assert_eq!(memory.time,SimTime(431));assert!(view.relationships.iter().flat_map(|relation|&relation.memories).all(|memory|memory.event!=private));assert!(w.journal(PlayerId(0)).iter().all(|entry|entry.event!=private));assert_eq!(w.observe(PlayerId(1)).relationships[0].memories[0].time,SimTime(453));
}
#[test]
fn a_person_leaves_one_mark_for_each_day_they_are_asked_what_to_do_on() {
    use crate::state::DayMark;
    let c=fixture();let mut w=World::new(&c,&a2_battle::BattlePack::default(),3);
    for id in 0..2 {w.setup_external(PlayerId(id),u16::try_from(id).unwrap()).unwrap();}
    while let Some(asked)=w.advance_until_external() {if w.time>=SimTime(4*1440) {break;}let _=w.submit_external(asked,wait(360));}
    for player in &w.players {
        assert!(player.days.len()>=4,"four days of being asked leave four marks");
        let first=player.days[0];
        assert_eq!((first.day,first.level,first.wallet,first.held),(0,1,c.population.wallet,0),"the first mark is how they arrived");
        assert!(player.days.windows(2).all(|pair|pair[0].day<pair[1].day),"one mark a day at most");
        assert_eq!(u32::from(player.days.last().unwrap().day),player.last_review_day,"the last mark is of the last day they were asked on");
    }
    // What a day held at some hour is added to that day's mark and to no other.
    let today=u16::try_from(w.time.day()).unwrap();
    w.players[0].days=vec![DayMark {day:today-1,level:1,held:0,wallet:0}];
    w.mark_drunk(PlayerId(0));assert_eq!(w.players[0].days[0].held,0,"yesterday's mark is not today's");
    w.players[0].days.push(DayMark {day:today,level:1,held:DayMark::HOUSED,wallet:0});
    w.mark_drunk(PlayerId(0));assert_eq!(w.players[0].days[1].held,DayMark::HOUSED|DayMark::DRUNK);
    assert!(w.players[0].days[1].holds(DayMark::DRUNK)&&!w.players[0].days[1].holds(DayMark::WOUNDED));
    w.validate_invariants().unwrap();
}

#[test]
fn commitment_causes_require_an_earlier_receipt_in_the_chronicle_prefix() {
    let content=fixture();let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
    let promise=CommitmentId(0);
    world.standing.commitments.push(crate::Commitment {receipt:None,id:promise,created:world.time,created_by:PlayerId(0),recipient:PlayerId(1),proposal:Proposal::Membership,window:Window {start:world.time,end:SimTime(60)},location:Some(LocationId(0)),obligations:Vec::new(),phase:crate::CPhase::Closed,via:None});
    let first=world.record(Receipt::CommitmentProposed {proposer:PlayerId(0),recipient:PlayerId(1),promise,expected_answer:None},LocationId(0));
    let second=world.record(Receipt::CommitmentProposed {proposer:PlayerId(0),recipient:PlayerId(1),promise,expected_answer:None},LocationId(0));
    let claim=world.record(Receipt::IntentionChange {planner:PlayerId(0),active:0,method:None},LocationId(0));
    world.chronicle[claim.index()].reasons.push(Reason {reference:ReasonRef::Commitment(promise),weight:1000});
    world.validate_invariants().unwrap();
    world.chronicle[first.index()].time=SimTime(120);
    world.standing.commitments.get_mut(0).expect("commitment remains mutable").receipt=Some(second);
    world.validate_invariants().unwrap();
    world.chronicle[second.index()].time=SimTime(120);
    assert_eq!(world.validate_invariants().unwrap_err(),"chronicle commitment cause has no earlier receipt");
    world.chronicle[first.index()].commitment=None;world.chronicle[second.index()].commitment=None;
    world.chronicle[claim.index()].commitment=Some(promise);
    assert_eq!(world.validate_invariants().unwrap_err(),"chronicle commitment cause has no earlier receipt");
    let later=world.record(Receipt::CommitmentProposed {proposer:PlayerId(0),recipient:PlayerId(1),promise,expected_answer:None},LocationId(0));
    assert!(later>claim);
    assert_eq!(world.validate_invariants().unwrap_err(),"chronicle commitment cause has no earlier receipt");
    world.chronicle[first.index()].time=SimTime::ZERO;world.chronicle[first.index()].commitment=Some(promise);
    world.standing.commitments.get_mut(0).expect("commitment remains mutable").receipt=Some(first);
    world.chronicle[claim.index()].reasons[0].reference=ReasonRef::Commitment(CommitmentId(1));
    assert_eq!(world.validate_invariants().unwrap_err(),"chronicle commitment cause has no earlier receipt");
    world.chronicle[claim.index()].reasons[0].reference=ReasonRef::Commitment(promise);
    world.validate_invariants().unwrap();
}

#[test]
fn validation_resumed_after_an_appended_chronicle_agrees_with_a_whole_validation() {
    let content=fixture();let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
    let promise=CommitmentId(0);let mut checked=crate::world::ChronicleChecked::default();
    world.validate_invariants_after(&mut checked).unwrap();
    // A receipt checked in one validation stands for a cause appended before the next.
    world.standing.commitments.push(crate::Commitment {receipt:None,id:promise,created:world.time,created_by:PlayerId(0),recipient:PlayerId(1),proposal:Proposal::Membership,window:Window {start:world.time,end:SimTime(60)},location:Some(LocationId(0)),obligations:Vec::new(),phase:crate::CPhase::Closed,via:None});
    let proposed=world.record(Receipt::CommitmentProposed {proposer:PlayerId(0),recipient:PlayerId(1),promise,expected_answer:None},LocationId(0));
    world.validate_invariants_after(&mut checked).unwrap();
    world.record_with_causes(Receipt::IntentionChange {planner:PlayerId(0),active:0,method:None},LocationId(0),Some(Vec::new()),vec![Reason {reference:ReasonRef::Commitment(promise),weight:1000}],None);
    world.validate_invariants().unwrap();world.validate_invariants_after(&mut checked).unwrap();
    // What is appended is read and refused as a whole validation refuses it, and a refusal
    // leaves nothing checked, so the next validation reads the whole chronicle again.
    let claim=world.record(Receipt::IntentionChange {planner:PlayerId(0),active:0,method:None},LocationId(0));
    world.chronicle[claim.index()].reasons.push(Reason {reference:ReasonRef::Commitment(CommitmentId(1)),weight:1000});
    let whole=world.validate_invariants().unwrap_err();
    assert_eq!(world.validate_invariants_after(&mut checked).unwrap_err(),whole);
    world.chronicle[claim.index()].reasons.clear();
    world.chronicle[proposed.index()].time=SimTime(5);
    assert_eq!(world.validate_invariants_after(&mut checked).unwrap_err(),world.validate_invariants().unwrap_err(),"after a refusal the whole chronicle is read");
    world.chronicle[proposed.index()].time=SimTime::ZERO;
    world.validate_invariants_after(&mut checked).unwrap();
    // A chronicle shorter than was checked is no continuation of it.
    world.chronicle.pop();
    assert!(world.validate_invariants_after(&mut checked).is_err());
}

#[test]
fn commitment_receipt_is_recorded_before_consequences_and_checked_on_restore() {
    let content=fixture();let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
    let promise=CommitmentId(0);
    world.standing.commitments.push(crate::Commitment {receipt:None,id:promise,created:world.time,created_by:PlayerId(0),recipient:PlayerId(1),proposal:Proposal::Membership,window:Window {start:world.time,end:SimTime(60)},location:Some(LocationId(0)),obligations:Vec::new(),phase:crate::CPhase::Closed,via:None});
    assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").receipt,None);
    let receipt=world.record(Receipt::CommitmentProposed {proposer:PlayerId(0),recipient:PlayerId(1),promise,expected_answer:None},LocationId(0));
    assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").receipt,Some(receipt));
    world.record_with_causes(Receipt::IntentionChange {planner:PlayerId(0),active:0,method:None},LocationId(0),Some(Vec::new()),vec![Reason {reference:ReasonRef::Commitment(promise),weight:1000}],None);
    let later=world.record(Receipt::CommitmentProposed {proposer:PlayerId(0),recipient:PlayerId(1),promise,expected_answer:None},LocationId(0));
    assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").receipt,Some(receipt));
    world.validate_invariants().unwrap();
    let restored=World::restore(&content,&a2_battle::BattlePack::default(),&world.snapshot()).unwrap();
    assert_eq!(restored.standing.commitments.get(0).expect("commitment ID is valid").receipt,Some(receipt));
    restored.validate_invariants().unwrap();
    let compare=|label:&str, candidate:&World| {
        let mut literal=candidate.clone();
        literal.chronicle.unseal();
        assert_eq!(crate::world::BatchChronicle::new(candidate).validate_invariants(),literal.validate_invariants(),"{label}");
    };
    let mut valid=world.clone();
    valid.chronicle.seal(valid.chronicle.len(), |_| true);
    compare("valid sealed",&valid);
    let mut sparse=world.clone();
    sparse.chronicle.seal(sparse.chronicle.len(), |_| false);
    assert_eq!(crate::world::BatchChronicle::new(&sparse).validate_invariants(),Ok(()));
    compare("valid sealed with no resident events",&sparse);
    let mut retained=valid.clone();
    retained.chronicle[receipt.index()].actors.clear();
    compare("retained edit",&retained);
    let mut shared=retained.clone();
    shared.chronicle=shared.chronicle.copy();
    compare("shared retained edit",&shared);
    let mut bad_cause=world.clone();
    bad_cause.chronicle[receipt.index()+1].reasons[0].reference=ReasonRef::Commitment(CommitmentId(1));
    bad_cause.chronicle.seal(bad_cause.chronicle.len(), |_| true);
    let mut bad_event_cause=world.clone();
    bad_event_cause.chronicle[receipt.index()+1].reasons[0].reference=ReasonRef::Event(later);
    bad_event_cause.chronicle.seal(bad_event_cause.chronicle.len(), |_| false);
    world.standing.commitments.get_mut(0).expect("commitment remains mutable").receipt=Some(later);
    assert_eq!(world.validate_invariants().unwrap_err(),"commitment receipt index disagrees with chronicle");
    let mut sealed=world.clone();
    sealed.chronicle.seal(sealed.chronicle.len(), |_| true);
    let mut literal=sealed.clone();
    literal.chronicle.unseal();
    assert_eq!(literal.validate_invariants(), Err("commitment receipt index disagrees with chronicle".into()));
    assert_eq!(crate::world::BatchChronicle::new(&sealed).validate_invariants(), literal.validate_invariants(), "batch must match literal unseal");
    compare("invalid cause",&bad_cause);
    let mut competing=bad_cause.clone();
    competing.standing.commitments.get_mut(0).unwrap().receipt=Some(later);
    let mut competing_literal=competing.clone();competing_literal.chronicle.unseal();
    assert_eq!(competing_literal.validate_invariants(),Err("chronicle commitment cause has no earlier receipt".into()));
    compare("cause precedes bad receipt",&competing);
    compare("future event cause",&bad_event_cause);
    let mut shared_bad=bad_cause.clone();
    shared_bad.chronicle=shared_bad.chronicle.copy();
    compare("shared invalid cause",&shared_bad);
    let mut gap=world.clone();
    let template=gap.chronicle[0].clone();
    gap.chronicle=(0..9).map(|id| {let mut event=template.clone();event.id=EventId(if id==3 {5}else{id});event.time=SimTime(id);event}).collect::<Vec<_>>().into();
    gap.chronicle.seal(3, |_| false);
    gap.chronicle.seal(6, |_| false);
    compare("segment gap",&gap);
}

#[test]
fn reconstructed_causal_validation_matches_literal_unseal() {
    let content=fixture();let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
    let template_id=world.record(Receipt::IntentionChange {planner:PlayerId(0),active:0,method:None},LocationId(0));
    let template=world.chronicle[template_id.index()].clone();
    world.chronicle=(0..12).map(|id| {
        let mut event=template.clone();event.id=EventId(id);event.time=SimTime::ZERO;
        event.reasons=if id>=5 {vec![Reason {reference:ReasonRef::Event(EventId(if id%2==0 {0}else{4})),weight:1000}]}else{Vec::new()};event
    }).collect::<Vec<_>>().into();
    let compare=|label:&str, candidate:&World, expected:Result<(),String>| {
        assert_eq!(candidate.validate_invariants(),expected,"{label}: ordinary");
        let mut sealed=candidate.clone();
        sealed.chronicle.seal(4, |_| false);sealed.chronicle.seal(8, |_| false);sealed.chronicle.seal(12, |_| false);
        let mut literal=sealed.clone();literal.chronicle.unseal();
        assert_eq!(literal.validate_invariants(),expected,"{label}: literal");
        assert_eq!(crate::world::BatchChronicle::new(&sealed).validate_invariants(),expected,"{label}: batch");
        let mut shared=sealed.clone();shared.chronicle=shared.chronicle.copy();
        let mut shared_literal=shared.clone();shared_literal.chronicle.unseal();
        assert_eq!(crate::world::BatchChronicle::new(&shared).validate_invariants(),shared_literal.validate_invariants(),"{label}: shared no-op");
        assert_eq!(crate::world::BatchChronicle::new(&shared).validate_invariants(),shared.validate_invariants(),"{label}: shared ordinary");
    };
    compare("alternating segments and equal times",&world,Ok(()));
    let cause_error=|cause|Err(format!("chronicle `intention-change` event 6 cites cause {cause} without permission or a strictly earlier receipt"));
    let mut future=world.clone();future.chronicle[6].reasons[0].reference=ReasonRef::Event(EventId(7));
    compare("future cause",&future,cause_error(7));
    let mut missing=world.clone();missing.chronicle[6].reasons[0].reference=ReasonRef::Event(EventId(u32::MAX));
    compare("missing cause",&missing,cause_error(u32::MAX));
    let mut time=world.clone();time.chronicle[0].time=SimTime(1);
    compare("later source time",&time,Err("chronicle `intention-change` event 6 cites cause 0 without permission or a strictly earlier receipt".into()));
    let mut too_many=world.clone();too_many.chronicle[6].reasons=vec![Reason {reference:ReasonRef::Event(EventId(0)),weight:1000};9];
    compare("cause limit",&too_many,Err("chronicle has more than eight direct causes".into()));
    let mut identity=future.clone();identity.chronicle[2].id=EventId(99);
    compare("identity precedes cause",&identity,Err("chronicle identity or actor reference violated".into()));
    let mut cause_first=future.clone();cause_first.chronicle[9].id=EventId(99);
    compare("cause precedes identity",&cause_first,cause_error(7));
}

#[test]
fn reconstructed_player_references_match_literal_and_shared_validation() {
    let mut content=persistent_plan_fixture();
    content.facts.push(FactKindDef {id:FactKindId(0),name:"zone-danger".into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:0,cap:256});
    for name in ["near-death","wealth-loss"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:10,magnitude_curve:None,schema:shipped_schema(name),consequences:shipped_consequences(name)});}
    let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
    let who=PlayerId(0);let place=LocationId(0);
    let career=world.record(Receipt::CareerChange {who,career:CareerId(0)},place);
    let wrong=world.record(Receipt::WrongBeliefUse {user:who,what:crate::FactKey {kind:FactKindId(0),a:0,b:0},actual:1,believed:0},place);
    let goal=world.record(Receipt::GoalAdopted {seeker:who,goal:GoalKindId(0)},place);
    let intention=world.record(Receipt::IntentionChange {planner:who,active:1,method:Some(MethodId(0))},place);
    let harm=world.record(Receipt::MisinformationHarm {victim:who,damage:1},place);
    let shock=world.record(Receipt::NearDeath {survivor:who,hp_share:1},place);
    world.career_events[0]=Some(career);world.goal_events[0][0]=Some((GoalKindId(0),goal));
    world.players[0].mind.goals.push(GoalStatus {kind:GoalKindId(0),origin:GoalOrigin::Career(CareerId(0)),target:0,priority:0,progress:Permille::ZERO,failures:0,abandonment:Vec::new(),created:SimTime::ZERO});
    world.players[0].mind.intention=Some(IntentionStatus {goal:0,method:MethodId(0),step:0,steps:Default::default(),last_step_at:SimTime::ZERO,assumptions:Default::default(),utility:0,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:Default::default()}).into();
    world.players[0].mind.intention.record_adoption(intention);
    world.players[0].mind.recent_shock=Some(ShockStatus {event:shock,time:SimTime::ZERO});
    world.players[0].activity=Some(crate::state::Activity {id:EpisodeId(0),action:Action::Wait {minutes:30},started:SimTime::ZERO,ends:SimTime(30),attribution:crate::state::EpisodeAttribution {known:true,injured:true,harm:Some(harm),wrong_belief_causes:vec![wrong]},expedition:None});
    let compare=|label:&str,candidate:&World,expected:Result<(),String>| {
        assert_eq!(candidate.validate_invariants(),expected,"{label}: ordinary");
        let mut sealed=candidate.clone();
        sealed.chronicle.seal(2, |_| true);sealed.chronicle.seal(4, |_| true);sealed.chronicle.seal(6, |_| true);
        let mut literal=sealed.clone();literal.chronicle.unseal();
        assert_eq!(literal.validate_invariants(),expected,"{label}: literal");
        assert_eq!(crate::world::BatchChronicle::new(&sealed).validate_invariants(),expected,"{label}: batch");
        let mut shared=sealed.clone();shared.chronicle=shared.chronicle.copy();
        let mut shared_literal=shared.clone();shared_literal.chronicle.unseal();
        assert_eq!(crate::world::BatchChronicle::new(&shared).validate_invariants(),shared_literal.validate_invariants(),"{label}: shared literal");
        assert_eq!(crate::world::BatchChronicle::new(&shared).validate_invariants(),shared.validate_invariants(),"{label}: shared ordinary");
    };
    compare("valid references in three segments",&world,Ok(()));
    let mut duplicate=world.clone();duplicate.players[0].activity.as_mut().unwrap().attribution.wrong_belief_causes.push(wrong);
    compare("duplicate referenced position",&duplicate,Ok(()));
    let mut invalid=world.clone();invalid.goal_events[0][0]=Some((GoalKindId(0),EventId(u32::MAX)));
    compare("missing goal",&invalid,Err("active goal event references violated".into()));
    let mut invalid=world.clone();invalid.goal_events[0][0]=Some((GoalKindId(0),career));
    compare("wrong goal kind",&invalid,Err("active goal event references violated".into()));
    let mut invalid=world.clone();invalid.chronicle[goal.index()].value=1;
    compare("wrong goal value",&invalid,Err("active goal event references violated".into()));
    let mut invalid=world.clone();invalid.chronicle[goal.index()].actors=vec![PlayerId(1)];
    compare("wrong goal actor",&invalid,Err("active goal event references violated".into()));
    let mut invalid=world.clone();invalid.career_events[0]=Some(goal);
    compare("wrong career kind",&invalid,Err("player 0 career event does not name their career change".into()));
    let mut invalid=world.clone();invalid.players[0].mind.intention.record_adoption(goal);
    compare("wrong intention kind",&invalid,Err(format!("player 0 current decision event {} does not match their active intention",goal.0)));
    let mut invalid=world.clone();invalid.chronicle[intention.index()].second=Some(1);
    compare("wrong intention method",&invalid,Err(format!("player 0 current decision event {} does not match their active intention",intention.0)));
    let mut invalid=world.clone();invalid.players[0].activity.as_mut().unwrap().attribution.wrong_belief_causes=vec![goal];
    compare("wrong attribution kind",&invalid,Err("episode attribution violated".into()));
    let mut invalid=world.clone();invalid.players[0].activity.as_mut().unwrap().attribution.wrong_belief_causes=vec![wrong;10_000];
    compare("oversized attribution",&invalid,Err("episode attribution violated".into()));
    invalid.money_initial+=1;
    compare("ledger before oversized attribution",&invalid,Err("money conservation violated".into()));
    let mut invalid=world.clone();invalid.players[0].activity.as_mut().unwrap().attribution.harm=Some(wrong);
    compare("wrong harm kind",&invalid,Err("episode attribution violated".into()));
    let mut invalid=world.clone();invalid.chronicle[harm.index()].actors=vec![PlayerId(1)];
    compare("wrong harm actor",&invalid,Err("episode attribution violated".into()));
    let mut invalid=world.clone();invalid.players[0].mind.recent_shock.as_mut().unwrap().time=SimTime(1);
    compare("wrong shock time",&invalid,Err("own shock reference violated".into()));
    let mut invalid=world.clone();invalid.goal_events[0][0]=Some((GoalKindId(0),career));invalid.career_events[0]=Some(goal);
    compare("goal before career",&invalid,Err("active goal event references violated".into()));
    let mut invalid=world.clone();invalid.players[0].mind.intention.record_adoption(goal);invalid.goal_events[0][0]=Some((GoalKindId(0),career));
    compare("intention before goal",&invalid,Err(format!("player 0 current decision event {} does not match their active intention",goal.0)));
    let mut invalid=world.clone();invalid.chronicle[wrong.index()].id=EventId(99);invalid.goal_events[0][0]=Some((GoalKindId(0),career));
    compare("chronicle before player",&invalid,Err("chronicle identity or actor reference violated".into()));
    let mut invalid=world.clone();invalid.money_initial+=1;invalid.goal_events[0][0]=Some((GoalKindId(0),career));
    compare("ledger before player",&invalid,Err("money conservation violated".into()));
}

#[test]
fn the_words_a_world_is_told_in_never_reach_what_happens_in_it() {
    static BATTLE:std::sync::OnceLock<a2_battle::BattlePack>=std::sync::OnceLock::new();
    let battle=BATTLE.get_or_init(||a2_cardinal::battle::compile_battle_unlocked(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap().0);
    let run=|words:&[(&str,&str)]| {
        let mut w=World::new(shipped_pack(),battle,3);
        tell(&mut w,words);
        w.run_until(SimTime(2*1440));
        // Telling an event is reading it, so every journal can be written without changing the world.
        for player in 0..w.players.len().min(4) {let _=w.journal(PlayerId(u32::try_from(player).unwrap()));}
        w.hash()
    };
    assert_eq!(run(&[]),run(&[("conversation","Reworded: {speaker} spoke to {partner}.")]),"a reworded sentence is the same run");
}

/// The table of plain-meal recipes built when the pack was resolved is exactly what asking each
/// cooking recipe in turn gives, in the same order.
#[test]
fn plain_cooking_recipes_match_asking_every_cooking_recipe() {
    let content=shipped_pack();
    let cooking=content.runtime.skill(SkillName::Cooking).expect("the shipped pack has a cooking craft");
    let asked:Vec<RecipeId>=content.runtime.recipes_for_skill(cooking).iter().copied().filter(|id|{let recipe=&content.recipes[id.index()];content.makes_dish(recipe,false)&&content.plain_fare(recipe)}).collect();
    assert!(!asked.is_empty(),"the shipped pack has plain fare to cook");
    assert_eq!(content.runtime.plain_cooking_recipes(),asked);
    content.validate_runtime_cache().unwrap();
}

/// Looking a template up by name finds what a scan from the front finds, and nothing for a name it lacks.
#[test]
fn template_lookup_matches_a_scan_for_every_template() {
    let content=shipped_pack();
    let telling=a2_cardinal::telling::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),content).unwrap();
    assert!(!telling.words.templates.is_empty());
    for template in &telling.words.templates {
        let scanned=telling.words.templates.iter().find(|candidate|candidate.name==template.name).unwrap();
        assert!(std::ptr::eq(telling.template(&template.name).unwrap(),scanned));
    }
    assert!(telling.template("no such template").is_none());
    assert!(telling.template("").is_none());
}

/// A person who leaves a party whose other recruit is still waiting releases that recruit with
/// a new wake generation; a generation at its last value is the exhausted counter the engine
/// names elsewhere, not a generic arithmetic overflow.
#[test]
#[should_panic(expected="wake generations exhausted")]
fn releasing_a_pending_recruit_at_the_last_wake_generation_names_the_exhausted_counter() {
    let mut w=World::new(&fixture(),&a2_battle::BattlePack::default(),1);
    w.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Wait {minutes:60}});
    w.time=SimTime(10);
    w.join_party(PlayerId(0),PlayerId(1)).unwrap();
    assert_eq!(w.parties[0].pending_members,vec![PlayerId(1)]);
    w.players[1].wake_gen=u32::MAX;
    w.leave_party(PlayerId(0));
}

/// Debt W-F2: a direct caller's unknown player id. The session refuses unknown actors before
/// it gets here, so this is a caller-contract panic, recorded rather than fixed.
#[test]
#[ignore="debt W-F2: apply_external_policy indexes the player table without a guard"]
fn an_external_policy_for_an_unknown_player_is_refused() {
    let mut w=World::new(&fixture(),&a2_battle::BattlePack::default(),1);
    let policy=w.players[0].policy.clone();
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||w.apply_external_policy(PlayerId(99),policy)));
    assert!(matches!(result,Ok(Err(_))),"panicked or accepted an unknown player");
}

/// Debt W-F4: running to a time before the clock while later work is queued asserts in
/// `move_clock`. The session never asks for it (it advances to `now`), so this is a
/// caller-contract panic, recorded rather than fixed.
#[test]
#[ignore="debt W-F4: run_until before the clock panics when a later event is queued"]
fn running_to_an_earlier_time_leaves_the_clock_where_it_was() {
    let mut w=World::new(&fixture(),&a2_battle::BattlePack::default(),1);
    w.run_until(SimTime(10));
    w.schedule(SimTime(20),EventKind::DayStart);
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||w.run_until(SimTime(5))));
    assert!(result.is_ok(),"the clock was asked to travel backward");
}

#[test]
fn the_resolved_recipe_tables_answer_as_the_shipped_pack_reads_live() {
    let content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    assert!(content.recipes.iter().any(|recipe|content.plain_fare(recipe))&&content.recipes.iter().any(|recipe|!content.trade_recipe(recipe)));
    for recipe in &content.recipes {
        assert_eq!(content.runtime.is_plain_fare(recipe.id),Some(content.plain_fare(recipe)),"{}",recipe.name);
        assert_eq!(content.runtime.taught_by_book(recipe.id),Some(!content.trade_recipe(recipe)),"{}",recipe.name);
    }
}

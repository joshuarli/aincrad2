//! Dealing a person's character sheet. It is dealt once, when the person is made, and
//! never changes. What a sheet is, what it costs and what it is held to are the pack's.

use a2_base::ids::*;
use a2_base::Permille;
use a2_base::rng::Pcg32;
use a2_content::{Content,Purchase,TraitAbout,TraitDef,TraitFamily};
pub use a2_content::sheet::{cost,refund,refund_cap,validate,Sheet};
use crate::rng::{stream,RngTag};
pub use a2_model::reckon::{starting_weapon_type};

/// The families points can buy. Flaws and fears give points back and are taken, not bought.
const BOUGHT:[TraitFamily;5]=[TraitFamily::Gift,TraitFamily::Aptitude,TraitFamily::Knack,TraitFamily::Appetite,TraitFamily::Keeping];

/// Whether `def` could be added to `sheet`: it is not held, nor is its opposite, and nobody has two knacks.
fn may_take(content:&Content,sheet:&Sheet,def:&TraitDef)->bool {
    sheet.level(def.id)==0&&def.opposite.is_none_or(|opposite|sheet.level(opposite)==0)
        &&(def.family!=TraitFamily::Knack||!sheet.traits.iter().any(|(held,_)|content.traits[held.index()].family==TraitFamily::Knack))
}
/// What `left` points can buy `sheet` of one kind of purchase: each trait, the level it would be held at, and the price.
fn purchases(content:&Content,sheet:&Sheet,purchase:Purchase,left:i32)->Vec<(TraitId,u8,i32)> {
    match purchase {
        Purchase::New(family)=>content.traits.iter().filter(|def|def.family==family&&def.weight>0&&dealt(content,def)&&may_take(content,sheet,def)&&def.cost(1)<=left).map(|def|(def.id,1,def.cost(1))).collect(),
        Purchase::Raise=>sheet.traits.iter().filter_map(|&(kind,level)|{
            let def=&content.traits[kind.index()];
            let price=if def.weight>0&&level<5 {def.cost(level+1)-def.cost(level)} else {return None;};
            (price<=left).then_some((kind,level+1,price))
        }).collect(),
    }
}

/// Whether the generator hands `def` out at all. A trait that changes nothing and is about
/// nothing is not worth a point either way, and an aptitude is for a weapon type only if
/// the population gives that type a share.
fn dealt(content:&Content,def:&TraitDef)->bool {
    match def.about {
        TraitAbout::Weapon(kind)=>content.population.weapon_types.iter().any(|(shared,_)|*shared==kind),
        TraitAbout::Nothing=>!def.modifiers.is_empty(),
        TraitAbout::Skill(_)|TraitAbout::Knack(_)|TraitAbout::Feared(_)=>true,
    }
}

/// The practice weapon a person of weapon type `kind` arrives with.
pub fn starting_weapon(content:&Content,kind:Option<WeaponTypeId>)->ItemKindId {
    content.population.starting_weapons.iter().find(|(of,_)|Some(*of)==kind).map_or(content.population.weapon,|(_,weapon)|*weapon)
}

/// One of `shares` drawn by its share; nothing when there are none.
fn by_share<T:Copy>(rng:&mut Pcg32,shares:&[(T,u16)])->Option<T> {
    let total:u32=shares.iter().map(|(_,share)|u32::from(*share)).sum();
    if total==0 {return None;}
    let (roll,mut sum)=(rng.range(0,total),0);
    shares.iter().find_map(|&(what,share)|{sum+=u32::from(share);(roll<sum).then_some(what)})
}
fn one_of<'a,T>(rng:&mut Pcg32,choices:&'a [T])->&'a T {&choices[rng.range(0,u32::try_from(choices.len()).expect("choices fit")) as usize]}

/// Deals the sheet of `player` in a world of `seed`. The stream is this person's own and
/// is used for nothing else, so nobody's sheet depends on anybody else's.
///
/// In order: a background by share, with an age and a comfort food from it;
/// its traits, free, for its cost; a weapon aptitude by share if it brought none; perhaps
/// flaws or fears up to the packed draw bound, while what they give back stays within
/// the cap; then the points left go, purchase by purchase, on a kind of purchase drawn by
/// share among those that can still be afforded and one such purchase drawn evenly, until
/// nothing is left or nothing can be bought.
pub fn generate(content:&Content,seed:u64,player:PlayerId)->Sheet {
    let population=&content.population;
    let mut rng=stream(seed,RngTag::Character,u64::from(player.0),0);
    let background=&content.backgrounds[by_share(&mut rng,&population.backgrounds).expect("a population has a background to deal").index()];
    let age=u8::try_from(rng.range(u32::from(background.age_min),u32::from(background.age_max)+1)).expect("an age fits");
    let comfort_food=*one_of(&mut rng,&background.comfort_foods);
    let mut sheet=Sheet {background:background.id,age,comfort_food,budget:population.sheet_budget,traits:Vec::new()};
    for &(kind,level) in &background.grants {sheet.hold(kind,level);}
    let mut left=i32::from(population.sheet_budget)-i32::from(background.cost);
    let armed=sheet.traits.iter().any(|(kind,_)|matches!(content.traits[kind.index()].about,TraitAbout::Weapon(_)));
    if !armed&&let Some(kind)=by_share(&mut rng,&population.weapon_types) {
        let aptitude=content.traits.iter().find(|def|def.about==TraitAbout::Weapon(kind)).expect("a weapon type that is handed out has an aptitude");
        left-=aptitude.cost(1);sheet.hold(aptitude.id,1);
    }
    let (cap,mut refunded)=(refund_cap(content,sheet.budget),0);
    for _ in 0..content.world_physics.birth_flaw_draws {
        if !rng.roll(Permille::new(i32::from(population.flaw_chance))) {break;}
        let open:Vec<&TraitDef>=content.traits.iter().filter(|def|matches!(def.family,TraitFamily::Flaw|TraitFamily::Fear)&&dealt(content,def)&&may_take(content,&sheet,def)).collect();
        if open.is_empty() {break;}
        let flaw=*one_of(&mut rng,&open);
        let level=if rng.roll(Permille::new(i32::from(population.flaw_level_two))) {2} else {1};
        let back=-flaw.cost(level);
        if refunded+back>cap {break;}
        refunded+=back;left+=back;sheet.hold(flaw.id,level);
    }
    while left>0 {
        let offers:Vec<_>=population.buys.iter().map(|&(purchase,share)|(purchases(content,&sheet,purchase,left),share)).collect();
        let open:Vec<(usize,u16)>=offers.iter().enumerate().filter(|(_,(offer,_))|!offer.is_empty()).map(|(index,(_,share))|(index,*share)).collect();
        // Every kind of purchase with a share is spent out: whatever else can still be afforded will do.
        let any:Vec<_>;
        let offer=match by_share(&mut rng,&open) {
            Some(index)=>&offers[index].0,
            None=>{any=BOUGHT.iter().map(|family|Purchase::New(*family)).chain([Purchase::Raise]).flat_map(|purchase|purchases(content,&sheet,purchase,left)).collect();&any}
        };
        if offer.is_empty() {break;}
        let &(kind,level,price)=one_of(&mut rng,offer);
        left-=price;sheet.hold(kind,level);
    }
    // Innate natures are dealt separately from the budget and confer no sheet bonus.
    // Their own stream keeps ordinary character purchases unchanged.
    let mut natures=stream(seed,RngTag::Crime,u64::from(player.0)|(1<<33),0);
    for (name,odds) in [(a2_content::runtime::TraitName::Evil,content.crime.evil_chance),(a2_content::runtime::TraitName::Selfless,content.crime.selfless_chance),(a2_content::runtime::TraitName::Vain,content.crime.vain_chance),(a2_content::runtime::TraitName::LightFingered,content.crime.light_fingered_chance)] {
        if let Some(kind)=content.runtime.trait_kind(name)&&natures.roll(Permille::new(i32::from(odds))) {sheet.hold(kind,1);}
    }
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use a2_base::fixed::mul_div;
    use a2_base::SimTime;
    use a2_content::stats::{FightAttribute,ModifierDef,ModifierKind,Stat};
    use a2_content::runtime::SkillName;
    use a2_protocol::{Act,Action,Failure,Proposal,ReasonRef,Turn};
    use crate::World;

    const P:PlayerId=PlayerId(0);

    fn shipped()->(Content,a2_battle::BattlePack) {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        (a2_cardinal::compile(&directory).unwrap(),a2_cardinal::battle::compile_battle(&directory).unwrap())
    }
    /// The shared fixture with one more trait in it, which costs nothing and carries `modifiers`.
    fn with_trait(content:&mut Content,modifiers:Vec<ModifierDef>)->TraitId {
        let id=TraitId(u16::try_from(content.traits.len()).unwrap());
        content.traits.push(TraitDef {family:TraitFamily::Gift,modifiers,..TraitDef::axis(id,"given")});
        id
    }
    fn modifier(stat:Stat,kind:ModifierKind,amount:i16)->ModifierDef {ModifierDef {stat,kind,amount,per_level:true}}
    /// A world of the fixture whose first person holds the one trait at `level`, and whose second holds nothing.
    fn world_holding(content:&Content,held:TraitId,level:u8)->World {
        let mut world=World::new(content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        world.players[0].sheet.traits=vec![(held,level)];
        world
    }

    #[test]
    fn a_sheet_is_dealt_the_same_for_the_same_seed_and_person_whoever_else_there_is() {
        // This is about the sheets that are dealt, so nobody here is authored.
        let (mut content,battle)=shipped();content.population.cast=false;
        let world=World::new(&content,&battle,3);
        for player in &world.players {assert_eq!(player.sheet,generate(&content,3,player.id));}
        let mut fewer=content.clone();fewer.population.count=5;
        assert_eq!(World::new(&fewer,&battle,3).players.iter().map(|player|player.sheet.clone()).collect::<Vec<_>>(),world.players.iter().take(5).map(|player|player.sheet.clone()).collect::<Vec<_>>());
        assert_ne!(generate(&content,3,P),generate(&content,4,P));assert_ne!(generate(&content,3,P),generate(&content,3,PlayerId(1)));
        // Dealing sheets draws on nothing else: the axes everyone had before are what they were.
        let mut before=content.clone();before.population.trait_ranges.pop();
        let old=World::new(&before,&battle,3);
        for (now,then) in world.players.iter().zip(&old.players) {
            assert_eq!(now.traits.len(),then.traits.len()+1);
            for (axis,value) in &then.traits {assert_eq!(now.traits[axis],*value);}
            assert_eq!(now.name,then.name);
        }
    }

    #[test]
    fn packed_birth_flaw_draws_bound_dealt_flaws_without_removing_background_grants() {
        let (mut content,_)=shipped();
        content.population.flaw_chance=1000;
        content.population.flaw_level_two=0;
        for draws in [0,1,2] {
            content.world_physics.birth_flaw_draws=draws;
            let mut reached_bound=false;
            for seed in 1..=4 {
                for raw in 0..16 {
                    let sheet=generate(&content,seed,PlayerId(raw));
                    let grants=&content.backgrounds[sheet.background.index()].grants;
                    let flaws=sheet.traits.iter().filter(|(kind,_)|matches!(content.traits[kind.index()].family,TraitFamily::Flaw|TraitFamily::Fear)&&!grants.iter().any(|(granted,_)|granted==kind)).count();
                    assert!(flaws<=usize::from(draws),"{draws} draws dealt {flaws} flaws");
                    reached_bound|=flaws==usize::from(draws);
                    assert!(grants.iter().all(|(kind,level)|sheet.level(*kind)>=*level));
                    validate(&content,&sheet).unwrap();
                }
            }
            assert!(reached_bound,"the fixture must exercise all {draws} allowed draws");
        }
    }

    #[test]
    fn gender_is_authored_or_drawn_independently_and_projected_to_both_controllers() {
        use a2_base::Gender;
        let (mut content,battle)=shipped();
        let authored=World::new(&content,&battle,3);
        for (member,player) in content.cast_present().zip(&authored.players) {
            assert_eq!((player.gender,player.sheet.age),(member.gender,member.sheet.age));
        }
        content.population.cast=false;
        let world=World::new(&content,&battle,3);
        assert!(world.players.iter().any(|player|player.gender==Gender::Man));
        assert!(world.players.iter().any(|player|player.gender==Gender::Woman));
        let repeated=World::new(&content,&battle,3);
        let restored=World::restore(&content,&battle,&world.snapshot()).unwrap();
        assert_eq!(restored.players.iter().map(|player|player.gender).collect::<Vec<_>>(),world.players.iter().map(|player|player.gender).collect::<Vec<_>>());
        assert_eq!(world.players.iter().map(|player|player.gender).collect::<Vec<_>>(),repeated.players.iter().map(|player|player.gender).collect::<Vec<_>>());
        let mut fewer=content.clone();fewer.population.count=5;
        assert_eq!(World::new(&fewer,&battle,3).players.iter().map(|player|player.gender).collect::<Vec<_>>(),world.players.iter().take(5).map(|player|player.gender).collect::<Vec<_>>());
        let mut women=content.clone();women.population.gender_weights=vec![(Gender::Woman,1)];
        let women=World::new(&women,&battle,3);
        for (now,then) in women.players.iter().zip(&world.players) {
            assert_eq!(now.gender,Gender::Woman);
            assert_eq!((&now.sheet,&now.traits,now.name),(&then.sheet,&then.traits,then.name));
        }
        let external=world.observe(P);let native=world.observe_view_minding(P,world.players[P.index()].mind.status());
        assert_eq!((external.me.gender,external.me.sheet.age),(native.me.gender,native.me.sheet.age()));
        for perceived in &external.here.players {
            let player=&world.players[perceived.player.index()];
            assert_eq!((perceived.gender,perceived.age),(player.gender,player.sheet.age));
        }
    }

    #[test]
    fn every_dealt_sheet_spends_its_budget_exactly_and_every_background_and_weapon_is_dealt() {
        let (content,_)=shipped();
        let (mut backgrounds,mut weapons)=(std::collections::BTreeSet::new(),std::collections::BTreeSet::new());
        for seed in 1..=20 {
            for player in 0..100 {
                let sheet=generate(&content,seed,PlayerId(player));
                validate(&content,&sheet).unwrap_or_else(|error|panic!("seed {seed} player {player}: {error}: {sheet:?}"));
                assert_eq!((cost(&content,&sheet),sheet.budget),(20,20));
                assert!(refund(&content,&sheet)<=6);
                backgrounds.insert(sheet.background);
                weapons.extend(sheet.traits.iter().filter_map(|(kind,_)|match content.traits[kind.index()].about {TraitAbout::Weapon(kind)=>Some(kind),_=>None}));
            }
        }
        assert_eq!(backgrounds.len(),content.backgrounds.len());
        assert_eq!(weapons,content.population.weapon_types.iter().map(|(kind,_)|*kind).collect(),"each type with a share is someone's, and no type without one");
    }

    #[test]
    fn everyone_arrives_with_the_practice_weapon_of_their_best_aptitude() {
        let (content,battle)=shipped();
        let named=|name:&str|content.traits.iter().find(|def|def.name==name).unwrap().id;
        let of=|name:&str|content.weapon_types.iter().find(|kind|kind.name==name).unwrap().id;
        let kind=|held:&[(&str,u8)]|starting_weapon_type(&content,held.iter().map(|(name,level)|(named(name),*level)));
        assert_eq!(kind(&[("aptitude-sword",2),("aptitude-spear",1),("hardy",5)]),Some(of("sword")),"the higher aptitude");
        assert_eq!(kind(&[("aptitude-sword",1),("aptitude-spear",1)]),Some(of("sword")),"among equals the commoner type");
        assert_eq!(kind(&[("aptitude-rapier",1),("aptitude-curved-sword",1)]),Some(of("curved-sword")),"and among equally common ones the lowest id");
        assert_eq!((kind(&[("aptitude-staff",1)]),kind(&[("hardy",2)])),(Some(of("staff")),Some(of("sword"))),"and a sword for someone with none");
        let mut carried=std::collections::BTreeSet::new();
        for seed in 1..=3 {
            let world=World::new(&content,&battle,seed);
            // The authored people come first and carry the weapon written for them.
            for player in world.players.iter().skip(content.cast_present().count()) {
                let own=starting_weapon_type(&content,player.sheet.traits.iter().copied());
                let weapon=&content.items[world.items[player.weapon.unwrap().index()].kind.index()];
                assert_eq!((weapon.weapon_type,weapon.rarity,player.unique_items.len()),(own,a2_content::ItemRarity::Poor,1),"player {} of seed {seed} holds {}",player.id.0,weapon.name);
                carried.insert(weapon.weapon_type);
            }
        }
        assert_eq!(carried.len(),content.population.weapon_types.len(),"every type handed out is in somebody's hand");
    }

    #[test]
    fn a_sheet_is_refused_for_each_thing_it_may_not_be() {
        let (content,_)=shipped();
        let named=|name:&str|content.traits.iter().find(|def|def.name==name).unwrap().id;
        let background=content.backgrounds.iter().find(|def|def.name=="athlete").unwrap();
        // An athlete costs 4 and comes with Hardy and Light-footed. Sword Aptitude III is 6, Quick
        // study I 2, Keen-eyed II 6 and Sharp dealer II 3; Afraid of heights I gives 1 back.
        let mut sheet=Sheet {background:background.id,age:background.age_min,comfort_food:background.comfort_foods[0],budget:20,traits:vec![(named("hardy"),1),(named("light-footed"),1),(named("aptitude-sword"),3),(named("quick-study"),1),(named("keen-eyed"),2),(named("afraid-of-heights"),1),(named("sharp-dealer"),2)]};
        sheet.traits.sort();
        assert_eq!((cost(&content,&sheet),refund(&content,&sheet)),(20,1));
        validate(&content,&sheet).unwrap();
        let refused=|change:&dyn Fn(&mut Sheet)|{let mut changed=sheet.clone();change(&mut changed);validate(&content,&changed).unwrap_err()};
        assert_eq!(refused(&|sheet|sheet.hold(named("hardy"),2)),"sheet costs 24 of a budget of 20","a raise pays the difference above what the background gave");
        assert_eq!(refused(&|sheet|sheet.budget=24),"sheet costs 20 of a budget of 24");
        assert_eq!(refused(&|sheet|sheet.traits.retain(|held|held.0!=named("hardy"))),"sheet lacks what its background comes with");
        assert_eq!(refused(&|sheet|sheet.hold(named("tires-easily"),1)),"sheet holds a trait and its opposite");
        assert_eq!(refused(&|sheet|{sheet.hold(named("knack-parry"),1);sheet.hold(named("knack-dodge"),1);}),"sheet holds more than one knack");
        assert_eq!(refused(&|sheet|sheet.hold(named("boldness"),1)),"sheet holds something that is no trait at a level from 1 to 5");
        assert_eq!(refused(&|sheet|sheet.hold(named("keen-eyed"),6)),"sheet holds something that is no trait at a level from 1 to 5");
        assert_eq!(refused(&|sheet|sheet.traits.swap(0,1)),"sheet traits are not in ascending order");
        assert_eq!(refused(&|sheet|sheet.age=background.age_max+1),"sheet age is outside its background's");
        assert_eq!(refused(&|sheet|sheet.comfort_food=ComfortFoodId(u16::MAX)),"sheet comfort food is no dish of the pack");
        assert_eq!(refused(&|sheet|sheet.background=BackgroundId(u16::MAX)),"sheet names no background of the pack");
        // Eight points back where a third of twenty is the most, spent so that the sheet still adds up.
        assert_eq!(refused(&|sheet|{sheet.traits.retain(|held|held.0!=named("quick-study"));for (name,level) in [("afraid-of-heights",3),("slow-learner",1),("aptitude-sword",4),("aptitude-spear",2),("aptitude-knife",1),("aptitude-mace",1)] {sheet.hold(named(name),level);}}),"sheet is given back more than its budget allows");
    }

    #[test]
    fn a_given_sheet_is_the_persons_own_and_one_over_budget_is_refused() {
        let (mut content,battle)=shipped();content.resolve_runtime().unwrap();
        let (content,battle)=(Arc::new(content),Arc::new(battle));
        let dealt=generate(&content,9,PlayerId(40));
        let world=World::new_shared_given(content.clone(),battle.clone(),5,&[(PlayerId(2),dealt.clone())]).unwrap();
        assert_eq!(world.players[2].sheet,dealt);
        let plain=World::new_shared(content.clone(),battle.clone(),5);
        for (given,plain) in world.players.iter().zip(&plain.players).filter(|(given,_)|given.id!=PlayerId(2)) {assert_eq!(given.sheet,plain.sheet);}
        world.validate_invariants().unwrap();
        let mut rich=dealt.clone();
        let more=content.traits.iter().find(|def|def.weight>0&&rich.level(def.id)==0&&may_take(&content,&rich,def)).unwrap();
        rich.hold(more.id,1);
        assert!(World::new_shared_given(content.clone(),battle.clone(),5,&[(PlayerId(2),rich)]).unwrap_err().contains("of a budget of 20"));
        assert!(World::new_shared_given(content.clone(),battle.clone(),5,&[(PlayerId(u32::from(content.population.count)),dealt.clone())]).is_err(),"nobody is one past the last");
        assert!(World::new_shared_given(content,battle,5,&[(PlayerId(2),dealt.clone()),(PlayerId(2),dealt)]).is_err());
    }

    #[test]
    fn a_view_reads_its_own_stats_as_the_world_reads_them_and_traits_reach_a_fight() {
        let (content,battle)=shipped();
        let mut world=World::new(&content,&battle,11);
        let condition=content.conditions.iter().find(|def|def.name=="hungry").unwrap().id;
        world.apply_condition(P,condition,1);
        let mut stats=vec![Stat::FatigueRate,Stat::RestRate,Stat::MendingRate,Stat::HpRecovery,Stat::StressGain,Stat::StressFade,Stat::ShakenAt,Stat::LeisureNeed,Stat::WarmthGain,Stat::Persuasion,Stat::ComfortNeed,Stat::XpGain,Stat::Carry,Stat::BeliefCapacity,Stat::Haggle];
        stats.extend(world.content.stress_causes.iter().map(|cause|Stat::StressGainFrom(cause.id)));
        stats.extend(FightAttribute::ALL.iter().map(|attribute|Stat::Fight(*attribute)));
        for skill in &content.skills {stats.extend([Stat::Speed(skill.id),Stat::ProficiencyGain(skill.id),Stat::Reach(skill.id),Stat::Yield(skill.id)]);}
        stats.extend(content.habits.iter().map(|habit|Stat::HabitGain(habit.id)));
        stats.extend(content.weapon_types.iter().map(|kind|Stat::FamilyGain(kind.id)));
        let mut moved=0;
        for player in &world.players {
            let owned=world.observe(player.id);
            let (borrowed,told)=(world.observe_view_minding(player.id,player.mind.status()),crate::view::AgentView::from_observation(&owned));
            assert_eq!(owned.me.sheet.traits.iter().map(|held|(held.kind,held.level)).collect::<Vec<_>>(),player.sheet.traits);
            for &stat in &stats {for base in [0,1000] {
                let truth=world.stat(player.id,stat,base);
                assert_eq!((borrowed.stat(&content,stat,base),told.stat(&content,stat,base)),(truth,truth),"{stat:?} of player {}",player.id.0);
                moved+=usize::from(truth!=base);
            }}
            // What a sheet says of the body is in the fighter that enters a fight.
            let entered=world.combatant(player.id,a2_battle::ActorId(0),false,&[]);
            for &attribute in FightAttribute::ALL {
                let points=world.stat(player.id,Stat::Fight(attribute),0);
                let known=world.links.fight_attributes[attribute as usize].unwrap();
                let base=world.bridge().attributes.iter().find(|(kind,_,_)|*kind==known).map(|(_,base,_)|*base);
                if points!=0&&let Some(base)=base&&world.bridge().searching.is_none_or(|(sharpened,_)|sharpened!=known) {assert!(entered.attributes.contains(&(known,base+points)),"{} of player {}",attribute.name(),player.id.0);}
            }
        }
        assert!(moved>300,"sheets move stats: {moved}");
        assert!(world.players.iter().any(|player|FightAttribute::ALL.iter().any(|attribute|world.stat(player.id,Stat::Fight(*attribute),0)!=0)));
    }

    #[test]
    fn experience_and_skill_come_at_a_persons_own_pace() {
        let mut content=crate::tests::fixture();
        let quick=with_trait(&mut content,vec![modifier(Stat::XpGain,ModifierKind::Scale,20),modifier(Stat::ProficiencyGain(SkillId(1)),ModifierKind::Scale,200)]);
        let mut world=world_holding(&content,quick,3);
        for player in &mut world.players {player.slots[1]=Some(SkillId(1));}
        world.gain_xp(P,250);world.gain_xp(PlayerId(1),250);
        assert_eq!((world.players[0].body.xp,world.players[1].body.xp),(265,250));
        world.grow_skill(P,SkillName::Smithing,100,crate::tuning_trace::SkillLearningSource::Crafting,None);world.grow_skill(PlayerId(1),SkillName::Smithing,100,crate::tuning_trace::SkillLearningSource::Crafting,None);
        assert_eq!((world.skill(P,SkillName::Smithing),world.skill(PlayerId(1),SkillName::Smithing)),(160,100));
        world.grow_skill(P,SkillName::Smithing,100,crate::tuning_trace::SkillLearningSource::Crafting,None);world.grow_skill(PlayerId(1),SkillName::Smithing,100,crate::tuning_trace::SkillLearningSource::Crafting,None);
        assert_eq!((world.skill(P,SkillName::Smithing),world.skill(PlayerId(1),SkillName::Smithing)),(295,190),"what is still to learn is learned at that pace");
        world.grow_skill(P,SkillName::Smithing,1000,crate::tuning_trace::SkillLearningSource::Crafting,None);assert_eq!(world.skill(P,SkillName::Smithing),1000,"and never past all of it");
        // The pace is of one skill.
        world.players[0].slots[1]=Some(SkillId(2));world.grow_skill(P,SkillName::Searching,100,crate::tuning_trace::SkillLearningSource::Crafting,None);assert_eq!(world.skill(P,SkillName::Searching),100);
    }

    #[test]
    fn a_fight_teaches_a_kind_of_weapon_at_the_pace_of_an_aptitude_for_it() {
        use crate::combat::tests::{battle_pack,fixture_content,world_of};
        let mut content=fixture_content(1);
        let family=battle_pack().families.iter().position(|family|family.name=="sword").unwrap();
        for (id,name) in [(0,"spear"),(1,"sword")] {content.weapon_types.push(a2_content::WeaponTypeDef {id:WeaponTypeId(id),name:name.into(),title:name.into()});}
        let apt=with_trait(&mut content,vec![modifier(Stat::FamilyGain(WeaponTypeId(1)),ModifierKind::Scale,200)]);
        let other=with_trait(&mut content,vec![modifier(Stat::FamilyGain(WeaponTypeId(0)),ModifierKind::Scale,200)]);
        let learned=|held:Option<(TraitId,u8)>|{
            let mut world=world_of(&content);world.queue.clear();
            world.players[0].sheet.traits=held.into_iter().collect();
            world.players[0].body.level=6;world.players[0].body.hp_max=600;world.players[0].body.hp=600;
            assert!(world.combat(&[P],LocationId(0),MonsterId(0),1,EpisodeId(0),0,None).won);
            world.players[0].fighting.build.proficiency.iter().find(|(known,_)|known.index()==family).map_or(0,|(_,value)|*value)
        };
        let plain=learned(None);
        assert!(plain>0);
        assert_eq!(learned(Some((apt,2))),i32::try_from(mul_div(i64::from(plain),1400,1000)).unwrap());
        assert_eq!(learned(Some((other,2))),plain,"an aptitude is for one kind of weapon");
    }

    #[test]
    fn what_a_person_can_carry_and_hold_in_mind_follows_their_sheet_within_bounds() {
        let mut content=crate::tests::fixture();
        content.apothecary.pack_places=24;content.apothecary.pack_per_carry=2;content.tuning.belief_capacity_step=8;content.tuning.belief_limit=128;
        let strong=with_trait(&mut content,vec![modifier(Stat::Carry,ModifierKind::Flat,1),modifier(Stat::BeliefCapacity,ModifierKind::Flat,1)]);
        let slight=with_trait(&mut content,vec![modifier(Stat::Carry,ModifierKind::Flat,-2),modifier(Stat::BeliefCapacity,ModifierKind::Flat,-4)]);
        for kind in 2..40 {content.items.push(a2_content::ItemKindDef {id:ItemKindId(kind),name:format!("thing-{kind}"),kind:a2_content::ItemKind::Material,rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:1,sell_price:0,weapon_type:None, armor_slot:None});content.vendors[0].stock.push(a2_content::VendorStockDef {item:ItemKindId(kind),price:1});}
        let limits=|held:Option<(TraitId,u8)>|{let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.players[0].sheet.traits=held.into_iter().collect();(crate::life::apothecary::pack_places(&content,&world.players[0]),world.belief_limit(P))};
        assert_eq!(limits(None),(24,128));
        assert_eq!((limits(Some((strong,1))),limits(Some((strong,3))),limits(Some((slight,2)))),((26,136),(30,152),(16,128)));
        assert_eq!((limits(Some((slight,5))),limits(Some((strong,5)))),((4,128),(34,168)));
        // The shop will not hand over a thing there is no place for: sixteen places.
        content.household.places=a2_content::PlacesDef {stack:10,stock:20,parts:5,remedy:3};
        let mut world=world_holding(&content,slight,2);
        let buy=|world:&mut World,kind:u16|world.apply(P,Turn {acts:vec![Act::Buy {vendor:VendorId(0),item:ItemKindId(kind),qty:1}],action:Action::Wait {minutes:1}}).act_failures;
        for kind in 2..18 {assert!(buy(&mut world,kind).is_empty());world.time=world.players[0].activity.as_ref().unwrap().ends;world.complete_episode(P);}
        assert_eq!((world.players[0].inventory.len(),world.pack_used(P),world.pack_places(P)),(16,16,16));
        assert_eq!(buy(&mut world,30),[(0,Failure::NoRoom)]);
    }

    #[test]
    fn a_haggler_is_quoted_and_charged_the_same_better_price_and_no_money_is_made_of_it() {
        let mut content=crate::tests::fixture();
        content.tuning.haggle_step=20;
        let sharp=with_trait(&mut content,vec![modifier(Stat::Haggle,ModifierKind::Flat,1)]);
        let mark=with_trait(&mut content,vec![modifier(Stat::Haggle,ModifierKind::Flat,-1)]);
        let trade=|held:Option<(TraitId,u8)>|{
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
            // Two of the shop's thing held loose, so that it quotes for them.
            world.players[0].inventory.insert(ItemKindId(1),2);world.ledger.item_source(ItemKindId(1),crate::ledger::Source::Birth,2);
            world.players[0].sheet.traits=held.into_iter().collect();
            let quote=world.observe(P).here.vendors[0].clone();
            let (asked,offered)=(quote.stock[0].buy_price,quote.buyback.iter().find(|quote|quote.kind==ItemKindId(1)).unwrap().unit_price);
            assert_eq!(quote.stock[0].sell_price,offered);
            let report=world.apply(P,Turn {acts:vec![Act::Buy {vendor:VendorId(0),item:ItemKindId(1),qty:3},Act::Sell {vendor:VendorId(0),item:ItemKindId(1),qty:2}],action:Action::Wait {minutes:1}});
            assert!(report.act_failures.is_empty());
            assert_eq!(world.players[0].wallet,300-3*asked+2*offered,"what was quoted is what changed hands");
            world.validate_invariants().unwrap();
            (asked,offered)
        };
        // The fixture's draught is listed at 50 and bought back at 12.
        assert_eq!(trade(None),(50,12));
        assert_eq!(trade(Some((sharp,5))),(45,13));
        assert_eq!(trade(Some((mark,5))),(55,10));
    }

    #[test]
    fn a_proposal_carries_how_well_it_was_put_and_the_one_asked_weighs_it() {
        let mut content=crate::tests::fixture();
        content.tuning.persuasion_weight=50;content.tuning.proposal_threshold=400;
        let silver=with_trait(&mut content,vec![modifier(Stat::Persuasion,ModifierKind::Flat,1)]);
        let asked=|held:Option<(TraitId,u8)>|{
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
            world.players[0].sheet.traits=held.into_iter().collect();
            world.propose(P,PlayerId(1),Proposal::Meet {at:LocationId(0),window:a2_protocol::Window {start:SimTime(30),end:SimTime(90)}},None).unwrap();
            let view=world.observe(PlayerId(1));
            let score=crate::agent::trace(&view,&world.content).proposals[0].clone();
            (view.inbox[0].appeal,score.utility,score.terms.clone(),crate::agent::reply_evidence(&view,&world.content,view.inbox[0].id).0)
        };
        let (plain,persuasive)=(asked(None),asked(Some((silver,3))));
        assert_eq!((plain.0,persuasive.0),(0,3));
        assert_eq!(persuasive.1,plain.1+150,"three points at fifty a point");
        let term=a2_protocol::Reason {reference:ReasonRef::Appeal(P),weight:150};
        assert!(persuasive.2.contains(&term)&&persuasive.3.contains(&term),"it is a term of the score and a reason for the reply");
        assert!(!plain.2.iter().chain(&plain.3).any(|reason|matches!(reason.reference,ReasonRef::Appeal(_))),"a proposal put plainly has no such term");
    }

    #[test]
    fn searching_reaches_as_far_as_the_searcher_does_and_never_past_mastery() {
        let mut content=crate::tests::fixture();
        let keen=with_trait(&mut content,vec![modifier(Stat::Reach(SkillId(2)),ModifierKind::Scale,30)]);
        let mut world=world_holding(&content,keen,5);
        for player in &mut world.players {player.slots[1]=Some(SkillId(2));player.proficiency.insert(SkillId(2),Permille::new(400));}
        assert_eq!((world.reach(P,SkillName::Searching),world.reach(PlayerId(1),SkillName::Searching)),(460,400));
        assert_eq!(world.reach(P,SkillName::Smithing),0,"a skill nobody has reaches nowhere");
        world.players[0].proficiency.insert(SkillId(2),Permille::new(950));assert_eq!(world.reach(P,SkillName::Searching),1000);
        // Exploring finds a hidden way by that reach: here it is certain only for the keen-eyed.
        let mut content=content.clone();
        content.locations.push(a2_content::LocationDef {id:LocationId(2),name:"Hollow".into(),hidden:true,difficulty:1000,..content.locations[1].clone()});
        content.edges.push(a2_content::EdgeDef {id:EdgeId(1),from:LocationId(1),to:LocationId(2),minutes:30,hidden:true,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
        let found=|proficiency:i32,held:Option<(TraitId,u8)>|{
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
            world.players[0].sheet.traits=held.into_iter().collect();world.players[0].body.location=LocationId(1);
            world.players[0].slots[1]=Some(SkillId(2));world.players[0].proficiency.insert(SkillId(2),Permille::new(proficiency));
            (0..40).filter(|episode|{world.locations[2].discovered=false;world.explore(P,&[P],EpisodeId(*episode));world.locations[2].discovered}).count()
        };
        assert_eq!((found(0,Some((keen,5))),found(1000,None),found(900,Some((keen,5)))),(0,40,40));
        let plain=found(500,None);assert!((8..32).contains(&plain),"an even chance without it: {plain}");
    }

    #[test]
    fn kirito_and_asuna_start_with_exceptional_combat_stats_and_mutual_affinity() {
        let (content,battle)=shipped();
        let world=World::new(&content,&battle,3);
        let person=|name:&str|world.players.iter().find(|player|content.names[player.name.index()]==name).unwrap().id;
        let (kirito,asuna)=(person("Kirito"),person("Asuna"));
        for id in [kirito,asuna] {
            let player=&world.players[id.index()];
            assert_eq!((player.body.level,player.body.hp,player.body.hp_max),(1,content.tuning.hp_at_level(1)*5,content.tuning.hp_at_level(1)*5));
            let actor=world.combatant(id,a2_battle::ActorId(0),false,&[]);
            let bridge=battle.bridge.as_ref().unwrap();
            let species=&battle.species[bridge.player_species.index()];
            for &attribute in FightAttribute::ALL {
                let kind=battle.attributes.iter().position(|name|name==attribute.name()).unwrap();
                let base=bridge.attributes.iter().find(|(known,_,_)|known.index()==kind).map_or(species.attributes[kind],|(_,base,_)|*base);
                let ordinary=base+world.stat(id,Stat::Fight(attribute),0);
                assert_eq!(actor.attributes.iter().find(|(known,_)|known.index()==kind).unwrap().1,ordinary*5,"{} {}",content.names[player.name.index()],attribute.name());
            }
            let with=if id==kirito {asuna}else{kirito};
            let tie=player.relations.iter().find(|tie|tie.to==with).unwrap();
            assert_eq!((tie.affinity.get(),tie.trust.get(),tie.familiarity.get(),tie.friend),(800,0,0,false));
            assert_eq!(player.romance,Default::default());
        }
        let ordinary=&world.players[person("Klein").index()];
        assert_eq!(ordinary.body.hp_max,content.tuning.hp_at_level(1));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn authored_combat_baselines_survive_growth_and_other_people_are_unchanged() {
        let (content,battle)=shipped();
        let mut ordinary=content.clone();
        for member in &mut ordinary.cast {member.combat_multiplier=core::num::NonZeroU16::MIN;}
        let (mut world,plain)=(World::new(&content,&battle,3),World::new(&ordinary,&battle,3));
        for (player,baseline) in world.players.iter().zip(&plain.players) {
            let multiplier=content.cast_combat_multiplier(player.id).get();
            if multiplier==1 {assert_eq!(player,baseline);} else {
                let (boosted,normal)=(world.combatant(player.id,a2_battle::ActorId(0),false,&[]),plain.combatant(player.id,a2_battle::ActorId(0),false,&[]));
                for (kind,name) in battle.attributes.iter().enumerate() {
                    let species=&battle.species[battle.bridge.as_ref().unwrap().player_species.index()];
                    let value=|actor:&a2_battle::CombatantSetup|actor.attributes.iter().find(|(held,_)|held.index()==kind).map_or(species.attributes[kind],|(_,value)|*value);
                    assert_eq!(value(&boosted),value(&normal)*if FightAttribute::parse(name).is_some() {5}else{1});
                }
            }
        }
        let lead:Vec<_>=world.players.iter().filter(|player|content.cast_combat_multiplier(player.id).get()==5).map(|player|player.id).collect();
        for id in lead {
            world.players[id.index()].body.hp-=100;
            world.gain_xp(id,content.tuning.xp_to_next(1));
            let hp=content.tuning.hp_at_level(2)*5;
            assert_eq!((world.players[id.index()].body.level,world.players[id.index()].body.hp_max,world.players[id.index()].body.hp),(2,hp,hp-100));
            let before=world.combatant(id,a2_battle::ActorId(0),false,&[]);
            world.setup_external(id,0).unwrap();
            assert_eq!(world.combatant(id,a2_battle::ActorId(0),false,&[]),before);
        }
        assert_eq!(World::restore(&content,&battle,&world.snapshot()).unwrap().hash(),world.hash());
    }

    #[test]
    fn cast_affinities_seed_existing_friendships_and_skip_absent_people() {
        let (mut content,battle)=shipped();
        let kirito=content.cast.iter().position(|member|member.name=="kirito").unwrap();
        let klein=content.cast.iter().position(|member|member.name=="klein").unwrap();
        let klein_id=content.cast[klein].id;
        content.cast[kirito].affinities.push((klein_id,a2_base::Signed::new(-700)));
        let mut world=World::new(&content,&battle,3);
        let me=PlayerId(u32::try_from(kirito).unwrap());
        let friend=PlayerId(u32::try_from(klein).unwrap());
        let tie=world.players[me.index()].relations.iter().find(|tie|tie.to==friend).unwrap();
        assert_eq!((tie.affinity.get(),tie.friend,tie.trust.get(),tie.familiarity.get()),(-700,true,content.world_physics.prior_friend_trust,content.world_physics.prior_friend_familiarity));
        let asuna=world.players.iter().find(|player|content.names[player.name.index()]=="Asuna").unwrap().id;
        world.relation_effect(me,asuna,a2_content::runtime::RelRuleName::Abandoned,EventId(0),None);
        assert!(world.players[me.index()].relations.iter().find(|tie|tie.to==asuna).unwrap().affinity.get()<800);
        assert_eq!(world.players[asuna.index()].relations.iter().find(|tie|tie.to==me).unwrap().affinity.get(),800);
        content.population.count=u16::try_from(asuna.0+1).unwrap();
        let small=World::new(&content,&battle,3);
        let alone=small.players.iter().find(|player|content.names[player.name.index()]=="Asuna").unwrap();
        assert!(alone.relations.is_empty());
        assert_eq!(alone.body.hp_max,content.tuning.hp_at_level(1)*5);
        small.validate_invariants().unwrap();
    }

    #[test]
    fn the_cast_take_the_first_places_as_written_and_everyone_after_them_is_who_they_were() {
        let (content,battle)=shipped();
        let mut without=content.clone();without.population.cast=false;
        let (world,plain)=(World::new(&content,&battle,3),World::new(&without,&battle,3));
        let cast:Vec<_>=content.cast_present().collect();
        assert_eq!((cast.len(),content.cast.len()),(35,35),"everyone written, in a world large enough for the extended cast");
        let place=|world:&World,name:&str|world.players.iter().find(|player|content.names[player.name.index()]==name).unwrap().id;
        for (member,player) in cast.iter().zip(&world.players) {
            assert_eq!((player.name,&player.sheet,&player.base_traits),(member.handle,&member.sheet,&player.traits));
            for (axis,drawn) in &plain.players[player.id.index()].traits {
                let written=member.temperament.iter().find(|(named,_)|named==axis).map(|(_,value)|*value);
                assert_eq!(player.traits[axis],written.unwrap_or(*drawn),"an axis nobody wrote is drawn as anyone's");
            }
            // Their friends are the ones written who are here, tied as the friends of a generated group are.
            let friends=member.friends.iter().filter(|friend|cast.iter().any(|other|other.id==**friend));
            let affinities=member.affinities.iter().map(|(target,_)|target).filter(|target|cast.iter().any(|other|other.id==**target));
            let expected:std::collections::BTreeSet<_>=friends.chain(affinities).map(|target|place(&world,&content.names[content.cast[target.index()].handle.index()])).collect();
            assert_eq!(player.relations.iter().map(|tie|tie.to).collect::<std::collections::BTreeSet<_>>(),expected);
            let group=&plain.players[0].relations[0];
            for tie in &player.relations {
                let other=cast[tie.to.index()].id;
                let written=member.affinities.iter().find(|(target,_)|*target==other).map(|(_,affinity)|*affinity);
                let expected=if member.friends.contains(&other) {(group.familiarity,group.trust,written.unwrap_or(group.affinity),group.respect,true)} else {(Permille::ZERO,a2_base::Signed::new(0),written.unwrap(),Permille::ZERO,false)};
                assert_eq!((tie.familiarity,tie.trust,tie.affinity,tie.respect,tie.friend),expected);
            }
        }
        let kirito=&world.players[place(&world,"Kirito").index()];
        let boldness=content.traits.iter().find(|def|def.name=="boldness").unwrap().id;
        assert_eq!((kirito.traits[&boldness],kirito.sheet.budget,kirito.sheet.age),(Permille::new(900),40,14));
        assert_eq!(kirito.relations.iter().map(|tie|tie.to).collect::<std::collections::BTreeSet<_>>(),[place(&world,"Klein"),place(&world,"Asuna")].into_iter().collect());
        assert_eq!(world.players[place(&world,"Klein").index()].relations.len(),6,"his five, and the one he met that afternoon");
        // Asuna's one friend is among the extended cast, who are here in a world this large;
        // what she begins with is hers alone, beside the meal everyone arrives having eaten.
        let asuna=place(&world,"Asuna");
        assert_eq!(world.players[asuna.index()].relations.len(),2);
        for player in &world.players {assert_eq!(player.conditions.iter().map(|held|content.conditions[held.kind.index()].name.as_str()).collect::<Vec<_>>(),if player.id==asuna {vec!["broken-nerve","well-fed"]} else {vec!["well-fed"]});}
        // Everyone after them is who they would have been, in the groups of friends they would have had.
        for (now,then) in world.players.iter().zip(&plain.players).skip(cast.len()) {
            assert_eq!((now.name,&now.sheet,&now.traits),(then.name,&then.sheet,&then.traits));
            assert!(!content.cast.iter().any(|member|member.handle==now.name),"nobody is given a name that is someone's");
        }
        let first=u32::try_from(cast.len()).unwrap();
        for (now,then) in world.players.iter().skip(cast.len()).zip(&plain.players) {
            assert_eq!(now.relations.iter().map(|tie|tie.to.0).collect::<Vec<_>>(),then.relations.iter().map(|tie|tie.to.0+first).collect::<Vec<_>>());
        }
        world.validate_invariants().unwrap();
        // A world large enough holds everyone written, and then Asuna has her friend.
        let mut large=content.clone();large.population.count=large.population.cast_extended_from;
        let world=World::new(&large,&battle,3);
        assert_eq!(world.players.iter().take(content.cast.len()).map(|player|player.name).collect::<Vec<_>>(),content.cast.iter().map(|member|member.handle).collect::<Vec<_>>());
        assert_eq!(world.players[place(&world,"Asuna").index()].relations.iter().map(|tie|tie.to).collect::<std::collections::BTreeSet<_>>(),[place(&world,"Mito"),place(&world,"Kirito")].into_iter().collect());
        world.validate_invariants().unwrap();
        // And one too small holds the first of them and nobody else.
        let mut small=content.clone();small.population.count=3;
        let world=World::new(&small,&battle,3);
        assert_eq!(world.players.iter().map(|player|player.name).collect::<Vec<_>>(),cast[..3].iter().map(|member|member.handle).collect::<Vec<_>>());
        world.validate_invariants().unwrap();
    }

    #[test]
    fn with_the_cast_off_a_world_is_the_one_a_pack_with_nobody_written_makes() {
        let (content,battle)=shipped();
        let mut off=content.clone();off.population.cast=false;
        // The same pack had nobody been written: no cast, and their names retired where they stand among everyone's.
        let mut bare=content.clone();
        bare.retired.extend(bare.cast.iter().map(|member|a2_content::RetiredId::from(member.handle)));bare.retired.sort();bare.retired.dedup();
        bare.cast.clear();
        // The seeds are separate worlds over the same packs, so they play side by side.
        let (content,battle,off,bare)=(&content,&battle,&off,&bare);
        std::thread::scope(|scope| {
            let seeds:Vec<_>=[1,2].map(|seed| scope.spawn(move || {
                let (mut switched,mut unwritten)=(World::new(off,battle,seed),World::new(bare,battle,seed));
                switched.run_until(SimTime(2*1440));unwritten.run_until(SimTime(2*1440));
                // All that differs is which pack each says it came from.
                unwritten.content_fp=switched.content_fp;
                assert_eq!(switched.hash(),unwritten.hash(),"seed {seed}");
                assert_ne!(World::new(content,battle,seed).players[0].name,switched.players[0].name);
            })).into_iter().collect();
            for seed in seeds {if let Err(panic)=seed.join() {std::panic::resume_unwind(panic);}}
        });
    }

    #[test]
    fn a_world_with_sheets_restores_to_the_same_world() {
        let (content,battle)=shipped();
        let mut world=World::new(&content,&battle,21);world.run_until(SimTime(2*1440));
        let restored=World::restore(&content,&battle,&world.snapshot()).unwrap();
        assert_eq!(restored.hash(),world.hash());
        assert_eq!(restored.players.iter().map(|player|&player.sheet).collect::<Vec<_>>(),world.players.iter().map(|player|&player.sheet).collect::<Vec<_>>());
    }
}

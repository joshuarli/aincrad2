//! A person's character sheet: who they were outside and what they are made of, bought
//! from a budget of points. It is dealt once, when the person is made, and never changes.

use a2_base::ids::*;
use a2_base::Permille;
use a2_base::fixed::mul_div;
use a2_base::rng::Pcg32;
use a2_content::{Content,Purchase,TraitAbout,TraitDef,TraitFamily};
use serde::{Deserialize,Serialize};
use crate::rng::{stream,RngTag};

/// The families points can buy. Flaws and fears give points back and are taken, not bought.
const BOUGHT:[TraitFamily;5]=[TraitFamily::Gift,TraitFamily::Aptitude,TraitFamily::Knack,TraitFamily::Appetite,TraitFamily::Keeping];

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Sheet {
    pub background:BackgroundId, pub age:u8, pub comfort_food:ComfortFoodId,
    /// The points the sheet was built from. What it holds costs exactly this.
    pub budget:u8,
    /// Every trait held that is not a temperament axis, at its level 1..=5, ascending by trait.
    pub traits:Vec<(TraitId,u8)>,
}

impl Sheet {
    /// The level `kind` is held at; 0 is not holding it.
    pub fn level(&self,kind:TraitId)->u8 {self.traits.binary_search_by_key(&kind,|held|held.0).map_or(0,|at|self.traits[at].1)}
    fn hold(&mut self,kind:TraitId,level:u8) {
        match self.traits.binary_search_by_key(&kind,|held|held.0) {Ok(at)=>self.traits[at].1=level,Err(at)=>self.traits.insert(at,(kind,level))}
    }
    /// Whether `def` could be added: it is not held, nor is its opposite, and nobody has two knacks.
    fn may_take(&self,content:&Content,def:&TraitDef)->bool {
        self.level(def.id)==0&&def.opposite.is_none_or(|opposite|self.level(opposite)==0)
            &&(def.family!=TraitFamily::Knack||!self.traits.iter().any(|(held,_)|content.traits[held.index()].family==TraitFamily::Knack))
    }
    /// What `left` points can buy of one kind of purchase: each trait, the level it would be held at, and the price.
    fn purchases(&self,content:&Content,purchase:Purchase,left:i32)->Vec<(TraitId,u8,i32)> {
        match purchase {
            Purchase::New(family)=>content.traits.iter().filter(|def|def.family==family&&def.weight>0&&dealt(content,def)&&self.may_take(content,def)&&def.cost(1)<=left).map(|def|(def.id,1,def.cost(1))).collect(),
            Purchase::Raise=>self.traits.iter().filter_map(|&(kind,level)|{
                let def=&content.traits[kind.index()];
                let price=if def.weight>0&&level<5 {def.cost(level+1)-def.cost(level)} else {return None;};
                (price<=left).then_some((kind,level+1,price))
            }).collect(),
        }
    }
}

/// Whether the generator hands `def` out at all. A trait that changes nothing and is about
/// nothing is not worth a point either way, and an aptitude is for a weapon type only if
/// the population gives that type a share.
fn dealt(content:&Content,def:&TraitDef)->bool {
    match def.about {
        TraitAbout::Weapon(kind)=>content.population.weapon_types.iter().any(|(shared,_)|*shared==kind),
        TraitAbout::Nothing=>!def.modifiers.is_empty(),
        TraitAbout::Skill(_)|TraitAbout::Technique(_)|TraitAbout::Feared(_)=>true,
    }
}

/// The level of `kind` the sheet's background comes with, which is free.
fn granted(content:&Content,sheet:&Sheet,kind:TraitId)->u8 {
    content.backgrounds[sheet.background.index()].grants.iter().find(|(given,_)|*given==kind).map_or(0,|(_,level)|*level)
}
/// What each held trait costs beyond what the background gave of it; negative for a flaw.
fn prices<'a>(content:&'a Content,sheet:&'a Sheet)->impl Iterator<Item=i32>+'a {
    sheet.traits.iter().map(|&(kind,level)|{let def=&content.traits[kind.index()];def.cost(level)-def.cost(granted(content,sheet,kind).min(level))})
}
/// The points a sheet spends: its background, and every trait it holds above what the
/// background came with, flaws counting against the rest.
pub fn cost(content:&Content,sheet:&Sheet)->i32 {i32::from(content.backgrounds[sheet.background.index()].cost)+prices(content,sheet).sum::<i32>()}
/// The points a sheet's flaws and fears give back.
pub fn refund(content:&Content,sheet:&Sheet)->i32 {-prices(content,sheet).filter(|price|*price<0).sum::<i32>()}
/// The most a sheet built from `budget` may be given back.
pub fn refund_cap(content:&Content,budget:u8)->i32 {i32::try_from(mul_div(i64::from(budget),i64::from(content.population.refund_cap),1000)).expect("a share of a budget fits")}

/// Whether a sheet is one a person may have, however it was come by: dealt, or authored.
pub fn validate(content:&Content,sheet:&Sheet)->Result<(),String> {
    let background=content.backgrounds.get(sheet.background.index()).ok_or("sheet names no background of the pack")?;
    if !(background.age_min..=background.age_max).contains(&sheet.age) {return Err("sheet age is outside its background's".into());}
    if !background.comfort_foods.contains(&sheet.comfort_food) {return Err("sheet comfort food is not one of its background's".into());}
    if sheet.traits.windows(2).any(|pair|pair[0].0>=pair[1].0) {return Err("sheet traits are not in ascending order".into());}
    if sheet.traits.iter().any(|&(kind,level)|!(1..=5).contains(&level)||content.traits.get(kind.index()).is_none_or(|def|def.family==TraitFamily::Temperament)) {return Err("sheet holds something that is no trait at a level from 1 to 5".into());}
    if sheet.traits.iter().any(|(kind,_)|content.traits[kind.index()].opposite.is_some_and(|opposite|sheet.level(opposite)>0)) {return Err("sheet holds a trait and its opposite".into());}
    if sheet.traits.iter().filter(|(kind,_)|content.traits[kind.index()].family==TraitFamily::Knack).count()>1 {return Err("sheet holds more than one knack".into());}
    if background.grants.iter().any(|&(kind,level)|sheet.level(kind)<level) {return Err("sheet lacks what its background comes with".into());}
    let spent=cost(content,sheet);
    if spent!=i32::from(sheet.budget) {return Err(format!("sheet costs {spent} of a budget of {}",sheet.budget));}
    if refund(content,sheet)>refund_cap(content,sheet.budget) {return Err("sheet is given back more than its budget allows".into());}
    Ok(())
}

/// The type of weapon a person is for: that of their highest weapon aptitude, the lowest
/// type among equals; with no aptitude, the type of the weapon anyone is handed. `traits`
/// is what a sheet holds, so a person reads their own type off their own sheet.
pub fn starting_weapon_type(content:&Content,traits:impl Iterator<Item=(TraitId,u8)>)->Option<WeaponTypeId> {
    // Among equal aptitudes the commoner weapon type wins, then the lower id: most people
    // who are no better with one weapon than another pick up what most people pick up.
    let share=|of:WeaponTypeId|content.population.weapon_types.iter().find(|(known,_)|*known==of).map_or(0,|(_,share)|*share);
    traits.filter_map(|(kind,level)|match content.traits[kind.index()].about {TraitAbout::Weapon(of)=>Some((std::cmp::Reverse(level),std::cmp::Reverse(share(of)),of)),_=>None}).min().map(|(_,_,of)|of)
        .or_else(||content.items.get(content.population.weapon.index()).and_then(|item|item.weapon_type))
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
/// a flaw or fear, and after one perhaps another, while what they give back stays within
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
    for _ in 0..2 {
        if !rng.roll(Permille::new(i32::from(population.flaw_chance))) {break;}
        let open:Vec<&TraitDef>=content.traits.iter().filter(|def|matches!(def.family,TraitFamily::Flaw|TraitFamily::Fear)&&dealt(content,def)&&sheet.may_take(content,def)).collect();
        if open.is_empty() {break;}
        let flaw=*one_of(&mut rng,&open);
        let level=if rng.roll(Permille::new(i32::from(population.flaw_level_two))) {2} else {1};
        let back=-flaw.cost(level);
        if refunded+back>cap {break;}
        refunded+=back;left+=back;sheet.hold(flaw.id,level);
    }
    while left>0 {
        let offers:Vec<_>=population.buys.iter().map(|&(purchase,share)|(sheet.purchases(content,purchase,left),share)).collect();
        let open:Vec<(usize,u16)>=offers.iter().enumerate().filter(|(_,(offer,_))|!offer.is_empty()).map(|(index,(_,share))|(index,*share)).collect();
        // Every kind of purchase with a share is spent out: whatever else can still be afforded will do.
        let any:Vec<_>;
        let offer=match by_share(&mut rng,&open) {
            Some(index)=>&offers[index].0,
            None=>{any=BOUGHT.iter().map(|family|Purchase::New(*family)).chain([Purchase::Raise]).flat_map(|purchase|sheet.purchases(content,purchase,left)).collect();&any}
        };
        if offer.is_empty() {break;}
        let &(kind,level,price)=one_of(&mut rng,offer);
        left-=price;sheet.hold(kind,level);
    }
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use a2_base::SimTime;
    use a2_content::stats::{FightAttribute,ModifierDef,ModifierKind,Stat,StressCause};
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
        let (content,battle)=shipped();
        let world=World::new(&content,&battle,3);
        for player in &world.players {assert_eq!(player.sheet,generate(&content,3,player.id));}
        let mut fewer=content.clone();fewer.population.count=5;
        assert_eq!(World::new(&fewer,&battle,3).players.iter().map(|player|player.sheet.clone()).collect::<Vec<_>>(),world.players[..5].iter().map(|player|player.sheet.clone()).collect::<Vec<_>>());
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
            for player in &world.players {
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
        assert_eq!(refused(&|sheet|sheet.comfort_food=ComfortFoodId(u16::MAX)),"sheet comfort food is not one of its background's");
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
        let more=content.traits.iter().find(|def|def.weight>0&&rich.level(def.id)==0&&rich.may_take(&content,def)).unwrap();
        rich.hold(more.id,1);
        assert!(World::new_shared_given(content.clone(),battle.clone(),5,&[(PlayerId(2),rich)]).unwrap_err().contains("of a budget of 20"));
        assert!(World::new_shared_given(content.clone(),battle.clone(),5,&[(PlayerId(100),dealt.clone())]).is_err(),"nobody is the hundred-and-first");
        assert!(World::new_shared_given(content,battle,5,&[(PlayerId(2),dealt.clone()),(PlayerId(2),dealt)]).is_err());
    }

    #[test]
    fn a_view_reads_its_own_stats_as_the_world_reads_them_and_traits_reach_a_fight() {
        let (content,battle)=shipped();
        let mut world=World::new(&content,&battle,11);
        let condition=content.conditions.iter().find(|def|def.name=="hungry").unwrap().id;
        world.apply_condition(P,condition,1);
        let mut stats=vec![Stat::FatigueRate,Stat::RestRate,Stat::MendingRate,Stat::HpRecovery,Stat::StressGain,Stat::StressFade,Stat::ShakenAt,Stat::LeisureNeed,Stat::WarmthGain,Stat::Persuasion,Stat::ComfortNeed,Stat::XpGain,Stat::Carry,Stat::BeliefCapacity,Stat::Haggle];
        stats.extend(StressCause::ALL.iter().map(|cause|Stat::StressGainFrom(*cause)));
        stats.extend(FightAttribute::ALL.iter().map(|attribute|Stat::Fight(*attribute)));
        for skill in &content.skills {stats.extend([Stat::Speed(skill.id),Stat::ProficiencyGain(skill.id),Stat::Reach(skill.id),Stat::Yield(skill.id)]);}
        stats.extend(content.habits.iter().map(|habit|Stat::HabitGain(habit.id)));
        stats.extend(content.weapon_types.iter().map(|kind|Stat::FamilyGain(kind.id)));
        let mut moved=0;
        for player in &world.players {
            let owned=world.observe(player.id);
            let (borrowed,told)=(world.observe_view_minding(player.id,player.mind.clone()),crate::view::AgentView::from_observation(&owned));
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
        world.grow_skill(P,SkillName::Smithing,100);world.grow_skill(PlayerId(1),SkillName::Smithing,100);
        assert_eq!((world.skill(P,SkillName::Smithing),world.skill(PlayerId(1),SkillName::Smithing)),(160,100));
        world.grow_skill(P,SkillName::Smithing,100);world.grow_skill(PlayerId(1),SkillName::Smithing,100);
        assert_eq!((world.skill(P,SkillName::Smithing),world.skill(PlayerId(1),SkillName::Smithing)),(294,190),"what is still to learn is learned at that pace");
        world.grow_skill(P,SkillName::Smithing,1000);assert_eq!(world.skill(P,SkillName::Smithing),1000,"and never past all of it");
        // The pace is of one skill.
        world.players[0].slots[1]=Some(SkillId(2));world.grow_skill(P,SkillName::Searching,100);assert_eq!(world.skill(P,SkillName::Searching),100);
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
            assert!(world.combat(&[P],LocationId(0),MonsterId(0),1,EpisodeId(0),0).won);
            world.players[0].build.proficiency.iter().find(|(known,_)|known.index()==family).map_or(0,|(_,value)|*value)
        };
        let plain=learned(None);
        assert!(plain>0);
        assert_eq!(learned(Some((apt,2))),i32::try_from(mul_div(i64::from(plain),1400,1000)).unwrap());
        assert_eq!(learned(Some((other,2))),plain,"an aptitude is for one kind of weapon");
    }

    #[test]
    fn what_a_person_can_carry_and_hold_in_mind_follows_their_sheet_within_bounds() {
        let mut content=crate::tests::fixture();
        content.tuning.carry_kinds_per_point=2;content.tuning.belief_capacity_step=8;content.tuning.belief_limit=128;
        let strong=with_trait(&mut content,vec![modifier(Stat::Carry,ModifierKind::Flat,1),modifier(Stat::BeliefCapacity,ModifierKind::Flat,1)]);
        let slight=with_trait(&mut content,vec![modifier(Stat::Carry,ModifierKind::Flat,-2),modifier(Stat::BeliefCapacity,ModifierKind::Flat,-4)]);
        for kind in 2..40 {content.items.push(a2_content::ItemKindDef {id:ItemKindId(kind),name:format!("thing-{kind}"),kind:a2_content::ItemKind::Material,rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:1,sell_price:0,weapon_type:None});content.vendors[0].stock.push(a2_content::VendorStockDef {item:ItemKindId(kind),price:1});}
        let limits=|held:Option<(TraitId,u8)>|{let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.players[0].sheet.traits=held.into_iter().collect();(crate::conditions::stack_kinds(&content,&world.players[0]),world.belief_limit(P))};
        assert_eq!(limits(None),(24,128));
        assert_eq!((limits(Some((strong,1))),limits(Some((strong,3))),limits(Some((slight,2)))),((26,136),(30,152),(16,64)));
        assert_eq!((limits(Some((slight,5))),limits(Some((strong,5)))),((12,0),(34,168)),"never fewer than twelve kinds");
        // The shop will not hand over a kind of thing there is no room for.
        let mut world=world_holding(&content,slight,2);
        let buy=|world:&mut World,kind:u16|world.apply(P,Turn {acts:vec![Act::Buy {vendor:VendorId(0),item:ItemKindId(kind),qty:1}],action:Action::Wait {minutes:1}}).act_failures;
        for kind in 2..17 {assert!(buy(&mut world,kind).is_empty());world.time=world.players[0].activity.as_ref().unwrap().ends;world.complete_episode(P);}
        assert_eq!(world.players[0].inventory.len(),16,"the two draughts everyone starts with are a kind too");
        assert_eq!(buy(&mut world,20),[(0,Failure::InvalidParams)]);
    }

    #[test]
    fn a_haggler_is_quoted_and_charged_the_same_better_price_and_no_money_is_made_of_it() {
        let mut content=crate::tests::fixture();
        content.tuning.haggle_step=20;
        let sharp=with_trait(&mut content,vec![modifier(Stat::Haggle,ModifierKind::Flat,1)]);
        let mark=with_trait(&mut content,vec![modifier(Stat::Haggle,ModifierKind::Flat,-1)]);
        let trade=|held:Option<(TraitId,u8)>|{
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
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
            (view.inbox[0].appeal,score.utility,score.terms.clone(),crate::agent::reply_reasons(&view,&world.content,view.inbox[0].id))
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
        content.edges.push(a2_content::EdgeDef {id:EdgeId(1),from:LocationId(1),to:LocationId(2),minutes:30,hidden:true,encounter_rate:0});
        let found=|proficiency:i32,held:Option<(TraitId,u8)>|{
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
            world.players[0].sheet.traits=held.into_iter().collect();world.players[0].body.location=LocationId(1);
            world.players[0].slots[1]=Some(SkillId(2));world.players[0].proficiency.insert(SkillId(2),Permille::new(proficiency));
            (0..40).filter(|episode|{world.locations[2].discovered=false;world.explore(P,EpisodeId(*episode));world.locations[2].discovered}).count()
        };
        assert_eq!((found(0,Some((keen,5))),found(1000,None),found(900,Some((keen,5)))),(0,40,40));
        let plain=found(500,None);assert!((8..32).contains(&plain),"an even chance without it: {plain}");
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

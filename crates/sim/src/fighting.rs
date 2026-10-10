//! Who a person is in a fight: the style they fight in, the knack they bring to it, and
//! what meeting the thing they fear does to them. Carry persists between fights;
//! setup reads the person as they are when the fight begins.

use a2_base::ids::*;
use a2_battle::num::pm;
use a2_battle::pack::EquipKind;
use a2_battle::{CombatantSetup,DoctrineId,FamilyId,HeldNode};
use a2_content::runtime::SkillName;
use a2_content::stats::StressCauseName;
use a2_content::TraitAbout;
use crate::combat::Met;
use crate::state::StyleCounts;
use crate::World;

/// The wounds and fighting practice a person carries from one encounter to the next.
/// Living physiology is unmeasured until the first battle. A world death also marks
/// an unmeasured body dead; later admission preserves both measured blood and life.
#[derive(Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct FightingCarry {pub life:Option<a2_battle::LifeState>,pub blood:Option<i32>,pub stabilized_ticks:u32,pub stabilization_checked:a2_base::SimTime,pub next_injury:u32,pub injuries:Vec<crate::bridge::Wounding>,pub build:a2_battle::Build,pub equipment:Vec<(ItemId,EquippedMount)>}

/// Actual mounting belongs to the unique piece, including a weapon drawn into a different hand.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct EquippedMount {pub slot:a2_battle::EquipSlot,pub part:Option<a2_battle::PartId>,pub visor_open:bool}

/// How one person came out of one fight, for the counts kept of each way of fighting.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Fared {pub died:bool,pub fled:bool,pub won:bool}

impl StyleCounts {
    fn count(&mut self,fared:Fared) {
        self.entered=self.entered.checked_add(1).expect("fight count fits");
        self.deaths=self.deaths.checked_add(u32::from(fared.died)).expect("death count fits");
        self.flights=self.flights.checked_add(u32::from(fared.fled)).expect("flight count fits");
        self.wins=self.wins.checked_add(u32::from(fared.won)).expect("win count fits");
    }
}

impl World {
    /// The family of the weapon in this person's hand and how well they know it, permille,
    /// as a fight counts it: what that kind of weapon has taught them by use, on top of
    /// their skill at fighting with whatever is in hand.
    pub(crate) fn hand_proficiency(&self,id:PlayerId)->Option<(FamilyId,i32)> {
        let (bridge,player)=(self.battle.bridge.as_ref()?,&self.players[id.index()]);
        let kind=self.links.equipment[self.items[player.weapon?.index()].kind.index()]?;
        let EquipKind::Weapon(weapon)=&self.battle.equipment[kind.index()].kind else {return None;};
        let skill=pm(i32::from(self.skill(id,SkillName::Combat)),bridge.proficiency);
        let used=player.fighting.build.proficiency.iter().find(|(family,_)|*family==weapon.family).map_or(0,|(_,known)|*known);
        Some((weapon.family,(used+skill).min(1000)))
    }

    /// The style this person would fight in now, as an index into the pack's styles; none
    /// for whoever fights as people ordinarily do. Temperament drifts and proficiency
    /// grows, so this is asked when a fight begins and is not kept.
    pub fn fighting_style(&self,id:PlayerId)->Option<usize> {
        let player=&self.players[id.index()];
        self.content.fighting_style(|kind|player.sheet.level(kind),|axis|player.traits.get(&axis).copied(),self.hand_proficiency(id).map(|(_,known)|known),|skill|player.slots.contains(&Some(skill)))
    }

    /// The doctrine this person would fight by now: their style's, or a person's ordinary one.
    pub fn fighting_doctrine(&self,id:PlayerId)->DoctrineId {
        match self.fighting_style(id) {
            Some(style)=>self.links.styles[style].unwrap_or_else(||panic!("the battle pack has no doctrine named {}",self.content.styles[style].fights_as)),
            None=>self.bridge().player_doctrine,
        }
    }

    /// The build nodes this person holds: what they have built, and each knack of their
    /// sheet as its node at the level the knack is held.
    pub(crate) fn held_nodes(&self,id:PlayerId)->Vec<HeldNode> {
        let player=&self.players[id.index()];
        let mut nodes=player.fighting.build.nodes.clone();
        for &(kind,level) in &player.sheet.traits {
            let def=&self.content.traits[kind.index()];
            if !matches!(def.about,TraitAbout::Knack(_)) {continue;}
            let node=self.links.knacks[kind.index()].unwrap_or_else(||panic!("the battle pack has no build node for {}",def.name));
            match nodes.iter_mut().find(|held|held.node==node) {Some(held)=>held.level=held.level.max(level),None=>nodes.push(HeldNode {node,level})}
        }
        // First aid in a slot is a node too, at the level of its holder's practice.
        if let (Some(node),level@1..)=(self.links.first_aid,self.aid_level(id)) {
            match nodes.iter_mut().find(|held|held.node==node) {Some(held)=>held.level=held.level.max(level),None=>nodes.push(HeldNode {node,level})}
        }
        nodes
    }

    /// The fear of this person's that meeting `met` at `location` sets off, and its level:
    /// the worst of those that are of such a creature or such a place, the lowest id among equals.
    pub(crate) fn fear_met(&self,id:PlayerId,location:LocationId,met:Met)->Option<(TraitId,u8)> {
        let of_creature=match met {Met::Monsters {monster,..}=>&self.links.monster_fears[monster.index()],Met::Boss(boss)=>&self.links.boss_fears[boss.index()]};
        let place=self.content.locations[location.index()].kind;
        self.players[id.index()].sheet.traits.iter().chain(&self.players[id.index()].nerve.leisure.lifestyle).filter(|(kind,_)|of_creature.contains(kind)||matches!(&self.content.traits[kind.index()].about,TraitAbout::Feared(feared) if feared.places.contains(&place)))
            .map(|&(kind,level)|(std::cmp::Reverse(level),kind)).min().map(|(level,kind)|(kind,level.0))
    }

    /// A fight is about to begin. Whoever of `party` fears what they have met goes into it
    /// afraid, as afraid as their fear is deep, and it weighs on them once for the fight.
    /// Says who, in the order given, and of what.
    pub(crate) fn frighten(&mut self,party:&[PlayerId],location:LocationId,met:Met)->Vec<(PlayerId,TraitId)> {
        let Some(afraid)=self.content.fighting.afraid else {return Vec::new();};
        let mut frightened=Vec::new();
        for &id in party {
            let Some((fear,level))=self.fear_met(id,location,met) else {continue;};
            self.apply_condition(id,afraid,level);
            self.strain(id,StressCauseName::Fear);
            frightened.push((id,fear));
        }
        frightened
    }

    /// Counts how one person came out of a fight under the way they fought it, the kind of
    /// weapon they fought it with, and whether they went into it afraid.
    pub(crate) fn count_fared(&mut self,entered:&CombatantSetup,afraid:bool,fared:Fared) {
        let family=entered.equipment.iter().find_map(|equipped|match &self.battle.equipment[equipped.equipment.index()].kind {EquipKind::Weapon(weapon)=>Some(weapon.family),EquipKind::Armor(_)=>None});
        let metrics=&mut self.combat_metrics;
        metrics.styles.entry(entered.doctrine.0).or_default().count(fared);
        if let Some(family)=family {metrics.families.entry(family.0).or_default().count(fared);}
        if afraid {metrics.afraid.count(fared);}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille,SimTime};
    use a2_battle::ActorId;
    use a2_content::runtime::ChronicleName;
    use a2_content::{ChronicleKindDef,ConditionDef,Content,FearedDef,FightingDef,LocationDef,LocationKind,ScaleDef,ScaleRung,StyleDef,StyleNeed,TemperamentEnd,TraitDef,TraitFamily};
    use crate::combat::tests::{battle_pack,fixture_content,world_of};
    use crate::state::EventKind;

    const P:PlayerId=PlayerId(0);
    const FIELD:LocationId=LocationId(0);
    const BOAR:MonsterId=MonsterId(0);
    const WASP:MonsterId=MonsterId(3);

    struct Named {courage:TraitId,riposte:TraitId,parry:TraitId,insects:TraitId,dark:TraitId,heights:TraitId,afraid:ConditionId,labyrinth:LocationId}

    /// The combat fixture with a courage axis, two knacks, three fears, a wasp, a
    /// labyrinth, the state of being afraid and three styles.
    fn content(count:u16)->(Content,Named) {
        let mut content=fixture_content(count);
        content.scales.push(ScaleDef {better: a2_content::ScaleBetter::Neither, id:ScaleId(0),name:"temperament-level".into(),quantity:"temperament".into(),describe:String::new(),below:String::new(),rungs:[50,150,250,350,450].into_iter().map(|at|ScaleRung {at,rank:None,word:String::new()}).collect()});
        let held=|content:&mut Content,name:&str,family:TraitFamily,about:TraitAbout|{let id=TraitId(u16::try_from(content.traits.len()).unwrap());content.traits.push(TraitDef {family,about,..TraitDef::axis(id,name)});id};
        let courage=held(&mut content,"nerve",TraitFamily::Temperament,TraitAbout::Nothing);
        let riposte=held(&mut content,"knack-riposte",TraitFamily::Knack,TraitAbout::Knack("knack-riposte".into()));
        let parry=held(&mut content,"knack-parry",TraitFamily::Knack,TraitAbout::Knack("knack-parry".into()));
        let fear=|what:&str,creatures:&[&str],places:Vec<LocationKind>|TraitAbout::Feared(FearedDef {what:what.into(),creatures:creatures.iter().map(|tag|(*tag).to_owned()).collect(),places,ground:Vec::new()});
        let insects=held(&mut content,"afraid-of-insects",TraitFamily::Fear,fear("insects",&["insect"],Vec::new()));
        let dark=held(&mut content,"afraid-of-the-dark",TraitFamily::Fear,fear("the dark",&[],vec![LocationKind::Labyrinth,LocationKind::Boss]));
        let heights=held(&mut content,"afraid-of-heights",TraitFamily::Fear,fear("heights",&[],Vec::new()));
        content.population.trait_ranges.push((courage,500,500,500));
        content.monsters.push(a2_content::MonsterDef {id:WASP,name:"Thornback Wasp".into(),level:1,col_min:1,col_max:1,drops:Vec::new()});
        let labyrinth=LocationId(u16::try_from(content.locations.len()).unwrap());
        content.locations.push(LocationDef {id:labyrinth,name:"warrens".into(),kind:LocationKind::Labyrinth,..content.locations[0].clone()});
        let afraid=ConditionId(u16::try_from(content.conditions.len()).unwrap());
        content.conditions.push(ConditionDef {id:afraid,name:"afraid".into(),title:"Afraid".into(),slot:None,describe:String::new(),lasts_minutes:60,graded:true,modifiers:Vec::new(),in_a_fight:None,then:None});
        content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:ChronicleName::OvercomeByFear.name().into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(ChronicleName::OvercomeByFear.name()),consequences:crate::tests::shipped_consequences(ChronicleName::OvercomeByFear.name())});
        content.fighting=FightingDef {afraid:Some(afraid),feared_danger_per_level:1};
        let style=|name:&str,fights_as:&str,needs:Vec<StyleNeed>|StyleDef {name:name.into(),fights_as:fights_as.into(),needs,carries:Vec::new()};
        content.styles=vec![
            style("careful","cautious",vec![StyleNeed::Temperament {axis:courage,end:TemperamentEnd::Low,level:2}]),
            style("fencer","duelist",vec![StyleNeed::Holds {any:vec![riposte],level:1}]),
            style("trained","skilled",vec![StyleNeed::Proficiency(600)]),
        ];
        content.resolve_runtime().unwrap();
        (content,Named {courage,riposte,parry,insects,dark,heights,afraid,labyrinth})
    }
    fn doctrine(name:&str)->DoctrineId {DoctrineId(u16::try_from(battle_pack().doctrines.iter().position(|doctrine|doctrine.name==name).unwrap()).unwrap())}
    fn node(name:&str)->a2_battle::SpecNodeId {a2_battle::SpecNodeId(u16::try_from(battle_pack().spec_nodes.iter().position(|node|node.name==name).unwrap()).unwrap())}

    #[test]
    fn a_person_fights_by_the_style_their_sheet_temperament_and_proficiency_give_them_now() {
        let (content,named)=content(1);
        let mut world=world_of(&content);world.queue.clear();
        let fights_as=|world:&World|world.combatant(P,ActorId(0),false,&[]).doctrine;
        let plain=world.bridge().player_doctrine;
        assert_eq!(plain,doctrine("adventurer"));
        assert_eq!((world.fighting_style(P),fights_as(&world)),(None,plain),"nobody in particular fights as anybody does");
        // Skill at fighting is skill with whatever is in hand.
        world.players[0].proficiency.insert(SkillId(0),Permille::new(600));
        assert_eq!((world.fighting_style(P),fights_as(&world)),(Some(2),doctrine("skilled")));
        world.players[0].proficiency.insert(SkillId(0),Permille::new(599));
        assert_eq!((world.fighting_style(P),fights_as(&world)),(None,plain));
        // What the blade itself has taught counts with skill at fighting.
        let (family,_)=world.hand_proficiency(P).unwrap();
        world.players[0].fighting.build.proficiency.push((family,1));
        assert_eq!(fights_as(&world),doctrine("skilled"));
        world.players[0].sheet.hold(named.riposte,1);
        assert_eq!(fights_as(&world),doctrine("duelist"),"the earlier style is theirs");
        world.players[0].traits.insert(named.courage,Permille::new(350));
        assert_eq!(fights_as(&world),doctrine("cautious"));
        // It is asked afresh each time: a temperament that drifts back takes the style with it.
        world.players[0].traits.insert(named.courage,Permille::new(351));
        assert_eq!(fights_as(&world),doctrine("duelist"));
        // With nothing in hand there is nothing to be trained in.
        world.players[0].sheet.traits.clear();
        let weapon=world.players[0].weapon.take();
        assert_eq!((world.hand_proficiency(P),fights_as(&world)),(None,plain));
        world.players[0].weapon=weapon;
        assert_eq!(fights_as(&world),doctrine("skilled"));
    }

    #[test]
    fn a_knack_is_its_build_node_at_the_level_it_is_held() {
        let (content,named)=content(1);
        let mut world=world_of(&content);world.queue.clear();
        assert!(world.combatant(P,ActorId(0),false,&[]).build.nodes.is_empty(),"no knack, no node");
        world.players[0].sheet.hold(named.parry,3);
        assert_eq!(world.combatant(P,ActorId(0),false,&[]).build.nodes,[HeldNode {node:node("knack-parry"),level:3}]);
        // What a person has built besides is kept, and a node is held once, at the higher level.
        world.players[0].fighting.build.nodes=vec![HeldNode {node:node("knack-dodge"),level:1},HeldNode {node:node("knack-parry"),level:1}];
        assert_eq!(world.combatant(P,ActorId(0),false,&[]).build.nodes,[HeldNode {node:node("knack-dodge"),level:1},HeldNode {node:node("knack-parry"),level:3}]);
        // The fight takes it: the setup resolves, and the same setup twice is the same fight.
        let setup=world.encounter_setup(&[P],BOAR,1,EpisodeId(0),0);
        let fought=|setup:&a2_battle::Setup|a2_battle::resolve(battle_pack(),setup,&mut a2_battle::Doctrine::new(battle_pack()),a2_battle::Recorder::Off).state_digest;
        assert_eq!(fought(&setup),fought(&setup));
    }

    #[test]
    fn meeting_what_one_fears_is_going_into_that_fight_afraid_at_the_level_of_the_fear() {
        let (content,named)=content(2);
        let mut world=world_of(&content);world.queue.clear();
        let wasps=Met::Monsters {monster:WASP,count:1};let boars=Met::Monsters {monster:BOAR,count:1};
        world.players[0].sheet.hold(named.insects,2);world.players[0].sheet.hold(named.heights,5);
        world.players[1].sheet.hold(named.dark,3);
        assert_eq!((world.fear_met(P,FIELD,boars),world.fear_met(P,FIELD,wasps),world.fear_met(P,named.labyrinth,boars)),(None,Some((named.insects,2)),None));
        assert_eq!((world.fear_met(PlayerId(1),FIELD,wasps),world.fear_met(PlayerId(1),named.labyrinth,boars)),(None,Some((named.dark,3))));
        // Both at once: the deeper fear is the one felt.
        world.players[0].sheet.hold(named.dark,1);
        assert_eq!(world.fear_met(P,named.labyrinth,wasps),Some((named.insects,2)));
        world.players[0].sheet.hold(named.dark,4);
        assert_eq!(world.fear_met(P,named.labyrinth,wasps),Some((named.dark,4)));
        world.players[0].sheet.hold(named.dark,2);
        assert_eq!(world.fear_met(P,named.labyrinth,wasps),Some((named.insects,2)),"among equals, the lower id");
        // Nothing to fear, nobody afraid, nothing scheduled.
        assert!(world.frighten(&[P,PlayerId(1)],FIELD,boars).is_empty());
        assert!(world.players.iter().all(|player|player.conditions.is_empty())&&world.queue.is_empty());
        // Wasps in the open: the one afraid of them, and not the one afraid of the dark.
        world.time=SimTime(100);
        assert_eq!(world.frighten(&[P,PlayerId(1)],FIELD,wasps),[(P,named.insects)]);
        assert_eq!(world.players[0].conditions.iter().map(|held|(held.kind,held.grade,held.until)).collect::<Vec<_>>(),[(named.afraid,2,SimTime(160))]);
        assert!(world.players[1].conditions.is_empty());
        // They walk into the fight with it, as afraid as they are.
        let status=a2_battle::StatusId(u16::try_from(battle_pack().statuses.iter().position(|status|status.mirrors.as_deref()==Some("afraid")).expect("a status mirrors afraid")).unwrap());
        assert_eq!(world.combatant(P,ActorId(0),false,&[WASP]).start_statuses,[(status,2)]);
        assert!(world.combatant(PlayerId(1),ActorId(1),false,&[WASP]).start_statuses.is_empty());
        // Met again before it has passed, it is the same fright renewed, not a second one.
        world.time=SimTime(130);
        assert_eq!(world.frighten(&[P],named.labyrinth,wasps),[(P,named.insects)]);
        assert_eq!(world.players[0].conditions.iter().map(|held|(held.grade,held.until)).collect::<Vec<_>>(),[(2,SimTime(190))]);
        world.validate_invariants().unwrap();
        // And it passes by itself.
        world.run_until(SimTime(190));
        assert!(world.players[0].conditions.is_empty());
        assert!(!world.queue.values().any(|event|matches!(event,EventKind::ConditionEnd {..})));
    }

    #[test]
    fn a_fight_fled_afraid_is_told_as_lost_to_the_fear_and_every_fight_is_counted_under_its_style() {
        let (mut content,named)=content(1);
        // Three wasps at once against one novice who leaves at the first scratch.
        content.monsters[WASP.index()].level=1;
        content.encounter_tables[0].groups[0]=a2_content::EncounterGroupDef {monster:WASP,count:3,weight:1};
        let mut world=world_of(&content);world.queue.clear();
        world.players[0].sheet.hold(named.insects,2);
        world.players[0].policy.retreat_below=Permille::new(990);
        world.players[0].proficiency.insert(SkillId(0),Permille::new(100));
        let fought=world.combat(&[P],FIELD,WASP,3,EpisodeId(0),0,None);
        assert!(!fought.won);
        let told:Vec<_>=world.chronicle.iter().map(|event|(world.content.runtime.chronicle_name(event.kind),event.value)).collect();
        let fear=(Some(ChronicleName::OvercomeByFear),i32::from(named.insects.0));
        assert!(told.contains(&fear),"{told:?}");
        assert_eq!(told.iter().filter(|kind|**kind==fear).count(),1);
        let plain=world.bridge().player_doctrine.0;
        let counts=world.combat_metrics.styles[&plain];
        assert_eq!((counts.entered,counts.deaths+counts.flights,counts.wins),(1,1,0));
        assert_eq!(world.combat_metrics.afraid,counts);
        assert_eq!(world.combat_metrics.families.values().copied().collect::<Vec<_>>(),[counts],"under the kind of weapon in hand too");
        world.validate_invariants().unwrap();
        // A fight won afraid is only a fight won.
        let (content,named)=self::content(1);
        let mut world=world_of(&content);world.queue.clear();
        world.players[0].sheet.hold(named.dark,1);
        world.players[0].body.level=9;world.players[0].body.hp_max=900;world.players[0].body.hp=900;
        assert!(world.combat(&[P],named.labyrinth,BOAR,1,EpisodeId(0),0,None).won);
        assert!(!world.chronicle.iter().any(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::OvercomeByFear)));
        assert_eq!((world.combat_metrics.afraid.entered,world.combat_metrics.afraid.wins,world.combat_metrics.afraid.deaths),(1,1,0));
        let restored=World::restore(&content,battle_pack(),&world.snapshot()).unwrap();
        assert_eq!((restored.hash(),&restored.combat_metrics),(world.hash(),&world.combat_metrics));
    }
}

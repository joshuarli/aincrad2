//! The world bridge: the only code that knows both the world and the battle engine.
//! It turns people, monsters and gear into a battle `Setup`, and reads a battle
//! `Outcome` back as what the fight left on the people who were in it.

mod nerve;
mod guilds;

use a2_content::runtime::*;
use a2_base::ids::*;
use a2_base::SimTime;
use a2_base::fixed::{ceil_div,mul_div};
use a2_battle::ids::{AbilityId,AttributeId,DoctrineId,EquipmentId,ItemRef,PartId,ProstheticId,SpecNodeId,SpeciesId,StatusId,WoundId};
use a2_battle::num::pm;
use a2_battle::pack::{BridgeDef,EquipKind};
use a2_battle::{ActorId,Arena,BattlePack,Build,Carryover,CombatantSetup,Equipped,Injury,KnowledgeFact,LifeState,Limits,Objective,Placement,Provenance,Setup,SideId,SideSetup,Subject};
use a2_content::Content;
use a2_content::stats::{FightAttribute,Stat};
use serde::{Deserialize,Serialize};
use crate::World;
pub mod work;
use crate::state::Source;

pub mod players;

/// World encounters put their party on the first side and the creatures met on the second.
pub const PARTY:SideId=SideId(0);
pub const MONSTERS:SideId=SideId(1);
/// Structural bounds on one encounter, far beyond any fight that ends by itself.
const LIMITS:Limits=Limits {max_events:60_000,max_ticks:8_000};
const MINUTES_PER_DAY:u32=1440;

/// Which battle entry stands for each world entry, resolved once from the packs'
/// `mirrors` declarations so nothing is looked up by name at run time.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Links {
    pub treat_enraged:Option<StatusId>,
    pub cooking_bouts:Vec<Option<a2_battle::WorkProfileId>>, pub fishing_bouts:Vec<Option<a2_battle::WorkProfileId>>,
    /// For each game of the world pack, the stalking bout it is taken in.
    pub game_bouts:Vec<Option<a2_battle::WorkProfileId>>,
    pub monsters:Vec<Option<SpeciesId>>,
    pub equipment:Vec<Option<EquipmentId>>,
    pub consumables:Vec<Option<ItemRef>>,
    /// For each world monster, the techniques of its battle species that can be read in
    /// time by someone who knows them: what "knowing how it fights" is knowledge of.
    pub techniques:Vec<Vec<AbilityId>>,
    /// The world fact that says a person knows how a kind of monster fights, if the world pack has it.
    pub technique_fact:Option<FactKindId>,
    /// For each world item kind, the made part it is in a fight, if it is one.
    pub prosthetics:Vec<Option<ProstheticId>>,
    /// For each world boss, which of the battle pack's boss mappings it fights as.
    pub bosses:Vec<Option<u16>>,
    pub boss_patterns:Vec<Vec<(PatternId,a2_battle::TagId)>>,
    pub boss_drops:Vec<Vec<(a2_battle::TagId,ItemKindId)>>,
    /// For each world condition, the status a person holding it walks into a fight with, if it has one.
    pub conditions:Vec<Option<StatusId>>,
    /// The battle attribute of the same name as each fight attribute a person's stats can move.
    pub fight_attributes:[Option<AttributeId>;FightAttribute::ALL.len()],
    /// For each battle weapon family, the world's weapon type of the same name, if there is one.
    pub family_types:Vec<Option<WeaponTypeId>>,
    /// For each world trait that is a knack, the build node it names.
    pub knacks:Vec<Option<SpecNodeId>>,
    /// For each fighting style of the world pack, in its order, the doctrine its people fight by.
    pub styles:Vec<Option<DoctrineId>>,
    /// For each world monster, and for each world boss, the fears that meeting it sets
    /// off: every fear one of whose creature tags its species carries, ascending.
    pub monster_fears:Vec<Vec<TraitId>>,
    pub boss_fears:Vec<Vec<TraitId>>,
    /// For each world monster, whether anything it does in a fight can poison.
    pub poisoners:Vec<bool>,
    /// The build node someone with first aid slotted fights with, if both packs have it.
    pub first_aid:Option<SpecNodeId>,
    /// For each world monster, and for each world boss, what a wound it makes is fouled
    /// by: one more than its place among the pack's fouls, 0 for nothing.
    pub monster_foul:Vec<u8>,
    pub boss_foul:Vec<u8>,
    /// For each kind of trap, in the order of the kinds, the part of a person's body and the wound its kind leaves there, if it leaves one.
    pub trap_wounds:Vec<Option<(u8,u8)>>,
}

impl Links {
    pub fn new(content:&Content,battle:&BattlePack)->Links {
        let species=|name:&str|battle.species.iter().position(|species|species.mirrors.as_deref()==Some(name)).map(|index|SpeciesId(u16::try_from(index).expect("species fit")));
        let equipment=|name:&str|battle.equipment.iter().position(|equipment|equipment.mirrors.as_deref()==Some(name)).map(|index|EquipmentId(u16::try_from(index).expect("equipment fits")));
        let consumable=|name:&str|battle.items.iter().position(|item|item.mirrors.as_deref()==Some(name)).map(|index|ItemRef(u16::try_from(index).expect("items fit")));
        let fears_of=|species:Option<SpeciesId>|->Vec<TraitId> {
            let Some(species)=species else {return Vec::new();};
            let carries=|tag:&String|battle.species[species.index()].tags.iter().any(|id|battle.tags[id.index()]==*tag);
            content.traits.iter().filter(|def|matches!(&def.about,a2_content::TraitAbout::Feared(feared) if feared.creatures.iter().any(carries))).map(|def|def.id).collect()
        };
        let monsters:Vec<Option<SpeciesId>>=content.monsters.iter().map(|monster|species(&monster.name)).collect();
        // A trap's wound is named as the battle rules name a part of a person and a wound.
        let person=battle.bridge.as_ref().map(|bridge|&battle.bodies[battle.species[bridge.player_species.index()].body.index()]);
        let trap_wound=|names:&Option<(String,String)>|{let (part,wound)=names.as_ref()?;Some((u8::try_from(person?.parts.iter().position(|def|def.name==*part)?).ok()?,u8::try_from(battle.wounds.iter().position(|def|def.name==*wound)?).ok()?))};
        let cooking_bouts=content.recipes.iter().map(|recipe| {
            if !matches!(content.output(recipe),Some(a2_content::making::Output::Graded(_))) {return None;}
            let cooking=content.runtime.skill(a2_content::runtime::SkillName::Cooking)==Some(recipe.craft);
            let mixing=content.runtime.skill(a2_content::runtime::SkillName::Mixing)==Some(recipe.craft);
            if !cooking&&!mixing {return None;}
            battle.work.iter().position(|def|def.kind==a2_battle::work::Kind::Cooking&&def.recipes.contains(&recipe.name)).or_else(||cooking.then(||battle.work.iter().position(|def|def.kind==a2_battle::work::Kind::Cooking&&def.default)).flatten()).map(|at|a2_battle::WorkProfileId(u16::try_from(at).expect("work profiles fit")))
        }).collect();
        let fishing_bouts=content.items.iter().map(|item|battle.work.iter().position(|def|def.fish.as_deref()==Some(item.name.as_str())).map(|at|a2_battle::WorkProfileId(u16::try_from(at).expect("work profiles fit")))).collect();
        let game_bouts=content.game.iter().map(|game|battle.work.iter().position(|def|def.kind==a2_battle::work::Kind::Stalk&&def.game.contains(&game.name)).map(|at|a2_battle::WorkProfileId(u16::try_from(at).expect("work profiles fit")))).collect();
        Links {cooking_bouts,fishing_bouts,game_bouts,treat_enraged:battle.statuses.iter().position(|status|status.name=="berserk").map(|at|StatusId(u16::try_from(at).expect("statuses fit"))),
            trap_wounds:a2_content::TrapKind::ALL.iter().map(|kind|content.trap_kind(*kind).and_then(|def|trap_wound(&def.wound))).collect(),
            monster_foul:monsters.iter().map(|species|crate::life::medicine::creature_foul(content,battle,*species)).collect(),
            boss_foul:content.bosses.iter().map(|boss|crate::life::medicine::creature_foul(content,battle,battle.bridge.as_ref().and_then(|bridge|bridge.bosses.iter().find(|mapped|mapped.mirrors==boss.name)).map(|mapped|mapped.species))).collect(),
            poisoners:crate::life::apothecary::poisoners(content,battle,&monsters),
            first_aid:content.apothecary.aid_node.as_ref().and_then(|name|battle.spec_nodes.iter().position(|spec|spec.name==*name)).map(|index|SpecNodeId(u16::try_from(index).expect("spec nodes fit"))),
            knacks:content.traits.iter().map(|def|match &def.about {a2_content::TraitAbout::Knack(node)=>battle.spec_nodes.iter().position(|spec|spec.name==*node).map(|index|SpecNodeId(u16::try_from(index).expect("spec nodes fit"))),_=>None}).collect(),
            styles:content.styles.iter().map(|style|battle.doctrines.iter().position(|doctrine|doctrine.name==style.fights_as).map(|index|DoctrineId(u16::try_from(index).expect("doctrines fit")))).collect(),
            monster_fears:content.monsters.iter().map(|monster|fears_of(species(&monster.name))).collect(),
            boss_fears:content.bosses.iter().map(|boss|fears_of(battle.bridge.as_ref().and_then(|bridge|bridge.bosses.iter().find(|mapped|mapped.mirrors==boss.name)).map(|mapped|mapped.species))).collect(),
            monsters:content.monsters.iter().map(|monster|species(&monster.name)).collect(),
            equipment:content.items.iter().map(|item|equipment(&item.name)).collect(),
            consumables:content.items.iter().map(|item|consumable(&item.name)).collect(),
            techniques:content.monsters.iter().map(|monster|species(&monster.name).map_or_else(Vec::new,|id|techniques(battle,id))).collect(),
            technique_fact:content.runtime.fact(FactName::MonsterTechnique),
            bosses:content.bosses.iter().map(|boss|battle.bridge.as_ref().and_then(|bridge|bridge.bosses.iter().position(|mapped|mapped.mirrors==boss.name)).map(|index|u16::try_from(index).expect("bosses fit"))).collect(),
            boss_patterns:content.bosses.iter().map(|boss|battle.bridge.as_ref().and_then(|bridge|bridge.bosses.iter().find(|mapped|mapped.mirrors==boss.name)).map_or_else(Vec::new,|mapping|mapping.patterns.iter().map(|(name,tag)|(content.patterns.iter().find(|pattern|pattern.name==*name).unwrap_or_else(||panic!("missing world boss pattern {name}")).id,*tag)).collect())).collect(),
            boss_drops:content.bosses.iter().map(|boss|battle.bridge.as_ref().and_then(|bridge|bridge.bosses.iter().find(|mapped|mapped.mirrors==boss.name)).map_or_else(Vec::new,|mapping|mapping.drops.iter().map(|(tag,name)|(*tag,content.items.iter().find(|item|item.name==*name).unwrap_or_else(||panic!("missing world boss drop {name}")).id)).collect())).collect(),
            prosthetics:content.items.iter().map(|item|battle.prosthetics.iter().position(|prosthetic|prosthetic.mirrors.as_deref()==Some(item.name.as_str())).map(|index|ProstheticId(u8::try_from(index).expect("prosthetics fit")))).collect(),
            conditions:content.conditions.iter().map(|condition|battle.statuses.iter().position(|status|status.mirrors.as_deref()==Some(condition.name.as_str())).map(|index|StatusId(u16::try_from(index).expect("statuses fit")))).collect(),
            fight_attributes:std::array::from_fn(|index|battle.attributes.iter().position(|name|name==FightAttribute::ALL[index].name()).map(|at|AttributeId(u8::try_from(at).expect("attributes fit")))),
            family_types:battle.families.iter().map(|family|content.weapon_types.iter().find(|kind|kind.name==family.name).map(|kind|kind.id)).collect(),
        }
    }
    pub fn monster(&self,id:MonsterId)->SpeciesId {self.monsters[id.index()].expect("every world monster has a battle counterpart")}
    /// The kind of item a smith makes for a lost `part` of a person: the first made part,
    /// in the battle pack's order, that fits it and that the world has an item for.
    pub fn prosthetic_for(&self,battle:&BattlePack,part:u8)->Option<ItemKindId> {
        let body=&battle.bodies[battle.species[battle.bridge.as_ref()?.player_species.index()].body.index()];
        let tags=&body.parts.get(usize::from(part))?.tags;
        let fits=|id:ProstheticId|battle.prosthetics[id.index()].part_tags.iter().all(|tag|tags.contains(tag));
        let (kind,_)=self.prosthetics.iter().enumerate().filter_map(|(kind,made)|made.filter(|id|fits(*id)).map(|id|(kind,id))).min_by_key(|(_,id)|*id)?;
        Some(ItemKindId(u16::try_from(kind).expect("item kinds fit")))
    }
}

/// The abilities a member of `species` can use whose telegraph says when the blow will land.
fn techniques(battle:&BattlePack,species:SpeciesId)->Vec<AbilityId> {
    let def=&battle.species[species.index()];
    let from_gear=def.equipment.iter().chain(&def.loadout).filter_map(|equipment|match &battle.equipment[equipment.index()].kind {EquipKind::Weapon(weapon)=>Some(weapon.family),EquipKind::Armor(_)=>None})
        .flat_map(|family|battle.families[family.index()].abilities.iter().copied());
    let mut out:Vec<AbilityId>=def.abilities.iter().copied().chain(from_gear).filter(|ability|battle.abilities[ability.index()].telegraph.iter().any(|cue|cue.specificity>=2)).collect();
    out.sort();out.dedup();out
}

/// How a battle fact's confidence (0..=255) and a world belief's (permille) stand for each other.
pub fn confidence_permille(confidence:u8)->i32 {i32::try_from(mul_div(i64::from(confidence),1000,255)).expect("a permille")}
pub fn confidence_byte(permille:i32)->u8 {u8::try_from(mul_div(i64::from(permille.clamp(0,1000)),255,1000)).expect("a byte")}

/// An injury a person carries between fights. `wound` is `None` for a part that is gone;
/// `mends` is `None` for what never will.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Wounding {pub condition:a2_battle::record::Condition,pub damage:i32,pub detached:bool,pub care:u64,pub part:u8,pub wound:Option<u8>,pub severity:u8,pub permanent:bool,pub treated:bool,pub since:SimTime,pub mends:Option<SimTime>,
    /// The made part worn where this one was lost.
    pub prosthetic:Option<ItemId>,
    /// How well it is dressed, 1..=5; 0 for one nobody has dressed.
    pub dressing:u8,
    /// The minute its skin will have closed over; `None` for one that never broke the
    /// skin or has closed. Until then it can go bad.
    pub open_until:Option<SimTime>,
    /// When it came to be as it now is: when it was taken, or last dressed. An open or
    /// badly dressed wound is likelier to go bad for every day since.
    pub tended:SimTime,
    /// What fouled it: one more than its place among the pack's fouls, 0 for nothing.
    pub foul:u8,
    /// It has gone bad, and is the wound the person's infection is in.
    pub infected:bool}

impl Wounding {
    /// Worth a line in a life: it never mends, or it takes setting and weeks.
    pub fn lasting(&self,pack:&BattlePack)->bool {self.permanent||self.wound.is_some_and(|wound|pack.wounds[usize::from(wound)].needs_treatment)}
    /// The form the chronicle keeps it in: part in the low byte, wound above it, zero for a part lost.
    pub fn chronicle_value(&self)->i32 {i32::from(self.part)|(self.wound.map_or(0,|wound|i32::from(wound)+1)<<8)}
    /// The injury as a fight at `now` sees it. A wound keeps the treatment it has had. A lost
    /// part whose stump has closed over enters bound, dressed or not: it no longer bleeds,
    /// and what remains of it is what it does to the body.
    fn injury(&self,prosthetic:Option<ProstheticId>,now:SimTime)->Injury {
        let closed_stump=self.wound.is_none()&&self.condition==a2_battle::record::Condition::Gone&&!self.open(now);
        Injury {condition:self.condition,damage:self.damage,detached:self.detached,care:self.care,part:PartId(self.part),wound:self.wound.map(WoundId),severity:self.severity,permanent:self.permanent,treated:self.treated||closed_stump,prosthetic}
    }
    /// A wound that will not mend rightly until someone sets or dresses it.
    pub fn untended(&self,pack:&BattlePack)->bool {!(self.condition==a2_battle::record::Condition::Gone&&self.wound.is_some())&&!self.treated&&!self.permanent&&self.wound.is_some_and(|wound|pack.wounds[usize::from(wound)].needs_treatment)}
    /// A part that is gone with nothing worn in its place.
    pub fn bare_loss(&self)->bool {self.wound.is_none()&&self.condition==a2_battle::record::Condition::Gone&&self.prosthetic.is_none()}
    /// Its skin is broken and has not closed over.
    pub fn open(&self,now:SimTime)->bool {!(self.condition==a2_battle::record::Condition::Gone&&self.wound.is_some())&&self.prosthetic.is_none()&&self.open_until.is_some_and(|until|until>now)}
    /// A wound as a fight leaves it, before anyone has seen to it.
    pub fn fresh(part:u8,wound:Option<u8>,severity:u8,permanent:bool,treated:bool,since:SimTime,mends:Option<SimTime>)->Wounding {
        Wounding {condition:if wound.is_none()&&permanent {a2_battle::record::Condition::Gone} else {a2_battle::record::Condition::Sound},damage:0,detached:false,care:0,part,wound,severity,permanent,treated,since,mends,prosthetic:None,dressing:0,open_until:None,tended:since,foul:0,infected:false}
    }
}

/// What a chronicle value written by [`Wounding::chronicle_value`] names: the part, and the wound unless the part was lost.
pub fn injury_of_value(value:i32)->(u8,Option<u8>) {
    let wound=value>>8;
    (u8::try_from(value&0xff).expect("masked to a byte"),if wound==0 {None}else{Some(u8::try_from(wound-1).expect("wound index fits"))})
}

/// The injury a chronicle value names, in plain words: "a broken bone in the left arm",
/// "the loss of the right hand". Parts are named as a person's are, since only people
/// carry injuries between fights.
pub fn injury_words(pack:&BattlePack,value:i32)->String {
    let (part,wound)=injury_of_value(value);
    let Some(bridge)=&pack.bridge else {return "an injury".into();};
    let plan=pack.species[bridge.player_species.index()].body;
    let part=pack.bodies[plan.index()].parts.get(usize::from(part)).map_or_else(||"body".to_owned(),|def|def.name.replace('-'," "));
    match wound.filter(|wound|usize::from(*wound)<pack.wounds.len()) {
        Some(wound)=>{
            let name=pack.wounds[usize::from(wound)].name.replace('-'," ");
            // "nerve damage" and "cracked ribs" are said as they are; anything else takes its article.
            let article=if name.ends_with("damage")||name.ends_with('s') {""} else if name.starts_with(['a','e','i','o','u']) {"an "} else {"a "};
            format!("{article}{name} in the {part}")
        }
        None=>format!("the loss of the {part}"),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum FightResult {Won,Fled,Defeated,Stalemate}

/// A fight worth keeping. The setup, choices and digest replay the battle itself; the reward
/// receipt preserves what the world awarded afterward, which replay cannot recover because
/// XP multipliers and loot ownership belong to world state.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FightRecord {
    pub id:FightId,pub time:SimTime,pub episode:EpisodeId,pub encounter_index:u16,
    pub location:LocationId,pub raid:Option<RaidId>,
    /// The expedition it was fought on: none for a fight between two people in a safe place.
    pub expedition:Option<ExpeditionId>,pub monster:MonsterId,pub count:u16,
    /// The boss this was an attempt on. `monster` is then its sentinel and `count` the boss alone,
    /// though guards it kept from earlier attempts enter the fight beside it.
    pub boss:Option<BossId>,
    /// World players in actor order, including both sides of a player fight.
    pub players:Vec<PlayerId>,
    pub setup:Setup,
    pub result:FightResult,
    /// Chronicle events the fight produced, ascending.
    pub events:Vec<EventId>,
    pub significance:u32,
    pub digest:[u8;32],
    /// The choices made in it by whoever chose for themself, in the order they were made.
    /// Everyone else fought by habit, which needs no record.
    pub choices:Vec<(ActorId,a2_battle::ActionIntent)>,
    /// XP and loot actually awarded after the fight, ordered by recipient.
    pub rewards:Vec<FightReward>,
}

/// Rewards received by one of the fight's players.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FightReward {
    pub player:PlayerId,
    pub xp:u32,
    pub col:u32,
    pub loot:Vec<FightLoot>,
}

/// A stack award records its kind and amount; a unique award keeps its item identity.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum FightLoot {
    Stack {kind:ItemKindId,quantity:u16},
    Unique {item:ItemId},
}

/// Who decides in a fight: habit for whoever leaves it to habit, and for those who choose
/// for themselves the choices they have made so far, in order. Asked for a choice that has
/// not been made yet, it keeps the question and lets habit answer so the fight can run to
/// an end; the caller sees `waiting` and throws that end away. Past this point the two
/// kinds of combatant are the same to the engine.
pub struct Chosen<'p> {
    habit:a2_battle::Doctrine<'p>,
    /// Per choosing combatant, the choices still to be played, first next.
    queued:Vec<(ActorId,std::collections::VecDeque<a2_battle::ActionIntent>)>,
    pub waiting:Option<(ActorId,a2_battle::CombatView)>,
}

impl<'p> Chosen<'p> {
    pub fn new(pack:&'p BattlePack,choosers:&[ActorId],made:impl IntoIterator<Item=(ActorId,a2_battle::ActionIntent)>)->Chosen<'p> {
        let mut queued:Vec<_>=choosers.iter().map(|&actor|(actor,std::collections::VecDeque::new())).collect();
        for (actor,intent) in made {queued.iter_mut().find(|(known,_)|*known==actor).expect("a choice belongs to someone who chooses").1.push_back(intent);}
        Chosen {habit:a2_battle::Doctrine::new(pack),queued,waiting:None}
    }
}

impl a2_battle::Deciders for Chosen<'_> {
    fn decider(&mut self,_actor:ActorId)->&mut dyn a2_battle::Decider {self}
}

impl a2_battle::Decider for Chosen<'_> {
    fn choose(&mut self,view:&a2_battle::CombatView)->a2_battle::ActionIntent {
        let Some((_,queue))=self.queued.iter_mut().find(|(actor,_)|*actor==view.me.id) else {return self.habit.choose(view);};
        if let Some(intent)=queue.pop_front() {return intent;}
        if self.waiting.is_none() {self.waiting=Some((view.me.id,view.clone()));}
        self.habit.choose(view)
    }
}

impl FightRecord {
    /// The fight again, from what went into it and the choices made in it.
    pub fn resolve(&self,pack:&BattlePack,recorder:a2_battle::Recorder)->a2_battle::Outcome {
        if self.choices.is_empty() {return crate::allocation::phase(crate::allocation::Phase::Fight, || a2_battle::resolve(pack,&self.setup,&mut a2_battle::Doctrine::new(pack),recorder));}
        let mut choosers:Vec<ActorId>=self.choices.iter().map(|(actor,_)|*actor).collect();choosers.sort();choosers.dedup();
        let mut deciders=Chosen::new(pack,&choosers,self.choices.iter().cloned());
        let outcome=crate::allocation::phase(crate::allocation::Phase::Fight, || a2_battle::resolve(pack,&self.setup,&mut deciders,recorder));
        assert!(deciders.waiting.is_none(),"a kept fight holds every choice that was made in it");
        outcome
    }
    pub fn actor(&self,player:PlayerId)->Option<ActorId> {self.players.iter().position(|id|*id==player).map(|index|ActorId(u16::try_from(index).expect("party fits")))}
    pub fn player(&self,actor:ActorId)->Option<PlayerId> {self.players.get(usize::from(actor.0)).copied()}
}

/// How one person's body came out of a fight, in the world's units.
pub(crate) struct Aftermath {pub hp:u32,pub harm:u32,pub fresh:Vec<Wounding>,
    /// Parts whose made replacement did not come back out of the fight.
    pub unmade:Vec<u8>}

/// Counts every world fight, including those whose full record is not retained.
#[derive(Clone,PartialEq,Eq,Debug,Default,serde::Serialize,serde::Deserialize)]
pub struct TempoMetrics {
    pub openings:u32, pub ambushes:u32, pub blunders:u32, pub declined:u32,
    pub ambush_deaths:u32, pub meeting_deaths:u32,
    pub unchosen_fights:u32, pub unchosen_deaths:u32,
    pub first_blood_wins:u32, pub first_blood_fights:u32,
    pub first_heartened_wins:u32, pub first_heartened_fights:u32,
    pub no_turn:u32, pub one_turn:u32, pub several_turns:u32,
}

impl World {
    pub(crate) fn bridge(&self)->&BridgeDef {self.battle.bridge.as_ref().expect("a world's battle pack declares a bridge")}

    /// One person as a combatant: who they are now, what they carry, and what earlier
    /// fights left on them.
    pub fn combatant(&self,id:PlayerId,actor:ActorId,leader:bool,foes:&[MonsterId])->CombatantSetup {
        let (pack,bridge,player)=(&self.battle,self.bridge(),&self.players[id.index()]);
        let species=&pack.species[bridge.player_species.index()];
        let level=i32::from(player.body.level);
        let mut attributes:Vec<_>=bridge.attributes.iter().map(|&(attribute,base,per_level)|(attribute,base+pm(level-1,per_level))).collect();
        if let Some((attribute,points))=bridge.searching&&self.has_skill(id,a2_content::runtime::SkillName::Searching) {
            let keener=pm(i32::from(self.skill(id,a2_content::runtime::SkillName::Searching)),points);
            match attributes.iter_mut().find(|(known,_)|*known==attribute) {Some(entry)=>entry.1+=keener,None=>attributes.push((attribute,species.attributes[attribute.index()]+keener))}
        }
        // What the person is carrying moves their attributes by a point or two. Nothing is
        // written for an attribute nothing moves, so a person carrying nothing enters as ever.
        for &moved in FightAttribute::ALL {
            let points=self.stat(id,Stat::Fight(moved),0);
            if points==0 {continue;}
            let attribute=self.links.fight_attributes[moved as usize].unwrap_or_else(||panic!("the battle pack has no attribute named {}",moved.name()));
            match attributes.iter_mut().find(|(known,_)|*known==attribute) {Some(entry)=>entry.1+=points,None=>attributes.push((attribute,species.attributes.get(attribute.index()).copied().unwrap_or(0)+points))}
        }
        // The authored baseline scales the person's complete attributes, including
        // ordinary gifts and current conditions. Experience retains its own progression.
        let multiplier=i32::from(self.content.cast_combat_multiplier(id).get());
        if multiplier!=1 {
            for &moved in FightAttribute::ALL {
                let attribute=self.links.fight_attributes[moved as usize].unwrap_or_else(||panic!("the battle pack has no attribute named {}",moved.name()));
                match attributes.iter_mut().find(|(known,_)|*known==attribute) {
                    Some(entry)=>entry.1=entry.1.checked_mul(multiplier).expect("combat attribute fits"),
                    None=>attributes.push((attribute,species.attributes[attribute.index()].checked_mul(multiplier).expect("combat attribute fits"))),
                }
            }
        }
        let mut equipment=Vec::new();let mut proficiency=player.fighting.build.proficiency.clone();
        if let Some(item)=player.weapon&&let Some(kind)=self.links.equipment[self.items[item.index()].kind.index()] {
            let (instance,def)=(&self.items[item.index()],&pack.equipment[kind.index()]);let world_kind=&self.content.items[instance.kind.index()];
            // A made weapon enters at its grade: a plain one as its kind is, and each grade above or below that is worth what the pack says.
            let quality=if world_kind.attack==0 {1000}else{mul_div(i64::from(world_kind.attack)+i64::from(world_kind.per_plus)*i64::from(instance.plus),1000,i64::from(world_kind.attack))};
            let quality=i32::try_from(mul_div(quality,self.grade_quality(instance.grade),1000)).expect("quality fits");
            equipment.push(Equipped {visor_open:false,part:None,slot:def.slot,equipment:kind,integrity:integrity_of(def.integrity,instance.durability,world_kind.durability),quality,provenance:item.0+1});
        }
        // The world's combat skill is skill with whatever is in hand, on top of what that kind of weapon has taught by use.
        if let Some((family,known))=self.hand_proficiency(id) {
            match proficiency.iter_mut().find(|(held,_)|*held==family) {Some(entry)=>entry.1=known,None=>proficiency.push((family,known))}
        }
        for &item in player.armor.iter() {
            let kind=self.links.equipment[self.items[item.index()].kind.index()].expect("equipped armor has a battle counterpart");
            let (instance,def)=(&self.items[item.index()],&pack.equipment[kind.index()]);
            equipment.push(Equipped {visor_open:false,part:None,slot:def.slot,equipment:kind,integrity:integrity_of(def.integrity,instance.durability,self.content.items[instance.kind.index()].durability),quality:i32::try_from(self.grade_quality(instance.grade)).expect("quality fits"),provenance:item.0+1});
        }
        // The briefing: what this person believes about how each kind they are about to meet
        // fights, as sure as they are of it and from wherever they have it.
        let mut knowledge=Vec::new();
        if let (Some(kind),Some(signature))=(self.links.technique_fact,pack.core.signature) {
            for &foe in foes {
                let Some(belief)=player.beliefs.iter().find(|belief|belief.key.kind==kind&&belief.key.a==u32::from(foe.0)&&belief.value==1) else {continue;};
                let provenance=match belief.source {Source::Observed=>Provenance::Observed,Source::Registry(_)|Source::Told(_)|Source::Book(_)=>if belief.hops<=1 {Provenance::Briefed}else{Provenance::Rumor}};
                for &ability in &self.links.techniques[foe.index()] {
                    knowledge.push(KnowledgeFact {key:signature,subject:Subject::Ability(ability),value:1,confidence:confidence_byte(i32::from(belief.confidence.get())),provenance,last_confirmed:0});
                }
            }
        }
        // Only what hangs on the belt can be reached in a fight.
        let (consumables,qualities)=self.belt_carried(id);
        let mut start_shares=vec![(pack.core.vitality,i32::try_from(mul_div(i64::from(player.body.hp),1000,i64::from(player.body.hp_max))).expect("share fits").max(1))];
        if self.content.nerve.levels.len()==5&&self.nerve_level(id)>=3&&let Some(morale)=pack.core.morale {start_shares.push((morale,i32::from(self.content.nerve.shaken_morale)));}
        if let Some(stamina)=pack.core.stamina {start_shares.push((stamina,1000-pm(i32::from(player.body.fatigue).min(1000),bridge.fatigue_stamina)));}
        CombatantSetup {order_scope:a2_battle::OrderScope::Side,orders:Vec::new(),company:player.group.map(|membership|a2_battle::CompanyId(membership.group.0)),id:actor,side:PARTY,species:bridge.player_species,body:species.body,attributes,
            build:Build {nodes:self.held_nodes(id),abilities:player.fighting.build.abilities.clone(),proficiency},equipment,consumables,qualities,
            injuries:player.fighting.injuries.iter().map(|injury|injury.injury(injury.prosthetic.and_then(|item|self.links.prosthetics[self.items[item.index()].kind.index()]),self.time)).collect(),start_shares,
            start_gauges:pack.core.stress.map(|stress|(stress,i32::from(player.nerve.stress))).into_iter().collect(),
            start_statuses:player.conditions.iter().filter_map(|held|self.links.conditions[held.kind.index()].map(|status|(status,held.grade))).collect(),
            knowledge,bonds:Vec::new(),nerve:self.battle_nerve_setup(id),doctrine:self.fighting_doctrine(id),placement:Placement::default(),leader,
            retreat_below:self.retreat_share(id),potion_below:i32::from(player.policy.potion_below.get())}
    }

    /// The share of vitality at which this person breaks off a fight: their own policy, and
    /// sooner when what earlier fights left on their nerves has not eased.
    pub(crate) fn retreat_share(&self,id:PlayerId)->i32 {
        let (bridge,player)=(self.bridge(),&self.players[id.index()]);
        let chosen=pm(i32::from(player.policy.retreat_below.get()),bridge.flee_share).max(1);
        if i32::from(player.nerve.stress)>=if self.content.nerve.levels.len()==5 {i32::from(self.nerve_threshold(id,2))} else {self.stat(id,Stat::ShakenAt,bridge.stress_shaken)} {pm(chosen,bridge.shaken_retreat).clamp(1,1000)}else{chosen}
    }

    pub(crate) fn monster_combatant(&self,monster:MonsterId,actor:ActorId)->CombatantSetup {
        let pack=&self.battle;let id=self.links.monster(monster);let species=&pack.species[id.index()];
        CombatantSetup {order_scope:a2_battle::OrderScope::Side,orders:Vec::new(),company:None,id:actor,side:MONSTERS,species:id,body:species.body,attributes:Vec::new(),build:Build::default(),
            equipment:species.loadout.iter().map(|&equipment|{let def=&pack.equipment[equipment.index()];Equipped {visor_open:false,part:None,slot:def.slot,equipment,integrity:def.integrity,quality:1000,provenance:0}}).collect(),
            consumables:Vec::new(),qualities:Vec::new(),injuries:Vec::new(),start_shares:Vec::new(),start_gauges:Vec::new(),start_statuses:Vec::new(),knowledge:Vec::new(),bonds:Vec::new(),nerve:None,doctrine:species.doctrine,placement:Placement::default(),leader:false,retreat_below:0,potion_below:0}
    }

    /// The fight for one encounter: the living party in id order, then the monsters, all
    /// within reach of each other. The same episode and encounter always draw the same fight.
    pub fn encounter_setup(&self,party:&[PlayerId],monster:MonsterId,count:u16,episode:EpisodeId,index:u16)->Setup {
        let leader=party.first().and_then(|id|{let player=&self.players[id.index()];player.raid.filter(|raid|self.raids[raid.index()].active).map(|raid|self.raids[raid.index()].leader).or(player.party.filter(|group|self.parties[group.index()].active).map(|group|self.parties[group.index()].leader))});
        let mut combatants:Vec<_>=party.iter().enumerate().map(|(slot,&id)|self.combatant(id,ActorId(u16::try_from(slot).expect("party fits")),party.len()>1&&leader==Some(id),&[monster])).collect();
        let enraged=self.countryside_enrages(party,monster);
        for extra in 0..usize::from(count) {
            let mut creature=self.monster_combatant(monster,ActorId(u16::try_from(party.len()+extra).expect("encounter fits")));
            if enraged {creature.start_statuses.push((self.links.treat_enraged.expect("creature tastes require an authored enrage status"),1));}
            combatants.push(creature);
        }
        Setup { opening: None,seed:a2_base::rng::stream_key(self.seed,crate::rng::RngTag::BattleSeed as u64,u64::from(episode.0),u64::from(index)),limits:LIMITS,
            arena:Arena {zones:Vec::new(),bands:1},
            sides:vec![SideSetup {id:PARTY,objective:Objective::Kill,orders:self.monster_orders(party,monster)},SideSetup {id:MONSTERS,objective:Objective::Kill,orders:Vec::new()}],
            combatants,script:Vec::new()}
    }

    /// The bridge knows why the meeting occurred; the engine receives only its opening.
    pub(crate) fn prepare_opening(&self, setup:&mut Setup, party:&[PlayerId], boss:bool, location:a2_base::ids::LocationId) {
        use a2_battle::tempo::{Approach,Opening,Ground};
        self.prepare_guild_support(setup,party);
        self.prepare_bonds(setup,party);
        let actor=party.first().map(|id|&self.players[id.index()]);
        let approach=if boss {Approach::Arrayed} else {match actor.and_then(|p|p.activity.as_ref()).map(|a|&a.action) {
            Some(a2_protocol::Action::Hunt {..})=>Approach::Hunting,
            Some(a2_protocol::Action::Travel {..})=>Approach::Travelling,
            _=>Approach::Occupied,
        }};
        let enemy=if boss {Approach::Arrayed} else {Approach::LyingInWait};
        let initial=a2_battle::Battle::new(&self.battle,setup,a2_battle::Recorder::Off);
        let perception=self.battle.core.perception;
        let rules=&self.battle.rules;
        let watch=std::array::from_fn(|side|initial.state().actors.iter().filter(|a|usize::from(a.side)==side).map(|a|{
            let worn=if side==0 {party.get(usize::from(a.id.0)).map_or(0,|id|{let p=&self.players[id.index()];pm(i32::from(p.body.fatigue),rules.tempo_fatigue_watch)+self.battle.core.stress.map_or(0,|stress|pm(a.gauges[stress.index()].cur,rules.tempo_stress_watch))})} else {0};
            perception.map_or(0,|stat|a.stats[stat.index()])+self.battle.species[a.species.index()].watch-worn
        }).max().unwrap_or(0));
        let stealth=std::array::from_fn(|side|{
            let actors:Vec<_>=initial.state().actors.iter().filter(|a|usize::from(a.side)==side).collect();
            actors.iter().map(|a|perception.map_or(0,|stat|a.stats[stat.index()])+self.battle.species[a.species.index()].stealth).min().unwrap_or(0)-i32::try_from(actors.len().saturating_sub(1)).expect("side fits")*rules.tempo_party_noise
        });
        let warned=setup.combatants.iter().filter(|a|a.side==PARTY&&a.knowledge.iter().any(|fact|fact.confidence>=self.battle.rules.known_confidence)).map(|a|a.id).collect();
        let ground=self.content.ground(location);
        let mut terrain=Vec::new();
        for tag in ground {match tag {
            a2_content::Ground::Narrow=>terrain.push(Ground::Narrow),
            a2_content::Ground::LooseFooting=>terrain.push(Ground::Broken),
            a2_content::Ground::Dark=>terrain.push(Ground::Dim),
            a2_content::Ground::Heights|a2_content::Ground::Overlooked=>terrain.push(Ground::High(1)),
            _=>{},
        }}
        if self.weather==a2_base::Weather::Rain {terrain.push(Ground::Soft);}
        if self.weather==a2_base::Weather::Fog {terrain.push(Ground::Dim);}
        let distance=u8::try_from(if ground.contains(&a2_content::Ground::Narrow)||boss {rules.tempo_close_distance} else if ground.contains(&a2_content::Ground::Wooded) {rules.tempo_wooded_distance} else {rules.tempo_open_distance}).expect("authored opening distance fits a band");
        setup.opening=Some(Opening {escape:true,ground:terrain,approaches:[approach,enemy],watch,stealth,obscurity:0,distance,distance_shift:std::array::from_fn(|side|{let reach=setup.combatants.iter().filter(|actor|if side==0 {actor.side==PARTY} else {actor.side==MONSTERS}).flat_map(|actor|actor.equipment.iter()).filter_map(|gear|match &self.battle.equipment[gear.equipment.index()].kind {EquipKind::Weapon(weapon)=>Some(weapon.reach),_=>None}).max().unwrap_or(0);if reach>distance {1} else {-1}}),warned});
        setup.arena.bands=distance.checked_add(2).expect("the field has room for a distance choice");
        if let Some(opening)=&setup.opening {
            let mut states:Vec<_>=opening.ground.iter().map(|ground|self.battle.core.ground[ground.index()].expect("world ground has a battle state")).collect();
            states.sort_unstable();states.dedup();
            if !states.is_empty() {setup.arena.zones.push(a2_battle::ZoneDef {id:a2_battle::ZoneId(0),from:0,to:distance.saturating_add(1),features:Vec::new(),states});}
        }

    }

    /// Reads one person's carryover as hit points and new injuries. Only the change in
    /// vitality is converted, so nothing is lost to rounding by merely having fought.
    pub(crate) fn aftermath(&self,id:PlayerId,carry:&Carryover,entered:&CombatantSetup)->Aftermath {
        let (pack,bridge,body)=(&self.battle,self.bridge(),&self.players[id.index()].body);
        let change=mul_div(i64::from(carry.vitality-carry.vitality_start),i64::from(body.hp_max),i64::from(carry.vitality_max.max(1)));
        let hp=if carry.alive {u32::try_from((i64::from(body.hp)+change).clamp(1,i64::from(body.hp_max))).expect("clamped")}else{0};
        // What was carried in comes back out with everything new; take the old away one for one.
        let mut old:Vec<Injury>=entered.injuries.clone();let mut fresh=Vec::new();
        for injury in &carry.injuries {
            if let Some(at)=old.iter().position(|known|(known.part,known.wound,known.severity)==(injury.part,injury.wound,injury.severity)) {old.swap_remove(at);continue;}
            let def=injury.wound.map(|wound|&pack.wounds[wound.index()]);
            let days=def.map_or_else(||pack.wounds.iter().filter(|def|!def.permanent&&def.heal_days>0&&def.tissues.iter().all(|tag|pack.bodies[entered.body.index()].parts[injury.part.index()].tissues.contains(tag))).map(|def|i64::from(def.heal_days)).min().unwrap_or(0),|def|{let days=i64::from(def.heal_days);if def.needs_treatment&&!injury.treated {mul_div(days,i64::from(bridge.untreated_heal),1000)}else{days}});
            let mends=if injury.permanent||days==0 {None}else{Some(SimTime(self.time.0.saturating_add(u32::try_from(days).expect("heal days fit").saturating_mul(MINUTES_PER_DAY))))};
            let mut made=Wounding::fresh(injury.part.0,injury.wound.map(|wound|wound.0),injury.severity,injury.permanent,injury.treated,self.time,mends);
            made.condition=injury.condition;made.damage=injury.damage;made.detached=injury.detached;made.care=injury.care;
            fresh.push(made);
        }
        // A made part that went in and is not worn coming out was knocked off, or went with the limb above it.
        let unmade=entered.injuries.iter().filter(|injury|injury.prosthetic.is_some()&&!carry.injuries.iter().any(|after|after.part==injury.part&&after.prosthetic.is_some())).map(|injury|injury.part.0).collect();
        Aftermath {hp,harm:body.hp.saturating_sub(hp),fresh,unmade}
    }

    /// The parts of a person's body that hang below `part`.
    pub(crate) fn parts_below(&self,part:u8)->Vec<u8> {
        let body=&self.battle.bodies[self.battle.species[self.bridge().player_species.index()].body.index()];
        let mut below=vec![usize::from(part)];
        for _ in 0..body.parts.len() {for (index,def) in body.parts.iter().enumerate() {if !below.contains(&index)&&def.parent.is_some_and(|parent|below.contains(&parent.index())) {below.push(index);}}}
        below[1..].iter().map(|index|u8::try_from(*index).expect("parts fit")).collect()
    }

    pub(crate) fn retain_carried_injuries(&mut self,id:PlayerId,carry:&Carryover) {
        let mut returned=carry.injuries.clone();
        self.players[id.index()].fighting.injuries.retain_mut(|known| {
            let Some(at)=returned.iter().position(|injury|injury.part.0==known.part&&injury.wound.map(|wound|wound.0)==known.wound&&injury.severity==known.severity) else {return false;};
            let injury=returned.remove(at);known.condition=injury.condition;known.damage=injury.damage;known.detached=injury.detached;known.care=injury.care;known.treated=injury.treated;known.permanent=injury.permanent;
            if known.condition==a2_battle::record::Condition::Gone&&known.wound.is_some() {known.open_until=None;known.infected=false;}
            true
        });
    }

    pub(crate) fn wear_equipment(&mut self,id:PlayerId,location:LocationId,carry:&Carryover,entered:&CombatantSetup) {
        let player=&self.players[id.index()];
        let worn:Vec<_>=player.weapon.into_iter().chain(player.armor.iter().copied()).collect();
        for item in worn {
            let wear=self.gear_wear(item,carry,entered);
            self.items[item.index()].durability-=wear;
            if !carry.dropped.is_empty()&&entered.equipment.iter().any(|gear|gear.provenance==item.0+1)&&!carry.equipment.iter().any(|gear|gear.provenance==item.0+1) {self.transfer_item(item,crate::state::ItemOwner::Location(location));}
        }
        if let Some(item)=self.players[id.index()].weapon {self.items[item.index()].kills=self.items[item.index()].kills.checked_add(u32::from(carry.kills)).expect("weapon kills fit");}
    }

    /// Durability a carried piece lost: its share of integrity spent, in the world item's own points.
    pub(crate) fn gear_wear(&self,item:ItemId,carry:&Carryover,entered:&CombatantSetup)->u16 {
        let instance=&self.items[item.index()];let world_kind=&self.content.items[instance.kind.index()];
        let Some(kind)=self.links.equipment[instance.kind.index()] else {return 0;};
        let def=&self.battle.equipment[kind.index()];
        let Some(before)=entered.equipment.iter().find(|equipped|equipped.equipment==kind).map(|equipped|equipped.integrity) else {return 0;};
        let after=carry.integrity.iter().find(|(slot,_)|*slot==def.slot).map_or(before,|(_,integrity)|*integrity);
        let spent=i64::from((before-after).max(0));
        if spent==0||def.integrity<=0 {return 0;}
        u16::try_from(ceil_div(spent*i64::from(world_kind.durability)*i64::from(self.bridge().wear),i64::from(def.integrity)*1000)).expect("wear fits").min(instance.durability)
    }

    /// Mending and forgetting, once a day: wounds whose time has come close, and carried stress eases.
    /// Someone who mends faster or slower than most has a day's difference taken off or
    /// put on every wound that is mending.
    pub(crate) fn mend(&mut self) {
        let (now,fade)=(self.time,i64::from(self.bridge().stress_fade.max(0)));
        for raw in 0..self.players.len() {
            let id=self.players[raw].id;
            // Someone who mourns, or wants what they have come to depend on, does not settle.
            let (mending,easing)=(self.rate(id,Stat::MendingRate),if self.stress_held(id) {0} else {self.rate(id,Stat::StressFade)});
            let pack=&self.battle;
            let player=&mut self.players[raw];
            if mending!=1000&&player.is_alive() {
                let sooner=mul_div(mending-1000,i64::from(MINUTES_PER_DAY),1000);
                for injury in &mut player.fighting.injuries {
                    // A bone nobody has set knits no faster for a good constitution.
                    if injury.untended(pack) {continue;}
                    if let Some(mends)=injury.mends {injury.mends=Some(SimTime(u32::try_from((i64::from(mends.0)-sooner).clamp(i64::from(now.0),i64::from(u32::MAX))).expect("clamped")));}
                }
            }
            player.fighting.injuries.retain(|injury|injury.infected||injury.mends.is_none_or(|mends|mends>now));
            let fading=u16::try_from(mul_div(fade,easing,1000)).expect("stress fade fits");
            let ordinary=fading.saturating_sub(self.stillness_fade(id));
            self.ease_nerve_from(id,ordinary,self.cause_named("fade"));
        }
    }

    /// How whole a piece is left by a mending, permille of its full durability.
    pub(crate) fn repair_quality(&self,smith:Option<PlayerId>)->u16 {
        // A world whose battle pack declares no bridge has no fights to wear anything in: its mending is simply whole.
        let Some(bridge)=self.battle.bridge.as_ref() else {return 1000;};
        let quality=match smith {Some(smith)=>bridge.repair_base+pm(i32::from(self.skill(smith,a2_content::runtime::SkillName::Smithing)),bridge.repair_skill),None=>bridge.repair_npc};
        u16::try_from(quality.clamp(0,1000)).expect("clamped")
    }

    /// Mends a piece: back to the share of its full durability the work was good for, never
    /// below what it still had, and the piece remembers whose work it was.
    pub(crate) fn mend_item(&mut self,item:ItemId,smith:Option<PlayerId>) {
        let before=self.items[item.index()].durability;
        let quality=self.repair_quality(smith);
        let full=self.content.items[self.items[item.index()].kind.index()].durability;
        let restored=u16::try_from(mul_div(i64::from(full),i64::from(quality),1000)).expect("durability fits");
        let (now,instance)=(self.time,&mut self.items[item.index()]);
        instance.durability=instance.durability.max(restored);
        instance.mended=Some(crate::state::Mend {time:now,by:smith,quality,count:instance.mended.map_or(0,|mend|mend.count).saturating_add(1)});
        self.tuning_mended(item,smith,before);
    }

    /// What a fight taught of each kind of weapon used in it, at the pace this person learns that kind.
    pub(crate) fn practise_families(&mut self,id:PlayerId,used:&[(a2_battle::ids::FamilyId,i32)]) {
        let use_gain=self.bridge().use_gain;
        for &(family,uses) in used {
            let pace=self.links.family_types[family.index()].map_or(1000,|kind|self.rate(id,Stat::FamilyGain(kind)));
            let pace=a2_base::fixed::mul_div(pace,1000+i64::from(self.guild_work_effect(id,a2_protocol::GuildWork::Yard).max(0)),1000);
            let proficiency=&mut self.players[id.index()].fighting.build.proficiency;
            let at=match proficiency.iter().position(|(known,_)|*known==family) {Some(at)=>at,None=>{proficiency.push((family,0));proficiency.len()-1}};
            let known=&mut proficiency[at].1;
            let taught=i32::try_from(mul_div(i64::from(pm(uses.saturating_mul(use_gain),1000-*known)),pace,1000)).expect("a share of a proficiency fits");
            *known=(*known+taught).min(1000);
        }
    }

    /// A practice bout between two people, fought to the first clean blow: each goes in
    /// whole, breaks off the moment they are hurt at all, and is not followed. Nothing the
    /// bout does to a body, a nerve or a blade leaves the ring; what it leaves is practice
    /// with the weapon in hand. A world with no fight rules has no bouts. A bout is fought
    /// by habit whoever is in it, since nobody's turn is waiting on it.
    pub(crate) fn bout(&mut self,pair:[PlayerId;2],location:LocationId,commitment:CommitmentId)->Option<crate::life::leisure::Bout> {
        self.battle.bridge.as_ref()?;
        // In id order, as every fight lists its people.
        let mut pair=pair;pair.sort();
        let vitality=self.battle.core.vitality;
        let combatants:Vec<_>=pair.iter().enumerate().map(|(slot,&id)|{
            let mut entered=self.combatant(id,ActorId(u16::try_from(slot).expect("two fit")),false,&[]);
            entered.side=[PARTY,MONSTERS][slot];entered.retreat_below=1000;entered.consumables.clear();
            for share in &mut entered.start_shares {if share.0==vitality {share.1=1000;}}
            entered
        }).collect();
        // Keyed by the agreement, apart from every episode's fights.
        let setup=Setup { opening: None,seed:a2_base::rng::stream_key(self.seed,crate::rng::RngTag::BattleSeed as u64,(1u64<<32)|u64::from(commitment.0),0),limits:LIMITS,arena:Arena {zones:Vec::new(),bands:1},
            sides:vec![SideSetup {id:PARTY,objective:Objective::Rout,orders:Vec::new()},SideSetup {id:MONSTERS,objective:Objective::Rout,orders:Vec::new()}],combatants,script:Vec::new()};
        let outcome=crate::allocation::phase(crate::allocation::Phase::Fight, || a2_battle::resolve(&self.battle,&setup,&mut a2_battle::Doctrine::new(&self.battle),a2_battle::Recorder::Off));
        self.consume_fight_inspiration(&pair,&setup);
        for (slot,&id) in pair.iter().enumerate() {self.practise_families(id,&outcome.carryover[slot].proficiency);}
        let winner=outcome.results.iter().find(|(_,result)|*result==a2_battle::SideResult::Won).map(|(side,_)|pair[usize::from(side.0)]);
        let id=FightId(self.fight_count);self.fight_count=self.fight_count.checked_add(1).expect("fight count fits");
        // A record is the fight as it was fought. One in which the rules saw somebody killed is not what happened here, and is not kept.
        let kept=outcome.carryover.iter().all(|carry|carry.alive);
        if kept {
            let episode=EpisodeId(self.next_episode);self.next_episode=self.next_episode.checked_add(1).expect("episodes fit");
            // The result is the first of the two's: they landed the blow, or broke off, or neither did.
            let result=match winner {Some(winner) if winner==pair[0]=>FightResult::Won,Some(_)=>FightResult::Fled,None=>FightResult::Stalemate};
            if self.tuning_trace.is_some() {self.tuning_duel(id,Some(episode),&pair,location,&outcome,winner);}
            self.retain_fight(FightRecord {id,time:self.time,episode,encounter_index:0,location,raid:None,expedition:None,monster:MonsterId(0),count:0,boss:None,players:pair.to_vec(),setup,result,rewards:Vec::new(),events:Vec::new(),significance:self.bridge().retain.social.max(1),digest:outcome.state_digest,choices:Vec::new()});
        }
        if !kept&&self.tuning_trace.is_some() {self.tuning_duel(id,None,&pair,location,&outcome,winner);}
        Some(crate::life::leisure::Bout {winner,fight:(kept&&self.fights.iter().any(|fight|fight.id==id)).then_some(id)})
    }

    fn tuning_duel(&mut self,fight:FightId,episode:Option<EpisodeId>,pair:&[PlayerId;2],location:LocationId,outcome:&a2_battle::Outcome,winner:Option<PlayerId>) {crate::tuning_trace::observer(|| {
        for (slot,&player) in pair.iter().enumerate() {
            let actor_outcome=match outcome.carryover[slot].status {a2_battle::LifeState::Active=>crate::tuning_trace::EncounterOutcome::Active,a2_battle::LifeState::Downed=>crate::tuning_trace::EncounterOutcome::Downed,a2_battle::LifeState::Fled=>crate::tuning_trace::EncounterOutcome::Fled,a2_battle::LifeState::Dead=>crate::tuning_trace::EncounterOutcome::Dead,a2_battle::LifeState::Surrendered=>crate::tuning_trace::EncounterOutcome::Surrendered};
            let result=match winner {Some(winner) if winner==player=>FightResult::Won,Some(_)=>FightResult::Fled,None=>FightResult::Stalemate};
            self.tuning_event(crate::tuning_trace::TuningEvent::Encounter {fight,episode,index:0,time:self.time,player,starting_level:self.players[player.index()].body.level,effective_danger:None,monster:None,count:0,location,boss:None,party_size:2,nonlethal:true,result,actor_outcome,xp:0,col:0,new_wounds:Vec::new(),combat_ticks:outcome.duration});
        }
    });}

    pub fn fight_for_event(&self,event:EventId)->Option<&FightRecord> {self.fights.iter().find(|fight|fight.events.binary_search(&event).is_ok())}

    /// Keeps a fight if it matters, and makes room by dropping what matters least (the oldest first).
    /// Every attempt on a boss, floor boss or field boss, won or lost or run from, is kept for good and
    /// counts against nothing: a boss's sheet links all the battles fought against it, and there are
    /// few of them. The bound is on the ordinary fights.
    pub(crate) fn retain_fight(&mut self,record:FightRecord) {
        if record.significance==0 {return;}
        self.fights.push(record);
        if self.ordinary_fights()>usize::from(self.bridge().retained_fights) {
            let least=self.fights.iter().enumerate().filter(|(_,fight)|fight.boss.is_none()).min_by_key(|(_,fight)|(fight.significance,fight.id)).map(|(index,_)|index).expect("ordinary fights are kept");
            self.fights.remove(least);
        }
    }
    /// How many kept fights are not attempts on a boss, which are the ones the bound is on.
    fn ordinary_fights(&self)->usize {self.fights.iter().filter(|fight|fight.boss.is_none()).count()}

    pub(crate) fn validate_fights(&self)->Result<(),String> {
        if self.ordinary_fights()>usize::from(self.battle.bridge.as_ref().map_or(0,|bridge|bridge.retained_fights)) {return Err("more ordinary fights are kept than the bound allows".into());}
        if self.fights.windows(2).any(|pair|pair[0].id>=pair[1].id) {return Err("kept fights are out of order".into());}
        for fight in &self.fights {
            // A fight between people has no creatures: `count` is 0 and `monster` says nothing.
            let bout=fight.count==0;
            // A boss is met with whatever guards earlier attempts left standing beside it, and
            // its record counts the boss alone; any other fight enters exactly its creatures.
            let creatures=fight.setup.combatants.len().checked_sub(fight.players.len());
            let entered=match fight.boss {Some(_)=>creatures.is_some_and(|creatures|creatures>=usize::from(fight.count)),None=>creatures==Some(usize::from(fight.count))};
            if fight.id.0>=self.fight_count||fight.time>self.time||fight.location.index()>=self.locations.len()||!bout&&fight.monster.index()>=self.content.monsters.len()||bout&&(fight.players.len()!=2||fight.boss.is_some())||fight.significance==0
                ||fight.raid.is_some_and(|raid|raid.index()>=self.raids.len())||fight.players.is_empty()||fight.players.windows(2).any(|pair|pair[0]>=pair[1])
                ||fight.players.iter().any(|player|player.index()>=self.players.len())||!entered
                ||fight.events.windows(2).any(|pair|pair[0]>=pair[1])||fight.rewards.windows(2).any(|pair|pair[0].player>=pair[1].player) {
                return Err("kept fight identity or ordering violated".into());
            }
            for reward in &fight.rewards {
                if !fight.players.contains(&reward.player)||reward.loot.iter().any(|loot|match loot {
                    FightLoot::Stack {kind,quantity}=>*quantity==0||kind.index()>=self.content.items.len(),
                    FightLoot::Unique {item}=>item.index()>=self.items.len(),
                }) {return Err("kept fight reward receipt violated".into());}
            }
            for &id in &fight.events {
                if !self.chronicle.get(id.index()).is_some_and(|event|event.id==id&&event.time==fight.time&&event.location==fight.location&&event.actors.iter().any(|actor|fight.players.contains(actor))) {return Err("kept fight event link violated".into());}
            }
            fight.setup.validate(&self.battle).map_err(|error|format!("kept fight setup: {error}"))?;
            // The record is the fight: resolving it again must end in the state it ended in.
            let outcome=fight.resolve(&self.battle,a2_battle::Recorder::Off);
            if outcome.state_digest!=fight.digest {return Err("kept fight does not resolve to its recorded end".into());}
            let dead=outcome.carryover.iter().take(fight.players.len()).filter(|carry|carry.status==LifeState::Dead).count();
            let recorded=fight.events.iter().filter(|id|self.content.runtime.chronicle_name(self.chronicle[id.index()].kind)==Some(ChronicleName::Death)).count();
            if dead!=recorded {return Err("kept fight death receipts violated".into());}
        }
        Ok(())
    }
}

/// A piece's integrity for the durability left on the world item it stands for.
fn integrity_of(whole:i32,durability:u16,durability_max:u16)->i32 {
    if durability_max==0 {return whole;}
    i32::try_from(ceil_div(i64::from(whole)*i64::from(durability),i64::from(durability_max))).expect("integrity fits")
}


#[cfg(test)]
mod chosen_tests {
    use super::*;
    use a2_battle::{ActionIntent, CombatView, Decider, Deciders, TargetSpec};

    fn intent(ability:u16)->ActionIntent {
        ActionIntent {ability:AbilityId(ability),targets:TargetSpec::SelfOnly,aim:None,stance:None}
    }

    fn view(actor:u16,now:u32)->CombatView {
        let mut view=CombatView::default();
        view.me.id=ActorId(actor);view.now=now;
        view.legal=vec![a2_battle::perception::LegalIntent {ability:AbilityId(0),target:None}];
        view
    }

    #[test]
    fn direct_choice_uses_the_nonzero_actor_in_the_view() {
        let mut pack=BattlePack::default();
        pack.abilities=vec![a2_battle::pack::AbilityDef {target:a2_battle::pack::TargetKind::Own,..Default::default()};2];
        pack.doctrines=vec![a2_battle::pack::DoctrineDef::default()];
        let mut chosen=Chosen::new(&pack,&[ActorId(7)],[(ActorId(7),intent(1))]);
        assert_eq!(chosen.choose(&view(7,11)),intent(1));
        assert!(chosen.waiting.is_none());
    }

    #[test]
    fn choices_follow_the_view_actor_and_preserve_the_first_unanswered_request() {
        let mut pack=BattlePack::default();
        pack.abilities=vec![a2_battle::pack::AbilityDef {target:a2_battle::pack::TargetKind::Own,..Default::default()};3];
        pack.doctrines=vec![a2_battle::pack::DoctrineDef::default()];
        let first=view(7,11);let second=view(9,12);let uncontrolled=view(11,13);
        let mut chosen=Chosen::new(&pack,&[ActorId(7),ActorId(9)],[(ActorId(7),intent(1)),(ActorId(9),intent(2)),(ActorId(7),intent(2))]);

        assert_eq!(chosen.choose(&second),intent(2),"direct choice routing uses the view's actor");
        assert_eq!(chosen.decider(first.me.id).choose(&first),intent(1));
        assert_eq!(chosen.choose(&uncontrolled),intent(0),"uncontrolled actors use habit");
        assert!(chosen.waiting.is_none());
        assert_eq!(chosen.choose(&first),intent(2),"each actor's recorded choices retain their order");
        assert_eq!(chosen.choose(&second),intent(0),"an exhausted queue uses habit provisionally");
        assert_eq!(chosen.waiting,Some((second.me.id,second.clone())));
        assert_eq!(chosen.choose(&first),intent(0));
        assert_eq!(chosen.waiting,Some((second.me.id,second)),"later unanswered choices preserve the first request");
    }
}

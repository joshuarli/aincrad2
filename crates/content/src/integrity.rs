//! Structural contracts for decoded world packs, before building runtime indexes.

use crate::*;
use crate::stats::{ModifierDef, Stat};
use a2_base::ids::*;
use std::collections::BTreeSet;

fn width(name:&str,len:usize)->Result<(),String> {
    if len>usize::from(u16::MAX)+1 {return Err(format!("{name} table exceeds its u16 ID width"));}
    Ok(())
}
fn reference(name:&str,index:usize,len:usize)->Result<(),String> {
    if index>=len {return Err(format!("{name} reference {index} is outside its table of {len}"));}
    Ok(())
}
fn ascending<T:Ord>(name:&str,values:impl IntoIterator<Item=T>)->Result<(),String> {
    let mut previous=None;
    for value in values {if previous.as_ref().is_some_and(|known|known>=&value) {return Err(format!("{name} must be unique and ascending"));}previous=Some(value);}
    Ok(())
}
fn unique<T:Ord>(name:&str,values:impl IntoIterator<Item=T>)->Result<(),String> {
    let mut seen=BTreeSet::new();
    for value in values {if !seen.insert(value) {return Err(format!("duplicate {name}"));}}
    Ok(())
}
fn hours(name:&str,(from,to):(u8,u8))->Result<(),String> {
    if from>23||to>23 {return Err(format!("{name} hours must be within a day"));}Ok(())
}
fn grade(name:&str,value:u8)->Result<(),String> {
    if !(1..=5).contains(&value) {return Err(format!("{name} grade must be in 1..=5"));}Ok(())
}

impl Content {
    /// All decoded tables are checked even for partial packs and legacy retired slots.
    /// References are checked before validators that index another authored table.
    pub fn validate_integrity(&self)->Result<(),String> {
        macro_rules! dense {($($field:ident),* $(,)?)=>{$(
            width(stringify!($field),self.$field.len())?;
            for (index,def) in self.$field.iter().enumerate() {if def.id.index()!=index {return Err(format!("{} ID {} is not its table index {index}",stringify!($field),def.id.0));}}
        )*};}
        dense!(locations,edges,monsters,encounter_tables,patterns,bosses,items,vendors,quests,skills,facts,traits,drift,curves,considerations,careers,goals,methods,verbs,rel_rules,memory_kinds,chronicle_kinds,storylets,moments,conditions,habits,scales,weapon_types,backgrounds,cast,waters,game,recipes,chests,dwellings,vistas,feast_days,errands,pastimes,traps,hidden_rooms,stress_causes,nerve_entries,scenes);
        for (name,len) in [("garden soils",self.garden.soils.len()),("garden crops",self.garden.crops.len()),("garden plots",self.garden.plots.len()),("names",self.names.len()),("comfort foods",self.comfort_foods.len()),("band names",self.bands.names.len()),("dishes",self.dishes.len()),("remedies",self.remedies.len()),("quests and errands",self.quests.len()+self.errands.len())] {width(name,len)?;}
        macro_rules! fk {($id:expr,$table:ident)=>{reference(stringify!($table),($id).index(),self.$table.len())?};}
        macro_rules! opt {($id:expr,$table:ident)=>{if let Some(id)=$id {fk!(id,$table);}};}
        macro_rules! ids {($values:expr,$table:ident)=>{for &id in $values {fk!(id,$table);}};}
        ascending("retired IDs",self.retired.iter().copied())?;
        for id in &self.retired {match *id {
            RetiredId::Location(id)=>fk!(id,locations),RetiredId::Edge(id)=>fk!(id,edges),RetiredId::Monster(id)=>fk!(id,monsters),RetiredId::EncounterTable(id)=>fk!(id,encounter_tables),RetiredId::Pattern(id)=>fk!(id,patterns),RetiredId::Boss(id)=>fk!(id,bosses),RetiredId::Item(id)=>fk!(id,items),RetiredId::Vendor(id)=>fk!(id,vendors),RetiredId::Quest(id)=>fk!(id,quests),RetiredId::Skill(id)=>fk!(id,skills),RetiredId::Fact(id)=>fk!(id,facts),RetiredId::Trait(id)=>fk!(id,traits),RetiredId::Drift(id)=>fk!(id,drift),RetiredId::Curve(id)=>fk!(id,curves),RetiredId::Consideration(id)=>fk!(id,considerations),RetiredId::Career(id)=>fk!(id,careers),RetiredId::Goal(id)=>fk!(id,goals),RetiredId::Method(id)=>fk!(id,methods),RetiredId::Verb(id)=>fk!(id,verbs),RetiredId::RelRule(id)=>fk!(id,rel_rules),RetiredId::Memory(id)=>fk!(id,memory_kinds),RetiredId::Chronicle(id)=>fk!(id,chronicle_kinds),RetiredId::Storylet(id)=>fk!(id,storylets),RetiredId::Name(id)=>fk!(id,names),RetiredId::Condition(id)=>fk!(id,conditions),RetiredId::Habit(id)=>fk!(id,habits),RetiredId::Scale(id)=>fk!(id,scales),RetiredId::Background(id)=>fk!(id,backgrounds),RetiredId::WeaponType(id)=>fk!(id,weapon_types),
        }}
        let population=&self.population;
        // Zero population permits the empty kernel pack's unused zero identifiers.
        if population.count>0 {fk!(population.start,locations);fk!(population.weapon,items);fk!(population.combat_skill,skills);}
        for &(item,quantity) in &population.kit {fk!(item,items);if quantity==0 {return Err("population kit quantity must be positive".into());}}
        for &(trait_kind,min,mode,max) in &population.trait_ranges {fk!(trait_kind,traits);if min>mode||mode>max||max>1000 {return Err("population trait ranges require min <= mode <= max <= 1000".into());}}
        for &(id,_) in &population.backgrounds {fk!(id,backgrounds);}
        for &(id,_) in &population.weapon_types {fk!(id,weapon_types);}
        for &(kind,item) in &population.starting_weapons {fk!(kind,weapon_types);fk!(item,items);if self.items[item.index()].weapon_type!=Some(kind) {return Err("starting weapon must have its assigned weapon type".into());}}
        for location in &self.locations {
            opt!(location.encounter_table,encounter_tables);
            if location.level_min>location.level_max {return Err("location level range is reversed".into());}
            if location.tavern_sessions.len()>256 {return Err("tavern sessions exceed their u8 slot width".into());}
            for &(from,to) in &location.tavern_sessions {if from>=to||to>1440 {return Err("tavern sessions must be positive intervals within a day".into());}}
        }
        for edge in &self.edges {fk!(edge.from,locations);fk!(edge.to,locations);match edge.opens {Opens::Fallen(id)=>fk!(id,bosses),Opens::Reached(number)=>self.integrity_floor(number)?,Opens::Always=>{}}if edge.encounter_rate>1000 {return Err("edge encounter rate exceeds 1000".into());}}
        for monster in &self.monsters {if monster.level==0||monster.col_min>monster.col_max {return Err("monster level must be positive and col range ordered".into());}for drop in &monster.drops {fk!(drop.item,items);if drop.quantity==0 {return Err("drop quantity must be positive".into());}}}
        for table in &self.encounter_tables {if table.groups.iter().try_fold(0u32,|sum,group|sum.checked_add(u32::from(group.weight))).is_none() {return Err("encounter weights exceed u32".into());}if table.groups.is_empty() {return Err("encounter table needs groups".into());}for group in &table.groups {fk!(group.monster,monsters);if group.count==0||group.weight==0 {return Err("encounter group count and weight must be positive".into());}}}
        for boss in &self.bosses {
            fk!(boss.location,locations);fk!(boss.sentinel,monsters);fk!(boss.reward,items);
            if boss.phases.is_empty()||boss.phases.len()>usize::from(u16::MAX)||boss.phases.iter().any(|phase|phase.hp==0)||boss.phases.windows(2).any(|pair|pair[0].below_hp<=pair[1].below_hp) {return Err("boss phases require descending thresholds, positive HP and a u16 phase count".into());}
            for phase in &boss.phases {fk!(phase.pattern,patterns);}
        }
        ascending("floor numbers",self.floors.iter().map(|floor|floor.number))?;
        for floor in &self.floors {if floor.number==0 {return Err("floor number must be positive".into());}ids!(&floor.locations,locations);ids!(&floor.monsters,monsters);opt!(floor.boss,bosses);ids!(&floor.items,items);ids!(&floor.vendors,vendors);ids!(&floor.quests,quests);unique("floor location",floor.locations.iter())?;}
        for item in &self.items {opt!(item.weapon_type,weapon_types);if item.weapon_type.is_some()&&item.kind!=ItemKind::Weapon {return Err("only weapons have a weapon type".into());}}
        for vendor in &self.vendors {fk!(vendor.location,locations);for stock in &vendor.stock {fk!(stock.item,items);}unique("vendor stock item",vendor.stock.iter().map(|line|line.item))?;}
        for quest in &self.quests {fk!(quest.location,locations);fk!(quest.needs,items);fk!(quest.reward,items);if quest.quantity==0 {return Err("quest quantity must be positive".into());}for fact in &quest.teaches {self.integrity_fact(fact)?;}}
        for briefing in &self.public_briefings {fk!(briefing.location,locations);for fact in &briefing.teaches {self.integrity_fact(fact)?;}}
        for fact in &self.facts {if fact.args.len()>2||fact.floor>1000||fact.cap==0||fact.cap>256 {return Err("facts accept at most two arguments, a permille floor and a cap in 1..=256".into());}}
        for trait_kind in &self.traits {opt!(trait_kind.opposite,traits);self.integrity_modifiers(&trait_kind.modifiers)?;match trait_kind.about {TraitAbout::Weapon(id)=>fk!(id,weapon_types),TraitAbout::Skill(id)=>fk!(id,skills),_=>{}}}
        for drift in &self.drift {for &(id,_) in &drift.changes {fk!(id,traits);}}
        for consideration in &self.considerations {fk!(consideration.curve,curves);match consideration.argument {Some(ConsiderationArgument::Trait(id))=>fk!(id,traits),Some(ConsiderationArgument::Skill(id))=>fk!(id,skills),Some(ConsiderationArgument::Location(id))=>fk!(id,locations),Some(ConsiderationArgument::Career(id))=>fk!(id,careers),None=>{}}}
        for career in &self.careers {opt!(career.slot,skills);for &(id,_) in &career.goals {fk!(id,goals);}for line in &career.considerations {fk!(line.consideration,considerations);}}
        for goal in &self.goals {ids!(&goal.methods,methods);if goal.abandon_if.len()>256 {return Err("goal abandonment conditions exceed their u8 index".into());}for &id in &goal.methods {if self.methods[id.index()].goal!=goal.id {return Err("goal method belongs to a different goal".into());}}}
        for method in &self.methods {fk!(method.goal,goals);for line in &method.considerations {fk!(line.consideration,considerations);}if method.steps.is_empty()||method.steps.len()>crate::registry::MAX_INTENTION_STEPS {return Err("method steps must be nonempty and fit an intention".into());}for step in &method.steps {match step.operator {StepOperator::Verb(id)=>fk!(id,verbs),StepOperator::Subgoal(id)=>fk!(id,goals),StepOperator::Attend=>{}}}}
        for verb in &self.verbs {ids!(&verb.learns,facts);ids!(&verb.chronicles,chronicle_kinds);if verb.min_minutes>verb.max_minutes||(verb.kind==VerbKind::Action&&verb.min_minutes==0&&verb.resolver!="travel") {return Err("verb duration bounds are invalid".into());}}
        for chronicle in &self.chronicle_kinds {opt!(chronicle.magnitude_curve,curves);if chronicle.schema.roles.len()>256 {return Err("chronicle roles exceed their u8 index".into());}for consequence in &chronicle.consequences {let role=match *consequence {ChronicleConsequence::Luck {role,..}|ChronicleConsequence::Karma {role,..}=>role,ChronicleConsequence::Deed {role,kind}=>{fk!(kind,deeds);role},ChronicleConsequence::Ease {role,cause,..}=>{opt!(cause,stress_causes);role},ChronicleConsequence::Strain {role,cause,..}=>{fk!(cause,stress_causes);role},ChronicleConsequence::Incident {kind,doer,target}=>{fk!(kind,incidents);if let Some(target)=target {reference("chronicle incident target role",usize::from(target),chronicle.schema.roles.len())?;}doer}};reference("chronicle consequence role",usize::from(role),chronicle.schema.roles.len())?;}}
        for storylet in &self.storylets {opt!(storylet.verb,verbs);for line in &storylet.considerations {fk!(line.consideration,considerations);}}
        for condition in &self.conditions {opt!(condition.then,conditions);self.integrity_modifiers(&condition.modifiers)?;}
        self.integrity_condition_chains()?;
        for habit in &self.habits {fk!(habit.without,conditions);if habit.dry_days_to_clear==0||habit.tolerance_at>1000||habit.dependence_at>1000 {return Err("habit thresholds or clearing duration are invalid".into());}}
        for scale in &self.scales {ascending("scale rungs",scale.rungs.iter().map(|rung|rung.at))?;if scale.name=="temperament-level"&&scale.rungs.len()!=5 {return Err("temperament-level requires five rungs".into());}}
        for background in &self.backgrounds {if background.age_min>background.age_max||background.comfort_foods.is_empty() {return Err("background age range or comfort foods are invalid".into());}ids!(&background.comfort_foods,comfort_foods);unique("background grant",background.grants.iter().map(|line|line.0))?;for &(kind,level) in &background.grants {fk!(kind,traits);grade("background trait",level)?;}}
        for member in &self.cast {fk!(member.handle,names);fk!(member.weapon_type,weapon_types);ids!(&member.friends,cast);ids!(&member.starts_with,conditions);for &(id,_) in &member.temperament {fk!(id,traits);}for &(id,_) in &member.affinities {fk!(id,cast);}crate::sheet::validate(self,&member.sheet)?;}
        self.integrity_life()?;
        self.integrity_rules()?;
        self.integrity_calibration()?;
        self.integrity_method_expansion()?;
        self.integrity_money()?;
        self.validate_numeric_rules()?;
        self.validate_armor_slots()?;
        self.validate_dwelling_capacities()?;
        self.validate_public_briefings()?;
        self.validate_countryside()?;
        self.validate_garden()?;
        Ok(())
    }

    fn integrity_money(&self)->Result<(),String> {
        let fits=|what:&str,name:&str,amount:u32|if i32::try_from(amount).is_ok() {Ok(())}else{Err(format!("{what} {name} is {amount} Col; money in a world is at most {}",i32::MAX))};
        for monster in &self.monsters {fits("monster",&monster.name,monster.col_max)?;}
        for item in &self.items {fits("item",&item.name,item.buy_price.max(item.sell_price))?;}
        for vendor in &self.vendors {for line in &vendor.stock {fits("vendor",&vendor.name,line.price)?;}}
        for location in &self.locations {fits("location",&location.name,location.inn_price)?;}
        for dish in &self.dishes {fits("dish",&self.items[dish.item.index()].name,dish.price.unwrap_or(0))?;}
        for book in &self.books {fits("book",&self.items[book.item.index()].name,book.price.unwrap_or(0))?;}
        for town in &self.towns {fits("town",&self.locations[town.location.index()].name,town.bathhouse_fee.unwrap_or(0))?;}
        Ok(())
    }

    fn integrity_calibration(&self)->Result<(),String> {
        let agent=&self.agent_scoring;let world=&self.world_physics;
        for (name,value) in [
            ("broken weapon attack",agent.broken_weapon_attack_share),("career shock margin",agent.career_shock_margin_share),
            ("career shock reviews",agent.career_shock_reviews_share),("sleep purchase stress",agent.sleep_purchase_stress_share),
            ("sleeping remedy stress",agent.sleeping_remedy_stress_share),("quiet home boldness",agent.quiet_home_boldness),
            ("information reliability midpoint",agent.information_reliability_midpoint),("herb refill",agent.herb_refill_share),
            ("lifestyle demotion",world.lifestyle_demotion_share),("affair denial confidence",world.affair_denial_confidence_share),
            ("remedy grade floor",self.remedy_grade_floor),("prior friend familiarity",world.prior_friend_familiarity),
            ("prior friend respect",world.prior_friend_respect),("guarded sharing secrecy",world.guarded_sharing_secrecy),
            ("tool turn vitality",world.tool_turn_vitality_below),
        ] {if value>1000 {return Err(format!("calibration {name} share exceeds 1000"));}}
        let cohesion=&agent.guild_cohesion;
        if cohesion.prestige_scale==0||cohesion.leader_fame_scale==0||cohesion.maximum<=0||cohesion.maximum>i32::from(i16::MAX)||cohesion.contribution_share>1000 {
            return Err("guild cohesion requires positive scales, bounded contribution and a positive signed standing maximum".into());
        }
        if a2_base::fixed::ceil_div(i64::from(cohesion.maximum)*i64::from(cohesion.leader_resolve_multiplier),1000)>i64::from(i16::MAX) {return Err("guild leadership pressure exceeds signed standing".into());}
        if [cohesion.loyalty_weight,cohesion.sociability_weight,cohesion.pride_weight,cohesion.leadership_weight,cohesion.leader_fame_weight,cohesion.standing_weight,cohesion.prestige_ambition_weight].iter().any(|weight|*weight<0) {return Err("guild cohesion weights must be nonnegative".into());}
        for (name,value) in [("guild combat order days",world.guild_combat_order_days),("forage grade skill divisor",world.forage_grade_skill_divisor),("forage grade jitter span",world.forage_grade_jitter_span),("guild offer days",agent.guild_offer_days),("rejected turn wait",world.rejected_turn_wait_minutes),("battle tick milliseconds",world.battle_tick_millis)] {if value==0 {return Err(format!("calibration {name} must be positive"));}}
        if world.withdrawal_hold_after_days==0||world.guild_missed_fee_downgrade==0||!(1..=1000).contains(&world.treatment_min_time_share)||world.starting_tavern_talk>4||world.fight_attribute_step>i16::MAX as u16 {return Err("world calibration duration, treatment, talk or fight adjustment bounds are invalid".into());}
        grade("rare fish success",world.rare_fish_success_grade)?;
        if [world.prior_friend_trust,world.prior_friend_affinity].iter().any(|value|!(-1000..=1000).contains(value)) {return Err("prior friend standing exceeds -1000..=1000".into());}
        // A native turn reserves one policy act and one possible purchase.
        if agent.evening_drink_servings==0||agent.evening_drink_servings>30 {return Err("evening drink servings must fit the 32-act turn after policy and purchase".into());}
        Ok(())
    }

    fn integrity_method_expansion(&self)->Result<(),String> {
        for method in &self.methods {
            let mut expanded=0;
            for step in &method.steps {
                expanded+=if let StepOperator::Subgoal(id)=step.operator {
                    let mut largest=0;
                    for &child in &self.goals[id.index()].methods {
                        let steps=&self.methods[child.index()].steps;
                        if steps.iter().any(|step|matches!(step.operator,StepOperator::Subgoal(_))) {return Err("method subgoal depth exceeds one".into());}
                        largest=largest.max(steps.len());
                    }largest
                }else{1};
            }
            if expanded>crate::registry::MAX_INTENTION_STEPS {return Err("expanded method steps exceed an intention".into());}
        }Ok(())
    }

    /// Floor numbers identify authored geography. Selecting fewer active floors
    /// retains upper-floor definitions; their routes remain closed at runtime.
    fn integrity_floor(&self,number:u8)->Result<(),String> {
        if number==0 {return Err("authored floor number must be positive".into());}Ok(())
    }

    fn integrity_modifiers(&self,modifiers:&[ModifierDef])->Result<(),String> {
        for modifier in modifiers {let (name,index,len)=match modifier.stat {
            Stat::StressGainFrom(id)=>("modifier stress cause",id.index(),self.stress_causes.len()),
            Stat::Speed(id)|Stat::ProficiencyGain(id)|Stat::Reach(id)|Stat::Yield(id)=>("modifier skill",id.index(),self.skills.len()),
            Stat::HabitGain(id)=>("modifier habit",id.index(),self.habits.len()),
            Stat::FamilyGain(id)=>("modifier weapon type",id.index(),self.weapon_types.len()),
            Stat::Enjoys(id)=>("modifier pastime",id.index(),self.pastimes.len()),_=>continue,
        };reference(name,index,len)?;}Ok(())
    }

    fn integrity_condition_chains(&self)->Result<(),String> {
        // Each visited slot is marked complete once; a long lawful chain stays linear.
        let mut states=vec![0u8;self.conditions.len()];
        for start in 0..self.conditions.len() {
            let mut path=Vec::new();let mut next=Some(ConditionId(start as u16));
            while let Some(id)=next {let index=id.index();match states[index] {2=>break,1=>return Err("condition transitions contain a cycle".into()),_=>{}}states[index]=1;path.push(index);next=self.conditions[index].then;}
            for index in path {states[index]=2;}
        }Ok(())
    }

    fn integrity_origin(&self,origin:Origin)->Result<(),String> {
        let (name,index,len)=match origin {Origin::Drop(id)=>("origin monster",id.index(),self.monsters.len()),Origin::Forage(id)|Origin::Find(id)=>("origin location",id.index(),self.locations.len()),Origin::Shop(Some(id))=>("origin vendor",id.index(),self.vendors.len()),Origin::Fish(id)=>("origin water",id.index(),self.waters.len()),Origin::BossPart(id)|Origin::BossReward(id)=>("origin boss",id.index(),self.bosses.len()),Origin::Quest(id)=>("origin errand",id.index(),self.errands.len()),Origin::Chest(id)=>("origin chest",id.index(),self.chests.len()),Origin::Game(id)=>("origin game",id.index(),self.game.len()),Origin::Shop(None)|Origin::Garden=>return Ok(())};reference(name,index,len)
    }

    fn integrity_origin_item(&self,item:ItemKindId,origin:Origin)->Result<(),String> {
        self.integrity_origin(origin)?;
        if let Origin::BossReward(boss)=origin {if self.bosses[boss.index()].reward!=item {return Err(format!("boss reward source for {} does not award {}",self.items[item.index()].name,self.bosses[boss.index()].name));}}
        Ok(())
    }

    fn integrity_fact(&self,fact:&QuestFactDef)->Result<(),String> {
        let kind=self.facts.get(fact.kind.index()).ok_or("authored fact names a missing kind")?;
        for (raw,argument) in [(fact.a,kind.args.first()),(fact.b,kind.args.get(1))] {
            let Some(argument)=argument else {if raw!=0 {return Err("unused authored fact argument must be zero".into());}continue;};
            let len=match argument {FactType::Location=>self.locations.len(),FactType::Item=>self.items.len(),FactType::Boss=>self.bosses.len(),FactType::Player=>usize::from(self.population.count),FactType::Skill=>self.skills.len(),FactType::Quest=>self.quests.len()+self.errands.len(),FactType::Pattern=>self.patterns.len(),FactType::Monster=>self.monsters.len(),FactType::Water=>self.waters.len(),FactType::Chest=>self.chests.len(),FactType::Dwelling=>self.dwellings.len(),FactType::Trap=>self.traps.len(),FactType::Room=>self.hidden_rooms.len(),FactType::Deed=>self.deeds.len(),FactType::Moment=>self.moments.len(),FactType::Occupation=>self.careers.len(),FactType::Stock=>Stock::ALL.len(),FactType::Bool=>2,FactType::Phase|FactType::Aspect=>continue,_=>return Err("authored fact has a non-key argument type".into())};
            let index=usize::try_from(raw).map_err(|_|"authored fact argument exceeds index width")?;reference("authored fact argument",index,len)?;
        }Ok(())
    }

    fn integrity_life(&self)->Result<(),String> {
        macro_rules! fk {($id:expr,$table:ident)=>{reference(stringify!($table),($id).index(),self.$table.len())?};}
        macro_rules! opt {($id:expr,$table:ident)=>{if let Some(id)=$id {fk!(id,$table);}};}
        macro_rules! items {($($table:ident),*)=>{$(unique(concat!(stringify!($table)," item"),self.$table.iter().map(|row|row.item))?;for row in &self.$table {fk!(row.item,items);})*};}
        items!(materials,keys,ingredients,hazards,fish,dishes,drinks,tools,furnishings,books,remedies);
        for key in &self.keys {
            self.integrity_origin_item(key.item,key.from)?;
            if matches!(key.from,Origin::BossReward(_))&&(key.harvest.is_some()||key.chance!=a2_base::Permille::ONE) {return Err("boss reward keys are guaranteed and have no harvest condition".into());}
        }
        for ingredient in &self.ingredients {self.integrity_origin_item(ingredient.item,ingredient.from)?;}
        for hazard in &self.hazards {fk!(hazard.condition,conditions);if hazard.chance.is_some_and(|chance|chance>1000) {return Err("hazard chance exceeds 1000".into());}}
        for step in &self.recipe_steps {fk!(step.recipe,recipes);}
        for soothing in &self.soothing {fk!(soothing.dish,items);fk!(soothing.mark,traits);}
        for water in &self.waters {fk!(water.location,locations);opt!(water.named_fish,items);for line in &water.catches {fk!(line.fish,items);opt!(line.bait,items);if !self.fish.iter().any(|fish|fish.item==line.fish) {return Err("catch table names an item with no fish definition".into());}if let Some(span)=line.hours {hours("catch",span)?;}}}
        for game in &self.game {fk!(game.location,locations);fk!(game.meat,items);if let Some(span)=game.hours {hours("game",span)?;}}
        for recipe in &self.recipes {fk!(recipe.craft,skills);if let Made::Item(item)=recipe.makes {fk!(item,items);}for &(item,quantity) in &recipe.keys {fk!(item,items);if quantity==0 {return Err("recipe key quantity must be positive".into());}}for &(need,quantity) in &recipe.ingredients {if let IngredientNeed::Item(item)=need {fk!(item,items);}if quantity==0 {return Err("recipe ingredient quantity must be positive".into());}}if recipe.minutes==0||recipe.quantity==0||recipe.servings==Some(0) {return Err("recipe duration, quantity and servings must be positive".into());}}
        for dish in &self.dishes {opt!(dish.home_food,comfort_foods);}
        for tool in &self.tools {opt!(tool.fuel,items);for &item in &tool.opens {fk!(item,items);}}
        for book in &self.books {opt!(book.craft,skills);for &id in &book.teaches {fk!(id,recipes);}self.integrity_origin_item(book.item,book.from)?;}
        for chest in &self.chests {
            fk!(chest.location,locations);opt!(chest.book,items);opt!(chest.key,items);opt!(chest.gear,items);
            unique("chest item reward",chest.items.iter().map(|reward|reward.item))?;
            for reward in &chest.items {fk!(reward.item,items);if reward.quantity==0||self.material(reward.item).is_none() {return Err("chest item rewards must be counted materials with positive quantities".into());}}
        }
        for dwelling in &self.dwellings {fk!(dwelling.location,locations);}
        for vista in &self.vistas {fk!(vista.location,locations);}
        unique("town location",self.towns.iter().map(|town|town.location))?;
        for town in &self.towns {fk!(town.location,locations);fk!(town.house_dish,items);fk!(town.house_drink,items);for &id in &town.grocer_lacks {fk!(id,items);}if town.market_day.is_some_and(|day|day>6) {return Err("market day exceeds a week".into());}}
        unique("floor life",self.floor_lives.iter().map(|life|life.floor))?;
        for life in &self.floor_lives {self.integrity_floor(life.floor)?;for &id in &life.tempering_keys {fk!(id,items);}if life.weather.iter().try_fold(0u32,|sum,line|sum.checked_add(u32::from(line.1)))!=Some(1000) {return Err("floor weather weights must sum to 1000".into());}unique("floor weather",life.weather.iter().map(|line|line.0))?;}
        for feast in &self.feast_days {fk!(feast.served,items);if u32::from(feast.day_of_year)>=DAYS_PER_YEAR||feast.cook_off.is_some_and(|minute|minute>=1440) {return Err("feast date or cook-off time is outside the calendar".into());}}
        for errand in &self.errands {fk!(errand.giver,locations);for &(id,quantity) in &errand.needs {fk!(id,items);if quantity==0 {return Err("errand quantity must be positive".into());}}opt!(errand.reward_book,items);opt!(errand.reward_ingredient,items);opt!(errand.reward_key,items);}
        for pastime in &self.pastimes {opt!(pastime.leaves,conditions);for &(id,_) in &pastime.liked_by {fk!(id,traits);}match pastime.also_gives {Some(PastimeGift::Skill(id))=>fk!(id,skills),Some(PastimeGift::Habit(id))=>fk!(id,habits),None=>{}}}
        for remedy in &self.remedies {opt!(remedy.condition,conditions);}
        for labyrinth in &self.labyrinths {self.integrity_floor(labyrinth.floor)?;fk!(labyrinth.entrance,edges);for level in &labyrinth.levels {fk!(level.location,locations);fk!(level.stair,edges);opt!(level.barred_by,bosses);}}
        for ground in &self.grounds {fk!(ground.location,locations);}
        unique("trap kind",self.trap_kinds.iter().map(|kind|kind.kind))?;
        for kind in &self.trap_kinds {opt!(kind.condition,conditions);if kind.harm>1000 {return Err("trap harm exceeds 1000".into());}}
        for trap in &self.traps {fk!(trap.location,locations);if !self.trap_kinds.iter().any(|kind|kind.kind==trap.kind) {return Err("trap names a missing kind".into());}}
        for room in &self.hidden_rooms {fk!(room.location,locations);match room.holds {RoomHolds::Cache {item,..}=>opt!(item,items),RoomHolds::Lair {monster,count}=>{fk!(monster,monsters);if count==0 {return Err("hidden lair count must be positive".into());}},_=>{}}}
        unique("chance kind",self.chances.iter().map(|chance|chance.kind))?;
        for chance in &self.chance_places {fk!(chance.location,locations);if chance.odds>1000||!self.chances.iter().any(|kind|kind.kind==chance.kind) {return Err("chance place requires a known kind and bounded odds".into());}}
        opt!(self.fighting.afraid,conditions);
        for style in &self.styles {for need in &style.needs {match need {StyleNeed::Temperament {axis,level,..}=>{fk!(*axis,traits);grade("style temperament",*level)?;},StyleNeed::Holds {any,level}=>{for &id in any {fk!(id,traits);}grade("style trait",*level)?;},StyleNeed::Slotted(id)=>fk!(*id,skills),StyleNeed::Proficiency(value)=>if *value>1000 {return Err("style proficiency exceeds 1000".into());}}}}
        for market in &self.stock_markets {fk!(market.location,locations);}
        for &id in &self.materials_rules.apprenticeship.crafts {fk!(id,skills);}
        for standard in &self.guilds.standards {opt!(standard.condition,conditions);}
        for bed in &self.household.beds {opt!(bed.leaves,conditions);}
        opt!(self.household.slept_well,conditions);opt!(self.household.slept_badly,conditions);opt!(self.household.warm,rel_rules);
        for grate in &self.household.grates {fk!(grate.rule,rel_rules);for bearing in [grate.by,grate.on] {match bearing {Bearing::Trait(id)=>fk!(id,traits),Bearing::Habit(id,_)|Bearing::NoHabit(id)=>fk!(id,habits),Bearing::Anyone=>{}}}}
        for cellar in &self.cellars {fk!(cellar.town,locations);}
        for &(id,_) in &self.leisure.strain {fk!(id,stress_causes);}
        for &(condition,cause) in &self.leisure.daily {fk!(condition,conditions);fk!(cause,stress_causes);}
        if let Some(grief)=&self.leisure.grief {fk!(grief.condition,conditions);}if let Some(homesick)=&self.leisure.homesick {fk!(homesick.condition,conditions);if homesick.every_days==0 {return Err("homesickness recurrence must be positive".into());}}
        for state in [&self.leisure.good_spirits,&self.leisure.worn_down,&self.leisure.broken].into_iter().flatten() {fk!(state.condition,conditions);}
        for &id in self.leisure.unfed.iter().chain(&self.leisure.unrested) {fk!(id,conditions);}
        for entry in &self.nerve_entries {fk!(entry.mark,traits);opt!(entry.relation,rel_rules);for &(id,_) in &entry.leans {fk!(id,traits);}}
        ascending("nerve levels",self.nerve.levels.iter().map(|level|level.at))?;
        for level in &self.nerve.levels {self.integrity_modifiers(&level.modifiers)?;}
        ascending("pastime tastes",self.pastime_tastes.iter().map(|taste|taste.pastime))?;
        for taste in &self.pastime_tastes {fk!(taste.pastime,pastimes);for &(id,_,_) in &taste.temperament {fk!(id,traits);}if taste.house_night.is_some_and(|day|day>6) {return Err("pastime house night exceeds a week".into());}}
        ascending("lifestyles",self.lifestyles.iter().map(|life|life.earns))?;
        for life in &self.lifestyles {fk!(life.earns,traits);opt!(life.lost_by,chronicle_kinds);match life.source {LifestyleSource::Pastime(id)=>fk!(id,pastimes),LifestyleSource::Event(id)=>fk!(id,chronicle_kinds)}if life.first==0||life.each==0 {return Err("lifestyle earning intervals must be positive".into());}}
        for moment in &self.moments {if moment.notice>1000||moment.temperament.is_some_and(|(_,at)|at>1000) {return Err("moment notice and temperament must be in 0..=1000".into());}fk!(moment.location,locations);fk!(moment.condition,conditions);opt!(moment.keepsake,items);if let Some((id,_))=moment.temperament {fk!(id,traits);}hours("moment",moment.hours)?;if moment.days.0>moment.days.1 {return Err("moment days must be ordered".into());}}
        for way in &self.ways_of_life {fk!(way.trait_kind,traits);if way.first==0||way.step==0 {return Err("way earning intervals must be positive".into());}}
        // The reused garden validator checks dense soil/crop/plot IDs after these references.
        for crop in &self.garden.crops {fk!(crop.item,items);fk!(crop.seed,items);if let Some(stray)=&crop.stray {fk!(stray.item,items);}}
        for plot in &self.garden.plots {fk!(plot.location,locations);reference("plot soil",plot.soil.index(),self.garden.soils.len())?;if let PlotHolder::Dwelling(id)=plot.holder {fk!(id,dwellings);}}
        ascending("seasonal items",self.in_season.iter().map(|season|season.item))?;
        for season in &self.in_season {fk!(season.item,items);ascending("item seasons",season.seasons.iter().copied())?;}
        opt!(self.patronage.praise_deed,deeds);opt!(self.patronage.pan_deed,deeds);opt!(self.renown.refusal_deed,deeds);
        for &id in &self.crime.accusation_deeds {fk!(id,deeds);}
        for incident in &self.incidents {opt!(incident.deed,deeds);if incident.cap==Some(0) {return Err("an incident kind's own cap must be positive".into());}}
        for impression in &self.impressions {
            opt!(impression.requires,impressions);
            // One step of requirement is all a reading takes: what is required stands on incidents alone.
            if impression.requires.is_some_and(|required|required==impression.id||self.impressions[required.index()].requires.is_some()) {return Err("an impression requires one that requires nothing".into());}
            for clause in impression.clauses() {
                for &kind in &clause.kinds {fk!(kind,incidents);}
                if clause.kinds.is_empty()||clause.at_least==0||clause.within_days==0||clause.roots==0||clause.sources==0||clause.sources>=1<<crate::IMPRESSION_SOURCES.len()||clause.min_confidence>1000 {return Err("an impression's count is malformed".into());}
            }
        }
        self.validate_scenes()?;
        Ok(())
    }

    fn integrity_rules(&self)->Result<(),String> {
        let population=&self.population;
        for (name,value) in [("population refund cap",population.refund_cap),("population flaw chance",population.flaw_chance),("population second flaw",population.flaw_level_two),("stock spread",self.materials_rules.stock_spread),("stock swing",self.materials_rules.stock_swing),("apprenticeship labour",self.materials_rules.apprenticeship.labour),("rest room healing",self.dungeon.rest_heals)] {if value>1000 {return Err(format!("{name} exceeds 1000"));}}
        if population.count>0 {
            // Selecting fewer players retains the authored friendship target;
            // birth caps it to the generated players available for grouping.
            if !self.locations[population.start.index()].safe||population.backgrounds.is_empty()||self.names.len()<usize::from(population.count)||population.friend_min>population.friend_max||population.friend_max>6 {return Err("population requires a safe start, backgrounds, enough names and valid friend counts".into());}
            for (name,weights) in [("gender",population.gender_weights.iter().map(|line|line.1).collect::<Vec<_>>()),("background",population.backgrounds.iter().map(|line|line.1).collect()),("weapon type",population.weapon_types.iter().map(|line|line.1).collect()),("purchase",population.buys.iter().map(|line|line.1).collect())] {if weights.contains(&0)||weights.iter().try_fold(0u32,|sum,weight|sum.checked_add(u32::from(*weight))).is_none() {return Err(format!("population {name} weights must be positive and fit u32"));}}
            if population.gender_weights.is_empty() {return Err("population requires gender weights".into());}
            let tuning=&self.tuning;
            if tuning.max_episode_minutes>u16::from(u8::MAX)*60 {return Err("episode minutes exceed an action duration in u8 hours".into());}
            for (name,value) in [("XP first level",tuning.xp_first_level),("encounter XP",tuning.encounter_xp),("rest full HP minutes",tuning.rest_full_hp_minutes),("last attack envy divisor",tuning.last_attack_envy_divisor),("upgrade skill divisor",tuning.player_upgrade_skill_divisor),("conflicting evidence divisor",tuning.conflicting_evidence_divisor),("misinformation trust divisor",tuning.misinformation_trust_divisor),("knowledge sales target",tuning.knowledge_sales_week_target)] {if value==0 {return Err(format!("{name} must be positive"));}}
            if tuning.xp_growth<=1000||u32::from(tuning.xp_first_level)*u32::from(tuning.xp_growth)/1000<=u32::from(tuning.xp_first_level)||tuning.party_xp.len()!=6||tuning.xp_danger.len()!=7||tuning.xp_danger.windows(2).any(|pair|pair[0].0>=pair[1].0)||tuning.career_reviews==0 {return Err("invalid progression or career review rules".into());}
        }
        if !self.nerve.levels.is_empty()&&(self.nerve.levels.len()!=5||self.nerve.levels[0].at==0||self.nerve.levels[4].at>100) {return Err("nerve requires five thresholds within 1..=100".into());}
        for entry in &self.nerve_entries {grade("nerve level",entry.level)?;if entry.weight==0||entry.held!=(entry.effect==NerveEffect::Hold) {return Err("nerve entries require positive weight and a matching held effect".into());}}
        let medicine=&self.medicine;
        for dressing in &medicine.dressings {reference("dressing item",dressing.item.index(),self.items.len())?;}
        for foul in &medicine.fouls {if let Some(id)=foul.place {reference("wound foul location",id.index(),self.locations.len())?;}}
        for &id in &medicine.stages {reference("infection condition",id.index(),self.conditions.len())?;}
        if let Some(id)=medicine.bleeding_out {reference("bleeding condition",id.index(),self.conditions.len())?;}
        if medicine.stages.len()!=medicine.throws_off.len()||medicine.stages.len()!=medicine.cures_at.len()||medicine.stages.len()!=medicine.cure_fees.len()||medicine.stages.len()>usize::from(u8::MAX) {return Err("infection stage tables must have equal lengths within u8".into());}
        if medicine.throws_off.iter().any(|odds|*odds>1000)||medicine.cures_at.iter().any(|quality|!(1..=5).contains(quality)) {return Err("infection stage chance or curing quality is invalid".into());}
        reference_optional("draught condition",self.apothecary.draught_sick.map(|id|id.index()),self.conditions.len())?;
        reference_optional("sleep habit",self.apothecary.sleep_habit.map(|id|id.index()),self.habits.len())?;
        if usize::from(self.apothecary.belt_places)>MAX_BELT {return Err("belt places exceed the supported belt width".into());}
        if let Some(fare)=&self.fare {
            for id in [fare.fed,fare.floor,fare.raw,fare.homesick,fare.alert,fare.jittery,fare.tipsy,fare.drunk] {reference("fare condition",id.index(),self.conditions.len())?;}
            for &(_,id) in &fare.savours {reference("savour condition",id.index(),self.conditions.len())?;}
            for id in [fare.caffeine,fare.alcohol] {reference("fare habit",id.index(),self.habits.len())?;}
            for (name,value) in [("arrival",fare.arrive_grade),("ration",fare.ration_grade),("shop",fare.shop_grade),("house",fare.house_grade),("comfort",fare.comfort_grade),("fine meal",fare.fine_grade)] {grade(name,value)?;}
            if usize::from(fare.last_meals)>MAX_LAST_MEALS||fare.repeat_savour>1000||fare.ration_savour>1000||fare.cup_from>fare.cup_until||fare.cup_until>1440 {return Err("fare memory, savour or cup-time bounds are invalid".into());}
        }
        unique("chance draw",self.chance_rules.iter().map(|rule|rule.kind))?;
        for fortune in &self.fortunes {if fortune.weight==0 {return Err("fortune weight must be positive".into());}}
        for deed in &self.deeds {if deed.every==0 {return Err("deed interval must be positive".into());}}
        Ok(())
    }
}

fn reference_optional(name:&str,index:Option<usize>,len:usize)->Result<(),String> {
    if let Some(index)=index {reference(name,index,len)?;}Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn location()->LocationDef {LocationDef {id:LocationId(0),name:"safe".into(),kind:LocationKind::Town,safe:true,level_min:1,level_max:1,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:Vec::new(),monument:false}}

    #[test]
    fn dense_and_foreign_ids_fail_without_source_metadata() {
        let mut content=Content::empty("untrusted");content.locations.push(location());
        content.locations[0].id=LocationId(9);
        assert!(content.validate_integrity().unwrap_err().contains("table index"));
        content.locations[0].id=LocationId(0);content.locations[0].encounter_table=Some(EncounterTableId(9));
        assert!(content.validate_integrity().unwrap_err().contains("encounter_tables"));
        assert!(Content::from_bytes(&content.to_bytes()).is_err());
    }

    #[test]
    fn a_boss_reward_origin_names_the_item_the_boss_awards() {
        let mut content=Content::empty("boss-reward-source");
        content.locations.push(location());
        content.monsters.push(MonsterDef {id:MonsterId(0),name:"sentinel".into(),level:1,col_min:0,col_max:0,drops:Vec::new()});
        content.patterns.push(PatternDef {id:PatternId(0),name:"opening".into()});
        content.items.extend([thing(0,ItemKind::Key,0,0),thing(1,ItemKind::Key,0,0)]);
        content.bosses.push(BossDef {id:BossId(0),name:"keeper".into(),location:LocationId(0),phases:vec![BossPhaseDef {below_hp:a2_base::Permille::ONE,pattern:PatternId(0),hp:1}],sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:0,xp:0,col:0,field:false,raid_min_level:1,raid_min_size:1});
        content.keys.push(KeyDef {item:ItemKindId(1),from:Origin::BossReward(BossId(0)),harvest:None,chance:a2_base::Permille::ONE});
        assert!(content.validate_integrity().unwrap_err().contains("does not award"));
        content.keys[0].item=ItemKindId(0);
        assert_eq!(content.validate_integrity(),Ok(()));
    }

    fn thing(id:u16,kind:ItemKind,buy:u32,sell:u32)->ItemKindDef {ItemKindDef {id:ItemKindId(id),name:format!("thing-{id}"),kind,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:buy,sell_price:sell,weapon_type:None,armor_slot:None}}

    fn the_hundredth_floor()->Content {
        let top=crate::ladder::rung(crate::ladder::LAST_FLOOR).unwrap();let prices=top.prices.unwrap();
        let mut content=Content::empty("hundredth floor");
        content.locations.push(LocationDef {inn_price:top.bed_price,..location()});
        content.monsters.push(MonsterDef {id:MonsterId(0),name:"guard".into(),level:u16::from(top.new_levels.most),col_min:prices.kill_pay.least,col_max:prices.kill_pay.most,drops:Vec::new()});
        content.items.extend([thing(0,ItemKind::Armor,prices.armor_price.most,prices.armor_price.most/3),thing(1,ItemKind::Food,0,0),thing(2,ItemKind::Drink,0,0),thing(3,ItemKind::Book,prices.lease_rent.most,prices.lease_rent.most/3)]);
        content.items[0].armor_slot=Some(ArmorSlot::Torso);
        content.vendors.push(VendorDef {id:VendorId(0),name:"armorer".into(),location:LocationId(0),smith:false,stock:vec![VendorStockDef {item:ItemKindId(0),price:prices.armor_price.most}]});
        content.dishes.push(DishDef {item:ItemKindId(1),savour:FoodGroup::Grain,price:Some(prices.trophy_sell.most),home_food:None,genuine:false,keeps:false});
        content.books.push(BookDef {item:ItemKindId(3),craft:None,teaches:Vec::new(),facts:vec!["A fact.".into()],min_proficiency:0,from:Origin::Shop(None),copies:None,price:Some(prices.lease_rent.most)});
        content.towns.push(TownDef {location:LocationId(0),tavern:"Inn".into(),describe:String::new(),house_dish:ItemKindId(1),house_drink:ItemKindId(2),bathhouse_fee:Some(prices.trophy_sell.most),brewhouse:false,kitchen_fee:6,market_day:None,grocer_lacks:Vec::new(),rooms:0});
        content
    }

    #[test]
    fn the_money_of_the_hundredth_floor_is_kept_and_money_past_a_transaction_is_refused() {
        let content=the_hundredth_floor();
        content.validate_integrity().unwrap();
        let decoded=Content::from_bytes(&content.to_bytes()).unwrap();
        assert_eq!((decoded.monsters,decoded.items,decoded.vendors,decoded.locations,decoded.dishes,decoded.books,decoded.towns),(content.monsters.clone(),content.items.clone(),content.vendors.clone(),content.locations.clone(),content.dishes.clone(),content.books.clone(),content.towns.clone()));
        let mut dear=the_hundredth_floor();dear.monsters[0].col_max=u32::MAX;
        assert!(dear.validate_integrity().unwrap_err().contains("guard"));
        let mut dear=the_hundredth_floor();dear.items[0].sell_price=i32::MAX as u32+1;
        assert!(dear.validate_integrity().unwrap_err().contains("thing-0"));
        let mut dear=the_hundredth_floor();dear.towns[0].bathhouse_fee=Some(u32::MAX);
        assert!(Content::from_bytes(&dear.to_bytes()).is_err());
    }

    #[test]
    fn retired_slots_do_not_bypass_reference_checks() {
        let mut content=Content::empty("legacy");content.locations.push(location());content.retired.push(RetiredId::Location(LocationId(0)));
        content.edges.push(EdgeDef {id:EdgeId(0),from:LocationId(0),to:LocationId(2),minutes:1,hidden:false,encounter_rate:0,difficulty:0,opens:Opens::Always});
        assert!(content.validate_integrity().unwrap_err().contains("locations"));
        assert!(Content::from_bytes(&content.to_bytes()).is_err());
    }

    #[test]
    fn empty_kernel_content_is_valid() {assert_eq!(Content::empty("kernel").validate_integrity(),Ok(()));}

    #[test]
    fn infection_shapes_and_sorted_tables_are_checked() {
        let mut content=Content::empty("shape");content.medicine.throws_off.push(1);
        assert!(content.validate_integrity().unwrap_err().contains("equal lengths"));
        content.medicine.throws_off.clear();content.retired=vec![RetiredId::Location(LocationId(1)),RetiredId::Location(LocationId(0))];
        assert!(content.validate_integrity().unwrap_err().contains("ascending"));
    }

    #[test]
    fn invalid_modifier_domains_and_calibration_divisors_are_rejected() {
        let mut content=Content::empty("modifier");
        content.traits.push(TraitDef {modifiers:vec![ModifierDef {stat:Stat::Speed(SkillId(0)),kind:crate::stats::ModifierKind::Flat,amount:1,per_level:false}],..TraitDef::axis(TraitId(0),"trait")});
        assert!(content.validate_integrity().unwrap_err().contains("modifier skill"));
        content.traits.clear();content.world_physics.forage_grade_skill_divisor=0;
        assert!(content.validate_integrity().unwrap_err().contains("forage grade skill divisor"));
        assert!(Content::from_bytes(&content.to_bytes()).is_err());
    }

    #[test]
    fn decoded_packs_require_positive_live_tick_policy_and_current_format() {
        let mut content=Content::empty("tick policy");
        for ticks in [1,1000,u16::MAX] {
            content.world_physics.battle_tick_millis=ticks;
            let decoded=Content::from_bytes(&content.to_bytes()).unwrap();
            assert_eq!(decoded.world_physics.battle_tick_millis,ticks);
        }
        let older=crate::PACK_FORMAT-1;
        let mut old_format=content.to_bytes();old_format[4..8].copy_from_slice(&older.to_le_bytes());
        assert!(matches!(Content::from_bytes(&old_format),Err(LoadError::Format {found,expected}) if found==older&&expected==crate::PACK_FORMAT));
        content.world_physics.battle_tick_millis=0;
        assert!(Content::from_bytes(&content.to_bytes()).is_err());
    }

    #[test]
    fn table_lengths_are_bounded_by_their_ids() {
        let mut content=Content::empty("width");content.names.resize(usize::from(u16::MAX)+2,String::new());
        assert!(content.validate_integrity().unwrap_err().contains("names table exceeds"));
    }

    #[test]
    fn selecting_lower_floors_retains_valid_higher_floor_definitions() {
        let mut content=Content::empty("selected floors");
        content.locations.push(location());
        let mut above=location();above.id=LocationId(1);above.name="above".into();above.kind=LocationKind::Labyrinth;
        content.locations.push(above);
        for number in [1,2] {content.floors.push(FloorDef {number,locations:vec![LocationId(u16::from(number)-1)],monsters:Vec::new(),boss:None,items:Vec::new(),vendors:Vec::new(),quests:Vec::new()});}
        content.edges.push(EdgeDef {id:EdgeId(0),from:LocationId(0),to:LocationId(1),minutes:30,hidden:false,encounter_rate:0,difficulty:0,opens:Opens::Reached(2)});
        content.floor_lives.push(FloorLifeDef {floor:2,weather:vec![(Weather::Clear,1000)],weather_note:String::new(),scarce:None,tempering_keys:Vec::new()});
        content.labyrinths.push(LabyrinthDef {name:"above".into(),floor:2,entrance:EdgeId(0),levels:vec![LevelDef {location:LocationId(1),stair:EdgeId(0),stair_difficulty:1,barred_by:None,describe:String::new(),holds:String::new()}]});
        assert_eq!(content.validate_integrity(),Ok(()));
        content.floors.retain(|floor|floor.number<=1);
        assert_eq!(content.validate_integrity(),Ok(()));
        assert!(Content::from_bytes(&content.to_bytes()).is_ok());
        let selected=content.clone();
        for malformed in 0..3 {
            let mut content=selected.clone();
            match malformed {0=>content.edges[0].opens=Opens::Reached(0),1=>content.floor_lives[0].floor=0,_=>content.labyrinths[0].floor=0}
            assert!(content.validate_integrity().unwrap_err().contains("floor number"));
        }
        content.edges[0].to=LocationId(9);
        assert!(content.validate_integrity().unwrap_err().contains("locations reference"));
    }

    #[test]
    fn selecting_fewer_players_retains_the_authored_friend_target() {
        let mut content=Content::empty("selected players");content.give_blank_background();
        content.locations.push(location());
        content.items.push(ItemKindDef {id:ItemKindId(0),name:"Practice weapon".into(),kind:ItemKind::Weapon,rarity:ItemRarity::Common,attack:1,defense:0,per_plus:1,max_plus:1,durability:1,heal:0,buy_price:0,sell_price:0,weapon_type:None,armor_slot:None});
        content.skills.push(SkillDef {id:SkillId(0),name:"combat".into()});
        content.names=(0..40).map(|index|format!("person {index}")).collect();
        content.population.count=40;content.population.friend_count=40;content.population.friend_min=2;content.population.friend_max=5;
        content.population.gender_weights=vec![(a2_base::Gender::Man,1)];
        content.tuning=TuningDef {xp_first_level:1000,xp_growth:1150,encounter_xp:1,rest_full_hp_minutes:1,last_attack_envy_divisor:1,player_upgrade_skill_divisor:1,conflicting_evidence_divisor:1,misinformation_trust_divisor:1,knowledge_sales_week_target:1,career_reviews:1,party_xp:vec![1000;6],xp_danger:(-3..=3).map(|level|(level,1000)).collect(),..TuningDef::default()};
        assert_eq!(content.validate_integrity(),Ok(()));
        content.population.count=6;
        assert_eq!(content.validate_integrity(),Ok(()));
        assert!(Content::from_bytes(&content.to_bytes()).is_ok());
        content.population.friend_min=6;
        assert!(content.validate_integrity().unwrap_err().contains("friend"));
    }

    #[test]
    fn condition_cycles_are_rejected_before_runtime_resolution() {
        let mut content=Content::empty("cycle");content.conditions.push(ConditionDef {id:ConditionId(0),name:"loop".into(),title:String::new(),slot:None,describe:String::new(),lasts_minutes:1,graded:false,modifiers:Vec::new(),in_a_fight:None,then:Some(ConditionId(0))});
        assert!(content.validate_integrity().unwrap_err().contains("cycle"));
        assert!(Content::from_bytes(&content.to_bytes()).is_err());
    }
}

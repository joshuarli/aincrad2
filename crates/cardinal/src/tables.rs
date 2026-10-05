use super::*;
use a2_content::{ItemKind, LocationKind, VerbKind};
use a2_sim::registry as content_registry;

struct Reader<'a> { source:&'a SourceNode, ids:&'a Ids }
impl Reader<'_> {
    fn node(&self)->&KdlNode {&self.source.node}
    fn n<T:TryFrom<i128>>(&self,name:&str)->Result<T> {
        T::try_from(number(self.node(),name).ok_or_else(||self.source.error(format!("missing integer {name}")))?).map_err(|_|self.source.error(format!("{name} is outside its valid range")))
    }
    fn opt_n<T:TryFrom<i128>+Default>(&self,name:&str)->Result<T> {
        match field(self.node(),name) {None=>Ok(T::default()),Some(child)=>T::try_from(integer(child,0).ok_or_else(||self.source.error(format!("{name} must be an integer")))?).map_err(|_|self.source.error(format!("invalid {name}")))}
    }
    fn s(&self,name:&str)->Result<String> {text(self.node(),name).ok_or_else(||self.source.error(format!("missing string {name}")))}
    fn b(&self,name:&str)->Result<bool> {
        match field(self.node(),name) {None=>Ok(false),Some(child)=>child.get(0).and_then(|value|value.as_bool()).ok_or_else(||self.source.error(format!("{name} must be boolean")))}
    }
    fn id(&self,category:&str,name:&str)->Result<u16> {{ let key=(category.to_owned(),name.to_owned());
        if self.ids.retired.contains(&key) && self.node().get("retired").and_then(|value|value.as_bool())!=Some(true) {return Err(self.source.error(format!("reference to retired {category} {name}")));}
        self.ids.values.get(&key).copied().ok_or_else(||self.source.error(format!("unknown {category} {name}"))) }}
    fn own(&self)->Result<u16> {self.ids.values.get(&(self.source.category().to_owned(),self.source.name()?.to_owned())).copied().ok_or_else(||self.source.error("unassigned entity"))}
    fn reference(&self,field:&str,category:&str)->Result<u16> {self.id(category,&self.s(field)?)}
    fn refs(&self,name:&str,category:&str)->Result<Vec<u16>> {
        match field(self.node(),name) {None=>Ok(Vec::new()),Some(child)=>child.entries().iter().map(|entry|{
            let name=entry.value().as_string().ok_or_else(||self.source.error(format!("{name} requires names")))?;self.id(category,name)
        }).collect()}
    }
    fn pm(&self,name:&str)->Result<a2_base::fixed::Permille> {let value:u16=self.n(name)?;if value>1000{return Err(self.source.error(format!("{name} must be 0..1000")));}Ok(a2_base::fixed::Permille::new(i32::from(value)))}
    fn considers(&self)->Result<Vec<WeightedConsideration>> {
        children(self.node()).iter().filter(|node|node.name().value()=="consider").map(|node|Ok(WeightedConsideration {
            consideration:a2_base::ids::ConsiderationId(self.id("consideration",string(node,0).ok_or_else(||self.source.error("consider requires a name"))?)?),
            gate:node.get("gate").and_then(|value|value.as_bool()).unwrap_or(false)
        })).collect()
    }
}
use a2_base::ids::*;
use a2_base::fixed::{Curve,Permille};

fn positional<T:TryFrom<i128>>(reader:&Reader<'_>,node:&KdlNode,index:usize)->Result<T> {
    T::try_from(integer(node,index).ok_or_else(||reader.source.error("missing integer argument"))?).map_err(|_|reader.source.error("integer argument out of range"))
}
fn property<T:TryFrom<i128>>(reader:&Reader<'_>,node:&KdlNode,name:&str)->Result<T> {
    T::try_from(node.get(name).and_then(|value|value.as_integer()).ok_or_else(||reader.source.error(format!("missing integer property {name}")))?).map_err(|_|reader.source.error(format!("property {name} out of range")))
}
fn property_string<'a>(reader:&Reader<'_>,node:&'a KdlNode,name:&str)->Result<&'a str> {
    node.get(name).and_then(|value|value.as_string()).ok_or_else(||reader.source.error(format!("missing string property {name}")))
}
fn typed(reader:&Reader<'_>,name:&str)->Result<FactType> {
    Ok(match name {"location"=>FactType::Location,"item"=>FactType::Item,"boss"=>FactType::Boss,"player"=>FactType::Player,"skill"=>FactType::Skill,"quest"=>FactType::Quest,"phase"=>FactType::Phase,"aspect"=>FactType::Aspect,"bool"=>FactType::Bool,"minutes"=>FactType::Minutes,"level"=>FactType::Level,"yield"=>FactType::Yield,"col"=>FactType::Col,"pattern"=>FactType::Pattern,"time"=>FactType::Time,"occupation"=>FactType::Occupation,"opinion"=>FactType::Opinion,"power"=>FactType::Power,"proficiency"=>FactType::Proficiency,_=>return Err(reader.source.error(format!("unknown fact type {name}")))})
}
fn registry(reader:&Reader<'_>,category:&str,name:String,refs:&mut Vec<String>)->Result<String> {
    if reader.node().get("retired").and_then(|value|value.as_bool())==Some(true) {return Ok(name);}
    if !content_registry::contains(category,&name) {return Err(reader.source.error(format!("unknown {category} function {name}")));}
    refs.push(name.clone());Ok(name)
}

fn quest_fact(reader:&Reader<'_>,nodes:&[SourceNode],node:&KdlNode)->Result<QuestFactDef> {
    let name=string(node,0).ok_or_else(||reader.source.error("teach requires a fact kind"))?;
    let kind=FactKindId(reader.id("fact",name)?);
    let definition=nodes.iter().find(|source|source.category()=="fact" && source.name().ok()==Some(name)).expect("resolved fact definition");
    let args=field(&definition.node,"args").map(|node|node.entries().iter().filter_map(|entry|entry.value().as_string()).collect::<Vec<_>>()).unwrap_or_default();
    let source=SourceNode {node:node.clone(),path:reader.source.path.clone(),line:reader.source.line};let r=Reader{source:&source,ids:reader.ids};
    let resolve=|key:&str,kind:Option<&&str>|->Result<u32>{
        if let Some(kind)=kind && matches!(*kind,"location"|"item"|"boss"|"skill"|"quest") {return Ok(u32::from(reader.id(kind,&r.s(key)?)?));}
        if kind.is_some(){r.n(key)}else{if field(node,key).is_some(){return Err(r.source.error("fact has no argument in this position"));}Ok(0)}
    };
    let mut seen=BTreeSet::new();
    for child in children(node){if !matches!(child.name().value(),"a"|"b") || !seen.insert(child.name().value()) || child.entries().len()!=1 || child.children().is_some(){return Err(r.source.error("teach only accepts single a and b argument values"));}}
    Ok(QuestFactDef{kind,a:resolve("a",args.first())?,b:resolve("b",args.get(1))?})
}

pub(super) fn compile(nodes:&[SourceNode],ids:&Ids,pack:&mut Content)->Result<()> {
    for (category,name) in &ids.retired {
        let id=ids.values[&(category.clone(),name.clone())];
        pack.retired.push(match category.as_str() {
            "location"=>RetiredId::Location(LocationId(id)),
            "edge"=>RetiredId::Edge(EdgeId(id)),
            "monster"=>RetiredId::Monster(MonsterId(id)),
            "encounter-table"=>RetiredId::EncounterTable(EncounterTableId(id)),
            "pattern"=>RetiredId::Pattern(PatternId(id)),
            "strike"=>RetiredId::Strike(StrikeId(id)),
            "boss"=>RetiredId::Boss(BossId(id)),
            "item"=>RetiredId::Item(ItemKindId(id)),
            "vendor"=>RetiredId::Vendor(VendorId(id)),
            "quest"=>RetiredId::Quest(QuestId(id)),
            "skill"=>RetiredId::Skill(SkillId(id)),
            "fact"=>RetiredId::Fact(FactKindId(id)),
            "trait"=>RetiredId::Trait(TraitId(id)),
            "drift"=>RetiredId::Drift(DriftRuleId(id)),
            "curve"=>RetiredId::Curve(CurveId(id)),
            "consideration"=>RetiredId::Consideration(ConsiderationId(id)),
            "career"=>RetiredId::Career(CareerId(id)),
            "goal"=>RetiredId::Goal(GoalKindId(id)),
            "method"=>RetiredId::Method(MethodId(id)),
            "verb"=>RetiredId::Verb(VerbId(id)),
            "rel-rule"=>RetiredId::RelRule(RelRuleId(id)),
            "memory"=>RetiredId::Memory(MemoryKindId(id)),
            "chronicle"=>RetiredId::Chronicle(ChronicleKindId(id)),
            "storylet"=>RetiredId::Storylet(StoryletId(id)),
            "name"=>RetiredId::Name(NameId(id)),
            _=>return Err(miette!("unknown retired category {category}")),
        });
    }
    pack.retired.sort();
    for source in nodes {
        let r=Reader{source,ids};let node=r.node();let name=||source.name().map(str::to_owned);
        match source.category() {
            "tuning"=>{
                macro_rules! tune {($($field:ident),* $(,)?)=>{$(pack.tuning.$field=r.n(stringify!($field).replace('_',"-").as_str())?;)*};}
                tune!(hp_base,hp_per_level,attack_per_level,defense_per_level,proficiency_attack_divisor,xp_per_level,discovery_xp,combat_exchanges,variance_min,variance_max,durability_per_encounter,hunt_fatigue,explore_fatigue,travel_fatigue,fatigue_penalty_at,fatigue_attack_multiplier,rest_fatigue_per_hour,rest_full_hp_minutes,inn_stay_minutes,explore_minutes,upgrade_minutes,repair_minutes,write_guide_minutes,copy_guide_minutes,max_episode_minutes,potion_heal,npc_success_multiplier,npc_upgrade_fee,npc_repair_fee,player_repair_fee,combat_skill_gain,searching_skill_gain,smithing_skill_gain,boss_surprise_multiplier,boss_reset_minutes,career_margin,method_margin,trait_drift_limit,confidence_tell,belief_limit,relationship_limit,gossip_facts,default_retreat_below,default_potion_below,raid_min_level,raid_min_size,career_reviews,assumption_confidence,emergency_hp,emergency_fatigue,offer_threshold,proposal_threshold,obligation_base,obligation_loyalty_weight,obligation_relationship_weight,offer_trait_threshold,raid_grace_minutes,boss_surprise_exchanges,hop_decay,relationship_familiarity_decay,relationship_trust_decay,relationship_affinity_decay,saved_hp_threshold,last_attack_envy_divisor,significance_rarity_bonus,significance_participant_weight,significance_reversal_bonus,narrow_survival_hp_threshold,wealth_loss_threshold,trait_drift_significance,knowledge_sales_week_target,player_upgrade_success_base,player_upgrade_skill_divisor,smithing_success_gain_multiplier,conflicting_evidence_divisor,misinformation_trust_divisor,encounter_group_danger_after,encounter_group_danger_cap);
                for child in children(node) {match child.name().value(){"xp-danger"=>pack.tuning.xp_danger.push((positional(&r,child,0)?,positional(&r,child,1)?)),"party-xp"=>pack.tuning.party_xp=child.entries().iter().map(|entry|u16::try_from(entry.value().as_integer().ok_or_else(||source.error("party-xp requires integers"))?).map_err(|_|source.error("party-xp outside range"))).collect::<Result<_>>()?,_=>{}}}
            }
            "population"=>{
                pack.population=PopulationDef {count:r.n("count")?,beta_count:r.n("beta-count")?,start:LocationId(r.reference("start","location")?),start_minute:r.n("start-minute")?,wallet:r.n("wallet")?,weapon:ItemKindId(r.reference("weapon","item")?),potion:ItemKindId(r.reference("potion","item")?),potion_count:r.n("potion-count")?,combat_skill:SkillId(r.reference("combat-skill","skill")?),friend_count:r.n("friend-count")?,friend_min:r.n("friend-min")?,friend_max:r.n("friend-max")?,trait_ranges:Vec::new(),beta_trait_ranges:Vec::new()};
                for child in children(node) {if matches!(child.name().value(),"trait"|"beta-trait") {let tuple=(TraitId(r.id("trait",string(child,0).ok_or_else(||source.error("missing trait name"))?)?),positional(&r,child,1)?,positional(&r,child,2)?,positional(&r,child,3)?);if child.name().value()=="trait" {pack.population.trait_ranges.push(tuple)} else {pack.population.beta_trait_ranges.push(tuple)}}}
            }
            "name"=>pack.names.push(name()?),
            "location"=>{
                let kind=match r.s("kind")?.as_str(){"town"=>LocationKind::Town,"village"=>LocationKind::Village,"field"=>LocationKind::Field,"labyrinth"=>LocationKind::Labyrinth,"boss"=>LocationKind::Boss,_=>return Err(source.error("unknown location kind"))};
                let table=text(node,"encounter-table").map(|name|r.id("encounter-table",&name).map(EncounterTableId)).transpose()?;
                let sessions=children(node).iter().filter(|node|node.name().value()=="tavern-session").map(|node|Ok((positional(&r,node,0)?,positional(&r,node,1)?))).collect::<Result<_>>()?;
                pack.locations.push(LocationDef{id:LocationId(r.own()?),name:name()?,kind,safe:r.b("safe")?,level_min:r.opt_n("level-min")?,level_max:r.opt_n("level-max")?,hidden:r.b("hidden")?,difficulty:r.opt_n("difficulty")?,inn_price:r.opt_n("inn-price")?,encounter_table:table,encounters_per_hour:r.opt_n("encounters-per-hour")?,spawn_pool:r.opt_n("spawn-pool")?,respawn_per_hour:r.opt_n("respawn-per-hour")?,tavern_sessions:sessions,monument:r.b("monument")?});
            }
            "edge"=>pack.edges.push(EdgeDef{id:EdgeId(r.own()?),from:LocationId(r.reference("from","location")?),to:LocationId(r.reference("to","location")?),minutes:r.n("minutes")?,hidden:r.b("hidden")?,encounter_rate:r.n("encounter-rate")?}),
            "monster"=>{
                let drops=children(node).iter().filter(|node|node.name().value()=="drop").map(|node|{let chance:u16=property(&r,node,"chance")?;if chance>1000{return Err(source.error("drop chance outside 0..1000"));}Ok(DropDef{item:ItemKindId(r.id("item",string(node,0).ok_or_else(||source.error("drop needs item"))?)?),chance:Permille::new(i32::from(chance)),quantity:property(&r,node,"quantity")?})}).collect::<Result<_>>()?;
                pack.monsters.push(MonsterDef{id:MonsterId(r.own()?),name:name()?,level:r.n("level")?,hp:r.n("hp")?,attack:r.n("attack")?,defense:r.n("defense")?,col_min:r.n("col-min")?,col_max:r.n("col-max")?,drops});
            }
            "encounter-table"=>{let groups=children(node).iter().filter(|node|node.name().value()=="group").map(|node|Ok(EncounterGroupDef{monster:MonsterId(r.id("monster",string(node,0).ok_or_else(||source.error("group requires monster"))?)?),count:property(&r,node,"count")?,weight:property(&r,node,"weight")?})).collect::<Result<_>>()?;pack.encounter_tables.push(EncounterTableDef{id:EncounterTableId(r.own()?),name:name()?,groups});}
            "pattern"=>pack.patterns.push(PatternDef{id:PatternId(r.own()?),name:name()?}),
            "strike"=>{
                let names=|field:&str|children(node).iter().filter(|child|child.name().value()==field).map(|child|string(child,0).ok_or_else(||source.error(format!("{field} requires a name")))).collect::<Result<Vec<_>>>();
                let weapons=names("weapon")?.into_iter().map(|weapon|r.id("item",weapon).map(ItemKindId)).collect::<Result<_>>()?;
                let monsters=names("monster")?.into_iter().map(|monster|r.id("monster",monster).map(MonsterId)).collect::<Result<_>>()?;
                let patterns=children(node).iter().filter(|child|child.name().value()=="pattern").map(|child|Ok(StrikePatternDef{pattern:PatternId(r.id("pattern",string(child,0).ok_or_else(||source.error("pattern requires a name"))?)?),intro:property_string(&r,child,"intro")?.to_owned()})).collect::<Result<_>>()?;
                let verbs=|child:&KdlNode|child.entries().iter().filter(|entry|entry.name().is_none()).map(|entry|entry.value().as_string().map(str::to_owned).ok_or_else(||source.error("verbs must be strings"))).collect::<Result<Vec<_>>>();
                let tiers=children(node).iter().filter(|child|child.name().value()=="tier").map(|child|{
                    let up_to=child.get("up-to").map(|_|property::<u16>(&r,child,"up-to")).transpose()?.map(|value|if value>1000{Err(source.error("tier up-to is a share of health in 0..1000")) }else{Ok(Permille::new(i32::from(value)))}).transpose()?;
                    Ok(StrikeTierDef{up_to,verbs:verbs(child)?})
                }).collect::<Result<_>>()?;
                let finishers=children(node).iter().filter(|child|child.name().value()=="finisher").map(verbs).collect::<Result<Vec<_>>>()?.concat();
                pack.strikes.push(StrikeDef{id:StrikeId(r.own()?),name:name()?,weapons,monsters,patterns,tiers,finishers});
            }
            "boss"=>{
                let phases=children(node).iter().filter(|node|node.name().value()=="phase").map(|node|{let below:u16=property(&r,node,"below-hp")?;if below>1000{return Err(source.error("phase threshold outside range"));}Ok(BossPhaseDef{below_hp:Permille::new(i32::from(below)),pattern:PatternId(r.id("pattern",property_string(&r,node,"pattern")?)?),hp:property(&r,node,"hp")?,attack:property(&r,node,"attack")?,targets:property(&r,node,"targets")?})}).collect::<Result<_>>()?;
                pack.bosses.push(BossDef{id:BossId(r.own()?),name:name()?,location:LocationId(r.reference("location","location")?),phases,sentinel:MonsterId(r.reference("sentinel","monster")?),reward:ItemKindId(r.reference("reward","item")?),recommended_power:r.n("recommended-power")?});
            }
            "item"=>{
                let kind=match r.s("kind")?.as_str(){"material"=>ItemKind::Material,"weapon"=>ItemKind::Weapon,"armor"=>ItemKind::Armor,"consumable"=>ItemKind::Consumable,"page"=>ItemKind::Page,"guide"=>ItemKind::Guide,_=>return Err(source.error("unknown item kind"))};
                let rarity=match r.s("rarity")?.as_str(){"poor"=>ItemRarity::Poor,"common"=>ItemRarity::Common,"uncommon"=>ItemRarity::Uncommon,"rare"=>ItemRarity::Rare,"epic"=>ItemRarity::Epic,"legendary"=>ItemRarity::Legendary,_=>return Err(source.error("unknown item rarity"))};
                pack.items.push(ItemKindDef{id:ItemKindId(r.own()?),name:name()?,kind,rarity,attack:r.opt_n("attack")?,defense:r.opt_n("defense")?,per_plus:r.opt_n("per-plus")?,max_plus:r.opt_n("max-plus")?,durability:r.opt_n("durability")?,heal:r.opt_n("heal")?,buy_price:r.n("buy-price")?,sell_price:r.n("sell-price")?});
            }
            "upgrade"=>{let needs=children(node).iter().filter(|node|node.name().value()=="needs").map(|node|Ok((ItemKindId(r.id("item",string(node,0).ok_or_else(||source.error("needs requires item"))?)?),positional(&r,node,1)?))).collect::<Result<_>>()?;pack.upgrades.push(UpgradeDef{plus:positional(&r,node,0)?,needs,base_success:r.pm("base-success")?});}
            "vendor"=>{let stock=children(node).iter().filter(|node|node.name().value()=="stock").map(|node|Ok(VendorStockDef{item:ItemKindId(r.id("item",string(node,0).ok_or_else(||source.error("stock requires item"))?)?),price:property(&r,node,"price")?})).collect::<Result<_>>()?;pack.vendors.push(VendorDef{id:VendorId(r.own()?),name:name()?,location:LocationId(r.reference("location","location")?),smith:r.b("smith")?,stock});}
            "quest"=>pack.quests.push(QuestDef{id:QuestId(r.own()?),name:name()?,location:LocationId(r.reference("location","location")?),needs:ItemKindId(r.reference("needs","item")?),quantity:r.n("quantity")?,reward:ItemKindId(r.reference("reward","item")?),teaches:children(node).iter().filter(|child|child.name().value()=="teach").map(|child|quest_fact(&r,nodes,child)).collect::<Result<_>>()?}),
            "skill"=>pack.skills.push(SkillDef{id:SkillId(r.own()?),name:name()?}),
            "fact"=>{
                let args=field(node,"args").map(|node|node.entries().iter().map(|entry|typed(&r,entry.value().as_string().ok_or_else(||source.error("fact args need types"))?)).collect::<Result<Vec<_>>>()).transpose()?.unwrap_or_default();
                let truth=r.s("truth")?;let truth=if truth=="none"{None}else{Some(registry(&r,"truth",truth,&mut pack.registry_refs.truths)?)};
                pack.facts.push(FactKindDef{id:FactKindId(r.own()?),name:name()?,args,value:typed(&r,&r.s("value")?)?,secrecy:r.pm("secrecy")?,news:r.pm("news")?,decay_per_day:r.n("decay-per-day")?,price:r.n("price")?,lie_allowed:r.b("lie-allowed")?,truth,track:r.b("track")?,floor:r.n("floor")?,cap:r.n("cap")?});
            }
            "trait"=>pack.traits.push(TraitDef{id:TraitId(r.own()?),name:name()?}),
            "drift"=>{let changes=children(node).iter().filter(|node|node.name().value()=="trait").map(|node|Ok((TraitId(r.id("trait",string(node,0).ok_or_else(||source.error("drift trait needs name"))?)?),positional(&r,node,1)?))).collect::<Result<_>>()?;pack.drift.push(DriftRuleDef{id:DriftRuleId(r.own()?),name:name()?,changes});}
            "curve"=>{let points=children(node).iter().filter(|node|node.name().value()=="point").map(|node|Ok((positional(&r,node,0)?,positional(&r,node,1)?))).collect::<Result<Vec<_>>>()?;let curve=Curve::new(&points).ok_or_else(||source.error("curve needs 2..8 points with strictly ascending x"))?;pack.curves.push(CurveDef{id:CurveId(r.own()?),name:name()?,curve});}
            "consideration"=>{let input=registry(&r,"input",r.s("input")?,&mut pack.registry_refs.inputs)?;
                let authored_argument=text(node,"argument");
                let argument=match input.as_str() {
                    "trait"=>Some(ConsiderationArgument::Trait(TraitId(r.id("trait",authored_argument.as_deref().ok_or_else(||source.error("trait input requires a trait argument"))?)?))),
                    "proficiency"|"can-slot"|"slot-switch-cost"=>Some(ConsiderationArgument::Skill(SkillId(r.id("skill",authored_argument.as_deref().ok_or_else(||source.error("skill input requires a skill argument"))?)?))),
                    "knows-location"|"believed-zone-danger"=>Some(ConsiderationArgument::Location(LocationId(r.id("location",authored_argument.as_deref().ok_or_else(||source.error("location input requires a location argument"))?)?))),
                    "friends-in-occupation"=>Some(ConsiderationArgument::Career(CareerId(r.id("career",authored_argument.as_deref().ok_or_else(||source.error("occupation input requires a career argument"))?)?))),
                    _=>{if authored_argument.is_some(){return Err(source.error(format!("input {input} does not accept an argument")));}None}
                };
                pack.considerations.push(ConsiderationDef{id:ConsiderationId(r.own()?),name:name()?,input,argument,curve:CurveId(r.reference("curve","curve")?),weight:r.n("weight")?});}
            "career"=>{let goals=children(node).iter().filter(|node|node.name().value()=="goal").map(|node|Ok((GoalKindId(r.id("goal",string(node,0).ok_or_else(||source.error("career goal requires name"))?)?),property(&r,node,"weight")?))).collect::<Result<_>>()?;pack.careers.push(CareerDef{id:CareerId(r.own()?),name:name()?,slot:text(node,"slot").map(|name|r.id("skill",&name).map(SkillId)).transpose()?,goals,considerations:r.considers()?});}
            "goal"=>{let complete=registry(&r,"condition",r.s("complete")?,&mut pack.registry_refs.conditions)?;pack.goals.push(GoalDef{id:GoalKindId(r.own()?),name:name()?,complete,abandon_after_failures:r.n("abandon-after-failures")?,abandon_if:children(node).iter().filter(|node|node.name().value()=="abandon-if").map(|node|Ok(GoalAbandonDef{condition:registry(&r,"condition",string(node,0).ok_or_else(||source.error("abandon-if requires a condition"))?.to_owned(),&mut pack.registry_refs.conditions)?,days:property(&r,node,"days")?})).collect::<Result<_>>()?,methods:r.refs("methods","method")?.into_iter().map(MethodId).collect()});}
            "method"=>{let mut steps=Vec::new();for step in children(node).iter().filter(|node|node.name().value()=="step") {let operator=string(step,0).ok_or_else(||source.error("step needs operator"))?;let kind=step.get("kind").and_then(|value|value.as_string());if kind!=Some("subgoal") && operator!="attend" && source.node.get("retired").and_then(|value|value.as_bool())!=Some(true) {
                    if a2_sim::agent::METHOD_OPERATORS.binary_search(&operator).is_err(){return Err(source.error(format!("unsupported method operator {operator}")));}
                    if let Some(argument)=step.get("argument").and_then(|value|value.as_string()) && !a2_sim::agent::valid_method_argument(operator,argument){return Err(source.error(format!("unsupported {operator} argument {argument}")));}
                }
                let operator=if kind==Some("subgoal"){StepOperator::Subgoal(GoalKindId(r.id("goal",operator)?))}else if operator=="attend"{StepOperator::Attend}else{StepOperator::Verb(VerbId(r.id("verb",operator)?))};let selector=step.get("selector").and_then(|value|value.as_string()).map(|name|registry(&r,"selector",name.to_owned(),&mut pack.registry_refs.selectors)).transpose()?;let argument=step.get("argument").and_then(|value|value.as_string()).map(str::to_owned);let until=step.get("until").and_then(|value|value.as_string()).map(|name|registry(&r,"condition",name.to_owned(),&mut pack.registry_refs.conditions)).transpose()?;if until.is_some() && !matches!(operator,StepOperator::Verb(id) if nodes.iter().find(|source|source.category()=="verb" && ids.values.get(&("verb".to_owned(),source.name().expect("assigned verb name").to_owned()))==Some(&id.0)).is_some_and(|source|text(&source.node,"kind").as_deref()==Some("action"))) {return Err(source.error("until can only repeat a time-consuming action"));}
                steps.push(StepDef{operator,selector,argument,until});}pack.methods.push(MethodDef{id:MethodId(r.own()?),name:name()?,goal:GoalKindId(r.reference("for","goal")?),min_minutes:r.n("min-minutes")?,considerations:r.considers()?,steps});}
            "verb"=>{let kind=match r.s("kind")?.as_str(){"action"=>VerbKind::Action,"act"=>VerbKind::Act,_=>return Err(source.error("invalid verb kind"))};let resolver=registry(&r,"resolver",r.s("resolver")?,&mut pack.registry_refs.resolvers)?;pack.verbs.push(VerbDef{id:VerbId(r.own()?),name:name()?,kind,resolver,describe:r.s("describe")?,min_minutes:r.n("min-minutes")?,max_minutes:r.n("max-minutes")?,fatigue_per_hour:r.n("fatigue-per-hour")?,learns:r.refs("learns","fact")?.into_iter().map(FactKindId).collect(),chronicles:r.refs("chronicle","chronicle")?.into_iter().map(ChronicleKindId).collect()});}
            "rel-rule"=>pack.rel_rules.push(RelRuleDef{id:RelRuleId(r.own()?),name:name()?,trust:r.opt_n("trust")?,affinity:r.opt_n("affinity")?,respect:r.opt_n("respect")?,familiarity:r.opt_n("familiarity")?,memory:r.b("memory")?}),
            "memory"=>pack.memory_kinds.push(MemoryKindDef{id:MemoryKindId(r.own()?),name:name()?}),
            "commitment"=>pack.commitment_kinds.push(CommitmentKindDef{name:name()?,grace_minutes:r.n("grace-minutes")?,significance:r.n("significance")?}),
            "chronicle"=>pack.chronicle_kinds.push(ChronicleKindDef{id:ChronicleKindId(r.own()?),name:name()?,significance:r.n("significance")?,template:r.s("template")?,magnitude_curve:text(node,"magnitude-curve").map(|name|r.id("curve",&name).map(CurveId)).transpose()?}),
            "template"=>pack.templates.push(TemplateDef{name:name()?,text:r.s("text")?}),
            "storylet"=>{
                let kind=match r.s("kind")?.as_str(){"offer"=>StoryletKind::Offer,"observe"=>StoryletKind::Observe,_=>return Err(source.error("storylet kind must be offer or observe"))};
                let mut roles=Vec::new();for role in children(node).iter().filter(|node|node.name().value()=="role") {let selector=registry(&r,"selector",property_string(&r,role,"from")?.to_owned(),&mut pack.registry_refs.selectors)?;let requires=children(role).iter().filter(|node|node.name().value()=="require").map(|node|registry(&r,"predicate",string(node,0).ok_or_else(||source.error("require needs predicate"))?.to_owned(),&mut pack.registry_refs.predicates)).collect::<Result<_>>()?;roles.push(StoryletRoleDef{name:string(role,0).ok_or_else(||source.error("role requires name"))?.to_owned(),selector,requires});}
                let requires=children(node).iter().filter(|node|node.name().value()=="require").map(|node|registry(&r,"predicate",string(node,0).ok_or_else(||source.error("require needs predicate"))?.to_owned(),&mut pack.registry_refs.predicates)).collect::<Result<_>>()?;
                pack.storylets.push(StoryletDef{id:StoryletId(r.own()?),name:name()?,kind,anchor:r.s("anchor")?,roles,requires,considerations:r.considers()?,verb:text(node,"verb").map(|name|r.id("verb",&name).map(VerbId)).transpose()?,offer:text(node,"offer").map(|value|match value.as_str(){"invite-party"=>Ok(OfferKind::InviteParty),"share-facts"=>Ok(OfferKind::ShareFacts),"sell-fact"=>Ok(OfferKind::SellFact),"sell-materials"=>Ok(OfferKind::SellMaterials),"ask-materials"=>Ok(OfferKind::AskMaterials),"meet"=>Ok(OfferKind::Meet),"ask-escort"=>Ok(OfferKind::AskEscort),"commission"=>Ok(OfferKind::Commission),"raid-signup"=>Ok(OfferKind::RaidSignup),"friend"=>Ok(OfferKind::Friend),"announce-raid"=>Ok(OfferKind::AnnounceRaid),_=>Err(source.error("unknown offer kind"))}).transpose()?,window_minutes:r.opt_n("window-minutes")?,quantity:r.opt_n("quantity")?,price_multiplier:r.opt_n("price-multiplier")?,base_price:r.opt_n("base-price")?,weight:r.n("weight")?,cooldown_minutes:r.n("cooldown-minutes")?,present:r.s("present")?});
            }
            "beta-fact"=>{
                let kind=FactKindId(r.id("fact",string(node,0).ok_or_else(||source.error("beta-fact needs kind"))?)?);
                let def=nodes.iter().find(|node|node.category()=="fact" && node.name().ok()==string(r.node(),0)).expect("resolved fact");
                let fr=Reader{source:def,ids};let argtypes=field(&def.node,"args").map(|node|node.entries().iter().filter_map(|entry|entry.value().as_string()).collect::<Vec<_>>()).unwrap_or_default();
                let resolve=|key:&str,kind:Option<&&str>|->Result<u32>{if let Some(ty)=kind && matches!(*ty,"location"|"item"|"boss"|"skill"|"quest") {return Ok(u32::from(r.id(ty,&r.s(key)?)?));}r.opt_n(key)};
                let value=if fr.s("value")?=="pattern" {i32::from(r.reference("value","pattern")?)}else{r.n("value")?};
                pack.beta_pack.push(BetaFactDef{kind,a:resolve("a",argtypes.first())?,b:resolve("b",argtypes.get(1))?,value,confidence:r.pm("confidence")?,stale:r.b("stale")?});
            }
            _=>return Err(source.error("unsupported category")),
        }
    }
    macro_rules! sort {($($field:ident),*)=>{$(pack.$field.sort_by_key(|def|def.id);)*};}
    sort!(locations,edges,monsters,encounter_tables,patterns,strikes,bosses,items,vendors,quests,skills,facts,traits,drift,curves,considerations,careers,goals,methods,verbs,rel_rules,memory_kinds,chronicle_kinds,storylets);
    for refs in [&mut pack.registry_refs.inputs,&mut pack.registry_refs.selectors,&mut pack.registry_refs.conditions,&mut pack.registry_refs.predicates,&mut pack.registry_refs.resolvers,&mut pack.registry_refs.truths] {refs.sort();refs.dedup();}
    pack.names.sort_by_key(|name|ids.values[&("name".to_owned(),name.clone())]);
    pack.upgrades.sort_by_key(|def|def.plus);
    Ok(())
}

// Warnings are author-facing diagnostics; they never become simulation state.
#[allow(clippy::print_stderr)]
fn warning(source:&SourceNode,message:impl std::fmt::Display) {
    eprintln!("{}:{}: warning: {message}",source.path,source.line);
}

pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    let fail=|message:&str|nodes.first().map_or_else(||miette!("content: {message}"),|source|source.error(message));
    if nodes.iter().filter(|source|source.category()=="tuning").count()!=1 {return Err(fail("exactly one tuning block is required"));}
    if nodes.iter().filter(|source|source.category()=="population").count()!=1 {return Err(fail("exactly one population block is required"));}
    for source in nodes {validate_fields(source)?;}
    macro_rules! dense {($($field:ident),*)=>{$(for (index,def) in pack.$field.iter().enumerate(){if def.id.index()!=index{return Err(fail(concat!(stringify!($field)," IDs must form a dense table")));}})*};}
    dense!(locations,edges,monsters,encounter_tables,patterns,strikes,bosses,items,vendors,quests,skills,facts,traits,drift,curves,considerations,careers,goals,methods,verbs,rel_rules,memory_kinds,chronicle_kinds,storylets);
    validate_strikes(nodes,pack)?;
    for rule in pack.rel_rules.iter().filter(|rule|rule.memory && !pack.is_retired(rule.id)) {
        if !pack.memory_kinds.iter().any(|memory|memory.name==rule.name && !pack.is_retired(memory.id)) {
            let source=nodes.iter().find(|source|source.category()=="rel-rule" && source.name().ok()==Some(rule.name.as_str())).expect("compiled relationship rule source");
            return Err(source.error(format!("missing active memory kind {}",rule.name)));
        }
    }
    if pack.population.count==0 || pack.population.beta_count>pack.population.count || pack.names.iter().enumerate().filter(|(index,_)|!pack.is_retired(NameId(u16::try_from(*index).expect("name IDs fit")))).count()<usize::from(pack.population.count) {let source=nodes.iter().find(|source|source.category()=="population").expect("validated population source");return Err(source.error("population and names do not match"));}
    if pack.population.friend_min<2 || pack.population.friend_min>pack.population.friend_max || pack.population.friend_max>6 || pack.population.friend_count>pack.population.count {return Err(fail("invalid friend group distribution"));}
    if pack.population.trait_ranges.len()!=pack.traits.iter().filter(|def|!pack.is_retired(def.id)).count() {return Err(fail("every trait needs a population distribution"));}
    for (_,min,mode,max) in pack.population.trait_ranges.iter().chain(&pack.population.beta_trait_ranges) {if min>mode || mode>max || *max>1000{return Err(fail("trait ranges require min <= mode <= max <= 1000"));}}
    let tuning=&pack.tuning;
    for (name,value) in [("player-upgrade-skill-divisor",tuning.player_upgrade_skill_divisor),("conflicting-evidence-divisor",tuning.conflicting_evidence_divisor),("misinformation-trust-divisor",tuning.misinformation_trust_divisor)] {
        if value==0 {
            let source=nodes.iter().find(|source|source.category()=="tuning").expect("validated tuning source");
            return Err(source.error(format!("{name} must be positive")));
        }
    }
    if tuning.proficiency_attack_divisor==0 || tuning.xp_per_level==0 || tuning.combat_exchanges==0 || tuning.rest_full_hp_minutes==0 || tuning.last_attack_envy_divisor==0 || tuning.career_reviews==0 {return Err(fail("tuning divisors and episode limits must be positive"));}
    // Recovery must leave enough fatigue budget for the smallest permitted hunt, or preparation never finishes.
    if tuning.hunt_fatigue>0 && tuning.hunt_fatigue>tuning.emergency_fatigue.min(tuning.fatigue_penalty_at) {
        let source=nodes.iter().find(|source|source.category()=="tuning").expect("validated tuning source");
        return Err(source.error("hunt-fatigue must permit one full hour within emergency-fatigue and fatigue-penalty-at"));
    }
    if tuning.narrow_survival_hp_threshold>1000 || tuning.wealth_loss_threshold>1000 || tuning.knowledge_sales_week_target==0 {
        let source=nodes.iter().find(|source|source.category()=="tuning").expect("validated tuning source");
        return Err(source.error("shock thresholds must be within 0..1000 and weekly knowledge sales target must be positive"));
    }
    if tuning.variance_min>tuning.variance_max || tuning.variance_min==0 || tuning.party_xp.len()!=6 || tuning.xp_danger.len()!=7 || tuning.xp_danger.windows(2).any(|w|w[0].0>=w[1].0) {return Err(fail("invalid combat variance or progression table"));}
    let start=pack.population.start.index();if start>=pack.locations.len() || !pack.locations[start].safe {return Err(fail("start must be a safe location"));}
    let mut reachable=BTreeSet::from([pack.population.start]);loop {let previous=reachable.len();for edge in pack.edges.iter().filter(|def|!pack.is_retired(def.id)) {if edge.minutes==0{return Err(fail("edge duration must be positive"));}
        if reachable.contains(&edge.from){reachable.insert(edge.to);}
        if reachable.contains(&edge.to){reachable.insert(edge.from);}}
        if previous==reachable.len(){break;}}
    if reachable.len()!=pack.locations.iter().filter(|def|!pack.is_retired(def.id)).count() {return Err(fail("location graph is disconnected from the start"));}
    for location in pack.locations.iter().filter(|def|!pack.is_retired(def.id)) {
        if location.level_min>location.level_max{return Err(fail("invalid location level band"));}
        if matches!(location.kind,LocationKind::Field|LocationKind::Labyrinth) && (location.encounter_table.is_none() || location.spawn_pool==0 || location.encounters_per_hour==0) {return Err(fail("dangerous locations need encounters and a finite spawn pool"));}
        if let Some(table)=location.encounter_table {
            let mut seen=BTreeSet::new();
            for group in &pack.encounter_tables[table.index()].groups {
                let monster=&pack.monsters[group.monster.index()];
                if seen.insert(monster.id) && (monster.level<location.level_min || monster.level>location.level_max) {
                    let source=nodes.iter().find(|source|source.category()=="location" && source.name().ok()==Some(location.name.as_str())).expect("compiled location source");
                    warning(source,format!("monster {} level {} is outside {} level band {}..{}",monster.name,monster.level,location.name,location.level_min,location.level_max));
                }
            }
        }
        for (start,end) in &location.tavern_sessions {if start>=end || *end>1440{return Err(fail("invalid tavern session"));}}
    }
    // Removing the preceding tier must disconnect every deeper labyrinth tier.
    let labyrinth:Vec<_>=pack.locations.iter().filter(|location|location.kind==LocationKind::Labyrinth && !pack.is_retired(location.id)).collect();
    for pair in labyrinth.windows(2) {
        let blocked=pair[0].id;let target=pair[1].id;let mut visited=BTreeSet::from([pack.population.start]);loop {let previous=visited.len();for edge in pack.edges.iter().filter(|def|!pack.is_retired(def.id)) {if edge.from==blocked || edge.to==blocked {continue;}
        if visited.contains(&edge.from){visited.insert(edge.to);}
        if visited.contains(&edge.to){visited.insert(edge.from);}}
        if visited.len()==previous {break;}}
        if visited.contains(&target) {return Err(fail("labyrinth tiers must be reachable only through their preceding tier"));}
    }
    for table in pack.encounter_tables.iter().filter(|def|!pack.is_retired(def.id)) {if table.groups.is_empty() || table.groups.iter().any(|group|group.weight==0 || group.count==0 || group.count>4){return Err(fail("encounter groups require positive weights and 1..4 monsters"));}}
    for item in pack.items.iter().filter(|def|!pack.is_retired(def.id)) {match item.kind {
        ItemKind::Weapon if item.attack==0 || item.durability==0 || item.max_plus==0=>return Err(fail("weapons require positive attack, durability and max-plus")),
        ItemKind::Armor if item.defense==0=>return Err(fail("armor requires positive defense")),
        ItemKind::Consumable if item.heal==0=>return Err(fail("consumables require positive healing")),_=>{}
    }}
    for monster in pack.monsters.iter().filter(|def|!pack.is_retired(def.id)) {if monster.hp==0 || monster.level==0 || monster.col_min>monster.col_max {return Err(fail("invalid monster body or currency range"));}}
    for boss in pack.bosses.iter().filter(|def|!pack.is_retired(def.id)) {if boss.phases.is_empty() || !reachable.contains(&boss.location) || pack.locations[boss.location.index()].kind!=LocationKind::Boss{return Err(fail("boss needs phases and a reachable boss room"));}
        if boss.phases.windows(2).any(|w|w[0].below_hp<=w[1].below_hp) || boss.phases.iter().any(|phase|phase.hp==0 || phase.targets==0){return Err(fail("boss phases require descending thresholds and positive bodies"));}}
    for goal in pack.goals.iter().filter(|def|!pack.is_retired(def.id)) {if goal.methods.is_empty(){return Err(fail("every goal needs at least one method"));}
        if goal.abandon_if.len()>256 || goal.abandon_if.iter().map(|condition|&condition.condition).collect::<BTreeSet<_>>().len()!=goal.abandon_if.len(){return Err(fail("goal abandonment conditions must be distinct and fit their index"));}for method in &goal.methods{if pack.methods[method.index()].goal!=goal.id{return Err(fail("goal method references a different goal"));}}}
    for method in pack.methods.iter().filter(|def|!pack.is_retired(def.id)) {
        let source=nodes.iter().find(|source|source.category()=="method" && source.name().ok()==Some(method.name.as_str())).expect("compiled method source");
        if method.steps.is_empty(){return Err(source.error("methods need steps"));}
        let limit=a2_sim::agent::MAX_INTENTION_STEPS;
        if method.steps.len()>limit{return Err(source.error(format!("authored steps exceed {limit}")));}
        let mut expanded=0;
        for step in &method.steps {
            if let StepOperator::Subgoal(goal)=step.operator {
                let mut largest_child=0;
                for child in &pack.goals[goal.index()].methods {
                    let child=&pack.methods[child.index()];
                    if child.steps.iter().any(|step|matches!(step.operator,StepOperator::Subgoal(_))){return Err(source.error("method subgoal depth exceeds one"));}
                    largest_child=largest_child.max(child.steps.len());
                }
                expanded+=largest_child;
            } else {expanded+=1;}
        }
        if expanded>limit{return Err(source.error(format!("expanded steps exceed {limit}")));}
    }
    if pack.upgrades.windows(2).any(|pair|pair[0].plus>=pair[1].plus) || pack.upgrades.iter().any(|upgrade|upgrade.plus==0 || upgrade.needs.is_empty() || upgrade.needs.iter().any(|(_,quantity)|*quantity==0)) {return Err(fail("upgrades need distinct positive targets and materials"));}
    for verb in pack.verbs.iter().filter(|def|!pack.is_retired(def.id)) {if verb.describe.is_empty() || verb.resolver.is_empty() || verb.min_minutes>verb.max_minutes || (verb.kind==VerbKind::Action && verb.min_minutes==0) {return Err(fail("verb description, resolver or duration is invalid"));}}
    for fact in pack.facts.iter().filter(|def|!pack.is_retired(def.id)) {if fact.floor>1000 || fact.cap==0 || fact.cap>256{return Err(fail("fact floors require 0..1000 and caps require 1..256"));}
        if fact.args.iter().any(|argument|!matches!(argument,FactType::Location|FactType::Item|FactType::Boss|FactType::Player|FactType::Skill|FactType::Quest|FactType::Phase|FactType::Aspect)){return Err(fail("fact arguments must be typed entity or schema keys"));}
        if fact.args.len()>2 {return Err(fail("facts accept at most two arguments"));}}
    for belief in &pack.beta_pack {
        let fact=&pack.facts[belief.kind.index()];
        if fact.value==FactType::Bool && !matches!(belief.value,0|1) {return Err(fail("boolean beta facts require 0 or 1"));}
        if fact.value==FactType::Pattern && fact.args==[FactType::Boss,FactType::Phase] {
            let boss=pack.bosses.get(usize::try_from(belief.a).map_err(|_|fail("invalid beta boss"))?).ok_or_else(||fail("invalid beta boss"))?;
            let phase=belief.b.checked_sub(1).and_then(|phase|usize::try_from(phase).ok()).and_then(|phase|boss.phases.get(phase)).ok_or_else(||fail("beta boss phase is out of range"))?;
            if belief.stale && belief.value==i32::from(phase.pattern.0) {return Err(fail("stale beta pattern must differ from the true pattern"));}
        }
    }
    if !pack.beta_pack.iter().any(|fact|fact.stale) {
        let source=nodes.iter().find(|source|source.category()=="beta-fact").or_else(||nodes.iter().find(|source|source.category()=="population")).expect("validated population source");
        warning(source,"beta pack contains no deliberately stale belief");
    }
    let policy_curve=|name:&str|pack.curves.iter().find(|curve|curve.name==name).ok_or_else(||fail("trait policy curve is missing"));
    let potion=policy_curve("policy-potion-by-boldness")?;let retreat=policy_curve("policy-retreat-by-boldness")?;
    let talk=policy_curve("policy-talk-by-sociability")?;let share=policy_curve("policy-share-by-greed")?;
    let risk=policy_curve("risk-levels-by-boldness")?;
    for value in 0..=1000 {let p=potion.curve.eval(value);let r=retreat.curve.eval(value);if !(0..=1000).contains(&p) || !(0..=1000).contains(&r) || p<r || !(0..=4).contains(&talk.curve.eval(value)) || !(0..=2).contains(&share.curve.eval(value)) || !(0..=2).contains(&risk.curve.eval(value)){return Err(fail("trait policy curves violate potion, retreat, talk, share or risk bounds"));}}
    for name in ["gossip-worth-by-price","gossip-stake-by-relevance"].into_iter().filter(|_|tuning.gossip_facts>0) {
        let source=nodes.iter().find(|source|source.category()=="curve" && source.name().ok()==Some(name))
            .or_else(||nodes.iter().find(|source|source.category()=="curve")).expect("validated policy curve source");
        if !pack.curves.iter().any(|curve|curve.name==name && !pack.is_retired(curve.id)){return Err(source.error(format!("missing active gossip curve {name}")));}
        let points=children(&source.node).iter().filter(|point|point.name().value()=="point").map(|point|(integer(point,0).expect("validated curve input"),integer(point,1).expect("validated curve output"))).collect::<Vec<_>>();
        if points.first()!=Some(&(0,0)) || points.iter().any(|(input,bonus)|*input<0 || *bonus<0) || points.windows(2).any(|pair|pair[0].1>pair[1].1) {
            return Err(source.error("gossip bonuses must start at zero and remain nonnegative and nondecreasing"));
        }
        if name=="gossip-stake-by-relevance" && points.iter().any(|(input,_)|*input>1000){return Err(source.error("gossip relevance inputs must remain within 0..1000"));}
    }
    for storylet in pack.storylets.iter().filter(|def|!pack.is_retired(def.id)) {
        if storylet.roles.len()>3{return Err(fail("storylet casts are bounded to four roles including their anchor"));}
        if !pack.templates.iter().any(|template|template.name==storylet.present){return Err(fail("storylet presentation template is missing"));}
        match storylet.kind {
            StoryletKind::Offer=>{
                if storylet.anchor!="actor" || storylet.offer.is_none() || storylet.verb.is_none(){return Err(fail("offer storylets require the actor anchor and an offer verb"));}
                if storylet.requires.iter().chain(storylet.roles.iter().flat_map(|role|role.requires.iter())).any(|predicate|!content_registry::view_predicate(predicate)){return Err(fail("offer storylet uses a truth or history predicate"));}
                if storylet.roles.iter().any(|role|!content_registry::view_selector(&role.selector)){return Err(fail("offer role is not reachable through the actor's indexed view"));}
            }
            StoryletKind::Observe=>{if storylet.offer.is_some() || storylet.verb.is_some(){return Err(fail("observe storylets must only record a match"));}
        if !pack.chronicle_kinds.iter().any(|kind|kind.name==storylet.anchor){return Err(fail("observe storylet anchor must be a chronicle kind"));}}
        }
    }
    Ok(())
}

// Every weapon, monster and boss pattern must belong to exactly one strike, so a battle
// record can always name how a blow landed. Tiers climb in severity and end open.
fn validate_strikes(nodes:&[SourceNode],pack:&Content)->Result<()> {
    let source_of=|category:&str,name:&str|nodes.iter().find(|source|source.category()==category && source.name().ok()==Some(name)).expect("compiled definition has a source");
    for strike in &pack.strikes {
        let source=source_of("strike",&strike.name);
        if strike.tiers.is_empty() || strike.tiers.iter().any(|tier|tier.verbs.is_empty()) {return Err(source.error("every strike tier needs at least one verb"));}
        let (last,rest)=strike.tiers.split_last().expect("tiers are nonempty");
        if last.up_to.is_some() {return Err(source.error("the last strike tier must be open-ended (omit up-to)"));}
        let bounds:Vec<_>=rest.iter().map(|tier|tier.up_to).collect();
        if bounds.iter().any(Option::is_none) || !bounds.windows(2).all(|pair|pair[0]<pair[1]) {return Err(source.error("strike tiers must give strictly increasing up-to bounds"));}
        if strike.finishers.is_empty() {return Err(source.error("a strike needs at least one finisher"));}
    }
    for item in pack.items.iter().filter(|item|item.kind==ItemKind::Weapon) {
        if pack.strikes.iter().filter(|strike|strike.weapons.contains(&item.id)).count()!=1 {return Err(source_of("item",&item.name).error("every weapon belongs to exactly one strike"));}
    }
    for monster in &pack.monsters {
        if pack.strikes.iter().filter(|strike|strike.monsters.contains(&monster.id)).count()!=1 {return Err(source_of("monster",&monster.name).error("every monster belongs to exactly one strike"));}
    }
    for pattern in &pack.patterns {
        if pack.strikes.iter().flat_map(|strike|&strike.patterns).filter(|entry|entry.pattern==pattern.id).count()!=1 {return Err(source_of("pattern",&pattern.name).error("every boss pattern belongs to exactly one strike"));}
    }
    Ok(())
}

fn validate_fields(source:&SourceNode)->Result<()> {
    let allowed:&[&str]=match source.category() {
        "tuning"=>&["hp-base","hp-per-level","attack-per-level","defense-per-level","proficiency-attack-divisor","xp-per-level","discovery-xp","xp-danger","party-xp","combat-exchanges","variance-min","variance-max","durability-per-encounter","hunt-fatigue","explore-fatigue","travel-fatigue","fatigue-penalty-at","fatigue-attack-multiplier","rest-fatigue-per-hour","rest-full-hp-minutes","inn-stay-minutes","explore-minutes","upgrade-minutes","repair-minutes","write-guide-minutes","copy-guide-minutes","max-episode-minutes","potion-heal","npc-success-multiplier","npc-upgrade-fee","npc-repair-fee","player-repair-fee","combat-skill-gain","searching-skill-gain","smithing-skill-gain","boss-surprise-multiplier","boss-reset-minutes","career-margin","method-margin","trait-drift-limit","confidence-tell","belief-limit","relationship-limit","gossip-facts","default-retreat-below","default-potion-below","raid-min-level","raid-min-size","career-reviews","assumption-confidence","emergency-hp","emergency-fatigue","offer-threshold","proposal-threshold","obligation-base","obligation-loyalty-weight","obligation-relationship-weight","offer-trait-threshold","raid-grace-minutes","boss-surprise-exchanges","hop-decay","relationship-familiarity-decay","relationship-trust-decay","relationship-affinity-decay","saved-hp-threshold","last-attack-envy-divisor","significance-rarity-bonus","significance-participant-weight","significance-reversal-bonus","narrow-survival-hp-threshold","wealth-loss-threshold","trait-drift-significance","knowledge-sales-week-target","player-upgrade-success-base","player-upgrade-skill-divisor","smithing-success-gain-multiplier","conflicting-evidence-divisor","misinformation-trust-divisor","encounter-group-danger-after","encounter-group-danger-cap"],
        "population"=>&["given-names","family-names","count","beta-count","start","start-minute","wallet","weapon","potion","potion-count","combat-skill","friend-count","friend-min","friend-max","trait","beta-trait"],
        "location"=>&["kind","safe","level-min","level-max","hidden","difficulty","inn-price","encounter-table","encounters-per-hour","spawn-pool","respawn-per-hour","tavern-session","monument"],
        "edge"=>&["from","to","minutes","hidden","encounter-rate"],
        "monster"=>&["level","hp","attack","defense","col-min","col-max","drop"],
        "encounter-table"=>&["group"],"strike"=>&["weapon","monster","pattern","tier","finisher"],"pattern"|"trait"|"skill"|"memory"|"name"=>&[],
        "boss"=>&["location","sentinel","reward","recommended-power","phase"],
        "item"=>&["kind","rarity","attack","defense","per-plus","max-plus","durability","heal","buy-price","sell-price"],
        "upgrade"=>&["needs","base-success"],"vendor"=>&["location","smith","stock"],
        "quest"=>&["location","needs","quantity","reward","teach"],
        "fact"=>&["args","value","truth","secrecy","news","decay-per-day","price","lie-allowed","track","floor","cap"],
        "drift"=>&["trait"],"curve"=>&["point"],"consideration"=>&["input","argument","curve","weight"],
        "career"=>&["slot","goal","consider"],"goal"=>&["complete","abandon-after-failures","abandon-if","methods"],
        "method"=>&["for","min-minutes","consider","step"],
        "verb"=>&["kind","resolver","describe","min-minutes","max-minutes","fatigue-per-hour","learns","chronicle"],
        "rel-rule"=>&["trust","affinity","respect","familiarity","memory"],
        "commitment"=>&["grace-minutes","significance"],"chronicle"=>&["significance","template","magnitude-curve"],
        "template"=>&["text"],"storylet"=>&["kind","anchor","role","require","consider","verb","offer","window-minutes","quantity","price-multiplier","weight","cooldown-minutes","present","base-price"],
        "beta-fact"=>&["a","b","value","confidence","stale"],_=>&[]
    };
    let repeated=&["weapon","monster","pattern","tier","finisher","xp-danger","trait","beta-trait","tavern-session","drop","group","phase","needs","stock","point","goal","consider","step","role","require","abandon-if","teach"];
    for entry in source.node.entries() {if let Some(property)=entry.name() && (property.value()!="retired" || entry.value().as_bool().is_none() || !CATEGORIES.contains(&source.category())) {return Err(source.error("entities only accept a boolean retired property"));}}
    let positional_count=source.node.entries().iter().filter(|entry|entry.name().is_none()).count();
    let expected=if matches!(source.category(),"tuning"|"population") {0} else {1};
    if positional_count!=expected {return Err(source.error(format!("{} requires {expected} positional arguments",source.category())));}
    let mut seen=BTreeSet::new();
    for child in children(&source.node) {
        let name=child.name().value();
        if !allowed.contains(&name){return Err(source.error(format!("unknown field {name}")));}
        if !repeated.contains(&name) && !seen.insert(name){return Err(source.error(format!("duplicate field {name}")));}
        let positional_count=child.entries().iter().filter(|entry|entry.name().is_none()).count();
        let required=match name {
            "args"|"learns"|"chronicle"|"methods"|"party-xp"|"given-names"|"family-names"|"tier"|"finisher"=>None,
            "point"|"xp-danger"|"tavern-session"=>Some(2),
            "needs" if source.category()=="upgrade"=>Some(2),
            "trait" if source.category()=="population"=>Some(4),
            "trait"=>Some(2),"beta-trait"=>Some(4),
            _=>Some(1),
        };
        if let Some(required)=required && positional_count!=required {return Err(source.error(format!("{name} requires {required} positional argument(s)")));}
        let bool_fields=&["safe","hidden","monument","smith","lie-allowed","track","memory","stale"];
        let string_fields=&["kind","rarity","encounter-table","from","to","location","sentinel","reward","truth","value","input","argument","curve","slot","for","complete","resolver","describe","template","magnitude-curve","text","anchor","offer","present","verb","start","weapon","potion","combat-skill"];
        if bool_fields.contains(&name) && (child.entries().len()!=1 || child.get(0).and_then(|value|value.as_bool()).is_none()) {return Err(source.error(format!("{name} requires one boolean")));}
        if string_fields.contains(&name) && !(source.category()=="beta-fact" && name=="value") && (child.entries().len()!=1 || string(child,0).is_none()) {return Err(source.error(format!("{name} requires one string")));}
        if name=="step" && child.get("kind").is_some_and(|value|value.as_string()!=Some("subgoal")) {return Err(source.error("step kind must be subgoal when present"));}
        let properties:&[&str]=match name {"group"=>&["count","weight"],"drop"=>&["chance","quantity"],"phase"=>&["below-hp","pattern","hp","attack","targets"],"pattern" if source.category()=="strike"=>&["intro"],"tier"=>&["up-to"],"stock"=>&["price"],"goal"=>&["weight"],"consider"=>&["gate"],"step"=>&["selector","argument","kind","until"],"role"=>&["from"],"abandon-if"=>&["days"],_=>&[]};
        for entry in child.entries() {if let Some(property)=entry.name(){
            let property_name=property.value();
            let correct=if property_name=="gate" {entry.value().as_bool().is_some()}else if matches!(property_name,"selector"|"argument"|"kind"|"from"|"pattern"|"until"|"intro") {entry.value().as_string().is_some()}else{entry.value().as_integer().is_some()};
            if !correct{return Err(source.error(format!("invalid property type {property_name}")));}
            if !properties.contains(&property.value()){return Err(source.error(format!("unknown property {} on {name}",property.value())));}}}
        if name=="teach" {continue;}
        if name=="role" {for predicate in children(child){if predicate.name().value()!="require" || predicate.entries().len()!=1 || string(predicate,0).is_none() || predicate.children().is_some(){return Err(source.error("role only accepts one-string require children"));}}}else if child.children().is_some(){return Err(source.error(format!("unexpected nested block in {name}")));}
    }
    Ok(())
}

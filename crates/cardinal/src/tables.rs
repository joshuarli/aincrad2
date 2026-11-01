use super::*;
use a2_content::{ItemKind, LocationKind, Opens, VerbKind};
use a2_content::registry as content_registry;
use a2_content::stats::{ConditionSlot, ModifierDef, ModifierKind, Stat};

struct Reader<'a> { source:&'a SourceNode, ids:&'a Ids }
impl Reader<'_> {
    fn node(&self)->&Node {&self.source.node}
    fn n<T:TryFrom<i64>>(&self,name:&str)->Result<T> {
        T::try_from(number(self.node(),name).ok_or_else(||self.source.error(format!("missing integer {name}")))?).map_err(|_|self.source.error(format!("{name} is outside its valid range")))
    }
    fn opt_n<T:TryFrom<i64>+Default>(&self,name:&str)->Result<T> {
        match field(self.node(),name) {None=>Ok(T::default()),Some(child)=>T::try_from(integer(child,0).ok_or_else(||self.source.error(format!("{name} must be an integer")))?).map_err(|_|self.source.error(format!("invalid {name}")))}
    }
    fn s(&self,name:&str)->Result<String> {text(self.node(),name).ok_or_else(||self.source.error(format!("missing string {name}")))}
    fn b(&self,name:&str)->Result<bool> {
        match field(self.node(),name) {None=>Ok(false),Some(child)=>child.arg(0).and_then(|value|value.as_bool()).ok_or_else(||self.source.error(format!("{name} must be boolean")))}
    }
    fn id(&self,category:&str,name:&str)->Result<u16> {{ let key=(category.to_owned(),name.to_owned());
        if self.ids.retired.contains(&key) && self.node().prop("retired").and_then(|value|value.as_bool())!=Some(true) {return Err(self.source.error(format!("reference to retired {category} {name}")));}
        self.ids.values.get(&key).copied().ok_or_else(||self.source.error(format!("unknown {category} {name}"))) }}
    fn own(&self)->Result<u16> {self.ids.values.get(&(self.source.category().to_owned(),self.source.name()?.to_owned())).copied().ok_or_else(||self.source.error("unassigned entity"))}
    fn reference(&self,field:&str,category:&str)->Result<u16> {self.id(category,&self.s(field)?)}
    fn refs(&self,name:&str,category:&str)->Result<Vec<u16>> {
        match field(self.node(),name) {None=>Ok(Vec::new()),Some(child)=>child.entries().iter().map(|entry|{
            let name=entry.value().as_string().ok_or_else(||self.source.error(format!("{name} requires names")))?;self.id(category,name)
        }).collect()}
    }
    /// The id of a `condition` entity. Goals name completion conditions too, which are
    /// functions and not these, so the error says which kind was meant.
    fn person_condition(&self,name:&str)->Result<ConditionId> {self.ids.values.get(&("condition".to_owned(),name.to_owned())).map(|id|ConditionId(*id)).ok_or_else(||self.source.error(format!("unknown person condition {name}")))}
    fn pm(&self,name:&str)->Result<a2_base::fixed::Permille> {let value:u16=self.n(name)?;if value>1000{return Err(self.source.error(format!("{name} must be 0..1000")));}Ok(a2_base::fixed::Permille::new(i32::from(value)))}
    fn considers(&self)->Result<Vec<WeightedConsideration>> {
        children(self.node()).iter().filter(|node|node.name()=="consider").map(|node|Ok(WeightedConsideration {
            consideration:a2_base::ids::ConsiderationId(self.id("consideration",string(node,0).ok_or_else(||self.source.error("consider requires a name"))?)?),
            gate:node.prop("gate").and_then(|value|value.as_bool()).unwrap_or(false)
        })).collect()
    }
}
use a2_base::ids::*;
use a2_base::fixed::{Curve,Permille};

fn positional<T:TryFrom<i64>>(reader:&Reader<'_>,node:&Node,index:usize)->Result<T> {
    T::try_from(integer(node,index).ok_or_else(||reader.source.error("missing integer argument"))?).map_err(|_|reader.source.error("integer argument out of range"))
}
fn property<T:TryFrom<i64>>(reader:&Reader<'_>,node:&Node,name:&str)->Result<T> {
    T::try_from(node.prop(name).and_then(|value|value.as_integer()).ok_or_else(||reader.source.error(format!("missing integer property {name}")))?).map_err(|_|reader.source.error(format!("property {name} out of range")))
}
fn property_string<'a>(reader:&Reader<'_>,node:&'a Node,name:&str)->Result<&'a str> {
    node.prop(name).and_then(|value|value.as_string()).ok_or_else(||reader.source.error(format!("missing string property {name}")))
}
fn typed(reader:&Reader<'_>,name:&str)->Result<FactType> {
    Ok(match name {"group"=>FactType::Group,"location"=>FactType::Location,"item"=>FactType::Item,"boss"=>FactType::Boss,"player"=>FactType::Player,"skill"=>FactType::Skill,"quest"=>FactType::Quest,"phase"=>FactType::Phase,"aspect"=>FactType::Aspect,"trap"=>FactType::Trap,"hidden-room"=>FactType::Room,"deed"=>FactType::Deed,"moment"=>FactType::Moment,"bool"=>FactType::Bool,"minutes"=>FactType::Minutes,"level"=>FactType::Level,"yield"=>FactType::Yield,"col"=>FactType::Col,"pattern"=>FactType::Pattern,"time"=>FactType::Time,"occupation"=>FactType::Occupation,"opinion"=>FactType::Opinion,"power"=>FactType::Power,"proficiency"=>FactType::Proficiency,"monster"=>FactType::Monster,"water"=>FactType::Water,"stock"=>FactType::Stock,"chest"=>FactType::Chest,"dwelling"=>FactType::Dwelling,_=>return Err(reader.source.error(format!("unknown fact type {name}")))})
}
fn registry(reader:&Reader<'_>,category:&str,name:String,refs:&mut Vec<String>)->Result<String> {
    if reader.node().prop("retired").and_then(|value|value.as_bool())==Some(true) {return Ok(name);}
    if !content_registry::contains(category,&name) {return Err(reader.source.error(format!("unknown {category} function {name}")));}
    refs.push(name.clone());Ok(name)
}

/// The dish a `comfort-food` child names, which takes its place in the pack where it is first named.
fn comfort_food(source:&SourceNode,dish:&Node,pack:&mut Content)->Result<ComfortFoodId> {
    let dish=string(dish,0).filter(|dish|!dish.is_empty()).ok_or_else(||source.error("comfort-food requires a dish"))?;
    let at=match pack.comfort_foods.iter().position(|known|known==dish) {Some(at)=>at,None=>{pack.comfort_foods.push(dish.to_owned());pack.comfort_foods.len()-1}};
    Ok(ComfortFoodId(u16::try_from(at).map_err(|_|source.error("comfort food capacity exhausted"))?))
}

/// What a fear is of: its words, and the creature tags and places that set it off. A
/// place is named by its kind or by what its ground may be. What sets a fear off is
/// nothing without the words.
fn feared(source:&SourceNode,node:&Node)->Result<Option<FearedDef>> {
    let words=|field_name:&str|->Result<Vec<&str>> {match field(node,field_name) {None=>Ok(Vec::new()),Some(child)=>{
        let found=child.entries().iter().map(|entry|entry.value().as_string().filter(|word|entry.name().is_none()&&!word.is_empty()).ok_or_else(||source.error(format!("{field_name} requires nonempty names")))).collect::<Result<Vec<_>>>()?;
        if found.is_empty() {return Err(source.error(format!("{field_name} requires nonempty names")));}
        Ok(found)
    }}};
    let creatures:Vec<String>=words("fears-creature")?.into_iter().map(str::to_owned).collect();
    let (mut places,mut ground)=(Vec::new(),Vec::new());
    for word in words("fears-place")? {
        match (location_kind(word),Ground::parse(word)) {
            (Some(kind),_)=>places.push(kind),
            (None,Some(known))=>ground.push(known),
            (None,None)=>return Err(source.error(format!("unknown location kind or ground {word}"))),
        }
    }
    match text(node,"feared") {
        Some(what)=>Ok(Some(FearedDef {what,creatures,places,ground})),
        None if creatures.is_empty() && places.is_empty() && ground.is_empty()=>Ok(None),
        None=>Err(source.error("fears-creature and fears-place say what sets off a fear, which feared names")),
    }
}

fn location_kind(name:&str)->Option<LocationKind> {
    Some(match name {"town"=>LocationKind::Town,"village"=>LocationKind::Village,"field"=>LocationKind::Field,"labyrinth"=>LocationKind::Labyrinth,"boss"=>LocationKind::Boss,_=>return None})
}

/// What a child names with its first argument.
fn named<'a>(source:&SourceNode,child:&'a Node)->Result<&'a str> {string(child,0).ok_or_else(||source.error(format!("{} requires a name",child.name())))}

/// One `modifier` child. Its stat is spelled as one string; a stat that is one per skill,
/// habit, weapon type or pastime names a skill, habit, weapon type or pastime of this pack.
fn modifier(reader:&Reader<'_>,node:&Node)->Result<ModifierDef> {
    let spelling=property_string(reader,node,"stat")?;
    let named=|category:&str,name:&str|reader.ids.values.get(&(category.to_owned(),name.to_owned())).copied();
    let stat=Stat::parse(spelling,|name|named("skill",name).map(SkillId),|name|named("habit",name).map(HabitId),|name|named("weapon-type",name).map(WeaponTypeId),|name|named("pastime",name).map(PastimeId),|name|named("stress-cause",name).map(StressCauseId)).map_err(|error|reader.source.error(format!("modifier names an {error}")))?;
    let kind=match property_string(reader,node,"kind")? {"flat"=>ModifierKind::Flat,"scale"=>ModifierKind::Scale,other=>return Err(reader.source.error(format!("unknown modifier kind {other}")))};
    let amount:i16=property(reader,node,"amount")?;
    let limit=match kind {ModifierKind::Flat=>100,ModifierKind::Scale=>1000};
    if i32::from(amount).abs()>limit {return Err(reader.source.error(format!("modifier on {spelling}: a {} amount stays within -{limit}..{limit}",property_string(reader,node,"kind")?)));}
    // A fight attribute is read as the points added to it, which a share of nothing never is.
    if matches!(stat,Stat::Fight(_)) && kind==ModifierKind::Scale {return Err(reader.source.error(format!("modifier on {spelling}: a fight attribute takes flat modifiers only")));}
    let per_level=match node.prop("per-level") {None=>false,Some(value)=>value.as_bool().ok_or_else(||reader.source.error("per-level must be boolean"))?};
    Ok(ModifierDef {stat,kind,amount,per_level})
}

fn quest_fact(reader:&Reader<'_>,nodes:&[SourceNode],node:&Node)->Result<QuestFactDef> {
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
    for child in children(node){if !matches!(child.name(),"a"|"b") || !seen.insert(child.name()) || child.entries().len()!=1 || child.children().is_some(){return Err(r.source.error("teach only accepts single a and b argument values"));}}
    Ok(QuestFactDef{kind,a:resolve("a",args.first())?,b:resolve("b",args.get(1))?})
}

fn chronicle_value_type(source:&SourceNode,name:&str)->Result<ChronicleValueType> {
    Ok(match name {
        "number"=>ChronicleValueType::Number,
        other=>ChronicleValueType::Id(ChronicleDomain::parse(other).ok_or_else(||source.error(format!("unknown chronicle value type `{other}`")))?),
    })
}

fn chronicle_schema(source:&SourceNode)->Result<ChronicleSchemaDef> {
    let mut roles=Vec::new();
    let mut fields=Vec::new();
    let mut caused=false;
    let mut decided_by=None;
    for child in children(&source.node) {
        let name=string(child,0).map(str::to_owned);
        let optional=match child.prop("optional") {
            None=>false,
            Some(value)=>value.as_bool().ok_or_else(||source.error("optional must be a boolean"))?,
        };
        match child.name() {
            "significance"|"magnitude-curve"|"strain"|"deed"|"karma"|"luck"|"ease"|"incident"=>continue,
            "actor"=>roles.push(ChronicleRoleDef {name:name.ok_or_else(||source.error("actor requires a role name"))?,value_type:ChronicleValueType::Id(ChronicleDomain::Person),optional}),
            "actors"=>{
                let role=name.ok_or_else(||source.error("actors requires a role name"))?;
                let max=child.prop("max").and_then(|value|value.as_integer()).and_then(|value|u16::try_from(value).ok()).filter(|value|*value>0).ok_or_else(||source.error("actors requires max=N within 1..=65535"))?;
                roles.push(ChronicleRoleDef {name:role,value_type:ChronicleValueType::Group {max},optional});
            }
        "item"=>{
            let name=name.ok_or_else(||source.error("item requires a field name"))?;
                fields.push(ChronicleFieldDef {name:name.clone(),value_type:ChronicleValueType::Id(ChronicleDomain::Item),optional,slot:ChronicleFieldSlot::Item});
                fields.push(ChronicleFieldDef {name:format!("{name}-kind"),value_type:ChronicleValueType::Id(ChronicleDomain::ItemKind),optional,slot:ChronicleFieldSlot::ItemKind});
            }
            "commitment"=>fields.push(ChronicleFieldDef {name:name.ok_or_else(||source.error("commitment requires a field name"))?,value_type:ChronicleValueType::Id(ChronicleDomain::Commitment),optional,slot:ChronicleFieldSlot::Commitment}),
            "fact"=>fields.push(ChronicleFieldDef {name:name.ok_or_else(||source.error("fact requires a field name"))?,value_type:ChronicleValueType::Fact,optional,slot:ChronicleFieldSlot::Fact}),
            "value"|"second"=>{
                let name=name.ok_or_else(||source.error(format!("{} requires a field name",child.name())))?;
                if child.name()=="value"&&optional {return Err(source.error("the primary number slot cannot be optional"));}
                let type_name=child.prop("type").and_then(|value|value.as_string()).ok_or_else(||source.error(format!("{} needs a type",child.name())))?;
                let slot=if child.name()=="value" {ChronicleFieldSlot::Value} else {ChronicleFieldSlot::Second};
                fields.push(ChronicleFieldDef {name,value_type:chronicle_value_type(source,type_name)?,optional,slot});
            }
            "decided-by"=>{
                if decided_by.replace(name.ok_or_else(||source.error("decided-by requires a role name"))?).is_some() {return Err(source.error("a chronicle schema has one decided-by role"));}
            }
            "caused"=>{
                if caused {return Err(source.error("a chronicle schema has one caused declaration"));}
                caused=true;
            }
            other=>return Err(source.error(format!("unknown chronicle schema field `{other}`"))),
        }
    }
    if roles.is_empty() && fields.is_empty() {
        return Err(source.error("chronicle must declare at least one role or payload field"));
    }
    let mut names=BTreeSet::new();
    for role in &roles {if !names.insert(role.name.as_str()) {return Err(source.error(format!("duplicate actor role `{}`",role.name)));}}
    for field in &fields {if !names.insert(field.name.as_str()) {return Err(source.error(format!("duplicate event field `{}`",field.name)));}}
    if roles.iter().filter(|role|matches!(role.value_type,ChronicleValueType::Group {..})).count()>1 {return Err(source.error("a chronicle kind has at most one group role"));}
    if let Some(group)=roles.iter().position(|role|matches!(role.value_type,ChronicleValueType::Group {..}))&&group+1!=roles.len(){return Err(source.error("the group actor role is last"));}
    if roles.iter().filter(|role|role.optional).count()>1 {return Err(source.error("a chronicle kind has at most one optional actor role"));}
    if let Some(optional)=roles.iter().position(|role|role.optional)&&optional+1!=roles.len(){return Err(source.error("the optional actor role is last"));}
    if fields.iter().filter(|field|matches!(field.value_type,ChronicleValueType::Fact)).count()>1 {return Err(source.error("a chronicle kind has at most one fact field"));}
    if fields.iter().filter(|field|matches!(field.name.as_str(),"value"|"second")).count()>2 {return Err(source.error("a chronicle kind has at most two numeric fields"));}
    if let Some(decided_by)=&decided_by {
        let role=roles.iter().find(|role|role.name==*decided_by).ok_or_else(||source.error("decided-by names an unknown actor role"))?;
        let person_role=matches!(role.value_type,ChronicleValueType::Id(ChronicleDomain::Person)|ChronicleValueType::Group {..});
        if role.optional||!person_role {return Err(source.error("decided-by names a required person role or person group"));}
        if !caused {return Err(source.error("decided-by requires the chronicle to declare caused"));}
    }
    Ok(ChronicleSchemaDef {roles,fields,caused,decided_by})
}


fn chronicle_consequences(source:&SourceNode,ids:&Ids)->Result<Vec<ChronicleConsequence>> {
    let schema=chronicle_schema(source)?;
    let mut held=BTreeSet::new();
    children(&source.node).iter().filter(|node|matches!(node.name(),"strain"|"ease"|"deed"|"karma"|"luck"|"incident")).map(|node|{
        if node.name()=="incident" {
            // An incident names the kind first and its people by role, since it has two of them.
            let name=string(node,0).ok_or_else(||source.error("incident requires a kind"))?;
            let kind=ids.values.get(&("incident".to_owned(),name.to_owned())).copied().map(IncidentKindId).ok_or_else(||source.error(format!("unknown incident kind `{name}`")))?;
            if !held.insert(kind) {return Err(source.error(format!("duplicate incident `{name}`: a chronicle kind records one act of a kind")));}
            let role=|property:&str|node.prop(property).map(|value|{
                let role=value.as_string().ok_or_else(||source.error(format!("incident {property} must be an actor role")))?;
                schema.roles.iter().position(|known|known.name==role).map(|at|u8::try_from(at).expect("actor roles fit")).ok_or_else(||source.error(format!("incident names unknown actor role `{role}`")))
            }).transpose();
            let doer=role("doer")?.ok_or_else(||source.error("incident requires a doer role"))?;
            let target=role("target")?;
            let one=&schema.roles[usize::from(doer)];
            // Several people may have done one thing to one person (the accusers of a posting): a group
            // may stand as the doer where the target is one required person, each of them a doer.
            let single=|role:&a2_content::ChronicleRoleDef|!role.optional&&role.value_type==ChronicleValueType::Id(ChronicleDomain::Person);
            let together=matches!(one.value_type,ChronicleValueType::Group {..})&&target.is_some_and(|target|single(&schema.roles[usize::from(target)]));
            if !single(one)&&!together {return Err(source.error("an incident's doer is one required person, or a group that did it to one required person"));}
            if target==Some(doer) {return Err(source.error("an incident's doer and target are different roles"));}
            return Ok(ChronicleConsequence::Incident {kind,doer,target});
        }
        let role=string(node,0).ok_or_else(||source.error(format!("{} requires an actor role",node.name())))?;
        let role=schema.roles.iter().position(|known|known.name==role).ok_or_else(||source.error(format!("{} names unknown actor role `{role}`",node.name())))?;
        let role=u8::try_from(role).expect("actor roles fit");
        if node.name()=="deed" {
            let name=string(node,1).ok_or_else(||source.error("deed requires a kind"))?;
            let id=ids.values.get(&("deed".to_owned(),name.to_owned())).ok_or_else(||source.error("unknown deed kind"))?;
            return Ok(ChronicleConsequence::Deed {role,kind:DeedKindId(*id)});
        }
        if matches!(node.name(),"karma"|"luck") {
            let amount=node.arg(1).and_then(|value|value.as_integer()).and_then(|value|i16::try_from(value).ok()).ok_or_else(||source.error(format!("{} requires a signed amount",node.name())))?;
            return Ok(if node.name()=="luck" {ChronicleConsequence::Luck {role,amount}} else {ChronicleConsequence::Karma {role,amount}});
        }
        if node.name()=="ease" {let amount=integer(node,1).and_then(|amount|u16::try_from(amount).ok()).ok_or_else(||source.error("ease requires an amount in 0..65535"))?;return Ok(ChronicleConsequence::Ease {role:u8::try_from(role).expect("actor roles fit"),amount,cause:node.prop("cause").map(|value|value.as_string().and_then(|name|ids.values.get(&("stress-cause".into(),name.into())).copied()).map(StressCauseId).ok_or_else(||source.error("ease names an unknown stress cause"))).transpose()?});}
        let cause=string(node,1).and_then(|name|ids.values.get(&("stress-cause".into(),name.into())).copied()).map(StressCauseId).ok_or_else(||source.error("strain names an unknown stress cause"))?;
        let amount=match node.prop("amount").and_then(|value|value.as_string()) {
            None=>StrainAmount::Rule,Some("value")=>{
                if !schema.fields.iter().any(|field|field.slot==ChronicleFieldSlot::Value&&field.value_type==ChronicleValueType::Number) {return Err(source.error("strain amount=value requires a numeric value field"));}
                StrainAmount::Value
            },Some(_)=>return Err(source.error("strain amount must be value when present")),
        };
        let when=match node.prop("when").and_then(|value|value.as_string()) {
            None=>StrainWhen::Always,Some("broken-word")=>StrainWhen::BrokenWord,Some("debt")=>StrainWhen::Debt,Some("let-down")=>StrainWhen::LetDown,
            Some(_)=>return Err(source.error("unknown strain condition")),
        };
        if when!=StrainWhen::Always&&(!schema.fields.iter().any(|field|field.slot==ChronicleFieldSlot::Commitment&&!field.optional)||schema.roles.first().is_none_or(|role|role.optional||role.value_type!=ChronicleValueType::Id(ChronicleDomain::Person))) {return Err(source.error("conditional promise strain requires a commitment and a first required person role"));}
        Ok(ChronicleConsequence::Strain {role:u8::try_from(role).expect("actor roles fit"),cause,amount,when})
    }).collect()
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
            "condition"=>RetiredId::Condition(ConditionId(id)),
            "habit"=>RetiredId::Habit(HabitId(id)),
            "scale"=>RetiredId::Scale(ScaleId(id)),
            "weapon-type"=>RetiredId::WeaponType(WeaponTypeId(id)),
            "background"=>RetiredId::Background(BackgroundId(id)),
            _=>return Err(Error::new(format!("unknown retired category {category}"))),
        });
    }
    pack.retired.sort();
    // The dishes the backgrounds name take their places first, in the order the
    // backgrounds name them, so that nothing else that names a dish (a dish cooked as
    // the food of home, a cast sheet) moves them, wherever in the tree it is written.
    for source in nodes.iter().filter(|source|source.category()=="background") {
        for dish in children(&source.node).iter().filter(|node|node.name()=="comfort-food") {comfort_food(source,dish,pack)?;}
    }
    for source in nodes {
        let r=Reader{source,ids};let node=r.node();let name=||source.name().map(str::to_owned);
        match source.category() {
            "release-profile"=>{pack.interactive_scene=r.b("interactive-scene")?;}
            "tuning"=>{
                macro_rules! tune {($($field:ident),* $(,)?)=>{$(pack.tuning.$field=r.n(stringify!($field).replace('_',"-").as_str())?;)*};}
                tune!(hp_base,hp_per_level,xp_first_level,xp_growth,encounter_xp,discovery_xp,fled_xp_share,hunt_fatigue,explore_fatigue,travel_fatigue,fatigue_penalty_at,rest_fatigue_per_hour,rest_full_hp_minutes,explore_minutes,dungeon_explore_minutes,repair_minutes,write_guide_minutes,copy_guide_minutes,max_episode_minutes,npc_success_multiplier,npc_upgrade_fee,npc_repair_fee,prosthetic_fee,player_repair_fee,combat_skill_gain,searching_skill_gain,smithing_skill_gain,boss_reset_minutes,career_margin,method_margin,trait_drift_limit,confidence_tell,belief_limit,relationship_limit,gossip_facts,default_retreat_below,default_potion_below,stall_days_first,stall_days,final_boss_ends_run,gate_fee,career_reviews,assumption_confidence,emergency_hp,emergency_fatigue,offer_threshold,proposal_threshold,obligation_base,obligation_loyalty_weight,obligation_relationship_weight,offer_trait_threshold,raid_grace_minutes,raid_notice_minutes,hop_decay,relationship_familiarity_decay,relationship_trust_decay,relationship_affinity_decay,last_attack_envy_divisor,significance_rarity_bonus,significance_participant_weight,significance_reversal_bonus,narrow_survival_hp_threshold,wealth_loss_threshold,trait_drift_significance,knowledge_sales_week_target,player_upgrade_success_base,player_upgrade_skill_divisor,smithing_success_gain_multiplier,conflicting_evidence_divisor,misinformation_trust_divisor,encounter_group_danger_after,encounter_group_danger_cap,belief_capacity_step,haggle_step,persuasion_weight,weapon_type_margin,withhold_muster_briefing,withhold_combat_support,withhold_reply_deeds,withhold_reply_reliability,withhold_gossip,withhold_roster,incident_limit,gossip_incidents,impression_limit,presumed_limit,answer_prior,approach_floor,expect_weight,pooled_muster_briefing,settle_full_every);
                for child in children(node) {match child.name(){"xp-danger"=>pack.tuning.xp_danger.push((positional(&r,child,0)?,positional(&r,child,1)?)),"party-xp"=>pack.tuning.party_xp=child.entries().iter().map(|entry|u16::try_from(entry.value().as_integer().ok_or_else(||source.error("party-xp requires integers"))?).map_err(|_|source.error("party-xp outside range"))).collect::<Result<_>>()?,_=>{}}}
            }
            "population"=>{
                pack.population=PopulationDef {gender_weights:Vec::new(),count:r.n("count")?,start:LocationId(r.reference("start","location")?),start_minute:r.n("start-minute")?,wallet:r.n("wallet")?,weapon:ItemKindId(r.reference("weapon","item")?),kit:Vec::new(),combat_skill:SkillId(r.reference("combat-skill","skill")?),friend_count:r.n("friend-count")?,friend_min:r.n("friend-min")?,friend_max:r.n("friend-max")?,trait_ranges:Vec::new(),
                    sheet_budget:r.n("sheet-budget")?,refund_cap:r.n("refund-cap")?,flaw_chance:r.n("flaw-chance")?,flaw_level_two:r.n("flaw-level-two")?,backgrounds:Vec::new(),weapon_types:Vec::new(),starting_weapons:Vec::new(),buys:Vec::new(),cast:r.b("cast")?,cast_extended_from:r.n("cast-extended-from")?};
                for child in children(node) {
                    let named=||string(child,0).ok_or_else(||source.error(format!("{} requires a name",child.name())));
                    match child.name() {
                        "trait"=>pack.population.trait_ranges.push((TraitId(r.id("trait",named()?)?),positional(&r,child,1)?,positional(&r,child,2)?,positional(&r,child,3)?)),
                        "kit"=>pack.population.kit.push((ItemKindId(r.id("item",named()?)?),positional(&r,child,1)?)),
                        "gender"=>{
                            let name=named()?;
                            let gender=a2_base::Gender::parse(name).ok_or_else(||source.error(format!("unknown gender {name}")))?;
                            pack.population.gender_weights.push((gender,property(&r,child,"share")?));
                        }
                        "background"=>pack.population.backgrounds.push((BackgroundId(r.id("background",named()?)?),property(&r,child,"share")?)),
                        "weapon-type"=>{
                            let kind=WeaponTypeId(r.id("weapon-type",named()?)?);
                            pack.population.weapon_types.push((kind,property(&r,child,"share")?));
                            pack.population.starting_weapons.push((kind,ItemKindId(r.id("item",property_string(&r,child,"weapon")?)?)));
                        }
                        "buy"=>{
                            let what=named()?;
                            let purchase=if what=="raise" {Purchase::Raise} else {Purchase::New(TraitFamily::parse(what).ok_or_else(||source.error(format!("buy names a trait family or raise, not {what}")))?)};
                            pack.population.buys.push((purchase,property(&r,child,"share")?));
                        }
                        _=>{}
                    }
                }
            }
            "name"=>pack.names.push(name()?),
            "scene"=>{
                let r=Reader{source,ids};let node=r.node();
                check_fields(source,node,&["location","revision","width","height","spawn","anchor","exit","tiles"],&[])?;
                let width:u16=r.n("width")?;let height:u16=r.n("height")?;
                if width==0||height==0||width>MAX_SCENE_SIDE||height>MAX_SCENE_SIDE {return Err(source.error(format!("scene dimensions must be within 1..={MAX_SCENE_SIDE}")));}
                let cells=usize::from(width)*usize::from(height);
                let tiles_node=field(node,"tiles").ok_or_else(||source.error("scene requires a tiles block"))?;
                for entry in tiles_node.entries() {return Err(source.error(format!("unknown tile property {}",entry.name().unwrap_or("argument"))));}
                let rows=children(tiles_node);
                if rows.len()!=usize::from(height) {return Err(source.error(format!("scene has {} tile rows, expected {height}",rows.len())));}
                let mut tiles=Vec::with_capacity(cells);
                for (y,row) in rows.iter().enumerate() {
                    if row.name()!="row" {return Err(source.error("a tiles block holds only row entries"));}
                    let text=string(row,0).filter(|text|!text.is_empty()).ok_or_else(||source.error("a tile row requires a string"))?;
                    if text.chars().count()!=usize::from(width) {return Err(source.error(format!("scene row {y} has {} tiles, expected {width}",text.chars().count())));}
                    for (x,code) in text.chars().enumerate() {
                        let tile=Tile::parse_char(code).ok_or_else(||source.error(format!("unknown tile {code:?} at {x},{y}")))?;
                        tiles.push(tile);
                    }
                }
                let point=|child:&Node|->Result<TilePoint>{
                    let at=field(child,"at").ok_or_else(||source.error("scene point requires an at entry"))?;
                    let x=u16::try_from(integer(at,0).ok_or_else(||source.error("at requires x"))?).map_err(|_|source.error("at x is outside its range"))?;
                    let y=u16::try_from(integer(at,1).ok_or_else(||source.error("at requires y"))?).map_err(|_|source.error("at y is outside its range"))?;
                    Ok(TilePoint::new(x,y))
                };
                let lookup=|category:&str,name:&str|->Result<u16>{
                    let key=(category.to_owned(),name.to_owned());
                    if ids.retired.contains(&key) {return Err(source.error(format!("reference to retired {category} {name}")));}
                    ids.values.get(&key).copied().ok_or_else(||source.error(format!("unknown {category} {name}")))
                };
                let mut spawns=Vec::new();
                let mut anchors=Vec::new();
                let mut exits=Vec::new();
                for child in children(node) {
                    match child.name() {
                        "spawn"=>{
                            check_fields(source,child,&["at","facing"],&[])?;
                            let name=string(child,0).filter(|name|!name.is_empty()).ok_or_else(||source.error("spawn requires a name"))?.to_owned();
                            let facing=Facing::parse(&text(child,"facing").ok_or_else(||source.error("spawn requires a facing"))?).ok_or_else(||source.error("unknown spawn facing"))?;
                            spawns.push(SceneSpawn{name,at:point(child)?,facing});
                        }
                        "anchor"=>{
                            check_fields(source,child,&["kind","target","label","at"],&[])?;
                            let name=string(child,0).filter(|name|!name.is_empty()).ok_or_else(||source.error("anchor requires a name"))?.to_owned();
                            let kind=AnchorKind::parse(&text(child,"kind").ok_or_else(||source.error("anchor requires a kind"))?).ok_or_else(||source.error("unknown anchor kind"))?;
                            let target_name=text(child,"target").ok_or_else(||source.error("anchor requires a target"))?;
                            let label=text(child,"label").filter(|label|!label.trim().is_empty());
                            let target=match kind {
                                AnchorKind::Vendor|AnchorKind::Smith=>AnchorTarget::Vendor(VendorId(lookup("vendor",&target_name)?)),
                                AnchorKind::Tavern|AnchorKind::Inn=>AnchorTarget::Location(LocationId(lookup("location",&target_name)?)),
                                AnchorKind::Quest=>AnchorTarget::Quest(QuestId(lookup("quest",&target_name)?)),
                                AnchorKind::Dwelling=>AnchorTarget::Dwelling(DwellingId(lookup("dwelling",&target_name)?)),
                            };
                            anchors.push(SceneAnchor{name,kind,target,label,at:point(child)?});
                        }
                        "exit"=>{
                            check_fields(source,child,&["edge","to","at"],&[])?;
                            let edge=text(child,"edge").ok_or_else(||source.error("exit requires an edge"))?;
                            let to=text(child,"to").ok_or_else(||source.error("exit requires a destination"))?;
                            exits.push(SceneExit{edge:EdgeId(lookup("edge",&edge)?),to:LocationId(lookup("location",&to)?),at:point(child)?});
                        }
                        "location"|"revision"|"width"|"height"|"tiles"=>{}
                        other=>return Err(source.error(format!("unknown scene field {other}"))),
                    }
                }
                pack.scenes.push(SceneDef{id:SceneId(r.own()?),location:LocationId(r.reference("location","location")?),revision:r.n("revision")?,width,height,tiles,map_digest:[0;32],spawns,anchors,exits});
            }
            "location"=>{
                let kind=location_kind(&r.s("kind")?).ok_or_else(||source.error("unknown location kind"))?;
                let table=text(node,"encounter-table").map(|name|r.id("encounter-table",&name).map(EncounterTableId)).transpose()?;
                let sessions=children(node).iter().filter(|node|node.name()=="tavern-session").map(|node|Ok((positional(&r,node,0)?,positional(&r,node,1)?))).collect::<Result<_>>()?;
                pack.locations.push(LocationDef{id:LocationId(r.own()?),name:name()?,kind,safe:r.b("safe")?,level_min:r.opt_n("level-min")?,level_max:r.opt_n("level-max")?,hidden:r.b("hidden")?,difficulty:r.opt_n("difficulty")?,inn_price:r.opt_n("inn-price")?,encounter_table:table,encounters_per_hour:r.opt_n("encounters-per-hour")?,spawn_pool:r.opt_n("spawn-pool")?,respawn_per_hour:r.opt_n("respawn-per-hour")?,tavern_sessions:sessions,monument:r.b("monument")?});
            }
            "edge"=>{
                // A way is open from the start unless it names the boss that bars it.
                let opens=match text(node,"barred-by") {None=>Opens::Always,Some(boss)=>Opens::Fallen(BossId(r.id("boss",&boss)?))};
                pack.edges.push(EdgeDef{id:EdgeId(r.own()?),from:LocationId(r.reference("from","location")?),to:LocationId(r.reference("to","location")?),minutes:r.n("minutes")?,hidden:r.b("hidden")?,encounter_rate:r.n("encounter-rate")?,difficulty:r.opt_n("difficulty")?,opens});
            }
            "monster"=>{
                let drops=children(node).iter().filter(|node|node.name()=="drop").map(|node|{let chance:u16=property(&r,node,"chance")?;if chance>1000{return Err(source.error("drop chance outside 0..1000"));}Ok(DropDef{item:ItemKindId(r.id("item",string(node,0).ok_or_else(||source.error("drop needs item"))?)?),chance:Permille::new(i32::from(chance)),quantity:property(&r,node,"quantity")?})}).collect::<Result<_>>()?;
                pack.monsters.push(MonsterDef{id:MonsterId(r.own()?),name:name()?,level:r.n("level")?,col_min:r.n("col-min")?,col_max:r.n("col-max")?,drops});
            }
            "encounter-table"=>{let groups=children(node).iter().filter(|node|node.name()=="group").map(|node|Ok(EncounterGroupDef{monster:MonsterId(r.id("monster",string(node,0).ok_or_else(||source.error("group requires monster"))?)?),count:property(&r,node,"count")?,weight:property(&r,node,"weight")?})).collect::<Result<_>>()?;pack.encounter_tables.push(EncounterTableDef{id:EncounterTableId(r.own()?),name:name()?,groups});}
            "pattern"=>pack.patterns.push(PatternDef{id:PatternId(r.own()?),name:name()?}),
            "boss"=>{
                let phases=children(node).iter().filter(|node|node.name()=="phase").map(|node|{let below:u16=property(&r,node,"below-hp")?;if below>1000{return Err(source.error("phase threshold outside range"));}Ok(BossPhaseDef{below_hp:Permille::new(i32::from(below)),pattern:PatternId(r.id("pattern",property_string(&r,node,"pattern")?)?),hp:property(&r,node,"hp")?})}).collect::<Result<_>>()?;
                pack.bosses.push(BossDef{id:BossId(r.own()?),name:name()?,location:LocationId(r.reference("location","location")?),phases,sentinel:MonsterId(r.reference("sentinel","monster")?),reward:ItemKindId(r.reference("reward","item")?),recommended_power:r.n("recommended-power")?,xp:r.n("xp")?,col:r.n("col")?,field:r.b("field")?,raid_min_level:r.n("raid-min-level")?,raid_min_size:r.n("raid-min-size")?});
            }
            "item"=>{
                let kind=ItemKind::parse(&r.s("kind")?).ok_or_else(||source.error("unknown item kind"))?;
                let rarity=ItemRarity::parse(&r.s("rarity")?).ok_or_else(||source.error("unknown item rarity"))?;
                let armor_slot=text(node,"armor-slot").map(|name|a2_base::ArmorSlot::parse(&name).ok_or_else(||source.error(format!("unknown armor-slot {name}")))).transpose()?;
                if (kind==ItemKind::Armor)!=armor_slot.is_some() {return Err(source.error("every armor item requires an armor-slot; other items cannot have one"));}
                let weapon_type=text(node,"weapon-type").map(|name|r.id("weapon-type",&name).map(WeaponTypeId)).transpose()?;
                // A weapon is of one type, which is what an aptitude is for; nothing else is of any.
                if kind!=ItemKind::Weapon && weapon_type.is_some() {return Err(source.error("only a weapon has a weapon-type"));}
                if kind==ItemKind::Weapon && weapon_type.is_none() {return Err(source.error("a weapon needs a weapon-type"));}
                pack.items.push(ItemKindDef{id:ItemKindId(r.own()?),name:name()?,kind,rarity,attack:r.opt_n("attack")?,defense:r.opt_n("defense")?,per_plus:r.opt_n("per-plus")?,max_plus:r.opt_n("max-plus")?,durability:r.opt_n("durability")?,heal:r.opt_n("heal")?,buy_price:r.n("buy-price")?,sell_price:r.n("sell-price")?,weapon_type,armor_slot});
            }
            "vendor"=>{let stock=children(node).iter().filter(|node|node.name()=="stock").map(|node|Ok(VendorStockDef{item:ItemKindId(r.id("item",string(node,0).ok_or_else(||source.error("stock requires item"))?)?),price:property(&r,node,"price")?})).collect::<Result<_>>()?;pack.vendors.push(VendorDef{id:VendorId(r.own()?),name:name()?,location:LocationId(r.reference("location","location")?),smith:r.b("smith")?,stock});}
            "quest"=>pack.quests.push(QuestDef{id:QuestId(r.own()?),name:name()?,location:LocationId(r.reference("location","location")?),needs:ItemKindId(r.reference("needs","item")?),quantity:r.n("quantity")?,reward:ItemKindId(r.reference("reward","item")?),teaches:children(node).iter().filter(|child|child.name()=="teach").map(|child|quest_fact(&r,nodes,child)).collect::<Result<_>>()?}),
            "skill"=>pack.skills.push(SkillDef{id:SkillId(r.own()?),name:name()?}),
            "fact"=>{
                let args=field(node,"args").map(|node|node.entries().iter().map(|entry|typed(&r,entry.value().as_string().ok_or_else(||source.error("fact args need types"))?)).collect::<Result<Vec<_>>>()).transpose()?.unwrap_or_default();
                let truth=r.s("truth")?;let truth=if truth=="none"{None}else{Some(registry(&r,"truth",truth,&mut pack.registry_refs.truths)?)};
                pack.facts.push(FactKindDef{id:FactKindId(r.own()?),name:name()?,args,value:typed(&r,&r.s("value")?)?,secrecy:r.pm("secrecy")?,news:r.pm("news")?,decay_per_day:r.n("decay-per-day")?,price:r.n("price")?,lie_allowed:r.b("lie-allowed")?,truth,track:r.b("track")?,floor:r.n("floor")?,cap:r.n("cap")?});
            }
            "weapon-type"=>pack.weapon_types.push(WeaponTypeDef{id:WeaponTypeId(r.own()?),name:name()?,title:r.s("title")?}),
            "trait"=>{
                let family=r.s("family")?;let family=TraitFamily::parse(&family).ok_or_else(||source.error(format!("unknown trait family {family}")))?;
                let words=|field_name:&str|->Result<Vec<String>> {match field(node,field_name) {None=>Ok(Vec::new()),Some(child)=>child.entries().iter().map(|entry|entry.value().as_string().filter(|word|entry.name().is_none()&&!word.is_empty()).map(str::to_owned).ok_or_else(||source.error(format!("{field_name} requires nonempty names")))).collect()}};
                let modifiers=children(node).iter().filter(|node|node.name()=="modifier").map(|node|modifier(&r,node)).collect::<Result<_>>()?;
                let abouts=[text(node,"about-weapon").map(|name|r.id("weapon-type",&name).map(|id|TraitAbout::Weapon(WeaponTypeId(id)))).transpose()?,text(node,"about-skill").map(|name|r.id("skill",&name).map(|id|TraitAbout::Skill(SkillId(id)))).transpose()?,text(node,"node").map(TraitAbout::Knack),feared(source,node)?.map(TraitAbout::Feared)];
                let mut abouts=abouts.into_iter().flatten();let about=abouts.next().unwrap_or(TraitAbout::Nothing);
                if abouts.next().is_some() {return Err(source.error("a trait is about one thing: one of about-weapon, about-skill, node and feared"));}
                pack.traits.push(TraitDef{id:TraitId(r.own()?),name:name()?,title:r.s("title")?,family,low:words("low")?,levels:words("levels")?,weight:r.opt_n("weight")?,describe:r.s("describe")?,modifiers,opposite:text(node,"opposite").map(|name|r.id("trait",&name).map(TraitId)).transpose()?,about,earned_by:text(node,"earned-by")});
            }
            "background"=>{
                let ages=field(node,"ages").ok_or_else(||source.error("missing ages"))?;
                let grants=children(node).iter().filter(|node|node.name()=="grant").map(|node|Ok((TraitId(r.id("trait",string(node,0).ok_or_else(||source.error("grant requires a trait"))?)?),property(&r,node,"level")?))).collect::<Result<_>>()?;
                let comfort_foods=children(node).iter().filter(|node|node.name()=="comfort-food").map(|dish|comfort_food(source,dish,pack)).collect::<Result<_>>()?;
                pack.backgrounds.push(BackgroundDef{id:BackgroundId(r.own()?),name:name()?,title:r.s("title")?,age_min:positional(&r,ages,0)?,age_max:positional(&r,ages,1)?,cost:r.n("cost")?,grants,comfort_foods,first_line:r.s("first-line")?});
            }
            "drift"=>{let changes=children(node).iter().filter(|node|node.name()=="trait").map(|node|Ok((TraitId(r.id("trait",string(node,0).ok_or_else(||source.error("drift trait needs name"))?)?),positional(&r,node,1)?))).collect::<Result<_>>()?;pack.drift.push(DriftRuleDef{id:DriftRuleId(r.own()?),name:name()?,changes});}
            "curve"=>{let points=children(node).iter().filter(|node|node.name()=="point").map(|node|Ok((positional(&r,node,0)?,positional(&r,node,1)?))).collect::<Result<Vec<_>>>()?;let curve=Curve::new(&points).ok_or_else(||source.error("curve needs 2..8 points with strictly ascending x and i64 interior interpolation products"))?;pack.curves.push(CurveDef{id:CurveId(r.own()?),name:name()?,curve});}
            "consideration"=>{let input=registry(&r,"input",r.s("input")?,&mut pack.registry_refs.inputs)?;
                let authored_argument=text(node,"argument");
                let argument=match input.as_str() {
                    "trait"=>Some(ConsiderationArgument::Trait(TraitId(r.id("trait",authored_argument.as_deref().ok_or_else(||source.error("trait input requires a trait argument"))?)?))),
                    "proficiency"|"can-slot"|"slot-switch-cost"=>Some(ConsiderationArgument::Skill(SkillId(r.id("skill",authored_argument.as_deref().ok_or_else(||source.error("skill input requires a skill argument"))?)?))),
                    "knows-location"|"believed-zone-danger"=>Some(ConsiderationArgument::Location(LocationId(r.id("location",authored_argument.as_deref().ok_or_else(||source.error("location input requires a location argument"))?)?))),
                    "friends-in-occupation"=>Some(ConsiderationArgument::Career(CareerId(r.id("career",authored_argument.as_deref().ok_or_else(||source.error("occupation input requires a career argument"))?)?))),
                    _=>{if authored_argument.is_some(){return Err(source.error(format!("input {input} does not accept an argument")));}None}
                };
                pack.considerations.push(ConsiderationDef{id:ConsiderationId(r.own()?),name:name()?,says:r.s("says")?,input,argument,curve:CurveId(r.reference("curve","curve")?),weight:r.n("weight")?});}
            "career"=>{let goals=children(node).iter().filter(|node|node.name()=="goal").map(|node|Ok((GoalKindId(r.id("goal",string(node,0).ok_or_else(||source.error("career goal requires name"))?)?),property(&r,node,"weight")?))).collect::<Result<_>>()?;pack.careers.push(CareerDef{id:CareerId(r.own()?),name:name()?,slot:text(node,"slot").map(|name|r.id("skill",&name).map(SkillId)).transpose()?,goals,considerations:r.considers()?,settled:children(node).iter().find(|node|node.name()=="settled").map(|node|Ok::<_,Error>(SettledDay {xp:property(&r,node,"xp")?,col:property(&r,node,"col")?,skill:property(&r,node,"skill")?,at_the_front:node.prop("at-the-front").and_then(|value|value.as_bool()).ok_or_else(||source.error("settled requires at-the-front=#true or #false"))?})).transpose()?});}
            "goal"=>{let complete=registry(&r,"condition",r.s("complete")?,&mut pack.registry_refs.conditions)?;pack.goals.push(GoalDef{id:GoalKindId(r.own()?),name:name()?,complete,abandon_after_failures:r.n("abandon-after-failures")?,abandon_if:children(node).iter().filter(|node|node.name()=="abandon-if").map(|node|Ok(GoalAbandonDef{condition:registry(&r,"condition",string(node,0).ok_or_else(||source.error("abandon-if requires a condition"))?.to_owned(),&mut pack.registry_refs.conditions)?,days:property(&r,node,"days")?})).collect::<Result<_>>()?,methods:r.refs("methods","method")?.into_iter().map(MethodId).collect()});}
            "method"=>{let mut steps=Vec::new();for step in children(node).iter().filter(|node|node.name()=="step") {let operator=string(step,0).ok_or_else(||source.error("step needs operator"))?;let kind=step.prop("kind").and_then(|value|value.as_string());if kind!=Some("subgoal") && operator!="attend" && source.node.prop("retired").and_then(|value|value.as_bool())!=Some(true) {
                    if content_registry::METHOD_OPERATORS.binary_search(&operator).is_err(){return Err(source.error(format!("unsupported method operator {operator}")));}
                    if let Some(argument)=step.prop("argument").and_then(|value|value.as_string()) && !content_registry::valid_method_argument(operator,argument){return Err(source.error(format!("unsupported {operator} argument {argument}")));}
                }
                let operator=if kind==Some("subgoal"){StepOperator::Subgoal(GoalKindId(r.id("goal",operator)?))}else if operator=="attend"{StepOperator::Attend}else{StepOperator::Verb(VerbId(r.id("verb",operator)?))};let selector=step.prop("selector").and_then(|value|value.as_string()).map(|name|registry(&r,"selector",name.to_owned(),&mut pack.registry_refs.selectors)).transpose()?;let argument=step.prop("argument").and_then(|value|value.as_string()).map(str::to_owned);let until=step.prop("until").and_then(|value|value.as_string()).map(|name|registry(&r,"condition",name.to_owned(),&mut pack.registry_refs.conditions)).transpose()?;if until.is_some() && !matches!(operator,StepOperator::Verb(id) if nodes.iter().find(|source|source.category()=="verb" && ids.values.get(&("verb".to_owned(),source.name().expect("assigned verb name").to_owned()))==Some(&id.0)).is_some_and(|source|text(&source.node,"kind").as_deref()==Some("action"))) {return Err(source.error("until can only repeat a time-consuming action"));}
                steps.push(StepDef{operator,selector,argument,until});}pack.methods.push(MethodDef{id:MethodId(r.own()?),name:name()?,says:r.s("says")?,goal:GoalKindId(r.reference("for","goal")?),min_minutes:r.n("min-minutes")?,considerations:r.considers()?,steps});}
            "verb"=>{let kind=match r.s("kind")?.as_str(){"action"=>VerbKind::Action,"act"=>VerbKind::Act,_=>return Err(source.error("invalid verb kind"))};let resolver=registry(&r,"resolver",r.s("resolver")?,&mut pack.registry_refs.resolvers)?;pack.verbs.push(VerbDef{id:VerbId(r.own()?),name:name()?,kind,resolver,describe:r.s("describe")?,min_minutes:r.n("min-minutes")?,max_minutes:r.n("max-minutes")?,fatigue_per_hour:r.n("fatigue-per-hour")?,learns:r.refs("learns","fact")?.into_iter().map(FactKindId).collect(),chronicles:r.refs("chronicle","chronicle")?.into_iter().map(ChronicleKindId).collect()});}
            "rel-rule"=>pack.rel_rules.push(RelRuleDef{id:RelRuleId(r.own()?),name:name()?,trust:r.opt_n("trust")?,affinity:r.opt_n("affinity")?,respect:r.opt_n("respect")?,familiarity:r.opt_n("familiarity")?,memory:r.b("memory")?}),
            "memory"=>pack.memory_kinds.push(MemoryKindDef{id:MemoryKindId(r.own()?),name:name()?}),
            "commitment"=>pack.commitment_kinds.push(CommitmentKindDef{name:name()?,grace_minutes:r.n("grace-minutes")?}),
            "fortune-kind"=>pack.fortunes.push(FortuneDef {id:FortuneKindId(r.own()?),name:name()?,describe:r.s("describe")?,good:r.b("good")?,weight:r.n("weight")?,col:r.n("col")?,strain:r.n("strain")?,luck:r.n("luck")?}),
            "incident"=>pack.incidents.push(IncidentDef {id:IncidentKindId(r.own()?),name:name()?,deed:text(node,"deed").map(|deed|r.id("deed",&deed).map(DeedKindId)).transpose()?,weight:r.n("weight")?,cap:field(node,"cap").map(|_|r.n("cap")).transpose()?,lie_allowed:r.b("lie-allowed")?}),
            "deed"=>pack.deeds.push(DeedDef {id:DeedKindId(r.own()?),name:name()?,describe:r.s("describe")?,witness:match r.s("witness")?.as_str() {"all-present"=>DeedWitness::AllPresent,"actors"=>DeedWitness::Actors,"local-audience"=>DeedWitness::LocalAudience,_=>return Err(source.error("unknown deed witness rule"))},unit:match r.s("unit")?.as_str() {"event"=>DeedUnit::Event,"value"=>DeedUnit::Value,_=>return Err(source.error("unknown deed count unit"))},every:r.n("every")?,weight:r.n("weight")?,regard:r.n("regard")?,news:Permille::new(r.n("news")?),decay_per_day:r.n("decay-per-day")?}),
            "crime"=>pack.crime=RenownCrimeRules {theft_strain:r.n("theft-strain")?,bribe_strain:r.n("bribe-strain")?,lie_strain:r.n("lie-strain")?,stolen_sale_share:r.n("stolen-sale-share")?,accusation_deeds:r.refs("accusation-deeds","deed")?.into_iter().map(DeedKindId).collect(),theft_col:r.n("theft-col")?,lift_notice:r.n("lift-notice")?,take_notice:r.n("take-notice")?,accusation_threshold:r.n("accusation-threshold")?,accusation_base:r.n("accusation-base")?,accusation_name_weight:r.n("accusation-name-weight")?,penance_days:r.n("penance-days")?,bribe_break_odds:r.n("bribe-break-odds")?,bribe_price:r.n("bribe-price")?,robbery_fear:r.n("robbery-fear")?,restitution:r.n("restitution")?,evil_chance:r.n("evil-chance")?,selfless_chance:r.n("selfless-chance")?,vain_chance:r.n("vain-chance")?,light_fingered_chance:r.n("light-fingered-chance")?,theft_weight_resentment:r.n("theft-weight-resentment")?,theft_weight_purse:r.n("theft-weight-purse")?,theft_weight_unnoticed:r.n("theft-weight-unnoticed")?,theft_weight_alone:r.n("theft-weight-alone")?,theft_purse_per_level:r.n("theft-purse-per-level")?,theft_purse_kit_share:r.n("theft-purse-kit-share")?,theft_purse_scale:r.n("theft-purse-scale")?,theft_level_edge:r.n("theft-level-edge")?,theft_take_share:r.n("theft-take-share")?,theft_need_share:r.n("theft-need-share")?,theft_need_col:r.n("theft-need-col")?,theft_take_cap:r.n("theft-take-cap")?},
            "violence"=>pack.violence=ViolenceRules {passing_strain:r.n("passing-strain")?,harm_strain:r.n("harm-strain")?,kill_strain:r.n("kill-strain")?,duel_kill_strain:r.n("duel-kill-strain")?,righteous_kill_strain:r.n("righteous-kill-strain")?,evil_kill_ease:r.n("evil-kill-ease")?,kill_ceiling:r.n("kill-ceiling")?,unseen_kill_karma:r.n("unseen-kill-karma")?,righteousness_karma:r.n("righteousness-karma")?,vengeance_days:r.n("vengeance-days")?,equal_strength:r.n("equal-strength")?,callous_strain:r.n("callous-strain")?,duel_kill_karma:r.n("duel-kill-karma")?,duel_fame_divisor:r.n("duel-fame-divisor")?},
            "renown"=>pack.renown=RenownDef {karma_limit:r.n("karma-limit")?,karma_settle:r.n("karma-settle")?,board_days:r.n("board-days")?,board_size:r.n("board-size")?,board_confidence:r.n("board-confidence")?,brag_confidence:r.n("brag-confidence")?,proposal_weight:r.n("proposal-weight")?,cost_threshold:r.n("cost-threshold")?,envy:r.n("envy")?,failure_strain:r.n("failure-strain")?,refusal_deed:Some(DeedKindId(r.reference("refusal-deed","deed")?)),fortune_odds:r.n("fortune-odds")?},
            "chance-draw"=>{
                let kind=DrawKind::parse(&name()?).ok_or_else(||source.error("unknown chance draw"))?;
                let tag=a2_base::rng::RngTag::parse(&r.s("stream")?).ok_or_else(||source.error("unknown chance stream"))?;
                let good=GoodDraw::parse(&r.s("good")?).ok_or_else(||source.error("unknown favourable draw direction"))?;
                pack.chance_rules.push(ChanceRuleDef {kind,tag,good,lean:r.n("lean")?});
            },
            "chronicle"=>pack.chronicle_kinds.push(ChronicleKindDef{id:ChronicleKindId(r.own()?),name:name()?,significance:r.n("significance")?,magnitude_curve:text(node,"magnitude-curve").map(|name|r.id("curve",&name).map(CurveId)).transpose()?,schema:chronicle_schema(source)?,consequences:chronicle_consequences(source,ids)?}),
            "storylet"=>{
                // What is recognised in the chronicle is authored in the story pack; the world pack holds only what a person may offer.
                if r.s("kind")?!="offer" {return Err(source.error("a world storylet is an offer; observe patterns belong to the story pack"));}
                let mut roles=Vec::new();for role in children(node).iter().filter(|node|node.name()=="role") {let selector=registry(&r,"selector",property_string(&r,role,"from")?.to_owned(),&mut pack.registry_refs.selectors)?;let requires=children(role).iter().filter(|node|node.name()=="require").map(|node|{
                    let asked=string(node,0).ok_or_else(||source.error("require needs predicate"))?;
                    // That the actor holds an impression of the candidate is asked by the impression's name, which is this pack's and no registered function's.
                    match content_registry::impression_predicate(asked) {Some(impression)=>r.id("impression",impression).map(|_|asked.to_owned()),None=>registry(&r,"predicate",asked.to_owned(),&mut pack.registry_refs.predicates)}
                }).collect::<Result<_>>()?;roles.push(StoryletRoleDef{name:string(role,0).ok_or_else(||source.error("role requires name"))?.to_owned(),selector,requires});}
                let requires=children(node).iter().filter(|node|node.name()=="require").map(|node|registry(&r,"predicate",string(node,0).ok_or_else(||source.error("require needs predicate"))?.to_owned(),&mut pack.registry_refs.predicates)).collect::<Result<_>>()?;
                pack.storylets.push(StoryletDef{id:StoryletId(r.own()?),name:name()?,roles,requires,considerations:r.considers()?,verb:text(node,"verb").map(|name|r.id("verb",&name).map(VerbId)).transpose()?,offer:text(node,"offer").map(|value|match value.as_str(){"invite-party"=>Ok(OfferKind::InviteParty),"share-facts"=>Ok(OfferKind::ShareFacts),"sell-fact"=>Ok(OfferKind::SellFact),"sell-materials"=>Ok(OfferKind::SellMaterials),"ask-materials"=>Ok(OfferKind::AskMaterials),"meet"=>Ok(OfferKind::Meet),"ask-escort"=>Ok(OfferKind::AskEscort),"commission"=>Ok(OfferKind::Commission),"raid-signup"=>Ok(OfferKind::RaidSignup),"friend"=>Ok(OfferKind::Friend),"announce-raid"=>Ok(OfferKind::AnnounceRaid),"warn-friend"=>Ok(OfferKind::WarnFriend),_=>Err(source.error("unknown offer kind"))}).transpose()?,window_minutes:r.opt_n("window-minutes")?,quantity:r.opt_n("quantity")?,price_multiplier:r.opt_n("price-multiplier")?,base_price:r.opt_n("base-price")?,weight:r.n("weight")?,cooldown_minutes:r.n("cooldown-minutes")?,present:r.s("present")?});
            }
            "condition"=>{
                let slot=text(node,"slot").map(|name|ConditionSlot::parse(&name).ok_or_else(||source.error(format!("unknown condition slot {name}")))).transpose()?;
                let lasts_minutes:u16=r.n("lasts-minutes")?;
                if !(1..=1440*7).contains(&lasts_minutes) {return Err(source.error("lasts-minutes must be within 1..10080"));}
                let modifiers=children(node).iter().filter(|node|node.name()=="modifier").map(|node|modifier(&r,node)).collect::<Result<_>>()?;
                pack.conditions.push(ConditionDef{id:ConditionId(r.own()?),name:name()?,title:r.s("title")?,slot,describe:r.s("describe")?,lasts_minutes,graded:r.b("graded")?,modifiers,in_a_fight:text(node,"in-a-fight"),then:text(node,"then").map(|name|r.person_condition(&name)).transpose()?});
            }
            "habit"=>{
                let habit=HabitDef{id:HabitId(r.own()?),name:name()?,title:r.s("title")?,describe:r.s("describe")?,gain_per_use:r.n("gain-per-use")?,fade_per_day:r.n("fade-per-day")?,tolerance_at:r.n("tolerance-at")?,dependence_at:r.n("dependence-at")?,without:r.person_condition(&r.s("without")?)?,dry_days_to_clear:r.n("dry-days-to-clear")?};
                if habit.tolerance_at==0 || habit.tolerance_at>=habit.dependence_at || habit.dependence_at>1000 {return Err(source.error("habit thresholds require 0 < tolerance-at < dependence-at <= 1000"));}
                // A habit that clears after no dry days at all would be gone before it could be felt.
                if habit.dry_days_to_clear==0 {return Err(source.error("dry-days-to-clear must be positive"));}
                pack.habits.push(habit);
            }
            "scale"=>{
                let rungs=children(node).iter().filter(|node|node.name()=="rung").map(|node|Ok(ScaleRung{at:positional(&r,node,0)?,rank:node.prop("rank").and_then(|value|value.as_string()).map(str::to_owned),word:string(node,1).ok_or_else(||source.error("rung requires a value and a word"))?.to_owned()})).collect::<Result<Vec<_>>>()?;
                if rungs.is_empty() || rungs.len()>8 {return Err(source.error("a scale has 1..8 rungs"));}
                if rungs.windows(2).any(|pair|pair[0].at>=pair[1].at) {return Err(source.error("scale rungs must be strictly ascending"));}
                let better=r.s("better")?;let better=ScaleBetter::parse(&better).ok_or_else(||source.error(format!("a scale is better higher, lower or neither, not {better}")))?;
                pack.scales.push(ScaleDef{id:ScaleId(r.own()?),name:name()?,quantity:r.s("quantity")?,describe:r.s("describe")?,below:r.s("below")?,better,rungs});
            }
            // Read below, once every dish a background names has its place.
            "cast"=>{}
            "fare"=>fare::compile(source,ids,pack)?,
            // Read below, once every vendor has the stock it was declared with.
            "shelf"|"pages"|"briefing"=>{}
            category if life::owns(category)=>life::compile(source,ids,pack)?,
            category if fighting::owns(category)=>fighting::compile(source,ids,pack)?,
            category if guilds::owns(category)=>guilds::compile(source,pack)?,
            category if bands::owns(category)=>bands::compile(source,pack)?,
            category if expeditions::owns(category)=>expeditions::compile(source,ids,pack)?,
            category if impressions::owns(category)=>impressions::compile(source,ids,pack)?,
            category if labyrinth::owns(category)=>labyrinth::compile(source,ids,pack)?,
            _=>return Err(source.error("unsupported category")),
        }
    }
    life::settle(pack);
    for source in nodes.iter().filter(|source|source.category()=="cast") {
        let r=Reader{source,ids};let node=r.node();
        let gender=r.s("gender")?;let gender=a2_base::Gender::parse(&gender).ok_or_else(||source.error(format!("unknown gender {gender}")))?;
        let tier=r.s("tier")?;let tier=CastTier::parse(&tier).ok_or_else(||source.error(format!("unknown cast tier {tier}")))?;
        let mut temperament=Vec::new();
        for child in children(node).iter().filter(|child|child.name()=="temperament") {
            let level:i32=property(&r,child,"level")?;
            if !(1..=5).contains(&level) {return Err(source.error("a temperament level runs from 1 to 5"));}
            // A level is a band of the axis, a hundred wide, on one side of the middle: the
            // person stands at the middle of theirs, and at the fifth level at the very end.
            let lean=match property_string(&r,child,"end")? {"high"=>100*level,"low"=>-100*level,other=>return Err(source.error(format!("a temperament end is high or low, not {other}")))};
            temperament.push((TraitId(r.id("trait",named(source,child)?)?),Permille::new(500+lean)));
        }
        let mut traits=children(node).iter().filter(|child|child.name()=="trait").map(|child|Ok((TraitId(r.id("trait",named(source,child)?)?),positional(&r,child,1)?))).collect::<Result<Vec<(TraitId,u8)>>>()?;
        traits.sort();
        let dish=field(node,"comfort-food").ok_or_else(||source.error("missing string comfort-food"))?;
        let sheet=a2_content::sheet::Sheet {background:BackgroundId(r.reference("background","background")?),age:r.n("age")?,comfort_food:comfort_food(source,dish,pack)?,budget:r.n("budget")?,traits};
        let friends=children(node).iter().filter(|child|child.name()=="friend").map(|child|Ok(CastId(r.id("cast",named(source,child)?)?))).collect::<Result<_>>()?;
        let multiplier=if field(node,"combat-multiplier").is_some() {r.opt_n::<u16>("combat-multiplier")?} else {1};
        let combat_multiplier=core::num::NonZeroU16::new(multiplier).ok_or_else(||source.error("combat-multiplier must be positive"))?;
        let affinities=children(node).iter().filter(|child|child.name()=="affinity").map(|child|{
            let target=CastId(r.id("cast",named(source,child)?)?);
            let affinity:i32=positional(&r,child,1)?;
            if !(-1000..=1000).contains(&affinity) {return Err(source.error("affinity must be within -1000..1000"));}
            Ok((target,a2_base::Signed::new(affinity)))
        }).collect::<Result<_>>()?;
        let starts_with=children(node).iter().filter(|child|child.name()=="starts-with").map(|child|r.person_condition(named(source,child)?)).collect::<Result<_>>()?;
        pack.cast.push(CastDef {id:CastId(r.own()?),gender,name:source.name()?.to_owned(),handle:NameId(r.id("name",&r.s("handle")?)?),real_name:text(node,"real-name").unwrap_or_default(),tier,sheet,temperament,weapon_type:WeaponTypeId(r.reference("weapon-type","weapon-type")?),friends,combat_multiplier,affinities,starts:r.s("starts")?,starts_with});
    }
    // A shelf adds to what a vendor declared elsewhere sells, after the vendor's own
    // stock and in source order, so a file that brings new goods can put them on a
    // counter that is already there.
    for source in nodes.iter().filter(|source|source.category()=="shelf") {
        let r=Reader{source,ids};
        let vendor=VendorId(r.id("vendor",source.name()?)?);
        let vendor=pack.vendors.iter_mut().find(|def|def.id==vendor).ok_or_else(||source.error("a shelf is of a vendor declared in this pack"))?;
        for node in children(r.node()).iter().filter(|node|node.name()=="stock") {
            let name=string(node,0).ok_or_else(||source.error("stock requires item"))?;
            let item=ItemKindId(r.id("item",name)?);
            if vendor.stock.iter().any(|stock|stock.item==item) {return Err(source.error(format!("vendor {} already sells {name}",vendor.name)));}
            vendor.stock.push(VendorStockDef{item,price:property(&r,node,"price")?});
        }
    }
    // Pages add to what a book declared elsewhere teaches, after the book's own recipes
    // and in source order, so a file that brings new things to make can put how they are
    // made in a book that is already there.
    for source in nodes.iter().filter(|source|source.category()=="pages") {
        let r=Reader{source,ids};
        let item=ItemKindId(r.id("item",source.name()?)?);
        let book=pack.books.iter_mut().find(|def|def.item==item).ok_or_else(||source.error("pages are of a book declared in this pack"))?;
        for node in children(r.node()).iter().filter(|node|node.name()=="teaches") {
            let name=string(node,0).ok_or_else(||source.error("teaches requires a recipe"))?;
            let recipe=RecipeId(r.id("recipe",name)?);
            if book.teaches.contains(&recipe) {return Err(source.error(format!("{} already teaches {name}",source.name()?)));}
            book.teaches.push(recipe);
        }
    }
    for source in nodes.iter().filter(|source|source.category()=="briefing") {
        validate_fields(source)?;
        let r=Reader {source,ids};
        let location=LocationId(r.id("location",source.name()?)?);
        if pack.public_briefings.iter().any(|briefing|briefing.location==location) {return Err(source.error("duplicate briefing at a public hub"));}
        if !pack.locations[location.index()].safe || !matches!(pack.locations[location.index()].kind,LocationKind::Town|LocationKind::Village) {return Err(source.error("a briefing belongs at a safe public hub"));}
        let teaches:Vec<_>=children(r.node()).iter().map(|node|quest_fact(&r,nodes,node)).collect::<Result<_>>()?;
        let mut seen=BTreeSet::new();
        for fact in &teaches {
            let def=&pack.facts[fact.kind.index()];
            if def.truth.as_deref()!=Some("zone-danger") || def.args!=[FactType::Location] {return Err(source.error("public briefings teach zone-danger geography only"));}
            for (value,kind) in [(fact.a,def.args.first()),(fact.b,def.args.get(1))] {
                if kind==Some(&FactType::Location) && pack.locations[usize::try_from(value).expect("authored location index fits")].hidden {return Err(source.error("a public briefing cannot reveal a hidden place"));}
            }
            if !seen.insert((fact.kind,fact.a,fact.b)) {return Err(source.error("duplicate fact in a public briefing"));}
        }
        if teaches.is_empty() {return Err(source.error("a public briefing teaches at least one fact"));}
        pack.public_briefings.push(PublicBriefingDef {location,teaches});
    }
    pack.public_briefings.sort_by_key(|briefing|briefing.location);
    life::finish(pack);
    macro_rules! sort {($($field:ident),*)=>{$(pack.$field.sort_by_key(|def|def.id);)*};}
    sort!(locations,edges,monsters,encounter_tables,patterns,bosses,items,vendors,quests,skills,facts,traits,drift,curves,considerations,careers,goals,methods,verbs,rel_rules,memory_kinds,chronicle_kinds,storylets,conditions,habits,scales,weapon_types,backgrounds,cast);
    for refs in [&mut pack.registry_refs.inputs,&mut pack.registry_refs.selectors,&mut pack.registry_refs.conditions,&mut pack.registry_refs.predicates,&mut pack.registry_refs.resolvers,&mut pack.registry_refs.truths] {refs.sort();refs.dedup();}
    pack.names.sort_by_key(|name|ids.values[&("name".to_owned(),name.clone())]);
    Ok(())
}

/// What a character sheet is dealt from: the traits and their families, the backgrounds,
/// and the population's shares. Each refusal names the declaration it is about.
fn validate_sheets(nodes:&[SourceNode],pack:&Content)->Result<()> {
    let at=|category:&str,name:&str|nodes.iter().find(|source|source.category()==category && source.name().ok()==Some(name)).expect("compiled declaration source");
    let people=nodes.iter().find(|source|source.category()=="population").expect("validated population source");
    let live=|id:TraitId|!pack.is_retired(id);
    for def in pack.traits.iter().filter(|def|live(def.id)) {
        let refuse=|message:String|Err(at("trait",&def.name).error(format!("trait {}: {message}",def.name)));
        let sign=match def.family {TraitFamily::Temperament|TraitFamily::Lifestyle|TraitFamily::Innate=>0,TraitFamily::Flaw|TraitFamily::Fear=>-1,TraitFamily::Gift|TraitFamily::Aptitude|TraitFamily::Knack|TraitFamily::Appetite|TraitFamily::Keeping=>1};
        if i32::from(def.weight).signum()!=sign {return refuse(format!("a {} has a {} weight",def.family.name(),match sign {0=>"zero",1=>"positive",_=>"negative"}));}
        if def.title.is_empty() || def.describe.is_empty() {return refuse("title and describe say what it is and cannot be empty".into());}
        if def.family==TraitFamily::Innate&&(def.levels.len()!=1||!def.modifiers.is_empty()||def.about!=TraitAbout::Nothing||def.opposite.is_some()) {return refuse("an innate nature has one name, no stat benefit and no purchased opposite".into());}
        if def.family==TraitFamily::Temperament {
            if def.low.len()!=5 || def.levels.len()!=5 {return refuse("a temperament axis names five levels toward each end, in low and in levels".into());}
            if !def.modifiers.is_empty() || def.opposite.is_some() || def.about!=TraitAbout::Nothing || def.earned_by.is_some() {return refuse("a temperament axis is read as a number: it carries no modifier, opposite or subject".into());}
            continue;
        }
        if !def.low.is_empty() {return refuse("only a temperament axis has a low end".into());}
        if def.earned_by.is_some() && def.family!=TraitFamily::Lifestyle {return refuse("only a lifestyle is earned, and says how in earned-by".into());}
        if !matches!(def.levels.len(),1|5) {return refuse("levels is one name for every level or five names".into());}
        let fits=match &def.about {TraitAbout::Nothing=>true,TraitAbout::Weapon(_)|TraitAbout::Skill(_)=>def.family==TraitFamily::Aptitude,TraitAbout::Knack(_)=>def.family==TraitFamily::Knack,TraitAbout::Feared(_)=>def.family==TraitFamily::Fear};
        if !fits {return refuse("about-weapon and about-skill are an aptitude's, node a knack's and feared a fear's".into());}
        // A knack is nothing but its node, and a fear nothing but what it is of.
        if def.family==TraitFamily::Knack && !matches!(&def.about,TraitAbout::Knack(node) if !node.is_empty()) {return refuse("a knack names the build node its holder fights with, in node".into());}
        if def.family==TraitFamily::Fear && !matches!(&def.about,TraitAbout::Feared(feared) if !feared.what.is_empty()) {return refuse("a fear says what it is of, in feared".into());}
        if let TraitAbout::Weapon(kind)=def.about && pack.traits.iter().any(|other|other.id<def.id && live(other.id) && other.about==TraitAbout::Weapon(kind)) {return refuse(format!("{} already has an aptitude",pack.weapon_types[kind.index()].name));}
        if let Some(opposite)=def.opposite {
            let other=&pack.traits[opposite.index()];
            let pairs=|family:TraitFamily|matches!(family,TraitFamily::Gift|TraitFamily::Flaw|TraitFamily::Appetite|TraitFamily::Keeping);
            if !pairs(def.family) || !pairs(other.family) {return refuse(format!("only gifts, flaws, appetites and keepings have opposites, and {} is not one of them or it is not",other.name));}
            if opposite==def.id || other.opposite!=Some(def.id) {return refuse(format!("its opposite {} does not name it back",other.name));}
        }
    }
    for rule in pack.drift.iter().filter(|rule|!pack.is_retired(rule.id)) {
        if let Some((moved,_))=rule.changes.iter().find(|(moved,_)|pack.traits[moved.index()].family!=TraitFamily::Temperament) {return Err(at("drift",&rule.name).error(format!("drift {} moves {}, which is not a temperament axis",rule.name,pack.traits[moved.index()].name)));}
    }
    let axes:Vec<_>=pack.traits.iter().filter(|def|live(def.id) && def.family==TraitFamily::Temperament).map(|def|def.id).collect();
    let mut drawn:Vec<_>=pack.population.trait_ranges.iter().map(|range|range.0).collect();drawn.sort();
    if drawn!=axes {return Err(people.error("every temperament axis, and nothing else, needs one population distribution"));}
    if let Some(scale)=pack.scales.iter().find(|scale|scale.name=="temperament-level" && !pack.is_retired(scale.id)) && scale.rungs.len()!=5 {return Err(at("scale","temperament-level").error("temperament-level has five rungs, one for each level an axis names"));}
    let holds_apart=|held:&[(TraitId,u8)]|->Option<String> {
        for (index,(kind,_)) in held.iter().enumerate() {
            let def=&pack.traits[kind.index()];
            if held[..index].iter().any(|(other,_)|other==kind) {return Some(format!("{} twice",def.name));}
            if held[..index].iter().any(|(other,_)|def.opposite==Some(*other)) {return Some(format!("{} and its opposite",def.name));}
        }
        (held.iter().filter(|(kind,_)|pack.traits[kind.index()].family==TraitFamily::Knack).count()>1).then(||"more than one knack".to_owned())
    };
    for def in pack.backgrounds.iter().filter(|def|!pack.is_retired(def.id)) {
        let refuse=|message:String|Err(at("background",&def.name).error(format!("background {}: {message}",def.name)));
        if def.age_min>def.age_max {return refuse("ages run from the younger to the older".into());}
        if let Some((kind,_))=def.grants.iter().find(|(kind,level)|!(1..=5).contains(level) || matches!(pack.traits[kind.index()].family,TraitFamily::Temperament|TraitFamily::Lifestyle)) {return refuse(format!("it grants {} at a level from 1 to 5, and never a temperament or a lifestyle",pack.traits[kind.index()].name));}
        if let Some(clash)=holds_apart(&def.grants) {return refuse(format!("it grants {clash}"));}
        let mut dishes=def.comfort_foods.clone();dishes.sort();dishes.dedup();
        if !(2..=4).contains(&def.comfort_foods.len()) || dishes.len()!=def.comfort_foods.len() {return refuse("it names two to four different comfort foods".into());}
        if !def.first_line.contains("{age}") {return refuse("its first-line says the age as {age}".into());}
    }
    let population=&pack.population;
    if population.refund_cap>1000 || population.flaw_chance>1000 || population.flaw_level_two>1000 {return Err(people.error("refund-cap, flaw-chance and flaw-level-two are permille, 0..1000"));}
    let once=|what:&str,keys:Vec<String>,shares:Vec<u16>|->Result<()> {
        if shares.contains(&0) {return Err(people.error(format!("a {what} line needs a positive share")));}
        let mut seen=BTreeSet::new();
        match keys.iter().find(|key|!seen.insert(key.as_str())) {Some(key)=>Err(people.error(format!("{what} {key} is given a share twice"))),None=>Ok(())}
    };
    once("gender",population.gender_weights.iter().map(|(gender,_)|gender.name().to_owned()).collect(),population.gender_weights.iter().map(|share|share.1).collect())?;
    if population.gender_weights.is_empty() {return Err(people.error("a population needs a gender with a positive share"));}
    once("background",population.backgrounds.iter().map(|(id,_)|pack.backgrounds[id.index()].name.clone()).collect(),population.backgrounds.iter().map(|share|share.1).collect())?;
    once("weapon-type",population.weapon_types.iter().map(|(id,_)|pack.weapon_types[id.index()].name.clone()).collect(),population.weapon_types.iter().map(|share|share.1).collect())?;
    once("buy",population.buys.iter().map(|(purchase,_)|match purchase {Purchase::Raise=>"raise".to_owned(),Purchase::New(family)=>family.name().to_owned()}).collect(),population.buys.iter().map(|share|share.1).collect())?;
    if population.backgrounds.is_empty() {return Err(people.error("a population needs at least one background with a share"));}
    if let Some((kind,_))=population.weapon_types.iter().find(|(kind,_)|!pack.traits.iter().any(|def|live(def.id) && def.about==TraitAbout::Weapon(*kind))) {return Err(people.error(format!("weapon-type {} is handed out and has no aptitude",pack.weapon_types[kind.index()].name)));}
    if let Some((kind,weapon))=population.starting_weapons.iter().find(|(kind,weapon)|pack.items[weapon.index()].weapon_type!=Some(*kind)) {return Err(people.error(format!("weapon-type {} is handed {}, which is not a weapon of that type",pack.weapon_types[kind.index()].name,pack.items[weapon.index()].name)));}
    if let Some(family)=population.buys.iter().find_map(|(purchase,_)|match purchase {Purchase::New(family) if !matches!(family,TraitFamily::Gift|TraitFamily::Aptitude|TraitFamily::Knack|TraitFamily::Appetite|TraitFamily::Keeping)=>Some(family),_=>None}) {return Err(people.error(format!("points cannot buy a {}",family.name())));}
    Ok(())
}

/// The authored people. Each has a sheet held to what anyone's is, stands once on each
/// axis they stand on, and is the friend of whoever they call a friend. Each refusal
/// names the person it is about.
fn validate_cast(nodes:&[SourceNode],pack:&Content)->Result<()> {
    for def in &pack.cast {
        let source=nodes.iter().find(|source|source.category()=="cast" && source.name().ok()==Some(def.name.as_str())).expect("compiled cast source");
        let refuse=|message:String|Err(source.error(format!("cast {}: {message}",def.name)));
        if let Some(pair)=def.sheet.traits.windows(2).find(|pair|pair[0].0==pair[1].0) {return refuse(format!("holds {} twice",pack.traits[pair[0].0.index()].name));}
        if let Err(error)=a2_content::sheet::validate(pack,&def.sheet) {return refuse(error);}
        for (index,(axis,_)) in def.temperament.iter().enumerate() {
            let axis_def=&pack.traits[axis.index()];
            if axis_def.family!=TraitFamily::Temperament {return refuse(format!("{} is not a temperament axis",axis_def.name));}
            if def.temperament[..index].iter().any(|(other,_)|other==axis) {return refuse(format!("stands on {} twice",axis_def.name));}
        }
        for (index,friend) in def.friends.iter().enumerate() {
            let other=&pack.cast[friend.index()];
            if *friend==def.id || def.friends[..index].contains(friend) {return refuse(format!("{} is a friend once, and nobody is their own",other.name));}
            if !other.friends.contains(&def.id) {return refuse(format!("its friend {} does not name it back",other.name));}
        }
        for (index,(target,_)) in def.affinities.iter().enumerate() {
            if *target==def.id||def.affinities[..index].iter().any(|(other,_)|other==target) {return refuse(format!("{} is an affinity once, and nobody is their own",pack.cast[target.index()].name));}
        }
        if def.starts.is_empty() {return refuse("starts says where the first evening finds them and cannot be empty".into());}
    }
    Ok(())
}

// Warnings are author-facing diagnostics; they never become simulation state.
#[allow(clippy::print_stderr)]
fn warning(source:&SourceNode,message:impl std::fmt::Display) {
    eprintln!("{}:{}: warning: {message}",source.path,source.line);
}

pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    for category in ["crime","violence"] {if nodes.iter().filter(|node|node.category()==category).count()>1 {return Err(crate::Error::new(format!("one {category} rule table is required")));}}
    if nodes.iter().any(|node|node.category()=="crime")&&(pack.crime.stolen_sale_share==0||pack.crime.stolen_sale_share>=1000||pack.crime.penance_days==0||pack.crime.accusation_deeds.is_empty()||pack.crime.accusation_threshold==0||[pack.crime.lift_notice,pack.crime.take_notice,pack.crime.bribe_break_odds,pack.crime.evil_chance,pack.crime.selfless_chance,pack.crime.vain_chance,pack.crime.light_fingered_chance].iter().any(|odds|*odds>1000)) {return Err(crate::Error::new("invalid crime rules"));}
    if nodes.iter().any(|node|node.category()=="violence")&&(pack.violence.duel_fame_divisor==0||pack.violence.callous_strain>1000||pack.violence.equal_strength<1000||pack.violence.kill_ceiling>0) {return Err(crate::Error::new("invalid violence rules"));}
    if nodes.iter().filter(|node|node.category()=="renown").count()>1 {return Err(crate::Error::new("one renown rule table is required"));}
    if pack.chance_rules.iter().any(|row|row.lean>if row.kind==DrawKind::FortuneKind {167}else{50}) {return Err(crate::Error::new("chance lean exceeds its ceiling"));}
    if !pack.deeds.is_empty() {
        if pack.renown.karma_limit<=0||pack.renown.board_days==0||pack.renown.board_size==0||pack.renown.board_confidence>1000||pack.renown.brag_confidence>1000||pack.renown.fortune_odds>1000 {return Err(crate::Error::new("invalid renown rules"));}
        if pack.deeds.iter().any(|deed|deed.weight==0||deed.every==0||deed.regard.unsigned_abs()>1000) {return Err(crate::Error::new("deeds require positive weight and bounded regard"));}
        if pack.fortunes.iter().any(|fortune|fortune.weight==0)||[true,false].iter().any(|good|!pack.fortunes.iter().any(|fortune|fortune.good==*good)) {return Err(crate::Error::new("fortunes require positive weights and both directions"));}
    }

    if pack.incidents.iter().any(|incident|incident.weight==0||incident.weight>1000||incident.cap==Some(0)) {return Err(crate::Error::new("incident kinds require a weight in 1..=1000 and a positive cap where they have one"));}
    // A false doer is found out as a false deed is: the kind must name the deed it would add to.
    if pack.incidents.iter().any(|incident|incident.lie_allowed&&incident.deed.is_none()) {return Err(crate::Error::new("an incident kind that may be told of another doer names its deed"));}
    let fail=|message:&str|nodes.first().map_or_else(||Error::new(format!("content: {message}")),|source|source.error(message));
    if nodes.iter().filter(|source|source.category()=="tuning").count()!=1 {return Err(fail("exactly one tuning block is required"));}
    if nodes.iter().filter(|source|source.category()=="release-profile").count()>1 {return Err(fail("at most one release-profile block is allowed"));}
    if nodes.iter().filter(|source|source.category()=="population").count()!=1 {return Err(fail("exactly one population block is required"));}
    for source in nodes {validate_fields(source)?;}
    macro_rules! dense {($($field:ident),*)=>{$(for (index,def) in pack.$field.iter().enumerate(){if def.id.index()!=index{return Err(fail(concat!(stringify!($field)," IDs must form a dense table")));}})*};}
    dense!(locations,edges,monsters,encounter_tables,patterns,bosses,items,vendors,quests,skills,facts,traits,drift,curves,considerations,careers,goals,methods,verbs,rel_rules,memory_kinds,chronicle_kinds,storylets,conditions,habits,scales,weapon_types,backgrounds,cast,incidents,impressions);
    // A condition becomes its `then` when it runs out. A chain may be any length, but it has to stop.
    for condition in pack.conditions.iter().filter(|def|!pack.is_retired(def.id)) {
        let (mut next,mut steps)=(condition.then,0);
        while let Some(id)=next {
            steps+=1;
            if steps>pack.conditions.len() {
                let source=nodes.iter().find(|source|source.category()=="condition" && source.name().ok()==Some(condition.name.as_str())).expect("compiled condition source");
                return Err(source.error(format!("person condition {} leads through `then` into a cycle that never ends",condition.name)));
            }
            next=pack.conditions[id.index()].then;
        }
    }
    for rule in pack.rel_rules.iter().filter(|rule|rule.memory && !pack.is_retired(rule.id)) {
        if !pack.memory_kinds.iter().any(|memory|memory.name==rule.name && !pack.is_retired(memory.id)) {
            let source=nodes.iter().find(|source|source.category()=="rel-rule" && source.name().ok()==Some(rule.name.as_str())).expect("compiled relationship rule source");
            return Err(source.error(format!("missing active memory kind {}",rule.name)));
        }
    }
    // A handle is its owner's alone, so it is no name for anybody generated.
    let generated=|id:NameId|!pack.is_retired(id) && !pack.cast.iter().any(|member|member.handle==id);
    if pack.population.count==0 || (0..pack.names.len()).filter(|index|generated(NameId(u16::try_from(*index).expect("name IDs fit")))).count()<usize::from(pack.population.count) {let source=nodes.iter().find(|source|source.category()=="population").expect("validated population source");return Err(source.error("population and names do not match"));}
    if pack.population.friend_min<2 || pack.population.friend_min>pack.population.friend_max || pack.population.friend_max>6 || pack.population.friend_count>pack.population.count {return Err(fail("invalid friend group distribution"));}
    validate_sheets(nodes,pack)?;
    validate_cast(nodes,pack)?;
    life::validate(nodes,pack)?;
    fighting::validate(nodes,pack)?;
    bands::validate(nodes,pack)?;
    guilds::validate(nodes,pack)?;
    expeditions::validate(nodes,pack)?;
    impressions::validate(nodes,pack)?;
    labyrinth::validate(nodes,pack)?;
    fare::validate(nodes,pack)?;
    for (_,min,mode,max) in pack.population.trait_ranges.iter() {if min>mode || mode>max || *max>1000{return Err(fail("trait ranges require min <= mode <= max <= 1000"));}}
    let tuning=&pack.tuning;
    for (name,value) in [("player-upgrade-skill-divisor",tuning.player_upgrade_skill_divisor),("conflicting-evidence-divisor",tuning.conflicting_evidence_divisor),("misinformation-trust-divisor",tuning.misinformation_trust_divisor)] {
        if value==0 {
            let source=nodes.iter().find(|source|source.category()=="tuning").expect("validated tuning source");
            return Err(source.error(format!("{name} must be positive")));
        }
    }
    let source=nodes.iter().find(|source|source.category()=="tuning").expect("validated tuning source");
    for (name,value) in [("xp-first-level",tuning.xp_first_level),("encounter-xp",tuning.encounter_xp)] {
        if value==0 {return Err(source.error(format!("{name} must be positive")));}
    }
    let explore=pack.verbs.iter().find(|verb|!pack.is_retired(verb.id)&&verb.resolver=="explore").ok_or_else(||source.error("playable pack requires the explore verb"))?;
    for (name,minutes) in [("explore-minutes",tuning.explore_minutes),("dungeon-explore-minutes",tuning.dungeon_explore_minutes)] {
        if minutes==0 || minutes<explore.min_minutes || minutes>explore.max_minutes {
            return Err(source.error(format!("{name} must be positive and within the explore verb bounds")));
        }
    }
    if tuning.xp_growth<=1000 {return Err(source.error("xp-growth must exceed 1000"));}
    if a2_base::fixed::mul_div(i64::from(tuning.xp_first_level),i64::from(tuning.xp_growth),1000)<=i64::from(tuning.xp_first_level) {return Err(source.error("level XP cost must grow each level"));}
    if tuning.rest_full_hp_minutes==0 || tuning.last_attack_envy_divisor==0 || tuning.career_reviews==0 {return Err(fail("tuning divisors and episode limits must be positive"));}
    // Recovery must leave enough fatigue budget for the smallest permitted hunt, or preparation never finishes.
    if tuning.hunt_fatigue>0 && tuning.hunt_fatigue>tuning.emergency_fatigue.min(tuning.fatigue_penalty_at) {
        let source=nodes.iter().find(|source|source.category()=="tuning").expect("validated tuning source");
        return Err(source.error("hunt-fatigue must permit one full hour within emergency-fatigue and fatigue-penalty-at"));
    }
    if tuning.narrow_survival_hp_threshold>1000 || tuning.wealth_loss_threshold>1000 || tuning.knowledge_sales_week_target==0 {
        let source=nodes.iter().find(|source|source.category()=="tuning").expect("validated tuning source");
        return Err(source.error("shock thresholds must be within 0..1000 and weekly knowledge sales target must be positive"));
    }
    if tuning.party_xp.len()!=6 || tuning.xp_danger.len()!=7 || tuning.xp_danger.windows(2).any(|w|w[0].0>=w[1].0) {return Err(fail("invalid progression table"));}
    let start=pack.population.start.index();if start>=pack.locations.len() || !pack.locations[start].safe {return Err(fail("start must be a safe location"));}
    // A way that opens during a run is walked only once it has. A boss whose room can be
    // reached can fall and a floor that can be stood on can be reached, so every place
    // has to be reachable in some order of those.
    let floor_of=|location:LocationId|pack.floors.iter().find(|floor|floor.locations.contains(&location)).map(|floor|floor.number);
    for edge in pack.edges.iter().filter(|def|!pack.is_retired(def.id)) {
        if let Opens::Reached(floor)=edge.opens && (!pack.floors.iter().any(|built|built.number==floor)||!pack.locations[edge.from.index()].safe||!pack.locations[edge.to.index()].safe) {return Err(fail("a gate joins two safe places and opens with a built floor"));}
    }
    if pack.edges.iter().any(|edge|!pack.is_retired(edge.id)&&edge.minutes==0&&(edge.hidden||edge.encounter_rate>0||pack.hub_travel_fee(edge.from,edge.to).is_none_or(|fee|fee==0))) {return Err(fail("edge duration must be positive except for paid, public floor-hub gates without encounters"));}
    // Everywhere that can be come to in some order of falls and arrivals, never passing through `without`.
    let reach=|without:Option<LocationId>|{let mut reachable=vec![false;pack.locations.len()];reachable[pack.population.start.index()]=true;loop {let mut changed=false;for edge in pack.edges.iter().filter(|def|!pack.is_retired(def.id)) {
        if Some(edge.from)==without||Some(edge.to)==without {continue;}
        let open=match edge.opens {Opens::Always=>true,Opens::Fallen(boss)=>reachable[pack.bosses[boss.index()].location.index()],Opens::Reached(floor)=>pack.locations.iter().any(|location|reachable[location.id.index()]&&floor_of(location.id)==Some(floor))};
        if !open {continue;}
        if reachable[edge.from.index()]&&!reachable[edge.to.index()]{reachable[edge.to.index()]=true;changed=true;}
        if reachable[edge.to.index()]&&!reachable[edge.from.index()]{reachable[edge.from.index()]=true;changed=true;}}
        if !changed{break reachable;}}};
    let reachable=reach(None);
    let disconnected=pack.locations.iter().filter(|location|!pack.is_retired(location.id)&&!reachable[location.id.index()]).map(|location|location.name.as_str()).collect::<Vec<_>>();
    if !disconnected.is_empty() {return Err(fail(&format!("location graph is disconnected from the start: {}",disconnected.join(", "))));}
    for location in pack.locations.iter().filter(|def|!pack.is_retired(def.id)) {
        if location.level_min>location.level_max{return Err(fail("invalid location level band"));}
        if matches!(location.kind,LocationKind::Field|LocationKind::Labyrinth) {
            let quiet=location.encounter_table.is_none()&&location.encounters_per_hour==0&&location.spawn_pool==0&&location.respawn_per_hour==0;
            let active=location.encounter_table.is_some()&&location.encounters_per_hour>0&&location.spawn_pool>0;
            if !quiet&&!active {return Err(fail("dangerous locations need encounters and a finite spawn pool, or no spawn settings at all"));}
        }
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
    for boss in pack.bosses.iter().filter(|def|!pack.is_retired(def.id)) {if boss.raid_min_size==0||boss.raid_min_level==0 {return Err(fail("a boss asks at least one person of at least the first level"));}}
    // Removing the preceding tier must disconnect every deeper labyrinth tier. Tiers follow
    // one another as they are written, but for the levels of a declared labyrinth, which
    // follow one another as it lists them wherever each is written.
    let mut labyrinth:Vec<_>=pack.locations.iter().filter(|location|location.kind==LocationKind::Labyrinth && !pack.is_retired(location.id)).collect();
    for kind in &pack.chronicle_kinds {
        for line in &kind.consequences {if let ChronicleConsequence::Deed {kind:deed,..}=line {
            if pack.deeds[deed.index()].unit==DeedUnit::Value&&!kind.schema.fields.iter().any(|field|field.slot==ChronicleFieldSlot::Value&&field.value_type==ChronicleValueType::Number) {return Err(fail("a value-counted deed requires a numeric chronicle value"));}
        }}
    }
    for def in &pack.labyrinths {
        let slots:Vec<usize>=labyrinth.iter().enumerate().filter(|(_,location)|def.levels.iter().any(|level|level.location==location.id)).map(|(at,_)|at).collect();
        for (slot,level) in slots.into_iter().zip(&def.levels) {labyrinth[slot]=&pack.locations[level.location.index()];}
    }
    for pair in labyrinth.windows(2) {
        // Each floor's labyrinth is its own climb.
        if floor_of(pair[0].id)!=floor_of(pair[1].id) {continue;}
        if reach(Some(pair[0].id))[pair[1].id.index()] {return Err(fail(&format!("labyrinth tier {:?} is reachable without its preceding tier {:?}",pack.locations[pair[1].id.index()].name,pack.locations[pair[0].id.index()].name)));}
    }
    for table in pack.encounter_tables.iter().filter(|def|!pack.is_retired(def.id)) {if table.groups.is_empty() || table.groups.iter().any(|group|group.weight==0 || group.count==0 || group.count>4){return Err(fail("encounter groups require positive weights and 1..4 monsters"));}}
    for item in pack.items.iter().filter(|def|!pack.is_retired(def.id)) {match item.kind {
        ItemKind::Weapon if item.attack==0 || item.durability==0 || item.max_plus==0=>return Err(fail("weapons require positive attack, durability and max-plus")),
        ItemKind::Armor if item.defense==0=>return Err(fail("armor requires positive defense")),
        _=>{}
    }}
    for monster in pack.monsters.iter().filter(|def|!pack.is_retired(def.id)) {if monster.level==0 || monster.col_min>monster.col_max {return Err(fail("invalid monster level or currency range"));}}
    for boss in pack.bosses.iter().filter(|def|!pack.is_retired(def.id)) {
        // The boss whose fall completes a floor has a room of its own. One that bars a way is met in the country or on a level, among whatever wanders there.
        let room=&pack.locations[boss.location.index()];
        let stands=if pack.bars(boss.id).is_some() {!room.safe} else {room.kind==LocationKind::Boss};
        if boss.phases.is_empty() || !reachable[boss.location.index()] || !stands {return Err(fail("boss needs phases and a reachable boss room, or if it bars a way a reachable place that is not safe"));}
        if boss.phases.windows(2).any(|w|w[0].below_hp<=w[1].below_hp) || boss.phases.iter().any(|phase|phase.hp==0){return Err(fail("boss phases require descending thresholds and positive bodies"));}}
    for goal in pack.goals.iter().filter(|def|!pack.is_retired(def.id)) {if goal.methods.is_empty(){return Err(fail("every goal needs at least one method"));}
        if goal.abandon_if.len()>256 || goal.abandon_if.iter().map(|condition|&condition.condition).collect::<BTreeSet<_>>().len()!=goal.abandon_if.len(){return Err(fail("goal abandonment conditions must be distinct and fit their index"));}for method in &goal.methods{if pack.methods[method.index()].goal!=goal.id{return Err(fail("goal method references a different goal"));}}}
    for method in pack.methods.iter().filter(|def|!pack.is_retired(def.id)) {
        let source=nodes.iter().find(|source|source.category()=="method" && source.name().ok()==Some(method.name.as_str())).expect("compiled method source");
        if method.steps.is_empty(){return Err(source.error("methods need steps"));}
        let limit=content_registry::MAX_INTENTION_STEPS;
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
    for verb in pack.verbs.iter().filter(|def|!pack.is_retired(def.id)) {if verb.describe.is_empty() || verb.resolver.is_empty() || verb.min_minutes>verb.max_minutes || (verb.kind==VerbKind::Action && verb.min_minutes==0&&verb.resolver!="travel") {return Err(fail("verb description, resolver or duration is invalid"));}}
    for fact in pack.facts.iter().filter(|def|!pack.is_retired(def.id)) {if fact.floor>1000 || fact.cap==0 || fact.cap>256{return Err(fail("fact floors require 0..1000 and caps require 1..256"));}
        if fact.args.iter().any(|argument|!matches!(argument,FactType::Location|FactType::Item|FactType::Boss|FactType::Player|FactType::Skill|FactType::Quest|FactType::Phase|FactType::Aspect|FactType::Monster|FactType::Water|FactType::Stock|FactType::Chest|FactType::Dwelling|FactType::Trap|FactType::Room|FactType::Deed|FactType::Moment|FactType::Group)){return Err(fail("fact arguments must be typed entity or schema keys"));}
        if fact.args.len()>2 {return Err(fail("facts accept at most two arguments"));}}
    let policy_curve=|name:&str|pack.curves.iter().find(|curve|curve.name==name).ok_or_else(||fail("trait policy curve is missing"));
    let potion=policy_curve("policy-potion-by-boldness")?;let retreat=policy_curve("policy-retreat-by-boldness")?;
    let talk=policy_curve("policy-talk-by-sociability")?;let share=policy_curve("policy-share-by-greed")?;
    let risk=policy_curve("risk-levels-by-boldness")?;
    for value in 0..=1000 {let p=potion.curve.eval(value);let r=retreat.curve.eval(value);if !(0..=1000).contains(&p) || !(0..=1000).contains(&r) || p<r || !(0..=4).contains(&talk.curve.eval(value)) || !(0..=2).contains(&share.curve.eval(value)) || !(0..=2).contains(&risk.curve.eval(value)){return Err(fail("trait policy curves violate potion, retreat, talk, share or risk bounds"));}}
    // A curve that is missing is laid to the tuning that asks for it, whatever other curves the tree holds.
    for name in ["gossip-worth-by-price","gossip-stake-by-relevance"].into_iter().filter(|_|tuning.gossip_facts>0) {
        let source=nodes.iter().find(|source|source.category()=="curve" && source.name().ok()==Some(name))
            .or_else(||nodes.iter().find(|source|source.category()=="tuning")).expect("gossip is switched on by a tuning declaration");
        if !pack.curves.iter().any(|curve|curve.name==name && !pack.is_retired(curve.id)){return Err(source.error(format!("missing active gossip curve {name}")));}
        let points=children(&source.node).iter().filter(|point|point.name()=="point").map(|point|(integer(point,0).expect("validated curve input"),integer(point,1).expect("validated curve output"))).collect::<Vec<_>>();
        if points.first()!=Some(&(0,0)) || points.iter().any(|(input,bonus)|*input<0 || *bonus<0) || points.windows(2).any(|pair|pair[0].1>pair[1].1) {
            return Err(source.error("gossip bonuses must start at zero and remain nonnegative and nondecreasing"));
        }
        if name=="gossip-stake-by-relevance" && points.iter().any(|(input,_)|*input>1000){return Err(source.error("gossip relevance inputs must remain within 0..1000"));}
    }
    for storylet in pack.storylets.iter().filter(|def|!pack.is_retired(def.id)) {
        if storylet.roles.len()>3{return Err(fail("storylet casts are bounded to four roles including their anchor"));}
        if storylet.offer.is_none() || storylet.verb.is_none(){return Err(fail("offer storylets require an offer and its verb"));}
        if storylet.requires.iter().chain(storylet.roles.iter().flat_map(|role|role.requires.iter())).any(|predicate|!content_registry::view_predicate(predicate)){return Err(fail("offer storylet uses a predicate that does not read the actor's view"));}
        if storylet.roles.iter().any(|role|!content_registry::view_selector(&role.selector)){return Err(fail("offer role is not reachable through the actor's indexed view"));}
    }
    Ok(())
}

fn validate_fields(source:&SourceNode)->Result<()> {
    // These were held to their shapes when they were read.
    if life::owns(source.category()) || fighting::owns(source.category()) || labyrinth::owns(source.category()) || guilds::owns(source.category()) || bands::owns(source.category()) || expeditions::owns(source.category()) || impressions::owns(source.category()) || source.category()=="fare" {return Ok(());}
    let allowed:&[&str]=match source.category() {
        "release-profile"=>&["interactive-scene"],
        "tuning"=>&["hp-base","hp-per-level","xp-first-level","xp-growth","encounter-xp","discovery-xp","fled-xp-share","xp-danger","party-xp","hunt-fatigue","explore-fatigue","travel-fatigue","fatigue-penalty-at","rest-fatigue-per-hour","rest-full-hp-minutes","explore-minutes","dungeon-explore-minutes","repair-minutes","write-guide-minutes","copy-guide-minutes","max-episode-minutes","npc-success-multiplier","npc-upgrade-fee","npc-repair-fee","prosthetic-fee","player-repair-fee","combat-skill-gain","searching-skill-gain","smithing-skill-gain","boss-reset-minutes","career-margin","method-margin","trait-drift-limit","confidence-tell","belief-limit","relationship-limit","gossip-facts","default-retreat-below","default-potion-below","stall-days-first","stall-days","final-boss-ends-run","gate-fee","career-reviews","assumption-confidence","emergency-hp","emergency-fatigue","offer-threshold","proposal-threshold","obligation-base","obligation-loyalty-weight","obligation-relationship-weight","offer-trait-threshold","raid-grace-minutes","raid-notice-minutes","hop-decay","relationship-familiarity-decay","relationship-trust-decay","relationship-affinity-decay","last-attack-envy-divisor","significance-rarity-bonus","significance-participant-weight","significance-reversal-bonus","narrow-survival-hp-threshold","wealth-loss-threshold","trait-drift-significance","knowledge-sales-week-target","player-upgrade-success-base","player-upgrade-skill-divisor","smithing-success-gain-multiplier","conflicting-evidence-divisor","misinformation-trust-divisor","encounter-group-danger-after","encounter-group-danger-cap","belief-capacity-step","haggle-step","persuasion-weight","weapon-type-margin","withhold-muster-briefing","withhold-combat-support","withhold-reply-deeds","withhold-reply-reliability","withhold-gossip","withhold-roster","incident-limit","gossip-incidents","impression-limit","presumed-limit","answer-prior","approach-floor","expect-weight","pooled-muster-briefing","settle-full-every"],
        "population"=>&["given-names","family-names","more-given-names","more-family-names","count","start","start-minute","wallet","weapon","kit","combat-skill","friend-count","friend-min","friend-max","trait","gender","sheet-budget","refund-cap","flaw-chance","flaw-level-two","background","weapon-type","buy","cast","cast-extended-from"],
        "location"=>&["kind","safe","level-min","level-max","hidden","difficulty","inn-price","encounter-table","encounters-per-hour","spawn-pool","respawn-per-hour","tavern-session","monument"],
        "edge"=>&["from","to","minutes","hidden","encounter-rate","difficulty","barred-by"],
        "monster"=>&["level","col-min","col-max","drop"],
        "encounter-table"=>&["group"],"pattern"|"skill"|"memory"|"name"=>&[],
        "trait"=>&["family","title","describe","low","levels","weight","modifier","opposite","about-weapon","about-skill","node","feared","fears-creature","fears-place","earned-by"],
        "weapon-type"=>&["title"],
        "background"=>&["title","ages","cost","grant","comfort-food","first-line"],
        "cast"=>&["handle","real-name","tier","gender","age","background","budget","comfort-food","weapon-type","temperament","trait","friend","combat-multiplier","affinity","starts","starts-with"],
        "boss"=>&["location","sentinel","reward","recommended-power","xp","col","phase","field","raid-min-level","raid-min-size"],
        "item"=>&["kind","rarity","attack","defense","per-plus","max-plus","durability","heal","buy-price","sell-price","weapon-type","armor-slot"],
        "vendor"=>&["location","smith","stock"],"shelf"=>&["stock"],"pages"=>&["teaches"],"briefing"=>&["teach"],
        "quest"=>&["location","needs","quantity","reward","teach"],
        "fact"=>&["args","value","truth","secrecy","news","decay-per-day","price","lie-allowed","track","floor","cap"],
        "drift"=>&["trait"],"curve"=>&["point"],"consideration"=>&["says","input","argument","curve","weight"],
        "career"=>&["slot","goal","consider","settled"],"goal"=>&["complete","abandon-after-failures","abandon-if","methods"],
        "method"=>&["says","for","min-minutes","consider","step"],
        "verb"=>&["kind","resolver","describe","min-minutes","max-minutes","fatigue-per-hour","learns","chronicle"],
        "rel-rule"=>&["trust","affinity","respect","familiarity","memory"],
        "chance-draw"=>&["stream","good","lean"],
        "fortune-kind"=>&["describe","good","weight","col","strain","luck"],
        "deed"=>&["describe","witness","unit","every","weight","regard","news","decay-per-day"],
        "incident"=>&["deed","weight","cap","lie-allowed"],
        "crime"=>&["theft-strain","bribe-strain","lie-strain","stolen-sale-share","accusation-deeds","theft-col","lift-notice","take-notice","accusation-threshold","accusation-base","accusation-name-weight","penance-days","bribe-break-odds","bribe-price","robbery-fear","restitution","evil-chance","selfless-chance","vain-chance","light-fingered-chance","theft-weight-resentment","theft-weight-purse","theft-weight-unnoticed","theft-weight-alone","theft-purse-per-level","theft-purse-kit-share","theft-purse-scale","theft-level-edge","theft-take-share","theft-need-share","theft-need-col","theft-take-cap"],
        "violence"=>&["passing-strain","harm-strain","kill-strain","duel-kill-strain","righteous-kill-strain","evil-kill-ease","kill-ceiling","unseen-kill-karma","righteousness-karma","vengeance-days","equal-strength","callous-strain","duel-kill-karma","duel-fame-divisor"],
        "renown"=>&["karma-limit","karma-settle","board-days","board-size","board-confidence","brag-confidence","proposal-weight","cost-threshold","envy","failure-strain","refusal-deed","fortune-odds"],
        "commitment"=>&["grace-minutes"],"chronicle"=>&["significance","magnitude-curve","actor","actors","item","commitment","fact","value","second","caused","decided-by","strain","deed","karma","luck","ease","incident"],
        "condition"=>&["title","slot","describe","lasts-minutes","graded","modifier","in-a-fight","then"],
        "habit"=>&["title","describe","gain-per-use","fade-per-day","tolerance-at","dependence-at","without","dry-days-to-clear"],
        "scale"=>&["quantity","describe","below","better","rung"],
        "storylet"=>&["kind","role","require","consider","verb","offer","window-minutes","quantity","price-multiplier","weight","cooldown-minutes","present","base-price"],
        "scene"=>&["location","revision","width","height","spawn","anchor","exit","tiles"],
        _=>&[]
    };
    let repeated=&["weapon","monster","pattern","tier","finisher","xp-danger","trait","tavern-session","drop","group","phase","needs","stock","point","goal","consider","step","role","require","abandon-if","teach","modifier","rung","background","buy","grant","comfort-food","temperament","friend","starts-with","kit","teaches","actor","strain","ease","deed","karma","luck","incident","spawn","anchor","exit","tiles"];
    // A population gives each weapon type its own share; an item is of one type.
    let shares=source.category()=="population";
    for entry in source.node.entries() {if let Some(property)=entry.name() && (property!="retired" || entry.value().as_bool().is_none() || !CATEGORIES.contains(&source.category())) {return Err(source.error("entities only accept a boolean retired property"));}}
    let positional_count=source.node.entries().iter().filter(|entry|entry.name().is_none()).count();
    let expected=if matches!(source.category(),"tuning"|"population"|"release-profile") {0} else {1};
    if positional_count!=expected {return Err(source.error(format!("{} requires {expected} positional arguments",source.category())));}
    let mut seen=BTreeSet::new();
    for child in children(&source.node) {
        let name=child.name();
        if !allowed.contains(&name){return Err(source.error(format!("unknown field {name}")));}
        if !repeated.contains(&name) && !(shares && matches!(name,"weapon-type"|"gender")) && !(source.category()=="cast"&&name=="affinity") && !seen.insert(name){return Err(source.error(format!("duplicate field {name}")));}
        let positional_count=child.entries().iter().filter(|entry|entry.name().is_none()).count();
        let required=match name {
            "accusation-deeds"|"args"|"learns"|"chronicle"|"methods"|"party-xp"|"given-names"|"family-names"|"more-given-names"|"more-family-names"|"tier"|"finisher"|"low"|"levels"|"fears-creature"|"fears-place"|"tiles"=>None,
            "strain"|"luck" if source.category()=="fortune-kind"=>Some(1),
            "deed" if source.category()=="incident"=>Some(1),
            "strain"|"deed"|"karma"|"luck"|"ease"|"point"|"xp-danger"|"tavern-session"|"rung"|"ages"|"kit"=>Some(2),
            "modifier"=>Some(0),
            "settled" if source.category()=="career"=>Some(0),
            "caused"=>Some(0),
            "affinity" if source.category()=="cast"=>Some(2),
            "trait" if source.category()=="population"=>Some(4),
            "trait"=>Some(2),
            _=>Some(1),
        };
        if let Some(required)=required && positional_count!=required {return Err(source.error(format!("{name} requires {required} positional argument(s)")));}
        let bool_fields=&["safe","hidden","monument","smith","lie-allowed","track","memory","graded","cast"];
        let string_fields=&["kind","rarity","encounter-table","from","to","location","sentinel","reward","truth","value","input","argument","curve","slot","for","complete","resolver","describe","template","magnitude-curve","text","many","anchor","offer","present","verb","start","weapon","combat-skill","title","in-a-fight","then","without","below","family","opposite","about-weapon","about-skill","node","feared","first-line","weapon-type","background","buy","grant","comfort-food","handle","real-name","tier","gender","temperament","friend","starts","starts-with","earned-by","actor","actors","item","commitment","fact","second","decided-by","stream","good","refusal-deed","witness","unit"];
        if source.category()=="fortune-kind"&&name=="good" {if child.arg(0).and_then(|value|value.as_bool()).is_none(){return Err(source.error("fortune good requires a boolean"));}continue;}
        if bool_fields.contains(&name) && (child.entries().len()!=1 || child.arg(0).and_then(|value|value.as_bool()).is_none()) {return Err(source.error(format!("{name} requires one boolean")));}
        // A scale's quantity is what it measures, in words; elsewhere a quantity is a count.
        if (string_fields.contains(&name) || (name=="quantity" && source.category()=="scale")) && (child.entries().iter().filter(|entry|entry.name().is_none()).count()!=1 || string(child,0).is_none()) {return Err(source.error(format!("{name} requires one string")));}
        if name=="step" && child.prop("kind").is_some_and(|value|value.as_string()!=Some("subgoal")) {return Err(source.error("step kind must be subgoal when present"));}
        let properties:&[&str]=match name {"settled"=>&["xp","col","skill","at-the-front"],"group"=>&["count","weight"],"drop"=>&["chance","quantity"],"phase"=>&["below-hp","pattern","hp"],"stock"=>&["price"],"goal"=>&["weight"],"consider"=>&["gate"],"step"=>&["selector","argument","kind","until"],"role"=>&["from"],"abandon-if"=>&["days"],"modifier"=>&["stat","kind","amount","per-level"],"rung"=>&["rank"],"background"|"buy"=>&["share"],"weapon-type" if shares=>&["share","weapon"],"gender" if shares=>&["share"],"grant"=>&["level"],"temperament"=>&["end","level"],"actor"|"item"|"commitment"|"fact"=>&["optional"],"actors"=>&["optional","max"],"strain"=>&["amount","when"],"ease"=>&["cause"],"incident"=>&["doer","target"],"value"=>&["type"],"second"=>&["type","optional"],_=>&[]};
        for entry in child.entries() {if let Some(property)=entry.name(){
            let property_name=property;
            let correct=if matches!(property_name,"gate"|"per-level"|"optional"|"at-the-front") {entry.value().as_bool().is_some()}else if matches!(property_name,"selector"|"argument"|"kind"|"from"|"pattern"|"until"|"intro"|"stat"|"rank"|"weapon"|"end"|"type"|"when"|"cause"|"doer"|"target") || (name=="strain"&&property_name=="amount") {entry.value().as_string().is_some()}else{entry.value().as_integer().is_some()};
            if !correct{return Err(source.error(format!("invalid property type {property_name}")));}
            if !properties.contains(&property){return Err(source.error(format!("unknown property {} on {name}",property)));}}}
        if name=="teach" {continue;}
        if name=="role" {for predicate in children(child){if predicate.name()!="require" || predicate.entries().len()!=1 || string(predicate,0).is_none() || predicate.children().is_some(){return Err(source.error("role only accepts one-string require children"));}}}else if child.children().is_some() && !matches!(name,"spawn"|"anchor"|"exit"|"tiles") {return Err(source.error(format!("unexpected nested block in {name}")));}
    }
    Ok(())
}

use a2_base::ids::{EventId, PlayerId};
use a2_base::SimTime;
use a2_content::Content;
use a2_sim::state::ChronicleEvent;
use a2_sim::World;

#[derive(Default)]
pub struct ChronicleFilter<'a> {
    pub kind: Option<&'a str>,
    pub actor: Option<PlayerId>,
    pub from: Option<SimTime>,
    pub to: Option<SimTime>,
}

pub fn query<'a>(world: &'a World, content: &Content, filter: &ChronicleFilter<'_>) -> Vec<&'a ChronicleEvent> {
    world.chronicle.iter().filter(|event| {
        filter.kind.is_none_or(|kind| content.chronicle_kinds[event.kind.index()].name == kind)
            && filter.actor.is_none_or(|actor| event.actors.contains(&actor))
            && filter.from.is_none_or(|from| event.time >= from)
            && filter.to.is_none_or(|to| event.time <= to)
    }).collect()
}

pub fn player_name<'a>(world: &World, content: &'a Content, player: PlayerId) -> &'a str {
    &content.names[world.players[player.index()].name.index()]
}

/// One line for an event: its day, its id, what happened and the kind it was recorded as.
pub fn render(world: &World, content: &Content, event: &ChronicleEvent) -> String {
    format!("d{} #{:<6} {} [{}]", event.time.day(), event.id.0, sentence(world, content, event, &event.reasons), content.chronicle_kinds[event.kind.index()].name)
}

/// A kind's template as it is told when there are no reasons to give: a plain sentence,
/// with the colon or the brackets that would have introduced them gone with them.
pub fn without_reasons(template: &str) -> String { template.replace(" ({reasons})", "").replace(": {reasons}", "") }

/// What happened, as the event's kind tells it, giving `reasons` for it. A reader who may
/// not know everyone's reasons is told the event with the ones they do know.
pub fn sentence(world: &World, content: &Content, event: &ChronicleEvent, reasons: &[a2_protocol::Reason]) -> String {
    let definition = &content.chronicle_kinds[event.kind.index()];
    let actors: Vec<&str> = event.actors.iter().map(|id| player_name(world, content, *id)).collect();
    let mut text = definition.template.clone();
    let location = &content.locations[event.location.index()].name;
    for (token, value) in [("{actor}", actors.first().copied().unwrap_or("system")),
        ("{other}", actors.get(1).copied().unwrap_or("system")), ("{location}", location), ("{loc}", location)] {
        text = text.replace(token, value);
    }
    for index in 0..3 {
        text = text.replace(&format!("{{p{index}}}"), actors.get(index).copied().unwrap_or("system"));
    }
    let mut actor_index=0;
    for role in &definition.schema.roles {
        let value=match &role.value_type {
            a2_content::ChronicleValueType::Group {..}=>{
                let names=actors[actor_index..].to_vec();
                actor_index=actors.len();
                join_actor_names(&names)
            }
            _=>{
                let name=actors.get(actor_index).copied().unwrap_or("system");
                actor_index=actor_index.saturating_add(1);
                name.to_owned()
            }
        };
        text=text.replace(&format!("{{{}}}",role.name),&value);
    }
    if reasons.is_empty() { text = without_reasons(&text); }
    text = text.replace("{reasons}", &reasons.iter().map(|reason| reason_text(world, reason)).collect::<Vec<_>>().join(", "));
    for field in &definition.schema.fields {
        let value=match field.slot {
            a2_content::ChronicleFieldSlot::Item=>event.item.map(|item|domain_words(world,content,"item",i32::try_from(item.0).expect("item id fits chronicle field")).unwrap_or_else(||item.0.to_string())),
            a2_content::ChronicleFieldSlot::ItemKind=>event.item.map(|item|domain_words(world,content,"item-kind",i32::from(world.items[item.index()].kind.0)).unwrap_or_else(||world.items[item.index()].kind.0.to_string())),
            a2_content::ChronicleFieldSlot::Commitment=>event.commitment.map(|id|format!("commitment {}",id.0)),
            a2_content::ChronicleFieldSlot::Fact=>event.fact.map(|fact|fact_words(world,content,fact)),
            a2_content::ChronicleFieldSlot::Value=>Some(field_words(world,content,&field.value_type,event.value)),
            a2_content::ChronicleFieldSlot::Second=>event.second.map(|raw|field_words(world,content,&field.value_type,raw)),
        };
        if let Some(value)=value {text=text.replace(&format!("{{{}}}",field.name),&value);}
    }
    if text.contains("{injury}") { text = text.replace("{injury}", &crate::fights::injury_text(world, event.value)); }
    // A catch names its fish and a found water its water, each by the event's value.
    if text.contains("{fish}") { text = text.replace("{fish}", &usize::try_from(event.value).ok().and_then(|kind| content.items.get(kind)).expect("a catch names an item of the pack").name); }
    if text.contains("{water}") { text = text.replace("{water}", &usize::try_from(event.value).ok().and_then(|water| content.waters.get(water)).expect("a found water is one of the pack").name); }
    // A trap is told by what kind it is, and a hidden room by its name.
    if text.contains("{trap}") { text = text.replace("{trap}", &crate::expeditions::trap_words(content, event.value)); }
    if text.contains("{room}") { text = text.replace("{room}", &crate::expeditions::room_words(content, event.value)); }
    if text.contains("{dwelling}") { text = text.replace("{dwelling}", &content.dwellings[usize::try_from(event.value).expect("a home's chronicle value is its dwelling")].name); }
    a2_sim::life::leisure_words(content, &mut text, event.value);
    a2_sim::life::lots::lot_words(world, event, &mut text);
    text = text.replace("{value}", &event.value.to_string());
    if let Some(item) = event.item { text = text.replace("{item}", &content.items[world.items[item.index()].kind.index()].name); }
    if text.contains("{recipe}") { text = text.replace("{recipe}", &content.recipe_word(event.value)); }
    for (token, scale) in [("{gear-grade}", a2_content::runtime::ScaleName::GearGrade), ("{fare-grade}", a2_content::runtime::ScaleName::FareGrade)] {
        if text.contains(token) { text = text.replace(token, content.grade_word(scale, event.value)); }
    }
    if text.contains("{goal}") {
        let goal=content.goals.get(usize::try_from(event.value).expect("goal chronicle value is nonnegative")).expect("goal chronicle references an authored goal");
        text=text.replace("{goal}",&goal.name);
    }
    world.making_words(event, text)
}

fn field_words(world:&World,content:&Content,kind:&a2_content::ChronicleValueType,raw:i32)->String {
    match kind {
        a2_content::ChronicleValueType::Number=>raw.to_string(),
        a2_content::ChronicleValueType::Id(domain)=>domain_words(world,content,domain,raw).unwrap_or_else(||raw.to_string()),
        a2_content::ChronicleValueType::Fact=>raw.to_string(),
        a2_content::ChronicleValueType::Group {..}=>raw.to_string(),
    }
}

/// Names a typed payload from the event's pack, including the shared fight and death domains.
fn domain_words(world:&World,content:&Content,domain:&str,raw:i32)->Option<String> {
    let index=usize::try_from(raw).ok()?;
    let name=match domain {
        "location"=>content.locations.get(index)?.name.clone(),
        "person"=>player_name(world,content,PlayerId(u32::try_from(index).ok()?)).to_owned(),
        "item"=>content.items.get(world.items.get(index)?.kind.index())?.name.clone(),
        "item-kind"=>content.items.get(index)?.name.clone(),
        "fact"|"fact-kind"=>content.facts.get(index)?.name.clone(),
        "monster"=>content.monsters.get(index)?.name.clone(),
        "boss"=>content.bosses.get(index)?.name.clone(),
        "combatant"=>if index<content.monsters.len(){content.monsters.get(index)?.name.clone()}else{content.bosses.get(index-content.monsters.len())?.name.clone()},
        "death-cause"=>{
            let combatants=content.monsters.len().checked_add(content.bosses.len())?;
            if index<content.monsters.len(){content.monsters[index].name.clone()}
            else if index<combatants {content.bosses[index-content.monsters.len()].name.clone()}
            else {match index.checked_sub(combatants)? {0=>"a trap".into(),1=>"bleeding out".into(),2=>"an infection".into(),3=>"an unknown cause".into(),_=>return None}}
        },
        "career"=>content.careers.get(index)?.name.clone(),
        "goal"=>content.goals.get(index)?.name.clone(),
        "condition"=>content.conditions.get(index)?.title.clone(),
        "pastime"=>content.pastimes.get(index)?.name.clone(),
        "trait"=>content.traits.get(index)?.title.clone(),
        "role"=>content.rel_rules.get(index)?.name.clone(),
        "quest"=>content.quests.get(index)?.name.clone(),
        "skill"=>content.skills.get(index)?.name.clone(),
        "water"=>content.waters.get(index)?.name.clone(),
        "chest"=>content.chests.get(index)?.name.clone(),
        "dwelling"=>content.dwellings.get(index)?.name.clone(),
        "trap"=>content.traps.get(index)?.name.clone(),
        "hidden-room"=>content.hidden_rooms.get(index)?.name.clone(),
        "pattern"=>content.patterns.get(index)?.name.clone(),
        "method"=>content.methods.get(index)?.name.clone(),
        "recipe"=>content.recipes.get(index)?.name.clone(),
        "habit"=>content.habits.get(index)?.title.clone(),
        "feast"=>content.feast_days.get(index)?.title.clone(),
        "expedition"=>return Some(format!("expedition {raw}")),
        "commitment"=>return Some(format!("commitment {raw}")),
        "storylet"=>content.storylets.get(index)?.name.clone(),
        _=>return None,
    };
    Some(name)
}

fn fact_words(world:&World,content:&Content,fact:a2_sim::state::FactKey)->String {
    let Some(definition)=content.facts.get(fact.kind.index()) else {return format!("fact {}",fact.kind.0);};
    let mut words=Vec::with_capacity(definition.args.len());
    for (position,kind) in definition.args.iter().enumerate() {
        let raw=if position==0 {fact.a} else {fact.b};
        let domain=match kind {
            a2_content::FactType::Location=>Some("location"),a2_content::FactType::Item=>Some("item-kind"),a2_content::FactType::Boss=>Some("boss"),a2_content::FactType::Player=>Some("person"),
            a2_content::FactType::Skill=>Some("skill"),a2_content::FactType::Quest=>Some("quest"),a2_content::FactType::Pattern=>Some("pattern"),a2_content::FactType::Monster=>Some("monster"),
            a2_content::FactType::Water=>Some("water"),a2_content::FactType::Chest=>Some("chest"),a2_content::FactType::Dwelling=>Some("dwelling"),a2_content::FactType::Trap=>Some("trap"),a2_content::FactType::Room=>Some("hidden-room"),a2_content::FactType::Occupation=>Some("career"),
            a2_content::FactType::Bool=>{words.push(if raw==0{"false".into()}else{"true".into()});continue;},
            _=>{words.push(raw.to_string());continue;},
        };
        words.push(domain_words(world,content,domain.expect("fact domain"),i32::try_from(raw).unwrap_or(i32::MAX)).unwrap_or_else(||raw.to_string()));
    }
    if words.is_empty(){definition.name.clone()}else{format!("{}({})",definition.name,words.join(", "))}
}

/// A group role names the whole set, so render it independently of actor slot indices.
fn join_actor_names(names:&[&str])->String {
    match names {
        []=>"nobody".into(),
        [only]=>(*only).into(),
        [first,last]=>format!("{first} and {last}"),
        many=>format!("{}, and {}",many[..many.len()-1].join(", "),many[many.len()-1]),
    }
}

/// A reason by what it was. How much it weighed is arithmetic, which a decision trace
/// keeps and a told event leaves out.
pub fn reason_text(world: &World, reason: &a2_protocol::Reason) -> String {
    use a2_protocol::ReasonRef;
    match &reason.reference {
        ReasonRef::Consideration { name, .. } => name.clone(),
        ReasonRef::Belief(fact) => format!("belief {}({},{})",world.content.facts[fact.kind.index()].name,fact.a,fact.b),
        ReasonRef::Memory { about, .. } => format!("memory of {}",world.player_name(*about)),
        ReasonRef::Commitment(id) => format!("commitment {}",id.0),
        ReasonRef::Event(id) => format!("event {}",id.0),
        ReasonRef::Trait(kind) => world.content.traits[kind.index()].name.clone(),
        ReasonRef::Appeal(by) => format!("how {} put it",world.player_name(*by)),
        ReasonRef::Condition(kind) => format!("being {}",world.content.conditions[kind.index()].title.to_lowercase()),
    }
}

/// Rank events using authored base and signed magnitude curves, first-kind rarity,
/// current inbound familiarity of distinct actors, and explicit negative memories.
/// Scores follow chronicle order and are computed in one pass over relations and events.
pub fn significance_scores(world:&World,content:&Content)->Vec<i64> {
    use a2_protocol::ReasonRef;
    let mut known_by=vec![0u32;world.players.len()];
    for player in &world.players {for edge in &player.relations {if edge.familiarity.get()>0{known_by[edge.to.index()]+=1;}}}
    let mut first_kind=vec![true;content.chronicle_kinds.len()];let mut seen_actors=vec![false;world.players.len()];
    world.chronicle.iter().map(|event| {
        let kind=&content.chronicle_kinds[event.kind.index()];
        let mut score=i64::from(kind.significance);
        if let Some(curve)=kind.magnitude_curve{score+=i64::from(content.curves[curve.index()].curve.eval(event.value));}
        if first_kind[event.kind.index()]{score+=i64::from(content.tuning.significance_rarity_bonus);first_kind[event.kind.index()]=false;}
        for actor in &event.actors {if !seen_actors[actor.index()]{score+=i64::from(known_by[actor.index()])*i64::from(content.tuning.significance_participant_weight);seen_actors[actor.index()]=true;}}
        for actor in &event.actors {seen_actors[actor.index()]=false;}
        if event.reasons.iter().any(|reason|reason.weight<0&&matches!(reason.reference,ReasonRef::Memory{..})){score+=i64::from(content.tuning.significance_reversal_bonus);}
        score
    }).collect()
}

pub fn biography(world:&World,content:&Content,player:PlayerId,why:bool)->Vec<String> {
    biography_with_scores(world,content,player,why,&significance_scores(world,content))
}

pub fn biography_with_scores(world: &World, content: &Content, player: PlayerId, why: bool, scores:&[i64]) -> Vec<String> {
    crate::biography::BiographyIndex::new(world,content,scores).lines(player).iter().map(|line|line.render(why)).collect()
}

/// References preserve causal evidence; a repeated reference is visited once.
pub fn causal_chain(world: &World, event: EventId) -> Vec<&ChronicleEvent> {
    let mut pending = vec![event];
    let mut visited = std::collections::BTreeSet::new();
    let mut events = Vec::new();
    while let Some(id) = pending.pop() {
        if !visited.insert(id) { continue; }
        let Some(event) = world.chronicle.iter().find(|event| event.id == id) else { continue; };
        events.push(event);
        pending.extend(direct_cause_ids(world,event));
    }
    events.sort_by_key(|event|(event.time,event.id));
    events
}

/// Direct causes use only earlier event references captured on the event.
pub fn direct_cause_ids(world:&World,event:&ChronicleEvent)->Vec<EventId> {
    use a2_protocol::ReasonRef;
    let earlier=|prior:&ChronicleEvent|(prior.time,prior.id)<(event.time,event.id);
    let mut causes=Vec::new();
    for reason in &event.reasons {
        match &reason.reference {
            ReasonRef::Event(id)=>if world.chronicle.iter().any(|prior|prior.id==*id&&earlier(prior)){causes.push(*id);},
            ReasonRef::Commitment(id)=>causes.extend(world.chronicle.iter().filter(|prior|earlier(prior)&&prior.commitment==Some(*id)).map(|prior|prior.id)),
            _=>{},
        }
    }
    causes.sort_by_key(|id|world.chronicle.iter().find(|prior|prior.id==*id).map(|prior|(prior.time,prior.id)));
    causes.dedup();
    causes
}

/// Follow the value actually received through earlier tracked records, stopping at
/// observation roots. Index ordering also disambiguates simultaneous gossip.
pub fn propagation_chain(world: &World, learner: PlayerId, key: a2_sim::state::FactKey, at: SimTime) -> Vec<&a2_sim::state::PropagationRecord> {
    use a2_sim::state::Source;
    let Some(mut index)=world.propagation.iter().rposition(|record|record.learner==learner&&record.key==key&&record.time<=at) else{return Vec::new();};
    let mut chain=Vec::new();
    loop {
        let record=&world.propagation[index];chain.push(record);
        let source=match record.source {
            Source::Told(player)=>Some(player),
            Source::Book(item)=>world.items.get(item.index()).and_then(|book|book.author),
            Source::Observed=>None,
        };
        let Some(source)=source else{break;};
        let Some(prior)=world.propagation[..index].iter().rposition(|prior|prior.learner==source&&prior.key==record.key&&prior.value==record.value&&prior.time<=record.time) else{break;};
        index=prior;
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{ChronicleKindId, LocationId};
    use a2_content::ChronicleKindDef;
    use a2_protocol::{Reason, ReasonRef};

    fn event(id: u32, time: u32, actor: u32, reason: Option<EventId>) -> ChronicleEvent {
        ChronicleEvent { id:EventId(id), time:SimTime(time), kind:ChronicleKindId(0),
            actors:vec![PlayerId(actor)], location:LocationId(0),
            reasons:reason.into_iter().map(|id|Reason {reference:ReasonRef::Event(id),weight:100}).collect(),
            item:None,commitment:None,value:0,expedition:None,fact:None,second:None }
    }
    #[test]
    fn chronicle_queries_respect_actor_kind_and_inclusive_time_bounds() {
        let mut content=Content::empty("query");
        content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(0),name:"death".into(),significance:10,magnitude_curve:None,template:"{actor} died".into(),schema:a2_content::ChronicleSchemaDef::legacy()});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        world.chronicle=vec![event(0,10,1,None),event(1,20,2,None),event(2,30,1,None)];
        let matches=query(&world,&content,&ChronicleFilter{kind:Some("death"),actor:Some(PlayerId(1)),from:Some(SimTime(10)),to:Some(SimTime(20))});
        assert_eq!(matches.iter().map(|event|event.id).collect::<Vec<_>>(),vec![EventId(0)]);
        assert!(query(&world,&content,&ChronicleFilter{kind:Some("upgrade"),..Default::default()}).is_empty());
    }
    #[test]
    fn rescue_text_names_the_rescuer_before_the_saved_member_without_resurrection() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;content.names[0]="Shun Ito".into();content.names[1]="Riku Sasaki".into();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.players[0].name=a2_base::ids::NameId(0);world.players[1].name=a2_base::ids::NameId(1);
        let mut saved=event(0,1440,0,None);saved.kind=content.chronicle_kinds.iter().find(|kind|kind.name=="saved").unwrap().id;
        saved.actors=vec![PlayerId(0),PlayerId(1)];saved.location=content.population.start;
        let text=render(&world,&content,&saved);
        assert!(text.contains("Riku Sasaki saved Shun Ito during an encounter"));
        assert!(!text.contains("zero HP"));assert!(!text.contains("resurrect"));
        assert_eq!(saved.actors,vec![PlayerId(0),PlayerId(1)]);
    }

    #[test]
    fn a_told_event_names_its_reasons_and_leaves_out_what_each_weighed() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;content.names[0]="Shun Ito".into();content.names[1]="Riku Sasaki".into();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.players[0].name=a2_base::ids::NameId(0);world.players[1].name=a2_base::ids::NameId(1);
        let mut adopted=event(0,1440,0,None);adopted.kind=content.chronicle_kinds.iter().find(|kind|kind.name=="goal-adopted").unwrap().id;adopted.location=content.population.start;
        let (fact,held)=(&content.facts[0],&content.traits[0]);
        adopted.reasons=vec![Reason {reference:ReasonRef::Consideration {id:a2_base::ids::ConsiderationId(0),name:"timid".into()},weight:801},
            Reason {reference:ReasonRef::Belief(a2_protocol::FactRef {kind:fact.id,a:4,b:0}),weight:-998},
            Reason {reference:ReasonRef::Memory {about:PlayerId(1),slot:2},weight:-640},Reason {reference:ReasonRef::Trait(held.id),weight:73}];
        let told=format!("timid, belief {}(4,0), memory of Riku Sasaki, {}",fact.name,held.name);
        let text=render(&world,&content,&adopted);
        assert!(text.contains(&told),"{text}");
        for figure in ["801","998","640","73","slot"] {assert!(!text.contains(figure),"{figure} is the trace's to show: {text}");}
        assert!(text.starts_with("d1 #0 ")&&text.ends_with("[goal-adopted]"),"{text}");
        // Told to someone who knows none of the reasons, the event keeps its words.
        let bare=sentence(&world,&content,&adopted,&[]);
        assert!(bare.starts_with("Shun Ito ")&&!bare.contains("timid")&&!bare.contains('{'),"{bare}");
        // With no reasons to give, nothing is left of where they would have stood: no kind of the pack ends on a colon or empty brackets.
        for kind in content.chronicle_kinds.iter().filter(|kind|kind.template.contains("{reasons}")) {
            let mut plain=event(1,1440,0,None);plain.kind=kind.id;plain.location=content.population.start;plain.actors.push(PlayerId(1));
            let told=sentence(&world,&content,&plain,&[]);
            assert!(!told.contains(": .")&&!told.contains("()")&&!told.ends_with(':')&&!told.contains(" ."),"{}: {told}",kind.name);
        }
        // A trade in which no coin moved still reads as a trade.
        let mut trade=event(2,1440,0,None);trade.kind=content.chronicle_kinds.iter().find(|kind|kind.name=="fair-trade").unwrap().id;trade.actors.push(PlayerId(1));
        let told=sentence(&world,&content,&trade,&[]);
        assert!(told.contains("Riku Sasaki")&&!told.contains("on 0 col"),"{told}");
    }

    #[test]
    fn causal_references_survive_cycles_without_duplicate_events() {
        let content=Content::empty("causes");let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        world.chronicle=vec![event(0,10,1,Some(EventId(1))),event(1,20,1,Some(EventId(0)))];
        assert_eq!(causal_chain(&world,EventId(1)).iter().map(|event|event.id).collect::<Vec<_>>(),vec![EventId(1),EventId(0)]);
    }
    #[test]
    fn propagation_causes_keep_the_received_value_before_later_corrections() {
        use a2_base::ids::FactKindId;
        use a2_sim::state::{FactKey,PropagationRecord,Source};
        let mut world=World::new(&Content::empty("propagation"),&a2_battle::BattlePack::default(),1);
        let key=FactKey {kind:FactKindId(0),a:0,b:0};
        for (time,learner,value,source) in [(1,0,7,Source::Observed),(2,1,7,Source::Told(PlayerId(0))),(3,0,9,Source::Observed),(4,2,7,Source::Told(PlayerId(1)))] {
            world.propagation.push(PropagationRecord {time:SimTime(time),learner:PlayerId(learner),key,value,confidence:a2_base::Permille::new(800),source,hops:0});
        }
        let chain=propagation_chain(&world,PlayerId(2),key,SimTime(4));
        assert_eq!(chain.iter().map(|record|(record.learner,record.value)).collect::<Vec<_>>(),vec![(PlayerId(2),7),(PlayerId(1),7),(PlayerId(0),7)]);
        assert_eq!(propagation_chain(&world,PlayerId(0),key,SimTime(4))[0].value,9);
    }

    #[test]
    fn significance_ranks_stakes_rarity_familiarity_and_explicit_reversals() {
        use a2_base::ids::CurveId;
        use a2_content::CurveDef;
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        for player in &mut world.players {player.relations.clear();}
        world.players[1].relations.push(a2_sim::state::Relationship {to:PlayerId(0),familiarity:a2_base::Permille::new(500),trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(0),respect:a2_base::Permille::ZERO,friend:false,last_contact:0,memories:vec![],seen:None,dead:false,occupation:None});
        content.tuning.significance_rarity_bonus=10;content.tuning.significance_participant_weight=3;content.tuning.significance_reversal_bonus=11;
        content.curves=vec![CurveDef {id:CurveId(0),name:"stakes".into(),curve:a2_base::fixed::Curve::new(&[(0,0),(10,50)]).unwrap()}];
        content.chronicle_kinds=vec![ChronicleKindDef {id:ChronicleKindId(0),name:"upgrade".into(),significance:10,magnitude_curve:Some(CurveId(0)),template:"upgrade".into(),schema:a2_content::ChronicleSchemaDef::legacy()},ChronicleKindDef {id:ChronicleKindId(1),name:"commitment-refused".into(),significance:20,magnitude_curve:None,template:"refusal".into(),schema:a2_content::ChronicleSchemaDef::legacy()}];
        let mut small=event(0,1,0,None);small.value=1;
        let mut large=event(1,2,0,None);large.value=10;large.actors.push(PlayerId(0));
        let mut refusal=event(2,3,0,None);refusal.kind=ChronicleKindId(1);refusal.value=1000000;
        refusal.reasons.push(Reason {reference:ReasonRef::Memory {about:PlayerId(1),slot:0},weight:-1});
        let mut positive=refusal.clone();positive.id=EventId(3);positive.reasons[0].weight=1;
        world.chronicle=vec![small,large,refusal,positive];
        assert_eq!(significance_scores(&world,&content),vec![28,63,44,23]);
    }

    #[test]
    fn biographies_keep_misinformation_evidence_on_a_close_call_without_capture_diagnostics() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=1;
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        world.chronicle=["wrong-belief-use","misinformation-attribution-unknown","misinformation-harm"].iter().enumerate().map(|(index,name)| {
            let mut recorded=event(index as u32,index as u32,0,None);
            recorded.kind=content.chronicle_kinds.iter().find(|kind|kind.name==*name).unwrap().id;
            recorded.location=world.players[0].body.location;
            if *name=="misinformation-harm" {recorded.reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:1});}
            recorded
        }).collect();
        let mut close_call=event(3,3,0,Some(EventId(2)));
        close_call.kind=content.chronicle_kinds.iter().find(|kind|kind.name=="near-death").unwrap().id;
        close_call.location=world.players[0].body.location;world.chronicle.push(close_call);world.time=SimTime(4);
        let lines=biography_with_scores(&world,&content,PlayerId(0),true,&[1000,1000,1000,1000]);
        assert_eq!(lines.len(),1);
        assert!(lines[0].contains("Nearly died"));assert!(lines[0].contains("misinformation"));
        assert!(lines[0].contains("#3, #2"));
        assert!(!lines[0].contains("[misinformation-harm]"));
        assert_eq!(query(&world,&content,&ChronicleFilter {kind:Some("misinformation-attribution-unknown"),..Default::default()}).len(),1);
        assert_eq!(causal_chain(&world,EventId(3)).iter().map(|recorded|recorded.id).collect::<Vec<_>>(),vec![EventId(3),EventId(2),EventId(0)]);
    }

}

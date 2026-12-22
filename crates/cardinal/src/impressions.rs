//! Impressions: what a person's own incidents of someone add up to. An `impression` says whom it
//! is of, what must be counted among the holder's incidents of them, and where it weighs. Each
//! carries a `fixture`, and the pack is not built unless every fixture reads as it says: the cases
//! are read by the function the world reads people's incidents with.

use super::*;
use a2_base::ids::{ImpressionId,IncidentKindId,PlayerId};
use a2_base::{Permille,SimTime};
use a2_model::impression::Reading;
use a2_protocol::{EvidenceId,EvidenceStatus,Incident,IncidentSource,IncidentStatus};

pub(super) fn owns(category:&str)->bool {category=="impression"}

/// Every way of coming by an incident, as the bits a clause keeps.
const EVERY_SOURCE:u8=(1<<IMPRESSION_SOURCES.len())-1;
/// What a fixture's `miss` may say stopped the impression.
const CLAUSES:[&str;9]=["at-least","source","target","roots","within-days","min-confidence","then","requires","unless"];

/// A child written at most once.
fn once<'a>(source:&SourceNode,node:&'a Node,name:&str)->Result<Option<&'a Node>> {
    let mut found=children(node).iter().filter(|child|child.name()==name);
    let first=found.next();
    if found.next().is_some() {return Err(source.error(format!("duplicate field {name}")));}
    Ok(first)
}
/// A child holding one whole number and nothing else.
fn whole<T:TryFrom<i64>>(source:&SourceNode,node:&Node,name:&str)->Result<Option<T>> {
    let Some(child)=once(source,node,name)? else {return Ok(None);};
    if child.entries().len()!=1||child.entries()[0].name().is_some()||child.children().is_some() {return Err(source.error(format!("{name} takes one whole number")));}
    integer(child,0).and_then(|value|T::try_from(value).ok()).map(Some).ok_or_else(||source.error(format!("{name} takes one whole number")))
}
/// The names a node is given as its arguments: at least one, and nothing else on the line.
fn names<'a>(source:&SourceNode,node:&'a Node)->Result<Vec<&'a str>> {
    let found=node.entries().iter().map(|entry|entry.value().as_string().filter(|_|entry.name().is_none())).collect::<Option<Vec<_>>>().filter(|found|!found.is_empty());
    found.ok_or_else(||source.error(format!("{} takes names",node.name())))
}

/// One counting clause: the incident kinds it counts and the block that bounds the count.
fn clause(source:&SourceNode,ids:&Ids,node:&Node,unless:bool)->Result<(ImpressionCount,bool)> {
    let label=node.name();
    let kinds=names(source,node)?.into_iter().map(|name|ids.values.get(&("incident".to_owned(),name.to_owned())).copied().map(IncidentKindId).ok_or_else(||source.error(format!("unknown incident kind `{name}`")))).collect::<Result<Vec<_>>>()?;
    let mut distinct=kinds.clone();distinct.sort_unstable();distinct.dedup();
    if distinct.len()!=kinds.len() {return Err(source.error(format!("{label} names an incident kind twice")));}
    let allowed:&[&str]=if unless {&["target","source","at-least","within-days","min-confidence","roots","after"]} else {&["target","source","at-least","within-days","min-confidence","roots"]};
    check_fields(source,node,allowed,&[])?;
    let target=match once(source,node,"target")? {
        None=>ImpressionTarget::Any,
        Some(child)=>{let name=names(source,child)?;if name.len()!=1||child.children().is_some() {return Err(source.error("target takes one of self, friend and any"));}ImpressionTarget::parse(name[0]).ok_or_else(||source.error(format!("unknown target `{}`: one of self, friend and any",name[0])))?},
    };
    let sources=match once(source,node,"source")? {
        None=>EVERY_SOURCE,
        Some(child)=>names(source,child)?.into_iter().try_fold(0u8,|bits,name|{
            let bit=1u8<<IMPRESSION_SOURCES.iter().position(|known|*known==name).ok_or_else(||source.error(format!("unknown source `{name}`: one of {}",IMPRESSION_SOURCES.join(", "))))?;
            if bits&bit!=0 {return Err(source.error(format!("source names `{name}` twice")));}
            Ok(bits|bit)
        })?,
    };
    let at_least:u16=whole(source,node,"at-least")?.filter(|count|*count>0).ok_or_else(||source.error(format!("{label} requires at-least of one or more")))?;
    // An act too old to matter must stop counting, or a reading would outlast every reason for it.
    let within_days:u16=whole(source,node,"within-days")?.filter(|days|*days>0).ok_or_else(||source.error(format!("{label} requires within-days of at least one day")))?;
    let min_confidence:u16=whole(source,node,"min-confidence")?.unwrap_or(0);
    if min_confidence>1000 {return Err(source.error("min-confidence is 0..1000"));}
    let roots:u8=whole(source,node,"roots")?.unwrap_or(1);
    if roots==0||roots>4 {return Err(source.error("roots is 1..4: an incident keeps no more of them"));}
    let after=match once(source,node,"after")? {None=>false,Some(child)=>child.arg(0).and_then(|value|value.as_bool()).filter(|_|child.entries().len()==1).ok_or_else(||source.error("after must be boolean"))?};
    Ok((ImpressionCount {kinds,target,sources,at_least,within_days,min_confidence,roots},after))
}

pub(super) fn compile(source:&SourceNode,ids:&Ids,pack:&mut Content)->Result<()> {
    let node=&source.node;
    let name=source.name()?;
    if node.entries().len()!=1 {return Err(source.error("impression takes a name and nothing else"));}
    check_fields(source,node,&["says","about","count","then","requires","unless","weighs","fixture"],&[])?;
    let own=|name:&str|ids.values.get(&("impression".to_owned(),name.to_owned())).copied().map(ImpressionId);
    let one=|field_name:&str|->Result<Option<&str>> {match once(source,node,field_name)? {
        None=>Ok(None),
        Some(child)=>string(child,0).filter(|_|child.entries().len()==1&&child.children().is_none()).map(Some).ok_or_else(||source.error(format!("{field_name} requires one string"))),
    }};
    let says=one("says")?.filter(|says|!says.is_empty()).ok_or_else(||source.error("missing string says"))?.to_owned();
    let about=one("about")?.ok_or_else(||source.error("impression requires about: whom it is of, the doer or the target of the incidents it counts"))?;
    let about=ImpressionAbout::parse(about).ok_or_else(||source.error(format!("unknown about `{about}`: doer or target")))?;
    let counting=children(node).iter().filter(|child|matches!(child.name(),"count"|"then")).count();
    let (counts,thens)=(children(node).iter().filter(|child|child.name()=="count").count(),children(node).iter().filter(|child|child.name()=="then").count());
    if counting>2||counts>1||thens>1 {return Err(source.error("an impression has at most two counting clauses: one count and one then"));}
    let count=clause(source,ids,field(node,"count").ok_or_else(||source.error("impression requires a count"))?,false)?.0;
    let then=field(node,"then").map(|node|clause(source,ids,node,false).map(|(count,_)|count)).transpose()?;
    let (unless,unless_after)=match once(source,node,"unless")? {None=>(None,false),Some(node)=>{let (count,after)=clause(source,ids,node,true)?;(Some(count),after)}};
    let requires=one("requires")?.map(|required|own(required).ok_or_else(||source.error(format!("unknown impression `{required}`")))).transpose()?;
    let mut weighs:Vec<(ImpressionHook,i16)>=Vec::new();
    for child in children(node).iter().filter(|child|child.name()=="weighs") {
        let hook=string(child,0).ok_or_else(||source.error("weighs requires a hook and a weight"))?;
        let hook=ImpressionHook::parse(hook).ok_or_else(||source.error(format!("unknown hook `{hook}`: reply or approach")))?;
        let weight=integer(child,1).and_then(|weight|i16::try_from(weight).ok()).filter(|weight|*weight!=0&&child.entries().len()==2&&child.entries().iter().all(|entry|entry.name().is_none())&&child.children().is_none())
            .ok_or_else(||source.error("weighs requires a hook and a weight other than zero"))?;
        if weighs.iter().any(|(held,_)|*held==hook) {return Err(source.error(format!("weighs names `{}` twice",hook.name())));}
        weighs.push((hook,weight));
    }
    pack.impressions.push(ImpressionDef {id:own(name).ok_or_else(||source.error("unassigned entity"))?,name:name.to_owned(),says,about,count,then,requires,unless,unless_after,weighs});
    Ok(())
}

// The people of a fixture's world. Whoever told something is a person of their own for each root named.
const HOLDER:PlayerId=PlayerId(0);
const SUBJECT:PlayerId=PlayerId(1);
const FRIEND:PlayerId=PlayerId(2);
const OTHER:PlayerId=PlayerId(3);
const FIRST_ROOT:u32=10;

/// One case of a fixture: what the holder holds, and the day it is read on.
struct Case {incidents:Vec<Incident>,today:u32}

/// A case's incidents as their holder would hold them. Each `incident` is an act of the subject's
/// (or done to the subject, for an impression of a target), done to the holder unless `target=` says
/// otherwise, on `day`. It was taken part in or seen unless `source="told"`, and then it came by the
/// word of `root` (and of `backed` too, where a second person who saw it said so), on the day `heard`.
fn case(source:&SourceNode,pack:&Content,about:ImpressionAbout,node:&Node)->Result<Case> {
    let block=children(node);
    if block.is_empty() {return Err(source.error(format!("fixture {} holds no incident",node.name())));}
    let mut incidents=Vec::new();
    let mut today=0u32;
    for (order,line) in block.iter().enumerate() {
        if line.name()!="incident"||line.children().is_some() {return Err(source.error("a fixture case holds incident lines"));}
        check_fields(source,line,&[],&["day","target","source","root","backed","heard","confidence","withdrawn"])?;
        let kind=string(line,0).filter(|_|line.entries().iter().filter(|entry|entry.name().is_none()).count()==1).ok_or_else(||source.error("a fixture incident names its kind"))?;
        let kind=pack.incidents.iter().find(|known|known.name==kind).map(|known|known.id).ok_or_else(||source.error(format!("unknown incident kind `{kind}`")))?;
        let number=|name:&str|->Result<Option<u32>> {line.prop(name).map(|value|value.as_integer().and_then(|value|u32::try_from(value).ok()).filter(|value|*value<100_000).ok_or_else(||source.error(format!("fixture incident {name}= is a whole number")))).transpose()};
        let word=|name:&str|->Result<Option<&str>> {line.prop(name).map(|value|value.as_string().ok_or_else(||source.error(format!("fixture incident {name}= is a word")))).transpose()};
        let day=number("day")?.ok_or_else(||source.error("a fixture incident requires day="))?;
        let (doer,target)=match (about,word("target")?) {
            (ImpressionAbout::Doer,None|Some("self"))=>(SUBJECT,Some(HOLDER)),(ImpressionAbout::Doer,Some("friend"))=>(SUBJECT,Some(FRIEND)),(ImpressionAbout::Doer,Some("other"))=>(SUBJECT,Some(OTHER)),(ImpressionAbout::Doer,Some("none"))=>(SUBJECT,None),
            // Of an impression of whoever an act was done to, the subject is the target and somebody else did it.
            (ImpressionAbout::Target,None)=>(OTHER,Some(SUBJECT)),
            (ImpressionAbout::Target,Some(_))=>return Err(source.error("a fixture incident of an impression of the target is done to its subject")),
            (_,Some(other))=>return Err(source.error(format!("unknown fixture target `{other}`: one of self, friend, other and none"))),
        };
        let told=match word("source")? {None=>false,Some("told")=>true,Some("took-part"|"saw")=>false,Some(other)=>return Err(source.error(format!("a fixture incident is taken part in, seen or told, not `{other}`")))};
        let first_hand=if target==Some(HOLDER) {IncidentSource::TookPart} else {IncidentSource::Saw};
        if !told&&word("source")?.is_some_and(|said|said!=IMPRESSION_SOURCES[usize::from(first_hand.distance())]) {return Err(source.error("a fixture incident done to the holder is taken part in, and any other is seen"));}
        if !told&&(line.prop("root").is_some()||line.prop("backed").is_some()||line.prop("heard").is_some()) {return Err(source.error("only a told fixture incident has a root, a backer and a day it was heard"));}
        let heard=number("heard")?.unwrap_or(day);
        if heard<day {return Err(source.error("a fixture incident is heard on or after its day"));}
        // Within a day, things are come by in the order they are written.
        let learned=SimTime(heard*1440+u32::try_from(order).expect("a case is short"));
        let teller=|root:u32|EvidenceId {actor:PlayerId(FIRST_ROOT+root),at:SimTime(day*1440)};
        let (root,backed)=(number("root")?.unwrap_or(1),number("backed")?);
        if backed==Some(root) {return Err(source.error("a fixture incident is backed by somebody other than its root"));}
        let mut evidence=EvidenceStatus {known_origin:Some(if told {teller(root)} else {EvidenceId {actor:HOLDER,at:learned}}),..Default::default()};
        if told {evidence.received=Some(EvidenceId {actor:PlayerId(FIRST_ROOT+root),at:learned});evidence.support[0]=backed.map(teller);} else {evidence.observed_at=Some(learned);}
        let confidence=number("confidence")?.unwrap_or(if told {700} else {1000});
        if confidence>1000 {return Err(source.error("fixture incident confidence= is 0..1000"));}
        let withdrawn=line.prop("withdrawn").map(|value|value.as_bool().ok_or_else(||source.error("fixture incident withdrawn= is boolean"))).transpose()?.unwrap_or(false);
        today=today.max(heard);
        incidents.push(Incident {kind,doer,target,day,place:None,source:if told {IncidentSource::Told {by:PlayerId(FIRST_ROOT+root)}} else {first_hand},evidence:evidence.into(),
            confidence:Permille::new(i32::try_from(confidence).expect("a confidence fits")),hops:u8::from(told),learned,status:if withdrawn {IncidentStatus::Withdrawn} else {IncidentStatus::Held}});
    }
    incidents.sort_by_key(Incident::key);
    if incidents.windows(2).any(|pair|pair[0].key()==pair[1].key()) {return Err(source.error(format!("fixture {}: two of its incidents are one incident (the same kind, people and day)",node.name())));}
    check_fields(source,node,&["incident"],&["today"])?;
    if let Some(value)=node.prop("today") {
        let stated=value.as_integer().and_then(|value|u32::try_from(value).ok()).ok_or_else(||source.error("fixture today= is a day"))?;
        if stated<today {return Err(source.error("fixture today= is not before anything the case holds was come by"));}
        today=stated;
    }
    Ok(Case {incidents,today})
}

/// Whether the holder of a case's incidents holds `impression` of the subject.
fn holds(impressions:&[ImpressionDef],impression:ImpressionId,case:&Case)->bool {
    Reading {impressions,holder:HOLDER,friend:&|person|person==FRIEND,today:case.today,limit:usize::MAX}.read(&case.incidents).iter().any(|held|held.about==SUBJECT&&held.impression==impression)
}

/// The pack's impressions with one clause of `impression`, and of what it requires, taken out of the
/// way: what a `miss` naming that clause must then make.
fn without(impressions:&[ImpressionDef],impression:ImpressionId,clause:&str)->Vec<ImpressionDef> {
    let mut relaxed=impressions.to_vec();
    for id in [Some(impression),impressions[impression.index()].requires].into_iter().flatten() {
        let definition=&mut relaxed[id.index()];
        match clause {
            "then"=>{definition.then=None;continue;},
            "requires"=>{if id==impression {definition.requires=None;}continue;},
            "unless"=>{definition.unless=None;continue;},
            _=>{},
        }
        for count in std::iter::once(&mut definition.count).chain(&mut definition.then) {
            match clause {
                "at-least"=>count.at_least=1,"source"=>count.sources=EVERY_SOURCE,"target"=>count.target=ImpressionTarget::Any,"roots"=>count.roots=1,
                "within-days"=>count.within_days=u16::MAX,"min-confidence"=>count.min_confidence=0,
                _=>unreachable!("a known clause"),
            }
        }
    }
    relaxed
}

fn fixture(source:&SourceNode,pack:&Content,definition:&ImpressionDef)->Result<()> {
    let name=&definition.name;
    let fixture=once(source,&source.node,"fixture")?.ok_or_else(||source.error(format!("impression `{name}` has no fixture: one expect case and at least two miss cases")))?;
    if !fixture.entries().is_empty() {return Err(source.error("fixture takes only its cases"));}
    check_fields(source,fixture,&["expect","miss"],&[])?;
    let expect=once(source,fixture,"expect")?.ok_or_else(||source.error(format!("impression `{name}`: its fixture requires one expect case")))?;
    if expect.entries().iter().any(|entry|entry.name().is_none()) {return Err(source.error("fixture expect takes no name"));}
    if !holds(&pack.impressions,definition.id,&case(source,pack,definition.about,expect)?) {return Err(source.error(format!("impression `{name}`: its fixture's expect case does not make it")));}
    let misses:Vec<&Node>=children(fixture).iter().filter(|child|child.name()=="miss").collect();
    if misses.len()<2 {return Err(source.error(format!("impression `{name}`: its fixture requires at least two miss cases, each naming the clause that fails")));}
    let mut named=Vec::new();
    for miss in misses {
        let clause=string(miss,0).filter(|_|miss.entries().iter().filter(|entry|entry.name().is_none()).count()==1).ok_or_else(||source.error("fixture miss names the clause that fails"))?;
        if !CLAUSES.contains(&clause) {return Err(source.error(format!("fixture miss names unknown clause `{clause}`: one of {}",CLAUSES.join(", "))));}
        let held=case(source,pack,definition.about,miss)?;
        if holds(&pack.impressions,definition.id,&held) {return Err(source.error(format!("impression `{name}`: its fixture's miss \"{clause}\" case makes it")));}
        // The case must fall short by the clause it names and by no other: with that clause out of the way it holds.
        if !holds(&without(&pack.impressions,definition.id,clause),definition.id,&held) {return Err(source.error(format!("impression `{name}`: its fixture's miss \"{clause}\" case is not stopped by {clause} alone")));}
        named.push(clause);
    }
    // One near miss is too few incidents. The other is about where they came from: for an impression
    // that asks hearsay for independent sources, the same word all from one root; for one that asks
    // for a way of coming by them, the same incidents come by another way.
    let counts=||std::iter::once(&definition.count).chain(&definition.then);
    if counts().any(|count|count.at_least>1)&&!named.contains(&"at-least") {return Err(source.error(format!("impression `{name}`: its fixture requires a miss \"at-least\" case, of too few incidents")));}
    if counts().any(|count|count.roots>1) {
        if !named.contains(&"roots") {return Err(source.error(format!("impression `{name}`: its fixture requires a miss \"roots\" case, of the same word all from one root")));}
    } else if counts().any(|count|count.sources!=EVERY_SOURCE)&&!named.contains(&"source") {return Err(source.error(format!("impression `{name}`: its fixture requires a miss \"source\" case, of the same incidents come by another way")));}
    Ok(())
}

pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    for source in nodes.iter().filter(|source|owns(source.category())) {
        let declared=source.name()?;
        let definition=pack.impressions.iter().find(|definition|definition.name==declared).expect("a declared impression is compiled");
        let name=&definition.name;
        if let Some(required)=definition.requires.map(|id|&pack.impressions[id.index()]) {
            if required.id==definition.id {return Err(source.error(format!("impression `{name}` requires itself")));}
            if required.requires==Some(definition.id) {return Err(source.error(format!("impressions `{name}` and `{}` require each other",required.name)));}
            if required.requires.is_some() {return Err(source.error(format!("impression `{name}` requires `{}`, which requires another: what is required requires nothing",required.name)));}
            if required.about!=definition.about {return Err(source.error(format!("impression `{name}` requires `{}`, which is of someone else: both are of the doer or both of the target",required.name)));}
        }
        let asked=format!("impression:{name}");
        let read=pack.storylets.iter().any(|storylet|storylet.requires.iter().chain(storylet.roles.iter().flat_map(|role|&role.requires)).any(|predicate|*predicate==asked));
        if definition.weighs.is_empty()&&!read {return Err(source.error(format!("impression `{name}` weighs on nothing and no storylet requires it: one nothing reads is not shipped")));}
        fixture(source,pack,definition)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Fixture;

    const FILE:&str="impressions.kdl";
    fn refused(fixture:&Fixture)->String {crate::compile(&fixture.dir).unwrap_err().to_string()}
    /// The shipped pack with one piece of its impressions rewritten, which must not compile.
    fn rewritten(from:&str,to:&str)->String {let fixture=Fixture::new();fixture.replace(FILE,from,to);refused(&fixture)}
    /// A whole impression as it would be written, with `body` between its name and its fixture.
    fn written(name:&str,body:&str,fixture:&str)->String {format!("\nimpression \"{name}\" {{\n    says \"someone\"\n    about \"doer\"\n{body}\n{fixture}\n}}\n")}
    const COUNT:&str="    count \"stole\" { source \"took-part\" \"saw\"; at-least 2; within-days 30; }";
    const CASES:&str="    fixture {\n        expect { incident \"stole\" day=1; incident \"stole\" day=2; }\n        miss \"at-least\" { incident \"stole\" day=1; }\n        miss \"source\" { incident \"stole\" day=1 source=\"told\"; incident \"stole\" day=2 source=\"told\"; }\n    }";
    /// The shipped pack with one more impression written after the others.
    fn with(more:&str)->Fixture {let fixture=Fixture::new();fixture.replace(FILE,"impression \"stood-by-me\" {",&format!("{}\nimpression \"stood-by-me\" {{",more.trim_end()));fixture}

    #[test]
    fn the_shipped_impressions_compile_with_dense_ids_and_every_fixture_reads_as_it_says() {
        let fixture=Fixture::new();let pack=crate::compile(&fixture.dir).unwrap();
        let names:Vec<_>=pack.impressions.iter().map(|impression|impression.name.as_str()).collect();
        assert_eq!(names,["let-me-down","stood-by-me","ill-spoken-of","borne-out"]);
        assert!(pack.impressions.iter().enumerate().all(|(at,impression)|impression.id.index()==at));
        let lock=std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/ids.lock")).unwrap();
        for (at,name) in names.iter().enumerate() {assert!(lock.contains(&format!("impression \"{name}\" {at}\n")),"the lock holds {name}");}
        let let_down=&pack.impressions[0];
        let kind=|name:&str|pack.incidents.iter().find(|kind|kind.name==name).unwrap().id;
        assert_eq!((let_down.about,let_down.count.kinds.clone(),let_down.count.target,let_down.count.sources,let_down.count.at_least,let_down.count.within_days,let_down.count.min_confidence,let_down.count.roots),
            (ImpressionAbout::Doer,vec![kind("broke-word"),kind("abandoned")],ImpressionTarget::Holder,0b00011,2,14,500,1));
        assert_eq!((let_down.weight(ImpressionHook::Reply),let_down.weight(ImpressionHook::Approach),let_down.unless_after,let_down.unless.as_ref().map(|unless|unless.kinds.clone())),(-300,-200,true,Some(vec![kind("kept-word")])));
        let spoken=&pack.impressions[2];
        assert_eq!((spoken.count.sources,spoken.count.roots,spoken.count.target,spoken.weight(ImpressionHook::Approach)),(0b11100,2,ImpressionTarget::Any,0));
        // Every one of them is read somewhere, and what the pack holds is what a saved pack gives back.
        assert!(pack.impressions.iter().all(|impression|!impression.weighs.is_empty()||pack.storylets.iter().any(|storylet|storylet.roles.iter().any(|role|role.requires.contains(&format!("impression:{}",impression.name))))));
        assert_eq!(Content::from_bytes(&pack.to_bytes()).unwrap().impressions,pack.impressions);
        // The bound is a number an overlay can set, and zero is its switch.
        assert!(pack.tuning.impression_limit>0);
        let overlay=fixture.root.join("no-impressions.kdl");std::fs::write(&overlay,"patch \"tuning\" {\n    impression-limit 0\n}\n").unwrap();
        assert_eq!(crate::compile_with_overlays(&fixture.dir,&[overlay]).unwrap().tuning.impression_limit,0);
        let missing=Fixture::new();missing.replace("tuning.kdl","    impression-limit 16\n","");assert!(refused(&missing).contains("missing integer impression-limit"));
    }

    #[test]
    fn an_impression_without_about_is_refused() {
        assert!(rewritten("    says \"someone who has stood by them\"\n    about \"doer\"\n","    says \"someone who has stood by them\"\n").contains("impression requires about"));
        assert!(rewritten("    says \"someone who has stood by them\"\n    about \"doer\"\n","    says \"someone who has stood by them\"\n    about \"witness\"\n").contains("unknown about `witness`"));
    }

    #[test]
    fn more_than_two_counting_clauses_are_refused() {
        let then="    then \"attacked\" { at-least 1; within-days 30; }";
        for body in [format!("{COUNT}\n{then}\n{then}"),format!("{COUNT}\n{COUNT}"),format!("{COUNT}\n{COUNT}\n{then}")] {
            let error=refused(&with(&written("thrice",&format!("{body}\n    weighs \"reply\" -1"),CASES)));
            assert!(error.contains("an impression has at most two counting clauses: one count and one then"),"{error}");
        }
        assert!(refused(&with(&written("countless","    weighs \"reply\" -1",CASES))).contains("impression requires a count"));
        // One count and one then is the most there is, and it compiles.
        let two=written("twice",&format!("{COUNT}\n{then}\n    weighs \"reply\" -1"),"    fixture {\n        expect { incident \"stole\" day=1; incident \"stole\" day=2; incident \"attacked\" day=3; }\n        miss \"at-least\" { incident \"stole\" day=1; incident \"attacked\" day=3; }\n        miss \"source\" { incident \"stole\" day=1 source=\"told\"; incident \"stole\" day=2 source=\"told\"; incident \"attacked\" day=3; }\n        miss \"then\" { incident \"attacked\" day=1; incident \"stole\" day=2; incident \"stole\" day=3; }\n    }");
        let pack=crate::compile(&with(&two).dir);assert!(pack.is_ok(),"{}",pack.unwrap_err());
    }

    #[test]
    fn a_zero_or_missing_within_days_is_refused() {
        for to in ["","        within-days 0\n"] {
            let error=rewritten("        at-least 2\n        within-days 30\n        min-confidence 300\n",&format!("        at-least 2\n{to}        min-confidence 300\n"));
            assert!(error.contains("count requires within-days of at least one day"),"{error}");
        }
        // The exception is a count like any other.
        let error=rewritten("        at-least 2\n        within-days 30\n        after #true\n","        at-least 2\n        after #true\n");
        assert!(error.contains("unless requires within-days of at least one day"),"{error}");
        assert!(rewritten("        at-least 2\n        within-days 30\n        min-confidence 300\n","        within-days 30\n        min-confidence 300\n").contains("count requires at-least of one or more"));
    }

    #[test]
    fn an_unknown_incident_kind_is_refused() {
        assert!(rewritten("count \"saved\" \"kept-word\" \"treated\" {","count \"saved\" \"kept-faith\" \"treated\" {").contains("unknown incident kind `kept-faith`"));
        assert!(rewritten("unless \"kept-word\" {","unless \"made-amends\" {").contains("unknown incident kind `made-amends`"));
        assert!(rewritten("miss \"at-least\" { incident \"saved\" day=9; }","miss \"at-least\" { incident \"rescued\" day=9; }").contains("unknown incident kind `rescued`"));
        assert!(rewritten("count \"saved\" \"kept-word\" \"treated\" {","count \"saved\" \"saved\" \"treated\" {").contains("count names an incident kind twice"));
        assert!(rewritten("        source \"told\" \"read\" \"board\"\n","        source \"told\" \"rumour\"\n").contains("unknown source `rumour`"));
        assert!(rewritten("    weighs \"reply\" -150\n","    weighs \"regard\" -150\n").contains("unknown hook `regard`"));
    }

    #[test]
    fn a_requires_cycle_or_a_depth_beyond_two_is_refused() {
        let asking=|name:&str,required:&str|written(name,&format!("{COUNT}\n    requires \"{required}\"\n    weighs \"reply\" -1"),CASES);
        let plain=written("first",&format!("{COUNT}\n    weighs \"reply\" -1"),CASES);
        // One step is allowed.
        let pack=crate::compile(&with(&format!("{plain}{}",asking("second","first"))).dir);assert!(pack.is_ok(),"{}",pack.unwrap_err());
        let error=refused(&with(&format!("{plain}{}{}",asking("second","first"),asking("third","second"))));
        assert!(error.contains("impression `third` requires `second`, which requires another: what is required requires nothing"),"{error}");
        let error=refused(&with(&format!("{}{}",asking("one","other"),asking("other","one"))));
        assert!(error.contains("impressions `one` and `other` require each other"),"{error}");
        assert!(refused(&with(&asking("alone","alone"))).contains("impression `alone` requires itself"));
        assert!(refused(&with(&asking("alone","nobody"))).contains("unknown impression `nobody`"));
    }

    #[test]
    fn an_impression_nothing_reads_is_refused() {
        let error=refused(&with(&written("unread",COUNT,CASES)));
        assert!(error.contains("impression `unread` weighs on nothing and no storylet requires it: one nothing reads is not shipped"),"{error}");
        // An offer that asks for it reads it: the shipped composed impression weighs nowhere and is asked for by a warning.
        let pack=crate::compile(&Fixture::new().dir).unwrap();
        let borne=pack.impressions.iter().find(|impression|impression.name=="borne-out").unwrap();
        assert!(borne.weighs.is_empty()&&borne.requires==pack.impressions.iter().find(|impression|impression.name=="ill-spoken-of").map(|impression|impression.id)&&borne.then.is_some());
        let warning=pack.storylets.iter().find(|storylet|storylet.name=="warn-a-friend").unwrap();
        assert_eq!((warning.offer.clone(),warning.roles.iter().map(|role|(role.selector.as_str(),role.requires.clone())).collect::<Vec<_>>()),(Some(OfferKind::WarnFriend),vec![("friend",vec![]),("impression-subject",vec!["impression:borne-out".to_owned()])]));
        assert_eq!(pack.runtime.storylet(warning.id).roles[1].impressions,[borne.id]);
        // Without the offer nothing reads it, and the pack is refused; so is an offer asking for an impression the pack has not.
        let unasked=Fixture::new();unasked.replace("storylets.kdl","    role \"about\" from=\"impression-subject\" { require \"impression:borne-out\"; }\n","    role \"about\" from=\"impression-subject\" { }\n");
        assert!(refused(&unasked).contains("impression `borne-out` weighs on nothing and no storylet requires it"));
        let unknown=Fixture::new();unknown.replace("storylets.kdl","require \"impression:borne-out\"","require \"impression:proved-right\"");
        assert!(refused(&unknown).contains("unknown impression proved-right"));
        let of_nobody=Fixture::new();of_nobody.replace("storylets.kdl","    role \"counterparty\" from=\"friend\" { }\n    role \"about\"","    require \"impression:borne-out\"\n    role \"counterparty\" from=\"friend\" { }\n    role \"about\"");
        assert!(refused(&of_nobody).contains("requires an impression of nobody"));
        assert!(rewritten("    weighs \"reply\" -150\n","    weighs \"reply\" 0\n").contains("a weight other than zero"));
        assert!(rewritten("    weighs \"reply\" -150\n","    weighs \"reply\" -150\n    weighs \"reply\" -10\n").contains("weighs names `reply` twice"));
    }

    #[test]
    fn a_missing_or_failing_fixture_is_refused() {
        let weighed=format!("{COUNT}\n    weighs \"reply\" -1");
        let cases=|body:&str|format!("    fixture {{\n{body}\n    }}");
        let (expect,few,told)=("        expect { incident \"stole\" day=1; incident \"stole\" day=2; }","        miss \"at-least\" { incident \"stole\" day=1; }","        miss \"source\" { incident \"stole\" day=1 source=\"told\"; incident \"stole\" day=2 source=\"told\"; }");
        for (fixture,message) in [
            (String::new(),"impression `tried` has no fixture"),
            (cases(&format!("{few}\n{told}")),"its fixture requires one expect case"),
            (cases(&format!("        expect {{ incident \"stole\" day=1; }}\n{few}\n{told}")),"its fixture's expect case does not make it"),
            (cases(&format!("{expect}\n{few}")),"its fixture requires at least two miss cases"),
            (cases(&format!("{expect}\n{few}\n        miss \"source\" {{ incident \"stole\" day=1; incident \"stole\" day=2; }}")),"its fixture's miss \"source\" case makes it"),
            // A near miss must fall short by the clause it names: here it is the count that is short.
            (cases(&format!("{expect}\n{few}\n        miss \"source\" {{ incident \"stole\" day=1 source=\"told\"; }}")),"its fixture's miss \"source\" case is not stopped by source alone"),
            (cases(&format!("{expect}\n{told}\n{told}")),"its fixture requires a miss \"at-least\" case"),
            (cases(&format!("{expect}\n{few}\n{few}")),"its fixture requires a miss \"source\" case"),
            (cases(&format!("{expect}\n{few}\n        miss \"mood\" {{ incident \"stole\" day=1; }}")),"fixture miss names unknown clause `mood`"),
            (cases(&format!("        expect {{ incident \"stole\" day=1; incident \"stole\" day=1; }}\n{few}\n{told}")),"two of its incidents are one incident"),
        ] {
            let error=refused(&with(&written("tried",&weighed,&fixture)));
            assert!(error.contains(message),"{message}: {error}");
        }
        // An impression built on hearsay is held to the same word all from one root.
        let heard="    count \"stole\" { source \"told\"; at-least 2; within-days 30; roots 2; }\n    weighs \"reply\" -1";
        let hearsay=cases("        expect { incident \"stole\" day=1 source=\"told\" root=1; incident \"stole\" day=2 source=\"told\" root=2; }\n        miss \"at-least\" { incident \"stole\" day=1 source=\"told\" root=1 backed=2; }\n        miss \"source\" { incident \"stole\" day=1; incident \"stole\" day=2 source=\"told\" root=2 backed=1; }");
        let error=refused(&with(&written("heard",heard,&hearsay)));
        assert!(error.contains("its fixture requires a miss \"roots\" case, of the same word all from one root"),"{error}");
    }
}

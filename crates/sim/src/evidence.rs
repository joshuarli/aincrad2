//! What a resolver can say about why a person did an act the agent did not score.
//!
//! Acts such as theft, a duel challenge or an affair come out of a rule, not out of
//! an adopted plan, so the plan the person happens to hold says nothing about them.
//! The resolver reads the same standing facts the rule read (natures, temperament,
//! the memories held of the other person) and records them as the act's own reasons.
//! Reasons are write-only: nothing decides on them.
use a2_base::{fixed::mul_div,ids::*};
use a2_content::runtime::{TraitName,TraitName::*};
use a2_protocol::{Reason,ReasonRef};
use crate::World;

/// Which side of a person's memories of another a piece of evidence draws from.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(crate) enum MemorySign {Warm,Sour}

impl World {
    /// An innate nature the person holds, as the reason it makes. Natures are held or
    /// not, so the weight is the full one.
    pub(crate) fn nature_reason(&self,person:PlayerId,name:TraitName)->Option<Reason> {
        let kind=self.content.runtime.trait_kind(name).filter(|kind|self.players[person.index()].sheet.level(*kind)>0)?;
        Some(Reason {reference:ReasonRef::Trait(kind),weight:1000})
    }
    /// The person's temperament along one axis, weighted by how strongly they hold it.
    /// A temperament they hold at zero explains nothing and is left out.
    pub(crate) fn temperament_reason(&self,person:PlayerId,name:TraitName)->Option<Reason> {
        let kind=self.content.runtime.trait_kind(name)?;
        let held=i32::from(self.players[person.index()].mind.traits.iter().find(|held|held.kind==kind)?.value.get());
        (held!=0).then_some(Reason {reference:ReasonRef::Trait(kind),weight:held})
    }
    /// The strongest memory the person keeps of another on one side. Equal strengths
    /// go to the earlier slot.
    pub(crate) fn memory_reason(&self,person:PlayerId,about:PlayerId,sign:MemorySign)->Option<Reason> {
        let tie=self.players[person.index()].relations.iter().find(|tie|tie.to==about)?;
        let (slot,memory)=tie.memories.iter().enumerate()
            .filter(|(_,memory)|match sign {MemorySign::Warm=>memory.magnitude>0,MemorySign::Sour=>memory.magnitude<0})
            .max_by_key(|(slot,memory)|(memory.magnitude.unsigned_abs(),std::cmp::Reverse(*slot)))?;
        Some(Reason {reference:ReasonRef::Memory {about,slot:u8::try_from(slot).expect("bounded memory ring")},weight:i32::from(memory.magnitude)})
    }

    /// A theft or robbery comes from a thief's nature: the light-fingered take, and the
    /// evil take when they are hard up. The nature that is held says why.
    pub(crate) fn theft_evidence(&self,thief:PlayerId)->Vec<Reason> {
        self.nature_reason(thief,LightFingered).or_else(||self.nature_reason(thief,Evil)).into_iter().collect()
    }
    /// A public challenge is a proud person's, and it falls on someone they hold a
    /// grudge against.
    pub(crate) fn challenge_evidence(&self,challenger:PlayerId,opponent:PlayerId)->Vec<Reason> {
        [self.nature_reason(challenger,Vain),self.memory_reason(challenger,opponent,MemorySign::Sour)].into_iter().flatten().collect()
    }
    /// An affair is attraction set against loyalty and the state of the marriage it
    /// breaks: sociability and boldness for it, loyalty against it, the spouse tie.
    pub(crate) fn infidelity_evidence(&self,unfaithful:PlayerId,lover:PlayerId)->Vec<Reason> {
        let mut reasons:Vec<Reason>=[self.temperament_reason(unfaithful,Sociability),self.temperament_reason(unfaithful,Boldness)].into_iter().flatten().collect();
        if let Some(mut loyalty)=self.temperament_reason(unfaithful,Loyalty) {
            loyalty.weight=-i32::try_from(mul_div(i64::from(self.content.relationships.faithfulness),i64::from(loyalty.weight),1000)).expect("a faithfulness weight fits");
            if loyalty.weight!=0 {reasons.push(loyalty);}
        }
        reasons.extend(self.memory_reason(unfaithful,lover,MemorySign::Warm));
        if let Some(spouse)=self.spouse(unfaithful) {reasons.extend(self.memory_reason(unfaithful,spouse,MemorySign::Sour));}
        reasons
    }
    /// Taking a place in a company, or a friend, is a sociable person's act.
    /// Companies also weigh loyalty and ambition.
    pub(crate) fn joining_evidence(&self,member:PlayerId)->Vec<Reason> {
        [Sociability,Loyalty,Ambition].into_iter().filter_map(|name|self.temperament_reason(member,name)).collect()
    }
    /// What draws one person to another: sociability and the best that they remember
    /// of them.
    pub(crate) fn companionship_evidence(&self,person:PlayerId,other:PlayerId)->Vec<Reason> {
        [self.temperament_reason(person,Sociability),self.memory_reason(person,other,MemorySign::Warm)].into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_protocol::{Bundle,Good};
    use a2_content::LocationKind;

    fn world()->World {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=8;content.population.cast=false;content.resolve_runtime().unwrap();
        let mut world=World::new(&content,&a2_cardinal::battle::compile_battle(&directory).unwrap(),71);
        let town=world.content.locations.iter().find(|location|location.kind==LocationKind::Town).unwrap().id;
        for person in &mut world.players {person.body.location=town;person.beliefs.clear();person.activity=None;person.sheet.traits.clear();}
        world
    }
    fn event_of<'a>(world:&'a World,name:&str)->&'a crate::state::ChronicleEvent {
        world.chronicle.iter().rev().find(|event|world.content.chronicle_kinds[event.kind.index()].name==name).unwrap_or_else(||panic!("no {name} event"))
    }
    fn trait_ids(world:&World,names:&[TraitName])->Vec<TraitId> {names.iter().map(|name|world.content.runtime.trait_kind(*name).unwrap()).collect()}

    #[test]
    fn a_light_fingered_theft_records_the_nature_that_drove_it() {
        let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
        let kind=world.content.runtime.trait_kind(LightFingered).unwrap();world.players[0].sheet.hold(kind,1);
        world.lift(PlayerId(0),PlayerId(1),Bundle {goods:vec![Good::Col {amount:1}]}).unwrap();
        let theft=event_of(&world,"stole");
        assert_eq!(theft.reasons,vec![Reason {reference:ReasonRef::Trait(kind),weight:1000}]);
    }
    #[test]
    fn a_theft_by_someone_with_no_nature_records_no_reason() {
        let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
        world.lift(PlayerId(0),PlayerId(1),Bundle {goods:vec![Good::Col {amount:1}]}).unwrap();
        assert!(event_of(&world,"stole").reasons.is_empty());
    }
    fn plan_with_reasons(world:&mut World,person:PlayerId,reasons:Vec<Reason>) {
        world.players[person.index()].mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method:MethodId(0),step:0,steps:a2_base::FixedVec::new(),last_step_at:a2_base::SimTime::ZERO,assumptions:a2_base::FixedVec::new(),utility:0,started:a2_base::SimTime::ZERO,protected_until:a2_base::SimTime::ZERO,failures:0,reasons:reasons.into_iter().collect()}).into();
    }
    #[test]
    fn a_plan_the_person_holds_explains_a_scored_decision_and_no_other_act() {
        let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
        let plan=Reason {reference:ReasonRef::Trait(TraitId(0)),weight:77};
        plan_with_reasons(&mut world,PlayerId(0),vec![plan.clone()]);
        world.lift(PlayerId(0),PlayerId(1),Bundle {goods:vec![Good::Col {amount:1}]}).unwrap();
        assert!(event_of(&world,"stole").reasons.is_empty(),"a theft is not chosen by the plan");
        world.record_with_decision(crate::receipt::Receipt::Rest {resters:[PlayerId(0)].into_iter().collect(),minutes:60},LocationId(0),PlayerId(0));
        assert_eq!(event_of(&world,"rest").reasons.iter().filter(|reason|**reason==plan).count(),1,"a rest is the plan's own decision");
    }
    #[test]
    fn a_robbery_by_the_evil_records_evil() {
        let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.robbery_fear=0;
        let kind=world.content.runtime.trait_kind(Evil).unwrap();world.players[0].sheet.hold(kind,1);
        world.rob(PlayerId(0),PlayerId(1),Bundle {goods:vec![Good::Col {amount:1}]}).unwrap();
        assert_eq!(event_of(&world,"robbed").reasons,vec![Reason {reference:ReasonRef::Trait(kind),weight:1000}]);
    }
    #[test]
    fn a_challenge_records_vanity_and_the_strongest_grudge() {
        let mut world=world();
        let vain=world.content.runtime.trait_kind(Vain).unwrap();world.players[0].sheet.hold(vain,1);
        let memories=[30,-80,-200,-80].map(|magnitude|crate::state::Memory {kind:MemoryKindId(0),event:EventId(0),day:0,magnitude,commitment:None}).to_vec();
        world.players[0].relations=vec![crate::state::Relationship {reliability:Default::default(),routine_kept:0,routine_broken:0,fights:0,to:PlayerId(1),familiarity:a2_base::Permille::ZERO,trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(0),respect:a2_base::Permille::ZERO,friend:false,last_contact:0,memories,seen:None,dead:false,occupation:None}];
        let reasons=world.challenge_evidence(PlayerId(0),PlayerId(1));
        assert_eq!(reasons,vec![Reason {reference:ReasonRef::Trait(vain),weight:1000},Reason {reference:ReasonRef::Memory {about:PlayerId(1),slot:2},weight:-200}]);
        assert!(world.challenge_evidence(PlayerId(1),PlayerId(0)).is_empty());
    }
    #[test]
    fn an_affair_records_temperament_for_and_loyalty_against() {
        let mut world=world();let [sociability,loyalty]=trait_ids(&world,&[Sociability,Loyalty])[..] else {unreachable!()};
        world.players[0].mind.traits=vec![a2_protocol::TraitStatus {kind:sociability,value:a2_base::Permille::new(600)},a2_protocol::TraitStatus {kind:loyalty,value:a2_base::Permille::new(500)}];
        let reasons=world.infidelity_evidence(PlayerId(0),PlayerId(1));
        assert_eq!(reasons[0],Reason {reference:ReasonRef::Trait(sociability),weight:600});
        assert!(matches!(reasons[1],Reason {reference:ReasonRef::Trait(kind),weight} if kind==loyalty&&weight<=0));
    }
}

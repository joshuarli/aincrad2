//! Names reckoned entirely from the deeds this holder believes.
use a2_base::{ids::PlayerId, fixed::mul_div};
use a2_content::{Content,runtime::FactName};
use a2_protocol::BeliefStatus;

#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
pub struct Name {pub weight:u32,pub standing:i32}
/// `name` as a viewer holds it: only their deed facts about `person` are read.
pub fn held(content:&Content,person:PlayerId,beliefs:&crate::view::Beliefs<'_>)->Name {
    let Some(kind)=content.runtime.fact(FactName::Deed) else{return Name::default();};
    name(content,person,beliefs.of_subject(kind,person.0))
}
/// Counts repeated deeds at held confidence. A feared name is still a loud name.
pub fn name(content:&Content,person:PlayerId,beliefs:impl IntoIterator<Item=BeliefStatus>)->Name {
    let Some(kind)=content.runtime.fact(FactName::Deed) else{return Name::default();};
    let mut name=Name::default();
    for belief in beliefs {
        if belief.fact.kind!=kind||belief.fact.a!=person.0 {continue;}
        let deed=&content.deeds[belief.fact.b as usize];
        let count=i64::from(belief.value.max(0));
        let weight=mul_div(i64::from(deed.weight)*count,i64::from(belief.confidence.get()),1000);
        name.weight=name.weight.checked_add(u32::try_from(weight).expect("name weight fits")).expect("name weight fits");
        name.standing=name.standing.checked_add(i32::try_from(mul_div(weight,i64::from(deed.regard),1000)).expect("standing fits")).expect("standing fits");
    }
    name
}

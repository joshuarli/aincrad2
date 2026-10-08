//! Criminal choices use held testimony, visible marks and one's own nature.
use super::*;
use a2_protocol::{AttackSituation,BribePurpose,DuelTerms,Mark,StoreTarget,TheftTarget};

pub(super) fn nature(view:&AgentView<'_>,content:&Content,name:TraitName)->bool {
    content.runtime.trait_kind(name).is_some_and(|kind|view.me.sheet.traits().any(|(held,level)|held==kind&&level>0))
}

pub(super) fn bribe_value(view:&AgentView<'_>,content:&Content,amount:u32,purpose:&BribePurpose)->i32 {
    if nature(view,content,TraitName::Selfless)||nature(view,content,TraitName::Vain) {return -i32::from(content.tuning.proposal_threshold);}
    if let BribePurpose::FalseWitness {fact,value}=purpose {
        if *value<0||view.beliefs.of(fact).is_some_and(|held|held.value==*value) {return -i32::from(content.tuning.proposal_threshold);}
    }
    let victim=match purpose {BribePurpose::Silence {fact}|BribePurpose::FalseWitness {fact,..}=>Some(PlayerId(fact.a)),_=>None};
    let regard=victim.map_or(0,|person|a2_model::renown::name(content,person,view.beliefs.iter()).standing.max(0));
    let price=i32::from(content.crime.bribe_price)+regard;
    if i64::from(amount)<i64::from(price) {return -i32::from(content.tuning.proposal_threshold);}
    trait_value(view,content,TraitName::Greed)+score_input(i64::from(amount)-i64::from(price))
}

pub(super) fn duel_value(view:&AgentView<'_>,content:&Content,from:PlayerId,terms:DuelTerms)->i32 {
    let Some(other)=view.here.players.iter().find(|seen|seen.player==from) else {return -i32::from(content.tuning.proposal_threshold);};
    if i64::from(other.level)*1000>i64::from(view.me.level)*i64::from(content.violence.equal_strength) {return -i32::from(content.tuning.proposal_threshold);}
    let wronged=view.relationships.with(from).is_some_and(|tie|tie.affinity<0||tie.trust<0);
    if terms==DuelTerms::Death&&!wronged {return -i32::from(content.tuning.proposal_threshold);}
    trait_value(view,content,TraitName::Boldness)
}

pub(super) fn acts(view:&Deliberation<'_,'_>,content:&Content,acts:&mut Vec<Act>) {
    if acts.len()>=MAX_ACTS_PER_TURN||view.me.group.is_some()||view.me.party.is_some()||view.me.raid.is_some() {return;}
    let safe=content.locations[view.me.location.index()].safe;
    let evil=nature(view,content,TraitName::Evil);
    // An attack is considered only after a subjective exceptional cause is found.
    if !safe&&view.me.hp>0 {
        let attacked=content.runtime.fact(FactName::PlayerAttacked);
        let killed=content.runtime.fact(FactName::PlayerKilled);
        for other in &view.here.players {
            if other.level>view.me.level {continue;}
            let defense=view.beliefs.iter().any(|held|Some(held.fact.kind)==attacked&&held.value>0&&held.fact.a==view.me.id.0&&held.fact.b==other.player.0&&held.learned==now(view));
            let vengeance=view.beliefs.iter().any(|held|Some(held.fact.kind)==killed&&held.value>0&&held.fact.b==other.player.0&&view.relationships.with(PlayerId(held.fact.a)).is_some_and(|tie|tie.friend));
            let bounty=other.mark!=Mark::Clear&&view.here.crime.wanted.iter().any(|wanted|wanted.person==other.player&&wanted.bounty>0);
            let situation=if defense {Some(AttackSituation::Defense)} else if bounty {Some(AttackSituation::Bounty)} else if vengeance&&view.me.nerve.level>=content.agent_scoring.vengeance_nerve_level {Some(AttackSituation::Vengeance)} else if evil&&view.me.col<u32::from(content.crime.theft_col)&&other.level<view.me.level {Some(AttackSituation::Evil)} else {None};
            if let Some(situation)=situation {acts.push(Act::AttackPlayer {target:other.player,situation});return;}
        }
    }
    if view.here.crime.attempted_today {return;}
    // A posted accuser is a publicly named holder of testimony. The thief has
    // no access to unposted witnesses' private beliefs.
    if !view.commitments.iter().any(|promise|matches!(promise.proposal,Proposal::Bribe {..})&&matches!(promise.state,CommitmentState::Proposed|CommitmentState::Accepted|CommitmentState::Active)) {
        if let Some(posting)=view.here.crime.postings.iter().find(|posting|posting.person==view.me.id) {
            if let Some(to)=posting.accusers.iter().find(|accuser|view.here.players.iter().any(|seen|seen.player==**accuser)) {
                if let Some(held)=view.beliefs.iter().find(|held|Some(held.fact.kind)==content.runtime.fact(FactName::Deed)&&held.fact.a==view.me.id.0&&content.crime.accusation_deeds.contains(&DeedKindId(u16::try_from(held.fact.b).expect("deed IDs fit")))) {
                    let amount=u32::from(content.crime.bribe_price);
                    if amount>0&&view.me.col>=amount {acts.push(Act::Propose {to:*to,proposal:Proposal::Bribe {amount,purpose:BribePurpose::Silence {fact:held.fact},at:view.me.location,window:Window {start:now(view),end:now(view).plus_minutes(u32::from(content.tuning.max_episode_minutes))}},via:None});return;}
                }
            }
        }
    }
    if view.me.mark==Mark::Clear&&content.locations[view.me.location.index()].kind==a2_content::LocationKind::Town {
        if let Some(kind)=content.runtime.fact(FactName::Deed) {
            if let Some(held)=view.beliefs.iter().find(|held|held.fact.kind==kind&&held.fact.a!=view.me.id.0&&held.value>0&&!view.here.crime.accused.contains(&held.fact)&&u16::try_from(held.fact.b).ok().is_some_and(|id|content.crime.accusation_deeds.contains(&DeedKindId(id)))&&!view.here.crime.postings.iter().any(|posting|posting.person.0==held.fact.a)) {
                acts.push(Act::Accuse {person:PlayerId(held.fact.a),fact:held.fact});return;
            }
        }
    }
    if nature(view,content,TraitName::LightFingered)||evil&&view.me.col<u32::from(content.crime.theft_col) {
        if let Some(choice)=view.here.crime.thefts.iter().find(|choice|!matches!(choice.target,TheftTarget::Person(person) if view.relationships.with(person).is_some_and(|tie|tie.friend))) {
            acts.push(match choice.target {TheftTarget::Person(from)=>Act::Lift {from,goods:choice.goods.clone()},TheftTarget::Home(home)=>Act::Steal {target:StoreTarget::Home(home),goods:choice.goods.clone()},TheftTarget::Group(group)=>Act::Steal {target:StoreTarget::Group(group),goods:choice.goods.clone()}});return;
        }
    }
    let proud=nature(view,content,TraitName::Vain);
    if !view.commitments.iter().any(|promise|matches!(promise.proposal,Proposal::Duel {..})&&matches!(promise.state,CommitmentState::Proposed|CommitmentState::Accepted|CommitmentState::Active)) {
        if let Some(other)=view.here.players.iter().find(|seen|seen.level==view.me.level&&view.relationships.with(seen.player).is_some_and(|tie|tie.affinity<0&&tie.familiarity.get()>0)&&proud) {
            acts.push(Act::Propose {to:other.player,proposal:Proposal::Duel {terms:DuelTerms::FirstBlood,public:true,at:view.me.location,window:Window {start:now(view),end:now(view).plus_minutes(u32::from(content.tuning.max_episode_minutes))}},via:None});
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::fixtures;
    fn with_nature(content:&mut Content,name:&str)->TraitId {
        let kind=TraitId(u16::try_from(content.traits.len()).unwrap());
        content.traits.push(a2_content::TraitDef {family:a2_content::TraitFamily::Innate,..a2_content::TraitDef::axis(kind,name)});kind
    }
    #[test]
    fn ordinary_people_do_not_consider_theft_without_a_nature_or_extremity() {
        let mut content=fixtures::pack();let observation=fixtures::view();
        let view=fixtures::subjective(&observation,&mut content);let deliberation=Deliberation::new(&view,&content);let mut chosen=Vec::new();acts(&deliberation,&content,&mut chosen);
        assert!(chosen.is_empty());
    }
    #[test]
    fn a_light_fingered_choice_uses_only_the_visible_request_and_stops_after_a_theft() {
        let mut content=fixtures::pack();let kind=with_nature(&mut content,"light-fingered");
        let mut observation=fixtures::view();observation.me.sheet.traits.push(SheetTrait {kind,level:1});
        observation.here.crime.thefts.push(a2_protocol::TheftChoice {target:TheftTarget::Person(PlayerId(1)),goods:Bundle {goods:vec![Good::Col {amount:7}]}});
        let view=fixtures::subjective(&observation,&mut content);let deliberation=Deliberation::new(&view,&content);let mut chosen=Vec::new();acts(&deliberation,&content,&mut chosen);
        assert!(matches!(&chosen[..],[Act::Lift {from:PlayerId(1),goods}] if goods==&observation.here.crime.thefts[0].goods));
        observation.here.crime.attempted_today=true;
        let view=AgentView::from_observation(&observation);let deliberation=Deliberation::new(&view,&content);let mut chosen=Vec::new();acts(&deliberation,&content,&mut chosen);assert!(chosen.is_empty());
    }
    #[test]
    fn the_selfless_and_vain_do_not_sell_their_voice() {
        for name in ["selfless","vain"] {
            let mut content=fixtures::pack();let kind=with_nature(&mut content,name);let mut observation=fixtures::view();observation.me.sheet.traits.push(SheetTrait {kind,level:1});
            let view=fixtures::subjective(&observation,&mut content);
            assert!(bribe_value(&view,&content,10_000,&BribePurpose::Silence {fact:FactRef {kind:FactKindId(0),a:1,b:0}})<0);
        }
    }
    #[test]
    fn a_marked_person_uses_a_shown_exit_instead_of_retrying_a_closed_inn() {
        let mut content=fixtures::pack();let mut observation=fixtures::view();observation.me.mark=Mark::Orange;
        let view=fixtures::subjective(&observation,&mut content);let deliberation=Deliberation::new(&view,&content);
        assert_eq!(marked_action(&deliberation,&content,Action::Rest {hours:1}),Action::Travel {to:LocationId(1)});
        assert_eq!(marked_action(&deliberation,&content,Action::Treat {patient:PlayerId(0),care:Care::Own}),Action::Treat {patient:PlayerId(0),care:Care::Own});
    }
    #[test]
    fn refusing_a_much_stronger_duel_requires_no_hidden_opponent_build() {
        let mut content=fixtures::pack();content.violence.equal_strength=1500;let mut observation=fixtures::view();observation.here.players.push(PerceivedPlayer {rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,mark:Mark::Clear,group:None,nerve_band:0,asked_turnback:false,player:PlayerId(1),level:10,weapon:None,missing_parts:Vec::new(),party:None,raid:None,hurt:Default::default()});
        let view=fixtures::subjective(&observation,&mut content);
        assert!(duel_value(&view,&content,PlayerId(1),DuelTerms::FirstBlood)<0);
    }
}

// A visible cursor closes town services. Departure uses only shown routes; a
// barred or unaffordable gate is never chosen as a way to escape those costs.
pub(super) fn marked_action(view:&Deliberation<'_,'_>,content:&Content,action:Action)->Action {
    if view.me.mark==Mark::Clear||group_follower(view)||matches!(action,Action::Travel {to} if content.locations[to.index()].kind!=a2_content::LocationKind::Town)||matches!(action,Action::BattleMove {..}|Action::Treat {care:Care::Own,..}|Action::Treat {care:Care::Medic {..},..}) {return action;}
    let forbidden=content.locations[view.me.location.index()].kind==a2_content::LocationKind::Town||matches!(action,Action::Travel {to} if content.locations[to.index()].kind==a2_content::LocationKind::Town);
    if !forbidden {return action;}
    view.here.routes.iter().filter(|route|content.locations[route.to.index()].kind!=a2_content::LocationKind::Town&&route.fee<=view.me.col).min_by_key(|route|(route.minutes,route.to)).map_or(Action::Wait {minutes:content.tuning.max_episode_minutes},|route|Action::Travel {to:route.to})
}

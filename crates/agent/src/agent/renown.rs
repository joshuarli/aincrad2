//! Criminal choices use held testimony, visible marks and one's own nature.
use super::*;
use a2_model::theft;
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
    let regard=victim.map_or(0,|person|a2_model::renown::held(content,person,&view.beliefs).standing.max(0));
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

/// A thief lifts from the non-friend in sight whose weighing scores highest (a grudge, a purse that looks
/// full, someone unlikely to notice, few eyes on them), reaching for the col their own need and that
/// purse suggest; ties go to the lower ID. With nobody to lift from, they take from a store they may
/// enter, the first one listed.
fn theft_act(view:&Deliberation<'_,'_>,content:&Content)->Option<Act> {
    let seen:&AgentView<'_>=view;
    let target=seen.here.players.iter().filter(|other|!seen.relationships.is_friend(other.player))
        .map(|other|(theft::weigh(content,&theft::sight(seen,content,other)),other.player))
        .max_by(|(first,first_id),(second,second_id)|first.score.cmp(&second.score).then(second_id.cmp(first_id)));
    if let Some((weighing,from))=target {return Some(Act::Lift {from,goods:Bundle {goods:vec![Good::Col {amount:weighing.ask}]}});}
    seen.here.crime.thefts.iter().find_map(|choice|match choice.target {
        TheftTarget::Home(home)=>Some(Act::Steal {target:StoreTarget::Home(home),goods:Bundle {goods:vec![choice.good.clone()]}}),
        TheftTarget::Group(group)=>Some(Act::Steal {target:StoreTarget::Group(group),goods:Bundle {goods:vec![choice.good.clone()]}}),
        TheftTarget::Person(_)=>None,
    })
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
            let defense=attacked.is_some_and(|kind|view.beliefs.of_subject(kind,view.me.id.0).any(|held|held.value>0&&held.fact.b==other.player.0&&held.learned==now(view)));
            let vengeance=killed.is_some_and(|kind|view.beliefs.of_kind(kind).any(|held|held.value>0&&held.fact.b==other.player.0&&view.relationships.with(PlayerId(held.fact.a)).is_some_and(|tie|tie.friend)));
            let bounty=other.mark!=Mark::Clear&&view.here.crime.wanted.iter().any(|wanted|wanted.person==other.player&&wanted.bounty>0);
            let situation=if defense {Some(AttackSituation::Defense)} else if bounty {Some(AttackSituation::Bounty)} else if vengeance&&view.me.nerve.level>=content.agent_scoring.vengeance_nerve_level {Some(AttackSituation::Vengeance)} else if evil&&!view.here.crime.attempted_today&&view.me.col<u32::from(content.crime.theft_col)&&other.level<view.me.level {Some(AttackSituation::Evil)} else {None};
            if let Some(situation)=situation {acts.push(Act::AttackPlayer {target:other.player,situation});return;}
        }
    }
    if view.here.crime.attempted_today {return;}
    // A posted accuser is a publicly named holder of testimony. The thief has
    // no access to unposted witnesses' private beliefs.
    if !view.commitments.iter().any(|promise|matches!(promise.proposal,Proposal::Bribe {..})&&matches!(promise.state,CommitmentState::Proposed|CommitmentState::Accepted|CommitmentState::Active)) {
        if let Some(posting)=view.here.crime.postings.iter().find(|posting|posting.person==view.me.id) {
            if let Some(to)=posting.accusers.iter().find(|accuser|view.here.players.iter().any(|seen|seen.player==**accuser)) {
                if let Some(held)=content.runtime.fact(FactName::Deed).and_then(|kind|view.beliefs.of_subject(kind,view.me.id.0).find(|held|content.crime.accusation_deeds.contains(&DeedKindId(u16::try_from(held.fact.b).expect("deed IDs fit"))))) {
                    let amount=u32::from(content.crime.bribe_price);
                    if amount>0&&view.me.col>=amount {acts.push(Act::Propose {to:*to,proposal:Proposal::Bribe {amount,purpose:BribePurpose::Silence {fact:held.fact},at:view.me.location,window:Window {start:now(view),end:now(view).plus_minutes(u32::from(content.tuning.max_episode_minutes))}},via:None});return;}
                }
            }
        }
    }
    if view.me.mark==Mark::Clear&&content.locations[view.me.location.index()].kind==a2_content::LocationKind::Town {
        if let Some(kind)=content.runtime.fact(FactName::Deed) {
            if let Some(held)=view.beliefs.of_kind(kind).find(|held|held.fact.a!=view.me.id.0&&held.value>0&&!view.here.crime.accused.contains(&held.fact)&&u16::try_from(held.fact.b).ok().is_some_and(|id|content.crime.accusation_deeds.contains(&DeedKindId(id)))&&!view.here.crime.postings.iter().any(|posting|posting.person.0==held.fact.a)) {
                acts.push(Act::Accuse {person:PlayerId(held.fact.a),fact:held.fact});return;
            }
        }
    }
    if nature(view,content,TraitName::LightFingered)||evil&&view.me.col<u32::from(content.crime.theft_col) {
        if let Some(act)=theft_act(view,content) {acts.push(act);return;}
    }
    let proud=nature(view,content,TraitName::Vain);
    if !view.commitments.iter().any(|promise|matches!(promise.proposal,Proposal::Duel {..})&&matches!(promise.state,CommitmentState::Proposed|CommitmentState::Accepted|CommitmentState::Active)) {
        let dueled_lately=|other:PlayerId|view.commitments.iter().any(|promise|matches!(promise.proposal,Proposal::Duel {..})&&(promise.proposer==other||promise.recipient==other)
            &&promise.window.as_ref().is_some_and(|window|window.end.plus_minutes(MINUTES_PER_DAY)>now(view)));
        if let Some(other)=view.here.players.iter().find(|seen|seen.level==view.me.level&&view.relationships.with(seen.player).is_some_and(|tie|tie.affinity<0&&tie.familiarity.get()>0)&&proud&&!dueled_lately(seen.player)) {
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
    fn present(id:u32,level:u8)->PerceivedPlayer {
        PerceivedPlayer {joining_party:None,rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,mark:Mark::Clear,group:None,nerve_band:0,asked_turnback:false,player:PlayerId(id),level,weapon:None,missing_parts:Vec::new(),party:None,raid:None,hurt:Default::default()}
    }
    fn tie(id:u32,affinity:i16,friend:bool)->RelationshipStatus {
        RelationshipStatus {reliability:[0;4],routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:PlayerId(id),affinity,trust:0,respect:0,familiarity:Permille::ONE,friend,memories:Vec::new(),seen:None,dead:false,occupation:None}
    }
    fn thief_pack()->(Content,TraitId) {
        let mut content=fixtures::pack();let kind=with_nature(&mut content,"light-fingered");
        let rules=&mut content.crime;
        rules.theft_col=20;rules.theft_weight_resentment=1000;rules.theft_weight_purse=600;rules.theft_weight_unnoticed=300;rules.theft_weight_alone=400;
        rules.theft_purse_per_level=10;rules.theft_purse_kit_share=300;rules.theft_purse_scale=400;rules.theft_level_edge=100;
        rules.theft_take_share=250;rules.theft_need_share=500;rules.theft_need_col=200;rules.theft_take_cap=150;
        (content,kind)
    }
    fn chosen(content:&Content,observation:&Observation)->Vec<Act> {
        let view=AgentView::from_observation(observation);let deliberation=Deliberation::new(&view,content);let mut chosen=Vec::new();acts(&deliberation,content,&mut chosen);chosen
    }
    #[test]
    fn a_light_fingered_thief_lifts_from_whom_they_hold_a_grudge_against_and_stops_after_a_theft() {
        let (mut content,kind)=thief_pack();
        let mut observation=fixtures::view();observation.me.sheet.traits.push(SheetTrait {kind,level:1});
        // Person 1 has the lower ID and looks as full a purse; person 2 is the one the thief resents.
        observation.here.players=vec![present(1,5),present(2,5)];
        observation.relationships=vec![tie(2,-800,false)];
        fixtures::subjective(&observation,&mut content);
        assert!(matches!(&chosen(&content,&observation)[..],[Act::Lift {from:PlayerId(2),..}]));
        observation.here.crime.attempted_today=true;assert!(chosen(&content,&observation).is_empty());
    }
    #[test]
    fn an_evil_person_short_of_col_strikes_a_weaker_one_once_a_day() {
        let mut content=fixtures::pack();let kind=with_nature(&mut content,"evil");content.crime.theft_col=20;
        let mut observation=fixtures::view();observation.me.sheet.traits.push(SheetTrait {kind,level:1});
        observation.me.col=0;observation.me.location=LocationId(1);observation.here.location=LocationId(1);
        observation.here.players=vec![present(1,2)];
        fixtures::subjective(&observation,&mut content);
        assert!(matches!(&chosen(&content,&observation)[..],[Act::AttackPlayer {target:PlayerId(1),situation:AttackSituation::Evil}]));
        observation.here.crime.attempted_today=true;assert!(chosen(&content,&observation).is_empty());
    }
    #[test]
    fn a_thief_never_lifts_from_a_friend_and_ties_go_to_the_lower_id() {
        let (mut content,kind)=thief_pack();
        let mut observation=fixtures::view();observation.me.sheet.traits.push(SheetTrait {kind,level:1});
        observation.here.players=vec![present(3,5),present(2,5),present(1,5)];
        observation.relationships=vec![tie(1,0,true)];
        fixtures::subjective(&observation,&mut content);
        assert!(matches!(&chosen(&content,&observation)[..],[Act::Lift {from:PlayerId(2),..}]));
    }
    #[test]
    fn what_a_thief_reaches_for_follows_the_purse_they_believe_and_their_own_need() {
        let (mut content,kind)=thief_pack();
        let mut observation=fixtures::view();observation.me.sheet.traits.push(SheetTrait {kind,level:1});
        observation.here.players=vec![present(1,20)];
        fixtures::subjective(&observation,&mut content);
        let reach=|observation:&Observation|match &chosen(&content,observation)[..] {[Act::Lift {goods,..}]=>goods.goods.clone(),other=>panic!("{other:?}")};
        observation.me.col=500;
        assert_eq!(reach(&observation),vec![Good::Col {amount:50}]);
        observation.me.col=0;
        assert_eq!(reach(&observation),vec![Good::Col {amount:150}]);
        observation.here.players=vec![present(1,2)];
        assert_eq!(reach(&observation),vec![Good::Col {amount:20}],"a poor-looking purse is still worth the least reach");
    }
    #[test]
    fn with_nobody_to_lift_from_a_thief_takes_from_a_store_they_may_enter() {
        let (mut content,kind)=thief_pack();
        let mut observation=fixtures::view();observation.me.sheet.traits.push(SheetTrait {kind,level:1});
        let goods=Bundle {goods:vec![Good::Col {amount:7}]};
        observation.here.crime.thefts.push(a2_protocol::TheftChoice {target:TheftTarget::Home(DwellingId(0)),good:Good::Col {amount:7}});
        fixtures::subjective(&observation,&mut content);
        assert!(matches!(&chosen(&content,&observation)[..],[Act::Steal {target:StoreTarget::Home(DwellingId(0)),goods:taken}] if taken==&goods));
    }
    #[test]
    fn a_vain_person_does_not_challenge_a_rival_again_while_their_last_duel_is_fresh() {
        let mut content=fixtures::pack();let kind=with_nature(&mut content,"vain");
        let mut observation=fixtures::view();observation.me.sheet.traits.push(SheetTrait {kind,level:1});
        observation.here.players=vec![present(1,observation.me.level)];observation.relationships=vec![tie(1,-300,false)];
        fixtures::subjective(&observation,&mut content);
        let challenges=|observation:&Observation|chosen(&content,observation).iter().any(|act|matches!(act,Act::Propose {to:PlayerId(1),proposal:Proposal::Duel {..},..}));
        assert!(challenges(&observation),"a disliked equal is called out");
        let now=a2_base::SimTime(u32::from(observation.time.day)*MINUTES_PER_DAY+u32::from(observation.time.minute_of_day));
        let fought=|end:a2_base::SimTime|CommitmentStatus {id:CommitmentId(0),proposer:observation.me.id,recipient:PlayerId(1),proposal:Proposal::Duel {terms:DuelTerms::FirstBlood,public:true,at:observation.me.location,window:Window {start:end,end}},state:CommitmentState::Kept,obligations:Vec::new(),offered_items:Vec::new(),window:Some(Window {start:end,end}),location:Some(observation.me.location)};
        let mut lately=observation.clone();lately.commitments=vec![fought(now)];
        assert!(!challenges(&lately),"not again while that duel is fresh");
        let mut long_ago=observation.clone();long_ago.time.day+=2;long_ago.commitments=vec![fought(now)];
        assert!(challenges(&long_ago),"a day later the quarrel may be taken up again");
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
        let mut content=fixtures::pack();content.violence.equal_strength=1500;let mut observation=fixtures::view();observation.here.players.push(PerceivedPlayer {joining_party:None,rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,mark:Mark::Clear,group:None,nerve_band:0,asked_turnback:false,player:PlayerId(1),level:10,weapon:None,missing_parts:Vec::new(),party:None,raid:None,hurt:Default::default()});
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

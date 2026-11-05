//! A member's attachment is derived from their own terms and held judgments.
use super::*;

fn weighted(value:i64,weight:i32)->i64 {mul_div(value,i64::from(weight),1000)}

// Fame is a signed judgment. A notorious name supplies no automatic admiration.
fn normalized(value:i64,scale:u32)->i64 {mul_div(value,1000,value.abs()+i64::from(scale))}

pub(super) fn value(view:&AgentView<'_>,content:&Content)->i32 {
    let Some(group)=&view.me.group else{return 0;};
    let scoring=&content.agent_scoring.guild_cohesion;
    let standing=&group.guild.standing;
    let institutional=i64::from(standing.total)-i64::from(standing.leader)-i64::from(standing.name);
    let leadership=group.leader.filter(|leader|*leader!=view.me.id).map_or(0,|leader| {
        let ties=view.relationships.with(leader).map_or(0,|edge|mul_div(i64::from(edge.affinity)+i64::from(edge.trust)+i64::from(edge.respect),1,2));
        let fame=a2_model::renown::held(content,leader,&view.beliefs);
        weighted(ties,scoring.leadership_weight)+weighted(normalized(i64::from(fame.standing),scoring.leader_fame_scale),scoring.leader_fame_weight)
    });
    let prestige=if group.guild.level>0 {normalized(i64::from(group.guild.prestige),scoring.prestige_scale)}else{0};
    let pride=mul_div(prestige,i64::from(trait_value(view,content,TraitName::Ambition)),1000);
    let total=weighted(institutional,scoring.standing_weight)+leadership
        +weighted(i64::from(trait_value(view,content,TraitName::Loyalty)),scoring.loyalty_weight)
        +weighted(i64::from(trait_value(view,content,TraitName::Sociability)),scoring.sociability_weight)
        +weighted(pride,scoring.pride_weight);
    i32::try_from(total.clamp(-i64::from(scoring.maximum),i64::from(scoring.maximum))).expect("bounded cohesion fits")
}

// Authority strengthens the leader's accepted objective only with their own
// guild cohort and a complete route held by that leader.
pub(super) fn raid_resolve(view:&Deliberation,content:&Content)->i32 {
    let Some(raid)=view.me.raid.as_ref().filter(|raid|raid.leader==view.me.id) else{return 0;};
    let boss=&content.bosses[raid.boss.index()];
    if content.is_retired(boss.id)||believes_fallen(view,content,boss.id)||u16::from(view.me.level)<super::routes::level_asked_of(view,content,boss) {return 0;}
    let Some(room)=location_selector(view,content,Selector::OwnRaidBossRoom) else{return 0;};
    if room!=view.me.location&&route(view,content,room).is_none() {return 0;}
    let guild=view.me.group.as_ref().filter(|group|group.guild.level>0&&raid.members.iter().filter(|member|group.members.contains(member)).count()>=2)
        .map_or(0,|_|i32::try_from(mul_div(i64::from(value(view,content)),i64::from(content.agent_scoring.guild_cohesion.leader_resolve_multiplier),1000)).expect("validated leadership score fits"));
    guild.max(i32::from(content.tuning.obligation_base))
}

// A transfer's prestige advantage requires both a seen badge and the holder's
// Registry copy. The offer says nothing about a future rank or unseen benefits.
pub(super) fn prestige_advantage(view:&AgentView<'_>,content:&Content,inviter:PlayerId)->i32 {
    let Some(own)=&view.me.group else{return 0;};
    let Some(candidate)=view.here.players.iter().find(|seen|seen.player==inviter).and_then(|seen|seen.group)
        .filter(|group|*group!=own.group).and_then(|group|view.me.registry.as_ref().and_then(|registry|registry.guilds.iter().find(|entry|entry.group==group))) else{return 0;};
    let current=if own.guild.level>0 {i64::from(own.guild.prestige)}else{0};
    let offered=i64::from(candidate.prestige);
    let scoring=&content.agent_scoring.guild_cohesion;
    let gap=mul_div(offered-current,1000,offered+current+i64::from(scoring.prestige_scale));
    let motivated=mul_div(gap,i64::from(trait_value(view,content,TraitName::Ambition)),1000);
    i32::try_from(weighted(motivated,scoring.prestige_ambition_weight)).expect("bounded prestige motivation fits")
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use super::super::fixtures::{pack,view,subjective,review};
    use a2_base::fixed::Curve;
    use a2_content::*;

    pub(in crate::agent) fn company()->GroupStatus {
        GroupStatus {group:GroupId(0),name:"Company".into(),leader:Some(PlayerId(1)),members:vec![PlayerId(0),PlayerId(1)],purse:0,dues:0,owed:0,loot:a2_base::GroupLoot::ByTurn,address:LocationId(0),loot_due:Vec::new(),store:Vec::new(),guild:GuildStatus {level:1,capacity:12,prestige:100_000_000,registration_shortfall:0,registration_members:5,registration_fee:600,rule:GuildRule::Founder,officers:Vec::new(),halls:Vec::new(),works:Vec::new(),standards:Vec::new(),standards_changed:None,squads:Vec::new(),combat_commands:Vec::new(),aim:None,probation_days:0,open_admission:true,shelter:false,red:false,rank:GuildRank::Member,attack_order:None,knowledge_day:u32::MAX,standing:GuildStanding::default(),backing:None,grievances:Vec::new(),meeting:None,stances:Vec::new(),pool_count:0,missed_fees:0,next_level_fee:None,next_level_mark:None}}
    }

    pub(in crate::agent) fn attached(actor:&mut Observation,content:&mut Content) {
        for name in ["loyalty","ambition"] {
            let kind=TraitId(u16::try_from(content.traits.len()).unwrap());
            content.traits.push(TraitDef::axis(kind,name));
            actor.mind.traits.push(TraitStatus {kind,value:Permille::ONE});
        }
        actor.me.group=Some(company());
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:PlayerId(1),affinity:600,trust:600,respect:600,familiarity:Permille::ONE,friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
    }

    #[test]
    fn prestige_and_held_leadership_make_a_member_harder_to_poach_but_grievances_can_win() {
        let mut content=pack();let mut actor=view();attached(&mut actor,&mut content);
        let score=|actor:&Observation,content:&mut Content| {let held=subjective(actor,content);value(&held,content)};
        let before=score(&actor,&mut content);
        actor.me.group.as_mut().unwrap().guild.prestige=0;
        assert!(score(&actor,&mut content)<before);
        actor.me.group.as_mut().unwrap().guild.prestige=100_000_000;
        actor.relationships[0].trust=-600;actor.relationships[0].respect=-600;
        assert!(score(&actor,&mut content)<before);
        actor.me.group.as_mut().unwrap().guild.standing=GuildStanding {legitimacy:0,dependency:0,coercion:0,outside_option:None,total:-10_000,grievances:-10_000,..Default::default()};
        assert!(score(&actor,&mut content)<0);
    }

    #[test]
    fn a_leaders_held_deeds_support_attachment_only_at_their_held_regard() {
        let mut content=pack();let mut actor=view();attached(&mut actor,&mut content);
        let kind=FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(FactKindDef {id:kind,name:"deed".into(),args:vec![FactType::Player,FactType::Deed],value:FactType::Yield,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:true,floor:0,cap:24});
        content.deeds.push(DeedDef {id:DeedKindId(0),name:"kept-word".into(),describe:"Kept their word.".into(),witness:DeedWitness::LocalAudience,unit:DeedUnit::Event,every:1,weight:60_000,regard:1000,news:Permille::ONE,decay_per_day:0});
        let score=|actor:&Observation,content:&mut Content| {let held=subjective(actor,content);value(&held,content)};
        let before=score(&actor,&mut content);
        actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind,a:1,b:0},value:1,confidence:Permille::ONE,source:BeliefSource::Told {source:PlayerId(2)},learned:SimTime::ZERO,last_confirmed:SimTime::ZERO,hops:1});
        actor.beliefs.sort_by_key(|belief|(belief.fact.kind,belief.fact.a,belief.fact.b));
        assert!(score(&actor,&mut content)>before);
        content.deeds[0].regard=-1000;
        assert!(score(&actor,&mut content)<before,"a loud ill-regarded name supplies no positive aura");
    }

    #[test]
    fn the_leader_of_any_formed_raid_prefers_it_while_the_boss_and_route_stand() {
        let mut content=pack();let mut actor=view();
        actor.mind=review(&actor,&content);
        content.bosses.push(BossDef {id:BossId(0),name:"boss".into(),location:LocationId(2),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:100,xp:0,col:0,field:false,raid_min_level:3,raid_min_size:2});
        content.methods[0].name="scout-boss-room".into();
        let curve=CurveId(u16::try_from(content.curves.len()).unwrap());
        content.curves.push(CurveDef {id:curve,name:"resolve".into(),curve:Curve::new(&[(-6000,-6000),(6000,6000)]).unwrap()});
        let consideration=ConsiderationId(u16::try_from(content.considerations.len()).unwrap());
        content.considerations.push(ConsiderationDef {id:consideration,name:"guild-raid-resolve".into(),input:"guild-raid-resolve".into(),argument:None,curve,weight:1000,says:String::new()});
        content.methods.push(MethodDef {id:MethodId(1),name:"continue-formed-raid".into(),goal:GoalKindId(0),min_minutes:60,considerations:vec![WeightedConsideration {consideration,gate:false}],steps:vec![StepDef {operator:StepOperator::Verb(VerbId(0)),selector:Some("own-raid-boss-room".into()),argument:None,until:None}],says:String::new()});
        content.goals[0].methods.push(MethodId(1));
        content.tuning.obligation_base=1500;
        actor.me.raid=Some(RaidStatus {id:RaidId(0),boss:BossId(0),leader:actor.me.id,members:vec![actor.me.id,PlayerId(1)],next_action:None});
        let candidates=|actor:&Observation,content:&mut Content| {let held=subjective(actor,content);method_candidates(&Deliberation::new(&held,content),content)};
        assert_eq!(candidates(&actor,&mut content).iter().find(|candidate|candidate.allowed).unwrap().id,1,"a mustered company's leader goes on to its boss");
        actor.me.raid.as_mut().unwrap().leader=PlayerId(1);
        assert_eq!(candidates(&actor,&mut content).iter().find(|candidate|candidate.allowed).unwrap().id,0,"a follower's own plan is not changed by the leader's resolve");
    }

    #[test]
    fn a_guild_raid_leader_prefers_its_known_objective_and_cannot_borrow_an_unknown_route() {
        let mut content=pack();let mut actor=view();attached(&mut actor,&mut content);
        actor.mind=review(&actor,&content);
        content.bosses.push(BossDef {id:BossId(0),name:"boss".into(),location:LocationId(2),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:100,xp:0,col:0,field:false,raid_min_level:3,raid_min_size:2});
        content.methods[0].name="scout-boss-room".into();
        let curve=CurveId(u16::try_from(content.curves.len()).unwrap());
        content.curves.push(CurveDef {id:curve,name:"resolve".into(),curve:Curve::new(&[(-6000,-6000),(6000,6000)]).unwrap()});
        let consideration=ConsiderationId(u16::try_from(content.considerations.len()).unwrap());
        content.considerations.push(ConsiderationDef {id:consideration,name:"guild-raid-resolve".into(),input:"guild-raid-resolve".into(),argument:None,curve,weight:1000,says:String::new()});
        content.methods.push(MethodDef {id:MethodId(1),name:"continue-formed-raid".into(),goal:GoalKindId(0),min_minutes:60,considerations:vec![WeightedConsideration {consideration,gate:false}],steps:vec![StepDef {operator:StepOperator::Verb(VerbId(0)),selector:Some("own-raid-boss-room".into()),argument:None,until:None}],says:String::new()});
        content.goals[0].methods.push(MethodId(1));
        actor.me.group.as_mut().unwrap().leader=Some(actor.me.id);
        actor.me.raid=Some(RaidStatus {id:RaidId(0),boss:BossId(0),leader:actor.me.id,members:vec![actor.me.id,PlayerId(1)],next_action:None});
        let candidates=|actor:&Observation,content:&mut Content| {let held=subjective(actor,content);method_candidates(&Deliberation::new(&held,content),content)};
        assert_eq!(candidates(&actor,&mut content).iter().find(|candidate|candidate.allowed).unwrap().id,1);
        actor.mind.intention.as_mut().unwrap().protected_until=SimTime::ZERO;
        actor.mind=review(&actor,&content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method,MethodId(1),"first selection uses the same resolve value as the candidate trace");
        let utility=actor.mind.intention.as_ref().unwrap().utility;
        actor.mind=review(&actor,&content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method,MethodId(1));
        assert_eq!(actor.mind.intention.as_ref().unwrap().utility,utility,"retained utility includes the same leadership resolve");
        actor.me.group.as_mut().unwrap().guild.level=0;
        let neutral=candidates(&actor,&mut content);
        assert_eq!(neutral.iter().find(|candidate|candidate.id==0).unwrap().utility,neutral.iter().find(|candidate|candidate.id==1).unwrap().utility,"a band leader gains no registered guild resolve");
        actor.me.group.as_mut().unwrap().guild.level=1;
        actor.me.raid.as_mut().unwrap().leader=PlayerId(1);
        assert_eq!(candidates(&actor,&mut content)[0].id,0,"followers get no leader resolve boost");
        actor.me.raid.as_mut().unwrap().leader=actor.me.id;
        actor.me.group.as_mut().unwrap().members=vec![actor.me.id];
        assert_eq!(candidates(&actor,&mut content)[0].id,0,"an outsider cohort supplies no guild authority");
        actor.me.group.as_mut().unwrap().members.push(PlayerId(1));
        actor.map.ways.clear();actor.here.routes.retain(|way|way.to!=LocationId(2));actor.beliefs.retain(|belief|belief.fact.kind!=FactKindId(2));
        assert_eq!(candidates(&actor,&mut content).iter().find(|candidate|candidate.allowed).unwrap().id,0);
    }
}

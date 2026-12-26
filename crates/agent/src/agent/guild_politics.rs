//! A member weighs only their own standing, agreements and held relationships.
use a2_base::ids::*;
use a2_content::{Content,runtime::{FactName,TraitName}};
use a2_model::view::AgentView;
use a2_protocol::{Act,CommitmentState,GuildRank,GuildRule,GuildStance,GroupLeaveReason,Proposal,MAX_ACTS_PER_TURN};
use super::{Deliberation,now,trait_value,social::can_propose};

fn regard(view:&AgentView<'_>,person:PlayerId)->i32 {
    view.relationships.with(person).map_or(0,|edge|i32::from(edge.affinity)+i32::from(edge.trust))
}

pub(super) fn social_stance_value(view:&AgentView<'_>,content:&Content,person:PlayerId)->i32 {
    let Some(own)=&view.me.group else{return 0;};
    let other=view.here.players.iter().find(|seen|seen.player==person).and_then(|seen|seen.group)
        .or_else(||view.me.registry.as_ref().and_then(|registry|registry.guilds.iter().find(|entry|entry.leader==Some(person)).map(|entry|entry.group)));
    let Some(relation)=other.and_then(|other|own.guild.stances.iter().find(|relation|relation.group==other&&relation.until>now(view))) else{return 0;};
    match relation.stance {GuildStance::Feud=>-i32::from(content.guilds.member_weight),GuildStance::Pact|GuildStance::Merger=>i32::from(content.guilds.member_weight),GuildStance::Neutral=>0}
}

pub(super) fn local_expedition(view: &Deliberation, content: &Content, acts: &[Act]) -> Option<Act> {
    let group = view.me.group.as_ref()?;
    if group.leader != Some(view.me.id) || group.guild.level == 0 || view.me.party.is_some() || view.me.raid.is_some()
        || !content.locations[view.me.location.index()].safe || content.tuning.raid_notice_minutes == 0
        || view.commitments.iter().any(|c| matches!(c.proposal, Proposal::RaidSignup { .. })
            && matches!(c.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active))
        || acts.len() >= MAX_ACTS_PER_TURN || super::cohesion::value(view, content) <= 0
        || acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::RaidSignup { .. }, .. })) {
        return None;
    }
    let boss = super::routes::raid_target(view, content)?;
    if group.guild.aim.as_ref().is_some_and(|aim| *aim != a2_protocol::GuildAim::Boss(boss)) {
        return None;
    }
    let target = &content.bosses[boss.index()];
    let level = super::routes::level_asked_of(view, content, target);
    let needed = usize::from(target.raid_min_size).saturating_sub(1);
    let recruits = view.here.players.iter().filter(|seen| {
        seen.player != view.me.id && seen.raid.is_none() && u16::from(seen.level) >= level
            && seen.nerve_band < 2 && group.members.contains(&seen.player)
            && view.relationships.with(seen.player).is_none_or(|edge| !edge.dead && edge.trust >= 0)
    });
    if needed == 0 || recruits.take(needed).count() < needed { return None; }
    let call = super::routes::raid_announcement(view, content, boss);
    super::actions::offer_respects_resources(view, content, &call, acts).then_some(call)
}

pub(super) fn local_signup(view: &Deliberation, content: &Content, acts: &[Act]) -> Option<Act> {
    let group = view.me.group.as_ref()?;
    if group.guild.level == 0 || view.me.party.is_some() || acts.len() >= MAX_ACTS_PER_TURN { return None; }
    let (boss, to, at) = super::routes::joinable_raid(view, content)?;
    if at != view.me.location || !group.members.contains(&to) || !view.here.players.iter().any(|p| p.player == to) {
        return None;
    }
    volunteer(view, content, acts, boss, to)
}

fn volunteer(view: &Deliberation, content: &Content, acts: &[Act], boss: BossId, to: PlayerId) -> Option<Act> {
    let signup = Act::Propose { to, proposal: Proposal::RaidSignup { boss }, via: None };
    (u16::from(view.me.level) >= super::routes::level_asked_of(view, content, &content.bosses[boss.index()])
        && view.me.nerve.level < 4 && !super::actions::needs_recovery(view, content)
        && super::cohesion::value(view, content) > 0
        && super::actions::offer_respects_resources(view, content, &signup, acts)).then_some(signup)
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille,SimTime};
    use a2_protocol::*;
    use super::super::fixtures::{pack,view,subjective};

    fn group()->GroupStatus {
        GroupStatus {group:GroupId(0),name:"Company".into(),leader:Some(PlayerId(1)),members:vec![PlayerId(0),PlayerId(1),PlayerId(2)],purse:0,dues:1,owed:0,loot:a2_base::GroupLoot::ByTurn,address:LocationId(0),loot_due:Vec::new(),store:Vec::new(),guild:GuildStatus {level:4,capacity:40,prestige:10,registration_shortfall:0,registration_members:5,registration_fee:0,rule:GuildRule::Assembly,officers:Vec::new(),halls:Vec::new(),works:Vec::new(),standards:Vec::new(),standards_changed:None,squads:Vec::new(),combat_commands:Vec::new(),aim:None,probation_days:0,open_admission:true,shelter:false,red:false,rank:GuildRank::Member,attack_order:None,knowledge_day:u32::MAX,standing:GuildStanding::default(),backing:None,grievances:Vec::new(),meeting:None,stances:Vec::new(),pool_count:0,missed_fees:0,next_level_fee:None,next_level_mark:None}}
    }
    fn relationship(player:PlayerId,affinity:i16)->RelationshipStatus {RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player,affinity,trust:100,respect:0,familiarity:Permille::ONE,friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()}}

    #[test]
    fn known_outside_opportunity_releases_dependency_and_coercion_remains_a_separate_reason() {
        let mut content=pack();content.guilds.leave_standing=-1;
        for (dependency,coercion,leaves) in [(10,0,false),(0,10,false),(0,0,true)] {let mut actor=view();let mut company=group();company.guild.standing.total=-1000;company.guild.standing.dependency=dependency;company.guild.standing.coercion=coercion;company.guild.standing.outside_option=if dependency==0 {Some(LocationId(1))}else{None};actor.me.group=Some(company);actor.mind.traits.clear();
            let observed=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&observed,&content),&content,&mut chosen);assert_eq!(chosen.iter().any(|act|matches!(act,Act::LeaveGroup {..})),leaves);
        }
    }
    #[test]
    fn credible_accepted_pledges_change_participation_while_unseen_pledges_cannot() {
        let mut content=pack();let mut actor=view();actor.me.group=Some(group());
        let observed=subjective(&actor,&mut content);let mut before=Vec::new();acts(&Deliberation::new(&observed,&content),&content,&mut before);assert!(!before.iter().any(|act|matches!(act,Act::CallMeeting {..})));
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:actor.me.id,recipient:PlayerId(2),proposal:Proposal::GuildBacking {challenger:actor.me.id,bribe:0},state:CommitmentState::Accepted,obligations:Vec::new(),offered_items:Vec::new(),window:None,location:None});
        let observed=subjective(&actor,&mut content);let mut after=Vec::new();acts(&Deliberation::new(&observed,&content),&content,&mut after);assert!(after.iter().any(|act|matches!(act,Act::CallMeeting {challenger} if *challenger==actor.me.id)));
    }

    #[test]
    fn a_vote_uses_own_backing_and_never_another_members_standing() {
        let mut content=pack();let mut actor=view();let mut company=group();company.guild.backing=Some(PlayerId(2));company.guild.meeting=Some(GuildMeeting {proposed_rule:None,challenger:PlayerId(2),opened:SimTime::ZERO,until:SimTime(60),votes:Vec::new()});actor.me.group=Some(company);
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert_eq!(chosen,vec![Act::GuildVote {support:true}]);
    }

    #[test]
    fn refused_plot_knowledge_allows_the_leader_to_dismiss_a_distrusted_plotter() {
        let mut content=pack();let mut actor=view();let mut company=group();company.leader=Some(actor.me.id);company.guild.rank=GuildRank::Leader;actor.me.group=Some(company);actor.relationships.push(relationship(PlayerId(2),-500));
        let kind=FactKindId(u16::try_from(content.facts.len()).unwrap());content.facts.push(a2_content::FactKindDef {id:kind,name:"plot".into(),args:vec![a2_content::FactType::Group,a2_content::FactType::Player],value:a2_content::FactType::Bool,secrecy:Permille::ONE,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:true,floor:0,cap:16});
        actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind,a:0,b:2},value:1,confidence:Permille::ONE,source:BeliefSource::Told {source:PlayerId(1)},learned:SimTime::ZERO,last_confirmed:SimTime::ZERO,hops:1});actor.beliefs.sort_by_key(|belief|(belief.fact.kind,belief.fact.a,belief.fact.b));
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert_eq!(chosen,vec![Act::LetGo {member:PlayerId(2)}]);
    }

    #[test]
    fn a_held_attack_on_the_guild_drives_a_feud_without_hidden_membership() {
        let mut content=pack();let mut actor=view();let mut company=group();company.leader=Some(actor.me.id);actor.me.group=Some(company);
        let kind=FactKindId(u16::try_from(content.facts.len()).unwrap());content.facts.push(a2_content::FactKindDef {id:kind,name:"guild-attacked".into(),args:vec![a2_content::FactType::Group,a2_content::FactType::Group],value:a2_content::FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:true,floor:0,cap:24});
        actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind,a:0,b:1},value:1,confidence:Permille::ONE,source:BeliefSource::Told {source:PlayerId(2)},learned:SimTime::ZERO,last_confirmed:SimTime::ZERO,hops:1});actor.beliefs.sort_by_key(|belief|(belief.fact.kind,belief.fact.a,belief.fact.b));
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert_eq!(chosen,vec![Act::SetStance {group:GroupId(1),stance:GuildStance::Feud,until:SimTime(7*a2_base::time::MINUTES_PER_DAY)}]);
        content.agent_scoring.guild_offer_days=3;
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert_eq!(chosen,vec![Act::SetStance {group:GroupId(1),stance:GuildStance::Feud,until:SimTime(3*a2_base::time::MINUTES_PER_DAY)}]);
    }

    #[test]
    fn local_expedition_requires_a_visible_quorum_and_a_known_route() {
        let (mut content, mut actor) = super::super::fixtures::raid_planning_fixture();
        super::super::cohesion::tests::attached(&mut actor, &mut content);
        content.bosses[0].raid_min_size = 2;
        content.tuning.raid_notice_minutes = 120;
        content.resolve_runtime().unwrap();
        let group = actor.me.group.as_mut().unwrap();
        group.leader = Some(actor.me.id);
        group.guild.rank = GuildRank::Leader;
        actor.beliefs.retain(|belief| belief.fact.kind.0 < 3);
        let choose = |actor: &Observation, acts: &[Act]| {
            let held = AgentView::from_observation(actor);
            local_expedition(&Deliberation::new(&held, &content), &content, acts)
        };
        let call = choose(&actor, &[]).unwrap();
        assert!(matches!(call, Act::AnnounceRaid { boss: BossId(0), at: LocationId(0), .. }));
        assert_eq!(choose(&actor, &[call]), None);
        for change in [
            (|a: &mut Observation| a.here.players.clear()) as fn(&mut Observation),
            |a| a.here.players[0].level = 7,
            |a| a.here.routes.clear(),
            |a| a.me.group.as_mut().unwrap().leader = Some(PlayerId(1)),
            |a| a.me.group.as_mut().unwrap().guild.aim = Some(GuildAim::Purse(100)),
            |a| a.me.nerve.level = 4,
        ] {
            let mut blocked = actor.clone();
            change(&mut blocked);
            assert_eq!(choose(&blocked, &[]), None);
        }
    }

    #[test]
    fn guildmates_can_volunteer_for_a_reachable_call_without_an_alliance() {
        let (mut content, mut actor) = super::super::fixtures::raid_planning_fixture();
        super::super::cohesion::tests::attached(&mut actor, &mut content);
        content.bands.names.push("Company".into());
        content.resolve_runtime().unwrap();
        actor.relationships[0].friend = false;
        let signup = Act::Propose { to: PlayerId(1), proposal: Proposal::RaidSignup { boss: BossId(0) }, via: None };
        let choose = |actor: &Observation, mut chosen: Vec<Act>| {
            let held = AgentView::from_observation(actor);
            acts(&Deliberation::new(&held, &content), &content, &mut chosen);
            chosen
        };
        assert_eq!(choose(&actor, vec![]), vec![signup.clone()]);
        assert_eq!(choose(&actor, vec![signup.clone()]), vec![signup.clone()]);
        let held = AgentView::from_observation(&actor);
        let offered = Act::Propose { to: PlayerId(1), proposal: Proposal::RaidSignup { boss: BossId(0) }, via: Some(StoryletId(0)) };
        let turn = super::super::actions::finish_turn(&Deliberation::new(&held, &content), &content,
            vec![offered], Action::Wait { minutes: 10 });
        assert_eq!(turn.acts, vec![signup.clone()]);
        for change in [
            (|a: &mut Observation| a.me.level = 7) as fn(&mut Observation),
            |a| a.me.nerve.level = 4,
            |a| a.me.hp = 1,
            |a| a.here.players.clear(),
            |a| a.relationships[0].trust = -100,
            |a| a.me.group.as_mut().unwrap().guild.standing.total = -10_000,
            |a| a.me.group.as_mut().unwrap().members.clear(),
        ] {
            let mut blocked = actor.clone();
            change(&mut blocked);
            assert!(!choose(&blocked, vec![]).contains(&signup));
        }
    }

    #[test]
    fn native_pacts_use_the_posted_leader_and_a_held_friendship() {
        let mut content=pack();let mut actor=view();let mut company=group();company.leader=Some(actor.me.id);company.guild.rank=GuildRank::Leader;actor.me.group=Some(company);actor.relationships.push(relationship(PlayerId(3),500));
        actor.me.registry=Some(RegistryStatus {reviews:Vec::new(),day:0,names:Vec::new(),guilds:vec![GuildRegistryEntry {leader:Some(PlayerId(3)),group:GroupId(1),name:"Partner".into(),level:4,prestige:20,red:false}].into()});
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,player:PlayerId(3),level:3,weapon:None,party:None,raid:None,group:Some(GroupId(1)),missing_parts:Vec::new(),hurt:Default::default(),nerve_band:0,asked_turnback:false});
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert_eq!(chosen,vec![Act::Propose {to:PlayerId(3),proposal:Proposal::GuildPact {group:GroupId(1),until:SimTime(7*a2_base::time::MINUTES_PER_DAY)},via:None}]);
        content.agent_scoring.guild_offer_days=3;
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert_eq!(chosen,vec![Act::Propose {to:PlayerId(3),proposal:Proposal::GuildPact {group:GroupId(1),until:SimTime(3*a2_base::time::MINUTES_PER_DAY)},via:None}]);
    }

    #[test]
    fn low_own_standing_makes_a_known_challengers_offer_more_attractive() {
        let content=pack();let mut actor=view();actor.me.group=Some(group());actor.relationships.push(relationship(PlayerId(2),200));
        let proposal=Proposal::GuildBacking {challenger:PlayerId(2),bribe:0};let before=proposal_value(&AgentView::from_observation(&actor),&content,&proposal).unwrap();
        actor.me.group.as_mut().unwrap().guild.standing.total=-300;
        assert_eq!(proposal_value(&AgentView::from_observation(&actor),&content,&proposal),Some(before+300));
    }

    #[test]
    fn declining_a_plot_can_tell_the_preferred_leader_in_the_same_turn() {
        let mut content=pack();let mut actor=view();actor.me.group=Some(group());actor.relationships=vec![relationship(PlayerId(1),500),relationship(PlayerId(2),-500)];
        let kind=FactKindId(u16::try_from(content.facts.len()).unwrap());content.facts.push(a2_content::FactKindDef {id:kind,name:"plot".into(),args:vec![a2_content::FactType::Group,a2_content::FactType::Player],value:a2_content::FactType::Bool,secrecy:Permille::ONE,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:true,floor:0,cap:16});
        let fact=FactRef {kind,a:0,b:2};actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:fact.clone(),value:1,confidence:Permille::ONE,source:BeliefSource::Observed,learned:SimTime::ZERO,last_confirmed:SimTime::ZERO,hops:0});actor.beliefs.sort_by_key(|belief|(belief.fact.kind,belief.fact.a,belief.fact.b));
        let message=MessageId(0);actor.inbox.push(InboxMessage {id:message,from:PlayerId(2),time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::GuildBacking {challenger:PlayerId(2),bribe:0}),via:None,appeal:0});
        let held=subjective(&actor,&mut content);let mut chosen=vec![Act::Reply {message,accept:false}];acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert_eq!(chosen,vec![Act::Reply {message,accept:false},Act::Tell {to:PlayerId(1),facts:vec![Assertion {cite_source:true,fact,value:None}],incidents:Vec::new(),via:None}]);
    }
}

pub(super) fn proposal_value(view:&AgentView<'_>,content:&Content,proposal:&Proposal)->Option<i32> {
    let group=view.me.group.as_ref()?;
    match proposal {
        Proposal::GuildBacking {challenger,bribe}=> {
            let money=a2_base::fixed::mul_div(i64::from(*bribe),1000,(i64::from(view.me.col)+i64::from(*bribe)).max(1));
            Some(-i32::from(group.guild.standing.total)+regard(view,*challenger)-group.leader.map_or(0,|leader|regard(view,leader))+i32::try_from(money).expect("wealth share fits"))
        },
        Proposal::GuildPact {..}=>Some(trait_value(view,content,TraitName::Sociability)+i32::from(group.guild.standing.total)),
        Proposal::GuildMerger {..}=>Some(trait_value(view,content,TraitName::Sociability)-i32::from(group.guild.standing.total)),
        _=>None,
    }
}

pub(super) fn acts(view:&Deliberation,content:&Content,acts:&mut Vec<Act>) {
    if acts.len()>=MAX_ACTS_PER_TURN||acts.iter().any(|act|matches!(act,Act::LeaveGroup {..}|Act::LetGo {..}|Act::CallMeeting {..}|Act::GuildVote {..}|Act::GuildSchism {..})) {return;}
    let Some(group)=view.me.group.as_ref().filter(|group|group.guild.level>0) else{return;};
    let guild=&group.guild;
    if let Some(leader)=group.leader.filter(|leader|*leader!=view.me.id)
        &&let Some(kind)=content.runtime.fact(FactName::Plot)
        &&(view.here.players.iter().any(|seen|seen.player==leader)||view.relationships.is_friend(leader)) {
        let plot=acts.iter().filter_map(|act|if let Act::Reply {message,accept:false}=act {view.inbox.iter().find(|held|held.id==*message)}else{None})
            .filter_map(|message|if let a2_protocol::MessageContent::Proposal(Proposal::GuildBacking {challenger,..})=message.content {Some(challenger)}else{None})
            .filter(|challenger|regard(view,leader)>regard(view,*challenger))
            .filter_map(|challenger|view.beliefs.outline_of(&a2_protocol::FactRef {kind,a:group.group.0,b:challenger.0}).filter(|belief|belief.value>0&&belief.confidence.get()>=content.tuning.assumption_confidence)).min_by_key(|belief|belief.fact.b);
        if let Some(plot)=plot {acts.push(Act::Tell {to:leader,facts:vec![a2_protocol::Assertion {cite_source:true,fact:plot.fact,value:None}],incidents:Vec::new(),via:None});return;}
    }
    if let Some(meeting)=guild.meeting.as_ref().filter(|meeting|now(view)<meeting.until) {
        let eligible=match guild.rule {GuildRule::Council=>guild.officers.iter().any(|officer|officer.person==view.me.id),GuildRule::Assembly=>guild.rank!=GuildRank::Recruit,_=>false};
        if eligible&&!meeting.votes.iter().any(|vote|vote.0==view.me.id) {
            let support=guild.backing==Some(meeting.challenger)||meeting.challenger==view.me.id
                ||regard(view,meeting.challenger)-group.leader.map_or(0,|leader|regard(view,leader))>i32::from(guild.standing.total);
            acts.push(Act::GuildVote {support});return;
        }
    }
    if let Some((boss,to,_))=super::routes::joinable_raid(view,content)
        &&u16::from(view.me.level)>=super::routes::level_asked_of(view,content,&content.bosses[boss.index()])&&view.me.nerve.level<4
        &&(view.here.players.iter().any(|seen|seen.player==to)||view.relationships.is_friend(to))
        && !acts.iter().any(|act| matches!(act, Act::AnnounceRaid {..} | Act::Propose {proposal:Proposal::RaidSignup {..},..})) {
        let allied = view.me.registry.as_ref().is_some_and(|registry|registry.guilds.iter().any(|entry|entry.leader==Some(to)&&guild.stances.iter().any(|relation|relation.group==entry.group&&relation.stance==GuildStance::Pact&&relation.until>now(view))));
        if allied {
            acts.push(Act::Propose {to,proposal:Proposal::RaidSignup {boss},via:None});
            return;
        }
        if group.members.contains(&to) && let Some(signup) = volunteer(view, content, acts, boss, to) {
            acts.push(signup);
            return;
        }
    }
    if group.leader==Some(view.me.id) {
        if guild.level>=4&&let Some(kind)=content.runtime.fact(FactName::GuildAttacked) {
            let aggressor=view.beliefs.iter().filter(|belief|belief.fact.kind==kind&&belief.fact.a==group.group.0&&belief.value>0&&belief.confidence.get()>=content.tuning.assumption_confidence)
                .map(|belief|a2_base::ids::GroupId(belief.fact.b)).filter(|other|*other!=group.group&&!guild.stances.iter().any(|relation|relation.group==*other&&relation.until>now(view))).min();
            if let Some(group)=aggressor {acts.push(Act::SetStance {group,stance:GuildStance::Feud,until:now(view).plus_minutes(u32::from(content.agent_scoring.guild_offer_days)*a2_base::time::MINUTES_PER_DAY)});return;}
        }
        if let Some(kind)=content.runtime.fact(FactName::Plot) {
            let plotter=view.beliefs.iter().filter(|belief|belief.fact.kind==kind&&belief.fact.a==group.group.0&&belief.value>0)
                .map(|belief|PlayerId(belief.fact.b)).filter(|plotter|*plotter!=view.me.id&&group.members.contains(plotter)&&regard(view,*plotter)<0).min();
            if let Some(member)=plotter {acts.push(Act::LetGo {member});return;}
        }
        for relation in guild.stances.iter().filter(|relation|relation.stance==GuildStance::Merger&&relation.until>now(view)) {
            let proposal=Proposal::GuildMerger {group:group.group};
            if let Some(to)=view.here.players.iter().filter(|seen|seen.group==Some(relation.group)&&can_propose(view,content,seen.player,&proposal)).map(|seen|seen.player).min() {acts.push(Act::Propose {to,proposal,via:None});return;}
        }
        if let Some(registry)=&view.me.registry {
            let candidates:Vec<_>=registry.guilds.iter().filter(|entry|entry.group!=group.group&&entry.leader.is_some_and(|leader|view.here.players.iter().any(|seen|seen.player==leader)))
                .filter(|entry|!guild.stances.iter().any(|relation|relation.group==entry.group&&relation.until>now(view))).collect();
            let until=now(view).plus_minutes(u32::from(content.agent_scoring.guild_offer_days)*a2_base::time::MINUTES_PER_DAY);
            if guild.level>=4 {
                if let Some(entry)=candidates.iter().filter(|entry|entry.leader.is_some_and(|leader|regard(view,leader)<i32::from(content.bands.leave_affinity))).min_by_key(|entry|entry.group) {
                    acts.push(Act::SetStance {group:entry.group,stance:GuildStance::Feud,until});return;
                }
                let partner=candidates.iter().filter(|entry|entry.level>=4&&entry.leader.is_some_and(|leader|view.relationships.with(leader).is_some_and(|edge|edge.affinity>=content.bands.invitation_affinity&&edge.trust>=0)&&can_propose(view,content,leader,&Proposal::GuildPact {group:entry.group,until})))
                    .max_by(|a,b|regard(view,a.leader.expect("candidate leader")).cmp(&regard(view,b.leader.expect("candidate leader"))).then_with(||b.group.cmp(&a.group)));
                if let Some(entry)=partner {acts.push(Act::Propose {to:entry.leader.expect("candidate leader"),proposal:Proposal::GuildPact {group:entry.group,until},via:None});return;}
            }
            if guild.standing.total<content.guilds.backing_threshold&&content.guilds.levels.get(usize::from(guild.level)).is_some_and(|level|group.purse<level.weekly) {
                let partner=candidates.iter().filter(|entry|entry.prestige>guild.prestige&&entry.leader.is_some_and(|leader|regard(view,leader)>=i32::from(content.bands.invitation_affinity)&&can_propose(view,content,leader,&Proposal::GuildMerger {group:entry.group})))
                    .max_by(|a,b|a.prestige.cmp(&b.prestige).then_with(||b.group.cmp(&a.group)));
                if let Some(entry)=partner {acts.push(Act::Propose {to:entry.leader.expect("candidate leader"),proposal:Proposal::GuildMerger {group:entry.group},via:None});return;}
            }
        }
        return;
    }
    let pledged:Vec<_>=view.commitments.iter().filter(|c|c.proposer==view.me.id&&matches!(c.state,CommitmentState::Accepted|CommitmentState::Active)&&matches!(c.proposal,Proposal::GuildBacking {challenger,..} if challenger==view.me.id)).map(|c|c.recipient).collect();
    if guild.meeting.is_none() {
        let mut eligible:Vec<_>=match guild.rule {GuildRule::Council=>guild.officers.iter().map(|officer|officer.person).collect(),GuildRule::Assembly=>group.members.clone(),_=>Vec::new()};eligible.sort();eligible.dedup();
        let support=eligible.iter().filter(|member|**member==view.me.id||pledged.contains(member)).count();
        if !eligible.is_empty()&&2*support>eligible.len()&&eligible.contains(&view.me.id) {acts.push(Act::CallMeeting {challenger:view.me.id});return;}
        if guild.rule==GuildRule::Founder&&!pledged.is_empty()&&guild.standing.total<content.guilds.leave_standing {acts.push(Act::GuildSchism {members:pledged.into_iter().take(5).collect()});return;}
    }
    if guild.standing.total<content.guilds.backing_threshold&&guild.backing.is_none()
        &&trait_value(view,content,TraitName::Ambition)>trait_value(view,content,TraitName::Loyalty) {
        let proposal=Proposal::GuildBacking {challenger:view.me.id,bribe:0};
        let candidate=view.here.players.iter().filter(|seen|group.members.contains(&seen.player)&&Some(seen.player)!=group.leader&&!pledged.contains(&seen.player))
            .filter(|seen|view.relationships.with(seen.player).is_some_and(|edge|edge.trust>=0&&edge.affinity>=content.bands.invitation_affinity)&&can_propose(view,content,seen.player,&proposal))
            .max_by(|a,b|regard(view,a.player).cmp(&regard(view,b.player)).then_with(||b.player.cmp(&a.player))).map(|seen|seen.player);
        if let Some(to)=candidate {acts.push(Act::Propose {to,proposal,via:None});return;}
    }
    if guild.standing.total<content.guilds.leave_standing&&guild.backing.is_none()&&guild.standing.dependency==0&&guild.standing.coercion==0 {acts.push(Act::LeaveGroup {reason:if guild.standing.grievances<guild.standing.costs {GroupLeaveReason::Company}else{GroupLeaveReason::Cost}});}
}

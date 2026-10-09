//! Administration reads the member's own guild terms and the public Registry.
use a2_content::{Content,runtime::TraitName};
use a2_protocol::{Act,GuildPower,GuildRule,MAX_ACTS_PER_TURN};
use super::{Deliberation,trait_value};
pub(super) fn acts(view:&Deliberation,content:&Content,acts:&mut Vec<Act>) {
    let Some(group)=view.me.group.as_ref() else{return;};
    if content.guilds.levels.len()!=6||acts.len()>=MAX_ACTS_PER_TURN{return;}
    let guild=&group.guild;
    if guild.level>0 {justice(view,content,acts);if acts.len()>=MAX_ACTS_PER_TURN{return;}knowledge(view,content,acts);}
    let marshal=guild.officers.iter().find(|office|office.power==GuildPower::Marshal).map_or(group.leader==Some(view.me.id),|office|office.person==view.me.id);
    let captain=guild.squads.iter().any(|squad|squad.captain==view.me.id);
    if guild.level>=3&&(marshal||captain)&&!guild.combat_commands.iter().any(|command|command.issuer==view.me.id&&command.expires>super::now(view))&&acts.len()<MAX_ACTS_PER_TURN {
        let boldness=trait_value(view,content,TraitName::Boldness);let loyalty=trait_value(view,content,TraitName::Loyalty);
        let order=if boldness>loyalty {a2_protocol::GuildCombatOrder::FocusTarget}else if loyalty>trait_value(view,content,TraitName::Sociability){a2_protocol::GuildCombatOrder::HoldRear}else{a2_protocol::GuildCombatOrder::RetreatAt(view.me.policy.retreat_below)};
        acts.push(Act::SetGuildCombatOrder {order});
    }
    let steward=guild.officers.iter().find(|office|office.power==GuildPower::Steward).map_or(group.leader==Some(view.me.id),|office|office.person==view.me.id);
    if guild.level>0&&guild.halls.is_empty()&&!guild.red&&steward&&acts.len()<MAX_ACTS_PER_TURN {
        let dwelling=view.here.life.housing.dwellings.iter().filter(|quote|quote.open&&quote.vacant==content.dwellings[quote.dwelling.index()].beds&&quote.tenants.is_empty()).find(|quote|quote.due<=group.purse).map(|quote|quote.dwelling);
        if let Some(dwelling)=dwelling {acts.push(Act::LeaseHall {dwelling});return;}
    }
    contribute(view,content,acts);
    if acts.len()>=MAX_ACTS_PER_TURN||group.leader!=Some(view.me.id) {return;}
    if guild.level==0 {
        if view.me.mark==a2_protocol::Mark::Clear&&group.members.len()>=usize::from(guild.registration_members)&&guild.registration_shortfall==0&&group.purse>=guild.registration_fee&&content.locations[view.me.location.index()].kind==a2_content::LocationKind::Town {
            let rule=if trait_value(view,content,TraitName::Loyalty)>trait_value(view,content,TraitName::Ambition){GuildRule::Assembly}else if trait_value(view,content,TraitName::Sociability)>trait_value(view,content,TraitName::Boldness){GuildRule::Council}else{GuildRule::Founder};
            acts.push(Act::RegisterGuild {rule});return;
        }
        return;
    }
    if let (Some(fee),Some(mark))=(guild.next_level_fee,guild.next_level_mark)
        &&view.me.mark==a2_protocol::Mark::Clear&&guild.prestige>=mark&&group.purse>=fee&&content.locations[view.me.location.index()].kind==a2_content::LocationKind::Town {
        acts.push(Act::RaiseGuildLevel);return;
    }
    let max=content.guilds.levels[usize::from(guild.level)].officers;
    if guild.officers.len()<usize::from(max) {
        let member=group.members.iter().copied().filter(|member|*member!=view.me.id&&!guild.officers.iter().any(|office|office.person==*member))
            .filter_map(|member|view.relationships.with(member).filter(|edge|edge.trust>=0&&edge.affinity>=0).map(|edge|(member,edge)))
            .max_by(|a,b|(a.1.trust,a.1.respect).cmp(&(b.1.trust,b.1.respect)).then_with(||b.0.cmp(&a.0))).map(|(member,_)|member);
        let powers=[GuildPower::Steward,GuildPower::Marshal,GuildPower::Quartermaster,GuildPower::Loremaster,GuildPower::Treasurer,GuildPower::Recruiter];
        if let (Some(member),Some(power))=(member,powers.into_iter().find(|power|!guild.officers.iter().any(|office|office.power==*power))) {acts.push(Act::Appoint {member,power});return;}
    }
 }
// Contributions answer a visible need without consuming money already promised
// elsewhere. Each payment shrinks that need in the next observed decision.
fn contribute(view:&Deliberation,content:&Content,acts:&mut Vec<Act>) {
    if acts.len()>=MAX_ACTS_PER_TURN||acts.iter().any(|act|matches!(act,Act::GivePurse {..}|Act::LeaveGroup {..})) {return;}
    let Some(group)=view.me.group.as_ref().filter(|group|group.leader.is_some()) else{return;};
    if super::cohesion::value(view,content)<=0 {return;}
    let guild=&group.guild;
    let target=if guild.level==0 {
        if group.members.len()<usize::from(guild.registration_members) {return;}
        guild.registration_fee
    }else{
        let weekly=content.guilds.levels[usize::from(guild.level)].weekly;
        match guild.aim {Some(a2_protocol::GuildAim::Purse(amount))=>weekly.max(amount),_=>weekly}
    };
    let need=target.saturating_sub(group.purse);
    if need==0||content.agent_scoring.guild_cohesion.contribution_share==0 {return;}
    let queued=acts.iter().map(|act|super::life::cost(view,act)).sum::<u64>();
    let collateral=acts.iter().flat_map(super::outgoing_goods).filter_map(|good|if let a2_protocol::Good::Col {amount}=good {Some(u64::from(*amount))}else{None}).sum::<u64>();
    let accepted=view.commitments.iter().filter(|commitment|commitment.state==a2_protocol::CommitmentState::Proposed
        &&view.inbox.iter().any(|message|message.from==commitment.proposer&&matches!(&message.content,a2_protocol::MessageContent::Proposal(proposal) if *proposal==commitment.proposal)
            &&acts.contains(&Act::Reply {message:message.id,accept:true})))
        .flat_map(|commitment|&commitment.obligations).filter(|obligation|obligation.player==view.me.id&&obligation.state==a2_protocol::ObligationState::Pending)
        .filter_map(|obligation|if let a2_protocol::ObligationDuty::Give {goods}=&obligation.duty {Some(goods)}else{None})
        .flat_map(|bundle|&bundle.goods).filter_map(|good|if let a2_protocol::Good::Col {amount}=good {Some(u64::from(*amount))}else{None}).sum::<u64>();
    // Shared attendance reserves a date or wedding fee when accepted, although
    // its obligation has no explicit cash bundle and is charged on completion.
    let shared_fee=view.inbox.iter().filter(|message|acts.contains(&Act::Reply {message:message.id,accept:true}))
        .filter_map(|message|match &message.content {a2_protocol::MessageContent::Proposal(proposal) if super::romance::shared(proposal)=>Some(u64::from(super::romance::cost(content,proposal))),_=>None}).sum::<u64>();
    // An accepted future date or an active wedding still owns its unpaid fee.
    // Only this member's pending attendance keeps that reservation alive.
    let pending_shared_fee=view.commitments.iter().filter(|commitment|matches!(commitment.state,a2_protocol::CommitmentState::Accepted|a2_protocol::CommitmentState::Active)
        &&super::romance::shared(&commitment.proposal)
        &&commitment.obligations.iter().any(|obligation|obligation.player==view.me.id&&obligation.state==a2_protocol::ObligationState::Pending&&matches!(obligation.duty,a2_protocol::ObligationDuty::Attend)))
        .map(|commitment|u64::from(super::romance::cost(content,&commitment.proposal))).sum::<u64>();
    let surplus=u64::from(super::uncommitted_col(view)).saturating_sub(u64::from(content.bands.reserve_col)).saturating_sub(queued).saturating_sub(collateral).saturating_sub(accepted).saturating_sub(shared_fee).saturating_sub(pending_shared_fee);
    let share=a2_base::fixed::ceil_div(i64::from(need)*i64::from(content.agent_scoring.guild_cohesion.contribution_share),1000);
    let amount=u32::try_from(surplus.min(u64::try_from(share).expect("contribution share is nonnegative")).min(i32::MAX as u64)).expect("contribution bounded by own wallet");
    if amount>0 {acts.push(Act::GivePurse {amount});}
}

fn knowledge(view:&Deliberation,content:&Content,acts:&mut Vec<Act>) {
    let group=view.me.group.as_ref().expect("knowledge member");let guild=&group.guild;
    if guild.knowledge_day==view.time.day {return;}
    if view.me.location==group.address {
        let facts:Vec<_>=view.knowledge(content).filter(|belief|belief.confidence.get()>=content.tuning.assumption_confidence&&belief.learned.day()==view.time.day).take(usize::from(content.guilds.pool_capacity)).map(|belief|belief.fact).collect();
        if !facts.is_empty()&&acts.len()<MAX_ACTS_PER_TURN{acts.push(Act::Pool {facts});}
    }
    if guild.pool_count>0&&acts.len()<MAX_ACTS_PER_TURN
        &&(view.me.location==group.address||guild.halls.iter().any(|hall|content.dwellings[hall.index()].location==view.me.location)) {acts.push(Act::ConsultPool);}
}

fn justice(view:&Deliberation,content:&Content,acts:&mut Vec<Act>) {
    let group=view.me.group.as_ref().expect("justice member");let guild=&group.guild;
    let power=|power|guild.officers.iter().find(|office|office.power==power).map_or(group.leader==Some(view.me.id),|office|office.person==view.me.id);
    let marked=view.here.players.iter().filter(|seen|seen.mark!=a2_protocol::Mark::Clear&&group.members.contains(&seen.player)&&Some(seen.player)!=group.leader).min_by_key(|seen|seen.player);
    if let Some(marked)=marked {
        let protect=group.leader==Some(view.me.id)&&view.relationships.with(marked.player).is_some_and(|edge|edge.friend&&edge.affinity>0)
            &&trait_value(view,content,TraitName::Loyalty)>trait_value(view,content,TraitName::Greed);
        if protect&&!guild.shelter&&acts.len()<MAX_ACTS_PER_TURN {acts.push(Act::GuildPolicy {probation_days:guild.probation_days,open_admission:guild.open_admission,shelter:true});return;}
        if !guild.shelter&&power(GuildPower::Recruiter)&&acts.len()<MAX_ACTS_PER_TURN {acts.push(Act::CastOut {member:marked.player});return;}
    }
    if !power(GuildPower::Treasurer)||view.me.mark!=a2_protocol::Mark::Clear||view.me.registry.is_none()||acts.len()>=MAX_ACTS_PER_TURN{return;}
    let reserve=content.guilds.levels[usize::from(guild.level)].weekly;
    let available=group.purse.saturating_sub(reserve);
    let target=view.here.crime.wanted.iter().filter(|wanted|wanted.mark==a2_protocol::Mark::Red&&wanted.bounty==0&&!group.members.contains(&wanted.person))
        .filter(|wanted|view.relationships.with(wanted.person).is_some_and(|edge|edge.affinity<0)||super::social::name_standing(view,content,wanted.person)<0)
        .min_by_key(|wanted|wanted.person).map(|wanted|wanted.person);
    if let Some(target)=target&&available>0 {acts.push(Act::GuildBounty {target,amount:available});}
}

#[cfg(test)] mod tests {
    use super::*;
    use super::super::fixtures::{pack,view,subjective};
    use a2_base::ids::*;
    use a2_base::SimTime;
    use a2_protocol::*;

    fn hall_member()->(Content,Observation) {
        let mut content=pack();let mut actor=view();
        content.guilds.levels=(0..6).map(|_|a2_content::guilds::GuildLevel {members:12,..Default::default()}).collect();
        content.guilds.pool_capacity=64;
        content.dwellings=(0..3).map(|raw|a2_content::DwellingDef {id:DwellingId(raw),name:format!("Hall {raw}"),location:LocationId(raw),rung:a2_content::DwellingRung::Lease,rent_weekly:Some(100),price:None,beds:2,comfort:1,features:Vec::new(),furnish_slots:0,describe:String::new(),drawback:String::new()}).collect();
        actor.me.location=LocationId(1);actor.here.location=actor.me.location;
        actor.me.group=Some(GroupStatus {group:GroupId(0),name:"Company".into(),leader:Some(PlayerId(1)),members:vec![actor.me.id,PlayerId(1)],purse:0,dues:1,owed:0,loot:a2_base::GroupLoot::ByTurn,address:LocationId(0),loot_due:Vec::new(),store:Vec::new(),guild:GuildStatus {level:1,capacity:12,prestige:0,registration_shortfall:0,registration_members:5,registration_fee:600,rule:GuildRule::Founder,officers:Vec::new(),halls:vec![DwellingId(0),DwellingId(1)],works:Vec::new(),standards:Vec::new(),standards_changed:None,squads:Vec::new(),combat_commands:Vec::new(),aim:None,probation_days:0,open_admission:true,shelter:false,red:false,rank:GuildRank::Member,attack_order:None,knowledge_day:u32::MAX,standing:GuildStanding::default(),backing:None,grievances:Vec::new(),meeting:None,stances:Vec::new(),pool_count:1,missed_fees:0,next_level_fee:None,next_level_mark:None}});
        (content,actor)
    }

    fn chosen(actor:&Observation,content:&mut Content)->Vec<Act> {
        let held=subjective(actor,content);let mut chosen=Vec::new();
        acts(&Deliberation::new(&held,content),content,&mut chosen);chosen
    }

    #[test] fn a_member_consults_at_a_second_guild_hall_without_publishing_remotely() {
        let (mut content,mut actor)=hall_member();
        assert_eq!(chosen(&actor,&mut content),vec![Act::ConsultPool]);
        actor.me.location=LocationId(0);actor.here.location=actor.me.location;
        let selected=chosen(&actor,&mut content);
        assert!(selected.iter().any(|act|matches!(act,Act::Pool {facts} if !facts.is_empty())));
        assert_eq!(selected.last(),Some(&Act::ConsultPool));
    }

    #[test] fn attached_members_fund_a_visible_need_without_spending_promised_money_or_reserves() {
        let (mut content,mut actor)=hall_member();
        super::super::cohesion::tests::attached(&mut actor,&mut content);
        content.guilds.levels[1].weekly=100;
        content.bands.reserve_col=60;actor.me.col=1000;
        let window=Window {start:SimTime::ZERO,end:SimTime(300)};
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:actor.me.id,recipient:PlayerId(1),proposal:Proposal::Pay {amount:800,at:actor.me.location,window:window.clone()},state:CommitmentState::Accepted,offered_items:Vec::new(),location:Some(actor.me.location),window:Some(window),obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Give {goods:Bundle {goods:vec![Good::Col {amount:800}]}},state:ObligationState::Pending}]});
        let funded=chosen(&actor,&mut content);
        assert!(funded.contains(&Act::GivePurse {amount:20}),"the donation is a share of need, bounded by uncommitted surplus: {funded:?}");
        actor.me.group.as_mut().unwrap().purse=100;
        assert!(!chosen(&actor,&mut content).iter().any(|act|matches!(act,Act::GivePurse {..})));
        actor.me.group.as_mut().unwrap().purse=99;
        assert!(chosen(&actor,&mut content).contains(&Act::GivePurse {amount:1}),"rounding completes a positive funding deficit");
        actor.me.group.as_mut().unwrap().purse=0;actor.me.col=860;
        assert!(!chosen(&actor,&mut content).iter().any(|act|matches!(act,Act::GivePurse {..})),"the reserve and promised payment exhaust available money");
        actor.me.col=1000;actor.me.group.as_mut().unwrap().leader=None;
        assert!(!chosen(&actor,&mut content).iter().any(|act|matches!(act,Act::GivePurse {..})),"no absent authority is invented");
    }

    #[test] fn a_contribution_reserves_cash_for_work_accepted_in_the_same_turn() {
        let (mut content,mut actor)=hall_member();
        super::super::cohesion::tests::attached(&mut actor,&mut content);
        content.guilds.levels[1].weekly=100;content.bands.reserve_col=60;actor.me.col=860;
        let window=Window {start:SimTime::ZERO,end:SimTime(300)};
        let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount:1}]},want:Bundle {goods:vec![Good::Col {amount:800}]},at:actor.me.location,window:window.clone()};
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:PlayerId(1),recipient:actor.me.id,proposal:proposal.clone(),state:CommitmentState::Proposed,offered_items:Vec::new(),location:Some(actor.me.location),window:Some(window),obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Give {goods:Bundle {goods:vec![Good::Col {amount:800}]}},state:ObligationState::Pending}]});
        actor.inbox.push(InboxMessage {id:MessageId(0),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(proposal),via:None,appeal:0});
        let held=subjective(&actor,&mut content);
        let mut selected=vec![Act::Reply {message:MessageId(0),accept:true}];
        acts(&Deliberation::new(&held,&content),&content,&mut selected);
        assert!(!selected.iter().any(|act|matches!(act,Act::GivePurse {..})),"a queued acceptance already owns its payment: {selected:?}");
    }

    #[test] fn a_contribution_reserves_newly_accepted_date_and_wedding_fees_beside_existing_payments() {
        for wedding in [false,true] {
            let (mut content,mut actor)=hall_member();
            super::super::cohesion::tests::attached(&mut actor,&mut content);
            content.guilds.levels[1].weekly=100;content.bands.reserve_col=60;
            content.relationships.date_cost=800;content.relationships.wedding_cost=1200;
            let window=Window {start:SimTime::ZERO,end:SimTime(300)};
            let proposal=if wedding {Proposal::Marriage {exclusive:true,at:actor.me.location,window:window.clone()}}else{Proposal::Date {at:actor.me.location,window:window.clone()}};
            actor.me.col=super::super::romance::cost(&content,&proposal)+260;
            actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:actor.me.id,recipient:PlayerId(2),proposal:Proposal::Pay {amount:200,at:actor.me.location,window:window.clone()},state:CommitmentState::Accepted,offered_items:Vec::new(),location:Some(actor.me.location),window:Some(window.clone()),obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Give {goods:Bundle {goods:vec![Good::Col {amount:200}]}},state:ObligationState::Pending}]});
            actor.commitments.push(CommitmentStatus {id:CommitmentId(1),proposer:PlayerId(1),recipient:actor.me.id,proposal:proposal.clone(),state:CommitmentState::Proposed,offered_items:Vec::new(),location:Some(actor.me.location),window:Some(window),obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}]});
            actor.inbox.push(InboxMessage {id:MessageId(0),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(proposal),via:None,appeal:0});
            let held=subjective(&actor,&mut content);
            let mut selected=vec![Act::Reply {message:MessageId(0),accept:true}];
            acts(&Deliberation::new(&held,&content),&content,&mut selected);
            assert!(!selected.iter().any(|act|matches!(act,Act::GivePurse {..})),"the shared fee and existing payment exhaust surplus: wedding={wedding}, {selected:?}");
            let mut refused=vec![Act::Reply {message:MessageId(0),accept:false}];
            acts(&Deliberation::new(&held,&content),&content,&mut refused);
            assert!(refused.contains(&Act::GivePurse {amount:20}),"a refused shared episode reserves no fee");
        }
    }

    #[test] fn a_contribution_reserves_pending_accepted_and_active_shared_fees_until_attendance_ends() {
        for state in [CommitmentState::Accepted,CommitmentState::Active] {
            for wedding in [false,true] {
                let (mut content,mut actor)=hall_member();
                super::super::cohesion::tests::attached(&mut actor,&mut content);
                content.guilds.levels[1].weekly=100;content.bands.reserve_col=60;
                content.relationships.date_cost=800;content.relationships.wedding_cost=1200;
                let window=Window {start:SimTime(1000),end:SimTime(1300)};
                let proposal=if wedding {Proposal::Marriage {exclusive:true,at:actor.me.location,window:window.clone()}}else{Proposal::Date {at:actor.me.location,window:window.clone()}};
                actor.me.col=super::super::romance::cost(&content,&proposal)+260;
                actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:actor.me.id,recipient:PlayerId(2),proposal:Proposal::Pay {amount:200,at:actor.me.location,window:window.clone()},state:CommitmentState::Accepted,offered_items:Vec::new(),location:Some(actor.me.location),window:Some(window.clone()),obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Give {goods:Bundle {goods:vec![Good::Col {amount:200}]}},state:ObligationState::Pending}]});
                actor.commitments.push(CommitmentStatus {id:CommitmentId(1),proposer:PlayerId(1),recipient:actor.me.id,proposal,state:state.clone(),offered_items:Vec::new(),location:Some(actor.me.location),window:Some(window),obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}]});
                assert!(!chosen(&actor,&mut content).iter().any(|act|matches!(act,Act::GivePurse {..})),"the unpaid shared fee stays reserved before attendance: {state:?}, wedding={wedding}");
                actor.commitments[1].obligations[0].state=ObligationState::Kept;
                assert!(chosen(&actor,&mut content).contains(&Act::GivePurse {amount:20}),"completed own attendance releases its fee reservation");
                actor.commitments[1].state=CommitmentState::Withdrawn;
                actor.commitments[1].obligations[0].state=ObligationState::Withdrawn;
                assert!(chosen(&actor,&mut content).contains(&Act::GivePurse {amount:20}),"a terminal shared commitment has no unpaid fee");
            }
        }
    }

    #[test] fn pool_consultation_requires_a_held_hall_a_fresh_day_and_known_claims() {
        let (mut content,mut actor)=hall_member();
        actor.me.location=LocationId(2);actor.here.location=actor.me.location;
        assert!(chosen(&actor,&mut content).is_empty(),"an unrelated dwelling is not a guild hall");
        actor.me.location=LocationId(1);actor.here.location=actor.me.location;
        actor.me.group.as_mut().unwrap().guild.halls=vec![DwellingId(0)];
        assert!(chosen(&actor,&mut content).is_empty(),"a hall no longer held cannot be consulted");
        actor.me.group.as_mut().unwrap().guild.halls.push(DwellingId(1));
        actor.me.group.as_mut().unwrap().guild.knowledge_day=actor.time.day;
        assert!(chosen(&actor,&mut content).is_empty(),"consultation is limited to once per day");
        actor.me.group.as_mut().unwrap().guild.knowledge_day=u32::MAX;
        actor.me.group.as_mut().unwrap().guild.pool_count=0;
        assert!(chosen(&actor,&mut content).is_empty(),"there is nothing to consult in an empty pool");
    }
}

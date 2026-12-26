//! Guild politics is the sum of individual judgments, consent and constitutional acts.
use a2_base::{ids::*,Permille,SimTime};
use a2_content::runtime::{FactName,ChronicleName};
use a2_protocol::{Failure,GuildMeeting,GuildPower,GuildRelation,GuildRule,GuildStanding,GuildStance,GuildStandard,GuildWork,GroupLeaveReason,Proposal,Window};
use crate::{World,state::*,guilds::{Group,GuildState,Membership,LedgerKind},receipt::Receipt};

#[derive(Clone,Copy)]
#[repr(u8)]
enum PoliticsEvent {Standing=40,Meeting=41,Leadership=43,Schism=44,Backing=45,Pact=46,Feud=47,Neutral=48,Merger=49,CastOut=50,Shelter=51,Red=52,Plot=54,Constitution=55}

fn term(value:i64)->i16 {i16::try_from(value.clamp(i64::from(i16::MIN),i64::from(i16::MAX))).expect("standing term fits")}

/// Which places ways join, read once over the ways: each place names another of its group, or itself for the group's first.
fn joined_places(places:usize,ways:impl Iterator<Item=(LocationId,LocationId)>)->Vec<LocationId> {
    let mut joined:Vec<LocationId>=(0..places).map(|at|LocationId(u16::try_from(at).expect("places fit"))).collect();
    for (from,to) in ways {let (from,to)=(first_of(&mut joined,from),first_of(&mut joined,to));joined[from.max(to).index()]=from.min(to);}
    joined
}
/// The first place of the group `at` belongs to.
fn first_of(joined:&mut [LocationId],mut at:LocationId)->LocationId {
    while joined[at.index()]!=at {joined[at.index()]=joined[joined[at.index()].index()];at=joined[at.index()];}
    at
}

/// The first of `first` and then `others`, ascending, that open ways on a map join to `here`. The walk goes out from `here`, where a
/// gate is seldom far and leads to every town, and ends at `first`, which nearly always is the answer: the rest of the map is not gone over.
fn first_joined(content:&a2_content::Content,map:&a2_model::map::Map,here:LocationId,first:LocationId,mut others:impl Iterator<Item=LocationId>)->Option<LocationId> {
    let mut seen=vec![false;content.locations.len()];
    let mut walked=vec![here];seen[here.index()]=true;
    let mut next=0;
    while !seen[first.index()]&&let Some(&at)=walked.get(next) {
        next+=1;
        let Some(ways)=content.runtime.edges_at(at,content.edges.len()) else {
            let mut joined=joined_places(content.locations.len(),map.ways().filter(|way|map.open(*way)).map(|way|{let edge=&content.edges[way.index()];(edge.from,edge.to)}));
            let group=first_of(&mut joined,here);
            return std::iter::once(first).chain(others).find(|at|first_of(&mut joined,*at)==group);
        };
        for way in ways.iter().filter(|way|map.open(**way)) {
            let edge=&content.edges[way.index()];
            for end in [edge.from,edge.to] {if !seen[end.index()] {seen[end.index()]=true;walked.push(end);}}
        }
    }
    if seen[first.index()] {return Some(first);}
    others.find(|at|seen[at.index()])
}

impl World {
    pub(crate) fn guild_standing(&self,who:PlayerId)->GuildStanding {
        let Some(member)=self.players[who.index()].group else{return GuildStanding::default();};
        let [benefits,costs,leader,grievances,name]=member.standing_terms;
        let person=&self.players[who.index()];let group=&self.groups[member.group.index()];
        let rights=self.guild_voters(member.group).contains(&who);
        // Charter rights and an actually retained grievance are separate from liking.
        let legitimacy=if rights&&member.grievance==0 {self.content.guilds.standing_benefit}else{0};
        // A visited town's public inn offer is a known bed, if affordable and joined to where they stand by open ways on their map.
        let mut beds=person.map.places().filter(|at|*at!=group.address).filter(|at|self.content.locations[at.index()].safe&&self.content.locations[at.index()].inn_price>0&&u32::from(self.content.locations[at.index()].inn_price)<=person.wallet);
        let outside_option=beds.next().and_then(|first|first_joined(&self.content,&person.map,person.body.location,first,beds));
        let dependency=if outside_option.is_none()&&person.home.dwelling.is_some_and(|home|group.guild.halls.contains(&home)) {self.content.guilds.standing_benefit}else{0};
        // Beliefs are held in key order, one to a key: the one about being attacked by the leader is looked up.
        let attacked=|leader:PlayerId|self.content.runtime.fact(FactName::PlayerAttacked).and_then(|kind|person.beliefs.binary_search_by_key(&FactKey {kind,a:who.0,b:leader.0},|belief|belief.key).ok()).map(|at|&person.beliefs[at]);
        let coercion=if group.leader.is_some_and(|leader|attacked(leader).is_some_and(|belief|belief.value!=0&&belief.confidence.get()>=self.content.tuning.assumption_confidence)) {self.content.guilds.standing_cost}else{0};
        GuildStanding {total:term(i64::from(member.standing)+i64::from(legitimacy)+i64::from(dependency)+i64::from(coercion)),benefits,costs,leader,grievances,name,legitimacy,dependency,coercion,outside_option}
    }

    /// Every term comes from this member's own use, payments and held judgments.
    pub(crate) fn weekly_guild_standing(&mut self,group:GroupId) {
        let state=&self.groups[group.index()];
        if state.dissolved.is_some()||state.guild.level==0 {return;}
        let members=state.members.clone();
        let last_week=self.time.0.saturating_sub(7*a2_base::time::MINUTES_PER_DAY);
        let mut services=vec![0u16;members.len()];
        for event in self.services.since(SimTime(last_week)) {
            if !state.guild.halls.iter().any(|hall|self.content.dwellings[hall.index()].location==event.location) {continue;}
            let kind=Some(event.kind);
            let station=if kind==Some(ChronicleName::Made) {self.content.recipes.get(crate::life::lots::made_of_value(event.value).0.index()).map(|recipe|recipe.station)}else{None};
            let mut used=if kind==Some(ChronicleName::Rest) {1u16<<15}else{0};
            for work in state.guild.works.iter().filter(|work|work.lit&&self.content.dwellings[work.hall.index()].location==event.location) {
                let served=match kind {
                    Some(ChronicleName::Rest)=>matches!(work.kind,GuildWork::Dormitory|GuildWork::Infirmary),
                    Some(ChronicleName::BookRead|ChronicleName::GuideRead)=>work.kind==GuildWork::Library,
                    Some(ChronicleName::Made)=>self.content.guilds.works.get(work.kind as usize).is_some_and(|definition|definition.station.is_some()&&definition.station==station),
                    Some(ChronicleName::Upgrade|ChronicleName::Repair)=>work.kind==GuildWork::Forge,
                    Some(ChronicleName::Treated)=>work.kind==GuildWork::Infirmary,
                    Some(ChronicleName::FineMeal)=>work.kind==GuildWork::Mess,
                    _=>false,
                };
                if served {used|=1u16<<(work.kind as u8);}
            }
            for actor in &event.actors {if let Ok(index)=members.binary_search(actor) {services[index]|=used;}}
        }
        for (index,who) in members.into_iter().enumerate() {
            let state=&self.groups[group.index()];let person=&self.players[who.index()];
            let member=person.group.expect("roster holds membership");
            let company=state.guild.squads.iter().any(|squad|squad.members.contains(&who)&&squad.members.iter().any(|other|*other!=who&&person.relations.iter().any(|edge|edge.to==*other&&(edge.friend||edge.affinity.get()>0))));
            let benefits=i64::from(self.content.guilds.standing_benefit)*(i64::from(services[index].count_ones())
                +i64::from(company)+i64::from(member.knowledge_day!=u32::MAX&&self.time.day().saturating_sub(member.knowledge_day)<=7)
                +i64::try_from(state.ledger.iter().filter(|entry|entry.at.0>=last_week&&(entry.who==who&&entry.kind==LedgerKind::Taken||entry.counterparty==Some(who)&&entry.kind==LedgerKind::Paid)).count()).expect("ledger fits"));
            let costs=-i64::from(self.content.guilds.standing_cost)*(i64::from(state.dues)
                +i64::try_from(state.ledger.iter().filter(|entry|entry.who==who&&entry.at.0>=last_week&&matches!(entry.kind,LedgerKind::Stored|LedgerKind::DuesBroken)).count()).expect("ledger fits"));
            let mut powers:Vec<_>=state.guild.officers.iter().map(|officer|officer.person).chain(state.leader).filter(|person|*person!=who).collect();powers.sort();powers.dedup();
            let judged:Vec<_>=powers.iter().filter_map(|power|person.relations.iter().find(|edge|edge.to==*power)).collect();
            let leader=if judged.is_empty(){0}else{a2_base::fixed::mul_div(judged.iter().map(|edge|i64::from(edge.affinity.get())+i64::from(edge.trust.get())).sum(),1,2*i64::try_from(judged.len()).expect("officers fit"))};
            let grievances=-i64::from(self.content.guilds.grievance_weight)*i64::from(member.grievance);
            let name=a2_base::fixed::mul_div(state.members.iter().map(|member|i64::from(self.held_name(who,*member).standing)).sum(),1,i64::try_from(state.members.len()).expect("roster fits"));
            let terms=[term(benefits),term(costs),term(leader),term(grievances),term(name)];
            let total=term(terms.iter().map(|value|i64::from(*value)).sum());
            let membership=self.players[who.index()].group.as_mut().expect("roster holds membership");membership.standing=total;membership.standing_terms=terms;
            self.guild_event(who,group,PoliticsEvent::Standing as u8,None,i32::from(total));
        }
    }

    fn guild_voters(&self,group:GroupId)->Vec<PlayerId> {
        let state=&self.groups[group.index()];
        match state.guild.rule {
            Some(GuildRule::Council)=> {let mut voters:Vec<_>=state.guild.officers.iter().map(|officer|officer.person).collect();voters.sort();voters.dedup();voters},
            Some(GuildRule::Assembly)=>state.members.iter().copied().filter(|who|self.players[who.index()].group.is_some_and(|member|self.time.day().saturating_sub(member.joined.day())>=u32::from(state.guild.probation_days))||state.leader==Some(*who)||state.guild.officers.iter().any(|officer|officer.person==*who)).collect(),
            _=>Vec::new(),
        }
    }

    pub(crate) fn call_guild_meeting(&mut self,who:PlayerId,challenger:PlayerId)->Result<(),Failure> {
        let group=self.member_group(who)?;let state=&self.groups[group.index()];
        if !state.members.contains(&challenger)||state.leader==Some(challenger)||state.guild.meeting.is_some()||!matches!(state.guild.rule,Some(GuildRule::Council|GuildRule::Assembly)) {return Err(Failure::InvalidParams);}
        let voters=self.guild_voters(group);
        if voters.is_empty()||!voters.contains(&who)&&state.leader!=Some(who) {return Err(Failure::InvalidParams);}
        let support=voters.iter().filter(|member|**member==challenger||self.players[member.index()].group.is_some_and(|held|held.backing==Some(challenger))).count();
        if state.leader!=Some(who)&&2*support<=voters.len() {return Err(Failure::InvalidParams);}
        let minutes=self.content.guilds.meeting_minutes;
        if minutes==0 {return Err(Failure::InvalidParams);}
        self.groups[group.index()].guild.meeting=Some(GuildMeeting {proposed_rule:None,challenger,opened:self.time,until:self.time.plus_minutes(u32::from(minutes)),votes:Vec::new()});
        self.schedule(self.time.plus_minutes(u32::from(minutes)),EventKind::GuildMeetingDeadline {group,until:self.time.plus_minutes(u32::from(minutes))});
        self.guild_event(who,group,PoliticsEvent::Meeting as u8,Some(challenger),0);Ok(())
    }

    pub(crate) fn guild_vote(&mut self,who:PlayerId,support:bool)->Result<(),Failure> {
        self.guild_vote_caused(who,support,None)
    }

    fn guild_vote_caused(&mut self,who:PlayerId,support:bool,cause:Option<EventId>)->Result<(),Failure> {
        let group=self.member_group(who)?;
        if !self.guild_voters(group).contains(&who) {return Err(Failure::InvalidParams);}
        let meeting=self.groups[group.index()].guild.meeting.as_mut().ok_or(Failure::InvalidParams)?;
        if self.time>=meeting.until||meeting.votes.iter().any(|vote|vote.0==who) {return Err(Failure::InvalidParams);}
        let challenger=meeting.challenger;meeting.votes.push((who,support));meeting.votes.sort_by_key(|vote|vote.0);
        if self.groups[group.index()].guild.meeting.as_ref().expect("meeting has vote").proposed_rule.is_none() {self.guild_finish_backing(who,group,challenger,if support {OStatus::Met}else{OStatus::Broken(BreakReason::LeftEarly)});}
        let causes=cause.into_iter().map(|event|a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}).collect();
        self.record_with_causes(Receipt::GuildVoteCast {member:who,other:Some(challenger),company:group,detail:i32::from(support)},self.players[who.index()].body.location,Some(Vec::new()),causes,None);
        self.guild_meeting_review(group);Ok(())
    }

    /// A majority may settle early; silence and ties leave the incumbent in office.
    pub(crate) fn guild_meeting_review(&mut self,group:GroupId) {
        let Some(meeting)=self.groups[group.index()].guild.meeting.clone() else{return;};
        let voters=self.guild_voters(group);
        let yes=meeting.votes.iter().filter(|vote|vote.1&&voters.contains(&vote.0)).count();
        let no=meeting.votes.iter().filter(|vote|!vote.1&&voters.contains(&vote.0)).count();
        if 2*yes<=voters.len()&&2*no<=voters.len()&&self.time<meeting.until&&self.groups[group.index()].members.contains(&meeting.challenger) {return;}
        let won=2*yes>voters.len()&&self.groups[group.index()].members.contains(&meeting.challenger);
        if won {
            if let Some(rule)=meeting.proposed_rule {self.groups[group.index()].guild.rule=Some(rule);self.guild_event(meeting.challenger,group,PoliticsEvent::Constitution as u8,None,i32::from(rule as u8));}
            else {self.guild_transfer_leadership(group,meeting.challenger);}
        }
        self.groups[group.index()].guild.meeting=None;
        if !won&&meeting.proposed_rule.is_none() {
            let members=self.groups[group.index()].members.clone();for member in members {self.guild_finish_backing(member,group,meeting.challenger,OStatus::Broken(BreakReason::NoShow));}
            // Losing a lawful challenge is not a membership offense. A leader who
            // wants a sanction must use the existing, authorized dismissal action.

        }
    }

    fn guild_transfer_leadership(&mut self,group:GroupId,winner:PlayerId) {
        let old=self.groups[group.index()].leader.replace(winner);
        self.groups[group.index()].guild.heir=None;
        self.groups[group.index()].guild.officers.retain(|officer|officer.person!=winner);
        self.guild_complete_backing(group,winner);
        self.guild_event(winner,group,PoliticsEvent::Leadership as u8,old,0);
    }

    pub(crate) fn guild_complete_backing(&mut self,group:GroupId,winner:PlayerId) {
        let members=self.groups[group.index()].members.clone();
        for member in members {self.guild_finish_backing(member,group,winner,OStatus::Met);}
    }

    /// The battle resolver calls this only after the incumbent loses the agreed duel.
    pub(crate) fn guild_duel_leadership(&mut self,winner:PlayerId,loser:PlayerId)->Result<(),Failure> {
        let group=self.member_group(winner)?;let state=&self.groups[group.index()];
        if state.guild.rule!=Some(GuildRule::Blade)||state.leader!=Some(loser)||winner==loser {return Err(Failure::InvalidParams);}
        let reform=state.guild.meeting.as_ref().filter(|meeting|meeting.until>self.time&&meeting.challenger==loser).and_then(|meeting|meeting.proposed_rule);
        self.guild_transfer_leadership(group,winner);
        if let Some(rule)=reform {self.groups[group.index()].guild.rule=Some(rule);self.groups[group.index()].guild.meeting=None;self.guild_event(winner,group,PoliticsEvent::Constitution as u8,None,i32::from(rule as u8));}
        Ok(())
    }

    /// The incumbent's constitution is changed by its own lawful means.
    pub(crate) fn guild_constitution(&mut self,who:PlayerId,rule:GuildRule)->Result<(),Failure> {
        let group=self.leader_group(who)?;let state=&self.groups[group.index()];
        if state.guild.rule==Some(rule)||state.guild.meeting.is_some() {return Err(Failure::InvalidParams);}
        match state.guild.rule {
            Some(GuildRule::Founder)=> {self.groups[group.index()].guild.rule=Some(rule);self.guild_event(who,group,PoliticsEvent::Constitution as u8,None,i32::from(rule as u8));},
            Some(GuildRule::Council|GuildRule::Assembly|GuildRule::Blade)=> {
                if state.guild.rule!=Some(GuildRule::Blade)&&self.guild_voters(group).is_empty()||self.content.guilds.meeting_minutes==0 {return Err(Failure::InvalidParams);}
                let until=self.time.plus_minutes(u32::from(self.content.guilds.meeting_minutes));
                self.groups[group.index()].guild.meeting=Some(GuildMeeting {proposed_rule:Some(rule),challenger:who,opened:self.time,until,votes:Vec::new()});
                self.schedule(until,EventKind::GuildMeetingDeadline {group,until});self.guild_event(who,group,PoliticsEvent::Meeting as u8,None,i32::from(rule as u8));
            },
            _=>return Err(Failure::InvalidParams),
        }
        Ok(())
    }

    pub(crate) fn validate_guild_backing(&self,from:PlayerId,to:PlayerId,challenger:PlayerId,bribe:u32)->Result<(),Failure> {
        let group=self.member_group(from)?;let state=&self.groups[group.index()];
        if from!=challenger||from==to||state.guild.rule.is_none()||state.leader==Some(challenger)||!state.members.contains(&to)||self.players[to.index()].group.is_some_and(|held|held.backing==Some(challenger))||bribe>i32::MAX as u32 {return Err(Failure::InvalidParams);}
        if !self.social_can_talk(from,to)||self.players[from.index()].body.location!=self.players[to.index()].body.location {return Err(Failure::TargetUnavailable);}
        if self.players[from.index()].wallet<bribe {return Err(Failure::InsufficientCol);}
        self.players[to.index()].wallet.checked_add(bribe).ok_or(Failure::InvalidParams)?;Ok(())
    }

    pub(crate) fn propose_guild_backing(&mut self,from:PlayerId,to:PlayerId,challenger:PlayerId,bribe:u32,via:Option<StoryletId>)->Result<(),Failure> {
        self.validate_guild_backing(from,to,challenger,bribe)?;
        let group=self.member_group(from)?;let window=Window {start:self.time,end:self.time.plus_minutes(u32::from(self.content.tuning.max_episode_minutes))};
        let obligations=vec![Obligation {who:to,duty:Duty::GuildBacking {group,challenger},status:OStatus::Pending}];
        self.commit_proposal(from,to,Proposal::GuildBacking {challenger,bribe},(window,None,obligations),via)?;
        let event=self.guild_event(from,group,PoliticsEvent::Plot as u8,Some(to),0);
        let kind=self.content.runtime.fact(FactName::Plot).expect("guild politics requires its plot fact");
        for who in [from,to] {self.learn_with_causes(who,Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind,a:group.0,b:challenger.0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[event]);}
        Ok(())
    }

    /// Political pledges have a bounded guild register so a whole assembly can back a candidate.
    pub(crate) fn guild_accept_backing(&mut self,promise:CommitmentId) {
        let c=self.standing.commitments.get(promise.index()).expect("commitment ID is valid").clone();
        let Proposal::GuildBacking {challenger,bribe}=c.proposal else{unreachable!("backing acceptance has backing terms")};
        let group=self.member_group(c.recipient).expect("backing terms were validated");
        self.guild_clear_backing(c.recipient,group);
        self.players[c.created_by.index()].wallet-=bribe;self.players[c.recipient.index()].wallet=self.players[c.recipient.index()].wallet.checked_add(bribe).expect("bribe was validated");
        self.players[c.recipient.index()].group.as_mut().expect("member backs challenger").backing=Some(challenger);
        self.standing.commitments.get_mut(promise.index()).expect("accepted commitment remains mutable").window.end=SimTime(u32::MAX);
        self.groups[group.index()].guild.backing_promises.push(promise);self.groups[group.index()].guild.backing_promises.sort();
        for who in [c.created_by,c.recipient] {self.players[who.index()].standing.commitments.retain(|id|*id!=promise);}
        self.guild_event(c.recipient,group,PoliticsEvent::Backing as u8,Some(challenger),i32::try_from(bribe).expect("bribe fits"));
    }

    fn guild_finish_backing(&mut self,who:PlayerId,group:GroupId,challenger:PlayerId,status:OStatus) {
        let mut promises=Vec::new();
        for promise in &self.groups[group.index()].guild.backing_promises {
            let Some(commitment)=self.standing.commitments.get(promise.index()) else {continue;};
            if commitment.phase==CPhase::Open {promises.extend(commitment.obligations.iter().enumerate().filter_map(|(index,obligation)|(obligation.who==who&&obligation.status==OStatus::Pending&&obligation.duty==Duty::GuildBacking {group,challenger}).then_some((*promise,index))));}
        }
        for (promise,index) in promises {self.terminal_obligation(promise,index,status.clone());}
        self.groups[group.index()].guild.backing_promises.retain(|id|self.standing.commitments.get(id.index()).expect("commitment ID is valid").phase==CPhase::Open);
        if let Some(member)=self.players[who.index()].group.as_mut().filter(|member|member.group==group&&member.backing==Some(challenger)) {member.backing=None;}
    }

    pub(crate) fn guild_clear_backing(&mut self,who:PlayerId,group:GroupId) {
        let status=if self.players[who.index()].is_alive() {OStatus::Withdrawn}else{OStatus::Void};
        if let Some(challenger)=self.players[who.index()].group.filter(|member|member.group==group).and_then(|member|member.backing) {self.guild_finish_backing(who,group,challenger,status);}
    }

    pub(crate) fn guild_cancel_challenger(&mut self,who:PlayerId,group:GroupId) {
        let supporters=self.groups[group.index()].members.clone();
        for member in supporters {self.guild_finish_backing(member,group,who,OStatus::Void);}
    }

    /// Only people who personally pledged to this challenger may leave with them.
    pub(crate) fn guild_schism(&mut self,who:PlayerId,members:&[PlayerId])->Result<(),Failure> {
        let old=self.member_group(who)?;let mut leaving=members.to_vec();leaving.push(who);leaving.sort();leaving.dedup();
        if leaving.len()<2||leaving.len()>6||self.content.bands.names.is_empty()||leaving.iter().any(|member|!self.players.get(member.index()).is_some_and(|player|player.is_alive()&&player.group.is_some_and(|held|held.group==old&&(*member==who||held.backing==Some(who))))) {return Err(Failure::InvalidParams);}
        if leaving.len()==self.groups[old.index()].members.len() {let last=*leaving.last().expect("schism has members");self.players[last.index()].wallet.checked_add(self.groups[old.index()].purse).ok_or(Failure::InvalidParams)?;}
        let address=self.groups[old.index()].address;
        for &member in &leaving {self.guild_finish_backing(member,old,who,OStatus::Met);}
        for &member in &leaving {self.leave_group(member,GroupLeaveReason::Company)?;}
        let group=GroupId(u32::try_from(self.groups.len()).expect("groups fit"));
        let (name,name_serial)=self.fresh_group_name(group,who);
        let promise=CommitmentId(u32::try_from(self.standing.commitments.len()).expect("promises fit"));
        let recipient=*leaving.iter().find(|member|**member!=who).expect("schism has consenting companion");
        self.standing.commitments.push(Commitment {id:promise,created:self.time,created_by:who,recipient,proposal:Proposal::Membership,window:Window {start:self.time,end:SimTime(u32::MAX)},location:Some(address),obligations:leaving.iter().map(|member|Obligation {who:*member,duty:Duty::Membership(group),status:OStatus::Pending}).collect(),phase:CPhase::Open,via:None,receipt:None});
        let mut state=Group {id:group,name,name_serial,founded:self.time,dissolved:None,leader:Some(who),members:leaving.clone(),purse:0,address,loot_due:Vec::new(),store:Vec::new(),ledger:Vec::new(),dues:self.content.bands.dues,loot:self.content.bands.loot,last_dues_week:calendar_week(self.time),guild:GuildState::default()};
        state.note(self.time,who,LedgerKind::Founded,0,None);self.groups.push(state);
        for &member in &leaving {self.players[member.index()].group=Some(Membership {group,commitment:promise,earnings:0,joined:self.time,attack_order:None,knowledge_day:u32::MAX,standing:0,standing_terms:[0;5],backing:None,grievance:0,last_grievance:None});}
        self.record(Receipt::BandFounded {member:who,company:group,promise:Some(promise)},address);
        for member in leaving.into_iter().filter(|member|*member!=who) {self.groups[group.index()].note(self.time,member,LedgerKind::Joined,0,None);let evidence=self.joining_evidence(member);self.record_with_evidence(Receipt::GroupJoined {member,company:group,promise:Some(promise)},address,evidence,None);}
        self.guild_event(who,group,PoliticsEvent::Schism as u8,None,i32::try_from(old.0).expect("group fits receipt"));Ok(())
    }

    fn validate_guild_pair(&self,from:PlayerId,to:PlayerId,other:GroupId)->Result<GroupId,Failure> {
        let group=self.leader_group(from)?;
        if group==other||!self.groups.get(other.index()).is_some_and(|state|state.guild.level>0&&state.dissolved.is_none()&&state.leader==Some(to))||self.groups[group.index()].guild.level==0 {return Err(Failure::InvalidParams);}
        if !self.social_can_talk(from,to) {return Err(Failure::TargetUnavailable);}
        Ok(group)
    }

    pub(crate) fn validate_guild_pact(&self,from:PlayerId,to:PlayerId,group:GroupId,until:SimTime)->Result<(),Failure> {
        let own=self.validate_guild_pair(from,to,group)?;
        if until<=self.time||self.groups[own.index()].guild.level<4||self.groups[group.index()].guild.level<4||!self.guild_relation_fits(own,group)||!self.guild_relation_fits(group,own) {return Err(Failure::InvalidParams);}Ok(())
    }

    pub(crate) fn propose_guild_pact(&mut self,from:PlayerId,to:PlayerId,group:GroupId,until:SimTime,via:Option<StoryletId>)->Result<(),Failure> {
        self.validate_guild_pact(from,to,group,until)?;let own=self.member_group(from)?;
        let window=Window {start:self.time,end:until};
        let obligations=vec![Obligation {who:from,duty:Duty::GuildPact {group},status:OStatus::Pending},Obligation {who:to,duty:Duty::GuildPact {group:own},status:OStatus::Pending}];
        self.commit_proposal(from,to,Proposal::GuildPact {group,until},(window,None,obligations),via)
    }

    pub(crate) fn guild_accept_pact(&mut self,promise:CommitmentId) {
        let c=self.standing.commitments.get(promise.index()).expect("commitment ID is valid").clone();let Proposal::GuildPact {group,until}=c.proposal else{unreachable!("pact acceptance has pact terms")};
        let own=self.member_group(c.created_by).expect("pact terms validated");
        let previous=self.groups[own.index()].guild.stances.iter().find(|relation|relation.group==group).and_then(|relation|relation.promise);
        self.guild_end_pact(previous,OStatus::Withdrawn);
        for (a,b) in [(own,group),(group,own)] {self.guild_put_relation(a,b,GuildStance::Pact,until,Some(promise));}
        self.guild_event(c.created_by,own,PoliticsEvent::Pact as u8,Some(c.recipient),i32::try_from(group.0).expect("group fits"));
    }

    fn guild_relation_fits(&self,group:GroupId,other:GroupId)->bool {let stances=&self.groups[group.index()].guild.stances;stances.iter().any(|relation|relation.group==other)||stances.len()<8}

    fn guild_put_relation(&mut self,group:GroupId,other:GroupId,stance:GuildStance,until:SimTime,promise:Option<CommitmentId>) {
        let stances=&mut self.groups[group.index()].guild.stances;stances.retain(|relation|relation.group!=other);
        if stance!=GuildStance::Neutral {stances.push(GuildRelation {group:other,stance,until,promise});stances.sort_by_key(|relation|relation.group);}
    }

    /// A unilateral stance cannot manufacture the other leader's agreement.
    pub(crate) fn set_guild_stance(&mut self,who:PlayerId,other:GroupId,stance:GuildStance,until:SimTime)->Result<(),Failure> {
        let group=self.leader_group(who)?;
        if group==other||self.groups[group.index()].guild.level<4||!self.groups.get(other.index()).is_some_and(|state|state.guild.level>0&&state.dissolved.is_none())||!matches!(stance,GuildStance::Neutral|GuildStance::Feud)||stance!=GuildStance::Neutral&&(until<=self.time||!self.guild_relation_fits(group,other)) {return Err(Failure::InvalidParams);}
        let prior=self.groups[group.index()].guild.stances.iter().find(|relation|relation.group==other).cloned();
        if let Some(relation)=prior.filter(|relation|matches!(relation.stance,GuildStance::Pact|GuildStance::Merger)) {self.guild_end_pact(relation.promise,OStatus::Withdrawn);self.guild_put_relation(other,group,GuildStance::Neutral,self.time,None);}
        self.guild_put_relation(group,other,stance,until,None);
        self.guild_event(who,group,if stance==GuildStance::Feud {PoliticsEvent::Feud}else{PoliticsEvent::Neutral} as u8,None,i32::try_from(other.0).expect("group fits"));Ok(())
    }

    fn guild_end_pact(&mut self,promise:Option<CommitmentId>,status:OStatus) {
        if let Some(promise)=promise {let pending:Vec<_>=self.standing.commitments.get(promise.index()).expect("commitment ID is valid").obligations.iter().enumerate().filter_map(|(index,o)|(o.status==OStatus::Pending).then_some(index)).collect();for index in pending {self.terminal_obligation(promise,index,status.clone());}}
    }

    /// A vanished group leaves no enforceable promise or live counterpart stance.
    pub(crate) fn guild_dissolve_stances(&mut self,group:GroupId) {
        let relations=self.groups[group.index()].guild.stances.clone();
        for relation in relations {self.guild_end_pact(relation.promise,OStatus::Void);}
        self.groups[group.index()].guild.stances.clear();
        for raw in 0..self.groups.len() {
            let other=GroupId(u32::try_from(raw).expect("groups fit"));
            if let Some(relation)=self.groups[raw].guild.stances.iter().find(|relation|relation.group==group).cloned() {
                self.guild_end_pact(relation.promise,OStatus::Void);self.guild_put_relation(other,group,GuildStance::Neutral,self.time,None);
                if let Some(leader)=self.groups[raw].leader {self.guild_event(leader,other,PoliticsEvent::Neutral as u8,None,i32::try_from(group.0).expect("group fits"));}
            }
        }
    }

    pub(crate) fn guild_stance_review(&mut self,group:GroupId) {
        let expired:Vec<_>=self.groups[group.index()].guild.stances.iter().filter(|relation|relation.until<=self.time||self.groups[relation.group.index()].dissolved.is_some()).cloned().collect();
        for relation in expired {
            self.guild_end_pact(relation.promise,if relation.until<=self.time {OStatus::Met}else{OStatus::Void});self.guild_put_relation(group,relation.group,GuildStance::Neutral,self.time,None);
            if matches!(relation.stance,GuildStance::Pact|GuildStance::Merger) {self.guild_put_relation(relation.group,group,GuildStance::Neutral,self.time,None);}
            if let Some(leader)=self.groups[group.index()].leader {self.guild_event(leader,group,PoliticsEvent::Neutral as u8,None,i32::try_from(relation.group.0).expect("group fits"));}
        }
    }

    pub(crate) fn validate_guild_merger(&self,from:PlayerId,to:PlayerId,group:GroupId)->Result<(),Failure> {
        let own=self.leader_group(from)?;
        let target=self.groups.get(group.index()).filter(|state|state.guild.level>0&&state.dissolved.is_none()).ok_or(Failure::InvalidParams)?;
        if from==to||self.groups[own.index()].guild.level==0||!self.social_can_talk(from,to) {return Err(Failure::InvalidParams);}
        if target.leader==Some(to) {if own==group||!self.guild_relation_fits(own,group)||!self.guild_relation_fits(group,own) {return Err(Failure::InvalidParams);}}
        else {
            let source=self.member_group(to)?;
            if own!=group||!target.guild.stances.iter().any(|relation|relation.group==source&&relation.stance==GuildStance::Merger&&relation.until>self.time) {return Err(Failure::InvalidParams);}
            self.validate_guild_merger_room(to,group)?;
        }
        Ok(())
    }

    fn validate_guild_merger_room(&self,who:PlayerId,group:GroupId)->Result<(),Failure> {
        let state=&self.groups[group.index()];
        if state.members.len()>=self.guild_capacity(group) {return Err(Failure::PartyFull);}
        let old=self.member_group(who)?;
        if self.groups[old.index()].members.len()==1 {self.players[who.index()].wallet.checked_add(self.groups[old.index()].purse).ok_or(Failure::InvalidParams)?;}Ok(())
    }

    pub(crate) fn propose_guild_merger(&mut self,from:PlayerId,to:PlayerId,group:GroupId,via:Option<StoryletId>)->Result<(),Failure> {
        self.validate_guild_merger(from,to,group)?;
        self.commit_proposal(from,to,Proposal::GuildMerger {group},(Window {start:self.time,end:self.time.plus_minutes(u32::from(self.content.tuning.max_episode_minutes))},None,Vec::new()),via)
    }

    pub(crate) fn guild_accept_merger(&mut self,promise:CommitmentId) {
        let c=self.standing.commitments.get(promise.index()).expect("commitment ID is valid").clone();let Proposal::GuildMerger {group}=c.proposal else{unreachable!("merger acceptance has merger terms")};
        let own=self.member_group(c.created_by).expect("merger leader validated");
        if self.groups[group.index()].leader==Some(c.recipient) {
            let previous=self.groups[own.index()].guild.stances.iter().find(|relation|relation.group==group).and_then(|relation|relation.promise);
            self.guild_end_pact(previous,OStatus::Withdrawn);
            for (a,b) in [(own,group),(group,own)] {self.guild_put_relation(a,b,GuildStance::Merger,SimTime(u32::MAX),Some(promise));}
            self.standing.commitments.get_mut(promise.index()).expect("accepted commitment remains mutable").phase=CPhase::Closed;
        } else {
            self.leave_group(c.recipient,GroupLeaveReason::Company).expect("member move validated");
            self.groups[group.index()].members.push(c.recipient);self.groups[group.index()].members.sort();
            self.groups[group.index()].note(self.time,c.recipient,LedgerKind::Joined,0,None);
            self.players[c.recipient.index()].group=Some(Membership {group,commitment:promise,earnings:0,joined:self.time,attack_order:None,knowledge_day:u32::MAX,standing:0,standing_terms:[0;5],backing:None,grievance:0,last_grievance:None});
            let commitment=self.standing.commitments.get_mut(promise.index()).expect("accepted commitment remains mutable");commitment.window.end=SimTime(u32::MAX);commitment.obligations.push(Obligation {who:c.recipient,duty:Duty::Membership(group),status:OStatus::Pending});
            for who in [c.created_by,c.recipient] {self.players[who.index()].standing.commitments.retain(|id|*id!=promise);}
            let evidence=self.joining_evidence(c.recipient);self.record_with_evidence(Receipt::GroupJoined {member:c.recipient,company:group,promise:Some(promise)},self.players[c.recipient.index()].body.location,evidence,None);
        }
        self.guild_event(c.recipient,group,PoliticsEvent::Merger as u8,Some(c.created_by),i32::try_from(own.0).expect("group fits"));
    }

    pub(crate) fn cast_out(&mut self,who:PlayerId,member:PlayerId)->Result<(),Failure> {
        let group=self.guild_power(who,GuildPower::Recruiter)?;
        if who==member||self.groups[group.index()].leader==Some(member)||!self.groups[group.index()].members.contains(&member) {return Err(Failure::InvalidParams);}
        self.pay_sink(who,self.content.guilds.dismissal_cost,crate::ledger::MoneySink::Service)?;
        self.leave_group(member,GroupLeaveReason::Dismissed)?;
        let event=self.guild_event(who,group,PoliticsEvent::CastOut as u8,Some(member),0);
        let dissenters:Vec<_>=self.groups[group.index()].members.iter().copied().filter(|other|*other!=who&&self.players[other.index()].relations.iter().any(|tie|tie.to==member&&tie.friend)).collect();
        for other in dissenters {self.guild_grievance(other,3,Some(who),event);}
        Ok(())
    }

    /// The crime resolver supplies the marks; this module has no separate crime truth.
    pub(crate) fn guild_review_shelter(&mut self,group:GroupId,has_marked:bool,has_red:bool) {
        let state=&mut self.groups[group.index()];
        let shelter=state.guild.shelter&&has_marked;
        let shelter_changed=state.guild.sheltered_marked!=shelter;state.guild.sheltered_marked=shelter;
        let red=state.guild.shelter&&has_red&&state.guild.standards.contains(&GuildStandard::BloodOath);
        let changed=state.guild.red!=red;state.guild.red=red;let leader=state.leader;
        if red {
            let lost:Vec<_>=state.guild.halls.iter().copied().filter(|hall|self.content.locations[self.content.dwellings[hall.index()].location.index()].kind==a2_content::LocationKind::Town).collect();
            state.guild.halls.retain(|hall|!lost.contains(hall));
            for work in state.guild.works.iter_mut().filter(|work|lost.contains(&work.hall)) {work.lit=false;}
        }
        self.groups[group.index()].guild.prestige=self.guild_prestige(group);
        if let Some(leader)=leader {if shelter_changed&&shelter {self.guild_event(leader,group,PoliticsEvent::Shelter as u8,None,0);}if changed {self.guild_event(leader,group,PoliticsEvent::Red as u8,None,i32::from(red));}}
    }

    pub(crate) fn validate_bought_vote(&self,actor:PlayerId,group:GroupId,candidate:PlayerId)->Result<(),Failure> {
        if self.member_group(actor)?!=group||!self.guild_voters(group).contains(&actor) {return Err(Failure::InvalidParams);}
        let state=&self.groups[group.index()];let meeting=state.guild.meeting.as_ref().ok_or(Failure::InvalidParams)?;
        if self.time>=meeting.until||meeting.votes.iter().any(|vote|vote.0==actor)||candidate!=meeting.challenger&&state.leader!=Some(candidate) {return Err(Failure::InvalidParams);}Ok(())
    }

    pub(crate) fn bought_vote(&mut self,actor:PlayerId,group:GroupId,candidate:PlayerId,event:EventId)->Result<(),Failure> {
        self.validate_bought_vote(actor,group,candidate)?;
        let support=self.groups[group.index()].guild.meeting.as_ref().expect("vote validated").challenger==candidate;
        self.guild_vote_caused(actor,support,Some(event))
    }

    fn guild_protected_knowledge(&self,actor:PlayerId,group:GroupId)->Vec<Belief> {
        let state=&self.groups[group.index()];
        self.players[actor.index()].beliefs.iter().filter(|belief| {
            let name=self.content.runtime.fact_name(belief.key.kind);
            name==Some(FactName::Plot)&&belief.key.a==group.0
                ||state.guild.pool.iter().any(|fact|FactKey::from(&fact.fact)==belief.key)
                ||matches!(name,Some(FactName::RaidMeeting|FactName::RaidMeetingLocation))&&state.leader.is_some_and(|leader|belief.key.b==leader.0)
        }).cloned().collect()
    }

    pub(crate) fn validate_betray_group(&self,actor:PlayerId,group:GroupId,briber:PlayerId)->Result<(),Failure> {
        if self.member_group(actor)?!=group||actor==briber||!self.players.get(briber.index()).is_some_and(Player::is_alive)||self.players[briber.index()].group.is_some_and(|member|member.group==group)||self.guild_protected_knowledge(actor,group).is_empty() {return Err(Failure::InvalidParams);}
        if !self.social_can_talk(actor,briber) {return Err(Failure::TargetUnavailable);}Ok(())
    }

    pub(crate) fn betray_group(&mut self,actor:PlayerId,group:GroupId,briber:PlayerId,event:EventId)->Result<(),Failure> {
        self.validate_betray_group(actor,group,briber)?;
        for belief in self.guild_protected_knowledge(actor,group) {self.tell_fact_with_cause(actor,briber,belief,Some(event));}
        if let Some(challenger)=self.players[actor.index()].group.and_then(|member|member.backing) {self.guild_finish_backing(actor,group,challenger,OStatus::Broken(BreakReason::LeftEarly));}
        let causes=vec![a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}];
        self.record_with_causes(Receipt::GuildBetrayed {member:actor,other:Some(briber),company:group,detail:0},self.players[actor.index()].body.location,Some(Vec::new()),causes,None);Ok(())
    }
}

#[cfg(test)]
mod tests {
    include!("guild_campaign_tests.rs");
    use super::*;
    use crate::guilds::tests::accept;

    fn world(count:u16)->World {
        let initial=crate::guilds::tests::world();let mut content=initial.content.as_ref().clone();
        content.population.count=count;content.names=(0..count).map(|id|format!("Person {id}")).collect();
        content.guilds.levels=[6,12,20,30,40,48].into_iter().map(|members|a2_content::guilds::GuildLevel {members,..Default::default()}).collect();
        content.guilds.meeting_minutes=60;content.guilds.standing_benefit=10;content.guilds.standing_cost=4;content.guilds.grievance_weight=11;content.guilds.prestige_shelter_penalty=25;
        for name in ["guild-grievance","fact-learned","guild-standing-reviewed","guild-meeting-called","guild-vote-cast","guild-leader-deposed","guild-schism-founded","guild-plot-backed","guild-pact-made","guild-feud-declared","guild-stance-ended","guild-merger","guild-member-cast-out","guild-sheltered","guild-red","guild-betrayed","guild-plot-sounded","guild-constitution-changed"] {
            if content.chronicle_kinds.iter().any(|kind|kind.name==name) {continue;}
            content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:450,schema:crate::tests::shipped_schema(name),consequences:Vec::new(),magnitude_curve:None});
        }
        if !content.facts.iter().any(|fact|fact.name=="plot") {
            content.facts.push(a2_content::FactKindDef {id:FactKindId(u16::try_from(content.facts.len()).unwrap()),name:"plot".into(),args:vec![a2_content::FactType::Group,a2_content::FactType::Player],value:a2_content::FactType::Bool,secrecy:Permille::ONE,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:true,floor:0,cap:16});
        }
        World::new(&content,&a2_battle::BattlePack::default(),7)
    }

    fn guild(world:&mut World,rule:GuildRule) {
        accept(world,PlayerId(0),PlayerId(1));accept(world,PlayerId(0),PlayerId(2));
        world.groups[0].guild.level=1;world.charter(GroupId(0));world.groups[0].guild.rule=Some(rule);world.groups[0].guild.open_admission=true;
    }

    fn backing(world:&mut World,challenger:PlayerId,member:PlayerId,bribe:u32)->CommitmentId {
        world.propose(challenger,member,Proposal::GuildBacking {challenger,bribe},None).unwrap();
        let message=*world.players[member.index()].standing.inbox.last().unwrap();let promise=world.standing.messages[message.index()].commitment;
        world.reply(member,message,true).unwrap();promise
    }

    #[test]
    fn backing_is_a_live_pledge_and_transfers_only_the_offered_col() {
        let mut world=world(3);guild(&mut world,GuildRule::Assembly);
        let total=world.ledger_holdings().col;let before=(world.players[1].wallet,world.players[2].wallet);
        let promise=backing(&mut world,PlayerId(1),PlayerId(2),17);
        assert_eq!((world.players[1].wallet,world.players[2].wallet),(before.0-17,before.1+17));
        assert_eq!(world.ledger_holdings().col,total);assert_eq!(world.players[2].group.unwrap().backing,Some(PlayerId(1)));
        assert_eq!(world.standing.commitments.get(promise.index()).expect("commitment ID is valid").phase,CPhase::Open);
        world.deadline(promise);assert_eq!(world.standing.commitments.get(promise.index()).expect("commitment ID is valid").phase,CPhase::Open);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_private_offer_teaches_the_plot_even_when_refused() {
        let mut world=world(3);guild(&mut world,GuildRule::Founder);
        world.propose(PlayerId(1),PlayerId(2),Proposal::GuildBacking {challenger:PlayerId(1),bribe:0},None).unwrap();
        let message=*world.players[2].standing.inbox.last().unwrap();world.reply(PlayerId(2),message,false).unwrap();
        let kind=world.content.runtime.fact(FactName::Plot).unwrap();let key=FactKey {kind,a:0,b:1};
        assert!(world.players[2].beliefs.iter().any(|belief|belief.key==key&&belief.value==1));
        assert!(!world.players[0].beliefs.iter().any(|belief|belief.key==key));assert_eq!(world.players[2].group.unwrap().backing,None);
    }

    #[test]
    fn an_assembly_majority_changes_leader_and_keeps_the_old_leader_as_a_member() {
        let mut world=world(3);guild(&mut world,GuildRule::Assembly);
        let pledge=backing(&mut world,PlayerId(1),PlayerId(2),0);
        world.call_guild_meeting(PlayerId(1),PlayerId(1)).unwrap();
        world.guild_vote(PlayerId(1),true).unwrap();assert_eq!(world.groups[0].leader,Some(PlayerId(0)));
        world.guild_vote(PlayerId(2),true).unwrap();assert_eq!(world.groups[0].leader,Some(PlayerId(1)));
        assert_eq!(world.groups[0].members,[PlayerId(0),PlayerId(1),PlayerId(2)]);
        assert!(world.groups[0].guild.meeting.is_none());assert_eq!(world.standing.commitments.get(pledge.index()).expect("commitment ID is valid").phase,CPhase::Closed);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_large_assembly_can_gather_more_than_eight_personal_pledges() {
        let mut world=world(18);guild(&mut world,GuildRule::Assembly);world.groups[0].guild.level=2;
        for raw in 3..18 {accept(&mut world,PlayerId(0),PlayerId(raw));}
        for raw in 2..11 {backing(&mut world,PlayerId(1),PlayerId(raw),0);}
        assert!(world.players[1].standing.commitments.is_empty());assert_eq!(world.groups[0].guild.backing_promises.len(),9);
        assert_eq!(world.observe(PlayerId(1)).commitments.iter().filter(|c|matches!(c.proposal,Proposal::GuildBacking {..})&&c.state==a2_protocol::CommitmentState::Active).count(),9);
        world.call_guild_meeting(PlayerId(1),PlayerId(1)).unwrap();world.guild_vote(PlayerId(1),true).unwrap();
        for raw in 2..11 {world.guild_vote(PlayerId(raw),true).unwrap();}
        assert_eq!(world.groups[0].leader,Some(PlayerId(1)));assert!(world.groups[0].guild.backing_promises.is_empty());world.validate_invariants().unwrap();
    }

    #[test]
    fn council_voters_are_officers_and_the_founder_has_no_lawful_vote() {
        let mut world=world(3);guild(&mut world,GuildRule::Founder);let before=world.snapshot();
        assert_eq!(world.call_guild_meeting(PlayerId(0),PlayerId(1)),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
        world.groups[0].guild.rule=Some(GuildRule::Council);
        world.groups[0].guild.officers=vec![a2_protocol::GuildOfficer {person:PlayerId(1),power:GuildPower::Treasurer},a2_protocol::GuildOfficer {person:PlayerId(2),power:GuildPower::Marshal}];
        backing(&mut world,PlayerId(1),PlayerId(2),0);world.call_guild_meeting(PlayerId(1),PlayerId(1)).unwrap();
        let before=world.snapshot();assert_eq!(world.guild_vote(PlayerId(0),false),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
        world.guild_vote(PlayerId(1),true).unwrap();world.guild_vote(PlayerId(2),true).unwrap();assert_eq!(world.groups[0].leader,Some(PlayerId(1)));
    }

    #[test]
    fn a_failed_meeting_keeps_the_incumbent_and_releases_the_challenger() {
        let mut world=world(3);guild(&mut world,GuildRule::Assembly);backing(&mut world,PlayerId(1),PlayerId(2),0);
        world.call_guild_meeting(PlayerId(1),PlayerId(1)).unwrap();world.guild_vote(PlayerId(1),true).unwrap();
        world.time=world.time.plus_minutes(60);world.queue.retain(|(at,_),_|*at>=world.time);world.guild_meeting_review(GroupId(0));
        assert_eq!(world.groups[0].leader,Some(PlayerId(0)));assert_eq!(world.players[1].group.unwrap().group,GroupId(0));assert!(world.groups[0].guild.meeting.is_none());
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_schism_cannot_take_a_member_who_never_consented() {
        let mut world=world(3);guild(&mut world,GuildRule::Founder);let before=world.snapshot();
        assert_eq!(world.guild_schism(PlayerId(1),&[PlayerId(2)]),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
        backing(&mut world,PlayerId(1),PlayerId(2),0);let total=world.ledger_holdings().col;
        world.guild_schism(PlayerId(1),&[PlayerId(2)]).unwrap();
        assert_eq!(world.groups[0].members,[PlayerId(0)]);assert_eq!(world.groups[1].members,[PlayerId(1),PlayerId(2)]);
        assert_eq!(world.groups[1].leader,Some(PlayerId(1)));assert_eq!(world.groups[1].guild.level,0);assert_eq!(world.ledger_holdings().col,total);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_departed_challenger_releases_their_supporters_pledges() {
        let mut world=world(3);guild(&mut world,GuildRule::Founder);let promise=backing(&mut world,PlayerId(1),PlayerId(2),0);
        world.leave_group(PlayerId(1),GroupLeaveReason::Company).unwrap();
        assert_eq!(world.players[2].group.unwrap().backing,None);assert_eq!(world.standing.commitments.get(promise.index()).expect("commitment ID is valid").phase,CPhase::Closed);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn each_member_accepts_a_merger_for_themselves() {
        let mut world=world(5);guild(&mut world,GuildRule::Founder);accept(&mut world,PlayerId(3),PlayerId(4));world.groups[1].guild.level=1;world.charter(GroupId(1));world.groups[1].guild.rule=Some(GuildRule::Founder);
        world.propose(PlayerId(0),PlayerId(3),Proposal::GuildMerger {group:GroupId(1)},None).unwrap();let message=*world.players[3].standing.inbox.last().unwrap();world.reply(PlayerId(3),message,true).unwrap();
        assert_eq!(world.groups[0].members,[PlayerId(0),PlayerId(1),PlayerId(2)]);
        world.propose(PlayerId(3),PlayerId(1),Proposal::GuildMerger {group:GroupId(1)},None).unwrap();let message=*world.players[1].standing.inbox.last().unwrap();world.reply(PlayerId(1),message,true).unwrap();
        assert_eq!(world.players[1].group.unwrap().group,GroupId(1));assert_eq!(world.players[2].group.unwrap().group,GroupId(0));
        let promise=world.players[1].group.unwrap().commitment;world.deadline(promise);assert_eq!(world.standing.commitments.get(promise.index()).expect("commitment ID is valid").phase,CPhase::Open);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_pact_needs_two_leaders_and_ends_at_the_agreed_time() {
        let mut world=world(5);guild(&mut world,GuildRule::Founder);accept(&mut world,PlayerId(3),PlayerId(4));world.groups[0].guild.level=4;world.groups[1].guild.level=4;world.charter(GroupId(1));world.groups[1].guild.rule=Some(GuildRule::Founder);
        let until=world.time.plus_minutes(60);let before=world.snapshot();
        assert_eq!(world.set_guild_stance(PlayerId(0),GroupId(1),GuildStance::Pact,until),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
        world.propose(PlayerId(0),PlayerId(3),Proposal::GuildPact {group:GroupId(1),until},None).unwrap();let message=*world.players[3].standing.inbox.last().unwrap();world.reply(PlayerId(3),message,true).unwrap();
        assert_eq!(world.groups[0].guild.stances[0].stance,GuildStance::Pact);assert_eq!(world.groups[1].guild.stances[0].stance,GuildStance::Pact);
        world.time=until;world.queue.retain(|(at,_),_|*at>=world.time);world.guild_stance_review(GroupId(0));assert!(world.groups[0].guild.stances.is_empty());assert!(world.groups[1].guild.stances.is_empty());world.validate_invariants().unwrap();
    }

    #[test]
    fn standing_is_a_weekly_sum_of_the_members_own_terms() {
        let mut world=world(3);guild(&mut world,GuildRule::Founder);world.players[1].group.as_mut().unwrap().grievance=2;
        world.weekly_guild_standing(GroupId(0));let held=world.guild_standing(PlayerId(1));
        assert_eq!(held.total,held.benefits+held.costs+held.leader+held.grievances+held.name);assert_eq!(held.grievances,-22);
        world.players[2].group.as_mut().unwrap().standing=-10000;assert_eq!(world.guild_standing(PlayerId(1)),held);
        assert_eq!(world.observe(PlayerId(1)).me.group.unwrap().guild.standing,held);
    }

    #[test]
    fn a_hall_benefits_only_the_member_who_used_it() {
        let mut world=world(3);guild(&mut world,GuildRule::Founder);
        let content=std::sync::Arc::make_mut(&mut world.content);let hall=DwellingId(u16::try_from(content.dwellings.len()).unwrap());
        content.dwellings.push(a2_content::DwellingDef {id:hall,name:"Hall".into(),location:LocationId(0),rung:a2_content::DwellingRung::Lease,rent_weekly:Some(5),price:None,beds:6,comfort:2,features:Vec::new(),furnish_slots:10,describe:String::new(),drawback:String::new()});
        world.dwellings.push(Default::default());world.groups[0].guild.halls.push(hall);
        world.weekly_guild_standing(GroupId(0));assert_eq!(world.guild_standing(PlayerId(1)).benefits,0);
        world.record_with_decision(Receipt::Rest {resters:[PlayerId(1)].into(),minutes:60},LocationId(0),PlayerId(1));world.weekly_guild_standing(GroupId(0));
        assert_eq!(world.guild_standing(PlayerId(1)).benefits,10);assert_eq!(world.guild_standing(PlayerId(2)).benefits,0);
    }

    #[test]
    fn constitutional_changes_follow_the_existing_rule() {
        let mut world=world(3);guild(&mut world,GuildRule::Founder);
        world.guild_constitution(PlayerId(0),GuildRule::Assembly).unwrap();assert_eq!(world.groups[0].guild.rule,Some(GuildRule::Assembly));
        world.guild_constitution(PlayerId(0),GuildRule::Council).unwrap();assert_eq!(world.groups[0].guild.rule,Some(GuildRule::Assembly));
        world.guild_vote(PlayerId(0),true).unwrap();world.guild_vote(PlayerId(1),true).unwrap();assert_eq!(world.groups[0].guild.rule,Some(GuildRule::Council));
        assert_eq!(world.groups[0].leader,Some(PlayerId(0)));assert_eq!(world.groups[0].members.len(),3);
        world.groups[0].guild.rule=Some(GuildRule::Blade);world.guild_constitution(PlayerId(0),GuildRule::Founder).unwrap();assert_eq!(world.groups[0].guild.rule,Some(GuildRule::Blade));
        let before=world.snapshot();assert_eq!(world.guild_vote(PlayerId(1),true),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
        world.guild_duel_leadership(PlayerId(1),PlayerId(0)).unwrap();assert_eq!(world.groups[0].leader,Some(PlayerId(1)));assert_eq!(world.groups[0].guild.rule,Some(GuildRule::Founder));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_blood_oath_guild_turns_red_only_when_it_shelters_a_red_member_without_review_drift() {
        let mut world=world(3);guild(&mut world,GuildRule::Founder);
        let content=std::sync::Arc::make_mut(&mut world.content);
        let kind=FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(a2_content::FactKindDef {id:kind,name:"guild-deed".into(),args:vec![a2_content::FactType::Group,a2_content::FactType::Deed],value:a2_content::FactType::Yield,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:false,floor:0,cap:64});
        content.deeds.push(a2_content::DeedDef {id:DeedKindId(0),name:"renowned-work".into(),describe:String::new(),witness:a2_content::DeedWitness::Actors,unit:a2_content::DeedUnit::Event,every:1,weight:100,regard:0,news:Permille::ONE,decay_per_day:0});content.resolve_runtime().unwrap();
        world.players[0].beliefs.push(Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind,a:0,b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});world.sync_fame_fixture();
        world.groups[0].guild.shelter=true;world.groups[0].guild.standards.push(GuildStandard::BloodOath);
        world.guild_review_shelter(GroupId(0),false,false);assert!(!world.groups[0].guild.red);assert_eq!(world.groups[0].guild.prestige,100);
        world.guild_review_shelter(GroupId(0),true,false);assert!(!world.groups[0].guild.red);assert_eq!(world.groups[0].guild.prestige,75);
        let before=world.snapshot();world.guild_review_shelter(GroupId(0),true,false);assert_eq!(world.snapshot(),before);
        world.guild_review_shelter(GroupId(0),true,true);assert!(world.groups[0].guild.red);assert_eq!(world.groups[0].guild.prestige,75);
        assert_eq!(world.guild_prestige(GroupId(0)),75);
        world.guild_review_shelter(GroupId(0),false,false);assert!(!world.groups[0].guild.red);assert_eq!(world.groups[0].guild.prestige,100);
    }

    #[test]
    fn bought_votes_require_a_live_eligible_vote_and_betrayal_transfers_only_held_facts() {
        let mut world=world(4);guild(&mut world,GuildRule::Assembly);
        assert_eq!(world.validate_bought_vote(PlayerId(2),GroupId(0),PlayerId(1)),Err(Failure::InvalidParams));
        backing(&mut world,PlayerId(1),PlayerId(2),0);world.call_guild_meeting(PlayerId(1),PlayerId(1)).unwrap();
        world.validate_bought_vote(PlayerId(2),GroupId(0),PlayerId(0)).unwrap();
        let event=world.guild_event(PlayerId(2),GroupId(0),PoliticsEvent::Backing as u8,Some(PlayerId(1)),0);
        world.betray_group(PlayerId(2),GroupId(0),PlayerId(3),event).unwrap();let kind=world.content.runtime.fact(FactName::Plot).unwrap();
        assert!(world.players[3].beliefs.iter().any(|belief|belief.key==FactKey {kind,a:0,b:1}));assert_eq!(world.players[2].group.unwrap().backing,None);
        world.bought_vote(PlayerId(2),GroupId(0),PlayerId(0),event).unwrap();assert_eq!(world.validate_bought_vote(PlayerId(2),GroupId(0),PlayerId(0)),Err(Failure::InvalidParams));
        world.validate_invariants().unwrap();
    }
}

#[cfg(test)]
mod joined_tests {
    use super::*;

    #[test]
    fn places_are_joined_exactly_where_ways_lead_from_one_to_the_other() {
        let at=|places:&[(u16,u16)]|places.iter().map(|&(from,to)|(LocationId(from),LocationId(to))).collect::<Vec<_>>();
        // Ways come in the pack's order, so a chain may be read from its far end.
        let mut joined=joined_places(8,at(&[(6,5),(4,5),(1,2),(4,2)]).into_iter());
        let here=first_of(&mut joined,LocationId(6));
        let reached:Vec<u16>=(0..8).filter(|&place|first_of(&mut joined,LocationId(place))==here).collect();
        assert_eq!(reached,[1,2,4,5,6]);
        let mut apart=joined_places(3,std::iter::empty());
        assert_ne!(first_of(&mut apart,LocationId(0)),first_of(&mut apart,LocationId(2)));
    }

    impl World {
        pub(crate) fn a_bed_is_found_alike_by_walk_and_by_reading(&self) {
            let (mut joined_beds,mut cut_off)=(0,0);
            let content=&self.content;let count=u16::try_from(content.locations.len()).unwrap();
            for person in self.players.iter() {
                let mut joined=joined_places(content.locations.len(),person.map.ways().filter(|way|person.map.open(*way)).map(|way|{let edge=&content.edges[way.index()];(edge.from,edge.to)}));
                let here=first_of(&mut joined,person.body.location);
                // Beds from the first place of the pack, and from places further on that the person has often never been to.
                for from in [0,count/60,count/9,count/2] {
                    let beds:Vec<_>=(from..count).step_by(7).map(LocationId).collect();
                    let read=beds.iter().copied().find(|at|first_of(&mut joined,*at)==here);
                    assert_eq!(first_joined(content,&person.map,person.body.location,beds[0],beds[1..].iter().copied()),read);
                    if read.is_some() {joined_beds+=1;} else {cut_off+=1;}
                }
            }
            assert!(joined_beds>0&&cut_off>0,"some beds are joined ({joined_beds}) and some not ({cut_off})");
        }
    }
}

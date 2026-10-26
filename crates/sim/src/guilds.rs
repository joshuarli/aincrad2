//! Persistent travelling companies: people make every decision; a band only holds state.
use crate::receipt::Receipt;
use a2_base::{ids::*,SimTime};
use a2_protocol::{Bundle,Failure,Good,GroupLeaveReason,GroupLoot,GroupStatus,Proposal,Window};
use serde::{Deserialize,Serialize};
use crate::{state::*,World};
pub(crate) use crate::state::calendar_week;

const LEDGER_ENTRIES:usize=16;
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct Membership {pub group:GroupId,pub commitment:CommitmentId,pub earnings:u32,pub joined:SimTime,pub attack_order:Option<(PlayerId,PlayerId)>,pub knowledge_day:u32,pub standing:i16,pub standing_terms:[i16;5],pub backing:Option<PlayerId>,pub grievance:u8,pub last_grievance:Option<(EventId,u8)>}
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub enum LedgerKind { Founded,Joined,Left,DuesPaid,DuesBroken,Given,Paid,Stored,Taken,Policy }
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct LedgerEntry {pub at:SimTime,pub who:PlayerId,pub kind:LedgerKind,pub amount:u32,pub reason:Option<GroupLeaveReason>,pub counterparty:Option<PlayerId>,pub good:Option<Good>}
impl Group {
    /// The name the band goes by, unique among the bands of a world.
    pub fn title(&self,bands:&a2_content::BandRules)->String {bands.title(self.name,self.name_serial)}
}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct Group {
    pub id:GroupId,pub name:GroupNameId,
    /// How many bands took this bank name before this one: with the name it identifies the band uniquely.
    pub name_serial:u32,pub founded:SimTime,pub dissolved:Option<SimTime>,
    pub leader:Option<PlayerId>,pub members:Vec<PlayerId>,pub purse:u32,pub address:LocationId,
    /// Pieces carried home for the store; ownership remains with their carrier until delivery.
    pub loot_due:Vec<ItemId>,pub store:Vec<a2_protocol::Lot>,pub ledger:Vec<LedgerEntry>,pub dues:u8,pub loot:GroupLoot,
    pub last_dues_week:u32,
    pub guild:GuildState,
}
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct GuildState {
 pub backing_promises:Vec<CommitmentId>,pub combat_commands:Vec<a2_protocol::GuildCombatCommand>,pub visitors:Vec<(PlayerId,SimTime)>,pub deeds:Vec<u32>,pub level:u8,pub rule:Option<a2_protocol::GuildRule>,pub heir:Option<PlayerId>,pub prestige:u32,
 pub officers:Vec<a2_protocol::GuildOfficer>,pub halls:Vec<DwellingId>,pub works:Vec<a2_protocol::GuildBuiltWork>,
 pub standards:Vec<a2_protocol::GuildStandard>,pub standards_changed:Option<SimTime>,pub squads:Vec<a2_protocol::GuildSquad>,
 pub aim:Option<a2_protocol::GuildAim>,pub probation_days:u16,pub open_admission:bool,pub shelter:bool,pub sheltered_marked:bool,pub red:bool,
 pub pool:Vec<a2_protocol::BeliefStatus>,pub meeting:Option<a2_protocol::GuildMeeting>,pub stances:Vec<a2_protocol::GuildRelation>,pub missed_fees:u8,
}
impl Group {
    pub(crate) fn note(&mut self,at:SimTime,who:PlayerId,kind:LedgerKind,amount:u32,reason:Option<GroupLeaveReason>) {
        if self.ledger.len()==LEDGER_ENTRIES {self.ledger.remove(0);}
        self.ledger.push(LedgerEntry {at,who,kind,amount,reason,counterparty:None,good:None});
    }
    fn goods(&mut self,at:SimTime,who:PlayerId,kind:LedgerKind,of:PlayerId,good:&Good) {
        self.note(at,who,kind,0,None);
        let entry=self.ledger.last_mut().expect("movement has a ledger entry");entry.counterparty=Some(of);entry.good=Some(good.clone());
    }
}
impl World {
    /// Draws the bank name of a band being founded and counts the bands, ended ones too, that
    /// took it before: that count makes its title unique in the world. The draw is keyed by
    /// the band and its founder.
    pub(crate) fn fresh_group_name(&self,id:GroupId,founder:PlayerId)->(GroupNameId,u32) {
        let name=GroupNameId(u16::try_from(crate::rng::stream(self.seed,crate::rng::RngTag::GroupNames,u64::from(id.0),u64::from(founder.0)).range(0,u32::try_from(self.content.bands.names.len()).expect("name bank fits"))).expect("group name fits"));
        (name,u32::try_from(self.groups.iter().filter(|group|group.name==name).count()).expect("bands fit"))
    }
    pub(crate) fn validate_membership(&self,from:PlayerId,to:PlayerId)->Result<(),Failure> {
        if !self.social_can_talk(from,to)||self.players[from.index()].body.location!=self.players[to.index()].body.location {return Err(Failure::TargetUnavailable);}
        if self.content.bands.names.is_empty()||self.players[to.index()].group.is_some_and(|held|self.players[from.index()].group.is_none_or(|inviter|held.group==inviter.group)||self.groups[self.players[from.index()].group.expect("registered inviter").group.index()].guild.level==0) {return Err(Failure::InvalidParams);}
        if let Some(member)=self.players[from.index()].group {
            let group=&self.groups[member.group.index()];
            if self.guild_power(from,a2_protocol::GuildPower::Recruiter).is_err() {return Err(Failure::InvalidParams);}
            if group.guild.level>0&&!group.guild.open_admission {return Err(Failure::NotAllowedHere);}
            if group.members.len()>=self.guild_capacity(group.id) {return Err(Failure::PartyFull);}
        }
        Ok(())
    }
    pub(crate) fn propose_membership(&mut self,from:PlayerId,to:PlayerId,via:Option<StoryletId>)->Result<(),Failure> {
        self.validate_membership(from,to)?;
        let window=Window {start:self.time,end:self.time.plus_minutes(u32::from(self.content.tuning.max_episode_minutes))};
        self.commit_proposal(from,to,Proposal::Membership,(window,Some(self.players[from.index()].body.location),Vec::new()),via)
    }
    pub(crate) fn accept_membership(&mut self,promise:CommitmentId) {
        let (from,to)={let c=&self.standing.commitments.get(promise.index()).expect("commitment ID is valid");(c.created_by,c.recipient)};
        let group=if let Some(member)=self.players[from.index()].group {member.group} else {
            let id=GroupId(u32::try_from(self.groups.len()).expect("groups fit"));
            let (name,name_serial)=self.fresh_group_name(id,from);
            let address=self.players[from.index()].home.dwelling.map_or(self.players[from.index()].body.location,|home|self.content.dwellings[home.index()].location);
            self.groups.push(Group {id,name,name_serial,founded:self.time,dissolved:None,leader:Some(from),members:vec![from],purse:0,address,loot_due:Vec::new(),store:Vec::new(),ledger:Vec::new(),dues:self.content.bands.dues,loot:self.content.bands.loot,last_dues_week:calendar_week(self.time),guild:GuildState::default()});
            self.players[from.index()].group=Some(Membership {group:id,commitment:promise,earnings:0,joined:self.time,attack_order:None,knowledge_day:u32::MAX,standing:0,standing_terms:[0;5],backing:None,grievance:0,last_grievance:None});
            self.standing.commitments.get_mut(promise.index()).expect("accepted commitment remains mutable").obligations.push(Obligation {who:from,duty:Duty::Membership(id),status:OStatus::Pending});
            self.groups[id.index()].note(self.time,from,LedgerKind::Founded,0,None);
            self.record(Receipt::BandFounded {member:from,company:id,promise:Some(promise)},self.players[from.index()].body.location);
            id
        };
        if self.players[to.index()].group.is_some(){self.leave_group(to,GroupLeaveReason::Company).expect("accepted poaching validates departure");}
        let state=&mut self.groups[group.index()];state.members.push(to);state.members.sort();state.note(self.time,to,LedgerKind::Joined,0,None);
        self.players[to.index()].group=Some(Membership {group,commitment:promise,earnings:0,joined:self.time,attack_order:None,knowledge_day:u32::MAX,standing:0,standing_terms:[0;5],backing:None,grievance:0,last_grievance:None});
        let commitment=self.standing.commitments.get_mut(promise.index()).expect("accepted commitment remains mutable");commitment.window.end=SimTime(u32::MAX);commitment.obligations.push(Obligation {who:to,duty:Duty::Membership(group),status:OStatus::Pending});
        for who in [from,to] {self.players[who.index()].standing.commitments.retain(|&id|id!=promise);}
        let evidence=self.joining_evidence(to);self.record_with_evidence(Receipt::GroupJoined {member:to,company:group,promise:Some(promise)},self.players[to.index()].body.location,evidence,None);
    }
    pub fn leave_group(&mut self,who:PlayerId,reason:GroupLeaveReason)->Result<(),Failure> {
        self.leave_group_caused(who,reason,None)
    }
    pub(crate) fn leave_group_caused(&mut self,who:PlayerId,reason:GroupLeaveReason,cause:Option<EventId>)->Result<(),Failure> {
        let member=self.players[who.index()].group.ok_or(Failure::InvalidParams)?;
        let group=member.group;
        if self.groups[group.index()].members.len()==1&&self.players[who.index()].wallet.checked_add(self.groups[group.index()].purse).is_none(){return Err(Failure::InvalidParams);}
        let promise=&self.standing.commitments.get(member.commitment.index()).expect("commitment ID is valid");
        let index=promise.obligations.iter().position(|o|o.who==who&&matches!(o.duty,Duty::Membership(id) if id==group)&&o.status==OStatus::Pending).expect("membership has a live obligation");
        self.guild_departure(who,group);
        let was_leader=self.groups[group.index()].leader==Some(who);
        self.players[who.index()].group=None;
        self.groups[group.index()].loot_due.retain(|item|self.items[item.index()].owner!=ItemOwner::Player(who));
        let state=&mut self.groups[group.index()];state.members.retain(|&id|id!=who);state.note(self.time,who,LedgerKind::Left,0,Some(reason));
        if state.leader==Some(who) {state.leader=state.members.first().copied();}
        if state.members.is_empty() {state.dissolved=Some(self.time);}
        if was_leader {self.guild_succession(group,who);}
        self.terminal_obligation(member.commitment,index,if reason==GroupLeaveReason::Death {OStatus::Void}else{OStatus::Withdrawn});
        let causes=cause.into_iter().map(|event|a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}).collect();
        let departure=self.record_with_causes(Receipt::GroupLeft {member:who,promise:Some(member.commitment),company:group,reason:reason as i32},self.players[who.index()].body.location,Some(Vec::new()),causes,None);
        if reason==GroupLeaveReason::Dismissed&&self.groups[group.index()].guild.level>0 {
            let friends:Vec<_>=self.groups[group.index()].members.iter().copied().filter(|member|self.players[member.index()].relations.iter().any(|edge|edge.to==who&&edge.friend)).collect();
            for friend in friends {self.guild_grievance(friend,2,Some(who),departure);}
        }
        if self.groups[group.index()].dissolved.is_some() {
            let purse=std::mem::take(&mut self.groups[group.index()].purse);
            self.players[who.index()].wallet=self.players[who.index()].wallet.checked_add(purse).expect("return of purse was validated");
            let address=self.groups[group.index()].address;
            for lot in std::mem::take(&mut self.groups[group.index()].store) {
                if let Good::Item {item}=lot.good {self.transfer_item(item,ItemOwner::Location(address));}
                else {self.discard_good(&lot.good,crate::ledger::Loss::Lost);}
            }
            self.guild_dissolve_stances(group);
            self.groups[group.index()].guild=GuildState::default();
            self.groups[group.index()].ledger=Vec::new();self.groups[group.index()].members=Vec::new();self.groups[group.index()].loot_due=Vec::new();
            self.record(Receipt::GroupDissolved {member:who,company:group},self.players[who.index()].body.location);
        }
        Ok(())
    }
    /// Only money earned after joining contributes to the week's dues; birth purses,
    /// inheritance and money returned from the common purse are not earnings.
    pub(crate) fn note_group_earnings(&mut self,who:PlayerId,amount:u32) {
        let Some(member)=self.players[who.index()].group else{return;};
        let group=member.group;let rate=self.groups[group.index()].dues;
        let next=member.earnings.checked_add(amount).expect("weekly earnings fit");
        self.players[who.index()].group.as_mut().expect("member").earnings=next;
        if self.groups[group.index()].guild.level>=2 {
            let share=|earned|u32::try_from(a2_base::fixed::mul_div(i64::from(earned),i64::from(rate),10)).expect("source dues fit");
            let due=share(next)-share(member.earnings);
            self.players[who.index()].wallet=self.players[who.index()].wallet.checked_sub(due).expect("dues taken from credited earnings");
            self.groups[group.index()].purse=self.groups[group.index()].purse.checked_add(due).expect("purse fits");
            if due>0 {self.groups[group.index()].note(self.time,who,LedgerKind::DuesPaid,due,None);}
        }
    }
    pub(crate) fn day_groups(&mut self) {
        self.daily_guild_squads();
        let meal=u32::from(self.content.guilds.mess_minute);
        if self.time.minute_of_day()<meal&&self.groups.iter().any(|group|group.guild.works.iter().any(|work|work.kind==a2_protocol::GuildWork::Mess&&work.lit)) {
            self.schedule(self.time.plus_minutes(meal-self.time.minute_of_day()),EventKind::GuildMeal {day:self.time.day()});
        }
        for raw in 0..self.groups.len(){if self.groups[raw].dissolved.is_none(){let group=GroupId(u32::try_from(raw).expect("group fits"));self.guild_meeting_review(group);self.guild_stance_review(group);}}
        let week=calendar_week(self.time);
        for raw in 0..self.groups.len() {
            let group=GroupId(u32::try_from(raw).expect("group fits"));
            if self.groups[raw].dissolved.is_some()||self.groups[raw].last_dues_week>=week {continue;}
            self.groups[raw].last_dues_week=week;
            let rate=self.groups[raw].dues;let members=self.groups[raw].members.clone();
            for who in members {
                if !self.players[who.index()].group.is_some_and(|member|member.group==group) {continue;}
                let member=self.players[who.index()].group.as_mut().expect("roster holds memberships");
                let due=u32::try_from(a2_base::fixed::mul_div(i64::from(member.earnings),i64::from(rate),10)).expect("dues fit");
                member.earnings=0;
                if due==0||self.groups[raw].guild.level>=2 {continue;}
                let id=CommitmentId(u32::try_from(self.standing.commitments.len()).expect("commitments fit"));
                let leader=self.groups[raw].leader.expect("living band has a leader");
                let window=Window {start:self.time,end:self.time.plus_minutes(1)};
                self.standing.commitments.push(Commitment {receipt:None,id,created:self.time,created_by:who,recipient:leader,proposal:Proposal::Pay {amount:due,at:self.groups[raw].address,window:window.clone()},window,location:None,obligations:vec![Obligation {who,duty:Duty::Dues {group,amount:due},status:OStatus::Pending}],phase:CPhase::Open,via:None});
                self.record(Receipt::CommitmentProposed {proposer:who,recipient:leader,promise:id,expected_answer:None},self.players[who.index()].body.location);
                let paid=self.players[who.index()].wallet>=due;
                if paid {self.players[who.index()].wallet-=due;self.groups[raw].purse=self.groups[raw].purse.checked_add(due).expect("purse overflow");}
                self.terminal_obligation(id,0,if paid {OStatus::Met}else{OStatus::Broken(BreakReason::InsufficientCol)});
                self.groups[raw].note(self.time,who,if paid {LedgerKind::DuesPaid}else{LedgerKind::DuesBroken},due,None);
                self.record(if paid {Receipt::GroupDues {member:who,company:group,promise:Some(id),amount:i32::try_from(due).expect("dues fit receipt")}} else {Receipt::GroupDuesBroken {member:who,company:group,promise:Some(id),amount:i32::try_from(due).expect("dues fit receipt")}},self.players[who.index()].body.location);
            }
            self.weekly_guild_admin(group);
            self.weekly_guild_works(group);
            self.weekly_guild_standing(group);
        }
    }
    pub(crate) fn member_group(&self,who:PlayerId)->Result<GroupId,Failure> {self.players[who.index()].group.map(|member|member.group).ok_or(Failure::InvalidParams)}
    pub(crate) fn leader_group(&self,who:PlayerId)->Result<GroupId,Failure> {let id=self.member_group(who)?;if self.groups[id.index()].leader!=Some(who){return Err(Failure::InvalidParams);}Ok(id)}
    pub(crate) fn group_policy(&mut self,who:PlayerId,dues:u8,loot:GroupLoot)->Result<(),Failure> {
        if dues>10 {return Err(Failure::InvalidParams);}let group=self.leader_group(who)?;
        let prior=(self.groups[group.index()].dues,self.groups[group.index()].loot);
        self.groups[group.index()].dues=dues;self.groups[group.index()].loot=loot;self.groups[group.index()].note(self.time,who,LedgerKind::Policy,u32::from(dues),None);
        if prior.0!=dues {let event=self.record(Receipt::GroupPolicyChanged {member:who,company:group,promise:None,amount:i32::from(dues)},self.players[who.index()].body.location);if dues>prior.0 {for member in self.groups[group.index()].members.clone().into_iter().filter(|member|*member!=who){self.guild_grievance(member,0,Some(who),event);}}}
        if prior.1!=loot {self.record(Receipt::GroupLootChanged {member:who,company:group,policy:i32::try_from(loot.index()).expect("loot policy fits")},self.players[who.index()].body.location);}Ok(())
    }
    pub(crate) fn give_purse(&mut self,who:PlayerId,amount:u32)->Result<(),Failure> {
        let group=self.member_group(who)?;if amount==0||amount>i32::MAX as u32{return Err(Failure::InvalidParams);}if self.players[who.index()].wallet<amount{return Err(Failure::InsufficientCol);}
        let total=self.groups[group.index()].purse.checked_add(amount).ok_or(Failure::InvalidParams)?;
        self.players[who.index()].wallet-=amount;self.groups[group.index()].purse=total;self.groups[group.index()].note(self.time,who,LedgerKind::Given,amount,None);
        self.record(Receipt::PurseGiven {member:who,company:group,promise:None,amount:amount as i32},self.players[who.index()].body.location);Ok(())
    }
    pub(crate) fn pay_from_purse(&mut self,who:PlayerId,to:PlayerId,amount:u32)->Result<(),Failure> {
        let group=self.guild_power(who,a2_protocol::GuildPower::Treasurer)?;if amount==0||amount>i32::MAX as u32||!self.players.get(to.index()).is_some_and(Player::is_alive){return Err(Failure::InvalidParams);}
        if self.groups[group.index()].purse<amount {return Err(Failure::InsufficientCol);}
        let total=self.players[to.index()].wallet.checked_add(amount).ok_or(Failure::InvalidParams)?;
        self.groups[group.index()].purse-=amount;self.players[to.index()].wallet=total;self.groups[group.index()].note(self.time,who,LedgerKind::Paid,amount,None);
        self.groups[group.index()].ledger.last_mut().expect("payment has a ledger entry").counterparty=Some(to);
        let event=self.record(Receipt::PursePaid {member:who,recipient:to,promise:None,company:group,amount:amount as i32},self.players[who.index()].body.location);self.guild_open_hand(who,to,event);Ok(())
    }
    fn group_store_here(&self,who:PlayerId)->Result<GroupId,Failure> {let group=self.member_group(who)?;if self.players[who.index()].body.location!=self.groups[group.index()].address {return Err(Failure::NotAtLocation);}Ok(group)}
    pub(crate) fn group_stow(&mut self,who:PlayerId,bundle:&Bundle)->Result<(),Failure> {
        let group=self.group_store_here(who)?;if bundle.goods.is_empty(){return Err(Failure::InvalidParams);}self.refuse_cooked_in_store(bundle)?;
        // The company's table is every member's: nobody stows what they know to harm.
        if self.bundle_known_harmful(who,bundle) {return Err(Failure::HarmfulFood);}
        let mut store=self.groups[group.index()].store.clone();let mut unique=std::collections::BTreeSet::new();
        for good in &bundle.goods {if matches!(good,Good::Col {..}|Good::Fact {..}) {return Err(Failure::InvalidParams);}if let Good::Item {item}=good {if !unique.insert(*item){return Err(Failure::MissingItems);}}crate::life::home::put(&mut store,who,good)?;}
        if self.guild_store_used(group,store.iter().map(|lot|&lot.good))>self.guild_store_places(group){return Err(Failure::NoRoom);}
        let before=self.players[who.index()].clone();let tuning_before=self.tuning_trace.clone();self.tuning_transfer_begin(who);
        for good in &bundle.goods {if let Err(error)=self.give_up(who,good){self.players[who.index()]=before;self.tuning_trace=tuning_before;return Err(error);}}
        for good in &bundle.goods {self.tuning_store_put(who,crate::tuning_trace::TraceStore::Group(group),good);}
        self.groups[group.index()].store=store;
        for item in unique {self.transfer_item(item,ItemOwner::Group(group));}
        for good in &bundle.goods {self.groups[group.index()].goods(self.time,who,LedgerKind::Stored,who,good);}self.record(Receipt::GroupStored {member:who,company:group,promise:None},self.players[who.index()].body.location);Ok(())
    }
    pub(crate) fn group_take(&mut self,who:PlayerId,bundle:&Bundle)->Result<(),Failure> {
        let group=self.group_store_here(who)?;if self.guild_rank(who)==a2_protocol::GuildRank::Recruit{return Err(Failure::InvalidParams);}if bundle.goods.is_empty(){return Err(Failure::InvalidParams);}
        let mut store=self.groups[group.index()].store.clone();let mut unique=std::collections::BTreeSet::new();let mut taken=Vec::new();
        for good in &bundle.goods {if let Good::Item {item}=good {if !unique.insert(*item){return Err(Failure::MissingItems);}}taken.extend(crate::life::home::draw(&mut store,who,good)?);}
        let person=&self.players[who.index()];if person.unique_items.len()+unique.len()>16||!crate::life::apothecary::fits_all(&self.content,person,bundle.goods.iter()){return Err(Failure::NoRoom);}
        let before=person.clone();let tuning_before=self.tuning_trace.clone();
        for good in bundle.goods.iter().filter(|good|!matches!(good,Good::Item {..})) {if let Err(error)=self.receive(who,good){self.players[who.index()]=before;self.tuning_trace=tuning_before;return Err(error);}}
        self.groups[group.index()].store=store;for item in unique {self.transfer_item(item,ItemOwner::Player(who));}
        for (of,good) in taken {self.tuning_store_take(who,crate::tuning_trace::TraceStore::Group(group),of,&good);self.groups[group.index()].goods(self.time,who,LedgerKind::Taken,of,&good);}self.record(Receipt::GroupTaken {member:who,company:group,promise:None},self.players[who.index()].body.location);Ok(())
    }
    /// A company controls loot only when the whole winning company belongs to it.
    /// Outsiders retain the ordinary party rules, and membership alone grants nothing.
    pub(crate) fn fighting_group(&self,members:&[PlayerId])->Option<GroupId> {
        if members.len()<2 {return None;}
        let group=self.players[members[0].index()].group?.group;
        members.iter().all(|member|self.players[member.index()].group.is_some_and(|held|held.group==group)).then_some(group)
    }
    pub(crate) fn carry_group_loot(&mut self,group:GroupId,who:PlayerId,item:ItemId) {
        self.groups[group.index()].loot_due.push(item);self.groups[group.index()].loot_due.sort();
        self.record(Receipt::GroupLootCarried {member:who,piece:item,company:group},self.players[who.index()].body.location);
    }
    pub(crate) fn observe_group(&self,who:PlayerId)->Option<GroupStatus> {
        let member=self.players[who.index()].group?;let group=&self.groups[member.group.index()];
        Some(GroupStatus {group:group.id,name:group.title(&self.content.bands),leader:group.leader,members:group.members.clone(),purse:group.purse,dues:group.dues,owed:if group.guild.level>=2 {0}else{u32::try_from(a2_base::fixed::mul_div(i64::from(member.earnings),i64::from(group.dues),10)).expect("dues fit")},loot:group.loot,address:group.address,loot_due:group.loot_due.iter().copied().filter(|item|self.items[item.index()].owner==ItemOwner::Player(who)).collect(),store:if self.players[who.index()].body.location==group.address {group.store.clone()}else{Vec::new()},guild:self.guild_status(who,group)})
    }
    pub(crate) fn validate_groups(&self)->Result<(),String> {
        let mut taken=vec![0u32;self.content.bands.names.len()];
        for (index,group) in self.groups.iter().enumerate() {
            self.validate_guild_state(group)?;
            if group.guild.level>0&&self.chartered.binary_search(&group.id).is_err() {return Err("a guild is missing from the chartered index".into());}
            // Titles are unique: each band holds the next unused serial of its bank name.
            if let Some(held)=taken.get_mut(group.name.index()) {if group.name_serial!=*held {return Err("group title is not the next of its name".into());}*held+=1;}
            if group.id.index()!=index||group.name.index()>=self.content.bands.names.len()||group.members.len()>self.guild_capacity(group.id)||group.members.windows(2).any(|pair|pair[0]>=pair[1])||group.ledger.len()>LEDGER_ENTRIES||group.store.len()>a2_model::reckon::MAX_STORE||group.address.index()>=self.locations.len(){return Err("group bounds violated".into());}
            if group.dues>10||group.loot_due.len()>self.guild_capacity(group.id)*16||group.loot_due.windows(2).any(|pair|pair[0]>=pair[1])||group.loot_due.iter().any(|item|!self.items.get(item.index()).is_some_and(|item|matches!(item.owner,ItemOwner::Player(who) if group.members.contains(&who)))) {return Err("carried group loot violated".into());}
            let sound=|good:&Good|match good {
                Good::Item {item}=>self.items.get(item.index()).is_some_and(|item|item.owner==ItemOwner::Group(group.id)),
                Good::Items {kind,qty}=>kind.index()<self.content.items.len()&&*qty>0,
                Good::Graded {kind,grade,qty}=>kind.index()<self.content.items.len()&&(1..=5).contains(grade)&&*qty>0,
                Good::Stock {amount,..}=>*amount>0,Good::Parts {qty,..}=>*qty>0,Good::Col {..}|Good::Fact {..}=>false,
            };
            if group.store.iter().any(|lot|lot.by.index()>=self.players.len()||!sound(&lot.good)) {return Err("group store violated".into());}
            if group.members.is_empty()!=group.dissolved.is_some()||group.leader.is_some_and(|leader|!group.members.contains(&leader))||!group.members.is_empty()&&group.leader.is_none(){return Err("group lifecycle violated".into());}
            for &who in &group.members {if !self.players.get(who.index()).is_some_and(|player|player.is_alive()&&player.group.is_some_and(|member|member.group==group.id)) {return Err("group roster violated".into());}}
        }
        for player in &self.players {if let Some(member)=player.group {
            if !self.groups.get(member.group.index()).is_some_and(|group|group.members.contains(&player.id))||!self.standing.commitments.get(member.commitment.index()).is_some_and(|promise|promise.obligations.iter().any(|o|o.who==player.id&&o.duty==Duty::Membership(member.group)&&((promise.phase==CPhase::Open&&o.status==OStatus::Pending)||(self.ended.is_some()&&promise.phase==CPhase::Closed&&o.status==OStatus::Void)))){return Err("membership commitment violated".into());}
        }}Ok(())
    }
}
#[cfg(test)] pub(crate) mod tests;

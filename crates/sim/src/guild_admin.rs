//! Registration, delegated powers and halls mutate through the same public acts.
use a2_base::ids::*;
use a2_protocol::*;
use crate::{World,state::*,guilds::{Group,LedgerKind}};
impl World {
    pub(crate) fn guild_capacity(&self,group:GroupId)->usize {
        self.content.guilds.levels.get(usize::from(self.groups[group.index()].guild.level)).map_or(6,|level|usize::from(level.members))
    }
    pub(crate) fn guild_power(&self,who:PlayerId,power:GuildPower)->Result<GroupId,Failure> {
        let group=self.member_group(who)?;let state=&self.groups[group.index()];
        if state.guild.level==0 {return if state.leader==Some(who){Ok(group)}else{Err(Failure::InvalidParams)};}
        if let Some(office)=state.guild.officers.iter().find(|office|office.power==power) {
            if office.person==who {return Ok(group);}return Err(Failure::InvalidParams);
        }
        if state.leader==Some(who){Ok(group)}else{Err(Failure::InvalidParams)}
    }
    pub(crate) fn guild_rank(&self,who:PlayerId)->GuildRank {
        let group=&self.groups[self.players[who.index()].group.expect("rank has a membership").group.index()];
        if group.leader==Some(who){GuildRank::Leader}
        else if group.guild.officers.iter().any(|office|office.person==who){GuildRank::Officer}
        else if group.guild.squads.iter().any(|squad|squad.captain==who){GuildRank::Captain}
        else if group.guild.level>0&&self.time.day()<self.players[who.index()].group.expect("member").joined.day()+u32::from(group.guild.probation_days){GuildRank::Recruit}
        else {GuildRank::Member}
    }
    pub(crate) fn guild_charge(&mut self,group:GroupId,who:PlayerId,amount:u32)->Result<(),Failure> {
        if self.groups[group.index()].purse<amount{return Err(Failure::InsufficientCol);}
        self.groups[group.index()].purse-=amount;
        self.money_sinks=self.money_sinks.checked_add(u64::from(amount)).expect("guild payments fit");
        self.ledger.money_sink(crate::ledger::MoneySink::Service,u64::from(amount));
        self.groups[group.index()].note(self.time,who,LedgerKind::Paid,amount,None);Ok(())
    }
    pub fn guild_prestige(&self,group:GroupId)->u64 {
        let group=&self.groups[group.index()];
        let personal:u64=group.members.iter().map(|person|self.fame(*person)).sum();
        let prestige=personal.checked_add(u64::from(self.guild_deeds(group.id))).expect("guild prestige fits");
        prestige.saturating_sub(if group.guild.sheltered_marked {u64::from(self.content.guilds.prestige_shelter_penalty)}else{0})
    }
    fn at_registry(&self,who:PlayerId)->Result<(),Failure> {
        if self.criminal_mark(who)!=a2_protocol::Mark::Clear{return Err(Failure::NotAllowedHere);}
        if self.content.locations[self.players[who.index()].body.location.index()].kind!=a2_content::LocationKind::Town {return Err(Failure::NotAllowedHere);}Ok(())
    }
    pub(crate) fn register_guild(&mut self,who:PlayerId,rule:GuildRule)->Result<(),Failure> {
        let group=self.leader_group(who)?;self.at_registry(who)?;
        let rules=&self.content.guilds;
        if self.groups[group.index()].guild.level!=0||rules.levels.len()!=6||self.groups[group.index()].members.len()<usize::from(rules.registration_members){return Err(Failure::InvalidParams);}
        let fame=self.guild_prestige(group);if fame<u64::from(rules.registration_fame){return Err(Failure::InvalidParams);}
        let fee=rules.registration_fee;let probation=rules.probation_days;
        self.guild_charge(group,who,fee)?;
        self.charter(group);
        let guild=&mut self.groups[group.index()].guild;guild.level=1;guild.rule=Some(rule);guild.prestige=fame;guild.probation_days=probation;guild.open_admission=true;
        let event=self.guild_event(who,group,0,None,i32::from(rule as u8));
        if let Some(deed)=self.content.deeds.iter().find(|deed|deed.name=="guild-founder").map(|deed|deed.id) {self.witness_deed(event,who,deed);}
        Ok(())
    }
    pub(crate) fn raise_guild_level(&mut self,who:PlayerId)->Result<(),Failure> {
        let group=self.leader_group(who)?;self.at_registry(who)?;
        let level=self.groups[group.index()].guild.level;
        if !(1..5).contains(&level){return Err(Failure::InvalidParams);}
        let next=self.content.guilds.levels.get(usize::from(level+1)).ok_or(Failure::InvalidParams)?;
        let fame=self.guild_prestige(group);if fame<u64::from(next.prestige){return Err(Failure::InvalidParams);}
        let fee=next.fee;self.guild_charge(group,who,fee)?;
        self.groups[group.index()].guild.level+=1;self.groups[group.index()].guild.prestige=fame;self.groups[group.index()].guild.missed_fees=0;
        self.guild_event(who,group,1,None,i32::from(level+1));Ok(())
    }
    pub(crate) fn let_go(&mut self,who:PlayerId,member:PlayerId)->Result<(),Failure> {
        let group=self.guild_power(who,GuildPower::Recruiter)?;
        if who==member||self.players.get(member.index()).and_then(|person|person.group).is_none_or(|held|held.group!=group)||self.groups[group.index()].leader==Some(member){return Err(Failure::InvalidParams);}
        self.leave_group(member,GroupLeaveReason::Dismissed)?;self.guild_event(who,group,50,Some(member),0);Ok(())
    }
    pub(crate) fn appoint_guild(&mut self,who:PlayerId,member:PlayerId,power:GuildPower)->Result<(),Failure> {
        let group=self.leader_group(who)?;let state=&self.groups[group.index()];
        if state.guild.level==0||member==who||!state.members.contains(&member){return Err(Failure::InvalidParams);}
        let limit=usize::from(self.content.guilds.levels[usize::from(state.guild.level)].officers);
        if state.guild.officers.len()>=limit&&!state.guild.officers.iter().any(|office|office.power==power){return Err(Failure::NoRoom);}
        if state.guild.officers.iter().any(|office|office.person==member&&office.power!=power){return Err(Failure::InvalidParams);}
        let previous=self.groups[group.index()].guild.officers.iter().find(|office|office.power==power).map(|office|office.person);
        let officers=&mut self.groups[group.index()].guild.officers;officers.retain(|office|office.power!=power);officers.push(GuildOfficer {person:member,power});officers.sort_by_key(|office|office.power as u8);
        let event=self.guild_event(who,group,3,Some(member),i32::from(power as u8));if let Some(previous)=previous.filter(|previous|*previous!=member){self.guild_grievance(previous,3,Some(who),event);}Ok(())
    }
    pub(crate) fn set_guild_policy(&mut self,who:PlayerId,probation_days:u16,open_admission:bool,shelter:bool)->Result<(),Failure> {
        let group=self.leader_group(who)?;
        if self.groups[group.index()].guild.level==0{return Err(Failure::InvalidParams);}
        let state=&mut self.groups[group.index()].guild;state.probation_days=probation_days;state.open_admission=open_admission;state.shelter=shelter;
        self.guild_event(who,group,4,None,i32::from(probation_days));Ok(())
    }
    pub(crate) fn name_guild_heir(&mut self,who:PlayerId,heir:PlayerId)->Result<(),Failure> {
        let group=self.leader_group(who)?;
        if self.groups[group.index()].guild.rule!=Some(GuildRule::Founder)||!self.groups[group.index()].members.contains(&heir)||heir==who{return Err(Failure::InvalidParams);}
        self.groups[group.index()].guild.heir=Some(heir);self.guild_event(who,group,8,Some(heir),0);Ok(())
    }
    pub(crate) fn guild_hall_owner(&self,dwelling:DwellingId)->Option<GroupId> {
        self.chartered_groups().find(|group|group.guild.halls.contains(&dwelling)).map(|group|group.id)
    }
    pub(crate) fn charter(&mut self,group:GroupId) {
        if let Err(at)=self.chartered.binary_search(&group) {self.chartered.insert(at,group);}
    }
    pub(crate) fn chartered_groups(&self)->impl Iterator<Item=&Group> {
        self.chartered.iter().map(|group|&self.groups[group.index()]).filter(|group|group.dissolved.is_none()&&group.guild.level>0)
    }
    pub(crate) fn lease_guild_hall(&mut self,who:PlayerId,dwelling:DwellingId)->Result<(),Failure> {
        let group=self.guild_power(who,GuildPower::Steward)?;
        let guild=&self.groups[group.index()].guild;
        let def=self.content.dwellings.get(dwelling.index()).ok_or(Failure::InvalidParams)?;
        let state=&self.dwellings[dwelling.index()];
        if guild.level==0||guild.red&&self.content.locations[def.location.index()].kind==a2_content::LocationKind::Town||guild.halls.len()>=if guild.level>=3 {2}else{1}||def.location!=self.players[who.index()].body.location||!state.tenants.is_empty()||state.estate_of.is_some()||!state.bequests.is_empty()||self.guild_hall_owner(dwelling).is_some(){return Err(Failure::NotAllowedHere);}
        let cost=def.rent_weekly.or(def.price).ok_or(Failure::NotAllowedHere)?;
        self.guild_charge(group,who,cost)?;
        self.groups[group.index()].guild.halls.push(dwelling);
        if self.groups[group.index()].guild.halls.len()==1 {self.groups[group.index()].address=self.content.dwellings[dwelling.index()].location;}
        self.guild_event(who,group,5,None,i32::from(dwelling.0));Ok(())
    }
    // Validate the whole contribution before replacing shared claims. Its keys
    // stay together; only unsubmitted claims can be removed to make room.
    pub(crate) fn pool_guild_facts(&mut self,who:PlayerId,facts:&[FactRef])->Result<(),Failure> {
        let group=self.member_group(who)?;let state=&self.groups[group.index()];
        if state.guild.level==0||facts.is_empty(){return Err(Failure::InvalidParams);}
        let capacity=usize::from(self.content.guilds.pool_capacity);
        let mut incoming=Vec::new();
        for fact in facts {
            let belief=self.knowledge_of(who,&FactKey::from(fact)).ok_or(Failure::InvalidParams)?;
            incoming.push(BeliefStatus {retained_confidence:belief.confidence,evidence:belief.evidence.to_status(),fact:fact.clone(),value:belief.value,confidence:belief.confidence,source:BeliefSource::Told {source:who},learned:self.time,last_confirmed:belief.evidence.observed_at().unwrap_or(belief.learned),hops:belief.hops});
        }
        incoming.sort_by_key(|row|FactKey::from(&row.fact));incoming.dedup_by_key(|row|FactKey::from(&row.fact));
        if incoming.len()>capacity {return Err(Failure::NoRoom);}
        let contributed:Vec<_>=incoming.iter().map(|row|FactKey::from(&row.fact)).collect();
        let mut pool=state.guild.pool.clone();
        let mut removed=Vec::new();
        for row in incoming {
            let key=FactKey::from(&row.fact);
            if let Ok(at)=pool.binary_search_by_key(&key,|row|FactKey::from(&row.fact)) {
                if pool[at].confidence<=row.confidence||pool[at].last_confirmed<row.last_confirmed {pool[at]=row;}
            } else {
                if pool.len()==capacity {
                    let at=pool.iter().enumerate().filter(|(_,row)|contributed.binary_search(&FactKey::from(&row.fact)).is_err())
                        .min_by_key(|(_,row)|(row.last_confirmed,row.confidence,FactKey::from(&row.fact))).map(|(at,_)|at).expect("bounded contribution leaves a removable claim");
                    removed.push(pool.remove(at));
                }
                let at=pool.binary_search_by_key(&key,|row|FactKey::from(&row.fact)).expect_err("new claim has no pool slot");
                pool.insert(at,row);
            }
        }
        self.groups[group.index()].guild.pool=pool;self.players[who.index()].group.as_mut().expect("pool member").knowledge_day=self.time.day();
        for row in removed {
            let contributor=match row.source {BeliefSource::Told {source}=>Some(source),BeliefSource::Guide {author,..}=>Some(author),_=>None};
            self.record(crate::receipt::Receipt::GuildPoolFactRemoved {member:who,contributor,company:group,what:FactKey::from(&row.fact),claim:row.value},self.players[who.index()].body.location);
        }
        self.guild_event(who,group,6,None,i32::try_from(facts.len()).expect("pool bounded"));Ok(())
    }
    pub(crate) fn consult_guild_pool(&mut self,who:PlayerId)->Result<(),Failure> {
        let group=self.member_group(who)?;
        if self.groups[group.index()].guild.level==0||self.players[who.index()].body.location!=self.groups[group.index()].address&&!self.groups[group.index()].guild.halls.iter().any(|hall|self.content.dwellings[hall.index()].location==self.players[who.index()].body.location){return Err(Failure::NotAtLocation);}
        let pool=self.groups[group.index()].guild.pool.clone();
        let extra=i32::from(self.guild_work_effect(who,GuildWork::WarRoom));
        for belief in pool {
            let source=match belief.source {BeliefSource::Told {source}=>source,_=>continue};
            // Reading one's own contribution supplies no new interpersonal evidence.
            if source==who {continue;}
            let evidence=a2_model::state::StoredEvidence::of(None,a2_protocol::EvidenceStatus {received:Some(a2_protocol::EvidenceId {actor:source,at:belief.learned}),..belief.evidence.clone()});
            self.learn(who,Belief {learned_event:None,evidence,key:FactKey::from(&belief.fact),value:belief.value,confidence:a2_base::Permille::new(i32::from(belief.confidence.get())+extra),source:Source::Told(source),learned:self.time,hops:belief.hops.saturating_add(1),contested:false});
        }
        self.players[who.index()].group.as_mut().expect("pool member").knowledge_day=self.time.day();
        self.guild_event(who,group,7,None,i32::try_from(self.groups[group.index()].guild.pool.len()).expect("bounded pool"));Ok(())
    }
    pub(crate) fn weekly_guild_admin(&mut self,group:GroupId) {
        let raw=group.index();self.groups[raw].guild.prestige=self.guild_prestige(group);
        if self.groups[raw].guild.level==0{return;}
        let leader=self.groups[raw].leader.expect("live guild leader");
        self.groups[raw].guild.aim=None;
        self.groups[raw].guild.combat_commands.clear();
        for who in self.groups[raw].members.clone(){self.players[who.index()].group.as_mut().expect("roster member").attack_order=None;}
        let level=self.groups[raw].guild.level;
        let fee=self.content.guilds.levels[usize::from(level)].weekly;
        if self.guild_charge(group,leader,fee).is_ok(){self.groups[raw].guild.missed_fees=0;}
        else {
            self.groups[raw].guild.missed_fees+=1;
            if self.groups[raw].guild.missed_fees>=self.content.world_physics.guild_missed_fee_downgrade {
                self.groups[raw].guild.missed_fees=0;
                // A downgraded guild must fit immediately; former members keep their own wallets.
                let next=level-1;let limit=usize::from(self.content.guilds.levels[usize::from(next)].members);
                let excess:Vec<_>=self.groups[raw].members.iter().copied().filter(|member|*member!=leader).rev().take(self.groups[raw].members.len().saturating_sub(limit)).collect();
                for member in excess {self.leave_group(member,GroupLeaveReason::Cost).expect("excess members can leave");}
                self.groups[raw].guild.level=next;
                let allowed=&self.content.guilds.levels[usize::from(next)];
                let officers=usize::from(allowed.officers);let standards=usize::from(allowed.standards);let works=usize::from(allowed.works);
                self.groups[raw].guild.officers.truncate(officers);self.groups[raw].guild.standards.truncate(standards);
                for work in self.groups[raw].guild.works.iter_mut().skip(works){work.lit=false;}
                if next<3 {self.groups[raw].guild.combat_commands.clear();}
                if next<2 {self.groups[raw].guild.squads.clear();}
                if next==0 {self.groups[raw].guild.meeting=None;self.groups[raw].guild.halls.clear();self.groups[raw].guild.pool.clear();self.groups[raw].guild.rule=None;}
                self.guild_event(leader,group,2,None,i32::from(next));
            }
        }
        let halls=self.groups[raw].guild.halls.clone();
        for hall in halls {
            let def=&self.content.dwellings[hall.index()];
            let rent=def.rent_weekly.unwrap_or(0);
            if self.guild_charge(group,leader,rent).is_err() {
                self.groups[raw].guild.halls.retain(|held|*held!=hall);
                for work in self.groups[raw].guild.works.iter_mut().filter(|work|work.hall==hall){work.lit=false;}
                self.guild_event(leader,group,11,None,i32::from(hall.0));
            }
        }
    }
    pub(crate) fn guild_departure(&mut self,who:PlayerId,group:GroupId) {
        self.guild_clear_backing(who,group);
        self.guild_cancel_challenger(who,group);
        let guild=&mut self.groups[group.index()].guild;
        if guild.meeting.as_ref().is_some_and(|meeting|meeting.challenger==who){guild.meeting=None;}
        guild.officers.retain(|office|office.person!=who);
        guild.combat_commands.retain(|command|command.issuer!=who&&command.squad!=Some(who));
        for squad in &mut guild.squads {squad.members.retain(|member|*member!=who);if squad.captain==who {if let Some(captain)=squad.members.first(){squad.captain=*captain;}}}
        guild.squads.retain(|squad|!squad.members.is_empty());
    }
    pub(crate) fn guild_succession(&mut self,group:GroupId,previous:PlayerId) {
        if self.groups[group.index()].guild.level==0{return;}
        let state=&self.groups[group.index()];
        let heir=state.guild.heir.filter(|heir|state.members.contains(heir));
        let leader=match state.guild.rule {Some(GuildRule::Founder)=>heir.or_else(||state.members.first().copied()),Some(GuildRule::Council)=>state.guild.officers.iter().map(|officer|officer.person).min().or_else(||state.members.first().copied()),_=>state.members.first().copied()};
        self.groups[group.index()].leader=leader;
        if let Some(leader)=leader {self.guild_complete_backing(group,leader);self.groups[group.index()].guild.officers.retain(|office|office.person!=leader);self.guild_event(leader,group,9,Some(previous),0);}
    }
    pub(crate) fn guild_status(&self,who:PlayerId,group:&Group)->GuildStatus {
        let member=self.players[who.index()].group.expect("status is own membership");let guild=&group.guild;
        let next=self.content.guilds.levels.get(usize::from(guild.level)+1);
        GuildStatus {level:guild.level,capacity:u8::try_from(self.guild_capacity(group.id)).expect("bounded guild"),prestige:told_prestige(guild.prestige),registration_shortfall:told_prestige(u64::from(self.content.guilds.registration_fame).saturating_sub(guild.prestige)),registration_members:self.content.guilds.registration_members,registration_fee:self.content.guilds.registration_fee,rule:guild.rule.unwrap_or(GuildRule::Founder),officers:guild.officers.clone(),halls:guild.halls.clone(),works:guild.works.clone(),combat_commands:guild.combat_commands.clone(),standards:guild.standards.clone(),standards_changed:guild.standards_changed,squads:guild.squads.clone(),aim:guild.aim.clone(),probation_days:guild.probation_days,open_admission:guild.open_admission,shelter:guild.shelter,red:guild.red,rank:self.guild_rank(who),attack_order:member.attack_order.filter(|(_,target)|self.blood_order(who,*target)),knowledge_day:member.knowledge_day,standing:self.guild_standing(who),backing:member.backing,grievances:member.last_grievance.map(|(event,reason)|vec![(self.chronicle.time_of(event.index()).expect("a member's grievance is kept"),reason)]).unwrap_or_default(),meeting:guild.meeting.clone(),stances:guild.stances.clone(),pool_count:u8::try_from(guild.pool.len()).expect("bounded pool"),missed_fees:guild.missed_fees,next_level_fee:next.map(|level|level.fee),next_level_mark:next.map(|level|level.prestige)}
    }
    /// The guilds that stand, the most told of first, as every town's register lists them.
    pub(crate) fn guild_registry(&self,location:LocationId)->std::sync::Arc<[GuildRegistryEntry]> {
        if self.content.locations[location.index()].kind!=a2_content::LocationKind::Town{return Default::default();}
        let standing=||self.chartered_groups().map(|group|StandingGuild {group:group.id,leader:group.leader,level:group.guild.level,prestige:told_prestige(group.guild.prestige),red:group.guild.red});
        self.guild_board.answer(|from|standing().eq(from.iter().copied()),||{
            let from:Vec<_>=standing().collect();
            let mut entries:Vec<_>=from.iter().map(|guild|GuildRegistryEntry {leader:guild.leader,group:guild.group,name:self.groups[guild.group.index()].title(&self.content.bands),level:guild.level,prestige:guild.prestige,red:guild.red}).collect();
            entries.sort_by_key(|entry|(std::cmp::Reverse(entry.prestige),entry.group));
            (from,entries.into())
        })
    }
}

impl crate::World {
    pub(crate) fn guild_event(&mut self,member:a2_base::ids::PlayerId,company:a2_base::ids::GroupId,kind:u8,other:Option<a2_base::ids::PlayerId>,detail:i32)->a2_base::ids::EventId {
        let receipt=match kind {
            0=>crate::receipt::Receipt::GuildRegistered {member,other,company,detail},
            1=>crate::receipt::Receipt::GuildLevelRaised {member,other,company,detail},
            2=>crate::receipt::Receipt::GuildLevelLost {member,other,company,detail},
            3=>crate::receipt::Receipt::GuildAppointed {member,other,company,detail},
            4=>crate::receipt::Receipt::GuildPolicySet {member,other,company,detail},
            5=>crate::receipt::Receipt::GuildHallLeased {member,other,company,detail},
            6=>crate::receipt::Receipt::GuildFactPooled {member,other,company,detail},
            7=>crate::receipt::Receipt::GuildPoolConsulted {member,other,company,detail},
            8=>crate::receipt::Receipt::GuildSuccessorNamed {member,other,company,detail},
            9=>crate::receipt::Receipt::GuildSucceeded {member,other,company,detail},
            10=>crate::receipt::Receipt::GuildWorkBuilt {member,other,company,detail},
            11=>crate::receipt::Receipt::GuildWorkDark {member,other,company,detail},
            12=>crate::receipt::Receipt::GuildWorkLit {member,other,company,detail},
            13=>crate::receipt::Receipt::GuildStandardChosen {member,other,company,detail},
            14=>crate::receipt::Receipt::GuildSquadFormed {member,other,company,detail},
            15=>crate::receipt::Receipt::GuildAimSet {member,other,company,detail},
            16=>crate::receipt::Receipt::GuildOrderGiven {member,other,company,detail},
            17=>crate::receipt::Receipt::GuildStandardUsed {member,other,company,detail},
            40=>crate::receipt::Receipt::GuildStandingReviewed {member,other,company,detail},
            41=>crate::receipt::Receipt::GuildMeetingCalled {member,other,company,detail},
            42=>crate::receipt::Receipt::GuildVoteCast {member,other,company,detail},
            43=>crate::receipt::Receipt::GuildLeaderDeposed {member,other,company,detail},
            44=>crate::receipt::Receipt::GuildSchismFounded {member,other,company,detail},
            45=>crate::receipt::Receipt::GuildPlotBacked {member,other,company,detail},
            46=>crate::receipt::Receipt::GuildPactMade {member,other,company,detail},
            47=>crate::receipt::Receipt::GuildFeudDeclared {member,other,company,detail},
            48=>crate::receipt::Receipt::GuildStanceEnded {member,other,company,detail},
            49=>crate::receipt::Receipt::GuildMerger {member,other,company,detail},
            50=>crate::receipt::Receipt::GuildMemberCastOut {member,other,company,detail},
            51=>crate::receipt::Receipt::GuildSheltered {member,other,company,detail},
            52=>crate::receipt::Receipt::GuildRed {member,other,company,detail},
            53=>crate::receipt::Receipt::GuildBetrayed {member,other,company,detail},
            54=>crate::receipt::Receipt::GuildPlotSounded {member,other,company,detail},
            55=>crate::receipt::Receipt::GuildConstitutionChanged {member,other,company,detail},
            _=>panic!("undefined guild event kind {kind}"),
        };self.record(receipt,self.players[member.index()].body.location)
    }
}

impl crate::World {
    pub(crate) fn validate_guild_attack_order(&self,from:PlayerId,to:PlayerId,target:PlayerId)->Result<(),a2_protocol::Failure> {
        let group=self.guild_power(from,a2_protocol::GuildPower::Marshal)?;
        if self.groups[group.index()].guild.level<3||from==to||!self.groups[group.index()].members.contains(&to)||self.groups[group.index()].members.contains(&target)||!self.players.get(target.index()).is_some_and(crate::state::Player::is_alive)||!self.social_can_talk(from,to) {return Err(a2_protocol::Failure::InvalidParams);}
        Ok(())
    }
    pub(crate) fn propose_guild_attack_order(&mut self,from:PlayerId,to:PlayerId,target:PlayerId,via:Option<a2_base::ids::StoryletId>)->Result<(),a2_protocol::Failure> {
        self.validate_guild_attack_order(from,to,target)?;
        let window=a2_protocol::Window {start:self.time,end:self.time.plus_minutes(u32::from(self.content.tuning.max_episode_minutes))};
        self.commit_proposal(from,to,a2_protocol::Proposal::GuildAttackOrder {target},(window,None,Vec::new()),via)
    }
    pub(crate) fn accept_guild_attack_order(&mut self,promise:a2_base::ids::CommitmentId) {
        let c=&self.standing.commitments.get(promise.index()).expect("commitment ID is valid");let a2_protocol::Proposal::GuildAttackOrder {target}=c.proposal else{unreachable!("accepted offensive order")};
        let (issuer,recipient)=(c.created_by,c.recipient);let group=self.member_group(recipient).expect("accepted member order");
        self.players[recipient.index()].group.as_mut().expect("member").attack_order=Some((issuer,target));
        self.standing.commitments.get_mut(promise.index()).expect("accepted commitment remains mutable").phase=crate::state::CPhase::Closed;
        self.guild_event(issuer,group,16,Some(recipient),i32::try_from(target.0).expect("target fits"));
    }
    /// An oath changes the cost of an accepted, explicit command, never the legality of an attack.
    pub(crate) fn blood_order(&self,person:PlayerId,target:PlayerId)->bool {
        let Some(member)=self.players[person.index()].group else{return false;};
        let state=&self.groups[member.group.index()];
        state.guild.standards.contains(&a2_protocol::GuildStandard::BloodOath)
            &&member.attack_order.is_some_and(|(issuer,ordered)|ordered==target&&self.players[issuer.index()].is_alive()&&self.guild_power(issuer,a2_protocol::GuildPower::Marshal)==Ok(member.group)
                &&self.standing.commitments.iter().rev().any(|promise|promise.created_by==issuer&&promise.recipient==person&&promise.proposal==a2_protocol::Proposal::GuildAttackOrder {target}&&promise.phase==crate::state::CPhase::Closed&&self.time>=promise.window.start&&self.time<promise.window.end))
    }
}

impl crate::World {
    pub(crate) fn witness_guild_deed(&mut self,event:EventId,person:PlayerId,deed:DeedKindId) {
        // Only a guild's member's deed is the guild's: nobody else's audience is gathered.
        if self.players[person.index()].group.is_none()||self.content.runtime.fact(a2_content::runtime::FactName::GuildDeed).is_none() {return;}
        let definition=&self.content.deeds[deed.index()];
        let (unit,witness_mode)=(definition.unit,definition.witness);
        let (location,event_value)={let recorded=&self.chronicle[event.index()];(recorded.location,recorded.value)};
        let increment=match unit {a2_content::DeedUnit::Event=>1,a2_content::DeedUnit::Value=>u32::try_from(event_value).expect("deed units nonnegative")};
        let mut audience:Vec<_>=match witness_mode {
            a2_content::DeedWitness::AllPresent=>self.players_at(location).iter().map(|present|&self.players[present.index()]).filter(|holder|holder.is_alive()&&holder.body.location==location).map(|holder|holder.id).collect(),
            a2_content::DeedWitness::Actors=>self.chronicle[event.index()].actors.iter().copied().filter(|person|self.players[person.index()].is_alive()).collect(),
            a2_content::DeedWitness::LocalAudience=>{let mut audience=self.attended_players(&self.players[person.index()]);audience.extend(self.chronicle[event.index()].actors.iter().copied());audience.push(person);audience.retain(|id|self.players[id.index()].is_alive()&&self.players[id.index()].body.location==location);audience},
        };
        audience.sort_unstable();audience.dedup();self.witness_guild_deed_to(event,person,deed,increment,&audience);
    }
    /// Crime and duel resolvers freeze their lawful audience before changing any beliefs.
    pub(crate) fn witness_guild_deed_to(&mut self,event:EventId,person:PlayerId,deed:DeedKindId,increment:u32,witnesses:&[PlayerId]) {
        let Some(member)=self.players[person.index()].group else{return;};
        let Some(kind)=self.content.runtime.fact(a2_content::runtime::FactName::GuildDeed) else{return;};
        let every=self.content.deeds[deed.index()].every;
        let every_u32=u32::from(every);
        let every_i64=i64::from(every);
        let deeds=&mut self.groups[member.group.index()].guild.deeds;
        if deeds.is_empty(){deeds.resize(self.content.deeds.len(),0);}

        deeds[deed.index()]=deeds[deed.index()].checked_add(increment).expect("guild deed units fit");

        let key=FactKey {kind,a:member.group.0,b:u32::from(deed.0)};
        for &holder in witnesses {if self.players[holder.index()].is_alive(){
            let beliefs=&self.players[holder.index()].beliefs;
            let search=beliefs.binary_search_by_key(&key,|belief|belief.key);
            let old=search.ok().map(|at|(beliefs[at].value,beliefs[at].evidence.observed_remainder()));
            let units=old.map_or(0,|(_,remainder)|remainder).checked_add(increment).expect("observed guild units fit");
            let advance=if every_u32==1 {i32::try_from(units).expect("observed guild increment fits")} else {i32::try_from(a2_base::fixed::mul_div(i64::from(units),1,every_i64)).expect("observed guild increment fits")};
            let value=old.map_or(0,|(value,_)|value.max(0)).checked_add(advance).expect("known guild deeds fit");
            let evidence=a2_protocol::EvidenceStatus {observed_remainder:if every_u32==1 {0} else {units%every_u32},..Default::default()}.into();
            self.learn_belief_with_causes_at(holder,Belief {learned_event:None,evidence,key,value,confidence:a2_base::Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[event],Some(search));}}
    }
    pub(crate) fn guild_travel_fatigue(&mut self,who:PlayerId,minutes:u32,companions:&[PlayerId]) {
        let mut pace=i64::from(self.content.tuning.travel_fatigue);
        if let Some(member)=self.players[who.index()].group {
            let group=&self.groups[member.group.index()];
            if group.guild.standards.contains(&GuildStandard::LongRoad)&&companions.iter().filter(|other|self.players[other.index()].is_alive()&&self.players[other.index()].group.is_some_and(|held|held.group==member.group)).count()>=2 {
                let discount=self.content.guilds.standards[GuildStandard::LongRoad as usize].effect.clamp(0,1000);
                pace=a2_base::fixed::mul_div(pace,1000-i64::from(discount),1000);
            }
        }
        self.fatigue(who,minutes,u16::try_from(pace).expect("travel fatigue fits"));
    }
    pub(crate) fn guild_open_hand(&mut self,who:PlayerId,to:PlayerId,event:EventId) {
        let Some(member)=self.players[who.index()].group else{return;};
        let group=&self.groups[member.group.index()];
        if group.members.contains(&to)||!group.guild.standards.contains(&GuildStandard::OpenHand){return;}
        let location=self.players[who.index()].body.location;
        if group.members.iter().filter(|person|self.players[person.index()].body.location==location&&self.players[person.index()].is_alive()).count()<2{return;}
        if let Some(deed)=self.content.deeds.iter().find(|deed|deed.name=="guild-open-hand").map(|deed|deed.id){self.witness_deed(event,who,deed);}
    }
}

impl crate::World {
    pub(crate) fn validate_group_bounty(&self,issuer:PlayerId,group:GroupId,amount:u32)->Result<(),Failure> {
        self.at_registry(issuer)?;
        if self.guild_power(issuer,GuildPower::Treasurer)?!=group||self.groups[group.index()].guild.level==0||amount==0||amount>i32::MAX as u32{return Err(Failure::InvalidParams);}
        if self.groups[group.index()].purse<amount{return Err(Failure::InsufficientCol);}Ok(())
    }
    pub(crate) fn validate_blind_eye(&self,guard:PlayerId,group:GroupId,visitor:PlayerId)->Result<(),Failure> {
        let state=self.groups.get(group.index()).filter(|group|group.dissolved.is_none()).ok_or(Failure::InvalidParams)?;
        if self.guild_power(guard,GuildPower::Quartermaster)!=Ok(group)&&self.guild_power(guard,GuildPower::Recruiter)!=Ok(group){return Err(Failure::InvalidParams);}
        if !self.players.get(visitor.index()).is_some_and(Player::is_alive)||guard==visitor||state.members.contains(&visitor)||state.guild.visitors.iter().any(|entry|entry.0==visitor&&entry.1>self.time)||state.guild.visitors.iter().filter(|entry|entry.1>self.time).count()>=48{return Err(Failure::InvalidParams);}Ok(())
    }
    pub(crate) fn buy_blind_eye(&mut self,guard:PlayerId,group:GroupId,visitor:PlayerId,event:EventId)->Result<(),Failure> {
        self.validate_blind_eye(guard,group,visitor)?;
        self.groups[group.index()].guild.visitors.retain(|entry|entry.1>self.time);
        self.groups[group.index()].guild.visitors.push((visitor,self.time.plus_minutes(u32::from(self.content.tuning.max_episode_minutes))));self.groups[group.index()].guild.visitors.sort();
        self.groups[group.index()].note(self.time,guard,LedgerKind::Policy,0,None);
        self.groups[group.index()].ledger.last_mut().expect("permission ledger").counterparty=Some(visitor);
        self.guild_event(guard,group,53,Some(visitor),i32::try_from(event.0).expect("permission cause fits"));Ok(())
    }
    pub(crate) fn validate_group_theft(&self,actor:PlayerId,group:GroupId)->Result<(),Failure> {
        let state=self.groups.get(group.index()).filter(|group|group.dissolved.is_none()).ok_or(Failure::InvalidParams)?;
        if !self.players.get(actor.index()).is_some_and(Player::is_alive)||self.players[actor.index()].body.location!=state.address{return Err(Failure::NotAtLocation);}
        let member=self.players[actor.index()].group.is_some_and(|held|held.group==group)&&self.guild_rank(actor)!=GuildRank::Recruit;
        if !member&&!state.guild.visitors.iter().any(|entry|entry.0==actor&&entry.1>self.time){return Err(Failure::NotAllowedHere);}Ok(())
    }
    pub(crate) fn record_group_theft(&mut self,group:GroupId,actor:PlayerId,goods:&Bundle,event:EventId) {
        for good in &goods.goods {
            self.groups[group.index()].note(self.time,actor,LedgerKind::Taken,0,None);
            let entry=self.groups[group.index()].ledger.last_mut().expect("theft ledger");entry.good=Some(good.clone());entry.counterparty=Some(actor);
        }
        self.guild_event(actor,group,53,None,i32::try_from(event.0).expect("theft cause fits"));
    }
}

impl crate::World {
    pub(crate) fn set_guild_combat_order(&mut self,who:PlayerId,order:GuildCombatOrder)->Result<(),Failure> {
        let group=self.member_group(who)?;let state=&self.groups[group.index()];
        if state.guild.level<3{return Err(Failure::InvalidParams);}
        let scope=if self.guild_power(who,GuildPower::Marshal).is_ok(){None}
            else if state.guild.squads.iter().any(|squad|squad.captain==who){Some(who)}else{return Err(Failure::InvalidParams);};
        let expires=self.time.plus_minutes(u32::from(self.content.world_physics.guild_combat_order_days)*a2_base::time::MINUTES_PER_DAY);
        let commands=&mut self.groups[group.index()].guild.combat_commands;
        commands.retain(|command|command.squad!=scope);commands.push(GuildCombatCommand {issuer:who,order,expires,squad:scope});commands.sort_by_key(|command|command.squad);
        self.guild_event(who,group,16,None,match order {GuildCombatOrder::FocusTarget=>0,GuildCombatOrder::HoldRear=>1,GuildCombatOrder::RetreatAt(share)=>i32::from(share.get())});Ok(())
    }
}

impl crate::World {
    pub(crate) fn valid_world_fact(&self,fact:&FactRef)->bool {
        if !crate::social::valid_fact(&self.content,fact){return false;}
        self.content.facts[fact.kind.index()].args.iter().zip([fact.a,fact.b]).all(|(kind,value)|*kind!=a2_content::FactType::Group||usize::try_from(value).is_ok_and(|raw|raw<self.groups.len()))
    }
    /// The bound retains a member's most recent wrongs; the receipt keeps their concrete causes.
    pub(crate) fn guild_grievance(&mut self,who:PlayerId,reason:u8,other:Option<PlayerId>,cause:EventId) {
        let Some(member)=self.players[who.index()].group else{return;};
        if self.groups[member.group.index()].guild.level==0{return;}
        self.players[who.index()].group.as_mut().expect("member").grievance=member.grievance.saturating_add(1);
        let event=self.record_with_causes(crate::receipt::Receipt::GuildGrievance {member:who,other,company:member.group,detail:i32::from(reason)},self.players[who.index()].body.location,Some(Vec::new()),vec![Reason {reference:ReasonRef::Event(cause),weight:1000}],None);
        self.players[who.index()].group.as_mut().expect("member").last_grievance=Some((event,reason));
    }
}

impl crate::World {
    pub(crate) fn validate_guild_state(&self,group:&Group)->Result<(),String> {
        let state=&group.guild;
        if state.level>5||state.level>0&&(self.content.guilds.levels.len()!=6||state.rule.is_none())||state.officers.len()>6||state.halls.len()>2||state.works.len()>10||state.standards.len()>5||state.squads.len()>8||state.stances.len()>8||state.pool.len()>64||state.visitors.len()>48||state.combat_commands.len()>9||state.backing_promises.len()>48{return Err("guild bounds violated".into());}
        if !state.deeds.is_empty()&&state.deeds.len()!=self.content.deeds.len(){return Err("guild deed counts violated".into());}
        if state.officers.iter().any(|office|!group.members.contains(&office.person)||group.leader==Some(office.person))||state.officers.windows(2).any(|offices|offices[0].power as u8>=offices[1].power as u8)||state.officers.iter().enumerate().any(|(at,office)|state.officers[..at].iter().any(|prior|prior.person==office.person)){return Err("guild offices violated".into());}
        if state.halls.iter().any(|hall|hall.index()>=self.dwellings.len()||self.groups.iter().any(|other|other.id!=group.id&&other.dissolved.is_none()&&other.guild.halls.contains(hall)))||state.halls.iter().enumerate().any(|(at,hall)|state.halls[..at].contains(hall)){return Err("guild hall ownership violated".into());}
        if state.halls.iter().any(|hall|{let dwelling=&self.dwellings[hall.index()];!dwelling.tenants.is_empty()||dwelling.estate_of.is_some()||!dwelling.bequests.is_empty()}){return Err("guild hall tenancy violated".into());}
        if state.works.iter().enumerate().any(|(at,work)|work.kind as usize>=self.content.guilds.works.len()||work.hall.index()>=self.dwellings.len()||work.lit&&!state.halls.contains(&work.hall)||state.works[..at].iter().any(|prior|prior.kind==work.kind))||state.standards.iter().any(|standard|*standard as usize>=self.content.guilds.standards.len())||state.standards.windows(2).any(|standards|standards[0] as u8>=standards[1] as u8){return Err("guild works or standards violated".into());}
        let mut assigned=std::collections::BTreeSet::new();
        for squad in &state.squads {if squad.members.is_empty()||squad.members.len()>6||!squad.members.contains(&squad.captain)||squad.members.windows(2).any(|members|members[0]>=members[1])||squad.members.iter().any(|member|!group.members.contains(member)||!assigned.insert(*member)){return Err("guild squad membership violated".into());}}
        if state.stances.iter().any(|relation|relation.group==group.id||relation.group.index()>=self.groups.len()||relation.promise.is_some_and(|promise|promise.index()>=self.standing.commitments.len()))||state.stances.windows(2).any(|relations|relations[0].group>=relations[1].group){return Err("guild relations violated".into());}
        if state.backing_promises.windows(2).any(|promises|promises[0]>=promises[1])||state.backing_promises.iter().any(|promise|!self.standing.commitments.get(promise.index()).is_some_and(|agreement|agreement.phase==CPhase::Open&&agreement.obligations.iter().any(|obligation|matches!(obligation.duty,Duty::GuildBacking {group:held,challenger} if held==group.id&&group.members.contains(&challenger))&&obligation.status==OStatus::Pending))){return Err("guild backing references violated".into());}
        if state.pool.iter().any(|belief|!self.valid_world_fact(&belief.fact))||state.pool.windows(2).any(|beliefs|(beliefs[0].fact.kind,beliefs[0].fact.a,beliefs[0].fact.b)>=(beliefs[1].fact.kind,beliefs[1].fact.a,beliefs[1].fact.b)){return Err("guild pool violated".into());}
        if state.meeting.as_ref().is_some_and(|meeting|!group.members.contains(&meeting.challenger)||meeting.opened>=meeting.until||meeting.votes.len()>48||meeting.votes.windows(2).any(|votes|votes[0].0>=votes[1].0)||meeting.votes.iter().any(|vote|vote.0.index()>=self.players.len())){return Err("guild meeting violated".into());}
        if state.combat_commands.iter().any(|command|!group.members.contains(&command.issuer)||command.squad.is_some_and(|captain|!state.squads.iter().any(|squad|squad.captain==captain)))||state.combat_commands.windows(2).any(|commands|commands[0].squad>=commands[1].squad){return Err("guild combat authority violated".into());}
        if state.visitors.iter().any(|entry|entry.0.index()>=self.players.len())||state.visitors.windows(2).any(|entries|entries[0].0>=entries[1].0){return Err("guild visitors violated".into());}
        if state.level>0 {
            let room=&self.content.guilds.levels[usize::from(state.level)];
            if state.officers.len()>usize::from(room.officers)||state.standards.len()>usize::from(room.standards)||state.works.iter().filter(|work|work.lit).count()>usize::from(room.works)||state.level<2&&!state.squads.is_empty(){return Err("guild level capacity violated".into());}
        }
        Ok(())
    }
}

impl crate::World {
    pub(crate) fn guild_observed_commitments(&self,who:PlayerId)->Vec<CommitmentId> {
        let person=&self.players[who.index()];let mut commitments=person.standing.commitments.clone();
        if let Some(member)=person.group {
            commitments.push(member.commitment);
            let backing=&self.groups[member.group.index()].guild.backing_promises;
            if !backing.is_empty() {
                let mut reader=self.standing.commitments.reader();
                commitments.extend(backing.iter().copied().filter(|promise| {
                    let agreement=reader.get(promise.index()).expect("commitment ID is valid");agreement.created_by==who||agreement.recipient==who
                }));
            }
        }
        commitments.sort_unstable();commitments.dedup();commitments
    }
}

impl crate::World {
    pub(crate) fn guild_bounty(&mut self,issuer:PlayerId,target:PlayerId,amount:u32)->Result<(),Failure> {
        let group=self.guild_power(issuer,GuildPower::Treasurer)?;
        self.post_group_bounty(issuer,group,target,amount)?;
        self.record(crate::receipt::Receipt::GuildBountyPosted {member:issuer,other:Some(target),company:group,detail:i32::try_from(amount).expect("bounty validation bounds col")},self.players[issuer.index()].body.location);Ok(())
    }
}

impl crate::World {
    /// Membership is frozen before harm: a death may have removed it by the time the receipt is kept.
    /// Only the attack's lawful witnesses receive its institutional claim or personal grievance.
    pub(crate) fn guild_assaulted(&mut self,attacker:PlayerId,victim:PlayerId,victim_group:Option<GroupId>,attacker_group:Option<GroupId>,event:EventId,witnesses:&[PlayerId]) {
        let Some(group)=victim_group else{return;};
        assert!(self.chronicle[event.index()].actors.contains(&attacker)&&self.chronicle[event.index()].actors.contains(&victim),"guild assault names its actual harmed pair");
        let mut audience=witnesses.to_vec();audience.sort();audience.dedup();
        for &witness in &audience {
            if self.players[witness.index()].is_alive()&&self.players[witness.index()].group.is_some_and(|member|member.group==group) {
                self.guild_grievance(witness,4,Some(attacker),event);
            }
        }
        let (Some(other),Some(kind))=(attacker_group,self.content.runtime.fact(a2_content::runtime::FactName::GuildAttacked)) else{return;};
        if group==other {return;}
        let key=FactKey {kind,a:group.0,b:other.0};
        for witness in audience {
            if self.players[witness.index()].is_alive() {
                self.learn_with_causes(witness,Belief {learned_event:None,evidence:Default::default(),key,value:1,confidence:a2_base::Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[event]);
            }
        }
    }
}

/// A guild's standing as a person is told it: the wire carries 32 bits, and a standing past that is told as its most.
/// What a line of the register rests on. A guild's title is given it once and never changes.
#[derive(Clone,Copy,PartialEq,Eq)]
pub(crate) struct StandingGuild {group:a2_base::ids::GroupId,leader:Option<a2_base::ids::PlayerId>,level:u8,prestige:u32,red:bool}
pub(crate) type GuildBoard=crate::kept::Kept<Vec<StandingGuild>,std::sync::Arc<[GuildRegistryEntry]>>;
fn told_prestige(prestige:u64)->u32 {u32::try_from(prestige).unwrap_or(u32::MAX)}

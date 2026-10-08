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
    if acts.len()>=MAX_ACTS_PER_TURN||group.leader!=Some(view.me.id) {return;}
    if guild.level==0 {
        if view.me.mark==a2_protocol::Mark::Clear&&group.members.len()>=usize::from(guild.registration_members)&&guild.registration_shortfall==0&&group.purse>=guild.registration_fee&&content.locations[view.me.location.index()].kind==a2_content::LocationKind::Town {
            let rule=if trait_value(view,content,TraitName::Loyalty)>trait_value(view,content,TraitName::Ambition){GuildRule::Assembly}else if trait_value(view,content,TraitName::Sociability)>trait_value(view,content,TraitName::Boldness){GuildRule::Council}else{GuildRule::Founder};
            acts.push(Act::RegisterGuild {rule});return;
        }
        if group.members.len()>=usize::from(guild.registration_members)&&group.purse<guild.registration_fee&&view.me.col>content.bands.reserve_col {
            let amount=(view.me.col-content.bands.reserve_col).min(guild.registration_fee-group.purse);
            if amount>0 {acts.push(Act::GivePurse {amount});}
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

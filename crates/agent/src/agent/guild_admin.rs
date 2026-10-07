//! Administration reads the member's own guild terms and the public Registry.
use a2_content::{Content,runtime::TraitName};
use a2_protocol::{Act,GuildPower,GuildRule,MAX_ACTS_PER_TURN};
use super::{Deliberation,trait_value};
pub(super) fn acts(view:&Deliberation,content:&Content,acts:&mut Vec<Act>) {
    let Some(group)=view.me.group.as_ref() else{return;};
    if content.guilds.levels.len()!=6||acts.len()>=MAX_ACTS_PER_TURN{return;}
    let guild=&group.guild;
    if guild.level>0 {knowledge(view,content,acts);}
    let marshal=guild.officers.iter().find(|office|office.power==GuildPower::Marshal).map_or(group.leader==Some(view.me.id),|office|office.person==view.me.id);
    let captain=guild.squads.iter().any(|squad|squad.captain==view.me.id);
    if guild.level>=3&&(marshal||captain)&&!guild.combat_commands.iter().any(|command|command.issuer==view.me.id&&command.expires>super::now(view))&&acts.len()<MAX_ACTS_PER_TURN {
        let boldness=trait_value(view,content,TraitName::Boldness);let loyalty=trait_value(view,content,TraitName::Loyalty);
        let order=if boldness>loyalty {a2_protocol::GuildCombatOrder::FocusTarget}else if loyalty>trait_value(view,content,TraitName::Sociability){a2_protocol::GuildCombatOrder::HoldRear}else{a2_protocol::GuildCombatOrder::RetreatAt(view.me.policy.retreat_below)};
        acts.push(Act::SetGuildCombatOrder {order});
    }
    if acts.len()>=MAX_ACTS_PER_TURN||group.leader!=Some(view.me.id) {return;}
    if guild.level==0 {
        if group.members.len()>=usize::from(guild.registration_members)&&guild.registration_shortfall==0&&group.purse>=guild.registration_fee&&content.locations[view.me.location.index()].kind==a2_content::LocationKind::Town {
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
        &&guild.prestige>=mark&&group.purse>=fee&&content.locations[view.me.location.index()].kind==a2_content::LocationKind::Town {
        acts.push(Act::RaiseGuildLevel);return;
    }
    if guild.halls.is_empty()&&!guild.red {
        let dwelling=view.here.life.housing.dwellings.iter().filter(|quote|quote.vacant>0&&quote.tenants.is_empty()).find(|quote|quote.due<=group.purse).map(|quote|quote.dwelling);
        if let Some(dwelling)=dwelling {acts.push(Act::LeaseHall {dwelling});return;}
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
    if guild.knowledge_day!=view.time.day&&view.me.location==group.address {
        let facts:Vec<_>=view.beliefs.iter().filter(|belief|belief.confidence.get()>=content.tuning.assumption_confidence&&belief.learned.day()==view.time.day).take(usize::from(content.guilds.pool_capacity.saturating_sub(guild.pool_count))).map(|belief|belief.fact).collect();
        if !facts.is_empty()&&acts.len()<MAX_ACTS_PER_TURN{acts.push(Act::Pool {facts});}
        if guild.pool_count>0&&acts.len()<MAX_ACTS_PER_TURN {acts.push(Act::ConsultPool);}
    }
}

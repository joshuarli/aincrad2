//! Persistent company histories, reconstructed from typed chronicle receipts.
use a2_base::ids::{EventId,GroupId};
use a2_content::{ChronicleDomain,ChronicleFieldSlot,ChronicleValueType};
use a2_sim::World;
use serde::Serialize;
#[derive(Clone,Debug,Serialize)]
pub struct GroupHistory {pub group:GroupId,pub events:Vec<EventId>}
pub fn histories(world:&World)->Vec<GroupHistory> {
    let mut histories:Vec<_>=world.groups.iter().map(|group|GroupHistory {group:group.id,events:Vec::new()}).collect();
    let promises:Vec<_>=world.standing.commitments.iter().map(|promise|promise.obligations.iter().find_map(|duty|match duty.duty {
        a2_sim::state::Duty::Membership(group)|a2_sim::state::Duty::Dues {group,..}|a2_sim::state::Duty::GuildBacking {group,..}|a2_sim::state::Duty::GuildPact {group}=>Some(group),_=>None,
    })).collect();
    for event in &world.chronicle {
        let mut named=Vec::new();
        for field in &world.content.chronicle_kinds[event.kind.index()].schema.fields {
            if field.value_type!=ChronicleValueType::Id(ChronicleDomain::Group){continue;}
            let raw=match field.slot {ChronicleFieldSlot::Value=>Some(event.value),ChronicleFieldSlot::Second=>event.second,_=>None};
            if let Some(raw)=raw {named.push(GroupId(u32::try_from(raw).expect("group receipts are nonnegative")));}
        }
        if let Some(group)=event.commitment.and_then(|promise|promises.get(promise.index()).copied().flatten()) {named.push(group);}
        named.sort();named.dedup();
        for group in named {histories[group.index()].events.push(event.id);}
    }
    histories
}

/// This page is an observer projection of recorded state, separate from a member's private view.
#[derive(Clone,Debug,Serialize)]
pub struct GuildPage {
    pub group:GroupId,pub name:String,pub level:u8,pub prestige:u32,pub purse:u32,
    pub leader:Option<a2_base::ids::PlayerId>,pub rule:Option<a2_protocol::GuildRule>,
    pub officers:Vec<a2_protocol::GuildOfficer>,pub squads:Vec<a2_protocol::GuildSquad>,
    pub halls:Vec<a2_base::ids::DwellingId>,pub works:Vec<a2_protocol::GuildBuiltWork>,
    pub standards:Vec<a2_protocol::GuildStandard>,pub commands:Vec<a2_protocol::GuildCombatCommand>,
    pub aim:Option<a2_protocol::GuildAim>,pub stances:Vec<a2_protocol::GuildRelation>,
    pub members:Vec<GuildMemberPage>,pub plots:Vec<GuildPlotPage>,pub events:Vec<EventId>,pub red:bool,
}
#[derive(Clone,Debug,Serialize)]
pub struct GuildMemberPage {
    pub player:a2_base::ids::PlayerId,pub rank:a2_protocol::GuildRank,pub captain:Option<a2_base::ids::PlayerId>,
    pub standing:a2_protocol::GuildStanding,pub stress:u16,pub backing:Option<a2_base::ids::PlayerId>,
}
#[derive(Clone,Debug,Serialize)]
pub struct GuildPlotPage {pub event:EventId,pub at:a2_base::SimTime,pub kind:String,pub people:Vec<a2_base::ids::PlayerId>}
pub fn page(world:&World,id:GroupId)->GuildPage {
    let group=&world.groups[id.index()];let state=&group.guild;
    let history=histories(world).into_iter().find(|history|history.group==id).expect("retained group has history");
    let members=group.members.iter().map(|&player| {
        let person=&world.players[player.index()];let membership=person.group.expect("roster has membership");
        let captain=state.squads.iter().find(|squad|squad.members.contains(&player)).map(|squad|squad.captain);
        let rank=if group.leader==Some(player){a2_protocol::GuildRank::Leader}else if state.officers.iter().any(|office|office.person==player){a2_protocol::GuildRank::Officer}else if captain==Some(player){a2_protocol::GuildRank::Captain}else if state.level>0&&world.time.day().saturating_sub(membership.joined.day())<u32::from(state.probation_days){a2_protocol::GuildRank::Recruit}else{a2_protocol::GuildRank::Member};
        let [benefits,costs,leader,grievances,name]=membership.standing_terms;
        GuildMemberPage {player,rank,captain,standing:a2_protocol::GuildStanding {total:membership.standing,benefits,costs,leader,grievances,name},stress:person.nerve.stress,backing:membership.backing}
    }).collect();
    let plots=history.events.iter().filter_map(|event| {
        let event=&world.chronicle[event.index()];let name=&world.content.chronicle_kinds[event.kind.index()].name;
        matches!(name.as_str(),"guild-plot-sounded"|"guild-plot-backed"|"guild-vote-cast"|"guild-leader-deposed"|"guild-schism-founded"|"guild-betrayed").then(||GuildPlotPage {event:event.id,at:event.time,kind:name.clone(),people:event.actors.clone()})
    }).collect();
    GuildPage {group:id,name:world.content.bands.names[group.name.index()].clone(),level:state.level,prestige:state.prestige,purse:group.purse,leader:group.leader,rule:state.rule,officers:state.officers.clone(),squads:state.squads.clone(),halls:state.halls.clone(),works:state.works.clone(),standards:state.standards.clone(),commands:state.combat_commands.clone(),aim:state.aim.clone(),stances:state.stances.clone(),members,plots,events:history.events,red:state.red}
}

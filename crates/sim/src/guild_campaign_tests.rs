#[test]
fn failed_lawful_challenger_remains_until_an_authorized_costly_sanction() {
    let mut world=world(3);guild(&mut world,GuildRule::Assembly);world.call_guild_meeting(PlayerId(0),PlayerId(1)).unwrap();
    world.guild_vote(PlayerId(0),false).unwrap();world.guild_vote(PlayerId(2),false).unwrap();assert_eq!(world.players[1].group.unwrap().group,GroupId(0));
    assert!(world.cast_out(PlayerId(1),PlayerId(0)).is_err());
    world.groups[0].guild.rule=Some(GuildRule::Founder);std::sync::Arc::make_mut(&mut world.content).guilds.dismissal_cost=25;
    let purse=world.players[0].wallet;world.cast_out(PlayerId(0),PlayerId(1)).unwrap();assert_eq!(world.players[0].wallet,purse-25);assert!(world.players[1].group.is_none());
}
#[test]
fn procedural_legitimacy_is_separate_from_disliking_the_leader() {
    let mut world=world(3);guild(&mut world,GuildRule::Assembly);world.acquaint(PlayerId(1),PlayerId(0));
    world.players[1].relations.iter_mut().find(|tie|tie.to==PlayerId(0)).unwrap().affinity=a2_base::Signed::new(-900);
    let standing=world.guild_standing(PlayerId(1));assert!(standing.legitimacy>0);assert_eq!(standing.coercion,0);
    world.players[1].group.as_mut().unwrap().grievance=1;assert_eq!(world.guild_standing(PlayerId(1)).legitimacy,0);
}

#[test]
fn a_known_reachable_outside_bed_changes_dependency_without_changing_traits() {
    let mut world=world(3);guild(&mut world,GuildRule::Assembly);let who=PlayerId(1);let at=world.groups[0].address;
    let home=DwellingId(0);world.groups[0].guild.halls.push(home);world.players[1].home.dwelling=Some(home);
    let edge=world.content.edges.iter().find(|edge|edge.from==at||edge.to==at).unwrap().clone();let outside=if edge.from==at {edge.to}else{edge.from};
    let content=std::sync::Arc::make_mut(&mut world.content);content.locations[outside.index()].safe=true;content.locations[outside.index()].inn_price=1;
    world.players[1].map.draw(edge.id,true);world.players[1].wallet=100;let traits=world.players[1].traits.clone();
    assert!(world.guild_standing(who).outside_option.is_none());assert!(world.guild_standing(who).dependency>0);
    world.players[1].map.stand_in(outside);assert_eq!(world.guild_standing(who).outside_option,Some(outside));assert_eq!(world.guild_standing(who).dependency,0);assert_eq!(world.players[1].traits,traits);
}

#[test]
fn explicit_punishment_costs_resources_and_can_lose_a_friends_legitimacy() {
    let mut world=world(3);guild(&mut world,GuildRule::Assembly);
    world.acquaint(PlayerId(2),PlayerId(1)).friend=true;
    std::sync::Arc::make_mut(&mut world.content).guilds.dismissal_cost=25;
    world.players[0].wallet=24;let before=world.snapshot();
    assert!(world.cast_out(PlayerId(0),PlayerId(1)).is_err());assert_eq!(world.snapshot(),before);
    world.players[0].wallet=100;assert!(world.guild_standing(PlayerId(2)).legitimacy>0);
    world.cast_out(PlayerId(0),PlayerId(1)).unwrap();assert_eq!(world.players[0].wallet,75);
    assert!(world.players[2].group.unwrap().grievance>0);assert_eq!(world.guild_standing(PlayerId(2)).legitimacy,0);
}

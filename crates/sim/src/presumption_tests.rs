//! What a person leaves out, skips and chooses on what they take another to know, in worlds.
use a2_base::ids::*;
use a2_base::Permille;
use a2_content::runtime::FactName;
use a2_protocol::{Act,IncidentRef};
use crate::impressions::tests::{first_hand,tell,town_world};
use crate::World;

const HOLDER:PlayerId=PlayerId(0);
const THEM:PlayerId=PlayerId(3);

fn warning(world:&World)->StoryletId {world.content.storylets.iter().find(|storylet|storylet.name=="warn-a-friend").unwrap().id}
/// Whom `HOLDER` is offered a warning to and of which incidents, as their own view has it.
fn warned(world:&World)->Vec<(PlayerId,Vec<IncidentRef>)> {
    let via=Some(warning(world));
    world.observe(HOLDER).opportunities.into_iter().filter_map(|offer|match offer.act {
        Act::Tell {to,incidents,via:said,..} if said==via=>Some((to,incidents.into_iter().map(|said|said.incident).collect())),
        _=>None,
    }).collect()
}
/// `HOLDER` has heard two harms of `THEM` from two people, then been let down by them at first hand,
/// and has two friends standing by.
fn warned_and_wronged(world:&mut World)->(PlayerId,PlayerId) {
    let (friend,other,day)=(PlayerId(5),PlayerId(6),world.time.day());
    for (witness,name,victim) in [(PlayerId(1),"stole",PlayerId(6)),(PlayerId(2),"attacked",PlayerId(7))] {
        let seen=first_hand(world,witness,name,THEM,Some(victim),day);tell(world,witness,HOLDER,&[seen]);
    }
    let due:Vec<_>=world.queue.values().cloned().collect();world.queue.clear();
    world.move_clock(world.time.plus_minutes(5));
    for event in due {world.schedule(world.time,event);}
    let incident_kind=|name:&str|world.content.incidents.iter().find(|kind|kind.name==name).unwrap().id;
    let own=a2_protocol::Incident {kind:incident_kind("broke-word"),doer:THEM,target:Some(HOLDER),day,place:None,source:a2_protocol::IncidentSource::TookPart,evidence:a2_protocol::EvidenceStatus {known_origin:Some(a2_protocol::EvidenceId {actor:HOLDER,at:world.time}),observed_at:Some(world.time),..Default::default()}.into(),confidence:Permille::ONE,hops:0,learned:world.time,status:a2_protocol::IncidentStatus::Held};
    world.hold_incident(HOLDER,own,None);
    for friend in [friend,other] {for (from,to) in [(HOLDER,friend),(friend,HOLDER)] {let at=world.ensure_relationship(from,to).unwrap();world.players[from.index()].relations[at].friend=true;}}
    world.read_impressions(HOLDER);
    (friend,other)
}

#[test]
fn warn_a_friend_passes_over_a_friend_taken_to_hold_the_incidents_and_tells_the_rest_only_what_they_lack() {
    let mut world=town_world(None);let (friend,other)=warned_and_wronged(&mut world);
    let before=warned(&world);
    let said=|who:PlayerId,all:&[(PlayerId,Vec<IncidentRef>)]|all.iter().find(|(to,_)|*to==who).map(|(_,incidents)|incidents.clone());
    let all=said(friend,&before).expect("the friend is warned");
    assert_eq!((all.len(),said(other,&before).map(|held|held.len())),(3,Some(3)));
    // The holder told one friend all three some days ago and the other one of them, and is taken to have been believed.
    for incident in &all {world.presume_told_incident(HOLDER,friend,*incident);}
    world.presume_told_incident(HOLDER,other,all[0]);
    let after=warned(&world);
    assert_eq!(said(friend,&after),None,"a friend taken to hold all of it is not warned again");
    assert_eq!(said(other,&after),Some(all[1..].to_vec()),"the other is told what they are not taken to hold");
    // The friend never believed a word of it, and the holder has no way to know: they are still passed over.
    world.players[friend.index()].incidents=Default::default();
    assert_eq!(said(friend,&warned(&world)),None);
}

#[test]
fn with_nothing_presumed_every_offer_and_turn_is_the_one_made_with_no_room_for_presuming() {
    let build=|limit:Option<u16>|{
        let mut world=town_world(None);
        if let Some(limit)=limit {std::sync::Arc::make_mut(&mut world.content).tuning.presumed_limit=limit;}
        warned_and_wronged(&mut world);
        // What was said to the holder in getting here leaves each taken to hold what they said; the ring is emptied.
        for person in &mut world.players {for tie in &mut person.relations {tie.presumed.clear();}}
        let kind=world.content.runtime.fact(FactName::ZoneDanger).unwrap();
        for person in 0..8u32 {
            let at=world.time;
            world.learn(PlayerId(person),crate::state::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::state::FactKey {kind,a:person%3,b:0},value:2,confidence:Permille::ONE,source:crate::state::Source::Observed,hops:0,learned:at,contested:false});
        }
        world
    };
    let (room,none)=(build(None),build(Some(0)));
    let mut offered=0;
    for person in (0..8).map(PlayerId) {
        let (here,there)=(room.observe(person),none.observe(person));
        offered+=here.opportunities.len();
        assert_eq!(here.opportunities,there.opportunities,"{person:?}");
        assert_eq!(crate::agent::decide(&here,&room.content),crate::agent::decide(&there,&none.content),"{person:?}");
    }
    assert!(offered>0,"there was something to offer");
}

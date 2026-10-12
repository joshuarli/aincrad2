// What one person leaves out of a night's talk for a listener they are taken to have told.
#[test]
fn a_teller_leaves_out_for_one_listener_what_they_told_them_and_says_it_to_another() {
    let mut world=gossip_pair(ShareMode::Open,false);
    std::sync::Arc::make_mut(&mut world.content).tuning.presumed_limit=4;
    let (teller,told,other)=(PlayerId(0),PlayerId(1),PlayerId(2));
    let sit=|world:&mut World,people:[PlayerId;2],at:u32|{
        world.time=SimTime(at);
        for person in people {world.players[person.index()].body.location=LocationId(0);world.players[person.index()].activity=Some(Activity {id:EpisodeId(person.0+at),action:Action::HangOut {slot:0},started:SimTime(at-60),ends:world.time,attribution:Default::default(),expedition:None});}
        world.gossip(LocationId(0),0);
    };
    let holds=|world:&World,who:PlayerId|world.players[who.index()].beliefs.iter().any(|held|held.key.kind==FactKindId(0)&&held.value==7);
    world.learn(teller,belief(7,1000,Source::Observed));
    sit(&mut world,[teller,told],60);
    assert!(holds(&world,told),"told the first night");
    // The listener lets it go, which the teller cannot see; the teller still takes them to hold it.
    world.players[told.index()].beliefs.clear();
    sit(&mut world,[teller,told],1500);
    assert!(!holds(&world,told),"not said again to the one told yesterday");
    sit(&mut world,[teller,other],2940);
    assert!(holds(&world,other),"said to another");
    // With no room for presuming the same night says it again.
    let mut bare=gossip_pair(ShareMode::Open,false);
    bare.learn(teller,belief(7,1000,Source::Observed));
    sit(&mut bare,[teller,told],60);bare.players[told.index()].beliefs.clear();
    sit(&mut bare,[teller,told],1500);
    assert!(holds(&bare,told),"said again where nothing is presumed");
}

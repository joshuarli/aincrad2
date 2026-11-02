//! The map a person has made by walking: where they have stood and the ways they have seen.
use crate::receipt::Receipt;
use a2_base::ids::*;
use a2_base::Permille;
use a2_content::EdgeDef;
use a2_content::runtime::{FactName};
use crate::state::*;
use crate::World;
pub use a2_model::map::Map;

impl World {
    /// The belief that states what the map shows of `key`, as something seen and certain:
    /// that a place on it is there, or how long an open way on it takes. Nothing for a key
    /// the map does not answer.
    pub(crate) fn map_states(&self,player:PlayerId,key:&FactKey)->Option<Belief> {
        let map=&self.players[player.index()].map;
        let value=match self.content.runtime.fact_name(key.kind)? {
            FactName::LocationExists if key.b==0=>map.shows(LocationId(u16::try_from(key.a).ok()?)).then_some(1)?,
            FactName::Route=>{let edge=self.edge_between(LocationId(u16::try_from(key.a).ok()?),LocationId(u16::try_from(key.b).ok()?))?;if !map.open(edge.id){return None;}i32::from(edge.minutes)},
            _=>return None,
        };
        Some(Belief {learned_event:None,origin:None,evidence:Default::default(),key:*key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false})
    }
    /// What `player` holds of `key`, to say, sell or write down: what their map shows,
    /// or else what they believe.
    pub(crate) fn knowledge_of(&self,player:PlayerId,key:&FactKey)->Option<Belief> {
        self.map_states(player,key).or_else(||{let beliefs=&self.players[player.index()].beliefs;beliefs.binary_search_by_key(key,|belief|belief.key).ok().map(|at|beliefs[at].clone())})
    }
    /// The value and the observed remainder of what `player` holds of a tally, without a copy of the belief.
    pub(crate) fn tally_held(&self,player:PlayerId,key:&FactKey)->Option<(i32,u32)> {
        if let Some(belief)=self.map_states(player,key) {return Some((belief.value,belief.evidence.observed_remainder));}
        let beliefs=&self.players[player.index()].beliefs;
        beliefs.binary_search_by_key(key,|belief|belief.key).ok().map(|at|(beliefs[at].value,beliefs[at].evidence.observed_remainder))
    }
    /// Whether what arrives as a belief is something the map already answers, and so is not kept.
    pub(crate) fn map_answers(&self,player:PlayerId,key:&FactKey)->bool {self.map_states(player,key).is_some()}

    /// Sets a belief the map now answers against what was seen, and drops it. One that
    /// said otherwise is corrected first, so whoever told it answers for it as for any
    /// other thing seen to be false.
    fn settle_belief(&mut self,player:PlayerId,key:FactKey,seen:i32) {
        let beliefs=&self.players[player.index()].beliefs;
        let Ok(at)=beliefs.binary_search_by_key(&key,|belief|belief.key) else {return;};
        // A way seen barred contradicts only a belief that it can be walked.
        let agrees=beliefs[at].value==seen||seen==0&&beliefs[at].value<=0;
        if !agrees {self.learn_belief(player,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:seen,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
        let beliefs=&mut self.players[player.index()].beliefs;
        if let Ok(at)=beliefs.binary_search_by_key(&key,|belief|belief.key) {beliefs.remove(at);}
    }
    /// Puts a place on `player`'s map as somewhere they now know is there. The first
    /// knowledge of a hidden place is recorded as it is for one who is told of it, so
    /// that who knew of it, and from whom, can be followed from whoever found it.
    fn chart_place(&mut self,player:PlayerId,place:LocationId) {
        let known_before=!self.players[player.index()].map.show(place);
        let Some(kind)=self.content.runtime.fact(FactName::LocationExists) else {return;};
        let key=FactKey {kind,a:u32::from(place.0),b:0};
        let held=self.players[player.index()].beliefs.binary_search_by_key(&key,|belief|belief.key).is_ok();
        self.settle_belief(player,key,1);
        if known_before||held||!self.content.facts[kind.index()].track||!self.content.locations[place.index()].hidden {return;}
        if !matches!(self.chronicle_keeping,crate::world::ChronicleKeeping::Retire {..}) {self.propagation.push(PropagationRecord::new(self.time,player,key,1,Permille::ONE,Source::Observed,0));}
        self.record(Receipt::FactLearned {learner:player,what:key,value:1,hops:0},self.players[player.index()].body.location);
    }
    /// Puts a way on `player`'s map as they see it now, open or barred, with the places
    /// at its ends. What they believed of it gives way to what they see.
    pub(crate) fn chart_way(&mut self,player:PlayerId,edge:&EdgeDef) {
        let open=self.edge_open(edge);
        self.players[player.index()].map.draw(edge.id,open);
        for place in [edge.from,edge.to] {self.chart_place(player,place);}
        let Some(kind)=self.content.runtime.fact(FactName::Route) else {return;};
        let seen=if open {i32::from(edge.minutes)} else {0};
        for (a,b) in [(edge.from,edge.to),(edge.to,edge.from)] {self.settle_belief(player,FactKey {kind,a:u32::from(a.0),b:u32::from(b.0)},seen);}
    }
    /// Puts on `player`'s map where they stand and every way out of it in plain sight.
    /// A hidden way is charted only by whoever finds it.
    pub(crate) fn chart_here(&mut self,player:PlayerId) {
        let place=self.players[player.index()].body.location;
        self.players[player.index()].map.stand_in(place);
        self.chart_place(player,place);
        let content=self.content.clone();
        match content.runtime.edges_at(place,content.edges.len()) {
            Some(ways)=>for &id in ways {self.chart_seen_way(player,&content.edges[id.index()]);},
            None=>for edge in content.edges.iter().filter(|edge|edge.from==place||edge.to==place) {self.chart_seen_way(player,edge);},
        }
    }
    fn chart_seen_way(&mut self,player:PlayerId,edge:&EdgeDef) {
        // A hidden way already found is looked at again like any other: it may have opened or shut.
        if self.content.is_retired(edge.id)||(edge.hidden&&!self.players[player.index()].map.has_way(edge.id)) {return;}
        let map=&self.players[player.index()].map;
        // Nothing to do for a way already charted as it now stands, unless something is believed of it that seeing it settles.
        if map.has_way(edge.id)&&map.shut(edge.id)!=self.edge_open(edge)&&!self.believes_of_way(player,edge) {return;}
        self.chart_way(player,edge);
    }
    /// Whether `player` holds any belief about the way, in either direction.
    fn believes_of_way(&self,player:PlayerId,edge:&EdgeDef)->bool {
        let Some(kind)=self.content.runtime.fact(FactName::Route) else {return false;};
        let beliefs=&self.players[player.index()].beliefs;
        [(edge.from,edge.to),(edge.to,edge.from)].into_iter().any(|(a,b)|beliefs.binary_search_by_key(&FactKey {kind,a:u32::from(a.0),b:u32::from(b.0)},|belief|belief.key).is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_content::{FactKindDef,FactType,FloorDef,LocationDef,LocationKind,MemoryKindDef,Opens,RelRuleDef};
    use a2_protocol::{Action,Failure,Turn};

    const TOWN:LocationId=LocationId(0);const FIELD:LocationId=LocationId(1);const HOLLOW:LocationId=LocationId(2);const UPPER:LocationId=LocationId(3);
    const ROAD:EdgeId=EdgeId(0);const TRACK:EdgeId=EdgeId(1);const GATE:EdgeId=EdgeId(2);
    const ROUTE:FactKindId=FactKindId(0);const EXISTS:FactKindId=FactKindId(1);const NEWS:FactKindId=FactKindId(2);
    const ME:PlayerId=PlayerId(0);const OTHER:PlayerId=PlayerId(1);

    /// A town and the field beside it by a road anyone sees; a hollow beyond the field by
    /// a track that has to be found; and a gate out of the town to a town above, shut
    /// until someone has stood on the floor above.
    fn ground()->World {
        let mut content=crate::tests::fixture();
        let place=|id:LocationId,name:&str,safe:bool,hidden:bool|LocationDef {id,name:name.into(),kind:if safe {LocationKind::Town} else {LocationKind::Field},safe,level_min:0,level_max:0,hidden,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:Vec::new(),monument:false};
        content.locations.extend([place(HOLLOW,"Hollow",false,true),place(UPPER,"Upper",true,false)]);
        let way=|id:EdgeId,from,to,minutes,hidden,opens|a2_content::EdgeDef {id,from,to,minutes,hidden,encounter_rate:0,difficulty:0,opens};
        content.edges.extend([way(TRACK,FIELD,HOLLOW,15,true,Opens::Always),way(GATE,TOWN,UPPER,40,false,Opens::Reached(2))]);
        let floor=|number,locations:&[LocationId]|FloorDef {number,locations:locations.to_vec(),monsters:Vec::new(),boss:None,items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
        content.floors=vec![floor(1,&[TOWN,FIELD,HOLLOW]),floor(2,&[UPPER])];
        let fact=|id:FactKindId,name:&str,args:Vec<FactType>,value,track|FactKindDef {id,name:name.into(),args,value,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:10,lie_allowed:true,truth:None,track,floor:100,cap:1000};
        content.facts=vec![fact(ROUTE,"route",vec![FactType::Location,FactType::Location],FactType::Minutes,false),fact(EXISTS,"location-exists",vec![FactType::Location],FactType::Bool,true),fact(NEWS,"news",vec![FactType::Location],FactType::Level,false)];
        content.facts[0].truth=Some("route".into());content.facts[1].truth=Some("location-exists".into());
        content.memory_kinds=vec![MemoryKindDef {id:MemoryKindId(0),name:"misinformed-me".into()}];
        content.rel_rules.push(RelRuleDef {id:RelRuleId(1),name:"misinformed-me".into(),trust:-160,affinity:0,respect:0,familiarity:10,memory:true});
        content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:"fact-learned".into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema("fact-learned"),consequences:crate::tests::shipped_consequences("fact-learned")});
        content.tuning.belief_limit=32;content.tuning.assumption_confidence=500;content.tuning.hop_decay=1000;
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        world.queue.clear();world.decision_queue.clear();
        world
    }
    fn walk(world:&mut World,who:PlayerId,to:LocationId)->Option<Failure> {
        let minutes=world.edge_between(world.players[who.index()].body.location,to).map_or(0,|edge|u32::from(edge.minutes));
        let failure=world.apply(who,Turn {acts:Vec::new(),action:Action::Travel {to}}).action_failure;
        if failure.is_none() {world.time=SimTime(world.time.0+minutes);world.complete_episode(who);}
        failure
    }
    fn route(a:LocationId,b:LocationId)->FactKey {FactKey {kind:ROUTE,a:u32::from(a.0),b:u32::from(b.0)}}
    fn told(world:&World,key:FactKey,value:i32)->Belief {Belief {learned_event:None,origin:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false}}
    fn believes(world:&World,who:PlayerId,key:FactKey)->Option<i32> {world.players[who.index()].beliefs.iter().find(|belief|belief.key==key).map(|belief|belief.value)}
    fn minutes_to(world:&World,who:PlayerId,to:LocationId)->Option<u32> {crate::agent::travel_minutes(&world.observe(who),&world.content,to)}
    /// More things heard than anyone can hold, each surer and newer than anything held before.
    /// The world's own rules hold; the test moved the clock by hand, so nothing is left waiting behind it.
    fn sound(world:&mut World) {world.queue.clear();world.sync_fame_fixture();world.validate_invariants().unwrap();}
    fn flood(world:&mut World,who:PlayerId) {
        world.time=SimTime(world.time.0+1440);
        for index in 0..200 {let heard=told(world,FactKey {kind:NEWS,a:index,b:0},1);world.learn(who,heard);}
        assert_eq!(world.players[who.index()].beliefs.len(),world.belief_limit(who),"memory is full");
    }

    #[test]
    fn what_is_seen_from_where_one_stands_is_map_and_not_belief() {
        let world=ground();let map=&world.players[0].map;
        assert!(map.been(TOWN)&&map.shows(FIELD)&&!map.been(FIELD),"the field is known to be there by the road to it, and has not been stood in");
        assert!(map.open(ROAD)&&!map.has_way(TRACK),"a hidden track is not seen from the town");
        assert!(map.has_way(GATE)&&map.shut(GATE)&&map.shows(UPPER),"a shut gate in plain sight is on the map as shut, and so is where it leads");
        assert!(world.players[0].beliefs.is_empty(),"none of it is held as a belief");
        let seen=world.observe(ME).map;
        assert_eq!(seen.places,[TOWN]);
        assert_eq!(seen.ways,[a2_protocol::MapWay {from:TOWN,to:FIELD,minutes:20,open:true},a2_protocol::MapWay {from:TOWN,to:UPPER,minutes:40,open:false}]);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn local_route_projection_matches_the_authored_scan_for_parallel_and_loop_edges() {
        let mut world=ground();
        let mut content=(*world.content).clone();
        let mut next_edge_id=u16::try_from(content.edges.len()).expect("test edge count fits");
        let mut edge=content.edges[ROAD.index()].clone();
        edge.id=EdgeId(next_edge_id);
        edge.hidden=true;
        content.edges.push(edge);
        next_edge_id+=1;
        content.edges.push(a2_content::EdgeDef {
            id:EdgeId(next_edge_id),from:TOWN,to:TOWN,minutes:7,hidden:false,encounter_rate:0,difficulty:0,opens:Opens::Always,
        });
        next_edge_id+=1;
        content.edges.push(a2_content::EdgeDef {
            id:EdgeId(next_edge_id),from:TOWN,to:TOWN,minutes:9,hidden:false,encounter_rate:0,difficulty:0,opens:Opens::Reached(2),
        });
        next_edge_id+=1;
        let retired_edge=EdgeId(next_edge_id);
        content.edges.push(a2_content::EdgeDef {
            id:retired_edge,from:TOWN,to:FIELD,minutes:11,hidden:false,encounter_rate:0,difficulty:0,opens:Opens::Always,
        });
        content.retired.push(a2_content::RetiredId::Edge(retired_edge));
        content.resolve_runtime().unwrap();
        world.content_fp=content.fingerprint();world.content=std::sync::Arc::new(content);
        world.players[ME.index()].map=crate::map::Map::new(&world.content);
        world.players[ME.index()].map.draw(ROAD,true);

        for location in [TOWN,FIELD,HOLLOW,UPPER] {
            world.players[ME.index()].body.location=location;
            let expected_routes=world.content.edges.iter().filter_map(|edge| {
                let to=if edge.from==location {edge.to}else if edge.to==location {edge.from}else{return None;};
                if world.content.is_retired(edge.id)||!world.edge_open(edge) {return None;}
                if edge.hidden&&!world.knows_route(ME,location,to) {return None;}
                Some(a2_protocol::RouteStatus {
                    fee:if edge.minutes==0 {world.content.hub_travel_fee(location,to).expect("instant routes connect floor hubs")}else{0},
                    to,
                    minutes:edge.minutes,
                })
            }).collect::<Vec<_>>();
            let expected_barred=world.content.edges.iter().filter_map(|edge| {
                let to=if edge.from==location {edge.to}else if edge.to==location {edge.from}else{return None;};
                if world.content.is_retired(edge.id)||edge.hidden||world.edge_open(edge) {return None;}
                Some(a2_protocol::BarredRoute {
                    to,
                    by:match edge.opens {Opens::Fallen(boss)=>Some(boss),_=>None},
                })
            }).collect::<Vec<_>>();
            let projection=world.observe_projection(ME,Default::default());
            assert_eq!(projection.here.routes,expected_routes,"routes at {location:?}");
            assert_eq!(projection.here.barred,expected_barred,"barred routes at {location:?}");
        }
    }

    #[test]
    fn a_walked_way_is_never_lost_however_many_facts_arrive_and_a_told_one_can_be() {
        let mut world=ground();
        assert_eq!(walk(&mut world,ME,FIELD),None);
        // The track to the hollow is only heard of; the road was walked.
        let heard=told(&world,route(FIELD,HOLLOW),15);world.tell_fact(OTHER,ME,heard);
        assert_eq!((minutes_to(&world,ME,TOWN),minutes_to(&world,ME,HOLLOW)),(Some(20),Some(15)));
        flood(&mut world,ME);
        assert_eq!(believes(&world,ME,route(FIELD,HOLLOW)),None,"what was only told is crowded out");
        assert_eq!((minutes_to(&world,ME,TOWN),minutes_to(&world,ME,HOLLOW)),(Some(20),None),"the road walked is still known, the track heard of is not");
        assert!(world.players[0].map.open(ROAD)&&world.players[0].map.been(FIELD)&&world.players[0].map.been(TOWN));
        sound(&mut world);
    }

    #[test]
    fn a_told_way_is_a_belief_until_it_is_walked_and_whoever_found_it_can_tell_it() {
        let mut world=ground();
        // The other finds the track from the field: it is on their map, and no belief of theirs.
        world.players[OTHER.index()].body.location=FIELD;world.observe_facts(OTHER);
        let track=world.content.edges[TRACK.index()].clone();world.chart_way(OTHER,&track);
        assert!(world.players[OTHER.index()].beliefs.is_empty()&&world.players[OTHER.index()].map.open(TRACK)&&!world.players[OTHER.index()].map.been(HOLLOW));
        assert_eq!(world.propagation.iter().map(|record|(record.learner,record.key().kind,record.key().a,record.hops)).collect::<Vec<_>>(),[(OTHER,EXISTS,u32::from(HOLLOW.0),0)],"the first knowledge of a hidden place is on record");
        // Back in town they say so, both that the hollow is there and how long the track is; what the hearer's own map shows is not kept.
        world.players[OTHER.index()].body.location=TOWN;
        let report=world.apply(OTHER,Turn {acts:vec![a2_protocol::Act::Tell {to:ME,facts:[route(FIELD,HOLLOW),FactKey {kind:EXISTS,a:u32::from(HOLLOW.0),b:0},route(TOWN,FIELD)].into_iter().map(|key|a2_protocol::Assertion {cite_source:true,fact:key.into(),value:None}).collect(),incidents:Vec::new(),via:None}],action:Action::Wait {minutes:10}});
        assert!(report.act_failures.is_empty(),"what the map shows can be told: {:?}",report.act_failures);
        let me=&world.players[ME.index()];
        assert_eq!(me.beliefs.iter().map(|belief|(belief.key,belief.value,belief.source.clone())).collect::<Vec<_>>(),[(route(FIELD,HOLLOW),15,Source::Told(OTHER)),(FactKey {kind:EXISTS,a:u32::from(HOLLOW.0),b:0},1,Source::Told(OTHER))]);
        assert!(!me.map.has_way(TRACK)&&!me.map.shows(HOLLOW),"hearing of a way draws nothing on the map");
        // Walking it makes it map, and the beliefs are gone.
        assert_eq!(walk(&mut world,ME,FIELD),None);assert_eq!(walk(&mut world,ME,HOLLOW),None);
        let me=&world.players[ME.index()];
        assert!(me.beliefs.is_empty(),"what has been walked is no longer believed: {:?}",me.beliefs);
        assert!(me.map.open(TRACK)&&me.map.been(HOLLOW));
        assert_eq!(world.propagation.iter().filter(|record|record.learner==ME).map(|record|record.hops).collect::<Vec<_>>(),[1],"they learned of the hollow by being told, once");
        world.complete_episode(OTHER);sound(&mut world);
    }

    #[test]
    fn a_way_last_seen_barred_is_not_walked_until_news_says_it_opened() {
        let mut world=ground();
        assert_eq!(minutes_to(&world,ME,UPPER),None,"a gate seen shut is no way");
        assert_eq!(walk(&mut world,ME,FIELD),None);
        // The gate opens while they are away. Whoever stands in the town sees it; they do not.
        world.floors[1]=FloorState {opened:Some(Opening {at:world.time,by:None}),reached:Some(Opening {at:world.time,by:None})};
        world.observe_facts(OTHER);world.observe_facts(ME);
        assert!(world.players[OTHER.index()].map.open(GATE));
        assert!(world.players[ME.index()].map.shut(GATE),"a map does not change for what happens out of sight");
        assert_eq!(minutes_to(&world,ME,UPPER),None);
        // Word of it is news: a belief, held beside the map until they see for themself.
        let news=world.knowledge_of(OTHER,&route(TOWN,UPPER)).expect("whoever saw it open can say so");world.tell_fact(OTHER,ME,news);
        assert_eq!(believes(&world,ME,route(TOWN,UPPER)),Some(40));
        assert_eq!(minutes_to(&world,ME,UPPER),Some(60));
        assert_eq!(walk(&mut world,ME,TOWN),None);
        assert!(world.players[ME.index()].map.open(GATE)&&believes(&world,ME,route(TOWN,UPPER)).is_none(),"seen open, it is map");
        sound(&mut world);
    }

    #[test]
    fn a_way_told_open_and_seen_barred_is_laid_to_whoever_said_so() {
        let mut world=ground();
        assert_eq!(walk(&mut world,ME,FIELD),None);
        let lie=told(&world,route(TOWN,UPPER),5);world.tell_fact(OTHER,ME,lie);
        assert_eq!(minutes_to(&world,ME,UPPER),Some(25),"they believe it");
        assert_eq!(walk(&mut world,ME,TOWN),None);
        assert_eq!(believes(&world,ME,route(TOWN,UPPER)),None);assert_eq!(minutes_to(&world,ME,UPPER),None);
        let misinformed=world.content.chronicle_kinds.iter().find(|kind|kind.name=="misinformed").unwrap().id;
        assert_eq!(world.chronicle.iter().filter(|event|event.kind==misinformed).map(|event|event.actors.clone()).collect::<Vec<_>>(),[vec![ME,OTHER]]);
        assert!(world.players[ME.index()].relations.iter().any(|edge|edge.to==OTHER&&edge.trust.get()<0));
        assert_eq!(walk(&mut world,ME,UPPER),Some(Failure::RouteBarred));
        sound(&mut world);
    }
}

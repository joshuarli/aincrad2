//! Subjective routes, known places and available suppliers.
use super::*;

// Zero minutes can describe a paid gate only between distinct floor hubs.
// Elsewhere it supplies no route, even when someone confidently says it does.
pub(super) fn route_belief_is_way(content:&Content,a:u32,b:u32,minutes:i32)->bool {
    minutes>0||minutes==0&&u16::try_from(a).ok().zip(u16::try_from(b).ok()).is_some_and(|(a,b)|content.hub_travel_fee(LocationId(a),LocationId(b)).is_some())
}

pub(super) fn knows_location(view: &Deliberation, content: &Content, id: LocationId) -> bool {
    view.known_locations(content).binary_search(&id).is_ok() || (id.index() >= content.locations.len() && knows_location_directly(view, content, id))
}

pub(super) fn knows_location_directly(view: &AgentView<'_>, content: &Content, id: LocationId) -> bool {
    id == view.me.location || view.here.routes.iter().any(|r| r.to == id) || view.map.shows(id)
        || belief(view, content, FactName::LocationExists, u32::from(id.0), 0).is_some_and(|b| b.value != 0 && b.confidence.get() >= content.tuning.assumption_confidence)
        || fact_kind(content, FactName::Route).is_some_and(|kind| view.beliefs.outlines_of_kind(kind).any(|belief| route_belief_is_way(content,belief.fact.a,belief.fact.b,belief.value)
            && belief.confidence.get() >= content.tuning.assumption_confidence && (belief.fact.a == u32::from(id.0) || belief.fact.b == u32::from(id.0))))
}

pub(super) fn zone_danger(view: &Deliberation, content: &Content, id: LocationId) -> Option<i32> {
    zone_danger_directly(view, content, id)
}

pub(super) fn zone_danger_directly(view: &AgentView<'_>, content: &Content, id: LocationId) -> Option<i32> {
    belief(view, content, FactName::ZoneDanger, u32::from(id.0), 0)
        .filter(|b| b.confidence.get() >= content.tuning.assumption_confidence).map(|b| b.value)
}

/// The places `knows_location_directly` finds, ascending, in one pass over the beliefs.
pub(super) fn known_location_list(view:&AgentView<'_>,content:&Content)->Vec<LocationId> {
    let count = content.locations.len();
    // A mark for each place there is, since most are named many times over, once for each way to them.
    let mut known = vec![0u64; count.div_ceil(64)];
    let mut push_id = |id: u32| {
        if (id as usize) < count { known[id as usize / 64] |= 1 << (id % 64); }
    };
    push_id(u32::from(view.me.location.0));
    for r in &view.here.routes { push_id(u32::from(r.to.0)); }
    // The map marks what lies at the end of each way on it, so its ways need not be gone over.
    for place in view.map.shown() { push_id(u32::from(place.0)); }
    let threshold = content.tuning.assumption_confidence;
    if let Some(kind) = fact_kind(content, FactName::LocationExists) {
        if view.beliefs.is_sorted_by_key() {
            let mut last_a: Option<u32> = None;
            for b in view.beliefs.outlines_of_kind(kind).filter(|b| b.fact.b == 0) {
                if last_a == Some(b.fact.a) { continue; }
                last_a = Some(b.fact.a);
                if b.value != 0 && b.confidence.get() >= threshold { push_id(b.fact.a); }
            }
        } else {
            let mut answered: Vec<u32> = Vec::new();
            for b in view.beliefs.outlines_of_kind(kind).filter(|b| b.fact.b == 0) {
                if answered.contains(&b.fact.a) { continue; }
                answered.push(b.fact.a);
                if b.value != 0 && b.confidence.get() >= threshold { push_id(b.fact.a); }
            }
        }
    }
    if let Some(kind) = fact_kind(content, FactName::Route) {
        for b in view.beliefs.outlines_of_kind(kind).filter(|b| route_belief_is_way(content, b.fact.a, b.fact.b, b.value) && b.confidence.get() >= threshold) {
            push_id(b.fact.a);
            push_id(b.fact.b);
        }
    }
    let mut places = Vec::with_capacity(known.iter().map(|word| word.count_ones() as usize).sum());
    for (at, mut word) in known.into_iter().enumerate() {
        while word != 0 {
            places.push(LocationId(u16::try_from(at * 64 + word.trailing_zeros() as usize).expect("a pack's places fit their ids")));
            word &= word - 1;
        }
    }
    places
}

/// Route knowledge is read from perception, then the person's own map, then what they
/// have been told. A way their map shows barred is walked only on news that it has
/// opened: a belief held of it since they last saw it.
/// The content graph supplies identities only; its hidden edges cannot reveal a path.
pub(super) fn route(view: &Deliberation, content: &Content, target: LocationId) -> Option<(LocationId, u32)> {
    let start = view.me.location;
    if target == start { return Some((start, 0)); }
    let (cost, first) = view.route_search(content).borrow_mut().to(view, content, target)?;
    Some((first, cost))
}

fn never_dungeon(view:&AgentView<'_>,content:&Content)->bool {
    view.me.leisure.lifestyle.iter().any(|held|content.nerve_entries.iter().any(|row|row.mark==held.kind&&row.effect==a2_content::NerveEffect::NeverDungeon))
}

type KnownWay=(LocationId,LocationId,u32,u32);

/// The ways a person could publish: what their map or the news they hold says of them, and never one their map shows barred.
fn publishable_routes(view:&AgentView<'_>,content:&Content)->Vec<KnownWay> {
    let Some(kind)=fact_kind(content,FactName::Route) else {return Vec::new();};
    let mut known:Vec<KnownWay>=map_routes(view,content).chain(believed_routes(view,content)).collect();
    known.sort_unstable();known.dedup();
    known.retain(|&(from,to,minutes,_)|!view.map.way(from,to).is_some_and(|way|!way.open)&&view.knowledge_of(content,&FactRef {kind,a:u32::from(from.0),b:u32::from(to.0)})
        .is_some_and(|held|held.confidence.get()>=content.tuning.assumption_confidence&&u32::try_from(held.value).ok()==Some(minutes)));
    known
}

fn remembered_fee(content:&Content,from:LocationId,to:LocationId,minutes:u32)->u32 {
    if minutes==0 {content.hub_travel_fee(from,to).expect("instant remembered routes connect paid floor hubs")} else {0}
}

fn map_routes<'v>(view:&'v AgentView<'_>,content:&'v Content)->impl Iterator<Item=KnownWay>+'v {
    view.map.ways().filter(|way|way.open).map(|way|map_route(content,&way))
}

fn map_route(content:&Content,way:&a2_protocol::MapWay)->KnownWay {
    let minutes=u32::from(way.minutes);(way.from,way.to,minutes,remembered_fee(content,way.from,way.to,minutes))
}

fn believed_routes<'v>(view:&'v AgentView<'_>,content:&'v Content)->impl Iterator<Item=KnownWay>+'v {
    fact_kind(content,FactName::Route).into_iter().flat_map(|kind|view.beliefs.outlines_of_kind(kind))
        .filter(|held|route_belief_is_way(content,held.fact.a,held.fact.b,held.value)&&held.confidence.get()>=content.tuning.assumption_confidence)
        .filter_map(|held| {
            let (Ok(from),Ok(to))=(u16::try_from(held.fact.a),u16::try_from(held.fact.b)) else {return None;};
            let (from,to,minutes)=(LocationId(from),LocationId(to),u32::try_from(held.value).expect("nonnegative route duration"));
            Some((from,to,minutes,remembered_fee(content,from,to,minutes)))
        })
}

/// What reaching a place costs for one amount of fares spent, the first step, and whether the search has left it.
type RouteLabel=(u32,LocationId,bool);

/// What a search holds of the places it has looked at: what the search held when it reached each, and its labels, chained from the
/// place's head in one arena. The order of the labels means nothing, since every question asked of them is about one amount spent or
/// about all of them.
struct RouteLabels {
    /// Where each place of the pack stands in `places`, once it is looked at.
    seen:Vec<u32>,
    places:Vec<(Option<(u32,LocationId)>,u32)>,
    labels:Vec<(u32,RouteLabel,u32)>,
}
impl RouteLabels {
    const NONE:u32=u32::MAX;
    fn new(places:usize)->Self {Self {seen:vec![Self::NONE;places],places:Vec::with_capacity(64),labels:Vec::with_capacity(64)}}
    fn held(&self,place:LocationId)->Option<&(Option<(u32,LocationId)>,u32)> {self.places.get(self.seen[place.index()] as usize)}
    fn reached(&self,place:LocationId)->Option<(u32,LocationId)> {self.held(place)?.0}
    fn reach(&mut self,place:LocationId,label:(u32,LocationId)) {self.places[self.seen[place.index()] as usize].0.get_or_insert(label);}
    fn at(&self,place:LocationId)->impl Iterator<Item=(u32,RouteLabel)>+'_ {
        std::iter::successors(self.held(place).map(|held|held.1),|at|Some(self.labels[*at as usize].2).filter(|next|*next!=Self::NONE))
            .map(|at|{let (spent,label,_)=self.labels[at as usize];(spent,label)})
    }
    fn get(&self,place:LocationId,spent:u32)->Option<RouteLabel> {self.at(place).find(|(held,_)|*held==spent).map(|(_,label)|label)}
    fn insert(&mut self,place:LocationId,spent:u32,label:RouteLabel) {
        let head=self.held(place).map_or(Self::NONE,|held|held.1);let mut at=head;
        while at!=Self::NONE {
            let held=&mut self.labels[at as usize];
            if held.0==spent {held.1=label;return;}
            at=held.2;
        }
        let at=u32::try_from(self.labels.len()).expect("route labels fit");
        self.labels.push((spent,label,head));
        if head==Self::NONE {self.seen[place.index()]=u32::try_from(self.places.len()).expect("a pack's places fit");self.places.push((None,at));}
        else {self.places[self.seen[place.index()] as usize].1=at;}
    }
}

/// Every believed shortest way from where the observer stands, looked for only as far as it is asked: a question goes on from where the
/// last one stopped, since most are about places near by. A location is answered with what the search held when it reached that location,
/// least minutes first, then least fares, then least location id. Equal routes use the first step with the least id.
pub(super) struct RouteSearch {
    start:LocationId,
    never_dungeon:bool,
    /// Whether the ways on the map are read at each place as the search comes to it; if not, they are among `told`.
    by_map:bool,
    /// The ways seen here and heard of, from each of their ends, by that end.
    told:Vec<(LocationId,LocationId,KnownWay)>,
    /// A place the search has reached and not yet looked out from.
    arrived:Option<(u32,u32,LocationId,LocationId)>,
    ancestry:Option<std::collections::BTreeMap<(LocationId,u32),((LocationId,u32),KnownWay)>>,
    /// The least minutes, fares, place and first step still to be gone on from.
    pending:std::collections::BinaryHeap<std::cmp::Reverse<(u32,u32,LocationId,LocationId)>>,
    labels:RouteLabels,
}
impl RouteSearch {
    pub(super) fn new(view:&AgentView<'_>,content:&Content)->Self {
        let start=view.me.location;
        let by_map=view.map.ways_at(start).is_some();
        let here=view.here.routes.iter().map(|way|(start,way.to,u32::from(way.minutes),way.fee));
        Self::along(view,content,here.chain((!by_map).then(||map_routes(view,content)).into_iter().flatten()).chain(believed_routes(view,content)),by_map)
    }
    /// A search along the ways given, and those of the map too where it is `by_map`. A way leading out of the pack is never taken.
    fn along(view:&AgentView<'_>,content:&Content,ways:impl Iterator<Item=KnownWay>,by_map:bool)->Self {
        let start=view.me.location;let present=|end:LocationId|end.index()<content.locations.len();
        let mut told:Vec<_>=ways.filter(|&(from,to,_,_)|present(from)&&present(to))
            .flat_map(|way|[Some((way.0,way.1,way)),(way.0!=way.1).then_some((way.1,way.0,way))]).flatten().collect();
        told.sort_unstable();told.dedup();
        let (mut labels,mut pending)=(RouteLabels::new(content.locations.len()),std::collections::BinaryHeap::new());
        if present(start) {labels.insert(start,0,(0,start,false));pending.push(std::cmp::Reverse((0,0,start,start)));}
        // A mark that forbids the labyrinth forbids every way into one, whatever the way.
        Self {start,never_dungeon:never_dungeon(view,content),by_map,told,arrived:None,ancestry:None,pending,labels}
    }
    fn told_at(&self,place:LocationId)->std::ops::Range<usize> {
        let first=self.told.partition_point(|(from,_,_)|*from<place);
        first..first+self.told[first..].partition_point(|(from,_,_)|*from==place)
    }
    /// The least minutes to a place, and the first step there.
    fn to(&mut self,view:&AgentView<'_>,content:&Content,target:LocationId)->Option<(u32,LocationId)> {
        if target.index()>=content.locations.len() {return None;}
        if let Some(reached)=self.labels.reached(target) {return Some(reached);}
        // What no known way touches is not worth a search of everything else.
        if target!=self.start&&self.told_at(target).is_empty()&&!(self.by_map&&view.map.ways_at(target).is_some_and(|mut ways|ways.any(|way|way.open))) {return None;}
        self.go_on(view,content,Some(target));
        self.labels.reached(target)
    }
    /// Searches on until it arrives at `target`, or everywhere it can, and says whether it arrived.
    fn go_on(&mut self,view:&AgentView<'_>,content:&Content,target:Option<LocationId>)->bool {
        loop {
            if let Some((cost,spent,current,first))=self.arrived.take() {
                self.labels.insert(current,spent,(cost,first,true));
                for at in self.told_at(current) {let (_,next,way)=self.told[at];self.look(view,content,(cost,spent,current,first),next,way);}
                if self.by_map {
                    for way in view.map.ways_at(current).into_iter().flatten().filter(|way|way.open) {
                        let next=if way.from==current {way.to} else {way.from};
                        // A place reached already as soon and as cheaply as this one gains nothing by a way that takes time or money.
                        if (way.minutes>0||content.tuning.gate_fee>0)&&self.labels.at(next).any(|(held_spent,(held,_,_))|held_spent<=spent&&held<=cost) {continue;}
                        self.look(view,content,(cost,spent,current,first),next,map_route(content,&way));
                    }
                }
            }
            let Some(std::cmp::Reverse((cost,spent,current,first)))=self.pending.pop() else {return false;};
            // An improved or visited label leaves an obsolete entry waiting, which changes nothing.
            if self.labels.get(current,spent)!=Some((cost,first,false)) {continue;}
            // The answer for a place is fixed when the search arrives there; a later equal
            // way through a place already left never replaces it.
            self.labels.reach(current,(cost,first));
            self.arrived=Some((cost,spent,current,first));
            if target==Some(current) {return true;}
        }
    }
    /// Weighs one way out of a place the search has reached. A faster route can consume more fares than a slower one, so the best answer
    /// for each amount spent is kept, and an affordable onward route is not lost.
    fn look(&mut self,view:&AgentView<'_>,content:&Content,(cost,spent,current,first):(u32,u32,LocationId,LocationId),next:LocationId,way:KnownWay) {
        let (_,_,minutes,fee)=way;
        let Some(next_spent)=spent.checked_add(fee).filter(|spent|*spent<=view.me.col) else {return;};
        if self.never_dungeon&&content.locations[next.index()].kind==a2_content::LocationKind::Labyrinth {return;}
        let next_cost=cost.checked_add(minutes).expect("route cost overflow");
        let next_first=if current==self.start {next} else {first};
        // Who came here as soon for less can do from here all that this way could, and is always there first. Among those who paid
        // the same the least first step stands.
        if self.labels.at(next).any(|(held_spent,(cost,first,_))|held_spent<next_spent&&cost<=next_cost||held_spent==next_spent&&(cost,first)<=(next_cost,next_first)) {return;}
        if self.labels.get(next,next_spent).is_some_and(|(_,_,visited)|visited) {return;}
        self.labels.insert(next,next_spent,(next_cost,next_first,false));
        self.pending.push(std::cmp::Reverse((next_cost,next_spent,next,next_first)));
        if let Some(ancestry)=&mut self.ancestry {ancestry.insert((next,next_spent),((current,spent),way));}
    }
    /// The ways of the route to `target`, in the order they are walked.
    fn proof(&mut self,view:&AgentView<'_>,content:&Content,target:LocationId)->Option<Vec<KnownWay>> {
        self.ancestry=Some(std::collections::BTreeMap::new());
        if !self.go_on(view,content,Some(target)) {return None;}
        let (ancestry,(_,spent,_,_))=(self.ancestry.as_ref()?,self.arrived?);
        let mut cursor=(target,spent);let mut proof=Vec::new();
        while cursor!=(self.start,0) {
            let &(previous,way)=ancestry.get(&cursor).expect("a reached proof state has a predecessor");
            proof.push(way);cursor=previous;assert!(proof.len()<=ancestry.len(),"route ancestry contains a cycle");
        }
        proof.reverse();Some(proof)
    }
    /// What the search has reached so far, by place.
    #[cfg(test)]
    fn reached(&self,content:&Content)->Vec<Option<(u32,LocationId)>> {content.locations.iter().map(|place|self.labels.reached(place.id)).collect()}
}

/// A complete sale of the observer's standing boss room and shortest held route.
/// Perceived but unheld ways cannot be published, and a partial route is not sold.
/// The complete claim set shares a guide's structural budget of sixteen facts.
pub fn boss_navigation_facts_view(view:&AgentView<'_>,content:&Content)->Option<Vec<FactRef>> {
    let boss=standing_boss(view,content)?;let exists=fact_kind(content,FactName::LocationExists)?;
    let room=FactRef {kind:exists,a:u32::from(boss.location.0),b:0};
    view.knowledge_of(content,&room).filter(|held|held.value>0&&held.confidence.get()>=content.tuning.assumption_confidence)?;
    let mut facts=vec![room];facts.extend(held_route_facts(view,content,boss.location)?);
    facts.sort_by_key(|fact|(fact.kind,fact.a,fact.b));facts.dedup();
    (facts.len()<=16).then_some(facts)
}

/// The ways of the person's shortest publishable route from where they stand to `target`, as route facts.
pub(super) fn held_route_facts(view:&AgentView<'_>,content:&Content,target:LocationId)->Option<Vec<FactRef>> {
    let route=fact_kind(content,FactName::Route)?;
    let proof=RouteSearch::along(view,content,publishable_routes(view,content).into_iter(),false).proof(view,content,target)?;
    Some(proof.into_iter().map(|(from,to,_,_)|FactRef {kind:route,a:u32::from(from.0),b:u32::from(to.0)}).collect())
}

/// The first known step toward the nearest safe place, using perception, map, or belief.
pub fn safety_step_view(view:&AgentView<'_>,content:&Content)->Option<LocationId> {
    if content.locations[view.me.location.index()].safe {return None;}
    let view=&Deliberation::new(view,content);
    safe_town(view,content,false).and_then(|town|route(view,content,town)).map(|(hop,_)|hop)
}

pub fn travel_minutes_view(view: &AgentView<'_>, content: &Content, target: LocationId) -> Option<u32> {
    let view = &Deliberation::new(view, content);
    route(view, content, target).map(|(_, minutes)| minutes)
}

pub(super) fn hunting_zone(view: &Deliberation, content: &Content, safest: bool) -> Option<LocationId> {
    *view.cache().hunting_zone[usize::from(safest)].get_or_init(|| {
        view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|l| !content.is_retired(l.id) && !l.safe && l.kind != a2_content::LocationKind::Boss)
            .filter_map(|l| {
                let danger = zone_danger(view, content, l.id)?;
                if !dares(view, content, l.id) { return None; }
                let distance = route(view, content, l.id)?.1;
                let merit = if safest { -danger } else { -(danger - i32::from(view.me.level) - 1).abs() };
                Some((l.id, merit, distance))
            }).min_by_key(|(id, merit, distance)| (-*merit, *distance, *id)).map(|(id, _, _)| id)
    })
}

pub(super) fn training_share(view: &Deliberation, content: &Content, location: LocationId) -> Option<u16> {
    let highest = view.me.party.as_ref().filter(|party| !party.suspended).map_or(view.me.level, |party| {
        view.here.players.iter().filter(|player| party.members.contains(&player.player))
            .map(|player| player.level).chain(std::iter::once(view.me.level)).max().expect("own level supplied")
    });
    let danger = zone_danger(view, content, location)?;
    Some(content.tuning.xp_danger.iter().filter(|(gap, _)| i32::from(*gap) <= danger - i32::from(highest))
        .map(|(_, share)| *share).next_back().unwrap_or(0))
}

pub(super) fn training_zone(view: &Deliberation, content: &Content) -> Option<LocationId> {
    view.training_ground(|| {
        view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|location| !location.safe && location.kind != a2_content::LocationKind::Boss && !content.is_retired(location.id))
            .filter_map(|location| {
                if view.mind.unproductive_training.binary_search_by_key(&location.id,|ground|ground.location)
                    .is_ok_and(|index|view.mind.unproductive_training[index].day==view.time.day) {return None;}
                let share = training_share(view, content, location.id)?;
                if share == 0 || !dares(view, content, location.id) { return None; }
                route(view, content, location.id).map(|(_, minutes)| (std::cmp::Reverse(share), minutes, location.id))
            }).min().map(|(_, _, location)| location)
    })
}

/// The furthest a person's search for ground to train on got before every known place failed it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrainingBarrier { NoDangerBelieved, NothingPays, TooDangerous, NoRoute, WorkedOutToday, Open }

pub(crate) fn unreachable_training_zone(view: &Deliberation, content: &Content) -> Option<LocationId> {
    view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|location| !location.safe && location.kind != a2_content::LocationKind::Boss && !content.is_retired(location.id))
        .find(|location| training_share(view, content, location.id).is_some_and(|share| share > 0) && dares(view, content, location.id) && route(view, content, location.id).is_none()).map(|location| location.id)
}

pub(crate) fn training_barrier(view: &Deliberation, content: &Content) -> TrainingBarrier {
    let mut furthest = TrainingBarrier::NoDangerBelieved;
    for location in view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|location| !location.safe && location.kind != a2_content::LocationKind::Boss && !content.is_retired(location.id)) {
        let Some(share) = training_share(view, content, location.id) else { continue; };
        if share == 0 { furthest = furthest.max(TrainingBarrier::NothingPays); continue; }
        if !dares(view, content, location.id) { furthest = furthest.max(TrainingBarrier::TooDangerous); continue; }
        if route(view, content, location.id).is_none() { furthest = furthest.max(TrainingBarrier::NoRoute); continue; }
        if view.mind.unproductive_training.binary_search_by_key(&location.id, |ground| ground.location).is_ok_and(|index| view.mind.unproductive_training[index].day == view.time.day) { furthest = furthest.max(TrainingBarrier::WorkedOutToday); continue; }
        return TrainingBarrier::Open;
    }
    furthest
}

// A location's existence does not establish that a nearby stranger knows its
// danger. Advertised stock and remembered sources provide supplier evidence.
pub(super) fn information_supply(view: &Deliberation, content: &Content) -> Option<(PlayerId, FactRef)> {
    let kind = fact_kind(content, FactName::ZoneDanger)?;
    view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|location| !location.safe && !content.is_retired(location.id))
        .filter(|location| zone_danger(view, content, location.id).is_none())
        .flat_map(|location| {
            let fact = FactRef { kind, a: u32::from(location.id.0), b: 0 };
            view.here.players.iter().filter(|player| player.player != view.me.id).filter_map(move |player| {
                let supplier = player.player;
                let remembered = view.beliefs.of_subject(fact.kind, fact.a).any(|belief| belief.fact == fact && match &belief.source {
                    BeliefSource::Told { source } => *source == supplier,
                    BeliefSource::Guide { author, .. } => *author == supplier,
                    _ => false,
                });
                let advertised = view.inbox.iter().any(|message| message.from == supplier && matches!(&message.content,
                    MessageContent::Proposal(Proposal::Exchange { give, .. }) if give.goods.iter().any(|good| matches!(good, Good::Fact { fact: offered } if *offered == fact))));
                if !remembered && !advertised { return None; }
                route(view, content, location.id).map(|(_, minutes)| (minutes, supplier, fact.clone()))
            })
        }).min_by_key(|(minutes, supplier, fact)| (*minutes, fact.a, *supplier)).map(|(_, supplier, fact)| (supplier, fact))
}

pub(super) fn safe_town(view: &Deliberation, content: &Content, tavern: bool) -> Option<LocationId> {
    *view.cache().safe_town[usize::from(tavern)].get_or_init(|| {
        view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|l| !content.is_retired(l.id) && l.safe && (!tavern || !l.tavern_sessions.is_empty() && !turned_away(view, content, l.id)))
            .filter_map(|l| route(view, content, l.id).map(|(_, distance)| (i64::from(distance) - if tavern { standing_pull(view, content, l.id) } else { 0 }, l.id)))
            .min().map(|(_, id)| id)
    })
}

/// Whether a tavern would turn this person away: the house here says so, or they believe
/// a house elsewhere belongs to a guild their own guild is at feud with. A feuding guild's
/// member keeps to houses of no guild, or of a guild they are not at feud with.
pub(super) fn turned_away(view: &AgentView<'_>, content: &Content, location: LocationId) -> bool {
    if location == view.me.location && let Some(tavern) = view.here.life.tavern.as_ref() { return tavern.barred; }
    let Some(own) = view.me.group.as_deref() else { return false; };
    let feuds = |group: u32| own.guild.stances.iter().any(|relation| relation.group.0 == group && relation.stance == a2_protocol::GuildStance::Feud && relation.until > now(view));
    fact_kind(content, FactName::TavernGuild).is_some_and(|kind| view.beliefs.outlines_of_kind(kind).any(|held| held.fact.a == u32::from(location.0) && u32::try_from(held.value).is_ok_and(feuds)))
}

/// How many minutes further someone walks to a tavern for the standing they believe it
/// has, against a house nobody has told them of: what they saw in it or heard of it. A
/// house that stands worse than an unknown one is that much further away to them.
pub(super) fn standing_pull(view: &AgentView<'_>, content: &Content, location: LocationId) -> i64 {
    let physics = content.world_physics;
    let believed = fact_kind(content, FactName::TavernStanding).and_then(|kind| view.beliefs.outlines_of_kind(kind).find(|held| held.fact.a == u32::from(location.0)).map(|held| i64::from(held.value)));
    believed.map_or(0, |standing| mul_div(standing - i64::from(physics.tavern_standing_start), i64::from(physics.tavern_walk_per_standing), 100))
}

/// How many levels more dangerous than it is believed to be a place seems to someone
/// who fears its kind. A person knows their own fears, and nobody else's weigh here.
pub(super) fn feared_danger(view: &AgentView<'_>, content: &Content, location: LocationId) -> i32 {
    content.feared_danger(view.me.sheet.traits().chain(view.me.leisure.lifestyle.iter().map(|held|(held.kind,held.level))), content.locations[location.index()].kind)
}

pub(super) fn risk(view: &Deliberation, content: &Content, location: LocationId) -> i32 {
    if content.locations[location.index()].safe { return -1000; }
    view.risk_cached(content, location, || risk_with_companions(view, content, location, dungeon_companions(view)))
}

// Only members seen alongside the observer in the active group can help. A roster,
// suspended party, or a person the observer knows to be dead supplies no protection.
pub(super) fn dungeon_companions(view: &AgentView<'_>) -> usize {
    // Membership is asked first: it is cheap, and few of those here share the group.
    view.here.players.iter().filter(|seen| view.me.raid.as_ref().is_some_and(|raid| seen.raid == Some(raid.id) && raid.members.contains(&seen.player))
            || view.me.party.as_ref().is_some_and(|party| !party.suspended && seen.party == Some(party.id) && party.members.contains(&seen.player)))
        .filter(|seen| seen.player != view.me.id && !known_dead(view, seen.player) && willing_to_party_view(view, seen.player)).count()
}

/// Someone they knew is dead: how many levels worse a labyrinth now seems to them with nobody beside them.
fn lone_caution(view: &AgentView<'_>, content: &Content) -> i32 {
    if content.tuning.lone_caution_after_loss > 0 && view.relationships.iter().any(|known| known.dead) { i32::from(content.tuning.lone_caution_after_loss) } else { 0 }
}

// Hypothetical company is used only to decide whether to recruit. Every actual
// route and wilderness choice calls risk with the companions actually perceived.
fn risk_with_companions(view: &Deliberation, content: &Content, location: LocationId, companions: usize) -> i32 {
    if content.locations[location.index()].safe { return -1000; }
    let danger = zone_danger(view, content, location).unwrap_or_else(|| {
        let minutes = route(view, content, location).map_or(i32::MAX, |(_, minutes)| score_input(i64::from(minutes)));
        unknown_danger(view, content, location, uncertainty_by_travel(content).eval(minutes))
    });
    risk_at(view, content, location, companions, danger)
}

fn uncertainty_by_travel(content: &Content) -> &a2_base::fixed::Curve {
    &content.runtime.curve(CurveName::UncertaintyDangerByTravelMinutes).map(|id| &content.curves[id.index()]).expect("unknown route uncertainty curve exists").curve
}

/// A safe origin says nothing about an unknown wilderness destination. Longer
/// unobserved journeys add uncertainty to the lowest known wilderness danger.
fn unknown_danger(view: &Deliberation, content: &Content, location: LocationId, uncertainty: i32) -> i32 {
    view.danger_baseline(content, content.runtime.floor_of(location)).checked_add(uncertainty).expect("subjective danger overflow")
}

/// Whether somebody would go to a place for all its danger, which is `risk` not above nothing. A place they know no danger of can be too
/// much for them however near it lies, and then the way there need not be looked for.
pub(super) fn dares(view: &Deliberation, content: &Content, location: LocationId) -> bool {
    if content.locations[location.index()].safe { return true; }
    view.dared_cached(content, location, || {
        let too_much = |least| risk_at(view, content, location, dungeon_companions(view), unknown_danger(view, content, location, least)) > 0;
        if zone_danger(view, content, location).is_none() && too_much(uncertainty_by_travel(content).least()) { return false; }
        risk(view, content, location) <= 0
    })
}

/// How far beyond what they dare a danger seems to somebody in this company.
fn risk_at(view: &Deliberation, content: &Content, location: LocationId, companions: usize, estimate: i32) -> i32 {
    let tolerance = content.runtime.curve(CurveName::RiskLevelsByBoldness).map(|id| &content.curves[id.index()])
        .expect("risk tolerance curve exists").curve.eval(trait_value(view, content, TraitName::Boldness));
    // Fog hides what is coming: a field looks a little more dangerous to someone judging it from under one.
    let fog = if view.here.life.weather == a2_base::Weather::Fog && content.locations[location.index()].kind == a2_content::LocationKind::Field { i32::from(content.leisure.fog_danger) } else { 0 };
    let solitude = if content.locations[location.index()].kind == a2_content::LocationKind::Labyrinth {
        content.curves[content.runtime.curve(CurveName::DungeonCautionByCompanions).expect("dungeon company caution curve exists").index()]
            .curve.eval(i32::try_from(companions).expect("bounded perceived companions"))
        + if companions == 0 { lone_caution(view, content) } else { 0 }
    } else { 0 };
    let company = i32::from(u16::try_from(companions + 1).expect("bounded perceived companions")
        .saturating_sub(content.tuning.encounter_group_danger_after).min(content.tuning.encounter_group_danger_cap));
    (estimate + feared_danger(view, content, location) + solitude - company - i32::from(view.me.level) - tolerance).checked_mul(1000).expect("risk score overflow") + fog
}

fn recruitable_companions(view: &AgentView<'_>, content: &Content) -> usize {
    let remaining = view.me.party.as_ref().map_or(5, |party| 6usize.saturating_sub(party.members.len()));
    view.here.players.iter().filter(|seen| !known_dead(view, seen.player) && party_invite_available(view, seen.player)
        && can_propose(view, content, seen.player, &Proposal::PartyInvite)).count().min(remaining)
}

// Recruitment uses the same held danger or subjective route uncertainty as entry.
// A known route to unexplored dungeon ground can therefore warrant seeking company
// without pretending that the observer knows the creatures waiting there.
pub(super) fn recruitment_frontier(view: &Deliberation, content: &Content) -> Option<LocationId> {
    let candidates = recruitable_companions(view, content);
    if candidates == 0 { return None; }
    supported_dungeon_frontier(view, content, dungeon_companions(view) + candidates)
}

fn supported_dungeon_frontier(view: &Deliberation, content: &Content, companions: usize) -> Option<LocationId> {
    view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|place| !place.safe && place.kind == a2_content::LocationKind::Labyrinth && !content.is_retired(place.id))
        .filter(|place| information_gain(view, content, place.id) > 0)
        .filter(|place| !dares(view, content, place.id) && risk_with_companions(view, content, place.id, companions) <= 0)
        .filter_map(|place| route(view, content, place.id).map(|(_, distance)| (distance, place.id))).min().map(|(_, place)| place)
}

// A local inviter can help the recipient's own blocked exploration, without making
// any claim about where that inviter intends to go. The benefit cannot exceed the
// existing social value scale or the recipient's own goal priority.
pub(super) fn dungeon_invitation_value(view: &Deliberation, content: &Content, inviter: PlayerId) -> i32 {
    if view.me.party.is_some() || view.me.raid.is_some() || known_dead(view, inviter) || !willing_to_party_view(view, inviter)
        || !view.here.players.iter().any(|seen| seen.player == inviter) { return 0; }
    let Some(frontier) = supported_dungeon_frontier(view, content, 5) else { return 0; };
    if risk_with_companions(view, content, frontier, 1) >= risk(view, content, frontier) { return 0; }
    dungeon_goal_priority(view, content).clamp(0, 1000)
}

pub(super) fn dungeon_goal_priority(view: &AgentView<'_>, content: &Content) -> i32 {
    view.mind.goals.iter().filter(|goal| !content.is_retired(goal.kind) && matches!(content.runtime.goal_name(goal.kind), Some(GoalName::Discover | GoalName::ClearBoss)))
        .map(|goal| goal.priority).max().unwrap_or(0)
}

/// New waypoints come before revisiting explored zones, even when a waypoint is a town.
/// Town travel reveals onward public routes without requiring a wilderness action.
/// Examined ground with known danger cannot hide a frontier that still needs training.
pub(super) fn frontier(view: &Deliberation, content: &Content) -> Option<LocationId> {
    let (place, ascents) = view.cache().frontier.get_or_init(|| {
        let mut ascents = Vec::new();
        (frontier_seen(view, content, |_| true, |result| ascents.push(result)), ascents)
    });
    // Each look at the person counts the floors above once, whoever did the looking.
    if !view.ascent_counted.replace(true) { for result in ascents { view.note(crate::instrumentation::Stage::AscentCandidate, None, *result); } }
    *place
}

/// The frontier on the floor of the boss the person means to see fall: where the way to its room is still to be found,
/// in its labyrinth before its other ground.
pub(super) fn boss_frontier(view: &Deliberation, content: &Content) -> Option<LocationId> {
    let floor = content.runtime.floor_of(standing_boss(view, content)?.location);
    let on_floor = |place: LocationId| content.runtime.floor_of(place) == floor;
    frontier_among(view, content, |place| on_floor(place) && content.locations[place.index()].kind == a2_content::LocationKind::Labyrinth)
        .or_else(|| frontier_among(view, content, on_floor))
}

pub(super) fn frontier_among(view: &Deliberation, content: &Content, within: impl Fn(LocationId) -> bool) -> Option<LocationId> {
    frontier_seen(view, content, within, |result| view.note(crate::instrumentation::Stage::AscentCandidate, None, result))
}

/// The frontier among some places, telling `ascended` of each place above this floor whether it would do.
fn frontier_seen(view: &Deliberation, content: &Content, within: impl Fn(LocationId) -> bool, mut ascended: impl FnMut(Result<(), crate::instrumentation::Reason>)) -> Option<LocationId> {
        let visited = |id| view.map.been(id);
        let explored = |id| view.me.explored_locations.contains(&id);
        view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|l| !content.is_retired(l.id) && l.kind != a2_content::LocationKind::Boss && within(l.id))
            .filter_map(|l| {
                use crate::instrumentation::Reason as R;
                let ascent=content.runtime.floor_of(l.id)>content.runtime.floor_of(view.me.location);
                let mut denied=|reason|{if ascent {ascended(Err(reason));}None};
                if information_gain(view,content,l.id)==0 {return denied(R::NoNeed);}
                if !dares(view, content, l.id) {return denied(R::Risk);}
                if l.id==view.me.location&&view.last_outcome.as_ref().is_some_and(|outcome|matches!(outcome.action,Action::Explore)) {return denied(R::NoNeed);}
                let Some((_,distance))=route(view,content,l.id) else {return denied(R::UnknownRoute);};
                if ascent {ascended(Ok(()));}
                Some((explored(l.id),distance,visited(l.id),zone_danger(view,content,l.id).is_some(),l.id))
            })
            .min().map(|(_, _, _, _, id)| id)
}

pub(super) fn skill_id(content: &Content, name: SkillName) -> Option<SkillId> { content.runtime.skill(name) }

/// Preserve trained slots where possible; equal proficiency ends at ascending slot.
pub(super) fn skill_slot(view: &AgentView<'_>, skill: SkillId) -> Option<u8> {
    if view.me.skills.iter().any(|s| s.skill == skill) { return None; }
    for slot in 0..2 { if !view.me.skills.iter().any(|s| s.slot == slot) { return Some(slot); } }
    view.me.skills.iter().min_by_key(|s| (s.proficiency, s.slot)).map(|s| s.slot)
}

/// The smith the person would go to: of the people they know to be smiths and do not know to be dead, the one they trust and respect most,
/// with what they hold each to be from their own incidents of them weighed in.
pub(super) fn best_smith(view: &AgentView<'_>, content: &Content) -> Option<PlayerId> {
    let smith = content.runtime.career(CareerName::Smith)?;
    view.relationships.iter().filter(|known| known.occupation == Some(smith) && !known.dead && known.player != view.me.id)
        .map(|known| (known.player, i32::from(known.trust) + i32::from(known.respect) + name_standing(view,content,known.player) + approach(view,content,known.player) + expectation(view,content,known.player,ProposalClass::Commercial)))
        .min_by_key(|(id, score)| (-*score, *id)).map(|(id, _)| id)
}

pub(super) fn npc_smith_location(view: &Deliberation, content: &Content) -> Option<LocationId> {
    content.vendors.iter().filter(|vendor| vendor.smith && !content.is_retired(vendor.id) && knows_location(view, content, vendor.location))
        .filter_map(|vendor| route(view, content, vendor.location).map(|(_, distance)| (distance, vendor.location, vendor.id)))
        .min().map(|(_, location, _)| location)
}

pub(super) fn material_seller(view: &AgentView<'_>, content: &Content) -> Option<PlayerId> {
    let hunter = content.runtime.career(CareerName::Hunter);
    view.here.players.iter().filter(|player| player.player != view.me.id)
        .min_by_key(|player| {
            let hunter = hunter.is_some() && occupation_of(view, player.player) == hunter;
            let trust = view.relationships.with(player.player).map_or(0, |edge| edge.trust);
            (!hunter, std::cmp::Reverse(i32::from(trust)+name_standing(view,content,player.player)+approach(view,content,player.player)+expectation(view,content,player.player,ProposalClass::Commercial)), std::cmp::Reverse(player.level), player.player)
        }).map(|player| player.player)
}

pub(super) fn material_price(view: &AgentView<'_>, content: &Content, kind: ItemKindId) -> u32 {
    belief(view, content, FactName::MarketPrice, u32::from(kind.0), 0).and_then(|quote| u32::try_from(quote.value).ok())
        .unwrap_or(u32::from(content.items[kind.index()].buy_price))
}

/// How far the person is from holding what tempering their weapon once more asks for.
pub(super) fn upgrade_deficit(view: &AgentView<'_>, content: &Content) -> u32 {
    next_tempering(view, content).map_or(0, |recipe| shortfall(view, content, recipe).total())
}

pub(super) fn missing_upgrade_material(view: &AgentView<'_>, content: &Content) -> Option<ItemKindId> {
    missing_material(view, content, next_tempering(view, content)?)
}

// A familiar hunting zone does not establish a source for a different material.
// Gathering requires a positive, confident yield belief and a feasible route. Bulk is
// wanted by its stock, so a zone that yields anything of that stock is a source of it.
pub(super) fn material_zone(view: &Deliberation, content: &Content, kind: ItemKindId) -> Option<LocationId> {
    let stock = content.material(kind).map(|def| def.stock);
    let yields = |raw: u32| raw == u32::from(kind.0) || stock.is_some() && u16::try_from(raw).ok().and_then(|other| content.material(ItemKindId(other))).map(|def| def.stock) == stock;
    // A key is had where the person has learned it comes from.
    if content.key(kind).is_some() && let Some(known) = belief(view, content, FactName::KeySource, u32::from(kind.0), 0).and_then(|held| u16::try_from(held.value).ok()).map(LocationId)
        .filter(|location| location.index() < content.locations.len() && dares(view, content, *location) && route(view, content, *location).is_some()) { return Some(known); }
    fact_kind(content, FactName::ZoneMaterial).and_then(|fact| view.beliefs.outlines_of_kind(fact)
        .filter(|belief| yields(belief.fact.b) && belief.value > 0 && belief.confidence.get() >= content.tuning.assumption_confidence)
        .filter_map(|belief| {
            let location = LocationId(u16::try_from(belief.fact.a).ok()?);
            if location.index() >= content.locations.len() || !dares(view, content, location) { return None; }
            route(view, content, location).map(|(_, minutes)| (std::cmp::Reverse(belief.value), minutes, location))
        }).min().map(|(_, _, location)| location))
}

/// What a town is believed to charge for a unit of a stock: the price last carried away
/// from it, or else what it ordinarily charges.
fn town_price(view: &AgentView<'_>, content: &Content, town: LocationId, stock: a2_base::Stock) -> u32 {
    fact_kind(content, FactName::StockPrice).and_then(|kind| view.beliefs.outline_of(&FactRef {kind,a:u32::from(town.0),b:stock.index() as u32}))
        .and_then(|held| u32::try_from(held.value).ok())
        .unwrap_or_else(|| content.stock_market(town).map_or(0, |market| u32::from(market.prices[stock.index()])))
}

/// Where a dealer would carry the load they hold: the town they know the way to and
/// would walk to that pays most for it over the town they stand in, when that is more
/// by at least the part of a shop's price a dealer gives away to whoever burns the
/// stuff. Bulk between people goes by the price of the town they stand in, so a load
/// bought where it is cheap is worth the road to where it is dear.
pub(super) fn dearest_stock_town(view: &Deliberation, content: &Content) -> Option<LocationId> {
    if !deals_in_bulk(view, content) || content.stock_market(view.me.location).is_none() { return None; }
    let load = stock_to_part_with(view, content);
    let worth = |town: LocationId| a2_base::Stock::ALL.iter().map(|stock| u64::from(load[stock.index()]) * u64::from(town_price(view, content, town, *stock))).sum::<u64>();
    let here = worth(view.me.location);
    if here == 0 { return None; }
    let least = here + mul_div(i64::try_from(here).ok()?, 1000 - i64::from(content.crafting.maker_discount.min(1000)), 1000).max(1) as u64;
    content.stock_markets.iter().map(|market| market.location).filter(|town| *town != view.me.location && knows_location(view, content, *town) && dares(view, content, *town))
        .filter_map(|town| { let there = worth(town); (there >= least).then_some(())?; route(view, content, town).map(|(_, minutes)| (std::cmp::Reverse(there), minutes, town)) })
        .min().map(|(_, _, town)| town)
}

/// Where a maker would go for what their craft wants next: the source of the first
/// thing wanted that has one they would go to.
pub(super) fn craft_material_zone(view: &Deliberation, content: &Content) -> Option<LocationId> {
    view.craft_material_zone(|| wanted_materials(view, content).into_iter().find_map(|kind| material_zone(view, content, kind)))
}

pub(super) fn information_gain(view: &Deliberation, content: &Content, location: LocationId) -> i32 {
    let safe = content.locations[location.index()].safe;
    let examined = if safe { view.map.been(location) }
        else { view.me.explored_locations.contains(&location) };
    if !examined || !safe && zone_danger(view, content, location).is_none() || no_way_on(view, content, location) { 1000 } else { 0 }
}

/// Whether someone knows no way further from a storey of a labyrinth. Everyone knows that a labyrinth climbs to its lord, so a storey they have walked with
/// one way in and none on has a way they have not found. Counted over the ways they know; what they have not found is never counted.
fn no_way_on(view: &Deliberation, content: &Content, location: LocationId) -> bool {
    use a2_content::LocationKind::{Boss, Labyrinth};
    if content.locations[location.index()].kind != Labyrinth { return false; }
    let (mut storeys, mut outside) = (0, 0);
    let mut count = |edge: &a2_content::EdgeDef| {
        let next = if edge.from == location { edge.to } else if edge.to == location { edge.from } else { return; };
        if content.is_retired(edge.id) || content.is_retired(next) || route(view, content, next).is_none() { return; }
        if matches!(content.locations[next.index()].kind, Labyrinth | Boss) { storeys += 1; } else { outside += 1; }
    };
    match content.runtime.edges_at(location, content.edges.len()) {
        Some(ids) => for id in ids { count(&content.edges[id.index()]); },
        None => for edge in &content.edges { count(edge); },
    }
    storeys + outside.min(1) < 2
}

pub(super) fn friend(view: &AgentView<'_>) -> Option<PlayerId> {
    view.relationships.iter().filter(|r| r.friend && r.affinity > 0 && !r.dead)
        .min_by_key(|r| (-r.affinity, r.player)).map(|r| r.player)
}

pub(super) fn known_page_vendor(view: &Deliberation, content: &Content) -> Option<LocationId> {
    let page = content.items.iter().find(|item| item.kind == ItemKind::Page && !content.is_retired(item.id))?.id;
    if view.here.vendors.iter().any(|vendor| vendor.stock.iter().any(|quote| quote.kind == page && quote.buy_price <= uncommitted_col(view))) { return Some(view.me.location); }
    let kind = fact_kind(content, FactName::VendorPrice)?;
    view.beliefs.outlines_of_kind(kind).filter(|belief| belief.fact.b == u32::from(page.0) && belief.confidence.get() >= content.tuning.assumption_confidence)
        .filter_map(|belief| {
            let price = u32::try_from(belief.value).ok()?;
            let location = LocationId(u16::try_from(belief.fact.a).ok()?);
            if price > uncommitted_col(view) || location.index() >= content.locations.len() { return None; }
            route(view, content, location).map(|(_, distance)| (distance, price, location))
        }).min().map(|(_, _, location)| location)
}

pub(super) fn owned_armor_defense(view: &AgentView<'_>, content: &Content, slot:a2_base::ArmorSlot) -> u16 {
    view.me.inventory.iter().filter(|entry| entry.item.is_some() && !content.is_retired(entry.kind)
        && content.items[entry.kind.index()].armor_slot == Some(slot) && equipment_works(content,entry.kind,entry.durability))
        .map(|entry| content.items[entry.kind.index()].defense)
        .chain(view.me.armor.get(slot).filter(|armor|equipment_works(content,armor.kind,armor.durability)).map(|armor| content.items[armor.kind.index()].defense)).max().unwrap_or(0)
}

// Known prices and routes identify a supplier; the actor's own equipment sets
// the improvement. An unequipped owned coat already meets that preparation need.
pub(super) fn armor_supply(view: &Deliberation, content: &Content) -> Option<(LocationId, ItemKindId, u16)> {
    let means=life::means(view,content);
    let candidate = |location: LocationId, kind: ItemKindId, price: u32| {
        let item = content.items.get(kind.index())?;
        let slot=item.armor_slot?;
        let owned=owned_armor_defense(view,content,slot);
        let affordable=if working_armor_owned(view,content,slot) {means.spare()} else {means.free};
        if location.index() >= content.locations.len() || content.is_retired(location) || content.is_retired(kind) || item.kind != ItemKind::Armor || item.defense <= owned || price > affordable { return None; }
        if !life::purchase_fits(view,content,kind,1) {return None;}
        route(view, content, location).map(|(_, minutes)| (location, kind, item.defense - owned, price, minutes))
    };
    let mut supplies: Vec<_> = view.here.vendors.iter().flat_map(|vendor| &vendor.stock)
        .filter_map(|quote| candidate(view.me.location, quote.kind, quote.buy_price)).collect();
    if let Some(prices) = fact_kind(content, FactName::VendorPrice) {
        supplies.extend(view.beliefs.outlines_of_kind(prices).filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence)
            .filter_map(|belief| {
                let location = LocationId(u16::try_from(belief.fact.a).ok()?);
                if location == view.me.location { return None; }
                candidate(location, ItemKindId(u16::try_from(belief.fact.b).ok()?), u32::try_from(belief.value).ok()?)
            }));
    }
    supplies.into_iter().min_by_key(|(location, kind, gain, price, minutes)| (std::cmp::Reverse(*gain), *minutes, *price, *location, *kind))
        .map(|(location, kind, gain, _, _)| (location, kind, gain))
}

/// Where a weapon of the person's own type that is stronger than the one in their hand
/// is sold for what they can pay, which it is, and how much stronger. Known prices and
/// routes identify a supplier, as they do for armor.
pub(super) fn weapon_supply(view: &Deliberation, content: &Content) -> Option<(LocationId, ItemKindId, u16)> {
    let own = own_weapon_type(view, content);
    let held = view.me.weapon.as_ref().map_or(0, |weapon| weapon_attack(content, weapon.kind, weapon.plus, weapon.durability));
    // A piece already owned that is as good is taken up before another is bought.
    let held = view.me.inventory.iter().filter(|entry| entry.item.is_some() && content.items[entry.kind.index()].kind == ItemKind::Weapon && content.items[entry.kind.index()].weapon_type == own)
        .map(|entry| weapon_attack(content, entry.kind, entry.plus, entry.durability)).max().unwrap_or(0).max(held);
    let means=life::means(view,content);
    let affordable = if working_equipment_owned(view,content,ItemKind::Weapon) {means.spare()} else {means.free};
    let candidate = |location: LocationId, kind: ItemKindId, price: u32| {
        let item = content.items.get(kind.index())?;
        if location.index() >= content.locations.len() || content.is_retired(location) || content.is_retired(kind) || item.kind != ItemKind::Weapon || item.weapon_type != own || u32::from(item.attack) <= held || price > affordable { return None; }
        if !life::purchase_fits(view,content,kind,1) {return None;}
        route(view, content, location).map(|(_, minutes)| (location, kind, u16::try_from(u32::from(item.attack) - held).expect("an attack fits"), price, minutes))
    };
    let mut supplies: Vec<_> = view.here.vendors.iter().flat_map(|vendor| &vendor.stock)
        .filter_map(|quote| candidate(view.me.location, quote.kind, quote.buy_price)).collect();
    if let Some(prices) = fact_kind(content, FactName::VendorPrice) {
        supplies.extend(view.beliefs.outlines_of_kind(prices).filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence)
            .filter_map(|belief| {
                let location = LocationId(u16::try_from(belief.fact.a).ok()?);
                if location == view.me.location { return None; }
                candidate(location, ItemKindId(u16::try_from(belief.fact.b).ok()?), u32::try_from(belief.value).ok()?)
            }));
    }
    supplies.into_iter().min_by_key(|(location, kind, gain, price, minutes)| (std::cmp::Reverse(*gain), *minutes, *price, *location, *kind))
        .map(|(location, kind, gain, _, _)| (location, kind, gain))
}

// Recruitment and continued company use the actor's own relationship;
// later positive interactions can restore willingness after a refusal.
pub fn willing_to_party_view(view: &AgentView<'_>, target: PlayerId) -> bool {
    view.relationships.with(target)
        .is_none_or(|edge|i32::from(edge.trust)+i32::from(edge.affinity)>=0)
}

// A matching receipt still belongs to the prior invitation, even if its recruit
// has since left. Until that receipt's window ends, a new invitation would bind
// the old result instead of waiting for a fresh acceptance.
pub(super) fn party_invite_available(view: &AgentView<'_>, target: PlayerId) -> bool {
    target != view.me.id && view.me.raid.is_none()
        && view.me.party.as_ref().is_none_or(|party| !party.suspended && party.members.len() < 6 && !party.members.contains(&target))
        && view.here.players.iter().any(|player| player.player == target && player.party.is_none() && player.raid.is_none())
        && applied_proposal(view, target, &Proposal::PartyInvite).is_none()
        && !view.commitments.iter().any(|commitment| matches!(commitment.proposal, Proposal::PartyInvite)
            && matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
            && (commitment.proposer == target || commitment.recipient == target))
}

pub(super) fn raid_attendance<'a>(view: &'a AgentView<'_>, boss: BossId) -> Option<&'a CommitmentStatus> {
    view.commitments.iter().filter(|commitment| commitment.proposal == (Proposal::RaidSignup { boss })
        && matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
        && commitment.window.as_ref().is_some_and(|window| now(view) < window.end)
        && commitment.obligations.iter().any(|obligation| obligation.player == view.me.id
            && obligation.duty == ObligationDuty::Attend && obligation.state == ObligationState::Pending))
        .min_by_key(|commitment| commitment.id)
}

/// How far up the front the observer holds the way to be clear: the furthest boss they hold
/// to have fallen. Each bars the way to the next, so every one before it has fallen too.
fn clear_to(view: &AgentView<'_>, content: &Content) -> Option<(u8, bool, BossId)> {
    view.beliefs.outlines_of_kind(fact_kind(content, FactName::BossFallen)?)
        .filter(|held| held.value != 0 && held.confidence.get() >= content.tuning.assumption_confidence)
        .filter_map(|held| content.bosses.get(usize::try_from(held.fact.a).ok()?).map(|boss| content.runtime.front_rank(boss))).max()
}

/// Whether the observer holds that a boss has fallen. Nobody holds that one stands: where
/// nothing has been heard of its fall or of any beyond it, the belief is that it does.
pub(crate) fn believes_fallen(view: &AgentView<'_>, content: &Content, boss: BossId) -> bool {
    clear_to(view, content).is_some_and(|clear| content.runtime.front_rank(&content.bosses[boss.index()]) <= clear)
}

/// The boss a person's climb stands before: the first, in the order a front meets them,
/// that they do not hold to have fallen.
pub fn standing_boss<'c>(view: &AgentView<'_>, content: &'c Content) -> Option<&'c a2_content::BossDef> {
    let clear = clear_to(view, content);
    content.runtime.boss_order().iter().map(|id| &content.bosses[id.index()]).find(|boss| Some(content.runtime.front_rank(boss)) > clear)
}

/// The least level a person holds `boss` asks of a raid: its own ask, or one more than the
/// highest level they hold it to have turned back.
pub(crate) fn level_asked_of(view: &AgentView<'_>, content: &Content, boss: &a2_content::BossDef) -> u16 {
    let turned_back = belief(view, content, FactName::BossTurnedBack, u32::from(boss.id.0), 0)
        .filter(|held| held.confidence.get() >= content.tuning.assumption_confidence)
        .map_or(0, |held| u16::try_from(held.value).expect("a level fits").saturating_add(1));
    boss.raid_min_level.max(turned_back)
}

/// The least level the boss a person stands before asks of a raid; nothing, of someone who holds that every boss has fallen.
pub(crate) fn raid_level_asked(view: &AgentView<'_>, content: &Content) -> u16 { standing_boss(view, content).map_or(0, |boss| level_asked_of(view, content, boss)) }

/// The boss a person would go for: the one they stand before, once they know where its room is.
pub(crate) fn raid_target(view: &Deliberation, content: &Content) -> Option<BossId> {
    standing_boss(view, content).filter(|boss| knows_location(view, content, boss.location)).map(|boss| boss.id)
}

/// Where a raid against `boss` would gather: the nearest safe place the caller knows on that boss's floor.
pub(super) fn muster_town(view: &Deliberation, content: &Content, boss: BossId) -> Option<LocationId> {
    let floor = content.runtime.floor_of(content.bosses[boss.index()].location);
    if let Some(floor_def) = content.floors.iter().find(|f| f.number == floor) {
        floor_def.locations.iter().map(|&id| &content.locations[id.index()])
            .filter(|place| place.safe && !content.is_retired(place.id) && knows_location(view, content, place.id))
            .filter_map(|place| route(view, content, place.id).map(|(_, minutes)| (minutes, place.id))).min().map(|(_, place)| place)
    } else {
        content.locations.iter().filter(|place| place.safe && !content.is_retired(place.id) && content.runtime.floor_of(place.id) == floor && knows_location(view, content, place.id))
            .filter_map(|place| route(view, content, place.id).map(|(_, minutes)| (minutes, place.id))).min().map(|(_, place)| place)
    }
}

/// The raid a person could still sign up to, of those called against a boss they do not hold fallen: which boss, whose call, and where it gathers.
pub(super) fn joinable_raid(view: &Deliberation, content: &Content) -> Option<(BossId, PlayerId, LocationId)> {
    let clear = clear_to(view, content);
    content.runtime.boss_order().iter().copied().filter(|boss| Some(content.runtime.front_rank(&content.bosses[boss.index()])) > clear)
        .find_map(|boss| joinable_raid_meeting(view, content, boss).map(|(organizer, at)| (boss, organizer, at)))
}

// A known meeting can be selected before contacting its caller: a subjective
// route must reach it before the advertised start. Signup checks contact later.
pub(super) fn joinable_raid_meeting(view: &Deliberation, content: &Content, boss: BossId) -> Option<(PlayerId, LocationId)> {
    use crate::instrumentation::{Stage,Reason as R};
    let no=|reason|view.note(Stage::BossSignupCandidate,Some(boss),Err(reason));
    if view.me.raid.is_some()||raid_attendance(view,boss).is_some() {return {no(R::AlreadyGrouped);None};}
    let Some(kind)=fact_kind(content,FactName::RaidMeeting) else {return {no(R::UnknownMeeting);None};};
    // Most people have heard of no call at all, which is told once for all the lords that stand.
    if !*view.cache().hears_of_raids.get_or_init(||view.beliefs.outlines_of_kind(kind).next().is_some()) {return {no(R::UnknownMeeting);None};}
    let mut heard=false;
    let found=view.beliefs.of_subject(kind,u32::from(boss.0)).filter_map(|meeting| {
            heard=true;
            if meeting.confidence.get()<content.tuning.assumption_confidence {return {no(R::UnknownMeeting);None};}
            let to=PlayerId(meeting.fact.b);
            if to==view.me.id {return {no(R::Duplicate);None};}
            if view.relationships.with(to).map_or(0,|edge|i32::from(edge.trust))+name_standing(view,content,to)<0 {return {no(R::Distrusted);None};}
            if known_dead(view,to) {return {no(R::Dead);None};}
            if !can_propose(view,content,to,&Proposal::RaidSignup {boss}) {return {no(R::BusyPromise);None};}
            let Some(place)=belief(view,content,FactName::RaidMeetingLocation,u32::from(boss.0),to.0).filter(|held|held.confidence.get()>=content.tuning.assumption_confidence) else {return {no(R::UnknownMeeting);None};};
            let (Ok(start),Ok(raw))=(u32::try_from(meeting.value),u16::try_from(place.value)) else {return {no(R::UnknownMeeting);None};};let at=LocationId(raw);
            if at.index()>=content.locations.len()||content.is_retired(at) {return {no(R::UnknownMeeting);None};}
            let Some((_,minutes))=route(view,content,at) else {return {no(R::UnknownRoute);None};};
            if now(view).0>=start||minutes>start-now(view).0 {return {no(R::Late);None};}
            view.note(Stage::BossSignupCandidate,Some(boss),Ok(()));Some((start,at,to))
        }).min().map(|(_,at,to)|(to,at));
    if !heard {no(R::UnknownMeeting);}
    found
}

pub(super) fn raid_announcement(view: &Deliberation, content: &Content, boss: BossId) -> Act {
    let start = now(view).plus_minutes(u32::from(content.tuning.raid_notice_minutes));
    let end = start.plus_minutes(u32::from(content.tuning.max_episode_minutes));
    Act::AnnounceRaid { boss, at: view.me.location, window: Window { start, end } }
}

pub fn can_announce_raid(view: &Deliberation, content: &Content, boss: BossId) -> bool {
    use crate::instrumentation::{Reason as R,Stage};
    let room=content.bosses[boss.index()].location;
    let reason=if view.me.nerve.level>=4 {Some(R::NotAllowedHere)} else if commitment_slots_used(view)>=8 {Some(R::BusyPromise)}
        else if view.me.raid.is_some() {Some(R::AlreadyGrouped)}
        else if u16::from(view.me.level)<level_asked_of(view,content,&content.bosses[boss.index()]) {Some(R::UnderLevel)}
        else if believes_fallen(view,content,boss) {Some(R::BossFallen)}
        else if !knows_location(view,content,room) {Some(R::UnknownRoom)}
        else if route(view,content,room).is_none() {Some(R::UnknownRoute)}
        else if muster_town(view,content,boss).is_none_or(|at|view.me.location!=at) {Some(R::NotAllowedHere)}
        else if raid_attendance(view,boss).is_some() {Some(R::BusyPromise)}
        else if joinable_raid_meeting(view,content,boss).is_some() {Some(R::Duplicate)}else{None};
    view.binding_refusal.set(reason);
    view.note(Stage::BossCallCandidate,Some(boss),reason.map_or(Ok(()),Err));reason.is_none()
}

pub(super) fn location_selector(view: &Deliberation, content: &Content, name: Selector) -> Option<LocationId> {
    match name {
        Selector::KnownArmorVendorLocation => armor_supply(view, content).map(|(location, _, _)| location),
        Selector::FishingWater => life::water::working_water(view, content).map(|water| water.location),
        Selector::StalkingGround => life::game::working_ground(view, content),
        Selector::NamedFishWater => life::water::fishing_water(view, content, true).map(|water| water.location),
        Selector::UnsearchedPlace => life::water::unsearched_place(view, content),
        Selector::CatchBuyerLocation => life::water::catch_buyer_location(view, content),
        Selector::KnownWeaponVendorLocation => weapon_supply(view, content).map(|(location, _, _)| location),
        Selector::WorkStation => station_town(view, content, choose_recipe_in(view, content, false)?.station),
        Selector::CraftMaterialZone => craft_material_zone(view, content),
        Selector::CraftSupplyLocation => supply_run(view, content).map(|(location, _, _)| location),
        Selector::DearestStockTown => dearest_stock_town(view, content),
        Selector::TemperingStation => station_town(view, content, next_tempering(view, content)?.station),
        Selector::BestHuntingZone => hunting_zone(view, content, false),
        Selector::BestTrainingZone => training_zone(view, content),
        Selector::SafestHuntingZone => hunting_zone(view, content, true),
        Selector::NearestSafeTown => safe_town(view, content, false),
        Selector::KnownNpcSmithLocation => npc_smith_location(view, content),
        Selector::KnownPageVendorLocation => known_page_vendor(view, content),
        Selector::Tavern => safe_town(view, content, true),
        Selector::FrontierTarget => frontier(view, content),
        Selector::BossFrontier => boss_frontier(view, content),
        Selector::UpgradeMaterialZone => material_zone(view, content, missing_upgrade_material(view, content)?),
        Selector::QuestMaterialZone => {
            let quest = view.me.quests.iter().filter(|quest| quest.accepted && !quest.completed && !quest_ready(view, content, quest)).min_by_key(|quest| quest.quest)?;
            material_zone(view, content, quest.needs.kind)
        }
        Selector::BestKnownSmithLocation => {
            last_seen(view, best_smith(view, content)?)
        }
        Selector::QuestFor => {
            let active = view.me.quests.iter().filter(|quest| quest.accepted && !quest.completed && wants_reward(view, content, quest.reward))
                .filter_map(|quest| route(view, content, quest.location).map(|(_, minutes)| (minutes, quest.quest, quest.location))).min();
            if let Some((_, _, location)) = active { return Some(location); }
            let mut best: Option<(u32, LocationId, QuestId)> = None;
            let mut consider = |q: &a2_content::QuestDef| {
                if content.is_retired(q.id) || !wants_reward(view, content, q.reward) || !knows_location(view, content, q.location) { return; }
                if let Some((_, distance)) = route(view, content, q.location) {
                    let cand = (distance, q.location, q.id);
                    if best.is_none_or(|b| cand < b) { best = Some(cand); }
                }
            };
            for known in &view.here.quest_givers {
                if let Some(q) = content.quests.get(known.quest.index()) { consider(q); }
            }
            if let Some(kind) = fact_kind(content, FactName::QuestAvailable) {
                for b in view.beliefs.outlines_of_kind(kind) {
                    if b.value == 0 { continue; }
                    if let Ok(qid) = u16::try_from(b.fact.b) && let Some(q) = content.quests.get(usize::from(qid)) && u32::from(q.location.0) == b.fact.a {
                        consider(q);
                    }
                }
            }
            best.map(|(_, location, _)| location)
        },
        Selector::FriendToAccompany => {
            let id = friend(view)?;
            if view.here.players.iter().any(|p| p.player == id) { return Some(view.me.location); }
            last_seen(view, id)
        }
        Selector::BossRoom => raid_target(view, content).map(|boss| content.bosses[boss.index()].location),
        Selector::OwnRaidBossRoom => {
            let boss = &content.bosses[view.me.raid.as_ref()?.boss.index()];
            knows_location(view, content, boss.location).then_some(boss.location)
        },
        Selector::RaidMeeting => {
            joinable_raid(view,content).map(|(_,_,at)|at)
        }
        unknown => panic!("unregistered location selector {unknown:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{runtime_step,review,decide,decide_with_evidence,belief_uses,trace,travel_minutes,subjective,pack,view,zone_belief,route_asked_alone,raid_planning_fixture};
    use a2_content::*;

    // The fare-aware scan independently pins arrival order, dominance and exact
    // navigation ancestry; the single-label route fixture cannot price onward fares.
    fn scan_routes(view:&AgentView<'_>,content:&Content,known:&[KnownWay],proof_target:Option<LocationId>)->(Vec<Option<(u32,LocationId)>>,Option<Vec<KnownWay>>) {
        let start=view.me.location;
        let mut reached = vec![None::<(u32, LocationId)>; content.locations.len()];
        if start.index() >= reached.len() { return (reached,None); }
        // A faster route can consume more fares than a slower one. Keep the best
        // answer for each amount spent so an affordable onward route is not lost.
        let mut costs=std::collections::BTreeMap::from([((start,0u32),(0u32,start,false))]);
        let mut ancestry=proof_target.map(|_|std::collections::BTreeMap::<(LocationId,u32),((LocationId,u32),usize)>::new());
        loop {
            let Some((&(current,spent),&(cost,first,_)))=costs.iter().filter(|(_,(_,_,visited))|!*visited).min_by_key(|((location,spent),(cost,_,_))|(*cost,*spent,*location)) else {return (reached,None);};
            // The answer for a place is fixed when the search arrives there; a later equal
            // way through a place already left never replaces it.
            if reached[current.index()].is_none() {reached[current.index()] = Some((cost, first));}
            if proof_target==Some(current) {
                let ancestry=ancestry.as_ref().expect("proof search records ancestry");let mut cursor=(current,spent);let mut proof=Vec::new();
                while cursor!=(start,0) {let &(previous,way)=ancestry.get(&cursor).expect("a reached proof state has a predecessor");proof.push(known[way]);cursor=previous;assert!(proof.len()<=ancestry.len(),"route ancestry contains a cycle");}
                proof.reverse();return (reached,Some(proof));
            }
            costs.get_mut(&(current,spent)).expect("reachable node").2=true;
            for (way,&(a, b, minutes, fee)) in known.iter().enumerate() {
                let next = if a == current { b } else if b == current { a } else { continue };
                if next.index() >= reached.len() { continue; }
                let Some(next_spent)=spent.checked_add(fee) else {continue;};
                if next_spent>view.me.col {continue;}
                if content.locations[next.index()].kind==a2_content::LocationKind::Labyrinth&&view.me.leisure.lifestyle.iter().any(|held|content.nerve_entries.iter().any(|row|row.mark==held.kind&&row.effect==a2_content::NerveEffect::NeverDungeon)) {continue;}
                let next_cost = cost.checked_add(minutes).expect("route cost overflow");
                let next_first = if current == start { next } else { first };
                let candidate = (next_cost, next_first);
                if costs.range((next,0)..=(next,next_spent)).any(|(_, (cost,first,_))|(*cost,*first)<=candidate) {continue;}
                let key=(next,next_spent);
                if costs.get(&key).is_none_or(|(cost,first,visited)|!*visited&&candidate<(*cost,*first)) {costs.insert(key,(candidate.0,candidate.1,false));if let Some(ancestry)=&mut ancestry {ancestry.insert(key,((current,spent),way));}}
            }
        }
    }

    fn route_graph_content(count:u16)->Content {
        let mut content=pack();let template=content.locations[1].clone();
        for raw in 3..count {content.locations.push(LocationDef {id:LocationId(raw),name:format!("place-{raw}"),..template.clone()});}
        content
    }

    fn graph_ways(edges:&[(u16,u16,u32,u32)])->Vec<KnownWay> {
        let mut ways:Vec<_>=edges.iter().map(|&(from,to,minutes,fee)|(LocationId(from),LocationId(to),minutes,fee)).collect();
        ways.sort_unstable();ways.dedup();ways
    }

    fn assert_routes_match_scan(view:&AgentView<'_>,content:&Content,known:&[KnownWay],target:Option<LocationId>)->(Vec<Option<(u32,LocationId)>>,Option<Vec<KnownWay>>) {
        let expected=scan_routes(view,content,known,target);
        let actual=searched_routes(view,content,known,target);
        assert_eq!(actual,expected,"start {:?}, purse {}, target {target:?}, ways {known:?}",view.me.location,view.me.col,);
        actual
    }

    fn searched_routes(view:&AgentView<'_>,content:&Content,known:&[KnownWay],target:Option<LocationId>)->(Vec<Option<(u32,LocationId)>>,Option<Vec<KnownWay>>) {
        let mut search=RouteSearch::along(view,content,known.iter().copied(),false);
        let proof=match target {Some(target)=>search.proof(view,content,target),None=>{search.go_on(view,content,None);None}};
        (search.reached(content),proof)
    }

    fn all_routes(view:&AgentView<'_>,content:&Content)->Vec<Option<(u32,LocationId)>> {
        let mut search=RouteSearch::new(view,content);search.go_on(view,content,None);search.reached(content)
    }

    #[test]
    fn queued_route_search_matches_the_fare_scan_and_navigation_proofs() {
        let mut content=route_graph_content(9);
        let (mut reached,mut unavailable,mut proofs)=(0,0,0);
        for seed in 0..400u64 {
            let mut rng=a2_base::rng::stream(seed,7,0,0);
            let mut actor=view();
            actor.me.location=LocationId(u16::try_from(rng.range(0,9)).unwrap());
            actor.me.col=rng.range(0,13);
            let mut known=Vec::new();
            for _ in 0..rng.range(0,29) {
                let from=LocationId(u16::try_from(rng.range(0,11)).unwrap());
                let to=LocationId(u16::try_from(rng.range(0,11)).unwrap());
                let minutes=rng.range(0,5)*5;let fee=rng.range(0,4);
                known.push((from,to,minutes,fee));
                if rng.range(0,4)==0 {known.push((to,from,minutes,fee));}
                if rng.range(0,4)==0 {known.push((from,to,minutes,fee));}
            }
            known.sort_unstable();known.dedup();
            let held=subjective(&actor,&mut content);
            let (routes,_)=assert_routes_match_scan(&held,&content,&known,None);
            reached+=routes.iter().filter(|route|route.is_some()).count();
            unavailable+=routes.iter().filter(|route|route.is_none()).count();
            for raw in 0..11 {
                let (_,proof)=assert_routes_match_scan(&held,&content,&known,Some(LocationId(raw)));
                proofs+=usize::from(proof.is_some());
            }
        }
        assert!(reached>400&&unavailable>400&&proofs>400,"graphs must exercise routes, missing ways and proofs: {reached}, {unavailable}, {proofs}");
    }

    #[test]
    fn queued_route_search_preserves_arrival_order_and_obsolete_labels() {
        let mut content=route_graph_content(6);let actor=view();
        let held=subjective(&actor,&mut content);
        let known=graph_ways(&[(0,1,5,0),(0,3,10,0),(1,4,5,0),(3,4,0,5)]);
        let (routes,proof)=assert_routes_match_scan(&held,&content,&known,Some(LocationId(3)));
        assert_eq!(routes[3],Some((10,LocationId(3))),"equal minutes prefer fewer fares before a lower first hop");
        assert_eq!(routes[4],None,"location id precedes first hop in the arrival order");
        assert_eq!(proof,Some(graph_ways(&[(0,3,10,0)])));
        let (routes,_)=assert_routes_match_scan(&held,&content,&known,None);
        assert_eq!(routes[3],Some((10,LocationId(3))),"the later lower first hop cannot replace the first answer");
        assert_eq!(routes[4],Some((10,LocationId(1))));

        let tied=graph_ways(&[(0,1,5,0),(0,2,1,0),(1,3,0,0),(2,3,4,0),(3,4,1,0)]);
        let (routes,proof)=assert_routes_match_scan(&held,&content,&tied,Some(LocationId(4)));
        assert_eq!(routes[3],Some((5,LocationId(1))),"a queued equal-cost label improves to the lower first hop");
        assert_eq!(proof,Some(vec![(LocationId(0),LocationId(1),5,0),(LocationId(1),LocationId(3),0,0),(LocationId(3),LocationId(4),1,0)]));

        let improved=graph_ways(&[(0,1,1,0),(0,3,20,0),(1,3,2,0),(3,4,1,0)]);
        let (routes,proof)=assert_routes_match_scan(&held,&content,&improved,None);
        assert_eq!(routes[3],Some((3,LocationId(1))));assert_eq!(routes[4],Some((4,LocationId(1))));assert_eq!(proof,None);
        assert_routes_match_scan(&held,&content,&improved,Some(LocationId(4)));
        let cycles=graph_ways(&[(0,1,0,0),(1,2,0,0),(2,0,0,0),(2,3,1,0)]);
        assert_routes_match_scan(&held,&content,&cycles,None);
        let (_,proof)=assert_routes_match_scan(&held,&content,&cycles,Some(LocationId(0)));
        assert_eq!(proof,Some(Vec::new()));
    }

    #[test]
    fn queued_route_search_preserves_affordability_and_failure_boundaries() {
        let mut content=route_graph_content(6);let mut actor=view();actor.me.col=5;
        let known=graph_ways(&[(0,1,1,5),(0,2,4,0),(2,1,4,0),(1,3,1,5),(3,9,1,0)]);
        let held=subjective(&actor,&mut content);
        let (routes,proof)=assert_routes_match_scan(&held,&content,&known,Some(LocationId(3)));
        assert_eq!(routes[1],Some((1,LocationId(1))));
        assert_eq!(routes[3],Some((9,LocationId(2))),"the slower cheap intermediate state can still pay the onward fare");
        assert_eq!(proof,Some(vec![(LocationId(0),LocationId(2),4,0),(LocationId(2),LocationId(1),4,0),(LocationId(1),LocationId(3),1,5)]));
        actor.me.col=4;
        let held=subjective(&actor,&mut content);
        assert_eq!(assert_routes_match_scan(&held,&content,&known,None).0[3],None);
        assert_routes_match_scan(&held,&content,&known,Some(LocationId(9)));
        actor.me.location=LocationId(9);
        let held=subjective(&actor,&mut content);
        assert_eq!(assert_routes_match_scan(&held,&content,&known,None),(vec![None;6],None));

        actor.me.location=LocationId(0);actor.me.col=u32::MAX;
        let overflow_fares=graph_ways(&[(0,1,1,u32::MAX),(1,2,1,1)]);
        let held=subjective(&actor,&mut content);
        assert_eq!(assert_routes_match_scan(&held,&content,&overflow_fares,None).0[2],None,"overflowing accumulated fares do not make an affordable route");
        let overflow_minutes=graph_ways(&[(0,1,u32::MAX,0),(1,2,1,0)]);
        assert_eq!(assert_routes_match_scan(&held,&content,&overflow_minutes,Some(LocationId(1))).0[1],Some((u32::MAX,LocationId(1))),"proof return precedes processing the target's onward edges");
        let old=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||scan_routes(&held,&content,&overflow_minutes,None)));
        let queued=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||searched_routes(&held,&content,&overflow_minutes,None)));
        for result in [old,queued] {
            let panic=result.expect_err("overflowing route minutes remain an error");
            let message=panic.downcast_ref::<String>().map(String::as_str).or_else(||panic.downcast_ref::<&str>().copied());
            assert_eq!(message,Some("route cost overflow"));
        }

        content.locations[1].kind=LocationKind::Labyrinth;
        let mark=TraitId(u16::try_from(content.traits.len()).unwrap());
        let mut trait_def=TraitDef::axis(mark,"never-dungeon");trait_def.family=TraitFamily::Lifestyle;content.traits.push(trait_def);
        content.nerve_entries.push(NerveEntryDef {persistent:false,id:NerveEntryId(0),fight:None,name:"never-dungeon".into(),title:"Never enter a dungeon".into(),level:1,held:true,weight:1000,need:NerveNeed::Any,effect:NerveEffect::NeverDungeon,mark,amount:0,days:0,relation:None,leans:Vec::new()});
        let dungeon=graph_ways(&[(0,1,1,0),(1,2,1,0)]);
        let held=subjective(&actor,&mut content);
        assert_eq!(assert_routes_match_scan(&held,&content,&dungeon,None).0[2],Some((2,LocationId(1))));
        actor.me.leisure.lifestyle.push(SheetTrait {kind:mark,level:1});
        let held=subjective(&actor,&mut content);
        let (routes,proof)=assert_routes_match_scan(&held,&content,&dungeon,Some(LocationId(2)));
        assert_eq!((routes[1],routes[2],proof),(None,None,None));
    }

    /// A pack with two impressions that weigh on an approach, against and for, and one that weighs only on a reply.
    fn weighing_pack()->Content {
        use a2_content::{ImpressionAbout,ImpressionCount,ImpressionDef,ImpressionHook,ImpressionTarget};
        let mut content=pack();content.careers[0].name="smith".into();
        let count=ImpressionCount {kinds:Vec::new(),target:ImpressionTarget::Any,sources:0b11111,at_least:1,within_days:30,min_confidence:0,roots:1};
        for (raw,weighs) in [vec![(ImpressionHook::Reply,-300),(ImpressionHook::Approach,-200)],vec![(ImpressionHook::Reply,300),(ImpressionHook::Approach,200)],vec![(ImpressionHook::Reply,-150)]].into_iter().enumerate() {
            content.impressions.push(ImpressionDef {id:ImpressionId(u16::try_from(raw).unwrap()),name:format!("impression-{raw}"),says:String::new(),about:ImpressionAbout::Doer,count:count.clone(),then:None,requires:None,unless:None,unless_after:false,weighs});
        }
        content
    }
    fn holding(impression:u16,about:u32)->a2_protocol::Impression {a2_protocol::Impression {impression:ImpressionId(impression),about:PlayerId(about),support:[None;4]}}
    fn known(raw:u32,trust:i16,occupation:Option<CareerId>)->RelationshipStatus {RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:PlayerId(raw),affinity:0,trust,respect:0,familiarity:Permille::ONE,friend:false,memories:vec![],seen:None,dead:false,occupation}}

    #[test]
    fn what_a_person_holds_a_smith_or_a_seller_to_be_changes_whom_they_go_to_and_holding_nothing_changes_nothing() {
        let mut content=weighing_pack();let mut actor=view();
        let smith=Some(CareerId(0));
        actor.relationships=vec![known(1,100,smith),known(2,100,smith)];
        for raw in [1,2] {actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,asked_turnback:false,nerve_band:0,group:None,hurt:Default::default(),player:PlayerId(raw),level:3,weapon:None,party:None,raid:None,missing_parts:Vec::new()});}
        let chosen=|actor:&Observation,content:&mut Content|{let held=subjective(actor,content);(best_smith(&held,content),material_seller(&held,content))};
        // Trusted alike, the lower of the two is who they go to, for tempering and for materials.
        assert_eq!(chosen(&actor,&mut content),(Some(PlayerId(1)),Some(PlayerId(1))));
        // Held to have stood by them, the other is chosen; held to have let them down, the first is passed over.
        actor.me.impressions=vec![holding(1,2)];
        assert_eq!(chosen(&actor,&mut content),(Some(PlayerId(2)),Some(PlayerId(2))));
        actor.me.impressions=vec![holding(0,1)];
        assert_eq!(chosen(&actor,&mut content),(Some(PlayerId(2)),Some(PlayerId(2))));
        // An impression that weighs only on a reply does not move an approach, nor does one of somebody else.
        actor.me.impressions=vec![holding(2,1),holding(0,9)];
        assert_eq!(chosen(&actor,&mut content),(Some(PlayerId(1)),Some(PlayerId(1))));
        // Whoever let them down is not proposed to unless their own trust makes it up; nobody else is touched.
        actor.me.impressions=vec![holding(0,1)];
        let held=subjective(&actor,&mut content);
        assert!(!can_propose(&held,&content,PlayerId(1),&Proposal::Friend)&&can_propose(&held,&content,PlayerId(2),&Proposal::Friend));
        assert_eq!((approach(&held,&content,PlayerId(1)),approach(&held,&content,PlayerId(2)),turned_from(&held,&content,PlayerId(1))),(-200,0,true));
        actor.relationships[0].trust=200;
        let held=subjective(&actor,&mut content);
        assert!(can_propose(&held,&content,PlayerId(1),&Proposal::Friend)&&!turned_from(&held,&content,PlayerId(1)),"trust that makes it up leaves the way open");
        // Distrust with no impression behind it never closed this gate, and still does not.
        actor.relationships[0].trust=-900;actor.me.impressions.clear();
        let held=subjective(&actor,&mut content);
        assert!(can_propose(&held,&content,PlayerId(1),&Proposal::Friend));
    }

    #[test]
    fn recruitment_contact_skips_dead_friends_and_breaks_living_ties_by_id() {
        let mut content=pack();let mut actor=view();
        for (raw,affinity,dead) in [(1,900,true),(3,500,false),(2,500,false)] {
            actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:PlayerId(raw),affinity,trust:0,respect:0,familiarity:Permille::ONE,friend:true,seen:Some(Sighting {at:LocationId(1),time:SimTime::ZERO}),dead,occupation:None,memories:vec![]});
        }
        let held=subjective(&actor,&mut content);
        assert_eq!(friend(&held),Some(PlayerId(2)),"remembering a dead friend cannot direct a recruitment trip");
        assert_eq!(location_selector(&Deliberation::new(&held,&content),&content,Selector::FriendToAccompany),Some(LocationId(1)));
        actor.relationships.iter_mut().for_each(|edge|edge.dead=true);
        let held=subjective(&actor,&mut content);
        assert_eq!(friend(&held),None);
        assert_eq!(location_selector(&Deliberation::new(&held,&content),&content,Selector::FriendToAccompany),None);
    }

    #[test]
    fn hub_routes_use_perception_maps_and_beliefs_without_exceeding_the_purse() {
        let mut content=pack();content.tuning.gate_fee=5;
        let town=content.locations[0].clone();
        for id in 3..5 {content.locations.push(LocationDef {id:LocationId(id),name:format!("hub-{id}"),..town.clone()});}
        let floor=|number,locations|FloorDef {number,locations,boss:None,monsters:Vec::new(),items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
        content.floors=vec![floor(1,vec![LocationId(0),LocationId(1),LocationId(2)]),floor(2,vec![LocationId(3)]),floor(3,vec![LocationId(4)])];
        let mut actor=view();actor.me.col=5;
        actor.here.routes=vec![RouteStatus {to:LocationId(3),minutes:0,fee:5},RouteStatus {to:LocationId(4),minutes:20,fee:0}];
        actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind:FactKindId(2),a:3,b:4},value:0,confidence:Permille::ONE,..zone_belief(0,0)});
        let seen=subjective(&actor,&mut content);let routes=all_routes(&seen,&content);
        assert_eq!(routes[3],Some((0,LocationId(3))));assert_eq!(routes[4],Some((20,LocationId(4))),"two fares require ten col");
        actor.me.col=10;let seen=subjective(&actor,&mut content);assert_eq!(all_routes(&seen,&content)[4],Some((0,LocationId(3))));
        actor.here.routes.push(RouteStatus {to:LocationId(4),minutes:0,fee:5});
        let seen=subjective(&actor,&mut content);assert_eq!(all_routes(&seen,&content)[4],Some((0,LocationId(4))),"direct teleport wins over a zero-time detour with two fares");
        actor.here.routes.clear();actor.beliefs.clear();actor.map.ways=vec![MapWay {from:LocationId(0),to:LocationId(3),minutes:0,open:true}];actor.me.col=5;
        let seen=subjective(&actor,&mut content);assert_eq!(all_routes(&seen,&content)[3],Some((0,LocationId(3))));
        actor.me.col=4;let seen=subjective(&actor,&mut content);assert_eq!(all_routes(&seen,&content)[3],None);
        actor.map.ways.clear();actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind:FactKindId(2),a:0,b:1},value:0,confidence:Permille::ONE,..zone_belief(0,0)});
        let seen=subjective(&actor,&mut content);assert_eq!(all_routes(&seen,&content)[1],None,"zero minutes cannot invent a same-floor teleport");
    }

    #[test]
    fn position_probe_distinguishes_a_seen_unvisited_gate_from_an_unaffordable_route() {
        let mut content = pack();
        content.tuning.gate_fee = 5;
        content.locations.push(LocationDef {id:LocationId(3),name:"upper hub".into(),..content.locations[0].clone()});
        let floor = |number,locations| FloorDef {number,locations,boss:None,monsters:vec![],items:vec![],vendors:vec![],quests:vec![]};
        content.floors = vec![floor(1,vec![LocationId(0),LocationId(1),LocationId(2)]),floor(2,vec![LocationId(3)])];
        let mut actor = view();
        actor.here.routes = vec![RouteStatus {to:LocationId(3),minutes:0,fee:5}];
        actor.me.col = 4;
        subjective(&actor,&mut content);
        let probe = position_probe(&actor,&content,2);
        assert_eq!(probe.known_floor_places.len(),1);
        assert!(!probe.known_floor_places[0].visited);
        assert_eq!(probe.known_floor_places[0].route,None);
        assert_eq!(probe.floor_exploration_target,None);
        actor.me.col = 5;
        let probe = position_probe(&actor,&content,2);
        assert_eq!(probe.known_floor_places[0].route,Some((LocationId(3),0)));
        assert_eq!(probe.floor_exploration_target,Some(LocationId(3)));
        actor.here.routes.clear();
        assert!(position_probe(&actor,&content,2).known_floor_places.is_empty());
    }

    #[test]
    fn navigation_proof_shares_route_fares_and_ascending_id_ties() {
        let mut content=pack();content.tuning.gate_fee=5;
        for place in &mut content.locations {place.kind=LocationKind::Town;place.safe=true;}
        let floor=|number,place|FloorDef {number,locations:vec![place],boss:None,monsters:vec![],items:vec![],vendors:vec![],quests:vec![]};
        content.floors=vec![floor(1,LocationId(0)),floor(2,LocationId(1)),floor(3,LocationId(2))];
        content.bosses.push(BossDef {id:BossId(0),name:"boss".into(),location:LocationId(2),phases:vec![],sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:100,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:1});
        let mut actor=view();actor.me.col=5;actor.map.places=vec![LocationId(0),LocationId(2)];actor.map.ways=vec![MapWay {from:LocationId(0),to:LocationId(1),minutes:0,open:true},MapWay {from:LocationId(1),to:LocationId(2),minutes:0,open:true},MapWay {from:LocationId(0),to:LocationId(2),minutes:30,open:true}];actor.here.routes.clear();
        let held=subjective(&actor,&mut content);
        assert_eq!(boss_navigation_facts_view(&held,&content),Some(vec![FactRef {kind:FactKindId(0),a:2,b:0},FactRef {kind:FactKindId(2),a:0,b:2}]));
        actor.me.col=10;let held=subjective(&actor,&mut content);
        assert_eq!(boss_navigation_facts_view(&held,&content),Some(vec![FactRef {kind:FactKindId(0),a:2,b:0},FactRef {kind:FactKindId(2),a:0,b:1},FactRef {kind:FactKindId(2),a:1,b:2}]));
        content.floors.clear();let template=content.locations[1].clone();content.locations.push(LocationDef {id:LocationId(3),name:"room".into(),..template});content.bosses[0].location=LocationId(3);
        actor.map.places=vec![LocationId(0),LocationId(3)];actor.map.ways=vec![MapWay {from:LocationId(0),to:LocationId(2),minutes:20,open:true},MapWay {from:LocationId(2),to:LocationId(3),minutes:20,open:true},MapWay {from:LocationId(0),to:LocationId(1),minutes:20,open:true},MapWay {from:LocationId(1),to:LocationId(3),minutes:20,open:true}];
        let held=subjective(&actor,&mut content);
        assert_eq!(boss_navigation_facts_view(&held,&content),Some(vec![FactRef {kind:FactKindId(0),a:3,b:0},FactRef {kind:FactKindId(2),a:0,b:1},FactRef {kind:FactKindId(2),a:1,b:3}]));
        for way in &mut actor.map.ways {if way.to==LocationId(3) {way.open=false;}}
        actor.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(2),a:1,b:3},value:20,..zone_belief(0,0)});let held=subjective(&actor,&mut content);
        assert!(boss_navigation_facts_view(&held,&content).is_none(),"a currently barred map cannot be sold as an older positive route claim");
    }

    #[test]
    fn dungeon_caution_requires_present_active_credible_companions() {
        let mut content = pack();
        content.locations[2].kind = LocationKind::Labyrinth;
        content.curves.iter_mut().find(|curve| curve.name == "dungeon-caution-by-companions").unwrap().curve = a2_base::Curve::new(&[(0, 5), (1, 2), (2, 0)]).unwrap();
        let mut actor = view();
        actor.me.level = 8;
        let danger = |actor: &Observation, content: &mut Content, location| {
            let scene = subjective(actor, content);
            risk(&Deliberation::new(&scene, content), content, location)
        };
        let solo = danger(&actor, &mut content, LocationId(2));
        let field = danger(&actor, &mut content, LocationId(1));
        assert!(solo > 0);
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: actor.me.id, members: vec![actor.me.id, PlayerId(1), PlayerId(2)], next_action: None });
        assert_eq!(danger(&actor, &mut content, LocationId(2)), solo, "a roster does not establish presence");
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, player: PlayerId(1), party: Some(PartyId(0)), level: 8, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), weapon: None, raid: None, missing_parts: Vec::new() });
        assert_eq!(danger(&actor, &mut content, LocationId(2)), solo - 3000);
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, player: PlayerId(2), party: Some(PartyId(0)), level: 8, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), weapon: None, raid: None, missing_parts: Vec::new() });
        assert_eq!(danger(&actor, &mut content, LocationId(2)), solo - 5000);
        assert_eq!(danger(&actor, &mut content, LocationId(1)), field);
        actor.me.party.as_mut().unwrap().suspended = true;
        assert_eq!(danger(&actor, &mut content, LocationId(2)), solo);
        actor.me.party.as_mut().unwrap().suspended = false;
        actor.here.players[0].party = None;
        assert_eq!(danger(&actor, &mut content, LocationId(2)), solo - 3000);
        actor.me.party = None;
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(0), leader: actor.me.id, members: vec![actor.me.id, PlayerId(1), PlayerId(2)], next_action: None });
        actor.here.players[0].raid = Some(RaidId(0));
        actor.here.players[1].raid = Some(RaidId(0));
        assert_eq!(danger(&actor, &mut content, LocationId(2)), solo - 5000);
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: PlayerId(1), trust: 0, affinity: 0, respect: 0, familiarity: Permille::ZERO, friend: false, memories: vec![], seen: None, dead: true, occupation: None });
        assert_eq!(danger(&actor, &mut content, LocationId(2)), solo - 3000);
        actor.relationships[0].dead = false;
        actor.relationships[0].trust = -1;
        assert_eq!(danger(&actor, &mut content, LocationId(2)), solo - 3000);
        actor.me.level = 14;
        actor.me.raid = None;
        assert!(danger(&actor, &mut content, LocationId(2)) <= 0, "overleveled solo exploration remains possible");
    }

    #[test]
    fn someone_who_has_lost_a_person_goes_into_a_labyrinth_alone_less_lightly_and_in_company_as_before() {
        let mut content = pack();
        content.locations[2].kind = LocationKind::Labyrinth;
        content.curves.iter_mut().find(|curve| curve.name == "dungeon-caution-by-companions").unwrap().curve = a2_base::Curve::new(&[(0, 1), (1, 0)]).unwrap();
        content.tuning.lone_caution_after_loss = 2;
        let mut actor = view();
        let danger = |actor: &Observation, content: &mut Content, location| {
            let scene = subjective(actor, content);
            risk(&Deliberation::new(&scene, content), content, location)
        };
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: PlayerId(3), trust: 0, affinity: 0, respect: 0, familiarity: Permille::ZERO, friend: false, memories: vec![], seen: None, dead: false, occupation: None });
        let (alone, field) = (danger(&actor, &mut content, LocationId(2)), danger(&actor, &mut content, LocationId(1)));
        actor.relationships[0].dead = true;
        assert_eq!(danger(&actor, &mut content, LocationId(2)), alone + 2000);
        assert_eq!(danger(&actor, &mut content, LocationId(1)), field, "a field is no labyrinth");
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: actor.me.id, members: vec![actor.me.id, PlayerId(1)], next_action: None });
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, player: PlayerId(1), party: Some(PartyId(0)), level: 8, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), weapon: None, raid: None, missing_parts: Vec::new() });
        assert_eq!(danger(&actor, &mut content, LocationId(2)), alone - 1000, "with somebody beside them they go as anyone would");
    }

    #[test]
    fn dungeon_recruitment_never_credits_an_unaccepted_invitation_for_entry() {
        let (mut content, mut actor) = crate::agent::fixtures::dungeon_scout_fixture();
        let scene = subjective(&actor, &mut content);
        let deliberation = Deliberation::new(&scene, &content);
        assert_eq!(recruitment_frontier(&deliberation, &content), Some(LocationId(2)));
        assert_eq!(frontier(&deliberation, &content), None);
        assert!(risk(&deliberation, &content, LocationId(2)) > 0);
        let turn = decide(&actor, &content);
        assert!(turn.acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(1), proposal: Proposal::PartyInvite, .. })));
        assert!(!matches!(turn.action, Action::Travel { to: LocationId(2) }));
        let mut unknown = actor.clone();
        unknown.beliefs.retain(|belief| belief.fact != FactRef { kind: FactKindId(1), a: 2, b: 0 });
        let scene = subjective(&unknown, &mut content);
        let deliberation = Deliberation::new(&scene, &content);
        assert_eq!(recruitment_frontier(&deliberation, &content), Some(LocationId(2)), "subjective uncertainty can motivate seeking company");
        assert!(risk(&deliberation, &content, LocationId(2)) > 0, "an unknown dungeon still requires actual company");
        assert_eq!(frontier(&deliberation, &content), None);
        actor.here.players.clear();
        actor.mind = review(&actor, &content);
        let stranded = decide(&actor, &content);
        assert!(!stranded.acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::PartyInvite, .. })));
        assert!(!matches!(stranded.action, Action::Travel { to: LocationId(2) }));
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, player: PlayerId(1), level: 8, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, player: PlayerId(2), level: 8, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: actor.me.id, recipient: PlayerId(1), proposal: Proposal::PartyInvite, state: CommitmentState::Refused, obligations: vec![], offered_items: vec![], window: Some(Window { start: SimTime::ZERO, end: SimTime(u32::from(content.tuning.max_episode_minutes)) }), location: Some(actor.me.location) });
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(2), proposal: Proposal::PartyInvite, .. })));
    }

    #[test]
    fn answers_kept_for_one_deliberation_are_the_answers_each_question_gets_alone() {
        let mut content = pack();
        let template = content.locations[1].clone();
        for id in 3..9 { content.locations.push(LocationDef { id: LocationId(id), name: format!("place-{id}"), ..template.clone() }); }
        let places = content.locations.len() as u32;
        let told = |kind: u16, a: u32, b: u32, value: i32, confidence: i32| BeliefStatus {retained_confidence:Permille::new(confidence),evidence:Default::default(), fact: FactRef { kind: FactKindId(kind), a, b }, value, confidence: Permille::new(confidence), ..zone_belief(0, 0) };
        let (mut routed, mut unreachable, mut tied) = (0, 0, 0);
        for seed in 0..400u64 {
            let mut rng = a2_base::rng::stream(seed, 7, 0, 0);
            let mut view = view();
            let here = rng.range(0, places);
            view.me.location = LocationId(here as u16);
            // Few distinct durations, so equally short ways are common; a perceived way may take no time.
            view.here.routes = (0..rng.range(0, 4)).map(|_| RouteStatus {fee:0, to: (LocationId(rng.range(0, places + 1) as u16)), minutes: rng.range(0, 3) as u16 }).collect();
            view.beliefs.clear();
            for _ in 0..rng.range(0, 14) {
                // Some ways are disbelieved, some are not ways at all, some lead outside the pack.
                view.beliefs.push(told(2, rng.range(0, places + 1), rng.range(0, places + 1), rng.range(0, 4) as i32 - 1, if rng.range(0, 5) == 0 { 400 } else { 900 }));
            }
            // More than one belief may claim to be about one place; only the first is found.
            for _ in 0..rng.range(0, 8) { view.beliefs.push(told(0, rng.range(0, places + 1), rng.range(0, 2), rng.range(0, 2) as i32, if rng.range(0, 3) == 0 { 400 } else { 900 })); }
            for _ in 0..rng.range(0, 8) { view.beliefs.push(told(1, rng.range(0, places + 1), rng.range(0, 2), rng.range(0, 9) as i32, if rng.range(0, 3) == 0 { 400 } else { 900 })); }
            let subjective_view=subjective(&view,&mut content);
            let deliberation = Deliberation::new(&subjective_view, &content);
            // Asked in an order of the seed's choosing, and every place more than once.
            for turn in 0..2 * (places + 2) {
                let target = LocationId(((turn * (1 + seed as u32 % 5) + seed as u32) % (places + 2)) as u16);
                let alone = route_asked_alone(&view, &content, target);
                assert_eq!(route(&deliberation, &content, target), alone, "seed {seed}: the way to {target:?}");
                assert_eq!(knows_location(&deliberation, &content, target), knows_location_directly(&subjective_view, &content, target), "seed {seed}: knowing {target:?}");
                assert_eq!(zone_danger(&deliberation, &content, target), zone_danger_directly(&subjective_view, &content, target), "seed {seed}: the danger of {target:?}");
                match alone { Some((_, minutes)) if target.0 != here as u16 => { routed += 1; tied += u32::from(minutes == 0); } Some(_) => {} None => unreachable += 1 }
            }
        }
        assert!(routed > 1000 && unreachable > 1000 && tied > 100, "the cases cover ways, no ways and ways of no length: {routed} {unreachable} {tied}");
    }

    #[test]
    fn examined_ground_does_not_hide_the_need_to_train_for_a_risky_frontier() {
        let mut content = pack();
        content.tuning.xp_danger = vec![(-1, 1000)];
        let mut actor = view();
        actor.map.places.push(LocationId(1));
        actor.me.explored_locations.push(LocationId(1));
        let scene = subjective(&actor, &mut content);
        let deliberation = Deliberation::new(&scene, &content);
        assert_eq!(training_zone(&deliberation, &content), Some(LocationId(1)));
        assert!(risk(&deliberation, &content, LocationId(2)) > 0);
        assert_eq!(frontier(&deliberation, &content), None);
        assert_eq!(input(&deliberation, &content, Input::NeedsTrainingForFrontier, None), 1000);
    }

    #[test]
    fn a_labyrinth_storey_with_no_way_on_is_still_worth_searching_and_one_with_a_way_on_is_not() {
        let mut content = pack();
        content.locations[1].kind = a2_content::LocationKind::Labyrinth;
        content.locations[2].kind = a2_content::LocationKind::Labyrinth;
        for (id, from, to) in [(0, 0, 1), (1, 1, 2)] {
            content.edges.push(a2_content::EdgeDef { id: a2_base::ids::EdgeId(id), from: LocationId(from), to: LocationId(to), minutes: 20, hidden: id == 1, encounter_rate: 0, difficulty: 0, opens: a2_content::Opens::Always });
        }
        let mut actor = view();
        actor.me.level = 5;
        actor.here.routes.retain(|way| way.to == LocationId(1));
        actor.map.places.push(LocationId(1));
        actor.me.explored_locations.push(LocationId(1));
        let gain = |actor: &Observation, content: &mut Content| {
            let scene = subjective(actor, content);
            information_gain(&Deliberation::new(&scene, content), content, LocationId(1))
        };
        assert_eq!(gain(&actor, &mut content), 1000, "they came in one way and have found none on");
        let mut way = zone_belief(1, 20);
        way.fact = a2_protocol::FactRef { kind: FactKindId(2), a: 1, b: 2 };
        actor.beliefs.push(way);
        assert_eq!(gain(&actor, &mut content), 0, "told of the way on, they have nothing more to look for here");
        actor.beliefs.pop();
        content.locations[1].kind = a2_content::LocationKind::Field;
        assert_eq!(gain(&actor, &mut content), 0, "examined open ground asks for no way on");
    }

    #[test]
    fn discovery_refreshes_unknown_danger_instead_of_selecting_examined_nearby_ground() {
        let mut content = pack();
        let mut actor = view();
        actor.me.level = 5;
        actor.map.places.extend([LocationId(1), LocationId(2)]);
        actor.me.explored_locations.extend([LocationId(1), LocationId(2)]);
        actor.beliefs.retain(|belief| belief.fact.a != 2);
        let scene = subjective(&actor, &mut content);
        let deliberation = Deliberation::new(&scene, &content);
        assert_eq!(information_gain(&deliberation, &content, LocationId(1)), 0);
        assert_eq!(information_gain(&deliberation, &content, LocationId(2)), 1000);
        assert_eq!(frontier(&deliberation, &content), Some(LocationId(2)));
    }

    #[test]
    fn a_boss_held_to_have_turned_back_a_level_asks_one_more_until_the_belief_fades() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        let kind = FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(FactKindDef { id: kind, name: "boss-turned-back".into(), args: vec![FactType::Boss], value: FactType::Level, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 16, price: 0, lie_allowed: false, truth: None, track: false });
        let asked = |actor: &Observation, content: &mut Content| raid_level_asked(&subjective(actor, content), content);
        assert_eq!(asked(&actor, &mut content), 8, "the boss's own ask");
        actor.beliefs.push(BeliefStatus { fact: FactRef { kind, a: 0, b: 0 }, value: 9, confidence: Permille::ONE, ..zone_belief(0, 0) });
        assert_eq!(asked(&actor, &mut content), 10, "one more than the highest level it turned back");
        actor.beliefs.last_mut().unwrap().confidence = Permille::new(i32::from(content.tuning.assumption_confidence) - 1);
        assert_eq!(asked(&actor, &mut content), 8, "a faded belief asks nothing more");
    }

    #[test]
    fn a_scout_for_a_boss_looks_on_its_floor_and_not_at_nearer_ground_below() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        let floor = |number, locations| a2_content::FloorDef {number, locations, monsters: Vec::new(), boss: None, items: Vec::new(), vendors: Vec::new(), quests: Vec::new()};
        content.floors = vec![floor(1, vec![LocationId(0), LocationId(1)]), floor(2, vec![LocationId(2)])];
        actor.map.places.push(LocationId(0));
        actor.me.explored_locations.push(LocationId(0));
        let scene = subjective(&actor, &mut content);
        let deliberation = Deliberation::new(&scene, &content);
        assert_eq!(frontier(&deliberation, &content), Some(LocationId(1)), "the nearest ground still to learn is below the boss's floor");
        assert_eq!(boss_frontier(&deliberation, &content), Some(LocationId(2)));
    }

    #[test]
    fn a_scout_for_a_boss_goes_into_its_labyrinth_before_nearer_ground_on_its_floor() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        content.locations[2].kind = LocationKind::Boss;
        for (id, kind) in [(3, LocationKind::Field), (4, LocationKind::Labyrinth)] {
            let mut place = content.locations[1].clone();
            place.id = LocationId(id);
            place.kind = kind;
            content.locations.push(place);
        }
        let floor = |number, locations| a2_content::FloorDef {number, locations, monsters: Vec::new(), boss: None, items: Vec::new(), vendors: Vec::new(), quests: Vec::new()};
        content.floors = vec![floor(1, vec![LocationId(0), LocationId(1)]), floor(2, vec![LocationId(2), LocationId(3), LocationId(4)])];
        actor.here.routes.extend([RouteStatus { fee: 0, to: LocationId(3), minutes: 10 }, RouteStatus { fee: 0, to: LocationId(4), minutes: 40 }]);
        let deliberation = |actor: &Observation, content: &mut Content| boss_frontier(&Deliberation::new(&subjective(actor, content), content), content);
        assert_eq!(deliberation(&actor, &mut content), Some(LocationId(4)), "the labyrinth, though the field is nearer");
        actor.me.explored_locations.push(LocationId(4));
        actor.map.places.push(LocationId(4));
        actor.beliefs.push(zone_belief(4, 8));
        assert_eq!(deliberation(&actor, &mut content), Some(LocationId(4)), "walked, and no way on found");
        for (from, to) in [(0, 4), (4, 2)] {
            content.edges.push(a2_content::EdgeDef { id: a2_base::ids::EdgeId(u16::try_from(content.edges.len()).unwrap()), from: LocationId(from), to: LocationId(to), minutes: 40, hidden: false, encounter_rate: 0, difficulty: 0, opens: a2_content::Opens::Always });
        }
        assert_eq!(deliberation(&actor, &mut content), Some(LocationId(3)), "with the labyrinth learned, the rest of the floor");
    }

    #[test]
    fn discovery_uses_an_unvisited_town_waypoint_before_revisiting_a_known_field() {
        let mut content = pack();
        content.locations[2].safe = true;
        content.locations[2].kind = LocationKind::Town;
        let mut actor = view();
        actor.map.places.push(LocationId(1));
        actor.me.explored_locations.push(LocationId(1));
        assert_eq!(frontier(&Deliberation::new(&subjective(&actor,&mut content), &content), &content), Some(LocationId(2)));
        assert_eq!(input(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Input::BelievedFrontierDangerMinusRiskTolerance, None), -1000);
        actor.me.location = LocationId(2);
        let step = StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None };
        content.verbs.push(VerbDef { id: VerbId(2), name: "explore".into(), kind: VerbKind::Action, resolver: "explore".into(), describe: "Explore".into(), min_minutes: 60, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        actor.mind = review(&actor, &content);
        assert!(bind_step(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &actor.mind.goals[0], &step, &runtime_step(&step), 0).unwrap().is_empty());
    }

    #[test]
    fn quest_hunting_selects_the_believed_material_source_over_the_nearest_zone() {
        let mut content = pack();
        content.methods[0].steps[0].selector = Some("quest-material-zone".into());
        content.facts.push(FactKindDef { id: FactKindId(3), name: "zone-material".into(), args: vec![], value: FactType::Yield, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 40, price: 0, lie_allowed: true, truth: None, track: false });
        let mut actor = view();
        actor.beliefs[1].value = 4;
        let mut source = zone_belief(2, 100);
        source.fact.kind = FactKindId(3);
        actor.beliefs.push(source);
        actor.me.quests.push(QuestStatus { quest: QuestId(0), description: "Collect".into(), location: actor.me.location, needs: ItemRequirement { kind: ItemKindId(0), qty: 2 }, reward: ItemKindId(1), accepted: true, completed: false });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });
    }

    #[test]
    fn what_somebody_dares_is_what_seems_no_risk_whatever_they_know_of_it() {
        let mut content = pack(); let (mut dared, mut undared) = (0, 0);
        for (level, minutes, danger, way) in [1, 4, 9].into_iter().flat_map(|level| [5, 60, 480].map(|minutes| (level, minutes)))
            .flat_map(|(level, minutes)| [None, Some(1), Some(6)].map(|danger| (level, minutes, danger))).flat_map(|(level, minutes, danger)| [true, false].map(|way| (level, minutes, danger, way))) {
            let mut actor = view(); actor.me.level = level;
            actor.here.routes = if way { vec![RouteStatus { to: LocationId(2), minutes, fee: 0 }] } else { Vec::new() };
            if let Some(danger) = danger { actor.beliefs.push(zone_belief(2, danger)); }
            let seen = subjective(&actor, &mut content);
            for place in (0..3).map(LocationId) {
                let risky = risk(&Deliberation::new(&seen, &content), &content, place) > 0;
                assert_eq!(dares(&Deliberation::new(&seen, &content), &content, place), !risky, "level {level}, {minutes} minutes, danger {danger:?}, a way {way}, {place:?}");
                if risky { undared += 1; } else { dared += 1; }
            }
        }
        assert!(dared > 0 && undared > 0);
    }

    #[test]
    fn a_long_unknown_route_does_not_inherit_zero_danger_from_its_safe_origin() {
        let mut content = pack();
        let mut actor = view();
        actor.me.level = 1;
        actor.mind.traits[0].value = Permille::ONE;
        actor.beliefs = vec![zone_belief(0, 0)];
        let mut route = zone_belief(0, 240);
        route.fact.kind = FactKindId(2);
        route.fact.b = 2;
        actor.beliefs.push(route);
        actor.here.routes[1].minutes = 240;
        assert!(risk(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, LocationId(2)) > 0);
        assert_eq!(frontier(&Deliberation::new(&subjective(&actor,&mut content), &content), &content), Some(LocationId(1)));
    }

    #[test]
    fn unknown_ground_floors_above_what_is_known_is_judged_a_level_harder_for_each_floor_past_the_next() {
        let mut content = pack();
        for id in 3..5 {
            let mut place = content.locations[1].clone();
            place.id = LocationId(id);
            content.locations.push(place);
        }
        let floor = |number, locations| a2_content::FloorDef {number, locations, monsters: Vec::new(), boss: None, items: Vec::new(), vendors: Vec::new(), quests: Vec::new()};
        content.floors = vec![floor(1, vec![LocationId(0), LocationId(1), LocationId(2)]), floor(2, vec![LocationId(4)]), floor(3, vec![LocationId(3)])];
        let mut actor = view();
        actor.me.level = 3;
        actor.mind.traits[0].value = Permille::ZERO;
        actor.beliefs = vec![zone_belief(1, 2), zone_belief(2, 5)];
        actor.here.routes.extend([RouteStatus { fee: 0, to: LocationId(3), minutes: 20 }, RouteStatus { fee: 0, to: LocationId(4), minutes: 20 }]);
        let risk_of = |actor: &Observation, content: &mut Content, place| risk(&Deliberation::new(&subjective(actor, content), content), content, LocationId(place));
        assert_eq!(risk_of(&actor, &mut content, 4), 0, "the floor above the known is judged like the mildest ground known");
        assert!(risk_of(&actor, &mut content, 3) > 0, "two floors up is a level harder than that");
        actor.beliefs.push(zone_belief(4, 2));
        assert_eq!(risk_of(&actor, &mut content, 3), 0, "what is held of a nearer floor is what further ground is judged from");
    }

    #[test]
    fn a_company_counts_for_those_in_it_as_a_pack_counts_against_them() {
        let mut content = pack();
        content.tuning.encounter_group_danger_after = 2;
        content.tuning.encounter_group_danger_cap = 1;
        let mut actor = view();
        let alone = risk(&Deliberation::new(&subjective(&actor, &mut content), &content), &content, LocationId(1));
        let companion = |id: u32| PerceivedPlayer { mark: Default::default(), rank: None, spouse: None, gender: a2_base::Gender::Man, age: 20, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), player: PlayerId(id), level: 3, weapon: None, party: Some(PartyId(0)), raid: None, missing_parts: Vec::new() };
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: actor.me.id, members: vec![actor.me.id, PlayerId(1), PlayerId(2)], next_action: None });
        actor.here.players = vec![companion(1)];
        assert_eq!(risk(&Deliberation::new(&subjective(&actor, &mut content), &content), &content, LocationId(1)), alone, "a pair is no pack");
        actor.here.players.push(companion(2));
        assert_eq!(risk(&Deliberation::new(&subjective(&actor, &mut content), &content), &content, LocationId(1)), alone - 1000, "a third takes a level off");
    }

    #[test]
    fn someone_afraid_of_a_kind_of_place_weighs_it_as_more_dangerous_than_they_believe_it_to_be() {
        use a2_content::{FearedDef, TraitAbout, TraitFamily};
        let mut content = pack();
        content.locations[2].kind = LocationKind::Labyrinth;
        let dark = TraitId(u16::try_from(content.traits.len()).unwrap());
        content.traits.push(TraitDef { family: TraitFamily::Fear, about: TraitAbout::Feared(FearedDef { what: "the dark".into(), creatures: Vec::new(), places: vec![LocationKind::Labyrinth], ground: Vec::new() }), ..TraitDef::axis(dark, "afraid-of-the-dark") });
        content.fighting.feared_danger_per_level = 1;
        let mut actor = view();
        actor.me.level = 3;
        // No courage to spare: a place is acceptable exactly up to their own level.
        actor.mind.traits[0].value = Permille::ZERO;
        actor.beliefs = vec![zone_belief(1, 3), zone_belief(2, 3)];
        let weighed = |actor: &Observation, content: &mut Content| {
            let view = subjective(actor, content);
            let deliberation = Deliberation::new(&view, content);
            (risk(&deliberation, content, LocationId(1)), risk(&deliberation, content, LocationId(2)), hunting_zone(&deliberation, content, false))
        };
        assert_eq!(weighed(&actor, &mut content), (0, 0, Some(LocationId(1))));
        // The belief is the same; what it is weighed as is theirs, a level for each level of the fear.
        actor.me.sheet.traits = vec![SheetTrait { kind: dark, level: 2 }];
        assert_eq!(weighed(&actor, &mut content), (0, 2000, Some(LocationId(1))), "open country is as it was, and the labyrinth is two levels too much");
        assert_eq!(zone_danger(&Deliberation::new(&subjective(&actor, &mut content), &content), &content, LocationId(2)), Some(3));
        // Strong enough, they go all the same.
        actor.me.level = 5;
        assert_eq!(weighed(&actor, &mut content).1, 0);
        // An authored amount: a pack in which fear weighs nothing in a decision.
        actor.me.level = 3;
        content.fighting.feared_danger_per_level = 0;
        assert_eq!(weighed(&actor, &mut content).1, 0);
    }

    #[test]
    fn an_armor_supplier_requires_a_confident_price_and_a_known_affordable_route() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "coat".into(), kind: ItemKind::Armor, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 6, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 150, sell_price: 0, weapon_type: None, armor_slot: Some(a2_base::ArmorSlot::Torso) });
        content.facts.push(FactKindDef { id: FactKindId(3), name: "vendor-price".into(), args: vec![], value: FactType::Col, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        let mut actor = view();
        actor.me.col = 150;
        assert_eq!(location_selector(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Selector::KnownArmorVendorLocation), None);
        let mut price = zone_belief(2, 150);
        price.fact = FactRef { kind: FactKindId(3), a: 2, b: 0 };
        actor.beliefs.push(price);
        assert_eq!(location_selector(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Selector::KnownArmorVendorLocation), Some(LocationId(2)));
        assert_eq!(input(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Input::ArmorDefenseGain, None), 6);
        actor.beliefs.last_mut().unwrap().confidence = Permille::new(499);
        assert_eq!(input(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Input::ArmorUpgradeAvailable, None), 0);
        actor.beliefs.last_mut().unwrap().confidence = Permille::ONE;
        actor.me.col = 149;
        assert_eq!(input(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Input::ArmorUpgradeAvailable, None), 0);
        actor.me.col = 150;
        actor.here.routes.retain(|route| route.to != LocationId(2));
        assert_eq!(location_selector(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Selector::KnownArmorVendorLocation), None);
    }

    #[test]
    fn a_full_pack_cannot_divert_a_formed_raid_to_an_unusable_weapon_purchase() {
        let mut content=pack();
        content.apothecary.pack_places=1;
        content.goals[0].name="clear-boss".into();
        content.goals[0].complete="boss-defeated".into();
        content.bosses.push(BossDef {id:BossId(0),name:"boss".into(),location:LocationId(2),phases:vec![],sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:100,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:1});
        content.verbs[1].name="fight-boss".into();content.verbs[1].resolver="fight-boss".into();
        content.methods[0].name="continue-formed-raid".into();
        content.methods[0].steps[0].selector=Some("own-raid-boss-room".into());
        for (id,attack) in [(0,10),(1,20)] {content.items.push(ItemKindDef {id:ItemKindId(id),name:format!("weapon-{id}"),kind:ItemKind::Weapon,rarity:ItemRarity::Common,attack,defense:0,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:150,sell_price:0,weapon_type:None, armor_slot: None});}
        content.facts.push(FactKindDef {id:FactKindId(3),name:"vendor-price".into(),args:vec![],value:FactType::Col,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,floor:0,cap:256,price:0,lie_allowed:false,truth:None,track:false});
        content.verbs.push(VerbDef {id:VerbId(2),name:"buy".into(),kind:VerbKind::Act,resolver:"buy".into(),describe:String::new(),min_minutes:0,max_minutes:0,fatigue_per_hour:0,learns:vec![],chronicles:vec![]});
        content.methods.push(MethodDef {id:MethodId(1),name:"buy-weapon-for-boss".into(),says:String::new(),goal:GoalKindId(0),min_minutes:60,
            considerations:vec![WeightedConsideration {consideration:ConsiderationId(0),gate:false}],steps:vec![
                StepDef {operator:StepOperator::Verb(VerbId(0)),selector:Some("known-weapon-vendor-location".into()),argument:None,until:None},
                StepDef {operator:StepOperator::Verb(VerbId(2)),selector:None,argument:Some("weapon".into()),until:None}]});
        content.goals[0].methods.push(MethodId(1));
        let mut actor=view();actor.me.level=8;actor.me.col=150;
        actor.me.weapon=Some(EquipmentStatus {item:ItemId(0),kind:ItemKindId(0),plus:0,durability:100,grade:0});
        actor.me.inventory.push(InventoryEntry {item:Some(ItemId(0)),kind:ItemKindId(0),qty:1,plus:0,durability:100,grade:0});
        actor.me.pack.places=1;actor.me.pack.used=1;
        actor.me.raid=Some(RaidStatus {id:RaidId(0),boss:BossId(0),leader:actor.me.id,members:vec![actor.me.id],next_action:None});
        actor.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(3),a:1,b:1},value:150,..zone_belief(1,150)});
        actor.mind=review(&actor,&content);
        assert!(trace(&actor,&content).methods.iter().any(|method|method.id==0&&method.allowed),"the held boss route remains viable with a full pack");
        assert_eq!(actor.mind.intention.as_ref().unwrap().method,MethodId(0),"a higher scoring distant purchase must fit before diverting the raid");
        assert_eq!(decide(&actor,&content).action,Action::Travel {to:LocationId(2)});
        actor.me.pack.places=2;actor.mind.intention=None;
        actor.mind=review(&actor,&content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method,MethodId(1),"one free place admits the unchanged higher scoring purchase");
        assert_eq!(decide(&actor,&content).action,Action::Travel {to:LocationId(1)});
    }

    #[test]
    fn equipment_suppliers_require_room_at_local_and_distant_shops() {
        for kind in [ItemKind::Weapon,ItemKind::Armor] {
            let mut content=pack();content.apothecary.pack_places=1;
            content.items.push(ItemKindDef {id:ItemKindId(0),name:"equipment".into(),kind,rarity:ItemRarity::Common,attack:20,defense:6,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:150,sell_price:0,weapon_type:None, armor_slot: (kind == ItemKind::Armor).then_some(a2_base::ArmorSlot::Torso)});
            content.facts.push(FactKindDef {id:FactKindId(3),name:"vendor-price".into(),args:vec![],value:FactType::Col,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,floor:0,cap:256,price:0,lie_allowed:false,truth:None,track:false});
            let mut actor=view();actor.me.col=150;actor.me.pack.places=1;actor.me.pack.used=1;
            actor.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(3),a:1,b:0},value:150,..zone_belief(1,150)});
            let supplier=|actor:&Observation,content:&mut Content| {
                let seen=subjective(actor,content);let view=Deliberation::new(&seen,content);
                match kind {ItemKind::Weapon=>weapon_supply(&view,content),ItemKind::Armor=>armor_supply(&view,content),_=>unreachable!()}
            };
            assert_eq!(supplier(&actor,&mut content),None,"a distant quote cannot fit its equipment in a full pack");
            actor.me.pack.places=2;
            assert_eq!(supplier(&actor,&mut content).map(|(at,item,_)|(at,item)),Some((LocationId(1),ItemKindId(0))));
            actor.beliefs.retain(|belief|belief.fact.kind!=FactKindId(3));
            actor.here.vendors.push(VendorStatus {vendor:VendorId(0),stock:vec![VendorStock {kind:ItemKindId(0),buy_price:150,sell_price:0}],buyback:vec![],services:vec![]});
            assert_eq!(supplier(&actor,&mut content).map(|(at,item,_)|(at,item)),Some((LocationId(0),ItemKindId(0))));
            actor.me.pack.places=1;
            assert_eq!(supplier(&actor,&mut content),None,"the same known capacity constrains a local quote");
            content.apothecary.pack_places=0;
            assert!(supplier(&actor,&mut content).is_some(),"packs without a capacity rule retain their existing unbounded behavior");
        }
    }

    #[test]
    fn an_unknown_information_supplier_is_not_asked_to_sell_an_unadvertised_fact() {
        let mut content = pack();
        content.goals[0].name = "discover".into();
        content.goals[0].complete = "ongoing".into();
        content.facts[1].price = 30;
        content.verbs[1].name = "propose".into();
        content.verbs[1].resolver = "propose".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("fact-buyers".into()), argument: Some("exchange".into()), until: None }];
        let mut actor = view();
        actor.beliefs.clear();
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(1), level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.is_none());
        let supplier = PlayerId(2);
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: supplier, level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        let mut stale = zone_belief(1, 4);
        stale.confidence = Permille::new(100);
        stale.source = BeliefSource::Told { source: supplier };
        actor.beliefs.push(stale);
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(2), proposal: Proposal::Exchange { .. }, .. })));
    }

    #[test]
    fn a_remembered_route_keeps_its_safe_waypoint_known_after_returning_home() {
        let mut content = pack();
        content.locations[2].safe = true;
        content.locations[2].kind = a2_content::LocationKind::Town;
        let mut actor = view();
        actor.here.routes.retain(|route| route.to == LocationId(1));
        actor.me.explored_locations.push(LocationId(1));
        actor.beliefs.retain(|belief| belief.fact.a != 2);
        let mut remembered = zone_belief(1, 60);
        remembered.fact = FactRef { kind: FactKindId(2), a: 1, b: 2 };
        actor.beliefs.push(remembered);
        assert_eq!(frontier(&Deliberation::new(&subjective(&actor,&mut content), &content), &content), Some(LocationId(2)));
        assert_eq!(travel_minutes(&actor, &content, LocationId(2)), Some(80));
    }

    #[test]
    fn a_follower_keeps_its_party_for_the_advertised_safe_recovery_route() {
        let content = pack();
        let mut actor = view();
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        actor.me.fatigue = 900;
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: PlayerId(1), members: vec![], next_action: Some(Action::Travel { to: LocationId(0) }) });
        assert!(!decide(&actor, &content).acts.contains(&Act::LeaveParty));
        actor.me.party.as_mut().unwrap().next_action = Some(Action::Hunt { hours: 1 });
        assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty));
    }

    #[test]
    fn evidence_covers_the_selected_risk_input_but_excludes_unused_and_recovery_facts() {
        let mut content = pack();
        content.considerations.push(ConsiderationDef {says: String::new(),  id: ConsiderationId(2), name: "selected-risk".into(), input: "believed-zone-danger-minus-risk-tolerance".into(), argument: None, curve: CurveId(1), weight: 1000 });
        content.methods[0].considerations.push(WeightedConsideration { consideration: ConsiderationId(2), gate: true });
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let (turn, evidence) = decide_with_evidence(&actor, &content);
        assert_eq!(turn, decide(&actor, &content));
        assert_eq!(evidence, vec![DecisionBeliefUse { decision_maker: actor.me.id, fact: FactRef { kind: FactKindId(1), a: 1, b: 0 }, value: 4 }]);
        // The same turn rests on the same belief whoever chose it: it is read from the view and the action alone.
        assert_eq!(belief_uses(&actor, &content, &Turn { acts: Vec::new(), action: turn.action.clone() }), evidence);
        // Without the plan the danger was weighed by nothing, and an action the plan does not take rests on none of it.
        let mut planless = actor.clone();
        planless.mind.intention = None;
        assert!(belief_uses(&planless, &content, &turn).is_empty());
        assert!(belief_uses(&actor, &content, &Turn { acts: Vec::new(), action: Action::Wait { minutes: 60 } }).is_empty());
        content.methods[0].considerations.clear();
        assert!(decide_with_evidence(&actor, &content).1.is_empty());
        content.methods[0].considerations.push(WeightedConsideration { consideration: ConsiderationId(2), gate: true });
        actor.me.hp = 1;
        assert!(decide_with_evidence(&actor, &content).1.is_empty());
    }

    #[test]
    fn route_evidence_records_only_the_used_first_hop_and_not_a_matching_public_quote() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        for (a, b, minutes) in [(0, 1, 5), (1, 2, 10)] {
            let mut route = zone_belief(a, minutes);
            route.fact = FactRef { kind: FactKindId(2), a, b };
            actor.beliefs.push(route);
        }
        let (turn, evidence) = decide_with_evidence(&actor, &content);
        assert_eq!(turn.action, Action::Travel { to: LocationId(1) });
        assert_eq!(evidence, vec![DecisionBeliefUse { decision_maker: actor.me.id, fact: FactRef { kind: FactKindId(2), a: 0, b: 1 }, value: 5 }]);
        // A way believed shorter than the one in sight is what a journey along it rests on, with or without a plan.
        let journey = Turn { acts: Vec::new(), action: Action::Travel { to: LocationId(1) } };
        let mut planless = actor.clone();
        planless.mind.intention = None;
        assert_eq!((belief_uses(&actor, &content, &journey), belief_uses(&planless, &content, &journey)), (evidence.clone(), evidence.clone()));
        actor.beliefs.iter_mut().find(|belief| belief.fact == evidence[0].fact).unwrap().value = 20;
        assert!(decide_with_evidence(&actor, &content).1.is_empty());
    }

    #[test]
    fn boss_pattern_evidence_is_left_to_the_actual_phase_resolver() {
        let mut content = pack();
        content.verbs[1].name = "fight-boss".into();
        content.verbs[1].resolver = "fight-boss".into();
        content.verbs[1].kind = VerbKind::Action;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let (turn, evidence) = decide_with_evidence(&actor, &content);
        assert_eq!(turn.action, Action::FightBoss);
        assert!(evidence.is_empty());
    }

    #[test]
    fn a_known_boss_room_requires_a_held_route_before_starting_the_raid_trip() {
        let mut content = pack();
        content.goals[0].name = "clear-boss".into();
        content.goals[0].complete = "boss-defeated".into();
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:0,raid_min_size:0 });
        content.verbs.push(VerbDef { id: VerbId(2), name: "fight-boss".into(), kind: VerbKind::Action, resolver: "fight-boss".into(), describe: "Fight".into(), min_minutes: 1, max_minutes: 180, fatigue_per_hour: 200, learns: vec![], chronicles: vec![] });
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("own-raid-boss-room".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.me.level = 8;
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(0), leader: (actor.me.id), members: vec![], next_action: None });
        actor.mind = review(&actor, &content);
        actor.mind.intention = None;
        actor.here.routes.retain(|route| route.to == LocationId(1));
        let mut known_room = zone_belief(2, 1);
        known_room.fact.kind = FactKindId(0);
        actor.beliefs.push(known_room);
        assert!(!trace(&actor, &content).methods[0].allowed);
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.is_none());

        let mut remembered_route = zone_belief(1, 20);
        remembered_route.fact = FactRef { kind: FactKindId(2), a: 1, b: 2 };
        actor.beliefs.push(remembered_route);
        assert!(trace(&actor, &content).methods[0].allowed);
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });

        actor.me.location = LocationId(2);
        actor.here.location = actor.me.location;
        actor.here.routes.clear();
        actor.beliefs.clear();
        actor.mind.intention = None;
        assert!(trace(&actor, &content).methods[0].allowed);
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::FightBoss);

        let mut later = view();
        later.mind = actor.mind.clone();
        later.mind.intention = None;
        later.me.raid = actor.me.raid.clone();
        content.methods[0].steps[0].selector = Some("nearest-safe-town".into());
        later.me.location = LocationId(1);
        later.here.location = later.me.location;
        later.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        content.methods[0].steps.insert(1, StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("own-raid-boss-room".into()), argument: None, until: None });
        later.beliefs.push(BeliefStatus { fact: FactRef { kind: FactKindId(0), a: 2, b: 0 }, ..zone_belief(2, 1) });
        assert!(trace(&later, &content).methods[0].allowed);
        later.mind = review(&later, &content);
        assert_eq!(decide(&later, &content).action, Action::Travel { to: LocationId(0) });
        assert!(matches!(later.mind.intention.as_ref().unwrap().steps[1], BoundStep::Pending { step: 1, .. }));
    }

    #[test]
    fn an_organizer_scouts_before_announcing_when_its_known_boss_route_is_incomplete() {
        let (mut content, mut actor) = raid_planning_fixture();
        actor.beliefs.retain(|belief| belief.fact.kind.0 < 3);
        actor.here.players.clear();
        actor.here.routes.retain(|route| route.to == LocationId(1));
        let mut known_room = zone_belief(2, 1);
        known_room.fact.kind = FactKindId(0);
        actor.beliefs.push(known_room);
        content.edges.push(EdgeDef { id: EdgeId(0), from: LocationId(1), to: LocationId(2), minutes: 20, hidden: false, encounter_rate: 0,difficulty:0,opens:a2_content::Opens::Always });
        content.verbs.push(VerbDef { id: VerbId(4), name: "explore".into(), kind: VerbKind::Action, resolver: "explore".into(), describe: "Explore".into(), min_minutes: 30, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods.push(MethodDef {says: String::new(),  id: MethodId(2), name: "scout-route".into(), goal: GoalKindId(0), min_minutes: 60, considerations: vec![], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("frontier-target".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(4)), selector: None, argument: None, until: None }] });
        content.goals[0].methods.push(MethodId(2));
        assert!(!can_announce_raid(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, BossId(0)));
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method, MethodId(2));
        let scouting = decide(&actor, &content);
        assert_eq!(scouting.action, Action::Travel { to: LocationId(1) });
        assert!(!scouting.acts.iter().any(|act| matches!(act, Act::AnnounceRaid { .. })));

        let mut remembered_route = zone_belief(1, 20);
        remembered_route.fact = FactRef { kind: FactKindId(2), a: 1, b: 2 };
        actor.beliefs.push(remembered_route);
        actor.time.minute_of_day += 60;
        assert!(can_announce_raid(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, BossId(0)));
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method, MethodId(0));
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::AnnounceRaid { boss: BossId(0), .. })));
    }
    #[test]
    fn a_caller_must_stand_in_the_muster_town_to_announce() {
        let (mut content, mut actor) = raid_planning_fixture();
        actor.beliefs.retain(|belief|belief.fact.kind.0<3);
        actor.me.location=LocationId(1);actor.here.location=actor.me.location;actor.here.players.clear();
        actor.here.routes=vec![RouteStatus {to:LocationId(0),minutes:20,fee:0},RouteStatus {to:LocationId(2),minutes:20,fee:0}];
        let mut known_room=zone_belief(2,1);known_room.fact.kind=FactKindId(0);actor.beliefs.push(known_room);
        assert!(!can_announce_raid(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, BossId(0)),"a caller away from the muster town posts a call nobody can attend");
        actor.me.location=LocationId(0);actor.here.location=actor.me.location;
        assert!(can_announce_raid(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, BossId(0)),"a caller in the muster town can lead it");
    }

    #[test]
    fn raid_selection_keeps_call_pairs_and_breaks_equal_appointments_by_organizer_id() {
        let (mut content,mut actor)=raid_planning_fixture();
        let mut second=actor.here.players[0].clone();second.player=PlayerId(2);actor.here.players.insert(0,second);
        for (kind,value) in [(3,120),(4,0)] {actor.beliefs.insert(0,BeliefStatus {fact:FactRef {kind:FactKindId(kind),a:0,b:2},value,..zone_belief(0,0)});}
        let select=|actor:&Observation,content:&mut Content|joinable_raid_meeting(&Deliberation::new(&subjective(actor,content),content),content,BossId(0));
        assert_eq!(select(&actor,&mut content),Some((PlayerId(1),LocationId(0))));
        actor.beliefs.retain(|held|!(held.fact.kind==FactKindId(4)&&held.fact.b==1));
        assert_eq!(select(&actor,&mut content),Some((PlayerId(2),LocationId(0))),"a missing location cannot borrow another call's location");
        actor.beliefs.iter_mut().find(|held|held.fact.kind==FactKindId(4)).unwrap().confidence=Permille::ZERO;
        assert_eq!(select(&actor,&mut content),None);
    }

    #[test]
    fn a_remote_nonfriend_raid_meeting_can_be_reached_before_signing_up() {
        let (mut content,mut actor)=raid_planning_fixture();
        content.methods[1].steps.insert(0,StepDef {operator:StepOperator::Verb(VerbId(0)),selector:Some("raid-meeting".into()),argument:None,until:None});
        let caller=actor.here.players.remove(0);
        actor.me.location=LocationId(1);actor.here.location=LocationId(1);
        actor.here.routes=vec![RouteStatus {to:LocationId(0),minutes:20,fee:0}];
        actor.mind=review(&actor,&content);
        let travel=decide(&actor,&content);
        assert_eq!(travel.action,Action::Travel {to:LocationId(0)},"a reachable announced meeting does not require contact before traveling");
        assert!(!travel.acts.iter().any(|act|matches!(act,Act::Propose {proposal:Proposal::RaidSignup {..},..})));
        let scene=subjective(&actor,&mut content);let viewed=Deliberation::new(&scene,&content);
        let probe=raid_review_probe(&actor,&content,BossId(0));
        let call=probe.reachable.expect("the call is reachable");
        assert_eq!((call.travel_minutes,call.minutes_to_start,call.visible,call.friend),(20,120,false,false));
        assert_eq!(probe.turn_in_sampled_view,travel);
        let step=&content.methods[1].steps[1];
        assert!(bind_step(&viewed,&content,&actor.mind.goals[0],step,&runtime_step(step),0).is_none(),"signing still requires a conversation channel");
        actor.me.location=LocationId(0);actor.here.location=LocationId(0);
        actor.here.players.push(caller);actor.here.routes=vec![RouteStatus {to:LocationId(1),minutes:20,fee:0},RouteStatus {to:LocationId(2),minutes:30,fee:0}];
        actor.time.minute_of_day+=20;
        actor.last_outcome=Some(ActionOutcome {action:travel.action,minutes:20,encounters_won:0,damage_taken:0,remedies_used:0,col:0,xp:0,loot:vec![],learned:vec![],events:vec![]});
        actor.mind=review(&actor,&content);
        assert!(decide(&actor,&content).acts.iter().any(|act|matches!(act,Act::Propose {to:PlayerId(1),proposal:Proposal::RaidSignup {boss:BossId(0)},..})),"arrival enables the normal signup step");
    }
}

//! Subjective projections that borrow private state for one deliberation.

use std::borrow::Cow;
use a2_base::ids::*;
use a2_base::{Permille, SimTime};
use a2_content::Content;
use a2_protocol::*;
use crate::state::{Belief, ChronicleLog, ItemInstance, Relationship, Source};

/// What of one person's own state a view borrows in place. The world fills this from the
/// person deciding and from nobody else, which is why it names fields and not a person.
#[derive(Clone, Copy)]
pub struct Own<'a> {
    pub retrieval_share:Permille,
    pub name: NameId,
    pub map: &'a crate::map::Map,
    pub beliefs: &'a [Belief],
    pub incidents: &'a [Incident],
    pub impressions: &'a [a2_protocol::Impression],
    pub relations: &'a [Relationship],
    pub sheet: &'a a2_content::sheet::Sheet,
    pub slots: &'a [Option<SkillId>;3],
    pub proficiency: &'a std::collections::BTreeMap<SkillId,Permille>,
    pub inventory: &'a std::collections::BTreeMap<ItemKindId,u16>,
    pub unique_items: &'a [ItemId],
    pub explored_locations: &'a [LocationId],
}

/// The same information as an owned observation. The backing state stays private so
/// decisions cannot inspect another player's beliefs, relationships or exact body.
#[derive(Clone, Debug)]
pub struct AgentView<'a> {
    pub protocol: u32,
    pub run_end: Option<RunEnd>,
    pub time: Clock,
    pub me: SelfView<'a>,
    pub mind: MindStatus,
    pub here: Cow<'a,LocalPerception>,
    pub last_outcome: Option<Cow<'a,ActionOutcome>>,
    pub map: MapView<'a>,
    pub beliefs: Beliefs<'a>,
    pub relationships: Relationships<'a>,
    pub inbox: Cow<'a,[InboxMessage]>,
    pub commitments: Cow<'a,[CommitmentStatus]>,
    pub opportunities: Cow<'a,[Opportunity]>,
    pub failures: Cow<'a,[Failure]>,
    pub battle: Option<Cow<'a,BattleRequest>>,
}
impl<'a> AgentView<'a> {
    pub fn from_observation(observation: &'a Observation) -> Self {
        Self {protocol:observation.protocol,run_end:observation.run_end.clone(),time:observation.time.clone(),
            me:SelfView::from_observation(&observation.me),mind:observation.mind.clone(),here:Cow::Borrowed(&observation.here),
            last_outcome:observation.last_outcome.as_ref().map(Cow::Borrowed),map:MapView {source:MapProjection::Owned(&observation.map)},beliefs:Beliefs {source:BeliefProjection::Owned(&observation.beliefs)},
            relationships:Relationships {source:RelationshipProjection::Owned(&observation.relationships)},inbox:Cow::Borrowed(&observation.inbox),
            commitments:Cow::Borrowed(&observation.commitments),opportunities:Cow::Borrowed(&observation.opportunities),failures:Cow::Borrowed(&observation.failures),battle:observation.battle.as_ref().map(Cow::Borrowed)}
    }
    pub fn borrowed(projection: Observation, player: Own<'a>, content: &'a Content, items: &'a [ItemInstance], chronicle: &'a ChronicleLog) -> Self {
        let Observation {protocol,run_end,time,me,mind,here,last_outcome,map:_,beliefs:_,relationships:_,inbox,commitments,opportunities,failures,battle}=projection;
        Self {protocol,run_end,time,me:SelfView::borrowed(me,player,content,items),mind,here:Cow::Owned(here),last_outcome:last_outcome.map(Cow::Owned),map:MapView {source:MapProjection::Borrowed {map:player.map,content}},
            beliefs:Beliefs {source:BeliefProjection::Borrowed {beliefs:player.beliefs,items,retrieval_share:player.retrieval_share}},relationships:Relationships {source:RelationshipProjection::Borrowed {relationships:player.relations,content,chronicle}},
            inbox:Cow::Owned(inbox),commitments:Cow::Owned(commitments),opportunities:Cow::Owned(opportunities),failures:Cow::Owned(failures),battle:battle.map(Cow::Owned)}
    }
    /// Derived perception stays frozen locally across world mutations. The deciding
    /// person's subjective sets are borrowed anew, and their mind moves separately.
    pub fn borrowed_projection(projection: &'a Observation, mind: MindStatus, player: Own<'a>, content: &'a Content, items: &'a [ItemInstance], chronicle: &'a ChronicleLog) -> Self {
        Self {protocol:projection.protocol,run_end:projection.run_end.clone(),time:projection.time.clone(),
            me:SelfView::borrowed_projection(&projection.me,player,content,items),mind,here:Cow::Borrowed(&projection.here),
            last_outcome:projection.last_outcome.as_ref().map(Cow::Borrowed),map:MapView {source:MapProjection::Borrowed {map:player.map,content}},
            beliefs:Beliefs {source:BeliefProjection::Borrowed {beliefs:player.beliefs,items,retrieval_share:player.retrieval_share}},relationships:Relationships {source:RelationshipProjection::Borrowed {relationships:player.relations,content,chronicle}},
            inbox:Cow::Borrowed(&projection.inbox),commitments:Cow::Borrowed(&projection.commitments),opportunities:Cow::Borrowed(&projection.opportunities),failures:Cow::Borrowed(&projection.failures),battle:projection.battle.as_ref().map(Cow::Borrowed)}
    }
    /// Only derived information and the owned mind survive a mutation boundary.
    pub fn into_projection(self) -> Observation {
        Observation {protocol:self.protocol,run_end:self.run_end,time:self.time,me:self.me.into_status(false),mind:self.mind,
            here:self.here.into_owned(),last_outcome:self.last_outcome.map(Cow::into_owned),map:MapStatus::default(),beliefs:Vec::new(),relationships:Vec::new(),inbox:self.inbox.into_owned(),
            commitments:self.commitments.into_owned(),opportunities:self.opportunities.into_owned(),failures:self.failures.into_owned(),battle:self.battle.map(Cow::into_owned)}
    }
    pub fn into_observation(self) -> Observation {
        let beliefs=self.beliefs.iter().collect();let relationships=self.relationships.iter().map(|relationship|relationship.into_status()).collect();
        Observation {protocol:self.protocol,run_end:self.run_end,time:self.time,me:self.me.into_status(true),mind:self.mind,
            here:self.here.into_owned(),last_outcome:self.last_outcome.map(Cow::into_owned),map:self.map.status(),beliefs,relationships,inbox:self.inbox.into_owned(),
            commitments:self.commitments.into_owned(),opportunities:self.opportunities.into_owned(),failures:self.failures.into_owned(),battle:self.battle.map(Cow::into_owned)}
    }
    pub fn set_opportunities(&mut self,opportunities:Vec<Opportunity>){self.opportunities=Cow::Owned(opportunities);}
    /// The minute it is, counted as the world counts it.
    fn now(&self)->SimTime {
        SimTime(self.time.day.checked_mul(a2_base::time::MINUTES_PER_DAY).expect("clock overflow").checked_add(self.time.minute_of_day).expect("clock overflow").checked_sub(a2_base::time::T0_MINUTE_OF_DAY).expect("clock precedes login"))
    }
    /// What the map shows, as the statements a person could make of it: that each place
    /// on it is there, and how long each way on it that they last saw open takes. Each is
    /// something seen and certain, as good now as the day it was walked.
    pub fn map_facts<'s>(&'s self,content:&'s Content)->impl Iterator<Item=BeliefStatus>+'s {
        self.map_outlines(content).map(|(kind,a,b,value)|self.map_fact(kind,a,b,value))
    }
    /// The kinds of statement a map makes, in the order `map_facts` gives them.
    pub fn map_kinds(&self,content:&Content)->[Option<FactKindId>;2] {
        use a2_content::runtime::FactName;
        [content.runtime.fact(FactName::LocationExists),content.runtime.fact(FactName::Route)]
    }
    /// `map_facts` in the same order, each as its kind, subject, argument and value alone: a map of many floors makes
    /// thousands of statements, and who wants the best few writes out only those, by `map_fact`.
    pub fn map_outlines<'s>(&'s self,content:&'s Content)->impl Iterator<Item=(FactKindId,u32,u32,i32)>+'s {
        self.map_kinds(content).into_iter().flatten().flat_map(move |kind|self.map_outlines_of(content,kind))
    }
    /// The statements of `map_outlines` of one kind.
    pub fn map_outlines_of<'s>(&'s self,content:&'s Content,kind:FactKindId)->impl Iterator<Item=(FactKindId,u32,u32,i32)>+'s {
        let [places,ways]=self.map_kinds(content).map(|held|held==Some(kind));
        let places=places.then(||self.map.shown().map(move |place|(kind,u32::from(place.0),0,1))).into_iter().flatten();
        let ways=ways.then(||self.map.ways().filter(|way|way.open).map(move |way|(kind,u32::from(way.from.0),u32::from(way.to.0),i32::from(way.minutes)))).into_iter().flatten();
        places.chain(ways)
    }
    /// One of `map_outlines` as the statement it is.
    pub fn map_fact(&self,kind:FactKindId,a:u32,b:u32,value:i32)->BeliefStatus {
        let now=self.now();
        BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind,a,b},value,confidence:Permille::ONE,source:BeliefSource::Observed,learned:now,last_confirmed:now,hops:0}
    }
    /// Everything the person could say, sell or write down: what their map shows, and then what they believe.
    pub fn knowledge<'s>(&'s self,content:&'s Content)->impl Iterator<Item=BeliefStatus>+'s {self.map_facts(content).chain(self.beliefs.iter())}
    /// `knowledge` of the kinds and confidences `keep` accepts, in the same order. Beliefs
    /// it refuses are never projected.
    pub fn knowledge_where<'s>(&'s self,content:&'s Content,keep:impl Fn(FactKindId,Permille)->bool+Copy+'s)->impl Iterator<Item=BeliefStatus>+'s {
        self.map_facts(content).filter(move |held|keep(held.fact.kind,held.confidence)).chain(self.beliefs.matching(keep))
    }
    /// What the person holds of one fact: what their map shows of it, or else what they believe.
    pub fn knowledge_of(&self,content:&Content,fact:&FactRef)->Option<BeliefStatus> {
        use a2_content::runtime::FactName;
        let now=self.now();
        let seen=|value:i32|BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:fact.clone(),value,confidence:Permille::ONE,source:BeliefSource::Observed,learned:now,last_confirmed:now,hops:0};
        let place=|raw:u32|u16::try_from(raw).ok().map(LocationId);
        match content.runtime.fact_name(fact.kind) {
            Some(FactName::LocationExists) if fact.b==0&&place(fact.a).is_some_and(|place|self.map.shows(place))=>return Some(seen(1)),
            Some(FactName::Route)=>if let Some(way)=place(fact.a).zip(place(fact.b)).and_then(|(a,b)|self.map.way(a,b)).filter(|way|way.open) {return Some(seen(i32::from(way.minutes)));},
            _=>{},
        }
        self.beliefs.of(fact)
    }
    /// The viewer's own value of `stat` over `base`, from the sheet and the conditions they
    /// see on themself. It is what the world would say of them.
    pub fn stat(&self,content:&Content,stat:a2_content::stats::Stat,base:i32)->i32 {
        crate::reckon::nerve_stat_of(content,self.me.sheet.traits().chain(self.me.leisure.lifestyle.iter().map(|held|(held.kind,held.level))).chain(self.me.whimsy.ways.iter().map(|held|(held.kind,held.level))),self.me.conditions.iter().map(|held|(held.kind,held.grade)),self.me.stress,stat,base)
    }
}

/// The person's own map, read where it is kept.
#[derive(Clone, Copy)]
pub struct MapView<'a> { source: MapProjection<'a> }
#[derive(Clone, Copy)]
enum MapProjection<'a> {
    Owned(&'a MapStatus),
    Borrowed { map: &'a crate::map::Map, content: &'a Content },
}
impl<'a> MapView<'a> {
    /// Whether they have stood in the place.
    pub fn been(&self, place: LocationId) -> bool {
        match self.source { MapProjection::Owned(status) => status.places.contains(&place), MapProjection::Borrowed { map, .. } => map.been(place) }
    }
    /// The places stood in, ascending.
    pub fn places(&self) -> impl Iterator<Item = LocationId> + 'a {
        let (owned, borrowed) = match self.source { MapProjection::Owned(status) => (status.places.as_slice(), None), MapProjection::Borrowed { map, .. } => (&[][..], Some(map)) };
        owned.iter().copied().chain(borrowed.into_iter().flat_map(|map| map.places()))
    }
    /// Every way on the map, open or barred when last seen, in the pack's order.
    pub fn ways(&self) -> impl Iterator<Item = MapWay> + 'a {
        let (owned, borrowed) = match self.source { MapProjection::Owned(status) => (status.ways.as_slice(), None), MapProjection::Borrowed { map, content } => (&[][..], Some((map, content))) };
        owned.iter().cloned().chain(borrowed.into_iter().flat_map(|(map, content)| map.ways().map(move |id| { let edge = &content.edges[id.index()]; MapWay { from: edge.from, to: edge.to, minutes: edge.minutes, open: !map.shut(id) } })))
    }
    /// The ways on the map that touch a place, open or barred when last seen, in the pack's order, if the view can read them there
    /// without going over the whole map.
    pub fn ways_at(&self, place: LocationId) -> Option<impl Iterator<Item = MapWay> + 'a> {
        let MapProjection::Borrowed { map, content } = self.source else { return None; };
        Some(content.runtime.edges_at(place, content.edges.len())?.iter().filter(|id| map.has_way(**id)).map(|id| &content.edges[id.index()])
            .map(|edge| MapWay { from: edge.from, to: edge.to, minutes: edge.minutes, open: !map.shut(edge.id) }))
    }
    /// The way between two places, if it is on the map.
    pub fn way(&self, a: LocationId, b: LocationId) -> Option<MapWay> {
        let joins = |way: &MapWay| way.from == a && way.to == b || way.from == b && way.to == a;
        // Only the ways that touch the one place are read where the pack lists them, in the pack's order as the whole map is.
        if let Some(mut touching) = self.ways_at(a) { return touching.find(joins); }
        self.ways().find(joins)
    }
    /// Whether the map shows that a place is there: stood in, or at an end of a way on it.
    pub fn shows(&self, place: LocationId) -> bool {
        match self.source { MapProjection::Owned(status) => status.places.contains(&place) || status.ways.iter().any(|way| way.from == place || way.to == place), MapProjection::Borrowed { map, .. } => map.shows(place) }
    }
    /// The places the map shows, ascending.
    pub fn shown(&self) -> impl Iterator<Item = LocationId> + 'a {
        let (owned, borrowed) = match self.source {
            MapProjection::Owned(status) => { let mut shown: Vec<_> = status.places.iter().copied().chain(status.ways.iter().flat_map(|way| [way.from, way.to])).collect(); shown.sort_unstable(); shown.dedup(); (shown, None) }
            MapProjection::Borrowed { map, .. } => (Vec::new(), Some(map)),
        };
        owned.into_iter().chain(borrowed.into_iter().flat_map(|map| map.shown()))
    }
    pub fn status(&self) -> MapStatus { MapStatus { places: self.places().collect(), ways: self.ways().collect() } }
}
impl std::fmt::Debug for MapView<'_> {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {self.status().fmt(formatter)}
}

/// How surely a stored belief is recalled by a mind that retrieves `retrieval_share` of what it holds.
#[inline]
fn recalled(confidence: Permille, retrieval_share: Permille) -> Permille {
    if retrieval_share == Permille::ONE { return confidence; }
    Permille::new(a2_base::fixed::mul_div(i64::from(confidence.get()),i64::from(retrieval_share.get()),1000) as i32)
}

/// The part of a belief a ranking reads, as `Beliefs::get` would give it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeliefOutline { pub fact: FactRef, pub value: i32, pub learned: SimTime, pub confidence: Permille }

#[derive(Clone, Copy)]
pub struct Beliefs<'a> { source: BeliefProjection<'a> }
#[derive(Clone, Copy)]
enum BeliefProjection<'a> {
    Owned(&'a [BeliefStatus]),
    Borrowed { beliefs: &'a [Belief], items: &'a [ItemInstance], retrieval_share:Permille },
}
impl Beliefs<'_> {
    /// Native state keeps facts in key order; owned observations retain their supplied order.
    pub fn of(&self, fact: &FactRef) -> Option<BeliefStatus> {
        let index = match self.source {
            BeliefProjection::Owned(beliefs) => beliefs.iter().position(|held| held.fact == *fact),
            BeliefProjection::Borrowed { beliefs, .. } => beliefs.binary_search_by_key(&crate::state::FactKey::from(fact), |held| held.key).ok(),
        }?;
        self.get(index)
    }

    pub fn outline_of(&self, fact: &FactRef) -> Option<BeliefOutline> {
        match self.source {
            BeliefProjection::Owned(beliefs) => beliefs.iter().find(|held| held.fact == *fact).map(|held| BeliefOutline { fact: held.fact.clone(), value: held.value, learned: held.learned, confidence: held.confidence }),
            BeliefProjection::Borrowed { beliefs, retrieval_share, .. } => beliefs.binary_search_by_key(&crate::state::FactKey::from(fact), |held| held.key).ok().map(|at| { let held = &beliefs[at]; BeliefOutline { fact: held.key.into(), value: held.value, learned: held.learned, confidence: recalled(held.confidence, retrieval_share) } }),
        }
    }

    pub fn any_outline_of(&self, fact: &FactRef, mut pred: impl FnMut(&BeliefOutline) -> bool) -> bool {
        match self.source {
            BeliefProjection::Owned(beliefs) => beliefs.iter().any(|held| held.fact == *fact && pred(&BeliefOutline { fact: held.fact.clone(), value: held.value, learned: held.learned, confidence: held.confidence })),
            BeliefProjection::Borrowed { beliefs, retrieval_share, .. } => beliefs.binary_search_by_key(&crate::state::FactKey::from(fact), |held| held.key).ok().is_some_and(|at| {
                let held = &beliefs[at];
                pred(&BeliefOutline { fact: held.key.into(), value: held.value, learned: held.learned, confidence: recalled(held.confidence, retrieval_share) })
            }),
        }
    }

    /// Native facts of one kind are contiguous in key order. Owned observations
    /// keep their supplied order, including duplicate keys.
    pub fn of_kind(&self, kind: FactKindId) -> impl DoubleEndedIterator<Item = BeliefStatus> + '_ {
        let (start, end) = match self.source {
            BeliefProjection::Owned(beliefs) => (0, beliefs.len()),
            BeliefProjection::Borrowed { beliefs, .. } => {
                let start = beliefs.partition_point(|held| held.key.kind < kind);
                let end = start + beliefs[start..].partition_point(|held| held.key.kind <= kind);
                (start, end)
            },
        };
        (start..end).filter(move |&index| match self.source {
            BeliefProjection::Owned(beliefs) => beliefs[index].fact.kind == kind,
            BeliefProjection::Borrowed { .. } => true,
        }).map(|index| self.get(index).expect("belief index is in bounds"))
    }

    #[inline]
    pub fn is_sorted_by_key(&self) -> bool {
        matches!(self.source, BeliefProjection::Borrowed { .. })
    }

    /// The facts of one kind about one subject (first argument `a`). Native facts of one
    /// subject are contiguous in key order, so only they are projected; owned
    /// observations are filtered in their supplied order, duplicates included.
    pub fn of_subject(&self, kind: FactKindId, a: u32) -> impl DoubleEndedIterator<Item = BeliefStatus> + '_ {
        let (start, end) = match self.source {
            BeliefProjection::Owned(beliefs) => (0, beliefs.len()),
            BeliefProjection::Borrowed { beliefs, .. } => {
                let start = beliefs.partition_point(|held| (held.key.kind, held.key.a) < (kind, a));
                let end = start + beliefs[start..].partition_point(|held| (held.key.kind, held.key.a) <= (kind, a));
                (start, end)
            },
        };
        (start..end).filter(move |&index| match self.source {
            BeliefProjection::Owned(beliefs) => beliefs[index].fact.kind == kind && beliefs[index].fact.a == a,
            BeliefProjection::Borrowed { .. } => true,
        }).map(|index| self.get(index).expect("belief index is in bounds"))
    }

    #[inline]
    pub fn get(&self, index: usize) -> Option<BeliefStatus> {
        match self.source {
            BeliefProjection::Owned(beliefs) => beliefs.get(index).cloned(),
            BeliefProjection::Borrowed { beliefs, items, retrieval_share } => {
                let belief = beliefs.get(index)?;
                let source = match belief.source {
                    Source::Observed => BeliefSource::Observed,
                    Source::Registry(location)=>BeliefSource::Registry {location},
                    Source::Told(player) => BeliefSource::Told { source: player },
                    // A printed book has no author among the people of the world: what was read in one was read with their own eyes.
                    Source::Book(item) => items[item.index()].author.map_or(BeliefSource::Observed, |author| BeliefSource::Guide { author, item }),
                };
                Some(BeliefStatus {retained_confidence:belief.confidence,evidence:belief.evidence.to_status(), fact: belief.key.into(), value: belief.value, confidence:recalled(belief.confidence, retrieval_share), source, learned: belief.learned, last_confirmed: belief.evidence.observed_at().unwrap_or(belief.learned), hops: belief.hops })
            }
        }
    }

    pub fn binary_search_by_key<K: Ord>(&self, key: &K, mut extract: impl FnMut(&BeliefStatus) -> K) -> Result<usize, usize> {
        let mut low = 0;
        let mut high = self.iter().len();
        while low < high {
            let middle = low + (high - low) / 2;
            match extract(&self.get(middle).expect("belief index is in bounds")).cmp(key) {
                std::cmp::Ordering::Less => low = middle + 1,
                std::cmp::Ordering::Greater => high = middle,
                std::cmp::Ordering::Equal => return Ok(middle),
            }
        }
        Err(low)
    }

    /// The beliefs whose kind and confidence (as `iter` would give it) `keep` accepts, in
    /// `iter` order. The test reads the stored fact before it is projected, so a scan
    /// that wants few of many beliefs projects only those.
    pub fn matching<'s>(&'s self, keep: impl Fn(FactKindId, Permille) -> bool + 's) -> impl Iterator<Item = BeliefStatus> + 's {
        let length = match self.source { BeliefProjection::Owned(beliefs) => beliefs.len(), BeliefProjection::Borrowed { beliefs, .. } => beliefs.len() };
        (0..length).filter(move |&index| match self.source {
            BeliefProjection::Owned(beliefs) => keep(beliefs[index].fact.kind, beliefs[index].confidence),
            BeliefProjection::Borrowed { beliefs, retrieval_share, .. } => keep(beliefs[index].key.kind, recalled(beliefs[index].confidence, retrieval_share)),
        }).map(|index| self.get(index).expect("belief index is in bounds"))
    }

    /// For each belief in `iter` order, its index for `get` and the outline of it a ranking
    /// reads: the fact, its value, when it was learned and how surely it is recalled. Nothing
    /// else is projected, so a reader that keeps a few of many projects only those.
    pub fn outlines(&self) -> impl Iterator<Item = (usize, BeliefOutline)> + '_ {
        let length = match self.source { BeliefProjection::Owned(beliefs) => beliefs.len(), BeliefProjection::Borrowed { beliefs, .. } => beliefs.len() };
        (0..length).map(move |index| (index, match self.source {
            BeliefProjection::Owned(beliefs) => { let held = &beliefs[index]; BeliefOutline { fact: held.fact.clone(), value: held.value, learned: held.learned, confidence: held.confidence } },
            BeliefProjection::Borrowed { beliefs, retrieval_share, .. } => { let held = &beliefs[index]; BeliefOutline { fact: held.key.into(), value: held.value, learned: held.learned, confidence: recalled(held.confidence, retrieval_share) } },
        }))
    }

    pub fn outlines_of_kind(&self, kind: FactKindId) -> impl DoubleEndedIterator<Item = BeliefOutline> + '_ {
        let (start, end) = match self.source {
            BeliefProjection::Owned(beliefs) => (0, beliefs.len()),
            BeliefProjection::Borrowed { beliefs, .. } => {
                let start = beliefs.partition_point(|held| held.key.kind < kind);
                let end = start + beliefs[start..].partition_point(|held| held.key.kind <= kind);
                (start, end)
            },
        };
        (start..end).filter_map(move |index| match self.source {
            BeliefProjection::Owned(beliefs) => { let held = &beliefs[index]; (held.fact.kind == kind).then(|| BeliefOutline { fact: held.fact.clone(), value: held.value, learned: held.learned, confidence: held.confidence }) },
            BeliefProjection::Borrowed { beliefs, retrieval_share, .. } => { let held = &beliefs[index]; Some(BeliefOutline { fact: held.key.into(), value: held.value, learned: held.learned, confidence: recalled(held.confidence, retrieval_share) }) },
        })
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = BeliefStatus> + ExactSizeIterator + '_ {
        let length = match self.source { BeliefProjection::Owned(beliefs) => beliefs.len(), BeliefProjection::Borrowed { beliefs, .. } => beliefs.len() };
        (0..length).map(|index| self.get(index).expect("belief index is in bounds"))
    }
}

#[derive(Clone, Copy)]
pub struct Relationships<'a> { source: RelationshipProjection<'a> }
#[derive(Clone, Copy)]
enum RelationshipProjection<'a> {
    Owned(&'a [RelationshipStatus]),
    Borrowed { relationships: &'a [Relationship], content: &'a Content, chronicle: &'a ChronicleLog },
}
impl<'a> Relationships<'a> {
    fn get(&self, index: usize) -> Option<RelationshipView<'a>> {
        Some(match self.source {
            RelationshipProjection::Owned(relationships) => {
                let relationship = relationships.get(index)?;
                RelationshipView {reliability:relationship.reliability,routine_kept:relationship.routine_kept,routine_broken:relationship.routine_broken, fights:relationship.fights, player: relationship.player, affinity: relationship.affinity, trust: relationship.trust, respect: relationship.respect, familiarity: relationship.familiarity, friend: relationship.friend, seen: relationship.seen, dead: relationship.dead, occupation: relationship.occupation, presumed: &relationship.presumed, answers: relationship.answers, memories: Memories { source: MemoryProjection::Owned(&relationship.memories) } }
            }
            RelationshipProjection::Borrowed { relationships, content, chronicle } => {
                let relationship = relationships.get(index)?;
                RelationshipView {reliability:relationship.reliability,routine_kept:relationship.routine_kept,routine_broken:relationship.routine_broken, fights:relationship.fights, player: (relationship.to), affinity: relationship.affinity.get(), trust: relationship.trust.get(), respect: i16::try_from(relationship.respect.get()).expect("respect fits"), familiarity: relationship.familiarity, friend: relationship.friend, seen: relationship.seen, dead: relationship.dead, occupation: relationship.occupation, presumed: &relationship.presumed, answers: relationship.answers, memories: Memories { source: MemoryProjection::Borrowed { memories: &relationship.memories, content, chronicle } } }
            }
        })
    }

    /// Borrowed world relationships are kept in player-ID order, so local decisions can
    /// find one edge without projecting every relationship.
    #[inline]
    pub fn with(&self, player: PlayerId) -> Option<RelationshipView<'a>> {
        let index = match self.source {
            RelationshipProjection::Owned(relationships) => relationships.iter().position(|edge| edge.player == player),
            RelationshipProjection::Borrowed { relationships, .. } => relationships.binary_search_by_key(&player, |edge| edge.to).ok(),
        }?;
        self.get(index)
    }

    pub fn is_friend(&self, player: PlayerId) -> bool {
        match self.source {
            RelationshipProjection::Owned(relationships) => relationships.iter().any(|edge| edge.player == player && edge.friend),
            RelationshipProjection::Borrowed { relationships, .. } => relationships.binary_search_by_key(&player, |edge| edge.to).ok()
                .is_some_and(|index| relationships[index].friend),
        }
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = RelationshipView<'a>> + ExactSizeIterator + '_ {
        let length = match self.source { RelationshipProjection::Owned(relationships) => relationships.len(), RelationshipProjection::Borrowed { relationships, .. } => relationships.len() };
        (0..length).map(|index| self.get(index).expect("relationship index is in bounds"))
    }
}

#[derive(Clone, Debug)]
pub struct RelationshipView<'a> {
    /// Information, craft, care and promise reliability; integrity remains trust.
    pub reliability:[i16;4],pub routine_kept:u16,pub routine_broken:u16,
    pub fights:u16,
    pub player: PlayerId,
    pub affinity: i16,
    pub trust: i16,
    pub respect: i16,
    pub familiarity: Permille,
    pub friend: bool,
    /// Where they were last seen or heard of, and when.
    pub seen: Option<Sighting>,
    /// Known to be dead.
    pub dead: bool,
    /// What they are held to do.
    pub occupation: Option<CareerId>,
    /// What the holder takes them to know, ascending by what.
    pub presumed: &'a [a2_protocol::Presumed],
    /// How they have answered the holder's proposals.
    pub answers: a2_protocol::Answers,
    pub memories: Memories<'a>,
}
impl RelationshipView<'_> {
    pub fn into_status(self) -> RelationshipStatus {
        RelationshipStatus {reliability:self.reliability,routine_kept:self.routine_kept,routine_broken:self.routine_broken, fights:self.fights, player: self.player, affinity: self.affinity, trust: self.trust, respect: self.respect, familiarity: self.familiarity, friend: self.friend, seen: self.seen, dead: self.dead, occupation: self.occupation, presumed: self.presumed.to_vec(), answers: self.answers, memories: self.memories.iter().map(|memory| MemoryStatus { kind: memory.kind.to_owned(), event: memory.event, time: memory.time, weight: memory.weight, text: memory.text.to_owned() }).collect() }
    }
}

#[derive(Clone, Copy)]
pub struct Memories<'a> { source: MemoryProjection<'a> }
#[derive(Clone, Copy)]
enum MemoryProjection<'a> {
    Owned(&'a [MemoryStatus]),
    Borrowed { memories: &'a [crate::state::Memory], content: &'a Content, chronicle: &'a ChronicleLog },
}
impl<'a> Memories<'a> {
    /// The weight of each memory, in the order `iter` gives them. It reads no event, so a
    /// reader that wants only how much the memories weigh does not visit the chronicle.
    pub fn weights(self) -> impl Iterator<Item = i16> + 'a {
        let (owned, borrowed) = match self.source { MemoryProjection::Owned(memories) => (memories, &[][..]), MemoryProjection::Borrowed { memories, .. } => (&[][..], memories) };
        owned.iter().map(|memory| memory.weight).chain(borrowed.iter().map(|memory| memory.magnitude))
    }
    fn class(self, index: usize) -> a2_content::runtime::MemoryClass {
        match self.source {
            MemoryProjection::Owned(memories) => a2_content::runtime::MemoryClass::from_name(&memories[index].kind),
            MemoryProjection::Borrowed { memories, content, .. } => content.runtime.memory_class(memories[index].kind),
        }
    }
    fn len(self) -> usize { match self.source { MemoryProjection::Owned(memories) => memories.len(), MemoryProjection::Borrowed { memories, .. } => memories.len() } }
    /// Whether any memory is of a class `keep` takes. It reads no event.
    pub fn any_class(self, keep: impl Fn(a2_content::runtime::MemoryClass) -> bool) -> bool { (0..self.len()).any(|index| keep(self.class(index))) }
    /// The name of each memory's kind and its event, in the order of `iter`, without reading the event.
    pub fn events(self) -> impl Iterator<Item = (&'a str, EventId)> + 'a {
        (0..self.len()).map(move |index| match self.source {
            MemoryProjection::Owned(memories) => (memories[index].kind.as_str(), memories[index].event),
            MemoryProjection::Borrowed { memories, content, .. } => (content.memory_kinds[memories[index].kind.index()].name.as_str(), memories[index].event),
        })
    }
    /// Those of `iter` whose class `keep` takes. Only their events are read.
    pub fn of_class(self, keep: impl Fn(a2_content::runtime::MemoryClass) -> bool + 'a) -> impl DoubleEndedIterator<Item = MemoryView<'a>> + 'a {
        (0..self.len()).filter(move |&index| keep(self.class(index))).map(move |index| self.get(index))
    }
    pub fn iter(self) -> impl DoubleEndedIterator<Item = MemoryView<'a>> + ExactSizeIterator + 'a { (0..self.len()).map(move |index| self.get(index)) }
    fn get(self, index: usize) -> MemoryView<'a> {
        match self.source {
            MemoryProjection::Owned(memories) => {
                let memory = &memories[index];
                MemoryView {class:a2_content::runtime::MemoryClass::from_name(&memory.kind), kind: &memory.kind, event: memory.event, time: memory.time, weight: memory.weight, text: &memory.text }
            }
            MemoryProjection::Borrowed { memories, content, chronicle } => {
                let memory = &memories[index];
                let kind = content.memory_kinds[memory.kind.index()].name.as_str();
                MemoryView {class:content.runtime.memory_class(memory.kind), kind, event: memory.event, time: chronicle.time_of(memory.event.index()).expect("relationship memory references a recorded event"), weight: memory.magnitude, text: kind }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MemoryView<'a> {
    pub class:a2_content::runtime::MemoryClass,
    pub kind: &'a str,
    pub event: EventId,
    pub time: SimTime,
    pub weight: i16,
    pub text: &'a str,
}

/// Inventory, skills and visited places are read in place; only projections
/// requiring resolution against other entities need owned backing.
#[derive(Clone, Debug)]
pub struct SelfView<'a> {
    pub romance:Cow<'a,RomanceStatus>,
    /// The person's incidents, read where they are kept, in key order.
    pub incidents:&'a [Incident],
    /// What the person makes of people from those incidents, read where it is kept, ascending by
    /// whom each impression is of and then by impression.
    pub impressions:&'a [a2_protocol::Impression],
    pub mark:Mark,
    pub fame_rung:FameRung, pub registry:Option<Cow<'a,RegistryStatus>>,
    pub group:Option<Cow<'a,a2_protocol::GroupStatus>>,
    pub id: PlayerId,
    pub gender: a2_base::Gender,
    pub name: Cow<'a,str>,
    pub alive: bool,
    pub level: u8,
    pub xp: u32,
    pub xp_next: u32,
    pub hp: u32,
    pub hp_max: u32,
    pub fatigue: u16,
    pub col: u32,
    pub knowledge_sales_this_week: u32,
    pub location: LocationId,
    pub explored_locations: &'a [LocationId],
    pub weapon: Option<EquipmentStatus>,
    pub armor: ArmorStatus,
    pub injuries: Cow<'a,[InjuryStatus]>,
    pub nerve:Cow<'a,a2_protocol::NerveStatus>,
    pub stress: u16,
    pub stress_shaken: u16,
    pub conditions: Cow<'a,[ConditionStatus]>,
    pub habits: Cow<'a,[HabitStatus]>,
    pub sheet: SheetView<'a>,
    pub skills: Skills<'a>,
    pub inventory: Inventory<'a>,
    pub quests: Cow<'a,[QuestStatus]>,
    pub party: Option<Cow<'a,PartyStatus>>,
    pub raid: Option<Cow<'a,RaidStatus>>,
    pub policy: Policy,
    pub making: Cow<'a,MakingStatus>,
    pub larder: Cow<'a,LarderStatus>,
    pub pack: Cow<'a,PackStatus>,
    pub home: Option<Cow<'a,HomeStatus>>,
    pub heir: Option<PlayerId>,
    pub leisure: Cow<'a,LeisureStatus>,
    pub medicine: a2_protocol::MedicineStatus,
    pub whimsy: Cow<'a,a2_protocol::WhimsyStatus>,
    pub counter: Option<Cow<'a,a2_protocol::CounterStatus>>,
    pub keeps: Option<Cow<'a,a2_protocol::KeptTavern>>,
}
impl<'a> SelfView<'a> {
    fn from_observation(status:&'a SelfStatus)->Self {
        Self {counter:status.counter.as_ref().map(Cow::Borrowed),mark:status.mark,romance:Cow::Borrowed(&status.romance),incidents:&status.incidents,impressions:&status.impressions,nerve:Cow::Borrowed(&status.nerve),fame_rung:status.fame_rung,registry:status.registry.as_ref().map(Cow::Borrowed),whimsy:Cow::Borrowed(&status.whimsy),keeps:status.keeps.as_ref().map(Cow::Borrowed),group:status.group.as_ref().map(Cow::Borrowed),medicine:status.medicine.clone(),making:Cow::Borrowed(&status.making),larder:Cow::Borrowed(&status.larder),pack:Cow::Borrowed(&status.pack),home:status.home.as_ref().map(Cow::Borrowed),heir:status.heir,leisure:Cow::Borrowed(&status.leisure),id:status.id,gender:status.gender,alive:status.alive,level:status.level,xp:status.xp,xp_next:status.xp_next,hp:status.hp,hp_max:status.hp_max,fatigue:status.fatigue,col:status.col,knowledge_sales_this_week:status.knowledge_sales_this_week,location:status.location,stress:status.stress,stress_shaken:status.stress_shaken,conditions:Cow::Borrowed(&status.conditions),habits:Cow::Borrowed(&status.habits),sheet:SheetView {source:SheetProjection::Owned(&status.sheet)},name:Cow::Borrowed(&status.name),weapon:status.weapon.clone(),armor:status.armor.clone(),injuries:Cow::Borrowed(&status.injuries),quests:Cow::Borrowed(&status.quests),party:status.party.as_ref().map(Cow::Borrowed),raid:status.raid.as_ref().map(Cow::Borrowed),policy:status.policy.clone(),
            skills:Skills {source:SkillProjection::Owned(&status.skills)},inventory:Inventory {source:InventoryProjection::Owned(&status.inventory)},explored_locations:&status.explored_locations}
    }
    fn borrowed(status:SelfStatus,player:Own<'a>,content:&'a Content,items:&'a [ItemInstance])->Self {
        let SelfStatus {mark,romance,incidents,impressions,nerve,fame_rung,registry,group,id,gender,name,alive,level,xp,xp_next,hp,hp_max,fatigue,col,knowledge_sales_this_week,location,explored_locations,weapon,armor,injuries,stress,stress_shaken,conditions,habits,sheet,skills,inventory,quests,party,raid,policy,making,larder,pack,home,heir,leisure,medicine,whimsy,counter,keeps}=status;
        let _=(name,inventory,skills,explored_locations,sheet,incidents,impressions);
        Self {counter:counter.map(Cow::Owned),mark,romance:Cow::Owned(romance),incidents:player.incidents,impressions:player.impressions,nerve:Cow::Owned(nerve),fame_rung,registry:registry.map(Cow::Owned),whimsy:Cow::Owned(whimsy),keeps:keeps.map(Cow::Owned),group:group.map(Cow::Owned),medicine,making:Cow::Owned(making),larder:Cow::Owned(larder),pack:Cow::Owned(pack),home:home.map(Cow::Owned),heir,leisure:Cow::Owned(leisure),id,gender,alive,level,xp,xp_next,hp,hp_max,fatigue,col,knowledge_sales_this_week,location,stress,stress_shaken,conditions:Cow::Owned(conditions),habits:Cow::Owned(habits),sheet:SheetView::of(player.sheet),name:Cow::Borrowed(&content.names[player.name.index()]),weapon,armor,injuries:Cow::Owned(injuries),quests:Cow::Owned(quests),party:party.map(Cow::Owned),raid:raid.map(Cow::Owned),policy,
            skills:Skills {source:SkillProjection::Borrowed {slots:player.slots,proficiency:player.proficiency}},inventory:Inventory {source:InventoryProjection::Borrowed {stacks:player.inventory,unique:player.unique_items,items}},explored_locations:player.explored_locations}
    }
    fn borrowed_projection(status:&'a SelfStatus,player:Own<'a>,content:&'a Content,items:&'a [ItemInstance])->Self {
        let mut view=Self::from_observation(status);
        view.name=Cow::Borrowed(&content.names[player.name.index()]);
        view.sheet=SheetView::of(player.sheet);
        view.skills=Skills {source:SkillProjection::Borrowed {slots:player.slots,proficiency:player.proficiency}};
        view.inventory=Inventory {source:InventoryProjection::Borrowed {stacks:player.inventory,unique:player.unique_items,items}};
        view.explored_locations=player.explored_locations;
        view.incidents=player.incidents;
        view.impressions=player.impressions;
        view
    }
    fn into_status(self,retain:bool)->SelfStatus {
        SelfStatus {counter:self.counter.map(Cow::into_owned),mark:self.mark,romance:self.romance.into_owned(),incidents:if retain {self.incidents.to_vec()}else{Vec::new()},impressions:if retain {self.impressions.to_vec()}else{Vec::new()},fame_rung:self.fame_rung,registry:self.registry.map(Cow::into_owned),whimsy:self.whimsy.into_owned(),keeps:self.keeps.map(Cow::into_owned),group:self.group.map(Cow::into_owned),nerve:self.nerve.into_owned(),medicine:self.medicine,making:self.making.into_owned(),larder:self.larder.into_owned(),pack:self.pack.into_owned(),home:self.home.map(Cow::into_owned),heir:self.heir,leisure:self.leisure.into_owned(),id:self.id,gender:self.gender,alive:self.alive,level:self.level,xp:self.xp,xp_next:self.xp_next,hp:self.hp,hp_max:self.hp_max,fatigue:self.fatigue,col:self.col,knowledge_sales_this_week:self.knowledge_sales_this_week,location:self.location,stress:self.stress,stress_shaken:self.stress_shaken,conditions:self.conditions.into_owned(),habits:self.habits.into_owned(),sheet:self.sheet.status(retain),name:if retain {self.name.into_owned()}else{String::new()},weapon:self.weapon,armor:self.armor,injuries:self.injuries.into_owned(),quests:self.quests.into_owned(),party:self.party.map(Cow::into_owned),raid:self.raid.map(Cow::into_owned),policy:self.policy,
            inventory:if retain {self.inventory.iter().collect()}else{Vec::new()},skills:if retain {self.skills.iter().collect()}else{Vec::new()},explored_locations:if retain {self.explored_locations.to_vec()}else{Vec::new()}}
    }
}

/// The person's own sheet, read where it is kept.
#[derive(Clone, Copy)]
pub struct SheetView<'a> { source: SheetProjection<'a> }
#[derive(Clone, Copy)]
enum SheetProjection<'a> {
    Owned(&'a SheetStatus),
    Borrowed(&'a a2_content::sheet::Sheet),
}
impl<'a> SheetView<'a> {
    pub fn of(sheet:&'a a2_content::sheet::Sheet)->Self {Self {source:SheetProjection::Borrowed(sheet)}}
    pub fn background(&self)->BackgroundId {match self.source {SheetProjection::Owned(sheet)=>sheet.background,SheetProjection::Borrowed(sheet)=>sheet.background}}
    pub fn age(&self)->u8 {match self.source {SheetProjection::Owned(sheet)=>sheet.age,SheetProjection::Borrowed(sheet)=>sheet.age}}
    pub fn comfort_food(&self)->ComfortFoodId {match self.source {SheetProjection::Owned(sheet)=>sheet.comfort_food,SheetProjection::Borrowed(sheet)=>sheet.comfort_food}}
    pub fn budget(&self)->u8 {match self.source {SheetProjection::Owned(sheet)=>sheet.budget,SheetProjection::Borrowed(sheet)=>sheet.budget}}
    /// Every trait held that is not a temperament axis, with its level, ascending by trait.
    pub fn traits(&self)->impl Iterator<Item=(TraitId,u8)>+Clone+'a {
        let (owned,borrowed)=match self.source {SheetProjection::Owned(sheet)=>(sheet.traits.as_slice(),&[][..]),SheetProjection::Borrowed(sheet)=>(&[][..],sheet.traits.as_slice())};
        owned.iter().map(|held|(held.kind,held.level)).chain(borrowed.iter().copied())
    }
    /// The sheet as a controller is told it. Without `traits` it is only the part that needs nothing allocated.
    pub fn status(&self,traits:bool)->SheetStatus {
        SheetStatus {background:self.background(),age:self.age(),comfort_food:self.comfort_food(),budget:self.budget(),traits:if traits {self.traits().map(|(kind,level)|SheetTrait {kind,level}).collect()}else{Vec::new()}}
    }
}
impl std::fmt::Debug for SheetView<'_> {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {self.status(true).fmt(formatter)}
}

#[derive(Clone, Copy)]
pub struct Inventory<'a> { source: InventoryProjection<'a> }
#[derive(Clone, Copy)]
enum InventoryProjection<'a> {
    Owned(&'a [InventoryEntry]),
    Borrowed { stacks: &'a std::collections::BTreeMap<ItemKindId,u16>, unique: &'a [ItemId], items: &'a [ItemInstance] },
}
impl Inventory<'_> {
    /// How many of a kind the person carries as a stack.
    pub fn stacks(&self, kind: ItemKindId) -> u32 {
        match self.source {
            InventoryProjection::Owned(entries)=>entries.iter().filter(|entry|entry.item.is_none()&&entry.kind==kind).map(|entry|u32::from(entry.qty)).sum(),
            InventoryProjection::Borrowed {stacks,..}=>u32::from(stacks.get(&kind).copied().unwrap_or(0)),
        }
    }
    /// The kinds carried as stacks with how many of each, a kind perhaps more than once.
    pub fn stack_counts(&self) -> impl Iterator<Item = (ItemKindId, u16)> + '_ {
        let (owned, borrowed) = match self.source {
            InventoryProjection::Owned(entries) => (Some(entries), None),
            InventoryProjection::Borrowed {stacks,..} => (None, Some(stacks)),
        };
        owned.into_iter().flatten().filter(|entry| entry.item.is_none()).map(|entry| (entry.kind, entry.qty))
            .chain(borrowed.into_iter().flatten().map(|(kind, qty)| (*kind, *qty)))
    }
    /// Iterates only unique item instances, skipping stackable item kinds on borrowed views.
    pub fn unique_iter(&self) -> impl Iterator<Item = InventoryEntry> + '_ {
        let mut cursor = 0;
        std::iter::from_fn(move || match self.source {
            InventoryProjection::Owned(entries) => {
                while let Some(entry) = entries.get(cursor) {
                    cursor += 1;
                    if entry.item.is_some() { return Some(entry.clone()); }
                }
                None
            }
            InventoryProjection::Borrowed { unique, items, .. } => {
                let id = *unique.get(cursor)?;
                cursor += 1;
                let item = &items[id.index()];
                Some(InventoryEntry { item: Some(id), kind: item.kind, qty: 1, plus: item.plus, durability: item.durability, grade: item.grade })
            }
        })
    }
    pub fn iter(&self) -> impl Iterator<Item = InventoryEntry> + '_ {
        let mut cursor=0;
        let mut stacks=match self.source {InventoryProjection::Borrowed {stacks,..}=>Some(stacks.iter()),_=>None};
        std::iter::from_fn(move ||match self.source {
            InventoryProjection::Owned(entries)=>{let entry=entries.get(cursor)?.clone();cursor+=1;Some(entry)},
            InventoryProjection::Borrowed {unique,items,..}=>{
                if let Some((&kind,&qty))=stacks.as_mut().expect("borrowed inventory has stacks").next(){return Some(InventoryEntry {item:None,kind,qty,plus:0,durability:0,grade:0});}
                let id=*unique.get(cursor)?;cursor+=1;let item=&items[id.index()];
                Some(InventoryEntry {item:Some(id),kind:item.kind,qty:1,plus:item.plus,durability:item.durability,grade:item.grade})
            }
        })
    }
}

#[derive(Clone, Copy)]
pub struct Skills<'a> { source: SkillProjection<'a> }
#[derive(Clone, Copy)]
enum SkillProjection<'a> {
    Owned(&'a [SkillStatus]),
    Borrowed {slots:&'a [Option<SkillId>;3],proficiency:&'a std::collections::BTreeMap<SkillId,Permille>},
}
impl Skills<'_> {
    pub fn iter(&self) -> impl Iterator<Item = SkillStatus> + '_ {
        let length=match self.source {SkillProjection::Owned(skills)=>skills.len(),SkillProjection::Borrowed {slots,..}=>slots.len()};
        (0..length).filter_map(|slot|match self.source {
            SkillProjection::Owned(skills)=>Some(skills[slot].clone()),
            SkillProjection::Borrowed {slots,proficiency}=>slots[slot].map(|skill|SkillStatus {slot:u8::try_from(slot).expect("slot fits"),skill,proficiency:proficiency[&skill]}),
        })
    }
}

impl std::fmt::Debug for Beliefs<'_> {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {formatter.debug_list().entries(self.iter()).finish()}
}

impl std::fmt::Debug for Relationships<'_> {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {formatter.debug_list().entries(self.iter()).finish()}
}

impl std::fmt::Debug for Memories<'_> {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {formatter.debug_list().entries(self.iter()).finish()}
}

impl std::fmt::Debug for Inventory<'_> {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {formatter.debug_list().entries(self.iter()).finish()}
}

impl std::fmt::Debug for Skills<'_> {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {formatter.debug_list().entries(self.iter()).finish()}
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Belief, FactKey, Source};

    fn belief(kind: u16, a: u32, b: u32, confidence: i32) -> Belief {
        Belief {learned_event:None, evidence: Default::default(), key: FactKey { kind: FactKindId(kind), a, b }, value: 1, confidence: Permille::new(confidence), source: Source::Observed, hops: 0, learned: SimTime::ZERO, contested: false }
    }

    #[test]
    fn narrowed_belief_scans_answer_as_a_full_scan_would() {
        let held = vec![belief(0, 1, 0, 900), belief(1, 1, 0, 900), belief(1, 1, 3, 400), belief(1, 2, 0, 900), belief(2, 1, 0, 900)];
        // Half of what is held is recalled: 400 is remembered as 200 and falls below the bar.
        let borrowed = Beliefs { source: BeliefProjection::Borrowed { beliefs: &held, items: &[], retrieval_share: Permille::new(500) } };
        let statuses: Vec<_> = borrowed.iter().collect();
        let owned = Beliefs { source: BeliefProjection::Owned(&statuses) };
        let keep = |kind: FactKindId, confidence: Permille| kind == FactKindId(1) && confidence.get() >= 300;
        for view in [borrowed, owned] {
            let all: Vec<_> = view.iter().collect();
            for (kind, a) in [(0, 1), (1, 1), (1, 2), (1, 3), (3, 0)] {
                let expected: Vec<_> = all.iter().filter(|held| held.fact.kind == FactKindId(kind) && held.fact.a == a).cloned().collect();
                assert_eq!(view.of_subject(FactKindId(kind), a).collect::<Vec<_>>(), expected);
            }
            let expected: Vec<_> = all.iter().filter(|held| keep(held.fact.kind, held.confidence)).cloned().collect();
            assert_eq!(expected.len(), 2);
            assert_eq!(view.matching(keep).collect::<Vec<_>>(), expected);
            for (index, outline) in view.outlines() {
                let held = view.get(index).unwrap();
                assert_eq!(outline, BeliefOutline { fact: held.fact, value: held.value, learned: held.learned, confidence: held.confidence });
            }
        }
    }
}

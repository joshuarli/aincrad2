//! What a person has heard of the realm: the part of their own beliefs that is news. It may be late or wrong, and
//! what has not reached them is not in it.
use serde::{Deserialize,Serialize};
use a2_base::{ids::*,SimTime};
use a2_content::{Content,runtime::FactName};
use a2_protocol::{BeliefSource,BeliefStatus,Observation};

/// When something reached the person, how sure of it they are in permille, and from whom they have it.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Hearing {pub learned:SimTime,pub confidence:u16,pub source:BeliefSource}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum News {
    /// The furthest boss they are sure enough has fallen to plan on it, and the one they take to bar the way now.
    Front {fallen:Option<(BossId,Hearing)>,standing:Option<BossId>},
    /// A raid called for a time still to come.
    Raid {boss:BossId,caller:PlayerId,at:Option<LocationId>,starts:SimTime,heard:Hearing},
    /// A company up to `level` was driven back by a boss they take to be standing.
    TurnedBack {boss:BossId,level:u16,heard:Hearing},
    /// Someone they knew is dead.
    Death {person:PlayerId},
}

fn hearing(belief:&BeliefStatus)->Hearing {Hearing {learned:belief.learned,confidence:u16::try_from(belief.confidence.get()).expect("confidence fits"),source:belief.source.clone()}}

/// The front first, then raids by when they start, then bosses that turned people back, then the dead they knew.
pub fn news(view:&Observation,content:&Content,now:SimTime)->Vec<News> {
    let held=|name:FactName|{let kind=content.runtime.fact(name);view.beliefs.iter().filter(move |belief|Some(belief.fact.kind)==kind)};
    let boss=|belief:&BeliefStatus|u16::try_from(belief.fact.a).ok().map(BossId).filter(|boss|boss.index()<content.bosses.len());
    let rank=|boss:BossId|content.runtime.front_rank(&content.bosses[boss.index()]);
    let fallen=held(FactName::BossFallen).filter(|belief|belief.value!=0&&belief.confidence.get()>=content.tuning.assumption_confidence).filter_map(|belief|Some((boss(belief)?,belief))).max_by_key(|(boss,_)|rank(*boss));
    let standing=|id:BossId|fallen.as_ref().is_none_or(|(furthest,_)|rank(id)>rank(*furthest));
    let mut told=vec![News::Front {standing:content.runtime.boss_order().iter().copied().find(|id|standing(*id)),fallen:fallen.as_ref().map(|(id,belief)|(*id,hearing(belief)))}];
    let mut raids:Vec<_>=held(FactName::RaidMeeting).filter_map(|belief|{
        let (boss,starts)=(boss(belief)?,SimTime(u32::try_from(belief.value).ok()?));
        let at=held(FactName::RaidMeetingLocation).find(|place|(place.fact.a,place.fact.b)==(belief.fact.a,belief.fact.b)).and_then(|place|u16::try_from(place.value).ok()).map(LocationId);
        (standing(boss)&&starts>now).then(||(starts,News::Raid {boss,caller:PlayerId(belief.fact.b),at,starts,heard:hearing(belief)}))
    }).collect();
    raids.sort_by_key(|(starts,_)|*starts);told.extend(raids.into_iter().map(|(_,raid)|raid));
    told.extend(held(FactName::BossTurnedBack).filter_map(|belief|{let boss=boss(belief).filter(|boss|standing(*boss))?;Some(News::TurnedBack {boss,level:u16::try_from(belief.value).ok()?,heard:hearing(belief)})}));
    told.extend(view.relationships.iter().filter(|known|known.dead).map(|known|News::Death {person:known.player}));
    told
}

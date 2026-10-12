//! The run of play is read from recorded deeds; narration never supplies a swing.
use a2_battle::{ActorId, SideId};
use a2_battle::record::{Event, EventKind};
use a2_battle::tempo::{Meeting, TideBand};
use serde::{Deserialize, Serialize};
use crate::reading::Source;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Shape { WireToWire, Comeback, Collapse, SeeSaw, Grind, Rout, Ambush }
impl Shape {
    pub fn words(self) -> &'static str { match self { Self::WireToWire => "wire to wire", Self::Comeback => "comeback", Self::Collapse => "collapse", Self::SeeSaw => "see-saw", Self::Grind => "grind", Self::Rout => "rout", Self::Ambush => "ambush" } }
}

pub fn tide_before(source: Source<'_>, position: usize) -> i32 {
    source.log.events[..position.min(source.log.events.len())].iter().rev().find_map(|event| match event.kind { EventKind::TideChanged { to, .. } => Some(to), _ => None }).unwrap_or(0)
}
/// `tide_before` for every position of the log from the first through one past the last: where a reading asks for the
/// tide at each of its beats it reads the log once, not back from each.
pub fn tides_before(source: Source<'_>) -> Vec<i32> {
    let mut table = Vec::with_capacity(source.log.events.len() + 1);
    let mut tide = 0;
    table.push(tide);
    for event in &source.log.events {
        if let EventKind::TideChanged { to, .. } = event.kind { tide = to; }
        table.push(tide);
    }
    table
}
pub fn band(source: Source<'_>, actor: Option<ActorId>, position: usize) -> TideBand {
    band_of(source, tide_before(source, position), actor.and_then(|actor| source.side(actor)))
}
/// The band a tide is in for the side given, the tide being read as the first side sees it.
pub fn band_of(source: Source<'_>, tide: i32, side: Option<SideId>) -> TideBand {
    TideBand::read(if side == Some(SideId(1)) { -tide } else { tide }, &source.pack.rules)
}
pub fn turned(source: Source<'_>, event: &Event) -> bool {
    matches!(event.kind, EventKind::TideChanged { from, to, by: Some(_), .. } if TideBand::read(from, &source.pack.rules) != TideBand::read(to, &source.pack.rules))
}
pub fn turns(source: Source<'_>) -> usize {
    let mut direction=0; let mut turns=0;
    for event in &source.log.events {
        if let EventKind::TideChanged {to,..}=event.kind {
            let next=match TideBand::read(to,&source.pack.rules) {TideBand::BackFoot | TideBand::Routed=>-1,TideBand::Pressing | TideBand::Surging=>1,TideBand::Even=>continue};
            if direction!=0 && direction!=next {turns+=1;}
            direction=next;
        }
    }
    turns
}

/// Shape precedence keeps the specific ending ahead of an ordinary sustained lead.
/// A reversal counts only when the tide reaches the opposing band, beyond even.
/// Comeback and collapse name the first principal side's course; a single reversal
/// otherwise has both readings at once.
pub fn shape(source: Source<'_>) -> Shape {
    let winner = source.log.events.iter().find_map(|event| match event.kind { EventKind::SideResolved { side, result: a2_battle::SideResult::Won } => Some(side), _ => None });
    let mut first = None; let mut last = None; let mut reversals = 0;
    // What each side has taken so far, and how far the first side trailed or led at the worst and best of it.
    let mut taken = [0i64; 2];
    let (mut trailed, mut led) = (0i64, 0i64);
    for event in &source.log.events {
        match event.kind {
            EventKind::TideChanged { to, .. } => {
                let direction = match TideBand::read(to, &source.pack.rules) { TideBand::Pressing | TideBand::Surging => 1, TideBand::BackFoot | TideBand::Routed => -1, TideBand::Even => continue };
                first.get_or_insert(direction);
                if last.is_some_and(|last| last != direction) { reversals += 1; }
                last = Some(direction);
            }
            EventKind::DamageApplied { target, vitality, .. } if vitality > 0 => {
                if let Some(side) = source.side(target) { taken[side.index().min(1)] += i64::from(vitality); }
                let lead = taken[1] - taken[0];
                trailed = trailed.min(lead);
                led = led.max(lead);
            }
            _ => {}
        }
    }
    if reversals >= 3 { return Shape::SeeSaw; }
    let winning_direction = winner.map(|side| if side == SideId(0) { 1 } else { -1 });
    // A comeback was behind by a real share of what the first side finally took; a rout is a flight of the side that lost.
    // A log with no damage in it has only the tide to go by.
    let behind = taken == [0, 0] || -trailed * 3 >= taken[1];
    let ahead = taken == [0, 0] || led * 3 >= taken[0];
    if first == Some(-1) && winner == Some(SideId(0)) && behind { return Shape::Comeback; }
    if first == Some(1) && winner == Some(SideId(1)) && ahead { return Shape::Collapse; }
    if source.log.events.iter().any(|event| matches!(event.kind, EventKind::Routed { actor } if winner.is_none() || source.side(actor) != winner)) { return Shape::Rout; }
    if source.log.events.iter().any(|event| matches!(event.kind, EventKind::Opening { kind: Meeting::Ambush(_), .. })) { return Shape::Ambush; }
    // A side that took a third of what it gave or less was never in it, whichever way the tide first ran.
    let (won, lost) = match winner { Some(SideId(0)) => (taken[0], taken[1]), Some(_) => (taken[1], taken[0]), None => (0, 0) };
    let dominated = lost > 0 && won * 3 <= lost;
    if (first.is_some() && first == winning_direction && reversals == 0) || dominated { Shape::WireToWire } else { Shape::Grind }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_battle::{BattlePack, EventId, Setup};
    use a2_battle::record::Log;
    use crate::{Dossier, NarrationPack};

    fn read(course:&[i32],winner:u8,routed:bool,ambushed:bool)->(Shape,usize) {
        let mut pack=BattlePack::default();
        pack.rules.tempo_tide_bound=100;pack.rules.tempo_tide_pressing=20;pack.rules.tempo_tide_surging=80;
        let setup=Setup {opening:None,seed:1,limits:a2_battle::Limits {max_events:100,max_ticks:100},arena:Default::default(),sides:vec![],combatants:vec![],script:vec![]};
        let mut events=Vec::new();let mut previous=0;
        for &value in course {events.push(Event {id:EventId(events.len() as u32),tick:events.len() as u32,cause:None,kind:EventKind::TideChanged {from:previous,to:value,by:Some(ActorId(0))}});previous=value;}
        if routed {events.push(Event {id:EventId(events.len() as u32),tick:10,cause:None,kind:EventKind::Routed {actor:ActorId(1)}});}
        if ambushed {events.push(Event {id:EventId(events.len() as u32),tick:10,cause:None,kind:EventKind::Opening {kind:Meeting::Ambush(1),distance:1,notice:[0,0],parts:[a2_battle::tempo::NoticeParts {watch:0,stealth:0,approach:0,hidden:0,ground:0,perturbation:0,margin:0};2],approaches:[a2_battle::tempo::Approach::Arrayed;2]}});}
        events.push(Event {id:EventId(events.len() as u32),tick:10,cause:None,kind:EventKind::SideResolved {side:SideId(winner),result:a2_battle::SideResult::Won}});
        let log=Log {audiences:Vec::new(),events};let text=NarrationPack::default();let dossier=Dossier::default();
        let source=Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None};
        (shape(source),turns(source))
    }

    #[test]
    fn the_tide_before_each_position_is_read_once_for_all_of_them() {
        let mut pack=BattlePack::default();
        pack.rules.tempo_tide_bound=100;pack.rules.tempo_tide_pressing=20;pack.rules.tempo_tide_surging=80;
        let setup=Setup {opening:None,seed:1,limits:a2_battle::Limits {max_events:100,max_ticks:100},arena:Default::default(),sides:vec![],combatants:vec![],script:vec![]};
        let mut events=Vec::new();let mut previous=0;
        for (at,value) in [30,30,-10,80,0].into_iter().enumerate() {
            events.push(Event {id:EventId(events.len() as u32),tick:at as u32,cause:None,kind:EventKind::TideChanged {from:previous,to:value,by:Some(ActorId(0))}});previous=value;
            events.push(Event {id:EventId(events.len() as u32),tick:at as u32,cause:None,kind:EventKind::Routed {actor:ActorId(1)}});
        }
        let log=Log {audiences:Vec::new(),events};let text=NarrationPack::default();let dossier=Dossier::default();
        let source=Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None};
        let table=tides_before(source);
        assert_eq!(table.len(),log.events.len()+1);
        for position in 0..=log.events.len()+2 {assert_eq!(table[position.min(log.events.len())],tide_before(source,position),"position {position}");}
    }

    #[test]
    fn fight_shapes_use_the_first_sides_course_and_count_reversals_across_even() {
        assert_eq!(read(&[30,80],0,false,false).0,Shape::WireToWire);
        assert_eq!(read(&[-30,0,30],0,false,false),(Shape::Comeback,1));
        assert_eq!(read(&[30,0,-30],1,false,false),(Shape::Collapse,1));
        assert_eq!(read(&[30,-30,30,-30],1,false,false),(Shape::SeeSaw,3));
        assert_eq!(read(&[3,-3,0],0,false,false).0,Shape::Grind);
        assert_eq!(read(&[30],0,true,false).0,Shape::Rout);
        assert_eq!(read(&[-30],1,false,true).0,Shape::Ambush);
        assert_eq!(read(&[20,80,30,0],0,false,false).1,0,"settling and pressure within one side's lead are not reversals");
    }
}

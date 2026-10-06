//! Where it happened: a floor laid out as a schematic from the pack's places and ways,
//! what each place held at the world's moment and over the run, and where people were
//! week by week. The layout is a reading of the pack alone, so a floor is drawn the same
//! at every moment; the figures are read from the world and its chronicle. Nothing is
//! resolved again.
use std::collections::BTreeMap;
use a2_base::{SimTime,ids::{EventId,LocationId,PlayerId}};
use a2_content::{Content,EdgeDef,FloorDef,LocationKind,Opens,runtime::{ChronicleName,FactName}};
use a2_sim::World;
use a2_sim::state::{FactKey,Life};
use crate::timeline::Stay;

/// Whether a way can be walked at the world's moment: from the start, once its boss has
/// fallen, or once anyone has stood on the floor it leads to.
pub fn way_open(world:&World,content:&Content,edge:&EdgeDef)->bool {
    match edge.opens {
        Opens::Always=>true,
        Opens::Fallen(boss)=>world.bosses[boss.index()].fallen.is_some(),
        Opens::Reached(floor)=>content.floors.iter().zip(&world.floors).any(|(def,state)|def.number==floor&&state.reached.is_some()),
    }
}

/// Where one place stands on its floor's schematic: a column counted from the left and a
/// slot in it. The places a floor is walked over fill the columns in the order they are
/// reached from its first town, top to bottom; its labyrinth and boss room are one
/// column at the right, counted from the foot up.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Spot {pub place:LocationId,pub column:u32,pub slot:u32,
    /// How many places share the column.
    pub of:u32,
    /// Whether the column is the labyrinth's, which is read from the foot up.
    pub deep:bool}
/// A floor as a schematic: where each of its places stands, and how many columns there are.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Layout {pub floor:u8,pub spots:Vec<Spot>,pub columns:u32}
impl Layout {
    pub fn spot(&self,place:LocationId)->Option<&Spot> {self.spots.iter().find(|spot|spot.place==place)}
}
pub fn layout(content:&Content,floor:&FloorDef)->Layout {
    let places:Vec<LocationId>=floor.locations.iter().copied().filter(|place|!content.is_retired(*place)).collect();
    let kind=|place:LocationId|content.locations[place.index()].kind;
    let deep=|place:LocationId|matches!(kind(place),LocationKind::Labyrinth|LocationKind::Boss);
    let joined=|a:LocationId,b:LocationId|content.edges.iter().any(|edge|!content.is_retired(edge.id)&&((edge.from==a&&edge.to==b)||(edge.from==b&&edge.to==a)));
    // How many ways each place is from the floor's first town, and by which place it is reached.
    let entry=places.iter().copied().find(|place|kind(*place)==LocationKind::Town).or_else(||places.first().copied());
    let mut reached:BTreeMap<LocationId,(u32,usize)>=BTreeMap::new();
    let mut order:Vec<LocationId>=entry.into_iter().collect();
    if let Some(entry)=entry {reached.insert(entry,(0,0));}
    let mut at=0;
    while at<order.len() {
        let (from,depth)=(order[at],reached[&order[at]].0);
        for place in &places {if !reached.contains_key(place)&&joined(from,*place) {reached.insert(*place,(depth+1,at));order.push(*place);}}
        at+=1;
    }
    // A place no way of the floor leads to stands after every other.
    let furthest=reached.values().map(|(depth,_)|*depth).max().unwrap_or(0);
    for place in &places {if !reached.contains_key(place) {reached.insert(*place,(furthest+1,order.len()));order.push(*place);}}
    let walked:Vec<LocationId>=order.iter().copied().filter(|place|!deep(*place)).collect();
    let mut columns:Vec<Vec<LocationId>>=Vec::new();
    for place in &walked {
        let depth=reached[place].0 as usize;
        // Depths the labyrinth alone holds leave no empty column among the walked ones.
        while columns.len()<=depth {columns.push(Vec::new());}
        columns[depth].push(*place);
    }
    columns.retain(|column|!column.is_empty());
    let mut down:Vec<LocationId>=order.iter().copied().filter(|place|deep(*place)).collect();
    down.sort_by_key(|place|(kind(*place)==LocationKind::Boss,reached[place].0,*place));
    if !down.is_empty() {columns.push(down);}
    let count=u32::try_from(columns.len()).expect("columns fit");
    let spots=columns.iter().enumerate().flat_map(|(column,held)|{
        let of=u32::try_from(held.len()).expect("places fit");
        held.iter().enumerate().map(move |(slot,place)|Spot {place:*place,column:u32::try_from(column).expect("columns fit"),slot:u32::try_from(slot).expect("places fit"),of,deep:deep(*place)})
    }).collect();
    Layout {floor:floor.number,spots,columns:count}
}

/// What one place held: at the world's moment, and over the run so far.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct PlaceFigures {
    /// The living who are there at the world's moment, ascending.
    pub here:Vec<PlayerId>,
    /// Everyone who died there, in the order they did, with the event of each death.
    pub fell:Vec<(PlayerId,SimTime,EventId)>,
    /// How many have ever stood there.
    pub visitors:usize,
    /// Every hunt there, and who hunted there most: hunts, then the fights won on them; equal counts by ascending person.
    pub hunts:u32,pub hunters:Vec<(PlayerId,u32,u32)>,
    /// What each of the living who hold a belief of its danger takes it for, ascending, and what it is.
    pub believed:Vec<i32>,pub actual:Option<i32>,
}
impl PlaceFigures {
    /// How many of those beliefs take the place for less dangerous than it is.
    pub fn underrate(&self)->usize {self.actual.map_or(0,|actual|self.believed.iter().filter(|believed|**believed<actual).count())}
}
/// The figures of every place of the pack, by location.
pub fn figures(world:&World,content:&Content)->Vec<PlaceFigures> {
    let mut all=vec![PlaceFigures::default();content.locations.len()];
    let danger=content.runtime.fact(FactName::ZoneDanger);
    for player in &world.players {
        match player.life {
            Life::Alive=>{
                all[player.body.location.index()].here.push(player.id);
                if let Some(kind)=danger {for belief in crate::knowledge::held(world,player.id).into_iter().filter(|belief|belief.key.kind==kind) {if let Some(place)=all.get_mut(belief.key.a as usize) {place.believed.push(belief.value);}}}
            },
            Life::Dead {at,event}=>all[world.chronicle[event.index()].location.index()].fell.push((player.id,at,event)),
        }
        for place in &player.visited {all[place.index()].visitors+=1;}
    }
    let hunt=content.runtime.chronicle(ChronicleName::Hunt);
    let mut hunters:Vec<BTreeMap<PlayerId,(u32,u32)>>=vec![BTreeMap::new();content.locations.len()];
    for event in world.chronicle.iter().filter(|event|Some(event.kind)==hunt) {
        all[event.location.index()].hunts+=1;
        for actor in &event.actors {let entry=hunters[event.location.index()].entry(*actor).or_default();entry.0+=1;entry.1+=u32::try_from(event.value.max(0)).expect("wins fit");}
    }
    for (index,(place,hunters)) in all.iter_mut().zip(hunters).enumerate() {
        place.fell.sort_by_key(|(player,at,_)|(*at,*player));
        place.believed.sort_unstable();
        place.actual=danger.and_then(|kind|world.truth(&FactKey {kind,a:u32::try_from(index).expect("places fit"),b:0}));
        place.hunters=hunters.into_iter().map(|(player,(hunts,wins))|(player,hunts,wins)).collect();
        place.hunters.sort_by_key(|(player,hunts,wins)|(std::cmp::Reverse(*hunts),std::cmp::Reverse(*wins),*player));
    }
    all
}

/// The minutes of a week of the run, counted from its first minute.
pub const WEEK_MINUTES:u32=7*a2_base::time::MINUTES_PER_DAY;
/// Where everyone was, week by week: for each week of the run so far, the minutes spent
/// in each place by everyone together.
pub fn traffic(world:&World,content:&Content,stays:&[Vec<Stay>])->Vec<Vec<u64>> {
    let weeks=(world.time.0.div_ceil(WEEK_MINUTES)).max(1) as usize;
    let mut spent=vec![vec![0u64;content.locations.len()];weeks];
    for stay in stays.iter().flatten() {
        let mut from=stay.from.0;
        while from<stay.to.0 {
            let week=(from/WEEK_MINUTES) as usize;
            let until=stay.to.0.min((from/WEEK_MINUTES+1)*WEEK_MINUTES);
            spent[week.min(weeks-1)][stay.place.index()]+=u64::from(until-from);
            from=until;
        }
    }
    spent
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_run::twelve_days;

    #[test]
    fn a_floor_is_laid_out_from_its_first_town_with_its_labyrinth_as_a_column_from_the_foot_up() {
        let (content,_)=twelve_days();
        for floor in &content.floors {
            let drawn=layout(content,floor);
            assert_eq!(drawn.spots.len(),floor.locations.len(),"every place of floor {} has a spot",floor.number);
            let mut seen:Vec<(u32,u32)>=drawn.spots.iter().map(|spot|(spot.column,spot.slot)).collect();seen.sort();seen.dedup();
            assert_eq!(seen.len(),drawn.spots.len(),"no two places share a spot");
            let first=drawn.spots.iter().find(|spot|spot.column==0&&spot.slot==0).unwrap();
            assert_eq!(content.locations[first.place.index()].kind,LocationKind::Town,"a floor is read from its first town");
            // The labyrinth and the boss room are the last column, the boss room at its head.
            let deep:Vec<&Spot>=drawn.spots.iter().filter(|spot|spot.deep).collect();
            assert!(!deep.is_empty()&&deep.iter().all(|spot|spot.column==drawn.columns-1)&&drawn.spots.iter().filter(|spot|!spot.deep).all(|spot|spot.column<drawn.columns-1));
            let head=deep.iter().max_by_key(|spot|spot.slot).unwrap();
            assert_eq!(content.locations[head.place.index()].kind,LocationKind::Boss);
            assert!(drawn.spots.iter().all(|spot|spot.slot<spot.of));
        }
    }

    #[test]
    fn a_places_figures_are_the_worlds() {
        let (content,world)=twelve_days();
        let all=figures(world,content);
        let living=world.players.iter().filter(|player|player.is_alive()).count();
        assert_eq!(all.iter().map(|place|place.here.len()).sum::<usize>(),living,"everyone living is somewhere, once");
        assert_eq!(all.iter().map(|place|place.fell.len()).sum::<usize>(),world.players.len()-living,"everyone dead fell somewhere, once");
        let hunts=world.chronicle.iter().filter(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Hunt)).count();
        assert_eq!(all.iter().map(|place|place.hunts as usize).sum::<usize>(),hunts);
        for (index,place) in all.iter().enumerate() {
            let id=LocationId(u16::try_from(index).unwrap());
            assert!(place.here.iter().all(|player|world.players[player.index()].body.location==id));
            assert_eq!(place.visitors,world.players.iter().filter(|player|player.visited.contains(&id)).count());
            assert!(place.hunters.windows(2).all(|pair|pair[0].1>=pair[1].1)&&place.believed.windows(2).all(|pair|pair[0]<=pair[1]));
            assert!(place.underrate()<=place.believed.len());
            if content.locations[index].safe {assert_eq!((place.actual,place.hunts),(Some(0),0),"a safe place is of no danger and nobody hunts in it");}
        }
        assert!(all.iter().any(|place|!place.believed.is_empty()&&place.actual.is_some_and(|actual|actual>0)));
    }

    #[test]
    fn traffic_is_every_minute_of_every_life_in_the_week_and_the_place_it_was_spent_in() {
        let (content,world)=twelve_days();
        let stays=crate::timeline::stays(world,content);
        let weeks=traffic(world,content,&stays);
        assert_eq!(weeks.len(),2,"twelve days are two weeks, the second not yet whole");
        let lived:u64=stays.iter().flatten().map(|stay|u64::from(stay.minutes())).sum();
        assert_eq!(weeks.iter().flatten().sum::<u64>(),lived);
        let first:u64=weeks[0].iter().sum();
        assert!(first<=u64::from(WEEK_MINUTES)*world.players.len() as u64&&first>weeks[1].iter().sum::<u64>());
        assert!(weeks[0][content.population.start.index()]>0);
    }

    #[test]
    fn a_way_is_open_from_the_start_or_once_what_it_waits_on_has_happened() {
        let (content,run)=twelve_days();
        let mut world=run.clone();
        let gate=content.edges.iter().find(|edge|matches!(edge.opens,Opens::Fallen(_))).unwrap();
        let Opens::Fallen(boss)=gate.opens else {unreachable!()};
        assert!(!way_open(&world,content,gate)&&content.edges.iter().filter(|edge|edge.opens==Opens::Always).all(|edge|way_open(&world,content,edge)));
        world.bosses[boss.index()].fallen=Some((world.time,PlayerId(0)));
        assert!(way_open(&world,content,gate));
        let town_gate=content.edges.iter().find(|edge|matches!(edge.opens,Opens::Reached(2))).unwrap();
        assert!(!way_open(&world,content,town_gate));
        world.floors[1].reached=Some(a2_sim::state::Opening {at:world.time,by:None});
        assert!(way_open(&world,content,town_gate));
    }
}

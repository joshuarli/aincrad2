//! The climb as a batch measures it: when each floor opened, was first stood on and fell,
//! who went up and who lives there, where people died, and what was mustered against
//! each boss. Everything is read from the finished world and its chronicle.
use std::collections::BTreeMap;
use a2_base::ids::BossId;
use a2_content::Content;
use a2_protocol::Proposal;
use a2_sim::World;

/// Adds the climb's measures to `values`, each under `climb.`: per built floor, and per
/// boss by the number of the floor it stands on (a field boss as `floor<n>.field`).
pub fn measure(world:&World,content:&Content,values:&mut BTreeMap<String,i64>) { measure_with_view(world,content,values,None) }

/// As `measure`, reading the chronicle through the batch view when one is at hand.
pub(crate) fn measure_with_view(world:&World,content:&Content,values:&mut BTreeMap<String,i64>,view:Option<&a2_model::chronicle::ChronicleViewCell<'_>>) {
    let kind=|name:&str|content.chronicle_kinds.iter().find(|kind|kind.name==name).map(|kind|kind.id);
    let floor_of=|location|content.runtime.floor_of(location);
    let day=|time:a2_base::SimTime|i64::from(time.day());
    for (floor,state) in content.floors.iter().zip(&world.floors) {
        let key=|name:&str|format!("climb.floor{}.{name}",floor.number);
        if let Some(opened)=state.opened {values.insert(key("opened_day"),day(opened.at));}
        if let Some(reached)=state.reached {values.insert(key("reached_day"),day(reached.at));}
        values.insert(key("ever_reached"),world.players.iter().filter(|player|player.map.places().any(|place|floor_of(place)==floor.number)).count() as i64);
        let living:Vec<_>=world.players.iter().filter(|player|player.is_alive()&&floor_of(player.body.location)==floor.number).collect();
        values.insert(key("living_there"),living.len() as i64);
        values.insert(key("living_there_level_max"),living.iter().map(|player|i64::from(player.body.level)).max().unwrap_or(0));
        values.insert(key("deaths"),0);
    }
    let name=|boss:BossId|{let def=&content.bosses[boss.index()];format!("climb.floor{}.{}",floor_of(def.location),if def.field {"field"} else {"boss"})};
    for (boss,state) in content.bosses.iter().zip(&world.bosses) {
        if content.is_retired(boss.id) {continue;}
        for measure in ["raids_announced","raids_mustered","raid_members","attempts"] {values.insert(format!("{}.{measure}",name(boss.id)),0);}
        if let Some((at,_))=state.fallen {values.insert(format!("{}.fallen_day",name(boss.id)),day(at));}
    }
    let called=|event:&a2_sim::state::ChronicleEvent|event.commitment.and_then(|id|world.standing.commitments.get(id.index())).and_then(|commitment|match commitment.proposal {Proposal::RaidSignup {boss}=>Some(boss),_=>None});
    let (death,announced,formed,attempt)=(kind("death"),kind("raid-announced"),kind("raid-formed"),kind("boss-attempt"));
    crate::walk::for_each_event(world,view,|_,event| {
        if Some(event.kind)==death {let floor=floor_of(event.location);if floor>0 {*values.entry(format!("climb.floor{floor}.deaths")).or_default()+=1;}}
        if Some(event.kind)==announced && let Some(boss)=called(&event) {*values.entry(format!("{}.raids_announced",name(boss))).or_default()+=1;}
        if Some(event.kind)==formed && let Some(boss)=called(&event) {*values.entry(format!("{}.raids_mustered",name(boss))).or_default()+=1;*values.entry(format!("{}.raid_members",name(boss))).or_default()+=i64::from(event.value);}
        // An attempt records which boss as its value.
        if Some(event.kind)==attempt && let Some(boss)=u16::try_from(event.value).ok().map(BossId).filter(|boss|boss.index()<content.bosses.len()) {*values.entry(format!("{}.attempts",name(boss))).or_default()+=1;}
    });
    let mut levels:Vec<i64>=world.players.iter().filter(|player|player.is_alive()).map(|player|i64::from(player.body.level)).collect();
    levels.sort_unstable();
    if !levels.is_empty() {
        values.insert("climb.living_level_p50".into(),levels[levels.len()/2]);
        values.insert("climb.living_level_p90".into(),levels[levels.len()*9/10]);
        values.insert("climb.living_level_max".into(),levels[levels.len()-1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{SimTime,ids::*};
    use a2_content::{BossDef,FloorDef,LocationDef};
    use a2_sim::state::{BossState,ChronicleEvent,FloorState,Opening};

    #[test]
    fn each_floor_reports_who_went_up_who_lives_there_and_who_died_there() {
        // The shipped pack with one more floor above everything it builds: a town and a boss in it.
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=3;content.population.cast=false;
        let (below,start)=(content.floors[0].number,content.population.start);
        let lord=content.floors[0].boss.unwrap();
        let top=LocationId(u16::try_from(content.locations.len()).unwrap());
        content.locations.push(LocationDef {id:top,name:"Top".into(),..content.locations[start.index()].clone()});
        let king=BossId(u16::try_from(content.bosses.len()).unwrap());
        content.bosses.push(BossDef {id:king,name:"King".into(),location:top,..content.bosses[lord.index()].clone()});
        content.floors.push(FloorDef {number:99,locations:vec![top],monsters:Vec::new(),boss:Some(king),items:Vec::new(),vendors:Vec::new(),quests:Vec::new()});
        content.resolve_runtime().unwrap();
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        let last=world.floors.len()-1;
        world.bosses[lord.index()]=BossState {hp:0,phase:0,engaged_by:None,attempts:2,fallen:Some((SimTime(3000),PlayerId(0))),..world.bosses[lord.index()].clone()};
        world.floors[last]=FloorState {opened:Some(Opening {at:SimTime(3000),by:Some(PlayerId(0))}),reached:Some(Opening {at:SimTime(4400),by:Some(PlayerId(1))})};
        world.players[1].map.stand_in(top);world.players[1].body.location=top;world.players[1].body.level=9;
        world.players[2].map.stand_in(top);
        let kind=|name:&str|content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id;
        let event=|id:u32,kind,place,value|ChronicleEvent {id:EventId(id),time:SimTime(100),kind,actors:vec![PlayerId(2)],location:place,reasons:Vec::new(),item:None,commitment:None,value,expedition:None,fact:None,second:None};
        world.chronicle=vec![event(0,kind("boss-attempt"),content.bosses[lord.index()].location,i32::from(lord.0)),event(1,kind("boss-attempt"),content.bosses[lord.index()].location,i32::from(lord.0)),event(2,kind("death"),top,0)].into();
        let window=a2_protocol::Window {start:SimTime(0),end:SimTime(1000)};
        world.standing.commitments.push(a2_sim::state::Commitment {receipt:None,id:CommitmentId(0),created:SimTime(0),created_by:PlayerId(0),recipient:PlayerId(1),proposal:Proposal::RaidSignup {boss:lord},window,location:None,obligations:Vec::new(),phase:a2_sim::state::CPhase::Open,via:None});
        let mut announced=event(3,kind("raid-announced"),top,0);announced.commitment=Some(CommitmentId(0));world.chronicle.push(announced);
        let mut formed=event(4,kind("raid-formed"),top,3);formed.commitment=Some(CommitmentId(0));world.chronicle.push(formed);
        let mut values=BTreeMap::new();measure(&world,&content,&mut values);
        world.chronicle.seal(2,|_|false);world.chronicle.seal(4,|_|false);
        let mut sealed=BTreeMap::new();measure(&world,&content,&mut sealed);assert_eq!(sealed,values);
        let read=|name:String|values.get(&format!("climb.{name}")).copied();
        assert_eq!((read(format!("floor{below}.opened_day")),read("floor99.opened_day".into()),read("floor99.reached_day".into())),(Some(0),Some(2),Some(3)));
        assert_eq!((read(format!("floor{below}.ever_reached")),read("floor99.ever_reached".into()),read("floor99.living_there".into()),read("floor99.living_there_level_max".into())),(Some(3),Some(2),Some(1),Some(9)));
        assert_eq!((read(format!("floor{below}.deaths")),read("floor99.deaths".into())),(Some(0),Some(1)));
        assert_eq!((read(format!("floor{below}.boss.attempts")),read(format!("floor{below}.boss.fallen_day")),read("floor99.boss.attempts".into()),read("floor99.boss.fallen_day".into())),(Some(2),Some(2),Some(0),None));
        assert_eq!((read(format!("floor{below}.boss.raids_announced")),read(format!("floor{below}.boss.raids_mustered")),read(format!("floor{below}.boss.raid_members"))),(Some(1),Some(1),Some(3)));
        assert_eq!(read("living_level_max".into()),Some(9));
    }
}

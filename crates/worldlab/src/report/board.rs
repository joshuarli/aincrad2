//! The fields that rank players in the directory. Fighting is ranked by the standings
//! the guide already keeps; every other field is ranked by `a2_analysis::fields` from
//! what the simulation recorded.
use a2_analysis::fields::{self,Field};
use a2_analysis::told::Told;
use a2_content::runtime::SkillName;
use super::sheets::Ctx;
use super::told::{say,say_counted};
use super::{grouped,Tab};


/// Fighting as a field: everyone who won a fight or any experience, in the order of
/// the standings, with the level and experience that order is by.
pub(super) fn fighting(saved:&crate::storage::SavedRun,standings:&super::Standings)->Option<Field> {
    {
        let mut wins=vec![0u64;saved.world.players.len()];
        let hunts=super::kinds_named(saved,"hunt");
        for event in saved.world.chronicle.iter().filter(|event|hunts.contains(&event.kind)) {for actor in &event.actors {wins[actor.index()]+=1;}}
        let entries=saved.world.players.iter().filter_map(|player|{
            let (xp,won)=(standings.players[player.id.index()].xp,wins[player.id.index()]);
            if xp==0&&won==0 {return None;}
            let telling=&saved.world.telling;
            let mut figures=vec![Told::from(say(telling,"board-level",&[("{level}",player.body.level.to_string())])),say(telling,"board-xp",&[("{xp}",grouped(xp))]).into()];
            if won>0 {figures.push(say_counted(telling,"board-fights-won",won,&[]).into());}
            Some((player.id,vec![xp],figures))
        }).collect();
        Field::ranked("Fighting",saved.content.runtime.skill(SkillName::Combat),"experience earned, as the standings are",entries)
    }
}
/// Every field of a history, fighting first.
pub(super) fn all_fields(saved:&crate::storage::SavedRun,standings:&super::Standings)->Vec<Field> {
    fighting(saved,standings).into_iter().chain(fields::board(&saved.world,&saved.content)).chain(nerve_fields(saved)).collect()
}
/// How a place compares with the previous tab: up, down, or newly in it. Nothing for a place that held.
pub(super) fn moved(before:Option<usize>,now:usize)->Option<minijinja::Value> {
    let mark=|lean:&str,said:String,mark:String|Some(minijinja::context! {lean,said,mark});
    match before {
        None=>mark("good","Not in this field when the floor before fell".into(),"new".into()),
        Some(before) if before>now=>mark("good",format!("Up from {before} when the floor before fell"),format!("▲{}",before-now)),
        Some(before) if before<now=>mark("bad",format!("Down from {before} when the floor before fell"),format!("▼{}",now-before)),
        Some(_)=>None,
    }
}
fn nerve_fields(saved:&crate::storage::SavedRun)->Vec<Field> {
    let players=&saved.world.players;
    let most_stressed=players.iter().filter(|player|player.is_alive()&&player.nerve.stress>0).map(|player|{
        (player.id,vec![u64::from(player.nerve.stress)],vec![say(&saved.world.telling,"board-stress",&[("{stress}",player.nerve.stress.to_string())]).into()])
    }).collect();
    let held=players.iter().filter_map(|player|{
        let count=player.nerve.course.holds.iter().map(|count|u64::from(*count)).sum::<u64>();
        (count>0).then(||(player.id,vec![count],vec![say_counted(&saved.world.telling,"board-tests-held",count,&[]).into()]))
    }).collect();
    let edge=players.iter().filter(|player|player.nerve.course.highest==5).map(|player|{
        let count=u64::try_from(player.nerve.course.marks.len()).expect("nerve marks fit");
        (player.id,vec![count],vec![say_counted(&saved.world.telling,"board-marks",count,&[]).into()])
    }).collect();
    [
        Field::ranked("Most stressed",None,"stress still carried",most_stressed),
        Field::ranked("Held under strain",None,"tests held through strain",held),
        Field::ranked("Reached the edge",None,"lasting marks at all five nerve levels",edge),
    ].into_iter().flatten().collect()
}

/// One completed or final moment and the player ranks held in every field then.
pub(super) struct FieldMoment {
    pub(super) label:String,
    pub(super) fields:Vec<Field>,
    pub(super) xp_ranks:Vec<usize>,
    pub(super) field_ranks:Vec<Vec<usize>>,
}

/// Field rankings at each moment of the run, in the order the histories are read, and for
/// each tab the moment it stands at. A floor the run stopped on and the world stand at the
/// same moment, and share the one entry.
pub(super) fn progression(tabs:&[Tab])->(Vec<FieldMoment>,Vec<usize>) {
    let mut moments:Vec<FieldMoment>=Vec::new();let mut times=Vec::new();let mut of=Vec::new();
    for tab in tabs {
        let saved=&tab.saved;let time=saved.world.time;
        if times.last()==Some(&time) {of.push(moments.len()-1);continue;}
        let standings=super::Standings::at(saved,&tab.tiers);
        let fields=all_fields(saved,&standings);
        let players=saved.world.players.len();
        let ranks=|field:&Field| {
            let mut ranks=vec![players+1;players];
            for (place,placing) in field.placings.iter().enumerate() {ranks[placing.player.index()]=place+1;}
            ranks
        };
        let xp_ranks=fields.iter().find(|field|field.title=="Fighting").map_or_else(||standings.players.iter().map(|standing|standing.rank).collect(),|field|ranks(field));
        let label=tab.floor.map_or_else(||format!("Day {}",saved.world.time.day()),|floor|format!("Floor {floor}"));
        of.push(moments.len());times.push(time);
        moments.push(FieldMoment {label,field_ranks:fields.iter().map(|field|ranks(field)).collect(),xp_ranks,fields});
    }
    (moments,of)
}

impl Ctx<'_> {
    /// Every field someone worked in, fighting first.
    pub(super) fn fields(&self)->&[Field] {
        self.fields.get_or_init(||self.field_progression.get(self.progression_index).map_or_else(||all_fields(self.saved,&self.standings),|moment|moment.fields.clone()))
    }
}

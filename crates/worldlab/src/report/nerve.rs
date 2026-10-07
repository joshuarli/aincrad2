//! The same greyscale nerve track on every page that shows a person's state.
use std::fmt::Write;
use a2_base::ids::PlayerId;
use super::sheets::Ctx;
#[derive(Default)]
pub(super) struct History {pub changes:Vec<a2_sim::life::nerve::LedgerLine>,pub tests:Vec<(u32,u8,bool,u16)>}
/// How many of a person's changes of stress their sheet lists: the chart above them shows the rest.
const LARGEST:usize=5;
/// Plot the stress course with eased cubic segments between its recorded values.
/// Thousandths of a viewBox unit keep nearby events distinct before drawing.
fn course_path(changes:&[a2_sim::life::nerve::LedgerLine],until:u32)->String {
    let mut points=Vec::with_capacity(changes.len()+2);points.push((28_000_u64,112_i32));
    for line in changes {
        let x=28_000+u64::from(line.minute)*320_000/u64::from(until);
        points.push((x,112-i32::from(line.after.min(100))));
    }
    let final_y=112-i32::from(changes.last().map_or(0,|line|line.after.min(100)));
    if points.last()!=Some(&(348_000,final_y)) {points.push((348_000,final_y));}
    let mut path=String::new();write!(path,"M28 112").expect("string write");
    for pair in points.windows(2) {
        let (x0,y0)=pair[0];let (x1,y1)=pair[1];let third=(x1-x0)/3;
        path.push_str(" C");write_x(&mut path,x0+third);write!(path," {y0} ").expect("string write");write_x(&mut path,x1-third);write!(path," {y1} ").expect("string write");write_x(&mut path,x1);write!(path," {y1}").expect("string write");
    }
    path
}
fn write_x(out:&mut String,x:u64) {write!(out,"{}.{:03}",x/1000,x%1000).expect("string write");}
impl Ctx<'_> {
    /// Someone's stress as the greyscale track every page shows it on, with its figure.
    pub(super) fn nerve_bar(&self,stress:u16,said:&str)->String {self.assets.render("nerve-bar.html",minijinja::context! {stress=>stress.min(100),said})}
    /// How someone's nerve stands and has run: the level it is at, its course over the run, and the changes that moved it most.
    pub(super) fn person_nerve(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];let content=&self.saved.content;
        let history=&self.nerve_histories()[id.index()];
        let lived=match player.life {a2_sim::Life::Alive=>self.saved.world.time.0,a2_sim::Life::Dead {at,..}=>at.0};
        let until=lived.max(history.changes.last().map_or(0,|line|line.minute)).max(1);
        // Thousandths of a unit across, so that tests a few minutes apart stay distinct.
        let across=|minute:u32|{let mut x=String::new();write_x(&mut x,28_000+u64::from(minute)*320_000/u64::from(until));x};
        let mut largest:Vec<_>=history.changes.iter().collect();largest.sort_by_key(|line|(std::cmp::Reverse(line.change.unsigned_abs()),line.minute));
        self.assets.render("nerve.html",minijinja::context! {
            levels=>content.nerve.levels.iter().map(|level|level.at.min(100)).collect::<Vec<_>>(),days=>until/1440,course=>course_path(&history.changes,until),
            tests=>history.tests.iter().map(|&(minute,level,held,stress)|minijinja::context! {x=>across(minute),stress=>stress.min(100),day=>minute/1440,held,level}).collect::<Vec<_>>(),
            changes=>largest.iter().take(LARGEST).map(|line|minijinja::context! {day=>line.minute/1440,cause=>line.cause.map_or("Relief",|cause|content.stress_causes[cause.index()].title.as_str()),after=>line.after,eased=>line.change<0,signed=>format!("{:+}",line.change)}).collect::<Vec<_>>(),
        })
    }
    pub(super) fn nerve_histories(&self)->&Vec<History> {
        self.nerve.get_or_init(||{let content=&self.saved.content;let mut histories:Vec<_>=(0..self.saved.world.players.len()).map(|_|History::default()).collect();let mut previous=vec![0u16;histories.len()];
            for event in &self.saved.world.chronicle {let Some(&id)=event.actors.first() else {continue;};match content.runtime.chronicle_name(event.kind) {
                Some(a2_content::runtime::ChronicleName::NerveStrained|a2_content::runtime::ChronicleName::NerveEased)=>{let after=u16::try_from(event.value).expect("stress fits");let change=i16::try_from(i32::from(after)-i32::from(previous[id.index()])).expect("change fits");previous[id.index()]=after;histories[id.index()].changes.push(a2_sim::life::nerve::LedgerLine {minute:event.time.0,cause:event.second.map(|source|a2_base::ids::StressCauseId(u16::try_from(source).expect("source fits"))),change,after});},
                Some(kind@ (a2_content::runtime::ChronicleName::Broke|a2_content::runtime::ChronicleName::Held))=>{let entry=&content.nerve_entries[usize::try_from(event.value).expect("entry fits")];histories[id.index()].tests.push((event.time.0,entry.level,kind==a2_content::runtime::ChronicleName::Held,previous[id.index()]));},_=>{},
            }}histories})
    }

}

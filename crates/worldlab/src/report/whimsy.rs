//! The public record of first discoveries, assembled without changing a run.
use minijinja::context;
use super::{Scope,assets::html,sheets::{Ctx,Entry,Facts,Ref}};
pub(super) const TITLE:&str="Small wonders";
impl Ctx<'_> {
    /// The wonders first found in the stretch told, on the floor told.
    pub(super) fn found_moments(&self,scope:Scope)->Vec<(a2_base::SimTime,&a2_content::MomentDef,&a2_sim::life::whimsy::MomentState)> {
        self.saved.content.moments.iter().zip(&self.saved.world.moments).filter_map(|(def,held)|Some((held.found?,def,held,held.first_finder?))).filter(|(at,def,..)|scope.tells(*at)&&scope.holds(def.location)).map(|(at,def,held,_)|(at,def,held)).collect()
    }
    /// What a wonder is headed with: its title, or the name its finder gave it. A finder who named it for themselves
    /// ("Misaki Suzuki's The baker whistles back") puts a possessive on a title that is a phrase of its own, so the heading
    /// keeps the title and says who found it.
    pub(super) fn wonder_heading(&self,def:&a2_content::MomentDef,held:&a2_sim::life::whimsy::MomentState)->String {
        let Some(name)=held.name.as_deref() else {return def.title.clone();};
        let finder=held.first_finder.map(|who|a2_analysis::history::player_name(&self.saved.world,&self.saved.content,who));
        match finder.filter(|finder|name==format!("{finder}'s {}",def.title)) {
            Some(finder)=>format!("{}, found by {finder}",def.title),
            None=>name.to_owned(),
        }
    }
    /// What a wonder is called where a passage has no words of its own for it: its heading.
    pub(super) fn wonder_title(&self,id:a2_base::ids::MomentId)->String {
        self.wonder_heading(&self.saved.content.moments[id.index()],&self.saved.world.moments[id.index()])
    }
    /// A wonder's sheet: what it was like, where, and who stopped for it first, and where it stands among the wonders of the stretch
    /// on a strip of the run's days. The finder is named by the facts, so the title does not say it again.
    pub(super) fn wonder_sheet(&self,id:a2_base::ids::MomentId)->Entry {
        let (def,held)=(&self.saved.content.moments[id.index()],&self.saved.world.moments[id.index()]);
        let mut rows=Facts::default().add("Where",self.mention(Ref::Location(def.location)));
        if let Some(finder)=held.first_finder {rows=rows.add("First found by",self.mention(Ref::Player(finder)));}
        // Every wonder found by the moment this tab stands at, by the day it was found; this one is the accent among them.
        let mut found:Vec<(a2_base::SimTime,a2_base::ids::MomentId)>=self.saved.content.moments.iter().zip(&self.saved.world.moments).filter_map(|(other,state)|state.found.map(|at|(at,other.id))).collect();
        found.sort();
        let strip=held.found.map(|at| {
            let tenths=|time:a2_base::SimTime|(i64::from(time.0)+i64::from(a2_base::time::T0_MINUTE_OF_DAY))*10/i64::from(a2_base::time::MINUTES_PER_DAY);
            let place=found.iter().position(|(_,other)|*other==id).expect("a found wonder is among the found");
            let last=self.saved.world.time.day().max(1);
            let said=match (place,found.len()) {
                (_,1)=>"the only small wonder of these days".to_owned(),
                (0,_)=>format!("the first of the {} small wonders of these days",found.len()),
                (at,len) if at+1==len=>format!("the last of the {len} small wonders of these days"),
                (at,len)=>format!("number {} of the {len} small wonders of these days",at+1),
            };
            context! {
                max=>last,said=>format!("Found on day {}: {said}.",at.day()),
                marks=>found.iter().filter(|(_,other)|*other!=id).map(|(time,other)|context! {
                    at=>format!("{}.{}",tenths(*time)/10,tenths(*time)%10),
                    said=>format!("{}\nDay {}",self.wonder_title(*other),time.day()),key=>self.key(Ref::Wonder(*other)),
                }).collect::<Vec<_>>(),
                at=>format!("{}.{}",tenths(at)/10,tenths(at)%10),
                ticks=>(0..=last).filter(|day|day%5==0).map(|day|context! {day}).collect::<Vec<_>>(),
            }
        });
        let body=self.assets.render("wonder-sheet.html",context! {lede=>def.describe.clone(),rows=>rows.rows(),strip});
        let title=match held.name.as_deref() {Some(name) if held.first_finder.is_none_or(|who|name!=format!("{}'s {}",a2_analysis::history::player_name(&self.saved.world,&self.saved.content,who),def.title))=>name.to_owned(),_=>def.title.clone()};
        Entry {kind:"record",eyebrow:"Small wonder".into(),title,tip:held.found.map_or_else(String::new,|found|format!("Found on day {}",found.day())),body,attrs:String::new()}
    }
    /// What a wonder is called: its title, or the name its finder gave it. A finder who only put their own name on the title
    /// ("Misaki Suzuki's The baker whistles back") has given it no name of its own.
    fn wonder_name(&self,def:&a2_content::MomentDef,held:&a2_sim::life::whimsy::MomentState)->String {
        let Some(name)=held.name.as_deref() else {return def.title.clone();};
        let finder=held.first_finder.map(|who|a2_analysis::history::player_name(&self.saved.world,&self.saved.content,who));
        if finder.is_some_and(|finder|name==format!("{finder}'s {}",def.title)) {def.title.clone()} else {name.to_owned()}
    }
    /// The small wonders of the stretch as a strip of the days they were found on, then one entry each in the order they were first
    /// seen: its name, who first stopped for it and where, and what it was like.
    pub(super) fn moments_section(&self,anchor:&str,scope:Scope)->String {
        let mut found=self.found_moments(scope);
        found.sort_by_key(|(at,def,..)|(*at,def.id));
        let axis=super::read::Axis::of(self,scope.since());
        let marks:Vec<_>=found.iter().map(|(at,def,_)|context! {key=>self.key(Ref::Wonder(def.id)),at=>axis.at(*at)}).collect();
        let said=if found.len()==1 {"1 discovery people stopped to notice, in the order they were first seen.".to_owned()} else {format!("{} discoveries people stopped to notice, in the order they were first seen.",found.len())};
        let wonders:Vec<_>=found.into_iter().map(|(at,def,held)|context! {
            day=>at.day(),name=>html(self.mention_as(Ref::Wonder(def.id),&self.wonder_name(def,held))),described=>def.describe.clone(),
            place=>html(self.mention(Ref::Location(def.location))),
            // The wonder opens its own sheet from its name, and the person who first stopped for it from theirs.
            finder=>held.first_finder.map(|finder|html(self.mention(Ref::Player(finder)))),
        }).collect();
        self.assets.render("moments.html",context! {anchor,title=>TITLE,said,wonders,marks,span=>axis.span(),ticks=>axis.ticks(6)})
    }
}

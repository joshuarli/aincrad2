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
    /// A wonder's sheet: what it was like, where, and who stopped for it first.
    pub(super) fn wonder_sheet(&self,id:a2_base::ids::MomentId)->Entry {
        let (def,held)=(&self.saved.content.moments[id.index()],&self.saved.world.moments[id.index()]);
        let mut rows=Facts::default().add("Where",self.mention(Ref::Location(def.location)));
        if let Some(finder)=held.first_finder {rows=rows.add("First found by",self.mention(Ref::Player(finder)));}
        if let Some(found)=held.found {rows=rows.add("When",format!("Day {}",found.day()));}
        let body=self.assets.render("wonder-sheet.html",context! {lede=>def.describe.clone(),rows=>rows.rows()});
        Entry {kind:"record",eyebrow:"Small wonder".into(),title:self.wonder_title(id),tip:held.found.map_or_else(String::new,|found|format!("Found on day {}",found.day())),body,attrs:String::new()}
    }
    pub(super) fn moments_section(&self,anchor:&str,scope:Scope)->String {
        let mut found=self.found_moments(scope);
        found.sort_by_key(|(at,def,..)|(*at,def.id));
        let wonders:Vec<_>=found.into_iter().map(|(at,def,held)|context! {
            day=>at.day(),name=>html(self.mention_as(Ref::Wonder(def.id),&self.wonder_heading(def,held))),described=>def.describe.clone(),
            place=>html(self.mention(Ref::Location(def.location))),
            // The wonder opens its own sheet from its heading, and the person who first stopped for it from their name.
            finder=>held.first_finder.map(|finder|html(self.mention(Ref::Player(finder)))),
        }).collect();
        self.assets.render("moments.html",context! {anchor,title=>TITLE,wonders})
    }
}

//! The Monument: one page section listing every death of a stretch in the order they came,
//! each a sentence that opens how it came about and what followed.
use minijinja::context;
use a2_analysis::why;
use a2_base::SimTime;
use a2_sim::state::Life;
use super::assets::html;
use super::sheets::{Ctx,Ref};
use super::Scope;

pub(super) const TITLE:&str="The Monument";

impl Ctx<'_> {
    /// Who died in the stretch, in the order they died.
    fn deaths_in(&self,scope:Scope)->Vec<(SimTime,a2_base::ids::PlayerId)> {
        let mut dead:Vec<_>=self.saved.world.players.iter().filter_map(|player|match player.life {Life::Dead {at,..} if scope.tells(at)=>Some((at,player.id)),_=>None}).collect();
        dead.sort();dead
    }
    pub(super) fn monument_section(&self,anchor:&str,scope:Scope)->String {
        if self.deaths_in(scope).is_empty() {return String::new();}
        let rows:Vec<_>=self.deaths_in(scope).into_iter().map(|(at,id)| {
            let story=why::death_story(&self.saved.world,&self.saved.content,&self.decisions,id).expect("a death is of someone who died");
            let who=self.mention(Ref::Death(id));
            let names=self.mention_as(Ref::Player(id),&self.label(Ref::Player(id)));
            let mourners=a2_analysis::aftermath::of(&self.saved.world,&self.saved.content,id).map(|after|after.mourners.into_iter().map(|(who,_)|who).collect::<Vec<_>>()).unwrap_or_default();
            let values=[("{who}",names),("{place}",self.mention(Ref::Location(story.place))),("{cause}",self.killed_by(&story))];
            let told=if mourners.is_empty() {self.say_html("monument-row",&values)} else {
                let mut with=values.to_vec();with.push(("{people}",self.people(&mourners)));
                self.say_html("monument-row-mourned",&with)
            };
            context! {when=>format!("Day {}",at.day()),told=>html(format!("{told} {who}"))}
        }).collect();
        self.assets.render("monument.html",context! {anchor,title=>TITLE,note=>self.say_plain("monument-note",&[]),rows})
    }
}

pub(super) fn any(ctx:&Ctx,scope:Scope)->bool {!ctx.deaths_in(scope).is_empty()}

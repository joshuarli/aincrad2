//! The Monument: one page section listing every death of a stretch in the order they came,
//! each a sentence that opens how it came about and what followed.
use minijinja::context;
use a2_analysis::why;
use a2_base::SimTime;
use a2_base::ids::PlayerId;
use a2_sim::state::Life;
use super::assets::html;
use super::sheets::{Ctx,Ref};
use super::Scope;

pub(super) const TITLE:&str="The Monument";
/// A place that has killed this many in a stretch is told of before the rows.
const TOLL_FROM:usize=3;

impl Ctx<'_> {
    /// Who died in the stretch, in the order they died.
    fn deaths_in(&self,scope:Scope)->Vec<(SimTime,a2_base::ids::PlayerId)> {
        let mut dead:Vec<_>=self.saved.world.players.iter().filter_map(|player|match player.life {Life::Dead {at,..} if scope.tells(at)=>Some((at,player.id)),_=>None}).collect();
        dead.sort();dead
    }
    /// A roster of people in a sentence: each once however often they are recorded, three of them by name and the rest counted.
    /// A sheet and the Monument tell the same mourners in the same words.
    pub(super) fn roster(&self,who:&[PlayerId])->String {
        let mut once=Vec::<PlayerId>::new();
        for id in who {if !once.contains(id) {once.push(*id);}}
        super::threads::roster(&self.saved.world.telling,once.len(),|at|self.mention(Ref::Player(once[at])))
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
                let mut with=values.to_vec();with.push(("{people}",self.roster(&mourners)));
                self.say_html("monument-row-mourned",&with)
            };
            context! {when=>format!("Day {}",at.day()),told=>html(format!("{told} {who}"))}
        }).collect();
        // A place that took several is said once, before the rows.
        let mut by_place=std::collections::BTreeMap::<a2_base::ids::LocationId,Vec<u32>>::new();
        for (at,id) in self.deaths_in(scope) {
            let story=why::death_story(&self.saved.world,&self.saved.content,&self.decisions,id).expect("a death is of someone who died");
            by_place.entry(story.place).or_default().push(at.day());
        }
        let mut places:Vec<_>=by_place.into_iter().filter(|(_,days)|days.len()>=TOLL_FROM).collect();
        places.sort_by_key(|(place,days)|(std::cmp::Reverse(days.len()),*place));
        let tolls:Vec<_>=places.into_iter().map(|(place,days)|html(self.say_html("monument-toll",&[("{place}",self.mention(Ref::Location(place))),("{count}",a2_base::prose::number_word(days.len())),("{first}",days[0].to_string()),("{last}",days[days.len()-1].to_string())]))).collect();
        self.assets.render("monument.html",context! {anchor,title=>TITLE,note=>self.say_plain("monument-note",&[]),tolls,rows})
    }
}

pub(super) fn any(ctx:&Ctx,scope:Scope)->bool {!ctx.deaths_in(scope).is_empty()}

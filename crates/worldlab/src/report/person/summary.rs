//! What a person's sheet says before it says anything at length: the lede and the figures under
//! it. Every one is read from the person's own record at the moment the tab stands at; none is a
//! new fact.
use a2_base::ids::PlayerId;
use a2_sim::state::Life;
use super::super::{codex::Term,grouped,renown::fame_until,sheets::{Ctx,Ref}};

impl Ctx<'_> {
    /// How they died, in plain words: what killed them where the record says. Told only of a life none of whose
    /// lines is of the day they fell.
    pub(super) fn death_clause(&self,id:PlayerId)->String {
        let world=&self.saved.world;
        let Life::Dead {..}=world.players[id.index()].life else {unreachable!("only the dead died")};
        let killer=a2_analysis::why::death_story(world,&self.saved.content,&self.decisions,id).and_then(|story|match (story.monster,story.boss) {
            (Some(monster),_)=>Some(self.say_plain("sheet-killer-monster",&[("{monster}",self.mention(Ref::Monster(monster)))])),
            (None,Some(boss))=>Some(self.mention(Ref::Boss(boss))),
            (None,None)=>None,
        });
        let day=match world.players[id.index()].life {Life::Dead {at,..}=>at.day().to_string(),Life::Alive=>unreachable!("only the dead died")};
        match killer {Some(killer)=>self.say_plain("sheet-died-by",&[("{day}",day),("{killer}",killer)]),None=>self.say_plain("sheet-died",&[("{day}",day)])}
    }

    /// The person and nothing else: who they were when they arrived and, for someone still living, where
    /// they stand at the end. Level, trade and how they ended are in the figures, the life and the name.
    pub(in crate::report) fn person_lede(&self,id:PlayerId)->String {
        let opening=self.biographies.opening(id);
        // The opening is a clause that carries on "Who they are"; it is set as a sentence.
        let mut text=opening.text.clone();
        if text.chars().next().is_some_and(|first|first.is_ascii_lowercase()) {text[..1].make_ascii_uppercase();}
        if !text.ends_with(['.','!','?']) {text.push('.');}
        let mut said=self.told(&text,&opening.mentions);
        if self.saved.world.players[id.index()].is_alive()&&let Some(closing)=self.biographies.closing(id) {
            said.push(' ');
            said.push_str(&self.told(&closing.text,&closing.mentions));
        }
        said
    }

    /// The few figures a reader looks for first: how far they came, what the world makes of them, where they are and
    /// with whom. A person who fell has the level and the fame they had the day they fell, under the labels
    /// a living person's carry (their name tells they fell), and no place: where they fell is a line of their life.
    pub(in crate::report) fn person_highlights(&self,id:PlayerId)->Vec<(&'static str,String)> {
        let player=&self.saved.world.players[id.index()];
        let mut figures=Vec::new();
        let career=player.mind.career.map(|held|self.mention_as(Term::Career(held),&self.term_label(Term::Career(held)).to_lowercase()));
        let level=match career {Some(career)=>format!("{}, {career}",player.body.level),None=>player.body.level.to_string()};
        match player.life {
            Life::Alive=>{
                figures.push(("Level",level));
                if let Some(fame)=self.fame_figure(id) {figures.push(("Fame",fame));}
                figures.push(("Now at",self.mention(Ref::Location(player.body.location))));
            },
            Life::Dead {at,..}=>{
                figures.push(("Level",level));
                if !self.saved.content.deeds.is_empty() {
                    let fame=fame_until(self.fame_course(id),at).last().map_or(0,|day|day.fame);
                    figures.push(("Fame",grouped(u64::from(fame))));
                }
            },
        }
        // The band they are in, and where they have been of one, the way into every band they have been of.
        let history=self.band_memberships(id);
        match player.group {
            Some(member)=>figures.push(("Band",self.mention(Ref::Group(member.group)))),
            None if !history.is_empty()&&!self.is_brief(id)=>figures.push(("Band",self.mention_as(Ref::Bands(id),&self.say_plain("sheet-band-none",&[])))),
            None=>{},
        }
        figures
    }
}

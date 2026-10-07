//! Best in each field: a card for every kind of work someone in the world did, with
//! the few who did most of it and the figures that earn each their place. Fighting is
//! ranked by the standings the guide already keeps; every other field is ranked by
//! `a2_analysis::fields` from what the simulation recorded.
use std::fmt::Write;
use a2_analysis::fields::{self,Field};
use a2_analysis::told::Told;
use a2_base::ids::PlayerId;
use a2_content::runtime::{ScaleName,SkillName};
use super::codex::Term;
use super::sheets::{Ctx,Ref};
use super::{escape,grouped,kind};

/// How many of a field's people the board names.
pub(super) const PLACES:usize=5;


pub(super) const TITLE:&str="Best in each field";


impl Ctx<'_> {
    /// Fighting as a field: everyone who won a fight or any experience, in the order of
    /// the standings, with the level and experience that order is by.
    fn fighting(&self)->Option<Field> {
        let saved=self.saved;
        let mut wins=vec![0u64;saved.world.players.len()];
        for event in saved.world.chronicle.iter().filter(|event|kind(saved,event)=="hunt") {for actor in &event.actors {wins[actor.index()]+=1;}}
        let entries=saved.world.players.iter().filter_map(|player|{
            let (xp,won)=(self.standings.players[player.id.index()].xp,wins[player.id.index()]);
            if xp==0&&won==0 {return None;}
            let mut figures=vec![Told::from(format!("level {}",player.body.level)),format!("{} XP",grouped(xp)).into()];
            if won>0 {figures.push(format!("{} fight{} won",grouped(won),if won==1 {""} else {"s"}).into());}
            Some((player.id,vec![xp],figures))
        }).collect();
        Field::ranked("Fighting",saved.content.runtime.skill(SkillName::Combat),"experience earned, as the standings are",entries)
    }
    /// Every field someone worked in, fighting first.
    pub(super) fn fields(&self)->&[Field] {
        self.fields.get_or_init(||self.fighting().into_iter().chain(fields::board(&self.saved.world,&self.saved.content)).collect())
    }
    /// How far someone has come in a field's skill, in the scale's words; nothing for a
    /// field that is the practice of no skill, or for someone who never practised it.
    fn practised(&self,field:&Field,player:PlayerId)->String {
        let saved=self.saved;
        let Some(held)=field.skill.and_then(|skill|saved.world.players[player.index()].proficiency.get(&skill)).filter(|held|held.get()>0) else {return String::new();};
        let name=a2_analysis::history::player_name(&saved.world,&saved.content,player);
        format!(" <span class=\"field-skill\">{}</span>",self.reading(self.scale(ScaleName::SkillProficiency).read(i32::from(held.get())),&format!("{name}'s {}",field.title.to_lowercase())))
    }
    /// The board as a section of the story, or nothing in a world where nobody did anything.
    pub(super) fn board(&self,anchor:&str)->String {
        let fields=self.fields();
        if fields.is_empty() {return String::new();}
        let mut out=format!("<section id=\"{anchor}\" class=\"fields\"><p class=\"label\">The world at work</p><h2>Best in each field</h2><div class=\"field-grid\">");
        // A field where nobody is named has no card: it is said in a line under the cards.
        let mut unnamed=Vec::new();
        for field in fields {
            let title=match field.skill {Some(skill)=>self.mention_as(Term::Skill(skill),&field.title),None=>escape(&field.title)};
            if !field.placings.iter().any(|placing|placing.best.is_none_or(|best|best>super::craft::LOWEST_GRADE)) {unnamed.push(title);continue;}
            let worked=field.placings.len();
            write!(out,"<article class=\"field\"><h3>{title}</h3><p class=\"field-by\">By {}. {worked} {}.</p><ol>",escape(&field.ranked_by),if worked==1 {"person"} else {"people"}).expect("string write");
            // Where a field grades what is made, someone whose best is the lowest grade is counted and not named.
            let named:Vec<_>=field.placings.iter().filter(|placing|placing.best.is_none_or(|best|best>super::craft::LOWEST_GRADE)).take(PLACES).collect();
            for (index,placing) in named.iter().enumerate() {
                let figures=placing.figures.iter().map(|figure|self.told(&figure.text,&figure.mentions)).collect::<Vec<_>>().join(" · ");
                write!(out,"<li><span class=\"field-rank\">{}</span><div class=\"field-person\">{}{}<small>{figures}{}</small></div></li>",index+1,self.mention(Ref::Player(placing.player)),self.practised(field,placing.player),self.craft_link(placing.player,field.skill)).expect("string write");
            }
            out.push_str("</ol></article>");
        }
        out.push_str(&self.nerve_board());out.push_str("</div>");
        if !unnamed.is_empty() {write!(out,"<p class=\"note\">Nothing above the lowest grade has been made yet in {}.</p>",unnamed.join(", ")).expect("string write");}
        out.push_str("</section>");
        out
    }
}

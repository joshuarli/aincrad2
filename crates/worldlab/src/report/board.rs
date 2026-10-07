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


/// Fighting as a field: everyone who won a fight or any experience, in the order of
/// the standings, with the level and experience that order is by.
pub(super) fn fighting(saved:&crate::storage::SavedRun,standings:&super::Standings)->Option<Field> {
    {
        let mut wins=vec![0u64;saved.world.players.len()];
        for event in saved.world.chronicle.iter().filter(|event|kind(saved,event)=="hunt") {for actor in &event.actors {wins[actor.index()]+=1;}}
        let entries=saved.world.players.iter().filter_map(|player|{
            let (xp,won)=(standings.players[player.id.index()].xp,wins[player.id.index()]);
            if xp==0&&won==0 {return None;}
            let mut figures=vec![Told::from(format!("level {}",player.body.level)),format!("{} XP",grouped(xp)).into()];
            if won>0 {figures.push(format!("{} fight{} won",grouped(won),if won==1 {""} else {"s"}).into());}
            Some((player.id,vec![xp],figures))
        }).collect();
        Field::ranked("Fighting",saved.content.runtime.skill(SkillName::Combat),"experience earned, as the standings are",entries)
    }
}
/// Every field of a history, fighting first.
pub(super) fn all_fields(saved:&crate::storage::SavedRun,standings:&super::Standings)->Vec<Field> {
    fighting(saved,standings).into_iter().chain(fields::board(&saved.world,&saved.content)).collect()
}
/// How a place in a field compares with the place held when the floor before fell: up,
/// down, or newly in it. Nothing for a place unchanged.
pub(super) fn moved(before:Option<usize>,now:usize)->String {
    match before {
        None=>"<span class=\"move\" data-valence=\"good\" title=\"Not in this field when the floor before fell\">new</span>".into(),
        Some(before) if before>now=>format!("<span class=\"move\" data-valence=\"good\" title=\"Up from {before} when the floor before fell\">▲{}</span>",before-now),
        Some(before) if before<now=>format!("<span class=\"move\" data-valence=\"bad\" title=\"Down from {before} when the floor before fell\">▼{}</span>",now-before),
        Some(_)=>String::new(),
    }
}

impl Ctx<'_> {
    /// Every field someone worked in, fighting first.
    pub(super) fn fields(&self)->&[Field] {
        self.fields.get_or_init(||all_fields(self.saved,&self.standings))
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
            // In a later tab each place says how it moved since the floor before fell.
            let then=self.before.as_ref().map(|before|before.fields.iter().find(|known|known.title==field.title));
            for (index,placing) in named.iter().enumerate() {
                let moved=then.map_or(String::new(),|then|moved(then.and_then(|then|then.place(placing.player)).map(|(place,_)|place),field.place(placing.player).expect("a named placing has a place").0));
                let figures=placing.figures.iter().map(|figure|self.told(&figure.text,&figure.mentions)).collect::<Vec<_>>().join(" · ");
                write!(out,"<li><span class=\"field-rank\">{}</span><div class=\"field-person\">{}{}{moved}<small>{figures}{}</small></div></li>",index+1,self.mention(Ref::Player(placing.player)),self.practised(field,placing.player),self.craft_link(placing.player,field.skill)).expect("string write");
            }
            out.push_str("</ol></article>");
        }
        out.push_str(&self.nerve_board());out.push_str("</div>");
        if !unnamed.is_empty() {write!(out,"<p class=\"note\">Nothing above the lowest grade has been made yet in {}.</p>",unnamed.join(", ")).expect("string write");}
        out.push_str("</section>");
        out
    }
}

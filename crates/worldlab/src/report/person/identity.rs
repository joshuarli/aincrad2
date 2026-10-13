use a2_analysis::{character,scales};
use a2_base::ids::PlayerId;
use a2_content::TraitFamily;
use minijinja::context;
use super::super::{assets::html,codex::{Term,Word},escape,sheets::{Ctx,Ref}};

/// The rows of what a person is, in the order they are read, each the families of trait it names. Aptitudes are
/// gifts of a kind, and what someone keeps is a knack.
const ROWS:[(&str,&[TraitFamily]);7]=[
    ("Gifts",&[TraitFamily::Gift,TraitFamily::Aptitude]),("Knacks",&[TraitFamily::Knack,TraitFamily::Keeping]),("Flaws",&[TraitFamily::Flaw]),
    ("Fears",&[TraitFamily::Fear]),("Appetite",&[TraitFamily::Appetite]),("Innate",&[TraitFamily::Innate]),("Lifestyle",&[TraitFamily::Lifestyle]),
];

impl Ctx<'_> {
    /// Who they are as rows of a label and what it holds: where their temperament leans, what they came with and have
    /// come by since, and the dish they take comfort in. Each name is the pack's word for it and opens what it means.
    pub(super) fn person_identity(&self,id:PlayerId)->String {
        let saved=self.saved;let player=&saved.world.players[id.index()];
        let content=&saved.content;let sheet=&player.sheet;
        let mut rows=Vec::new();
        // Two axes can name a band with the same word (Curiosity and Longing both have a "Settled"); the sheet then says which axis each
        // is, so one word is never listed twice with nothing to tell the two apart.
        let words:Vec<(a2_base::ids::TraitId,&str)>=player.traits.iter().filter_map(|(axis,value)|character::temperament_word(content,*axis,*value).map(|(word,_)|(*axis,word))).collect();
        let leanings:Vec<String>=words.iter().map(|&(axis,word)|{
            if words.iter().filter(|(_,other)|*other==word).count()>1 {
                self.mention_as(Term::Trait(axis),&format!("{word} ({})",content.traits[axis.index()].title.to_lowercase()))
            } else {
                self.mention_as(Term::Trait(axis),word)
            }
        }).collect();
        let labelled=|word:Word,label:&str|html(self.mention_as(word,label));
        if !leanings.is_empty() {rows.push(context! {label=>labelled(Word::Temperament,"Temperament"),value=>html(leanings.join(" · "))});}
        // One trait can be held from more than one source (a gift they came with and the same name earned as a mark of nerve): it is
        // one line of who they are, at the highest level held.
        let mut traits:Vec<(a2_base::ids::TraitId,u8)>=Vec::new();
        for &(kind,level) in sheet.traits.iter().chain(&player.nerve.leisure.lifestyle).chain(&player.whimsy.ways) {
            match traits.iter_mut().find(|(known,_)|*known==kind) {Some(held)=>held.1=held.1.max(level),None=>traits.push((kind,level))}
        }
        let held=character::by_family(content,&traits);
        for (label,families) in ROWS {
            let named:Vec<String>=held.iter().filter(|(family,_)|families.contains(family)).flat_map(|(_,traits)|traits).map(|(kind,level)|{
                let word=character::word(&content.traits[kind.index()],*level);
                format!("{} {}",self.mention_as(Term::Trait(*kind),word),scales::numeral(*level))
            }).collect();
            if !named.is_empty() {rows.push(context! {label=>labelled(Word::of_family(families[0]),label),value=>html(named.join(" · "))});}
        }
        // The dish is a thing of the world where the pack has one of that name, and then opens it.
        let dish=&content.comfort_foods[sheet.comfort_food.index()];
        let kind=content.items.iter().find(|def|def.name.eq_ignore_ascii_case(dish)).map(|def|def.id);
        rows.push(context! {label=>"Comfort food",value=>html(kind.map_or_else(||escape(dish),|kind|self.mention_as(Ref::Kind(kind),dish)))});
        self.assets.render("life-story.html",context! {view=>"kv",rows})
    }
}

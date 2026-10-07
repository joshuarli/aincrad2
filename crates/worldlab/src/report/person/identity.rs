use a2_analysis::{character,scales};
use a2_base::ids::PlayerId;
use super::super::{escape,codex::{Term,Word},sheets::{Ctx,Facts}};

impl Ctx<'_> {
    pub(super) fn person_identity(&self,id:PlayerId,title:&str)->String {
        let saved=self.saved;let player=&saved.world.players[id.index()];
        // Who they are: the life they had outside, where their temperament leans and what
        // their sheet holds, each in the pack's word for it and each opening what it means.
        let content=&saved.content;let sheet=&player.sheet;
        let mut who=Facts::default().add("Outside",escape(&character::first_line(content,sheet.background,sheet.age)))
            .add("Background",format!("{} · age {} · comfort food: {}",self.mention(Term::Background(sheet.background)),sheet.age,escape(&content.comfort_foods[sheet.comfort_food.index()])));
        let leanings:Vec<String>=player.traits.iter().filter_map(|(axis,value)|character::temperament_word(content,*axis,*value).map(|(word,_)|self.mention_as(Term::Trait(*axis),word))).collect();
        if !leanings.is_empty() {who=who.add(self.mention_as(Word::Temperament,character::family_words(a2_content::TraitFamily::Temperament).1),leanings.join(" · "));}
        // What they came with, and after it the ways of life they have come by since: from how
        // they spent their leisure, and from how broad a journal of firsts they kept.
        let traits:Vec<_>=sheet.traits.iter().chain(&player.nerve.leisure.lifestyle).chain(&player.whimsy.ways).copied().collect();
        // What they came with opens what it means. What they came by since opens their own history with it.
        let innate=|kind:a2_base::ids::TraitId|sheet.traits.iter().any(|(held,_)|*held==kind);
        for (family,held) in character::by_family(content,&traits) {
            who=who.add(self.mention_as(Word::of_family(family),character::family_words(family).1),held.iter().map(|(kind,level)| {
                let word=character::word(&content.traits[kind.index()],*level);
                format!("{} {}",if innate(*kind) {self.mention_as(Term::Trait(*kind),word)} else {self.mention_as(super::super::sheets::Ref::Way(id,*kind),word)},scales::numeral(*level))
            }).collect::<Vec<_>>().join(" · "));
        }
        format!("<h3>{title}</h3>{}",who.html(self.assets,"wide"))
    }
}

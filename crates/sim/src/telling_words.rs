//! What a chronicle sentence says for the things an event refers to by id: a promise by its
//! terms, a fact by what it is of, a goal, a career, a method and a deed in plain English.
//! The words are the telling pack's (`promise-*`, `fact-*`, `goal-*`, `career-*` templates);
//! this only chooses a template and names the values that fill it. A world with no words for
//! one of these says it by its raw name, as it says a whole event by its kind's name.
use a2_base::ids::{CommitmentId, GoalKindId};
use a2_content::ChronicleDomain;
use a2_protocol::{Bundle, Good, Proposal};
use crate::state::FactKey;
use crate::World;

/// `template` with each `{token}` replaced by its value.
fn filled(template: &str, values: &[(&str, String)]) -> String {
    let mut said = template.to_owned();
    for (token, value) in values { said = said.replace(&format!("{{{token}}}"), value); }
    said
}

/// A list said as the world says them elsewhere: commas, and "and" before the last.
fn listed(mut parts: Vec<String>) -> String {
    match parts.len() {
        0 => "nothing".to_owned(),
        1 => parts.remove(0),
        _ => { let last = parts.pop().expect("two or more"); format!("{} and {last}", parts.join(", ")) }
    }
}

/// A sentence begins with a capital and a name inside one does not; what a pack names as a
/// sentence ("Kept word.") is said inside another as a phrase ("kept word").
fn as_phrase(sentence: &str) -> String {
    let trimmed = sentence.trim_end_matches('.');
    let mut letters = trimmed.chars();
    letters.next().map_or_else(String::new, |first| first.to_lowercase().chain(letters).collect())
}

impl World {
    pub fn told_word(&self, name: &str) -> Option<&str> { self.telling.template(name).map(|template| template.text.as_str()) }

    /// An offer in its storylet's own sentence, the people who made it in the places `{p0}`,
    /// `{p1}` and on that the sentence leaves for them. The sentence ends at a clause here, so
    /// its full stop is left off.
    pub(crate) fn offer_words(&self, storylet: i32, cast: &[a2_base::ids::PlayerId]) -> Option<String> {
        let storylet = self.content.storylets.get(usize::try_from(storylet).ok()?)?;
        let sentence = self.told_word(&storylet.present)?;
        let names: Vec<(String, String)> = cast.iter().enumerate().map(|(place, person)| (format!("p{place}"), self.player_name(*person).to_owned())).collect();
        let values: Vec<(&str, String)> = names.iter().map(|(place, name)| (place.as_str(), name.clone())).collect();
        Some(filled(sentence, &values).trim_end_matches('.').to_owned())
    }

    /// What a bundle holds, in words.
    fn bundle_words(&self, bundle: &Bundle) -> String {
        let mut parts: Vec<String> = bundle.goods.iter().filter_map(|good| match good {
            Good::Col { amount } => Some(format!("{amount} col")),
            Good::Items { kind, qty } => Some(format!("{qty} {}", self.content.items[kind.index()].name)),
            Good::Item { item } => Some(self.content.items[self.items[item.index()].kind.index()].name.clone()),
            Good::Fact { .. } => None,
            Good::Stock { stock, amount } => Some(format!("{amount} {}", stock.name())),
            Good::Parts { part, qty } => Some(format!("{qty} {}", part.name())),
            Good::Graded { kind, grade, qty } => Some(format!("{qty} {} of grade {grade}", self.content.items[kind.index()].name)),
        }).collect();
        // Knowledge is traded by the handful, and naming every fact would say one thing a dozen times: the first is named and the rest counted.
        let facts: Vec<String> = bundle.goods.iter().filter_map(|good| match good { Good::Fact { fact } => Some(self.fact_words(FactKey { kind: fact.kind, a: fact.a, b: fact.b })), _ => None }).collect();
        if let Some((first, rest)) = facts.split_first() {
            let told = if rest.is_empty() { self.told_word("bundle-fact").map(|template| filled(template, &[("fact", first.clone())])) }
                else { self.told_word("bundle-facts").map(|template| filled(template, &[("fact", first.clone()), ("more", rest.len().to_string())])) };
            parts.push(told.unwrap_or_else(|| format!("what they knew of {}", facts.join(", "))));
        }
        listed(parts)
    }

    /// The name of a proposal's kind and the values its promise template may name, in the order
    /// `a2_content::telling::PROMISE_TERMS` lists them.
    pub fn promise_terms(&self, proposal: &Proposal) -> (&'static str, Vec<(&'static str, String)>) {
        let (content, place) = (&self.content, |at: &a2_base::ids::LocationId| self.content.locations[at.index()].name.clone());
        let by = |window: &a2_protocol::Window| window.end.day().to_string();
        let made = |recipe: &a2_base::ids::RecipeId| content.made_name(&content.recipes[recipe.index()]);
        match proposal {
            Proposal::Duel { terms, at, window, .. } => {
                let terms = self.told_word(match terms { a2_protocol::DuelTerms::FirstBlood => "duel-terms-first-blood", a2_protocol::DuelTerms::Half => "duel-terms-half", a2_protocol::DuelTerms::Death => "duel-terms-death" }).unwrap_or("a duel").to_owned();
                ("duel", vec![("terms", terms), ("at", place(at)), ("by", by(window))])
            }
            Proposal::Bribe { amount, at, window, .. } => ("bribe", vec![("amount", amount.to_string()), ("at", place(at)), ("by", by(window))]),
            Proposal::Exchange { give, want, at, window } => ("exchange", vec![("give", self.bundle_words(give)), ("want", self.bundle_words(want)), ("at", place(at)), ("by", by(window))]),
            Proposal::Commission { recipe, materials, payment, at, window, .. } => ("commission", vec![("made", made(recipe)), ("materials", self.bundle_words(materials)), ("payment", self.bundle_words(payment)), ("at", place(at)), ("by", by(window))]),
            Proposal::Pay { amount, at, window } => ("pay", vec![("amount", amount.to_string()), ("at", place(at)), ("by", by(window))]),
            Proposal::Meet { at, window } => ("meet", vec![("at", place(at)), ("by", by(window))]),
            Proposal::Escort { to, payment, window } => ("escort", vec![("to", place(to)), ("payment", self.bundle_words(payment)), ("by", by(window))]),
            Proposal::GuildAttackOrder { target } => ("guild-attack-order", vec![("target", self.player_name(*target).to_owned())]),
            Proposal::GuildBacking { challenger, bribe } => ("guild-backing", vec![("challenger", self.player_name(*challenger).to_owned()), ("bribe", bribe.to_string())]),
            Proposal::GuildPact { group, until } => ("guild-pact", vec![("group", content.bands.names[self.groups[group.index()].name.index()].clone()), ("until", until.day().to_string())]),
            Proposal::GuildMerger { group } => ("guild-merger", vec![("group", content.bands.names[self.groups[group.index()].name.index()].clone())]),
            Proposal::GuildOrder { at, window } => ("guild-order", vec![("at", place(at)), ("by", by(window))]),
            Proposal::Membership => ("membership", Vec::new()),
            Proposal::PartyInvite => ("party-invite", Vec::new()),
            Proposal::Friend => ("friend", Vec::new()),
            Proposal::RaidSignup { boss } => ("raid-signup", vec![("boss", content.bosses[boss.index()].name.clone())]),
            Proposal::Lesson { recipe, fee, at, window } => ("lesson", vec![("made", made(recipe)), ("fee", fee.to_string()), ("at", place(at)), ("by", by(window))]),
            Proposal::Apprenticeship { skill, fee, days, at, window } => ("apprenticeship", vec![("skill", content.skills[skill.index()].name.clone()), ("fee", fee.to_string()), ("days", days.to_string()), ("at", place(at)), ("by", by(window))]),
            Proposal::Outing { pastime, at, window } => ("outing", vec![("pastime", content.pastimes[pastime.index()].title.to_lowercase()), ("at", place(at)), ("by", by(window))]),
            Proposal::Spar { at, window } => ("spar", vec![("at", place(at)), ("by", by(window))]),
            Proposal::Tenancy { dwelling } => ("tenancy", vec![("dwelling", content.dwellings[dwelling.index()].name.clone())]),
            Proposal::Loan { item, at, window } => ("loan", vec![("item", content.items[self.items[item.index()].kind.index()].name.clone()), ("at", place(at)), ("by", by(window))]),
            Proposal::Date { at, window } => ("date", vec![("at", place(at)), ("by", by(window))]),
            Proposal::Marriage { at, window, .. } => ("marriage", vec![("at", place(at)), ("by", by(window))]),
            Proposal::Intimacy { at, window } => ("intimacy", vec![("at", place(at)), ("by", by(window))]),
            Proposal::Reconcile { at, window, .. } => ("reconcile", vec![("at", place(at)), ("by", by(window))]),
            Proposal::Meal { dish, at, window } => ("meal", vec![("dish", content.items[dish.index()].name.clone()), ("at", place(at)), ("by", by(window))]),
        }
    }

    /// A promise by what was agreed, as a noun phrase a sentence can hang on ("a meeting at
    /// Tolbana by day 12"). A world with no words for promises says "commitment N".
    pub fn promise_words(&self, id: CommitmentId) -> String {
        let plain = || format!("commitment {}", id.0);
        let Some(commitment) = self.standing.commitments.get(id.index()) else { return plain(); };
        let (kind, values) = self.promise_terms(&commitment.proposal);
        self.told_word(&format!("promise-{kind}")).map_or_else(plain, |template| filled(template, &values))
    }

    /// A fact by what it is of, from the template of its kind (`fact-zone-danger`: "how
    /// dangerous {a} is"), with `{a}` and `{b}` what its arguments name.
    pub fn fact_words(&self, fact: FactKey) -> String { self.fact_words_by(fact, |literal| literal.to_owned(), |_, _, plain| plain.to_owned()) }

    /// The same words for a surface that marks some of them up: `literal` renders the template's
    /// own text and `argument` renders one argument given its type, its raw value and the plain
    /// words for it. The wording is the template's either way, so every surface says a fact alike.
    pub fn fact_words_by(&self, fact: FactKey, literal: impl Fn(&str) -> String, argument: impl Fn(a2_content::FactType, u32, &str) -> String) -> String {
        let definition = &self.content.facts[fact.kind.index()];
        let words: Vec<String> = definition.args.iter().zip([fact.a, fact.b]).map(|(kind, raw)| {
            let plain = match kind.domain() {
                Some(domain) => i32::try_from(raw).ok().and_then(|id| self.domain_words(domain, id)).unwrap_or_else(|| raw.to_string()),
                None => raw.to_string(),
            };
            argument(*kind, raw, &plain)
        }).collect();
        if let Some(template) = self.told_word(&format!("fact-{}", definition.name)) {
            return filled(&literal(template), &[("a", words.first().cloned().unwrap_or_default()), ("b", words.get(1).cloned().unwrap_or_default())]);
        }
        if words.is_empty() { literal(&definition.name) } else { format!("{}({})", literal(&definition.name), words.join(", ")) }
    }

    /// What an id of a chronicle domain names, in the words a sentence wants it in. Goals and
    /// careers are the pack's English; a method is what its author says it is; a deed and a
    /// turn of fortune are phrases and not sentences.
    pub fn domain_words(&self, domain: ChronicleDomain, raw: i32) -> Option<String> {
        let index = usize::try_from(raw).ok()?;
        match domain {
            ChronicleDomain::Person => self.players.get(index).map(|player| self.player_name(player.id).to_owned()),
            ChronicleDomain::Item => Some(self.content.items[self.items.get(index)?.kind.index()].name.clone()),
            ChronicleDomain::Marriage => self.marriages.get(index).map(|bond| format!("the marriage of {} and {}", self.player_name(bond.first_spouse), self.player_name(bond.second_spouse))),
            ChronicleDomain::Group => self.groups.get(index).map(|group| self.content.bands.names[group.name.index()].clone()),
            ChronicleDomain::Expedition => Some(format!("expedition {raw}")),
            ChronicleDomain::Commitment => Some(self.promise_words(CommitmentId(u32::try_from(raw).ok()?))),
            ChronicleDomain::Goal => self.content.goals.get(index).map(|goal| self.told_word(&format!("goal-{}", goal.name)).map_or_else(|| goal.name.clone(), str::to_owned)),
            ChronicleDomain::Career => self.content.careers.get(index).map(|career| self.told_word(&format!("career-{}", career.name)).map_or_else(|| career.name.clone(), str::to_owned)),
            // Past the monsters, the bosses and the few ways to die outside a fight, a cause is a person's blow.
            ChronicleDomain::DeathCause => match index.checked_sub(self.content.monsters.len() + self.content.bosses.len() + a2_content::runtime::DEATHS_OUTSIDE_A_FIGHT.len()) {
                Some(killer) => self.players.get(killer).map(|killer| format!("{}'s blow", self.player_name(killer.id))),
                None => self.content.domain_word(domain, index),
            },
            ChronicleDomain::Method =>self.content.methods.get(index).map(|method| method.says.clone()),
            ChronicleDomain::Deed | ChronicleDomain::Fortune => self.content.domain_word(domain, index).map(|sentence| as_phrase(&sentence)),
            // A small wonder is its title and what it was like, and what it was like ends where a sentence goes on.
            ChronicleDomain::Moment => self.content.moments.get(index).map(|moment| format!("\"{}\": {}", moment.title, moment.describe.trim_end_matches('.'))),
            // A name kept as an identifier, and a trait's title, are said as the words they are inside a sentence.
            ChronicleDomain::Chest => self.content.chests.get(index).map(|chest| crate::life::making::chest_words(&self.content, chest.id)),
            ChronicleDomain::Trap | ChronicleDomain::HiddenRoom => self.content.domain_word(domain, index).map(|name| name.replace('-', " ")),
            ChronicleDomain::Trait => self.content.domain_word(domain, index).map(|title| title.to_lowercase()),
            _ => self.content.domain_word(domain, index),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_is_a_sentence_is_said_inside_another_as_a_phrase() {
        assert_eq!(as_phrase("Kept word."), "kept word");
        assert_eq!(as_phrase("Took another person's goods."), "took another person's goods");
        assert_eq!(as_phrase(""), "");
    }

    #[test]
    fn a_list_is_said_with_and_before_the_last() {
        assert_eq!(listed(Vec::new()), "nothing");
        assert_eq!(listed(vec!["120 col".into()]), "120 col");
        assert_eq!(listed(vec!["120 col".into(), "3 Hide".into(), "a Sword".into()]), "120 col, 3 Hide and a Sword");
    }

    #[test]
    fn a_template_is_filled_token_by_token() {
        assert_eq!(filled("a meeting at {at} by day {by}", &[("at", "Tolbana".into()), ("by", "12".into())]), "a meeting at Tolbana by day 12");
    }
}

//! The one teller of an outing: a sentence that leads with how it went and rests on the
//! beat that made it so. A life story, a list of outings and a raid's sheet say an outing
//! through this function and the telling pack's templates, so they cannot disagree.

use a2_base::ids::PlayerId;
use a2_content::Content;
use a2_sim::World;
use a2_sim::expedition::{Band, Expedition, Why};
use crate::told::{Entity, Told};
use crate::verdicts::{judge, purpose, Beat, Judged, Ordinary, Verdict};

/// How many wordings a template name has: itself, then `-2`, `-3` and so on while the pack has them.
fn wordings(world: &World, name: &str) -> usize {
    1 + (2..).take_while(|number| world.telling.template(&format!("{name}-{number}")).is_some()).count()
}

/// The wording of `name` that `key` chooses. The same key always chooses the same wording.
fn variant(world: &World, name: &str, key: u32) -> String {
    let count = wordings(world, name);
    let at = usize::try_from(key).expect("a key fits") % count;
    if at == 0 { name.to_owned() } else { format!("{name}-{}", at + 1) }
}

fn fill(world: &World, name: &str, values: &[(&str, Told)]) -> Told {
    let text = &world.telling.template(name).unwrap_or_else(|| panic!("missing outing template {name}")).text;
    Told::fill(name, text, values)
}

/// An outing as it is told.
pub struct Outings<'a> { world: &'a World, content: &'a Content, ordinary: Ordinary }

impl<'a> Outings<'a> {
    pub fn new(world: &'a World, content: &'a Content) -> Self { Self { world, content, ordinary: Ordinary::of(world) } }

    pub fn judged(&self, outing: &Expedition) -> Option<Judged> { judge(self.world, self.content, &self.ordinary, outing) }

    fn player(&self, id: PlayerId) -> Told { Told::naming(crate::history::player_name(self.world, self.content, id), Entity::Player(id)) }

    /// Who went and how: "alone", "leading a party of 3", "with Klein's party of 3", "on the raid against Illfang".
    /// Told from `viewpoint`'s side where there is one, and by the leader's name where there is not.
    fn how(&self, outing: &Expedition, viewpoint: Option<PlayerId>) -> Told {
        let size = Told::from(outing.members.len().to_string().as_str());
        let leader = self.player(outing.leader);
        let (name, values): (&str, Vec<(&str, Told)>) = match (outing.company, viewpoint) {
            (Band::Raid { boss, .. }, Some(_)) => ("outing-how-raid", vec![("{boss}", Told::naming(&self.content.bosses[boss.index()].name, Entity::Boss(boss)))]),
            (Band::Raid { boss, .. }, None) => ("outing-how-raid-of", vec![("{boss}", Told::naming(&self.content.bosses[boss.index()].name, Entity::Boss(boss))), ("{leader}", leader)]),
            (Band::Alone, Some(_)) => ("outing-how-alone", Vec::new()),
            (Band::Alone, None) => ("outing-how-alone-of", vec![("{leader}", leader)]),
            (Band::Party(_), Some(who)) if who == outing.leader => ("outing-how-leading", vec![("{size}", size)]),
            (Band::Party(_), _) => ("outing-how-party", vec![("{leader}", leader), ("{size}", size)]),
        };
        fill(self.world, name, &values)
    }

    /// Where it got to, with how far down the labyrinth that was.
    fn place(&self, outing: &Expedition) -> Told {
        let place = Told::naming(&self.content.locations[outing.deepest.index()].name, Entity::Location(outing.deepest));
        // A place that is itself a numbered level needs no depth said after it.
        if outing.depth == 0 || self.content.locations[outing.deepest.index()].name.contains("Level") { place } else { fill(self.world, "outing-where-deep", &[("{place}", place), ("{level}", Told::from(outing.depth.to_string().as_str()))]) }
    }

    /// What it was for, said as a clause that follows "went out", or nothing where the pack has no words for it.
    fn purpose(&self, outing: &Expedition) -> Told {
        let Some(goal) = purpose(self.world, self.content, outing) else { return Told::default(); };
        let name = format!("outing-purpose-{}", self.content.goals[goal.index()].name);
        if self.world.telling.template(&name).is_some() { fill(self.world, &name, &[]) } else { Told::default() }
    }

    fn beat(&self, outing: &Expedition, judged: &Judged) -> Told {
        let (name, values): (String, Vec<(&str, Told)>) = match judged.beat {
            // A raid went for the boss by name already, so what it did is that the lord was brought down.
            Beat::BossFell => (if matches!(outing.company, Band::Raid { .. }) { "outing-beat-boss-raid" } else { "outing-beat-boss" }.into(), Vec::new()),
            Beat::Lost(who) => ("outing-beat-lost".into(), vec![("{who}", self.player(who))]),
            Beat::Hardest(_) => ("outing-beat-hardest".into(), Vec::new()),
            Beat::Ran(_) => ("outing-beat-ran".into(), Vec::new()),
            Beat::Found => ("outing-beat-found".into(), Vec::new()),
            Beat::Trap => ("outing-beat-trap".into(), Vec::new()),
            Beat::Turned(why) => (format!("outing-beat-turned-{}", match why { Why::Hurt => "hurt", Why::PackFull => "pack", Why::RemediesGone => "remedies", Why::LostSomeone => "lost", Why::Trapped => "trapped", Why::Nerve => "nerve" }), Vec::new()),
            Beat::Nothing => ("outing-beat-nothing".into(), Vec::new()),
        };
        let _ = outing;
        fill(self.world, &name, &values)
    }

    /// The outing in a sentence, or nothing for one that is still out. `viewpoint` is whose life it is told in.
    /// An uneventful outing is told here too: a caller that folds such outings into a working
    /// stretch asks `judged` first and does not ask for its sentence.
    pub fn tell(&self, outing: &Expedition, viewpoint: Option<PlayerId>) -> Option<(Verdict, Told)> {
        let judged = self.judged(outing)?;
        let name = variant(self.world, &format!("outing-{}", judged.verdict.name()), outing.id.0);
        let values = [("{how}", self.how(outing, viewpoint)), ("{where}", self.place(outing)), ("{purpose}", self.purpose(outing)), ("{beat}", self.beat(outing, &judged))];
        Some((judged.verdict, fill(self.world, &name, &values)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ended_outing_of_a_real_run_is_told_by_its_verdict_and_the_same_way_every_time() {
        let (content, world) = crate::test_run::twelve_days();
        let outings = Outings::new(world, content);
        let mut told = 0;
        for outing in world.expeditions.iter().filter(|outing| !outing.open()) {
            let (verdict, first) = outings.tell(outing, Some(outing.leader)).expect("an ended outing is told");
            let (_, second) = outings.tell(outing, Some(outing.leader)).unwrap();
            assert_eq!(first, second, "the wording is keyed on the outing, so it never changes");
            assert!(!first.text.contains('{') && !first.text.is_empty(), "{verdict:?}: {}", first.text);
            told += 1;
        }
        assert!(told > 0);
        assert!(outings.tell(&world.expeditions.iter().find(|outing| outing.open()).cloned().unwrap_or_else(|| { let mut open = world.expeditions[0].clone(); open.ended = None; open }), None).is_none());
    }
}

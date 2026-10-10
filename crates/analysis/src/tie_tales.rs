//! A tie told as the one act it turned on: of everything that passed between two people, the thing
//! that weighed most, said first and said whole, with the day. The shape of a tie, reckoned in
//! integers from the order and direction of what passed, decides only which ties are worth a row
//! and how a sheet draws them; a tie that had nothing but proposals turned down and goods traded
//! has no act to tell and is told in none.

use a2_base::ids::{EventId, PlayerId};
use a2_content::Content;
use a2_sim::World;
use crate::ties::{Bond, Company, Ended, Standing, Tie, Valence, Wrong};
use crate::told::{Entity, Told};

/// The shape of a tie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Arc { Steadfast, Soured, Mended, Owed, OneSided, Rivals, Estranged, Bereaved, Brief }
impl Arc {
    pub const ALL: [Arc; 9] = [Arc::Steadfast, Arc::Soured, Arc::Mended, Arc::Owed, Arc::OneSided, Arc::Rivals, Arc::Estranged, Arc::Bereaved, Arc::Brief];
    pub const fn name(self) -> &'static str {
        match self { Arc::Steadfast => "steadfast", Arc::Soured => "soured", Arc::Mended => "mended", Arc::Owed => "owed", Arc::OneSided => "one-sided", Arc::Rivals => "rivals", Arc::Estranged => "estranged", Arc::Bereaved => "bereaved", Arc::Brief => "brief" }
    }
    /// Whether the tie went wrong, which a friend's label must not hide.
    pub const fn went_wrong(self) -> bool { matches!(self, Arc::Soured | Arc::Rivals | Arc::Estranged) }
}

/// The arc of a tie, from the order of what passed. `mourned` is whether the other person is dead.
pub fn arc(tie: &Tie, mourned: bool) -> Arc {
    let acts: Vec<Bond> = tie.seq.iter().map(|(_, bond)| *bond).collect();
    let last = |valence: Valence| acts.iter().rposition(|bond| bond.valence() == valence);
    let (warm_last, harm_last) = (last(Valence::Warm), last(Valence::Harm));
    let gave = |valence: Valence| acts.iter().any(|bond| bond.valence() == valence && bond.received() == Some(false));
    let took = |valence: Valence| acts.iter().any(|bond| bond.valence() == valence && bond.received() == Some(true));
    if mourned && tie.passed.iter().any(|passed| matches!(passed.bond, Bond::Mourned | Bond::MournedBy)) { return Arc::Bereaved; }
    if gave(Valence::Harm) && took(Valence::Harm) { return Arc::Rivals; }
    match (warm_last, harm_last) {
        (Some(warm), Some(harm)) if warm > harm => return Arc::Mended,
        (Some(_), Some(_)) => return Arc::Soured,
        (None, Some(_)) => return Arc::Estranged,
        _ => {}
    }
    let warm_acts = acts.iter().filter(|bond| bond.valence() == Valence::Warm).count();
    if warm_acts >= 1 && took(Valence::Warm) && !gave(Valence::Warm) { return Arc::Owed; }
    if warm_acts >= 1 && gave(Valence::Warm) && !took(Valence::Warm) { return Arc::OneSided; }
    let count: u32 = tie.passed.iter().map(|passed| passed.count).sum();
    if warm_acts >= 2 || count >= 4 { Arc::Steadfast } else { Arc::Brief }
}

/// A tie told, with the parts a gate or a page looks at. `skeleton` is the sentence with its people and days
/// taken out: the shape of the tie, the act it turned on, and whether that act was repeated. `evidence` is the
/// events the sentence is read from: the first time the act happened and, where it was repeated, the last.
pub struct TieTale { pub arc: Arc, pub told: Told, pub contradicts_friend: bool, pub skeleton: String, pub evidence: Vec<EventId> }

pub struct TieTeller<'a> { world: &'a World, content: &'a Content }

impl<'a> TieTeller<'a> {
    pub fn new(world: &'a World, content: &'a Content) -> Self { Self { world, content } }

    fn day(&self, event: EventId) -> u32 { self.world.chronicle[event.index()].time.day() }
    fn fill(&self, name: &str, values: &[(&str, Told)]) -> Told {
        let text = &self.world.telling.template(name).unwrap_or_else(|| panic!("missing tie template {name}")).text;
        Told::fill(name, text, values)
    }
    fn number(&self, number: impl ToString) -> Told { Told::from(number.to_string().as_str()) }
    /// How often, as a figure and never as a word for a quantity: "twice", "three times", "7 times".
    fn times(&self, count: u32) -> Told {
        match count { 2 => self.fill("tie-times-twice", &[]), 3 => self.fill("tie-times-thrice", &[]), _ => self.fill("tie-times", &[("{count}", self.number(count))]) }
    }

    /// The act a tie turned on: where it went wrong, the first harm of one that was mended or went on being harmed, and
    /// otherwise the heaviest warm act or loss that passed. A tie that held nothing but acts that are neither has none.
    fn turning(&self, tie: &Tie, shape: Arc) -> Option<Bond> {
        match shape {
            Arc::Soured => tie.seq.iter().rev().find(|(_, bond)| bond.valence() == Valence::Harm).map(|(_, bond)| *bond),
            Arc::Mended | Arc::Rivals | Arc::Estranged => tie.seq.iter().find(|(_, bond)| bond.valence() == Valence::Harm).map(|(_, bond)| *bond),
            _ => None,
        }.or_else(|| tie.passed.iter().find(|passed| passed.bond.valence() != Valence::Neutral || matches!(passed.bond, Bond::Mourned | Bond::MournedBy)).map(|passed| passed.bond))
    }

    /// The tie with `tie.other`, told. `standing` says whether `from` counts them a friend.
    pub fn tell(&self, tie: &Tie, standing: Option<&Standing>) -> TieTale {
        let other = Told::naming(crate::history::player_name(self.world, self.content, tie.other), Entity::Player(tie.other));
        let shape = arc(tie, tie.outlived.is_some() || !self.world.players[tie.other.index()].is_alive());
        let turned_on = self.turning(tie, shape).and_then(|bond| tie.passed.iter().find(|passed| passed.bond == bond));
        // A tie with no act to tell, however often they met, is a passing one.
        let shape = if turned_on.is_none() { Arc::Brief } else { shape };
        let act = match turned_on {
            Some(passed) => {
                let act = self.fill(&format!("tie-act-{}", passed.bond.name()), &[("{other}", other.clone()), ("{day}", self.number(self.day(passed.first)))]);
                // What happened more than once is said so after the act, with the day of the last.
                if passed.count > 1 {
                    Told::join([act, self.fill("tie-repeats", &[("{times}", self.times(passed.count)), ("{last}", self.number(self.day(passed.last)))])], "")
                } else { act }
            }
            None => Told::default(),
        };
        // A friend over a record that says otherwise is said to be so.
        let contradicts_friend = standing.is_some_and(|standing| standing.friend) && shape.went_wrong();
        let friend = if contradicts_friend { self.fill("tie-friend-against-record", &[("{other}", other)]) } else { Told::default() };
        let told = Told::join([act, friend].into_iter().filter(|part| !part.text.is_empty()), " ");
        TieTale { arc: shape, told, skeleton: format!("{}|{}|{}", shape.name(), turned_on.map_or("-", |passed| passed.bond.name()), turned_on.is_some_and(|passed| passed.count > 1)), contradicts_friend, evidence: turned_on.map_or_else(Vec::new, |passed| if passed.count > 1 { vec![passed.first, passed.last] } else { vec![passed.first] }) }
    }
}

/// A company told from what the chronicle holds of it: where and how often it hunted, what it
/// won, who steadied whom, the dates its people kept, a wedding, heirs named, and how its
/// hunting stopped where a death or a recorded wrong says so. Every clause is a count or a
/// recorded act; none is a feeling the record does not hold.
pub struct CompanyTeller<'a> { world: &'a World, content: &'a Content }

impl<'a> CompanyTeller<'a> {
    pub fn new(world: &'a World, content: &'a Content) -> Self { Self { world, content } }

    fn fill(&self, name: &str, values: &[(&str, Told)]) -> Told {
        let text = &self.world.telling.template(name).unwrap_or_else(|| panic!("missing company template {name}")).text;
        Told::fill(name, text, values)
    }
    fn who(&self, id: PlayerId) -> Told { Told::naming(crate::history::player_name(self.world, self.content, id), Entity::Player(id)) }
    fn day(&self, time: a2_base::SimTime) -> Told { Told::from(time.day().to_string().as_str()) }
    /// "A and B", "A, B and C".
    fn people(&self, ids: &[PlayerId]) -> Told {
        let names: Vec<Told> = ids.iter().map(|id| self.who(*id)).collect();
        match names.split_last() {
            Some((last, rest)) if !rest.is_empty() => Told::join([Told::join(rest.iter().cloned(), ", "), last.clone()], " and "),
            Some((only, _)) => only.clone(),
            None => Told::default(),
        }
    }
    /// How often: "once", "twice", "11 times".
    fn times(&self, count: u32) -> Told {
        match count { 1 => self.fill("company-times-once", &[]), 2 => self.fill("company-times-twice", &[]), _ => self.fill("company-times-many", &[("{n}", Told::from(count.to_string().as_str()))]) }
    }

    /// What the company did and was to one another, in a few sentences.
    pub fn tell(&self, company: &Company) -> Told {
        let roster = self.people(&company.members);
        let won = match company.wins { 0 => Told::default(), 1 => self.fill("company-won-one", &[]), wins => self.fill("company-won-many", &[("{n}", Told::from(wins.to_string().as_str()))]) };
        let hunts = u32::try_from(company.hunts.len()).expect("hunts fit");
        let mut parts = vec![match (company.grounds.as_slice(), company.grounds.first()) {
            ([_], Some((place, _))) => self.fill("company-hunted-at", &[("{roster}", roster), ("{ground}", self.place(*place)), ("{times}", self.times(hunts)), ("{won}", won)]),
            (_, Some((place, _))) => self.fill("company-hunted-about", &[("{roster}", roster), ("{ground}", self.place(*place)), ("{times}", self.times(hunts)), ("{won}", won)]),
            (_, None) => self.fill("company-hunted", &[("{roster}", roster), ("{times}", self.times(hunts)), ("{won}", won)]),
        }];
        parts.extend(self.quarry(company));
        let shared = &company.shared;
        match (company.members.len(), shared.steadied.as_slice()) {
            (_, []) => {}
            (2, [(a, b, x)]) => parts.push(self.fill("company-steadied-one", &[("{a}", self.who(*a)), ("{b}", self.who(*b)), ("{x}", self.times(*x))])),
            (2, [(a, b, x), (_, _, y)]) => parts.push(self.fill("company-steadied-both", &[("{a}", self.who(*a)), ("{b}", self.who(*b)), ("{x}", self.times(*x)), ("{y}", self.times(*y))])),
            (_, all) => parts.push(self.fill("company-steadied-all", &[("{times}", self.times(all.iter().map(|(_, _, count)| *count).sum()))])),
        }
        match shared.dates { 0 => {} 1 => parts.push(self.fill("company-dates-one", &[])), dates => parts.push(self.fill("company-dates-many", &[("{n}", Told::from(dates.to_string().as_str()))])) }
        for (at, a, b) in &shared.weddings { parts.push(self.fill("company-wed", &[("{a}", self.who(*a)), ("{b}", self.who(*b)), ("{day}", self.day(*at))])); }
        match shared.heirs.as_slice() {
            [(first_at, owner, heir), (second_at, back_owner, back_heir)] if owner == back_heir && heir == back_owner => parts.push(self.fill("company-heirs-each", &[("{a}", self.who(*owner)), ("{da}", self.day(*first_at)), ("{b}", self.who(*back_owner)), ("{db}", self.day(*second_at))])),
            heirs => for (at, owner, heir) in heirs { parts.push(self.fill("company-heir", &[("{owner}", self.who(*owner)), ("{heir}", self.who(*heir)), ("{day}", self.day(*at))])); },
        }
        Told::join(parts, " ")
    }

    /// What they fought and what it brought, from the fights the run kept of exactly these people: the creature they met most and the
    /// col that came of those fights. Nothing is said of fights the run did not keep.
    fn quarry(&self, company: &Company) -> Option<Told> {
        let kept: Vec<&a2_sim::bridge::FightRecord> = company.fights.iter().filter_map(|id| self.world.fights.binary_search_by_key(id, |fight| fight.id).ok().map(|at| &self.world.fights[at])).collect();
        let mut met: Vec<(a2_base::ids::MonsterId, u32)> = Vec::new();
        for fight in kept.iter().filter(|fight| fight.boss.is_none()) {
            match met.iter_mut().find(|(monster, _)| *monster == fight.monster) { Some((_, count)) => *count += 1, None => met.push((fight.monster, 1)) }
        }
        met.sort_by_key(|(monster, count)| (std::cmp::Reverse(*count), *monster));
        let (monster, most) = *met.first()?;
        let label = &self.content.monsters[monster.index()].name;
        let quarry = Told::fill("company-quarry", "a {name}", &[("{name}", Told::naming(label, Entity::Monster(monster)))]);
        let col: u32 = kept.iter().flat_map(|fight| fight.rewards.iter()).filter(|reward| company.members.contains(&reward.player)).map(|reward| reward.col).sum();
        let take = if col == 0 { Told::default() } else { self.fill("company-take", &[("{col}", Told::from(crate::outings::grouped(u64::from(col)).as_str()))]) };
        let fights = u32::try_from(kept.len()).expect("fights fit");
        let values = [("{n}", Told::from(fights.to_string().as_str())), ("{most}", Told::from(most.to_string().as_str())), ("{quarry}", quarry), ("{take}", take)];
        Some(self.fill(if fights == 1 { "company-quarry-one" } else { "company-quarry" }, &values))
    }

    /// How their hunting stopped, where a death, a recorded wrong or still being together says so.
    /// A roster that merely stopped hunting together has nothing told of its end.
    pub fn ended(&self, company: &Company) -> Option<Told> {
        match company.ended {
            Ended::Together => Some(self.fill("company-ended-together", &[("{day}", self.day(self.world.time))])),
            Ended::Died { who, at } => Some(self.fill("company-ended-died", &[("{who}", self.who(who)), ("{day}", self.day(at))])),
            Ended::Quarrel { wrong, by, against, at, .. } => Some(self.fill(match wrong { Wrong::LeftOnTheGround => "company-ended-quarrel-ground", Wrong::BrokenWord => "company-ended-quarrel-word" }, &[("{by}", self.who(by)), ("{against}", self.who(against)), ("{day}", self.day(at))])),
            Ended::Apart => None,
        }
    }

    /// The whole of it for a list: what they did, then how it ended.
    pub fn row(&self, company: &Company) -> Told {
        let ended = self.ended(company);
        Told::join([self.tell(company)].into_iter().chain(ended), " ")
    }

    fn place(&self, place: a2_base::ids::LocationId) -> Told { Told::naming(&self.content.locations[place.index()].name, Entity::Location(place)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ties::{standings, Passed};

    fn tie(seq: &[Bond], outlived: bool) -> Tie {
        let passed = seq.iter().enumerate().map(|(at, bond)| Passed { bond: *bond, count: 1, first: EventId(u32::try_from(at).unwrap()), last: EventId(u32::try_from(at).unwrap()), weight: 100 }).collect();
        Tie { other: PlayerId(1), weight: 0, passed, met: Some(EventId(0)), seq: seq.iter().enumerate().filter(|(_, bond)| bond.valence() != Valence::Neutral).map(|(at, bond)| (EventId(u32::try_from(at).unwrap()), *bond)).collect(), talked: 0, fights: Vec::new(), outlived: outlived.then_some(a2_base::SimTime(5)) }
    }

    /// Every arc, reached by the order and direction of what passed, with a near miss that lacked it.
    #[test]
    fn each_arc_is_reached_by_what_decides_it_and_missed_without_it() {
        use Bond::*;
        let arcs = |seq: &[Bond]| arc(&tie(seq, false), false);
        assert_eq!(arcs(&[Befriended, KeptWordTo, WordKeptBy]), Arc::Steadfast);
        assert_eq!(arcs(&[Befriended]), Arc::Brief, "near miss: one act is not a constant");
        assert_eq!(arcs(&[Befriended, KeptWordTo, BrokeWordTo]), Arc::Soured);
        assert_eq!(arcs(&[BrokeWordTo, Befriended]), Arc::Mended);
        assert_eq!(arcs(&[BrokeWordTo, Befriended, KeptWordTo]), Arc::Mended, "the harm came first, so it was mended and not soured");
        assert_eq!(arcs(&[SavedBy, TendedBy]), Arc::Owed);
        assert_eq!(arcs(&[Saved, Tended]), Arc::OneSided);
        assert_eq!(arcs(&[BrokeWordTo, WordBrokenBy]), Arc::Rivals);
        assert_eq!(arcs(&[BrokeWordTo]), Arc::Estranged, "harm only, one way");
        assert_eq!(arc(&tie(&[Befriended, Mourned], true), true), Arc::Bereaved);
        assert_eq!(arc(&tie(&[Befriended, Mourned], false), false), Arc::Brief, "near miss: nobody mourned and nobody is gone");
        assert!(Arc::Soured.went_wrong() && Arc::Rivals.went_wrong() && Arc::Estranged.went_wrong() && !Arc::Mended.went_wrong());
        assert_eq!(Arc::ALL.iter().map(|arc| arc.name()).collect::<std::collections::BTreeSet<_>>().len(), 9);
    }

    /// An act seen from either side is one act: the mirror of a mirror is itself, it keeps its warmth and flips its direction.
    #[test]
    fn every_mirrored_pair_is_one_act_seen_from_both_sides() {
        use Bond::*;
        let all = [Befriended, HuntedWith, SavedBy, Saved, LeftBehindBy, LeftBehind, Traded, SoldKnowledgeTo, BoughtKnowledgeFrom, KeptWordTo, WordKeptBy, BrokeWordTo, WordBrokenBy, TurnedAway, TurnedAwayBy, MovedInWith, JoinedBy, MovedOutOn, LeftBy, Mourned, MournedBy, Tended, TendedBy, MisledBy, Misled, KeptCompany, Taught, TaughtBy, NamedHeir, NamedHeirBy, InheritedFrom, LeftTo, Wed, Intimate, DateKept, Steadied, SteadiedBy];
        let names: std::collections::BTreeSet<_> = all.iter().map(|bond| bond.name()).collect();
        assert_eq!(names.len(), all.len(), "each bond has a name of its own");
        for bond in all {
            assert_eq!(bond.mirror().mirror(), bond);
            assert_eq!(bond.mirror().valence(), bond.valence());
            assert_eq!(bond.mirror().received(), bond.received().map(|received| !received));
        }
    }

    /// The one act a tie turned on leads the sentence, with its day, and a repeat is said once and as a sentence about repeating.
    #[test]
    fn a_tie_is_told_as_the_act_it_turned_on_and_a_repeat_is_said_once_with_its_last_day() {
        let (content, world) = crate::test_run::twelve_days();
        let ties = crate::ties::Ties::new(world, content);
        let teller = TieTeller::new(world, content);
        let (mut told, mut repeated) = (0, 0);
        for player in &world.players {
            for tie in ties.of(world, player.id) {
                let tale = teller.tell(&tie, None);
                if tale.arc == Arc::Brief { continue; }
                told += 1;
                let text = &tale.told.text;
                assert!(text.chars().next().is_some_and(char::is_uppercase) && !text.starts_with("They first"), "the act leads: {text}");
                for old in ["nothing was ever settled", "again and again", "was a constant", " reads "] { assert!(!text.contains(old), "{old}: {text}"); }
                assert!(!text.starts_with("With "), "{text}");
                if text.contains("It happened") { repeated += 1; assert_eq!(text.matches("It happened").count(), 1, "{text}"); assert!(text.contains(", the last on day "), "{text}"); }
            }
        }
        assert!(told > 0, "a real run has ties worth a row");
        let _ = repeated;
    }

    #[test]
    fn a_real_run_tells_every_tie_with_a_shape_and_a_friend_over_a_soured_tie_is_said_so() {
        let (content, world) = crate::test_run::twelve_days();
        let ties = crate::ties::Ties::new(world, content);
        let teller = TieTeller::new(world, content);
        let mut shapes = std::collections::BTreeSet::new();
        for player in &world.players {
            let standings = standings(world, player.id);
            for tie in ties.of(world, player.id) {
                let standing = standings.iter().find(|(to, _)| *to == tie.other).map(|(_, standing)| standing);
                let tale = teller.tell(&tie, standing);
                assert!(!tale.told.text.contains('{') && !tale.told.text.contains("  "), "{}", tale.told.text);
                let words: Vec<&str> = tale.told.text.split_whitespace().collect();
                assert!(!words.windows(3).any(|run| run[0] == "and" && run[1].chars().all(|letter| letter.is_ascii_digit()) && run[2].starts_with("more")), "no tie is cut off with a count: {}", tale.told.text);
                if tale.contradicts_friend { assert!(tale.told.text.contains("against the record"), "{}", tale.told.text); }
                shapes.insert(tale.arc);
            }
        }
        assert!(shapes.len() >= 2, "a real run's ties are not all one shape: {shapes:?}");
    }
}

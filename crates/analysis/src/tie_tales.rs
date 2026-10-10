//! A tie told as a sentence about two people with a shape: how they met, the act it turned
//! on and where it stands, in place of a tally of the heaviest things that passed.
//!
//! The shape is an arc, reckoned in integers from the order and direction of what passed.
//! Where a scale's absolute word fails to tell ties apart (nearly every tie is "wary"), the
//! standing is said relative to this world instead.

use a2_base::ids::{EventId, PlayerId};
use a2_content::Content;
use a2_content::runtime::ScaleName;
use a2_sim::World;
use crate::scales;
use crate::ties::{standings, Bond, Company, Ended, Standing, Tie, Valence, Wrong};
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

/// Where each scale's figures fall across every tie of a world, for saying a standing relative to it.
pub struct Relative { sorted: [Vec<i32>; 3], crowded: [Option<String>; 3], common: [std::collections::BTreeSet<String>; 3] }
impl Relative {
    pub fn new(world: &World, content: &Content) -> Self {
        let mut sorted = [Vec::new(), Vec::new(), Vec::new()];
        for player in &world.players {
            for (_, standing) in standings(world, player.id).into_iter().filter(|(_, standing)| standing.familiarity > 0) {
                sorted[0].push(standing.affinity); sorted[1].push(standing.trust); sorted[2].push(standing.respect);
            }
        }
        for figures in &mut sorted { figures.sort_unstable(); }
        // A word that more than a seventh of all ties wear tells one tie from another very little.
        let mut common: [std::collections::BTreeSet<String>; 3] = Default::default();
        for (at, name) in [ScaleName::Warmth, ScaleName::Trust, ScaleName::Respect].into_iter().enumerate() {
            let mut counts = std::collections::BTreeMap::<String, usize>::new();
            for value in &sorted[at] { *counts.entry(scales::read(content, name, *value).short()).or_default() += 1; }
            common[at] = counts.into_iter().filter(|(_, count)| count * 7 > sorted[at].len()).map(|(word, _)| word).collect();
        }
        let crowded = {
            let crowding = crate::ties::descriptor_crowding(world, content);
            let find = |scale: &str| crowding.iter().find(|crowd| crowd.scale == scale).filter(|crowd| u64::from(crowd.held) * 1000 > u64::from(crowd.of) * 600).map(|crowd| crowd.word.clone());
            [find("warmth"), find("trust"), find("respect")]
        };
        Self { sorted, crowded, common }
    }
    /// How far up this world's figures a value stands, in thousandths.
    fn percentile(&self, scale: usize, value: i32) -> i64 {
        let figures = &self.sorted[scale];
        if figures.is_empty() { return 500; }
        let below = figures.partition_point(|figure| *figure < value);
        let through = figures.partition_point(|figure| *figure <= value);
        i64::try_from((below + through) * 500 / figures.len()).expect("a percentile fits")
    }
}

/// What a tie says of where it stands now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stands {
    /// A word of the scale that tells this tie from most.
    Word { scale: &'static str, word: String, warm: bool },
    /// Higher or lower than most ties of this world on the scale.
    Than { scale: &'static str, high: bool },
    Nothing,
}

/// A tie told, with the parts a gate or a page looks at.
/// `skeleton` is the sentence with its people and days taken out: how it began, what it turned on and where it stands.
pub struct TieTale { pub arc: Arc, pub told: Told, pub stands: Stands, pub contradicts_friend: bool, pub skeleton: String }

pub struct TieTeller<'a> { world: &'a World, content: &'a Content, relative: Relative }

impl<'a> TieTeller<'a> {
    pub fn new(world: &'a World, content: &'a Content) -> Self { Self { world, content, relative: Relative::new(world, content) } }

    fn day(&self, event: EventId) -> u32 { self.world.chronicle[event.index()].time.day() }
    fn fill(&self, name: &str, values: &[(&str, Told)]) -> Told {
        let text = &self.world.telling.template(name).unwrap_or_else(|| panic!("missing tie template {name}")).text;
        Told::fill(name, text, values)
    }
    fn number(&self, number: impl ToString) -> Told { Told::from(number.to_string().as_str()) }

    /// The standing most worth saying: a word that tells this tie from most, else how far from most it is.
    fn stands(&self, standing: &Standing) -> Stands {
        let content = self.content;
        let scales = [("warmth", ScaleName::Warmth, standing.affinity), ("trust", ScaleName::Trust, standing.trust), ("respect", ScaleName::Respect, standing.respect)];
        let mut best: Option<(i64, Stands)> = None;
        for (index, (scale, name, value)) in scales.into_iter().enumerate() {
            let word = scales::read(content, name, value).short();
            let percentile = self.relative.percentile(index, value);
            let (distance, stands) = if self.relative.common[index].contains(&word) {
                // The word is the one most ties wear, so it says nothing: say how this tie stands among the rest.
                (percentile.abs_diff(500) as i64, if percentile >= 800 { Stands::Than { scale, high: true } } else if percentile <= 200 { Stands::Than { scale, high: false } } else { Stands::Nothing })
            } else {
                (1000 + (percentile.abs_diff(500) as i64), Stands::Word { scale, word, warm: value > 0 })
            };
            if stands != Stands::Nothing && best.as_ref().is_none_or(|(held, _)| distance > *held) { best = Some((distance, stands)); }
        }
        best.map_or(Stands::Nothing, |(_, stands)| stands)
    }

    /// Whether a tie shows a word that most ties wear, which tells a reader nothing.
    pub fn shows_crowded(&self, stands: &Stands) -> bool {
        match stands { Stands::Word { scale, word, .. } => { let at = ["warmth", "trust", "respect"].iter().position(|known| known == scale).expect("a known scale"); self.relative.crowded[at].as_deref() == Some(word.as_str()) } _ => false }
    }

    /// The tie of `from` with `tie.other`, told. `friend` is whether `from` counts them a friend.
    pub fn tell(&self, from: PlayerId, tie: &Tie, standing: Option<&Standing>) -> TieTale {
        let other = Told::naming(crate::history::player_name(self.world, self.content, tie.other), Entity::Player(tie.other));
        let shape = arc(tie, tie.outlived.is_some() || !self.world.players[tie.other.index()].is_alive());
        // What the tie turned on: where it went wrong, where it was mended, and otherwise the heaviest thing that passed.
        let turning = match shape {
            Arc::Soured => tie.seq.iter().rev().find(|(_, bond)| bond.valence() == Valence::Harm).map(|(_, bond)| *bond),
            Arc::Mended | Arc::Rivals | Arc::Estranged => tie.seq.iter().find(|(_, bond)| bond.valence() == Valence::Harm).map(|(_, bond)| *bond),
            _ => None,
        }.or_else(|| tie.passed.iter().find(|passed| passed.bond.valence() != Valence::Neutral || matches!(passed.bond, Bond::Mourned | Bond::MournedBy)).map(|passed| passed.bond));
        // How they met is told only when nothing recorded between them came earlier, and not again when the act it turned on is that very event.
        let turning_first = turning.and_then(|bond| tie.passed.iter().find(|passed| passed.bond == bond)).map(|passed| passed.first);
        let met = tie.met.filter(|met| tie.passed.iter().all(|passed| passed.first >= *met) && turning_first != Some(*met));
        let mut began_kind = String::new();
        let began = match met {
            Some(event) => {
                let kind = &self.content.chronicle_kinds[self.world.chronicle[event.index()].kind.index()].name;
                began_kind = kind.clone();
                let name = format!("tie-began-{kind}");
                let name = if self.world.telling.template(&name).is_some() { name } else { "tie-began-other".to_owned() };
                self.fill(&name, &[("{day}", self.number(self.day(event))), ("{other}", other.clone())])
            }
            None => Told::default(),
        };
        let turn = match turning.and_then(|bond| tie.passed.iter().find(|passed| passed.bond == bond)) {
            Some(passed) => {
                let act = self.fill(&format!("tie-act-{}", passed.bond.name()), &[("{other}", other.clone()), ("{day}", self.number(self.day(passed.first)))]);
                if passed.count > 1 {
                    let (from_day, to_day) = (self.day(passed.first), self.day(passed.last));
                    let often = self.fill(if from_day == to_day { "tie-often-one-day" } else { "tie-often" }, &[("{act}", act), ("{times}", Told::from(crate::history::times_word(self.world, usize::try_from(passed.count).expect("a count fits")).as_str())), ("{from}", self.number(self.day(passed.first))), ("{to}", self.number(self.day(passed.last)))]);
                    often
                } else { act }
            }
            None => Told::default(),
        };
        let stands = standing.map_or(Stands::Nothing, |standing| self.stands(standing));
        let said = match &stands {
            // A tie that went wrong and is still warm is said to be so, not left to read as a contradiction.
            Stands::Word { scale, word, warm } => self.fill(if *warm && shape.went_wrong() { "tie-stands-word-still" } else { "tie-stands-word" }, &[("{scale}", self.fill(&format!("tie-scale-{scale}"), &[])), ("{word}", Told::from(word.as_str())), ("{other}", other.clone())]),
            Stands::Than { scale, high } => self.fill(match (*high, shape.went_wrong()) { (true, true) => "tie-stands-high-still", (true, false) => "tie-stands-high", (false, _) => "tie-stands-low" }, &[("{scale}", self.fill(&format!("tie-scale-{scale}"), &[])), ("{other}", other.clone())]),
            Stands::Nothing => Told::default(),
        };
        // A friend over a record that says otherwise is said to be so.
        let contradicts_friend = standing.is_some_and(|standing| standing.friend) && shape.went_wrong();
        let friend = if contradicts_friend { self.fill("tie-friend-against-record", &[("{other}", other.clone())]) } else { Told::default() };
        // The wording is chosen by the pair, so the same tie is always told the same way.
        let name = from.0 + tie.other.0;
        let wording = {
            let base = format!("tie-{}", shape.name());
            let count = 1 + (2..).take_while(|number| self.world.telling.template(&format!("{base}-{number}")).is_some()).count();
            let at = usize::try_from(name).expect("a key fits") % count;
            if at == 0 { base } else { format!("{base}-{}", at + 1) }
        };
        let lead = self.fill(&wording, &[("{other}", other)]);
        let told = Told::join([lead, began, turn, friend, said].into_iter().filter(|part| !part.text.is_empty()), " ");
        TieTale { arc: shape, told, skeleton: format!("{}|{began_kind}|{}|{stands:?}", shape.name(), turning.map_or("-", |bond| bond.name())), stands, contradicts_friend }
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
    use crate::ties::Passed;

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
                let tale = teller.tell(player.id, &tie, standing);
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

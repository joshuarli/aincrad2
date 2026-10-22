//! A tie told as the one act it turned on: of everything that passed between two people, the thing
//! that weighed most, said first and said whole, with the day. The shape of a tie, reckoned in
//! integers from the order and direction of what passed, decides only which ties are worth a row
//! and how a sheet draws them; a tie that had nothing but proposals turned down and goods traded
//! has no act to tell and is told in none.

use a2_base::ids::{EventId, PlayerId};
use a2_content::{runtime::ChronicleName, Content};
use a2_protocol::{Good, Proposal};
use a2_sim::World;
use crate::ties::{Bond, Company, Ended, Passed, Standing, Tie, Valence, Wrong};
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
/// taken out: the shape of the tie and the wording of the act it turned on. `evidence` is the
/// events the sentence is read from. `marriage` is whether the tie is told as a marriage, which a friend's label
/// does not describe.
pub struct TieTale { pub arc: Arc, pub told: Told, pub contradicts_friend: bool, pub marriage: bool, pub skeleton: String, pub evidence: Vec<EventId> }

pub struct TieTeller<'a> { world: &'a World, content: &'a Content }

/// What a promise was about, without the day it fell due and without a fee of nothing: "a meeting at Hornet Cave", and not "a meeting
/// at Hornet Cave by day 34".
fn trimmed_deed(words: &str) -> String {
    let words = words.replace(", for 0 col,", ",").replace(" for 0 col", "");
    match words.rfind(" by day ") {
        Some(at) if words[at + " by day ".len()..].chars().all(|letter| letter.is_ascii_digit()) => words[..at].to_owned(),
        _ => words,
    }
}

/// How much a kind of thing that passed between two people counts toward being the one thing told of them. A
/// marriage and its endings outweigh any single act; after them come the acts that put a life or a body at risk,
/// then faith broken, a mourning or a leaving behind, then everything else warm or heavy. Nothing the record holds
/// as neutral is told.
fn gravity(bond: Bond) -> u8 {
    match bond {
        Bond::Wed | Bond::Widowed | Bond::LeftWidowed | Bond::Separated | Bond::SeparatedBy | Bond::Unfaithful | Bond::Betrayed => 4,
        Bond::Killed | Bond::KilledBy | Bond::Dueled | Bond::Saved | Bond::SavedBy | Bond::Intimate => 3,
        Bond::BrokeWordTo | Bond::WordBrokenBy | Bond::LeftBehind | Bond::LeftBehindBy | Bond::Mourned | Bond::MournedBy => 2,
        _ if bond.valence() != Valence::Neutral => 1,
        _ => 0,
    }
}


/// How much a promise was about, as the thing a broken word is told by: nothing for what costs the one who breaks it nothing (a lesson given for no
/// fee, a meal, an outing, a bout, a friendship, a place in a party or a band, a muster), a little for a meeting, a lesson paid for, a date, a
/// private hour, a loan, a home or a talk to settle a wrong, and the most for what is bargained over, sworn or staked.
fn stake(proposal: &Proposal) -> u8 {
    match proposal {
        Proposal::Meal { .. } | Proposal::Outing { .. } | Proposal::Spar { .. } | Proposal::Friend | Proposal::PartyInvite | Proposal::Membership | Proposal::GuildOrder { .. } => 0,
        Proposal::Lesson { fee: 0, .. } => 0,
        Proposal::Meet { .. } | Proposal::Lesson { .. } | Proposal::Date { .. } | Proposal::Intimacy { .. } | Proposal::Loan { .. } | Proposal::Tenancy { .. } | Proposal::Reconcile { .. } => 1,
        _ => 2,
    }
}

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
        match count { 1 => self.fill("tie-times-once", &[]), 2 => self.fill("tie-times-twice", &[]), 3 => self.fill("tie-times-thrice", &[]), _ => self.fill("tie-times", &[("{count}", self.number(count))]) }
    }
    fn player(&self, id: PlayerId) -> Told { Told::naming(crate::history::player_name(self.world, self.content, id), Entity::Player(id)) }
    fn named_goods(&self, bundle: &a2_protocol::Bundle, candidates: &mut Vec<(String, Entity)>) {
        for good in &bundle.goods {
            let kind = match good {
                Good::Items { kind, .. } | Good::Graded { kind, .. } => Some(*kind),
                Good::Item { item } => self.world.items.get(item.index()).map(|item| item.kind),
                _ => None,
            };
            if let Some(kind) = kind {
                candidates.push((self.content.items[kind.index()].name.clone(), Entity::Kind(kind)));
            }
        }
    }

    /// What a promise was about, as the world words promises, where the event records the promise: the thing promised and where, without the
    /// day it was due by and a fee that was nothing.
    fn deed(&self, event: EventId) -> Option<Told> {
        let promise = self.world.chronicle[event.index()].commitment?;
        let commitment = self.world.standing.commitments.get(promise.index())?;
        let text = trimmed_deed(&self.world.promise_words(promise));
        let mut candidates = Vec::<(String, Entity)>::new();
        match &commitment.proposal {
            Proposal::Exchange { give, want, .. } => {
                self.named_goods(give, &mut candidates);
                self.named_goods(want, &mut candidates);
            }
            Proposal::Commission { recipe, materials, payment, .. } => {
                if let a2_content::Made::Item(kind) = self.content.recipes[recipe.index()].makes {
                    candidates.push((self.content.items[kind.index()].name.clone(), Entity::Kind(kind)));
                }
                self.named_goods(materials, &mut candidates);
                self.named_goods(payment, &mut candidates);
            }
            Proposal::GuildAttackOrder { target } => candidates.push((
                crate::history::player_name(self.world, self.content, *target).to_owned(), Entity::Player(*target),
            )),
            Proposal::GuildBacking { challenger, .. } => candidates.push((
                crate::history::player_name(self.world, self.content, *challenger).to_owned(), Entity::Player(*challenger),
            )),
            Proposal::RaidSignup { boss } => {
                let boss = &self.content.bosses[boss.index()];
                candidates.push((boss.name.clone(), Entity::Boss(boss.id)));
            }
            Proposal::Lesson { recipe, .. } => {
                if let a2_content::Made::Item(kind) = self.content.recipes[recipe.index()].makes {
                    candidates.push((self.content.items[kind.index()].name.clone(), Entity::Kind(kind)));
                }
            }
            Proposal::Loan { item, .. } => {
                if let Some(item) = self.world.items.get(item.index()) {
                    candidates.push((self.content.items[item.kind.index()].name.clone(), Entity::Kind(item.kind)));
                }
            }
            Proposal::Meal { dish, .. } => candidates.push((
                self.content.items[dish.index()].name.clone(), Entity::Kind(*dish),
            )),
            _ => {}
        }
        candidates.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
        let mut mentions = Vec::new();
        for (name, entity) in candidates {
            if name.is_empty() { continue; }
            let mut offset = 0;
            while let Some(relative) = text[offset..].find(&name) {
                let start = offset + relative;
                let end = start + name.len();
                let left_boundary = text[..start].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
                let right_boundary = text[end..].chars().next().is_none_or(|c| !c.is_alphanumeric());
                let free = mentions.iter().all(|mention: &crate::told::Mentioned| end <= mention.range.start || start >= mention.range.end);
                if left_boundary && right_boundary && free {
                    mentions.push(crate::told::Mentioned { range: start..end, entity });
                    break;
                }
                offset = end;
                if offset >= text.len() { break; }
            }
        }
        mentions.sort_by_key(|mention| mention.range.start);
        Some(Told { text, mentions })
    }
    /// The creature or boss a rescue was from, as the rescue records it.
    fn opponent(&self, event: EventId) -> Option<(Told, bool)> {
        let value = usize::try_from(self.world.chronicle[event.index()].value).ok()?;
        match self.content.monsters.get(value) {
            Some(monster) => Some((Told::naming(&monster.name, Entity::Monster(monster.id)), false)),
            None => self.content.bosses.get(value - self.content.monsters.len()).map(|boss| (Told::naming(&boss.name, Entity::Boss(boss.id)), true)),
        }
    }
    fn shared_foe(&self, from: Option<PlayerId>, tie: &Tie) -> Option<Told> {
        let outing_foe=from.and_then(|from|self.world.expeditions.iter().rev().filter(|outing|outing.members.binary_search(&from).is_ok()&&outing.members.binary_search(&tie.other).is_ok()).find_map(|outing|{
            outing.detail.as_ref()?.log.iter().rev().find_map(|entry|match entry.what {
                a2_sim::expedition::Logged::Fight {monster,boss,..}=>match boss {
                    Some(boss)=>self.content.bosses.get(boss.index()).map(|boss|Told::naming(&boss.name,Entity::Boss(boss.id))),
                    None=>self.content.monsters.get(monster.index()).map(|monster|Told::naming(&monster.name,Entity::Monster(monster.id))),
                },
                a2_sim::expedition::Logged::Event {..}=>None,
            })
        }));
        outing_foe.or_else(||tie.fights.iter().rev().find_map(|id| {
            let fight=self.world.fights.iter().find(|fight|fight.id==*id)?;
            match fight.boss {
                Some(boss)=>self.content.bosses.get(boss.index()).map(|boss|Told::naming(&boss.name,Entity::Boss(boss.id))),
                None=>self.content.monsters.get(fight.monster.index()).map(|monster|Told::naming(&monster.name,Entity::Monster(monster.id))),
            }
        }))
    }
    fn shared_hunter(&self, from: PlayerId, tie: &Tie) -> Option<Told> {
        let hunt = self.content.runtime.chronicle(ChronicleName::PartyHunt)?;
        self.world.chronicle.iter().rev().find_map(|event| {
            if event.kind != hunt || !event.actors.contains(&from) || !event.actors.contains(&tie.other) { return None; }
            event.actors.iter().copied().find(|who| *who != from && *who != tie.other).map(|who| self.player(who))
        })
    }
    fn shared_friend(&self, from: PlayerId, tie: &Tie) -> Option<Told> {
        let known_by_other = &self.world.players[tie.other.index()].relations;
        self.world.players[from.index()].relations.iter().filter(|edge| edge.friend)
            .filter_map(|edge| {
                let at = known_by_other.binary_search_by_key(&edge.to, |known| known.to).ok()?;
                let other = &known_by_other[at];
                other.friend.then_some((edge, other))
            })
            .filter(|(edge, _)| edge.to != from && edge.to != tie.other)
            .max_by_key(|(edge, other)| (edge.friend && other.friend, edge.familiarity.min(other.familiarity), edge.familiarity.get() + other.familiarity.get(), std::cmp::Reverse(edge.to)))
            .map(|(edge, _)| self.player(edge.to))
    }
    fn death_foe(&self, tie: &Tie, lead: &Passed) -> Option<Told> {
        let event = &self.world.chronicle[lead.first.index()];
        let deceased = match lead.bond {
            Bond::Mourned | Bond::Widowed => Some(tie.other),
            Bond::MournedBy | Bond::LeftWidowed => event.actors.first().copied(),
            _ => None,
        }?;
        match crate::why::death_cause(self.world, self.content, deceased)? {
            crate::why::DeathCause::Monster(id) => {
                let monster = &self.content.monsters[id.index()];
                Some(Told::naming(&monster.name, Entity::Monster(id)))
            }
            crate::why::DeathCause::Boss(id) => {
                let boss = &self.content.bosses[id.index()];
                Some(Told::naming(&boss.name, Entity::Boss(id)))
            }
            _ => None,
        }
    }

    /// The marriage of a tie told as a short course: the wedding, then what became of it, in the order it happened.
    /// What came after the wedding is told only as the record has it: a death, a leaving, a vow broken and with whom.
    fn marriage(&self, tie: &Tie, other: &Told) -> (Told, Vec<EventId>, String) {
        let mut acts: Vec<&Passed> = tie.passed.iter().filter(|passed| gravity(passed.bond) == 4).collect();
        acts.sort_by_key(|passed| (passed.first, passed.bond));
        let wedding = acts.iter().find(|passed| passed.bond == Bond::Wed).map(|passed| self.day(passed.first));
        let mut sentences = Vec::new();
        // The one a broken vow was broken with is the second one the event names.
        let lover_of = |passed: &Passed| self.world.chronicle[passed.first.index()].actors.get(1).copied().map_or_else(Told::default, |lover| self.player(lover));
        // Where each broke it, it is one sentence about the marriage, told at the first of the two.
        let both = acts.iter().find(|passed| passed.bond == Bond::Unfaithful).zip(acts.iter().find(|passed| passed.bond == Bond::Betrayed));
        let mut said_both = false;
        for passed in &acts {
            let day = self.day(passed.first);
            if let (Some((theirs, others)), Bond::Unfaithful | Bond::Betrayed) = (both, passed.bond) {
                if !std::mem::replace(&mut said_both, true) {
                    // Both with the same person is said once.
                    let same_lover = self.world.chronicle[theirs.first.index()].actors.get(1) == self.world.chronicle[others.first.index()].actors.get(1);
                    sentences.push(self.fill(if same_lover { "tie-marriage-both-broke-with-one" } else { "tie-marriage-both-broke" }, &[("{other}", other.clone()), ("{day}", self.number(self.day(others.first))), ("{lover}", lover_of(others)), ("{their_day}", self.number(self.day(theirs.first))), ("{their_lover}", lover_of(theirs))]));
                }
                continue;
            }
            let lover = lover_of(passed);
            let same_day = wedding == Some(day) && passed.bond != Bond::Wed;
            let name = match (passed.bond, same_day, passed.count > 1) {
                (Bond::Wed, ..) => "tie-act-wed".to_owned(),
                (bond @ (Bond::Unfaithful | Bond::Betrayed), _, true) => format!("tie-marriage-{}-often", bond.name()),
                (bond, true, _) => format!("tie-marriage-{}-same-day", bond.name()),
                (bond, false, _) => format!("tie-marriage-{}", bond.name()),
            };
            sentences.push(self.fill(&name, &[("{other}", other.clone()), ("{day}", self.number(day)), ("{lover}", lover), ("{times}", self.times(passed.count))]));
        }
        let course = acts.iter().map(|passed| if both.is_some() && matches!(passed.bond, Bond::Unfaithful | Bond::Betrayed) { "both-broke" } else { passed.bond.name() }).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("+");
        (Told::join(sentences, " "), acts.iter().map(|passed| passed.first).collect(), format!("marriage:{course}"))
    }

    /// The break of a promise, among those between two people in the direction `bond` says, that was about the weightiest thing, with what it was about.
    /// A promise about nothing that mattered (a lesson given for nothing, a meal, a place in a party) is not the deed a tie turned on, so where every
    /// break was of that kind there is none. Equal stakes go to the earliest.
    fn gravest_break(&self, tie: &Tie, bond: Bond) -> Option<(EventId, Told)> {
        let stake_of = |event: EventId| self.world.chronicle[event.index()].commitment.and_then(|promise| self.world.standing.commitments.get(promise.index())).map_or(0, |commitment| stake(&commitment.proposal));
        let (event, weight) = tie.breaks.iter().filter(|(_, known)| *known == bond).map(|(event, _)| (*event, stake_of(*event))).max_by_key(|(event, weight)| (*weight, std::cmp::Reverse(*event)))?;
        if weight == 0 { return None; }
        self.deed(event).map(|deed| (event, deed))
    }

    /// How much a kind of thing that passed counts toward being the one thing told of a tie: its gravity, less one for faith broken over nothing.
    fn rank(&self, tie: &Tie, bond: Bond) -> u8 {
        let broken = matches!(bond, Bond::BrokeWordTo | Bond::WordBrokenBy);
        if broken && self.gravest_break(tie, bond).is_none() { gravity(bond).saturating_sub(1) } else { gravity(bond) }
    }

    /// Faith broken, told by the break that was about the weightiest thing and by how often it was broken; nothing of the faith kept, which
    /// is bookkeeping and not what the two were to each other. Where no break was about anything that mattered, the deed is not named.
    fn faith_broken(&self, tie: &Tie, lead: &Passed, other: &Told) -> Option<(Told, Vec<EventId>, String)> {
        let side = match lead.bond { Bond::BrokeWordTo => "to", Bond::WordBrokenBy => "by", _ => return None };
        let (day, broken) = (|event: EventId| self.number(self.day(event)), self.times(lead.count));
        Some(match (lead.count > 1, self.gravest_break(tie, lead.bond)) {
            (false, Some((event, deed))) => {
                let name = format!("tie-act-broke-word-{side}-over");
                (self.fill(&name, &[("{other}", other.clone()), ("{day}", day(event)), ("{deed}", deed)]), vec![event], name)
            }
            (true, Some((event, deed))) => {
                let name = format!("tie-act-broke-word-{side}-often");
                (self.fill(&name, &[("{other}", other.clone()), ("{day}", day(event)), ("{deed}", deed), ("{broken}", broken)]), vec![event], name)
            }
            (true, None) => {
                let name = format!("tie-act-broke-word-{side}-bare");
                (self.fill(&name, &[("{other}", other.clone()), ("{day}", day(lead.first)), ("{broken}", broken)]), vec![lead.first, lead.last], name)
            }
            (false, None) => return None,
        })
    }

    /// The one act a tie that is not a marriage turned on, said once with its day and, where the record names it, its deed.
    fn act(&self, lead: &Passed, other: &Told) -> (Told, String) {
        let day = self.number(self.day(lead.first));
        let values = |extra: Vec<(&'static str, Told)>| { let mut all = vec![("{other}", other.clone()), ("{day}", day.clone())]; all.extend(extra); all };
        // A promise kept names what it was about where the record does.
        if let (Bond::KeptWordTo | Bond::WordKeptBy, Some(deed)) = (lead.bond, self.deed(lead.first)) {
            let name = format!("tie-act-{}-over", lead.bond.name());
            return (self.fill(&name, &values(vec![("{deed}", deed)])), name);
        }
        // A rescue names what it was from.
        if let (Bond::Saved | Bond::SavedBy, Some((opponent, boss))) = (lead.bond, self.opponent(lead.first)) {
            let name = format!("tie-act-{}-from{}", lead.bond.name(), if boss { "-boss" } else { "" });
            return (self.fill(&name, &values(vec![("{opponent}", opponent)])), name);
        }
        // An heir named to a home names the home.
        if let (Bond::NamedHeir | Bond::NamedHeirBy, Some(home)) = (lead.bond, self.world.chronicle[lead.first.index()].second.and_then(|home| usize::try_from(home).ok()).and_then(|home| self.content.dwellings.get(home))) {
            let name = format!("tie-act-{}-home", lead.bond.name());
            return (self.fill(&name, &values(vec![("{home}", Told::from(home.name.as_str()))])), name);
        }
        // A lesson names the recipe it taught.
        if let Bond::Taught | Bond::TaughtBy = lead.bond {
            let recipe = self.world.chronicle[lead.first.index()].value;
            if recipe >= 0 {
                let name = format!("tie-act-{}-recipe", lead.bond.name());
                return (self.fill(&name, &values(vec![("{recipe}", Told::from(self.content.recipe_word(recipe).as_str()))])), name);
            }
        }
        let name = format!("tie-act-{}", lead.bond.name());
        (self.fill(&name, &values(Vec::new())), name)
    }

    /// The tie with `tie.other`, told. `standing` says whether `from` counts them a friend; `against_record` whether
    /// the sheet may still say of someone that they count them a friend against the record, which is said once of a person.
    pub fn tell(&self, tie: &Tie, standing: Option<&Standing>, against_record: bool) -> TieTale {
        self.tell_with_source(None, tie, standing, against_record)
    }

    /// Tell `tie` for `from`, adding one shared foe, hunting companion, or friend when the tie has no specific detail.
    /// `standing` is `from`'s current view of `tie.other`; `against_record` permits a recorded friendship to be stated against contrary events.
    pub fn tell_for(&self, from: PlayerId, tie: &Tie, standing: Option<&Standing>, against_record: bool) -> TieTale {
        self.tell_with_source(Some(from), tie, standing, against_record)
    }

    fn tell_with_source(&self, from: Option<PlayerId>, tie: &Tie, standing: Option<&Standing>, against_record: bool) -> TieTale {
        let other = self.player(tie.other);
        let shape = arc(tie, tie.outlived.is_some() || !self.world.players[tie.other.index()].is_alive());
        let lead = tie.passed.iter().filter(|passed| self.rank(tie, passed.bond) > 0).max_by_key(|passed| (self.rank(tie, passed.bond), passed.weight, std::cmp::Reverse(passed.bond)));
        // Where one of them is mourned, the mourning is what the tie turned on unless something graver than faith broken or a leaving behind passed.
        let lead = match lead {
            Some(known) if shape == Arc::Bereaved && gravity(known.bond) < 3 => tie.passed.iter().filter(|passed| matches!(passed.bond, Bond::Mourned | Bond::MournedBy)).max_by_key(|passed| (passed.weight, std::cmp::Reverse(passed.bond))).or(lead),
            _ => lead,
        };
        // A tie with no act to tell, however often they met, is a passing one.
        let shape = if lead.is_none() { Arc::Brief } else { shape };
        let marriage = lead.is_some_and(|lead| gravity(lead.bond) == 4);
        let (act, evidence, form) = match lead {
            Some(_) if marriage => self.marriage(tie, &other),
            Some(lead) => match self.faith_broken(tie, lead, &other) {
                Some(broken) => broken,
                None => { let (told, form) = self.act(lead, &other); (told, if lead.count > 1 { vec![lead.first, lead.last] } else { vec![lead.first] }, form) }
            },
            None => (Told::default(), Vec::new(), "-".to_owned()),
        };
        let death = tie.passed.iter().find(|passed| matches!(passed.bond, Bond::Mourned | Bond::MournedBy | Bond::Widowed | Bond::LeftWidowed))
            .and_then(|passed| self.death_foe(tie, passed))
            .map(|foe| self.fill("tie-death-foe", &[("{foe}", foe)]))
            .unwrap_or_default();
        // A friend over a record that says otherwise is said to be so: only where the harm is the other's, outweighs the faith kept, and is the act told.
        let kept_against = |lead: &Passed| tie.passed.iter().find(|passed| passed.bond == if lead.bond == Bond::WordBrokenBy { Bond::WordKeptBy } else { Bond::KeptWordTo }).map_or(0, |passed| passed.count);
        let contradicts_friend = against_record && !marriage && standing.is_some_and(|standing| standing.friend) && shape.went_wrong()
            && lead.is_some_and(|lead| lead.bond.valence() == Valence::Harm && lead.bond.received() == Some(true) && lead.count > kept_against(lead));
        let friend = if contradicts_friend { self.fill("tie-friend-against-record", &[("{other}", other)]) } else { Told::default() };
        let already_specific=[&act,&death].into_iter().flat_map(|part|&part.mentions).any(|mention|match mention.entity {
            Entity::Player(who)=>who!=tie.other&&Some(who)!=from,
            Entity::Boss(_)|Entity::Monster(_)|Entity::Kind(_)|Entity::Gear(_)=>true,
            _=>false,
        });
        let shared=if already_specific {None} else {
            self.shared_foe(from,tie).map(|foe|self.fill("tie-shared-fight",&[("{foe}",foe)]))
                .or_else(||from.and_then(|from|self.shared_hunter(from,tie)).map(|companion|self.fill("tie-shared-hunt",&[("{companion}",companion)])))
                .or_else(||from.and_then(|from|self.shared_friend(from,tie)).map(|friend|self.fill("tie-shared-friend",&[("{friend}",friend)])))
        };
        let told = Told::join([act, death, friend, shared.unwrap_or_default()].into_iter().filter(|part| !part.text.is_empty()), " ");
        TieTale { arc: shape, told, skeleton: format!("{}|{form}|{contradicts_friend}", shape.name()), contradicts_friend, marriage, evidence }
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
        parts.extend(self.prey(company));
        parts.extend(self.take(company));
        let shared = &company.shared;
        // A wedding between its people is the most that can be said of a company, so it is told first.
        for (at, a, b) in &shared.weddings { parts.insert(0, self.fill("company-wed", &[("{a}", self.who(*a)), ("{b}", self.who(*b)), ("{day}", self.day(*at))])); }
        match (company.members.len(), shared.steadied.as_slice()) {
            (_, []) => {}
            (2, [(a, b, x)]) => parts.push(self.fill("company-steadied-one", &[("{a}", self.who(*a)), ("{b}", self.who(*b)), ("{x}", self.times(*x))])),
            (2, [(a, b, x), (_, _, y)]) => parts.push(self.fill("company-steadied-both", &[("{a}", self.who(*a)), ("{b}", self.who(*b)), ("{x}", self.times(*x)), ("{y}", self.times(*y))])),
            (_, all) => parts.push(self.fill("company-steadied-all", &[("{times}", self.times(all.iter().map(|(_, _, count)| *count).sum()))])),
        }
        match shared.dates { 0 => {} 1 => parts.push(self.fill("company-dates-one", &[])), dates => parts.push(self.fill("company-dates-many", &[("{n}", Told::from(dates.to_string().as_str()))])) }
        match shared.heirs.as_slice() {
            [(first_at, owner, heir), (second_at, back_owner, back_heir)] if owner == back_heir && heir == back_owner => parts.push(self.fill("company-heirs-each", &[("{a}", self.who(*owner)), ("{da}", self.day(*first_at)), ("{b}", self.who(*back_owner)), ("{db}", self.day(*second_at))])),
            heirs => for (at, owner, heir) in heirs { parts.push(self.fill("company-heir", &[("{owner}", self.who(*owner)), ("{heir}", self.who(*heir)), ("{day}", self.day(*at))])); },
        }
        Told::join(parts, " ")
    }

    /// What they hunted: the creature that was most of it, when it was at least half of the hunts the chronicle records of exactly these
    /// people, and every one of them when it was all.
    fn prey(&self, company: &Company) -> Option<Told> {
        let (monster, most) = *company.prey.first()?;
        let all: u32 = company.prey.iter().map(|(_, count)| *count).sum();
        let name = Told::naming(&self.content.monsters[monster.index()].name, Entity::Monster(monster));
        let values = [("{quarry}", name), ("{most}", Told::from(most.to_string().as_str())), ("{n}", Told::from(all.to_string().as_str()))];
        Some(self.fill(if most == all { "company-prey-all" } else if most * 2 >= all { "company-prey" } else { "company-prey-included" }, &values))
    }

    /// What came of the fights the run kept of exactly these people, in col. Nothing is said of fights the run did not keep.
    fn take(&self, company: &Company) -> Option<Told> {
        let kept: Vec<&a2_sim::bridge::FightRecord> = company.fights.iter().filter_map(|id| self.world.fights.binary_search_by_key(id, |fight| fight.id).ok().map(|at| &self.world.fights[at])).collect();
        let col: u32 = kept.iter().flat_map(|fight| fight.rewards.iter()).filter(|reward| company.members.contains(&reward.player)).map(|reward| reward.col).sum();
        if col == 0 { return None; }
        Some(self.fill("company-take", &[("{col}", Told::from(crate::outings::grouped(u64::from(col)).as_str()))]))
    }

    /// How their hunting stopped, where a death, a recorded wrong or still being together says so.
    /// A roster that merely stopped hunting together has nothing told of its end.
    pub fn ended(&self, company: &Company) -> Option<Told> {
        match company.ended {
            Ended::Together => Some(self.fill("company-ended-together", &[("{day}", self.day(self.world.time))])),
            Ended::Died { who, at } => Some(self.fill("company-ended-died", &[("{who}", self.who(who)), ("{day}", self.day(at))])),
            Ended::Quarrel { wrong, by, against, at, .. } => Some(self.fill(match wrong { Wrong::LeftOnTheGround => "company-ended-quarrel-ground", Wrong::BrokenWord => "company-ended-quarrel-word" }, &[("{by}", self.who(by)), ("{against}", self.who(against)), ("{day}", self.day(at))])),
            Ended::Left { who, at } => Some(self.fill("company-ended-left", &[("{who}", self.who(who)), ("{day}", self.day(at))])),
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
        Tie { other: PlayerId(1), weight: 0, passed, met: Some(EventId(0)), seq: seq.iter().enumerate().filter(|(_, bond)| bond.valence() != Valence::Neutral).map(|(at, bond)| (EventId(u32::try_from(at).unwrap()), *bond)).collect(), breaks: Vec::new(), talked: 0, fights: Vec::new(), outlived: outlived.then_some(a2_base::SimTime(5)) }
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
        let all = [Befriended, HuntedWith, SavedBy, Saved, LeftBehindBy, LeftBehind, Traded, SoldKnowledgeTo, BoughtKnowledgeFrom, KeptWordTo, WordKeptBy, BrokeWordTo, WordBrokenBy, TurnedAway, TurnedAwayBy, MovedInWith, JoinedBy, MovedOutOn, LeftBy, Mourned, MournedBy, Tended, TendedBy, MisledBy, Misled, KeptCompany, Taught, TaughtBy, NamedHeir, NamedHeirBy, InheritedFrom, LeftTo, Wed, Intimate, DateKept, Steadied, SteadiedBy, Widowed, LeftWidowed, Separated, SeparatedBy, Unfaithful, Betrayed, Dueled, Killed, KilledBy];
        let names: std::collections::BTreeSet<_> = all.iter().map(|bond| bond.name()).collect();
        assert_eq!(names.len(), all.len(), "each bond has a name of its own");
        for bond in all {
            assert_eq!(bond.mirror().mirror(), bond);
            assert_eq!(bond.mirror().valence(), bond.valence());
            assert_eq!(bond.mirror().received(), bond.received().map(|received| !received));
        }
    }

    /// The one act a tie turned on leads the sentence, with its day, and nothing says "it happened N times" of an act that is not about repeating.
    #[test]
    fn a_tie_is_told_as_the_act_it_turned_on_with_no_repeat_marker() {
        let (content, world) = crate::test_run::twelve_days();
        let ties = crate::ties::Ties::new(world, content);
        let teller = TieTeller::new(world, content);
        let mut told = 0;
        for player in &world.players {
            for tie in ties.of(world, player.id) {
                let tale = teller.tell_for(player.id, &tie, None, true);
                if tale.arc == Arc::Brief { continue; }
                told += 1;
                let text = &tale.told.text;
                assert!(!text.starts_with("They first"), "the act leads: {text}");
                for old in ["nothing was ever settled", "again and again", "was a constant", " reads ", "It happened"] { assert!(!text.contains(old), "{old}: {text}"); }
                assert!(!text.starts_with("With "), "{text}");
            }
        }
        assert!(told > 0, "a real run has ties worth a row");
    }

    use a2_base::{ids::{CommitmentId, FightId, MarriageId, NameId}, Permille, SimTime};
    use a2_sim::state::ChronicleEvent;

    fn people(count: u32) -> (Content, World) {
        let mut content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count = 40;
        for (index, name) in ["Aoi Mori", "Ren Kato", "Yui Shimizu", "Sasha Abe", "Emiko Ito", "Taro Abe", "Daichi Ishikawa", "Kaede Ikeda"].iter().enumerate() { content.names[index] = (*name).into(); }
        let mut world = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        world.chronicle.clear();
        for index in 0..count as usize { world.players[index].name = NameId(u16::try_from(index).unwrap()); }
        (content, world)
    }
    fn record(content: &Content, world: &mut World, day: u32, kind: &str, actors: &[u32], value: i32, promise: Option<u32>) -> EventId {
        let id = EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(ChronicleEvent { id, time: SimTime(day * 1440 + id.0), kind: content.chronicle_kinds.iter().find(|definition| definition.name == kind).unwrap().id, actors: actors.iter().copied().map(PlayerId).collect(), location: a2_base::ids::LocationId(0), reasons: Vec::new(), item: None, commitment: promise.map(CommitmentId), value, expedition: None, fact: None, second: None });
        id
    }
    fn told_of(world: &World, content: &Content, from: u32, to: u32, friend: bool, against_record: bool) -> TieTale {
        let ties = crate::ties::Ties::new(world, content);
        let tie = ties.of(world, PlayerId(from)).into_iter().find(|tie| tie.other == PlayerId(to)).expect("the two have a tie");
        let standing = Standing { familiarity: 50, trust: 0, affinity: 0, respect: 0, friend, last_contact: 0 };
        TieTeller::new(world, content).tell_for(PlayerId(from), &tie, Some(&standing), against_record)
    }
    fn marry(world: &mut World, first: u32, second: u32, day: u32) -> MarriageId {
        let id = MarriageId(u32::try_from(world.marriages.len()).unwrap());
        world.marriages.push(a2_protocol::MarriageStatus { exclusive: true, id, first_spouse: PlayerId(first), second_spouse: PlayerId(second), began: SimTime(day * 1440), ended: None });
        id
    }

    #[test]
    fn a_tie_with_a_shared_fight_names_its_recorded_enemy() {
        let (content,mut world)=people(8);
        record(&content,&mut world,1,"friend-added",&[0,1],0,None);
        record(&content,&mut world,2,"date-kept",&[0,1],0,None);
        record(&content,&mut world,3,"date-kept",&[0,1],0,None);
        let (_,source)=crate::test_run::twelve_days();
        let mut fight=source.fights.first().expect("the reference run kept a fight").clone();
        fight.id=FightId(u32::try_from(world.fights.len()).unwrap());
        fight.players=vec![PlayerId(0),PlayerId(1)];
        world.fights.push(fight);
        let tale=told_of(&world,&content,0,1,false,false);
        assert!(tale.told.text.contains("They fought ")&&tale.told.text.ends_with(" together."),"{}",tale.told.text);
        assert!(tale.told.mentions.iter().any(|mention|matches!(mention.entity,Entity::Monster(_)|Entity::Boss(_))));
    }

    #[test]
    fn a_tie_names_a_fight_from_a_shared_expedition_log() {
        let (content, mut world) = people(8);
        record(&content, &mut world, 1, "friend-added", &[0, 1], 0, None);
        record(&content, &mut world, 2, "date-kept", &[0, 1], 0, None);
        let monster = content.monsters[0].id;
        world.expeditions.push(a2_sim::expedition::Expedition {
            id: a2_base::ids::ExpeditionId(0), started: SimTime(3 * 1440), ended: Some(SimTime(4 * 1440)),
            origin: a2_base::ids::LocationId(0), deepest: a2_base::ids::LocationId(0), depth: 0,
            leader: PlayerId(0), purpose: None, company: a2_sim::expedition::Band::Party(a2_base::ids::PartyId(0)),
            members: vec![PlayerId(0), PlayerId(1)], lost: Vec::new(), ending: a2_sim::expedition::Ending::Home,
            tally: Default::default(), nerve: Vec::new(), significance: 1,
            detail: Some(Box::new(a2_sim::expedition::Detail {
                nerve: Vec::new(), path: Vec::new(), unlogged: 0,
                log: vec![a2_sim::expedition::LogEntry {
                    time: SimTime(3 * 1440), what: a2_sim::expedition::Logged::Fight {
                        fight: FightId(0), place: a2_base::ids::LocationId(0), monster, count: 1,
                        boss: None, result: a2_sim::bridge::FightResult::Won, harm: 0, remedies: 0, xp: 0, col: 0,
                    },
                }],
            })),
        });
        let tale = told_of(&world, &content, 0, 1, false, false);
        assert!(tale.told.text.ends_with(&format!("They fought {} together.", content.monsters[monster.index()].name)), "{}", tale.told.text);
        assert!(tale.told.mentions.iter().any(|mention| mention.entity == Entity::Monster(monster)));
    }

    #[test]
    fn a_tie_names_a_companion_from_a_shared_party_hunt() {
        let (content, mut world) = people(8);
        record(&content, &mut world, 1, "friend-added", &[0, 1], 0, None);
        record(&content, &mut world, 2, "date-kept", &[0, 1], 0, None);
        record(&content, &mut world, 3, "party-hunt", &[0, 1, 2], 0, None);
        let tale = told_of(&world, &content, 0, 1, false, false);
        assert!(tale.told.text.ends_with("The two hunted with Yui Shimizu."), "{}", tale.told.text);
        assert!(tale.told.mentions.iter().any(|mention| mention.entity == Entity::Player(PlayerId(2))));
    }

    #[test]
    fn a_tie_names_a_mutual_friend_from_both_relationship_records() {
        let (content, mut world) = people(8);
        record(&content, &mut world, 1, "friend-added", &[0, 1], 0, None);
        record(&content, &mut world, 2, "date-kept", &[0, 1], 0, None);
        for person in [0, 1] {
            world.players[person].relations.push(a2_sim::state::Relationship {
                reliability: Default::default(), routine_kept: 0, routine_broken: 0, presumed: Vec::new(), answers: Default::default(),
                fights: 0, to: PlayerId(2), familiarity: Permille::ONE, trust: a2_base::Signed::new(0),
                affinity: a2_base::Signed::new(0), respect: Permille::ZERO, friend: true, last_contact: 0,
                memories: Vec::new(), seen: None, dead: false, occupation: None,
            });
        }
        let tale = told_of(&world, &content, 0, 1, false, false);
        assert!(tale.told.text.ends_with("They were both friends with Yui Shimizu."), "{}", tale.told.text);
        assert!(tale.told.mentions.iter().any(|mention| mention.entity == Entity::Player(PlayerId(2))));
    }

    #[test]
    fn a_company_names_a_creature_it_hunted_even_when_it_was_not_the_majority() {
        let (content, world) = people(8);
        let company = Company {
            members: vec![PlayerId(0), PlayerId(1)], hunts: Vec::new(), wins: 0,
            first: SimTime(0), last: SimTime(0), grounds: Vec::new(), fights: Vec::new(),
            prey: vec![(a2_base::ids::MonsterId(0), 1), (a2_base::ids::MonsterId(1), 1), (a2_base::ids::MonsterId(2), 1)],
            shared: Default::default(), ended: Ended::Apart,
        };
        let prey = CompanyTeller::new(&world, &content).prey(&company).unwrap();
        assert!(prey.text.contains(&content.monsters[0].name), "{}", prey.text);
        assert!(prey.mentions.iter().any(|mention| mention.entity == Entity::Monster(a2_base::ids::MonsterId(0))));
    }

    #[test]
    fn a_broken_raid_promise_names_its_recorded_boss() {
        use a2_protocol::{Proposal, Window};
        let (content, mut world) = people(8);
        let boss = content.bosses[0].id;
        let window = Window { start: SimTime(0), end: SimTime(1440 * 40) };
        world.standing.commitments.push(a2_sim::state::Commitment {
            id: CommitmentId(0), created: SimTime(0), created_by: PlayerId(0), recipient: PlayerId(1),
            proposal: Proposal::RaidSignup { boss }, window, location: None, obligations: Vec::new(),
            phase: a2_sim::state::CPhase::Open, via: None, receipt: None,
        });
        record(&content, &mut world, 4, "commitment-broken", &[0, 1], 0, Some(0));
        let tale = told_of(&world, &content, 0, 1, false, true);
        assert!(tale.told.text.contains(&content.bosses[boss.index()].name), "{}", tale.told.text);
        assert!(tale.told.mentions.iter().any(|mention| mention.entity == Entity::Boss(boss)));
    }

    /// A marriage is the tie: the wedding, then the vow broken on the day with the one it was broken with, then a death, each in its own words.
    #[test]
    fn a_tie_that_is_a_marriage_tells_the_wedding_and_what_became_of_it_and_is_no_friendship() {
        let (content, mut world) = people(8);
        let vow = marry(&mut world, 7, 6, 51);
        record(&content, &mut world, 51, "wedding", &[7, 6], 0, None);
        record(&content, &mut world, 51, "fidelity-breached", &[6, 2], i32::try_from(vow.0).unwrap(), None);
        let lasting = marry(&mut world, 3, 4, 12);
        record(&content, &mut world, 12, "wedding", &[3, 4], 0, None);
        record(&content, &mut world, 18, "widowed", &[3, 4], i32::try_from(lasting.0).unwrap(), None);
        // The wife is told her husband and what he did, and the vow broken the day of the wedding is said so.
        let wife = told_of(&world, &content, 7, 6, true, true);
        assert_eq!(wife.told.text, "They married Daichi Ishikawa, day 51. Daichi Ishikawa broke the vow with Yui Shimizu the same day.");
        assert!(wife.marriage && !wife.contradicts_friend, "a spouse is not counted a friend against the record");
        // The survivor and the one who died each have the marriage and the death, with the days.
        assert_eq!(told_of(&world, &content, 3, 4, false, true).told.text, "They married Emiko Ito, day 12. Emiko Ito died on day 18, and they were widowed.");
        assert_eq!(told_of(&world, &content, 4, 3, false, true).told.text, "They married Sasha Abe, day 12. They died on day 18, leaving Sasha Abe widowed.");
        // The one who broke the vow is told the same wedding and what they did.
        assert_eq!(told_of(&world, &content, 6, 7, false, true).told.text, "They married Kaede Ikeda, day 51. They broke the vow with Yui Shimizu the same day.");
        // Where each broke it, the marriage says so once, with each one's lover and day.
        let both = marry(&mut world, 0, 1, 3);
        record(&content, &mut world, 3, "wedding", &[0, 1], 0, None);
        record(&content, &mut world, 4, "fidelity-breached", &[0, 2], i32::try_from(both.0).unwrap(), None);
        record(&content, &mut world, 5, "fidelity-breached", &[1, 2], i32::try_from(both.0).unwrap(), None);
        assert_eq!(told_of(&world, &content, 0, 1, false, true).told.text, "They married Ren Kato, day 3. Both broke the vow with Yui Shimizu: Ren Kato on day 5, and they on day 4.");
    }

    /// A tie says the deed that mattered and what the record holds of it: what a rescue was from, the home an heir was named to, what a kept
    /// promise was about; and a private hour between two who are not married is the tie, over a promise kept.
    #[test]
    fn a_tie_names_what_a_rescue_was_from_the_home_an_heir_was_named_to_and_an_affair_is_the_tie() {
        let (content, mut world) = people(8);
        let monster = &content.monsters[0];
        // The saved member is recorded before the rescuer.
        let rescue = record(&content, &mut world, 4, "saved", &[1, 2], 0, None);
        assert_eq!(world.chronicle[rescue.index()].value, 0);
        let rescued = told_of(&world, &content, 1, 2, false, true).told.text;
        assert_eq!(rescued, format!("Yui Shimizu saved them from a {}, day 4.", monster.name));
        assert_eq!(told_of(&world, &content, 2, 1, false, true).told.text, format!("They saved Ren Kato from a {}, day 4.", monster.name));
        // An heir named to a home names it.
        let named = record(&content, &mut world, 6, "heir-named", &[3, 4], 0, None);
        world.chronicle[named.index()].second = Some(0);
        let home = &content.dwellings[0].name;
        assert_eq!(told_of(&world, &content, 3, 4, false, true).told.text, format!("They named Emiko Ito heir to their place in {home}, day 6."));
        // An hour shared by two who are not married outweighs the promises kept between them.
        record(&content, &mut world, 7, "intimacy-shared", &[5, 6], 0, None);
        for day in 1..=5 { record(&content, &mut world, day, "commitment-kept", &[5, 6], 0, None); }
        let told = told_of(&world, &content, 5, 6, false, true).told.text;
        assert!(told.contains("private hour") && !told.contains("kept"), "{told}");
    }

    /// The day a promise fell due and a fee of nothing are not the deed.
    #[test]
    fn a_deed_is_told_without_the_day_it_fell_due_or_a_fee_of_nothing() {
        assert_eq!(trimmed_deed("a meeting at Hornet Cave by day 34"), "a meeting at Hornet Cave");
        assert_eq!(trimmed_deed("a lesson in making Sardines on Toast, for 0 col, at Town of Beginnings by day 58"), "a lesson in making Sardines on Toast, at Town of Beginnings");
        assert_eq!(trimmed_deed("an exchange of 10 hide for 90 col at Town of Beginnings by day 5"), "an exchange of 10 hide for 90 col at Town of Beginnings");
        assert_eq!(trimmed_deed("a place in a party"), "a place in a party");
    }

    /// Faith broken is told with what the promise was and against the faith kept, and "against the record" is said once, and only where the harm outweighs the faith.
    #[test]
    fn faith_broken_names_the_promise_and_the_faith_kept_and_a_friend_against_the_record_is_said_once() {
        use a2_protocol::{Proposal, Window};
        let (content, mut world) = people(8);
        let window = Window { start: SimTime(0), end: SimTime(1440 * 40) };
        let meeting = |index: u32, created_by: u32, recipient: u32| a2_sim::state::Commitment { id: CommitmentId(index), created: SimTime(0), created_by: PlayerId(created_by), recipient: PlayerId(recipient), proposal: Proposal::Meet { at: content.population.start, window: window.clone() }, window: window.clone(), location: None, obligations: Vec::new(), phase: a2_sim::state::CPhase::Open, via: None, receipt: None };
        world.standing.commitments.push(meeting(0, 6, 7));
        // Daichi (6) kept his word to Kaede (7) five times and broke it three; Taro (5) broke his twice and kept it never.
        for day in 1..=5 { record(&content, &mut world, day, "commitment-kept", &[6], 0, Some(0)); }
        for day in 6..=8 { record(&content, &mut world, day, "commitment-broken", &[6, 7], 0, Some(0)); }
        world.standing.commitments.push(meeting(1, 5, 7));
        for day in 9..=10 { record(&content, &mut world, day, "commitment-broken", &[5, 7], 0, Some(1)); }
        let town = &content.locations[content.population.start.index()].name;
        let mixed = told_of(&world, &content, 7, 6, true, true);
        assert_eq!(mixed.told.text, format!("Daichi Ishikawa broke their word to them three times; one, on day 6, was over a meeting at {town}."));
        assert!(!mixed.contradicts_friend, "five kept against three broken does not go against a friend");
        // The faith kept is not counted against the breaks in the sentence.
        world.standing.commitments.push(meeting(2, 2, 7));
        for day in 11..=22 { record(&content, &mut world, day, "commitment-kept", &[2], 0, Some(2)); }
        for day in 23..=24 { record(&content, &mut world, day, "commitment-broken", &[2, 7], 0, Some(2)); }
        assert_eq!(told_of(&world, &content, 7, 2, false, true).told.text, format!("Yui Shimizu broke their word to them twice; one, on day 23, was over a meeting at {town}."));
        let never_kept = told_of(&world, &content, 7, 5, true, true);
        assert_eq!(never_kept.told.text, format!("Taro Abe broke their word to them twice; one, on day 9, was over a meeting at {town}. They still count Taro Abe a friend, against the record."));
        assert!(never_kept.contradicts_friend);
        assert!(!told_of(&world, &content, 7, 5, true, false).told.text.contains("against the record"), "said once of a person");
        assert!(!told_of(&world, &content, 7, 5, false, true).told.text.contains("against the record"), "only of a friend");
        // A single break names the promise and says nothing of counts.
        let (content, mut world) = people(8);
        world.standing.commitments.push(meeting(0, 5, 7));
        record(&content, &mut world, 4, "commitment-broken", &[5, 7], 0, Some(0));
        assert_eq!(told_of(&world, &content, 7, 5, false, true).told.text, format!("On day 4, Taro Abe broke their word to them over a meeting at {town}."));
    }

    /// A lesson given for nothing and a meal are not what two people's faith turned on.
    #[test]
    fn a_break_over_nothing_is_not_the_deed_and_the_weightiest_break_is() {
        use a2_protocol::{Proposal, Window};
        let (content, mut world) = people(8);
        let window = Window { start: SimTime(0), end: SimTime(1440 * 40) };
        let at = content.population.start;
        let promise = |index: u32, proposal: Proposal| a2_sim::state::Commitment { id: CommitmentId(index), created: SimTime(0), created_by: PlayerId(6), recipient: PlayerId(7), proposal, window: window.clone(), location: None, obligations: Vec::new(), phase: a2_sim::state::CPhase::Open, via: None, receipt: None };
        let free_lesson = Proposal::Lesson { recipe: a2_base::ids::RecipeId(0), fee: 0, at, window: window.clone() };
        world.standing.commitments.push(promise(0, free_lesson.clone()));
        world.standing.commitments.push(promise(1, Proposal::Pay { amount: 50, at, window: window.clone() }));
        world.standing.commitments.push(promise(2, free_lesson));
        for (day, which) in [(3, 0), (4, 1), (5, 0)] { record(&content, &mut world, day, "commitment-broken", &[6, 7], 0, Some(which)); }
        let town = &content.locations[at.index()].name;
        let told = told_of(&world, &content, 7, 6, false, true).told.text;
        assert_eq!(told, format!("Daichi Ishikawa broke their word to them three times; one, on day 4, was over a payment of 50 col at {town}."), "the payment, not the free lesson that was broken first");
        // Where every break was over nothing, the deed is not named at all.
        let (content, mut world) = people(8);
        world.standing.commitments.push(promise(0, Proposal::Lesson { recipe: a2_base::ids::RecipeId(0), fee: 0, at, window: window.clone() }));
        for day in [3, 5] { record(&content, &mut world, day, "commitment-broken", &[6, 7], 0, Some(0)); }
        let told = told_of(&world, &content, 7, 6, false, true).told.text;
        assert_eq!(told, "Daichi Ishikawa broke their word to them twice, the first on day 3.");
        assert!(!told.contains("lesson"), "{told}");
    }

    /// Someone who mourns another is told by the mourning, not by a promise broken over a free lesson.
    #[test]
    fn a_mourned_tie_is_told_by_the_mourning_and_not_by_a_trivial_betrayal() {
        use a2_protocol::{Proposal, Window};
        let (content, mut world) = people(8);
        let window = Window { start: SimTime(0), end: SimTime(1440 * 40) };
        let at = content.population.start;
        world.standing.commitments.push(a2_sim::state::Commitment { id: CommitmentId(0), created: SimTime(0), created_by: PlayerId(6), recipient: PlayerId(7), proposal: Proposal::Lesson { recipe: a2_base::ids::RecipeId(0), fee: 0, at, window: window.clone() }, window: window.clone(), location: None, obligations: Vec::new(), phase: a2_sim::state::CPhase::Open, via: None, receipt: None });
        for day in 3..=5 { record(&content, &mut world, day, "commitment-broken", &[6, 7], 0, Some(0)); }
        let death = record(&content, &mut world, 9, "death", &[6], 0, None);
        record(&content, &mut world, 9, "grief", &[7, 6], 0, None);
        world.players[6].life = a2_sim::state::Life::Dead { at: SimTime(9 * 1440), event: death };
        let tale = told_of(&world, &content, 7, 6, true, true);
        assert_eq!(tale.arc, Arc::Bereaved);
        assert_eq!(tale.told.text, format!("They mourned Daichi Ishikawa, day 9. They fell to {}.", content.monsters[0].name));
        assert!(tale.told.mentions.iter().any(|mention| matches!(mention.entity, Entity::Monster(_))));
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
                let tale = teller.tell_for(player.id, &tie, standing, true);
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

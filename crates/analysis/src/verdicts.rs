//! How an outing went, judged against what it cost, what it took and what was ordinary on
//! the ground it went to, in integers. Every verdict names the one beat of the outing that
//! made it that verdict, so a sentence can lead with the verdict and rest on the beat.
//!
//! Inputs are all recorded: who came back, wounds, hit points lost per head against the
//! hit points a head has to lose, takings per head against the middle outing of that
//! ground, things found, and how it ended. What the outing was for is the method the leader
//! was following when they set out, where the outing records it.

use a2_base::ids::{EventId, LocationId, MethodId, MonsterId, PlayerId};
use a2_content::Content;
use a2_content::runtime::ChronicleName;
use a2_sim::World;
use a2_sim::bridge::FightResult;
use a2_sim::expedition::{Ending, Expedition, Mark, Why};
use crate::expeditions::{Chronicled, EvidenceLine};

/// How an outing went, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Verdict { Triumph, GoodDay, PaidFor, Narrow, Rout, Disaster, Wasted, Uneventful }
impl Verdict {
    pub const ALL: [Verdict; 8] = [Verdict::Triumph, Verdict::GoodDay, Verdict::PaidFor, Verdict::Narrow, Verdict::Rout, Verdict::Disaster, Verdict::Wasted, Verdict::Uneventful];
    pub const fn name(self) -> &'static str {
        match self { Verdict::Triumph => "triumph", Verdict::GoodDay => "good-day", Verdict::PaidFor => "paid-for", Verdict::Narrow => "narrow", Verdict::Rout => "rout", Verdict::Disaster => "disaster", Verdict::Wasted => "wasted", Verdict::Uneventful => "uneventful" }
    }
    /// Whether an outing told this way came home with something to show for it. That is what separates an outing that turned back
    /// with its takings from a retreat.
    pub const fn paid(self) -> bool { matches!(self, Verdict::Triumph | Verdict::GoodDay | Verdict::PaidFor) }
    /// Worst-to-best order for sorting by how well it went: higher is better.
    pub const fn goodness(self) -> u8 {
        match self { Verdict::Triumph => 7, Verdict::GoodDay => 6, Verdict::PaidFor => 5, Verdict::Uneventful => 4, Verdict::Narrow => 3, Verdict::Wasted => 2, Verdict::Rout => 1, Verdict::Disaster => 0 }
    }
}

/// A kind of creature met, and how many of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Met { pub monster: MonsterId, pub count: u16 }

/// The one thing that made the verdict what it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beat {
    /// The boss went down.
    BossFell,
    /// Someone did not come back; the event is their death where the outing's record holds it.
    Lost(PlayerId),
    /// What the outing cost in hit points, and what the fight that cost most was against where the log holds it.
    Cost { harm: u32, hardest: Option<Met> },
    /// A lasting injury recorded on the outing.
    Injury(EventId),
    /// A fight the party ran from, where the log says which.
    Ran(Option<Met>),
    /// A chest, a hidden thing, a room or a key, as the chronicle event that records it.
    Found(EventId),
    /// Chests opened and hidden things come upon, counted by the outing's tally where no event of them was kept.
    FoundCounted { chests: u8, finds: u8 },
    /// What the outing took, when that is all that made it a good day.
    Takings { col: u32, xp: u32 },
    /// A trap that turned them.
    Trap,
    /// Why they turned back.
    Turned(Why),
    /// Nothing happened that made it anything.
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Judged { pub verdict: Verdict, pub beat: Beat, pub event: Option<EventId> }

/// The hit points a head has to lose, divided by this, is the harm per head that is hurt in
/// itself however little the ground usually costs.
pub const HURT_SHARE: u32 = 5;
/// The fewest ended outings that fought on a ground for its own middle to be what is ordinary there.
const GROUND_SAMPLE: usize = 5;

/// What is ordinary: the middle outing's takings and cost for each head, on each ground that
/// has been gone to often enough to have its own middle and otherwise anywhere.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ordinary { everywhere: Middle, grounds: std::collections::BTreeMap<LocationId, Middle> }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Middle { pub col_head: u32, pub harm_head: u32 }

impl Ordinary {
    /// An ordinary that is the same everywhere.
    pub fn same_everywhere(col_head: u32, harm_head: u32) -> Self { Self { everywhere: Middle { col_head, harm_head }, grounds: Default::default() } }

    /// The middle outing that fought at least once and ended, by col and by hit points lost for each person.
    pub fn of(world: &World) -> Self {
        let mut all: Vec<(LocationId, u32, u32)> = Vec::new();
        for outing in world.expeditions.iter().filter(|outing| !outing.open() && outing.tally.fights() > 0) {
            let heads = u32::try_from(outing.members.len()).expect("members fit").max(1);
            all.push((outing.deepest, outing.tally.col / heads, outing.tally.harm / heads));
        }
        let middle = |of: &mut dyn Iterator<Item = &(LocationId, u32, u32)>| {
            let (mut col, mut harm): (Vec<u32>, Vec<u32>) = of.map(|(_, col, harm)| (*col, *harm)).unzip();
            col.sort_unstable();
            harm.sort_unstable();
            Middle { col_head: col.get(col.len() / 2).copied().unwrap_or(0), harm_head: harm.get(harm.len() / 2).copied().unwrap_or(0) }
        };
        let everywhere = middle(&mut all.iter());
        let places: std::collections::BTreeSet<LocationId> = all.iter().map(|(place, ..)| *place).collect();
        let grounds = places.into_iter()
            .filter(|place| all.iter().filter(|(at, ..)| at == place).count() >= GROUND_SAMPLE)
            .map(|place| (place, middle(&mut all.iter().filter(|(at, ..)| *at == place))))
            .collect();
        Self { everywhere, grounds }
    }

    /// The middle outing of the ground an outing got furthest to.
    pub fn at(&self, ground: LocationId) -> Middle { self.grounds.get(&ground).copied().unwrap_or(self.everywhere) }
}

/// The harm per head above which an outing was hurt: twice what the ground usually costs, or
/// a share of the hit points a head has to lose, whichever is less. Where the ground costs
/// nothing it is the share alone, so a day that took a fifth of a person's life is hurt
/// however free the ground usually is.
pub fn hurt_over(ordinary: Middle, hit_points_head: u32) -> u32 {
    let share = (hit_points_head / HURT_SHARE).max(1);
    if ordinary.harm_head == 0 { share } else { share.min(ordinary.harm_head.saturating_mul(2)) }
}

/// Whether a logged event is a thing found: a chest, a hidden way, water, view or book, a room, or a key.
pub(crate) fn is_found(content: &Content, mark: Mark, event: &a2_sim::state::ChronicleEvent) -> bool {
    is_found_kind(content,mark,event.kind)
}

fn is_found_kind(content:&Content,mark:Mark,kind:a2_base::ids::ChronicleKindId)->bool {
    match mark {
        Mark::Chest | Mark::Found | Mark::RoomFound => true,
        Mark::Loot => content.runtime.chronicle(ChronicleName::KeyTaken) == Some(kind),
        _ => false,
    }
}

/// Judges one ended outing. `None` for one still out.
pub fn judge(world: &World, content: &Content, ordinary: &Ordinary, chronicled: &Chronicled, outing: &Expedition) -> Option<Judged> {
    judge_with(world,content,ordinary,outing,
        |visit|chronicled.visit_lines(world,content,outing,|line|visit(line.into())),
        ||{let mut injury=None;chronicled.visit_events(world,outing,|event| {
            if content.runtime.chronicle_name(event.kind)==Some(ChronicleName::LastingInjury) {injury=Some(event.id);}
            injury.is_none()
        });injury})
}

pub(crate) fn judge_world(world:&World,content:&Content,ordinary:&Ordinary,chronicled:&Chronicled,outing:&Expedition)->Option<Judged> {
    if !chronicled.projected() {return judge(world,content,ordinary,chronicled,outing);}
    judge_with(world,content,ordinary,outing,
        |visit|chronicled.visit_world_lines(world,content,outing,visit),
        ||chronicled.world_injury(world,content,outing))
}

fn judge_with(world:&World,content:&Content,ordinary:&Ordinary,outing:&Expedition,lines:impl FnOnce(&mut dyn FnMut(EvidenceLine)),injury:impl FnOnce()->Option<EventId>)->Option<Judged> {
    if outing.open() { return None; }
    let (tally, heads) = (&outing.tally, u32::try_from(outing.members.len()).expect("members fit").max(1));
    let (mut found_event,mut boss_event,mut death_event,mut trap_event)=(None,None,None,None);
    let (mut hardest,mut fled)=(None,None);
    lines(&mut |line| match line {
        EvidenceLine::Event {mark,id,kind}=>{
            if found_event.is_none() && is_found_kind(content,mark,kind) {found_event=Some(id);}
            match mark {
                Mark::BossFell if boss_event.is_none()=>boss_event=Some(id),
                Mark::Death if death_event.is_none()=>death_event=Some(id),
                Mark::TrapSprung if trap_event.is_none()=>trap_event=Some(id),
                _=>(),
            }
        }
        EvidenceLine::Fight {monster,count,result,harm}=>{
            let met=Met {monster,count};
            if hardest.is_none_or(|(_,previous)|harm>=previous) {hardest=Some((met,harm));}
            if fled.is_none() && result==FightResult::Fled {fled=Some(met);}
        }
    });
    let counted_finds = u32::from(tally.chests) + u32::from(tally.finds) > 0;
    let middle = ordinary.at(outing.deepest);
    let rich = tally.col / heads > middle.col_head && tally.col > 0;
    let hit_points_head = outing.members.iter().map(|member| world.players[member.index()].body.hp_max).sum::<u32>() / heads;
    let hurt = tally.wounds > 0 || tally.harm / heads > hurt_over(middle, hit_points_head);
    let found = found_event.is_some() || counted_finds;
    let lost = outing.lost.len();
    let verdict = match outing.ending {
        Ending::BossFell(_) => Verdict::Triumph,
        Ending::WipedOut => Verdict::Disaster,
        _ if lost * 2 >= outing.members.len() => Verdict::Disaster,
        _ if lost > 0 => if rich || found { Verdict::PaidFor } else { Verdict::Disaster },
        Ending::Fled => Verdict::Rout,
        _ if hurt => if rich || found { Verdict::PaidFor } else { Verdict::Narrow },
        Ending::TurnedBack(_) => if rich || found { Verdict::GoodDay } else { Verdict::Wasted },
        Ending::Home => if rich || found { Verdict::GoodDay } else { Verdict::Uneventful },
    };
    let injury=if tally.wounds>0 {Some(injury().expect("an outing's lasting-injury tally has a chronicle event"))} else {None};
    let cost = Beat::Cost { harm: tally.harm, hardest: hardest.map(|(met,_)|met) };
    let takings = Beat::Takings { col: tally.col, xp: tally.xp };
    let (beat, event) = match (verdict, outing.ending) {
        (Verdict::Triumph, _) => (Beat::BossFell, boss_event),
        (Verdict::Disaster | Verdict::PaidFor, _) if lost > 0 => (Beat::Lost(outing.lost[0]), death_event),
        (Verdict::Rout, _) => (Beat::Ran(fled), None),
        (Verdict::Narrow | Verdict::PaidFor | Verdict::Disaster, _) => injury.map_or((cost, None), |event| (Beat::Injury(event), Some(event))),
        (Verdict::GoodDay, _) => match found_event {
            Some(event) => (Beat::Found(event), Some(event)),
            None if counted_finds => (Beat::FoundCounted { chests: tally.chests, finds: tally.finds }, None),
            None => (takings, None),
        },
        (Verdict::Wasted, Ending::TurnedBack(why)) => if tally.sprung > 0 { (Beat::Trap, trap_event) } else { (Beat::Turned(why), None) },
        (Verdict::Uneventful, _) if tally.col > 0 || tally.xp > 0 => (takings, None),
        _ => (Beat::Nothing, None),
    };
    Some(Judged { verdict, beat, event })
}

/// What an outing was for, and how that is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// The method the leader was following when the group set out, as the outing recorded it.
    Recorded(MethodId),
    /// An outing that recorded no purpose: the method of the leader's last change of plan in the two days before.
    Inferred(MethodId),
}
impl Purpose {
    pub fn method(self) -> MethodId { match self { Purpose::Recorded(method) | Purpose::Inferred(method) => method } }
}

/// What the outing was for, if it can be said.
pub fn purpose(world: &World, content: &Content, outing: &Expedition) -> Option<Purpose> {
    if let Some(method) = outing.purpose { return Some(Purpose::Recorded(method)); }
    let kind = content.runtime.chronicle(ChronicleName::IntentionChange)?;
    let mut reader=world.chronicle.reader();
    let (mut low,mut high)=(0,world.chronicle.len());
    while low<high {
        let middle=low+(high-low)/2;
        if reader.get(middle).expect("event exists").time<=outing.started {low=middle+1;} else {high=middle;}
    }
    let method=(0..low).rev().find_map(|at| {
        let event=reader.get(at).expect("event exists");
        if outing.started.0-event.time.0>2*1440 {return Some(None);}
        (event.kind==kind&&event.actors.first()==Some(&outing.leader)).then_some(event.second)
    }).flatten();
    inferred_purpose(content,method)
}

pub(crate) fn inferred_purpose(content:&Content,method:Option<i32>)->Option<Purpose> {
    method.and_then(|method|u16::try_from(method).ok()).map(MethodId)
        .filter(|method|method.index()<content.methods.len()).map(Purpose::Inferred)
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_base::ids::{ExpeditionId, LocationId};
    use a2_sim::expedition::{Band, Tally};

    /// An outing no chronicle event names, so that only its tally speaks for it.
    fn outing(ending: Ending, tally: Tally, members: u32, lost: &[u32]) -> Expedition {
        Expedition {
            id: ExpeditionId(u32::MAX), started: SimTime(100), ended: Some(SimTime(400)), origin: LocationId(0), deepest: LocationId(0), depth: 0, leader: PlayerId(0), purpose: None,
            company: Band::Party(a2_base::ids::PartyId(0)), members: (0..members).map(PlayerId).collect(), lost: lost.iter().copied().map(PlayerId).collect(),
            ending, tally, nerve: Vec::new(), significance: 0, detail: None,
        }
    }

    /// Every verdict, with a near miss for each that lacked the one thing that decided it.
    #[test]
    fn each_verdict_is_reached_by_what_decides_it_and_missed_without_it() {
        let (content, world) = crate::test_run::twelve_days();
        let ordinary = Ordinary::same_everywhere(100, 50);
        let rich = Tally { won: 3, col: 900, xp: 100, ..Tally::default() };
        let poor = Tally { won: 1, col: 20, ..Tally::default() };
        let judged = |ending: Ending, tally: Tally, members: u32, lost: &[u32]| judge(world, content, &ordinary, &Chronicled::of(world), &outing(ending, tally, members, lost)).unwrap().verdict;
        let boss = a2_base::ids::BossId(0);
        assert_eq!(judged(Ending::BossFell(boss), poor, 3, &[]), Verdict::Triumph);
        assert_eq!(judged(Ending::Home, rich, 3, &[]), Verdict::GoodDay);
        assert_eq!(judged(Ending::Home, Tally { finds: 1, ..poor }, 3, &[]), Verdict::GoodDay, "a find is a good day on its own");
        assert_eq!(judged(Ending::Home, poor, 3, &[]), Verdict::Uneventful, "near miss: nothing found, nothing taken above the middle");
        assert_eq!(judged(Ending::Home, Tally { harm: 3000, ..rich }, 3, &[]), Verdict::PaidFor, "hurt, but it paid");
        assert_eq!(judged(Ending::Home, Tally { harm: 3000, ..poor }, 3, &[]), Verdict::Narrow, "hurt and nothing for it");
        assert_eq!(judged(Ending::Home, Tally { harm: 6, ..poor }, 3, &[]), Verdict::Uneventful, "near miss: a scratch is not being hurt");
        assert_eq!(judged(Ending::Fled, rich, 3, &[]), Verdict::Rout);
        assert_eq!(judged(Ending::TurnedBack(Why::Hurt), poor, 3, &[]), Verdict::Wasted);
        assert_eq!(judged(Ending::TurnedBack(Why::Hurt), rich, 3, &[]), Verdict::GoodDay, "near miss: turned back, but not empty-handed");
        assert_eq!(judged(Ending::Home, rich, 3, &[2]), Verdict::PaidFor, "someone did not come back, and it paid");
        assert_eq!(judged(Ending::Home, poor, 3, &[2]), Verdict::Disaster, "someone did not come back, for nothing");
        assert_eq!(judged(Ending::WipedOut, rich, 3, &[0, 1, 2]), Verdict::Disaster);
        assert_eq!(judged(Ending::Home, rich, 2, &[1]), Verdict::Disaster, "half the party lost");
        let mut open = outing(Ending::Home, rich, 3, &[]);
        open.ended = None;
        assert!(judge(world, content, &ordinary, &Chronicled::of(world), &open).is_none(), "an outing still out has no verdict yet");
    }

    /// A ground that usually costs nothing used to switch the verdict off, so a day that cost
    /// most of a person's life was told as one that left them unbroken.
    #[test]
    fn a_costly_day_is_hurt_even_where_the_ground_usually_costs_nothing() {
        let (content, world) = crate::test_run::twelve_days();
        let free = Ordinary::same_everywhere(100, 0);
        let alone = |harm: u32| judge(world, content, &free, &Chronicled::of(world), &outing(Ending::Home, Tally { won: 1, col: 20, harm, ..Tally::default() }, 1, &[])).unwrap();
        let hit_points = world.players[0].body.hp_max;
        assert_eq!(alone(0).verdict, Verdict::Uneventful);
        assert_eq!(alone(hit_points / HURT_SHARE).verdict, Verdict::Uneventful, "near miss: exactly the share is not over it");
        let hurt = alone(hit_points);
        assert_eq!(hurt.verdict, Verdict::Narrow);
        assert!(matches!(hurt.beat, Beat::Cost { harm, .. } if harm == hit_points), "{:?}", hurt.beat);
        // The ground's own middle caps the threshold where it is lower than the share.
        assert_eq!(hurt_over(Middle { col_head: 0, harm_head: 10 }, 1000), 20);
        assert_eq!(hurt_over(Middle { col_head: 0, harm_head: 400 }, 1000), 200);
        assert_eq!(hurt_over(Middle { col_head: 0, harm_head: 0 }, 1000), 200);
    }

    #[test]
    fn a_recorded_lasting_injury_is_the_beat_of_a_narrow_outing() {
        let (content,base)=crate::test_run::twelve_days();
        let mut world=base.clone();
        let event=EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(a2_sim::state::ChronicleEvent {
            id:event,time:SimTime(200),kind:content.runtime.chronicle(ChronicleName::LastingInjury).unwrap(),actors:vec![PlayerId(0)],
            location:LocationId(0),reasons:Vec::new(),item:None,commitment:None,value:0,second:None,expedition:Some(a2_base::ids::ExpeditionId(0)),fact:None,
        });
        let mut outing=outing(Ending::Home,Tally {harm:400,wounds:1,..Tally::default()},1,&[]);
        outing.id=a2_base::ids::ExpeditionId(0);
        outing.detail=Some(Default::default());
        let judged=judge(&world,content,&Ordinary::same_everywhere(100,50),&Chronicled::of(&world),&outing).unwrap();
        assert_eq!(judged.verdict,Verdict::Narrow);
        assert_eq!(judged.beat,Beat::Injury(event));
    }

    /// A good day names what made it one: the thing found, or the takings, and never a thing
    /// that was not recorded.
    #[test]
    fn a_good_day_rests_on_what_was_found_or_on_the_takings() {
        let (content, world) = crate::test_run::twelve_days();
        let ordinary = Ordinary::same_everywhere(100, 50);
        let beat = |tally: Tally| judge(world, content, &ordinary, &Chronicled::of(world), &outing(Ending::Home, tally, 3, &[])).unwrap().beat;
        assert_eq!(beat(Tally { won: 3, col: 900, xp: 100, ..Tally::default() }), Beat::Takings { col: 900, xp: 100 });
        assert_eq!(beat(Tally { chests: 2, finds: 1, ..Tally::default() }), Beat::FoundCounted { chests: 2, finds: 1 });
        // Reaching a place nobody had stood in is not finding anything.
        assert_eq!(judge(world, content, &ordinary, &Chronicled::of(world), &outing(Ending::Home, Tally { won: 1, col: 20, reached: 3, ..Tally::default() }, 3, &[])).unwrap().verdict, Verdict::Uneventful);
    }

    #[test]
    fn a_real_run_judges_every_ended_outing_and_no_one_verdict_is_most_of_them() {
        let (content, world) = crate::test_run::twelve_days();
        let ordinary = Ordinary::of(world);
        let chronicled = Chronicled::of(world);
        let mut seen = std::collections::BTreeMap::<Verdict, usize>::new();
        let mut told = 0;
        for outing in world.expeditions.iter().filter(|outing| !outing.open()) {
            let judged = judge(world, content, &ordinary, &chronicled, outing).expect("an ended outing is judged");
            *seen.entry(judged.verdict).or_default() += 1;
            told += 1;
            if judged.verdict == Verdict::Triumph { assert_eq!(judged.beat, Beat::BossFell); }
            if let Beat::Found(event) = judged.beat {
                let found = &world.chronicle[event.index()];
                assert_eq!(found.expedition, Some(outing.id), "a find is an event of this outing");
                let name = content.runtime.chronicle_name(found.kind);
                assert!(matches!(name, Some(ChronicleName::ChestOpened | ChronicleName::Discovery | ChronicleName::HiddenWaterFound | ChronicleName::VistaFound | ChronicleName::BookFound | ChronicleName::RoomFound | ChronicleName::KeyTaken)), "{name:?}");
            }
            if judged.verdict == Verdict::Rout { assert!(matches!(judged.beat, Beat::Ran(_)), "a rout is told from what ran: {:?}", judged.beat); }
        }
        assert!(told >= 100, "the sample is large enough to mean something: {told}");
        let most = seen.iter().max_by_key(|(_, count)| **count).expect("outings were judged");
        assert!(*most.1 * 100 <= told * 60, "{:?} is {} of {told} outings: {seen:?}", most.0, most.1);
        assert_eq!(Verdict::ALL.iter().map(|verdict| verdict.goodness()).collect::<std::collections::BTreeSet<_>>().len(), 8);
    }
}

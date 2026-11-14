//! The one teller of an outing: a sentence that leads with how it went and rests on the
//! beat that made it so. A life story, a list of outings and a raid's sheet say an outing
//! through this function and the telling pack's templates, so they cannot disagree.

use a2_base::ids::{EventId, ExpeditionId, PlayerId};
use a2_content::Content;
use a2_content::runtime::ChronicleName;
use a2_sim::World;
use a2_sim::expedition::{Band, Expedition, Why};
use crate::expeditions::{Chronicled, EventEvidence, Note, PurposeLookup};
use crate::told::{Entity, Told};
use crate::verdicts::{is_found, judge, judge_world, purpose, Beat, Judged, Met, Ordinary, Purpose, Verdict};

/// How many of the things an outing found its listing names.
const NAMED_FINDS: usize = 3;

/// The wording of a verdict that fits what is recorded of the outing. The features are tried in this order: someone did not
/// come back, the leader went alone and is named in the sentence because no life is telling it (`solo`), the leader went alone
/// (`alone`), it went down into the labyrinth. The first for which the pack has a wording (`outing-<verdict>-lost`, `-solo`,
/// `-alone`, `-deep`) is the one used, and an outing with none of them, or a verdict with no wording for them, is told in the
/// verdict's plain wording. `named` is whether the sentence has to name the leader: it stands in a list and not in their life.
fn wording(world: &World, verdict: Verdict, outing: &Expedition, named: bool) -> String {
    let plain = format!("outing-{}", verdict.name());
    let alone = outing.company == Band::Alone;
    let features = [(!outing.lost.is_empty(), "lost"), (alone && named, "solo"), (alone, "alone"), (outing.depth > 0, "deep")];
    features.into_iter().filter(|(recorded, _)| *recorded).map(|(_, feature)| format!("{plain}-{feature}")).find(|name| world.telling.template(name).is_some()).unwrap_or(plain)
}

fn fill(world: &World, name: &str, values: &[(&str, Told)]) -> Told {
    let text = &world.telling.template(name).unwrap_or_else(|| panic!("missing outing template {name}")).text;
    Told::fill(name, text, values)
}

/// A figure with its thousands set off by commas: 4,808.
pub(crate) fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at) % 3 == 0 { out.push(','); }
        out.push(digit);
    }
    out
}

/// The names in a list, each once, in the order they came: two finds of one thing are one name.
fn distinct(told: Vec<Told>) -> Vec<Told> {
    let mut out: Vec<Told> = Vec::new();
    for one in told { if !out.iter().any(|known| known.text == one.text) { out.push(one); } }
    out
}

/// An outing as it is told.
pub struct Outings<'a> { world: &'a World, content: &'a Content, ordinary: Ordinary, chronicled: Chronicled, evidence: std::sync::Mutex<std::collections::BTreeMap<ExpeditionId, OutingEvidence>> }

#[derive(Default)]
struct OutingEvidence { judged: Option<Option<Judged>>, purpose: Option<Told>, beat: Option<Told>, foe: Option<Option<Told>> }

impl<'a> Outings<'a> {
    pub fn new(world: &'a World, content: &'a Content) -> Self { Self { world, content, ordinary: Ordinary::of(world), chronicled: Chronicled::with_purposes(world,content), evidence: Default::default() } }
    /// As `new`, reading the chronicle through the batch view when one is at hand.
    pub(crate) fn with_view(world: &'a World, content: &'a Content, view: &a2_model::chronicle::ChronicleViewCell<'_>) -> Self { Self { world, content, ordinary: Ordinary::of(world), chronicled: Chronicled::with_purposes_view(world,content,view), evidence: Default::default() } }

    pub(crate) fn judged_world(&self, id: ExpeditionId) -> Option<Judged> {
        let outing = self.world.expedition(id)?;
        let mut evidence = self.evidence.lock().expect("outing evidence lock poisoned");
        *evidence.entry(id).or_default().judged.get_or_insert_with(|| judge_world(self.world,self.content,&self.ordinary,&self.chronicled,outing))
    }

    pub(crate) fn tell_world(&self, id: ExpeditionId, viewpoint: Option<PlayerId>) -> Option<(Verdict, Told)> {
        let outing = self.world.expedition(id)?;
        let mut evidence = self.evidence.lock().expect("outing evidence lock poisoned");
        self.tell_with(outing, viewpoint, evidence.entry(id).or_default(), true)
    }

    /// The chronicle events that name each outing, found once for the world these outings are told from.
    pub fn chronicled(&self) -> &Chronicled { &self.chronicled }

    pub fn judged(&self, outing: &Expedition) -> Option<Judged> { judge(self.world, self.content, &self.ordinary, &self.chronicled, outing) }

    fn player(&self, id: PlayerId) -> Told { Told::naming(crate::history::player_name(self.world, self.content, id), Entity::Player(id)) }

    fn figure(&self, value: impl Into<u64>) -> Told { Told::from(grouped(value.into()).as_str()) }

    /// Who went and how: "alone", "leading a party of 3", "with Klein's party of 3", "on the raid against Illfang".
    /// Told from `viewpoint`'s side where there is one, and by the leader's name where there is not.
    fn how(&self, outing: &Expedition, viewpoint: Option<PlayerId>) -> Told {
        let went = self.chronicled.went(self.world, outing);
        let size = Told::from(went.len().to_string().as_str());
        let leader = self.player(outing.leader);
        let (name, values): (&str, Vec<(&str, Told)>) = match (outing.company, viewpoint) {
            (Band::Raid { boss, .. }, Some(_)) => ("outing-how-raid", vec![("{boss}", Told::naming(&self.content.bosses[boss.index()].name, Entity::Boss(boss)))]),
            (Band::Raid { boss, .. }, None) => ("outing-how-raid-of", vec![("{boss}", Told::naming(&self.content.bosses[boss.index()].name, Entity::Boss(boss))), ("{leader}", leader)]),
            (Band::Alone, _) => ("outing-how-alone", Vec::new()),
            (Band::Party(_), Some(who)) => match (who == outing.leader, went.iter().copied().find(|member| *member != who)) {
                (true, Some(other)) => ("outing-how-leading-with", vec![("{other}", self.player(other))]),
                (true, None) => ("outing-how-leading", vec![("{size}", size)]),
                (false, Some(other)) => ("outing-how-with", vec![("{other}", self.player(other))]),
                (false, None) => ("outing-how-party", vec![("{leader}", leader), ("{size}", size)]),
            },
            (Band::Party(_), _) => ("outing-how-party", vec![("{leader}", leader), ("{size}", size)]),
        };
        fill(self.world, name, &values)
    }

    /// Where it got to, with how far down the labyrinth that was.
    fn place(&self, outing: &Expedition) -> Told {
        // An outing that brought a boss down is told at the boss's own place, the one the fall itself is recorded at.
        let deepest = match outing.ending { a2_sim::expedition::Ending::BossFell(boss) => self.content.bosses[boss.index()].location, _ => outing.deepest };
        let place = Told::naming(&self.content.locations[deepest.index()].name, Entity::Location(deepest));
        // A place that is itself a numbered level needs no depth said after it.
        if outing.depth == 0 || self.content.locations[deepest.index()].name.contains("Level") { place } else { fill(self.world, "outing-where-deep", &[("{place}", place), ("{level}", Told::from(outing.depth.to_string().as_str()))]) }
    }

    /// What it was for, said as a clause that follows "went out": the plan the leader recorded
    /// when they set out, or for an outing that recorded none the plan they last made, said to
    /// be inferred. A raid is for its boss and says nothing else.
    fn purpose(&self, outing: &Expedition, world_outing:bool) -> Told {
        if outing.raid().is_some() { return Told::default(); }
        let found = if world_outing {match self.chronicled.purpose(self.content,outing) {
            PurposeLookup::Unavailable=>purpose(self.world,self.content,outing),
            PurposeLookup::Absent=>None,
            PurposeLookup::Found(found)=>Some(found),
        }} else {purpose(self.world,self.content,outing)};
        let Some(found) = found else { return Told::default(); };
        let says = &self.content.methods[found.method().index()].says;
        if says.is_empty() { return Told::default(); }
        fill(self.world, if matches!(found, Purpose::Recorded(_)) { "outing-purpose" } else { "outing-purpose-inferred" }, &[("{says}", Told::from(says.as_str()))])
    }

    /// A kind of creature and how many of it: "a Frenzy Boar", "a Frenzy Boar and 2 more of its kind".
    fn met(&self, met: Met) -> Told {
        let name = Told::naming(&self.content.monsters[met.monster.index()].name, Entity::Monster(met.monster));
        if met.count <= 1 { fill(self.world, "outing-met-one", &[("{monster}", name)]) } else {
            fill(self.world, "outing-met-many", &[("{monster}", name), ("{more}", Told::from((met.count - 1).to_string().as_str()))])
        }
    }

    /// A thing found, named by the event that records it: "they opened the watch post strongbox".
    fn found(&self, event: EventId) -> Told { self.found_as(event, "found") }

    /// The same thing as a noun phrase for a list: "the watch post strongbox". `form` is `found` for the clause and `find` for the noun.
    fn found_as(&self, event: EventId, form: &str) -> Told {
        let mut reader = self.world.chronicle.reader();
        let event = EventEvidence::from(reader.get(event.index()).expect("found event exists"));
        self.found_evidence(event,form)
    }

    fn found_evidence(&self,event:EventEvidence,form:&str)->Told {
        let place = Told::naming(&self.content.locations[event.location.index()].name, Entity::Location(event.location));
        let words = |domain| Told::from(self.world.domain_words(domain, event.value).unwrap_or_else(|| panic!("a found thing names a {}", domain.name())).as_str());
        let name = self.content.runtime.chronicle_name(event.kind).unwrap_or_else(|| panic!("a find is a kind the runtime knows"));
        let (kind, values): (&str, Vec<(&str, Told)>) = match name {
            ChronicleName::ChestOpened => ("chest", vec![("{chest}", words(a2_content::ChronicleDomain::Chest))]),
            ChronicleName::RoomFound => ("room", vec![("{room}", Told::from(crate::expeditions::room_words(self.content, event.value).as_str())), ("{place}", place)]),
            ChronicleName::HiddenWaterFound => ("water", vec![("{water}", words(a2_content::ChronicleDomain::Water)), ("{place}", place)]),
            ChronicleName::KeyTaken => ("key", vec![("{key}", Told::naming(&words(a2_content::ChronicleDomain::ItemKind).text, Entity::Kind(a2_base::ids::ItemKindId(u16::try_from(event.value).expect("a taken key names its kind")))))]),
            ChronicleName::BookFound => ("book", vec![("{book}", Told::from(event.item.map_or_else(|| "a book".to_owned(), |item| self.content.items[self.world.items[item.index()].kind.index()].name.clone()).as_str())), ("{place}", place)]),
            // A place with one view has its name; one with several is only said to have a view.
            ChronicleName::VistaFound => {
                let mut here = self.content.vistas.iter().filter(|vista| vista.location == event.location);
                match (here.next(), here.next()) {
                    (Some(vista), None) => ("vista-named", vec![("{vista}", Told::from(crate::retelling::inline_name(&vista.name).as_str())), ("{place}", place)]),
                    _ => ("vista", vec![("{place}", place)]),
                }
            }
            ChronicleName::Discovery => ("place", vec![("{place}", place)]),
            other => panic!("{} is not a thing found", other.name()),
        };
        fill(self.world, &format!("outing-{form}-{kind}"), &values)
    }

    /// Up to three of the things an outing found that its log kept, as a list of noun phrases: "the dry cistern, a copy of Lore and a view from the ridge".
    /// Empty where the log kept none.
    fn named_finds(&self, outing: &Expedition) -> Option<Told> {
        let mut seen = Vec::<EventId>::new();
        self.chronicled.visit_lines(self.world, self.content, outing, |line| {
            if let crate::expeditions::Line::Event { mark, event, .. } = line && is_found(self.content, mark, event) && !seen.contains(&event.id) { seen.push(event.id); }
        });
        let mut named = distinct(seen.into_iter().map(|event| self.found_as(event, "find")).collect());
        named.truncate(NAMED_FINDS);
        let last = named.pop()?;
        if named.is_empty() { return Some(last); }
        Some(fill(self.world, "outing-list-and", &[("{rest}", Told::join(named, &fill(self.world, "outing-list-separator", &[]).text)), ("{last}", last)]))
    }

    /// "a chest" or "3 chests", "a hidden thing" or "2 hidden things".
    fn counted(&self, one: &str, many: &str, count: u8) -> Told {
        if count == 1 { fill(self.world, one, &[]) } else { fill(self.world, many, &[("{n}", Told::from(count.to_string().as_str()))]) }
    }

    fn beat(&self, outing: &Expedition, judged: &Judged, projected:bool) -> Told {
        let (name, values): (&str, Vec<(&str, Told)>) = match judged.beat {
            // A raid went for the boss by name already, so what it did is that the lord was brought down.
            // A raid went for the boss by name already. The lord of a floor is the one whose fall opens the next; a field boss is not.
            Beat::BossFell => match outing.company {
                Band::Raid { boss, .. } if self.content.bosses[boss.index()].field => ("outing-beat-boss-field", Vec::new()),
                Band::Raid { .. } => ("outing-beat-boss-raid", Vec::new()),
                _ => ("outing-beat-boss", Vec::new()),
            },
            Beat::Lost(who) => ("outing-beat-lost", vec![("{who}", self.player(who))]),
            Beat::Cost { harm, hardest: Some(met) } => ("outing-beat-cost-against", vec![("{harm}", self.figure(harm)), ("{met}", self.met(met))]),
            Beat::Cost { harm, hardest: None } => ("outing-beat-cost", vec![("{harm}", self.figure(harm))]),
            Beat::Injury(id) => {
                let event=if projected {self.chronicled.evidence(id)} else {
                    let mut reader=self.world.chronicle.reader();
                    EventEvidence::from(reader.get(id.index()).expect("injury event exists"))
                };
                let injured=event.actor.expect("a lasting injury names the injured person");
                ("outing-beat-injury", vec![("{who}",self.player(injured)),("{injury}",crate::fights::injury_told(self.world,event.value))])
            }
            Beat::Ran(Some(met)) => ("outing-beat-ran-from", vec![("{met}", self.met(met))]),
            Beat::Ran(None) => ("outing-beat-ran", Vec::new()),
            Beat::Found(event) => return if projected {self.found_evidence(self.chronicled.evidence(event),"found")} else {self.found(event)},
            Beat::FoundCounted { chests, finds: 0 } => ("outing-beat-found-chests", vec![("{chests}", self.counted("outing-chests-one", "outing-chests-many", chests))]),
            Beat::FoundCounted { chests: 0, finds } => ("outing-beat-found-hidden", vec![("{hidden}", self.counted("outing-hidden-one", "outing-hidden-many", finds))]),
            Beat::FoundCounted { chests, finds } => ("outing-beat-found-both", vec![("{chests}", self.counted("outing-chests-one", "outing-chests-many", chests)), ("{hidden}", self.counted("outing-hidden-one", "outing-hidden-many", finds))]),
            Beat::Takings { col, xp: 0 } => ("outing-beat-takings-col", vec![("{col}", self.figure(col))]),
            Beat::Takings { col: 0, xp } => ("outing-beat-takings-xp", vec![("{xp}", self.figure(xp))]),
            Beat::Takings { col, xp } => ("outing-beat-takings", vec![("{col}", self.figure(col)), ("{xp}", self.figure(xp))]),
            Beat::Trap => ("outing-beat-trap", Vec::new()),
            Beat::Turned(why) => (match why { Why::Hurt => "outing-beat-turned-hurt", Why::PackFull => "outing-beat-turned-pack", Why::RemediesGone => "outing-beat-turned-remedies", Why::LostSomeone => "outing-beat-turned-lost", Why::Trapped => "outing-beat-turned-trapped", Why::Nerve => "outing-beat-turned-nerve" }, Vec::new()),
            Beat::Nothing => ("outing-beat-nothing", Vec::new()),
        };
        fill(self.world, name, &values)
    }

    fn fought_foe(&self, outing: &Expedition) -> Option<Told> {
        let foe=outing.detail.as_ref().and_then(|detail|detail.log.iter().rev().find_map(|entry|match entry.what {
            a2_sim::expedition::Logged::Fight {monster,boss,..}=>Some((monster,boss)),
            a2_sim::expedition::Logged::Event {..}=>None,
        }));
        foe.or_else(||self.world.fights.iter().rev().find(|fight|fight.expedition==Some(outing.id)).map(|fight|(fight.monster,fight.boss))).map(|(monster,boss)|match boss {
            Some(boss)=>Told::naming(&self.content.bosses[boss.index()].name,Entity::Boss(boss)),
            None=>Told::naming(&self.content.monsters[monster.index()].name,Entity::Monster(monster)),
        })
    }

    /// What a good day cost, said as a clause that follows its beat: nothing lost, or the hit points that were.
    fn cost(&self, outing: &Expedition) -> Told {
        if outing.tally.harm == 0 { fill(self.world, "outing-cost-none", &[]) } else { fill(self.world, "outing-cost-some", &[("{harm}", self.figure(outing.tally.harm))]) }
    }

    /// The outing in a sentence, or nothing for one that is still out. `viewpoint` is whose life it is told in.
    /// An uneventful outing is told here too: a caller that folds such outings into a working
    /// stretch asks `judged` first and does not ask for its sentence. A lone outing told with no
    /// viewpoint names the one who went, since "alone" alone would leave them unnamed.
    pub fn tell(&self, outing: &Expedition, viewpoint: Option<PlayerId>) -> Option<(Verdict, Told)> {
        self.tell_with(outing, viewpoint, &mut OutingEvidence::default(), false)
    }

    fn tell_with(&self, outing: &Expedition, viewpoint: Option<PlayerId>, evidence: &mut OutingEvidence, world_outing:bool) -> Option<(Verdict, Told)> {
        let projected=world_outing && self.chronicled.projected();
        let judged = (*evidence.judged.get_or_insert_with(|| if world_outing {judge_world(self.world,self.content,&self.ordinary,&self.chronicled,outing)} else {self.judged(outing)}))?;
        let name = wording(self.world, judged.verdict, outing, viewpoint.is_none());
        let values = [("{how}", self.how(outing, viewpoint)), ("{where}", self.place(outing)), ("{purpose}", evidence.purpose.get_or_insert_with(|| self.purpose(outing,world_outing)).clone()), ("{beat}", evidence.beat.get_or_insert_with(|| self.beat(outing, &judged, projected)).clone()), ("{cost}", self.cost(outing)), ("{leader}", self.player(outing.leader))];
        let mut told=fill(self.world, &name, &values);
        let specific=told.mentions.iter().any(|mention|match mention.entity {
            Entity::Player(who)=>who!=outing.leader,
            Entity::Boss(_)|Entity::Monster(_)|Entity::Kind(_)|Entity::Gear(_)=>true,
            _=>false,
        });
        if !specific {
            if let Some(foe)=evidence.foe.get_or_insert_with(|| self.fought_foe(outing)).clone() {
                let detail=fill(self.world,"outing-fight-detail",&[("{foe}",foe)]);
                told=Told::join([told,detail]," ");
            }
        }
        Some((judged.verdict, told))
    }

    /// Who of a raid's company did not come back from a later march of the same raid, when this march lost no one itself: a raid that
    /// set out to the foot of the labyrinth and came home is not the end of a company that then went in and lost someone.
    fn lost_on_a_later_march(&self, outing: &Expedition) -> Option<Told> {
        let (raid, _) = outing.raid()?;
        let mut later: Vec<PlayerId> = Vec::new();
        for other in self.world.expeditions_of_raid(raid).filter(|other| other.id != outing.id && other.started >= outing.started) {
            for lost in &other.lost { if !later.contains(lost) { later.push(*lost); } }
        }
        let names: Vec<Told> = later.iter().map(|who| self.player(*who)).collect();
        match names.as_slice() {
            [] => None,
            [only] => Some(only.clone()),
            [first, second] => Some(fill(self.world, "outing-two-people", &[("{first}", first.clone()), ("{second}", second.clone())])),
            [first, rest @ ..] => Some(fill(self.world, "outing-people-and-others", &[("{first}", first.clone()), ("{others}", Told::from(rest.len().to_string().as_str()))])),
        }
    }

    /// What lists an outing under `note`, with its figure: "The richest: 4,808 col."
    pub fn facet(&self, note: Note, outing: &Expedition) -> Told {
        let went = self.chronicled.went(self.world, outing).len();
        let heads = Told::from(went.to_string().as_str());
        let lost = Told::from(outing.lost.len().to_string().as_str());
        let alone = went == 1;
        let later = if note == Note::Raid && outing.lost.is_empty() && !matches!(outing.ending, a2_sim::expedition::Ending::BossFell(_)) { self.lost_on_a_later_march(outing) } else { None };
        let (name, values): (&str, Vec<(&str, Told)>) = match note {
            // One person is no raid of one.
            Note::Raid if matches!(outing.ending, a2_sim::expedition::Ending::BossFell(_)) => if alone { ("outing-facet-raid-fell-alone", Vec::new()) } else { ("outing-facet-raid-fell", vec![("{n}", heads)]) },
            Note::Raid if !outing.lost.is_empty() => if alone { ("outing-facet-raid-lost-alone", Vec::new()) } else { ("outing-facet-raid-lost", vec![("{lost}", lost), ("{n}", heads)]) },
            Note::Raid if later.is_some() => ("outing-facet-raid-then-lost", vec![("{n}", heads), ("{who}", later.expect("checked"))]),
            Note::Raid => if alone { ("outing-facet-raid-alone", Vec::new()) } else { ("outing-facet-raid", vec![("{n}", heads)]) },
            Note::Deepest => {
                let floor = crate::floors::of_location(self.content, outing.deepest).map_or(0, |floor| floor.number);
                ("outing-facet-deepest", vec![("{floor}", Told::from(floor.to_string().as_str())), ("{level}", Told::from(outing.depth.to_string().as_str()))])
            }
            Note::Deadliest => if alone { ("outing-facet-deadliest-alone", Vec::new()) } else { ("outing-facet-deadliest", vec![("{lost}", lost), ("{n}", heads)]) },
            Note::Richest => (if alone { "outing-facet-richest-alone" } else { "outing-facet-richest" }, vec![("{col}", self.figure(outing.tally.col))]),
            Note::Finds => {
                let finds = self.counted("outing-hidden-one", "outing-hidden-many", outing.tally.finds);
                match self.named_finds(outing) {
                    Some(named) => ("outing-facet-finds-named", vec![("{finds}", finds), ("{named}", named)]),
                    None => ("outing-facet-finds", vec![("{finds}", finds)]),
                }
            }
        };
        fill(self.world, name, &values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projected_beats_render_after_chronicle_is_removed() {
        use a2_base::SimTime;
        use a2_base::ids::{ExpeditionId,LocationId,PartyId};
        use a2_sim::expedition::{Ending,Tally};
        use a2_sim::state::ChronicleEvent;
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=5;content.population.cast=false;content.resolve_runtime().unwrap();
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();
        let event=|id,kind,expedition|ChronicleEvent {id:EventId(id),time:SimTime(10),kind:content.runtime.chronicle(kind).unwrap(),actors:vec![PlayerId(0)],location:LocationId(0),reasons:vec![],item:None,commitment:None,fact:None,value:0,second:None,expedition:Some(ExpeditionId(expedition))};
        world.chronicle.push(event(0,ChronicleName::Discovery,51));
        world.chronicle.push(event(1,ChronicleName::LastingInjury,99));
        let outing=|id,tally|Expedition {id:ExpeditionId(id),started:SimTime(1),ended:Some(SimTime(20)),origin:LocationId(0),deepest:LocationId(0),depth:0,leader:PlayerId(0),purpose:None,company:Band::Party(PartyId(0)),members:vec![PlayerId(0)],lost:vec![],ending:Ending::Home,tally,nerve:vec![],significance:0,detail:None};
        let found=outing(51,Tally::default());
        let injured=outing(99,Tally {wounds:1,harm:100,..Tally::default()});
        world.expeditions=vec![found.clone(),injured.clone()].into();
        world.chronicle.seal(1,|_|false);world.chronicle.seal(2,|_|false);
        let teller=Outings::new(&world,&content);
        let cases=[&found,&injured].map(|outing|{let judged=teller.judged(outing).unwrap();(judged,teller.beat(outing,&judged,false))});
        assert!(matches!(cases[0].0.beat,Beat::Found(EventId(0))));
        assert!(matches!(cases[1].0.beat,Beat::Injury(EventId(1))));
        let index=Chronicled::of(&world);
        let mut without=world.clone();without.chronicle.clear();
        let projected=Outings {world:&without,content:&content,ordinary:Ordinary::of(&without),chronicled:index,evidence:Default::default()};
        for (outing,(judged,expected)) in [&found,&injured].into_iter().zip(cases) {
            assert_eq!(projected.judged_world(outing.id),Some(judged));
            assert_eq!(projected.beat(outing,&judged,true),expected);
        }
        println!("compact event slot: {} bytes",std::mem::size_of::<(u32,EventEvidence)>());
    }

    #[test]
    fn projected_find_forms_match_for_each_recorded_kind() {
        use a2_base::SimTime;
        use a2_base::ids::{ExpeditionId,LocationId};
        use a2_sim::expedition::{Ending,Tally};
        use a2_sim::state::ChronicleEvent;
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=5;content.population.cast=false;content.resolve_runtime().unwrap();
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();
        let book_kind=content.items.iter().find(|item|item.name=="The Stillroom Book").unwrap().id;
        let book=a2_base::ids::ItemId(world.items.len() as u32);
        world.items.push(a2_sim::state::ItemInstance {id:book,kind:book_kind,owner:a2_sim::state::ItemOwner::Destroyed,plus:0,durability:1,created:SimTime(0),maker:None,owners:vec![],upgrades:vec![],kills:0,facts:vec![],author:None,mended:None,won:None,grade:0});
        let kinds=[ChronicleName::Discovery,ChronicleName::ChestOpened,ChronicleName::RoomFound,ChronicleName::HiddenWaterFound,ChronicleName::KeyTaken,ChronicleName::BookFound,ChronicleName::VistaFound];
        for (index,kind) in kinds.into_iter().enumerate() {
            world.chronicle.push(ChronicleEvent {id:EventId(index as u32),time:SimTime(10),kind:content.runtime.chronicle(kind).unwrap(),actors:vec![PlayerId(0)],location:LocationId(0),reasons:vec![],item:(kind==ChronicleName::BookFound).then_some(book),commitment:None,fact:None,value:0,second:None,expedition:Some(ExpeditionId(index as u32*10+1))});
        }
        world.expeditions=(0..kinds.len()).map(|index|Expedition {id:ExpeditionId(index as u32*10+1),started:SimTime(1),ended:Some(SimTime(20)),origin:LocationId(0),deepest:LocationId(0),depth:0,leader:PlayerId(0),purpose:None,company:Band::Alone,members:vec![PlayerId(0)],lost:vec![],ending:Ending::Home,tally:Tally::default(),nerve:vec![],significance:0,detail:None}).collect::<Vec<_>>().into();
        world.chronicle.seal(3,|_|false);world.chronicle.seal(7,|_|false);
        let direct=Outings::new(&world,&content);
        let expected:Vec<_>=(0..kinds.len()).map(|index|["found","find"].map(|form|direct.found_as(EventId(index as u32),form))).collect();
        assert!(expected[5].iter().all(|told|told.text.contains("The Stillroom Book")));
        let index=Chronicled::of(&world);
        let mut without=world.clone();without.chronicle.clear();
        let projected=Outings {world:&without,content:&content,ordinary:Ordinary::of(&without),chronicled:index,evidence:Default::default()};
        for (index,forms) in expected.into_iter().enumerate() {
            for (form,expected) in ["found","find"].into_iter().zip(forms) {
                assert_eq!(projected.found_evidence(projected.chronicled.evidence(EventId(index as u32)),form),expected);
            }
        }
    }

    #[test]
    fn figures_are_grouped_by_thousands() {
        assert_eq!([grouped(0), grouped(999), grouped(1000), grouped(4808), grouped(1_234_567)], ["0", "999", "1,000", "4,808", "1,234,567"]);
    }

    #[test]
    fn every_ended_outing_of_a_real_run_is_told_by_its_verdict_and_the_same_way_every_time() {
        let (content, world) = crate::test_run::twelve_days();
        let outings = Outings::new(world, content);
        let mut told = 0;
        for outing in world.expeditions.iter().filter(|outing| !outing.open()) {
            let (verdict, first) = outings.tell(outing, Some(outing.leader)).expect("an ended outing is told");
            let (_, second) = outings.tell(outing, Some(outing.leader)).unwrap();
            assert_eq!(first, second, "an outing is told the same way every time");
            assert!(!first.text.contains('{') && !first.text.is_empty(), "{verdict:?}: {}", first.text);
            assert!(!first.text.contains("worth the walk") && !first.text.contains("something"), "no outing is told as an unnamed find: {}", first.text);
            assert!(!first.text.contains("no one but"), "{}", first.text);
            let listed = outings.tell(outing, None).expect("an ended outing is told").1;
            if outing.company == Band::Alone { assert!(listed.text.starts_with(&crate::history::player_name(world, content, outing.leader).to_owned()), "a lone outing in a list is headed by who went: {}", listed.text); }
            told += 1;
        }
        assert!(told > 0);
        assert!(outings.tell(&world.expeditions.iter().find(|outing| outing.open()).cloned().unwrap_or_else(|| { let mut open = world.expeditions[0].clone(); open.ended = None; open }), None).is_none());
    }

    #[test]
    fn a_party_outing_names_a_real_companion_from_the_leaders_view() {
        let (content, world) = crate::test_run::twelve_days();
        let mut outing = world.expeditions.iter().find(|outing| !outing.open() && outing.raid().is_none()).cloned().expect("a plain outing");
        let companion = world.players.iter().map(|player| player.id).find(|id| *id != outing.leader).expect("another person");
        outing.company = Band::Party(a2_base::ids::PartyId(0));
        outing.members = vec![outing.leader, companion];
        let told = Outings::new(world, content).how(&outing, Some(outing.leader));
        assert_eq!(told.text, format!("leading a party with {}", crate::history::player_name(world, content, companion)));
        assert!(told.mentions.iter().any(|mention| mention.entity == Entity::Player(companion)));
    }

    #[test]
    fn an_outing_without_another_named_detail_can_name_a_recorded_fight() {
        let (content,saved_world)=crate::test_run::twelve_days();
        let mut world=saved_world.clone();
        let mut outing=world.expeditions.first().expect("a real run has an outing").clone();
        outing.id=a2_base::ids::ExpeditionId(u32::try_from(world.expeditions.len()).unwrap());
        outing.started=a2_base::SimTime(1);outing.ended=Some(a2_base::SimTime(2));outing.origin=content.population.start;outing.deepest=outing.origin;
        outing.depth=0;outing.leader=PlayerId(0);outing.purpose=None;outing.company=Band::Alone;outing.members=vec![outing.leader];outing.lost.clear();
        outing.ending=a2_sim::expedition::Ending::Home;outing.tally=Default::default();outing.detail=None;
        let mut fight=world.fights.first().expect("the reference run kept a fight").clone();
        fight.id=a2_base::ids::FightId(u32::try_from(world.fights.len()).unwrap());fight.expedition=Some(outing.id);fight.players=vec![outing.leader];
        world.fights.push(fight);
        let (_,told)=Outings::new(&world,&content).tell(&outing,Some(outing.leader)).expect("the outing is over");
        assert!(told.text.contains("One fight was against "),"{}",told.text);
        assert!(told.mentions.iter().any(|mention|matches!(mention.entity,Entity::Monster(_)|Entity::Boss(_))));
    }

    #[test]
    fn a_found_chest_is_not_given_a_second_article() {
        let (content,world)=crate::test_run::twelve_days();
        let outings=Outings::new(world,content);
        let told=world.expeditions.iter().filter(|outing|!outing.open()).flat_map(|outing|outings.chronicled.lines(world,content,outing)).find_map(|line|{
            let crate::expeditions::Line::Event {event,..}=line else {return None;};
            (content.runtime.chronicle_name(event.kind)==Some(ChronicleName::ChestOpened)).then(||outings.found_as(event.id,"found"))
        }).expect("a real outing opened a chest");
        assert!(told.text.starts_with("they opened the "),"{}",told.text);
        assert!(!told.text.contains("the the"),"{}",told.text);
    }

    /// The wording of a verdict follows what is recorded of the outing: who did not come back, whether the leader went alone,
    /// whether it went down. Two outings alike in those are worded alike whatever their numbers, and a verdict that has no
    /// wording for a feature is told in the next one the outing has.
    #[test]
    fn an_outing_is_worded_by_what_is_recorded_of_it_and_never_by_its_number() {
        let (_, world) = crate::test_run::twelve_days();
        let mut outing = world.expeditions.iter().find(|outing| !outing.open() && outing.raid().is_none()).cloned().expect("a plain outing");
        outing.company = Band::Party(a2_base::ids::PartyId(0));
        outing.depth = 0;
        outing.lost.clear();
        for number in [0, 1, 2, 3, 7, 1000] {
            outing.id = a2_base::ids::ExpeditionId(number);
            assert_eq!(wording(world, Verdict::Triumph, &outing, false), "outing-triumph", "a party that stayed on the surface and lost no one");
        }
        outing.depth = 2;
        assert_eq!(wording(world, Verdict::Triumph, &outing, false), "outing-triumph-deep");
        outing.company = Band::Alone;
        assert_eq!(wording(world, Verdict::Triumph, &outing, false), "outing-triumph-alone", "being alone is told before the depth");
        assert_eq!(wording(world, Verdict::Triumph, &outing, true), "outing-triumph-solo", "a lone outing in a list names who went");
        outing.lost = vec![outing.leader];
        assert_eq!(wording(world, Verdict::Triumph, &outing, false), "outing-triumph-lost", "a loss is told before everything else");
        assert_eq!(wording(world, Verdict::Disaster, &outing, false), "outing-disaster-alone", "a verdict with no wording for a loss falls to the next feature the outing has");
    }

    /// A row of the notable list says why it is listed, with the figure.
    #[test]
    fn a_listed_outing_says_the_figure_that_listed_it() {
        let (content, world) = crate::test_run::twelve_days();
        let outings = Outings::new(world, content);
        let mut outing = world.expeditions.iter().find(|outing| !outing.open() && outing.raid().is_none() && outing.depth > 0).cloned().expect("an outing that went down");
        outing.tally.col = 4808;
        assert!(outings.facet(Note::Richest, &outing).text.starts_with("The richest: 4,808 col"));
        let floor = crate::floors::of_location(content, outing.deepest).expect("a labyrinth is on a floor").number;
        assert_eq!(outings.facet(Note::Deepest, &outing).text, format!("The furthest down: floor {floor}, level {}.", outing.depth));
        outing.lost = outing.members.iter().copied().take(1).collect();
        let deadliest = if outing.members.len() == 1 { "The deadliest: the one who went did not come back.".to_owned() } else { format!("The deadliest: 1 of {} did not come back.", outing.members.len()) };
        assert_eq!(outings.facet(Note::Deadliest, &outing).text, deadliest);
        outing.tally.finds = 4;
        assert_eq!(outings.facet(Note::Finds, &outing).text, "The most found: 4 hidden things.");
    }

    #[test]
    fn two_finds_of_one_name_are_one_name_in_the_list() {
        let told = |text: &str| Told::from(text);
        let names: Vec<String> = distinct(vec![told("the Herd Shadow"), told("the Herd Shadow"), told("the Cut Shelf")]).into_iter().map(|one| one.text).collect();
        assert_eq!(names, ["the Herd Shadow", "the Cut Shelf"]);
    }

    /// The list of an outing that found several things names some of them, from its log; the figure alone is told where the log kept none.
    #[test]
    fn the_listing_of_an_outing_that_found_things_names_what_it_found() {
        let (content, world) = crate::test_run::twelve_days();
        let outings = Outings::new(world, content);
        let (outing, named) = world.expeditions.iter().filter(|outing| !outing.open()).find_map(|outing| outings.named_finds(outing).map(|named| (outing.clone(), named))).expect("some outing of the run found something its log kept");
        let mut outing = outing;
        outing.tally.finds = 4;
        let said = outings.facet(Note::Finds, &outing).text;
        assert_eq!(said, format!("The most found: 4 hidden things, among them {}.", named.text));
        assert!(!named.text.contains('{'), "{}", named.text);
        outing.detail = None;
        outing.id = a2_base::ids::ExpeditionId(u32::MAX);
        assert_eq!(outings.facet(Note::Finds, &outing).text, "The most found: 4 hidden things.", "an outing with no log names nothing");
    }

    /// What a hunt was for is what the method the leader followed says, and an outing that
    /// recorded nothing says so rather than passing a guess off as a record.
    #[test]
    fn an_outing_is_for_the_method_it_recorded_and_an_old_one_says_its_purpose_is_inferred() {
        let (content, world) = crate::test_run::twelve_days();
        let outings = Outings::new(world, content);
        let method = content.methods.iter().find(|method| !method.says.is_empty()).expect("the pack has methods that say what they are for");
        let plain = || world.expeditions.iter().filter(|outing| !outing.open() && outing.raid().is_none());
        let mut recorded_one = plain().next().cloned().expect("a plain outing");
        recorded_one.purpose = Some(method.id);
        let (_, recorded) = outings.tell(&recorded_one, Some(recorded_one.leader)).unwrap();
        assert!(recorded.text.contains(&format!(" to {}", method.says)) && !recorded.text.contains("their last plan"), "{}", recorded.text);
        // An outing that recorded nothing is told from the leader's last change of plan, and says so.
        let old = plain().cloned().map(|mut outing| { outing.purpose = None; outing }).find(|outing| matches!(purpose(world, content, outing), Some(Purpose::Inferred(_)))).expect("some outing follows a recorded change of plan");
        let Some(Purpose::Inferred(method)) = purpose(world, content, &old) else { unreachable!() };
        let (_, inferred) = outings.tell(&old, Some(old.leader)).unwrap();
        assert!(inferred.text.contains(&format!("by their last plan, to {}", content.methods[method.index()].says)), "{}", inferred.text);
        let mut planless = old.clone();
        planless.leader = PlayerId(u32::MAX);
        assert_eq!(purpose(world, content, &planless), None, "a leader who changed no plan has no purpose to infer");
    }
}

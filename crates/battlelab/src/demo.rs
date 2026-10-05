//! The gallery: fights chosen for what happens in them, each on a page of its own, and an
//! index that says what to look for.
//!
//! An exhibit names a scenario and what must happen in the fight, never a seed: the
//! first seed whose fight shows it is the one on the wall. A pinned seed would go on
//! showing some other fight the day a number in content changed.

use a2_battle::scenario::Cell;
use a2_battle::{Recorder, SideResult};
use a2_battle_text::narrate::{Tier, narrate};
use a2_battle_text::reading::{Reading, Viewpoint};
use a2_battle_text::sheet;

use crate::lab::Lab;
use crate::tell::{self, Told};

pub struct Exhibit {
    pub slug: &'static str,
    pub title: &'static str,
    pub scenario: &'static str,
    pub cell: usize,
    /// What the reader should watch for.
    pub note: &'static str,
    /// Event kinds that must all occur in the fight.
    pub shows: &'static [&'static str],
    /// The side that must win, where the exhibit is about a win.
    pub winner: Option<&'static str>,
}

/// Seeds tried before an exhibit is declared missing.
pub const SEARCH: u64 = 300;

pub const EXHIBITS: &[Exhibit] = &[
    Exhibit { slug: "duel", title: "A duel", scenario: "demo-duel", cell: 0, shows: &["item-dropped", "item-recovered"], winner: None,
        note: "A fencer who waits for the opening against a swordsman who opens with a skill whenever there is breath for one. Watch what each sees of the other's wind-up, and what happens when a sword leaves a hand." },
    Exhibit { slug: "armored-duel", title: "An armored duel", scenario: "demo-armored-duel", cell: 0, shows: &["armor-damaged", "died"], winner: None,
        note: "Mail from head to foot against a war pick. Open a blow that landed: the calculation shows what the mail stopped, what went through, and what the pick's point was made for." },
    Exhibit { slug: "maiming", title: "A maiming", scenario: "demo-maiming", cell: 0, shows: &["part-severed"], winner: None,
        note: "A great axe and nobody wearing anything. A limb is lost, and the fight goes on being fought by someone who no longer has it." },
    Exhibit { slug: "wolf-pack", title: "The hill pack", scenario: "demo-hill-pack", cell: 0, shows: &["action-interrupted", "wound-created"], winner: Some("party"),
        note: "The wolves of the hills all go for whoever is nearest to falling, and the big bite goes for a leg. Three adventurers find out which of them that is." },
    Exhibit { slug: "kobold-ambush", title: "A kobold ambush", scenario: "demo-kobold-ambush", cell: 0, shows: &["speech-act", "item-dropped"], winner: Some("party"),
        note: "One of each rank of the ruin's garrison. The sentry's spear goes for a leg, the trooper's mace for the sword arm, the vanguard never covers up, and the sentinel waits behind its plate." },
    Exhibit { slug: "rout", title: "A rout", scenario: "party-leader-death", cell: 0, shows: &["routed"], winner: None,
        note: "A party whose captain falls in front of it. Nerve is a number here like any other, and this is what it looks like when it runs out." },
    Exhibit { slug: "rescue", title: "A rescue", scenario: "demo-rescue", cell: 0, shows: &["stabilized", "speech-act"], winner: None,
        note: "A front rank that is too thin, and someone behind it whose work is the fallen. Someone goes down and is reached before they bleed out." },
    Exhibit { slug: "caster-interrupt", title: "A cast broken", scenario: "duel-caster-vs-veteran", cell: 1, shows: &["action-interrupted"], winner: None,
        note: "A veteran who has watched this spell thrown before knows the gesture that starts it. Compare the first cast with what a novice would have made of it." },
    Exhibit { slug: "wrong-briefing", title: "The wrong briefing", scenario: "party-wrong-briefing", cell: 1, shows: &["fact-learned"], winner: None,
        note: "Two casters told the creature is weak to the wrong thing. Watch how much they spend on its shell before one of them learns better, and what the second kill costs next to the first." },
    Exhibit { slug: "boss-raid", title: "The lord of the first floor", scenario: "boss-floor1", cell: 0, shows: &["script-event"], winner: Some("raid"),
        note: "Two adventurers told truly what Illfang does. His guard is called, his weapon changes, and what they were told about each turn of the fight is what gets them through it." },
    Exhibit { slug: "prosthetic-veteran", title: "The veteran", scenario: "demo-prosthetic-veteran", cell: 0, shows: &["entered-hurt"], winner: Some("party"),
        note: "Someone with an iron hand and a peg leg, back in the ruin. An iron hand closes on a hilt, though never as a hand does, and a peg bears weight without a foot's spring." },
    Exhibit { slug: "surrender", title: "A surrender", scenario: "demo-surrender", cell: 0, shows: &["surrendered"], winner: None,
        note: "Two people who fight fair. One of them is losing and has heard the other takes prisoners, so the fight ends with nobody dead." },
    Exhibit { slug: "mercy", title: "Mercy", scenario: "demo-surrender", cell: 0, shows: &["mercy-shown"], winner: None,
        note: "The same two. This time nobody yields in time, someone is on the ground, and the one standing over them decides what kind of person they are." },
];

/// One exhibit as found: the seed that shows it and the fight itself.
pub struct Hung {
    pub exhibit: &'static Exhibit,
    pub seed: u64,
    pub told: Told,
}

fn shown(lab: &Lab, exhibit: &Exhibit, cell: &Cell, seed: u64) -> bool {
    let scenario = lab.scenario(exhibit.scenario).expect("the exhibit's scenario exists");
    let (instance, outcome) = lab.fight(scenario, seed, cell, Recorder::Log);
    if outcome.stalled { return false; }
    let won = exhibit.winner.is_none_or(|name| instance.sides.iter().any(|(side, id)| side == name && outcome.results.contains(&(*id, SideResult::Won))));
    won && exhibit.shows.iter().all(|key| outcome.log.events.iter().any(|event| event.kind.key() == *key))
}

/// Finds every exhibit's fight, or says which one no seed shows any more.
pub fn hang(lab: &Lab) -> Result<Vec<Hung>, String> {
    EXHIBITS.iter().map(|exhibit| {
        let scenario = lab.scenario(exhibit.scenario).map_err(|error| error.to_string())?;
        let cell = scenario.cells().into_iter().nth(exhibit.cell).ok_or_else(|| format!("{}: {} has no cell {}", exhibit.slug, exhibit.scenario, exhibit.cell))?;
        let seed = (1..=SEARCH).find(|&seed| shown(lab, exhibit, &cell, seed))
            .ok_or_else(|| format!("{}: no seed of {} up to {SEARCH} shows {}{}", exhibit.slug, exhibit.scenario, exhibit.shows.join(" and "), exhibit.winner.map_or_else(String::new, |side| format!(" with {side} winning"))))?;
        let told = Told::new(lab, scenario, seed, exhibit.cell).map_err(|error| error.to_string())?;
        Ok(Hung { exhibit, seed, told })
    }).collect()
}

/// The gallery as files: `index.html` first, then a page per exhibit named by its slug.
pub fn pages(lab: &Lab, hung: &[Hung]) -> Vec<(String, String)> {
    let mut index = String::from("<p class=\"lede\">Each of these is one real fight, resolved by the battle engine from a scenario and a seed and told from its log. Nothing on any page was written for that fight. Open one and switch between the summary and the blow by blow; a blow that wounded opens onto the calculation behind it.</p>");
    let mut files = Vec::new();
    for piece in hung {
        let reading = Reading::new(piece.told.source(lab));
        let (headline, summary) = (narrate(&reading, Tier::Headline, Viewpoint::Omniscient), narrate(&reading, Tier::Summary, Viewpoint::Omniscient));
        let file = format!("{}.html", piece.exhibit.slug);
        index.push_str(&format!(
            "<section class=\"fight\"><h2><a href=\"{file}\">{}</a></h2><p class=\"note\">{}</p><h3 class=\"headline\">{}</h3><p>{}</p><p class=\"provenance\">{} · seed {} · <a href=\"{file}\">read the fight</a></p></section>",
            sheet::escape(piece.exhibit.title), sheet::escape(piece.exhibit.note), sheet::escape(&headline.text()), sheet::escape(&summary.text()), sheet::escape(piece.exhibit.scenario), piece.seed));
        let lead = format!("<p class=\"note\">{}</p><p class=\"provenance\"><a href=\"index.html\">The gallery</a> · {} · seed {}</p>", sheet::escape(piece.exhibit.note), sheet::escape(piece.exhibit.scenario), piece.seed);
        files.push((file, tell::page(piece.exhibit.title, &[(piece.exhibit.title.to_owned(), format!("{lead}{}", sheet::sheet(&reading, Viewpoint::Omniscient, &a2_battle_text::Plain)))])));
    }
    files.insert(0, ("index.html".to_owned(), tell::page("Battle gallery", &[("Battle gallery".to_owned(), index)])));
    files
}

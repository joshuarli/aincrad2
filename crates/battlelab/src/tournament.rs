//! Round-robin tournaments: every weapon against every weapon, every doctrine against
//! every doctrine, the same duel fought from both sides over many seeds. What comes out
//! is who beats whom and at what cost, and whether anything beats nearly everything.

use std::fmt::Write as _;

use a2_battle::pack::EquipKind;
use a2_battle::{ActorId, Arena, CombatantSetup, DoctrineId, EquipmentId, Equipped, HeldNode, Limits, LifeState, Objective, Order, Placement, Recorder, Setup, SideId, SideResult, SideSetup, SpecNodeId, SpeciesId, TagId};
use a2_base::native_parallel;

use crate::bounds;
use crate::lab::Lab;

/// One side of a duel: a person with a weapon, perhaps a mail shirt, a way of fighting
/// and perhaps a knack.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Entrant {
    pub name: String,
    pub weapon: EquipmentId,
    pub armor: Option<EquipmentId>,
    pub doctrine: DoctrineId,
    pub knack: Option<HeldNode>,
}

/// What a pairing came to over its fights, from the row entrant's side.
#[derive(Clone, Copy, Default, Debug, serde::Serialize)]
pub struct Pairing {
    pub fights: u32,
    pub wins: u32,
    pub losses: u32,
    /// Fights that ran to the limit or ended with nobody the winner.
    pub unresolved: u32,
    pub ticks: u64,
    /// Times the row entrant died, was maimed for good, or broke off.
    pub deaths: u32,
    pub maimed: u32,
    pub fled: u32,
    /// Vitality the row entrant had left when it won, permille, summed over its wins.
    pub left: u64,
}

impl Pairing {
    pub fn win_rate(&self) -> u32 { (self.wins * 1000).checked_div(self.fights).unwrap_or(0) }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Table {
    pub title: String,
    pub names: Vec<String>,
    /// `cells[row][column]`: how the row entrant did against the column entrant.
    pub cells: Vec<Vec<Pairing>>,
    pub seeds: u32,
}

impl Table {
    /// Entrants that win at least `DOMINANT_WIN` against at least `DOMINANT_SPREAD` of the others.
    pub fn dominant(&self) -> Vec<(String, usize, usize)> {
        self.names.iter().enumerate().filter_map(|(row, name)| {
            let others = self.names.len() - 1;
            let beaten = (0..self.names.len()).filter(|&column| column != row && i64::from(self.cells[row][column].win_rate()) >= bounds::DOMINANT_WIN).count();
            (others > 0 && beaten * 1000 >= others * bounds::DOMINANT_SPREAD).then(|| (name.clone(), beaten, others))
        }).collect()
    }

    /// Where the table lies outside the style bounds: an entrant whose share of all its
    /// fights is under `share`, or a pairing one side wins more than `pairing` of, permille.
    pub fn lopsided(&self, share: i64, pairing: i64) -> Vec<String> {
        let mut out = Vec::new();
        for (row, name) in self.names.iter().enumerate() {
            let rate = i64::from(self.total(row).win_rate());
            if rate < share { out.push(format!("{name} wins {}.{}% of its fights", rate / 10, rate % 10)); }
            for (column, other) in self.names.iter().enumerate() {
                let rate = i64::from(self.cells[row][column].win_rate());
                if column != row && rate > pairing { out.push(format!("{name} wins {}.{}% against {other}", rate / 10, rate % 10)); }
            }
        }
        out
    }

    /// Everything an entrant's fights against all the others came to, summed.
    pub fn total(&self, row: usize) -> Pairing {
        (0..self.names.len()).filter(|&column| column != row).fold(Pairing::default(), |sum, column| {
            let cell = &self.cells[row][column];
            Pairing { fights: sum.fights + cell.fights, wins: sum.wins + cell.wins, losses: sum.losses + cell.losses, unresolved: sum.unresolved + cell.unresolved, ticks: sum.ticks + cell.ticks,
                deaths: sum.deaths + cell.deaths, maimed: sum.maimed + cell.maimed, fled: sum.fled + cell.fled, left: sum.left + cell.left }
        })
    }

    /// Mean win rate of each entrant against all the others, permille, best first.
    pub fn standing(&self) -> Vec<(String, u32)> {
        let mut rows: Vec<(String, u32)> = self.names.iter().enumerate().map(|(row, name)| {
            let (wins, fights) = (0..self.names.len()).filter(|&column| column != row).fold((0u32, 0u32), |(wins, fights), column| (wins + self.cells[row][column].wins, fights + self.cells[row][column].fights));
            (name.clone(), (wins * 1000).checked_div(fights).unwrap_or(0))
        }).collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        rows
    }
}

fn by_name<T>(list: &[T], name: impl Fn(&T) -> &str, wanted: &str) -> Option<u16> { list.iter().position(|item| name(item) == wanted).map(|index| index as u16) }

fn fighter(lab: &Lab, human: SpeciesId, entrant: &Entrant, id: u16) -> CombatantSetup {
    let pack = &lab.pack;
    let wear = |equipment: EquipmentId| Equipped {visor_open:false,part:None, slot: pack.equipment[equipment.index()].slot, equipment, integrity: pack.equipment[equipment.index()].integrity, quality: 1000, provenance: 0 };
    let mut build = a2_battle::Build::default();
    // Practised enough with what they hold to have every technique of it: the question
    // is what the weapon can do, not what a novice can.
    if let EquipKind::Weapon(weapon) = &pack.equipment[entrant.weapon.index()].kind { build.proficiency.push((weapon.family, 1000)); }
    build.nodes.extend(entrant.knack);
    CombatantSetup {initial_life:None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
        id: ActorId(id), side: SideId(id as u8), species: human, body: pack.species[human.index()].body, attributes: Vec::new(), build,
        equipment: std::iter::once(entrant.weapon).chain(entrant.armor).map(wear).collect(), consumables: Vec::new(), qualities: Vec::new(), injuries: Vec::new(), start_shares: Vec::new(), start_gauges: Vec::new(), start_statuses: Vec::new(),
        order_scope:a2_battle::OrderScope::Side, orders: Vec::new(), company: None, bonds: Vec::new(), nerve: None, knowledge: Vec::new(), doctrine: entrant.doctrine, placement: Default::default(), leader: false, retreat_below: 0, potion_below: 0,
    }
}

/// What a duel is fought under besides who fights it.
#[derive(Clone, Copy, Default)]
struct Terms {
    /// The two start a band from each other on a field two bands long, not within reach.
    apart: bool,
    /// Both sides are under an order to go for a part carrying this tag.
    aim: Option<TagId>,
}

/// One duel between two entrants; the first is side 0.
fn duel(lab: &Lab, human: SpeciesId, first: &Entrant, second: &Entrant, seed: u64, terms: Terms) -> Setup {
    let mut combatants = vec![fighter(lab, human, first, 0), fighter(lab, human, second, 1)];
    if terms.apart { combatants[1].placement = Placement { band: 1, ..Placement::default() }; }
    let side = |id: u8| SideSetup { id: SideId(id), objective: Objective::Kill, orders: terms.aim.map(Order::FocusPart).into_iter().collect() };
    Setup { opening: None, seed, limits: Limits { max_events: 40_000, max_ticks: 6000 }, arena: Arena { zones: Vec::new(), bands: if terms.apart { 2 } else { 1 } }, sides: vec![side(0), side(1)], combatants, script: Vec::new() }
}

/// Fights every pairing from both sides over `seeds` seeds.
pub fn round_robin(lab: &Lab, title: &str, entrants: &[Entrant], seeds: u32) -> Result<Table, String> { fought(lab, title, entrants, seeds, Terms::default()) }

fn fought(lab: &Lab, title: &str, entrants: &[Entrant], seeds: u32, terms: Terms) -> Result<Table, String> {
    let human = SpeciesId(by_name(&lab.pack.species, |species| &species.name, "human").ok_or("the pack has no human species")?);
    let pairs: Vec<(usize, usize)> = (0..entrants.len()).flat_map(|row| (row + 1..entrants.len()).map(move |column| (row, column))).collect();
    let fought: Vec<((usize, usize), Pairing, Pairing)> = native_parallel::map(&pairs, |&(row, column)| {
        let (mut ours, mut theirs) = (Pairing::default(), Pairing::default());
        for seed in 0..u64::from(seeds) {
            // Each seed is fought twice with the sides exchanged, so that who stands where is nobody's edge.
            for swapped in [false, true] {
                let (first, second) = if swapped { (&entrants[column], &entrants[row]) } else { (&entrants[row], &entrants[column]) };
                let outcome = a2_battle::resolve(&lab.pack, &duel(lab, human, first, second, seed * 2 + u64::from(swapped) + 1, terms), &mut a2_battle::Doctrine::new(&lab.pack), Recorder::Off);
                let won = |side: u8| outcome.results.iter().any(|(id, result)| id.0 == side && *result == SideResult::Won);
                for (pairing, side) in [(&mut ours, u8::from(swapped)), (&mut theirs, u8::from(!swapped))] {
                    let carry = &outcome.carryover[usize::from(side)];
                    pairing.fights += 1;
                    pairing.ticks += u64::from(outcome.duration);
                    pairing.wins += u32::from(won(side));
                    pairing.losses += u32::from(won(1 - side));
                    pairing.unresolved += u32::from(!won(0) && !won(1));
                    pairing.deaths += u32::from(!carry.alive);
                    pairing.maimed += u32::from(carry.alive && carry.injuries.iter().any(|injury| injury.permanent));
                    pairing.fled += u32::from(carry.status == LifeState::Fled);
                    if won(side) { pairing.left += (i64::from(carry.vitality.max(0)) * 1000 / i64::from(carry.vitality_max.max(1))) as u64; }
                }
            }
        }
        ((row, column), ours, theirs)
    });
    let mut cells = vec![vec![Pairing::default(); entrants.len()]; entrants.len()];
    for ((row, column), ours, theirs) in fought { cells[row][column] = ours; cells[column][row] = theirs; }
    Ok(Table { title: title.to_owned(), names: entrants.iter().map(|entrant| entrant.name.clone()).collect(), cells, seeds })
}

/// Every plain weapon a person can hold in the main hand, fought by one competent doctrine.
pub fn weapons(lab: &Lab, armor: Option<&str>, doctrine: &str) -> Result<Vec<Entrant>, String> {
    let pack = &lab.pack;
    let doctrine = DoctrineId(by_name(&pack.doctrines, |doctrine| &doctrine.name, doctrine).ok_or_else(|| format!("the pack has no doctrine {doctrine}"))?);
    let armor = armor.map(|name| by_name(&pack.equipment, |equipment| &equipment.name, name).map(EquipmentId).ok_or_else(|| format!("the pack has no armor {name}"))).transpose()?;
    let main_hand = by_name(&pack.slots, |slot| slot.as_str(), "main-hand").ok_or("the pack has no main-hand slot")?;
    Ok(pack.equipment.iter().enumerate().filter(|(_, equipment)| {
        // The kind itself, not a named piece of it: nothing the world sells and nothing a creature grows.
        matches!(equipment.kind, EquipKind::Weapon(_)) && !equipment.natural && equipment.mirrors.is_none() && u16::from(equipment.slot.0) == main_hand
    }).filter(|(_, equipment)| match &equipment.kind {
        // A weapon people practise: its type has at least one technique that asks for skill.
        EquipKind::Weapon(weapon) => pack.families[weapon.family.index()].abilities.iter().any(|ability| pack.abilities[ability.index()].proficiency > 0),
        EquipKind::Armor(_) => false,
    }).map(|(index, equipment)| Entrant { name: equipment.name.clone(), weapon: EquipmentId(index as u16), armor, doctrine, knack: None }).collect())
}

/// One weapon in the hands of every way of fighting a person might have.
pub fn doctrines(lab: &Lab, weapon: &str, names: &[&str]) -> Result<Vec<Entrant>, String> {
    let pack = &lab.pack;
    let weapon = EquipmentId(by_name(&pack.equipment, |equipment| &equipment.name, weapon).ok_or_else(|| format!("the pack has no weapon {weapon}"))?);
    names.iter().map(|name| Ok(Entrant { name: (*name).to_owned(), weapon, armor: None, doctrine: DoctrineId(by_name(&pack.doctrines, |doctrine| &doctrine.name, name).ok_or_else(|| format!("the pack has no doctrine {name}"))?), knack: None })).collect()
}

/// Where a knack is measured: a weapon whose family has the technique it names, a way of
/// fighting that uses the technique, and an opponent with the same weapon who gives it
/// occasion to. The holder's wins are read against the same fighter's without the knack.
pub struct KnackTrial {
    pub knack: &'static str,
    pub weapon: &'static str,
    pub doctrine: &'static str,
    pub against: &'static str,
    /// The two start out of each other's reach.
    pub apart: bool,
    /// Both are under an order to go for a part carrying this tag: no style places its
    /// blows without one.
    pub aim: Option<&'static str>,
}

/// One trial a knack. `guard-when-low` stands in for a style that guards: none of the
/// seven holds a plain guard while it has a weapon in hand that can turn a blow.
pub const KNACK_TRIALS: [KnackTrial; 8] = [
    KnackTrial { knack: "knack-riposte", weapon: "longsword", doctrine: "duelist", against: "duelist", apart: false, aim: None },
    KnackTrial { knack: "knack-parry", weapon: "longsword", doctrine: "cautious", against: "skilled", apart: false, aim: None },
    KnackTrial { knack: "knack-feint", weapon: "longsword", doctrine: "duelist", against: "opportunist", apart: false, aim: None },
    KnackTrial { knack: "knack-charge", weapon: "longsword", doctrine: "bold", against: "bold", apart: true, aim: None },
    KnackTrial { knack: "knack-aimed-blow", weapon: "longsword", doctrine: "skilled", against: "skilled", apart: false, aim: Some("limb") },
    KnackTrial { knack: "knack-guard", weapon: "longsword", doctrine: "guard-when-low", against: "guard-when-low", apart: false, aim: None },
    KnackTrial { knack: "knack-dodge", weapon: "longsword", doctrine: "opportunist", against: "skilled", apart: false, aim: None },
    KnackTrial { knack: "knack-first-strike", weapon: "longsword", doctrine: "skilled", against: "skilled", apart: false, aim: None },
];
/// The levels a knack is measured at; 0 is the same fighter without it.
pub const KNACK_LEVELS: [u8; 4] = [0, 1, 3, 5];

/// How the trial's fighter does against its opponent holding `knack` at `level` (not at
/// all at level 0): same weapon in both hands, every seed fought from both sides.
pub fn knack_duels(lab: &Lab, trial: &KnackTrial, level: u8, seeds: u32) -> Result<Pairing, String> {
    let node = SpecNodeId(by_name(&lab.pack.spec_nodes, |node| &node.name, trial.knack).ok_or_else(|| format!("the pack has no spec node {}", trial.knack))?);
    let mut entrants = doctrines(lab, trial.weapon, &[trial.doctrine, trial.against])?;
    if level > 0 { entrants[0].knack = Some(HeldNode { node, level }); }
    let aim = trial.aim.map(|tag| lab.pack.tag(tag).ok_or_else(|| format!("the pack has no tag {tag}"))).transpose()?;
    Ok(fought(lab, trial.knack, &entrants, seeds, Terms { apart: trial.apart, aim })?.cells[0][1])
}

/// Every knack at every measured level, as text: the holder's share of the duels.
pub fn knack_report(lab: &Lab, seeds: u32) -> Result<String, String> {
    let mut out = format!("Knacks (wins against the same opponent without the knack and holding it at a level, {} fights each)\n", seeds * 2);
    for trial in &KNACK_TRIALS {
        let _ = write!(out, "  {:<19} {}, {} against {}{}{}:", trial.knack, trial.weapon, trial.doctrine, trial.against, if trial.apart { ", starting apart" } else { "" }, trial.aim.map_or(String::new(), |tag| format!(", ordered to go for a {tag}")));
        for level in KNACK_LEVELS {
            let rate = knack_duels(lab, trial, level, seeds)?.win_rate();
            let _ = write!(out, " {} {}.{}%", if level == 0 { "without".to_owned() } else { format!("level {level}") }, rate / 10, rate % 10);
        }
        out.push('\n');
    }
    Ok(out)
}

/// The ways of fighting a person may be given.
pub const STYLES: [&str; 7] = ["cautious", "duelist", "opportunist", "honorable", "skilled", "bold", "adventurer"];
const STYLE_TITLE: &str = "Styles, ";

/// What the tables hold that they must not: anything that beats nearly everything, and,
/// for a weapon people are handed, a way of fighting that cannot be fought with it.
pub fn failures(tables: &[Table]) -> Vec<String> {
    let mut out = Vec::new();
    for table in tables {
        for (name, beaten, others) in table.dominant() { out.push(format!("{}: {name} wins {}% or more against {beaten} of {others}", table.title, bounds::DOMINANT_WIN / 10)); }
        if table.title.strip_prefix(STYLE_TITLE).is_some_and(|weapon| bounds::HANDED_WEAPONS.contains(&weapon)) {
            for found in table.lopsided(bounds::STYLE_SHARE, bounds::STYLE_PAIRING) { out.push(format!("{}: {found}", table.title)); }
        }
    }
    out
}

/// The tournaments run as a matter of course: plain weapons bare and in mail under one
/// competent doctrine, one sword under every way of fighting written for a person, and
/// for every plain weapon the styles against each other with that weapon in both hands.
/// `only` keeps the tables whose title contains it.
pub fn standard(lab: &Lab, seeds: u32, only: Option<&str>) -> Result<Vec<Table>, String> {
    let held = weapons(lab, None, "skilled")?;
    let mut fields = vec![
        ("Weapons, unarmored".to_owned(), held.clone()),
        ("Weapons, in a mail shirt".to_owned(), weapons(lab, Some("mail-shirt"), "skilled")?),
        ("Doctrines, longsword".to_owned(), doctrines(lab, "longsword", &["swing", "bold", "cautious", "opportunist", "skilled", "honorable", "duelist", "adventurer"])?),
    ];
    for weapon in &held { fields.push((format!("{STYLE_TITLE}{}", weapon.name), doctrines(lab, &weapon.name, &STYLES)?)); }
    fields.iter().filter(|(title, _)| only.is_none_or(|wanted| title.contains(wanted))).map(|(title, entrants)| round_robin(lab, title, entrants, seeds)).collect()
}

/// The table as text: standings, then anything that beats nearly everything.
pub fn report(table: &Table) -> String {
    let mut out = format!("{} ({} entrants, {} fights a pairing)\n", table.title, table.names.len(), table.seeds * 2);
    // What a win rate alone hides: who pays for theirs in deaths, and who gives up wins to walk away.
    let share = |count: u32, of: u32| (u64::from(count) * 1000).checked_div(u64::from(of)).unwrap_or(0);
    for (name, rate) in table.standing() {
        let total = table.total(table.names.iter().position(|known| *known == name).expect("a standing names an entrant"));
        let (died, fled) = (share(total.deaths, total.fights), share(total.fled, total.fights));
        let _ = writeln!(out, "  {name:<18} wins {:>3}.{}% of its fights, dies in {:>2}.{}%, breaks off in {:>2}.{}%, {} ticks a fight", rate / 10, rate % 10, died / 10, died % 10, fled / 10, fled % 10, total.ticks.checked_div(u64::from(total.fights)).unwrap_or(0));
    }
    let dominant = table.dominant();
    if dominant.is_empty() { let _ = writeln!(out, "  nothing wins {}% against {}% of the field", bounds::DOMINANT_WIN / 10, bounds::DOMINANT_SPREAD / 10); }
    for (name, beaten, others) in dominant { let _ = writeln!(out, "  DOMINANT {name}: wins {}% or more against {beaten} of {others}", bounds::DOMINANT_WIN / 10); }
    out
}

fn escape(text: &str) -> String { text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// The tables as one standalone page: a win-rate matrix each, coloured by who had the better of it.
pub fn dashboard(tables: &[Table], budget: &[String]) -> String {
    let mut out = String::from("<!doctype html><meta charset=\"utf-8\"><title>Battle dashboard</title><style>body{font:14px/1.4 system-ui,sans-serif;margin:2rem;color:#1c1b19;background:#faf8f3}h1{font-size:1.4rem}h2{font-size:1.1rem;margin-top:2.2rem}table{border-collapse:collapse;margin:.6rem 0}th,td{padding:.25rem .45rem;text-align:right;font-variant-numeric:tabular-nums}th{font-weight:600;white-space:nowrap}th.side{text-align:left}td{min-width:2.6rem}td.self{background:#e9e5da;color:#9a958a}p.note{max-width:60rem;color:#4d4a43}.flag{color:#a3261b;font-weight:600}pre{background:#f0ede4;padding:.8rem;overflow:auto}</style><h1>Battle dashboard</h1><p class=\"note\">Each cell is how often the row beats the column, in percent, over duels fought from both sides. Green rows have the better of that pairing, red the worse. Hover a cell for how long the fights ran and what they cost the row.</p>");
    for table in tables {
        let _ = write!(out, "<h2>{}</h2><p class=\"note\">{} fights a pairing.", escape(&table.title), table.seeds * 2);
        let dominant = table.dominant();
        if dominant.is_empty() { let _ = write!(out, " Nothing wins {}% against {}% of the field.", bounds::DOMINANT_WIN / 10, bounds::DOMINANT_SPREAD / 10); }
        for (name, beaten, others) in &dominant { let _ = write!(out, " <span class=\"flag\">{} wins {}% or more against {beaten} of {others}.</span>", escape(name), bounds::DOMINANT_WIN / 10); }
        out.push_str("</p><table><tr><th></th>");
        for name in &table.names { let _ = write!(out, "<th>{}</th>", escape(name)); }
        out.push_str("<th>all</th></tr>");
        let standing = table.standing();
        for (row, name) in table.names.iter().enumerate() {
            let _ = write!(out, "<tr><th class=\"side\">{}</th>", escape(name));
            for (column, cell) in table.cells[row].iter().enumerate() {
                if row == column { out.push_str("<td class=\"self\">·</td>"); continue; }
                let rate = cell.win_rate();
                // From red at no wins through paper at even to green at every win.
                let (hue, strength) = if rate >= 500 { (140, rate - 500) } else { (8, 500 - rate) };
                let fights = cell.fights.max(1);
                let _ = write!(out, "<td style=\"background:hsl({hue} 55% {}%)\" title=\"{} ticks a fight; row dies {}%, maimed {}%, breaks off {}%, unresolved {}%; {}% of its vitality left when it wins\">{}</td>",
                    96 - strength * 34 / 500, cell.ticks / u64::from(fights), cell.deaths * 100 / fights, cell.maimed * 100 / fights, cell.fled * 100 / fights, cell.unresolved * 100 / fights, (cell.left / u64::from(cell.wins.max(1))) / 10, rate / 10);
            }
            let overall = standing.iter().find(|(known, _)| known == name).map_or(0, |(_, rate)| *rate);
            let _ = write!(out, "<th>{}</th></tr>", overall / 10);
        }
        out.push_str("</table>");
    }
    if !budget.is_empty() {
        out.push_str("<h2>What each technique is worth</h2><p class=\"note\">Expected damage a tick at nominal power, and what else each technique does.</p><pre>");
        for line in budget { out.push_str(&escape(line)); out.push('\n'); }
        out.push_str("</pre>");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::lab;

    #[test]
    fn the_field_is_the_weapons_people_practise_and_nothing_else() {
        let lab = lab();
        let names: Vec<String> = weapons(&lab, None, "skilled").unwrap().into_iter().map(|entrant| entrant.name).collect();
        for held in ["longsword", "spear", "warhammer", "rapier", "greataxe", "katana"] { assert!(names.iter().any(|name| name == held), "{held} is in the field: {names:?}"); }
        // Nothing a creature grows or carries, nothing the world sells by name, nothing worn at the belt.
        for other in ["fists", "dire-wolf-fangs", "sentinel-poleaxe", "kobold-cleaver", "anneal-blade", "dagger", "lord-talwar"] { assert!(!names.iter().any(|name| name == other), "{other} is not in the field"); }
    }

    #[test]
    fn a_weapon_against_itself_is_an_even_fight_and_every_fight_is_counted_once_a_side() {
        let lab = lab();
        let sword = weapons(&lab, None, "skilled").unwrap().into_iter().find(|entrant| entrant.name == "longsword").unwrap();
        let table = round_robin(&lab, "mirror", &[sword.clone(), Entrant { name: "longsword again".into(), ..sword }], 100).unwrap();
        let (ours, theirs) = (table.cells[0][1], table.cells[1][0]);
        assert_eq!((ours.fights, theirs.fights), (200, 200));
        assert_eq!((ours.wins, ours.losses, ours.unresolved), (theirs.losses, theirs.wins, theirs.unresolved), "one's win is the other's loss");
        assert_eq!(ours.wins + ours.losses + ours.unresolved, ours.fights);
        assert!((400..=600).contains(&ours.win_rate()), "the same weapon in the same hands wins {}‰ against itself", ours.win_rate());
        assert!(table.dominant().is_empty());
    }

    #[test]
    fn what_beats_nearly_everything_is_named_and_what_beats_only_some_is_not() {
        let cell = |wins: u32| Pairing { fights: 100, wins, losses: 100 - wins, ..Pairing::default() };
        let names: Vec<String> = ["tyrant", "bully", "a", "b", "c", "d"].iter().map(|name| (*name).to_owned()).collect();
        // The tyrant wins 80 of 100 against everyone; the bully against three of the five others.
        let rate = |row: usize, column: usize| match (row, column) { (0, _) => 80, (_, 0) => 20, (1, 2..=4) => 80, (2..=4, 1) => 20, _ => 50 };
        let cells = (0..6).map(|row| (0..6).map(|column| if row == column { Pairing::default() } else { cell(rate(row, column)) }).collect()).collect();
        let table = Table { title: "made up".into(), names, cells, seeds: 50 };
        assert_eq!(table.dominant(), vec![("tyrant".to_owned(), 5, 5)]);
        assert_eq!(table.standing()[0], ("tyrant".to_owned(), 800));
        assert_eq!((table.total(0).fights, table.total(0).wins, table.total(1).wins), (500, 400, 3 * 80 + 20 + 50));
        assert!(report(&table).contains("tyrant             wins  80.0% of its fights, dies in  0.0%, breaks off in  0.0%, 0 ticks a fight"), "{}", report(&table));
        let page = dashboard(&[table], &["slash: 1.0 a tick".to_owned()]);
        assert!(page.contains("tyrant wins 70% or more against 5 of 5") && page.contains("<td class=\"self\">") && page.contains("slash: 1.0 a tick"));
    }

    #[test]
    fn a_style_table_is_held_to_its_bounds_only_for_a_weapon_people_are_handed() {
        let cell = |wins: u32| Pairing { fights: 100, wins, losses: 100 - wins, ..Pairing::default() };
        // Three ways of fighting: the first beats the second 85 to 15, and the third wins 35 and 20 of 100 against them.
        let rate = |row: usize, column: usize| match (row, column) { (0, 1) => 85, (1, 0) => 15, (2, 0) => 35, (0, 2) => 65, (2, 1) => 20, (1, 2) => 80, _ => 50 };
        let table = |title: &str| Table { title: title.to_owned(), names: ["a", "b", "c"].iter().map(|name| (*name).to_owned()).collect(), cells: (0..3).map(|row| (0..3).map(|column| if row == column { Pairing::default() } else { cell(rate(row, column)) }).collect()).collect(), seeds: 50 };
        assert_eq!(table("any").lopsided(300, 800), vec!["a wins 85.0% against b".to_owned(), "c wins 27.5% of its fights".to_owned()]);
        assert_eq!(failures(&[table("Styles, spear")]), vec!["Styles, spear: a wins 85.0% against b".to_owned(), "Styles, spear: c wins 27.5% of its fights".to_owned()]);
        assert!(failures(&[table("Styles, warhammer"), table("Weapons, unarmored")]).is_empty(), "a weapon nobody is handed, and a table that is not of styles");
    }

    #[test]
    fn every_weapon_people_are_handed_gives_every_style_its_own_answers() {
        let lab = lab();
        let (parry, turner) = (lab.pack.tag("parry").unwrap(), lab.pack.tag("able-to-parry").unwrap());
        let field = weapons(&lab, None, "skilled").unwrap();
        for held in bounds::HANDED_WEAPONS { assert!(field.iter().any(|entrant| entrant.name == held), "{held} is a plain weapon of the main hand"); }
        for (index, equipment) in lab.pack.equipment.iter().enumerate() {
            let EquipKind::Weapon(weapon) = &equipment.kind else { continue; };
            let tagged = |tag: &str| lab.pack.families[weapon.family.index()].abilities.iter().any(|ability| lab.pack.abilities[ability.index()].tags.contains(&lab.pack.tag(tag).unwrap()));
            // What the styles ask of the weapon in hand: a return blow, a way to turn a blow, a false start.
            if field.iter().any(|entrant| entrant.weapon.index() == index) { for tag in ["basic", "skill", "aimed", "riposte", "parry", "feint"] { assert!(tagged(tag), "{} has no technique tagged {tag}", equipment.name); } }
            // A style waits on a blow only with something in hand to turn it, and knows it by this tag.
            let in_hand = lab.pack.slots[usize::from(equipment.slot.0)] == "main-hand";
            if in_hand && !equipment.natural && lab.pack.families[weapon.family.index()].abilities.iter().any(|ability| lab.pack.abilities[ability.index()].tags.contains(&parry)) {
                assert!(equipment.tags.contains(&turner), "{} can turn a blow and is not tagged able-to-parry", equipment.name);
            }
        }
    }

    #[test]
    fn every_knack_helps_its_technique_and_more_at_a_higher_level() {
        let lab = lab();
        for trial in &KNACK_TRIALS {
            let [without, low, high] = [0, 1, 5].map(|level| knack_duels(&lab, trial, level, bounds::KNACK_SEEDS).unwrap().win_rate());
            assert!(without < low && low < high, "{}: {without}‰ without, {low}‰ at level 1, {high}‰ at level 5", trial.knack);
        }
    }

    #[test]
    fn a_knack_for_a_technique_the_weapon_lacks_changes_nothing() {
        let lab = lab();
        let human = SpeciesId(by_name(&lab.pack.species, |species| &species.name, "human").unwrap());
        let charge = lab.pack.tag("charge").unwrap();
        let node = SpecNodeId(by_name(&lab.pack.spec_nodes, |node| &node.name, "knack-charge").unwrap());
        // A spear has nothing that closes the distance with a blow, and the bold would use it if it had.
        let plain = doctrines(&lab, "spear", &["bold", "bold"]).unwrap();
        let EquipKind::Weapon(spear) = &lab.pack.equipment[plain[0].weapon.index()].kind else { panic!("a spear is a weapon") };
        assert!(!lab.pack.families[spear.family.index()].abilities.iter().any(|ability| lab.pack.abilities[ability.index()].tags.contains(&charge)));
        let holder = Entrant { knack: Some(HeldNode { node, level: 5 }), ..plain[0].clone() };
        for seed in 1..=40 {
            let terms = Terms { apart: true, aim: None };
            let fight = |first: &Entrant| a2_battle::resolve(&lab.pack, &duel(&lab, human, first, &plain[1], seed, terms), &mut a2_battle::Doctrine::new(&lab.pack), Recorder::Off).state_digest;
            assert_eq!(fight(&holder), fight(&plain[0]), "seed {seed}");
        }
    }
}

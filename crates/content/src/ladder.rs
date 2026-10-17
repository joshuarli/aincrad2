//! The ladder of floors 1 to 100: the levels of what lives on a floor and the money of its
//! shops, creatures and rooms. Floors 1 to 10 are the shipped tree's; floor 10 anchors every
//! later floor, and money grows from it by `GROWTH_PERMILLE` a floor. Integer arithmetic only.

pub const LAST_FLOOR: u8 = 100;
pub const LEVEL_CEILING: u8 = 105;
pub const GROWTH_PERMILLE: u32 = 1050;

/// The least and the most of a range, both included.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Span<T> {
    pub least: T,
    pub most: T,
}

impl<T: PartialOrd + Copy> Span<T> {
    pub fn contains(&self, value: T) -> bool { self.least <= value && value <= self.most }
}

/// Col a floor pays and asks, each range scaled from floor 10's by the bed price.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Prices {
    pub kill_pay: Span<u32>,
    pub weapon_price: Span<u32>,
    pub armor_price: Span<u32>,
    pub shelf_price: Span<u32>,
    pub trophy_sell: Span<u32>,
    pub let_rent: Span<u32>,
    pub lease_rent: Span<u32>,
}

/// What a floor holds. `new_levels` is the range of the creatures a floor adds, `field_boss_level`
/// and `lord_level` the levels its two bosses are fought at (a boss's `raid_min_level`), and
/// `bed_price` an inn bed's price in Col, the unit the prices follow. Floors 1 to 9 have no
/// `prices`: the shipped tree prices them by hand, not by this ladder.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rung {
    pub floor: u8,
    pub new_levels: Span<u8>,
    pub field_boss_level: u8,
    pub lord_level: u8,
    pub bed_price: u32,
    pub prices: Option<Prices>,
}

struct TreeFloor {
    new_levels: (u8, u8),
    field_boss_level: u8,
    lord_level: u8,
    bed_price: u32,
}

const fn tree(low: u8, high: u8, field_boss_level: u8, lord_level: u8, bed_price: u32) -> TreeFloor {
    TreeFloor { new_levels: (low, high), field_boss_level, lord_level, bed_price }
}

const TREE: [TreeFloor; 10] = [
    tree(1, 3, 2, 2, 10),
    tree(3, 4, 3, 3, 40),
    tree(4, 5, 4, 4, 64),
    tree(4, 5, 4, 5, 102),
    tree(5, 6, 5, 6, 164),
    tree(6, 7, 6, 7, 262),
    tree(7, 8, 7, 8, 419),
    tree(8, 9, 8, 9, 671),
    tree(9, 10, 9, 10, 1074),
    tree(10, 11, 10, 11, 1718),
];

const ANCHOR_FLOOR: u8 = 10;
const ANCHOR_BED: u64 = 1718;
const ANCHOR_KILL_PAY: (u64, u64) = (17_315, 19_110);
const ANCHOR_WEAPON: (u64, u64) = (10_308, 12_885);
const ANCHOR_ARMOR: (u64, u64) = (33_947, 50_660);
const ANCHOR_SHELF: (u64, u64) = (3_590, 8_590);
const ANCHOR_TROPHY: (u64, u64) = (5_498, 25_770);
const ANCHOR_LET: (u64, u64) = (10_307, 30_923);
const ANCHOR_LEASE: (u64, u64) = (61_847, 164_926);

const STEADY_LEVELS_UNTIL: u8 = 75;
const LEVEL_AT_STEADY_END: u8 = 88;
const PRECISION: u128 = 1_000_000_000;

fn low_level(floor: u8) -> u8 {
    let past = u32::from(floor);
    let level = if floor <= STEADY_LEVELS_UNTIL {
        u32::from(ANCHOR_FLOOR) + (past - u32::from(ANCHOR_FLOOR)) * 6 / 5
    } else {
        u32::from(LEVEL_AT_STEADY_END) + (past - u32::from(STEADY_LEVELS_UNTIL)) * 12 / 25
    };
    u8::try_from(level).expect("a level fits")
}

fn bed_price(floor: u8) -> u32 {
    if floor <= ANCHOR_FLOOR { return TREE[usize::from(floor) - 1].bed_price; }
    let mut scaled = u128::from(ANCHOR_BED) * PRECISION;
    for _ in ANCHOR_FLOOR..floor { scaled = scaled * u128::from(GROWTH_PERMILLE) / 1000; }
    u32::try_from(scaled / PRECISION).expect("a bed price fits")
}

fn scaled(bed: u32, anchor: (u64, u64)) -> Span<u32> {
    let at = |value: u64| u32::try_from(value * u64::from(bed) / ANCHOR_BED).expect("a price fits");
    Span { least: at(anchor.0), most: at(anchor.1) }
}

pub fn rung(floor: u8) -> Option<Rung> {
    if floor == 0 || floor > LAST_FLOOR { return None; }
    let bed = bed_price(floor);
    let (new_levels, field_boss_level, lord_level) = match TREE.get(usize::from(floor) - 1) {
        Some(tree) => (tree.new_levels, tree.field_boss_level, tree.lord_level),
        None => { let low = low_level(floor); ((low, low + 1), low, low + 1) }
    };
    Some(Rung {
        floor,
        new_levels: Span { least: new_levels.0, most: new_levels.1 },
        field_boss_level,
        lord_level,
        bed_price: bed,
        prices: (floor >= ANCHOR_FLOOR).then(|| Prices {
            kill_pay: scaled(bed, ANCHOR_KILL_PAY),
            weapon_price: scaled(bed, ANCHOR_WEAPON),
            armor_price: scaled(bed, ANCHOR_ARMOR),
            shelf_price: scaled(bed, ANCHOR_SHELF),
            trophy_sell: scaled(bed, ANCHOR_TROPHY),
            let_rent: scaled(bed, ANCHOR_LET),
            lease_rent: scaled(bed, ANCHOR_LEASE),
        }),
    })
}

pub fn rungs() -> impl Iterator<Item = Rung> { (1..=LAST_FLOOR).map(|floor| rung(floor).expect("every floor to the last has a rung")) }

pub fn table() -> String {
    let mut out = String::from("| Floor | New levels | Field boss | Lord | Bed | Kill pay | Weapons | Armor | Shelf | Trophy sells | Let room a week | Lease a week |\n|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n");
    let span = |span: Span<u32>| format!("{}..{}", span.least, span.most);
    for rung in rungs() {
        let prices = rung.prices.map_or_else(|| vec!["-".to_owned(); 7], |prices| [prices.kill_pay, prices.weapon_price, prices.armor_price, prices.shelf_price, prices.trophy_sell, prices.let_rent, prices.lease_rent].map(span).to_vec());
        out.push_str(&format!("| {} | {}..{} | {} | {} | {} | {} |\n", rung.floor, rung.new_levels.least, rung.new_levels.most, rung.field_boss_level, rung.lord_level, rung.bed_price, prices.join(" | ")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = include_str!("../../../docs/LADDER.md");

    fn bed_growth_permille(floor: u8) -> u64 { u64::from(bed_price(floor)) * 1000 / u64::from(bed_price(floor - 1)) }

    #[test]
    fn floor_ten_is_the_anchor() {
        let ten = rung(10).unwrap();
        assert_eq!((ten.new_levels, ten.field_boss_level, ten.lord_level, ten.bed_price), (Span { least: 10, most: 11 }, 10, 11, 1718));
        let ten = ten.prices.unwrap();
        assert_eq!(ten.kill_pay, Span { least: 17_315, most: 19_110 });
        assert_eq!(ten.weapon_price, Span { least: 10_308, most: 12_885 });
        assert_eq!(ten.armor_price, Span { least: 33_947, most: 50_660 });
        assert_eq!(ten.shelf_price, Span { least: 3_590, most: 8_590 });
    }

    #[test]
    fn only_floors_one_to_a_hundred_have_a_rung_and_only_the_tenth_on_have_prices() {
        assert!(rung(0).is_none() && rung(101).is_none() && rung(u8::MAX).is_none());
        assert_eq!(rungs().count(), usize::from(LAST_FLOOR));
        assert!(rungs().all(|rung| rung.prices.is_some() == (rung.floor >= 10)));
    }

    #[test]
    fn levels_climb_to_the_ceiling_without_passing_it() {
        let mut before = rung(1).unwrap();
        for rung in rungs().skip(1) {
            assert!(rung.new_levels.least >= before.new_levels.least && rung.new_levels.most >= before.new_levels.most, "floor {} falls", rung.floor);
            assert!(rung.new_levels.least - before.new_levels.least <= 2, "floor {} leaps", rung.floor);
            assert!(rung.new_levels.least <= rung.field_boss_level && rung.field_boss_level <= rung.lord_level && rung.lord_level <= rung.new_levels.most, "floor {}", rung.floor);
            before = rung;
        }
        assert_eq!(rung(75).unwrap().new_levels.least, LEVEL_AT_STEADY_END);
        assert_eq!(rung(100).unwrap().new_levels.least, 100);
        assert!(rungs().all(|rung| rung.new_levels.most <= LEVEL_CEILING));
    }

    #[test]
    fn money_grows_a_floor_by_the_authored_rate_after_floor_ten() {
        assert!((1..10).all(|floor| rung(floor + 1).unwrap().bed_price > rung(floor).unwrap().bed_price));
        for floor in 11..=LAST_FLOOR {
            let growth = bed_growth_permille(floor);
            assert!((1030..=1080).contains(&growth), "floor {floor} grows {growth} permille");
        }
    }

    #[test]
    fn the_hundredth_floor_pays_a_tenth_of_a_wallet_at_most() {
        let top = rung(LAST_FLOOR).unwrap().prices.unwrap();
        assert!(u64::from(top.kill_pay.most) * 10 < u64::from(u32::MAX), "{}", top.kill_pay.most);
        let dearest = [top.kill_pay, top.weapon_price, top.armor_price, top.shelf_price, top.trophy_sell, top.let_rent, top.lease_rent].into_iter().map(|span| span.most).max().unwrap();
        assert!(u64::from(dearest) * 3 < u64::from(u32::MAX), "{dearest}");
    }

    #[test]
    fn the_document_prints_the_ladder() {
        assert!(DOC.contains(&table()), "docs/LADDER.md is not the table of a2_content::ladder::table()");
    }
}

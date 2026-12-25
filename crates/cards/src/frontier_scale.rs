use std::ops::RangeInclusive;

use a2_content::ladder;

pub const RETIRED_FLOORS: RangeInclusive<u8> = 1..=10;
pub const LADDER_FLOORS: RangeInclusive<u8> = 11..=ladder::LAST_FLOOR;

const LADDER_LABYRINTH_LEVELS: usize = 3;
const SETTLEMENT_BEDS: u32 = 21;
const TWO_SETTLEMENT_FLOORS_END: u8 = 80;
const PALACE_FLOOR: u8 = ladder::LAST_FLOOR;
const FLOOR_TEN_ZONES: usize = 6;
const FLOOR_TEN_WEAPONS: usize = 9;
const FLOOR_TEN_CREATURES: usize = 13;
const SLOW_HEALS_AT_FLOOR_TEN: u32 = 880;
const SLOW_HEALS_PER_FLOOR: u32 = 70;
const FLOOR_TEN_LORD_COL: u64 = 115_200;
const FIELD_BOSS_COL_FIFTHS_OF_LORD: u64 = 2;
const BOSS_XP_STEP: u32 = 50;
const BOSS_COL_STEP: u64 = 10;
const LORD_SHARE_OF_CARD: (u64, u64) = (1, 2);
const FIELD_BOSS_SHARE_OF_CARD: (u64, u64) = (5, 16);
const LORD_RAID_SIZE: u16 = 3;
/// One party up to the first of the quarter floors, two from there on.
const LADDER_LORD_RAID_SIZES: (u16, u16) = (6, 12);
/// The lords who stand beyond their floor's measure, as the books have it of these three floors.
const QUARTER_FLOORS: [u8; 3] = [25, 50, 75];
const FIELD_BOSS_RAID_SIZE: u16 = 1;
const UNTUNED_VITALITY_BOUNDS: (u64, u64) = (2000, 12_000);
pub const HP_PER_LEVEL: u32 = 48;
pub const LARGEST_GROUP: u8 = 4;
const FIRST_FLOOR_OF_SMALL_GROUPS: u8 = 4;
const LARGEST_GROUP_BEFORE: u8 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BedsIn {
    Named(&'static [(&'static str, u32)]),
    EachSettlement,
}

impl BedsIn {
    pub fn least_each(beds: u32, settlements: usize) -> u32 {
        let shares = u32::try_from(2 * settlements.max(1) - 1).expect("settlements are few");
        beds / shares
    }
}

pub struct Bounds {
    pub top: u8,
    pub new_level: (u8, u8),
    pub field_boss_level: (u8, u8),
    pub lord_level: (u8, u8),
    pub col: (u32, u32),
    pub lord_party: (u8, u8),
    pub shop_power: u8,
    pub shop_price: (u32, u32),
    pub trophy_power: u8,
    pub trophy_sell: (u32, u32),
    pub weapon_durability: (u16, u16),
    pub armor_protection: (u8, u8),
    pub armor_durability: (u16, u16),
    pub armor_price: (u32, u32),
    pub trophy_protection: (u8, u8),
    pub shelf_price: (u32, u32),
    pub slow_heals: u32,
    pub making_common: (u32, u32),
    pub making_uncommon: (u32, u32),
    pub let_rent: (u32, u32),
    pub lease_rent: (u32, u32),
    pub first_stair: (u16, u16),
    pub deep_band: (u8, u8),
    pub new_from: u8,
    pub fresh_from: u8,
    pub fresh_creatures: usize,
    pub levels: usize,
    pub dwellings: usize,
    pub bed_distribution: Option<(u32, BedsIn)>,
}

fn retired_bounds(floor: u8) -> Option<Bounds> {
    Some(match floor {
        1 => Bounds { top: 10, new_level: (10, 12), field_boss_level: (9, 10), lord_level: (0, 0), col: (40, 120), lord_party: (12, 18), shop_power: 0, shop_price: (0, 0), trophy_power: 3, trophy_sell: (250, 400), weapon_durability: (110, 140),
            armor_protection: (0, 0), armor_durability: (0, 0), armor_price: (0, 0), trophy_protection: (4, 6), shelf_price: (0, 0), slow_heals: 0, making_common: (0, 0), making_uncommon: (0, 0), let_rent: (150, 450), lease_rent: (900, 2400),
            first_stair: (200, 350), deep_band: (9, 12), new_from: 5, fresh_from: 4, fresh_creatures: 2, levels: 8, dwellings: 12, bed_distribution: Some((40, BedsIn::Named(&[("town-of-beginnings", 16), ("horunka", 8)]))) },
        2 => Bounds { top: 15, new_level: (14, 16), field_boss_level: (15, 15), lord_level: (16, 17), col: (80, 160), lord_party: (18, 24), shop_power: 3, shop_price: (240, 300), trophy_power: 4, trophy_sell: (400, 640), weapon_durability: (160, 200),
            armor_protection: (3, 5), armor_durability: (165, 185), armor_price: (790, 950), trophy_protection: (5, 7), shelf_price: (80, 260), slow_heals: 320, making_common: (40, 190), making_uncommon: (240, 390), let_rent: (240, 720), lease_rent: (1440, 3840),
            first_stair: (230, 380), deep_band: (13, 16), new_from: 1, fresh_from: 4, fresh_creatures: 2, levels: 6, dwellings: 12, bed_distribution: Some((42, BedsIn::Named(&[("urbus", 14), ("taran", 14)]))) },
        3 => Bounds { top: 19, new_level: (18, 20), field_boss_level: (19, 19), lord_level: (20, 21), col: (128, 256), lord_party: (18, 24), shop_power: 4, shop_price: (384, 480), trophy_power: 5, trophy_sell: (640, 1000), weapon_durability: (185, 230),
            armor_protection: (4, 6), armor_durability: (195, 215), armor_price: (1265, 1500), trophy_protection: (6, 8), shelf_price: (130, 420), slow_heals: 390, making_common: (80, 230), making_uncommon: (280, 430), let_rent: (384, 1152), lease_rent: (2304, 6144),
            first_stair: (260, 410), deep_band: (17, 20), new_from: 1, fresh_from: 4, fresh_creatures: 2, levels: 6, dwellings: 12, bed_distribution: Some((42, BedsIn::Named(&[("zumfut", 14), ("dessel", 14)]))) },
        4 => Bounds { top: 23, new_level: (22, 24), field_boss_level: (23, 23), lord_level: (24, 25), col: (204, 408), lord_party: (18, 24), shop_power: 5, shop_price: (614, 768), trophy_power: 6, trophy_sell: (1020, 1600), weapon_durability: (205, 250),
            armor_protection: (4, 6), armor_durability: (220, 240), armor_price: (2023, 2410), trophy_protection: (7, 9), shelf_price: (210, 670), slow_heals: 460, making_common: (120, 270), making_uncommon: (320, 470), let_rent: (614, 1843), lease_rent: (3686, 9830),
            first_stair: (290, 440), deep_band: (21, 24), new_from: 1, fresh_from: 4, fresh_creatures: 2, levels: 6, dwellings: 12, bed_distribution: Some((42, BedsIn::Named(&[("rovia", 14), ("usco", 14)]))) },
        5 => Bounds { top: 27, new_level: (26, 28), field_boss_level: (27, 27), lord_level: (28, 29), col: (328, 656), lord_party: (18, 24), shop_power: 6, shop_price: (983, 1229), trophy_power: 7, trophy_sell: (1640, 2560), weapon_durability: (230, 270),
            armor_protection: (4, 6), armor_durability: (250, 270), armor_price: (3237, 3850), trophy_protection: (7, 9), shelf_price: (330, 1080), slow_heals: 530, making_common: (160, 310), making_uncommon: (360, 510), let_rent: (983, 2949), lease_rent: (5898, 15728),
            first_stair: (320, 470), deep_band: (25, 28), new_from: 1, fresh_from: 4, fresh_creatures: 2, levels: 6, dwellings: 12, bed_distribution: Some((42, BedsIn::Named(&[("karluin", 14), ("shiyaya", 14)]))) },
        6 => Bounds { top: 31, new_level: (30, 32), field_boss_level: (31, 31), lord_level: (32, 33), col: (524, 1048), lord_party: (18, 24), shop_power: 7, shop_price: (1573, 1966), trophy_power: 8, trophy_sell: (2620, 4100), weapon_durability: (250, 295),
            armor_protection: (4, 6), armor_durability: (275, 295), armor_price: (5180, 6160), trophy_protection: (7, 9), shelf_price: (530, 1720), slow_heals: 600, making_common: (200, 350), making_uncommon: (400, 550), let_rent: (1572, 4718), lease_rent: (9437, 25165),
            first_stair: (350, 500), deep_band: (29, 32), new_from: 1, fresh_from: 4, fresh_creatures: 2, levels: 6, dwellings: 12, bed_distribution: Some((42, BedsIn::Named(&[("stachion", 14), ("gosukai", 14)]))) },
        7 => Bounds { top: 35, new_level: (34, 36), field_boss_level: (35, 35), lord_level: (36, 37), col: (838, 1676), lord_party: (18, 24), shop_power: 8, shop_price: (2517, 3146), trophy_power: 9, trophy_sell: (4190, 6550), weapon_durability: (270, 315),
            armor_protection: (4, 6), armor_durability: (305, 325), armor_price: (8288, 9860), trophy_protection: (8, 10), shelf_price: (850, 2750), slow_heals: 670, making_common: (240, 390), making_uncommon: (440, 590), let_rent: (2516, 7549), lease_rent: (15099, 40265),
            first_stair: (380, 530), deep_band: (33, 36), new_from: 1, fresh_from: 4, fresh_creatures: 2, levels: 6, dwellings: 12, bed_distribution: Some((42, BedsIn::Named(&[("volupta", 14), ("rixio", 14)]))) },
        8 => Bounds { top: 39, new_level: (38, 40), field_boss_level: (39, 39), lord_level: (40, 41), col: (1342, 2684), lord_party: (18, 24), shop_power: 9, shop_price: (4027, 5033), trophy_power: 10, trophy_sell: (6710, 10490), weapon_durability: (295, 340),
            armor_protection: (4, 6), armor_durability: (330, 350), armor_price: (13261, 15780), trophy_protection: (8, 10), shelf_price: (1360, 4400), slow_heals: 740, making_common: (280, 430), making_uncommon: (480, 630), let_rent: (4026, 12079), lease_rent: (24159, 64424),
            first_stair: (410, 560), deep_band: (37, 40), new_from: 1, fresh_from: 4, fresh_creatures: 2, levels: 6, dwellings: 12, bed_distribution: Some((42, BedsIn::Named(&[("frieven", 14), ("sluve", 14)]))) },
        9 => Bounds { top: 43, new_level: (42, 44), field_boss_level: (43, 43), lord_level: (44, 45), col: (2148, 4296), lord_party: (18, 24), shop_power: 10, shop_price: (6442, 8053), trophy_power: 11, trophy_sell: (10740, 16780), weapon_durability: (315, 360),
            armor_protection: (4, 6), armor_durability: (360, 380), armor_price: (21217, 25250), trophy_protection: (8, 10), shelf_price: (2180, 7050), slow_heals: 810, making_common: (320, 470), making_uncommon: (520, 670), let_rent: (6442, 19327), lease_rent: (38654, 103079),
            first_stair: (440, 590), deep_band: (41, 44), new_from: 1, fresh_from: 4, fresh_creatures: 2, levels: 6, dwellings: 12, bed_distribution: Some((42, BedsIn::Named(&[("karn", 14), ("veld", 14)]))) },
        10 => Bounds { top: 48, new_level: (47, 49), field_boss_level: (48, 48), lord_level: (49, 50), col: (3436, 6872), lord_party: (18, 24), shop_power: 11, shop_price: (10308, 12885), trophy_power: 12, trophy_sell: (17180, 26840), weapon_durability: (340, 380),
            armor_protection: (4, 6), armor_durability: (390, 410), armor_price: (33947, 40400), trophy_protection: (8, 10), shelf_price: (3490, 11270), slow_heals: 880, making_common: (360, 510), making_uncommon: (560, 710), let_rent: (10307, 30923), lease_rent: (61847, 164926),
            first_stair: (470, 620), deep_band: (46, 49), new_from: 1, fresh_from: 4, fresh_creatures: 2, levels: 6, dwellings: 12, bed_distribution: Some((42, BedsIn::Named(&[("sazanka", 14), ("kuroe", 14)]))) },
        _ => return None,
    })
}

fn span(range: ladder::Span<u32>) -> (u32, u32) { (range.least, range.most) }
fn ladder_bounds(floor: u8) -> Option<Bounds> {
    if !LADDER_FLOORS.contains(&floor) { return None; }
    let rung = ladder::rung(floor)?;
    let prices = rung.prices?;
    let volume = Volume::of(floor)?;
    Some(Bounds {
        top: rung.lord_level,
        new_level: (rung.new_levels.least, rung.new_levels.most),
        field_boss_level: (rung.field_boss_level, rung.field_boss_level),
        lord_level: (rung.lord_level, rung.lord_level),
        col: span(prices.kill_pay),
        lord_party: (18, 24),
        shop_power: 11,
        shop_price: span(prices.weapon_price),
        trophy_power: 12,
        trophy_sell: span(prices.trophy_sell),
        weapon_durability: (340, 380),
        armor_protection: (4, 6),
        armor_durability: (390, 410),
        armor_price: span(prices.armor_price),
        trophy_protection: (8, 10),
        shelf_price: span(prices.shelf_price),
        slow_heals: SLOW_HEALS_AT_FLOOR_TEN + SLOW_HEALS_PER_FLOOR * u32::from(floor - 10),
        making_common: (360, 510),
        making_uncommon: (560, 710),
        let_rent: span(prices.let_rent),
        lease_rent: span(prices.lease_rent),
        first_stair: (470, 900),
        deep_band: (rung.new_levels.least, rung.new_levels.most),
        new_from: 1,
        fresh_from: 2,
        fresh_creatures: volume.fresh_creatures(),
        levels: LADDER_LABYRINTH_LEVELS,
        dwellings: volume.dwellings,
        bed_distribution: (floor < 91).then_some((volume.beds(), BedsIn::EachSettlement)),
    })
}
pub fn bounds(floor: u8) -> Option<Bounds> { retired_bounds(floor).or_else(|| ladder_bounds(floor)) }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Volume {
    pub creatures: usize,
    pub field_boss: bool,
    pub field_boss_trophies: usize,
    pub settlements: usize,
    pub country_zones: usize,
    pub zone_grounds: usize,
    pub remedies: usize,
    pub field_tools: usize,
    pub dwellings: usize,
    pub fresh_creatures: usize,
}

fn share_of_floor_ten(of_floor_ten: usize, creatures: usize) -> usize {
    (2 * of_floor_ten * creatures + FLOOR_TEN_CREATURES) / (2 * FLOOR_TEN_CREATURES)
}

impl Volume {
    pub fn of(floor: u8) -> Option<Volume> {
        let creatures = match floor {
            11..=30 => 13,
            31..=50 => 12,
            51..=60 => 11,
            61..=70 => 10,
            71..=80 => 8,
            81 => 5,
            82..=83 => 3,
            84..=85 => 2,
            86..=87 => 3,
            88..=89 => 2,
            90 => 3,
            91 => 7,
            92 => 4,
            93 => 0,
            94..=95 => 4,
            96 => 2,
            97 => 3,
            98 => 4,
            99..=100 => 3,
            _ => return None,
        };
        let (country_zones, zone_grounds) = if floor >= 91 {
            match floor {
                91 | 94 => (6, 5),
                92 => (9, 8),
                93 => (7, 6),
                95 => (10, 9),
                96 | 97 => (4, 3),
                98 => (11, 10),
                99 => (9, 8),
                100 => (4, 3),
                _ => return None,
            }
        } else {
            match floor {
                81 => (3, 2),
                82 => (4, 3),
                83..=89 => (5, 4),
                90 => (9, 8),
                _ => {
                    let zones = share_of_floor_ten(FLOOR_TEN_ZONES, creatures).max(2);
                    (zones + 1, zones)
                }
            }
        };
        let fresh_creatures=if floor>=91 {0} else {creatures.saturating_sub(1).min(2)};
        let (remedies, field_tools, dwellings) = match floor {
            81 => (4, 2, 6),
            82 => (3, 2, 6),
            83..=86 => (4, 2, 6),
            87 => (0, 0, 0),
            88 => (4, 0, 6),
            89 => (1, 0, 6),
            90 => (2, 1, 6),
            91 => (0, 0, 0),
            92 => (4, 0, 0),
            93..=94 => (0, 0, 0),
            95 => (2, 0, 0),
            96 => (1, 0, 0),
            97 => (4, 2, 0),
            98 => (3, 0, 0),
            99 => (3, 0, 0),
            100 => (0, 0, 0),
            11..=80 => (4, 2, 12),
            _ => return None,
        };
        let field_boss_trophies = match floor {
            81 | 83..=86 | 88..=89 => 1,
            82 | 87 | 91..=100 => 0,
            90 => 2,
            11..=80 => 1,
            _ => 0,
        };
        Some(Volume { creatures, field_boss: floor != PALACE_FLOOR, field_boss_trophies, settlements: if floor == PALACE_FLOOR { 0 } else if floor <= TWO_SETTLEMENT_FLOORS_END { 2 } else { 1 }, country_zones, zone_grounds, remedies, field_tools, dwellings, fresh_creatures })
    }

    pub fn weapons(self) -> usize { if self.settlements == 0 { 0 } else { share_of_floor_ten(FLOOR_TEN_WEAPONS, self.creatures).max(3) } }
    pub fn beds(self) -> u32 { SETTLEMENT_BEDS * u32::try_from(self.settlements).expect("settlements are few") }
    pub fn bosses(self) -> usize { 1 + usize::from(self.field_boss) }
    pub fn fresh_creatures(self) -> usize { self.fresh_creatures }
    pub fn moves(self) -> usize { 2 * self.creatures + 5 * usize::from(self.field_boss) + 9 }
}
pub type Asked = Vec<(&'static str, usize)>;

fn counted(list: &[(&'static str, usize)]) -> Asked { list.iter().copied().filter(|(_, count)| *count > 0).collect() }
fn game_species(floor: u8) -> usize { usize::from(floor == 93) * 3 }
pub fn asked(floor: u8) -> Option<Vec<(String, Asked)>> {
    let name = |half: &str| format!("floor-{floor:02}-{half}");
    if floor == 1 {
        return Some(vec![
            (name("bestiary"), counted(&[("boss", 1), ("monster", 2), ("move", 9), ("weapon armor", 1)])),
            (name("places"), counted(&[("level", 8), ("creature-kinds", 1), ("dwelling", 12)])),
        ]);
    }
    let places = |levels: usize, grounds: usize, remedies: usize, tools: usize, utility_tools: usize, dwellings: usize| counted(&[("level", levels), ("zone-ground", grounds), ("creature-kinds", 1), ("remedy", remedies), ("field-tool", tools), ("utility-tool", utility_tools), ("dwelling", dwellings)]);
    if RETIRED_FLOORS.contains(&floor) {
        let weapons = if floor == 10 { 9 } else { 7 };
        return Some(vec![
            (name("bestiary"), counted(&[("monster", 13), ("boss", 2), ("move", 40), ("weapon armor", 1)])),
            (name("country"), counted(&[("zone", 6), ("weapon", weapons), ("armor", 2)])),
            (name("places"), places(6, 6, 4, 2, 0, 12)),
        ]);
    }
    let volume = Volume::of(floor)?;
    let body_plans = usize::from(matches!(floor, 94 | 96)) + if floor == 98 { 4 } else { 0 };
    let moves = match floor { 87 => 15, 92 => 12, 93 => 7, 94 => 14, 98 => 12, 99 => 14, _ => volume.moves() };
    let weapons = match floor { 82 | 88 => 4, 87 | 100 => 0, 90 => 4, 91 | 92 => 5, 93 => 4, 94 => 5, 95 => 4, 96 => 6, 97 | 98 => 5, 99 => 6, _ => volume.weapons() };
    let armor = match floor { 87 | 100 => 0, 88 => 4, 91 => 3, 92 | 93 => 3, 94 => 4, 95 | 99 => 3, 96 => 1, _ => 2 };
    let utility_tools = usize::from(matches!(floor, 88 | 96 | 99)) * 2;
    Some(vec![
        (name("bestiary"), counted(&[("body-plan", body_plans), ("game-species", game_species(floor)), ("monster", volume.creatures), ("boss", volume.bosses()), ("move", moves), ("weapon armor", volume.field_boss_trophies)])),
        (name("country"), counted(&[("zone", volume.country_zones - 1), ("weapon", weapons), ("armor", armor)])),
        (name("places"), places(LADDER_LABYRINTH_LEVELS, volume.zone_grounds, volume.remedies, volume.field_tools, utility_tools, volume.dwellings)),
    ])
}
pub fn asked_of(part: &str) -> Option<Asked> {
    let (floor, _) = crate::frontier::part_of(part)?;
    asked(floor)?.into_iter().find(|(name, _)| name == part).map(|(_, asked)| asked)
}
pub fn has_field_boss(floor: u8) -> bool { Volume::of(floor).is_none_or(|volume| volume.field_boss) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossPay {
    pub xp: u32,
    pub col: u32,
}

fn rounded(value: u64, step: u64) -> u64 { (value + step / 2) / step * step }

pub fn boss_xp(level: u8, tuning: &a2_content::TuningDef) -> u32 {
    u32::try_from(rounded(u64::from(tuning.xp_to_next(level) / 3), u64::from(BOSS_XP_STEP))).expect("a boss's experience fits")
}

fn lord_col(top_kill_pay: u32) -> u64 {
    let anchor = ladder::rung(10).and_then(|rung| rung.prices).expect("floor 10 has the ladder's prices").kill_pay.most;
    rounded(u64::from(top_kill_pay) * FLOOR_TEN_LORD_COL / u64::from(anchor), BOSS_COL_STEP)
}

pub fn boss_pay(floor: u8, lord: bool, tuning: &a2_content::TuningDef) -> Option<BossPay> {
    if !LADDER_FLOORS.contains(&floor) { return None; }
    let rung = ladder::rung(floor)?;
    let lord_col = lord_col(rung.prices?.kill_pay.most);
    let col = if lord { lord_col } else { rounded(lord_col * FIELD_BOSS_COL_FIFTHS_OF_LORD / 5, BOSS_COL_STEP) };
    Some(BossPay { xp: boss_xp(rung.field_boss_level, tuning), col: u32::try_from(col).expect("a boss's pay fits") })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossBudget {
    pub hit_points: u32,
    pub vitality: u32,
}

fn share_of(value: u32, share: (u64, u64)) -> u32 {
    u32::try_from(u64::from(value) * share.0 / share.1).expect("a share of a count fits the count")
}

fn vitality_for(hit_points: u32, level: u8) -> u64 {
    u64::from(hit_points) * 1000 / u64::from(HP_PER_LEVEL * u32::from(level.max(1)))
}

pub fn tuned_boss_budget(lord: bool, card_hit_points: u32, level: u8) -> BossBudget {
    let hit_points = share_of(card_hit_points, if lord { LORD_SHARE_OF_CARD } else { FIELD_BOSS_SHARE_OF_CARD });
    BossBudget { hit_points, vitality: u32::try_from(vitality_for(hit_points, level)).expect("a boss's vitality scale fits") }
}

pub fn boss_budget(floor: u8, lord: bool, card_hit_points: u32, level: u8) -> BossBudget {
    if LADDER_FLOORS.contains(&floor) { return tuned_boss_budget(lord, card_hit_points, level); }
    let vitality = vitality_for(card_hit_points, level).clamp(UNTUNED_VITALITY_BOUNDS.0, UNTUNED_VITALITY_BOUNDS.1);
    BossBudget { hit_points: card_hit_points, vitality: u32::try_from(vitality).expect("a boss's vitality scale fits") }
}

pub fn largest_meeting(floor: u8) -> u8 { if floor >= FIRST_FLOOR_OF_SMALL_GROUPS { LARGEST_GROUP } else { LARGEST_GROUP_BEFORE } }

pub fn largest_group_of_creature(floor: u8) -> u8 { if LADDER_FLOORS.contains(&floor) { LARGEST_GROUP } else { LARGEST_GROUP_BEFORE } }

pub fn boss_raid_min_size(floor: u8, lord: bool) -> u16 {
    if !lord { FIELD_BOSS_RAID_SIZE } else if floor >= QUARTER_FLOORS[0] { LADDER_LORD_RAID_SIZES.1 } else if LADDER_FLOORS.contains(&floor) { LADDER_LORD_RAID_SIZES.0 } else { LORD_RAID_SIZE }
}

/// What makes a lord of the ladder a fight for a company, over what his card says of him: a card
/// gives him the frame of a big animal and the combat experience of a beginner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LordMeasure {
    /// What a person of his level has.
    pub experience: u32,
    /// How hard he strikes, permille.
    pub force: u32,
    /// How sturdy each part of him is, permille. Companies break a lord's limbs long before they bleed him out.
    pub bulk: u32,
    /// How many times as much of every gauge he has.
    pub staying: u32,
}

pub fn lord_measure(floor: u8, level: u8) -> Option<LordMeasure> {
    if !LADDER_FLOORS.contains(&floor) { return None; }
    let experience = 1 + 4 * u32::from(level.saturating_sub(1));
    // Twice what the cards say on the ladder's first floor, a fifth more with each, and no more than eight times.
    let grown = (2000 + 200 * u32::from(floor - *LADDER_FLOORS.start())).min(8000);
    Some(if QUARTER_FLOORS.contains(&floor) { LordMeasure { experience, force: 2 * grown, bulk: 2 * grown, staying: 12 } } else { LordMeasure { experience, force: grown, bulk: grown, staying: 3 } })
}

pub fn raid_min_level(floor: u8, level: u8, recommended: u8, floor_boss: bool) -> u8 {
    if LADDER_FLOORS.contains(&floor) { level } else { recommended.saturating_sub(if floor_boss { 2 } else { 4 }).max(1) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestedFloors { first: u8, last: u8 }

impl RequestedFloors {
    pub fn new(first: u8, last: u8) -> Result<RequestedFloors, String> {
        if first > last { return Err(format!("floors {first} to {last} are not in order")); }
        if !LADDER_FLOORS.contains(&first) || !LADDER_FLOORS.contains(&last) { return Err(format!("floors {first} to {last}: a request is for floors {} to {}; the floors before are built", LADDER_FLOORS.start(), LADDER_FLOORS.end())); }
        Ok(RequestedFloors { first, last })
    }

    pub fn first(self) -> u8 { self.first }
    pub fn last(self) -> u8 { self.last }
    pub fn each(self) -> RangeInclusive<u8> { self.first..=self.last }
}

fn range_text(range: (u32, u32)) -> String { format!("{}..{}", range.0, range.1) }
pub fn ladder_table(floors: RequestedFloors) -> String {
    let mut out = String::from("| Floor | Creature levels | Field boss level | Floor boss level | Col per kill | Shop weapon price | Shop armor price | Shelf price | Trophy sells for | Shop weapon tier | Trophy tier |\n|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n");
    for floor in floors.each() {
        let bounds = bounds(floor).expect("every requested floor has bounds");
        out.push_str(&format!("| {floor} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n", range_text((u32::from(bounds.new_level.0), u32::from(bounds.new_level.1))), bounds.field_boss_level.0, bounds.lord_level.0, range_text(bounds.col), range_text(bounds.shop_price), range_text(bounds.armor_price), range_text(bounds.shelf_price), range_text(bounds.trophy_sell), bounds.shop_power, bounds.trophy_power));
    }
    out
}
pub fn volume_table(floors: RequestedFloors) -> String {
    let mut out = String::from("| Floor | Ordinary creatures in all | Written here | Field boss | Settlements | Country zone cards | Zone-ground cards | Labyrinth levels |\n|---:|---:|---:|---:|---:|---:|---:|---:|\n");
    for floor in floors.each() {
        let volume = Volume::of(floor).expect("every requested floor has a volume");
        let bounds = bounds(floor).expect("every requested floor has bounds");
        out.push_str(&format!("| {floor} | {} | {} | {} | {} | {} | {} | {} |\n", volume.creatures, volume.creatures - bounds.fresh_creatures, if volume.field_boss { "yes" } else { "no" }, volume.settlements, volume.country_zones, volume.zone_grounds, bounds.levels));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const RETIRED_ASKED: [(&str, &[(&str, usize)]); 29] = [
        ("floor-01-bestiary", &[("boss", 1), ("monster", 2), ("move", 9), ("weapon armor", 1)]),
        ("floor-01-places", &[("level", 8), ("creature-kinds", 1), ("dwelling", 12)]),
        ("floor-02-bestiary", &[("monster", 13), ("boss", 2), ("move", 40), ("weapon armor", 1)]),
        ("floor-02-country", &[("zone", 6), ("weapon", 7), ("armor", 2)]),
        ("floor-02-places", &[("level", 6), ("zone-ground", 6), ("creature-kinds", 1), ("remedy", 4), ("field-tool", 2), ("dwelling", 12)]),
        ("floor-03-bestiary", &[("monster", 13), ("boss", 2), ("move", 40), ("weapon armor", 1)]),
        ("floor-03-country", &[("zone", 6), ("weapon", 7), ("armor", 2)]),
        ("floor-03-places", &[("level", 6), ("zone-ground", 6), ("creature-kinds", 1), ("remedy", 4), ("field-tool", 2), ("dwelling", 12)]),
        ("floor-04-bestiary", &[("monster", 13), ("boss", 2), ("move", 40), ("weapon armor", 1)]),
        ("floor-04-country", &[("zone", 6), ("weapon", 7), ("armor", 2)]),
        ("floor-04-places", &[("level", 6), ("zone-ground", 6), ("creature-kinds", 1), ("remedy", 4), ("field-tool", 2), ("dwelling", 12)]),
        ("floor-05-bestiary", &[("monster", 13), ("boss", 2), ("move", 40), ("weapon armor", 1)]),
        ("floor-05-country", &[("zone", 6), ("weapon", 7), ("armor", 2)]),
        ("floor-05-places", &[("level", 6), ("zone-ground", 6), ("creature-kinds", 1), ("remedy", 4), ("field-tool", 2), ("dwelling", 12)]),
        ("floor-06-bestiary", &[("monster", 13), ("boss", 2), ("move", 40), ("weapon armor", 1)]),
        ("floor-06-country", &[("zone", 6), ("weapon", 7), ("armor", 2)]),
        ("floor-06-places", &[("level", 6), ("zone-ground", 6), ("creature-kinds", 1), ("remedy", 4), ("field-tool", 2), ("dwelling", 12)]),
        ("floor-07-bestiary", &[("monster", 13), ("boss", 2), ("move", 40), ("weapon armor", 1)]),
        ("floor-07-country", &[("zone", 6), ("weapon", 7), ("armor", 2)]),
        ("floor-07-places", &[("level", 6), ("zone-ground", 6), ("creature-kinds", 1), ("remedy", 4), ("field-tool", 2), ("dwelling", 12)]),
        ("floor-08-bestiary", &[("monster", 13), ("boss", 2), ("move", 40), ("weapon armor", 1)]),
        ("floor-08-country", &[("zone", 6), ("weapon", 7), ("armor", 2)]),
        ("floor-08-places", &[("level", 6), ("zone-ground", 6), ("creature-kinds", 1), ("remedy", 4), ("field-tool", 2), ("dwelling", 12)]),
        ("floor-09-bestiary", &[("monster", 13), ("boss", 2), ("move", 40), ("weapon armor", 1)]),
        ("floor-09-country", &[("zone", 6), ("weapon", 7), ("armor", 2)]),
        ("floor-09-places", &[("level", 6), ("zone-ground", 6), ("creature-kinds", 1), ("remedy", 4), ("field-tool", 2), ("dwelling", 12)]),
        ("floor-10-bestiary", &[("monster", 13), ("boss", 2), ("move", 40), ("weapon armor", 1)]),
        ("floor-10-country", &[("zone", 6), ("weapon", 9), ("armor", 2)]),
        ("floor-10-places", &[("level", 6), ("zone-ground", 6), ("creature-kinds", 1), ("remedy", 4), ("field-tool", 2), ("dwelling", 12)]),
    ];

    fn count(floor: u8, part: &str, kind: &str) -> usize {
        let parts = asked(floor).unwrap_or_else(|| panic!("floor {floor} has parts"));
        let (_, wanted) = parts.iter().find(|(name, _)| name.ends_with(part)).unwrap_or_else(|| panic!("floor {floor} has a {part} part"));
        wanted.iter().find(|(known, _)| *known == kind).map_or(0, |(_, count)| *count)
    }

    #[test]
    fn floors_one_to_ten_are_asked_what_they_always_were() {
        let now: Vec<(String, Asked)> = RETIRED_FLOORS.flat_map(|floor| asked(floor).unwrap()).collect();
        assert_eq!(now.len(), RETIRED_ASKED.len());
        for ((name, wanted), (old_name, old_wanted)) in now.iter().zip(RETIRED_ASKED) {
            assert_eq!((name.as_str(), wanted.as_slice()), (old_name, old_wanted));
        }
    }

    #[test]
    fn only_floors_one_to_a_hundred_are_asked_anything() {
        assert!(asked(0).is_none() && asked(101).is_none() && bounds(0).is_none() && bounds(101).is_none() && bounds(u8::MAX).is_none());
        assert!((1..=100).all(|floor| asked(floor).is_some() && bounds(floor).is_some()));
        assert!(asked_of("floor-101-bestiary").is_none() && asked_of("floor-100-bestiary").is_some() && asked_of("floor-01-country").is_none());
    }

    #[test]
    fn each_floor_uses_its_authored_ordinary_creature_count() {
        for (floor, creatures) in [(81, 5), (82, 3), (83, 3), (84, 2), (85, 2), (86, 3), (87, 3), (88, 2), (89, 2), (90, 3)] {
            assert_eq!(Volume::of(floor).unwrap().creatures, creatures, "floor {floor}");
            assert_eq!(count(floor, "bestiary", "monster"), creatures, "floor {floor}");
        }
        for (floor, creatures) in [(11, 13), (30, 13), (31, 12), (50, 12), (51, 11), (60, 11), (61, 10), (70, 10), (71, 8), (80, 8)] {
            assert_eq!(count(floor, "bestiary", "monster"), creatures, "floor {floor}");
        }
        for (floor, creatures) in [(91,7),(92,4),(93,0),(94,4),(95,4),(96,2),(97,3),(98,4),(99,3),(100,3)] {
            let volume=Volume::of(floor).unwrap();
            assert_eq!(volume.creatures,creatures,"floor {floor}");
            assert_eq!(volume.fresh_creatures(),0,"floor {floor}");
            assert_eq!(count(floor,"bestiary","monster"),creatures,"floor {floor}");
            assert_eq!(count(floor,"bestiary","game-species"), game_species(floor),"floor {floor}");
            assert_eq!(count(floor,"country","zone"),volume.country_zones - 1,"floor {floor}");
            assert_eq!(count(floor,"places","zone-ground"),volume.zone_grounds,"floor {floor}");
        }
        for (floor, country, grounds) in [(91,6,5),(92,9,8),(93,7,6),(94,6,5),(95,10,9),(96,4,3),(97,4,3),(98,11,10),(99,9,8),(100,4,3)] {
            assert_eq!((Volume::of(floor).unwrap().country_zones, Volume::of(floor).unwrap().zone_grounds), (country, grounds), "floor {floor}");
        }
        assert!(!Volume::of(100).unwrap().field_boss);
        let crown=volume_table(RequestedFloors::new(91,100).unwrap());
        assert!(crown.contains("| 91 | 7 | 7 | yes | 1 | 6 | 5 | 3 |"));
        assert!(crown.contains("| 100 | 3 | 3 | no | 0 | 4 | 3 | 3 |"));
        assert_eq!(count(50, "bestiary", "boss"), 2);
        assert_eq!(count(50, "bestiary", "move"), 2 * 12 + 5 + 9);
        assert_eq!(count(50, "bestiary", "weapon armor"), 1);
        assert_eq!((count(100, "bestiary", "boss"), count(100, "bestiary", "move"), count(100, "bestiary", "weapon armor")), (1, 15, 0));
    }

    #[test]
    fn floor_87_counts_only_cards_not_already_written_in_its_hand_authored_files() {
        assert_eq!(count(87, "bestiary", "game-species"), 0);
        assert_eq!(count(87, "bestiary", "move"), 15);
        assert_eq!(count(87, "country", "weapon"), 0);
        assert_eq!(count(87, "country", "armor"), 0);
    }

    #[test]
    fn floor_89_requests_only_its_battle_usable_bandage() {
        assert_eq!(count(89, "places", "remedy"), 1);
        assert_eq!(count(89, "places", "field-tool"), 0);
    }

    #[test]
    fn country_zone_volume_includes_the_boss_room() {
        for floor in 11..=100 {
            let volume = Volume::of(floor).unwrap();
            assert_eq!(volume.country_zones, volume.zone_grounds + 1, "floor {floor}");
        }
    }

    #[test]
    fn crown_remedies_tools_and_dwellings_follow_authored_inventory_counts() {
        for (floor, remedies, tools, utility_tools, dwellings) in [(91,0,0,0,0),(92,4,0,0,0),(93,0,0,0,0),(94,0,0,0,0),(95,2,0,0,0),(96,1,0,2,0),(97,4,2,0,0),(98,3,0,0,0),(99,3,0,2,0),(100,0,0,0,0)] {
            assert_eq!((count(floor,"places","remedy"), count(floor,"places","field-tool"), count(floor,"places","utility-tool"), count(floor,"places","dwelling")), (remedies,tools,utility_tools,dwellings), "floor {floor}");
        }
        for floor in 91..=100 {
            assert_eq!(bounds(floor).unwrap().bed_distribution, None, "floor {floor}");
        }
    }

    #[test]
    fn crown_body_plans_match_the_booked_breakable_anatomy() {
        for (floor, plans) in [(94,1),(96,1),(91,0),(92,0),(93,0),(95,0),(97,0),(98,4),(99,0),(100,0)] {
            assert_eq!(count(floor,"bestiary","body-plan"),plans,"floor {floor}");
        }
    }

    #[test]
    fn crown_field_boss_trophies_follow_book_rewards() {
        for (floor, trophies) in [(91,0),(96,0),(97,0),(100,0)] {
            assert_eq!(Volume::of(floor).unwrap().field_boss_trophies, trophies, "floor {floor}");
            assert_eq!(count(floor,"bestiary","weapon armor"), trophies, "floor {floor}");
        }
    }

    #[test]
    fn weapon_and_bed_scales_narrow_as_the_floors_climb_to_the_islands() {
        let held = |floor: u8| { let volume = Volume::of(floor).unwrap(); (volume.weapons(), volume.beds()) };
        for floor in 11..90 {
            let (now, above) = (held(floor), held(floor + 1));
            assert!(above.0 <= now.0 && above.1 <= now.1, "floor {} holds more than floor {floor}", floor + 1);
        }
        assert_eq!(held(11), (9, 42));
        assert_eq!(held(85), (3, 21));
        assert_eq!(Volume::of(81).unwrap().settlements, 1);
        assert_eq!(count(85, "places", "dwelling"), 6);
        assert_eq!(Volume::of(85).unwrap().zone_grounds, count(85, "places", "zone-ground"));
        assert_eq!(Volume::of(85).unwrap().country_zones - 1, count(85, "country", "zone"));
    }

    #[test]
    fn every_ladder_floor_has_three_labyrinth_levels_and_the_floors_before_keep_theirs() {
        assert!(LADDER_FLOORS.clone().all(|floor| count(floor, "places", "level") == 3 && bounds(floor).unwrap().levels == 3));
        assert_eq!((count(1, "places", "level"), count(2, "places", "level"), count(10, "places", "level")), (8, 6, 6));
    }

    #[test]
    fn ladder_floors_take_their_levels_and_money_from_the_ladder() {
        for floor in [11, 50, 100] {
            let rung = ladder::rung(floor).unwrap();
            let prices = rung.prices.unwrap();
            let bounds = bounds(floor).unwrap();
            assert_eq!(bounds.new_level, (rung.new_levels.least, rung.new_levels.most));
            assert_eq!((bounds.field_boss_level, bounds.lord_level), ((rung.field_boss_level, rung.field_boss_level), (rung.lord_level, rung.lord_level)));
            assert_eq!(bounds.top, rung.lord_level);
            assert_eq!((bounds.col, bounds.shop_price, bounds.armor_price), (span(prices.kill_pay), span(prices.weapon_price), span(prices.armor_price)));
            assert_eq!((bounds.shelf_price, bounds.trophy_sell, bounds.let_rent, bounds.lease_rent), (span(prices.shelf_price), span(prices.trophy_sell), span(prices.let_rent), span(prices.lease_rent)));
            assert_eq!(bounds.deep_band, (rung.new_levels.least, rung.new_levels.most));
        }
    }

    #[test]
    fn floors_one_to_ten_keep_the_table_their_packs_were_written_to() {
        let two = bounds(2).unwrap();
        assert_eq!((two.top, two.new_level, two.col, two.bed_distribution.unwrap().0, two.levels), (15, (14, 16), (80, 160), 42, 6));
        let ten = bounds(10).unwrap();
        assert_eq!((ten.top, ten.col, ten.shop_price, ten.deep_band, ten.slow_heals), (48, (3436, 6872), (10308, 12885), (46, 49), 880));
        assert!(matches!(ten.bed_distribution, Some((42, BedsIn::Named(towns))) if towns == [("sazanka", 14), ("kuroe", 14)]));
        assert_eq!((bounds(1).unwrap().levels, bounds(1).unwrap().bed_distribution.unwrap().0), (8, 40));
    }

    #[test]
    fn scales_that_stop_at_a_ceiling_stay_under_it_on_every_floor() {
        for floor in LADDER_FLOORS {
            let bounds = bounds(floor).unwrap();
            assert!(bounds.shop_power < bounds.trophy_power && bounds.trophy_power <= 12, "floor {floor}");
            assert!(bounds.trophy_protection.1 <= 12 && bounds.armor_protection.1 <= bounds.trophy_protection.0, "floor {floor}");
            assert!(bounds.making_uncommon.1 <= 1000 && bounds.first_stair.1 + 2 * 50 <= 1000, "floor {floor}");
            assert!(bounds.col.1 < u32::MAX / 3, "an elite carries half again");
        }
    }

    #[test]
    fn a_potion_keeps_pace_by_what_a_floor_added_before() {
        let heals = |floor: u8| bounds(floor).unwrap().slow_heals;
        assert_eq!((heals(2), heals(10), heals(11), heals(100)), (320, 880, 950, 7180));
        assert!((2..100).all(|floor| heals(floor + 1) - heals(floor) == 70));
    }

    #[test]
    fn beds_are_spread_over_the_settlements_of_a_floor() {
        assert_eq!((BedsIn::least_each(42, 2), BedsIn::least_each(21, 1), BedsIn::least_each(63, 3)), (14, 21, 12));
        assert_eq!(BedsIn::least_each(42, 0), 42);
    }

    #[test]
    fn a_raid_is_asked_the_level_its_boss_is_fought_at_on_the_ladder_and_as_it_was_before() {
        assert_eq!((raid_min_level(11, 12, 12, true), raid_min_level(50, 58, 58, false), raid_min_level(100, 101, 101, true)), (12, 58, 101));
        assert_eq!((raid_min_level(10, 50, 48, true), raid_min_level(10, 48, 48, false), raid_min_level(2, 1, 1, false)), (46, 44, 1));
    }

    #[test]
    fn a_request_is_for_floors_the_ladder_scales() {
        assert!(RequestedFloors::new(11, 20).is_ok() && RequestedFloors::new(100, 100).is_ok());
        for (first, last) in [(1, 10), (10, 11), (11, 101), (0, 5), (20, 11)] { assert!(RequestedFloors::new(first, last).is_err(), "{first} to {last}"); }
    }

    #[test]
    fn the_tables_print_one_row_a_floor_from_the_same_bounds() {
        let floors = RequestedFloors::new(11, 13).unwrap();
        let ladder = ladder_table(floors);
        assert_eq!(ladder.lines().count(), 2 + 3);
        assert!(ladder.contains("| 11 | 11..12 | 11 | 12 | 18171..20055 |"), "{ladder}");
        let volume = volume_table(floors);
        assert!(volume.contains("| 11 | 13 | 11 | yes | 2 | 7 | 6 | 3 |"), "{volume}");
        assert!(volume_table(RequestedFloors::new(100, 100).unwrap()).contains("| 100 | 3 | 3 | no | 0 | 4 | 3 | 3 |"));
    }

    fn tuning() -> a2_content::TuningDef { a2_content::TuningDef { xp_first_level: 1000, xp_growth: 1150, ..a2_content::TuningDef::default() } }

    fn written(floor: u8, file: &str) -> (u32, u32) {
        let text = std::fs::read_to_string(crate::import::tests::root().join(format!("content/floors/{floor}/{file}.kdl"))).unwrap();
        let number = |word: &str| text.lines().find_map(|line| line.trim().strip_prefix(word).and_then(|rest| rest.trim().parse().ok())).unwrap_or_else(|| panic!("floor {floor} {file} has {word}"));
        (number("xp "), number("col "))
    }

    #[test]
    fn a_boss_is_paid_as_floors_5_to_10_pay_theirs() {
        for floor in 5..=10u8 {
            let ((lord_xp, lord_col), (field_xp, field_col)) = (written(floor, "boss"), written(floor, "field-boss"));
            assert_eq!((lord_xp, field_xp), (boss_xp(floor, &tuning()), boss_xp(floor, &tuning())), "floor {floor}: both bosses give a third of the cost of the floor's level, to 50");
            assert_eq!(field_col * 5, lord_col * 2, "floor {floor}: the field boss pays two fifths of the lord");
        }
        assert_eq!(lord_col(ladder::rung(10).unwrap().prices.unwrap().kill_pay.most), u64::from(written(10, "boss").1), "the lord of floor 10 is the anchor");
    }

    #[test]
    fn a_ladder_floors_bosses_are_paid_from_the_ladder() {
        let tuning = tuning();
        assert_eq!(boss_pay(10, true, &tuning), None);
        let (lord, field) = (boss_pay(11, true, &tuning).unwrap(), boss_pay(11, false, &tuning).unwrap());
        let top = u64::from(ladder::rung(11).unwrap().prices.unwrap().kill_pay.most);
        assert!(lord.col > written(10, "boss").1 && u64::from(lord.col) * 19_110 / 115_200 <= top + 5, "{lord:?}");
        assert_eq!((lord.xp, field.xp, u64::from(field.col) * 5), (boss_xp(11, &tuning), boss_xp(11, &tuning), u64::from(lord.col) * 2));
        let (last_lord, last_field) = (boss_pay(100, true, &tuning).unwrap(), boss_pay(100, false, &tuning).unwrap());
        assert!(last_lord.xp > lord.xp && last_lord.col > lord.col && last_field.col < last_lord.col);
    }

    fn tuned_boss_cards(floor: u8) -> Vec<crate::cards::BossCard> {
        let dir = if floor <= 3 { "pack-04/corrected" } else { "pack-05/corrected" };
        let text = std::fs::read_to_string(crate::import::tests::root().join(format!("content/cards/{dir}/floor-{floor:02}-bestiary.json"))).unwrap();
        let part: crate::frontier::Part = serde_json::from_str(&text).unwrap();
        part.cards.into_iter().filter_map(|card| match card { crate::frontier::Card::Boss(boss) => Some(boss), _ => None }).collect()
    }

    fn tuned_budget_written(floor: u8, file: &str) -> BossBudget {
        let text = std::fs::read_to_string(crate::import::tests::root().join(format!("content/floors/{floor}/{file}.kdl"))).unwrap();
        let vitality = text.lines().find_map(|line| line.trim().strip_prefix("scale \"vitality\" ").map(|rest| rest.parse().unwrap())).expect("a boss file scales vitality");
        let hit_points = text.lines().filter(|line| line.trim_start().starts_with("phase ") && line.contains(" below-hp=")).map(|line| line.rsplit("hp=").next().unwrap().trim().parse::<u32>().unwrap()).sum();
        BossBudget { hit_points, vitality }
    }

    #[test]
    fn the_budget_of_a_ladder_boss_is_the_one_floors_2_to_10_were_tuned_to() {
        for floor in 2..=10u8 {
            let lord_level = bounds(floor).unwrap().lord_level;
            for card in tuned_boss_cards(floor) {
                let lord = (lord_level.0..=lord_level.1).contains(&card.creature.level);
                let file = if lord { "boss" } else { "field-boss" };
                let (rule, written) = (tuned_boss_budget(lord, card.creature.world.hp, card.creature.level), tuned_budget_written(floor, file));
                assert!(rule.vitality.abs_diff(written.vitality) <= 1, "floor {floor} {file}: the rule gives {rule:?}, the tuned file {written:?}");
                assert!(rule.hit_points.abs_diff(written.hit_points) * 500 <= rule.hit_points, "floor {floor} {file}: the rule gives {rule:?}, the tuned file {written:?}");
            }
        }
    }

    /// The lords in the game have the measure an import would give them.
    #[test]
    fn every_lord_of_the_ladder_in_the_game_has_his_measure() {
        for floor in LADDER_FLOORS {
            let text = std::fs::read_to_string(crate::import::tests::root().join(format!("content/floors/{floor}/boss.kdl"))).unwrap();
            let value = |word: &str| text.lines().find_map(|line| line.trim().strip_prefix(word)).unwrap_or_else(|| panic!("floor {floor} has {word}")).trim().parse::<u32>().unwrap();
            let measure = lord_measure(floor, u8::try_from(value("raid-min-level ")).unwrap()).unwrap();
            assert_eq!(value("raid-min-size "), u32::from(boss_raid_min_size(floor, true)), "floor {floor}");
            assert_eq!(value("attribute \"experience\" "), measure.experience, "floor {floor}");
            let species = text.lines().find(|line| line.starts_with("    species ")).unwrap();
            assert!(species.contains(&format!(" damage-scale={} bulk=", measure.force)), "floor {floor}: {species}");
        }
    }
}

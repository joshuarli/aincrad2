//! Where a cooked dish may come from. A cooked meal is made by a cook, for a sitting; the
//! world does not hand one out. A shop does not stock one, a creature or a boss does not
//! drop one, a quest or an errand does not pay one, and nothing found lying about is one.
//! The single exception is the genuine dish of someone's home, which is the favourite of
//! some people and turns up only by luck in a chest.

use a2_base::ids::ItemKindId;
use a2_content::{Content, ItemKind, Origin};
use crate::{Error, Result};

/// Whether an item is a dish of the pack: the only kind of item that is cooked food.
fn is_dish(pack: &Content, item: ItemKindId) -> bool {
    pack.items.get(item.index()).is_some_and(|def| def.kind == ItemKind::Food)
}

/// Whether a dish may come from a source of this kind: a genuine favourite, and then only
/// from a chest. Every other source gives no dish at all.
fn allowed(pack: &Content, item: ItemKindId, source: Source) -> bool {
    source == Source::Chest && pack.dish(item).is_some_and(|dish| dish.genuine)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source { Shop, Drop, Boss, Quest, Errand, Chest, Find }
impl Source {
    fn word(self) -> &'static str {
        match self { Source::Shop => "a shop stocks", Source::Drop => "a creature drops", Source::Boss => "a boss leaves", Source::Quest => "a quest pays", Source::Errand => "an errand pays", Source::Chest => "a chest holds", Source::Find => "a find yields" }
    }
}

/// The origin an `Origin` says is a source in this sense.
fn of_origin(origin: Origin) -> Option<Source> {
    match origin {
        Origin::Drop(_) => Some(Source::Drop),
        Origin::BossPart(_) => Some(Source::Boss),
        Origin::Quest(_) => Some(Source::Quest),
        Origin::Chest(_) => Some(Source::Chest),
        Origin::Find(_) => Some(Source::Find),
        Origin::Shop(_) | Origin::Forage(_) | Origin::Fish(_) | Origin::Game(_) | Origin::Garden => None,
    }
}

/// Refuses any source that would put a cooked dish into the world other than a cook's
/// making, naming the source and the dish.
pub(super) fn validate(pack: &Content) -> Result<()> {
    let name = |item: ItemKindId| pack.items[item.index()].name.as_str();
    let refuse = |source: Source, whose: &str, item: ItemKindId| -> Result<()> {
        if is_dish(pack, item) && !allowed(pack, item, source) {
            return Err(Error::new(format!("content: {whose} {} {}, a cooked dish; a dish is made by a cook, and only a genuine favourite is ever found, in a chest", source.word(), name(item))));
        }
        Ok(())
    };
    for vendor in &pack.vendors { for stock in &vendor.stock { refuse(Source::Shop, &format!("vendor {}:", vendor.name), stock.item)?; } }
    for monster in &pack.monsters { for drop in &monster.drops { refuse(Source::Drop, &format!("monster {}:", monster.name), drop.item)?; } }
    for boss in &pack.bosses { refuse(Source::Boss, &format!("boss {}:", boss.name), boss.reward)?; }
    for quest in &pack.quests { refuse(Source::Quest, &format!("quest {}:", quest.name), quest.reward)?; }
    for errand in &pack.errands { for item in [errand.reward_book, errand.reward_key, errand.reward_ingredient].into_iter().flatten() { refuse(Source::Errand, &format!("errand {}:", errand.name), item)?; } }
    for chest in &pack.chests { for item in [chest.book, chest.key, chest.gear].into_iter().flatten() { refuse(Source::Chest, &format!("chest {}:", chest.name), item)?; } }
    // What the item tables say of where each of their things comes from.
    let origins = pack.keys.iter().map(|def| (def.item, def.from)).chain(pack.ingredients.iter().map(|def| (def.item, def.from))).chain(pack.books.iter().map(|def| (def.item, def.from)));
    for (item, from) in origins {
        if let Some(source) = of_origin(from) { refuse(source, "an item's origin:", item)?; }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::tests::Fixture;

    /// The shipped first floor with one line of one file changed.
    fn refused(file: &str, from: &str, to: &str) -> String {
        let fixture = Fixture::new();
        fixture.replace(file, from, to);
        crate::compile(&fixture.dir).expect_err("a source of cooked dishes is refused").to_string()
    }

    #[test]
    fn the_shipped_floor_has_no_source_of_cooked_dishes() {
        let fixture = Fixture::new();
        let pack = crate::compile(&fixture.dir).unwrap();
        assert!(pack.vendors.iter().all(|vendor| vendor.stock.iter().all(|stock| pack.items[stock.item.index()].kind != a2_content::ItemKind::Food)), "no shop stocks a dish");
    }

    #[test]
    fn a_creature_that_drops_a_dish_is_refused() {
        let error = refused("frenzy-boar.kdl", "drop \"Boar Hide\" chance=600 quantity=5", "drop \"Boar Hide\" chance=600 quantity=5\n        drop \"Black Bread\" chance=100 quantity=1");
        assert!(error.contains("Frenzy Boar") && error.contains("Black Bread") && error.contains("a creature drops"), "{error}");
    }

    #[test]
    fn a_genuine_favourite_is_not_a_drop_either() {
        let error = refused("frenzy-boar.kdl", "drop \"Boar Hide\" chance=600 quantity=5", "drop \"Boar Hide\" chance=600 quantity=5\n        drop \"Baked Beans on Thick Toast\" chance=100 quantity=1");
        assert!(error.contains("Baked Beans on Thick Toast") && error.contains("only a genuine favourite is ever found, in a chest"), "{error}");
    }

    #[test]
    fn a_shop_that_stocks_a_dish_is_refused() {
        let error = refused("town.kdl", "vendor \"town-of-beginnings-tavern\" {\n    location \"Town of Beginnings\"\n    smith #false\n", "vendor \"town-of-beginnings-tavern\" {\n    location \"Town of Beginnings\"\n    smith #false\n    stock \"Black Bread\" price=4\n");
        assert!(error.contains("town-of-beginnings-tavern") && error.contains("a shop stocks") && error.contains("Black Bread"), "{error}");
    }

    #[test]
    fn a_boss_that_leaves_a_dish_is_refused() {
        let error = refused("boss.kdl", "reward \"Coat of Midnight\"", "reward \"Black Bread\"");
        assert!(error.contains("a boss leaves") && error.contains("Black Bread"), "{error}");
    }
}

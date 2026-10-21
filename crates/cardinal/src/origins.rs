use a2_base::ids::ItemKindId;
use a2_content::{Content, ItemKind, Origin};
use crate::{Error, Result};

/// Whether an item is a dish of the pack: the only kind of item that is cooked food.
fn is_dish(pack: &Content, item: ItemKindId) -> bool {
    pack.items.get(item.index()).is_some_and(|def| def.kind == ItemKind::Food)
}

fn allowed(pack: &Content, item: ItemKindId, source: Source) -> bool {
    pack.dish(item).is_some_and(|dish| match source {
        Source::Shop => dish.keeps && !dish.genuine,
        Source::Chest => dish.genuine,
        _ => false,
    })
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
        Origin::BossPart(_) | Origin::BossReward(_) => Some(Source::Boss),
        Origin::Quest(_) => Some(Source::Quest),
        Origin::Chest(_) => Some(Source::Chest),
        Origin::Find(_) => Some(Source::Find),
        Origin::Shop(_) | Origin::Forage(_) | Origin::Fish(_) | Origin::Game(_) | Origin::Garden => None,
    }
}

pub(super) fn validate(pack: &Content) -> Result<()> {
    let name = |item: ItemKindId| pack.items[item.index()].name.as_str();
    let refuse = |source: Source, whose: &str, item: ItemKindId| -> Result<()> {
        if is_dish(pack, item) && !allowed(pack, item, source) {
            let dish = pack.dish(item).expect("food items have dish definitions");
            let kind = if dish.genuine { "a genuine favourite" } else if dish.keeps { "food that keeps" } else { "a cooked meal" };
            let rule = match source {
                Source::Shop => "a shop may stock only food that keeps",
                Source::Chest => "a chest may hold only a genuine favourite",
                Source::Drop | Source::Boss | Source::Quest | Source::Errand => "dishes cannot be dropped or paid",
                Source::Find => "only genuine favourites may be found in chests",
            };
            return Err(Error::new(format!("content: {whose} {} {}, {kind}; {rule}", source.word(), name(item))));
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
    fn the_shipped_floor_has_no_source_of_cooked_meals() {
        let fixture = Fixture::new();
        let pack = crate::compile(&fixture.dir).unwrap();
        assert!(pack.vendors.iter().all(|vendor| vendor.stock.iter().all(|stock| !pack.cooked_dish(stock.item))), "no shop stocks a cooked meal");
    }

    #[test]
    fn a_shop_may_stock_food_that_keeps() {
        let fixture = Fixture::new();
        let mut pack = crate::compile(&fixture.dir).unwrap();
        let dish = pack.dishes.iter_mut().find(|dish| !dish.genuine && !dish.keeps).unwrap();
        let item = dish.item;
        dish.keeps = true;
        pack.vendors[0].stock.push(a2_content::VendorStockDef { item, price: 1 });
        super::validate(&pack).unwrap();
    }

    #[test]
    fn a_creature_that_drops_a_dish_is_refused() {
        let error = refused("frenzy-boar.kdl", "drop \"Boar Hide\" chance=600 quantity=5", "drop \"Boar Hide\" chance=600 quantity=5\n        drop \"Black Bread\" chance=100 quantity=1");
        assert!(error.contains("Frenzy Boar") && error.contains("Black Bread") && error.contains("a creature drops"), "{error}");
    }

    #[test]
    fn a_genuine_favourite_is_not_a_drop_either() {
        let error = refused("frenzy-boar.kdl", "drop \"Boar Hide\" chance=600 quantity=5", "drop \"Boar Hide\" chance=600 quantity=5\n        drop \"Baked Beans on Thick Toast\" chance=100 quantity=1");
        assert!(error.contains("Baked Beans on Thick Toast") && error.contains("dishes cannot be dropped or paid"), "{error}");
    }

    #[test]
    fn a_shop_that_stocks_a_dish_is_refused() {
        let error = refused("town.kdl", "vendor \"town-of-beginnings-tavern\" {\n    location \"Town of Beginnings\"\n    smith #false\n", "vendor \"town-of-beginnings-tavern\" {\n    location \"Town of Beginnings\"\n    smith #false\n    stock \"Black Bread\" price=4\n");
        assert!(error.contains("town-of-beginnings-tavern") && error.contains("a shop stocks") && error.contains("Black Bread") && error.contains("a shop may stock only food that keeps"), "{error}");
    }

    #[test]
    fn a_boss_that_leaves_a_dish_is_refused() {
        let error = refused("boss.kdl", "reward \"Coat of Midnight\"", "reward \"Black Bread\"");
        assert!(error.contains("a boss leaves") && error.contains("Black Bread"), "{error}");
    }
}

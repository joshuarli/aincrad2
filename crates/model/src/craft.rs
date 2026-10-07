//! Craft requirements reckoned from a person's own holdings and knowledge.
use a2_base::ids::*;
use a2_content::{Content, RecipeDef};
use crate::view::AgentView;

/// How many of a kind the person carries as a stack.
pub fn carried(view: &AgentView<'_>, kind: ItemKindId) -> u32 {
    view.me.inventory.iter().filter(|entry| entry.item.is_none() && entry.kind == kind).map(|entry| u32::from(entry.qty)).sum()
}

/// The proficiency of a craft the person has slotted.
pub fn craft_proficiency(view: &AgentView<'_>, craft: SkillId) -> Option<u16> {
    view.me.skills.iter().find(|slotted| slotted.skill == craft).map(|slotted| slotted.proficiency.get())
}

/// The craft of the person's career, if it is one with a craft.
pub fn own_craft(view: &AgentView<'_>, content: &Content) -> Option<SkillId> {
    let craft = content.careers[view.mind.career?.index()].slot?;
    content.recipes.iter().any(|recipe| recipe.craft == craft).then_some(craft)
}

/// Whether the person may follow a recipe: its craft is slotted, and they know it or it
/// is the craft's own trade.
pub fn can_follow(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> bool {
    craft_proficiency(view, recipe.craft).is_some() && (view.me.making.recipes.binary_search(&recipe.id).is_ok() || content.trade_recipe(recipe))
}

/// The recipe that would temper the weapon in hand once more, if it can take more.
/// Someone whose hand is empty plans for the first tempering: the weapon they take up
/// next will want it.
pub fn next_tempering<'a>(view: &AgentView<'_>, content: &'a Content) -> Option<&'a RecipeDef> {
    let Some(weapon) = view.me.weapon.as_ref() else { return content.tempering(1); };
    let plus = weapon.plus.checked_add(1)?;
    if u16::from(plus) > content.max_plus(weapon.kind, weapon.grade) { return None; }
    content.tempering(plus)
}

/// The recipes of the person's career's craft that they could follow for practice or for
/// the stall: the ones they know, and with `untaught` the ones nobody taught them that
/// their hand is far enough over to work out.
pub fn craft_recipes<'a, 'v>(view: &'v AgentView<'_>, content: &'a Content, untaught: bool) -> impl Iterator<Item = &'a RecipeDef> + use<'a, 'v> {
    let craft = own_craft(view, content);
    let proficiency = craft.and_then(|craft| craft_proficiency(view, craft));
    let known = &view.me.making.recipes;
    let recipes=if proficiency.is_some() {content.recipes.as_slice()}else{&[]};
    recipes.iter().filter(move |recipe| Some(recipe.craft) == craft && !content.bespoke(recipe))
        .filter(move |recipe| {
            let follows = known.binary_search(&recipe.id).is_ok() || content.trade_recipe(recipe);
            if untaught { !follows && i32::from(proficiency.unwrap_or(0)) >= i32::from(recipe.difficulty) + i32::from(content.crafting.work_out_margin) } else { follows }
        })
}

/// The units of each stock a maker lays by for their craft: a stall's worth of the
/// piece that burns most of it, among the recipes they follow for their career's craft.
pub fn craft_stocks(view: &AgentView<'_>, content: &Content) -> [u32; 5] {
    let mut most = [0u32; 5];
    for recipe in craft_recipes(view, content, false) {
        let mut asked = [0u32; 5];
        for &(stock, amount) in &recipe.fuel { asked[stock.index()] += u32::from(amount); }
        for stock in 0..5 { most[stock] = most[stock].max(asked[stock]); }
    }
    most.map(|asked| asked * u32::from(content.crafting.stock_pieces))
}

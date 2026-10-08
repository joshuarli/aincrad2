//! The small pictures beside names. A shape is written once per page as a `<symbol>`, a recipe
//! once as a rule that sets its slot colours, and a mention carries neither: the page's script
//! reads `data-icon` from the entry a mention opens and draws the picture in front of the name.
use std::collections::BTreeSet;
use minijinja::context;
use super::assets::html;
use a2_content::codex::{Icons,Recipe,Rgb};

/// A recipe as a page keeps it: the shape and the material of each slot.
pub(super) type Used=(u16,[Option<u16>;3]);

pub(super) fn used(recipe:Recipe)->Used {(recipe.shape,recipe.slots)}

/// What an entry says of its picture: the shape's name, then each slot's material, 0 for none.
/// The script draws it, and the page's rule for the recipe is selected by the same words.
pub(super) fn key(icons:&Icons,(shape,slots):Used)->String {
    let [a,b,c]=slots.map(|slot|slot.map_or(0,|material|u32::from(material)+1));
    format!("{} {a} {b} {c}",icons.shapes[usize::from(shape)].name)
}

fn hex(rgb:Rgb)->String {format!("#{:02x}{:02x}{:02x}",rgb[0],rgb[1],rgb[2])}

/// Every shape the page uses as a symbol, and a rule for each recipe it uses. Empty when nothing is used.
pub(super) fn defs(assets:&super::Assets,icons:&Icons,used:&BTreeSet<Used>)->String {
    if used.is_empty() {return String::new();}
    let shapes:BTreeSet<u16>=used.iter().map(|(shape,_)|*shape).collect();
    let shapes=shapes.into_iter().map(|shape| {
        let shape=&icons.shapes[usize::from(shape)];
        context! {name=>shape.name.clone(),view=>shape.view,markup=>html(shape.markup.clone())}
    }).collect::<Vec<_>>();
    let recipes=used.iter().map(|&recipe| {
        let slots="abc".chars().zip(recipe.1).filter_map(|(slot,material)|material.map(|material| {
            let material=&icons.materials[usize::from(material)];
            context! {slot=>slot.to_string(),base=>hex(material.base),shade=>hex(material.shade),light=>hex(material.light)}
        })).collect::<Vec<_>>();
        context! {key=>key(icons,recipe),slots}
    }).collect::<Vec<_>>();
    assets.render("icon-defs.html",context! {shapes,recipes,ink=>hex(icons.ink),plate=>hex(icons.plate)})
}

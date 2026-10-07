//! The small pictures beside names. A shape is written once per page as a `<symbol>`, a recipe
//! once as a rule that sets its slot colours, and a mention carries neither: the page's script
//! reads `data-icon` from the entry a mention opens and draws the picture in front of the name.
use std::collections::BTreeSet;
use std::fmt::Write;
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
pub(super) fn defs(icons:&Icons,used:&BTreeSet<Used>)->String {
    if used.is_empty() {return String::new();}
    let shapes:BTreeSet<u16>=used.iter().map(|(shape,_)|*shape).collect();
    let mut out=String::from("<svg class=\"ic-defs\" width=\"0\" height=\"0\" aria-hidden=\"true\">");
    for shape in shapes {
        let shape=&icons.shapes[usize::from(shape)];
        write!(out,"<symbol id=\"i-{}\" viewBox=\"0 0 {} {}\">{}</symbol>",shape.name,shape.view,shape.view,shape.markup).expect("string write");
    }
    out.push_str("</svg><style>");
    write!(out,":root{{--ic-ink:{};--ic-plate:{}}}",hex(icons.ink),hex(icons.plate)).expect("string write");
    for &recipe in used {
        write!(out,"[data-i=\"{}\"]{{",key(icons,recipe)).expect("string write");
        for (slot,material) in "abc".chars().zip(recipe.1) {
            let Some(material)=material else {continue;};
            let material=&icons.materials[usize::from(material)];
            write!(out,"--{slot}:{};--{slot}-shade:{};--{slot}-light:{};",hex(material.base),hex(material.shade),hex(material.light)).expect("string write");
        }
        out.push('}');
    }
    out.push_str("</style>");
    out
}

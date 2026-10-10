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

/// A shape's path data with every number rounded to a whole one. Shapes are drawn on a 240
/// square and shown a tenth of that size, where a half unit is far below a pixel, and their
/// authored decimals are most of the bytes the page spends on pictures.
fn whole_numbers(markup:&str)->String {
    const OPEN:&str=" d=\"";
    let mut out=String::with_capacity(markup.len());
    let mut rest=markup;
    while let Some(at)=rest.find(OPEN) {
        let start=at+OPEN.len();
        let Some(length)=rest[start..].find('"') else {break;};
        out.push_str(&rest[..start]);
        let hatching=rest[..at].ends_with("class=\"h\"");
        let mark=out.len();
        let mut number=String::new();
        let flush=|number:&mut String,out:&mut String| {
            if number.is_empty() {return;}
            // Rounded half away from zero on the first decimal, with no float in between.
            let (negative,digits)=match number.strip_prefix('-') {Some(digits)=>(true,digits),None=>(false,number.as_str())};
            let (whole,fraction)=digits.split_once('.').unwrap_or((digits,""));
            let mut whole:i64=if whole.is_empty() {0} else {whole.parse().expect("path data holds numbers")};
            if fraction.starts_with(|digit:char|digit>='5') {whole+=1;}
            if negative&&whole!=0 {out.push('-');}
            out.push_str(&whole.to_string());number.clear();
        };
        for letter in rest[start..start+length].chars() {
            let part_of_number=letter.is_ascii_digit()||letter=='.'||(letter=='-'&&number.is_empty());
            if part_of_number {number.push(letter);} else {flush(&mut number,&mut out);out.push(letter);}
        }
        flush(&mut number,&mut out);
        if hatching {let thinned=thinned(&out[mark..]);out.truncate(mark);out.push_str(&thinned);}
        rest=&rest[start+length..];
    }
    out.push_str(rest);
    out
}

/// Hatching reduced to every third stroke, each a straight line between its first and last vertex: strokes are drawn a few units
/// apart and shown a tenth of their size, where a stroke is a point of texture, the bend of one is far below a pixel and the
/// strokes between are most of the bytes the page spends on pictures.
fn thinned(d:&str)->String {
    d.split('M').filter(|stroke|!stroke.is_empty()).enumerate().filter(|(at,_)|at%3==0).map(|(_,stroke)| {
        let points:Vec<&str>=stroke.split('L').collect();
        let (first,last)=(points[0],points[points.len()-1]);
        if points.len()>2 {format!("M{first}L{last}")} else {format!("M{}",points.join("L"))}
    }).collect()
}

/// Every shape the page uses as a symbol, and a rule for each recipe it uses. Empty when nothing is used.
pub(super) fn defs(assets:&super::Assets,icons:&Icons,used:&BTreeSet<Used>)->String {
    if used.is_empty() {return String::new();}
    let shapes:BTreeSet<u16>=used.iter().map(|(shape,_)|*shape).collect();
    let shapes=shapes.into_iter().map(|shape| {
        let shape=&icons.shapes[usize::from(shape)];
        context! {name=>shape.name.clone(),view=>shape.view,markup=>html(whole_numbers(&shape.markup))}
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

#[cfg(test)]
mod tests {
    #[test]
    fn path_numbers_are_rounded_half_away_from_zero() {
        assert_eq!(super::whole_numbers("<path class=\"a\" d=\"M116.4 78.5L-3.5 -0.2l4.99-1\"/><circle cx=\"1.5\"/>"),"<path class=\"a\" d=\"M116 79L-4 0l5-1\"/><circle cx=\"1.5\"/>");
    }
    #[test]
    fn hatching_keeps_every_third_stroke_between_its_ends() {
        assert_eq!(super::whole_numbers("<path class=\"h\" d=\"M0 0L1 1L2 2L3 3L4 4L5 5M9 9L8 8M1 1L2 2M3 3L4 4\"/>"),"<path class=\"h\" d=\"M0 0L5 5M3 3L4 4\"/>");
    }
}

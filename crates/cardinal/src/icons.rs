//! The pictures of the codex pack: the drawings (`icons/shapes/*.svg`), the colours and the
//! recipes that put one to the other. The rules are in docs/ICONS.md; this reads a drawing
//! and refuses what the rules refuse, so that nothing but paths and classes ever reaches a page.

use std::path::Path;
use a2_content::codex::{Rgb, ShapeDef};
use crate::error::{Error, Result};

/// `#rrggbb`.
pub(crate) fn hex(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) { return None; }
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

/// Every drawing under `tree/icons/shapes`, by name. A tree with no such directory has none.
pub(crate) fn read_shapes(tree: &Path) -> Result<Vec<ShapeDef>> {
    let dir = tree.join("icons").join("shapes");
    if !dir.is_dir() { return Ok(Vec::new()); }
    let mut files: Vec<_> = std::fs::read_dir(&dir)?.collect::<std::io::Result<Vec<_>>>()?.into_iter().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|ext| ext == "svg")).collect();
    files.sort();
    let mut shapes = Vec::new();
    for path in files {
        let name = path.file_stem().and_then(|stem| stem.to_str()).ok_or_else(|| Error::new(format!("{}: a drawing is named by its file", path.display())))?.to_owned();
        let text = std::fs::read_to_string(&path)?;
        shapes.push(parse_shape(&name, &text).map_err(|error| Error::new(format!("{}: {error}", path.display())))?);
    }
    Ok(shapes)
}

/// What a class says: the slots it fills (1, 2 or 4), or none for a line.
fn class_slots(class: &str) -> Option<u8> {
    let slot = |letter: char| match letter { 'a' => Some(1), 'b' => Some(2), 'c' => Some(4), _ => None };
    match class {
        "in" | "ink" | "h" | "k" => Some(0),
        _ => {
            let mut chars = class.chars();
            let first = chars.next()?;
            let rest = chars.as_str();
            if first == 'l' { return match rest.len() { 1 => slot(rest.chars().next()?), _ => None }; }
            match rest { "" | "-shade" | "-light" => slot(first), _ => None }
        }
    }
}

pub(crate) fn parse_shape(name: &str, text: &str) -> std::result::Result<ShapeDef, String> {
    if name.is_empty() || !name.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-') { return Err("a drawing is named in lowercase letters, digits and dashes".into()); }
    let open = text.find("<svg").ok_or("no <svg>")?;
    let header_end = text[open..].find('>').ok_or("unclosed <svg>")? + open;
    let header = &text[open..header_end];
    let view = header.split("viewBox=\"").nth(1).and_then(|rest| rest.split('"').next()).ok_or("no viewBox")?;
    let sides: Vec<&str> = view.split_whitespace().collect();
    let view: u16 = match sides[..] { ["0", "0", width, height] if width == height => width.parse().map_err(|_| "viewBox is not a whole square")?, _ => return Err("viewBox is `0 0 N N`".into()) };
    if !(24..=1000).contains(&view) { return Err("viewBox side is 24 to 1000".into()); }
    let close = text.rfind("</svg>").ok_or("no </svg>")?;
    let mut rest = &text[header_end + 1..close];
    let mut slots = 0u8;
    let mut markup = String::new();
    loop {
        rest = rest.trim_start();
        if rest.is_empty() { break; }
        if let Some(after) = rest.strip_prefix("<!--") { rest = after.split_once("-->").ok_or("unclosed comment")?.1; continue; }
        let Some(after) = rest.strip_prefix("<path") else { return Err("a drawing holds only paths".into()) };
        let (attributes, after) = after.split_once("/>").ok_or("a path closes with />")?;
        rest = after;
        let (mut class, mut d) = (None, None);
        let mut attributes = attributes.trim();
        while !attributes.is_empty() {
            let (key, after) = attributes.split_once("=\"").ok_or("attributes are name=\"value\"")?;
            let (value, after) = after.split_once('"').ok_or("unclosed attribute")?;
            match key.trim() { "class" => class = Some(value), "d" => d = Some(value), other => return Err(format!("a path has a class and a path only, not `{other}`: a drawing names no colour")) }
            attributes = after.trim_start();
        }
        let (class, d) = (class.ok_or("a path has a class")?, d.ok_or("a path has a d")?);
        let tokens: Vec<&str> = class.split_whitespace().collect();
        if tokens.is_empty() { return Err("a path has a class".into()); }
        for token in &tokens { slots |= class_slots(token).ok_or_else(|| format!("unknown class `{token}`"))?; }
        if tokens.contains(&"in") && !tokens.iter().any(|token| token.len() == 1 && class_slots(token).is_some_and(|bits| bits != 0)) { return Err("`in` goes with a slot's base class".into()); }
        if d.is_empty() || !d.bytes().all(|byte| b"MLHVCQZ0123456789.- ,".contains(&byte)) { return Err("a path is absolute commands M L H V C Q Z and numbers".into()); }
        markup.push_str(&format!("<path class=\"{class}\" d=\"{d}\"/>"));
    }
    if slots == 0 { return Err("a drawing fills at least one slot".into()); }
    Ok(ShapeDef { name: name.to_owned(), view, slots, markup })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 240 240\">\n<!-- a: body  b: band -->\n<path class=\"a\" d=\"M30 30L60 30L60 60Z\"/>\n<path class=\"a-shade\" d=\"M30 30L60 60L30 60Z\"/>\n<path class=\"b in\" d=\"M40 40L50 40L50 50Z\"/>\n<path class=\"ink\" d=\"M30 30L60 60\"/>\n<path class=\"la\" d=\"M31 31L33 33\"/>\n</svg>\n";

    #[test]
    fn a_drawing_reads_with_its_slots() {
        let shape = parse_shape("fish", GOOD).unwrap();
        assert_eq!((shape.view, shape.slots), (240, 0b011));
        assert!(shape.markup.contains("class=\"b in\""));
    }

    #[test]
    fn a_drawing_names_no_colour_and_holds_only_paths() {
        assert!(parse_shape("x", &GOOD.replace("class=\"ink\"", "class=\"ink\" stroke=\"red\"")).unwrap_err().contains("names no colour"));
        assert!(parse_shape("x", &GOOD.replace("<path class=\"ink\" d=\"M30 30L60 60\"/>", "<circle cx=\"1\"/>")).unwrap_err().contains("only paths"));
        assert!(parse_shape("x", &GOOD.replace("class=\"ink\"", "class=\"glow\"")).unwrap_err().contains("unknown class"));
        assert!(parse_shape("x", &GOOD.replace("M30 30L60 60", "m30 30l60 60")).unwrap_err().contains("absolute"));
        assert!(parse_shape("X", GOOD).is_err() && parse_shape("x", &GOOD.replace("240 240", "240 100")).is_err());
        assert!(parse_shape("x", "<svg viewBox=\"0 0 240 240\"><path class=\"ink\" d=\"M1 1L2 2\"/></svg>").unwrap_err().contains("slot"));
    }

    #[test]
    fn colours_are_six_hex_digits() {
        assert_eq!(hex("#3a2e26"), Some([0x3a, 0x2e, 0x26]));
        assert_eq!(hex("3a2e26"), None);
        assert_eq!(hex("#3a2e2"), None);
        assert_eq!(hex("#3a2e2g"), None);
    }
}

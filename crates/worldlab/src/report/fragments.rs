use std::collections::BTreeMap;
use hashbrown::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;

#[cfg(test)]
const BANK_START: &str = "<template id=\"report-fragments\">";
#[cfg(test)]
const BANK_END: &str = "</template>";
#[cfg(test)]
const FRAGMENT_START: &str = "<template>";
#[cfg(test)]
const FRAGMENT_END: &str = "</template>";

struct Group {
    first: Range<usize>,
    repeats: Vec<Range<usize>>,
}

struct Candidate {
    markup: Range<usize>,
    occurrences: Vec<Range<usize>>,
}

/// Replaces repeated, identical HTML elements with comment references to inert templates.
/// The browser expands them before the report reads or displays any of its content.
pub(super) fn compact(assets:&super::Assets,html: &str) -> String {
    let bank_overhead=assets.render_inline("fragment-bank.html",&[("fragments","")]).len();
    let fragment_overhead=assets.render_inline("fragment.html",&[("body","")]).len();
    let mut groups: HashMap<(u64, usize), Group> = HashMap::new();
    let mut collisions: HashMap<(u64, usize), Vec<Group>> = HashMap::new();
    collect_elements(html, |range| {
        let key = fingerprint(&html[range.clone()]);
        if let Some(group) = groups.get_mut(&key) {
            if html[group.first.clone()] == html[range.clone()] {
                group.repeats.push(range);
                return;
            }
            let bucket = collisions.entry(key).or_default();
            if let Some(group) = bucket.iter_mut().find(|group| html[group.first.clone()] == html[range.clone()]) {
                group.repeats.push(range);
            } else {
                bucket.push(Group { first: range, repeats: Vec::new() });
            }
        } else {
            groups.insert(key, Group { first: range, repeats: Vec::new() });
        }
    });

    let mut candidates = Vec::new();
    for group in groups.into_values().chain(collisions.into_values().flatten()) {
        if !group.repeats.is_empty() {
            let mut occurrences = Vec::with_capacity(group.repeats.len() + 1);
            occurrences.push(group.first.clone());
            occurrences.extend(group.repeats);
            candidates.push(Candidate { markup: group.first, occurrences });
        }
    }
    candidates.sort_by(|left, right| {
        let left_len = left.markup.end - left.markup.start;
        let right_len = right.markup.end - right.markup.start;
        right_len.cmp(&left_len).then_with(|| html[left.markup.clone()].cmp(&html[right.markup.clone()]))
    });

    let mut occupied = BTreeMap::new();
    let mut selected: Vec<(Range<usize>, usize)> = Vec::new();
    let mut fragments = Vec::new();
    for candidate in candidates {
        let mut free: Vec<_> = candidate.occurrences.into_iter()
            .filter(|range| interval_is_free(&occupied, range))
            .collect();
        free.sort_by_key(|range| range.start);
        if free.len() < 2 { continue; }
        let id = fragments.len();
        let marker_len = marker(assets,id).len();
        let markup_len = candidate.markup.end - candidate.markup.start;
        let savings = (free.len() - 1) * markup_len;
        let bank_cost = if fragments.is_empty() { bank_overhead } else { 0 };
        let cost = free.len() * marker_len + fragment_overhead + bank_cost;
        if savings <= cost { continue; }

        fragments.push(html[candidate.markup].to_owned());
        for range in free {
            occupied.insert(range.start, range.end);
            selected.push((range, id));
        }
    }

    if selected.is_empty() { return html.to_owned(); }
    selected.sort_by_key(|(range, _)| range.start);
    let markers_size: usize = selected.iter().map(|(_, id)| marker(assets,*id).len()).sum();
    let removed_size: usize = selected.iter().map(|(range, _)| range.end - range.start).sum();
    let bank_size = bank_overhead
        + fragments.iter().map(|fragment| fragment_overhead + fragment.len()).sum::<usize>();
    let mut compacted = String::with_capacity(html.len() - removed_size + markers_size + bank_size);
    let mut cursor = 0;
    for (range, id) in selected {
        compacted.push_str(&html[cursor..range.start]);
        compacted.push_str(&marker(assets,id));
        cursor = range.end;
    }
    compacted.push_str(&html[cursor..]);
    let bank = fragment_bank(assets,&fragments);
    if let Some(at) = compacted.rfind("</body>") {
        compacted.insert_str(at, &bank);
    } else {
        compacted.push_str(&bank);
    }
    compacted
}

/// A marker names its fragment in base 36, which is a character shorter than decimal for
/// a page with tens of thousands of fragments, and each marker is stored wherever one stands.
fn marker(assets:&super::Assets,id: usize) -> String {
    let mut digits=Vec::new();
    let mut rest=id;
    loop {
        digits.push(char::from_digit(u32::try_from(rest%36).expect("a digit fits"),36).expect("a base 36 digit"));
        rest/=36;
        if rest==0 {break;}
    }
    let name:String=digits.into_iter().rev().collect();
    assets.render_inline("fragment-marker.html",&[("id",&name)])
}

fn fragment_bank(assets:&super::Assets,fragments: &[String]) -> String {
    let fragments=fragments.iter().map(|fragment|assets.render_inline("fragment.html",&[("body",fragment)])).collect::<String>();
    assets.render_inline("fragment-bank.html",&[("fragments",&fragments)])
}

fn fingerprint(markup: &str) -> (u64, usize) {
    let mut hasher = DefaultHasher::new();
    markup.hash(&mut hasher);
    (hasher.finish(), markup.len())
}

fn interval_is_free(occupied: &BTreeMap<usize, usize>, range: &Range<usize>) -> bool {
    if occupied.range(..=range.start).next_back().is_some_and(|(_, end)| *end > range.start) { return false; }
    !occupied.range(range.start..).next().is_some_and(|(start, _)| *start < range.end)
}

fn collect_elements(html: &str, mut visit: impl FnMut(Range<usize>)) {
    let bytes = html.as_bytes();
    let mut stack: Vec<(&str, usize)> = Vec::new();
    let mut cursor = 0;
    while let Some(relative) = html[cursor..].find('<') {
        let start = cursor + relative;
        if bytes.get(start..start + 4) == Some(b"<!--") {
            cursor = html[start + 4..].find("-->").map_or(html.len(), |end| start + 4 + end + 3);
            continue;
        }
        let Some(end) = tag_end(bytes, start + 1) else { break; };
        let mut name_start = start + 1;
        let closing = bytes.get(name_start) == Some(&b'/');
        if closing { name_start += 1; }
        while bytes.get(name_start).is_some_and(u8::is_ascii_whitespace) { name_start += 1; }
        if !bytes.get(name_start).is_some_and(u8::is_ascii_alphabetic) {
            cursor = end + 1;
            continue;
        }
        let mut name_end = name_start + 1;
        while bytes.get(name_end).is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'-' || *byte == b':') { name_end += 1; }
        let name = &html[name_start..name_end];
        if closing {
            if let Some(index) = stack.iter().rposition(|(open, _)| *open == name) {
                let (_, element_start) = stack[index];
                stack.truncate(index);
                // A fragment's template is parsed as HTML, which does not honour `/>` and would nest
                // what follows a `<circle/>` inside it; so a drawing is shared whole or not at all.
                let in_drawing = stack.iter().any(|(open, _)| *open == "svg");
                if !in_drawing && !matches!(name, "html" | "head" | "body" | "script" | "style" | "title" | "textarea") {
                    visit(element_start..end + 1);
                }
            }
            cursor = end + 1;
        } else if is_void(name) || bytes[start + 1..end].iter().rfind(|byte| !byte.is_ascii_whitespace()).is_some_and(|byte| *byte == b'/') {
            cursor = end + 1;
        } else {
            stack.push((name, start));
            cursor = end + 1;
            if matches!(name, "script" | "style" | "title" | "textarea") {
                let close = format!("</{name}");
                cursor = html[cursor..].find(&close).map_or(html.len(), |relative| cursor + relative);
            }
        }
    }
}

fn tag_end(bytes: &[u8], mut cursor: usize) -> Option<usize> {
    let mut quote = None;
    while let Some(&byte) = bytes.get(cursor) {
        match (quote, byte) {
            (Some(delimiter), byte) if delimiter == byte => quote = None,
            (None, b'\'' | b'"') => quote = Some(byte),
            (None, b'>') => return Some(cursor),
            _ => {}
        }
        cursor += 1;
    }
    None
}

fn is_void(name: &str) -> bool {
    matches!(name, "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta" | "param" | "source" | "track" | "wbr")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_subtrees_compact_and_expand_without_changing_the_source_bytes() {
        let source = "<!doctype html><html><body><section><p class=\"x\">same &amp; exact passage repeated three times so the fragment pays for its template bank</p><p class=\"x\">same &amp; exact passage repeated three times so the fragment pays for its template bank</p><p class=\"x\">same &amp; exact passage repeated three times so the fragment pays for its template bank</p></section><script>const x = '<div>not markup</div>';</script></body></html>";
        let compacted = compact(super::super::Assets::built_in(),source);
        assert!(compacted.len() < source.len());
        assert_eq!(expand_for_test(&compacted), source);
    }

    /// A fragment's template is parsed as HTML, where `<circle/>` does not close itself, so a
    /// drawing's `<a><circle/><text>` would come back as a circle holding its label, which
    /// does not draw. Nothing inside a drawing is shared; a whole drawing may be.
    #[test]
    fn nothing_inside_a_drawing_becomes_a_fragment() {
        let node=format!("<a class=\"node\" data-ref=\"p1\"><circle cx=\"1\" cy=\"2\" r=\"5\"/><text x=\"3\" y=\"4\">{}</text></a>","a long enough name to pay for a template ".repeat(3));
        let drawings:String=(1..=3).map(|size|format!("<figure><svg viewBox=\"0 0 {size} {size}\">{node}</svg></figure>")).collect();
        let whole=format!("<svg viewBox=\"0 0 9 9\">{node}<path d=\"M0 0\"/></svg>");
        let source=format!("<body>{drawings}<p class=\"a\">{whole}</p><p class=\"b\">{whole}</p></body>");
        let compacted=compact(super::super::Assets::built_in(),&source);
        assert_eq!(expand_for_test(&compacted),source);
        let page=&compacted[..compacted.find(BANK_START).expect("the whole drawing is shared")];
        assert!(page.split("<svg").skip(1).all(|drawing|!drawing.split("</svg>").next().unwrap().contains("<!--f")),"a node inside a drawing stays where it is drawn: {page}");
        assert!(page.contains("<p class=\"a\"><!--f")&&page.contains("<p class=\"b\"><!--f"),"a whole drawing repeated is shared: {page}");
    }

    #[test]
    fn equal_sized_fragment_banks_follow_markup_order() {
        let a=format!("<p>{}</p>","a".repeat(120));
        let b=format!("<p>{}</p>","b".repeat(120));
        let source=format!("<body>{b}{a}{b}{a}{b}{a}</body>");
        let expected=format!("<body><!--f1--><!--f0--><!--f1--><!--f0--><!--f1--><!--f0-->{BANK_START}{FRAGMENT_START}{a}{FRAGMENT_END}{FRAGMENT_START}{b}{FRAGMENT_END}{BANK_END}</body>");
        for _ in 0..4 {
            let compacted=compact(super::super::Assets::built_in(),&source);
            assert_eq!(compacted,expected);
            assert_eq!(expand_for_test(&compacted),source);
        }
    }

    fn expand_for_test(html: &str) -> String { super::expand_for_test(html) }
}

#[cfg(test)]
pub(super) fn expand_for_test(html: &str) -> String {
    let bank_at = html.find(BANK_START).expect("fragment bank starts");
    let content_start = bank_at + BANK_START.len();
    let bank_end = matching_bank_end(html, content_start);
    let mut fragments = Vec::new();
    let mut cursor = content_start;
    while cursor < bank_end {
        let start = html[cursor..bank_end].find(FRAGMENT_START).map(|relative| cursor + relative)
            .expect("fragment definition starts");
        let body_start = start + FRAGMENT_START.len();
        let end = html[body_start..bank_end].find(FRAGMENT_END).map(|relative| body_start + relative)
            .expect("fragment definition ends");
        fragments.push(&html[body_start..end]);
        cursor = end + FRAGMENT_END.len();
    }

    let mut output = String::with_capacity(html.len());
    let mut cursor = 0;
    while cursor < bank_at {
        let Some(relative) = html[cursor..bank_at].find("<!--f") else { break; };
        let start = cursor + relative;
        let id_start = start + 5;
        let marker_end = id_start + html[id_start..bank_at].find("-->").expect("marker ends");
        let id: usize = usize::from_str_radix(&html[id_start..marker_end],36).expect("marker id is base 36");
        output.push_str(&html[cursor..start]);
        output.push_str(fragments[id]);
        cursor = marker_end + 3;
    }
    output.push_str(&html[cursor..bank_at]);
    output.push_str(&html[bank_end + BANK_END.len()..]);
    super::anchors::restore(&output)
}

#[cfg(test)]
fn matching_bank_end(html: &str, mut cursor: usize) -> usize {
    let mut depth = 1;
    while cursor < html.len() {
        let open = html[cursor..].find("<template").map(|relative| cursor + relative);
        let close = html[cursor..].find(FRAGMENT_END).map(|relative| cursor + relative);
        match (open, close) {
            (Some(open), Some(close)) if open < close => {
                depth += 1;
                cursor = open + FRAGMENT_START.len();
            }
            (_, Some(close)) => {
                depth -= 1;
                if depth == 0 { return close; }
                cursor = close + FRAGMENT_END.len();
            }
            _ => panic!("fragment bank is closed"),
        }
    }
    panic!("fragment bank is closed")
}

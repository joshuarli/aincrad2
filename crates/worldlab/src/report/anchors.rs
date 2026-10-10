//! Shorter anchors. A mention names the entry it opens by a key whose first letter says
//! what kind of thing it is, and the anchor then spells out the class and kind that follow
//! from that letter. Tens of thousands of mentions say it again; here the page is told once
//! and the script puts the two attributes back before anything reads them.

/// What a key's first letter says: the anchor class and the kind of thing.
const KINDS:&[(char,&str,&str)]=&[
    ('p',"ref","player"),('l',"ref","location"),('b',"ref","boss"),('m',"ref","monster"),
    ('k',"ref","item"),('g',"ref","item"),('s',"ref","item"),
    ('e',"chip","battle"),('w',"chip work","work"),('x',"chip outing","expedition"),
    ('u',"ref","group"),('c',"ref","group"),('h',"ref","group"),('r',"ref","group"),
    ('y',"why","why"),('d',"ref","death"),('f',"ref","fact"),
    ('q',"ref","record"),('a',"ref","record"),('n',"ref","record"),('t',"ref","record"),('o',"ref","record"),
];

/// The class and kind a key implies, where it implies any. Keys of terms and the floor guide
/// are not of this shape, and their anchors keep what they say.
fn implied(key:&str)->Option<(&'static str,&'static str)> {
    let mut letters=key.chars();
    let first=letters.next()?;
    if !letters.next()?.is_ascii_digit() {return None;}
    KINDS.iter().find(|(letter,..)|*letter==first).map(|(_,class,kind)|(*class,*kind))
}

/// The table the script reads, as JSON: letter to class and kind.
pub(super) fn table()->String {
    format!("{{{}}}",KINDS.iter().map(|(letter,class,kind)|format!("\"{letter}\":[\"{class}\",\"{kind}\"]")).collect::<Vec<_>>().join(","))
}

/// `html` with every anchor whose class and kind follow from its key left to say only the key.
pub(super) fn shorten(html:&str)->String {
    const OPEN:&str="<a class=\"";
    let mut out=String::with_capacity(html.len());
    let mut rest=html;
    while let Some(at)=rest.find(OPEN) {
        out.push_str(&rest[..at]);
        let tail=&rest[at..];
        match spelled(tail) {
            Some((consumed,key)) if consumed>0 => {
                out.push_str("<a data-ref=\"");out.push_str(key);out.push('"');
                rest=&tail[consumed..];
            },
            _ => {out.push_str(OPEN);rest=&tail[OPEN.len()..];},
        }
    }
    out.push_str(rest);
    out
}

/// For an anchor that begins `tail` and spells out exactly what its key implies, how much of
/// it to replace and the key.
fn spelled(tail:&str)->Option<(usize,&str)> {
    let after_class=tail.strip_prefix("<a class=\"")?;
    let (class,after)=after_class.split_once('"')?;
    let after_ref=after.strip_prefix(" data-ref=\"")?;
    let (key,after)=after_ref.split_once('"')?;
    let after_kind=after.strip_prefix(" data-kind=\"")?;
    let (kind,_)=after_kind.split_once('"')?;
    let (implied_class,implied_kind)=implied(key)?;
    if class!=implied_class||kind!=implied_kind {return None;}
    // The anchor goes on after its kind; what is replaced is everything up to there.
    let consumed=tail.len()-after_kind.len()+kind.len()+1;
    Some((consumed,key))
}

/// What the page's script does: every anchor that names only its key gets its class and kind back.
#[cfg(test)]
pub(super) fn restore(html:&str)->String {
    const OPEN:&str="<a data-ref=\"";
    let mut out=String::with_capacity(html.len());
    let mut rest=html;
    while let Some(at)=rest.find(OPEN) {
        out.push_str(&rest[..at]);
        let tail=&rest[at+OPEN.len()..];
        let key=tail.split('"').next().expect("an anchor's key ends");
        match implied(key) {
            Some((class,kind))=>out.push_str(&format!("<a class=\"{class}\" data-ref=\"{key}\" data-kind=\"{kind}\"")),
            None=>out.push_str(&format!("<a data-ref=\"{key}\"")),
        }
        rest=&tail[key.len()+1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_anchor_that_says_only_what_its_key_implies_is_shortened() {
        let page="x<a class=\"ref\" data-ref=\"p3\" data-kind=\"player\" data-tier=\"2\">Ren</a> <a class=\"chip work\" data-ref=\"w9\" data-kind=\"work\">a</a>";
        assert_eq!(shorten(page),"x<a data-ref=\"p3\" data-tier=\"2\">Ren</a> <a data-ref=\"w9\">a</a>");
    }
    #[test]
    fn restoring_undoes_shortening() {
        let page="<a class=\"ref\" data-ref=\"p3\" data-kind=\"player\" data-tier=\"2\">Ren</a><a class=\"chip outing\" data-ref=\"x9\" data-kind=\"expedition\">a</a><a class=\"ref\" data-ref=\"directory-floor\" data-kind=\"directory\">y</a>";
        assert_eq!(restore(&shorten(page)),page);
    }
    #[test]
    fn an_anchor_that_differs_from_its_key_keeps_what_it_says() {
        let odd="<a class=\"ref\" data-ref=\"p3\" data-kind=\"record\">x</a><a class=\"ref\" data-ref=\"directory-floor\" data-kind=\"directory\">y</a><a class=\"tl-mark\" data-ref=\"p3\" data-kind=\"player\">z</a>";
        assert_eq!(shorten(odd),odd);
    }
}

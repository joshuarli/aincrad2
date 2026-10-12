//! The page's redundancy policy, applied to the finished markup of a sheet or a panel.
//!
//! A mention links its target wherever it is written, because a sentence is written without
//! knowing what the line around it already linked. This pass reads the markup as a person
//! reads it, in cards, and keeps a page from saying the same thing twice:
//!
//! - inside one card (a paragraph, a list item, a table row, a definition, or a row of a list that
//!   sits in one) a target is linked
//!   once; a later mention is the same words in the same styling and opens nothing;
//! - what a heading links is not linked again in the lines it heads, and a sheet does not link
//!   its own subject;
//! - a term's tooltip is offered on its first mention in a card only;
//! - a chip (the small label that opens a fight, an outing or a work) is shown once to a
//!   section, or once to a whole sheet, and not at all when its label only repeats the words of
//!   the line it follows or of the heading over it;
//! - a row of facts is left out when it only says again what the sheet's opening line says or what an earlier row said.
//!
//! Drawings are left as they are: a mark in a figure is not a mention.
use hashbrown::HashSet;

/// Elements that start a new line of reading. A link's card is the outermost of the card
/// elements around it, or else the line it stands in.
const BLOCK_TAGS:&[&str]=&["p","li","tr","h1","h2","h3","h4","h5","h6","dt","dd","div","section","article","header","main","ul","ol","table","dl","figure","figcaption","blockquote","template","aside","caption","thead","tbody","nav","footer"];
const CARD_TAGS:&[&str]=&["li","tr","p","dd","dt"];
const VOID_TAGS:&[&str]=&["br","hr","img","input","meta","link","wbr","col","source"];
const HEADING_TAGS:&[&str]=&["h1","h2","h3","h4","h5","h6"];
const SECTION_TAGS:&[&str]=&["section","article"];

/// How far a chip's claim reaches: a panel is told in sections under its headings, and a sheet
/// is one place a chip is shown once.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ChipReach {Section,Sheet}

/// What the pass knows about the markup it is given.
pub(super) struct Policy<'a> {
    /// The key of the sheet being written, which its own body does not link.
    pub(super) subject:Option<&'a str>,
    pub(super) chips:ChipReach,
}

/// An open element. `closes_as` is how its closing tag is written where its opening was
/// rewritten; `wrapper` is where the output stood before a chip wrapper opened and after its opening tag; `chip` is the
/// output position and target of a chip whose label is still being read.
struct Open {tag:String,block:bool,closes_as:Option<&'static str>,wrapper:Option<(usize,usize)>,chip:Option<(usize,String)>,
    /// Whether it is a sheet's opening line, a grid of facts, or a row of one, with the output position that row began at.
    lede:bool,facts:bool,row:Option<usize>,
    /// Whether it is a row of a list: a card of its own wherever it stands.
    list_row:bool,
    /// Whether it is the heading line of a sheet's section, which stays even when every line under it is left out.
    section_head:bool,
    /// Whether it is a sheet's section, the element that heading is the first child of.
    sheet_section:bool}

/// What a row of facts says so far: its words, and what it links.
#[derive(Default)]
struct Row {label:String,text:String,keys:Vec<String>}

/// Letters and digits of `text`, lower case, in words one space apart.
fn normal(text:&str)->String {
    let mut out=String::with_capacity(text.len());let mut gap=true;
    for letter in text.chars() {
        if letter.is_alphanumeric() {out.extend(letter.to_lowercase());gap=false;} else if !gap {out.push(' ');gap=true;}
    }
    if out.ends_with(' ') {out.pop();}
    out
}

/// The words of marked-up text. Most runs hold no entity, and those are read as they stand.
fn unescape(text:&str)->std::borrow::Cow<'_,str> {
    if !text.contains('&') {return std::borrow::Cow::Borrowed(text);}
    std::borrow::Cow::Owned(text.replace("&amp;","&").replace("&lt;","<").replace("&gt;",">").replace("&quot;","\"").replace("&#x27;","'").replace("&#39;","'").replace("&nbsp;"," "))
}

/// Whether `label`, a run of whole words, stands in `text` (both already normal).
fn says(text:&str,label:&str)->bool {
    !label.is_empty()&&format!(" {text} ").contains(&format!(" {label} "))
}

/// Where the tag that starts at `from` (just past its `<`) ends: the index of its closing `>`,
/// skipping quoted attribute values.
fn tag_end(html:&str,from:usize)->Option<usize> {
    let bytes=html.as_bytes();let mut at=from;let mut quote=None;
    while at<bytes.len() {
        match (quote,bytes[at]) {
            (None,b'>')=>return Some(at),
            (None,b'"'|b'\'')=>quote=Some(bytes[at]),
            (Some(open),byte) if byte==open=>quote=None,
            _=>{},
        }
        at+=1;
    }
    None
}

/// One attribute of a start tag: its name, its value, and the span of the tag text it occupies.
struct Attribute<'t> {name:&'t str,value:&'t str,span:std::ops::Range<usize>}

fn attributes(tag:&str)->Vec<Attribute<'_>> {
    let mut found=Vec::new();let bytes=tag.as_bytes();let mut at=0;
    while at<bytes.len() {
        while at<bytes.len()&&(bytes[at].is_ascii_whitespace()||bytes[at]==b'/') {at+=1;}
        let start=at;
        while at<bytes.len()&&!bytes[at].is_ascii_whitespace()&&bytes[at]!=b'='&&bytes[at]!=b'/' {at+=1;}
        if start==at {break;}
        let name=&tag[start..at];
        while at<bytes.len()&&bytes[at].is_ascii_whitespace() {at+=1;}
        if at<bytes.len()&&bytes[at]==b'=' {
            at+=1;
            while at<bytes.len()&&bytes[at].is_ascii_whitespace() {at+=1;}
            let value=if at<bytes.len()&&(bytes[at]==b'"'||bytes[at]==b'\'') {
                let quote=bytes[at];at+=1;let from=at;
                while at<bytes.len()&&bytes[at]!=quote {at+=1;}
                let value=&tag[from..at.min(bytes.len())];at=(at+1).min(bytes.len());value
            } else {
                let from=at;
                while at<bytes.len()&&!bytes[at].is_ascii_whitespace() {at+=1;}
                &tag[from..at]
            };
            found.push(Attribute {name,value,span:start..at});
        } else {found.push(Attribute {name,value:"",span:start..at});}
    }
    found
}

/// The start tag of a span that stands where a link stood: the link's attributes but for the
/// ones that made it open something. A mention keeps its look under the extra class `quiet`;
/// a term, whose look is its tooltip's, keeps nothing. A mention keeps who it was of as `data-of`, which is all the
/// page's script needs to dress it with where that person stands in the tab it is read in.
fn inert(rest:&str,attrs:&[Attribute<'_>],mention:bool)->String {
    let mut out=String::from("<span");
    let mut classed=false;
    for attr in attrs {
        match attr.name {
            "data-ref" if mention=>{out.push_str(&format!(" data-of=\"{}\"",attr.value));},
            "data-ref"|"data-term"|"data-note"|"data-reveal"|"tabindex"|"href"=>{},
            "class"=>{out.push_str(&format!(" class=\"{} quiet\"",attr.value));classed=true;},
            _ if !mention&&attr.name.starts_with("data-")=>{},
            _=>{out.push(' ');out.push_str(&rest[attr.span.clone()]);},
        }
    }
    if !classed {out.push_str(" class=\"quiet\"");}
    out.push('>');out
}

/// The markup with its repeated links, chips and tooltips taken out (see the module).
pub(super) fn apply(html:&str,policy:&Policy<'_>)->String {
    let mut out=String::with_capacity(html.len());
    let mut stack=Vec::<Open>::new();
    let mut card_depth=0usize;
    // What this card has linked so far, and the words it has said.
    let mut seen=HashSet::<String>::new();
    let mut said=String::new();
    // What the headings over the lines linked, seen again by every line they head.
    let mut heading_links=Vec::<String>::new();
    let (mut in_heading,mut heading_said,mut heading_normal)=(false,String::new(),String::new());
    let mut shown_chips=HashSet::<String>::new();
    // What the opening line and the rows so far said and linked, which a later row need not say again.
    let (mut lede_said,mut lede_keys)=(String::new(),HashSet::<String>::new());
    let (mut earlier_rows,mut earlier_keys)=(HashSet::<(String,String)>::new(),HashSet::<String>::new());
    let mut row=None::<Row>;
    // The last heading written, where it began and ended, and whether the pass took something out under it.
    let mut heading_at:Option<(usize,usize,bool)>=None;let mut heading_started:Option<usize>=None;
    let mut chip_label=String::new();
    let (mut svg_depth,mut skipping)=(0usize,0usize);
    let mut at=0;
    let bytes=html.as_bytes();
    macro_rules! new_card {() => {{
        seen.clear();seen.extend(heading_links.iter().cloned());
        if let Some(subject)=policy.subject {seen.insert(subject.to_owned());}
        said.clear();
    }}}
    // A heading whose lines were all left out has nothing to head.
    macro_rules! retract_emptied_heading {() => {{
        if let Some((start,end,taken))=heading_at.take() {
            if taken&&out.len()>=end&&plain_is_empty(&out[end..])&&balanced(&out[end..]) {out.truncate(start);}
        }
    }}}
    new_card!();
    while at<bytes.len() {
        if bytes[at]!=b'<' {
            let end=html[at..].find('<').map_or(bytes.len(),|end|at+end);
            let run=&html[at..end];
            out.push_str(run);
            if skipping==0&&svg_depth==0 {
                let words=unescape(run);
                if stack.iter().any(|open|open.chip.is_some()) {chip_label.push_str(&words);} else {said.push_str(&words);said.push(' ');}
                if let Some(row)=row.as_mut() {
                    if stack.iter().any(|open|open.tag=="dd") {row.text.push_str(&words);row.text.push(' ');}
                    else if stack.iter().any(|open|open.tag=="dt") {row.label.push_str(&words);row.label.push(' ');}
                }
                if in_heading {heading_said.push_str(&words);heading_said.push(' ');}
            }
            at=end;continue;
        }
        if html[at..].starts_with("<!--") {
            let end=html[at..].find("-->").map_or(bytes.len(),|end|at+end+3);
            out.push_str(&html[at..end]);at=end;continue;
        }
        let Some(end)=tag_end(html,at+1) else {out.push_str(&html[at..]);break;};
        let inside=&html[at+1..end];
        let whole=&html[at..=end];
        at=end+1;
        if let Some(closing)=inside.strip_prefix('/') {
            let name=closing.trim().to_ascii_lowercase();
            if skipping>0 {
                out.push_str(whole);
                if name=="script"||name=="style" {skipping-=1;}
                continue;
            }
            if name=="svg" {svg_depth=svg_depth.saturating_sub(1);}
            let Some(position)=stack.iter().rposition(|open|open.tag==name) else {out.push_str(whole);continue;};
            if SECTION_TAGS.contains(&name.as_str()) {retract_emptied_heading!();}
            while stack.len()>position {
                let open=stack.pop().expect("a frame at the position");
                // Only the element the tag names is written closed; one it implicitly ended was never closed in the source.
                let closing=if stack.len()==position {
                    let closing=match open.closes_as {Some(tag)=>format!("</{tag}>"),None=>whole.to_owned()};
                    out.push_str(&closing);closing.len()
                } else {0};
                if let Some((start,key))=open.chip {
                    let label=normal(&chip_label);chip_label.clear();
                    // A chip is left out when its target is already linked here or shown to the section, or its label says nothing the line over it does not.
                    if seen.contains(&key)||shown_chips.contains(&key)||says(&normal(&said),&label)||says(&heading_normal,&label) {out.truncate(start);if let Some(heading)=heading_at.as_mut() {heading.2=true;}}
                    else {shown_chips.insert(key.clone());seen.insert(key);}
                }
                if let Some((start,content))=open.wrapper&&out.len()>=content+closing&&plain_is_empty(&out[content..out.len()-closing]) {out.truncate(start);if let Some(heading)=heading_at.as_mut() {heading.2=true;}}
                if open.lede&&lede_said.is_empty() {lede_said=normal(&said);lede_keys=seen.clone();}
                if let Some(start)=open.row&&let Some(state)=row.take() {
                    let said_here=normal(&state.text);
                    // A row restates what is said above when its words stand in the opening line or in an earlier row and it links nothing they did not.
                    let label=normal(&state.label);
                    let restates=said_here.len()>=8&&said_here.contains(' ')&&(says(&lede_said,&said_here)||earlier_rows.contains(&(label.clone(),said_here.clone())))&&state.keys.iter().all(|key|lede_keys.contains(key)||earlier_keys.contains(key));
                    if restates {out.truncate(start);if let Some(heading)=heading_at.as_mut() {heading.2=true;}}
                    else {earlier_rows.insert((label,said_here));earlier_keys.extend(state.keys);}
                }
                if open.list_row {new_card!();}
                if open.block {
                    if CARD_TAGS.contains(&open.tag.as_str()) {card_depth=card_depth.saturating_sub(1);if card_depth==0 {new_card!();}}
                    else if card_depth==0 {new_card!();}
                    if HEADING_TAGS.contains(&open.tag.as_str()) {in_heading=false;heading_normal=normal(&heading_said);heading_at=heading_started.take().filter(|_|!open.section_head).map(|start|(start,out.len(),false));}
                    if SECTION_TAGS.contains(&open.tag.as_str()) {heading_links.clear();heading_normal.clear();if policy.chips==ChipReach::Section {shown_chips.clear();}}
                }
            }
            continue;
        }
        let name_end=inside.find(|letter:char|letter.is_ascii_whitespace()||letter=='/').unwrap_or(inside.len());
        let name=inside[..name_end].to_ascii_lowercase();
        if name.is_empty()||!name.starts_with(|letter:char|letter.is_ascii_alphabetic()) {out.push_str(whole);continue;}
        if skipping>0 {out.push_str(whole);if name=="script"||name=="style" {skipping+=1;}continue;}
        if (name=="script"||name=="style")&&!inside.ends_with('/') {skipping=1;out.push_str(whole);continue;}
        if name=="svg" {svg_depth+=1;}
        if name=="br" {out.push_str(whole);said.push(' ');continue;}
        if VOID_TAGS.contains(&name.as_str())||inside.ends_with('/') {out.push_str(whole);continue;}
        let rest=&inside[name_end..];
        let attrs=attributes(rest);
        let class=attrs.iter().find(|attr|attr.name=="class").map_or("",|attr|attr.value);
        let is_block=BLOCK_TAGS.contains(&name.as_str());
        if is_block {
            if SECTION_TAGS.contains(&name.as_str()) {heading_links.clear();heading_normal.clear();if policy.chips==ChipReach::Section {shown_chips.clear();}}
            if HEADING_TAGS.contains(&name.as_str()) {
                // A heading ends the lines it headed: what it links belongs to the lines under it.
                retract_emptied_heading!();
                heading_links.clear();in_heading=true;heading_said.clear();heading_started=Some(out.len());
                if policy.chips==ChipReach::Section {shown_chips.clear();}
            }
            if CARD_TAGS.contains(&name.as_str()) {
                if card_depth==0 {new_card!();}
                card_depth+=1;
            } else if card_depth==0 {new_card!();}
        }
        let mut open=Open {tag:name.clone(),block:is_block,closes_as:None,wrapper:None,chip:None,
            lede:name=="p"&&class.split_whitespace().any(|word|word=="lede"),facts:name=="dl"&&class.split_whitespace().any(|word|word=="facts"),row:None,
            list_row:name=="div"&&class.split_whitespace().any(|word|word=="row"),
            section_head:name=="h2"&&stack.last().is_some_and(|parent|parent.sheet_section),
            sheet_section:name=="section"&&attrs.iter().any(|attr|attr.name=="data-section")};
        // A row of a list is a card of its own, inside whatever card holds the list.
        if open.list_row {new_card!();}
        // A row of a grid of facts: the grid's own children.
        if name=="div"&&stack.last().is_some_and(|parent|parent.facts) {open.row=Some(out.len());row=Some(Row::default());}
        // A mark that carries words of its own (the figures behind a bout, a reading's note) is no repeated mention.
        let own_words=attrs.iter().any(|attr|matches!(attr.name,"data-reveal"|"data-note"));
        let mention=(svg_depth==0&&name=="a"&&!own_words).then(||attrs.iter().find(|attr|attr.name=="data-ref").map(|attr|(false,attr.value))
            .or_else(||attrs.iter().find(|attr|attr.name=="data-term").map(|attr|(true,attr.value)))).flatten();
        if let Some((is_term,key))=mention {
            let classes:Vec<&str>=class.split_whitespace().collect();
            if classes.contains(&"chip") {
                chip_label.clear();
                open.chip=Some((out.len(),key.to_owned()));
            } else if !classes.contains(&"why") {
                if let Some(row)=row.as_mut().filter(|_|stack.iter().any(|open|open.tag=="dd")) {row.keys.push(key.to_owned());}
                if in_heading {heading_links.push(key.to_owned());}
                if !seen.insert(key.to_owned()) {
                    out.push_str(&inert(rest,&attrs,!is_term));
                    open.closes_as=Some("span");
                    stack.push(open);
                    continue;
                }
            }
        }
        if class.split_whitespace().any(|word|word=="fights") {open.wrapper=Some((out.len(),out.len()+whole.len()));}
        out.push_str(whole);
        stack.push(open);
    }
    retract_emptied_heading!();
    out
}

/// Whether every element the markup opens it also closes, and it closes none it did not open.
fn balanced(markup:&str)->bool {
    let mut open=Vec::<&str>::new();let mut at=0;
    while let Some(found)=markup[at..].find('<') {
        let start=at+found;
        let Some(end)=tag_end(markup,start+1) else {return false;};
        let inside=&markup[start+1..end];at=end+1;
        if inside.starts_with('!')||inside.ends_with('/') {continue;}
        if let Some(name)=inside.strip_prefix('/') {
            if open.pop()!=Some(name.trim()) {return false;}
        } else {
            let name=inside.split(|letter:char|letter.is_ascii_whitespace()).next().unwrap_or("");
            if !VOID_TAGS.contains(&name.to_ascii_lowercase().as_str()) {open.push(name);}
        }
    }
    open.is_empty()
}

/// Whether markup holds no words and no mention: nothing a reader would miss.
fn plain_is_empty(markup:&str)->bool {
    if ["<svg","<img","<table","<dl","<ul","<ol"].iter().any(|content|markup.contains(content)) {return false;}
    let mut tag=false;
    for letter in markup.chars() {
        match letter {'<'=>tag=true,'>'=>tag=false,_ if tag=>{},letter if letter.is_whitespace()=>{},_=>return false}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHEET:Policy<'static>=Policy {subject:None,chips:ChipReach::Section};
    fn link(key:&str,label:&str)->String {format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"player\" data-tier=\"2\">{label}</a>")}
    fn inert(label:&str)->String {
        let key=match label {"Argo"=>"p1","Lind"=>"p2",_=>"p3"};
        format!("<span class=\"ref quiet\" data-of=\"{key}\" data-kind=\"player\" data-tier=\"2\">{label}</span>")
    }

    #[test]
    fn a_target_is_linked_once_in_a_card_and_again_in_the_next() {
        let html=format!("<p>{} met {} and {} thanked {}.</p><p>{} left.</p>",link("p1","Argo"),link("p2","Lind"),link("p3","Kibaou"),link("p1","Argo"),link("p1","Argo"));
        let want=format!("<p>{} met {} and {} thanked {}.</p><p>{} left.</p>",link("p1","Argo"),link("p2","Lind"),link("p3","Kibaou"),inert("Argo"),link("p1","Argo"));
        assert_eq!(apply(&html,&SHEET),want);
    }

    #[test]
    fn a_list_item_is_one_card_however_many_lines_it_holds() {
        let html=format!("<ol><li><div>{}</div><p>{} wrote to {}.</p></li><li><div>{}</div></li></ol>",link("p1","Argo"),link("p1","Argo"),link("p2","Lind"),link("p1","Argo"));
        let want=format!("<ol><li><div>{}</div><p>{} wrote to {}.</p></li><li><div>{}</div></li></ol>",link("p1","Argo"),inert("Argo"),link("p2","Lind"),link("p1","Argo"));
        assert_eq!(apply(&html,&SHEET),want);
    }

    #[test]
    fn what_a_heading_links_is_not_linked_in_the_lines_it_heads() {
        let html=format!("<h3>{}</h3><p>{} fought.</p><h3>Other</h3><p>{} fought.</p>",link("p1","Argo"),link("p1","Argo"),link("p1","Argo"));
        let want=format!("<h3>{}</h3><p>{} fought.</p><h3>Other</h3><p>{} fought.</p>",link("p1","Argo"),inert("Argo"),link("p1","Argo"));
        assert_eq!(apply(&html,&SHEET),want);
    }

    #[test]
    fn a_sheet_does_not_link_its_own_subject() {
        let html=format!("<p>{} and {}.</p>",link("p1","Argo"),link("p2","Lind"));
        let want=format!("<p>{} and {}.</p>",inert("Argo"),link("p2","Lind"));
        assert_eq!(apply(&html,&Policy {subject:Some("p1"),chips:ChipReach::Sheet}),want);
    }

    #[test]
    fn a_term_keeps_its_tooltip_on_its_first_mention_in_a_card_only() {
        let term="<a data-term=\"status-3\">staggered</a>";
        let html=format!("<p>{term} then {term}.</p><p>{term}.</p>");
        assert_eq!(apply(&html,&SHEET),format!("<p>{term} then <span class=\"quiet\">staggered</span>.</p><p>{term}.</p>"));
    }

    #[test]
    fn a_mark_with_words_of_its_own_stays_a_link_however_often_it_stands() {
        let mark="<a class=\"wb-mark\" data-ref=\"p1\" data-kind=\"player\" data-reveal=\"Day 3 · a dish\">1</a>";
        let html=format!("<li>{mark}{mark}</li>");
        assert_eq!(apply(&html,&SHEET),html);
    }

    #[test]
    fn a_mark_in_a_drawing_is_not_a_mention() {
        let html=format!("<p>{}</p><svg><a data-ref=\"p1\"><text>Argo</text></a></svg><p>{}</p>",link("p1","Argo"),link("p1","Argo"));
        assert_eq!(apply(&html,&SHEET),html);
    }

    fn chip(key:&str,label:&str)->String {format!("<a class=\"chip outing\" data-ref=\"{key}\" data-kind=\"expedition\">{label}</a>")}

    #[test]
    fn a_chip_is_shown_once_to_a_section() {
        let html=format!("<h3>Day 4</h3><p>One.<span class=\"fights\">{}</span></p><p>Two.<span class=\"fights\">{}</span></p><h3>Day 5</h3><p>Three.<span class=\"fights\">{}</span></p>",chip("x1","Out to the wolves"),chip("x1","Out to the wolves"),chip("x1","Out to the wolves"));
        let want=format!("<h3>Day 4</h3><p>One.<span class=\"fights\">{}</span></p><p>Two.</p><h3>Day 5</h3><p>Three.<span class=\"fights\">{}</span></p>",chip("x1","Out to the wolves"),chip("x1","Out to the wolves"));
        assert_eq!(apply(&html,&SHEET),want);
    }

    #[test]
    fn a_chip_is_shown_once_to_a_sheet_whatever_its_headings() {
        let html=format!("<h3>Life</h3><p>One.{}</p><h3>Notable</h3><p>Two.{}</p>",chip("x1","Out to the wolves"),chip("x1","Out to the wolves"));
        assert_eq!(apply(&html,&Policy {subject:None,chips:ChipReach::Sheet}),format!("<h3>Life</h3><p>One.{}</p><h3>Notable</h3><p>Two.</p>",chip("x1","Out to the wolves")));
    }

    #[test]
    fn a_chip_that_only_repeats_its_sentence_or_its_heading_is_left_out() {
        let html=format!("<h3>Out to the wolves</h3><p>They went out to the wolves at dawn.{}</p><p>They stayed.{}</p>",chip("x1","Out to the wolves"),chip("x2","Raid on the Chamber"));
        assert_eq!(apply(&html,&SHEET),format!("<h3>Out to the wolves</h3><p>They went out to the wolves at dawn.</p><p>They stayed.{}</p>",chip("x2","Raid on the Chamber")));
    }

    #[test]
    fn a_chip_whose_target_the_card_already_links_is_left_out() {
        let html=format!("<li>{} went.{}</li>",link("x1","The outing"),chip("x1","Out"));
        assert_eq!(apply(&html.replace("player","expedition"),&SHEET),html.replace("player","expedition").replace(&chip("x1","Out"),""));
    }

    #[test]
    fn a_heading_whose_chips_were_all_left_out_goes_with_them() {
        let html=format!("<h3>Life</h3><p>One.{}</p><h3>Notable events</h3><span class=\"fights\">{}</span><h3>Kit</h3><p>A sword.</p>",chip("x1","Out to the wolves"),chip("x1","Out to the wolves"));
        assert_eq!(apply(&html,&Policy {subject:None,chips:ChipReach::Sheet}),format!("<h3>Life</h3><p>One.{}</p><h3>Kit</h3><p>A sword.</p>",chip("x1","Out to the wolves")));
        // A heading that still has a line under it stays.
        let html=format!("<h3>Life</h3><p>One.{}</p><h3>Notable events</h3><p>Two.<span class=\"fights\">{}</span></p>",chip("x1","Out to the wolves"),chip("x1","Out to the wolves"));
        assert_eq!(apply(&html,&Policy {subject:None,chips:ChipReach::Sheet}),format!("<h3>Life</h3><p>One.{}</p><h3>Notable events</h3><p>Two.</p>",chip("x1","Out to the wolves")));
    }

    #[test]
    fn a_row_that_only_says_the_opening_line_again_or_an_earlier_row_is_left_out() {
        let row=|label:&str,value:&str|format!("<div><dt>{label}</dt><dd>{value}</dd></div>");
        let lede="<p class=\"lede\">Argo and Lind hunted at West Field 14 times and won 14 fights.</p>";
        let html=format!("{lede}<dl class=\"facts wide\">{}{}{}{}</dl>",row("Where","West Field ×14"),row("Level","level 2"),row("Seen","West Field ×14"),row("Won","14 fights"));
        // The place and the fights won are in the opening line, and the same words under the same label are an earlier row's;
        // a figure the line does not give stays.
        assert_eq!(apply(&html,&SHEET),format!("{lede}<dl class=\"facts wide\">{}</dl>",row("Level","level 2")));
        // The same words under another label are another thing said.
        let html=format!("<dl class=\"facts\">{}{}</dl>",row("Seen","a long day indoors"),row("Kept","a long day indoors"));
        assert_eq!(apply(&html,&SHEET),html);
    }

    #[test]
    fn a_row_that_links_something_the_opening_line_does_not_stays() {
        let lede=format!("<p class=\"lede\">Argo hunted at West Field.</p>");
        let html=format!("{lede}<dl class=\"facts\"><div><dt>Where</dt><dd>{}</dd></div></dl>",link("l7","West Field"));
        assert_eq!(apply(&html,&SHEET),html);
    }

    #[test]
    fn each_row_of_a_list_is_a_card_even_inside_the_definition_that_holds_it() {
        let html=format!("<dl><div><dt>Sold</dt><dd><div class=\"row\">{} to {}</div><div class=\"row\">{} to {}</div></dd></div></dl>",link("p1","Argo"),link("p2","Lind"),link("p1","Argo"),link("p1","Argo"));
        let want=format!("<dl><div><dt>Sold</dt><dd><div class=\"row\">{} to {}</div><div class=\"row\">{} to {}</div></dd></div></dl>",link("p1","Argo"),link("p2","Lind"),link("p1","Argo"),inert("Argo"));
        assert_eq!(apply(&html,&SHEET),want);
    }
}

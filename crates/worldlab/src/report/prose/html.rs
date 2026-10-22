//! The page's markup read back as the lines a person reads. The prose measures judge what the
//! page shows, so they work from the finished markup of each surface rather than from the
//! structures it was made of; a gate cannot be met by changing how the page is drawn.

/// A mention or term link in a line: what it opens and the words it shows.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Link {
    pub target:String,pub label:String,pub in_chip:bool,
    /// The card it stands in: the outermost list item, row, paragraph or definition around it, numbered
    /// in reading order from one; none for a link that stands in no such element.
    pub card:usize,
    /// Whether it stands in a list of effects, which a tooltip carries from its sheet.
    pub effect:bool,
    /// Whether it carries words of its own (the figures behind a mark), so that standing again is no repeat.
    pub own_words:bool,
}

/// A chip: the small label row that follows a line and opens a fight, an outing or a notable work.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Chip {
    pub text:String,pub targets:Vec<String>,
    /// How much of the line's words (`Block::text`, in bytes) stood before the chip.
    pub after:usize,
}

/// One line of a surface: a paragraph, a list item, a table row, or a heading.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Block {
    /// The element that holds it: `p`, `li`, `tr`, `h3` and so on.
    pub tag:String,
    pub class:String,
    /// The text of the day gutter beside the line, kept apart from the sentence.
    pub gutter:String,
    /// The words of the line without its chips.
    pub text:String,
    /// The same words with a mark where a chip ends (`\u{1}`) and where a reasons link stands
    /// (`\u{2}`), so that a paragraph of several told lines can be cut into them.
    pub marked:String,
    pub links:Vec<Link>,
    pub chips:Vec<Chip>,
    /// The words of the heading the line stands under.
    pub under:String,
    /// The tooltip carried by an element of the line, as written.
    pub tips:Vec<String>,
    /// The address of the section the line belongs to.
    pub section:String,
}

/// What the head of a library entry says about it.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct EntryHead {pub key:String,pub title:String,pub eyebrow:String,pub kind:String,pub tip:String,
    /// The key of the sheet it is folded into, where its explanation is kept.
    pub parent:String}

const BLOCK_TAGS:&[&str]=&["p","li","tr","h1","h2","h3","h4","h5","h6","dt","dd","div","section","article","header","main","ul","ol","table","dl","figure","figcaption","blockquote","template","aside","caption","thead","tbody","nav","footer"];
const VOID_TAGS:&[&str]=&["br","hr","img","input","meta","link","wbr","col","source"];
const SKIPPED_TAGS:&[&str]=&["svg","style","script"];

struct Open {tag:String,block:bool,chip:bool,gutter:bool,link:Option<usize>,section:Option<String>,card:usize,effects:bool,row:bool,
    /// What a sheet's section is, where this is the block of one (see `section_label`).
    kind:Option<String>,
    /// Whether this is the heading line of a sheet's section.
    head:bool}

/// The name a sheet section of a given kind goes by in the measures: they read a person's story, ties and nerve under the
/// words that named them before a section was headed by a sentence of its own.
fn section_label(kind:&str)->Option<&'static str> {
    Some(match kind {
        "story"=>"Life story","lifeline"=>"Lifeline","relationships"=>"Relationships","knowledge"=>"Knowledge","noted"=>"Notable events",
        "kit"=>"Kit","character"=>"Character","standing"=>"Standing","work"=>"Work","living"=>"Living","things"=>"Things of note",
        _=>return None,
    })
}

/// Elements that are a card of their own when nothing around them is.
const CARD_TAGS:&[&str]=&["li","tr","p","dd","dt"];

fn section_of(stack:&[Open])->String {stack.iter().rev().find_map(|open|open.section.clone()).unwrap_or_default()}

pub fn decode(text:&str)->String {
    if !text.contains('&') {return text.to_owned();}
    let mut out=String::with_capacity(text.len());let mut rest=text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);rest=&rest[at..];
        let Some(end) = rest.find(';').filter(|end|*end<=10) else {out.push('&');rest=&rest[1..];continue;};
        let entity=&rest[1..end];
        let decoded=match entity {
            "amp"=>Some('&'),"lt"=>Some('<'),"gt"=>Some('>'),"quot"=>Some('"'),"apos"=>Some('\''),"nbsp"=>Some(' '),
            _ if entity.starts_with("#x")||entity.starts_with("#X")=>u32::from_str_radix(&entity[2..],16).ok().and_then(char::from_u32),
            _ if entity.starts_with('#')=>entity[1..].parse::<u32>().ok().and_then(char::from_u32),
            _=>None,
        };
        match decoded {Some(letter)=>{out.push(letter);rest=&rest[end+1..];},None=>{out.push('&');rest=&rest[1..];}}
    }
    out.push_str(rest);out
}

fn attributes(tag:&str)->Vec<(String,String)> {
    // `tag` is the inside of the angle brackets after the element name.
    let mut found=Vec::new();let bytes=tag.as_bytes();let mut at=0;
    while at<bytes.len() {
        while at<bytes.len()&&(bytes[at].is_ascii_whitespace()||bytes[at]==b'/') {at+=1;}
        let start=at;
        while at<bytes.len()&&!bytes[at].is_ascii_whitespace()&&bytes[at]!=b'='&&bytes[at]!=b'/' {at+=1;}
        if start==at {break;}
        let name=tag[start..at].to_ascii_lowercase();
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
            found.push((name,decode(value)));
        } else {found.push((name,String::new()));}
    }
    found
}

fn attribute<'a>(attrs:&'a [(String,String)],name:&str)->Option<&'a str> {attrs.iter().find(|(known,_)|known==name).map(|(_,value)|value.as_str())}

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

/// Whether a link opens the reasons behind a line.
fn is_why(target:&str)->bool {target.strip_prefix('y').is_some_and(|rest|!rest.is_empty()&&rest.bytes().all(|digit|digit.is_ascii_digit()))}

fn squeeze(text:&str)->String {text.split_whitespace().collect::<Vec<_>>().join(" ")}

/// The lines of a piece of markup, in reading order.
pub fn blocks(html:&str)->Vec<Block> {
    let mut out=Vec::<Block>::new();
    let mut stack=Vec::<Open>::new();
    let mut current=Block::default();let mut chip_loose=String::new();let mut chip_links=Vec::<usize>::new();let mut chip_depth=0usize;
    let mut skipping=0usize;let mut after_inline=false;
    let mut at=0;let bytes=html.as_bytes();
    let mut heading=String::new();let mut cards=0usize;
    let flush=|current:&mut Block,out:&mut Vec<Block>,heading:&mut String,section:&str,next_tag:&str,next_class:&str,label:Option<&str>| {
        let text=squeeze(&current.text);current.text=text.trim_end_matches(['|',' ']).to_owned();current.marked=squeeze(&current.marked);current.gutter=squeeze(&current.gutter);
        let keep=!current.text.is_empty()||!current.chips.is_empty()||!current.gutter.is_empty();
        if keep {
            if matches!(current.tag.as_str(),"h1"|"h2"|"h3"|"h4"|"h5"|"h6") {*heading=label.map_or_else(||current.text.clone(),str::to_owned);}
            current.under=heading.clone();current.section=section.to_owned();
            out.push(std::mem::take(current));
        }
        *current=Block {tag:next_tag.to_owned(),class:next_class.to_owned(),..Block::default()};
    };
    while at<bytes.len() {
        if bytes[at]==b'<' {
            if html[at..].starts_with("<!--") {at=html[at..].find("-->").map_or(bytes.len(),|end|at+end+3);continue;}
            let Some(end)=tag_end(html,at+1) else {break;};
            let inside=&html[at+1..end];at=end+1;
            if let Some(closing)=inside.strip_prefix('/') {
                let name=closing.trim().to_ascii_lowercase();
                if skipping>0 {if SKIPPED_TAGS.contains(&name.as_str()) {skipping-=1;}continue;}
                let Some(position)=stack.iter().rposition(|open|open.tag==name) else {continue;};
                after_inline=matches!(name.as_str(),"span"|"small");
                while stack.len()>position {
                    let section=section_of(&stack);
                    let open=stack.pop().expect("a frame at the position");
                    if open.chip {
                        chip_depth=chip_depth.saturating_sub(1);
                        if chip_depth==0 {
                            for index in chip_links.drain(..) {
                                if let Some(link)=current.links.get(index) {current.chips.push(Chip {text:squeeze(&link.label),targets:vec![link.target.clone()],after:current.text.len()});}
                            }
                            current.marked.push('\u{1}');
                            let loose=squeeze(&chip_loose);chip_loose.clear();
                            if !loose.is_empty() {current.chips.push(Chip {text:loose,targets:Vec::new(),after:current.text.len()});}
                        }
                    }
                    if open.block {
                        let parent=stack.iter().rev().find(|frame|frame.block).map(|frame|frame.tag.clone()).unwrap_or_default();
                        // The heading of a sheet's section heads what is under it by what the section is.
                        let label=open.head.then(||stack.iter().rev().find_map(|frame|frame.kind.as_deref()).and_then(section_label)).flatten();
                        flush(&mut current,&mut out,&mut heading,&section,&parent,"",label);
                    }
                }
                continue;
            }
            let name_end=inside.find(|letter:char|letter.is_ascii_whitespace()||letter=='/').unwrap_or(inside.len());
            let name=inside[..name_end].to_ascii_lowercase();
            if name.is_empty()||!name.starts_with(|letter:char|letter.is_ascii_alphabetic()) {continue;}
            if skipping>0 {if SKIPPED_TAGS.contains(&name.as_str()) {skipping+=1;}continue;}
            if SKIPPED_TAGS.contains(&name.as_str()) {if !inside.ends_with('/') {skipping=1;}continue;}
            let attrs=attributes(&inside[name_end..]);
            let class=attribute(&attrs,"class").unwrap_or("").to_owned();
            if name=="br" {current.text.push(' ');current.marked.push(' ');continue;}
            if VOID_TAGS.contains(&name.as_str())||inside.ends_with('/') {continue;}
            let is_block=BLOCK_TAGS.contains(&name.as_str());
            if is_block {let section=section_of(&stack);flush(&mut current,&mut out,&mut heading,&section,&name,&class,None);}
            if name=="i"&&class.split_whitespace().any(|word|word=="band-mark")&&!current.text.is_empty()&&!current.text.ends_with(' ') {current.text.push(' ');current.marked.push(' ');}
            if matches!(name.as_str(),"td"|"th")&&!current.text.is_empty() {current.text.push_str(" | ");current.marked.push_str(" | ");}
            let chip=(name=="span"&&class.split_whitespace().any(|word|word=="fights"))||(name=="a"&&class.split_whitespace().any(|word|word=="chip"));
            let gutter=name=="span"&&class.split_whitespace().any(|word|matches!(word,"day"|"when"));
            let mut link=None;
            if name=="a" {
                let target=attribute(&attrs,"data-ref").or_else(||attribute(&attrs,"data-term")).map(str::to_owned);
                if let Some(target)=target {
                    current.links.push(Link {target:target.clone(),label:String::new(),in_chip:chip_depth>0||chip,card:stack.iter().rev().find(|open|open.row).or_else(||stack.iter().find(|open|open.card>0)).map_or(0,|open|open.card),effect:stack.iter().any(|open|open.effects),own_words:attribute(&attrs,"data-reveal").is_some()||attribute(&attrs,"data-note").is_some()});
                    link=Some(current.links.len()-1);
                    if chip_depth>0||chip {chip_links.push(current.links.len()-1);}
                }
            }
            // Cells of a row that are spans butted against each other read as separate words.
            if matches!(name.as_str(),"span"|"small")&&after_inline&&!current.text.is_empty()&&!current.text.ends_with(' ')&&!current.text.ends_with('|') {current.text.push_str(" | ");current.marked.push_str(" | ");}
            after_inline=false;
            if name!="template" {if let Some(tip)=attribute(&attrs,"data-tip").or_else(||attribute(&attrs,"title")) {current.tips.push(tip.to_owned());}}
            if chip {chip_depth+=1;}
            let section=(name=="section").then(||attribute(&attrs,"id").unwrap_or("").to_owned()).filter(|id|!id.is_empty());
            // A row of a list is a card of its own, inside whatever card holds the list.
            let row=name=="div"&&class.split_whitespace().any(|word|word=="row");
            let card=if row||!stack.iter().any(|open|open.card>0)&&CARD_TAGS.contains(&name.as_str()) {cards+=1;cards} else {0};
            let effects=class.split_whitespace().any(|word|word=="effects");
            let kind=attribute(&attrs,"data-section").map(str::to_owned);
            let head=name=="h2"&&stack.last().is_some_and(|parent|parent.kind.is_some());
            stack.push(Open {tag:name,block:is_block,chip,gutter,link,section,card,effects,row,kind,head});
        } else {
            let end=html[at..].find('<').map_or(bytes.len(),|end|at+end);
            after_inline=false;
            if skipping==0 {
                let text=decode(&html[at..end]);
                let in_gutter=stack.iter().any(|open|open.gutter);
                if chip_depth>0 {
                    match stack.iter().rev().find_map(|open|open.link) {
                        Some(index)=>if let Some(link)=current.links.get_mut(index) {link.label.push_str(&text);},
                        None=>chip_loose.push_str(&text),
                    }
                } else if in_gutter {current.gutter.push_str(&text);}
                else {
                    // A link that opens the reasons behind a line is a button on the page, not a word of it: it cuts the line and says nothing.
                    let why=stack.iter().rev().find_map(|open|open.link).and_then(|index|current.links.get(index)).is_some_and(|link|is_why(&link.target)||link.target.starts_with('d')&&text.trim()=="?");
                    if why {current.marked.push('\u{2}');} else {current.text.push_str(&text);current.marked.push_str(&text);}
                    if let Some(index) = stack.iter().rev().find_map(|open|open.link) {if let Some(link)=current.links.get_mut(index) {link.label.push_str(&text);}}
                }
            }
            at=end;
        }
    }
    let section=section_of(&stack);
    flush(&mut current,&mut out,&mut heading,&section,"","",None);
    out
}

/// The attributes the head of a library entry carries, read from its element.
pub fn entry_head(html:&str)->EntryHead {
    let Some(start)=html.find("<template") else {return EntryHead::default();};
    let Some(end)=tag_end(html,start+1) else {return EntryHead::default();};
    let attrs=attributes(&html[start+"<template".len()..end]);
    let get=|name:&str|attribute(&attrs,name).unwrap_or("").to_owned();
    EntryHead {key:get("data-sheet"),title:get("data-title"),eyebrow:get("data-eyebrow"),kind:get("data-kind"),tip:get("data-tip"),parent:get("data-parent")}
}

/// The told lines of a paragraph, each with whether a chip ended it (an outing opens from the
/// line that tells it) and not a reasons link.
pub fn told_lines(block:&Block)->Vec<(String,bool)> {
    let mut out=Vec::new();let mut current=String::new();
    for letter in block.marked.chars() {
        match letter {
            '\u{1}'|'\u{2}'=>{
                let line=current.trim_matches(['|',' ']).to_owned();
                if !line.is_empty() {out.push((line,letter=='\u{1}'));}
                current.clear();
            },
            _=>current.push(letter),
        }
    }
    let line=current.trim_matches(['|',' ']).to_owned();
    if !line.is_empty() {out.push((line,false));}
    out
}

/// The told lines of a paragraph: it is cut where a reasons link or a chip stands, since each
/// line of a life story is followed by one or the other when it rests on an event.
pub fn lines_of(block:&Block)->Vec<String> {
    block.marked.split(['\u{1}','\u{2}']).map(|part|part.trim_matches(['|',' ']).to_owned()).filter(|part|!part.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_blocks_and_chips_are_kept_apart_from_the_sentence() {
        let found=blocks("<section><h2>Titled</h2><p>Day 3: <a class=\"ref\" data-ref=\"p1\">Kibaou</a> won.<span class=\"fights\"><a data-ref=\"e4\">Raid</a></span></p><ul><li>one</li><li>two &amp; three</li></ul></section>");
        assert_eq!(found.iter().map(|block|block.text.as_str()).collect::<Vec<_>>(),["Titled","Day 3: Kibaou won.","one","two & three"]);
        let line=&found[1];
        assert_eq!(line.links,[Link {target:"p1".into(),label:"Kibaou".into(),in_chip:false,card:1,effect:false,own_words:false},Link {target:"e4".into(),label:"Raid".into(),in_chip:true,card:1,effect:false,own_words:false}]);
        assert_eq!(line.chips,[Chip {text:"Raid".into(),targets:vec!["e4".into()],after:"Day 3: Kibaou won.".len()}]);
        assert_eq!(found[2].under,"Titled");
    }

    #[test]
    fn a_day_gutter_and_table_cells_read_as_one_line() {
        let found=blocks("<table><tr><td><span class=\"day\">Day 4</span></td><td>They met</td><td>at the gate</td></tr></table>");
        assert_eq!(found.len(),1);
        assert_eq!((found[0].gutter.as_str(),found[0].text.as_str()),("Day 4","They met | at the gate"));
    }

    #[test]
    fn a_paragraph_of_told_lines_is_cut_at_its_reasons_links_and_chips() {
        let found=blocks("<p><span class=\"day\">Days 1–4</span>First line. <a data-ref=\"y12\">why</a> Second line, with Kibaou. <span class=\"fights\"><a data-ref=\"x3\">Outing</a></span> Third. <a data-ref=\"y13\">why</a></p>");
        assert_eq!(lines_of(&found[0]),["First line.","Second line, with Kibaou.","Third."]);
        assert!(!found[0].text.contains("why"),"the button is not a word of the line: {}",found[0].text);
    }

    #[test]
    fn a_line_ended_by_a_chip_is_an_outing_line() {
        let found=blocks("<p><span class=\"day\">Days 1–4</span>Went to live. <a data-ref=\"y1\">why</a> Went out with Klein. <span class=\"fights\"><a data-ref=\"x3\">Outing</a></span> Founded a guild.</p>");
        assert_eq!(told_lines(&found[0]),[("Went to live.".to_owned(),false),("Went out with Klein.".to_owned(),true),("Founded a guild.".to_owned(),false)]);
    }

    #[test]
    fn a_library_entry_head_is_read_from_its_element() {
        let head=entry_head("<template data-sheet=\"d3\" data-eyebrow=\"Death\" data-title=\"Lind\" data-kind=\"death\" data-tip=\"Reasons\"><p>x</p></template>");
        assert_eq!(head,EntryHead {key:"d3".into(),title:"Lind".into(),eyebrow:"Death".into(),kind:"death".into(),tip:"Reasons".into(),parent:String::new()});
    }

    #[test]
    fn drawings_and_scripts_have_no_words() {
        let found=blocks("<p>a<svg><title>skip</title><path d=\"M0 0\"/></svg>b <style>p{}</style>c</p>");
        assert_eq!(found[0].text,"ab c");
    }

    #[test]
    fn dues_labels_remain_separate_in_the_reading_text() {
        let found=blocks("<div><i class=\"band-mark dues\"><b>244</b></i><i class=\"band-mark dues\"><b>937</b></i></div>");
        assert_eq!(found[0].text,"244 937");
    }
}

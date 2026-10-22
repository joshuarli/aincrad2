//! The sentence frames the report builds in Rust with `format!`. A frame cannot be rendered by
//! asking the page, since the page holds only the counts a run happened to have, so the source
//! of the report is read: every frame with a count in it is rendered at 0, 1, 2 and many and
//! the result is held to the language lints for numbers and plurals.
use std::path::Path;
use super::lint::{self,Class,Words};
use super::table::{Cell,Grid,Report,Row};

/// The counts a frame is rendered at: none, one, two and a few. A frame that counts money or
/// strength is also rendered at a figure with thousands in it, which a purse and an experience
/// total reach and a handful of marks does not.
const COUNTS:[u64;4]=[0,1,2,7];
const LARGE_COUNT:u64=22957;
const LARGE_THINGS:&[&str]=&["col","xp","hp","exp","damage","coins","points"];

/// One `format!`-family call: where it is, its literal and the arguments after it.
#[derive(Debug,PartialEq,Eq)]
pub struct Frame {pub file:String,pub line:usize,pub literal:String,pub args:Vec<String>}

/// Why a frame renders wrongly: the count it was rendered at and the sentence that came of it.
#[derive(Debug,PartialEq,Eq)]
pub struct Failure {pub count:u64,pub rendered:String}

fn skip_string(chars:&[(usize,char)],mut at:usize)->usize {
    // `at` is the opening quote; the result is the index just past the closing one.
    at+=1;
    while at<chars.len() {
        match chars[at].1 {'\\'=>at+=2,'"'=>return at+1,_=>at+=1}
    }
    chars.len()
}

/// The frames of one source file: a call of `format!`, `write!` or `writeln!` whose first string
/// literal is the frame.
pub fn scan(source:&str,file:&str)->Vec<Frame> {
    let chars:Vec<(usize,char)>=source.char_indices().collect();
    let mut frames=Vec::new();
    let mut at=0;
    while at<chars.len() {
        let rest=&source[chars[at].0..];
        let call=["format!(","writeln!(","write!("].iter().find(|call|rest.starts_with(**call));
        let Some(call)=call else {at+=1;continue;};
        // A call begins at a word boundary.
        if at>0&&(chars[at-1].1.is_alphanumeric()||chars[at-1].1=='_') {at+=1;continue;}
        let line=source[..chars[at].0].matches('\n').count()+1;
        let mut cursor=at+call.chars().count();
        // Depth of brackets inside the call, and the arguments split at the top level.
        let mut depth=1;let mut args=Vec::<String>::new();let mut current=String::new();let mut literal=None::<String>;
        while cursor<chars.len()&&depth>0 {
            let letter=chars[cursor].1;
            match letter {
                '"'=>{
                    let end=skip_string(&chars,cursor);
                    let raw:String=chars[cursor+1..end.saturating_sub(1).max(cursor+1)].iter().map(|(_,letter)|*letter).collect();
                    if literal.is_none() {literal=Some(raw.replace("\\\"","\"").replace("\\\\","\\"));}
                    current.push_str(&chars[cursor..end.min(chars.len())].iter().map(|(_,letter)|*letter).collect::<String>());
                    cursor=end;continue;
                },
                '('|'['|'{'=>{depth+=1;current.push(letter);},
                ')'|']'|'}'=>{depth-=1;if depth>0 {current.push(letter);}},
                ','=>if depth==1 {args.push(current.trim().to_owned());current.clear();} else {current.push(letter);},
                _=>current.push(letter),
            }
            cursor+=1;
        }
        if !current.trim().is_empty() {args.push(current.trim().to_owned());}
        if let Some(literal)=literal {
            // A write! call names its target first; the frame is the first string argument, and the arguments follow it.
            let first=args.iter().position(|arg|arg.starts_with('"')).unwrap_or(0);
            frames.push(Frame {file:file.to_owned(),line,literal,args:args.into_iter().skip(first+1).collect()});
        }
        at+=call.chars().count();
    }
    frames
}

/// One placeholder of a frame: the words around it and the expression that fills it.
struct Hole {at:std::ops::Range<usize>,expression:String,after:String}

fn holes(frame:&Frame)->Vec<Hole> {
    let literal=&frame.literal;let bytes=literal.as_bytes();
    let (mut found,mut position,mut at)=(Vec::new(),0usize,0usize);
    let named:Vec<(&str,&str)>=frame.args.iter().filter_map(|arg|arg.split_once('=').filter(|(name,_)|!name.is_empty()&&name.trim().bytes().all(|byte|byte.is_ascii_alphanumeric()||byte==b'_')&&!arg.contains("==")).map(|(name,expression)|(name.trim(),expression.trim()))).collect();
    let positional:Vec<&str>=frame.args.iter().filter(|arg|!named.iter().any(|(name,_)|arg.starts_with(name)&&arg[name.len()..].trim_start().starts_with('='))).map(String::as_str).collect();
    while at<bytes.len() {
        if bytes[at]==b'{' {
            if bytes.get(at+1)==Some(&b'{') {at+=2;continue;}
            let Some(close)=literal[at..].find('}') else {break;};
            let inside=&literal[at+1..at+close];
            let name=inside.split(':').next().unwrap_or("");
            let expression=if name.is_empty() {let known=positional.get(position).copied().unwrap_or("").to_owned();position+=1;known}
                else if let Ok(index)=name.parse::<usize>() {positional.get(index).copied().unwrap_or("").to_owned()}
                else {named.iter().find(|(known,_)|*known==name).map_or_else(||name.to_owned(),|(_,expression)|(*expression).to_owned())};
            let end=at+close+1;
            found.push(Hole {at:at..end,expression,after:literal[end..].to_owned()});
            at=end;
        } else {at+=1;}
    }
    found
}

/// A placeholder is a count when it stands before a word and what fills it is a size or a number.
fn is_count(hole:&Hole)->bool {
    let expression=hole.expression.trim();
    let last=expression.rsplit(['.',' ']).next().unwrap_or(expression).trim_end_matches("()");
    let counted=expression.ends_with(".len()")||expression.ends_with(".count()")||expression.contains("plural_words(")||["count","total","number","size","alive","dead","deaths","days","hits","times","visitors","wealth","wallet","purse","col","price","fee","cost"].iter().any(|hint|last.contains(hint))||matches!(last,"n"|"len"|"asked"|"done"|"upgraded"|"kept"|"fell");
    let word=hole.after.trim_start_matches(' ').split(|letter:char|!letter.is_alphabetic()&&letter!='\'').next().unwrap_or("");
    hole.after.starts_with(' ')&&!word.is_empty()&&word.chars().next().is_some_and(char::is_lowercase)&&counted
}

/// An expression that already chooses the form by its count or sets digits in groups.
fn is_guarded(expression:&str)->bool {
    ["plural(","plural_words(","grouped(","number_word(","amount_word(","times_word(","if ","match ","pluralise"].iter().any(|guard|expression.contains(guard))
}

/// Renders a frame with one count in its place, every other hole filled neutrally.
fn render(frame:&Frame,holes:&[Hole],target:usize,count:u64)->String {
    let mut out=String::new();let mut at=0;
    for (index,hole) in holes.iter().enumerate() {
        out.push_str(&frame.literal[at..hole.at.start]);
        if index==target {out.push_str(&count.to_string());}
        else if is_count(hole) {out.push_str("5");}
        else {out.push_str("Kibaou");}
        at=hole.at.end;
    }
    out.push_str(&frame.literal[at..]);
    out.replace("{{","{").replace("}}","}")
}

/// A frame is prose when it has words of its own beside its holes.
fn is_prose(frame:&Frame)->bool {frame.literal.split_whitespace().filter(|word|word.len()>=3&&word.chars().all(|letter|letter.is_alphabetic()||letter==','||letter=='.')).count()>=2}

/// Renders every counted hole of a frame at each count, and says the first that reads wrongly.
pub fn judge(frame:&Frame)->Option<Failure> {
    if !is_prose(frame) {return None;}
    let found=holes(frame);
    for (index,hole) in found.iter().enumerate() {
        if !is_count(hole)||is_guarded(&hole.expression) {continue;}
        let word=hole.after.trim_start_matches(' ').split(|letter:char|!letter.is_alphabetic()).next().unwrap_or("");
        let counts:Vec<u64>=COUNTS.iter().copied().chain(LARGE_THINGS.contains(&word).then_some(LARGE_COUNT)).collect();
        for count in counts {
            let rendered=render(frame,&found,index,count);
            if !lint::check(&rendered,&Words::default(),&[Class::Plural],true).is_empty() {return Some(Failure {count,rendered});}
        }
    }
    // An ordinal built by writing "th" after a figure is wrong for 1, 2, 3, 21 and so on.
    if found.iter().any(|hole|(hole.after.starts_with("th ")||hole.after.starts_with("th.")||hole.after=="th")&&!hole.expression.contains("ordinal")) {
        return Some(Failure {count:1,rendered:render(frame,&found,usize::MAX,1)});
    }
    None
}

fn sources(directory:&Path,into:&mut Vec<(String,String)>) {
    let Ok(entries)=std::fs::read_dir(directory) else {return;};
    let mut entries:Vec<_>=entries.filter_map(Result::ok).collect();
    entries.sort_by_key(std::fs::DirEntry::path);
    for entry in entries {
        let path=entry.path();
        if path.is_dir() {
            // The measure's own source says "{}th" and "{} players" in its fixtures.
            if path.file_name().is_some_and(|name|matches!(name.to_str(),Some("prose"|"vendor"|"templates"|"assets"|"tests"))) {continue;}
            sources(&path,into);
        } else if path.extension().is_some_and(|extension|extension=="rs")&&path.file_name().is_some_and(|name|name!="tests.rs") {
            if let Ok(text)=std::fs::read_to_string(&path) {into.push((path.display().to_string(),text));}
        }
    }
}

pub fn measure(report:&mut Report) {
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("report");
    let mut files=Vec::new();
    sources(&root,&mut files);
    let top=Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("report.rs");
    if let Ok(text)=std::fs::read_to_string(&top) {files.push((top.display().to_string(),text));}
    if files.is_empty() {
        report.rows.push(Row::new("frame-pluralisation","Rust sentence frames rendered at counts 0, 1, 2 and many","0 wrong").value("all",Cell::text("the source of the report is not on this machine",0)).skipped());
        return;
    }
    let mut grid=Grid::new("sentence frames built in Rust, by file (frames with prose, with a count in them, read wrongly at some count)",vec!["frames","counted","wrong"]);
    let (mut counted_total,mut wrong_total)=(0usize,0usize);
    let mut shown=Vec::<String>::new();
    for (path,text) in &files {
        let name=Path::new(path).strip_prefix(env!("CARGO_MANIFEST_DIR")).map_or_else(|_|path.clone(),|short|short.display().to_string());
        let frames=scan(text,&name);
        let (mut prose,mut counted,mut wrong)=(0u64,0u64,0u64);
        for frame in &frames {
            if !is_prose(frame) {continue;}
            prose+=1;
            if holes(frame).iter().any(is_count) {counted+=1;}
            if let Some(failure)=judge(frame) {
                wrong+=1;
                if shown.len()<64 {shown.push(format!("{}:{} at {}: {:?}",frame.file,frame.line,failure.count,failure.rendered));}
            }
        }
        counted_total+=counted as usize;wrong_total+=wrong as usize;
        if prose>0 {grid.row(name,vec![prose,counted,wrong]);}
    }
    report.grids.push(grid);
    if !shown.is_empty() {report.notes.push(format!("sentence frames that read wrongly at some count, first {}:\n{}",shown.len(),shown.iter().map(|line|format!("  {line}")).collect::<Vec<_>>().join("\n")));}
    report.rows.push(Row::new("frame-pluralisation","Rust sentence frames that read wrongly at 0, 1, 2 or many","0").value("all",Cell::of(wrong_total,counted_total)).gate(wrong_total==0,"P0.2"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(source:&str)->Vec<Frame> {scan(source,"fixture.rs")}
    fn wrong(source:&str)->Vec<Option<Failure>> {frames(source).iter().map(judge).collect()}

    #[test]
    fn a_frame_is_found_with_its_literal_and_its_arguments() {
        let found=frames("let a=1;\nlet text=format!(\"{} players began in {}\",world.players.len(),place);\n");
        assert_eq!(found,[Frame {file:"fixture.rs".into(),line:2,literal:"{} players began in {}".into(),args:vec!["world.players.len()".into(),"place".into()]}]);
    }

    #[test]
    fn a_count_before_a_plural_noun_is_wrong_at_one() {
        let failures=wrong("format!(\"By day {}, the chronicle had recorded {} deaths in the stretch\",last.time.day(),deaths.len())");
        assert_eq!(failures[0].as_ref().map(|failure|(failure.count,failure.rendered.as_str())),Some((1,"By day Kibaou, the chronicle had recorded 1 deaths in the stretch")));
    }

    #[test]
    fn a_figure_before_col_is_wrong_when_it_has_thousands_and_no_groups() {
        let failures=wrong("format!(\"The largest purse belonged to someone, with {} col at the ending\",wealthiest.wallet)");
        assert_eq!(failures[0].as_ref().map(|failure|failure.count),Some(22957));
    }

    #[test]
    fn a_frame_that_chooses_its_form_or_groups_its_digits_is_right_at_every_count() {
        assert!(wrong("format!(\"The chronicle recorded {} death{} in the stretch\",deaths.len(),if deaths.len()==1 {\"\"} else {\"s\"})").iter().all(Option::is_none));
        assert!(wrong("format!(\"The chronicle recorded {} in the stretch of the world\",works::plural(deaths.len(),\"death\",\"deaths\"))").iter().all(Option::is_none));
        assert!(wrong("format!(\"The largest purse belonged to someone, with {} col at the ending\",grouped(wealthiest.wallet))").iter().all(Option::is_none));
        // A noun that is not a count, and a frame that is not a sentence.
        assert!(wrong("format!(\"{} players\",5)").iter().all(Option::is_none),"two words are a label and not a sentence");
        assert!(wrong("format!(\"The chronicle recorded {} deaths in the stretch\",nobody)").iter().all(Option::is_none),"what fills it is not a count");
    }

    #[test]
    fn a_frame_using_a_count_word_helper_keeps_its_singular_and_plural_forms() {
        let failures=wrong("format!(\"{} died in the stretch\",works::plural_words(deaths.len(),\"person\",\"people\"))");
        assert!(failures.iter().all(Option::is_none));
    }

    #[test]
    fn an_ordinal_made_by_writing_th_after_a_figure_is_wrong() {
        let failures=wrong("format!(\"It was the {}th call against the lord of the floor\",number)");
        assert!(failures[0].is_some());
    }
}

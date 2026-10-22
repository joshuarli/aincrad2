//! Lints over one line of text: a vague referent (the sentence names a kind of thing where the
//! record holds the thing), a machine token (an engine's word, a stray mark, a number a reader
//! would not write) and a developer note. Each finds the places it fires, so a measure can say
//! how many and show the first few.
use std::collections::BTreeSet;
use std::ops::Range;

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum Class {Vague,Machine,Plural,Note}

/// What the lints need to know of the run's own words: the kebab-case ids of its content (so a
/// hyphenated word is an id only when the content has one) and every proper name it uses (so a
/// capital after a colon is a person or a place and not a label).
#[derive(Default)]
pub struct Words {pub ids:BTreeSet<String>,pub names:Vec<String>,pub readable:BTreeSet<String>}

impl Words {
    fn is_name_at(&self,text:&str)->bool {self.names.iter().any(|name|text.starts_with(name.as_str()))}
}

pub struct Lint {pub name:&'static str,pub class:Class,find:fn(&str,&Words)->Vec<Range<usize>>}

fn is_word_char(letter:char)->bool {letter.is_alphanumeric()||letter=='\''||letter=='’'}

/// The places `needle` stands as a whole word, case-insensitively at its first letter.
fn words_of(text:&str,needle:&str)->Vec<Range<usize>> {
    let lower=text.to_lowercase();
    // Lowercasing keeps byte offsets for the ASCII and the few non-ASCII letters the page uses; a
    // text whose lowercase form changes length is searched as written.
    let haystack=if lower.len()==text.len() {lower.as_str()} else {text};
    let mut found=Vec::new();let mut from=0;
    while let Some(at)=haystack[from..].find(needle) {
        let start=from+at;let end=start+needle.len();
        let before=text[..start].chars().next_back();let after=text[end..].chars().next();
        if !before.is_some_and(is_word_char)&&!after.is_some_and(is_word_char) {found.push(start..end);}
        from=end;
    }
    found
}

fn phrases(needles:&'static [&str])->impl Fn(&str)->Vec<Range<usize>> {move |text|needles.iter().flat_map(|needle|words_of(text,needle)).collect()}

fn next_word(text:&str)->&str {text.trim_start().split(|letter:char|!is_word_char(letter)).next().unwrap_or("")}

/// "a promise" with nothing said of its terms: not followed, within its clause, by what it was
/// to do ("a promise to meet at the gate") or what it concerned ("a promise of ten col").
fn promise_without_terms(text:&str,_:&Words)->Vec<Range<usize>> {
    words_of(text,"a promise").into_iter().filter(|hit| {
        let clause=text[hit.end..].split(['.',';',':','!','?']).next().unwrap_or("");
        let after_to=clause.split_once(" to ").map(|(_,rest)|next_word(rest));
        let has_terms=after_to.is_some_and(|word|word.chars().next().is_some_and(char::is_lowercase))||clause.trim_start().starts_with("of ")||clause.contains(" that ")||clause.trim_start().starts_with("that ");
        !has_terms
    }).collect()
}

fn something(text:&str,_:&Words)->Vec<Range<usize>> {words_of(text,"something")}

/// "without it", "found that it": a pronoun whose thing the sentence never named.
fn dangling_it(text:&str,_:&Words)->Vec<Range<usize>> {
    ["without it","found that it","found, that a day without it"].iter().flat_map(|needle|words_of(text,needle)).collect()
}

/// A hyphenated lowercase word that is an id of the content, so a reader is shown an engine's name.
fn content_id(text:&str,words:&Words)->Vec<Range<usize>> {
    let mut found=Vec::new();let bytes=text.as_bytes();let mut at=0;
    while at<bytes.len() {
        if bytes[at].is_ascii_lowercase() {
            let start=at;
            while at<bytes.len()&&(bytes[at].is_ascii_lowercase()||bytes[at].is_ascii_digit()||bytes[at]==b'-') {at+=1;}
            let token=text[start..at].trim_end_matches('-');
            let boundary_before=start==0||!text[..start].chars().next_back().is_some_and(is_word_char);
            // An id with brackets after it is a call, which has a lint of its own.
            let boundary_after=!text[at..].chars().next().is_some_and(|letter|letter.is_alphanumeric()||letter=='(');
            if token.contains('-')&&boundary_before&&boundary_after&&words.ids.contains(token)&&!words.readable.contains(token) {found.push(start..start+token.len());}
        } else {at+=1;}
    }
    found
}

/// `name(args)`: a call as the engine writes it, with no space before the bracket.
fn call(text:&str,_:&Words)->Vec<Range<usize>> {
    let bytes=text.as_bytes();let mut found=Vec::new();
    for (at,byte) in bytes.iter().enumerate() {
        if *byte!=b'(' || at==0 || !(bytes[at-1].is_ascii_lowercase()||bytes[at-1]==b'-') {continue;}
        let Some(close)=text[at..].find(')') else {continue;};
        let inside=&text[at+1..at+close];
        // A plural written "(s)" is a way of writing, and a call has something between its brackets.
        if inside.len()<2||inside=="s"||inside=="es" {continue;}
        let mut start=at;
        while start>0&&(bytes[start-1].is_ascii_lowercase()||bytes[start-1]==b'-') {start-=1;}
        found.push(start..at+close+1);
    }
    found
}

/// "(7)" after a noun: an id or a count in brackets that means nothing to a reader.
fn bracketed_number(text:&str,_:&Words)->Vec<Range<usize>> {
    let bytes=text.as_bytes();let mut found=Vec::new();
    for (at,byte) in bytes.iter().enumerate() {
        if *byte!=b'(' || at<2 || bytes[at-1]!=b' ' || !bytes[at-2].is_ascii_alphabetic() {continue;}
        let Some(close)=text[at..].find(')') else {continue;};
        let inside=&text[at+1..at+close];
        if !inside.is_empty()&&inside.bytes().all(|digit|digit.is_ascii_digit()) {found.push(at-1..at+close+1);}
    }
    found
}

/// "commitment 42", "event 42": a record's number said as if it were a name.
fn record_number(text:&str,_:&Words)->Vec<Range<usize>> {
    ["commitment","event","proposal","expedition","chronicle"].iter().flat_map(|noun|words_of(text,noun).into_iter().filter(|hit| {
        let rest=text[hit.end..].strip_prefix(' ').unwrap_or("#");
        rest.chars().next().is_some_and(|digit|digit.is_ascii_digit())&&rest.split(|letter:char|!letter.is_ascii_digit()).next().is_some_and(|digits|digits.len()>=2)
    }).map(|hit|hit.start..(hit.end+4).min(text.len()))).collect()
}

fn literal(needle:&'static str)->impl Fn(&str)->Vec<Range<usize>> {move |text|text.match_indices(needle).map(|(at,found)|at..at+found.len()).collect()}

fn plus_minus(text:&str,_:&Words)->Vec<Range<usize>> {literal("+-")(text)}
fn period_comma(text:&str,_:&Words)->Vec<Range<usize>> {
    // "etc.," and an initial before a comma are written so; a sentence stop and a comma are not.
    literal(".,")(text).into_iter().filter(|hit|{
        let before=text[..hit.start].chars().rev().take(4).collect::<String>();
        !(before.starts_with("cte")||before.starts_with("c.e")||before.starts_with("g.e"))
    }).collect()
}
fn double_stop(text:&str,_:&Words)->Vec<Range<usize>> {
    let bytes=text.as_bytes();
    (0..bytes.len().saturating_sub(1)).filter(|at|bytes[*at]==b'.'&&bytes[*at+1]==b'.'&&(*at==0||bytes[*at-1]!=b'.')&&bytes.get(*at+2)!=Some(&b'.')).map(|at|at..at+2).collect()
}
/// A capital after a colon that is neither a name nor a sentence: a label set in a sentence.
fn label_after_colon(text:&str,words:&Words)->Vec<Range<usize>> {
    const STARTS:&[&str]=&["The ","A ","An ","It ","It's ","They ","He ","She ","We ","I ","Day ","Days ","No ","Yes ","Nobody ","Nothing ","Some ","One ","Two ","Three ","This ","That ","There ","In ","At ","On ","Not ","Neither ","Both ","All ","Each ","Every ","Market "];
    text.match_indices(": ").filter_map(|(at,_)| {
        let rest=&text[at+2..];
        let first=rest.chars().next()?;
        if !first.is_uppercase()||STARTS.iter().any(|start|rest.starts_with(start))||words.is_name_at(rest) {return None;}
        // A quotation or a figure follows a colon without being a label.
        Some(at..at+2+rest.split_whitespace().next().map_or(0,str::len))
    }).collect()
}

/// A number with a sign in front of it said in a sentence: "changed by -140", "by +20".
fn signed_number(text:&str,_:&Words)->Vec<Range<usize>> {
    let mut found=Vec::new();let mut at=0;
    for token in text.split(' ') {
        let bare=token.trim_matches(|letter:char|matches!(letter,'.'|','|';'|')'|'('|':'));
        let rest=bare.strip_prefix('-').or_else(||bare.strip_prefix('+'));
        if let Some(rest)=rest&&!rest.is_empty()&&rest.chars().all(|letter|letter.is_ascii_digit()) {
            let before=text[..at].trim_end().rsplit(' ').next().unwrap_or("");
            // A weapon's "+3" is a grade of the thing and is written so; a change "by +20" is a machine's.
            if bare.starts_with('-')||before=="by" {found.push(at..at+token.len());}
        }
        at+=token.len()+1;
    }
    found
}

fn of_hundred(text:&str,_:&Words)->Vec<Range<usize>> {
    literal(" of 100")(text).into_iter().filter(|hit| {
        let before = text[..hit.start].trim_end();
        let number_start = before.rfind(' ').map_or(0, |at| at + 1);
        let number = &before[number_start..];
        number.chars().all(|letter| letter.is_ascii_digit())
            && before[..number_start].split_whitespace().last() == Some("to")
    }).collect()
}
fn per_thousand(text:&str,_:&Words)->Vec<Range<usize>> {literal("per thousand")(text)}

/// "1 meetings": a one with a plural noun, or a range that is one value ("Levels 1–1").
fn one_with_a_plural(text:&str,_:&Words)->Vec<Range<usize>> {
    let mut found=Vec::new();let mut at=0;let tokens:Vec<&str>=text.split(' ').collect();
    for (index,token) in tokens.iter().enumerate() {
        if *token=="1"&&let Some(next)=tokens.get(index+1) {
            let noun=next.trim_matches(|letter:char|!letter.is_alphanumeric());
            let plural=noun.len()>3&&noun.ends_with('s')&&!noun.ends_with("ss")&&!noun.ends_with("us")&&!noun.ends_with("is")&&!matches!(noun,"always"|"perhaps"|"press");
            if plural||noun=="people" {found.push(at..at+token.len()+1+next.len());}
        }
        at+=token.len()+1;
    }
    found
}
fn one_value_range(text:&str,_:&Words)->Vec<Range<usize>> {
    words_of(text,"levels").into_iter().filter(|hit| {
        let rest=text[hit.end..].trim_start();
        let (low,high)=rest.split_once(['–','-']).unwrap_or(("",""));
        let high=high.split(|letter:char|!letter.is_ascii_digit()).next().unwrap_or("");
        !low.is_empty()&&low.chars().all(|letter|letter.is_ascii_digit())&&low==high
    }).collect()
}

/// A run of five or more digits in prose: a number a reader would see with its commas.
fn ungrouped_number(text:&str,_:&Words)->Vec<Range<usize>> {
    let bytes=text.as_bytes();let mut found=Vec::new();let mut at=0;
    while at<bytes.len() {
        if bytes[at].is_ascii_digit() {
            let start=at;
            while at<bytes.len()&&bytes[at].is_ascii_digit() {at+=1;}
            let joined=start>0&&(matches!(bytes[start-1],b','|b'.'|b'-'|b'x'|b'#')||bytes[start-1].is_ascii_alphabetic())||bytes.get(at).is_some_and(|byte|matches!(byte,b','|b'.'|b'x')||byte.is_ascii_alphabetic());
            if at-start>=5&&!joined {found.push(start..at);}
        } else {at+=1;}
    }
    found
}

fn developer_note(text:&str,_:&Words)->Vec<Range<usize>> {
    ["nothing reads","no effect yet","no effect in play","not yet implemented","todo"].iter().flat_map(|needle|words_of(text,needle)).collect()
}

pub const LINTS:&[Lint]=&[
    Lint {name:"'something'",class:Class::Vague,find:something},
    Lint {name:"'another person's'",class:Class::Vague,find:|text,_|phrases(&["another person's","another person","another player's","another player"])(text)},
    Lint {name:"'a promise' without terms",class:Class::Vague,find:promise_without_terms},
    Lint {name:"'an item'",class:Class::Vague,find:|text,_|phrases(&["an item"])(text)},
    Lint {name:"'a quest'",class:Class::Vague,find:|text,_|phrases(&["a quest"])(text)},
    Lint {name:"'a member'",class:Class::Vague,find:|text,_|phrases(&["a member"])(text)},
    Lint {name:"an unnamed guild",class:Class::Vague,find:|text,_|phrases(&["a guild"])(text)},
    Lint {name:"'it' after 'without' or 'found that'",class:Class::Vague,find:dangling_it},
    Lint {name:"'what was theirs'",class:Class::Vague,find:|text,_|phrases(&["what was theirs"])(text)},
    Lint {name:"'a way of life'",class:Class::Vague,find:|text,_|phrases(&["a way of life"])(text)},
    Lint {name:"kebab-case content id",class:Class::Machine,find:content_id},
    Lint {name:"name(args)",class:Class::Machine,find:call},
    Lint {name:"'(7)' after a noun",class:Class::Machine,find:bracketed_number},
    Lint {name:"'commitment 42' or 'event 42'",class:Class::Machine,find:record_number},
    Lint {name:"'+-'",class:Class::Machine,find:plus_minus},
    Lint {name:"'.,'",class:Class::Machine,find:period_comma},
    Lint {name:"'..'",class:Class::Machine,find:double_stop},
    Lint {name:"capitalised label after a colon",class:Class::Machine,find:label_after_colon},
    Lint {name:"signed number",class:Class::Machine,find:signed_number},
    Lint {name:"'of 100'",class:Class::Machine,find:of_hundred},
    Lint {name:"'per thousand'",class:Class::Machine,find:per_thousand},
    Lint {name:"'zone danger of' (a belief with no value)",class:Class::Machine,find:|text,_|literal("zone danger of")(text)},
    Lint {name:"'1' with a plural noun",class:Class::Plural,find:one_with_a_plural},
    Lint {name:"a range of one value",class:Class::Plural,find:one_value_range},
    Lint {name:"number of five digits or more without commas",class:Class::Plural,find:ungrouped_number},
    Lint {name:"developer note",class:Class::Note,find:developer_note},
];

/// One hit: the lint that fired and the words around it.
pub struct Hit {pub lint:&'static str,pub class:Class,pub example:String}

fn around(text:&str,at:&Range<usize>)->String {
    let mut start=at.start.saturating_sub(36);while !text.is_char_boundary(start) {start-=1;}
    let mut end=(at.end+28).min(text.len());while !text.is_char_boundary(end) {end+=1;}
    format!("{}{}{}",if start>0 {"…"} else {""},&text[start..end],if end<text.len() {"…"} else {""})
}

/// The lints that read a figure or a label as something a sentence must not hold. A table of
/// figures, a stat line and a rule's own text say such things without being sentences.
const NOT_OF_DATA:&[&str]=&["signed number","'of 100'","'per thousand'","capitalised label after a colon","'(7)' after a noun"];

/// Every hit of the lints of these classes in one line. `data` says the line is a row of figures
/// or reference text and not a sentence told of this run.
pub fn check(text:&str,words:&Words,classes:&[Class],data:bool)->Vec<Hit> {
    let mut hits=Vec::new();
    for lint in LINTS.iter().filter(|lint|classes.contains(&lint.class)&&!(data&&NOT_OF_DATA.contains(&lint.name))) {
        for at in (lint.find)(text,words) {hits.push(Hit {lint:lint.name,class:lint.class,example:around(text,&at)});}
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL:&[Class]=&[Class::Vague,Class::Machine,Class::Plural,Class::Note];
    fn words() -> Words {Words {ids:["upgrade-weapon","vendor-price","fact-learned","strong-backed"].iter().map(|id|(*id).to_owned()).collect(),names:vec!["Jiro Abe".into(),"Boss Room".into(),"Kibaou".into()],readable:["strong-backed".into()].into()}}
    fn fires(text:&str)->Vec<&'static str> {let mut found:Vec<_>=check(text,&words(),ALL,false).into_iter().map(|hit|hit.lint).collect();found.dedup();found}
    fn clean(text:&str) {assert!(fires(text).is_empty(),"{text:?} should read clean but fired {:?}",fires(text));}

    #[test]
    fn a_vague_referent_is_found_and_the_named_thing_is_not() {
        assert_eq!(fires("they turned up something worth the walk"),["'something'"]);
        assert_eq!(fires("Kibaou saw Takumi with another person's goods"),["'another person's'"]);
        assert_eq!(fires("Honoka swore a promise to Honoka Hashimoto"),["'a promise' without terms"]);
        assert_eq!(fires("they cast a member out of First Light"),["'a member'"]);
        assert_eq!(fires("Founded a guild or changed its standing"),["an unnamed guild"]);
        let found=fires("found, that a day without it had become a day to be got through");
        assert!(found.contains(&"'it' after 'without' or 'found that'")&&!found.contains(&"', that'"),"{found:?}");
        assert_eq!(fires("Left Yuki what was theirs in The Moss Loft"),["'what was theirs'"]);
        assert_eq!(fires("People came to call them oathkeeper, a way of life"),["'a way of life'"]);
        assert_eq!(fires("took an item and a quest"),["'an item'","'a quest'"]);
        clean("opened the watch post strongbox and took a Warden's Key");
        clean("Lind and Sora Yamamoto made a pact between Bright Blades and Lantern Company.");
        clean("The pike, nearly clear along the belly, that hangs motionless under the water");
        clean("They found, in Town of Beginnings, that a day without caffeine had become a day to be got through");
        clean("Ren Mori appointed an officer of Bright Blades.");
        clean("a promise to meet at the gate by dusk");
        clean("a promise of ten col");
        clean("kept a promise that they would come back");
        clean("somethingness is not a word here");
        clean("Lind's blade, a memberless band");
    }

    #[test]
    fn a_machine_token_is_found_and_ordinary_prose_is_not() {
        assert_eq!(fires("set their sights on upgrade-weapon at Tolbana"),["kebab-case content id"]);
        clean("They were strong-backed and light-fingered.");
        assert_eq!(fires("removing vendor-price(Town of Beginnings, Recruit's Practice Greatsword)"),["name(args)"]);
        assert_eq!(fires("took up a new way to survive (7)"),["'(7)' after a noun"]);
        assert_eq!(fires("see commitment 42 and event 4117"),["'commitment 42' or 'event 42'"]);
        assert_eq!(fires("risked steel on a +-1 upgrade"),["'+-'"]);
        assert_eq!(fires("with a luck lean of fortune.,"),["'.,'"]);
        assert_eq!(fires("it took them.. and then"),["'..'"]);
        assert_eq!(fires("Eating together: Eating Together"),["capitalised label after a colon"]);
        assert_eq!(fires("Dynamm made a song of a deed: Turned a losing fight."),["capitalised label after a colon"]);
        assert_eq!(fires("Tetsuo's Sociability changed by -140"),["signed number"]);
        assert_eq!(fires("stress rose to 17 of 100"),["'of 100'"]);
        clean("98 of 100 are alive.");
        clean("9 of 100 had heard it by day 41.");
        clean("One in this world, among 9 of 100 people.");
        assert_eq!(fires("a luck lean of 14 per thousand"),["'per thousand'"]);
        // Near misses: a hyphenated word that is not an id of the content, a bonus, a way of writing a plural, a name or a sentence after a colon.
        clean("a one-way door and a light-fingered thief");
        clean("took up the Redstone Spear +3 and a -- dash");
        clean("the guild(s) and a bed (see below)");
        clean("a trap (a wire, a pit) and a vendor-priced thing");
        clean("Day 30, Urbus: Jiro Abe stood over Lind");
        clean("A roof of aprons: Market sellers stretch spare aprons between their stalls.");
        clean("Kibaou: Kibaou led the company");
        clean("The last of it: they never came back");
        clean("The wait was long... and the ending, etc., came late. Stress is a hundred");
        clean("on day 12 at level 5, with the +3 sword");
    }

    #[test]
    fn a_bad_plural_or_bare_number_is_found_and_a_good_one_is_not() {
        assert_eq!(fires("Tolbana: 1 meetings an hour of hunting"),["'1' with a plural noun"]);
        assert_eq!(fires("recorded 1 deaths"),["'1' with a plural noun"]);
        assert_eq!(fires("Levels 1–1 of the labyrinth"),["a range of one value"]);
        assert_eq!(fires("with 22957 col"),["number of five digits or more without commas"]);
        clean("recorded 1 death, 2 deaths and 22,957 col");
        clean("1 crisis, 1 press, 1 status and 1 bus");
        clean("Levels 1–3 of the labyrinth and 9876 hash-free");
    }

    #[test]
    fn a_developer_note_is_found() {
        assert_eq!(fires("No effect yet: nothing reads it."),["developer note"]);
        clean("It has an effect on every blow.");
    }
}

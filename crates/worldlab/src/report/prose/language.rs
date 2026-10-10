//! How the sentences of each surface read: vague referents, machine tokens, bad plurals and
//! developer notes by tab and surface, the share of life lines that say a quantity in a word,
//! and how long a life story runs.
use std::collections::BTreeMap;
use super::html::{self,Block};
use super::lint::{self,Class,Words};
use super::surfaces::{Rendered,Surface,Voice,LIBRARY};
use super::table::{Cell,Examples,Grid,Report,Row};
use super::text;

/// How a line is judged: as a sentence told of this run, as a row of figures or reference text,
/// or not at all.
#[derive(Clone,Copy,PartialEq,Eq)]
enum Scope {Told,Data,Skip}

/// The headings of a player's sheet under which the page tells sentences; the rest is figures.
const TOLD_UNDER:&[&str]=&["Life story","Nerve","Relationships","Marriage"];

fn scope(surface:&Surface,block:&Block)->Scope {
    match (surface.voice,surface.group) {
        (Voice::Told,"player sheet")=>if TOLD_UNDER.contains(&block.under.as_str()) {Scope::Told} else {Scope::Data},
        (Voice::Told,_)=>Scope::Told,
        (Voice::Reference,_)=>Scope::Data,
    }
}

fn is_heading(block:&Block)->bool {matches!(block.tag.as_str(),"h1"|"h2"|"h3"|"h4"|"h5"|"h6"|"summary")}

/// The lines of a life story on a player's sheet: each told sentence of a dated paragraph, and
/// each line of the nerve list.
pub fn life_lines(surface:&Surface)->Vec<String> {
    if surface.group!="player sheet" {return Vec::new();}
    let mut lines=Vec::new();
    for block in &surface.blocks {
        let dated=(block.under=="Life story"&&block.tag=="p"&&!block.gutter.is_empty())||(block.under=="Nerve"&&block.tag=="li");
        if dated {lines.extend(html::lines_of(block));}
    }
    lines
}

/// The length of the life story a player's sheet tells, in characters: the opening, every
/// paragraph and the closing sentence.
fn life_length(surface:&Surface)->Option<usize> {
    if surface.group!="player sheet" {return None;}
    let story:Vec<&Block>=surface.blocks.iter().filter(|block|block.under=="Life story"&&!is_heading(block)).collect();
    (!story.is_empty()).then(||story.iter().map(|block|block.text.chars().count()).sum())
}

#[derive(Default,Clone)]
struct Counts {lines:u64,words:u64,vague:u64,machine:u64,plural:u64,note:u64,grammar:u64}

/// The lints of the language measures, by tab and surface.
pub fn measure(rendered:&Rendered,words:&Words,report:&mut Report) {
    let mut by_surface=BTreeMap::<(String,&'static str),Counts>::new();
    let tab_keys:Vec<String>=rendered.tabs.iter().map(|tab|tab.key.clone()).chain(std::iter::once(LIBRARY.to_owned())).collect();
    let mut totals=BTreeMap::<Class,BTreeMap<String,usize>>::new();
    let mut grammar_total=BTreeMap::<String,usize>::new();
    for surface in &rendered.surfaces {
        let counts=by_surface.entry((surface.tab.clone(),surface.group)).or_default();
        for block in &surface.blocks {
            if is_heading(block) {continue;}
            counts.lines+=1;counts.words+=block.text.split_whitespace().count() as u64;
            let data=match scope(surface,block) {Scope::Skip=>continue,Scope::Told=>false,Scope::Data=>true};
            // An explanatory note and an authored vignette say "something" on purpose.
            let vague_allowed=!data&&!block.class.split_whitespace().any(|word|word=="note")&&surface.group!="small wonders";
            let classes:&[Class]=if vague_allowed {&[Class::Vague,Class::Machine,Class::Plural,Class::Note]} else {&[Class::Machine,Class::Plural,Class::Note]};
            for hit in lint::check(&block.text,words,classes,data) {
                match hit.class {Class::Vague=>counts.vague+=1,Class::Machine=>counts.machine+=1,Class::Plural=>counts.plural+=1,Class::Note=>counts.note+=1}
                *totals.entry(hit.class).or_default().entry(surface.tab.clone()).or_default()+=1;
                report.hits.entry((hit.lint.to_owned(),surface.tab.clone(),surface.group.to_owned())).or_default().add(||hit.example.clone());
            }
            if !data {
                // The patterns look at one sentence at a time.
                for sentence in html::lines_of(block).iter().flat_map(|line|text::sentences(line)) {
                    let mut found=BTreeMap::new();
                    super::defects(&sentence,&mut found);
                    for (name,(count,_)) in found {
                        counts.grammar+=count as u64;*grammar_total.entry(surface.tab.clone()).or_default()+=count;
                        report.hits.entry((format!("grammar: {name}"),surface.tab.clone(),surface.group.to_owned())).or_default().add(||sentence.clone());
                    }
                }
            }
        }
    }
    let mut grid=Grid::new("language by tab and surface (lines, words, then hits of each kind of lint)",vec!["lines","words","vague","machine","plural","note","grammar"]);
    for ((tab,group),counts) in &by_surface {
        if counts.lines==0 {continue;}
        grid.row(format!("{tab} · {group}"),vec![counts.lines,counts.words,counts.vague,counts.machine,counts.plural,counts.note,counts.grammar]);
    }
    report.grids.push(grid);
    let rows=[
        ("vague-referents","vague referents in told sentences",Class::Vague,"P0.7"),
        ("machine-tokens","machine tokens (ids, calls, stray marks, signed numbers)",Class::Machine,"P0.7, P0.8, P0.9"),
        ("plurals-and-numbers","bad plurals and ungrouped numbers",Class::Plural,"P0.2, P0.9"),
        ("developer-notes","developer notes shown to a reader",Class::Note,"P0.9"),
    ];
    for (id,name,class,fix) in rows {
        let mut row=Row::new(id,name,"0");
        let mut all=0;
        for tab in &tab_keys {
            let count=totals.get(&class).and_then(|tabs|tabs.get(tab)).copied().unwrap_or(0);
            all+=count;row=row.value(tab.clone(),Cell::count(count));
        }
        report.rows.push(row.gate(all==0,fix));
    }
    let mut row=Row::new("grammar-defects-on-the-page","grammar defects in rendered sentences","0");
    let mut all=0;
    for tab in &tab_keys {let count=grammar_total.get(tab).copied().unwrap_or(0);all+=count;row=row.value(tab.clone(),Cell::count(count));}
    report.rows.push(row.gate(all==0,"P0.2"));
    quantity_lines(rendered,report);
    life_lengths(rendered,report);
}

/// The share of dated life lines that count with a figure or say a quantity in a word.
fn quantity_lines(rendered:&Rendered,report:&mut Report) {
    let mut per_tab=BTreeMap::<String,(usize,usize,usize)>::new();
    let mut examples=Examples::default();
    for surface in rendered.surfaces.iter().filter(|surface|surface.group=="player sheet") {
        let lines=life_lines(surface);
        for tab in &surface.served {
            let entry=per_tab.entry(tab.clone()).or_default();
            for line in &lines {
                entry.0+=1;
                let figure=super::carries_count(line);let word=text::has_quantity_word(line);
                entry.1+=usize::from(word);entry.2+=usize::from(figure&&!word);
            }
        }
        for line in lines.iter().filter(|line|text::has_quantity_word(line)) {examples.add(||line.clone());}
    }
    let mut row=Row::new("quantifier-lines","dated life lines that say a quantity in a word (several, many, dozens, hundreds, thousands, once, twice, again and again) or count with a figure","at most 25.0%");
    let mut worst=0;
    for tab in rendered.tabs.iter().map(|tab|&tab.key) {
        let (lines,words,figures)=per_tab.get(tab).copied().unwrap_or_default();
        let cell=Cell::share(words+figures,lines);worst=worst.max(cell.number);
        row=row.value(tab.clone(),Cell::text(format!("{} (words {words}, figures only {figures})",cell.shown),cell.number));
    }
    if !examples.first.is_empty() {
        report.notes.push(format!("quantity-word life lines, {} in all; first three:\n{}",examples.count,examples.first.iter().map(|line|format!("  {line}")).collect::<Vec<_>>().join("\n")));
    }
    report.rows.push(row.gate(worst<=250,"P3"));
}

/// How long a life story runs: the mean of the characters of the story on each player's sheet.
fn life_lengths(rendered:&Rendered,report:&mut Report) {
    let mut per_tab=BTreeMap::<String,(usize,usize)>::new();
    for surface in &rendered.surfaces {
        let Some(length)=life_length(surface) else {continue;};
        for tab in &surface.served {let entry=per_tab.entry(tab.clone()).or_default();entry.0+=length;entry.1+=1;}
    }
    let mut row=Row::new("life-story-length","mean characters of a life story","at most 600");
    let mut worst=0;
    for tab in rendered.tabs.iter().map(|tab|&tab.key) {
        let (sum,count)=per_tab.get(tab).copied().unwrap_or_default();
        let mean=sum.checked_div(count).unwrap_or(0);
        worst=worst.max(mean);
        row=row.value(tab.clone(),Cell::text(format!("{mean} chars over {count} lives"),i64::try_from(mean).expect("a length fits")));
    }
    report.rows.push(row.gate(worst<=600,"P3"));
}

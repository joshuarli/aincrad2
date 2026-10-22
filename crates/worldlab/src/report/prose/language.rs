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
enum Scope {Told,Data}

/// The headings of a player's sheet under which the page tells sentences; the rest is figures.
const TOLD_UNDER:&[&str]=&["Life story","Nerve","Relationships","Marriage"];

fn scope(surface:&Surface,block:&Block)->Scope {
    match (surface.voice,surface.group) {
        (Voice::Told,"player sheet")=>if TOLD_UNDER.contains(&block.under.as_str()) {Scope::Told} else {Scope::Data},
        (Voice::Told,"fame and karma") if block.class.split_whitespace().any(|word|word=="row")=>Scope::Data,
        (Voice::Told,"guild sheet") if block.under=="As told, by person and day"=>Scope::Data,
        (Voice::Told,_)=>Scope::Told,
        (Voice::Reference,_)=>Scope::Data,
    }
}

fn is_heading(block:&Block)->bool {matches!(block.tag.as_str(),"h1"|"h2"|"h3"|"h4"|"h5"|"h6")}

fn is_dated_life_block(block:&Block)->bool {
    block.under=="Life story"
        &&!block.gutter.is_empty()
        &&(block.tag=="p"||block.tag=="div"&&block.class.split_whitespace().any(|word|word=="row")&&block.class.split_whitespace().any(|word|word=="dated"))
}

pub fn life_lines(surface:&Surface)->Vec<String> {
    if surface.group!="player sheet" {return Vec::new();}
    let mut lines=Vec::new();
    for block in &surface.blocks {
        let dated=is_dated_life_block(block)||(block.under=="Nerve"&&block.tag=="li");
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

/// What the lines of a block are called in the table: the surface, and for a sheet the part of
/// it the line stands in, so that lives, ties and reasons are read apart.
fn part(surface:&Surface,block:&Block)->String {
    match (surface.group,block.under.as_str()) {
        ("player sheet","Life story")=>"lives".to_owned(),
        ("player sheet","Nerve")=>"lives (nerve)".to_owned(),
        ("player sheet","Relationships")=>"ties".to_owned(),
        ("player sheet","Marriage")=>"marriage".to_owned(),
        ("player sheet",_)=>"player sheet (figures)".to_owned(),
        (group,"Reasons")=>format!("{group} · Reasons"),
        (group,_)=>group.to_owned(),
    }
}

/// The lines a block holds for the measures: each told line of a life paragraph on its own, with
/// the outing lines named as such, and any other block as one.
fn units(surface:&Surface,block:&Block)->Vec<(String,String)> {
    if surface.group=="player sheet"&&is_dated_life_block(block) {
        return html::told_lines(block).into_iter().map(|(line,outing)|(if outing {"outing lines (in lives)".to_owned()} else {"lives".to_owned()},line)).collect();
    }
    vec![(part(surface,block),block.text.clone())]
}

/// The lints of the language measures, by tab and surface.
pub fn measure(rendered:&Rendered,words:&Words,report:&mut Report) {
    let mut by_surface=BTreeMap::<(String,String),Counts>::new();
    let tab_keys:Vec<String>=rendered.tabs.iter().map(|tab|tab.key.clone()).chain(std::iter::once(LIBRARY.to_owned())).collect();
    let mut totals=BTreeMap::<Class,BTreeMap<String,usize>>::new();
    let mut grammar_total=BTreeMap::<String,usize>::new();
    for surface in &rendered.surfaces {
        for block in &surface.blocks {
            if is_heading(block) {continue;}
            let data=scope(surface,block)==Scope::Data;
            // An explanatory note and an authored vignette say "something" on purpose.
            let vague_allowed=!data&&!block.class.split_whitespace().any(|word|word=="note")&&surface.group!="small wonders";
            let classes:&[Class]=if vague_allowed {&[Class::Vague,Class::Machine,Class::Plural,Class::Note]} else {&[Class::Machine,Class::Plural,Class::Note]};
            for (label,line) in units(surface,block) {
                let counts=by_surface.entry((surface.tab.clone(),label)).or_default();
                counts.lines+=1;counts.words+=line.split_whitespace().count() as u64;
                for hit in lint::check(&line,words,classes,data) {
                    match hit.class {Class::Vague=>counts.vague+=1,Class::Machine=>counts.machine+=1,Class::Plural=>counts.plural+=1,Class::Note=>counts.note+=1}
                    *totals.entry(hit.class).or_default().entry(surface.tab.clone()).or_default()+=1;
                    report.hits.entry((hit.lint.to_owned(),surface.tab.clone(),surface.group.to_owned())).or_default().add(||hit.example.clone());
                }
                if !data {
                    // The patterns look at one sentence at a time.
                    for sentence in text::sentences(&line) {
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

/// The shares of dated life lines that state an exact count or use a vague quantity.
fn quantity_lines(rendered:&Rendered,report:&mut Report) {
    let mut per_tab=BTreeMap::<String,(usize,usize,usize,usize)>::new();
    let mut examples=Examples::default();
    for surface in rendered.surfaces.iter().filter(|surface|surface.group=="player sheet") {
        let lines=life_lines(surface);
        for tab in &surface.served {
            let entry=per_tab.entry(tab.clone()).or_default();
            for line in &lines {
                entry.0+=1;
                let word=text::has_quantity_word(line);let figure=super::carries_count(line)&&!word;
                entry.1+=usize::from(word);entry.2+=usize::from(figure);entry.3+=usize::from(text::has_fog_word(line));
            }
        }
        for line in lines.iter().filter(|line|text::has_fog_word(line)) {examples.add(||line.clone());}
    }
    let mut row=Row::new("counting-lines-on-page","dated life lines that carry an exact count in figures or words","under 25.0%");
    let mut vague=Row::new("vague-quantity-lines-on-page","dated life lines that use a vague quantity word","watch");
    let mut passes=true;
    for tab in rendered.tabs.iter().map(|tab|&tab.key) {
        let (lines,words,figures,fog)=per_tab.get(tab).copied().unwrap_or_default();
        let cell=Cell::share(words+figures,lines);passes&=super::counted_life_share_passes(words+figures,lines);
        row=row.value(tab.clone(),Cell::text(format!("{} (words {words}, figures only {figures})",cell.shown),cell.number));
        vague=vague.value(tab.clone(),Cell::share(fog,lines));
    }
    if !examples.first.is_empty() {
        report.notes.push(format!("vague-quantity life lines, {} in all; first three:\n{}",examples.count,examples.first.iter().map(|line|format!("  {line}")).collect::<Vec<_>>().join("\n")));
    }
    report.rows.push(row.gate(passes,"P3"));report.rows.push(vague.watch());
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

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::surfaces::TabNames;
    use super::super::table::Status;

    fn block(tag:&str,under:&str,text:&str)->Block {Block {tag:tag.into(),under:under.into(),text:text.into(),marked:text.into(),..Block::default()}}
    fn surface(group:&'static str,voice:Voice,blocks:Vec<Block>)->Surface {
        Surface {tab:"world".into(),served:vec!["world".into()],group,name:group.into(),voice,blocks,chapter:None,head:None}
    }
    fn measured(surfaces:Vec<Surface>)->Report {
        let rendered=Rendered {surfaces,tabs:vec![TabNames {key:"world".into()}]};
        let mut report=Report::default();
        measure(&rendered,&Words::default(),&mut report);
        report
    }
    fn row<'r>(report:&'r Report,id:&str)->&'r Row {report.rows.iter().find(|row|row.id==id).unwrap_or_else(||panic!("no row {id}"))}

    #[test]
    fn a_told_sentence_with_a_vague_referent_fails_and_a_named_one_does_not() {
        let report=measured(vec![surface("thread",Voice::Told,vec![block("p","","Day 4: they turned up something worth the walk."),block("p","","Day 5: Lind took a Warden's Key from the strongbox.")])]);
        assert_eq!(row(&report,"vague-referents").status,Status::Fail);
        assert_eq!(row(&report,"vague-referents").values[0].1.number,1);
        let report=measured(vec![surface("thread",Voice::Told,vec![block("p","","Day 5: Lind took a Warden's Key from the strongbox.")])]);
        assert_eq!(row(&report,"vague-referents").status,Status::Pass);
        // An explanatory note and an authored vignette may say 'something'.
        let mut noted=block("p","","Whatever happened to something untrue is counted here.");noted.class="note".into();
        let report=measured(vec![surface("what was known",Voice::Told,vec![noted]),surface("small wonders",Voice::Told,vec![block("p","","Something has walked the whole road under the moon.")])]);
        assert_eq!(row(&report,"vague-referents").status,Status::Pass);
    }

    #[test]
    fn a_row_of_figures_is_held_only_to_the_lints_that_fit_figures() {
        let sheet=|text:&str|surface("player sheet",Voice::Told,vec![block("li","Lifeline",text)]);
        let report=measured(vec![sheet("Stress 5 of 100"),sheet("Karma -256")]);
        assert_eq!(row(&report,"machine-tokens").status,Status::Pass,"a stat line says 'of 100' and a sign on purpose");
        let karma=surface("fame and karma",Voice::Told,vec![{let mut row=block("div","","Daiki Hashimoto -58");row.class="row".into();row}]);
        let report=measured(vec![karma]);
        assert_eq!(row(&report,"machine-tokens").status,Status::Pass,"a signed karma figure is data");
        let guild=surface("guild sheet",Voice::Told,vec![block("div","As told, by person and day","cost cost")]);
        let report=measured(vec![guild]);
        assert_eq!(row(&report,"grammar-defects-on-the-page").status,Status::Pass,"chart labels are not told sentences");
        let report=measured(vec![surface("player sheet",Voice::Told,vec![block("p","Relationships","Their stress eased to 5 of 100 at the inn.")])]);
        assert_eq!(row(&report,"machine-tokens").status,Status::Fail,"a told sentence does not");
        let report=measured(vec![surface("item sheet",Voice::Reference,vec![block("li","","Buy 29051 col")])]);
        assert_eq!(row(&report,"plurals-and-numbers").status,Status::Fail,"a reference sheet still groups its digits");
    }

    #[test]
    fn exact_counts_are_gated_and_vague_quantities_remain_a_watch() {
        let life=|lines:&[&str]|{
            let mut paragraph=block("p","Life story","");
            paragraph.gutter="Days 1–9".into();
            paragraph.marked=lines.join("\u{2}");paragraph.text=lines.join(" ");
            surface("player sheet",Voice::Told,vec![paragraph])
        };
        let report=measured(vec![life(&["Spent their talk with Kaito: thousands of conversations.","Won 5 fights.","Went to live with Mito.","Lost their nerve several times.","Founded a guild."])]);
        let exact=row(&report,"counting-lines-on-page");
        assert_eq!(exact.values[0].1.number,200,"only the figure is an exact count");
        assert_eq!(exact.status,Status::Pass);
        assert_eq!(row(&report,"vague-quantity-lines-on-page").values[0].1.number,400,"vague quantities are measured separately");
        let report=measured(vec![life(&["Won 5 fights.","Lost their nerve twice.","Went to live with Mito.","Founded a guild.","Took the Market Cookshop in Tolbana."]) ]);
        let exact=row(&report,"counting-lines-on-page");
        assert_eq!(exact.values[0].1.number,400,"two of five lines state an exact count");
        assert_eq!(exact.status,Status::Fail);
        let report=measured(vec![life(&["Went to live with Mito.","Founded a guild.","Took the Market Cookshop in Tolbana.","Lost their nerve at the door."])]);
        assert_eq!(row(&report,"counting-lines-on-page").status,Status::Pass);
    }

    #[test]
    fn dated_rows_in_the_life_section_are_counted_as_life_lines() {
        let markup="<section data-section=\"story\"><h2>Life story</h2><div class=\"row dated\"><span class=\"when\">Day 4</span><span>Won three fights.</span></div></section>";
        let sheet=surface("player sheet",Voice::Told,html::blocks(markup));
        assert_eq!(life_lines(&sheet),["Won three fights."]);
        let report=measured(vec![sheet]);
        let found=row(&report,"counting-lines-on-page");
        assert_eq!(found.values[0].1.number,1000);
        assert_eq!(found.status,Status::Fail);
    }

    #[test]
    fn a_life_story_is_as_long_as_its_story_section_and_no_longer() {
        let sheet=|text:&str|surface("player sheet",Voice::Told,vec![block("p","Life story",text),block("li","Relationships","Not part of the story but of the ties.")]);
        let report=measured(vec![sheet(&"x".repeat(700))]);
        assert_eq!(row(&report,"life-story-length").values[0].1.number,700);
        assert_eq!(row(&report,"life-story-length").status,Status::Fail);
        let report=measured(vec![sheet(&"x".repeat(500))]);
        assert_eq!(row(&report,"life-story-length").status,Status::Pass);
    }

    #[test]
    fn grammar_patterns_look_at_one_sentence_at_a_time() {
        // Two sentences that together repeat four words; neither does alone.
        let report=measured(vec![surface("thread",Voice::Told,vec![block("p","","Kibaou went to Illfang's Chamber. Dale went to Illfang's Chamber too.")])]);
        assert_eq!(row(&report,"grammar-defects-on-the-page").status,Status::Pass);
        let report=measured(vec![surface("thread",Voice::Told,vec![block("p","","Walked into 26 traps: a alarm wire, snare and pit.")])]);
        assert_eq!(row(&report,"grammar-defects-on-the-page").status,Status::Fail);
    }
}

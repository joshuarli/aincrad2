//! How much a page says to say a thing: lines that share a day with an earlier line of their
//! chapter, mirrored and same-shape neighbours, a headline said again as a by-line, a death
//! told in many places, a chip or a link repeated inside one section or card, and tooltips that
//! tell a reader nothing.
use std::collections::{BTreeMap,BTreeSet};
use a2_sim::state::Life;
use crate::storage::SavedRun;
use super::html::Block;
use super::language::life_lines;
use super::surfaces::{Rendered,Surface,LIBRARY};
use super::table::{Cell,Report,Row};
use super::text::{self,Names};

fn is_heading(block:&Block)->bool {matches!(block.tag.as_str(),"h1"|"h2"|"h3"|"h4"|"h5"|"h6")}

/// The surfaces of a tab's reading column, in the order the page has them.
fn page_surfaces<'r>(rendered:&'r Rendered,tab:&str)->impl Iterator<Item=&'r Surface> {
    let tab=tab.to_owned();
    rendered.surfaces.iter().filter(move |surface|surface.tab==tab)
}

/// Lines of a chapter dated like a stage: the share that fall on a day an earlier line of the
/// same chapter already fell on.
fn day_sharing(rendered:&Rendered,report:&mut Report) {
    let mut row=Row::new("chapter-day-shared","chapter lines on a day an earlier line of the chapter already told","at most 10.0%");
    let mut worst=0;
    for tab in rendered.tabs.iter().map(|tab|&tab.key) {
        let (mut shared,mut dated_lines)=(0usize,0usize);
        for surface in page_surfaces(rendered,tab).filter(|surface|surface.group=="thread") {
            let mut days=BTreeSet::new();
            for block in surface.blocks.iter().filter(|block|block.tag=="p") {
                let Some((day,..))=text::dated(&block.text) else {continue;};
                dated_lines+=1;
                if !days.insert(day) {shared+=1;}
            }
        }
        let cell=Cell::share(shared,dated_lines);worst=worst.max(cell.number);
        row=row.value(tab.clone(),cell);
    }
    report.rows.push(row.gate(worst<=100,"P2"));
}

/// The words that say a death in a line.
const DEATH_WORDS:&[&str]=&["died","death","killed","fell ","mourn","stood over","lost to","bled out","bleeding out","widowed","never came back","left on the ground"];

fn tells_of_a_death(text:&str)->bool {DEATH_WORDS.iter().any(|word|text.contains(word))}

/// Lines of the page's reading column that tell one person's death, in how many sections and
/// how many lines, for the person it is told most about.
fn deaths(saved:&SavedRun,rendered:&Rendered,names:&Names,report:&mut Report) {
    let dead:Vec<_>=saved.world.players.iter().filter(|player|matches!(player.life,Life::Dead {..})).map(|player|player.id).collect();
    // The front page's five losses are the Monument's own rows, which this count leaves out, and its lead is told again in its chapter by design.
    const TOLD_IN:&[&str]=&["front page","thread","meanwhile","records","gazette","overview","ending","notable events","notable works","notable expeditions","notable things","companies","bands list"];
    let mut sections_row=Row::new("death-sections","sections of the page that tell the same death (the most told, outside the Monument and the sheets)","at most 2");
    let mut lines_row=Row::new("death-lines","lines that tell the same death (the most told, outside the Monument and the sheets)","watch");
    let mut worst=0;
    for tab in rendered.tabs.iter().map(|tab|&tab.key) {
        let told:Vec<&Surface>=page_surfaces(rendered,tab).filter(|surface|TOLD_IN.contains(&surface.group)).collect();
        // Which dead person each line names, among those who died; a line is looked at once.
        let mut sections=BTreeMap::<a2_base::ids::PlayerId,BTreeSet<usize>>::new();
        let mut lines=BTreeMap::<a2_base::ids::PlayerId,usize>::new();
        for (at,surface) in told.iter().enumerate() {
            for block in surface.blocks.iter().filter(|block|!is_heading(block)&&tells_of_a_death(&block.text)) {
                for who in names.in_line(&block.text).into_iter().filter(|who|dead.contains(who)) {
                    sections.entry(who).or_default().insert(at);*lines.entry(who).or_default()+=1;
                }
            }
        }
        let (who,most_sections)=sections.iter().map(|(who,held)|(*who,held.len())).max_by_key(|(who,count)|(*count,std::cmp::Reverse(*who))).unwrap_or((a2_base::ids::PlayerId(0),0));
        let (talked,most_lines)=lines.iter().map(|(who,count)|(*who,*count)).max_by_key(|(who,count)|(*count,std::cmp::Reverse(*who))).unwrap_or((a2_base::ids::PlayerId(0),0));
        worst=worst.max(most_sections);
        sections_row=sections_row.value(tab.clone(),Cell::text(format!("{most_sections} ({})",names.name_of(who).unwrap_or("nobody")),i64::try_from(most_sections).expect("a count fits")));
        lines_row=lines_row.value(tab.clone(),Cell::text(format!("{most_lines} ({})",names.name_of(talked).unwrap_or("nobody")),i64::try_from(most_lines).expect("a count fits")));
    }
    report.rows.push(sections_row.gate(worst<=2,"P2"));
    report.rows.push(lines_row.watch());
}

/// Mirrored pairs and same-shape neighbours within each surface, and a headline said again as a by-line.
fn repetition(rendered:&Rendered,report:&mut Report) {
    let mut mirrored_row=Row::new("mirrored-pairs","lines in one surface that say one thing twice from either side (same shape, same names)","0");
    let mut neighbour_row=Row::new("same-shape-neighbours","adjacent lines in one surface of one shape with the names and figures taken out","watch");
    let mut by_line_row=Row::new("headline-in-by-line","front-page by-lines that repeat a headline word for word","0");
    let mut life_row=Row::new("same-shape-life-neighbours","adjacent life lines of one shape","watch");
    let mut gazette_row=Row::new("gazette-repeated-shapes","gazette sentences of a shape an earlier sentence of the same gazette already had","watch");
    for tab in rendered.tabs.iter().map(|tab|&tab.key) {
        let (mut mirrored,mut neighbours)=(0usize,0usize);
        let (mut by_lines,mut repeated)=(0usize,0usize);
        let (mut gazette_sentences,mut gazette_repeats)=(0usize,0usize);
        for surface in page_surfaces(rendered,tab).filter(|surface|surface.group!="front") {
            // The gazette is a table of a day, a place and what was told: each row reads as the line it was before it was a row.
            let rows:Vec<Block>=surface.blocks.iter().map(|block|{
                let mut block=block.clone();
                if surface.group=="gazette"&&block.tag=="tr" {
                    let cells:Vec<&str>=block.text.splitn(3," | ").collect();
                    if let [day,place,said]=cells[..] {if day.strip_prefix("Day ").is_some_and(|rest|rest.bytes().all(|digit|digit.is_ascii_digit())) {block.text=format!("{day}, {place}: {said}");block.tag="p".into();}}
                }
                block
            }).collect();
            let lines:Vec<&Block>=rows.iter().filter(|block|!is_heading(block)&&block.tag=="p"&&block.text.split_whitespace().count()>=4).collect();
            let shapes:Vec<String>=lines.iter().map(|block|text::skeleton(&strip_date(&block.text))).collect();
            neighbours+=shapes.windows(2).enumerate().filter(|(at,pair)|pair[0]==pair[1]&&lines[*at].text!=lines[*at+1].text).count();
            let mut seen=BTreeMap::<(String,Vec<String>),usize>::new();
            for (at,block) in lines.iter().enumerate() {
                let mut runs=text::capital_runs(&block.text);runs.sort();
                if runs.len()<2 {continue;}
                let held=seen.entry((shapes[at].clone(),runs)).or_insert(at);
                if *held!=at {mirrored+=1;}
            }
            if surface.group=="gazette" {
                let mut seen=BTreeSet::new();
                for block in &lines {
                    for sentence in text::sentences(&strip_date(&block.text).split_once(": ").map_or(block.text.clone(),|(_,rest)|rest.to_owned())) {
                        let shape=text::skeleton(&sentence);
                        if shape.split_whitespace().count()<4 {continue;}
                        gazette_sentences+=1;
                        if !seen.insert(shape) {gazette_repeats+=1;}
                    }
                }
            }
            if surface.group=="front page" {
                let headlines:BTreeSet<String>=lines.iter().filter_map(|block|text::dated(&block.text).map(|(_,_,body)|body.to_owned())).collect();
                for block in lines.iter().filter(|block|text::dated(&block.text).is_none()) {
                    let Some((_,body))=block.text.split_once(": ") else {continue;};
                    by_lines+=1;repeated+=usize::from(headlines.contains(body));
                }
            }
        }
        mirrored_row=mirrored_row.value(tab.clone(),Cell::count(mirrored));
        neighbour_row=neighbour_row.value(tab.clone(),Cell::count(neighbours));
        by_line_row=by_line_row.value(tab.clone(),Cell::of(repeated,by_lines));
        gazette_row=gazette_row.value(tab.clone(),Cell::of(gazette_repeats,gazette_sentences));
    }
    let mut lives=0usize;let mut life_lines_total=0usize;
    for surface in rendered.surfaces.iter().filter(|surface|surface.group=="player sheet") {
        let lines=life_lines(surface);
        let shapes:Vec<String>=lines.iter().map(|line|text::skeleton(line)).collect();
        lives+=shapes.windows(2).enumerate().filter(|(at,pair)|pair[0]==pair[1]&&lines[*at]!=lines[*at+1]).count();
        life_lines_total+=lines.len();
    }
    life_row=life_row.value(LIBRARY,Cell::of(lives,life_lines_total));
    report.rows.push(mirrored_row.watch());
    report.rows.push(neighbour_row.watch());
    report.rows.push(by_line_row.watch());
    report.rows.push(life_row.watch());
    report.rows.push(gazette_row.watch());
}

fn strip_date(line:&str)->String {text::dated(line).map_or_else(||line.to_owned(),|(_,_,body)|body.to_owned())}

/// The words of a line, lower case, letters and digits only.
fn words(text:&str)->String {
    text.split(|letter:char|!letter.is_alphanumeric()).filter(|word|!word.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")
}

/// Whether a run of whole words stands in a line (both as `words` gives them).
fn contains_words(line:&str,label:&str)->bool {!label.is_empty()&&format!(" {line} ").contains(&format!(" {label} "))}

/// Chips shown again inside one section, and the paragraphs a single chip is hung on.
fn chips(rendered:&Rendered,report:&mut Report) {
    let mut row=Row::new("chips-repeated-in-section","chips that repeat a target an earlier chip of the same section already showed","0");
    let mut worst_row=Row::new("chip-on-every-paragraph","the most paragraphs of one section that carry one chip","watch");
    let mut restating_row=Row::new("chips-restating-their-line","chips whose label is already words of the line they follow","0");
    let (mut any,mut any_restating)=(0,0);
    let mut restated=Vec::<String>::new();
    let mut repeated_examples=Vec::<String>::new();
    let mut tabs:Vec<String>=rendered.tabs.iter().map(|tab|tab.key.clone()).collect();tabs.push(LIBRARY.to_owned());
    for tab in &tabs {
        let (mut chips,mut repeated,mut restating)=(0usize,0usize,0usize);
        let mut worst=(0usize,0usize);
        for surface in page_surfaces(rendered,tab) {
            // A sheet is cut into sections at its headings; a chapter or a panel is one.
            let mut sections=BTreeMap::<&str,Vec<&Block>>::new();
            for block in surface.blocks.iter().filter(|block|!is_heading(block)) {
                let key=if surface.tab==LIBRARY {block.under.as_str()} else {""};
                sections.entry(key).or_default().push(block);
            }
            for blocks in sections.values() {
                let mut shown=BTreeMap::<&str,(&Block,usize)>::new();
                for block in blocks {
                    let mut here=BTreeSet::new();
                    for chip in block.chips.iter().filter(|chip|!chip.targets.is_empty()&&contains_words(&words(block.text.get(..chip.after).unwrap_or(&block.text)),&words(&chip.text))) {
                        restating+=1;
                        if restated.len()<3 {restated.push(format!("  {} · chip {:?} in {:?}",surface.name,chip.text,block.text.chars().take(120).collect::<String>()));}
                    }
                    for chip in &block.chips {for target in &chip.targets {
                        chips+=1;
                        if !here.insert(target.as_str()) {
                            repeated+=1;
                            if repeated_examples.len()<3 {repeated_examples.push(format!("{tab} · {} · {target} repeats in {:?}",surface.name,block.text));}
                            continue;
                        }
                        let held=shown.entry(target).or_insert((block,0));
                        if held.1>0 {
                            repeated+=1;
                            if repeated_examples.len()<3 {repeated_examples.push(format!("{tab} · {} · {target} in {:?} after {:?}",surface.name,block.text,held.0.text));}
                        }
                        held.1+=1;
                    }}
                }
                if let Some(most)=shown.values().map(|(_,count)|*count).max().filter(|most|*most>=2) {
                    if worst.1==0||most*worst.1>worst.0*blocks.len() {worst=(most,blocks.len());}
                }
            }
        }
        any+=repeated;any_restating+=restating;
        row=row.value(tab.clone(),Cell::of(repeated,chips));
        restating_row=restating_row.value(tab.clone(),Cell::of(restating,chips));
        worst_row=worst_row.value(tab.clone(),Cell::of(worst.0,worst.1));
    }
    report.rows.push(row.gate(any==0,"P0.3, P1"));
    report.rows.push(restating_row.gate(any_restating==0,"P1"));
    if !repeated_examples.is_empty() {report.notes.push(format!("repeated chips, first three:\n{}",repeated_examples.join("\n")));}
    if !restated.is_empty() {report.notes.push(format!("chips restating their line, first three:\n{}",restated.join("\n")));}
    report.rows.push(worst_row.watch());
}

/// Links that point again at a target already linked in the same paragraph, row or card.
fn links(rendered:&Rendered,report:&mut Report) {
    let mut offenders=BTreeMap::<(&str,String,String),usize>::new();
    let mut row=Row::new("links-repeating-in-card","links to a target already linked in the same paragraph, row or card","at most 5.0%");
    let mut worst=0;
    let mut tabs:Vec<String>=rendered.tabs.iter().map(|tab|tab.key.clone()).collect();tabs.push(LIBRARY.to_owned());
    for tab in &tabs {
        let (mut links,mut repeated)=(0usize,0usize);
        for surface in page_surfaces(rendered,tab) {
            // A card is the outermost row, item or paragraph around a link; a link in none is judged with the line it stands in.
            let mut seen=BTreeSet::<(bool,usize,&str)>::new();
            for (at,block) in surface.blocks.iter().enumerate() {
                for link in block.links.iter().filter(|link|!link.own_words) {
                    links+=1;
                    let card=if link.card>0 {(true,link.card,link.target.as_str())} else {(false,at,link.target.as_str())};
                    if !seen.insert(card) {repeated+=1;*offenders.entry((surface.group,block.tag.clone(),block.class.clone())).or_default()+=1;}
                }
            }
        }
        let cell=Cell::share(repeated,links);worst=worst.max(cell.number);
        row=row.value(tab.clone(),cell);
    }
    report.rows.push(row.gate(worst<=50,"P1"));
    let mut worst_blocks:Vec<_>=offenders.into_iter().collect();
    worst_blocks.sort_by_key(|(key,count)|(std::cmp::Reverse(*count),key.clone()));
    if !worst_blocks.is_empty() {report.notes.push(format!("repeated links, by surface and block:\n{}",worst_blocks.iter().take(12).map(|((group,tag,class),count)|format!("  {count:6}  {group} · {tag}.{class}")).collect::<Vec<_>>().join("\n")));}
}

/// Rows of a sheet's grid of facts whose words are the opening line's.
fn rows(rendered:&Rendered,report:&mut Report) {
    let (mut held,mut restated)=(0usize,0usize);
    let mut examples=Vec::<String>::new();
    for surface in rendered.surfaces.iter().filter(|surface|surface.tab==LIBRARY) {
        let opening=surface.blocks.iter().find(|block|block.tag=="p"&&block.class=="lede");
        let lede=opening.map(|block|words(&block.text)).unwrap_or_default();
        // What the opening line links: a row that links something else adds a way in.
        let opened:BTreeSet<&str>=opening.map(|block|block.links.iter().map(|link|link.target.as_str()).collect()).unwrap_or_default();
        // The opening line speaks for the rows before any heading.
        for block in surface.blocks.iter().take_while(|block|!is_heading(block)).filter(|block|block.tag=="dd") {
            let said=words(&block.text);
            if said.len()<8||!said.contains(' ') {continue;}
            held+=1;
            if contains_words(&lede,&said)&&!block.links.iter().any(|link|!opened.contains(link.target.as_str())) {
                restated+=1;
                if examples.len()<3 {examples.push(format!("  {} · {:?}",surface.name,block.text.chars().take(80).collect::<String>()));}
            }
        }
    }
    report.rows.push(Row::new("rows-restating-the-lede","rows of facts, before the first heading, whose words are the sheet's opening line's","0").value(LIBRARY,Cell::of(restated,held)).gate(restated==0,"P1"));
    if !examples.is_empty() {report.notes.push(format!("rows restating the lede, first three:\n{}",examples.join("\n")));}
}

/// What hovering over a mention of a sheet's entry says: its own tip, or else its opening line.
fn tooltip_of(surface:&Surface,head:&super::html::EntryHead)->String {
    let tip=head.tip.trim();
    if !tip.is_empty() {return tip.to_owned();}
    surface.blocks.first().filter(|block|block.tag=="p"&&block.class=="lede").map_or_else(String::new,|block|block.text.clone())
}

/// Whether a tooltip's chain of links runs back to a tooltip already in it, from `at`.
fn loops(at:&str,graph:&BTreeMap<&str,Vec<&str>>,path:&mut Vec<String>,known:&mut BTreeSet<String>)->bool {
    if path.iter().any(|held| held==at) {return true;}
    if known.contains(at) {return false;}
    path.push(at.to_owned());
    let found=graph.get(at).is_some_and(|next|next.iter().any(|to| loops(to,graph,path,known)));
    path.pop();
    known.insert(at.to_owned());
    found
}

/// Tooltips that say nothing the reader does not already see, sheets that are only their own tooltip,
/// and tooltips that open other tooltips.
fn tooltips(rendered:&Rendered,report:&mut Report) {
    let (mut entries,mut weak,mut own,mut only,mut silent,mut folded)=(0usize,0usize,0usize,0usize,0usize,0usize);
    let mut examples=Vec::<String>::new();
    // The links a tooltip carries from its sheet: its list of effects.
    let mut carried=BTreeMap::<&str,Vec<&str>>::new();
    for surface in rendered.surfaces.iter().filter(|surface|surface.tab==LIBRARY) {
        let Some(head)=&surface.head else {continue;};
        if super::super::sheets::is_view(&head.key) {continue;}
        entries+=1;
        let tip=tooltip_of(surface,head);
        // The page shows no tooltip for an entry that has nothing to say, so none is empty.
        silent+=usize::from(tip.is_empty());
        let weak_tip=!tip.is_empty()&&(tip.eq_ignore_ascii_case("reasons")||words(&tip)==words(&head.title));
        weak+=usize::from(weak_tip);
        if weak_tip&&examples.len()<3 {examples.push(format!("{} ({}): tooltip {tip:?}",head.key,head.title));}
        let body:Vec<&Block>=surface.blocks.iter().filter(|block|!is_heading(block)).collect();
        folded+=usize::from(!head.parent.is_empty());
        only+=usize::from(body.is_empty()&&head.parent.is_empty());
        let is_own=!tip.is_empty()&&body.len()==1&&body[0].class=="lede"&&body[0].text.trim()==tip;
        own+=usize::from(is_own);
        if is_own&&examples.len()<6 {examples.push(format!("{} ({}) is only its tooltip {tip:?}",head.key,head.title));}
        let links:Vec<&str>=surface.blocks.iter().flat_map(|block|&block.links).filter(|link|link.effect&&link.target!=head.key).map(|link|link.target.as_str()).collect();
        if !links.is_empty() {carried.insert(surface.name.as_str(),links);}
    }
    let nested=carried.iter().filter(|(_,links)|links.iter().any(|to|carried.contains_key(to))).count();
    let (mut cyclic,mut known)=(0usize,BTreeSet::new());
    for key in carried.keys() {if loops(key,&carried,&mut Vec::new(),&mut known) {cyclic+=1;}}
    report.rows.push(Row::new("tooltips-saying-nothing","tooltips that read 'Reasons' or are the label they hang from","0").value(LIBRARY,Cell::of(weak,entries)).gate(weak==0,"P1"));
    report.rows.push(Row::new("mentions-without-a-tooltip","entries with nothing to say on hover, whose mentions show no tooltip","watch").value(LIBRARY,Cell::of(silent,entries)).watch());
    report.rows.push(Row::new("sheets-that-are-their-tooltip","sheets whose whole body is their tooltip (they are stored as the tooltip alone)","0").value(LIBRARY,Cell::of(own,entries)).gate(own==0,"P1"));
    report.rows.push(Row::new("sheets-stored-as-their-tooltip","entries stored as a tooltip alone, which a click on a mention pins","watch").value(LIBRARY,Cell::of(only,entries)).watch());
    report.rows.push(Row::new("terms-folded-into-a-sheet","entries whose explanation is kept in the sheet they belong under: their tooltip stays, a click opens that sheet at the term","watch").value(LIBRARY,Cell::of(folded,entries)).watch());
    report.rows.push(Row::new("sheets-with-a-body","entries that are a sheet of their own (neither a tooltip alone nor folded into another)","watch").value(LIBRARY,Cell::of(entries-only-folded,entries)).watch());
    report.rows.push(Row::new("tooltips-opening-tooltips","tooltips with a link in them whose own tooltip has links, and tooltips that lead back to themselves","0").value(LIBRARY,Cell::text(format!("{nested} nested, {cyclic} in a cycle (of {} with links)",carried.len()),i64::try_from(nested+cyclic).expect("a count fits"))).gate(nested+cyclic==0,"P1"));
    if !examples.is_empty() {report.notes.push(format!("tooltips saying nothing, and sheets that are only their tooltip:\n{}",examples.iter().map(|line|format!("  {line}")).collect::<Vec<_>>().join("\n")));}
}

/// Sheets stored under one key more than once, and those told once so far where tabs would have differed.
fn variants(rendered:&Rendered,report:&mut Report) {
    let mut held=BTreeMap::<&str,usize>::new();
    for surface in rendered.surfaces.iter().filter(|surface|surface.head.is_some()&&!super::super::sheets::is_view(&surface.name)) {*held.entry(surface.name.as_str()).or_default()+=1;}
    let extra:usize=held.values().map(|count|count-1).sum();
    let so_far=rendered.surfaces.iter().filter(|surface|surface.head.is_some()&&surface.blocks.last().is_some_and(|block|block.class=="asof")).count();
    report.rows.push(Row::new("sheets-with-several-bodies","extra copies stored of a sheet key (one body for each key)","0").value(LIBRARY,Cell::of(extra,held.len())).gate(extra==0,"P1"));
    report.rows.push(Row::new("sheets-told-so-far","sheets whose tabs would have told them differently, stored once with their as-of note","watch").value(LIBRARY,Cell::of(so_far,held.len())).watch());
}

pub fn measure(saved:&SavedRun,rendered:&Rendered,names:&Names,report:&mut Report) {
    day_sharing(rendered,report);
    deaths(saved,rendered,names,report);
    repetition(rendered,report);
    chips(rendered,report);
    links(rendered,report);
    rows(rendered,report);
    tooltips(rendered,report);
    variants(rendered,report);
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::surfaces::Voice;

    fn chapter(tab:&str,group:&'static str,lines:&[&str])->Surface {
        Surface {tab:tab.into(),served:vec![tab.into()],group,name:group.into(),voice:Voice::Told,blocks:lines.iter().map(|line|Block {tag:"p".into(),text:(*line).into(),..Block::default()}).collect(),chapter:None,head:None}
    }
    fn rendered(surfaces:Vec<Surface>)->Rendered {
        Rendered {surfaces,tabs:vec![super::super::surfaces::TabNames {key:"world".into()}]}
    }
    fn row<'r>(report:&'r Report,id:&str)->&'r Row {report.rows.iter().find(|row|row.id==id).unwrap_or_else(||panic!("no row {id}"))}

    #[test]
    fn a_chapter_that_tells_one_day_in_four_lines_shares_three_of_them() {
        let mut report=Report::default();
        day_sharing(&rendered(vec![chapter("world","thread",&["Day 22: A died.","Day 22, at dusk: B ran.","Day 22: C wept.","Day 23: D came home.","It began on day 22."])]),&mut report);
        let found=row(&report,"chapter-day-shared");
        assert_eq!(found.values[0].1.number,500,"two of four dated lines share a day with an earlier one");
        // Near miss: every dated line on its own day.
        let mut report=Report::default();
        day_sharing(&rendered(vec![chapter("world","thread",&["Day 22: A died.","Day 23: B ran.","Day 24: C wept."])]),&mut report);
        assert_eq!(row(&report,"chapter-day-shared").values[0].1.number,0);
    }

    #[test]
    fn a_clear_saying_no_one_was_lost_does_not_retell_a_death() {
        assert!(!tells_of_a_death("Nobody was lost taking it."));
        assert!(tells_of_a_death("Jiro Abe was lost to Illfang."));
    }

    #[test]
    fn a_chip_shown_again_in_one_section_is_a_repeat_and_one_per_section_is_not() {
        let with_chip=|text:&str,chip:&str|Block {tag:"p".into(),text:text.into(),chips:vec![super::super::html::Chip {text:chip.into(),targets:vec![chip.into()],after:text.len()}],..Block::default()};
        let mut section=chapter("world","thread",&[]);
        section.blocks=vec![with_chip("one","x1"),with_chip("two","x1"),with_chip("three","x1")];
        let mut report=Report::default();
        chips(&rendered(vec![section]),&mut report);
        assert_eq!(row(&report,"chips-repeated-in-section").status,super::super::table::Status::Fail);
        assert_eq!(row(&report,"chips-repeated-in-section").values[0].1.shown,"2 of 3");
        assert!(report.notes.iter().any(|note|note.contains("x1")&&note.contains("one")&&note.contains("two")));
        let mut section=chapter("world","thread",&[]);
        section.blocks=vec![with_chip("one","x1"),with_chip("two","x2")];
        let mut report=Report::default();
        chips(&rendered(vec![section]),&mut report);
        assert_eq!(row(&report,"chips-repeated-in-section").status,super::super::table::Status::Pass);
    }

    #[test]
    fn a_target_linked_twice_in_one_card_is_a_repeat_and_once_in_each_card_is_not() {
        let link=|target:&str|super::super::html::Link {target:target.into(),label:target.into(),in_chip:false,..Default::default()};
        let mut section=chapter("world","thread",&[]);
        section.blocks=vec![Block {tag:"p".into(),text:"x".into(),links:vec![link("p1"),link("p2"),link("p1")],..Block::default()}];
        let mut report=Report::default();
        links(&rendered(vec![section]),&mut report);
        assert_eq!(row(&report,"links-repeating-in-card").values[0].1.number,333);
        let mut section=chapter("world","thread",&[]);
        section.blocks=vec![Block {tag:"p".into(),text:"x".into(),links:vec![link("p1"),link("p2")],..Block::default()},Block {tag:"p".into(),text:"y".into(),links:vec![link("p1")],..Block::default()}];
        let mut report=Report::default();
        links(&rendered(vec![section]),&mut report);
        assert_eq!(row(&report,"links-repeating-in-card").status,super::super::table::Status::Pass);
    }

    #[test]
    fn a_headline_said_again_as_a_by_line_is_found_and_a_new_sentence_is_not() {
        let mut report=Report::default();
        repetition(&rendered(vec![chapter("world","front page",&["Day 31: Daichi Yamada led the company at the Chamber.","Day 6: A wolf killed Dale in West Field.","Daichi Yamada: Daichi Yamada led the company at the Chamber.","Mio Tanaka: Mio Tanaka sat by the fire for a while."])]),&mut report);
        assert_eq!(row(&report,"headline-in-by-line").values[0].1.shown,"1 of 2");
    }

    #[test]
    fn a_gazette_that_tells_one_thing_of_many_people_repeats_its_shape() {
        let mut report=Report::default();
        repetition(&rendered(vec![chapter("world","gazette",&["Day 54, Urbus: Yuna Tanaka found, that a day without it had become a day to be got through. Keita abandoned the raid.","Day 55, Urbus: Koharu Abe found, that a day without it had become a day to be got through. Dale sold loot at the market.","Day 56, Tolbana: Aoi Sasaki ended the infection Dale carried, and nobody was lost."])]),&mut report);
        assert_eq!(row(&report,"gazette-repeated-shapes").values[0].1.shown,"1 of 5");
    }

    #[test]
    fn neighbours_of_one_shape_and_mirrored_pairs_are_counted() {
        let mut report=Report::default();
        repetition(&rendered(vec![chapter("world","thread",&["Argo and Lind became friends at the inn.","Lind and Argo became friends at the inn.","Kibaou won 3 fights in West Field.","Dale won 5 fights in East Hills.","The wolf bit Kibaou on the arm."])]),&mut report);
        assert_eq!(row(&report,"mirrored-pairs").values[0].1.number,1);
        assert_eq!(row(&report,"same-shape-neighbours").values[0].1.number,2);
    }
}

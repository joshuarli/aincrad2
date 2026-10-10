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

fn is_heading(block:&Block)->bool {matches!(block.tag.as_str(),"h1"|"h2"|"h3"|"h4"|"h5"|"h6"|"summary")}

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
const DEATH_WORDS:&[&str]=&["died","death","killed","fell ","mourn","stood over","was lost","lost to","bled out","bleeding out","widowed","never came back","left on the ground"];

/// Lines of the page's reading column that tell one person's death, in how many sections and
/// how many lines, for the person it is told most about.
fn deaths(saved:&SavedRun,rendered:&Rendered,names:&Names,report:&mut Report) {
    let dead:Vec<_>=saved.world.players.iter().filter(|player|matches!(player.life,Life::Dead {..})).map(|player|player.id).collect();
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
            for block in surface.blocks.iter().filter(|block|!is_heading(block)&&DEATH_WORDS.iter().any(|word|block.text.contains(word))) {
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
        for surface in page_surfaces(rendered,tab).filter(|surface|surface.group!="masthead") {
            let lines:Vec<&Block>=surface.blocks.iter().filter(|block|!is_heading(block)&&block.tag=="p"&&block.text.split_whitespace().count()>=4).collect();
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

/// Chips shown again inside one section, and the paragraphs a single chip is hung on.
fn chips(rendered:&Rendered,report:&mut Report) {
    let mut row=Row::new("chips-repeated-in-section","chips that repeat a target an earlier chip of the same section already showed","0");
    let mut worst_row=Row::new("chip-on-every-paragraph","the most paragraphs of one section that carry one chip","watch");
    let mut any=0;
    let mut tabs:Vec<String>=rendered.tabs.iter().map(|tab|tab.key.clone()).collect();tabs.push(LIBRARY.to_owned());
    for tab in &tabs {
        let (mut chips,mut repeated)=(0usize,0usize);
        let mut worst=(0usize,0usize);
        for surface in page_surfaces(rendered,tab) {
            // A sheet is cut into sections at its headings; a chapter or a panel is one.
            let mut sections=BTreeMap::<&str,Vec<&Block>>::new();
            for block in surface.blocks.iter().filter(|block|!is_heading(block)) {
                let key=if surface.tab==LIBRARY {block.under.as_str()} else {""};
                sections.entry(key).or_default().push(block);
            }
            for blocks in sections.values() {
                let mut shown=BTreeMap::<&str,usize>::new();
                for block in blocks {
                    let mut here=BTreeSet::new();
                    for chip in &block.chips {for target in &chip.targets {
                        chips+=1;
                        if !here.insert(target.as_str()) {repeated+=1;continue;}
                        let held=shown.entry(target).or_default();
                        if *held>0 {repeated+=1;}
                        *held+=1;
                    }}
                }
                if let Some(most)=shown.values().max().copied().filter(|most|*most>=2) {
                    if most as f64/blocks.len().max(1) as f64>worst.0 as f64/worst.1.max(1) as f64 || worst.1==0 {worst=(most,blocks.len());}
                }
            }
        }
        any+=repeated;
        row=row.value(tab.clone(),Cell::of(repeated,chips));
        worst_row=worst_row.value(tab.clone(),Cell::of(worst.0,worst.1));
    }
    report.rows.push(row.gate(any==0,"P0.3"));
    report.rows.push(worst_row.watch());
}

/// Links that point again at a target already linked in the same paragraph, row or card.
fn links(rendered:&Rendered,report:&mut Report) {
    let mut row=Row::new("links-repeating-in-card","links to a target already linked in the same paragraph, row or card","at most 5.0%");
    let mut worst=0;
    let mut tabs:Vec<String>=rendered.tabs.iter().map(|tab|tab.key.clone()).collect();tabs.push(LIBRARY.to_owned());
    for tab in &tabs {
        let (mut links,mut repeated)=(0usize,0usize);
        for surface in page_surfaces(rendered,tab) {
            for block in &surface.blocks {
                let mut seen=BTreeSet::new();
                for link in &block.links {
                    links+=1;
                    if !seen.insert(link.target.as_str()) {repeated+=1;}
                }
            }
        }
        let cell=Cell::share(repeated,links);worst=worst.max(cell.number);
        row=row.value(tab.clone(),cell);
    }
    report.rows.push(row.gate(worst<=50,"P1"));
}

/// Tooltips that say nothing the reader does not already see, and sheets that are only their own tooltip.
fn tooltips(rendered:&Rendered,report:&mut Report) {
    let (mut entries,mut weak,mut own,mut silent)=(0usize,0usize,0usize,0usize);
    let mut examples=Vec::<String>::new();
    for surface in rendered.surfaces.iter().filter(|surface|surface.tab==LIBRARY) {
        let Some(head)=&surface.head else {continue;};
        entries+=1;
        let tip=head.tip.trim();
        silent+=usize::from(tip.is_empty());
        let weak_tip=tip.eq_ignore_ascii_case("reasons")||(!tip.is_empty()&&tip==head.title.trim());
        weak+=usize::from(weak_tip);
        if weak_tip&&examples.len()<3 {examples.push(format!("{} ({}): tooltip {tip:?}",head.key,head.title));}
        let body:Vec<&str>=surface.blocks.iter().filter(|block|!is_heading(block)).map(|block|block.text.as_str()).collect();
        own+=usize::from(!tip.is_empty()&&body.len()==1&&body[0].trim()==tip);
    }
    report.rows.push(Row::new("tooltips-saying-nothing","tooltips that read 'Reasons' or are the label they hang from","0").value(LIBRARY,Cell::of(weak,entries)).gate(weak==0,"P0.10, P1"));
    report.rows.push(Row::new("sheets-without-a-tooltip","sheets a mention opens that carry no tooltip (a mention of them says nothing on hover)","watch").value(LIBRARY,Cell::of(silent,entries)).watch());
    report.rows.push(Row::new("sheets-that-are-their-tooltip","sheets whose whole body is their tooltip","0").value(LIBRARY,Cell::of(own,entries)).watch());
    if !examples.is_empty() {report.notes.push(format!("tooltips saying nothing, first three:\n{}",examples.iter().map(|line|format!("  {line}")).collect::<Vec<_>>().join("\n")));}
}

/// Sheets whose body differs from one tab to another.
fn variants(rendered:&Rendered,report:&mut Report) {
    let keys=rendered.surfaces.iter().filter(|surface|surface.head.is_some()).map(|surface|&surface.name).collect::<BTreeSet<_>>().len();
    let extra:usize=rendered.variants.iter().map(|(_,bodies)|bodies.len()-1).sum();
    report.rows.push(Row::new("sheets-with-several-bodies","sheet keys whose body differs between tabs (extra copies stored)","0").value(LIBRARY,Cell::text(format!("{} of {keys} ({extra} extra copies)",rendered.variants.len()),i64::try_from(rendered.variants.len()).expect("a count fits"))).watch());
}

pub fn measure(saved:&SavedRun,rendered:&Rendered,names:&Names,report:&mut Report) {
    day_sharing(rendered,report);
    deaths(saved,rendered,names,report);
    repetition(rendered,report);
    chips(rendered,report);
    links(rendered,report);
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
        Rendered {surfaces,tabs:vec![super::super::surfaces::TabNames {key:"world".into()}],variants:Vec::new()}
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
    fn a_chip_shown_again_in_one_section_is_a_repeat_and_one_per_section_is_not() {
        let with_chip=|text:&str,chip:&str|Block {tag:"p".into(),text:text.into(),chips:vec![super::super::html::Chip {text:chip.into(),targets:vec![chip.into()]}],..Block::default()};
        let mut section=chapter("world","thread",&[]);
        section.blocks=vec![with_chip("one","x1"),with_chip("two","x1"),with_chip("three","x1")];
        let mut report=Report::default();
        chips(&rendered(vec![section]),&mut report);
        assert_eq!(row(&report,"chips-repeated-in-section").status,super::super::table::Status::Fail);
        assert_eq!(row(&report,"chips-repeated-in-section").values[0].1.shown,"2 of 3");
        let mut section=chapter("world","thread",&[]);
        section.blocks=vec![with_chip("one","x1"),with_chip("two","x2")];
        let mut report=Report::default();
        chips(&rendered(vec![section]),&mut report);
        assert_eq!(row(&report,"chips-repeated-in-section").status,super::super::table::Status::Pass);
    }

    #[test]
    fn a_target_linked_twice_in_one_card_is_a_repeat_and_once_in_each_card_is_not() {
        let link=|target:&str|super::super::html::Link {target:target.into(),label:target.into(),in_chip:false};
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

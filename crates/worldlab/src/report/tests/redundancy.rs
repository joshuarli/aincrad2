//! The page's redundancy policy over a rendered run: what a card links, what a section shows as a
//! chip, what a tooltip says, what is stored as a sheet, and how a long list is folded.
use super::*;
use a2_analysis::told::Rule;
use crate::report::prose::{self,Status};

/// The rows of the prose gate that hold the policy, each with what it checks.
const POLICY:&[(&str,&str)]=&[
    ("links-repeating-in-card","a target is linked once in a card, a heading's links are not repeated under it, and a sheet does not link itself"),
    ("chips-repeated-in-section","a chip is shown once to a section, and once to a sheet"),
    ("chips-restating-their-line","a chip says something its line does not"),
    ("tooltips-saying-nothing","no tooltip reads 'Reasons' or is the label it hangs from"),
    ("tooltips-opening-tooltips","a tooltip is one level deep and never leads back to itself"),
    ("sheets-that-are-their-tooltip","a sheet that is only its tooltip is stored as the tooltip"),
    ("sheets-with-several-bodies","a key has one body"),
];

#[test]
fn a_rendered_run_meets_the_redundancy_policy_on_every_tab_and_sheet() {
    let (saved,_)=climb();
    let report=prose::measure(saved,true);
    for (id,rule) in POLICY {
        let row=report.rows.iter().find(|row|row.id==*id).unwrap_or_else(||panic!("the gate has no row {id}"));
        assert_eq!(row.status,Status::Pass,"{rule}: {id} reads {}",row.shown());
        // A policy that was measured on nothing has not been met.
        assert!(row.values.iter().any(|(_,cell)|!cell.shown.starts_with("0 of 0")&&!cell.shown.ends_with("(0/0)")),"{id} measured nothing: {}",row.shown());
    }
}

#[test]
fn a_long_list_shows_its_first_rows_and_folds_the_rest_into_a_disclosure() {
    let saved=fixture();let ctx=context(&saved);
    let rows=|count:usize|(1..=count).map(|row|format!("row {row}")).collect::<Vec<_>>();
    // Up to six rows are all shown, one to a line, and nothing is folded.
    let few=ctx.more(rows(6),6);
    assert!(few.contains("row 6")&&!few.contains("<details")&&!few.contains("more"),"{few}");
    // Seven are four and a disclosure that says how many it holds and holds them.
    let many=ctx.more(rows(7),7);
    let (shown,folded)=many.split_once("<details class=\"more\"><summary>and 3 more</summary>").expect("the rest is behind a disclosure that counts it");
    assert!(shown.contains("row 4")&&!shown.contains("row 5"),"{shown}");
    assert!(folded.starts_with("row 5")&&folded.contains("row 7")&&folded.ends_with("</details>"),"{folded}");
    // A list longer than the rows the sheet wrote says how many it left out, inside the disclosure.
    let long=ctx.more(rows(10),99);
    assert!(long.contains("<summary>and 95 more</summary>")&&long.contains("and 89 more not listed</details>"),"{long}");
}

#[test]
fn an_entry_that_is_only_its_tooltip_has_no_sheet_and_a_click_pins_the_tooltip() {
    let saved=fixture();let ctx=context(&saved);
    // A word with a line to say and nothing more, and a rule with figures behind it.
    ctx.mention(Word::Level);
    ctx.mention(Rule::Gauge(saved.battle.core.vitality));
    let library=ctx.library();
    let entries:Vec<&str>=library.split("<template ").skip(1).collect();
    let only:Vec<&&str>=entries.iter().filter(|entry|entry.contains(" data-only=\"tip\"")).collect();
    assert!(!only.is_empty(),"some entry is only its tooltip");
    for entry in only {
        let (head,body)=entry.split_once('>').unwrap();
        assert!(body.trim_start().starts_with("</template>"),"a tooltip-only entry carries no body: {entry}");
        let tip=head.split("data-tip=\"").nth(1).expect("it carries its tooltip").split('"').next().unwrap();
        assert!(!tip.is_empty()&&!tip.contains('<'),"the tooltip is plain words: {head}");
    }
    // An entry with figures behind its line is still a sheet.
    assert!(entries.iter().any(|entry|!entry.contains(" data-only=\"tip\"")&&entry.contains("<dl class=\"facts")),"an entry with facts keeps its sheet");
    // The page's script pins the tooltip of such an entry on a click, and gives the search a sheet of its words.
    let script=include_str!("../app.js");
    assert!(script.contains("library.get(keyOf(mention))?.dataset.only === 'tip'")&&script.contains("openTip(mention, null, true);"));
    assert!(script.contains("if (entry.dataset.only === 'tip') dialog.querySelector('.modal-body').append(tipLine('lede', entry.dataset.tip));"));
}

#[test]
fn a_sheet_the_tabs_would_have_told_differently_is_stored_once_and_says_when_it_is_told() {
    let (mut saved,first,second)=two_floors();saved.floors=vec![first,second];
    let html=render(&saved);
    let keys:Vec<&str>=templates(&html).into_iter().map(|(key,..)|key).filter(|key|!crate::report::sheets::is_view(key)).collect();
    let mut distinct=keys.clone();distinct.sort_unstable();distinct.dedup();
    assert_eq!(keys.len(),distinct.len(),"every sheet about a thing is stored under its key once");
    // The sheet of someone who changed between the tabs tells so, and is told as of the end.
    let sheet=entry_in(&html,"floor-1","p3");
    assert!(sheet.ends_with("</p>")&&sheet.contains("<p class=\"asof\">Told so far: day 9, at the end of the run.</p>"),"{sheet}");
    // A sheet both tabs would have told alike has no note.
    assert!(!entry_in(&html,"floor-2",&Ref::Term(Term::Word(Word::Level)).key()).contains("class=\"asof\""));
}

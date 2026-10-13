//! The report has no dropdowns: no sheet, ledger or fight hides content behind a control that opens it.
//! A page that runs long is summarised, so what needs summarising shows.
use super::*;

/// What would make a part of a page open and close: the elements, the script hooks and the classes
/// of the old collapsing widgets.
const COLLAPSING:&[&str]=&["<details","<summary","data-toggle","data-expand"];

fn assert_shown_whole(html:&str,what:&str) {
    // A fight's move sentence is the one disclosure the report keeps: it opens the blow's calculation.
    let html=&html.replace("<details class=\"hit\"","<div class=\"hit\"").replace("</summary>","</div>").replace("<summary>","<div>").replace("</details>","</div>");
    for marker in COLLAPSING {
        assert!(!html.contains(marker),"{what} carries `{marker}`: {}",html.find(marker).map(|at|&html[at.saturating_sub(120)..(at+200).min(html.len())]).unwrap_or_default());
    }
    // "and 37 more" is the one link to what a short list leaves out: an anchor that opens an entry, never a control
    // that opens the list in place; where there is nothing to open it is a plain count in a span.
    assert_eq!(html.matches("class=\"more\"").count(),html.matches("<a class=\"more\" data-ref=\"").count()+html.matches("<span class=\"more\">").count(),"{what} has a `more` that is neither a link to an entry nor a plain count");
}

/// A raid's sheet, and the sheet of the fight it won with its blows and their calculations.
#[test]
fn a_fight_and_an_outing_are_shown_whole() {
    let saved=super::expedition::raided();let ctx=context(&saved);
    let outing=sheet(&ctx,Ref::Expedition(a2_base::ids::ExpeditionId(0)));
    let fight=fight_sheet(&saved);
    assert!(outing.contains("data-kind=\"expedition\"")&&outing.contains("data-section=\"happened\""),"the fixture holds an outing with its log");
    assert!(fight.contains("data-battle-sheet")&&fight.contains("class=\"hit\"")&&fight.contains("class=\"calc\""),"the fixture holds a fight with blows and their calculations");
    assert_shown_whole(&outing,"an outing's sheet");
    assert_shown_whole(&fight,"a fight's sheet");
    assert_shown_whole(&hydrated_fight_sheet(&saved),"a fight's sheet with its references resolved");
    assert_shown_whole(&ctx.legacy_fight_sheet(&saved.world.fights[0]).body,"a fight's sheet with its references written out");
}

/// The page of a played run: a death with its half day, the decisions it weighed, the choice behind a life-story line, and a craft.
#[test]
fn a_death_a_decision_and_a_craft_are_shown_whole() {
    let (saved,html)=super::why::reasoned();
    assert!(html.contains("data-section=\"strip\""),"the run holds a death sheet");
    assert_shown_whole(html,"the page of a played run");
    // A craft record is a sheet of its own, opened from a person's work; every one is shown whole too.
    let ctx=context(saved);
    // The page offers a decision's why only where the death strip's plan has a digest that speaks, so the ledgers of the run's decisions
    // are drawn here from their own sheets: one that scored two courses or more is a scale of dots, shown whole.
    let ledger=saved.world.chronicle.iter().find(|event|ctx.why_has_sheet(event.id)&&crate::report::why::is_decision(&saved.content,event)&&ctx.decisions.behind(&saved.content,event).is_some_and(|decision|decision.options.len()>=2)).expect("the run holds a decision ledger");
    let ledger=sheet(&ctx,Ref::Why(ledger.id));
    assert!(ledger.contains("class=\"sc")&&ledger.contains("data-section=\"scale\""),"a decision's sheet draws its courses on a scale");
    assert_shown_whole(&ledger,"a decision's ledger");
    let mut crafts=0;
    for field in ctx.fields().iter().filter(|field|field.skill.is_some_and(|skill|ctx.is_craft(skill))) {
        let skill=field.skill.expect("a craft field names its skill");
        for placing in &field.placings {
            let entry=ctx.craft_sheet(placing.player,skill);
            assert_shown_whole(&entry.body,"a craft record");
            crafts+=1;
        }
    }
    assert!(crafts>0,"the run holds a craft record");
}

#[test]
fn a_crime_ledger_is_shown_whole() {
    let mut saved=fixture();
    for step in 1..=8 {
        let crime=super::crime::theft(&mut saved,100*step,Vec::new(),false);
        saved.world.crimes.ledger.push(crime);
    }
    let html=render(&saved);
    assert!(html.contains("data-part=\"thefts\""),"the fixture holds a ledger with a part");
    assert_shown_whole(&html,"the crime ledger");
}

/// The page's script and style serve no collapsing widget: nothing is left to toggle.
#[test]
fn the_script_and_style_serve_no_dropdown() {
    let script=include_str!("../app.js");let style=Assets::built_in().style.as_str();
    // Only a fight's move sentence opens in place; its script and style are the only mentions allowed.
    let without=|text:&str,exempt:&str|text.lines().filter(|line|!line.contains(exempt)).collect::<Vec<_>>().join("\n");
    let (script,style)=(&without(script,"details.hit"),&without(style,".hit"));
    for (what,text) in [("the script",script),("the style",style)] {
        for marker in ["details","HTMLDetailsElement","<summary"] {assert!(!text.contains(marker),"{what} still mentions `{marker}`");}
    }
    // Nothing is opened in place by a click: no opened-in-place note, and no control that marks a part of the page as expanded.
    assert!(!script.contains("why-open")&&!script.contains("toggleWhy"),"the script still opens a why in place");
    assert!(!script.contains("aria-expanded', 'true'"),"the script still marks something as expanded by a click");
    assert!(!style.contains("> summary")&&!style.contains("summary::"),"the style still styles a summary");
}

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
    ("rows-restating-the-lede","a row of facts says something its sheet's opening line and the rows before it do not"),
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
fn an_entry_that_opens_nothing_is_not_stored_as_a_sheet() {
    let saved=fixture();
    let page=super::super::fragments::expand_for_test(&compact_render(&saved));
    // Every `<template data-sheet>` has something to open; the rest are bare elements kept together for the script.
    let sheets:Vec<&str>=page.split("<template data-sheet=\"").skip(1).collect();
    assert!(!sheets.is_empty());
    for sheet in &sheets {
        let (head,rest)=sheet.split_once('>').unwrap();
        assert!(!rest.starts_with("</template>"),"a sheet with no body is no sheet: {head}");
    }
    let names=page.split("<div id=\"report-names\" hidden>").nth(1).expect("the names are kept together").split("</div>").next().unwrap();
    assert!(names.contains("<s-n data-sheet=\"")&&names.contains("data-tip=\""),"{names}");
    assert!(!names.contains("<template"));
    // The script reads them as entries with nothing in them.
    assert!(include_str!("../app.js").contains("#report-names > [data-sheet]"));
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
    assert!(sheet.ends_with("</p>")&&sheet.contains("<p class=\"asof\" data-tab=\"world\">Told so far: day 9, at the end of the run.</p>"),"{sheet}");
    // A sheet both tabs would have told alike has no note.
    assert!(!entry_in(&html,"floor-2",&Ref::Term(Term::Word(Word::Col)).key()).contains("class=\"asof\""));
}

#[test]
fn a_technique_a_family_grants_is_a_sheet_of_its_own_and_a_status_is_kept_in_the_glossary() {
    let saved=fixture();let ctx=context(&saved);
    let pack=&saved.battle;
    // A technique that a weapon family grants is a sheet of its own, which its weapon type's sheet links to one to a line.
    let (family,technique)=pack.families.iter().enumerate().find_map(|(at,family)|family.abilities.first().map(|ability|(at,*ability))).expect("a weapon family grants a technique");
    let (family_key,move_key)=(Ref::Term(Term::Rule(a2_analysis::told::Rule::Family(a2_battle::FamilyId(family as u8)))).key(),Ref::Term(Term::Rule(a2_analysis::told::Rule::Ability(technique))).key());
    ctx.mention(a2_analysis::told::Rule::Ability(technique));
    ctx.mention(a2_analysis::told::Rule::Family(a2_battle::FamilyId(family as u8)));
    let status=saved.battle.core.staggered.expect("the rules have a staggered status");
    ctx.mention(a2_analysis::told::Rule::Status(status));
    let library=ctx.library();
    let status_key=Ref::Term(Term::Rule(a2_analysis::told::Rule::Status(status))).key();
    let weapon_type=saved.world.links.family_types[family].expect("the family is a weapon type");
    let type_key=Ref::Term(Term::WeaponType(weapon_type)).key();
    let head=library.split(&format!("data-sheet=\"{status_key}\"")).nth(1).unwrap().split("</template>").next().unwrap();
    assert!(head.contains(" data-parent=\"glossary-conditions-all\""),"{status_key} says where it is kept: {head}");
    assert!(head.split_once('>').unwrap().1.is_empty(),"{status_key} has no body of its own");
    assert!(sheet_in(&library,"glossary-conditions-all").contains(&format!(" data-fold=\"{status_key}\"")),"the glossary holds {status_key}");
    let technique_sheet=sheet_in(&library,&move_key);
    assert!(!technique_sheet.contains(" data-parent="),"a technique only a family grants is no fold of the weapon type: {technique_sheet}");
    assert!(!sheet_in(&library,&type_key).contains(&format!("data-fold=\"{move_key}\"")),"the weapon type links to it and keeps no card of it");
    // A mention of it is still a term mention, and the key is not stored twice.
    assert_eq!(library.matches(&format!("data-sheet=\"{move_key}\"")).count(),1);
    // A weapon family and its weapon type are sheets of their own.
    assert!(!sheet_in(&library,&family_key).contains(" data-parent=")&&!sheet_in(&library,&type_key).contains(" data-parent="));
}

#[test]
fn a_tell_is_only_its_tooltip_and_a_place_no_one_has_been_to_is_a_name_in_the_index_of_such_places() {
    let saved=fixture();let ctx=context(&saved);
    let cue=a2_battle::CueId(0);
    ctx.mention(a2_analysis::told::Rule::Cue(cue));
    let (visited,unvisited)=(saved.content.population.start,saved.content.locations.iter().map(|place|place.id).find(|place|ctx.unvisited(*place)&&*place!=saved.content.population.start).expect("a place nobody has been to"));
    assert!(!ctx.unvisited(visited),"the town everyone began in has been visited");
    ctx.mention(Ref::Location(visited));ctx.mention(Ref::Location(unvisited));
    ctx.mention(Ref::Index(sheets::IndexPart::Places));
    let library=ctx.library();
    let cue_key=Ref::Term(Term::Rule(a2_analysis::told::Rule::Cue(cue))).key();
    let tell=sheet_in(&library,&cue_key);
    assert!(tell.contains(" data-only=\"tip\"")&&!tell.contains(" data-parent="),"a tell is its tooltip: {tell}");
    assert!(tip_of(&library,&cue_key).contains("Shown by"),"and the tooltip says which techniques show it");
    // The place nobody has stood in is its description and nothing more, a name in the index; the town is a sheet.
    let away_key=Ref::Location(unvisited).key();
    let away=sheet_in(&library,&away_key);
    assert!(away.contains(" data-only=\"tip\"")&&!away.contains(" data-parent="),"{away}");
    assert!(!tip_of(&library,&away_key).is_empty(),"its tooltip is what it is like");
    let index=sheet_in(&library,"index-places");
    assert!(index.contains("class=\"matrix places-matrix\"")&&index.contains(&format!("data-ref=\"{away_key}\"")),"{index}");
    assert!(!index.contains(&format!("data-ref=\"{}\"",Ref::Location(visited).key())),"a place someone has been to is not in it");
    let visited_sheet=sheet_in(&library,&Ref::Location(visited).key());
    assert!(!visited_sheet.contains(" data-parent=")&&!visited_sheet.contains(" data-only="));
    assert!(!index.contains("None of the")&&!index.contains("Visited by"),"it does not count visitors that are none");
}

#[test]
fn the_page_opens_a_folded_term_at_its_place_in_the_sheet_it_is_kept_in() {
    let script=include_str!("../app.js");
    let open=script.split("function openModal(key, from) {").nth(1).unwrap().split("\n}\n").next().unwrap();
    assert!(open.contains("const parent = library.get(key).dataset.parent;")&&open.contains("openModal(parent, from)")&&open.contains("`[data-fold=\"${CSS.escape(key)}\"]`")&&open.contains("fold.scrollIntoView("));
    // A term folded in is told beside its name in the words of its tooltip, which are not said twice in the markup.
    assert!(script.contains("const said = fold.querySelector(':scope > .lede') ? '' : library.get(fold.dataset.fold)?.dataset.tip;"));
    let search=include_str!("../search.js");
    assert!(search.contains("node.hasAttribute('data-fold')"),"the sheet is not found by the words of what is folded into it");
}

#[test]
fn a_creature_links_the_rules_it_fights_by_and_the_terms_of_that_fight_are_kept_under_them() {
    let saved=fixture();let ctx=context(&saved);
    let (monster,species)=saved.world.links.monsters.iter().enumerate().find_map(|(at,species)|species.map(|species|(a2_base::ids::MonsterId(at as u16),species))).expect("a creature is a species in a fight");
    let rules=Ref::Term(Term::Rule(Rule::Species(species))).key();
    let creature=sheet(&ctx,Ref::Monster(monster));
    // The creature's own sheet is short and says where its fight is told; none of that fight is folded under it.
    assert!(creature.contains(&format!("<a class=\"more\" data-ref=\"{rules}\" data-kind=\"rules\">How it fights, by the rules of the fight</a>")),"{creature}");
    assert!(!creature.contains("class=\"fold\""),"no term of the fight is kept under a creature's sheet: {creature}");
    // The rules are a sheet of their own, and what the species fights with is kept under it.
    let species_def=&saved.battle.species[species.index()];
    let weapon=species_def.equipment.iter().find(|piece|saved.battle.equipment[piece.index()].natural).copied().expect("a species has a natural weapon");
    let weapon_key=Ref::Term(Term::Rule(Rule::Equipment(weapon))).key();
    ctx.mention(Rule::Equipment(weapon));
    let library=ctx.library();
    assert!(!sheet_in(&library,&rules).contains(" data-parent="),"the rules of a creature are a sheet of their own");
    let head=library.split(&format!("data-sheet=\"{weapon_key}\"")).nth(1).unwrap().split("</template>").next().unwrap();
    assert!(head.contains(&format!(" data-parent=\"{rules}\"")),"a natural weapon is kept under its species' rules: {head}");
}

#[test]
fn a_weapon_family_is_a_ladder_of_techniques_and_every_weapon_of_its_type() {
    let saved=fixture();let ctx=context(&saved);
    let family=a2_battle::FamilyId(saved.battle.families.iter().position(|family|family.abilities.len()>5).expect("a family with many techniques") as u8);
    let sheet=sheet(&ctx,Ref::Term(Term::Rule(Rule::Family(family))));
    let techniques=section_of(&sheet,"techniques").expect("the family has techniques");
    assert!(techniques.contains("class=\"ladder\""),"the techniques stand on the rungs that open them: {techniques}");
    assert!(techniques.contains("that need no proficiency</a>"),"the techniques that need none are one link: {techniques}");
    // Every weapon of the family's type is a row of its list, not five and a link to the rest.
    let kind=saved.world.links.family_types[family.index()].expect("the family is a weapon type");
    let weapons=saved.content.items.iter().filter(|item|matches!(item.kind,a2_content::ItemKind::Weapon)&&item.weapon_type==Some(kind)).count();
    let listed=section_of(&sheet,"weapons").expect("the family has weapons");
    assert_eq!(listed.matches("class=\"row\"").count(),weapons,"{listed}");
    assert!(!sheet.contains("class=\"fold\""),"no technique card is kept under a family's short sheet");
}

/// A person's tier is one meaning on the whole page: how they stand against the run's leader at the run's
/// end, so every surface of every tab gives the same person the same tier.
#[test]
fn a_person_has_one_tier_on_every_surface_of_every_tab() {
    let (saved,html)=climb();
    let mut tiers:std::collections::BTreeMap<&str,std::collections::BTreeSet<&str>>=std::collections::BTreeMap::new();
    for rest in html.split("data-ref=\"p").skip(1) {
        let (number,rest)=rest.split_once('"').unwrap();
        let Some(head)=rest.split('>').next() else {continue;};
        if !number.bytes().all(|byte|byte.is_ascii_digit())||!head.contains("data-kind=\"player\"") {continue;}
        if let Some(tier)=head.split("data-tier=\"").nth(1).and_then(|tier|tier.split('"').next()) {tiers.entry(number).or_default().insert(tier);}
    }
    assert!(!tiers.is_empty()&&saved.floors.len()>0);
    let split:Vec<_>=tiers.iter().filter(|(_,seen)|seen.len()>1).collect();
    assert!(split.is_empty(),"people with more than one tier on the page: {split:?}");
}

/// What a rule means for every part of a body is said once for the body, not again under each part.
#[test]
fn a_creatures_rules_say_how_a_vital_share_acts_once_not_under_each_part() {
    let saved=fixture();let ctx=context(&saved);
    let (species,body)=saved.battle.species.iter().enumerate().find_map(|(at,species)|(saved.battle.bodies[species.body.index()].parts.len()>2).then_some((a2_battle::SpeciesId(at as u16),species.body))).expect("a species has a body of several parts");
    ctx.mention(Rule::Species(species));ctx.mention(Term::Body(body));
    for part in 0..saved.battle.bodies[body.index()].parts.len() {ctx.mention(Rule::Part {body,part:a2_battle::PartId(part as u8)});}
    let library=ctx.library();
    // Each part's hover says it of that part; what is read on the sheet says it once at most, in the body's column of vitality.
    let kind=without_tags(sheet_in(&library,&Ref::Term(Term::Rule(Rule::Species(species))).key()));
    let plan=without_tags(sheet_in(&library,&Ref::Term(Term::Body(body)).key()));
    assert!(kind.matches("also comes off").count()<=1&&plan.matches("also comes off").count()<=1,"{kind} {plan}");
}

/// A kind of combatant, a move, a doctrine and a body plan are each drawn as what they are titled with, and not as the first creature
/// that uses them; a part of a body is a row of its body plan and opens it.
#[test]
fn the_rules_a_creature_fights_by_are_sheets_of_what_they_are_titled_with() {
    use a2_battle_text::pack::Standing;
    let saved=fixture();let ctx=context(&saved);
    let pack=&saved.battle;
    // A kind of combatant of the world that has a move above a basic action, and a body of more than one part.
    let (species,mover)=pack.species.iter().enumerate().find_map(|(at,def)|{
        let id=a2_battle::SpeciesId(at as u16);
        if !saved.world.links.monsters.contains(&Some(id))||pack.bodies[def.body.index()].parts.len()<2 {return None;}
        let moves=def.equipment.iter().flat_map(|piece|pack.equipment[piece.index()].abilities.iter()).chain(def.abilities.iter());
        moves.copied().find(|ability|saved.text.standing(pack,*ability)!=Standing::Basic).map(|ability|(id,ability))
    }).expect("a kind of combatant has a move that stands above a basic action");
    let def=&pack.species[species.index()];
    let kind_key=Ref::Term(Term::Rule(Rule::Species(species))).key();
    let move_key=Ref::Term(Term::Rule(Rule::Ability(mover))).key();
    let body_key=Ref::Term(Term::Body(def.body)).key();
    let doctrine_key=Ref::Term(Term::Doctrine(def.doctrine)).key();
    ctx.mention(Rule::Species(species));
    ctx.mention(Rule::Ability(mover));
    ctx.mention(Rule::Part {body:def.body,part:a2_battle::PartId(0)});
    let library=ctx.library();
    let kind=sheet_in(&library,&kind_key);
    assert!(kind.contains("class=\"phases\"")&&kind.contains("class=\"maneuver\"")&&kind.contains("data-title-of=\"m"),"the kind is its blows, its moves and its title's creature: {kind}");
    assert!(!kind.contains("class=\"fold\""),"nothing is folded under a kind of combatant: {kind}");
    // The move is the move: its own sheet, a clock of its tells, and it opens no creature.
    let head=library.split(&format!("data-sheet=\"{move_key}\"")).nth(1).unwrap().split("</template>").next().unwrap();
    assert!(head.contains("data-kind=\"technique\"")&&!head.contains(" data-parent="),"a move of a kind of combatant is a sheet of its own: {head}");
    let clock=sheet_in(&library,&move_key);
    assert!(clock.contains("class=\"strip\"")&&clock.contains("class=\"seg"),"{clock}");
    // The body plan is one bar and its parts, a row each; a part is a row of it and opens it.
    let body=sheet_in(&library,&body_key);
    let parts=pack.bodies[def.body.index()].parts.len();
    assert!(body.contains("class=\"shares\"")&&body.matches("<li class=\"prow\">").count()==parts,"every part is a row of its body plan: {body}");
    let part_key=Ref::Term(Term::Rule(Rule::Part {body:def.body,part:a2_battle::PartId(0)})).key();
    let part=library.split(&format!("data-sheet=\"{part_key}\"")).nth(1).unwrap().split("</template>").next().unwrap();
    assert!(part.contains(&format!(" data-parent=\"{body_key}\"")),"{part}");
    assert!(!body.contains(&format!("data-fold=\"{part_key}\"")),"a part is drawn in its body, not folded under it");
    // The doctrine lists its rules in order, each once.
    let doctrine=sheet_in(&library,&doctrine_key);
    assert!(doctrine.contains("class=\"rules\"")==!pack.doctrines[def.doctrine.index()].rules.is_empty());
    assert_eq!(doctrine.matches("<li><span>").count(),pack.doctrines[def.doctrine.index()].rules.len(),"{doctrine}");
}

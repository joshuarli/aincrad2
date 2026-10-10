//! The words of the sheets that are not stories: counts, titles, ledgers and the notes a
//! reader must never meet.
use super::*;
use a2_base::ids::PlayerId;
use a2_sim::state::FactKey;

#[test]
fn a_count_is_grouped_and_agrees_with_its_noun_at_nought_one_two_and_many() {
    use super::super::works::{ordinal,plural};
    assert_eq!(plural(0,"way","ways"),"0 ways");
    assert_eq!(plural(1,"way","ways"),"1 way");
    assert_eq!(plural(2,"way","ways"),"2 ways");
    assert_eq!(plural(1718,"way","ways"),"1,718 ways");
    assert_eq!(plural(29051u32,"col","col"),"29,051 col");
    // Places beyond the fourth are numerals, and the numerals agree: 21st, 22nd, 23rd, 11th.
    assert_eq!([ordinal(1),ordinal(4),ordinal(5),ordinal(11),ordinal(21),ordinal(22),ordinal(23)],["first","fourth","5th","11th","21st","22nd","23rd"]);
    assert_eq!(super::super::places::meetings_said(1000),"1 meeting an hour of hunting");
    assert_eq!(super::super::places::meetings_said(2000),"2 meetings an hour of hunting");
    assert_eq!(super::super::places::meetings_said(500),"0.5 meetings an hour of hunting");
}

#[test]
fn a_place_sheet_says_its_level_band_and_its_meetings_without_jargon_or_a_wrong_number() {
    let (saved,_)=climb();let ctx=context(saved);
    let mut met=0;
    for place in &saved.content.locations {
        let sheet=unlinked(&sheet(&ctx,Ref::Location(place.id)));
        match (place.level_min==place.level_max,place.level_max>0) {
            (true,true)=>assert!(sheet.contains(&format!("Level {}<",place.level_max))&&!sheet.contains(&format!("Levels {0}–{0}",place.level_max)),"{sheet}"),
            (false,true)=>assert!(sheet.contains(&format!("Levels {}–{}",place.level_min,place.level_max)),"{sheet}"),
            _=>{},
        }
        assert!(!sheet.contains("1 meetings")&&!sheet.contains("groups at once"),"{sheet}");
        met+=usize::from(sheet.contains(" an hour of hunting"));
    }
    assert!(met>0,"some place has something living in it");
}

#[test]
fn a_fact_of_a_trap_or_a_hidden_room_is_named_by_what_it_is_and_where() {
    let (saved,_)=climb();let ctx=context(saved);let content=&saved.content;
    for (fact,thing,opening) in [("trap-set","trap","where the "),("hidden-room","room","the hidden ")] {
        let kind=content.facts.iter().find(|known|known.name==fact).expect("the pack has the fact").id;
        let said=ctx.fact_name(FactKey {kind,a:0,b:0});
        assert!(said.starts_with(opening)&&!said.contains('0')&&!said.contains('{'),"{thing}: {said}");
    }
}

#[test]
fn no_entry_tells_a_reader_that_nothing_reads_a_stat_or_a_rule_does_nothing_yet() {
    let saved=fixture();let ctx=context(&saved);
    for term in every_term(&saved) {ctx.mention(term);}
    let library=ctx.library();
    for note in ["No effect yet","No effect in play","Nothing yet reads","nothing reads it","(no effect yet)"] {assert!(!library.contains(note),"{note}");}
}

#[test]
fn a_natural_weapon_numbered_by_its_creature_is_named_by_what_it_is() {
    let saved=fixture();let pack=&saved.battle;
    let numbered=pack.equipment.iter().position(|piece|piece.name.rsplit_once("-weapon-").is_some_and(|(_,number)|number.bytes().all(|digit|digit.is_ascii_digit())));
    let Some(index)=numbered else {return;};
    let id=a2_battle::EquipmentId(u16::try_from(index).unwrap());
    let ctx=context(&saved);
    let label=ctx.label(Ref::Term(Term::Rule(a2_analysis::told::Rule::Equipment(id))));
    assert!(!label.contains("weapon")&&!label.chars().any(|letter|letter.is_ascii_digit()),"{label}");
}

#[test]
fn a_way_of_life_is_titled_with_its_holder_and_its_lede_is_a_sentence_whatever_the_way_is_called() {
    let (saved,_)=climb();let ctx=context(saved);let content=&saved.content;
    let way=content.traits.iter().find(|held|held.family==a2_content::TraitFamily::Lifestyle).expect("the pack has ways of life");
    for who in [PlayerId(0),PlayerId(1)] {
        let entry=ctx.way_sheet(who,way.id);
        let name=ctx.label(Ref::Player(who));
        assert!(entry.title.starts_with(&format!("{name}: ")),"{}",entry.title);
        let lede=unlinked(entry.body.split("<p class=\"lede\">").nth(1).unwrap().split("</p>").next().unwrap());
        assert!(lede.starts_with(&name)&&(lede.contains(" holds the way of life “")||lede.contains(" held the way of life “"))&&lede.contains('”'),"{lede}");
    }
}

#[test]
fn a_craft_record_where_every_piece_is_of_the_lowest_grade_says_nothing_of_a_best_grade() {
    let (saved,_)=climb();let ctx=context(saved);
    let mut checked=0;
    for field in ctx.fields().iter().filter(|field|field.skill.is_some_and(|skill|ctx.is_craft(skill))) {
        for placing in field.placings.iter().filter(|placing|placing.best.is_some_and(|best|best<=super::super::craft::LOWEST_GRADE)) {
            let said=ctx.placing_figures(placing).join(" · ");
            assert!(!said.contains("best "),"{said}");
            checked+=1;
        }
    }
    assert!(checked>0||ctx.fields().iter().all(|field|field.placings.iter().all(|placing|placing.best.is_none_or(|best|best>super::super::craft::LOWEST_GRADE))));
}

#[test]
fn a_band_name_two_bands_share_is_told_by_founder_or_place_and_no_two_bands_read_alike() {
    let (saved,_)=climb();
    assert!(saved.world.groups.len()>=2,"the sample holds bands");
    let mut shared=saved.clone();
    let name=shared.world.groups[0].name;
    shared.world.groups[1].name=name;
    let ctx=context(&shared);
    let (first,second)=(ctx.group_name(shared.world.groups[0].id),ctx.group_name(shared.world.groups[1].id));
    assert_ne!(first,second,"two bands of one name are told apart");
    let base=&shared.content.bands.names[name.index()];
    assert!(first.contains(base.as_str())&&second.contains(base.as_str()),"{first} / {second}");
    // A name only one band holds is left as it is.
    let alone=context(saved);
    for group in &saved.world.groups {
        let held=saved.world.groups.iter().filter(|other|other.name==group.name).count();
        if held==1 {assert_eq!(&alone.group_name(group.id),&saved.content.bands.names[group.name.index()]);}
    }
}

#[test]
fn a_bands_history_tells_the_most_notable_lines_and_counts_every_other_by_kind() {
    let (saved,_)=climb();let ctx=context(saved);
    let histories=a2_analysis::guilds::histories(&saved.world);
    let busiest=histories.iter().max_by_key(|history|history.events.len()).expect("the sample holds bands");
    let events:Vec<_>=busiest.events.iter().map(|event|&saved.world.chronicle[event.index()]).filter(|event|!ctx.is_promise_to_self(event)).collect();
    let (shown,counted)=ctx.log_split(events.clone());
    assert!(shown.len()<=16&&shown.windows(2).all(|pair|pair[0].id<pair[1].id),"the lines are few and in the order they happened");
    assert_eq!(shown.len()+counted.iter().map(|(_,count)|count).sum::<usize>(),events.len(),"every record is told or counted");
    // A company's founding is told, never counted, and so is the first of its arrivals.
    let life=|event:&&&a2_sim::state::ChronicleEvent|matches!(saved.content.runtime.chronicle_name(event.kind),Some(a2_content::runtime::ChronicleName::BandFounded|a2_content::runtime::ChronicleName::GroupJoined));
    if let Some(first) = events.iter().find(life) {assert!(shown.iter().any(|told|told.id==first.id),"the first to come is told");}
    let sheet=ctx.band_sheet(busiest.group).body;
    assert!(!sheet.contains("more lines between these")&&sheet.matches("<li>").count()<=16+usize::from(!counted.is_empty()),"{sheet}");
    assert_eq!(sheet.contains("Not told line by line:"),!counted.is_empty());
    assert!(!sheet.contains("refreshed")||!sheet.contains("removing vendor-price("),"no engine string is told");
}

#[test]
fn a_promise_a_leader_swears_to_themselves_is_not_told_as_a_promise_between_people() {
    let (saved,_)=climb();let ctx=context(saved);
    let own=saved.world.chronicle.iter().find(|event|ctx.is_promise_to_self(event));
    let Some(own)=own else {return;};
    let said=unlinked(&ctx.told_event(own));
    assert!(said.contains("bound themselves to their word")&&!said.contains("swore a promise to"),"{said}");
}

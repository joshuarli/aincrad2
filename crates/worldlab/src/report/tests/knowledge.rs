//! What people knew: how a fact travelled, what a person knew and got wrong, and the board.
use super::*;
use a2_analysis::knowledge;

#[test]
fn propagation_record_preserves_original_json_fields_and_order() {
    use a2_base::{Permille,ids::{FactKindId,ItemId,LocationId}};
    use a2_sim::state::{FactKey,PropagationRecord,Source};
    #[derive(serde::Serialize,serde::Deserialize)]
    struct OriginalPropagationRecord {time:SimTime,learner:PlayerId,key:FactKey,value:i32,confidence:Permille,source:Source,hops:u8}
    for source in [Source::Observed,Source::Told(PlayerId(0)),Source::Told(PlayerId(u32::MAX)),Source::Book(ItemId(0)),Source::Book(ItemId(u32::MAX)),Source::Registry(LocationId(0)),Source::Registry(LocationId(u16::MAX))] {
        for (time,learner,kind,a,b,value,confidence,hops) in [(0,0,0,0,0,i32::MIN,Permille::ZERO,0),(u32::MAX,u32::MAX,u16::MAX,u32::MAX,u32::MAX,i32::MAX,Permille::ONE,u8::MAX),(17,31,47,63,79,-97,Permille::new(531),7)] {
            let original=OriginalPropagationRecord {time:SimTime(time),learner:PlayerId(learner),key:FactKey {kind:FactKindId(kind),a,b},value,confidence,source:source.clone(),hops};
            let record=PropagationRecord::new(original.time,original.learner,original.key,value,confidence,source.clone(),hops);
            let json=serde_json::to_string(&original).unwrap();
            assert_eq!(serde_json::to_string(&record).unwrap(),json);
            assert_eq!(serde_json::from_str::<PropagationRecord>(&json).unwrap(),record);
            assert_eq!(serde_json::to_string(&serde_json::from_str::<OriginalPropagationRecord>(&serde_json::to_string(&record).unwrap()).unwrap()).unwrap(),json);
        }
    }
}

fn opened(fragment:&str)->Vec<&str> {fragment.split("data-ref=\"").skip(1).map(|rest|rest.split('"').next().unwrap()).collect()}

#[test]
fn every_fact_of_note_that_is_opened_has_a_sheet_that_draws_how_it_travelled_as_the_record_has_it() {
    let (saved,html)=climb();
    for (tab,world) in [("floor-1",&saved.floors[0].world),("floor-2",&saved.world)] {
        let (guide,story)=tab_panels(html,tab);
        let travels=knowledge::travels(world,&saved.content);
        assert!(travels.iter().any(|travel|travel.tracked)&&travels.iter().any(|travel|!travel.tracked),"{tab}: facts were learned and creatures fought");
        let anchor=format!("{tab}/knowledge");
        assert!(guide.contains(&format!("<li><a href=\"#{tab}/section-knowledge\" data-chapter=\"{anchor}\">What was known</a></li>")));
        let section=story.split(&format!("<section id=\"{anchor}\" class=\"knowledge read read-knowledge\">")).nth(1).expect("the knowledge section").split("</section>").next().unwrap();
        // The section lists no facts of its own: it is a few awards.
        assert!(!section.contains("<h3>Facts that travelled</h3>")&&!section.contains("<ul class=\"worklist\">"));
        let people=world.players.len();
        let mut reached=[0usize;2];
        for travel in &travels {
            let key=Ref::Fact(travel.key).key();
            // A fact not listed is still reached from the sheet of whoever holds it.
            let Some(sheet)=templates(html).into_iter().filter(|(known,tabs,_)|*known==key&&tabs.as_ref().is_none_or(|tabs|tabs.contains(&tab))).map(|(_,_,body)|body).next() else {
                continue;
            };
            reached[usize::from(travel.tracked)]+=1;
            // A sheet is told once, as of the end of the run, so it is read against that world and not against an earlier tab's.
            if tab!="floor-2" {continue;}
            let heard=travel.hearings.len();
            if travel.tracked {assert!(unlinked(sheet).contains(&format!("{heard} of the {people} came to hold it, {} never heard, and {} hold it ",people-heard,travel.holders)),"{}",unlinked(sheet));}
            else {assert!(unlinked(sheet).contains(&format!("{heard} of the {people} hold it "))&&sheet.contains("Only who holds it now is recorded"));}
            // The drawing: one step line of how many held it by day, its caption saying how many of them saw it themselves and how many were
            // told, and ending on how many came to hold it.
            let drawing=sheet.split("<figure class=\"figure\">").nth(1).unwrap().split("</figure>").next().unwrap();
            let saw=travel.hearings.iter().filter(|hearing|hearing.from.is_none()&&!hearing.read&&hearing.registry.is_none()).count();
            assert!(drawing.contains(&format!("How many held it, by day: {saw} by their own eyes, {} told.",heard-saw)),"{tab}: {key} says how it was heard");
            assert!(drawing.contains(&format!("{heard} by day ")),"{tab}: {key} ends on how many held it");
            assert_eq!(unlinked(sheet).contains("Sold "),!travel.sales.is_empty());
            assert_eq!(sheet.contains("data-section=\"misheard\""),!travel.misheard.is_empty());
        }
        // A sheet is stored once for every tab that opens it, so a tab holds the facts that its own budget gave a sheet and those that the sheets
        // it opens link to: the budget bounds what a tab lists, not what it can reach.
        assert!(reached[0]+reached[1]>0,"{tab}: the facts of note with a sheet are opened from somewhere ({reached:?})");
    }
}

#[test]
fn a_sheet_says_what_its_person_knew_what_they_hold_that_is_not_so_and_what_they_passed_on() {
    let (saved,html)=climb();
    // A person's sheet leaves what they knew to a link, so the block is read from the ledger that builds it, as of the end of the run.
    let ctx=context(saved);
    for (tab,world) in [("floor-2",&saved.world)] {
        let travels=knowledge::travels(world,&saved.content);
        let dealings=knowledge::dealings_all(world,&saved.content,&travels);
        let (mut told,mut mistaken)=(0,0);
        for player in &world.players {
            if full_sheet(html,tab,player.id).is_none() {continue;}
            let held=knowledge::held(world,player.id);
            let wrong=held.iter().filter(|belief|belief.wrong()==Some(true)).count();
            let noted=travels.iter().filter(|travel|held.iter().any(|belief|belief.key==travel.key)&&travel.hearings.iter().any(|hearing|hearing.learner==player.id)).count();
            let dealings=&dealings[player.id.index()];
            let Some((claim,_,block))=ctx.knowledge_section_of(player.id) else {assert!(wrong==0&&noted==0&&dealings.sold.is_empty()&&dealings.told==0);continue;};
            let (claim,block)=(claim.as_str(),block.as_str());
            // What they knew and what was wrong are counted in the claim the section is headed by, and not again under it.
            assert_eq!(claim.contains(&format!("{} of note",super::super::works::plural(i64::try_from(noted).unwrap(),"fact","facts"))),noted>0,"{tab}: {claim}");
            assert_eq!(claim.contains(&super::super::works::plural(i64::try_from(wrong).unwrap(),"belief","beliefs")),wrong>0,"{tab}: what is false is counted: {claim}");
            assert!(!block.contains(" of note</p>")&&!block.contains("that were wrong</p>"),"{tab}: the claim is not said again over its rows");
            assert_eq!(block.contains(&format!("Sold {} for ",super::super::works::plural(i64::try_from(dealings.sold.len()).unwrap(),"fact","facts"))),!dealings.sold.is_empty());
            assert_eq!(block.contains("<dt>Told</dt>"),dealings.told>0);
            assert_eq!(block.contains("First of anyone to hold "),!dealings.first.is_empty());
            told+=1;mistaken+=wrong;
        }
        // How many know something of note, and whether anyone holds something false, is the world's to
        // say: a place a person has walked is on their map and no belief, and where someone was last seen
        // can no longer be out of date. Each person's counts are checked above; here, that the block is in use.
        assert!(told>0,"{tab}: somebody knew something of note ({told} of {}, {mistaken} beliefs false)",world.players.len());
    }
}

#[test]
fn selling_the_same_fact_twice_names_it_once_with_its_count() {
    use a2_sim::state::FactKey;
    let saved=fixture();
    let quest=saved.content.quests.first().expect("the pack has a quest");
    let kind=saved.content.runtime.fact(a2_content::runtime::FactName::QuestAvailable).unwrap();
    let key=FactKey {kind,a:u32::from(quest.location.0),b:u32::from(quest.id.0)};
    let ctx=context(&saved);
    let said=unlinked(&ctx.sale_road(&[key,key]));
    let fact=unlinked(&ctx.fact_said(key));
    assert_eq!(said.matches(&fact).count(),1,"{said}");
    assert!(said.ends_with(" twice"),"{said}");
}

#[test]
fn the_board_names_the_costliest_falsehood_with_what_it_cost_and_whose_word_it_was() {
    use a2_base::Permille;
    use a2_protocol::{Reason,ReasonRef};
    use a2_sim::state::{FactKey,PropagationRecord,Source};
    let mut saved=fixture();
    // Nothing learned and nothing lost: a world with no record of knowledge has no section.
    assert!(!render(&saved).contains("class=\"knowledge read read-knowledge\""));
    let danger=saved.content.runtime.fact(a2_content::runtime::FactName::ZoneDanger).unwrap();
    let field=saved.content.locations.iter().find(|place|!place.safe).unwrap().id;
    let key=FactKey {kind:danger,a:u32::from(field.0),b:0};
    saved.world.propagation.push(PropagationRecord::new(SimTime(10),PlayerId(0),key,2,Permille::ONE,Source::Told(PlayerId(1)),1));
    let used=event(&mut saved,"wrong-belief-use",vec![PlayerId(0)],300);
    saved.world.chronicle[used.index()].fact=Some(key);saved.world.chronicle[used.index()].second=Some(2);saved.world.chronicle[used.index()].value=5;
    let harm=event(&mut saved,"misinformation-harm",vec![PlayerId(0)],300);
    saved.world.chronicle[harm.index()].reasons=vec![Reason {reference:ReasonRef::Event(used),weight:1}];saved.world.chronicle[harm.index()].value=37;
    let html=render(&saved);
    let section=html.split("<section id=\"knowledge\" class=\"knowledge read read-knowledge\">").nth(1).unwrap().split("</section>").next().unwrap();
    let card=unlinked(section.split("<div class=\"k\">The costliest falsehood</div>").nth(1).unwrap().split("<span class=\"more\">").next().unwrap());
    let (victim,teller,place)=(escape(history::player_name(&saved.world,&saved.content,PlayerId(0))),escape(history::player_name(&saved.world,&saved.content,PlayerId(1))),escape(&proper_name(&saved.content.locations[field.index()].name)));
    assert!(card.contains(&format!("{victim} acted on how dangerous {place} is as level 2 when it was level 5, and lost 37 strength on day 0. It was {teller}'s word.")),"{card}");
    // The fact's own sheet tells the cost too, and who had it from whom.
    let sheet=sheet_in(&html,&Ref::Fact(key).key());
    assert!(sheet.contains("data-section=\"cost\"")&&unlinked(sheet).contains(&format!("First held by {victim} on day 0, from {teller}.")),"{}",unlinked(sheet));
}

/// A fact first heard over many days is one step line that stays inside its drawing and ends on how many ever held it.
#[test]
fn the_step_line_of_a_fact_stays_inside_its_drawing_and_ends_on_how_many_held_it() {
    use a2_analysis::knowledge::{Hearing,Travel};
    use a2_sim::state::FactKey;
    let saved=fixture();let ctx=context(&saved);
    let hearing=|day:u32,learner:u32|Hearing {registry:None,time:SimTime(day*1440),learner:PlayerId(learner),value:0,from:None,read:false,hops:0,sold:None};
    let travel=Travel {key:FactKey {kind:a2_base::ids::FactKindId(0),a:0,b:0},tracked:true,hearings:vec![hearing(0,0),hearing(200,1),hearing(399,2)],tellings:0,sales:Vec::new(),misheard:Vec::new(),costs:Vec::new(),holders:3};
    let drawn=ctx.hearing_steps(&travel);
    let width:i64=drawn.split("viewBox=\"0 0 ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    let path=drawn.split("<path d=\"").nth(1).unwrap().split('"').next().unwrap();
    let numbers:Vec<i64>=path.split(|letter:char|!letter.is_ascii_digit()).filter(|number|!number.is_empty()).map(|number|number.parse().unwrap()).collect();
    // A start, then a step across and up for each of the two later days: three points of the line.
    assert_eq!(numbers.len(),2+2*2,"{path}");
    assert!(numbers.chunks(2).all(|point|(0..=width).contains(&point[0])),"a step at {numbers:?} is outside the drawing of {width}");
    assert!(drawn.contains("1 by day 0")&&drawn.contains("3 by day 399"),"the line says where it began and how many held it at its end: {drawn}");
}

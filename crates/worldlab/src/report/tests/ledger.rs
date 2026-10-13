//! A person's ledger and their records: where they stood in a craft, and the bands they were of.
use super::*;

/// A work record is a place on the line of everyone ranked: the two facts, a dot for each of them (never fewer than two) and how many of
/// them stood ahead.
#[test]
fn a_work_record_stands_its_person_on_a_line_of_everyone_ranked() {
    let (saved,_)=climb();let ctx=context(saved);let mut seen=0;
    for field in ctx.fields().iter().filter(|field|field.skill.is_some_and(|skill|ctx.is_craft(skill))) {
        let skill=field.skill.expect("a craft field names its skill");
        for (at,placing) in field.placings.iter().enumerate() {
            let body=ctx.craft_sheet(placing.player,skill).body;
            let of=field.placings.len();
            assert!(body.contains("<dt>Stood</dt>")&&body.contains(&format!("{} of {of}",crate::report::livelihood::ordinal(&saved.world.telling,at+1))),"{body}");
            assert!(body.contains(&format!("style=\"--of: {}; --before: {at}\"",of.max(2))),"the line has a dot for each person and the person's stands after {at}: {body}");
            assert_eq!(body.contains("<dt>Pieces made</dt>"),placing.figures.first().is_some_and(|figure|figure.text.ends_with(" made")&&figure.text.contains("piece")),"{body}");
            seen+=1;
        }
    }
    assert!(seen>0,"the run holds a craft record");
}

/// A ledger draws a band as a lane of the days their person was in it, and the lines of their part in the bands are one link to a sheet
/// of their own that tells every one.
#[test]
fn a_ledger_draws_the_bands_as_lanes_and_links_the_lines_it_leaves_out() {
    let (saved,_)=climb();let ctx=context(saved);let mut lanes=0;
    for player in &saved.world.players {
        let bands=ctx.band_memberships(player.id);
        if bands.is_empty() {continue;}
        let ledger=ctx.bands_sheet(player.id).body;
        let drawn=ledger.matches("class=\"daylane\"").count();
        // The axis is one more lane of the same kind, with no band in it.
        let joined=drawn.saturating_sub(usize::from(drawn>0));
        assert!(joined<=bands.len(),"a lane for a band they were of, never for one they were only promised: {ledger}");
        for bar in ledger.split("class=\"bar ").skip(1) {
            let at=|name:&str|->u32 {bar.split(&format!("--{name}: ")).nth(1).unwrap().split(|letter:char|!letter.is_ascii_digit()).next().unwrap().parse().unwrap()};
            assert!(at("a")<=at("b"),"a stretch runs forward: {bar}");
        }
        lanes+=joined;
        let lines=ctx.bands_sheet(player.id);
        let link=format!("data-ref=\"{}\"",Ref::BandLines(player.id).key());
        if lines.body.contains(&link) {
            let told=ctx.band_lines_sheet(player.id).body.matches("<div class=\"row dated\">").count();
            let said=lines.body.split("All ").nth(1).and_then(|rest|rest.split(' ').next()).and_then(|count|count.parse::<usize>().ok());
            assert!(told>0&&said.is_none_or(|said|said==told),"the link says how many lines the sheet tells: {said:?} of {told}");
        }
    }
    assert!(lanes>0,"someone was of a band");
}

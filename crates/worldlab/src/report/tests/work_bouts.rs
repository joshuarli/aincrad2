//! The kitchen and the line shows a few bouts in full and counts the rest.
use super::*;
use a2_base::ids::{LocationId,WorkBoutId};
use a2_battle::{Recorder,WorkProfileId};
use a2_battle::work::Kind;
use a2_sim::bridge::work::{Record,Subject};

/// A real contest under the shipped pack, as the world would have kept it.
fn bout(saved:&SavedRun,id:u32,player:u32,subject:Subject,skill:u16)->Record {
    let pack=&saved.battle;
    let (at,profile)=pack.work.iter().enumerate().find(|(_,profile)|match subject {
        Subject::Recipe(recipe)=>profile.kind==Kind::Cooking&&profile.recipes.contains(&saved.content.recipes[recipe.index()].name),
        Subject::Fish(fish)=>profile.kind==Kind::Line&&profile.fish.as_ref()==Some(&saved.content.items[fish.index()].name),
        Subject::Game(game)=>profile.kind==Kind::Stalk&&profile.game.contains(&saved.content.game[game.index()].name),
    }).expect("the subject has a work profile");
    let setup=a2_battle::work::setup(pack,profile,u64::from(id)+7,skill,0);
    let outcome=a2_battle::work::resolve(pack,profile,&setup,skill,Recorder::Off);
    Record {id:WorkBoutId(id),time:SimTime(u32::from(u16::try_from(id).unwrap()+1)*1440),player:PlayerId(player),location:LocationId(0),subject,profile:WorkProfileId(u16::try_from(at).unwrap()),skill,stress:0,setup,product:None,grade:a2_battle::work::grade(profile,&outcome),digest:outcome.state_digest}
}

#[test]
fn the_kitchen_and_the_line_marks_every_kept_bout_but_lists_only_the_notable() {
    let mut saved=fixture();
    assert!(context(&saved).work_bouts_section("work-bouts",Scope::WHOLE).is_empty(),"a run that kept no bout has no section");
    let recipes:Vec<Subject>=saved.content.recipes.iter().filter(|recipe|saved.battle.work.iter().any(|profile|profile.kind==Kind::Cooking&&profile.recipes.contains(&recipe.name))).take(7).map(|recipe|Subject::Recipe(recipe.id)).collect();
    assert_eq!(recipes.len(),7,"seven dishes: one more than the strip has rows");
    let fish=saved.content.fish.iter().find(|fish|fish.named).expect("a named fish").item;
    let mut kept:Vec<Record>=Vec::new();
    // A master and a novice at each dish, and the same two at the line.
    for (at,&subject) in recipes.iter().chain([&Subject::Fish(fish)]).enumerate() {
        let id=u32::try_from(kept.len()).unwrap();
        kept.push(bout(&saved,id,u32::try_from(at%6).unwrap(),subject,1000));
        kept.push(bout(&saved,id+1,u32::try_from((at+1)%6).unwrap(),subject,0));
    }
    saved.world.work.records=kept.clone();saved.world.work.cooking=40;saved.world.work.fishing=2;
    let ctx=context(&saved);
    let page=ctx.work_bouts_section("work-bouts",Scope::WHOLE);

    // What the engine says of a master's and a novice's contest is what the marks say.
    let master=a2_analysis::work_bouts::reading(&saved.battle,&kept[0]);let novice=a2_analysis::work_bouts::reading(&saved.battle,&kept[1]);
    assert!(master.slips.is_empty()&&master.answered==master.signs);
    assert!(!novice.slips.is_empty()&&novice.answered<novice.signs);
    assert!(page.contains(&format!("{}/{} signs read",master.answered,master.signs))&&page.contains(&novice.slips[0]));

    // Every kept bout is one mark that opens its player's sheet, and each mark says its story when pointed at.
    let marks:Vec<&str>=page.split("<a class=\"wb-mark\"").skip(1).collect();
    assert_eq!(marks.len(),kept.len()-2,"the folded dish's two bouts have no mark in the strip");
    assert!(marks.iter().all(|mark|mark.contains("data-kind=\"player\"")&&mark.contains("data-reveal=\"Day ")));
    assert!(page.contains(&format!("data-ref=\"{}\"",Ref::Player(kept[0].player).key())));
    assert_eq!(page.matches("class=\"wb-row\"").count(),7,"six dishes and the line");
    assert!(page.contains("+1 more dish, 2 bouts"),"the dish that does not fit is counted: {page}");
    // Grades are tallied for every kept bout, folded or not, and a slip is counted.
    let tally=page.split("<p class=\"wb-tally\">").nth(1).unwrap().split("</p>").next().unwrap();
    assert_eq!(tally.matches("<i class=\"wb-mark\"").count(),5);
    assert!(tally.contains(&format!("{} kept bouts",kept.len())));
    assert!(tally.contains(&format!("slipped in {}",kept.iter().filter(|bout|!a2_analysis::work_bouts::reading(&saved.battle,bout).slips.is_empty()).count())));
    // The best of a side is ringed, and the notes are few: the best in green, the worst in red.
    assert!(page.contains("data-best=\"true\""));
    assert!(page.matches("class=\"wb-note\"").count()<=2*(3+2));
    assert!(page.contains("data-tone=\"good\"")&&page.contains("data-tone=\"bad\""));
    assert!(!page.contains("At tick"),"no event log");
    // The dish is a mention of the thing it makes, so it opens that thing's sheet.
    let a2_content::Made::Item(dish)=saved.content.recipes[match recipes[0] {Subject::Recipe(id)=>id.index(),_=>unreachable!()}].makes else {panic!("a dish")};
    assert!(page.contains(&format!("data-ref=\"{}\"",Ref::Kind(dish).key())));

    // A later floor's tab tells only the bouts after the one before it fell, and cannot claim the run's count of bouts played.
    let after=kept[9].time;
    let later=ctx.work_bouts_section("work-bouts",Scope {since:Some(after),places:None});
    let told=kept.iter().filter(|bout|bout.time>after).count();
    let tally=later.split("<p class=\"wb-tally\">").nth(1).unwrap().split("</p>").next().unwrap();
    assert!(told>0&&told<kept.len()&&tally.contains(&format!("{told} kept")),"{tally}");
    assert!(page.contains("40 bouts played")&&!later.contains(" played, "),"only the whole run knows how many bouts were played: {later}");
    assert!(ctx.work_bouts_section("work-bouts",Scope {since:Some(kept.last().unwrap().time),places:None}).is_empty(),"a stretch that kept no bout has no section");
}

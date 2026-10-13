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
fn the_kitchen_and_the_line_tally_every_kept_bout_and_bar_the_dishes_that_were_kept() {
    let mut saved=fixture();
    assert!(context(&saved).kept_bouts(Scope::WHOLE).is_empty(),"a run that kept no bout has no kitchen");
    let recipes:Vec<Subject>=saved.content.recipes.iter().filter(|recipe|saved.battle.work.iter().any(|profile|profile.kind==Kind::Cooking&&profile.recipes.contains(&recipe.name))).take(7).map(|recipe|Subject::Recipe(recipe.id)).collect();
    assert_eq!(recipes.len(),7,"seven dishes: one more than a side names");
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
    // What the engine says of a master's and a novice's contest is what slips.
    let master=a2_analysis::work_bouts::reading(&saved.battle,&kept[0]);let novice=a2_analysis::work_bouts::reading(&saved.battle,&kept[1]);
    assert!(master.slips.is_empty()&&master.answered==master.signs);
    assert!(!novice.slips.is_empty()&&novice.answered<novice.signs);
    let sides=ctx.kept_bouts(Scope::WHOLE);
    assert_eq!(sides.len(),2,"the kitchen and the line");
    let (kitchen,line)=(format!("{:?}",sides[0]),format!("{:?}",sides[1]));
    // Every kept bout of a side is in its tally of grades, the folded dishes' too; and a slip is counted.
    let slipped=|bouts:&[Record]|bouts.iter().filter(|bout|!a2_analysis::work_bouts::reading(&saved.battle,bout).slips.is_empty()).count();
    assert!(kitchen.contains(&format!("In the kitchen 40 bouts were played and 14 kept; {} slipped.",slipped(&kept[..14]))),"{kitchen}");
    assert!(line.contains(&format!("In the line 2 bouts were played and 2 kept; {} slipped.",slipped(&kept[14..]))),"{line}");
    // Six dishes are barred, and the dish that does not fit is counted with its bouts.
    assert!(kitchen.contains("and 1 more dish, 2 bouts"),"{kitchen}");
    assert_eq!(kitchen.matches("\"count\"").count(),6+5,"six dishes and five grades");
    // The dish is a mention of the thing it makes, so it opens that thing's sheet.
    let a2_content::Made::Item(dish)=saved.content.recipes[match recipes[0] {Subject::Recipe(id)=>id.index(),_=>unreachable!()}].makes else {panic!("a dish")};
    assert!(kitchen.contains(&format!("data-ref=\\\"{}\\\"",Ref::Kind(dish).key())),"{kitchen}");

    // A later floor's tab tells only the bouts after the one before it fell, and cannot claim the run's count of bouts played.
    let after=kept[9].time;
    let later=format!("{:?}",ctx.kept_bouts(Scope {since:Some(after),places:None}));
    assert!(!later.contains("were played"),"only the whole run knows how many bouts were played: {later}");
    assert!(later.contains("slipped")||later.contains("None slipped"),"{later}");
    assert!(ctx.kept_bouts(Scope {since:Some(kept.last().unwrap().time),places:None}).is_empty(),"a stretch that kept no bout has no kitchen");
}

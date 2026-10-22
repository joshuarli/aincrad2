//! The story a thing's sheet tells, and the story of a followed count of food.
use super::*;
use a2_base::ids::{CommitmentId,ItemId,LotId};
use a2_protocol::{Bundle,Good,Proposal,Window};
use a2_sim::life::lots::{lot_value,made_value};
use a2_sim::life::{Lot,LotHeld};
use a2_sim::state::{CPhase,Commitment,ItemOwner,Life};
use a2_sim::world::{MENDED_AT_A_SHOP,TRANSFER_LEFT_LYING,TRANSFER_TO_SOMEONE};

/// An event about one thing, at a minute of the run.
fn thing_event(saved:&mut SavedRun,name:&str,actors:Vec<PlayerId>,time:u32,item:Option<ItemId>,value:i32)->EventId {
    let id=event(saved,name,actors,time);
    let recorded=saved.world.chronicle.last_mut().unwrap();recorded.item=item;recorded.value=value;id
}
fn name(saved:&SavedRun,player:u32)->String {escape(history::player_name(&saved.world,&saved.content,PlayerId(player)))}
/// The dated lines of a sheet's story as the sheet draws them, a row to a line, with their links taken away: the day and then what
/// was told of it. A row that only says how many lines lie between is its words alone.
fn story(sheet:&str)->Vec<String> {
    let told=super::section_of(sheet,"story").expect("the sheet tells a story");
    told.split("<div class=\"row\">").skip(1).map(|row|{
        let row=row.split("</div>").next().unwrap();
        let line=match row.split_once("</span><span class=\"value\">") {
            Some((told,day))=>format!("{} · {}",unlinked(day).replace("<span class=\"detail\">","").replace("</span>","").replace('\u{a0}'," "),unlinked(told)),
            None=>unlinked(row),
        };
        line.replace("<span>","").replace("<span class=\"detail\">","").replace("</span>","")
    }).collect()
}
/// The dated lines of a followed count's story, which a list of days and what was told of them, with the links and chips taken away.
fn story_list(sheet:&str)->Vec<String> {
    let told=super::section_of(sheet,"story").expect("the sheet tells a story").split("<ol class=\"story\">").nth(1).expect("a story").split("</ol>").next().unwrap();
    told.split("<li>").skip(1).map(|line|unlinked(line.split("</li>").next().unwrap().split("<span class=\"fights\">").next().unwrap()).replace("<span class=\"day\">","").replace("<span class=\"told\">","").replace("</span>"," · ").trim_end_matches(" · ").to_owned()).collect()
}
/// A thing's whole story, a line to each step, as the sheet's list is drawn from it before a long one is cut to a list.
fn story_of(ctx:&Ctx,item:ItemId)->Vec<String> {
    let (_,told,_)=ctx.thing_story(item).expect("the thing has a story");
    told.into_iter().map(|(day,told)|format!("{day} · {}",unlinked(&told))).collect()
}
/// A sale of a thing or of goods between two people, agreed and kept.
fn sale(saved:&mut SavedRun,from:u32,to:u32,give:Good,col:u32)->CommitmentId {
    let id=CommitmentId(u32::try_from(saved.world.standing.commitments.len()).unwrap());
    let window=Window {start:SimTime(0),end:SimTime(20*1440)};
    saved.world.standing.commitments.push(Commitment {receipt:None,id,created:SimTime(0),created_by:PlayerId(from),recipient:PlayerId(to),proposal:Proposal::Exchange {give:Bundle {goods:vec![give]},want:Bundle {goods:vec![Good::Col {amount:col}]},at:saved.content.population.start,window:window.clone()},
        window,location:None,obligations:Vec::new(),phase:CPhase::Closed,via:None});
    id
}
/// Makes a thing's kind rare, which is what has its story followed.
fn follow(saved:&mut SavedRun,item:ItemId) {
    let kind=saved.world.items[item.index()].kind;
    saved.content.items[kind.index()].rarity=a2_content::ItemRarity::Rare;
}
/// The first player's weapon as a thing they made on day 2 at the fourth grade, by a
/// recipe of the pack that makes a weapon, with the making told.
fn made_blade(saved:&mut SavedRun)->(ItemId,a2_content::RecipeDef) {
    let content=saved.content.clone();
    let recipe=content.recipes.iter().find(|recipe|matches!(recipe.makes,a2_content::Made::Item(kind) if content.items[kind.index()].kind==a2_content::ItemKind::Weapon)).expect("the pack makes a weapon").clone();
    let blade=saved.world.players[0].weapon.unwrap();
    follow(saved,blade);
    let piece=&mut saved.world.items[blade.index()];
    piece.grade=4;piece.maker=Some(PlayerId(0));piece.created=SimTime(2*1440);
    thing_event(saved,"made",vec![PlayerId(0)],2*1440,Some(blade),made_value(recipe.id,Some(640),None));
    (blade,recipe)
}

#[test]
fn a_made_things_sheet_tells_its_making_and_every_change_of_hands_in_order_with_links() {
    let mut saved=fixture();
    let town=saved.content.population.start;
    let place=escape(&proper_name(&saved.content.locations[town.index()].name));
    let (blade,recipe)=made_blade(&mut saved);
    // Sold to the second, tempered for them by the third, carried into a kept fight, and taken up by the fourth when the second died.
    sale(&mut saved,0,1,Good::Item {item:blade},300);
    thing_event(&mut saved,"item-transferred",vec![PlayerId(1),PlayerId(0)],3*1440,Some(blade),TRANSFER_TO_SOMEONE);
    thing_event(&mut saved,"upgrade",vec![PlayerId(2),PlayerId(1)],4*1440,Some(blade),1);
    thing_event(&mut saved,"repair",vec![PlayerId(1)],4*1440+60,Some(blade),MENDED_AT_A_SHOP);
    saved.world.players[0].weapon=None;saved.world.players[1].weapon=Some(blade);saved.world.items[blade.index()].plus=1;
    let mut fight=kept_fight(&saved,Vec::new());fight.time=SimTime(5*1440);saved.world.fights.push(fight);
    let death=event(&mut saved,"death",vec![PlayerId(1)],6*1440);
    saved.world.players[1].life=Life::Dead {at:SimTime(6*1440),event:death};
    thing_event(&mut saved,"item-transferred",vec![PlayerId(3),PlayerId(1)],6*1440,Some(blade),TRANSFER_TO_SOMEONE);
    thing_event(&mut saved,"loot-after-death",vec![PlayerId(3),PlayerId(1)],6*1440,Some(blade),0);
    saved.world.players[1].weapon=None;saved.world.players[3].weapon=Some(blade);
    let piece=&mut saved.world.items[blade.index()];piece.owner=ItemOwner::Player(PlayerId(3));piece.owners=vec![PlayerId(0),PlayerId(1),PlayerId(3)];
    let ctx=context(&saved);
    let sheet=sheet(&ctx,Ref::Gear(blade));
    let told=story_of(&ctx,blade);
    let who=|player:u32|name(&saved,player);
    assert_eq!(told.len(),7,"{told:#?}");
    // The sheet is a list of five: how it began, how it stands, and how many lines lie between.
    let shown=story(&sheet);
    assert_eq!(shown,[told[0].clone(),told[1].clone(),"3 more lines between these".to_owned(),told[5].clone(),told[6].clone()],"{shown:#?}");
    let skill=escape(&saved.content.skills[recipe.craft.index()].name);
    assert!(told[0].starts_with(&format!("Day 2 · {} made it at {place}, at the {}: superior work, grade IV. Their {skill} reached ",who(0),recipe.station.name()))
        &&told[0].contains(&format!("(640 of 1000) in this work against the {} the recipe asks, and a grade is won for each {} over: grade ",recipe.difficulty,saved.content.crafting.grade_step)),"{}",told[0]);
    assert_eq!(told[1],format!("Day 3 · {} sold it to {} for 300 col at {place}.",who(0),who(1)));
    assert_eq!(told[2],format!("Day 4 · {} tempered it to +1 at {place} for {}.",who(2),who(1)));
    assert_eq!(told[3],format!("Day 4 · {} had a shop mend it at {place}.",who(1)));
    assert!(told[4].starts_with(&format!("Day 5 · {} carried it into a fight against Hill Wolf ×2 at {place}: it was lost.",who(1))),"{}",told[4]);
    assert_eq!(told[5],format!("Day 6 · {} took it up at {place} when {} died.",who(3),who(1)));
    assert_eq!(told[6],format!("Day 10 · At the end of the run it is {}'s, in hand.",who(3)));
    // It opens on the whole of it in a line, which is also what hovering over its name says.
    let lede=unlinked(sheet.split("<p class=\"lede\">").nth(1).unwrap().split("</p>").next().unwrap());
    let lede=lede.strip_suffix("How it strikes, by the rules of the fight").expect("the line to the rules ends the lede");
    assert_eq!(lede,format!("Made by {} on day 2, passed through 3 hands, tempered to +1, carried into 1 kept fight, now {}'s.",who(0),who(3)));
    assert!(sheet.contains(&format!("\nMade by {} on day 2, passed through 3 hands, tempered to +1, carried into 1 kept fight, now {}&#39;s\"",who(0),who(3))),"{sheet}");
    // Everyone, the place, the craft and the fight in it open.
    let whole:String=ctx.thing_story(blade).expect("a story").1.into_iter().map(|(_,told)|told).collect();
    for opened in ["p0","p1","p2","p3",&Ref::Location(town).key(),"e0",&Ref::Term(Term::Skill(recipe.craft)).key()] {
        assert!(whole.contains(&format!("=\"{opened}\"")),"{opened} is a link in the story");
    }
    assert!(whole.contains("<a class=\"chip\" data-ref=\"e0\""),"the fight it was carried into opens from how it came out, on its line");
    // Its maker's sheet names it as made and the two who had it after as carried.
    let html=render(&saved);
    let things=|player:&str|section_of(sheet_in(&html,player),"things").map(unlinked);
    let named=escape(&gear_name(&saved,blade));
    assert_eq!(things("p0"),Some(format!("<dl class=\"facts wide\"><div><dt>Made</dt><dd>{named}</dd></div></dl>")));
    // The blade's kind is rare here, so anyone's other piece of that kind is followed too and may be named after it.
    for carrier in ["p1","p3"] {assert!(things(carrier).is_some_and(|block|block.starts_with(&format!("<dl class=\"facts wide\"><div><dt>Carried</dt><dd>{named}"))),"{carrier} carried it");}
    assert!(things("p4").is_none_or(|block|!block.contains("<dt>Made</dt>")),"someone who made nothing is not named as its maker");
    // The page lists it among the things with a history, in the Records destination the guide links.
    let strip=html.split("<h2>Notable things</h2>").nth(1).expect("a strip of things with a history").split("</section>").next().unwrap();
    assert!(unlinked(strip).contains(&format!("<div class=\"row\"><span>{named}: made by {} on day 2, passed through 3 hands, tempered to +1, carried into 1 kept fight, now {}'s.</span><span class=\"detail nowrap\">Day 2</span></div>",who(0),who(3))),"{strip}");
    assert!(strip.contains(&format!("data-ref=\"{}\"",Ref::Gear(blade).key()))&&html.contains("data-chapter=\"records\">Records</a>"),"the strip is part of the Records destination");
}

#[test]
fn a_plain_shop_thing_gets_no_long_story_and_a_thing_lost_with_its_owner_says_so() {
    let mut saved=fixture();
    let town=saved.content.population.start;
    let place=escape(&proper_name(&saved.content.locations[town.index()].name));
    // Mended and carried, but nobody made it, tempered it or passed it on.
    let plain=saved.world.players[2].weapon.unwrap();
    thing_event(&mut saved,"repair",vec![PlayerId(2)],1440,Some(plain),0);
    let before=sheet(&context(&fixture()),Ref::Gear(plain));
    let after=sheet(&context(&saved),Ref::Gear(plain));
    assert!(!after.contains("data-section=\"story\""),"{after}");
    assert_eq!(after,before,"a plain thing's sheet is the short one it always had");
    // A rare thing bought on day 1, lying where its owner fell on day 3.
    let rare=saved.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Weapon&&item.rarity>=a2_content::ItemRarity::Rare).expect("the pack has a rare weapon").id;
    let lost=ItemId(u32::try_from(saved.world.items.len()).unwrap());
    let mut piece=saved.world.items[plain.index()].clone();
    piece.id=lost;piece.kind=rare;piece.created=SimTime(1440);piece.owner=ItemOwner::Location(town);piece.owners=vec![PlayerId(4)];piece.kills=3;
    saved.world.items.push(piece);
    thing_event(&mut saved,"buy",vec![PlayerId(4)],1440,Some(lost),900);
    let death=event(&mut saved,"death",vec![PlayerId(4)],3*1440);
    saved.world.players[4].life=Life::Dead {at:SimTime(3*1440),event:death};
    thing_event(&mut saved,"item-transferred",vec![PlayerId(4)],3*1440,Some(lost),TRANSFER_LEFT_LYING);
    let sheet=sheet(&context(&saved),Ref::Gear(lost));
    let who=name(&saved,4);
    assert_eq!(story(&sheet),[
        format!("Day 1 · {who} bought it from a shop at {place} for 900 col."),
        format!("Day 3 · It lay where {who} fell at {place}, with nobody to carry it out."),
        format!("Day 10 · At the end of the run it lies at {place}, where {who} fell. 3 fell to it in all, in fights kept and not."),
    ]);
    assert!(unlinked(&sheet).contains(&format!("<p class=\"lede\">Bought by {who} on day 1, lying at {place} where {who} fell.")));
}

#[test]
fn a_dish_of_note_names_its_cook_who_it_was_sold_to_and_who_ate_it() {
    let mut saved=fixture();
    let content=saved.content.clone();
    let town=content.population.start;
    let place=escape(&proper_name(&content.locations[town.index()].name));
    let recipe=content.recipes.iter().find(|recipe|matches!(recipe.makes,a2_content::Made::Item(kind) if content.dishes.iter().any(|dish|dish.item==kind))&&recipe.batch_days==0).expect("the pack cooks a dish");
    let a2_content::Made::Item(dish)=recipe.makes else {unreachable!()};
    // Six servings at the fourth grade on day 2; three sold to a guest, who ate two; the cook ate one.
    let made=thing_event(&mut saved,"made",vec![PlayerId(0)],2*1440,None,made_value(recipe.id,Some(700),Some(3)));
    saved.world.lots.push(Lot {kind:dish,grade:4,count:6,origin:made,of:None});
    let terms=sale(&mut saved,0,1,Good::Graded {kind:dish,grade:4,qty:3},45);
    let passed=thing_event(&mut saved,"lot-passed",vec![PlayerId(0),PlayerId(1)],3*1440,None,lot_value(LotId(0),3));
    saved.world.chronicle[passed.index()].commitment=Some(terms);
    thing_event(&mut saved,"lot-used",vec![PlayerId(1)],4*1440,None,lot_value(LotId(0),1));
    thing_event(&mut saved,"taste-of-home",vec![PlayerId(1)],4*1440,None,i32::from(dish.0));
    thing_event(&mut saved,"lot-used",vec![PlayerId(1)],5*1440,None,lot_value(LotId(0),1));
    thing_event(&mut saved,"lot-used",vec![PlayerId(0)],6*1440,None,lot_value(LotId(0),1));
    saved.world.players[0].larder.lots.push(LotHeld {lot:LotId(0),qty:2});
    saved.world.players[1].larder.lots.push(LotHeld {lot:LotId(0),qty:1});
    let ctx=context(&saved);
    let sheet=sheet(&ctx,Ref::Lot(LotId(0)));
    let (cook,guest)=(name(&saved,0),name(&saved,1));
    let told=story_list(&sheet);
    assert_eq!(told.len(),6,"{told:#?}");
    assert!(told[0].starts_with(&format!("Day 2 · {cook} made 6 of it at {place}, at the {}: excellent work, grade IV. Their ",recipe.station.name()))&&told[0].contains("(700 of 1000)"),"{}",told[0]);
    assert!(told[0].contains("Its main ingredient was grade III.")||told[0].contains("above its main ingredient, which was grade III"),"{}",told[0]);
    assert_eq!(told[1],format!("Day 3 · {cook} sold 3 of it to {guest} for 45 col at {place}."));
    assert_eq!(told[2],format!("Day 4 · {guest} ate one of it at {place}. It tasted to them nearly like home."));
    assert_eq!(told[3],format!("Day 5 · {guest} ate one of it at {place}."));
    assert_eq!(told[4],format!("Day 6 · {cook} ate one of it at {place}."));
    assert_eq!(told[5],format!("Day 10 · At the end of the run 3 are left: 2 with {cook}; 1 with {guest}. 2 people had some of it, and 1 came back for more: {guest} (2)."));
    assert!(sheet.contains(&format!("data-title=\"{cook}&#39;s {}\"",escape(&proper_name(&content.items[dish.index()].name)))),"{sheet}");
    assert!(sheet.contains(&format!("data-tip=\"6 servings made by {cook} on day 2, passed to 1 other, had by 2 people, 3 left\"")),"{sheet}");
    for opened in ["p0","p1",&Ref::Kind(dish).key(),&Ref::Location(town).key()] {assert!(sheet.contains(&format!("=\"{opened}\"")),"{opened} is a link in the story");}
    // The cook's sheet names the batch and what they hold of it; the kind's sheet names it too.
    let html=render(&saved);
    let things=unlinked(section_of(sheet_in(&html,"p0"),"things").expect("the cook has things of note"));
    let dish_name=escape(&proper_name(&content.items[dish.index()].name));
    assert_eq!(things,format!("<dl class=\"facts wide\"><div><dt>Cooked, brewed and mixed</dt><dd>{dish_name}</dd></div><div><dt>Holds</dt><dd>{cook}&#39;s {dish_name} ×2</dd></div></dl>"),"the batch is named as the page names it: by its cook");
    assert!(section_of(sheet_in(&html,&Ref::Kind(dish).key()),"followed").is_some_and(|followed|followed.contains("<a class=\"ref\" data-ref=\"s0\"")),"the kind's sheet names the batch that is followed");
}

#[test]
fn a_things_sheet_follows_the_tab_and_tells_its_story_as_far_as_that_floors_fall() {
    let (mut saved,mut first,second)=two_floors();
    let blade=saved.world.players[0].weapon.unwrap();
    follow(&mut saved,blade);
    let key=Ref::Gear(blade).key();
    // Tempered by the day floor 1 fell; sold on the day the second did.
    let tempered=|world:&mut World,content:&a2_content::Content|{
        let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(ChronicleEvent {id,time:world.time,kind:content.chronicle_kinds.iter().find(|kind|kind.name=="npc-upgrade").unwrap().id,actors:vec![PlayerId(0)],location:content.population.start,reasons:vec![],item:Some(blade),commitment:None,value:1,expedition:None,fact:None,second:None});
        world.items[blade.index()].plus=1;
    };
    let content=saved.content.clone();
    tempered(&mut first.world,&content);tempered(&mut saved.world,&content);
    sale(&mut saved,0,1,Good::Item {item:blade},250);
    let time=saved.world.time.0;
    thing_event(&mut saved,"item-transferred",vec![PlayerId(1),PlayerId(0)],time,Some(blade),TRANSFER_TO_SOMEONE);
    saved.world.players[0].weapon=None;
    let piece=&mut saved.world.items[blade.index()];piece.owner=ItemOwner::Player(PlayerId(1));piece.owners=vec![PlayerId(0),PlayerId(1)];
    let second=crate::storage::FloorSnapshot {world:saved.world.clone(),..second};
    saved.floors=vec![first,second];
    let html=render(&saved);
    // A thing's sheet is stored once, whichever tab opens it: it tells the story to the end of the run, and says it is told so far.
    let (seller,buyer)=(name(&saved,0),name(&saved,1));
    for tab in ["floor-1","floor-2"] {assert_eq!(entry_in(&html,tab,&key),entry_in(&html,"world",&key),"{tab} opens the one sheet");}
    let sheet=entry_in(&html,"world",&key);
    assert!(sheet.contains("<p class=\"asof\" data-tab=\"world\">Told so far: day 9, "),"a sheet the tabs would have told differently says when it is told as of: {sheet}");
    let told=story(sheet);
    assert!(told.iter().any(|line|line.contains(&format!("{seller} had a shop's smith temper it to +1 at "))),"{told:#?}");
    assert!(told.iter().any(|line|line.starts_with(&format!("Day 9 · {seller} sold it to {buyer} for 250 col at "))),"{told:#?}");
    // The world stands at the end of the run, and says so.
    assert_eq!(told.last().unwrap(),&format!("Day 9 · At the end of the run it is {buyer}'s."),"{told:#?}");
}

#[test]
fn the_strip_leaves_out_a_thing_whose_story_is_only_the_ordinary_traffic_of_a_run() {
    let mut saved=fixture();
    // Handed on once and tempered once: something happened to it, but nothing that stands out.
    let weapon=saved.world.players[2].weapon.unwrap();
    follow(&mut saved,weapon);
    thing_event(&mut saved,"item-transferred",vec![PlayerId(3),PlayerId(2)],3*1440,Some(weapon),TRANSFER_TO_SOMEONE);
    thing_event(&mut saved,"upgrade",vec![PlayerId(2),PlayerId(3)],4*1440,Some(weapon),1);
    saved.world.items[weapon.index()].plus=1;
    let ctx=context(&saved);
    let story=ctx.noted().items.iter().find(|story|story.item==weapon).expect("a tempered thing is of note");
    assert!(story.history>0&&story.weight<crate::report::things::WORTH_LISTING,"{} of {}",story.history,story.weight);
    assert!(crate::report::things::listed(&ctx,|_|true).is_empty());
}

#[test]
fn a_weapon_that_is_sold_says_its_price_and_not_its_wear_in_the_strip_of_facts() {
    let mut saved=fixture();
    let weapon=saved.world.players[0].weapon.unwrap();
    let kind=saved.world.items[weapon.index()].kind;
    assert!(saved.content.items[kind.index()].buy_price>0,"the fixture's weapon is one a shop sells");
    saved.world.players[0].inventory.insert(kind,1);
    let ctx=context(&saved);
    for target in [Ref::Gear(weapon),Ref::Kind(kind)] {
        let sheet=sheet(&ctx,target);
        let strip=sheet.split("<dl class=\"facts").nth(1).and_then(|rest|rest.split("</dl>").next()).expect("a strip of facts");
        assert!(strip.matches("<dt>").count()<=super::super::skeleton::MAX_HIGHLIGHTS,"the strip is no longer than a strip: {strip}");
        for label in ["<dt>Attack</dt>","<dt>Vendor</dt>"] {assert!(strip.contains(label),"{target:?} keeps {label}: {strip}");}
        assert!(!strip.contains("<dt>Durability</dt>"),"a piece a vendor sells is one of many alike, so its wear is not a fact of it: {strip}");
    }
}

#[test]
fn a_plain_piece_with_no_story_says_how_many_copies_the_world_holds_and_an_upgraded_one_is_its_own() {
    let mut saved=fixture();
    let weapon=saved.world.players[0].weapon.unwrap();
    let kind=saved.world.items[weapon.index()].kind;
    // Two of a kind, neither of note: the sheet of one says so.
    saved.content.items[kind.index()].rarity=a2_content::ItemRarity::Common;
    let mut twin=saved.world.items[weapon.index()].clone();
    twin.id=ItemId(u32::try_from(saved.world.items.len()).unwrap());
    saved.world.items.push(twin);
    saved.world.items[weapon.index()].plus=0;
    let copies=saved.world.items.iter().filter(|piece|piece.kind==kind).count();
    let ctx=context(&saved);
    assert!(sheet(&ctx,Ref::Gear(weapon)).contains(&format!("One of {copies} copies in the world.")));
    saved.world.items[weapon.index()].plus=1;
    let ctx=context(&saved);
    assert!(!sheet(&ctx,Ref::Gear(weapon)).contains("copies in the world"),"a piece with an upgrade is its own");
}

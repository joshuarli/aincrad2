//! The work and living blocks of a person's sheet.
use super::*;
use a2_base::{Permille,Stock};
use a2_content::runtime::SkillName;
use a2_sim::ledger::{Source,Loss,MoneySource,MoneySink,Service};

/// A block of a sheet by its heading, with its links taken away: from the heading to the next.
fn block(sheet:&str,heading:&str)->Option<String> {
    let rest=sheet.split(&format!("<h3>{heading}</h3>")).nth(1)?;
    Some(unlinked(rest.split("<h3>").next().unwrap()))
}

#[test]
fn a_sheet_says_what_someone_did_for_a_living_and_what_living_cost_them() {
    let mut saved=fixture();
    let untouched=render(&saved);
    // Living still shows what they have on them; it has no row to say of how they lived.
    assert!(block(sheet_in(&untouched,"p0"),"Work").is_none()&&!sheet_in(&untouched,"p0").split("<h3>Living</h3>").nth(1).is_some_and(|living|living.split("<h3>").next().unwrap().contains("<dt>")),"nothing is said of someone who has done nothing");
    let content=saved.content.clone();
    let angler=content.careers.iter().find(|career|career.name=="angler").unwrap();
    let fish=content.fish.iter().find(|fish|!fish.named).unwrap().item;
    // A made thing that carries its maker's name: the weapon in hand, made by its bearer at the third grade.
    let weapon=saved.world.players[0].weapon.unwrap();
    saved.world.items[weapon.index()].maker=Some(PlayerId(0));saved.world.items[weapon.index()].grade=3;
    let person=&mut saved.world.players[0];
    person.mind.career=Some(angler.id);person.mind.career_since=SimTime(2*1440);
    person.larder.angling=a2_sim::life::Angling {hours:30,caught:12,traded:0,to_cooks:0,sold:5,earned:80,records:vec![a2_sim::life::Record {fish,grade:5}]};
    person.making.stocks[Stock::Metal.index()]=18;person.making.recipes=vec![content.recipes[0].id];
    person.larder.tally=a2_sim::life::Tally {meals:21,fed_days:9,days:10,cups:2,drinks:1,drunk_days:0,wasted:0,departures:0,departed_fed:0,departed_packed:0,spent_food:140,spent_drink:6,hosted:0,guested:0,hall_meals:0,sickened:0};
    person.home.nights=[1,4,0,5];person.home.rent_paid=300;person.home.inn_paid=40;
    person.body.xp=50;
    // What one person earned and spent is part of all that the world did.
    saved.world.money_sources=80;saved.world.money_sinks=140+6+40+300;
    saved.world.money_initial+=200;saved.world.ledger.money_sources[MoneySource::Birth as usize]+=200;saved.world.players[0].wallet+=200+80;saved.world.players[0].wallet-=140+6+40+300;
    saved.world.ledger.money_sources[MoneySource::ItemSales as usize]=80;saved.world.ledger.stocks[Stock::Metal.index()].sources[Source::Birth as usize]=18;
    for (sink,amount) in [(MoneySink::Food,140),(MoneySink::Drink,6),(MoneySink::Beds,40),(MoneySink::Rent,300)] {saved.world.ledger.money_sinks[sink as usize]=amount;}
    for (service,amount) in [(Service::Beds,40),(Service::Rent,300)] {saved.world.ledger.services[service as usize]=amount;}
    let catch=&mut saved.world.ledger.items[fish.index()];catch.sources[Source::Found as usize]=12;catch.losses[Loss::Sold as usize]=5;catch.losses[Loss::Discarded as usize]=7;catch.col_earned=80;
    let food=content.items.iter().find(|item|item.kind==a2_content::ItemKind::Food).unwrap().id;let drink=content.items.iter().find(|item|item.kind==a2_content::ItemKind::Drink).unwrap().id;
    for (kind,qty,cost) in [(food,21,140),(drink,3,6)] {let flow=&mut saved.world.ledger.items[kind.index()];flow.sources[Source::Bought as usize]=qty;flow.losses[Loss::Eaten as usize]=qty;flow.col_spent=cost;}
    saved.world.ledger.validate(&saved.world.ledger_holdings()).unwrap();
    // Someone who fished more stands above them.
    saved.world.players[3].larder.angling.caught=40;
    let html=render(&saved);
    let sheet=sheet_in(&html,"p0");
    let work=block(sheet,"Work").expect("a work block");
    let row=|block:&str,label:&str|block.split(&format!("<dt>{label}</dt><dd>")).nth(1).unwrap_or_else(||panic!("a {label} row in {block}")).split("</dd>").next().unwrap().to_owned();
    assert_eq!(row(&work,"Trade"),"angler since day 2");
    assert_eq!(row(&work,"Fishing"),format!("2nd of 2 · 12 landed in 30 hours · best: a trophy {} · 80 col from the catch",proper_name(&content.items[fish.index()].name)));
    assert_eq!(row(&work,"Trading"),"1st of 1 · 80 col from selling");
    let grade=|scale:ScaleName,grade:i32|scales::read(&content,scale,grade).word().to_owned();
    assert_eq!(row(&work,"Best works"),format!("{} <span class=\"meta\">({})</span>",escape(&gear_name(&saved,weapon)),grade(ScaleName::GearGrade,3)));
    assert_eq!(row(&work,"Best catches"),format!("{} <span class=\"meta\">({})</span>",escape(&proper_name(&content.items[fish.index()].name)),grade(ScaleName::FareGrade,5)));
    assert_eq!(row(&work,"Materials"),"18 metal · 1 recipe known");
    assert!(!work.contains("Fighting"),"where they stand at fighting is the rank the sheet opens on: {work}");
    let living=block(sheet,"Living").expect("a living block");
    assert_eq!(row(&living,"Table"),"21 meals · fed on 9 of 10 days · 2 cups and 1 drink");
    assert_eq!(row(&living,"Nights"),"5 at home · 4 in a bunk · 1 rough");
    assert_eq!(row(&living,"Col spent"),"140 on food · 6 on drink · 40 on beds · 300 on rent");
    // The blocks stand between who the person is and their life story, and what they name opens.
    let at=|heading:&str|sheet.find(&format!("<h3>{heading}</h3>")).unwrap_or_else(||panic!("a {heading} block"));
    assert!(at("Character")<at("Work")&&at("Work")<at("Living"),"the blocks stand in order beneath who the person is");
    assert!(sheet.find("class=\"kit\"").unwrap()<at("Character"),"what they carry is drawn above who they are");
    for opened in [Ref::Term(Term::Career(angler.id)).key(),Ref::Term(Term::Skill(content.runtime.skill(SkillName::Fishing).unwrap())).key(),Ref::Gear(weapon).key(),Ref::Kind(fish).key(),Ref::Term(Term::Scale(scales::scale(&content,ScaleName::FareGrade).def.id)).key()] {
        assert!(sheet.contains(&format!("=\"{opened}\""))&&html.contains(&format!("data-sheet=\"{opened}\"")),"{opened} is a link with an entry behind it");
    }
    // The other angler has the place above, and nothing else to say.
    let other=block(sheet_in(&html,"p3"),"Work").unwrap();
    assert_eq!(row(&other,"Fishing"),"1st of 2 · 40 landed in 0 hours");
    assert!(!block(sheet_in(&html,"p3"),"Living").is_some_and(|living|living.contains("<dt>")),"Living holds what they carry and no row of its own");
    // A skill of their trade that they have practised is ranked in the directory, not repeated here.
    saved.world.players[0].proficiency.insert(content.runtime.skill(SkillName::Fishing).unwrap(),Permille::new(450));
    assert_eq!(block(sheet_in(&render(&saved),"p0"),"Work"),Some(work));
}

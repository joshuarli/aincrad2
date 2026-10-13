//! The work and living blocks of a person's sheet.
use super::*;
use a2_base::{Permille,Stock};
use a2_content::runtime::SkillName;
use a2_sim::ledger::{Source,Loss,MoneySource,MoneySink,Service};

/// A block of a sheet by its heading, with its links taken away: from the heading to the next.
fn block(sheet:&str,heading:&str)->Option<String> {
    let rest=super::section_of(sheet,&heading.to_lowercase())?;
    Some(unlinked(rest))
}

#[test]
fn a_sheet_says_what_someone_did_for_a_living_and_what_living_cost_them() {
    let mut saved=fixture();
    let untouched=render(&saved);
    assert!(block(sheet_in(&untouched,"p0"),"Work").is_none()&&block(sheet_in(&untouched,"p0"),"Living").is_none(),"nothing is said of someone who has done nothing");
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
    let row=|block:&str,label:&str|block.split(&format!("<span class=\"k\">{label}</span><span>")).nth(1).unwrap_or_else(||panic!("a {label} row in {block}")).split("</span></div>").next().unwrap().to_owned();
    // Their trade is in the strip with their level, and what they landed is the chips of the first of each; what they did for a living is
    // told by what came of it: what they sold and where they slept.
    assert_eq!(row(&work,"Trade"),"80 col from selling");
    assert_eq!(row(&work,"Best works"),format!("{}",escape(&proper_name(&content.items[saved.world.items[weapon.index()].kind.index()].name))),"the best of what they made, a kind once");
    assert_eq!(row(&work,"Home"),"5 nights at home, 4 nights in a bunk, 1 night rough");
    for cut in ["Fishing","Best catches","Materials","Fighting","Table","Col spent"] {assert!(!work.contains(&format!("<span class=\"k\">{cut}</span>")),"{cut} is no row of the sheet: {work}");}
    // What they hold is drawn above who they are, who they are above how they stand, and how they stand above what they did.
    let at=|heading:&str|sheet.find(&format!("data-section=\"{}\"",heading.to_lowercase())).unwrap_or_else(||panic!("a {heading} block"));
    assert!(at("Kit")<at("Character")&&at("Character")<at("Standing")&&at("Standing")<at("Work"),"the blocks stand in order beneath who the person is");
    for opened in [Ref::Term(Term::Career(angler.id)).key(),Ref::Gear(weapon).key()] {
        assert!(sheet.contains(&format!("=\"{opened}\""))&&html.contains(&format!("data-sheet=\"{opened}\"")),"{opened} is a link with an entry behind it");
    }
    // The other angler landed more and has nothing else to say.
    assert!(block(sheet_in(&html,"p3"),"Work").is_none(),"a catch alone is no row of work");
    // A skill of their trade that they have practised is ranked in the directory, not repeated here.
    saved.world.players[0].proficiency.insert(content.runtime.skill(SkillName::Fishing).unwrap(),Permille::new(450));
    assert_eq!(block(sheet_in(&render(&saved),"p0"),"Work"),Some(work));
}

//! A world's economy at a glance: what was made, caught, eaten and sold by kind, where
//! the col came from and where it went, and what each town charged for bulk week by
//! week. Every figure is a tally the simulation kept, a sum over chronicle events or
//! kept sales, or a price the simulation gives for a week; what no record tells apart
//! is counted together and named for all that is in it.
use a2_base::Stock;
use a2_base::ids::LocationId;
use a2_content::{Content,ItemKind,ItemRarity};
use a2_protocol::Good;
use a2_sim::World;
use a2_sim::life::crafting::CRAFTS;
use crate::fields;

/// So many of one sort of thing, or so much col to or from one place.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Count {pub label:String,pub amount:u64}
impl Count {fn new(label:impl Into<String>,amount:u64)->Self {Self {label:label.into(),amount}}}

/// Things of one kind counted by sort: `counts` says what is counted.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Tally {pub title:&'static str,pub counts:&'static str,pub lines:Vec<Count>}

/// Col by where it went or where it came from. The parts add up to the total, unless
/// the records disagree: `over` is how much more the parts the records tell apart come
/// to than the world's own total, and is nothing in a world whose counts are sound.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Flow {pub total:u64,pub parts:Vec<Count>,pub over:u64}

/// What one town's shops charged for a unit of each stock, week by week, the first week first.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Market {pub location:LocationId,pub stocks:Vec<(Stock,Vec<u32>)>}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Economy {
    /// What was made, by every craft of the pack, and then only what has something in
    /// it of what was caught, eaten and sold.
    pub tallies:Vec<Tally>,
    pub spent:Flow,
    pub earned:Flow,
    /// The col the world began with, and the col in the purses of the living now.
    pub began_with:u64,
    pub held:u64,
    pub markets:Vec<Market>,
}

fn events<'a>(world:&'a World,content:&Content,kind:&str)->impl Iterator<Item=&'a a2_sim::state::ChronicleEvent> {
    let kind=content.chronicle_kinds.iter().find(|def|def.name==kind).map(|def|def.id);
    world.chronicle.iter().filter(move |event|Some(event.kind)==kind)
}
/// The col a kind of event moved, which such an event carries as its value.
fn col(world:&World,content:&Content,kind:&str)->u64 {events(world,content,kind).map(|event|u64::try_from(event.value).unwrap_or(0)).sum()}

/// Pieces of work by craft. Every craft of the pack has a line, so a craft nobody
/// practised shows as one. A craft is a skill some recipe is worked by; where the
/// simulation keeps no tally of it, the pieces that carry their maker are counted.
fn made(world:&World,content:&Content)->Tally {
    let lines=content.skills.iter().filter(|skill|content.recipes.iter().any(|recipe|recipe.craft==skill.id)).map(|skill|{
        let amount=match CRAFTS.iter().position(|name|content.runtime.skill(*name)==Some(skill.id)) {
            Some(craft)=>world.players.iter().flat_map(|player|player.making.works.made[craft]).map(u64::from).sum(),
            None=>world.items.iter().filter(|item|item.grade>0&&item.maker.is_some()&&content.recipes.iter().any(|recipe|recipe.craft==skill.id&&recipe.makes==a2_content::Made::Item(item.kind))).count() as u64,
        };
        Count::new(skill.name.replace('-'," "),amount)
    }).collect();
    Tally {title:"Made",counts:"pieces of work, by craft",lines}
}

/// Fish landed by how rare the kind is, from what each water has given.
fn caught(world:&World)->Tally {
    let lines=ItemRarity::ALL.iter().enumerate().map(|(at,rarity)|Count::new(rarity.name(),world.waters.iter().map(|water|water.tally.caught.get(at).map_or(0,|grades|grades.iter().map(|count|u64::from(*count)).sum::<u64>())).sum())).filter(|line|line.amount>0).collect();
    Tally {title:"Caught",counts:"fish landed, by rarity",lines}
}

fn eaten(world:&World)->Tally {
    let sum=|of:fn(&a2_sim::life::Tally)->u16|world.players.iter().map(|player|u64::from(of(&player.larder.tally))).sum::<u64>();
    let lines=[("meals",sum(|tally|tally.meals)),("cups",sum(|tally|tally.cups)),("drinks",sum(|tally|tally.drinks))].into_iter().filter(|(_,amount)|*amount>0).map(|(label,amount)|Count::new(label,amount)).collect();
    Tally {title:"Eaten and drunk",counts:"by what it was",lines}
}

/// What was sold for col, by kind: the catch sold to shops, and what one person sold another.
fn sold(world:&World,content:&Content)->Tally {
    let mut kinds=[("fish, to shops",world.players.iter().map(|player|u64::from(player.larder.angling.sold)).sum::<u64>()),("fish",0),("servings",0),("units of stock",0),("made parts",0),("carried goods",0),("pieces of gear",0),("books and guides",0),("facts",0)];
    for good in fields::sales(world).iter().flat_map(|sale|sale.goods) {
        let (at,amount)=match good {
            Good::Graded {kind,qty,..}=>(if content.fish.iter().any(|fish|fish.item==*kind) {1} else {2},u64::from(*qty)),
            Good::Stock {amount,..}=>(3,u64::from(*amount)),
            Good::Parts {qty,..}=>(4,u64::from(*qty)),
            Good::Items {qty,..}=>(5,u64::from(*qty)),
            Good::Item {item}=>(if matches!(content.items[world.items[item.index()].kind.index()].kind,ItemKind::Book|ItemKind::Guide) {7} else {6},1),
            Good::Fact {..}=>(8,1),
            Good::Col {..}=>continue,
        };
        kinds[at].1+=amount;
    }
    Tally {title:"Sold",counts:"to shops where it says so, else between people, by kind",lines:kinds.into_iter().filter(|(_,amount)|*amount>0).map(|(label,amount)|Count::new(label,amount)).collect()}
}

/// A total split into the parts records tell apart and one more for all the rest. Where
/// the parts come to more than the total there is no rest, and the excess is reported
/// for whoever shows the flow to say.
fn flow(total:u64,known:Vec<Count>,rest:&str)->Flow {
    let told:u64=known.iter().map(|part|part.amount).sum();
    let mut parts:Vec<Count>=known.into_iter().filter(|part|part.amount>0).collect();
    if total>told {parts.push(Count::new(rest,total-told));}
    Flow {total,parts,over:told.saturating_sub(total)}
}

impl Economy {
    /// Whether nothing was made, caught, eaten, sold, earned or spent.
    pub fn is_quiet(&self)->bool {self.tallies.iter().all(|tally|tally.lines.iter().all(|line|line.amount==0))&&self.spent.total==0&&self.earned.total==0}
}

pub fn economy(world:&World,content:&Content)->Economy {
    let sum=|of:&dyn Fn(&a2_sim::state::Player)->u64|world.players.iter().map(of).sum::<u64>();
    let spent=flow(world.money_sinks,vec![
        Count::new("food and drink",sum(&|player|u64::from(player.larder.tally.spent_food)+u64::from(player.larder.tally.spent_drink))),
        Count::new("beds at an inn",sum(&|player|u64::from(player.home.inn_paid))),
        Count::new("rent",sum(&|player|u64::from(player.home.rent_paid))),
        Count::new("goods from shops and estate sales",col(world,content,"buy")+col(world,content,"estate-bought")),
    ],"fees: repairs, tempering, stations and pastimes");
    let earned=flow(world.money_sources,vec![
        Count::new("loot and stock sold to shops",col(world,content,"sell")),
        Count::new("the catch sold to shops",sum(&|player|u64::from(player.larder.angling.earned))),
    ],"fights, quests, chests and other sales to shops");
    let markets=content.stock_markets.iter().map(|market|Market {location:market.location,stocks:Stock::ALL.iter().map(|stock|(*stock,world.stock_prices_by_week(market.location,*stock).expect("a town with a market has a price for every stock"))).collect()}).collect();
    Economy {
        tallies:[made(world,content),caught(world),eaten(world),sold(world,content)].into_iter().filter(|tally|!tally.lines.is_empty()).collect(),
        spent,earned,began_with:world.money_initial,held:world.players.iter().filter(|player|player.is_alive()).map(|player|u64::from(player.wallet)).sum(),markets,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_base::ids::{EventId,PlayerId};
    use a2_content::runtime::SkillName;
    use a2_sim::state::ChronicleEvent;

    fn fixture()->(Content,World) {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=4;content.population.cast=false;
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();(content,world)
    }
    fn record(world:&mut World,content:&Content,kind:&str,value:i32) {
        let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(ChronicleEvent {id,time:SimTime(100),kind:content.chronicle_kinds.iter().find(|def|def.name==kind).unwrap().id,actors:vec![PlayerId(0)],location:LocationId(0),reasons:vec![],item:None,commitment:None,value,expedition:None,fact:None,second:None});
    }
    fn lines(counts:&[Count])->Vec<(&str,u64)> {counts.iter().map(|count|(count.label.as_str(),count.amount)).collect()}

    #[test]
    fn col_is_split_by_what_the_records_tell_apart_and_the_parts_add_up() {
        let (content,mut world)=fixture();
        assert!(economy(&world,&content).is_quiet(),"nothing has happened yet");
        world.players[0].larder.tally.spent_food=60;world.players[0].larder.tally.spent_drink=20;
        world.players[1].home.inn_paid=30;world.players[2].home.rent_paid=100;
        record(&mut world,&content,"buy",50);record(&mut world,&content,"estate-bought",15);
        world.money_sinks=400;
        record(&mut world,&content,"sell",90);world.players[3].larder.angling.earned=60;
        world.money_sources=1000;
        let told=economy(&world,&content);
        assert!(!told.is_quiet());
        assert_eq!((told.spent.total,lines(&told.spent.parts)),(400,vec![("food and drink",80),("beds at an inn",30),("rent",100),("goods from shops and estate sales",65),("fees: repairs, tempering, stations and pastimes",125)]));
        assert_eq!((told.earned.total,lines(&told.earned.parts)),(1000,vec![("loot and stock sold to shops",90),("the catch sold to shops",60),("fights, quests, chests and other sales to shops",850)]));
        for flow in [&told.spent,&told.earned] {assert_eq!((flow.parts.iter().map(|part|part.amount).sum::<u64>(),flow.over),(flow.total,0));}
        // Records that come to more than the world says was spent are reported as disagreeing, not made to fit.
        world.money_sinks=200;
        let short=economy(&world,&content).spent;
        assert_eq!((short.total,short.over,short.parts.len()),(200,75,4));
        world.money_sinks=400;
        // A part nothing went to is not listed, and neither is a rest of nothing.
        world.players[2].home.rent_paid=0;world.money_sinks=175;
        assert_eq!(lines(&economy(&world,&content).spent.parts),[("food and drink",80),("beds at an inn",30),("goods from shops and estate sales",65)]);
        assert_eq!((told.began_with,told.held),(world.money_initial,world.players.iter().map(|player|u64::from(player.wallet)).sum()));
    }

    #[test]
    fn what_was_made_caught_eaten_and_sold_is_counted_by_kind() {
        let (content,mut world)=fixture();
        let cooking=CRAFTS.iter().position(|craft|*craft==SkillName::Cooking).unwrap();
        world.players[0].making.works.made[cooking]=[1,4,0,0,0];world.players[1].making.works.made[cooking]=[0,2,0,0,0];
        world.waters[0].tally.caught[1]=[3,2,0,0,1];world.waters[0].tally.caught[3]=[0,0,0,0,2];
        world.players[2].larder.tally.meals=30;world.players[3].larder.tally.meals=12;world.players[3].larder.tally.cups=5;
        world.players[2].larder.angling.sold=7;
        let told=economy(&world,&content);
        let tally=|title:&str|told.tallies.iter().find(|tally|tally.title==title).unwrap_or_else(||panic!("a tally of what was {title}"));
        // Every craft of the pack has a line, so one nobody practised shows as nothing made.
        let crafts:Vec<String>=content.skills.iter().filter(|skill|content.recipes.iter().any(|recipe|recipe.craft==skill.id)).map(|skill|skill.name.replace('-'," ")).collect();
        assert_eq!(tally("Made").lines.iter().map(|line|line.label.clone()).collect::<Vec<_>>(),crafts);
        assert_eq!(tally("Made").lines.iter().map(|line|line.amount).sum::<u64>(),7);
        assert_eq!(tally("Made").lines.iter().find(|line|line.label=="cooking").map(|line|line.amount),Some(7));
        assert_eq!(lines(&tally("Caught").lines),[(ItemRarity::Common.name(),6),(ItemRarity::Rare.name(),2)]);
        assert_eq!(lines(&tally("Eaten and drunk").lines),[("meals",42),("cups",5)]);
        assert_eq!(lines(&tally("Sold").lines),[("fish, to shops",7)]);
    }

    #[test]
    fn every_town_with_a_market_has_a_price_for_every_stock_in_every_week() {
        let (content,mut world)=fixture();
        world.time=SimTime(15*1440);
        let told=economy(&world,&content);
        assert_eq!(told.markets.iter().map(|market|market.location).collect::<Vec<_>>(),content.stock_markets.iter().map(|market|market.location).collect::<Vec<_>>());
        assert!(!told.markets.is_empty(),"the pack has towns that trade in stock");
        for market in &told.markets {
            assert_eq!(market.stocks.iter().map(|(stock,_)|*stock).collect::<Vec<_>>(),Stock::ALL);
            for (stock,weeks) in &market.stocks {
                assert_eq!(weeks.len(),3,"day 15 is in the third week");
                assert_eq!(weeks.last().copied(),world.stock_price(market.location,*stock),"the last week's price is this week's");
            }
        }
    }
}

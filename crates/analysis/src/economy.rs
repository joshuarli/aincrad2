//! A world's economy: production and consumption indicators from the physical ledger,
//! existing tallies and kept trades, exact classified money flows from the physical ledger, and
//! the prices each town charged for stocks by week. Money has no residual category.
use a2_base::Stock;
use a2_base::ids::LocationId;
use a2_content::{Content,ItemKind,ItemRarity};
use a2_protocol::Good;
use a2_sim::World;
use a2_sim::ledger::{Flow as LedgerFlow,Loss,Source};
use crate::fields;

/// So many of one sort of thing, or so much col to or from one place.
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct Count {pub label:String,pub amount:u64}
impl Count {fn new(label:impl Into<String>,amount:u64)->Self {Self {label:label.into(),amount}}}

/// Things of one kind counted by sort: `counts` says what is counted.
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct Tally {pub title:String,pub counts:String,
    /// What is counted when each line is a rarity, so a page may dress it in that rarity's colour
    /// and open the things of that rarity that were followed.
    pub by_rarity:Option<Counted>,pub lines:Vec<Count>}

/// What a count by rarity is a count of.
#[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub enum Counted {Crafted,Caught,Eaten}

/// Exact col by classified world source or sink, whose parts add to its total.
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct Flow {pub total:u64,pub parts:Vec<Count>}

/// What one town's shops charged for a unit of each stock, week by week, the first week first.
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct Market {pub location:LocationId,pub stocks:Vec<(Stock,Vec<u32>)>}

#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct Economy {
    /// What was made, caught, eaten and sold: only a tally with something in it.
    pub tallies:Vec<Tally>,
    pub spent:Flow,
    pub earned:Flow,
    /// The col the world began with, and col in all purses, including dead estates.
    pub began_with:u64,
    pub held:u64,
    pub estates_held:u64,
    pub markets:Vec<Market>,
}

/// The units of item kinds that one ledger counter reached, by how rare the kind is. Only
/// rarities something reached have a line.
fn by_rarity(world:&World,content:&Content,reached:impl Fn(&LedgerFlow)->u64)->Vec<Count> {
    ItemRarity::ALL.iter().map(|rarity|Count::new(rarity.name(),content.items.iter().map(|kind|reached(&world.ledger.items[kind.id.index()])).zip(&content.items).filter(|(_,kind)|kind.rarity==*rarity).map(|(amount,_)|amount).sum())).filter(|line|line.amount>0).collect()
}

/// Things made, by how rare the kind is. Parts and stock are not kinds of item and are not counted.
fn made(world:&World,content:&Content)->Tally {
    Tally {title:"Crafted".into(),counts:"pieces of work, by rarity".into(),by_rarity:Some(Counted::Crafted),lines:by_rarity(world,content,|flow|flow.sources[Source::Made as usize])}
}

/// Fish landed by how rare the kind is, from what each water has given.
fn caught(world:&World)->Tally {
    let lines=ItemRarity::ALL.iter().enumerate().map(|(at,rarity)|Count::new(rarity.name(),world.waters.iter().map(|water|water.tally.caught.get(at).map_or(0,|grades|grades.iter().map(|count|u64::from(*count)).sum::<u64>())).sum())).filter(|line|line.amount>0).collect();
    Tally {title:"Fish caught".into(),counts:"fish landed, by rarity".into(),by_rarity:Some(Counted::Caught),lines}
}

/// Food and drink taken, by how rare the kind is.
fn eaten(world:&World,content:&Content)->Tally {
    Tally {title:"Food and drink eaten".into(),counts:"meals, cups and drinks, by rarity".into(),by_rarity:Some(Counted::Eaten),lines:by_rarity(world,content,|flow|flow.losses[Loss::Eaten as usize])}
}

/// What was sold for col, by kind: the catch sold to shops, and what one person sold another.
fn sold(world:&World,content:&Content)->Tally {
    let mut kinds=[("fish, to shops",world.players.iter().map(|player|u64::from(player.larder.angling.sold)).sum::<u64>()),("fish",0),("servings",0),("units of stock",0),("made parts",0),("carried goods",0),("pieces of gear",0),("books and guides",0),("facts",0)];
    for good in fields::sales(world).iter().flat_map(|sale|sale.goods.iter()) {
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
    Tally {title:"Sold for col".into(),counts:"to shops where it says so, else between people, by kind".into(),by_rarity:None,lines:kinds.into_iter().filter(|(_,amount)|*amount>0).map(|(label,amount)|Count::new(label,amount)).collect()}
}

impl Economy {
    /// Whether nothing was made, caught, eaten, sold, earned or spent.
    pub fn is_quiet(&self)->bool {self.tallies.iter().all(|tally|tally.lines.iter().all(|line|line.amount==0))&&self.spent.total==0&&self.earned.total==0}

    /// The economy of the stretch between `earlier`, the same world's economy at an earlier moment,
    /// and this one: what was made, caught, eaten, sold, earned and spent in between, with the col
    /// in all purses at the start standing where the world's opening col stood, so that what the
    /// stretch began with and earned still comes to what it spent and holds. Each town's prices
    /// start at the week the stretch began in.
    pub fn since(&self,earlier:&Economy)->Economy {
        let less=|now:&[Count],then:&[Count]|->Vec<Count> {now.iter().map(|line|Count::new(line.label.clone(),line.amount.saturating_sub(then.iter().find(|known|known.label==line.label).map_or(0,|known|known.amount)))).collect()};
        let flow=|now:&Flow,then:&Flow|Flow {total:now.total.saturating_sub(then.total),parts:less(&now.parts,&then.parts)};
        let tallies=self.tallies.iter().map(|tally| {
            let then=earlier.tallies.iter().find(|known|known.title==tally.title).map_or(&[][..],|known|&known.lines[..]);
            Tally {title:tally.title.clone(),counts:tally.counts.clone(),by_rarity:tally.by_rarity,lines:less(&tally.lines,then).into_iter().filter(|line|line.amount>0).collect()}
        }).filter(|tally|!tally.lines.is_empty()).collect();
        let markets=self.markets.iter().map(|market| {
            // The week the earlier moment fell in is the stretch's first.
            let begun=earlier.markets.iter().find(|known|known.location==market.location).and_then(|known|known.stocks.first()).map_or(0,|(_,weekly)|weekly.len().saturating_sub(1));
            Market {location:market.location,stocks:market.stocks.iter().map(|(stock,weekly)|(*stock,weekly[begun.min(weekly.len().saturating_sub(1))..].to_vec())).collect()}
        }).collect();
        Economy {tallies,spent:flow(&self.spent,&earlier.spent),earned:flow(&self.earned,&earlier.earned),began_with:earlier.held,held:self.held,estates_held:self.estates_held,markets}
    }
}

pub fn economy(world:&World,content:&Content)->Economy {
    use a2_sim::ledger::{MoneySource,MoneySink};
    let holdings=world.ledger_holdings();world.ledger.validate(&holdings).expect("economy requires balanced physical flows");
    let spent=Flow {total:world.ledger.money_sinks.iter().sum(),parts:MoneySink::ALL.iter().map(|kind|Count::new(kind.name(),world.ledger.money_sinks[*kind as usize])).filter(|part|part.amount>0).collect()};
    let earned=Flow {total:world.ledger.money_sources.iter().skip(1).sum(),parts:MoneySource::ALL.iter().filter(|kind|**kind!=MoneySource::Birth).map(|kind|Count::new(kind.name(),world.ledger.money_sources[*kind as usize])).filter(|part|part.amount>0).collect()};
    let markets=content.stock_markets.iter().map(|market|Market {location:market.location,stocks:Stock::ALL.iter().map(|stock|(*stock,world.stock_prices_by_week(market.location,*stock).expect("a town with a market has a price for every stock"))).collect()}).collect();
    Economy {
        tallies:[made(world,content),caught(world),eaten(world,content),sold(world,content)].into_iter().filter(|tally|!tally.lines.is_empty()).collect(),
        spent,earned,began_with:world.ledger.money_sources[MoneySource::Birth as usize],held:holdings.col,estates_held:holdings.estates_col,markets,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_base::ids::PlayerId;

    fn fixture()->(Content,World) {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=4;content.population.cast=false;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();(content,world)
    }
    fn lines(counts:&[Count])->Vec<(&str,u64)> {counts.iter().map(|count|(count.label.as_str(),count.amount)).collect()}

    #[test]
    fn a_stretch_of_the_economy_is_what_changed_between_two_moments_and_still_balances() {
        let count=|label:&str,amount|Count::new(label,amount);
        let flow=|parts:&[(&str,u64)]|Flow {total:parts.iter().map(|(_,amount)|amount).sum(),parts:parts.iter().map(|(label,amount)|count(label,*amount)).collect()};
        let tally=|lines:&[(&str,u64)]|Tally {title:"Crafted".into(),counts:"pieces".into(),by_rarity:Some(Counted::Crafted),lines:lines.iter().map(|(label,amount)|count(label,*amount)).collect()};
        let market=|weeks:&[u32]|Market {location:LocationId(0),stocks:vec![(Stock::Wood,weeks.to_vec())]};
        let then=Economy {tallies:vec![tally(&[("Common",4)])],spent:flow(&[("Shops",30)]),earned:flow(&[("Quests",50)]),began_with:100,held:120,estates_held:0,markets:vec![market(&[10,11])]};
        let now=Economy {tallies:vec![tally(&[("Common",9),("Rare",2)])],spent:flow(&[("Shops",70),("Rent",5)]),earned:flow(&[("Quests",90)]),began_with:100,held:115,estates_held:3,markets:vec![market(&[10,11,12,13])]};
        assert_eq!(now.held+now.spent.total,now.began_with+now.earned.total,"the fixture balances");
        let told=now.since(&then);
        assert_eq!(told.tallies.len(),1);assert_eq!(lines(&told.tallies[0].lines),[("Common",5),("Rare",2)]);
        assert_eq!((told.spent.total,lines(&told.spent.parts)),(45,vec![("Shops",40),("Rent",5)]));
        assert_eq!((told.earned.total,lines(&told.earned.parts)),(40,vec![("Quests",40)]));
        assert_eq!(told.held+told.spent.total,told.began_with+told.earned.total,"what the stretch began with and earned comes to what it spent and holds");
        assert_eq!(told.markets[0].stocks[0].1,[11,12,13],"prices start at the week the stretch began in");
        assert!(now.since(&now).is_quiet(),"no time passing changes nothing");
    }

    #[test]
    fn shop_flows_use_exact_ledger_categories_without_a_remainder() {
        use a2_protocol::{Action,Act,Turn};
        let (content,mut world)=fixture();
        let (vendor,item)=content.vendors.iter().filter(|vendor|vendor.location==content.population.start).find_map(|vendor|vendor.stock.iter().find(|line|line.price>0&&u32::from(line.price)<=world.players[0].wallet&&content.material(line.item).is_none()).map(|line|(vendor.id,line.item))).expect("starting town sells a carried good");
        let applied=world.apply(PlayerId(0),Turn {acts:vec![Act::Buy {vendor,item,qty:1},Act::Sell {vendor,item,qty:1}],action:Action::Wait {minutes:1}});assert!(applied.act_failures.is_empty());
        let told=economy(&world,&content);assert!(told.spent.total>0&&told.earned.total>0);
        assert_eq!(told.spent.parts.iter().map(|part|part.amount).sum::<u64>(),told.spent.total);assert_eq!(told.earned.parts.iter().map(|part|part.amount).sum::<u64>(),told.earned.total);
        assert_eq!(told.held+told.spent.total,told.began_with+told.earned.total);world.validate_invariants().unwrap();
    }

    #[test]
    fn what_was_made_caught_eaten_and_sold_is_counted_by_kind() {
        let (content,mut world)=fixture();
        // Items are counted by the rarity of their kind; each unit that came in goes out again so the ledger stays balanced.
        let kind=|rarity:ItemRarity|content.items.iter().find(|item|item.rarity==rarity).unwrap_or_else(||panic!("the pack has a {} item",rarity.name())).id;
        let (common,rare)=(kind(ItemRarity::Common),kind(ItemRarity::Rare));
        let flow=&mut world.ledger.items[common.index()];flow.sources[Source::Made as usize]=5;flow.sources[Source::Bought as usize]=30;flow.losses[Loss::Used as usize]=5;flow.losses[Loss::Eaten as usize]=30;
        let flow=&mut world.ledger.items[rare.index()];flow.sources[Source::Made as usize]=2;flow.sources[Source::Bought as usize]=1;flow.losses[Loss::Used as usize]=2;flow.losses[Loss::Eaten as usize]=1;
        world.waters[0].tally.caught[1]=[3,2,0,0,1];world.waters[0].tally.caught[3]=[0,0,0,0,2];
        world.players[2].larder.angling.sold=7;
        let told=economy(&world,&content);
        let tally=|title:&str|told.tallies.iter().find(|tally|tally.title==title).unwrap_or_else(||panic!("a tally of what was {title}"));
        // Made and eaten are counted by rarity exactly as the catch is, and only those three are.
        assert_eq!(told.tallies.iter().map(|tally|(tally.title.as_str(),tally.by_rarity)).collect::<Vec<_>>(),[("Crafted",Some(Counted::Crafted)),("Fish caught",Some(Counted::Caught)),("Food and drink eaten",Some(Counted::Eaten)),("Sold for col",None)]);
        assert_eq!(lines(&tally("Crafted").lines),[(ItemRarity::Common.name(),5),(ItemRarity::Rare.name(),2)]);
        assert_eq!(lines(&tally("Fish caught").lines),[(ItemRarity::Common.name(),6),(ItemRarity::Rare.name(),2)]);
        assert_eq!(lines(&tally("Food and drink eaten").lines),[(ItemRarity::Common.name(),30),(ItemRarity::Rare.name(),1)]);
        assert_eq!(lines(&tally("Sold for col").lines),[("fish, to shops",7)]);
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

//! Cumulative physical flows, with transfers kept separate from creation and loss.
use a2_base::{Part,Stock,ids::ItemKindId};
use serde::{Deserialize,Serialize};
use crate::copy_table::CopyTable;

macro_rules! domain_enum {($name:ident {$($variant:ident=>$label:literal),*$(,)?})=>{
    #[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
    pub enum $name {$($variant),*}
    impl $name {pub const ALL:&'static [Self]=&[$(Self::$variant),*];pub const fn name(self)->&'static str {match self {$(Self::$variant=>$label),*}}}
}}
domain_enum!(Source {Birth=>"birth",Bought=>"bought",Dropped=>"dropped",Made=>"made",Found=>"found",Quest=>"quest",Recovered=>"recovered",Converted=>"converted"});
domain_enum!(Loss {Eaten=>"eaten",Used=>"used",Recipe=>"recipe",Sold=>"sold",Destroyed=>"destroyed",Discarded=>"discarded",Lost=>"lost",ConvertedToStock=>"converted-to-stock",ConvertedToParts=>"converted-to-parts",Quest=>"quest"});
domain_enum!(MoneySource {Birth=>"birth",Monster=>"monsters",Boss=>"bosses",Quest=>"quests",Chest=>"chests",ItemSales=>"item-sales",StockSales=>"stock-sales",Fortune=>"fortunes",Settled=>"settled"});
domain_enum!(MoneySink {Goods=>"goods",Food=>"food",Drink=>"drink",Gear=>"gear",Remedies=>"remedies",BulkStock=>"bulk-stock",Beds=>"beds",Rent=>"rent",Station=>"stations",Repair=>"repairs",Tempering=>"tempering",Care=>"care",Pastime=>"pastimes",Service=>"services",Lost=>"lost"});
domain_enum!(Service {Beds=>"beds",Rent=>"rent",Station=>"stations",Repair=>"repairs",Tempering=>"tempering",Care=>"care",Pastime=>"pastimes",Teaching=>"teaching",Prosthetics=>"prosthetics"});

/// Physical units entered and removed. Money columns count transactions with shops;
/// a transfer between people neither enters nor removes a physical unit or col.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default,Serialize,Deserialize)]
pub struct Flow {pub sources:[u64;Source::ALL.len()],pub losses:[u64;Loss::ALL.len()],pub col_spent:u64,pub col_earned:u64}
fn add(held:&mut u64,amount:u64) {*held=held.checked_add(amount).expect("flow counter overflow");}
fn total(values:&[u64])->u64 {values.iter().try_fold(0u64,|sum,value|sum.checked_add(*value)).expect("flow total overflow")}
fn checked_total(values:impl IntoIterator<Item=u64>)->Result<u64,String> {values.into_iter().try_fold(0u64,|sum,value|sum.checked_add(value)).ok_or_else(||"flow total overflow".into())}
fn subtract<const N:usize>(now:&[u64;N],before:&[u64;N])->Result<[u64;N],String> {let mut result=[0;N];for index in 0..N {result[index]=now[index].checked_sub(before[index]).ok_or("flow counter decreased")?;}Ok(result)}
impl Flow {
    pub fn entered(&self)->u64 {total(&self.sources)}
    pub fn left(&self)->u64 {total(&self.losses)}
    pub fn is_empty(&self)->bool {self.sources.iter().chain(self.losses.iter()).all(|count|*count==0)&&self.col_spent==0&&self.col_earned==0}
    fn delta(&self,before:&Self)->Result<Self,String> {Ok(Self {sources:subtract(&self.sources,&before.sources)?,losses:subtract(&self.losses,&before.losses)?,col_spent:self.col_spent.checked_sub(before.col_spent).ok_or("spending decreased")?,col_earned:self.col_earned.checked_sub(before.col_earned).ok_or("earnings decreased")?})}
    fn absorb(&mut self,delta:&Self)->Result<(),String> {for (held,amount) in self.sources.iter_mut().zip(delta.sources) {add(held,amount);}for (held,amount) in self.losses.iter_mut().zip(delta.losses) {add(held,amount);}add(&mut self.col_spent,delta.col_spent);add(&mut self.col_earned,delta.col_earned);Ok(())}
    fn validate(&self,held:u64,label:&str)->Result<(),String> {let expected=checked_total(self.sources)?.checked_sub(checked_total(self.losses)?).ok_or_else(||format!("{label}: losses exceed ingress"))?;if expected!=held {return Err(format!("{label}: ledger holds {expected}, physical holdings {held}"));}Ok(())}
}
/// Cumulative counters bounded by the pack's item kinds and fixed resource enums.
/// Services include payments to other people; only payments leaving the world are
/// money sinks. Death leaves a purse held by its estate until a rule removes it.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Ledger {pub money_sources:[u64;MoneySource::ALL.len()],pub money_sinks:[u64;MoneySink::ALL.len()],pub services:[u64;Service::ALL.len()],pub items:CopyTable<Flow>,pub stocks:[Flow;5],pub parts:[Flow;5]}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LedgerDelta {
    pub money_sources:[u64;MoneySource::ALL.len()],pub money_sinks:[u64;MoneySink::ALL.len()],pub services:[u64;Service::ALL.len()],
    item_kinds:usize,items:Vec<(ItemKindId,Flow)>,pub stocks:[Flow;5],pub parts:[Flow;5],
}
impl LedgerDelta {
    pub fn items(&self)->&[(ItemKindId,Flow)] {&self.items}
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Holdings {pub col:u64,pub estates_col:u64,pub items:Vec<u64>,pub stocks:[u64;5],pub parts:[u64;5]}
impl Ledger {
    pub fn new(item_kinds:usize)->Self {Self {money_sources:[0;MoneySource::ALL.len()],money_sinks:[0;MoneySink::ALL.len()],services:[0;Service::ALL.len()],items:vec![Flow::default();item_kinds].into(),stocks:[Flow::default();5],parts:[Flow::default();5]}}
    pub(crate) fn copy(&mut self)->Self {
        Self {money_sources:self.money_sources,money_sinks:self.money_sinks,services:self.services,items:self.items.copy(),stocks:self.stocks,parts:self.parts}
    }
    pub(crate) fn settle(&mut self) {self.items.settle();}
    pub fn delta(&self,before:&Self)->Result<LedgerDelta,String> {
        if self.items.len()!=before.items.len() {return Err("ledger item cardinality differs".into());}
        let mut result=LedgerDelta {money_sources:subtract(&self.money_sources,&before.money_sources)?,money_sinks:subtract(&self.money_sinks,&before.money_sinks)?,services:subtract(&self.services,&before.services)?,item_kinds:self.items.len(),items:Vec::new(),stocks:[Flow::default();5],parts:[Flow::default();5]};
        let mut item=|at:usize,now:&Flow|->Result<(),String> {
            let was=&before.items[at];
            if now!=was {
                let flow=now.delta(was)?;
                if !flow.is_empty() {result.items.push((ItemKindId(u16::try_from(at).map_err(|_|"ledger item kind exceeds u16")?),flow));}
            }
            Ok(())
        };
        if let Some(written)=self.items.writes_from(&before.items) {
            for (at,flow) in written {item(*at,flow)?;}
        } else {
            for (at,flow) in self.items.iter().enumerate() {item(at,flow)?;}
        }
        result.items.sort_unstable_by_key(|(kind,_)|*kind);
        for index in 0..5 {result.stocks[index]=self.stocks[index].delta(&before.stocks[index])?;result.parts[index]=self.parts[index].delta(&before.parts[index])?;}
        Ok(result)
    }
    pub fn accumulate(&mut self,delta:&LedgerDelta)->Result<(),String> {
        if self.items.len()!=delta.item_kinds {return Err("ledger item cardinality differs".into());}
        let sum=|target:&mut u64,amount:u64|->Result<(),String> {*target=target.checked_add(amount).ok_or("ledger counter overflow")?;Ok(())};
        for (target,amount) in self.money_sources.iter_mut().zip(delta.money_sources) {sum(target,amount)?;}
        for (target,amount) in self.money_sinks.iter_mut().zip(delta.money_sinks) {sum(target,amount)?;}
        for (target,amount) in self.services.iter_mut().zip(delta.services) {sum(target,amount)?;}
        for (kind,flow) in &delta.items {self.items[kind.index()].absorb(flow)?;}
        for index in 0..5 {self.stocks[index].absorb(&delta.stocks[index])?;self.parts[index].absorb(&delta.parts[index])?;}
        Ok(())
    }
    pub fn validate(&self,held:&Holdings)->Result<(),String> {
        if self.items.len()!=held.items.len() {return Err("ledger item cardinality differs".into());}
        let expected=checked_total(self.money_sources)?.checked_sub(checked_total(self.money_sinks)?).ok_or("col losses exceed ingress")?;
        if expected!=held.col {return Err(format!("col: ledger holds {expected}, all purses hold {}",held.col));}
        if held.estates_col>held.col {return Err("estate purses exceed all purses".into());}
        let bought=checked_total(self.items.iter().chain(self.stocks.iter()).chain(self.parts.iter()).map(|flow|flow.col_spent))?;
        let goods=checked_total([MoneySink::Goods,MoneySink::Food,MoneySink::Drink,MoneySink::Gear,MoneySink::Remedies,MoneySink::BulkStock].iter().map(|sink|self.money_sinks[*sink as usize]))?;
        if bought!=goods {return Err("shop spending categories disagree with item and stock spending".into());}
        if checked_total(self.items.iter().map(|flow|flow.col_earned))?!=self.money_sources[MoneySource::ItemSales as usize]||checked_total(self.stocks.iter().map(|flow|flow.col_earned))?!=self.money_sources[MoneySource::StockSales as usize] {return Err("shop earnings disagree with sold kinds".into());}
        for (index,(flow,count)) in self.items.iter().zip(&held.items).enumerate() {flow.validate(*count,&format!("item kind {index}"))?;}
        for stock in Stock::ALL {self.stocks[stock.index()].validate(held.stocks[stock.index()],stock.name())?;}
        for part in Part::ALL {self.parts[part.index()].validate(held.parts[part.index()],part.name())?;}Ok(())
    }
    pub fn state_bytes(&self)->u64 {u64::try_from(std::mem::size_of::<Self>()).expect("size fits")+self.backing()}
    pub(crate) fn backing(&self)->u64 {self.items.backing()}
    pub(crate) fn item_source(&mut self,kind:ItemKindId,source:Source,count:u64) {add(&mut self.items[kind.index()].sources[source as usize],count);}
    pub(crate) fn item_loss(&mut self,kind:ItemKindId,loss:Loss,count:u64) {add(&mut self.items[kind.index()].losses[loss as usize],count);}
    pub(crate) fn stock_source(&mut self,stock:Stock,source:Source,count:u64) {add(&mut self.stocks[stock.index()].sources[source as usize],count);}
    pub(crate) fn stock_loss(&mut self,stock:Stock,loss:Loss,count:u64) {add(&mut self.stocks[stock.index()].losses[loss as usize],count);}
    pub(crate) fn part_source(&mut self,part:Part,source:Source,count:u64) {add(&mut self.parts[part.index()].sources[source as usize],count);}
    pub(crate) fn part_loss(&mut self,part:Part,loss:Loss,count:u64) {add(&mut self.parts[part.index()].losses[loss as usize],count);}
    pub(crate) fn money_source(&mut self,source:MoneySource,col:u64) {add(&mut self.money_sources[source as usize],col);}
    pub(crate) fn money_sink(&mut self,sink:MoneySink,col:u64) {add(&mut self.money_sinks[sink as usize],col);}
    pub(crate) fn service(&mut self,service:Service,col:u64) {add(&mut self.services[service as usize],col);}
    pub(crate) fn item_bought(&mut self,kind:ItemKindId,col:u64) {add(&mut self.items[kind.index()].col_spent,col);}
    pub(crate) fn item_sold(&mut self,kind:ItemKindId,col:u64) {add(&mut self.items[kind.index()].col_earned,col);}
    pub(crate) fn stock_bought(&mut self,stock:Stock,col:u64) {add(&mut self.stocks[stock.index()].col_spent,col);}
    pub(crate) fn stock_sold(&mut self,stock:Stock,col:u64) {add(&mut self.stocks[stock.index()].col_earned,col);}
}
pub(crate) fn bought_kind(kind:a2_content::ItemKind)->MoneySink {use a2_content::ItemKind;match kind {ItemKind::Food|ItemKind::Ingredient=>MoneySink::Food,ItemKind::Drink=>MoneySink::Drink,ItemKind::Weapon|ItemKind::Armor|ItemKind::Tool|ItemKind::Furnishing|ItemKind::Prosthetic=>MoneySink::Gear,ItemKind::Consumable=>MoneySink::Remedies,ItemKind::Material=>MoneySink::BulkStock,_=>MoneySink::Goods}}
impl crate::World {
    /// Goods actually removed from a home's store or expired sale. Unique ownership
    /// changes stay with the caller so existing history and reference rules are kept.
    pub(crate) fn discard_good(&mut self,good:&a2_protocol::Good,loss:Loss) {
        use a2_protocol::Good;
        match good {Good::Items {kind,qty}|Good::Graded {kind,qty,..}=>self.ledger.item_loss(*kind,loss,u64::from(*qty)),Good::Item {item}=>self.ledger.item_loss(self.items[item.index()].kind,loss,1),Good::Stock {stock,amount}=>self.ledger.stock_loss(*stock,loss,u64::from(*amount)),Good::Parts {part,qty}=>self.ledger.part_loss(*part,loss,u64::from(*qty)),Good::Fact {..}=>{},Good::Col {..}=>panic!("homes cannot store money")}
    }
    pub fn ledger_holdings(&self)->Holdings {
        use a2_protocol::Good;
        let mut held=Holdings {col:0,estates_col:0,items:vec![0;self.content.items.len()],stocks:[0;5],parts:[0;5]};
        for player in &self.players {
            add(&mut held.col,u64::from(player.wallet));if !player.is_alive() {add(&mut held.estates_col,u64::from(player.wallet));}
            for (kind,qty) in &player.inventory {add(&mut held.items[kind.index()],u64::from(*qty));}
            for entry in &player.larder.pantry {add(&mut held.items[entry.kind.index()],u64::from(entry.qty));}
            for index in 0..5 {add(&mut held.stocks[index],u64::from(player.making.stocks[index]));add(&mut held.parts[index],u64::from(player.making.parts[index]));}
        }
        for item in &self.items {if item.owner!=crate::ItemOwner::Destroyed {add(&mut held.items[item.kind.index()],1);}}
        for dwelling in &self.dwellings {for good in dwelling.store.iter().map(|lot|&lot.good).chain(dwelling.sale.iter().map(|lot|&lot.good)) {match good {Good::Items {kind,qty}|Good::Graded {kind,qty,..}=>add(&mut held.items[kind.index()],u64::from(*qty)),Good::Stock {stock,amount}=>add(&mut held.stocks[stock.index()],u64::from(*amount)),Good::Parts {part,qty}=>add(&mut held.parts[part.index()],u64::from(*qty)),Good::Item {..}=>{},Good::Col {amount}=>add(&mut held.col,u64::from(*amount)),Good::Fact {..}=>{}}}}
        for group in &self.groups {
            add(&mut held.col,u64::from(group.purse));
            for lot in &group.store {match lot.good {Good::Items {kind,qty}|Good::Graded {kind,qty,..}=>add(&mut held.items[kind.index()],u64::from(qty)),Good::Stock {stock,amount}=>add(&mut held.stocks[stock.index()],u64::from(amount)),Good::Parts {part,qty}=>add(&mut held.parts[part.index()],u64::from(qty)),Good::Item {..}=>{},Good::Col {..}|Good::Fact {..}=>panic!("band stores contain physical goods")}}
        }
        add(&mut held.col,self.crime_col());
        for batch in &self.batches {if batch.cask {add(&mut held.parts[Part::Cask.index()],1);}}
        held
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn company_ledgers_merge_only_changed_kinds_and_keep_sequence_bytes() {
        let kind=ItemKindId(10);
        let other=ItemKindId(210);
        let mut ledger=Ledger::new(256);
        ledger.item_source(kind,Source::Birth,7);
        let mut expected=ledger.clone();
        let mut first=ledger.copy();
        let mut second=ledger.copy();
        let before=ledger.clone();
        first.item_source(kind,Source::Dropped,3);
        first.item_source(other,Source::Found,1);
        second.item_source(kind,Source::Dropped,5);
        assert_ne!(first,before);
        assert_ne!(first,second);
        let mut unchanged=before.clone();
        unchanged.item_source(other,Source::Found,0);
        assert_eq!(unchanged,before);
        assert!(unchanged.delta(&before).unwrap().items().is_empty());
        drop(unchanged);
        let one=first.delta(&before).unwrap();
        let two=second.delta(&before).unwrap();
        assert_eq!(one.items().len(),2);
        assert_eq!(two.items().len(),1);
        ledger.accumulate(&one).unwrap();
        ledger.accumulate(&two).unwrap();
        expected.item_source(kind,Source::Dropped,8);
        expected.item_source(other,Source::Found,1);
        assert_eq!(ledger,expected);
        assert_eq!(ledger.items[kind.index()].entered(),15);
        let old_layout=(expected.money_sources,expected.money_sinks,expected.services,expected.items.iter().copied().collect::<Vec<_>>(),expected.stocks,expected.parts);
        assert_eq!(postcard::to_allocvec(&ledger).unwrap(),postcard::to_allocvec(&old_layout).unwrap());
        drop(first);drop(second);drop(before);
        ledger.settle();
        assert_eq!(ledger,expected);
    }

    #[test]
    fn initial_world_accounts_for_every_purse_weapon_and_arrival_kit() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=32;content.population.cast=false;content.resolve_runtime().unwrap();
        let world=crate::World::new(&content,&a2_cardinal::battle::compile_battle(&directory).unwrap(),1);
        world.ledger.validate(&world.ledger_holdings()).unwrap();
        assert_eq!(world.ledger.money_sources[MoneySource::Birth as usize],world.money_initial);
        println!("ledger_inline_bytes={} flow_inline_bytes={} item_kinds={} ledger_state_bytes={} ledger_snapshot_bytes={}",std::mem::size_of::<Ledger>(),std::mem::size_of::<Flow>(),world.ledger.items.len(),world.ledger.state_bytes(),postcard::to_allocvec(&world.ledger).unwrap().len());
    }
    #[test]
    fn a_real_worlds_money_and_physical_holdings_balance_after_two_weeks() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=32;content.population.cast=false;content.resolve_runtime().unwrap();
        let mut world=crate::World::new(&content,&a2_cardinal::battle::compile_battle(&directory).unwrap(),1);
        let initial=world.ledger.clone();world.run_until(a2_base::SimTime(14*1440));world.validate_invariants().unwrap();
        world.ledger.validate(&world.ledger_holdings()).unwrap();assert!(world.ledger.delta(&initial).unwrap().money_sources.iter().sum::<u64>()>0);
    }
    #[test]
    fn corrupted_counters_and_decreasing_weekly_flows_are_rejected() {
        let mut ledger=Ledger::new(1);let held=Holdings {col:0,estates_col:0,items:vec![0],stocks:[0;5],parts:[0;5]};
        ledger.money_sources[MoneySource::Birth as usize]=u64::MAX;ledger.money_sources[MoneySource::Monster as usize]=1;
        assert_eq!(ledger.validate(&held),Err("flow total overflow".into()));
        let earlier=ledger;assert!(Ledger::new(1).delta(&earlier).is_err());assert!(Ledger::new(2).delta(&Ledger::new(1)).is_err());
    }
}

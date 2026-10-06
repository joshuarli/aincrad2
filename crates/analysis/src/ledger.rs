//! Physical flows and current holdings projected from the saved cumulative ledger.
use a2_content::Content;
use a2_sim::{World,ledger::{Flow,MoneySource,MoneySink,Service}};

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Row {pub label:String,pub flow:Flow,pub held:u64}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Report {pub col:u64,pub estates_col:u64,pub money_sources:Vec<(MoneySource,u64)>,pub money_sinks:Vec<(MoneySink,u64)>,pub services:Vec<(Service,u64)>,pub items:Vec<Row>,pub stocks:Vec<Row>,pub parts:Vec<Row>}

pub fn report(world:&World,content:&Content)->Result<Report,String> {
    if world.content_fp!=content.fingerprint() {return Err("ledger projection content fingerprint differs".into());}
    let held=world.ledger_holdings();world.ledger.validate(&held)?;
    if content.items.len()!=world.ledger.items.len() {return Err("ledger projection content cardinality differs".into());}
    let row=|label:String,flow:Flow,held:u64|(!flow.is_empty()||held>0).then_some(Row {label,flow,held});
    Ok(Report {col:held.col,estates_col:held.estates_col,
        money_sources:MoneySource::ALL.iter().copied().zip(world.ledger.money_sources).filter(|(_,amount)|*amount>0).collect(),money_sinks:MoneySink::ALL.iter().copied().zip(world.ledger.money_sinks).filter(|(_,amount)|*amount>0).collect(),services:Service::ALL.iter().copied().zip(world.ledger.services).filter(|(_,amount)|*amount>0).collect(),
        items:content.items.iter().zip(&world.ledger.items).zip(&held.items).filter_map(|((kind,flow),held)|row(kind.name.clone(),*flow,*held)).collect(),
        stocks:a2_base::Stock::ALL.iter().filter_map(|stock|row(stock.name().into(),world.ledger.stocks[stock.index()],held.stocks[stock.index()])).collect(),parts:a2_base::Part::ALL.iter().filter_map(|part|row(part.name().into(),world.ledger.parts[part.index()],held.parts[part.index()])).collect()})
}

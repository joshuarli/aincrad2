//! Framed weekly run evidence: static prices once, changing state at elapsed-week boundaries.
use std::{fs::{File,OpenOptions},io::{Read,Write,Seek,SeekFrom},path::Path};
use a2_analysis::weekly::{self,Floor,Town};
use a2_base::{SimTime,Stock,Part,ids::{ItemKindId,LocationId,SkillId}};
use a2_sim::{World,ledger::{Ledger,Flow,Holdings,MoneySource,MoneySink,Service}};
use serde::{Deserialize,Serialize};
use crate::Result;

const FORMAT:u32=1;
const WEEK:u32=7*a2_base::time::MINUTES_PER_DAY;

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Header {pub format:u32,pub content_fingerprint:[u8;32],pub battle_fingerprint:[u8;32],pub seed:u64,pub players:u32,pub started:SimTime,pub authored_towns:Vec<Town>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Trade {pub skill:SkillId,pub practitioners:u32,pub output_total:u64,pub output_since_previous:u64}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Market {pub location:LocationId,pub stock_prices:Option<[u32;5]>}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Role {Initial,Boundary,Final}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Flows {pub money_sources:[u64;MoneySource::ALL.len()],pub money_sinks:[u64;MoneySink::ALL.len()],pub services:[u64;Service::ALL.len()],pub items:Vec<(ItemKindId,Flow)>,pub stocks:Vec<(Stock,Flow)>,pub parts:Vec<(Part,Flow)>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Held {pub col:u64,pub estates_col:u64,pub items:Vec<(ItemKindId,u64)>,pub stocks:[u64;5],pub parts:[u64;5]}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Sample {pub role:Role,pub time:SimTime,pub floors:Vec<Floor>,pub trades:Vec<Trade>,pub markets:Vec<Market>,pub flows:Flows,pub held:Held}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Series {pub header:Header,pub samples:Vec<Sample>}
#[derive(Serialize,Deserialize)]
enum Frame {Header(Header),Sample(Sample),Finished {time:SimTime,hash:[u8;32],samples:u32}}

fn ordered<T:Ord,U>(entries:&[(T,U)])->bool {entries.windows(2).all(|pair|pair[0].0<pair[1].0)}
impl Flows {
    fn from_delta(delta:&a2_sim::ledger::LedgerDelta)->Self {
        Self {money_sources:delta.money_sources,money_sinks:delta.money_sinks,services:delta.services,items:delta.items().to_vec(),
            stocks:Stock::ALL.iter().copied().filter(|stock|!delta.stocks[stock.index()].is_empty()).map(|stock|(stock,delta.stocks[stock.index()])).collect(),
            parts:Part::ALL.iter().copied().filter(|part|!delta.parts[part.index()].is_empty()).map(|part|(part,delta.parts[part.index()])).collect()}
    }
    fn from_ledger(ledger:&Ledger)->Self {
        Self {money_sources:ledger.money_sources,money_sinks:ledger.money_sinks,services:ledger.services,
            items:ledger.items.iter().enumerate().filter(|(_,flow)|!flow.is_empty()).map(|(at,flow)|(ItemKindId(u16::try_from(at).expect("item ID fits")),*flow)).collect(),
            stocks:Stock::ALL.iter().copied().filter(|stock|!ledger.stocks[stock.index()].is_empty()).map(|stock|(stock,ledger.stocks[stock.index()])).collect(),
            parts:Part::ALL.iter().copied().filter(|part|!ledger.parts[part.index()].is_empty()).map(|part|(part,ledger.parts[part.index()])).collect()}
    }
    fn ledger(&self,item_count:usize)->Result<Ledger> {
        if !ordered(&self.items)||!ordered(&self.stocks)||!ordered(&self.parts) {return Err("weekly flow IDs are not strictly ordered".into());}
        let mut ledger=Ledger::new(item_count);ledger.money_sources=self.money_sources;ledger.money_sinks=self.money_sinks;ledger.services=self.services;
        for (id,flow) in &self.items {if flow.is_empty() {return Err("weekly sparse flow is empty".into());}*ledger.items.get_mut(id.index()).ok_or("weekly flow references unknown item kind")?=*flow;}
        for (stock,flow) in &self.stocks {if flow.is_empty() {return Err("weekly sparse flow is empty".into());}ledger.stocks[stock.index()]=*flow;}
        for (part,flow) in &self.parts {if flow.is_empty() {return Err("weekly sparse flow is empty".into());}ledger.parts[part.index()]=*flow;}Ok(ledger)
    }
}
impl Held {
    fn from_holdings(held:Holdings)->Self {Self {col:held.col,estates_col:held.estates_col,items:held.items.into_iter().enumerate().filter(|(_,count)|*count!=0).map(|(at,count)|(ItemKindId(u16::try_from(at).expect("item ID fits")),count)).collect(),stocks:held.stocks,parts:held.parts}}
    fn holdings(&self,item_count:usize)->Result<Holdings> {
        if !ordered(&self.items) {return Err("weekly held item IDs are not strictly ordered".into());}
        let mut held=Holdings {col:self.col,estates_col:self.estates_col,items:vec![0;item_count],stocks:self.stocks,parts:self.parts};
        for (id,count) in &self.items {if *count==0 {return Err("weekly sparse holding is empty".into());}*held.items.get_mut(id.index()).ok_or("weekly holding references unknown item kind")?=*count;}Ok(held)
    }
}
fn add_counts(target:&mut [u64],delta:&[u64])->Result<()> {for (target,delta) in target.iter_mut().zip(delta) {*target=target.checked_add(*delta).ok_or("weekly cumulative flow overflow")?;}Ok(())}
fn accumulate(target:&mut Ledger,delta:&Ledger)->Result<()> {
    add_counts(&mut target.money_sources,&delta.money_sources)?;add_counts(&mut target.money_sinks,&delta.money_sinks)?;add_counts(&mut target.services,&delta.services)?;
    for (target,delta) in target.items.iter_mut().zip(&delta.items).chain(target.stocks.iter_mut().zip(&delta.stocks)).chain(target.parts.iter_mut().zip(&delta.parts)) {
        add_counts(&mut target.sources,&delta.sources)?;add_counts(&mut target.losses,&delta.losses)?;
        target.col_spent=target.col_spent.checked_add(delta.col_spent).ok_or("weekly spending overflow")?;target.col_earned=target.col_earned.checked_add(delta.col_earned).ok_or("weekly earnings overflow")?;
    }Ok(())
}

fn header(world:&World)->Header {
    let mut towns=weekly::project(world).towns;for town in &mut towns {town.stock_prices=None;}
    Header {format:FORMAT,content_fingerprint:world.content_fp,battle_fingerprint:world.battle_fp,seed:world.seed,players:u32::try_from(world.players.len()).expect("population fits"),started:SimTime::ZERO,authored_towns:towns}
}
fn sample(world:&World,previous:Option<&Sample>,previous_ledger:Option<&Ledger>,role:Role)->Result<Sample> {
    let row=weekly::project(world);
    let mut trades=Vec::with_capacity(row.trades.len());
    for (at,trade) in row.trades.into_iter().enumerate() {
        let prior=match previous {None=>trade.output_total,Some(previous)=>{
            let prior=previous.trades.get(at).ok_or("weekly trade set changed")?;
            if prior.skill!=trade.skill {return Err("weekly trade IDs changed".into());}prior.output_total
        }};
        trades.push(Trade {skill:trade.skill,practitioners:trade.practitioners,output_total:trade.output_total,output_since_previous:trade.output_total.checked_sub(prior).ok_or("weekly lifetime output decreased")?});
    }
    let held=world.ledger_holdings();world.ledger.validate(&held)?;
    let flows=match previous_ledger {Some(previous)=>Flows::from_delta(&world.ledger.delta(previous)?),None=>Flows::from_ledger(&world.ledger)};
    Ok(Sample {role,time:row.time,floors:row.floors,trades,markets:row.towns.into_iter().map(|town|Market {location:town.location,stock_prices:town.stock_prices}).collect(),flows,held:Held::from_holdings(held)})
}

/// Only the last permanent sample and its cumulative ledger stay in memory. Checkpoints
/// replace the final tail, so external inputs never turn into extra historical samples.
pub struct Writer {file:File,header:Header,previous:Sample,previous_ledger:Ledger,prefix_end:u64,next_due:u32,samples:u32,last_seen:SimTime}
impl Writer {
    pub fn begin(root:&Path,world:&World)->Result<Self> {
        if world.time!=SimTime::ZERO {return Err("weekly writer must begin at the initial world".into());}
        let file=OpenOptions::new().read(true).write(true).create_new(true).open(root.join("weekly.bin"))?;
        let header=header(world);let initial=sample(world,None,None,Role::Initial)?;
        let mut writer=Self {file,header,previous:initial,previous_ledger:world.ledger.clone(),prefix_end:0,next_due:WEEK,samples:1,last_seen:world.time};
        writer.append(&Frame::Header(writer.header.clone()))?;writer.append(&Frame::Sample(writer.previous.clone()))?;
        writer.prefix_end=writer.file.stream_position()?;
        Ok(writer)
    }
    /// The supplied world must be the saved checkpoint, before applying further inputs.
    /// Verification happens before opening the existing file for writes.
    pub fn resume(root:&Path,saved:&World)->Result<Self> {
        let series=read(root,saved,&saved.hash())?;let mut ledger=Ledger::new(saved.content.items.len());let mut prefix_end=u64::try_from(postcard::to_allocvec(&Frame::Header(series.header.clone()))?.len())?+36;
        let mut previous=None;let mut samples=0u32;let mut next_due=WEEK;
        for sample in series.samples.into_iter().filter(|sample|sample.role!=Role::Final) {
            accumulate(&mut ledger,&sample.flows.ledger(saved.content.items.len())?)?;
            prefix_end+=u64::try_from(postcard::to_allocvec(&Frame::Sample(sample.clone()))?.len())?+36;
            if sample.role==Role::Boundary {next_due=next_due.checked_add(WEEK).ok_or("weekly boundary overflow")?;}
            samples=samples.checked_add(1).ok_or("weekly sample count overflow")?;previous=Some(sample);
        }
        let file=OpenOptions::new().read(true).write(true).open(root.join("weekly.bin"))?;
        Ok(Self {file,header:series.header,previous:previous.ok_or("weekly series has no permanent sample")?,previous_ledger:ledger,prefix_end,next_due,samples,last_seen:saved.time})
    }
    fn append(&mut self,frame:&Frame)->Result<()> {
        let bytes=postcard::to_allocvec(frame)?;let length=u32::try_from(bytes.len())?;
        self.file.write_all(&length.to_le_bytes())?;self.file.write_all(&bytes)?;self.file.write_all(blake3::hash(&bytes).as_bytes())?;Ok(())
    }
    fn check(&self,world:&World)->Result<()> {
        if world.content_fp!=self.header.content_fingerprint||world.battle_fp!=self.header.battle_fingerprint||world.seed!=self.header.seed||world.players.len()!=self.header.players as usize {return Err("weekly writer world identity changed".into());}
        if world.time<self.last_seen {return Err("weekly sample time moved backwards".into());}Ok(())
    }
    fn truncate_tail(&mut self)->Result<()> {self.file.set_len(self.prefix_end)?;self.file.seek(SeekFrom::Start(self.prefix_end))?;Ok(())}
    fn save_boundary(&mut self,world:&World)->Result<()> {
        let next=sample(world,Some(&self.previous),Some(&self.previous_ledger),Role::Boundary)?;
        self.truncate_tail()?;self.append(&Frame::Sample(next.clone()))?;self.previous=next;self.previous_ledger=world.ledger.clone();self.prefix_end=self.file.stream_position()?;
        self.samples=self.samples.checked_add(1).ok_or("weekly sample count overflow")?;Ok(())
    }
    /// Call at the existing daily saved-state boundary. A missed whole week is an error:
    /// its population cannot be reconstructed from a later world without replay.
    pub fn sample_if_due(&mut self,world:&World)->Result<bool> {
        self.check(world)?;
        if world.time.0<self.next_due {self.last_seen=world.time;return Ok(false);}
        if world.time.0-self.next_due>=WEEK {return Err("weekly sampling skipped a complete week".into());}
        self.save_boundary(world)?;self.next_due=self.next_due.checked_add(WEEK).ok_or("weekly boundary overflow")?;self.last_seen=world.time;Ok(true)
    }
    /// Writes a complete, readable series while leaving this writer available. Any prior
    /// final sample and completion frame are replaced, including at the same minute.
    /// `hash` is `world.hash()`, which the caller computes once and shares with its other uses.
    pub fn checkpoint(&mut self,world:&World,hash:&[u8;32])->Result<()> {
        self.sample_if_due(world)?;
        let tail=sample(world,Some(&self.previous),Some(&self.previous_ledger),Role::Final)?;
        let unchanged=tail.time==self.previous.time&&tail.floors==self.previous.floors&&tail.markets==self.previous.markets&&tail.held==self.previous.held&&world.ledger==self.previous_ledger&&tail.trades.iter().zip(&self.previous.trades).all(|(a,b)|a.skill==b.skill&&a.practitioners==b.practitioners&&a.output_total==b.output_total);
        self.truncate_tail()?;let mut count=self.samples;
        if !unchanged {self.append(&Frame::Sample(tail))?;count=count.checked_add(1).ok_or("weekly sample count overflow")?;}
        self.append(&Frame::Finished {time:world.time,hash:*hash,samples:count})?;self.file.flush()?;self.last_seen=world.time;Ok(())
    }
    pub fn finish(mut self,world:&World,hash:&[u8;32])->Result<()> {self.checkpoint(world,hash)}
}

fn frame(reader:&mut File)->Result<Option<Frame>> {
    let mut length=[0;4];if reader.read(&mut length[..1])?==0 {return Ok(None);}
    reader.read_exact(&mut length[1..])?;let length=u32::from_le_bytes(length);
    // Check against bytes remaining before allocating a corrupt frame's claimed length.
    let position=std::io::Seek::stream_position(reader)?;
    if u64::from(length)+32>reader.metadata()?.len()-position {return Err("truncated weekly frame".into());}
    let mut bytes=vec![0;usize::try_from(length)?];reader.read_exact(&mut bytes)?;
    let mut checksum=[0;32];reader.read_exact(&mut checksum)?;
    if blake3::hash(&bytes).as_bytes()!=&checksum {return Err("weekly frame checksum mismatch".into());}
    let decoded:Frame=postcard::from_bytes(&bytes)?;
    // Resume locates the permanent prefix by encoded frame sizes. Reject alternate
    // encodings or hidden trailing bytes so the verified prefix has exactly that size.
    if postcard::to_allocvec(&decoded)?!=bytes {return Err("weekly frame is not canonical".into());}
    Ok(Some(decoded))
}

/// Reads completed evidence beside its final snapshot and refuses missing completion,
/// damaged frames, changed identities, skipped weeks or disagreement with the final state.
/// `final_hash` is `world.hash()`: hashing a long run's final world is costly, so the caller
/// computes it once and shares it with its other checks of that world.
pub fn read(root:&Path,world:&World,final_hash:&[u8;32])->Result<Series> {
    let mut file=File::open(root.join("weekly.bin"))?;
    let Some(Frame::Header(found))=frame(&mut file)? else {return Err("weekly series has no header".into());};
    if found!=header(world) {return Err("weekly series header disagrees with the run".into());}
    let mut samples:Vec<Sample>=Vec::new();let mut next_due=WEEK;let mut cumulative=Ledger::new(world.content.items.len());let mut before_last=cumulative.clone();
    loop {match frame(&mut file)? {
        Some(Frame::Sample(next))=>{
            if let Some(previous)=samples.last() {
                if previous.role==Role::Final||next.role==Role::Initial||next.time<previous.time||next.time==previous.time&&next.role!=Role::Final {return Err("weekly sample roles and times are not ordered".into());}
                match next.role {
                    Role::Boundary=>{if next.time.0<next_due {return Err("weekly boundary arrived early".into());}if next.time.0-next_due>=WEEK {return Err("weekly series skipped a complete week".into());}next_due=next_due.checked_add(WEEK).ok_or("weekly boundary overflow")?;},
                    Role::Final=>{if next.time!=world.time||next.time.0>=next_due {return Err("weekly series has an unexpected final sample".into());}},
                    Role::Initial=>unreachable!("initial role refused above"),
                }
                if next.trades.len()!=previous.trades.len()||next.floors.iter().map(|floor|floor.floor).collect::<Vec<_>>()!=previous.floors.iter().map(|floor|floor.floor).collect::<Vec<_>>()||next.markets.iter().map(|market|market.location).collect::<Vec<_>>()!=previous.markets.iter().map(|market|market.location).collect::<Vec<_>>() {return Err("weekly sample dimensions changed".into());}
                for (trade,prior) in next.trades.iter().zip(&previous.trades) {if trade.skill!=prior.skill||trade.output_total.checked_sub(prior.output_total)!=Some(trade.output_since_previous) {return Err("weekly output differences do not balance".into());}}
            }else if next.role!=Role::Initial||next.time!=SimTime::ZERO||next.trades.iter().any(|trade|trade.output_since_previous!=0) {return Err("weekly series has no initial sample".into());}
            before_last=cumulative.clone();accumulate(&mut cumulative,&next.flows.ledger(world.content.items.len())?)?;cumulative.validate(&next.held.holdings(world.content.items.len())?)?;
            samples.push(next);
        },
        Some(Frame::Finished {time,hash,samples:count})=>{
            if time!=world.time||&hash!=final_hash||usize::try_from(count)?!=samples.len() {return Err("weekly completion disagrees with the final snapshot".into());}
            let last=samples.last().ok_or("weekly series has no samples")?;
            if cumulative!=world.ledger {return Err("weekly cumulative flows disagree with the final snapshot".into());}
            let expected=sample(world,samples.get(samples.len().saturating_sub(2)).filter(|_|samples.len()>1),Some(&before_last).filter(|_|samples.len()>1),last.role.clone())?;
            if last!=&expected {return Err("weekly final sample disagrees with the final snapshot".into());}
            if frame(&mut file)?.is_some() {return Err("weekly series has data after completion".into());}
            return Ok(Series {header:found,samples});
        },
        Some(Frame::Header(_))=>return Err("weekly series has a repeated header".into()),
        None=>return Err("weekly series is missing its completion frame".into()),
    }}
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use a2_base::ids::EventId;
    use a2_sim::state::Life;
    fn world()->World {
        let content=crate::test_support::content();let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let battle=a2_cardinal::battle::compile_battle_unlocked(&root).unwrap().0;
        World::new(content,&battle,1)
    }
    fn root(name:&str)->std::path::PathBuf {
        let root=std::env::temp_dir().join(format!("a2-weekly-{name}-{}",std::process::id()));fs::create_dir(&root).unwrap();root
    }
    #[test]
    fn partial_and_exact_week_runs_roundtrip_without_duplicate_final_samples() {
        for finish in [0,1440,WEEK,WEEK+1440,2*WEEK] {
            let root=root(&format!("boundary-{finish}"));let mut world=world();let mut writer=Writer::begin(&root,&world).unwrap();
            assert!(!writer.sample_if_due(&world).unwrap());
            for day in 1..=finish/1440 {world.time=SimTime(day*1440);writer.sample_if_due(&world).unwrap();}
            writer.finish(&world,&world.hash()).unwrap();let series=read(&root,&world,&world.hash()).unwrap();
            let expected=match finish {0=>vec![0],1440=>vec![0,1440],WEEK=>vec![0,WEEK],value if value==WEEK+1440=>vec![0,WEEK,WEEK+1440],_=>vec![0,WEEK,2*WEEK]};
            assert_eq!(series.samples.iter().map(|sample|sample.time.0).collect::<Vec<_>>(),expected);
            assert!(series.header.authored_towns.iter().all(|town|town.stock_prices.is_none()));
            let sample_bytes=postcard::to_allocvec(series.samples.last().unwrap()).unwrap().len();
            println!("weekly metadata {} bytes; current sample {sample_bytes} bytes; complete file {} bytes",postcard::to_allocvec(&series.header).unwrap().len(),fs::metadata(root.join("weekly.bin")).unwrap().len());
            assert!(sample_bytes<4096,"state and sparse ledger samples must remain a few kilobytes for the shipped pack");
            fs::remove_dir_all(root).unwrap();
        }
    }
    #[test]
    fn weekly_output_differences_keep_work_by_dead_and_migrating_producers() {
        let root=root("production");let mut world=world();let mut writer=Writer::begin(&root,&world).unwrap();
        world.players[0].making.works.made[0][0]=3;world.players[1].making.works.made[0][4]=7;
        world.players[1].life=Life::Dead {at:SimTime(100),event:EventId(0)};world.time=SimTime(WEEK);writer.sample_if_due(&world).unwrap();
        world.players[0].body.location=world.content.floors[1].locations[0];world.players[0].making.works.made[0][0]+=2;world.time=SimTime(WEEK+200);writer.finish(&world,&world.hash()).unwrap();
        let series=read(&root,&world,&world.hash()).unwrap();let smith=world.content.runtime.skill(a2_content::runtime::SkillName::Smithing).unwrap();
        let trades:Vec<_>=series.samples.iter().map(|sample|sample.trades.iter().find(|trade|trade.skill==smith).unwrap()).collect();
        assert_eq!(trades.iter().map(|trade|trade.output_since_previous).collect::<Vec<_>>(),[0,10,2]);assert_eq!(trades[2].output_total,12);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn interrupted_corrupt_wrong_identity_and_skipped_week_series_fail_loudly() {
        let root=root("invalid");let mut world=world();let writer=Writer::begin(&root,&world).unwrap();drop(writer);
        assert!(read(&root,&world,&world.hash()).unwrap_err().to_string().contains("completion"));
        fs::remove_file(root.join("weekly.bin")).unwrap();let mut writer=Writer::begin(&root,&world).unwrap();world.time=SimTime(2*WEEK);
        assert!(writer.sample_if_due(&world).unwrap_err().to_string().contains("skipped"));world.time=SimTime(100);writer.finish(&world,&world.hash()).unwrap();
        world.seed+=1;assert!(read(&root,&world,&world.hash()).unwrap_err().to_string().contains("header"));world.seed-=1;
        world.content_fp[0]^=1;assert!(read(&root,&world,&world.hash()).unwrap_err().to_string().contains("header"));world.content_fp[0]^=1;
        let player=world.players.pop().unwrap();assert!(read(&root,&world,&world.hash()).unwrap_err().to_string().contains("header"));world.players.push(player);
        let path=root.join("weekly.bin");let original=fs::read(&path).unwrap();let mut corrupt=original.clone();corrupt[5]^=1;fs::write(&path,corrupt).unwrap();
        assert!(read(&root,&world,&world.hash()).unwrap_err().to_string().contains("checksum"));
        fs::write(&path,&original[..original.len()-1]).unwrap();assert!(read(&root,&world,&world.hash()).is_err());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn valid_checksums_cannot_hide_out_of_order_samples_or_an_unbalanced_output_delta() {
        let root=root("semantic-corruption");let world=world();
        let initial=sample(&world,None,None,Role::Initial).unwrap();let mut later=initial.clone();later.role=Role::Boundary;later.time=SimTime(WEEK);later.trades[0].output_since_previous=1;
        let write=|frames:Vec<Frame>|{
            let mut file=File::create(root.join("weekly.bin")).unwrap();
            for frame in frames {let bytes=postcard::to_allocvec(&frame).unwrap();file.write_all(&u32::try_from(bytes.len()).unwrap().to_le_bytes()).unwrap();file.write_all(&bytes).unwrap();file.write_all(blake3::hash(&bytes).as_bytes()).unwrap();}
        };
        write(vec![Frame::Header(header(&world)),Frame::Sample(initial.clone()),Frame::Sample(initial.clone())]);
        assert!(read(&root,&world,&world.hash()).unwrap_err().to_string().contains("ordered"));
        write(vec![Frame::Header(header(&world)),Frame::Sample(initial),Frame::Sample(later)]);
        assert!(read(&root,&world,&world.hash()).unwrap_err().to_string().contains("balance"));fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn repeated_same_minute_checkpoints_replace_one_tail_and_resume_from_the_permanent_baseline() {
        let root=root("checkpoints");let mut world=world();let mut writer=Writer::begin(&root,&world).unwrap();writer.checkpoint(&world,&world.hash()).unwrap();
        assert_eq!(read(&root,&world,&world.hash()).unwrap().samples.len(),1);
        for _ in 0..20 {
            world.players[0].wallet+=1;world.money_sources+=1;world.ledger.money_sources[MoneySource::Monster as usize]+=1;
            writer.checkpoint(&world,&world.hash()).unwrap();let series=read(&root,&world,&world.hash()).unwrap();assert_eq!(series.samples.len(),2);assert_eq!(series.samples[0].role,Role::Initial);assert_eq!(series.samples[1].role,Role::Final);assert_eq!(series.samples[0].time,series.samples[1].time);
        }
        let first_size=fs::metadata(root.join("weekly.bin")).unwrap().len();drop(writer);
        let mut writer=Writer::resume(&root,&world).unwrap();world.players[0].wallet+=1;world.money_sources+=1;world.ledger.money_sources[MoneySource::Monster as usize]+=1;
        writer.checkpoint(&world,&world.hash()).unwrap();let series=read(&root,&world,&world.hash()).unwrap();assert_eq!(series.samples.len(),2);assert_eq!(series.samples[1].flows.money_sources[MoneySource::Monster as usize],21);
        assert!(fs::metadata(root.join("weekly.bin")).unwrap().len()<=first_size+8,"checkpoint count must not grow disk history");
        world.time=SimTime(WEEK);writer.checkpoint(&world,&world.hash()).unwrap();let series=read(&root,&world,&world.hash()).unwrap();assert_eq!(series.samples.len(),2);assert_eq!(series.samples[1].role,Role::Boundary);
        world.players[0].wallet+=2;world.money_sources+=2;world.ledger.money_sources[MoneySource::Monster as usize]+=2;writer.checkpoint(&world,&world.hash()).unwrap();
        let series=read(&root,&world,&world.hash()).unwrap();assert_eq!(series.samples.len(),3);assert_eq!(series.samples[2].time,series.samples[1].time);assert_eq!(series.samples[2].flows.money_sources[MoneySource::Monster as usize],2);
        world.time=SimTime(WEEK+100);writer.checkpoint(&world,&world.hash()).unwrap();let series=read(&root,&world,&world.hash()).unwrap();assert_eq!(series.samples.len(),3);assert_eq!(series.samples[2].time,world.time);
        drop(writer);let mut writer=Writer::resume(&root,&world).unwrap();world.players[0].wallet+=3;world.money_sources+=3;world.ledger.money_sources[MoneySource::Monster as usize]+=3;world.time=SimTime(WEEK+200);writer.checkpoint(&world,&world.hash()).unwrap();
        let series=read(&root,&world,&world.hash()).unwrap();assert_eq!(series.samples.len(),3);assert_eq!(series.samples[2].flows.money_sources[MoneySource::Monster as usize],5);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn sparse_flows_balance_each_samples_holdings_and_corrupt_balances_are_refused() {
        let root=root("ledger-balances");let mut world=world();let writer=Writer::begin(&root,&world).unwrap();
        world.players[0].wallet+=15;world.money_sources+=15;world.ledger.money_sources[MoneySource::Quest as usize]+=15;world.time=SimTime(100);writer.finish(&world,&world.hash()).unwrap();
        let series=read(&root,&world,&world.hash()).unwrap();assert_eq!(series.samples[1].flows.money_sources[MoneySource::Quest as usize],15);
        let mut final_sample=series.samples[1].clone();final_sample.held.col+=1;
        let mut file=File::create(root.join("weekly.bin")).unwrap();
        for frame in [Frame::Header(series.header),Frame::Sample(series.samples[0].clone()),Frame::Sample(final_sample),Frame::Finished {time:world.time,hash:world.hash(),samples:2}] {
            let bytes=postcard::to_allocvec(&frame).unwrap();file.write_all(&u32::try_from(bytes.len()).unwrap().to_le_bytes()).unwrap();file.write_all(&bytes).unwrap();file.write_all(blake3::hash(&bytes).as_bytes()).unwrap();
        }
        assert!(read(&root,&world,&world.hash()).unwrap_err().to_string().contains("purses"));fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn sparse_physical_flows_keep_typed_resource_ids_and_balance_across_weeks() {
        use a2_sim::ledger::{Source,Loss};
        let root=root("physical-flows");let mut world=world();let mut writer=Writer::begin(&root,&world).unwrap();let kind=world.content.population.kit[0].0;
        *world.players[0].inventory.entry(kind).or_default()+=2;world.ledger.items[kind.index()].sources[Source::Found as usize]+=2;
        world.players[0].making.stocks[Stock::Wood.index()]+=3;world.ledger.stocks[Stock::Wood.index()].sources[Source::Converted as usize]+=3;
        world.players[0].making.parts[Part::Cask.index()]+=1;world.ledger.parts[Part::Cask.index()].sources[Source::Made as usize]+=1;
        world.time=SimTime(WEEK);writer.sample_if_due(&world).unwrap();
        *world.players[0].inventory.get_mut(&kind).unwrap()-=1;world.ledger.items[kind.index()].losses[Loss::Used as usize]+=1;
        world.players[0].making.stocks[Stock::Wood.index()]-=1;world.ledger.stocks[Stock::Wood.index()].losses[Loss::Recipe as usize]+=1;
        world.time=SimTime(WEEK+100);writer.finish(&world,&world.hash()).unwrap();let series=read(&root,&world,&world.hash()).unwrap();
        assert_eq!(series.samples[1].flows.items.iter().find(|(id,_)|*id==kind).unwrap().1.sources[Source::Found as usize],2);
        assert_eq!(series.samples[1].flows.stocks.iter().find(|(stock,_)|*stock==Stock::Wood).unwrap().1.sources[Source::Converted as usize],3);
        assert_eq!(series.samples[1].flows.parts.iter().find(|(part,_)|*part==Part::Cask).unwrap().1.sources[Source::Made as usize],1);
        assert_eq!(series.samples[2].flows.items.iter().find(|(id,_)|*id==kind).unwrap().1.losses[Loss::Used as usize],1);
        assert_eq!(series.samples[2].flows.stocks.iter().find(|(stock,_)|*stock==Stock::Wood).unwrap().1.losses[Loss::Recipe as usize],1);
        assert!(series.samples[2].flows.parts.is_empty());fs::remove_dir_all(root).unwrap();
    }
}

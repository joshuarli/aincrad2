//! What `prose` prints: tables of measures by tab and by surface, the examples behind them, and a
//! summary of every measure with its target and whether the page meets it. The same data is the
//! `--json` form, so a lane can diff its output before and after.
use std::collections::BTreeMap;
use std::fmt::Write;

/// Whether a measure meets its target. A watch measure is printed and never blocks; a failing
/// measure carries the tag of the change expected to make it pass.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Status {Pass,Fail,Watch,Skipped}
impl Status {
    pub fn name(self)->&'static str {match self {Status::Pass=>"PASS",Status::Fail=>"FAIL",Status::Watch=>"WATCH",Status::Skipped=>"-"}}
}

/// One value of a measure for one tab (or `all` where it is not by tab): the words that show it
/// and the number a diff compares.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Cell {pub shown:String,pub number:i64}

impl Cell {
    pub fn count(count:usize)->Self {Self {shown:count.to_string(),number:i64::try_from(count).expect("a count fits")}}
    /// A share in thousandths, shown as a percentage with one decimal.
    pub fn share(part:usize,whole:usize)->Self {
        let permille=if whole==0 {0} else {i64::try_from(part*1000/whole).expect("a share fits")};
        Self {shown:format!("{}.{}% ({part}/{whole})",permille/10,permille%10),number:permille}
    }
    pub fn of(part:usize,whole:usize)->Self {Self {shown:format!("{part} of {whole}"),number:i64::try_from(part).expect("a count fits")}}
    pub fn text(shown:impl Into<String>,number:i64)->Self {Self {shown:shown.into(),number}}
}

/// One measure: a value for each tab it is taken on, the target, and the verdict.
#[derive(Clone,Debug)]
pub struct Row {
    pub id:&'static str,
    pub measure:String,
    pub values:Vec<(String,Cell)>,
    pub target:String,
    pub status:Status,
    /// The tag of the change expected to make a failing measure pass.
    pub fix:Option<&'static str>,
}

impl Row {
    pub fn new(id:&'static str,measure:impl Into<String>,target:impl Into<String>)->Self {
        Self {id,measure:measure.into(),values:Vec::new(),target:target.into(),status:Status::Watch,fix:None}
    }
    pub fn value(mut self,tab:impl Into<String>,cell:Cell)->Self {self.values.push((tab.into(),cell));self}
    pub fn gate(mut self,met:bool,fix:&'static str)->Self {
        self.status=if met {Status::Pass} else {Status::Fail};
        self.fix=(!met).then_some(fix);
        self
    }
    pub fn watch(mut self)->Self {self.status=Status::Watch;self}
    pub fn skipped(mut self)->Self {self.status=Status::Skipped;self}
    /// The worst value over the tabs, which is what a gate on the whole page judges.
    pub fn worst(&self)->i64 {self.values.iter().map(|(_,cell)|cell.number).max().unwrap_or(0)}
    pub fn best(&self)->i64 {self.values.iter().map(|(_,cell)|cell.number).min().unwrap_or(0)}
    pub fn shown(&self)->String {
        if self.values.is_empty() {return "not measured".into();}
        // One word for a measure that reads the same on every tab.
        if self.values.len()>1&&self.values.iter().all(|(_,cell)|cell.shown==self.values[0].1.shown) {return format!("{} (every tab)",self.values[0].1.shown);}
        self.values.iter().map(|(tab,cell)|if tab=="all" {cell.shown.clone()} else {format!("{tab} {}",cell.shown)}).collect::<Vec<_>>().join(" · ")
    }
}

/// A table of counts by tab and surface: a row for each, a column for each thing counted.
#[derive(Clone,Debug,Default)]
pub struct Grid {pub title:String,pub columns:Vec<&'static str>,pub rows:Vec<(String,Vec<u64>)>}

impl Grid {
    pub fn new(title:impl Into<String>,columns:Vec<&'static str>)->Self {Self {title:title.into(),columns,rows:Vec::new()}}
    pub fn row(&mut self,label:impl Into<String>,cells:Vec<u64>) {self.rows.push((label.into(),cells));}
}

/// The examples behind a count: the first few lines that showed it.
#[derive(Clone,Debug,Default)]
pub struct Examples {pub count:usize,pub first:Vec<String>}
impl Examples {
    pub fn add(&mut self,example:impl FnOnce()->String) {
        self.count+=1;
        if self.first.len()<3 {self.first.push(example());}
    }
}

#[derive(Default)]
pub struct Report {
    pub seed:u64,
    pub players:usize,
    pub rendered:bool,
    pub rows:Vec<Row>,
    pub grids:Vec<Grid>,
    /// Hits of the language lints: (lint, tab, surface) with the count and the first three lines.
    pub hits:BTreeMap<(String,String,String),Examples>,
    /// Facts about a run that are printed under the tables.
    pub notes:Vec<String>,
    pub rungs:Vec<String>,
    pub timings:Vec<(String,u64)>,
}

impl Report {
    /// Whether every gated measure is met: a watch or a skipped measure never blocks.
    pub fn passes(&self)->bool {self.rows.iter().all(|row|row.status!=Status::Fail)}

    pub fn render(&self)->String {
        let mut out=String::new();
        writeln!(out,"worldlab prose · seed {} · {} people{}",self.seed,self.players,if self.rendered {""} else {" · structure only (--no-render)"}).expect("string write");
        for grid in &self.grids {
            writeln!(out,"\n{}",grid.title).expect("string write");
            let width=grid.rows.iter().map(|(label,_)|label.chars().count()).max().unwrap_or(0).max(8);
            write!(out,"  {:<width$}","").expect("string write");
            for column in &grid.columns {write!(out," {column:>9}").expect("string write");}
            out.push('\n');
            for (label,cells) in &grid.rows {
                write!(out,"  {label:<width$}").expect("string write");
                for cell in cells {write!(out," {cell:>9}").expect("string write");}
                out.push('\n');
            }
        }
        let mut by_lint=BTreeMap::<&str,Vec<(&(String,String,String),&Examples)>>::new();
        for (key,examples) in &self.hits {by_lint.entry(key.0.as_str()).or_default().push((key,examples));}
        if !by_lint.is_empty() {writeln!(out,"\nlint hits, by surface (first three examples)").expect("string write");}
        for (lint,keys) in &by_lint {
            writeln!(out,"  {lint}").expect("string write");
            for ((_,tab,surface),examples) in keys {
                writeln!(out,"    {:>6}  {tab} · {surface}",examples.count).expect("string write");
                for example in &examples.first {writeln!(out,"            e.g. {example}").expect("string write");}
            }
        }
        for note in &self.notes {writeln!(out,"\n{note}").expect("string write");}
        if !self.rungs.is_empty() {
            writeln!(out,"\nwhat a reader's scales hold").expect("string write");
            for rung in &self.rungs {writeln!(out,"  {rung}").expect("string write");}
        }
        writeln!(out,"\nsummary").expect("string write");
        let width=self.rows.iter().map(|row|row.measure.chars().count()).max().unwrap_or(0);
        for row in &self.rows {
            let fix=row.fix.map_or(String::new(),|fix|format!("  [fixed by {fix}]"));
            writeln!(out,"{:<width$}  {:<7}  {}  (target {}){fix}",row.measure,row.status.name(),row.shown(),row.target).expect("string write");
        }
        let (pass,fail,watch)=self.rows.iter().fold((0,0,0),|(pass,fail,watch),row|match row.status {Status::Pass=>(pass+1,fail,watch),Status::Fail=>(pass,fail+1,watch),Status::Watch=>(pass,fail,watch+1),Status::Skipped=>(pass,fail,watch)});
        writeln!(out,"\n{pass} pass · {fail} fail · {watch} watch").expect("string write");
        if !self.timings.is_empty() {
            writeln!(out,"time: {}",self.timings.iter().map(|(phase,millis)|format!("{phase} {}.{}s",millis/1000,millis%1000/100)).collect::<Vec<_>>().join(" · ")).expect("string write");
        }
        out
    }

    pub fn json(&self)->serde_json::Value {
        let rows:Vec<_>=self.rows.iter().map(|row|serde_json::json!({
            "id":row.id,"measure":row.measure,"target":row.target,"status":row.status.name(),"fixed_by":row.fix,
            "values":row.values.iter().map(|(tab,cell)|(tab.clone(),serde_json::json!({"number":cell.number,"shown":cell.shown}))).collect::<serde_json::Map<_,_>>(),
        })).collect();
        let grids:Vec<_>=self.grids.iter().map(|grid|serde_json::json!({
            "title":grid.title,"columns":grid.columns,
            "rows":grid.rows.iter().map(|(label,cells)|serde_json::json!({"label":label,"cells":cells})).collect::<Vec<_>>(),
        })).collect();
        let hits:Vec<_>=self.hits.iter().map(|((lint,tab,surface),examples)|serde_json::json!({"lint":lint,"tab":tab,"surface":surface,"count":examples.count,"examples":examples.first})).collect();
        serde_json::json!({
            "seed":self.seed,"players":self.players,"rendered":self.rendered,
            "rows":rows,"grids":grids,"lint_hits":hits,"notes":self.notes,"scales":self.rungs,
            "timings_ms":self.timings.iter().cloned().collect::<BTreeMap<_,_>>(),
        })
    }
}

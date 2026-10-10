//! Kept cooking and fishing contests, curated: a strip of every kept bout under the dish or
//! fish it was for, and a few lines for the best and the worst. Nothing here touches the world.
use std::cmp::Reverse;
use minijinja::{context,Value};
use a2_sim::bridge::work::{Record,Subject};
use a2_analysis::work_bouts::{reading,Reading};
use super::{Scope,assets::{html,escape_into},sheets::{Ctx,Ref}};
pub(super) const TITLE:&str="The kitchen and the line";

/// Rows of the strip shown for one side, and lines under it. The page is a glance, so what
/// does not fit is counted, not listed; a folded row's bouts still count in the grade tally.
const ROWS:usize=6;
const BESTS:usize=3;
const WORST:usize=2;
/// The best a bout can grade, and the highest grade a bout may have and still be called a failure.
const TOP_GRADE:u8=5;
const FAILED_AT_MOST:u8=2;
const GOOD_AT_LEAST:u8=3;

struct Bout<'a> {record:&'a Record,reading:Reading}
impl Bout<'_> {fn slipped(&self)->usize {self.reading.slips.len()}}

impl Ctx<'_> {
    pub(super) fn work_bouts_section(&self,anchor:&str,scope:Scope)->String {
        let work=&self.saved.world.work;
        let bouts:Vec<Bout>=work.records.iter().filter(|record|scope.tells(record.time)).map(|record|Bout {record,reading:reading(&self.saved.battle,record)}).collect();
        if bouts.is_empty() {return String::new();}
        // The run's count of bouts played is not kept by day, so a part of the run does not claim one.
        let (cooking,fishing)=if scope.is_partial() {(None,None)} else {(Some(work.cooking),Some(work.fishing))};
        // The tally doubles as the legend: a grade's colour, and how many kept bouts earned it.
        let grades:Vec<Value>=(1..=TOP_GRADE).map(|grade|context! {grade,count=>bouts.iter().filter(|bout|bout.record.grade==grade).count()}).collect();
        let slips=bouts.iter().filter(|bout|bout.slipped()>0).count();
        let sides=[
            self.work_side("Kitchen","dish","dishes",cooking,&bouts,|subject|matches!(subject,Subject::Recipe(_))),
            self.work_side("Line","catch","catches",fishing,&bouts,|subject|matches!(subject,Subject::Fish(_))),
        ];
        self.assets.render("work-bouts.html",context! {anchor,title=>TITLE,kept=>bouts.len(),grades,slips,sides=>sides.into_iter().flatten().collect::<Vec<_>>()})
    }

    /// One side's strip and notes, or nothing where it kept no bout.
    fn work_side(&self,name:&str,thing:&str,things:&str,held:Option<u32>,bouts:&[Bout],on_side:fn(Subject)->bool)->Option<Value> {
        let side:Vec<&Bout>=bouts.iter().filter(|bout|on_side(bout.record.subject)).collect();
        let best=side.iter().map(|bout|bout.record.grade).max()?;
        let mut stations:Vec<(Subject,Vec<&Bout>)>=Vec::new();
        for &bout in &side {
            match stations.iter_mut().find(|(subject,_)|*subject==bout.record.subject) {
                Some((_,run))=>run.push(bout),
                None=>stations.push((bout.record.subject,vec![bout])),
            }
        }
        // Where the best work was done first, then where there was most of it; the first kept bout breaks ties.
        stations.sort_by_key(|(_,run)|(Reverse(run.iter().map(|bout|bout.record.grade).max()),Reverse(run.len()),run[0].record.id));
        let folded=stations.split_off(stations.len().min(ROWS));
        let rows:Vec<Value>=stations.iter().map(|(subject,run)|context! {
            name=>html(self.work_subject(*subject)),
            count=>run.len(),
            cells=>run.iter().map(|bout|self.work_cell(bout,best)).collect::<Vec<_>>(),
        }).collect();
        let mut bests:Vec<&Bout>=side.iter().copied().filter(|bout|bout.record.grade>=GOOD_AT_LEAST).collect();
        bests.sort_by_key(|bout|(Reverse(bout.record.grade),Reverse(bout.reading.answered),bout.record.id));
        let mut worst:Vec<&Bout>=side.iter().copied().filter(|bout|bout.record.grade<=FAILED_AT_MOST).collect();
        worst.sort_by_key(|bout|(bout.record.grade,Reverse(bout.slipped()),bout.record.id));
        let notes:Vec<Value>=bests.into_iter().take(BESTS).map(|bout|(bout,"good")).chain(worst.into_iter().take(WORST).map(|bout|(bout,"bad")))
            .map(|(bout,tone)|self.work_note(bout,tone)).collect();
        Some(context! {
            name,thing,things,held,kept=>side.len(),rows,notes,
            folded_rows=>folded.len(),folded_bouts=>folded.iter().map(|(_,run)|run.len()).sum::<usize>(),
        })
    }

    /// The dish or fish, as a mention of the thing where it is a thing.
    fn work_subject(&self,subject:Subject)->String {
        let content=&self.saved.content;
        match subject {
            Subject::Fish(kind)=>self.mention(Ref::Kind(kind)),
            Subject::Game(game)=>{let mut text=String::new();escape_into(&mut text,&content.game[game.index()].name).expect("a string takes text");text},
            Subject::Recipe(id)=>{
                let recipe=&content.recipes[id.index()];
                let name=self.work_subject_name(subject);
                match recipe.makes {
                    a2_content::Made::Item(kind)=>self.mention_as(Ref::Kind(kind),&name),
                    _=>{let mut text=String::new();escape_into(&mut text,&name).expect("a string takes text");text},
                }
            },
        }
    }

    /// One mark of the strip: the grade, whether it was the side's best and whether anything slipped.
    /// It says its own story when pointed at and opens the cook's or angler's sheet.
    fn work_cell(&self,bout:&Bout,best:u8)->Value {
        context! {
            grade=>bout.record.grade,
            slips=>bout.slipped(),
            best=>bout.record.grade==best&&best>=GOOD_AT_LEAST,
            opens=>self.key(Ref::Player(bout.record.player)),
            said=>self.work_said(bout),
        }
    }

    /// Who, when and how it went, in a line.
    fn work_said(&self,bout:&Bout)->String {
        let (record,reading)=(bout.record,&bout.reading);
        let mut said=self.say_plain("bout-day-grade-signs-read",&[("{day}",(record.time.day()).to_string()),("{player}",(self.label(Ref::Player(record.player))).to_string()),("{subject}",(self.work_subject_name(record.subject)).to_string()),("{grade}",(record.grade).to_string()),("{answered}",(reading.answered).to_string()),("{signs}",(reading.signs).to_string())]);
        for slip in &reading.slips {said.push_str(" · ");said.push_str(slip);}
        if let Some(product)=&record.product {said.push_str(&self.say_plain("bout-made-grade",&[("{qty}",(product.qty).to_string()),("{name}",(self.saved.content.items[product.kind.index()].name).to_string()),("{grade}",(product.grade).to_string())]));}
        said
    }
    fn work_subject_name(&self,subject:Subject)->String {
        match subject {
            Subject::Recipe(id)=>self.saved.content.recipes[id.index()].name.replace('-'," "),
            Subject::Fish(kind)=>self.saved.content.items[kind.index()].name.clone(),
            Subject::Game(game)=>self.saved.content.game[game.index()].name.clone(),
        }
    }

    /// A best or a worst bout: its mark, who and what, and what happened of it.
    fn work_note(&self,bout:&Bout,tone:&str)->Value {
        let (record,reading)=(bout.record,&bout.reading);
        let mut said=self.say_plain("bout-signs-read",&[("{answered}",(reading.answered).to_string()),("{signs}",(reading.signs).to_string())]);
        for slip in &reading.slips {said.push_str("; ");said.push_str(slip);}
        if let Some(product)=&record.product {said.push_str(&self.say_plain("bout-made-at-grade",&[("{qty}",(product.qty).to_string()),("{grade}",(product.grade).to_string())]));}
        context! {
            tone,grade=>record.grade,day=>record.time.day(),said,
            player=>html(self.mention(Ref::Player(record.player))),
            subject=>html(self.work_subject(record.subject)),
        }
    }
}

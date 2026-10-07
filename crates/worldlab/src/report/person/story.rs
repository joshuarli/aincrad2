use std::{collections::BTreeSet,fmt::Write};
use a2_base::ids::PlayerId;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    pub(super) fn person_story(&self,id:PlayerId,title:&str)->String {
        let life=self.biographies.lines(id);
        let mut body=String::new();
        if !life.is_empty() {
            write!(body,"<h3>{title}</h3><ol class=\"story\">").expect("string write");
            let opening=self.biographies.opening(id);
            write!(body,"<li>{}</li>",self.told(&opening.text,&opening.mentions)).expect("string write");
            // A line carries the number its marker on the lifeline carries, so each can point at the other.
            for (index,line) in life.iter().enumerate() {
                let days=if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())};
                let why=self.why_link(id,line);
                write!(body,"<li data-told=\"{index}\"><span class=\"day\">{days}</span>{}{}{}</li>",self.told(&line.text,&line.mentions),if why.is_empty() {String::new()} else {format!(" {why}")},self.fights(&line.evidence,&mut BTreeSet::new())+&self.work_chips(&line.evidence)+&self.expedition_chips(&line.evidence)).expect("string write");
            }
            body.push_str("</ol>");
        }
        let nerve=self.biographies.nerve(id);
        if !nerve.is_empty() {
            body.push_str("<h3>Nerve</h3><ol class=\"story\">");
            for line in nerve {
                let days=if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())};
                write!(body,"<li><span class=\"day\">{days}</span>{}{}{}</li>",self.told(&line.text,&line.mentions),self.why_link(id,line),self.fights(&line.evidence,&mut BTreeSet::new())).expect("string write");
            }
            body.push_str("</ol>");
        }
        body
    }
}

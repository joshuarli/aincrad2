use std::fmt::Write;
use a2_base::ids::PlayerId;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    pub(super) fn person_expeditions(&self,id:PlayerId,title:&str)->String {
        let mut body=String::new();
        let outings=self.expeditions_of(id);
        if !outings.is_empty() {write!(body,"<h3>{title}</h3>{outings}").expect("string write");}
        body
    }
}

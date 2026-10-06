use std::fmt::Write;
use a2_base::ids::PlayerId;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    pub(super) fn person_works(&self,id:PlayerId,title:&str)->String {
        let mut body=String::new();
        let works=self.works_of(id);
        if !works.is_empty() {write!(body,"<h3>{title}</h3>{works}").expect("string write");}
        body
    }
}

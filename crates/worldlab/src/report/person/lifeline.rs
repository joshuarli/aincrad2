use a2_base::ids::PlayerId;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    pub(super) fn person_lifeline(&self,id:PlayerId,title:&str)->String {
        let life=self.biographies.lines(id);
        format!("<h3>{title}</h3>{}",self.lifeline(id,life))
    }
}

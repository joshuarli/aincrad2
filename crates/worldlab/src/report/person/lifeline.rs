use a2_base::ids::PlayerId;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    pub(super) fn person_lifeline(&self,id:PlayerId)->String {
        self.lifeline(id,self.biographies.lines(id))
    }
}

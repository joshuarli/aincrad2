use a2_base::ids::PlayerId;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    pub(super) fn person_works(&self,id:PlayerId)->String {self.works_of(id)}
}

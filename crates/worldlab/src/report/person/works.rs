use a2_base::ids::PlayerId;
use super::super::sheets::Ctx;
use super::super::works::Shelf;

impl Ctx<'_> {
    pub(super) fn person_works(&self,id:PlayerId,shelf:Shelf)->String {self.works_of(id,shelf)}
}

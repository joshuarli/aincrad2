use a2_base::ids::PlayerId;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    pub(super) fn person_expeditions(&self,id:PlayerId)->String {self.expeditions_of(id)}
}

//! Standards help only companions from the same company who entered together.
use crate::{engine::Battle,setup::LifeState};

#[derive(Clone,Copy)]
pub(crate) enum Standard { ShieldWall,SwitchDrill,NoOneLeftBehind,ScoutsEyes,OneVoice,IronDiscipline,Hunters=7 }
impl Standard {fn index(self)->usize {self as usize}}
impl Battle<'_> {
    pub(crate) fn standard(&self,actor:usize,standard:Standard)->bool {
        let Some(tag)=self.pack.core.guild_standards[standard.index()] else {return false};
        let me=&self.st.actors[actor];
        me.company.is_some()&&me.statuses.iter().any(|status|self.pack.statuses[status.status.index()].tags.contains(&tag))&&self.st.actors.iter().any(|other|other.id!=me.id&&other.side==me.side&&other.company==me.company)
    }
    pub(crate) fn company_peers(&self,actor:usize,other:usize)->bool {
        let (me,other)=(&self.st.actors[actor],&self.st.actors[other]);
        me.id!=other.id&&me.side==other.side&&me.company.is_some()&&me.company==other.company
    }
    pub(crate) fn shield_neighbour(&self,actor:usize)->bool {
        self.standard(actor,Standard::ShieldWall)&&(0..self.st.actors.len()).any(|other|self.company_peers(actor,other)&&self.standard(other,Standard::ShieldWall)&&self.st.actors[other].life==LifeState::Active&&self.st.actors[actor].band.abs_diff(self.st.actors[other].band)<=1&&self.st.actors[actor].slot.abs_diff(self.st.actors[other].slot)<=1)
    }
    pub(crate) fn discipline(&self,actor:usize)->bool {
        self.standard(actor,Standard::IronDiscipline)&&(0..self.st.actors.len()).any(|other|self.st.actors[other].company==self.st.actors[actor].company&&self.st.actors[other].side==self.st.actors[actor].side&&self.st.actors[other].leader&&self.st.actors[other].life==LifeState::Active)
    }
    pub(crate) fn refresh_company(&mut self) {
        for actor in 0..self.st.actors.len() {if self.standard(actor,Standard::ShieldWall) {self.st.actors[actor].mods_dirty=true;}}
    }
}

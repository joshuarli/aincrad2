//! Shared actions read only the participants' own bonds and the opening they can see.
use crate::{engine::{Battle,Ctx},ids::*,num::pm,record::EventKind,setup::LifeState,tempo::Deed};
impl Battle<'_> {
    pub(crate) fn bond_scale(&self,watcher:usize,other:ActorId)->i32 {
        1000+pm(self.st.actors[watcher].bonds.iter().find(|bond|bond.other==other).map_or(0,|bond|bond.strength).clamp(0,1000),self.pack.rules.tempo_bond_share)
    }
    pub(crate) fn switch_ready(&self,actor:usize)->bool {
        self.st.actors[actor].clocks.iter().all(|clock|matches!(clock.phase,crate::state::Phase::Idle|crate::state::Phase::Recovery)||clock.phase==crate::state::Phase::Active&&clock.action.is_some_and(|action|self.pack.abilities[action.ability.index()].intents==[crate::pack::IntentKind::Idle]))
    }
    pub(crate) fn switch(&mut self,ctx:Ctx,partner:usize) {
        let actor=ctx.actor;
        self.st.actors[partner].incoming_switch=None;
        if actor==partner||self.st.actors[actor].side!=self.st.actors[partner].side||self.st.actors[partner].life!=LifeState::Active||self.helpless(partner)||!self.switch_ready(partner) {return;}
        let enemy=(0..self.st.actors.len()).find(|&enemy|self.st.actors[enemy].side!=self.st.actors[actor].side&&self.st.actors[enemy].life==LifeState::Active&&self.distance(actor,enemy)==0&&self.st.actors[enemy].statuses.iter().any(|status|self.pack.statuses[status.status.index()].open&&status.until>self.st.now));
        let Some(enemy)=enemy else {return};
        let until=self.st.actors[enemy].statuses.iter().filter(|status|self.pack.statuses[status.status.index()].open&&status.until>self.st.now).map(|status|status.until).max().expect("opening");
        let id=self.st.actors[actor].id;let partner_id=self.st.actors[partner].id;
        let mut fights=self.st.actors[partner].bonds.iter().find(|bond|bond.other==id).map_or(0,|bond|bond.fights);
        let r=&self.pack.rules;
        if self.company_peers(actor,partner)&&self.standard(actor,crate::guild::Standard::SwitchDrill)&&self.standard(partner,crate::guild::Standard::SwitchDrill) {fights=u16::try_from(r.tempo_switch_history_cap).expect("switch drill cap fits fights");}
        let delay=r.tempo_switch_delay.saturating_sub(u32::from(fights).min(r.tempo_switch_history_cap)*r.tempo_switch_history_ticks);
        let timely=self.st.now+delay<until;
        let (band,slot)=(self.st.actors[actor].band,self.st.actors[actor].slot);
        self.st.actors[actor].band=self.st.actors[partner].band;self.st.actors[actor].slot=self.st.actors[partner].slot;
        self.st.actors[partner].band=band;self.st.actors[partner].slot=slot;
        self.disengage_all(actor);self.disengage_all(partner);
        self.refresh_company();
        let event=self.emit(EventKind::Switched {actor:id,partner:partner_id,enemy:self.st.actors[enemy].id,until,timely},Some(ctx.cause));
        self.st.actors[partner].switching=Some((id,self.st.actors[enemy].id,until,timely,event));
        self.emit(EventKind::TempoGranted {actor:partner_id,by:id},Some(event));
        if !self.pack.rules.tempo_credits {return;}
        self.shift_time(partner,-i32::MAX);
        for clock in 0..self.st.actors[partner].clocks.len() {
            if timely {self.st.tempo.prepared.push(crate::tempo::Prepared {actor:partner_id,clock:clock as u8,kind:crate::tempo::Preparation::Switch {until}});}
            self.reset_clock(partner,clock as u8,self.st.now+delay);
        }
    }
    pub(crate) fn cover(&mut self,ctx:Ctx,target:usize,ticks:u32) {
        if target==ctx.actor||self.st.actors[target].side!=self.st.actors[ctx.actor].side||self.st.actors[target].life!=LifeState::Downed {return;}
        let ticks=if self.company_peers(ctx.actor,target)&&self.standard(ctx.actor,crate::guild::Standard::NoOneLeftBehind) {u32::try_from(pm(i32::try_from(ticks).expect("cover duration fits"),self.pack.rules.guild_cover_share)).expect("cover duration fits")} else {ticks};
        self.st.actors[ctx.actor].band=self.st.actors[target].band;
        self.refresh_company();
        self.st.actors[ctx.actor].protecting=Some((target as u16,self.st.now+ticks));
        self.st.actors[ctx.actor].covering=true;
        let event=self.emit(EventKind::Covered {actor:self.st.actors[ctx.actor].id,target:self.st.actors[target].id,until:self.st.now+ticks},Some(ctx.cause));
        self.update_cornered(ctx.actor,event);
    }
    pub(crate) fn switched_blow(&mut self,actor:ActorId,target:ActorId,cause:EventId) {
        let Some(who)=self.index_of(actor) else {return};
        let Some((_,enemy,until,timely,_))=self.st.actors[who].switching.take() else {return};
        self.st.tempo.prepared.retain(|source|source.actor!=actor||!matches!(source.kind,crate::tempo::Preparation::Switch {..}));
        if timely&&target==enemy&&self.st.now<until {self.emit(EventKind::Deed {actor,target,kind:Deed::Switched},Some(cause));}
    }
}

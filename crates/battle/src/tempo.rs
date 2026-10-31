//! The opening and witnessed deeds move nerve without modifying a blow's dice.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use crate::{engine::Battle, ids::*, num::{pm, share, scaled, stream, RngTag}, record::{EventKind, MoraleState}, setup::{LifeState, SocialEvent, SocialKind}};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Approach { Hunting, Travelling, Occupied, LyingInWait, Arrayed, Roused }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Meeting { Meeting, Drop(u8), Ambush(u8), Blunder }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Deed { FirstBlood, TellingBlow, FoeFelled, PartBroken, TurnedAside, Interrupted, Rescued, Abandoned, ExpectedPhase, UnknownPhase, Rallied, Taunted, Switched, Held }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Opening {
    pub escape: bool,
    pub ground: Vec<Ground>,
    pub approaches: [Approach; 2],
    pub watch: [i32; 2],
    pub stealth: [i32; 2],
    pub obscurity: i32,
    pub distance: u8,
    pub distance_shift: [i8;2],
    /// Preparedness from one's own recalled account of the enemy's techniques.
    pub warned: Vec<ActorId>,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Ground { Narrow, Soft, Broken, Dim, High(u8) }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum NerveProfile { #[default] Ordinary, Undaunted, EnragedByParts, Sentinel }
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Tempo {
    pub last_nonzero_tide:i8,
    pub escape: bool,
    pub ground: Vec<Ground>,
    pub prepared: Vec<Prepared>,
    pub voices: Vec<EventId>,
    pub precise: Option<EventId>,
    pub blood: bool,
    pub first_blood_side: Option<SideId>,
    pub first_heartened_side: Option<SideId>,
    pub turns: u16,
    pub tide: i32,
    pub behind: [bool;2],
    pub surprised: Vec<(ActorId, u32)>,
    pub second_wind: Vec<ActorId>,
    pub fallen: Vec<ActorId>,
    pub last_settle: u32,
    pub turn: Option<(ActorId, EventId, i8)>,
    pub largest_lift: Option<(i32, ActorId, ActorId, EventId)>,
    pub first_broken: Option<(ActorId, EventId, i32)>,
    /// Sorted speaker/defeated pairs prevent repeating a call about the same death.
    pub reported_defeats: BTreeSet<(ActorId,ActorId)>,
    /// Sorted listener/defeated pairs keep a later caller from awarding the same news twice.
    pub informed_defeats: BTreeSet<(ActorId,ActorId)>,
}
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub enum Preparation { Opening, Hunters, Switch { until: u32 } }
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct Prepared { pub actor:ActorId, pub clock:u8, pub kind:Preparation }
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct NoticeParts {pub watch:i32,pub stealth:i32,pub approach:i32,pub hidden:i32,pub ground:i32,pub perturbation:i32,pub margin:i32}
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub enum TideBand {Routed,BackFoot,Even,Pressing,Surging}
impl TideBand {
    pub fn read(tide:i32,rules:&crate::pack::Rules)->Self {
        if rules.tempo_tide_bound<=0 {return Self::Even;}
        if tide<=-rules.tempo_tide_surging {Self::Routed} else if tide<=-rules.tempo_tide_pressing {Self::BackFoot} else if tide>=rules.tempo_tide_surging {Self::Surging} else if tide>=rules.tempo_tide_pressing {Self::Pressing} else {Self::Even}
    }
    pub fn words(self)->&'static str {match self {Self::Routed=>"routed",Self::BackFoot=>"on the back foot",Self::Even=>"even",Self::Pressing=>"pressing",Self::Surging=>"surging"}}
}
impl Ground {
    pub fn index(self)->usize {match self {Self::Narrow=>0,Self::Soft=>1,Self::Broken=>2,Self::Dim=>3,Self::High(_)=>4}}
}
impl Approach {
    pub fn words(self)->&'static str {match self {Self::Hunting=>"hunting",Self::Travelling=>"travelling",Self::Occupied=>"hands occupied",Self::LyingInWait=>"lying in wait",Self::Arrayed=>"formed up",Self::Roused=>"roused from their own place"}}
}
impl Meeting {
    pub fn words(self)->&'static str {match self {Self::Meeting=>"a meeting, both sides ready",Self::Drop(_)=>"one side saw the other first",Self::Ambush(_)=>"an ambush",Self::Blunder=>"a blunder, both sides caught out"}}
}
impl Opening {
    pub fn notice_parts(&self, pack:&crate::BattlePack,seed:u64)->[NoticeParts;2] {
        std::array::from_fn(|side| {
            let r=&pack.rules;
            let spread=r.tempo_notice_spread;
            let perturbation=if spread>0 {stream(seed,RngTag::OpeningNotice,side as u64,0).range(0,(spread*2+1) as u32) as i32-spread} else {0};
            let approach=match self.approaches[side] {Approach::Hunting=>r.tempo_hunting_watch,Approach::Arrayed=>r.tempo_arrayed_watch,Approach::Occupied=>r.tempo_occupied_watch,Approach::Roused=>r.tempo_roused_watch,_=>0};
            let hidden=if self.approaches[1-side]==Approach::LyingInWait {r.tempo_waiting_stealth} else {0};
            let ground=self.obscurity+if self.ground.contains(&Ground::Dim) {r.tempo_ground_obscurity} else {0};
            NoticeParts {watch:self.watch[side],stealth:self.stealth[1-side],approach,hidden,ground,perturbation,margin:self.watch[side]+approach-self.stealth[1-side]-hidden-ground+perturbation}
        })
    }
    pub fn notice(&self,pack:&crate::BattlePack,seed:u64)->[i32;2] {self.notice_parts(pack,seed).map(|part|part.margin)}
    pub fn reading(&self, pack: &crate::BattlePack, seed: u64) -> Meeting {
        let n=self.notice(pack,seed);let r=&pack.rules;
        if n.iter().all(|v| *v<r.tempo_notice_blunder) {Meeting::Blunder}
        else {let ahead=if n[0]>n[1] {0} else {1};let margin=n[ahead]-n[1-ahead];
            if margin>=r.tempo_notice_ambush {Meeting::Ambush(ahead as u8)} else if margin>=r.tempo_notice_drop {Meeting::Drop(ahead as u8)} else {Meeting::Meeting}}
    }
}
impl Battle<'_> {
    pub(crate) fn on_ground(&self,actor:usize,ground:Ground)->bool {
        if let Ground::High(side)=ground {return self.st.actors[actor].side==side&&self.st.tempo.ground.contains(&ground);}
        let Some(state)=self.pack.core.ground[ground.index()] else {return false;};
        let band=self.st.actors[actor].band;
        self.st.zones.iter().any(|zone|(zone.def.from..=zone.def.to).contains(&band)&&zone.states.contains(&state))
    }
    /// Rounding up and clearing hysteresis keep the protected floor out of broken nerve.
    pub(crate) fn cornered_floor(&self,actor:usize)->i32 {
        let Some(morale)=self.pack.core.morale else {return 0;};
        let max=self.st.actors[actor].gauges[morale.index()].max;
        let share=self.pack.rules.tempo_cornered_share+self.pack.rules.threshold_slack;
        i32::try_from(a2_base::fixed::ceil_div(i64::from(max)*i64::from(share),1000)).expect("morale floor fits")
    }
    pub(crate) fn update_cornered(&mut self,actor:usize,cause:EventId) {
        let wanted=self.cornered(actor);
        if let Some(status)=self.pack.core.cornered {self.nerve_status(actor,status,wanted,cause);}
        if (wanted||self.discipline(actor))&&let Some(morale)=self.pack.core.morale {
            let cur=self.st.actors[actor].gauges[morale.index()].cur;
            let floor=self.cornered_floor(actor);
            if cur<floor {self.change_gauge(actor,morale,floor-cur,cause,true);}
        }
    }
    pub(crate) fn cornered(&self,actor:usize)->bool {
        let side=self.st.actors[actor].side;
        let behind=match side {0=>self.st.tempo.tide<0,1=>self.st.tempo.tide>0,_=>false};
        behind&&(!self.st.tempo.escape||self.st.actors[actor].protecting.is_some_and(|(other,until)|until>self.st.now&&self.st.actors[usize::from(other)].life==LifeState::Downed))
    }
    pub(crate) fn surprised(&self, actor: usize)->bool {self.st.tempo.surprised.iter().any(|(id,until)| *id==self.st.actors[actor].id&&self.st.now<*until)}
    pub(crate) fn open(&mut self, opening:&Opening) {
        let mut adjusted=opening.clone();
        for side in 0..2 {
            let members=(0..self.st.actors.len()).filter(|&actor|usize::from(self.st.actors[actor].side)==side&&self.standard(actor,crate::guild::Standard::ScoutsEyes)).collect::<Vec<_>>();
            let extra=members.iter().map(|&actor|members.iter().filter(|&&other|self.company_peers(actor,other)).count()).max().unwrap_or(0);
            adjusted.watch[side]+=i32::try_from(extra).expect("company fits")*self.pack.rules.guild_scouts_watch;
        }
        let opening=&adjusted;
        self.st.tempo.ground=opening.ground.iter().copied().filter(|ground|matches!(ground,Ground::High(_))).collect();
        self.st.tempo.escape=opening.escape;
        assert_eq!(self.st.sides.len(),2,"an opening requires two principal sides");
        let r=&self.pack.rules;let kind=opening.reading(self.pack,self.st.seed);
        let distance=match kind {Meeting::Blunder=>0,Meeting::Drop(side)|Meeting::Ambush(side)=>(i16::from(opening.distance)+i16::from(opening.distance_shift[usize::from(side)])).clamp(0,254) as u8,Meeting::Meeting=>opening.distance};
        self.st.bands=self.st.bands.max(distance+1);
        let mut states:Vec<_>=opening.ground.iter().map(|ground|self.pack.core.ground[ground.index()].expect("an opening's ground has a core binding")).collect();
        states.sort_unstable();states.dedup();
        if !states.is_empty()&&!self.st.zones.iter().any(|zone|states.iter().all(|state|zone.states.contains(state))) {
            let id=ZoneId(u8::try_from(self.st.zones.len()).expect("zones fit"));
            let def=crate::setup::ZoneDef {id,from:0,to:distance,features:Vec::new(),states:states.clone()};
            self.st.zones.push(crate::state::ZoneState {def,states});
        }

        let cause=self.emit(EventKind::Opening {kind,distance,notice:opening.notice(self.pack,self.st.seed),parts:opening.notice_parts(self.pack,self.st.seed),approaches:opening.approaches},Some(self.st.root));
        for actor in 0..self.st.actors.len() {
            let side=self.st.actors[actor].side as usize;let id=self.st.actors[actor].id;
            self.st.actors[actor].band=if side==0 {0} else {distance};
            let watch=self.stat(actor,self.pack.core.perception);
            let quickness=pm(self.rate(actor) as i32,r.tempo_first_quickness)+watch;
            let in_hand=self.st.actors[actor].gear.iter().filter(|g|g.usable).map(|g|match &self.pack.equipment[g.def.index()].kind {crate::pack::EquipKind::Weapon(w)=>i32::from(w.hands),_=>0}).max().unwrap_or(0);
            let approach=opening.approaches[side];
            let prepared=matches!(approach,Approach::Arrayed|Approach::LyingInWait);
            let unready=matches!(approach,Approach::Occupied|Approach::Roused);
            let surprise=if matches!(kind,Meeting::Blunder)||matches!(kind,Meeting::Ambush(ahead) if usize::from(ahead)!=side) {
                let experience=self.pack.core.experience.map_or(0,|attribute|self.st.actors[actor].attributes[attribute.index()]);
                let delay=(r.tempo_surprise_ticks-pm(watch,r.tempo_first_quickness)-pm(experience,r.tempo_experience_delay)).max(1);
                (if opening.warned.contains(&id) {pm(delay,r.tempo_surprise_knowledge_share).max(1)} else {delay}) as u32
            } else {0};
            let first=(r.tempo_first_ticks-pm(quickness,r.tempo_first_quickness)+pm(in_hand,r.tempo_first_weight)+if unready {r.tempo_surprise_ticks} else {0}).max(0) as u32;
            let at=scaled(if prepared {0} else {first},self.rate(actor))+surprise;
            if surprise>0 {
                self.st.tempo.surprised.push((id,at));
                if let Some(status)=self.pack.core.surprised {self.apply_status(actor,crate::statuses::Applying {ticks:at.max(1),..crate::statuses::Applying::new(status,None)},cause);}
                if let Some(gauge)=self.pack.core.morale {self.change_gauge(actor,gauge,-r.tempo_surprise_morale,cause,true);}
                if let Some(gauge)=self.pack.core.stress {self.change_gauge(actor,gauge,r.tempo_surprise_stress,cause,true);}
            }
            self.emit(EventKind::FirstMove {actor:id,approach,quickness,in_hand,surprise,at},Some(cause));
            for clock in 0..self.st.actors[actor].clocks.len() {if prepared||matches!(kind,Meeting::Drop(ahead)|Meeting::Ambush(ahead) if usize::from(ahead)==side) {self.st.tempo.prepared.push(Prepared {actor:id,clock:clock as u8,kind:if matches!(kind,Meeting::Drop(_)|Meeting::Ambush(_))&&self.standard(actor,crate::guild::Standard::Hunters) {Preparation::Hunters} else {Preparation::Opening}});}self.reset_clock(actor,clock as u8,at);}
        }
    }
    pub(crate) fn sees_deed(&self,watcher:usize,target:usize)->bool {
        if !self.visual(watcher) {return false;}
        let me=&self.st.actors[watcher];
        let toward=i16::from(self.st.actors[target].band)-i16::from(me.band);
        if toward==0 {return true;}
        // A committed target or the first engaged enemy fixes which way the body faces.
        let facing=me.clocks.iter().filter_map(|clock|clock.action.and_then(|action|action.target)).chain(me.engaged.iter().copied()).find_map(|other|{
            let direction=i16::from(self.st.actors[usize::from(other)].band)-i16::from(me.band);
            (direction!=0).then_some(direction.signum())
        });
        facing.is_none_or(|facing|facing==toward.signum())
    }
    pub(crate) fn see_deed(&mut self, event:EventKind, cause:EventId, parent:Option<EventId>) {
        let r=&self.pack.rules;
        if r.tempo_tide_bound<=0 {return;}
        if let EventKind::DamageApplied {target,by:Some(actor),vitality,..}=event&&vitality>0 {self.switched_blow(actor,target,cause);}
        let terrible=match event {EventKind::PartSevered {actor,..}=>Some(actor),EventKind::WoundCreated {target,severity,..} if severity>=3=>Some(target),_=>None};
        if let Some(target)=terrible&&let Some(victim)=self.index_of(target)&&let Some(stress)=self.pack.core.stress {
            for who in 0..self.st.actors.len() {if who!=victim&&self.st.actors[who].side==self.st.actors[victim].side&&self.st.actors[who].life==LifeState::Active&&!self.surprised(who)&&self.sees_deed(who,victim)&&self.stat(who,self.pack.core.perception)>=r.tempo_witness_watch {self.change_gauge(who,stress,r.nerve_terrible_strain,cause,true);}}
        }
        if matches!(event,EventKind::AttackResolved {degree:crate::record::Degree::Precise,..}) {self.st.tempo.precise=Some(cause);}
        let pair=match event {
            EventKind::DamageApplied {target,by:Some(actor),vitality,..} if vitality>0=>{
                let (Some(victim),Some(doer))=(self.index_of(target),self.index_of(actor)) else {return};
                if self.st.actors[victim].side==self.st.actors[doer].side {return;}
                if !self.st.tempo.blood {self.st.tempo.blood=true;self.st.tempo.first_blood_side=self.index_of(actor).map(|who|self.st.sides[usize::from(self.st.actors[who].side)].id);Some((actor,target,Deed::FirstBlood,r.tempo_first_blood,true))}
                else if parent.is_some()&&parent==self.st.tempo.precise||share(vitality,self.st.actors[victim].gauges[self.pack.core.vitality.index()].max)>=r.tempo_telling_share {Some((actor,target,Deed::TellingBlow,r.tempo_telling_deed,false))} else {None}
            },
            EventKind::Downed {actor:target,by:Some(actor)}|EventKind::Died {actor:target,by:Some(actor)}=>Some((actor,target,Deed::FoeFelled,r.tempo_fell_deed,false)),
            EventKind::Deed {actor,target,kind:Deed::PartBroken}=>Some((actor,target,Deed::PartBroken,r.tempo_part_deed,false)),
            EventKind::Deed {actor,target,kind:Deed::Switched|Deed::Held}=>Some((actor,target,if matches!(event,EventKind::Deed {kind:Deed::Held,..}) {Deed::Held} else {Deed::Switched},r.tempo_rescue_deed,matches!(event,EventKind::Deed {kind:Deed::Held,..}))),
            EventKind::Deed {actor,target,kind:Deed::TurnedAside}=>Some((actor,target,Deed::TurnedAside,r.tempo_guard_deed,false)),
            EventKind::ActionInterrupted {actor:target,by:Some(actor),..}=>Some((actor,target,Deed::Interrupted,r.tempo_guard_deed,false)),
            EventKind::Fled {actor}=>self.index_of(actor).and_then(|who|self.st.actors.iter().find(|other|other.side==self.st.actors[who].side&&other.life==LifeState::Downed)).map(|left|(actor,left.id,Deed::Abandoned,r.tempo_rescue_deed,false)),
            EventKind::Intercepted {protector:actor,protected:target,..}|EventKind::Stabilized {actor:target,by:actor}=>Some((actor,target,Deed::Rescued,r.tempo_rescue_deed,false)),
            EventKind::MoraleStateChanged {actor,state:MoraleState::Broken}=>{if let Some(who)=self.index_of(actor) {let g=self.st.actors[who].gauges[self.pack.core.vitality.index()];let left=share(g.cur,g.max);if self.st.tempo.first_broken.is_none_or(|(old_actor,_,old)|left>old||left==old&&actor<old_actor) {self.st.tempo.first_broken=Some((actor,cause,left));}}None},
            _=>None,
        };
        let Some((doer,target,kind,weight,self_lift))=pair else {return};
        let (Some(actor),Some(victim))=(self.index_of(doer),self.index_of(target)) else {return};
        if actor==victim||weight<=0 {return;}
        // A kill following a downing is one fall, and periodic damage remains the same deed's consequence.
        if matches!(kind,Deed::FoeFelled) {
            if !matches!(self.st.actors[victim].life,LifeState::Downed|LifeState::Dead) {return;}
            if self.st.actors[actor].side==self.st.actors[victim].side {return;}
            if self.st.tempo.fallen.contains(&target) {return;}
            self.st.tempo.fallen.push(target);
        }

        let side=self.st.actors[actor].side;
        let adverse=kind==Deed::Abandoned;
        let sign=(if side==0 {1} else if side==1 {-1} else {0})*if adverse {-1} else {1};
        let witnesses:Vec<usize>=(0..self.st.actors.len()).filter(|&who|who!=actor&&(self_lift||who!=victim)&&self.st.actors[who].life==LifeState::Active&&!self.surprised(who)&&self.sees_deed(who,victim)&&self.stat(who,self.pack.core.perception)>=r.tempo_witness_watch).collect();
        let shared=witnesses.iter().any(|&who|who!=victim);
        if !self_lift&&!shared {return;}
        let deed=if matches!(event,EventKind::Deed{..}) {cause} else {self.emit(EventKind::Deed {actor:doer,target,kind},Some(cause))};
        let against=self.st.tempo.tide*sign;
        let scale=if against<0 {r.tempo_underdog_deed_share} else if against>0 {r.tempo_favourite_deed_share} else {1000};
        let base_weight=weight;
        let weight=pm(weight,scale);
        let successful=matches!(kind,Deed::FirstBlood|Deed::TellingBlow|Deed::FoeFelled|Deed::PartBroken|Deed::TurnedAside|Deed::Interrupted)
            &&self.st.actors[actor].life==LifeState::Active&&!self.surprised(actor);
        // The doer sees their own deed without a perception test. Only companions
        // who actually witnessed it can add support, and aftermath adds none.
        let company=if successful {1+witnesses.iter().filter(|&&who|self.st.actors[who].side==side).count()} else {0};
        for who in 0..self.st.actors.len() {
            if who!=actor&&!witnesses.contains(&who) {continue;}
            if who==actor&&!self_lift {continue;}
            let friendly=self.st.actors[who].side==side;
            let nerves=&self.pack.species[self.st.actors[who].species.index()];
            // A species decides which sights daunt it; a broken part can instead kindle rage.
            if !friendly&&(nerves.nerve==NerveProfile::Undaunted||nerves.nerve==NerveProfile::EnragedByParts&&kind!=Deed::PartBroken) {continue;}
            if !friendly&&nerves.nerve==NerveProfile::EnragedByParts&&kind==Deed::PartBroken {if let Some(rage)=self.pack.core.rage {self.change_gauge(who,rage,weight,deed,true);}continue;}
            if (adverse||kind==Deed::Held)&&!friendly {continue;}
            let leader_scale=if friendly&&self.st.actors[actor].leader {r.tempo_leader_deed_share} else if !friendly&&kind==Deed::FoeFelled&&(self.st.actors[victim].leader||self.pack.species[self.st.actors[victim].species.index()].commander) {r.tempo_fallen_leader_share} else {1000};
            let feeling_scale=if kind==Deed::FirstBlood&&(who==actor||who==victim) {r.tempo_first_blood_personal_share} else {1000};
            let company_scale=if friendly&&successful {
                let extra=(i64::try_from(company-1).expect("company fits")*i64::from(r.tempo_company_deed_share)).min(i64::from(r.tempo_company_deed_cap));
                1000+i32::try_from(extra).expect("company share is bounded")
            } else {1000};
            let bond_scale=if friendly {self.bond_scale(who,doer)} else if kind==Deed::FoeFelled {self.bond_scale(who,target)} else {1000};
            let delta=pm(pm(pm(pm(weight,leader_scale),feeling_scale),company_scale),bond_scale)*if friendly&&!adverse {1} else {-1};
            if let Some(gauge)=self.pack.core.morale {
                let entry=EventId(self.st.next_event);
                let lift=self.change_gauge(who,gauge,delta,deed,true);
                if lift!=0 {self.detail(entry,crate::record::Detail::Nerve {actor:self.st.actors[who].id,deed:kind,weight:base_weight,run_scale:scale,leader_scale,feeling_scale,company_scale,bond_scale,delta:lift});}
                if friendly {self.note_lift(lift,doer,self.st.actors[who].id,deed);}
                self.nerve_rung(who,deed);
            }
            if friendly&&!adverse&&(successful||matches!(kind,Deed::Switched|Deed::Held))&&let Some(stress)=self.pack.core.stress {self.change_gauge(who,stress,-if kind==Deed::Held {r.nerve_held_ease} else {r.nerve_deed_ease},deed,true);}
            if successful&&friendly&&who!=actor&&let Some(momentum)=self.pack.core.momentum {
                self.change_gauge(who,momentum,r.tempo_company_momentum,deed,true);
            }
        }
        if shared&&sign!=0 {self.move_tide(pm(r.tempo_tide_step,scale)*sign,doer,deed);}
    }
    pub(crate) fn move_tide(&mut self,shift:i32,doer:ActorId,cause:EventId) {
        if shift==0 {return;}
        let r=&self.pack.rules;
        let from=self.st.tempo.tide;let to=i32::try_from((i64::from(from)+i64::from(shift)).clamp(-i64::from(r.tempo_tide_bound),i64::from(r.tempo_tide_bound))).expect("tide is bounded");
        if from==to {return;}
        if from!=0 {self.st.tempo.last_nonzero_tide=from.signum() as i8;}
        self.st.tempo.tide=to;
        if to<0 {self.st.tempo.behind[0]=true;} else if to>0 {self.st.tempo.behind[1]=true;}
        let event=self.emit(EventKind::TideChanged {from,to,by:Some(doer)},Some(cause));
        for actor in 0..self.st.actors.len() {if self.st.actors[actor].life==LifeState::Active {self.update_cornered(actor,event);}}
        let sign=shift.signum();
        if i32::from(self.st.tempo.last_nonzero_tide)*sign<0&&to*sign>0 {self.st.tempo.turns=self.st.tempo.turns.saturating_add(1);self.st.tempo.turn=Some((doer,cause,sign as i8));}
        if to!=0 {self.st.tempo.last_nonzero_tide=to.signum() as i8;}
        if self.st.tempo.turn.is_some_and(|(_,_,direction)|to*i32::from(direction)<=0) {self.st.tempo.turn=None;}
    }
    pub(crate) fn note_lift(&mut self,lift:i32,doer:ActorId,witness:ActorId,cause:EventId) {
        if self.pack.rules.tempo_tide_bound>0&&lift>0&&doer!=witness&&self.st.tempo.largest_lift.is_none_or(|(old,old_doer,old_witness,old_cause)|(-lift,witness,doer,cause)<(-old,old_witness,old_doer,old_cause)) {self.st.tempo.largest_lift=Some((lift,doer,witness,cause));}
    }
    pub(crate) fn voiced_nerve(&mut self,by:usize,target:usize,delta:i32,cause:EventId) {
        let r=&self.pack.rules;if r.tempo_tide_bound<=0||by==target||delta==0 {return;}
        let friendly=self.st.actors[by].side==self.st.actors[target].side;
        if (delta>0)!=friendly {return;}
        let actor=self.st.actors[by].id;let target_id=self.st.actors[target].id;
        let deed=self.emit(EventKind::Deed {actor,target:target_id,kind:if friendly {Deed::Rallied} else {Deed::Taunted}},Some(cause));
        if friendly {self.note_lift(delta,actor,target_id,deed);}
        if self.st.tempo.voices.contains(&cause) {return;}
        self.st.tempo.voices.push(cause);
        let side=self.st.actors[by].side;let sign=match side {0=>1,1=>-1,_=>0};
        let against=self.st.tempo.tide*sign;
        let scale=if against<0 {r.tempo_underdog_deed_share} else if against>0 {r.tempo_favourite_deed_share} else {1000};
        self.move_tide(pm(r.tempo_tide_step,scale)*sign,actor,deed);
    }

    pub(crate) fn see_phase(&mut self,boss:usize,doctrine:DoctrineId,cause:EventId) {
        let r=&self.pack.rules;if r.tempo_tide_bound<=0 {return;}
        let target=self.st.actors[boss].id;let side=self.st.actors[boss].side;
        let mut net=0i32;let mut best:Option<(i32,ActorId,EventId)>=None;
        for who in 0..self.st.actors.len() {
            if self.st.actors[who].side==side||self.st.actors[who].life!=LifeState::Active||self.surprised(who)||self.stat(who,self.pack.core.perception)<r.tempo_witness_watch {continue;}
            let expected=self.st.actors[who].facts.iter().any(|fact|Some(fact.key)==self.pack.core.signature&&fact.confidence>=r.known_confidence&&match fact.subject {
                crate::setup::Subject::Ability(ability)=>self.pack.doctrines[doctrine.index()].rules.iter().any(|rule|match rule.ability {crate::pack::AbilityRef::Id(id)=>id==ability,crate::pack::AbilityRef::Tag(tag)=>self.pack.abilities[ability.index()].tags.contains(&tag)}),_=>false,
            });
            let actor=self.st.actors[who].id;
            let deed=self.emit(EventKind::Deed {actor,target,kind:if expected {Deed::ExpectedPhase} else {Deed::UnknownPhase}},Some(cause));
            if let Some(morale)=self.pack.core.morale {
                let delta=self.change_gauge(who,morale,if expected {r.tempo_guard_deed} else {-r.tempo_telling_deed},deed,true);
                let sign=match self.st.actors[who].side {0=>1,1=>-1,_=>0};net+=delta*sign;
                if sign!=0&&delta>0&&best.is_none_or(|(old,old_actor,_)|delta>old||delta==old&&actor<old_actor) {best=Some((delta,actor,deed));}
            }
        }
        let boss_sign=match side {0=>1,1=>-1,_=>0};
        if net!=0&&boss_sign!=0 {
            let (doer,cause)=if net*boss_sign>0 {(target,cause)} else {{let (_,actor,deed)=best.expect("a positive phase swing has a steady witness");(actor,deed)}};
            let scale=if self.st.tempo.tide*net.signum()<0 {r.tempo_underdog_deed_share} else if self.st.tempo.tide*net.signum()>0 {r.tempo_favourite_deed_share} else {1000};
            self.move_tide(pm(r.tempo_tide_step,scale)*net.signum(),doer,cause);
        }
    }
    pub(crate) fn nerve_rung(&mut self, actor:usize, cause:EventId) {
        let Some(morale)=self.pack.core.morale else {return};let r=&self.pack.rules;
        let g=self.st.actors[actor].gauges[morale.index()];if !g.present {return;}
        let portion=share(g.cur,g.max);let old=self.st.actors[actor].morale;
        let state=if self.nerve_at_five(actor) {MoraleState::Broken} else if portion>=r.tempo_exultant_share&&r.tempo_exultant_share>0 {MoraleState::Exultant} else if portion>=r.tempo_heartened_share&&r.tempo_heartened_share>0 {MoraleState::Heartened} else if matches!(old,MoraleState::Heartened|MoraleState::Exultant) {MoraleState::Steady} else {old};
        if matches!(state,MoraleState::Heartened|MoraleState::Exultant)&&self.st.tempo.first_heartened_side.is_none() {self.st.tempo.first_heartened_side=Some(self.st.sides[usize::from(self.st.actors[actor].side)].id);}
        for (status,wanted) in [(self.pack.core.heartened,matches!(state,MoraleState::Heartened|MoraleState::Exultant)),(self.pack.core.exultant,state==MoraleState::Exultant)] {
            if let Some(status)=status {self.nerve_status(actor,status,wanted,cause);}
        }
        if old!=state {self.st.actors[actor].morale=state;self.emit(EventKind::MoraleStateChanged {actor:self.st.actors[actor].id,state},Some(cause));}
        if matches!(state,MoraleState::Heartened|MoraleState::Exultant)&&!self.st.tempo.second_wind.contains(&self.st.actors[actor].id)&&let Some(stamina)=self.pack.core.stamina {
            let g=self.st.actors[actor].gauges[stamina.index()];
            if share(g.cur,g.max)<r.tempo_winded_share {self.st.tempo.second_wind.push(self.st.actors[actor].id);let amount=self.change_gauge(actor,stamina,pm(g.max,r.tempo_second_wind_share),cause,true);self.emit(EventKind::SecondWind {actor:self.st.actors[actor].id,amount},Some(cause));}
        }
    }
    fn nerve_status(&mut self,actor:usize,status:StatusId,wanted:bool,cause:EventId) {
        let known=self.st.actors[actor].statuses.iter().position(|held|held.status==status);
        match (known,wanted) {(None,true)=>{self.apply_status(actor,crate::statuses::Applying {held:true,..crate::statuses::Applying::new(status,None)},cause);},(Some(index),false)=>self.remove_status(actor,index,cause),_=>{}}
    }
    pub(crate) fn tempo_upkeep(&mut self, actor:usize,cause:EventId) {
        let r=&self.pack.rules;if r.tempo_tide_bound<=0 {return;}
        if self.st.now>self.st.tempo.last_settle {self.st.tempo.last_settle=self.st.now;let from=self.st.tempo.tide;let to=from-from.signum()*from.abs().min(r.tempo_tide_settle);self.st.tempo.tide=to;if from!=to {self.emit(EventKind::TideChanged {from,to,by:None},Some(cause));}}
        let side=self.st.actors[actor].side;let tide=if side==0 {self.st.tempo.tide} else if side==1 {-self.st.tempo.tide} else {0};
        self.update_cornered(actor,cause);
        if let Some(stress)=self.pack.core.stress {
            let vitality=self.st.actors[actor].gauges[self.pack.core.vitality.index()];
            if share(vitality.cur,vitality.max)<i32::from(self.pack.battle_physics.pressed_stress_vitality_below)||self.cornered(actor) {self.change_gauge(actor,stress,r.nerve_pressed_strain,cause,true);}
            if matches!(TideBand::read(tide,r),TideBand::Routed) {self.change_gauge(actor,stress,r.nerve_routed_strain,cause,true);}
        }
        if let Some(morale)=self.pack.core.morale {
            if tide>0 {self.change_gauge(actor,morale,r.tempo_tide_drift,cause,true);}
            if self.cornered(actor)||self.discipline(actor) {let g=self.st.actors[actor].gauges[morale.index()];let floor=self.cornered_floor(actor);if g.cur<floor {self.change_gauge(actor,morale,floor-g.cur,cause,true);}if let Some(rage)=self.pack.core.rage {self.change_gauge(actor,rage,r.tempo_tide_drift,cause,true);}}
            self.nerve_rung(actor,cause);
        }
    }
    pub(crate) fn tempo_aftermath(&mut self) {
        if let Some((subject,cause,direction))=self.st.tempo.turn&&self.st.tempo.tide*i32::from(direction)>0 {self.st.social.push(SocialEvent {kind:SocialKind::TurnedFight,subject,object:None,cause});}
        if let Some((_,subject,object,cause))=self.st.tempo.largest_lift {self.st.social.push(SocialEvent {kind:SocialKind::Heartened,subject,object:Some(object),cause});}
        if let Some((subject,cause,_))=self.st.tempo.first_broken {self.st.social.push(SocialEvent {kind:SocialKind::LostHeartFirst,subject,object:None,cause});}
    }
}

#[cfg(test)]
mod first_blood_tests {
    use super::*;
    use crate::{decide::ActionIntent, pack::*, setup::*, TargetSpec};

    fn pack(witness_watch:i32)->BattlePack {
        BattlePack {
            rules:Rules {
                rate_min:1,rate_max:2000,upkeep_ticks:10,opening_ticks:10,recovery_floor:1,tempo_tide_bound:1000,
                tempo_first_blood:5,tempo_first_blood_personal_share:1500,
                tempo_telling_share:1001,tempo_witness_watch:witness_watch,
                tempo_company_deed_share:100,tempo_company_deed_cap:300,
                ..Default::default()
            },
            core:Core {vitality:GaugeId(0),morale:Some(GaugeId(1)),rate:StatId(0),wait:AbilityId(0),..Default::default()},
            stats:vec![StatDef {base:1000,min:1,max:2000,..Default::default()}],
            stat_order:vec![StatId(0)],
            gauges:vec![
                GaugeDef {max_base:1000,start:1000,..Default::default()},
                GaugeDef {max_base:1000,start:500,persistent:true,..Default::default()},
            ],
            bodies:vec![BodyPlanDef {parts:vec![PartDef {weight:1,integrity:1000,vital_share:1000,..Default::default()}],..Default::default()}],
            channels:vec![ChannelDef::default()],
            abilities:vec![
                AbilityDef {name:"wait".into(),intents:vec![IntentKind::Idle],target:TargetKind::Own,..Default::default()},
                AbilityDef {
                    name:"certain-cut".into(),intents:vec![IntentKind::Damage],target:TargetKind::Enemy,reach:Some(0),
                    effects:vec![Effect::Damage(DamageSpec {guard_damage:0,local_tissues:Vec::new(),local_tags:Vec::new(),on_contact:Vec::new(),on_guard:Vec::new(),on_miss:Vec::new(),power:Power::Fixed(10),scale:1000,channel:Some(ChannelId(0)),accuracy:1000,penetration:0,unavoidable:true,on_hit:Vec::new()})],
                    ..Default::default()
                },
            ],
            doctrines:vec![DoctrineDef::default()],
            species:vec![SpeciesDef {body:BodyPlanId(0),bulk:1000,gauges:vec![GaugeId(0),GaugeId(1)],abilities:vec![AbilityId(1)],..Default::default()}],
            ..Default::default()
        }
    }

    fn setup(count:usize)->Setup {
        Setup {
            seed:7,limits:Limits {max_events:100,max_ticks:100},arena:Arena {bands:1,..Default::default()},
            sides:(0..2).map(|side|SideSetup {id:SideId(side),objective:Objective::FirstBlood,orders:Vec::new()}).collect(),
            combatants:(0..count).map(|raw|CombatantSetup {initial_life:None,secondary_doctrine: None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
                order_scope:OrderScope::Side,orders:Vec::new(),company:None,
                id:ActorId(u16::try_from(raw).unwrap()),side:SideId(if raw==1 {1} else {0}),species:SpeciesId(0),body:BodyPlanId(0),
                attributes:Vec::new(),build:Default::default(),equipment:Vec::new(),consumables:Vec::new(),qualities:Vec::new(),injuries:Vec::new(),
                start_shares:Vec::new(),start_gauges:Vec::new(),start_statuses:Vec::new(),knowledge:Vec::new(),bonds:Vec::new(),nerve:None,
                doctrine:DoctrineId(0),placement:Placement {band:0,slot:0,..Default::default()},leader:false,retreat_below:0,potion_below:0,
            }).collect(),
            script:Vec::new(),opening:None,
        }
    }

    #[test]
    fn comeback_crosses_neutral_and_clamped_pressure_emits_nothing() {
        let pack=pack(0);let mut battle=Battle::new(&pack,&setup(2),Recorder::Log);let cause=battle.st.root;
        battle.st.tempo.tide=-25;let before=battle.log().events.len();battle.move_tide(25,ActorId(0),cause);assert_eq!(battle.st.tempo.turns,0);battle.move_tide(25,ActorId(0),cause);assert_eq!(battle.st.tempo.turns,1);assert_eq!(battle.log().events.len(),before+2);
        battle.st.tempo.tide=pack.rules.tempo_tide_bound;let before=battle.log().events.len();battle.move_tide(25,ActorId(0),cause);assert_eq!(battle.log().events.len(),before);
    }

    fn damage(battle:&mut Battle<'_>,actor:u16,target:u16,vitality:i32) {
        let cause=battle.st.root;
        battle.emit(EventKind::DamageApplied {
            target:ActorId(target),by:Some(ActorId(actor)),part:None,channel:ChannelId(0),amount:vitality,vitality,
        },Some(cause));
    }

    fn morale(battle:&Battle<'_>,actor:usize)->i32 {battle.st.actors[actor].gauges[1].cur}

    fn resolve_first_hit(witness_watch:i32,count:usize)->crate::setup::Outcome {
        let pack=pack(witness_watch);
        let mut battle=Battle::new(&pack,&setup(count),Recorder::Full);
        for _ in 0..128 {
            match battle.advance() {
                crate::Step::Done(outcome)=>return *outcome,
                crate::Step::Need(request)=> {
                    let (ability,targets)=if request.actor==ActorId(0) {
                        (AbilityId(1),TargetSpec::Actors(vec![ActorId(1)]))
                    } else {(AbilityId(0),TargetSpec::SelfOnly)};
                    battle.submit(request.actor,ActionIntent {instance:request.view.legal.iter().find(|legal|legal.ability==ability).unwrap().instance,generation:SourceGeneration(0),ability,targets,aim:None,stance:None}).unwrap();
                }
            }
        }
        panic!("first-blood fixture did not end: tick {}, {} events",battle.now(),battle.log().events.len());
    }

    fn outcome_morale(outcome:&crate::setup::Outcome,actor:ActorId)->i32 {
        outcome.carryover.iter().find(|carry|carry.actor==actor).unwrap().gauges.iter().find(|(gauge,_)|*gauge==GaugeId(1)).unwrap().1
    }

    // Exercise the scheduler, action resolver and event recorder: the first hit must
    // grant morale from the actual vitality loss that ends a first-blood contest.
    #[test]
    fn first_blood_from_the_first_engine_hit_rewards_the_striker() {
        let outcome=resolve_first_hit(1,2);
        let first_damage=outcome.log.events.iter().find(|event|matches!(event.kind,EventKind::DamageApplied {vitality,..} if vitality>0)).unwrap();
        assert!(matches!(first_damage.kind,EventKind::DamageApplied {by:Some(ActorId(0)),target:ActorId(1),..}));
        assert_eq!(outcome.tempo.first_blood_side,Some(SideId(0)));
        assert_eq!(outcome.results,vec![(SideId(0),SideResult::Won),(SideId(1),SideResult::Lost)]);
        assert_eq!(outcome.log.events.iter().filter(|event|matches!(event.kind,EventKind::Deed {kind:Deed::FirstBlood,..})).count(),1);
        assert_eq!(outcome_morale(&outcome,ActorId(0)),507,"shipped first-blood weight 5 × personal share 1500");
        assert_eq!(outcome_morale(&outcome,ActorId(1)),500,"the unwitnessed target is not granted a witness effect");
    }

    // First blood must lift its doer even when no other fighter can witness it.
    #[test]
    fn first_blood_rewards_its_doer_without_a_witness_and_only_once() {
        let pack=pack(1);
        let mut battle=Battle::new(&pack,&setup(2),Recorder::Full);
        let before=[morale(&battle,0),morale(&battle,1)];

        damage(&mut battle,0,1,0);
        assert!(!battle.st.tempo.blood,"a hit that costs no vitality is not first blood");
        assert_eq!([morale(&battle,0),morale(&battle,1)],before);

        damage(&mut battle,0,1,1);
        assert!(battle.st.tempo.blood);
        assert_eq!(battle.st.tempo.first_blood_side,Some(SideId(0)));
        assert_eq!(morale(&battle,0)-before[0],7,"authored weight 5 × personal share 1500, floored");
        assert_eq!(morale(&battle,1),before[1],"the unseen target receives no witness effect");

        damage(&mut battle,1,0,1);
        assert_eq!(battle.st.tempo.first_blood_side,Some(SideId(0)));
        assert_eq!(battle.st.log.events.iter().filter(|event|matches!(event.kind,EventKind::Deed {kind:Deed::FirstBlood,..})).count(),1);
    }

    // The witnessed target is daunted more than ordinary witnesses; a friendly witness
    // receives the ordinary first-blood weight plus the authored company share.
    #[test]
    fn first_blood_separates_striker_target_and_company_witness_morale() {
        let pack=pack(0);
        let mut battle=Battle::new(&pack,&setup(3),Recorder::Full);
        let before=[morale(&battle,0),morale(&battle,1),morale(&battle,2)];

        damage(&mut battle,0,1,1);

        assert_eq!(morale(&battle,0)-before[0],7);
        assert_eq!(before[1]-morale(&battle,1),7,"the bled target receives the personal daunt");
        assert_eq!(morale(&battle,2)-before[2],5,"the friendly witness receives the authored share");
    }
}

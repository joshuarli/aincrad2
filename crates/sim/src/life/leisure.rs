//! Nerve and leisure: what puts stress on a person and what eases it, the pastimes and
//! the days they are had on, and what a person comes to be known for by how they live.
use crate::tuning_trace::SkillLearningSource;

use crate::receipt::Receipt;
use a2_base::ids::*;
use a2_base::fixed::{mul_div,mul_div_wide, Permille};
use a2_base::{SimTime, Weather};
use a2_content::runtime::{DriftName, FactName, RelRuleName, TraitName};
use a2_content::stats::{ConditionSlot, Stat, StressCauseName};
use a2_content::{Content, DwellingFeature, ItemKind, LifestyleDef, LifestyleSource, LifestyleUnit, LocationKind, PastimeDef, PastimeGift, PastimeNeed, PastimeWant};
use a2_protocol::{Action, AtLeisure, Failure, LeisureStatus, LocalLeisure, OutingStatus, PastimeDone, PastimeOffer, Proposal, SheetTrait, Window};
use serde::{Deserialize, Serialize};
use crate::rng::{stream, RngTag};
use crate::state::{BreakReason, CPhase, Commitment, Duty, EventKind, FactKey, Belief, Obligation, OStatus, Player, Source};
use crate::World;
pub(crate) use a2_model::reckon::{enjoyment, freshness, Occasion, eases, shared};

/// How many pastimes a person remembers having had. Freshness is read from these, so the
/// bound is on how far back a repeat can be felt, whatever the pack's window.
pub const RECENT_PASTIMES:usize=6;
/// The highest level a lifestyle trait reaches, as any trait's.
const TOP_LEVEL:u8=5;

/// A pastime had on a day.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Had { pub pastime:PastimeId, pub day:u32 }
/// How far a person is toward a lifestyle trait: the rule, by its place in the pack's
/// table; what the rule counts (minutes where it counts hours); the days the thing was
/// done on; and the last of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Earning { pub rule:u8, pub days:u8, pub count:u16, pub last_day:u32 }

/// What weighs on a person and the leisure and mourning they carry through their days.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Nerve {pub stress:u16,pub leisure:Leisure,pub course:super::nerve::Course}

/// What a person's leisure has been.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Leisure {
    /// The lifestyle traits held and their levels, ascending by trait. They modify stats
    /// as the traits of a sheet do, and are no part of it.
    pub lifestyle:Vec<(TraitId,u8)>,
    /// The last pastimes had, oldest first, at most [`RECENT_PASTIMES`].
    pub recent:Vec<Had>,
    /// Ascending by rule, one entry for each rule ever counted toward.
    pub earning:Vec<Earning>,
    /// Which pastime was last finished, where and when: how someone finishing the same
    /// thing a moment later knows they had company.
    pub last:Option<(PastimeId,LocationId,SimTime)>,
    /// The last day a pastime was had in company, and with whom.
    pub company:Option<(u32,PlayerId)>,
    /// A day and the minutes of leisure taken on it.
    pub minutes:(u32,u16),
    /// The day a broken nerve keeps them in town until, and the day they mourn until; a
    /// day already past (as day 0 always is) is neither.
    pub withdrawn_until:u32, pub mourning_until:u32,
    /// An outing both came to and have yet to have: the pastime, who with, and until when.
    pub outing:Option<(PastimeId,PlayerId,SimTime)>,
    /// The day they last asked someone out or to a bout.
    pub asked_day:Option<u32>,
    /// The days begun alive, and those of them begun with nerve shaken.
    pub days:u16, pub shaken_days:u16,
}
impl Leisure {
    pub(crate) fn backing(&self)->u64 {
        let Leisure {lifestyle,recent,earning,last:_,company:_,minutes:_,withdrawn_until:_,mourning_until:_,outing:_,asked_day:_,days:_,shaken_days:_}=self;
        crate::memory::vec_backing(lifestyle)+crate::memory::vec_backing(recent)+crate::memory::vec_backing(earning)
    }
    /// The level a lifestyle trait is held at, 0 for one not held.
    pub fn level(&self,kind:TraitId)->u8 {self.lifestyle.binary_search_by_key(&kind,|held|held.0).map_or(0,|at|self.lifestyle[at].1)}
    /// The pastimes this person returns to, ascending, with the days each was had on and
    /// the last of them. Days are known as far as a way of life counts them, which in a
    /// pack where every pastime has its regular is all of them.
    pub fn returns_to(&self,content:&Content)->Vec<(PastimeId,u8,u32)> {
        let from=content.leisure.returns_days;
        let mut had:Vec<(PastimeId,u8,u32)>=self.earning.iter().filter_map(|entry|match content.lifestyles[usize::from(entry.rule)].source {
            LifestyleSource::Pastime(pastime) if from>0&&entry.days>=from=>Some((pastime,entry.days,entry.last_day)),
            _=>None,
        }).collect();
        had.sort_by_key(|&(pastime,days,last)|(pastime,std::cmp::Reverse(days),last));had.dedup_by_key(|entry|entry.0);
        had
    }
    /// The one of them had on most days; between equals, the first in the pack.
    pub fn favourite(&self,content:&Content)->Option<(PastimeId,u8,u32)> {
        self.returns_to(content).into_iter().max_by_key(|&(pastime,days,_)|(days,std::cmp::Reverse(pastime)))
    }
}
/// The weather a world begins under, until a day draws its own.
pub(crate) const FIRST_WEATHER:Weather=Weather::Clear;

/// What a rule has counted when a level is reached: its unit is hours and it counts minutes.
fn threshold(rule:&LifestyleDef,level:u8)->u32 {
    let whole=u32::from(rule.first)+u32::from(rule.each)*u32::from(level.saturating_sub(1));
    if rule.unit==LifestyleUnit::Hours {whole*60} else {whole}
}
/// The level a count has reached under a rule.
fn level_reached(rule:&LifestyleDef,count:u16)->u8 {(1..=TOP_LEVEL).rev().find(|level|u32::from(count)>=threshold(rule,*level)).unwrap_or(0)}

/// Puts the words a chronicle kind of leisure asks for into its text: the trait, pastime
/// or feast day the event's value names.
pub fn leisure_words(content:&Content,text:&mut String,value:i32) {
    let at=usize::try_from(value).ok();
    for (token,word) in [("{trait}",at.and_then(|at|content.traits.get(at)).map(|def|def.title.as_str())),("{pastime}",at.and_then(|at|content.pastimes.get(at)).map(|def|def.title.as_str())),("{feast}",at.and_then(|at|content.feast_days.get(at)).map(|def|def.title.as_str()))] {
        if text.contains(token) {*text=text.replace(token,word.unwrap_or_else(||panic!("a chronicle event's value names no {token}")));}
    }
}

/// Where a person would have a pastime: what it costs them there and how comfortable it is.
struct Place {fee:u32,comfort:u8}

impl World {
    pub(crate) fn observe_leisure(&self,player:&Player)->LeisureStatus {
        let (leisure,today)=(&player.nerve.leisure,self.time.day());
        LeisureStatus {lifestyle:leisure.lifestyle.iter().map(|&(kind,level)|SheetTrait {kind,level}).collect(),recent:leisure.recent.iter().map(|had|PastimeDone {pastime:had.pastime,day:had.day}).collect(),
            minutes_today:if leisure.minutes.0==today {leisure.minutes.1} else {0},withdrawn_until:Some(leisure.withdrawn_until).filter(|until|*until>today),mourning_until:Some(leisure.mourning_until).filter(|until|*until>today),
            outing:leisure.outing.filter(|(_,_,until)|*until>self.time).map(|(pastime,with,until)|OutingStatus {pastime,with,until}),asked_day:leisure.asked_day}
    }
    /// What leisure finds where someone stands: the pastimes they could begin now, and who is at one.
    pub(crate) fn observe_leisure_here(&self,player:&Player)->LocalLeisure {
        if !player.is_alive()||self.content.pastimes.is_empty() {return LocalLeisure::default();}
        let here=player.body.location;
        let (mut withdrawn,mut at_leisure)=(Vec::new(),Vec::new());
        for other in player.relations.iter().map(|edge|&self.players[edge.to.index()]).filter(|other|other.id!=player.id&&other.is_alive()&&other.body.location==here) {
            if self.withdrawn(other) {withdrawn.push(other.id);}
            if let Some(pastime)=other.activity.as_ref().and_then(|activity|self.pastime_of(&activity.action)) {at_leisure.push(AtLeisure {player:other.id,pastime});}
        }
        LocalLeisure {cook_off:self.observe_cook_off(player.id),withdrawn,at_leisure,market_day:self.is_market_day(here),feast:self.content.feast_on(self.time.day()).map(|feast|feast.id),
            pastimes:self.content.pastimes.iter().filter_map(|pastime|{self.pastime_hour(player,pastime).ok()?;let place=self.pastime_place(player,pastime).ok()?;Some(PastimeOffer {pastime:pastime.id,fee:place.fee,comfort:place.comfort})}).collect()}
    }
    /// The pastime an action is: the one had by `relax`, and the one that needs a water for a line worked with `fish`.
    fn pastime_of(&self,action:&Action)->Option<PastimeId> {
        match action {
            Action::Relax {pastime,..}=>Some(*pastime),
            Action::Fish {..}=>self.content.pastimes.iter().find(|pastime|pastime.needs==Some(PastimeNeed::Water)).map(|pastime|pastime.id),
            _=>None,
        }
    }
    /// Whether someone's nerve has broken and still keeps them to themselves.
    pub(crate) fn withdrawn(&self,player:&Player)->bool {player.nerve.leisure.withdrawn_until>self.time.day()}

    // ── The day ──────────────────────────────────────────────────────────────

    pub(crate) fn day_leisure(&mut self) {
        let day=self.time.day();
        if self.weather_day.is_some_and(|previous|previous<day) {self.weather_history[1]=self.weather_history[0];self.weather_history[0]=Some(self.weather);}
        self.weather_day=Some(day);
        self.weather=self.drawn_weather();
        self.sync_encounter_weather();
        let content=self.content.clone();
        let rules=&content.leisure;
        let today=self.time.day();
        self.read_what_happened();
        let shaken_at=self.battle.bridge.as_ref().map(|bridge|bridge.stress_shaken);
        let feast=today.checked_sub(1).and_then(|yesterday|content.feast_on(yesterday).map(|feast|(yesterday,feast.id)));
        let week_begins=self.week_begins();
        let longing=content.runtime.trait_kind(TraitName::Longing);
        for raw in 0..self.players.len() {
            if !self.players[raw].is_alive() {continue;}
            let id=self.players[raw].id;
            let shaken=if content.nerve.levels.len()==5 {self.nerve_level(id)>=3} else {shaken_at.is_some_and(|base|i32::from(self.players[raw].nerve.stress)>=self.stat(id,Stat::ShakenAt,base))};
            let here=content.locations[self.players[raw].body.location.index()].kind;
            let player=&mut self.players[raw];
            player.nerve.leisure.days=player.nerve.leisure.days.saturating_add(1);
            if shaken {player.nerve.leisure.shaken_days=player.nerve.leisure.shaken_days.saturating_add(1);}
            // A clear day is felt by whoever is out under it as it begins.
            let clear=self.weather==Weather::Clear&&here==LocationKind::Field;
            let held:Vec<ConditionId>=player.conditions.iter().map(|held|held.kind).collect();
            if clear {self.ease_nerve_from(id,rules.clear_eases,self.cause_named("clear-day"));}
            for &(condition,cause) in &rules.daily {if held.contains(&condition) {self.strain_by(id,cause,i64::from(rules.strain_of(cause)));}}
            if held.iter().any(|kind|content.habits.iter().any(|habit|habit.without==*kind)) {self.strain(id,StressCauseName::Craving);}
            if let (Some(homesick),Some(longing))=(&rules.homesick,longing)&&homesick.every_days>0&&today>0&&today>=u32::from(homesick.first_day)&&(today-u32::from(homesick.first_day)).is_multiple_of(u32::from(homesick.every_days))
                &&self.players[raw].traits.get(&longing).is_some_and(|value|i32::from(value.get())>=i32::from(homesick.from)) {
                self.strain(id,StressCauseName::Homesick);
                if self.mood_is_free(id,homesick.condition) {self.apply_condition(id,homesick.condition,1);}
            }
            if let Some((yesterday,feast))=feast {self.feast_kept(id,yesterday,feast);}
            // A roof of one's own, and people under it, make this world more of a home.
            if week_begins&&let Some(dwelling)=self.players[raw].home.dwelling {
                self.apply_drift(id,DriftName::Housed);
                if self.dwellings[dwelling.index()].tenants.len()>1 {self.apply_drift(id,DriftName::Household);}
            }
            self.daily_nerve(id);
            self.fade_lifestyles(id);
            self.nerve_day(id);
        }
    }
    pub(crate) fn spawn_leisure(&mut self,_player:PlayerId) {}

    /// One draw a day from the floor's shares. A pack that says nothing of its weather keeps the sky it has.
    fn drawn_weather(&self)->Weather {self.weather_of_day(self.time.day()).unwrap_or(self.weather)}
    /// The sky of a day of the run: one draw from the first floor's shares, keyed by the day,
    /// so that any day's weather can be told again from the seed. None in a pack that says
    /// nothing of its weather.
    pub fn weather_of_day(&self,day:u32)->Option<Weather> {
        let life=self.content.floor_lives.first()?;
        let total:u32=life.weather.iter().map(|(_,share)|u32::from(*share)).sum();
        if total==0 {return None;}
        let roll=stream(self.seed,RngTag::Weather,u64::from(day),u64::from(life.floor)).range(0,total);
        let mut reached=0;
        Some(life.weather.iter().find(|(_,share)|{reached+=u32::from(*share);roll<reached}).map(|(kind,_)|*kind).expect("a roll below the whole falls in a share"))
    }
    /// Whether today is market day in a town: the day of the week its square fills.
    pub fn is_market_day(&self,location:LocationId)->bool {self.content.town(location).and_then(|town|town.market_day).is_some_and(|day|self.time.day()%7==u32::from(day))}
    /// Today's weather, the same everywhere.
    pub fn weather(&self)->Weather {self.weather}

    // ── Stress in ────────────────────────────────────────────────────────────

    /// Says that something put stress on someone. Every part of the world says so here
    /// and nowhere else: the cause's authored amount, scaled by how hard things land on
    /// this person and how hard this cause does.
    pub fn strain(&mut self,player:PlayerId,cause:StressCauseName) {match self.content.stress_cause(cause) {Some(cause)=>self.strain_by(player,cause,i64::from(self.content.leisure.strain_of(cause))),None if self.content.nerve.levels.is_empty()=>{},None=>panic!("missing authored stress cause {}",cause.name())}}
    pub(crate) fn strain_by(&mut self,player:PlayerId,cause:StressCauseId,amount:i64) {self.strain_by_caused(player,cause,amount,None);}
    pub(crate) fn strain_by_caused(&mut self,player:PlayerId,cause:StressCauseId,amount:i64,event:Option<EventId>) {
        if self.delivers_later(player) {self.defer_effect(crate::company_effects::Effect::Strain {person:player,cause,amount,event});return;}
        if amount<=0||!self.players[player.index()].is_alive() {return;}
        // Each personal share rounds before the next; the stress cap follows both stages.
        let felt=mul_div_wide(amount,self.rate(player,Stat::StressGain),1000);
        let felt=mul_div_wide(felt,self.rate(player,Stat::StressGainFrom(cause)),1000);
        self.strain_felt_caused(player,cause,felt,event);
    }
    // Continuous sources carry their fractional gain before supplying whole felt
    // points here. Fight ledgers already applied their own crossings in the engine.
    pub(crate) fn strain_felt_caused(&mut self,player:PlayerId,cause:StressCauseId,felt:i64,event:Option<EventId>) {
        if felt<=0||!self.players[player.index()].is_alive() {return;}
        if self.nerve_mark(player,a2_content::NerveEffect::Cold)&&matches!(self.content.stress_causes[cause.index()].name.as_str(),"friend-died"|"saw-death") {return;}
        if self.encounter_felt_stress(player,i32::try_from(felt.min(i64::from(u16::MAX))).expect("felt stress fits the world gauge domain"),Some(cause),event) {return;}
        let top=i64::from(self.stress_top());
        if self.players[player.index()].nerve.course.reprieve_until>self.time {return;}
        let before=self.players[player.index()].nerve.stress;
        let stress=&mut self.players[player.index()].nerve.stress;
        *stress=u16::try_from((i64::from(*stress)+felt).min(top.max(i64::from(*stress)))).expect("stress fits");
        self.nerve_changed_caused(player,before,Some(cause),event);
        self.settle_nerve(player);
    }
    /// The top of the scale stress is kept on: the fight rules' own where there are any,
    /// and otherwise the level at which a nerve breaks.
    fn stress_top(&self)->u16 {
        if self.content.nerve.levels.len()==5 {return 100;}
        match self.battle.core.stress {
            Some(gauge)=>u16::try_from(self.battle.gauges[gauge.index()].max_base.max(0)).expect("a stress scale fits"),
            None=>self.content.leisure.broken.as_ref().map_or(u16::MAX,|broken|broken.at),
        }
    }
    /// Whether the day's fade passes this person by: they mourn, or want something they depend on.
    pub(crate) fn stress_held(&self,id:PlayerId)->bool {
        let (player,today)=(&self.players[id.index()],self.time.day());
        self.violence_holds_stress(id)||today<player.nerve.leisure.mourning_until||player.habits.iter().any(|known|{
            let habit=&self.content.habits[known.kind.index()];
            let dry=today.saturating_sub(known.last_use_day);
            known.level.saturating_sub(habit.fade_per_day)>=habit.dependence_at&&dry>=self.content.world_physics.withdrawal_hold_after_days&&dry<u32::from(habit.dry_days_to_clear)
        })
    }
    /// Whether a promise to be somewhere found this person there when its time ran out.
    fn came(&self,commitment:CommitmentId,who:PlayerId)->bool {self.standing.commitments.get(commitment.index()).expect("commitment ID is valid").location==Some(self.players[who.index()].body.location)}
    /// Someone's word was broken: it weighs on whoever broke it and on whoever kept
    /// theirs, and a plan to spend time together that came to nothing is told as that.
    /// Nothing weighs on someone who came and was failed along with the one who did not,
    /// nor on someone who was let down by a person they did not wait for.
    pub(crate) fn word_broken(&mut self,commitment:CommitmentId,by:PlayerId,others:&[PlayerId],reason:&BreakReason) {
        if matches!(reason,BreakReason::InsufficientCol|BreakReason::GoodsUnavailable) {return;}
        let absent=*reason==BreakReason::NoShow;
        if absent&&self.came(commitment,by) {return;}
        let (pastime,location)=match &self.standing.commitments.get(commitment.index()).expect("commitment ID is valid") {
            Commitment {proposal:Proposal::Outing {pastime,at,..},..}=>(*pastime,*at),
            Commitment {proposal:Proposal::Spar {at,..},..}=>match self.content.pastimes.iter().find(|pastime|pastime.needs==Some(PastimeNeed::Partner)) {Some(bout)=>(bout.id,*at),None=>return},
            _=>return,
        };
        let mut actors=vec![by];actors.extend(others.iter().copied().take(1));
        let evidence=self.absence_evidence(by);
        self.record_with_evidence({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::OutingBroken {absentee:receipt_actors.next().expect("receipt requires absentee"),waiter:receipt_actors.next(),outing:commitment,pastime};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location,evidence,None);
    }
    pub(crate) fn known_loss(&mut self,id:PlayerId,dead:PlayerId) {
        if self.delivers_later(id) {self.defer_effect(crate::company_effects::Effect::KnownLoss {person:id,dead});return;}
        let content=self.content.clone();let Some(grief)=&content.leisure.grief else {return;};
        let player=&self.players[id.index()];
        if !player.is_alive()||player.nerve.course.losses.iter().any(|loss|loss.deceased==dead) {return;}
        let Some(tie)=player.relations.iter().find(|tie|tie.to==dead&&tie.dead&&tie.affinity.get()>=grief.from) else {return;};
        let warmth=i64::from(tie.affinity.get());
        let base=i64::from(content.stress_cause(StressCauseName::FriendDied).map_or(0,|cause|content.leisure.strain_of(cause)));
        let amount=base+mul_div((i64::from(grief.warmest)-base).max(0),warmth-i64::from(grief.from),(1000-i64::from(grief.from)).max(1));
        let until=self.time.day()+u32::from(grief.days)+1;
        let (place,causes)=(player.body.location,self.death_reason(dead).into_iter().collect());
        let event=self.record_with_causes(Receipt::Grief {mourner:id,deceased:dead,stress:i32::try_from(amount).expect("a grief fits")},place,Some(Vec::new()),causes,None);
        let course=&mut self.players[id.index()].nerve.course;
        // Eight exact loss identities; older burden is explicitly anonymous.
        if course.losses.len()==8 {let at=course.losses.iter().enumerate().min_by_key(|(_,loss)|(loss.acute_until,loss.learned,loss.deceased)).unwrap().0;let old=course.losses.remove(at);course.background_loss_until=course.background_loss_until.max(old.acute_until);}
        course.losses.push(a2_protocol::LossStatus {deceased:dead,learned:self.time,event,bond:i16::try_from(warmth).expect("bond fits"),acute_until:until,supported:None});
        self.players[id.index()].nerve.leisure.mourning_until=self.players[id.index()].nerve.leisure.mourning_until.max(until);
        if !self.withdrawn(&self.players[id.index()]) {self.apply_condition(id,grief.condition,1);}
        self.apply_drift(id,DriftName::Bereaved);
    }

    // ── Stress out, and what it does ─────────────────────────────────────────

    /// Whether a mood may be put on someone without pushing out another they hold.
    fn mood_is_free(&self,id:PlayerId,mood:ConditionId)->bool {
        self.players[id.index()].conditions.iter().all(|held|held.kind==mood||self.content.conditions[held.kind.index()].slot!=Some(ConditionSlot::Mood))
    }
    /// What stress has come to for someone, as soon as it has: at the top a nerve breaks,
    /// and they keep to town for some days; short of that they are worn down.
    pub(crate) fn settle_nerve(&mut self,id:PlayerId) {
        let content=self.content.clone();
        let (rules,today,stress)=(&content.leisure,self.time.day(),self.players[id.index()].nerve.stress);
        let withdrawn=self.withdrawn(&self.players[id.index()]);
        let worn_at=if content.nerve.levels.len()==5 {Some(self.nerve_threshold(id,3))} else {rules.worn_down.as_ref().map(|row|row.at)};
        let broken_at=if content.nerve.levels.len()==5 {Some(self.nerve_threshold(id,4))} else {rules.broken.as_ref().map(|row|row.at)};
        if !content.nerve.levels.is_empty()&&let Some(worn)=&rules.worn_down&&stress<worn_at.expect("worn threshold") {self.lift_condition(id,worn.condition);}
        if let Some(broken)=&rules.broken&&stress>=broken_at.expect("broken threshold")&&!withdrawn {
            self.players[id.index()].nerve.leisure.withdrawn_until=today+u32::from(broken.days)+1;
            self.apply_condition(id,broken.condition,1);
            if !content.nerve.levels.is_empty() {self.break_nerve_duties(id);}
            if rules.broken.is_some()&&content.nerve.levels.is_empty() {self.record(Receipt::NerveBroken {sufferer:id,stress:i32::from(stress)},self.players[id.index()].body.location);}
        } else if let Some(worn)=&rules.worn_down&&stress>=worn_at.expect("worn threshold")&&!withdrawn&&today>=self.players[id.index()].nerve.leisure.mourning_until&&!self.holds(id,worn.condition) {
            self.apply_condition(id,worn.condition,1);
        }
    }
    /// What a new day finds of someone's nerve. A broken one mends when its days are done
    /// and stress has come down from the top; until then it shows each morning. Mourning
    /// shows each morning too, unless something has lifted the mood. Whoever is easy in
    /// themselves, fed, rested and lately pleased is in good spirits.
    fn nerve_day(&mut self,id:PlayerId) {
        let content=self.content.clone();
        let (rules,today)=(&content.leisure,self.time.day());
        let leisure=&self.players[id.index()].nerve.leisure;
        let (withdrawn_until,mourning)=(leisure.withdrawn_until,today<leisure.mourning_until);
        if let Some(broken)=&rules.broken&&withdrawn_until>0 {
            if today<withdrawn_until {self.apply_condition(id,broken.condition,1);return;}
            if self.players[id.index()].nerve.stress>=if content.nerve.levels.len()==5 {self.nerve_threshold(id,4)} else {broken.at} {
                // Still at the top: the days begin again, and nothing new is told of it.
                self.players[id.index()].nerve.leisure.withdrawn_until=today+u32::from(broken.days)+1;self.apply_condition(id,broken.condition,1);return;
            }
            self.players[id.index()].nerve.leisure.withdrawn_until=0;
            self.record(Receipt::NerveMended {sufferer:id,stress:i32::from(self.players[id.index()].nerve.stress)},self.players[id.index()].body.location);
        }
        self.settle_nerve(id);
        if self.withdrawn(&self.players[id.index()]) {return;}
        if let Some(grief)=&rules.grief&&mourning {if self.mood_is_free(id,grief.condition) {self.apply_condition(id,grief.condition,1);}return;}
        self.cheer(id);
    }
    /// Puts someone in good spirits if they are easy in themselves, fed, rested and were
    /// pleased within the day, and no other mood has hold of them.
    fn cheer(&mut self,id:PlayerId) {
        let content=self.content.clone();
        let (rules,today,player)=(&content.leisure,self.time.day(),&self.players[id.index()]);
        let Some(good)=&rules.good_spirits else {return;};
        let pleased=player.nerve.leisure.recent.last().is_some_and(|had|had.day+1>=today);
        let wanting=player.conditions.iter().any(|held|rules.unfed.contains(&held.kind)||rules.unrested.contains(&held.kind));
        if player.nerve.stress<good.at&&pleased&&!wanting&&player.body.fatigue<content.tuning.fatigue_penalty_at&&today>=player.nerve.leisure.mourning_until&&self.mood_is_free(id,good.condition) {self.apply_condition(id,good.condition,1);}
    }

    // ── Pastimes ─────────────────────────────────────────────────────────────

    fn knows_vista(&self,player:&Player,location:LocationId)->bool {
        let Some(kind)=self.content.runtime.fact(FactName::Vista) else {return false;};
        player.beliefs.binary_search_by_key(&FactKey {kind,a:u32::from(location.0),b:0},|belief|belief.key).is_ok_and(|at|player.beliefs[at].value==1)
    }
    /// Where someone would have a pastime, if what it needs is where they stand and they
    /// are of an age for it. What is had at home is had in one's own, and asks of that
    /// home whatever feature the pastime needs; anything else a home has saves the fee,
    /// and failing that a town's own will do.
    fn pastime_place(&self,player:&Player,pastime:&PastimeDef)->Result<Place,Failure> {
        let (content,here)=(&self.content,player.body.location);
        let taste=content.taste(pastime.id);
        if taste.is_some_and(|taste|player.sheet.age<taste.min_age) {return Err(Failure::NotAllowedHere);}
        let wants=taste.map_or(&[][..],|taste|&taste.wants);
        let town=content.town(here);
        let home=player.home.dwelling.map(|dwelling|&content.dwellings[dwelling.index()]).filter(|dwelling|dwelling.location==here);
        let at_home=wants.contains(&PastimeWant::Home);
        if at_home&&home.is_none() {return Err(Failure::NotAllowedHere);}
        let own=||Place {fee:0,comfort:self.home_comfort(player.id)};
        let public=|charge:u32|Place {fee:charge.max(u32::from(pastime.fee)),comfort:content.leisure.town_comfort};
        let open=Place {fee:u32::from(pastime.fee),comfort:0};
        let place=match pastime.needs {
            None=>if at_home {own()} else {open},
            Some(PastimeNeed::Tavern)=>{town.ok_or(Failure::NotAllowedHere)?;public(0)},
            Some(PastimeNeed::Feature(feature))=>if home.is_some_and(|dwelling|dwelling.features.contains(&feature))||feature==DwellingFeature::Bath&&self.guild_work_effect(player.id,a2_protocol::GuildWork::Bathhouse)>0 {own()} else {
                let town=town.filter(|_|!at_home).ok_or(Failure::NotAllowedHere)?;
                public(match feature {DwellingFeature::Bath=>u32::from(town.bathhouse_fee.ok_or(Failure::NotAllowedHere)?),DwellingFeature::Kitchen=>u32::from(town.kitchen_fee),_=>return Err(Failure::NotAllowedHere)})
            },
            // A line is worked with `fish`, which is this pastime had and gives the catch besides.
            Some(PastimeNeed::Water)=>return Err(Failure::NotAllowedHere),
            Some(PastimeNeed::Vista)=>if content.vistas.iter().any(|vista|vista.location==here)&&self.knows_vista(player,here) {open} else {return Err(Failure::NotAllowedHere);},
            // A bout is proposed to someone and fought when both have come.
            Some(PastimeNeed::Partner)=>return Err(Failure::NotAllowedHere),
            // Held at a tavern's session as its house event, and had by sitting in on it.
            Some(PastimeNeed::HouseEvent)=>return Err(Failure::NotAllowedHere),
        };
        for want in wants {
            match want {
                PastimeWant::Field=>{let field=&content.locations[here.index()];if field.kind!=LocationKind::Field||field.level_max>u16::from(player.body.level) {return Err(Failure::NotAllowedHere);}},
                PastimeWant::Book=>if !player.inventory.keys().any(|kind|content.items[kind.index()].kind==ItemKind::Book)&&!player.unique_items.iter().any(|item|matches!(content.items[self.items[item.index()].kind.index()].kind,ItemKind::Book|ItemKind::Guide)) {return Err(Failure::MissingItems);},
                PastimeWant::Home|PastimeWant::Daylight|PastimeWant::MarketDay=>{},
            }
        }
        Ok(place)
    }
    /// Whether this is an hour a pastime can be begun at.
    fn pastime_hour(&self,player:&Player,pastime:&PastimeDef)->Result<(),Failure> {
        let (from,to)=self.content.leisure.daylight;
        let minute=self.time.minute_of_day();
        for want in self.content.taste(pastime.id).map_or(&[][..],|taste|&taste.wants) {
            let met=match want {PastimeWant::Daylight=>minute>=u32::from(from)&&minute<u32::from(to),PastimeWant::MarketDay=>self.is_market_day(player.body.location),PastimeWant::Home|PastimeWant::Field|PastimeWant::Book=>true};
            if !met {return Err(Failure::NotAllowedHere);}
        }
        Ok(())
    }
    /// Checks that `id` can begin the pastime now and says how many minutes it takes.
    pub(crate) fn start_relax(&self,id:PlayerId,pastime:PastimeId,hours:u8)->Result<u32,Failure> {
        let (player,pastime)=(&self.players[id.index()],self.content.pastimes.get(pastime.index()).ok_or(Failure::InvalidParams)?);
        if hours==0 {return Err(Failure::InvalidParams);}
        self.pastime_hour(player,pastime)?;
        if player.wallet<self.pastime_place(player,pastime)?.fee {return Err(Failure::InsufficientCol);}
        Ok(u32::from(hours)*60)
    }
    /// The time has been spent: the fee is paid, stress eases by what the hours were worth
    /// to this person here and today, and the pastime leaves what it leaves.
    pub(crate) fn complete_relax(&mut self,id:PlayerId,pastime:PastimeId,minutes:u32)->Result<(),Failure> {
        let content=self.content.clone();
        let def=content.pastimes.get(pastime.index()).ok_or(Failure::InvalidParams)?;
        let place=self.pastime_place(&self.players[id.index()],def)?;
        if self.players[id.index()].wallet<place.fee {return Err(Failure::InsufficientCol);}
        self.players[id.index()].wallet-=place.fee;self.money_sinks+=u64::from(place.fee);self.ledger.money_sink(crate::ledger::MoneySink::Pastime,u64::from(place.fee));self.ledger.service(crate::ledger::Service::Pastime,u64::from(place.fee));
        let with=if shared(def) {self.company_at(id,pastime,SimTime(self.time.0.saturating_sub(minutes)))} else {None};
        self.had(id,def,minutes,place.comfort,with,true);
        Ok(())
    }
    /// Someone warm to `id` who is at the same pastime in the same place, or has finished
    /// it there since `since`: the first by id.
    pub(in crate::life) fn company_at(&self,id:PlayerId,pastime:PastimeId,since:SimTime)->Option<PlayerId> {
        let (me,from)=(&self.players[id.index()],self.content.leisure.company_from);
        me.relations.iter().filter(|tie|tie.friend||tie.affinity.get()>=from).map(|tie|&self.players[tie.to.index()]).find(|other|other.is_alive()&&other.body.location==me.body.location
            &&(other.activity.as_ref().and_then(|activity|self.pastime_of(&activity.action))==Some(pastime)||other.nerve.leisure.last.is_some_and(|(theirs,at,ended)|theirs==pastime&&at==me.body.location&&ended>=since))).map(|other|other.id)
    }
    /// How much `id` enjoys a pastime, permille of the ordinary.
    pub fn enjoys(&self,id:PlayerId,pastime:&PastimeDef)->i64 {
        let player=&self.players[id.index()];
        enjoyment(&self.content,pastime,|kind|player.sheet.traits.iter().chain(&player.nerve.leisure.lifestyle).find(|held|held.0==kind).map_or(0,|held|held.1),|axis|player.traits.get(&axis).copied(),|stat,base|self.stat(id,stat,base))
    }
    /// Someone has had `minutes` of a pastime: stress eases, the pastime leaves its
    /// condition and gives what it also gives, and it is remembered and counted. With
    /// `at_leisure` unset the time was spent through a verb that is the pastime's own (a
    /// line in the water): that verb gives what the pastime gives, and the time may have
    /// been a day's work, so it is no part of the leisure the day holds.
    pub(in crate::life) fn had(&mut self,id:PlayerId,pastime:&PastimeDef,minutes:u32,comfort:u8,with:Option<PlayerId>,at_leisure:bool) {
        let content=self.content.clone();
        let (rules,today,taste)=(&content.leisure,self.time.day(),content.taste(pastime.id));
        let fresh=freshness(rules,self.players[id.index()].nerve.leisure.recent.iter().map(|had|(had.pastime,had.day)),pastime.id,today);
        let feast=taste.is_some_and(|taste|taste.feast)&&content.feast_on(today).is_some();
        let eased=mul_div(eases(rules,pastime,minutes,&Occasion {enjoys:self.enjoys(id,pastime),fresh,company:with.is_some(),comfort,feast}),1,1000);
        let here=self.players[id.index()].body.location;
        let drinking=matches!(pastime.also_gives,Some(PastimeGift::Habit(_)))&&pastime.needs==Some(PastimeNeed::Tavern);
        let eased=if drinking&&self.nerve_level(id)==5 {0} else {u16::try_from(eased.max(0)).expect("ease fits")};
        self.ease_nerve_from(id,eased,self.cause_named(if drinking {"drink"} else {pastime.name.as_str()}));
        if drinking {self.players[id.index()].nerve.course.drink_return=self.players[id.index()].nerve.course.drink_return.saturating_add(u16::try_from(mul_div(i64::from(eased),i64::from(content.nerve.drink_return),1000)).expect("drink return fits"));}
        if pastime.needs==Some(PastimeNeed::Feature(DwellingFeature::Bath))&&self.players[id.index()].nerve.course.bathed_day!=Some(today) {let today_strain:i64=self.players[id.index()].nerve.course.recent.iter().filter(|line|line.minute/1440==today&&line.change>0).map(|line|i64::from(line.change)).sum();let wash=u16::try_from(mul_div(today_strain,i64::from(content.nerve.bath_share),1000)).expect("bath wash fits");self.ease_nerve_from(id,wash,self.cause_named("bath"));self.players[id.index()].nerve.course.bathed_day=Some(today);}
        let player=&mut self.players[id.index()];
        let leisure=&mut player.nerve.leisure;
        if leisure.recent.len()>=RECENT_PASTIMES {leisure.recent.remove(0);}
        leisure.recent.push(Had {pastime:pastime.id,day:today});
        leisure.last=Some((pastime.id,here,self.time));
        if at_leisure {
            let already=if leisure.minutes.0==today {leisure.minutes.1} else {0};
            leisure.minutes=(today,already.saturating_add(u16::try_from(minutes).unwrap_or(u16::MAX)));
        }
        if let Some(with)=with {leisure.company=Some((today,with));}
        if leisure.outing.is_some_and(|(planned,..)|planned==pastime.id) {leisure.outing=None;}
        // Good spirits are for whoever is easy in themselves, which is asked below; and
        // nothing had lifts a mood that mourning or a broken nerve has put on someone.
        let held_mood=self.withdrawn(&self.players[id.index()])||today<self.players[id.index()].nerve.leisure.mourning_until;
        if let Some(left)=pastime.leaves&&rules.good_spirits.as_ref().is_none_or(|good|good.condition!=left)&&!(held_mood&&content.conditions[left.index()].slot==Some(ConditionSlot::Mood)) {self.apply_condition(id,left,1);}
        match pastime.also_gives.filter(|_|at_leisure) {
            Some(PastimeGift::Skill(skill))=>self.grow_skill_id(id,skill,u16::try_from(mul_div(i64::from(rules.practice_per_hour),i64::from(minutes),60)).expect("practice fits"),SkillLearningSource::Pastime,Some(minutes)),
            Some(PastimeGift::Habit(habit))=>self.use_habit(id,habit),
            None=>{},
        }
        if taste.is_some_and(|taste|taste.rests) {
            let rested=mul_div(i64::from(minutes)*i64::from(content.tuning.rest_fatigue_per_hour),self.rate(id,Stat::RestRate),60_000);
            let body=&mut self.players[id.index()].body;
            body.fatigue=u16::try_from((i64::from(body.fatigue)-rested).max(0)).expect("fatigue fits");
        }
        self.count_pastime(id,pastime.id,minutes);
        self.cheer(id);
    }

    // ── Lifestyle traits ─────────────────────────────────────────────────────

    /// Counts something toward a lifestyle trait: `amount` is the minutes spent where the
    /// rule counts hours, and ignored where it counts times or days.
    fn count_toward(&mut self,id:PlayerId,rule:usize,amount:u16) {
        let (today,unit)=(self.time.day(),self.content.lifestyles[rule].unit);
        let key=u8::try_from(rule).expect("a pack has few lifestyle rules");
        let earning=&mut self.players[id.index()].nerve.leisure.earning;
        let at=match earning.binary_search_by_key(&key,|entry|entry.rule) {Ok(at)=>at,Err(at)=>{earning.insert(at,Earning {rule:key,days:0,count:0,last_day:today});at}};
        let entry=&mut earning[at];
        let new_day=entry.days==0||entry.last_day!=today;
        if new_day {entry.days=entry.days.saturating_add(1);}
        entry.count=entry.count.saturating_add(match unit {LifestyleUnit::Hours=>amount,LifestyleUnit::Times=>1,LifestyleUnit::Days=>u16::from(new_day)});
        entry.last_day=today;
        self.recognise(id,rule);
    }
    /// Counts time someone spent at what a pastime is, when it was spent through another
    /// verb than `relax` (a line in the water, a meal cooked): it goes toward the ways of
    /// life that pastime earns and eases nothing.
    pub fn count_pastime(&mut self,id:PlayerId,pastime:PastimeId,minutes:u32) {
        let content=self.content.clone();
        for (rule,def) in content.lifestyles.iter().enumerate() {
            if def.source==LifestyleSource::Pastime(pastime) {self.count_toward(id,rule,u16::try_from(minutes).unwrap_or(u16::MAX));}
        }
    }
    /// Holds someone's lifestyle trait at the level their count has reached, and tells of a level gained or lost.
    fn recognise(&mut self,id:PlayerId,rule:usize) {
        let def=&self.content.lifestyles[rule];
        let (earns,key)=(def.earns,u8::try_from(rule).expect("a pack has few lifestyle rules"));
        let leisure=&mut self.players[id.index()].nerve.leisure;
        let level=leisure.earning.iter().find(|entry|entry.rule==key).map_or(0,|entry|level_reached(def,entry.count));
        let held=leisure.level(earns);
        if level==held {return;}
        match (leisure.lifestyle.binary_search_by_key(&earns,|known|known.0),level) {
            (Ok(at),0)=>{leisure.lifestyle.remove(at);},
            (Ok(at),_)=>leisure.lifestyle[at].1=level,
            (Err(at),_)=>leisure.lifestyle.insert(at,(earns,level)),
        }
        self.trim_beliefs(id);self.tuning_nerve_state(id);
        let receipt=if level>held {Receipt::LifestyleEarned {holder:id,lifestyle:earns}} else {Receipt::LifestyleLost {holder:id,lifestyle:earns}};
        self.record(receipt,self.players[id.index()].body.location);
    }
    /// A lifestyle trait someone has left alone too long slips a level, and the wait begins again.
    fn fade_lifestyles(&mut self,id:PlayerId) {
        let content=self.content.clone();
        let (fade,today)=(u32::from(content.leisure.lifestyle_fade_days),self.time.day());
        if fade==0 {return;}
        for at in 0..self.players[id.index()].nerve.leisure.earning.len() {
            let entry=self.players[id.index()].nerve.leisure.earning[at];
            let def=&content.lifestyles[usize::from(entry.rule)];
            let level=level_reached(def,entry.count);
            if !def.fades||level==0||today.saturating_sub(entry.last_day)<fade {continue;}
            // Back to where the level below began; the first level retains its packed share of the effort.
            let fallen=if level>1 {threshold(def,level-1)} else {u32::try_from(mul_div(i64::from(threshold(def,1)),i64::from(content.world_physics.lifestyle_demotion_share),1000)).expect("a retained count fits")};
            let kept=&mut self.players[id.index()].nerve.leisure.earning[at];
            kept.count=u16::try_from(fallen).expect("a count that was reached fits");kept.last_day=today;
            self.recognise(id,usize::from(entry.rule));
        }
    }
    /// Reads the day that has ended in the chronicle for what happened to people that a
    /// lifestyle trait is recognised from, or undone by.
    fn read_what_happened(&mut self) {
        let content=self.content.clone();
        if !content.lifestyles.iter().any(|rule|matches!(rule.source,LifestyleSource::Event(_))) {return;}
        let (now,since)=(self.time,SimTime(self.time.0.saturating_sub(a2_base::time::MINUTES_PER_DAY)));
        // An event of this very minute is read tomorrow, so that each is read once whichever side of the day's turn it fell.
        let from=self.chronicle.partition_point(|event|event.time<since);
        // A promise the rules failed for someone who had come to keep it is not theirs to answer for.
        let blameless=|event:&crate::state::ChronicleEvent,actor:PlayerId|event.commitment.is_some_and(|id|{
            let commitment=&self.standing.commitments.get(id.index()).expect("commitment ID is valid");
            commitment.location==Some(event.location)&&commitment.obligations.iter().filter(|obligation|obligation.who==actor).all(|obligation|obligation.status==OStatus::Broken(BreakReason::NoShow))
        });
        let happened:Vec<(ChronicleKindId,PlayerId)>=self.chronicle.range(from..).filter(|event|event.time<now).filter_map(|event|event.actors.first().map(|actor|(event,*actor))).filter(|(event,actor)|!blameless(event,*actor)).map(|(event,actor)|(event.kind,actor)).collect();
        for (kind,actor) in happened {
            if !self.players[actor.index()].is_alive() {continue;}
            for (rule,def) in content.lifestyles.iter().enumerate() {
                if def.lost_by==Some(kind) {
                    let key=u8::try_from(rule).expect("a pack has few lifestyle rules");
                    if let Some(entry)=self.players[actor.index()].nerve.leisure.earning.iter_mut().find(|entry|entry.rule==key) {entry.count=0;}
                    self.recognise(actor,rule);
                }
                if def.source==LifestyleSource::Event(kind) {self.count_toward(actor,rule,1);}
            }
        }
    }

    // ── The calendar ─────────────────────────────────────────────────────────

    /// A tavern's talk has ended. Whoever sat through it with someone warm to them was in
    /// company today, as they would have been at any pastime had together: the first such
    /// by id, for someone not already counted in company today.
    pub(crate) fn sat_together(&mut self,attendees:&[PlayerId]) {
        if self.content.pastimes.is_empty() {return;}
        let (today,from)=(self.time.day(),self.content.leisure.company_from);
        for &id in attendees {
            let person=&self.players[id.index()];
            if person.nerve.leisure.company.is_some_and(|(day,_)|day==today) {continue;}
            let with=person.relations.iter().filter(|tie|tie.friend||tie.affinity.get()>=from).map(|tie|tie.to).find(|other|attendees.contains(other));
            if let Some(with)=with {self.players[id.index()].nerve.leisure.company=Some((today,with));}
        }
    }
    /// How someone spent the feast day that has ended: in company at something, or alone, which is felt.
    fn feast_kept(&mut self,id:PlayerId,day:u32,feast:FeastDayId) {
        let player=&self.players[id.index()];
        let location=player.body.location;
        match player.nerve.leisure.company.filter(|(kept,_)|*kept==day) {
            // Two who kept it together are told of once.
            Some((_,with))=>if id<with||self.players[with.index()].nerve.leisure.company!=Some((day,id)) {self.record(Receipt::FeastKept {celebrant:id,companion:with,feast},location);},
            None=>{self.record(Receipt::FeastAlone {celebrant:id,feast},location);},
        }
    }
    /// The vistas a search of the place finds: whoever finds one knows of it, and can tell of it.
    pub(crate) fn explore_leisure(&mut self,player:PlayerId,location:LocationId,_episode:EpisodeId) {
        let Some(kind)=self.content.runtime.fact(FactName::Vista) else {return;};
        if !self.content.vistas.iter().any(|vista|vista.location==location)||self.knows_vista(&self.players[player.index()],location) {return;}
        self.learn(player,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:u32::from(location.0),b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
        self.record(Receipt::VistaFound {finder:player},location);
    }

    // ── Outings and bouts ────────────────────────────────────────────────────

    pub(crate) fn propose_outing(&mut self,from:PlayerId,to:PlayerId,pastime:PastimeId,at:LocationId,window:&Window)->Result<(),Failure> {
        let def=self.content.pastimes.get(pastime.index()).ok_or(Failure::InvalidParams)?;
        // Something had alone is no outing, and a bout is asked for as one.
        if !shared(def)||def.needs==Some(PastimeNeed::Partner) {return Err(Failure::InvalidParams);}
        self.propose_together(from,to,Proposal::Outing {pastime,at,window:window.clone()},at,window)
    }
    pub(crate) fn propose_spar(&mut self,from:PlayerId,to:PlayerId,at:LocationId,window:&Window)->Result<(),Failure> {
        // A bout is fought where nobody else will join it.
        if !self.content.locations.get(at.index()).is_some_and(|place|place.safe) {return Err(Failure::NotAllowedHere);}
        self.propose_together(from,to,Proposal::Spar {at,window:window.clone()},at,window)
    }
    /// Puts to someone a plan to be at a place together in a window: both are to be there.
    fn propose_together(&mut self,from:PlayerId,to:PlayerId,proposal:Proposal,at:LocationId,window:&Window)->Result<(),Failure> {
        if window.start>window.end||window.end<=self.time||at.index()>=self.content.locations.len() {return Err(Failure::InvalidParams);}
        let id=CommitmentId(u32::try_from(self.standing.commitments.len()).expect("commitments fit"));
        let duty=|who|Obligation {who,duty:Duty::BePresent,status:OStatus::Pending};
        
        self.standing.commitments.push(Commitment {receipt:None,id,created:self.time,created_by:from,recipient:to,proposal,window:window.clone(),location:Some(at),obligations:vec![duty(from),duty(to)],phase:CPhase::Proposed,via:None});
        self.compact_commitment_refs(from);self.compact_commitment_refs(to);
        self.players[from.index()].standing.commitments.push(id);self.players[to.index()].standing.commitments.push(id);
        self.players[from.index()].nerve.leisure.asked_day=Some(self.time.day());
        self.send_proposal_message(from,to,id);
        self.schedule(window.end,EventKind::CommitmentDeadline {id});
        self.record(Receipt::CommitmentProposed {proposer:from,recipient:to,promise:id,expected_answer:self.expected_answer(from,to,&self.standing.commitments.get(id.index()).expect("commitment ID is valid").proposal)},self.players[from.index()].body.location);
        Ok(())
    }
    /// Both have come to where they said they would, in time. An outing is kept, and
    /// theirs to have; a bout is fought there and then.
    pub(crate) fn settle_leisure(&mut self,id:CommitmentId) {
        let commitment=self.standing.commitments.get(id.index()).expect("commitment ID is valid").clone();
        let (pair,location)=([commitment.created_by,commitment.recipient],self.players[commitment.created_by.index()].body.location);
        for index in 0..commitment.obligations.len() {self.terminal_obligation(id,index,OStatus::Met);}
        match commitment.proposal {
            Proposal::Outing {pastime,..}=>{
                let event=self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(pair.to_vec()).into_iter();let receipt=Receipt::OutingKept {organizer:receipt_actors.next().expect("receipt requires organizer"),guest:receipt_actors.next().expect("receipt requires guest"),outing:id,pastime};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);
                let until=self.time.plus_minutes(u32::from(self.content.leisure.outing_window_minutes));
                for (who,with) in [(pair[0],pair[1]),(pair[1],pair[0])] {
                    if self.content.runtime.rel_rule(RelRuleName::Outing).is_some() {self.relation_effect(who,with,RelRuleName::Outing,event,Some(id));}
                    self.players[who.index()].nerve.leisure.outing=Some((pastime,with,until));
                }
            },
            Proposal::Spar {..}=>self.spar(pair,location,id),
            _=>unreachable!("only a plan to spend time together is settled here"),
        }
        for who in pair {self.rouse(who);}
    }
    /// A bout between two who have met for one: an hour of the pastime that needs a
    /// partner, each in the other's company, with the fight itself decided by the fight rules.
    fn spar(&mut self,pair:[PlayerId;2],location:LocationId,commitment:CommitmentId) {
        let content=self.content.clone();
        let Some(bout)=self.bout(pair,location,commitment) else {return;};
        // Told with whoever landed the blow first; nobody did in a bout that came to nothing.
        let told=match bout.winner {Some(winner) if winner==pair[1]=>vec![pair[1],pair[0]],_=>pair.to_vec()};
        let event=self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(told).into_iter();let receipt=Receipt::Spar {fighter:receipt_actors.next().expect("receipt requires fighter"),opponent:receipt_actors.next().expect("receipt requires opponent"),bout:commitment,decisive:i32::from(bout.winner.is_some())};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);
        if let Some(fight)=bout.fight&&let Some(kept)=self.fights.iter_mut().find(|kept|kept.id==fight) {kept.events.push(event);}
        for (who,with) in [(pair[0],pair[1]),(pair[1],pair[0])] {
            let drill=self.guild_work_effect(who,a2_protocol::GuildWork::Yard).max(0);
            if drill>0&&self.players[who.index()].group.is_some_and(|member|self.players[with.index()].group.is_some_and(|other|member.group==other.group)) {
                if let Some(tie)=self.players[who.index()].relations.iter_mut().find(|tie|tie.to==with) {tie.familiarity=Permille::new(i32::from(tie.familiarity.get())+i32::from(drill));}
            }
            if content.runtime.rel_rule(RelRuleName::Spar).is_some() {self.relation_effect(who,with,RelRuleName::Spar,event,Some(commitment));}
            if let Some(pastime)=content.pastimes.iter().find(|pastime|pastime.needs==Some(PastimeNeed::Partner)) {
                let warm=self.players[who.index()].relations.iter().any(|tie|tie.to==with&&(tie.friend||tie.affinity.get()>=content.leisure.company_from));
                self.had(who,pastime,a2_base::time::MINUTES_PER_HOUR,0,warm.then_some(with),true);
            }
        }
    }
    /// Lets someone who was only waiting decide again now. Whoever's wait ends now is already waking,
    /// and their company's shared wait is completed by that wake.
    fn rouse(&mut self,player:PlayerId) {
        if !self.players[player.index()].activity.as_ref().is_some_and(|activity|matches!(activity.action,Action::Wait {..})&&activity.ends>self.time) {return;}
        self.finish_wait(player);
        let generation=self.players[player.index()].wake_gen.checked_add(1).expect("wake generations exhausted");
        self.players[player.index()].wake_gen=generation;
        self.schedule(self.time,EventKind::Wake {player,generation});
    }

    #[cfg(test)]
    pub(crate) fn validate_leisure(&self)->Result<(),String> {self.validate_leisure_with_chronicle(&crate::world::ValidationChronicle::resident(&self.chronicle))}
    pub(crate) fn validate_leisure_with_chronicle(&self,chronicle:&crate::world::ValidationChronicle<'_, '_>)->Result<(),String> {
        let content=&self.content;
        for player in &self.players {
            let leisure=&player.nerve.leisure;
            self.validate_nerve_with_chronicle(player.id,chronicle)?;
            if leisure.recent.len()>RECENT_PASTIMES||leisure.recent.iter().any(|had|had.pastime.index()>=content.pastimes.len()||had.day>self.time.day()) {return Err("remembered pastimes violated".into());}
            if leisure.earning.windows(2).any(|pair|pair[0].rule>=pair[1].rule)||leisure.earning.iter().any(|entry|usize::from(entry.rule)>=content.lifestyles.len()||entry.last_day>self.time.day()) {return Err("lifestyle counts violated".into());}
            if leisure.lifestyle.windows(2).any(|pair|pair[0].0>=pair[1].0) {return Err("lifestyle traits out of order".into());}
            for &(kind,level) in &leisure.lifestyle {
                if player.nerve.course.marks.iter().any(|mark|content.nerve_entries[mark.entry.index()].mark==kind)&&level>0&&level<=3 {continue;}
                // Each is held at exactly the level its rule's count has reached.
                let reached=content.lifestyles.iter().enumerate().find(|(_,rule)|rule.earns==kind).and_then(|(rule,def)|leisure.earning.iter().find(|entry|usize::from(entry.rule)==rule).map(|entry|level_reached(def,entry.count)));
                if level==0||reached!=Some(level) {return Err("a lifestyle trait is held at a level its count has not reached".into());}
            }
            if leisure.outing.is_some_and(|(pastime,with,_)|pastime.index()>=content.pastimes.len()||with.index()>=self.players.len()||with==player.id)||leisure.company.is_some_and(|(day,with)|day>self.time.day()||with.index()>=self.players.len())
                ||leisure.shaken_days>leisure.days||leisure.minutes.0>self.time.day() {return Err("leisure state violated".into());}
        }
        Ok(())
    }
}

/// What a bout came to: who landed the first clean blow, and the fight kept of it.
pub(crate) struct Bout {pub winner:Option<PlayerId>,pub fight:Option<FightId>}

#[cfg(test)]
mod tests {
    use a2_content::runtime::ChronicleName;
    use a2_content::{Company, LeisureDef};
    use super::*;
    use a2_base::time::{MINUTES_PER_DAY, T0_MINUTE_OF_DAY};
    use a2_base::Signed;
    use a2_content::stats::{ModifierDef, ModifierKind};
    use a2_content::{ChronicleKindDef, ConditionDef, EdgeDef, FactKindDef, FactType, FeastDayDef, FloorLifeDef, LocationDef, RelRuleDef, ScaleDef, ScaleRung, TownDef, TraitDef, TraitFamily, VistaDef};
    use a2_protocol::Turn;
    use crate::combat::tests::{battle_pack, fixture_content};
    use crate::state::{Life, Relationship};

    const FIELD:LocationId=LocationId(0);
    const TOWN:LocationId=LocationId(1);
    const P:[PlayerId;4]=[PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3)];
    const SOCIABILITY:TraitId=TraitId(1);
    const LONGING:TraitId=TraitId(2);
    const BATH_REGULAR:TraitId=TraitId(3);
    const SCARRED:TraitId=TraitId(4);
    const OATHKEEPER:TraitId=TraitId(5);
    const GRIEVING:ConditionId=ConditionId(0);
    const GOOD:ConditionId=ConditionId(1);
    const WORN:ConditionId=ConditionId(2);
    const BROKEN:ConditionId=ConditionId(3);
    const ROUGH:ConditionId=ConditionId(4);
    const CLEAN:ConditionId=ConditionId(5);
    const HOMESICK:ConditionId=ConditionId(6);
    const BATH:PastimeId=PastimeId(0);
    const DRINKING:PastimeId=PastimeId(1);
    const NAP:PastimeId=PastimeId(2);
    const SPARRING:PastimeId=PastimeId(3);
    const WALK:PastimeId=PastimeId(4);
    const EVENING_IN:PastimeId=PastimeId(5);
    const COOKING:PastimeId=PastimeId(6);

    /// The combat fixture with a town beside its field and a small life of leisure: a
    /// bathhouse, a tavern and a loft with a bath in the town, a view in the field, seven
    /// pastimes, three ways of life, a feast on day 20 and a market on the sixth day of each week.
    fn pack(count:u16)->Content {
        let mut c=fixture_content(count);
        c.population.wallet=300;c.tuning.rest_fatigue_per_hour=150;c.tuning.max_episode_minutes=360;
        c.locations.push(LocationDef {id:TOWN,name:"town".into(),kind:LocationKind::Town,safe:true,level_min:1,level_max:1,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:vec![],monument:false});
        c.edges.push(EdgeDef {id:EdgeId(0),from:FIELD,to:TOWN,minutes:20,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
        // Everyone stands in the middle of every axis until a test moves them.
        for (id,name) in ["boldness","sociability","longing"].into_iter().enumerate() {let id=TraitId(u16::try_from(id).unwrap());c.traits.push(TraitDef::axis(id,name));c.population.trait_ranges.push((id,500,500,500));}
        let scale=|stat,amount,per_level|ModifierDef {stat,kind:ModifierKind::Scale,amount,per_level};
        for (id,name,modifiers) in [(BATH_REGULAR,"bath-regular",vec![scale(Stat::Enjoys(BATH),60,true)]),(SCARRED,"scarred",vec![scale(Stat::StressGainFrom(a2_base::ids::StressCauseId(StressCauseName::NearDeath as u16)),-500,false)]),(OATHKEEPER,"oathkeeper",Vec::new())] {
            c.traits.push(TraitDef {family:TraitFamily::Lifestyle,modifiers,..TraitDef::axis(id,name)});
        }
        c.scales.push(ScaleDef {better: a2_content::ScaleBetter::Neither, id:ScaleId(0),name:"temperament-level".into(),quantity:String::new(),describe:String::new(),below:String::new(),rungs:[50,150,250,350,450].into_iter().map(|at|ScaleRung {at,rank:None,word:String::new()}).collect()});
        for (id,name,slot,lasts_minutes) in [(GRIEVING,"grieving",ConditionSlot::Mood,1440),(GOOD,"in-good-spirits",ConditionSlot::Mood,360),(WORN,"worn-down",ConditionSlot::Mood,720),(BROKEN,"broken-nerve",ConditionSlot::Mood,480),(ROUGH,"slept-rough",ConditionSlot::Sleep,720),(CLEAN,"clean-and-rested",ConditionSlot::Mood,480),(HOMESICK,"homesick",ConditionSlot::Mood,720)] {
            c.conditions.push(ConditionDef {id,name:name.into(),title:name.into(),slot:Some(slot),describe:String::new(),lasts_minutes,graded:false,modifiers:Vec::new(),in_a_fight:None,then:None});
        }
        c.facts.push(FactKindDef {id:FactKindId(0),name:"vista".into(),args:vec![FactType::Location],value:FactType::Bool,secrecy:Permille::new(100),news:Permille::new(400),decay_per_day:0,price:20,lie_allowed:false,truth:None,track:false,floor:100,cap:4});
        let pastime=|id:PastimeId,name:&str,needs,fee,eases_per_hour,leaves,company,liked_by,also_gives|PastimeDef {id,name:name.into(),title:name.into(),describe:String::new(),needs,fee,eases_per_hour,leaves,company,liked_by,also_gives};
        c.pastimes=vec![pastime(BATH,"bath",Some(PastimeNeed::Feature(DwellingFeature::Bath)),15,14,Some(CLEAN),Company::Either,vec![(BATH_REGULAR,100)],None),
            pastime(DRINKING,"drinking",Some(PastimeNeed::Tavern),24,12,None,Company::Together,Vec::new(),None),
            pastime(NAP,"nap",None,0,6,None,Company::Alone,Vec::new(),None),
            pastime(SPARRING,"sparring",Some(PastimeNeed::Partner),0,7,None,Company::Together,Vec::new(),Some(PastimeGift::Skill(SkillId(0)))),
            pastime(WALK,"walk",Some(PastimeNeed::Vista),0,9,None,Company::Either,Vec::new(),None),
            pastime(EVENING_IN,"evening-in",None,0,12,None,Company::Either,Vec::new(),None),
            pastime(COOKING,"cooking",Some(PastimeNeed::Feature(DwellingFeature::Kitchen)),0,10,None,Company::Either,Vec::new(),None)];
        let taste=|pastime,temperament,wants,outdoors,rests,feast|a2_content::PastimeTasteDef {pastime,temperament,wants,outdoors,rests,feast,min_age:if pastime==DRINKING {20} else {0},house_night:None,gathering:false};
        c.pastime_tastes=vec![taste(BATH,vec![(SOCIABILITY,false,50)],Vec::new(),false,false,false),taste(DRINKING,vec![(SOCIABILITY,true,60)],Vec::new(),false,false,true),
            taste(NAP,Vec::new(),vec![PastimeWant::Field,PastimeWant::Daylight],true,true,false),taste(WALK,Vec::new(),Vec::new(),true,false,false),
            taste(EVENING_IN,Vec::new(),vec![PastimeWant::Home],false,false,false),taste(COOKING,Vec::new(),vec![PastimeWant::Home],false,false,false)];
        c.dwellings.push(a2_content::DwellingDef {id:DwellingId(0),name:"Loft".into(),location:TOWN,rung:a2_content::DwellingRung::LetRoom,rent_weekly:Some(300),price:None,beds:2,comfort:2,features:vec![DwellingFeature::Bath],furnish_slots:2,describe:String::new(),drawback:String::new()});
        c.towns.push(TownDef {location:TOWN,tavern:"The Test Arms".into(),describe:String::new(),house_dish:ItemKindId(1),house_drink:ItemKindId(1),bathhouse_fee:Some(15),brewhouse:false,kitchen_fee:6,market_day:Some(5),grocer_lacks:Vec::new(),rooms:0});
        c.vistas.push(VistaDef {id:VistaId(0),name:"The Stone".into(),location:FIELD,describe:String::new(),best_at:"dusk".into()});
        c.floor_lives.push(FloorLifeDef {floor:1,weather:vec![(Weather::Clear,600),(Weather::Rain,400)],weather_note:String::new(),scarce:None,tempering_keys:Vec::new()});
        c.feast_days.push(FeastDayDef {id:FeastDayId(0),name:"midwinter".into(),title:"Midwinter".into(),day_of_year:20,describe:String::new(),served:ItemKindId(1),cook_off:None});
        for name in ["nerve-broken","nerve-mended","lifestyle-earned","lifestyle-lost","outing-kept","outing-broken","spar","feast-kept","feast-alone","grief","vista-found","commitment-proposed","commitment-kept","commitment-broken","commitment-void"] {
            c.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(c.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});
        }
        for (name,affinity) in [("commitment-kept",0),("commitment-broken",0),("outing",30),("spar",10)] {c.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(c.rel_rules.len()).unwrap()),name:name.into(),trust:0,affinity,respect:0,familiarity:0,memory:false});}
        let chronicle=|name:&str|c.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id;
        let rule=|earns,source,first,each,fades,lost_by|LifestyleDef {earns,source,unit:LifestyleUnit::Times,first,each,fades,lost_by};
        c.lifestyles=vec![rule(BATH_REGULAR,LifestyleSource::Pastime(BATH),2,2,true,None),rule(SCARRED,LifestyleSource::Event(chronicle("lasting-injury")),1,2,false,None),
            rule(OATHKEEPER,LifestyleSource::Event(chronicle("commitment-kept")),1,1,false,Some(chronicle("commitment-broken")))];
        let state=|condition,at,days|Some(a2_content::NerveStateDef {condition,at,days});
        c.leisure=LeisureDef {strain:vec![(a2_base::ids::StressCauseId(StressCauseName::FriendDied as u16),20),(a2_base::ids::StressCauseId(StressCauseName::SawDeath as u16),25),(a2_base::ids::StressCauseId(StressCauseName::NearDeath as u16),20),(a2_base::ids::StressCauseId(StressCauseName::Betrayed as u16),15),(a2_base::ids::StressCauseId(StressCauseName::Debt as u16),10),(a2_base::ids::StressCauseId(StressCauseName::SleptRough as u16),5),(a2_base::ids::StressCauseId(StressCauseName::Homesick as u16),10),(a2_base::ids::StressCauseId(StressCauseName::Alone as u16),6)],
            daily:vec![(ROUGH,StressCauseId(StressCauseName::SleptRough as u16))],grief:Some(a2_content::GriefDef {condition:GRIEVING,from:300,days:3,warmest:45}),homesick:Some(a2_content::HomesickDef {condition:HOMESICK,first_day:2,every_days:2,from:650}),
            good_spirits:state(GOOD,20,0),worn_down:state(WORN,80,0),broken:state(BROKEN,100,2),unfed:Vec::new(),unrested:vec![ROUGH],
            stale_per_repeat:150,fresh_days:3,stale_floor:400,company_from:300,company_bonus:250,comfort_step:40,town_comfort:2,feast_bonus:500,practice_per_hour:10,
            daylight:(360,1080),clear_eases:2,rain_indoors:300,fog_danger:500,lifestyle_fade_days:10,
            relax_from:40,urge_per_stress:20,evening_from:1080,evening_urge:600,session_hours:2,daily_minutes:180,travel_from:80,walk_minutes:40,outing_notice_minutes:30,outing_window_minutes:180,spar_below:40,returns_days:3,day:Default::default()};
        c
    }
    /// A world of the pack with everyone in the town and nothing scheduled.
    fn world_of(content:&Content)->World {
        let mut world=World::new(content,battle_pack(),4);
        world.queue.clear();
        for player in &mut world.players {player.body.location=TOWN;}
        world
    }
    fn world(count:u16)->World {world_of(&pack(count))}

    #[test]
    fn a_wait_ending_now_is_left_to_its_own_waking_and_a_longer_one_is_roused() {
        let mut world=world(2);
        let wait=|world:&World,ends:u32|Some(crate::state::Activity {id:EpisodeId(77),action:Action::Wait {minutes:30},started:world.time,ends:SimTime(ends),attribution:Default::default(),expedition:None});
        world.players[0].activity=wait(&world,world.time.0);
        let generation=world.players[0].wake_gen;
        world.rouse(P[0]);
        assert!(world.players[0].activity.is_some(),"a wait ending now is completed by the wake already under way, with its company");
        assert_eq!(world.players[0].wake_gen,generation);
        world.players[0].activity=wait(&world,world.time.0+30);
        world.rouse(P[0]);
        assert!(world.players[0].activity.is_none());
        assert_eq!(world.players[0].wake_gen,generation+1);
    }
    fn without_wakes(world:&mut World) {world.queue.retain(|_,event|!matches!(event,EventKind::Wake {..}|EventKind::DayStart));world.decision_queue.clear();}
    fn begin(world:&mut World,id:PlayerId,action:Action) {
        let report=world.apply(id,Turn {acts:Vec::new(),action});
        assert_eq!((report.act_failures.len(),report.action_failure),(0,None));
    }
    /// The end of what someone began: nobody here decides anything, so everything else the
    /// scheduler holds up to then runs, and no one is woken.
    fn finish(world:&mut World,id:PlayerId) {
        let ends=world.players[id.index()].activity.as_ref().expect("the action began").ends;
        without_wakes(world);world.run_until(ends);
        world.complete_episode(id);world.settle_commitments(id);without_wakes(world);
        assert!(world.players[id.index()].failures.is_empty(),"{:?}",world.players[id.index()].failures);
    }
    fn act(world:&mut World,id:PlayerId,action:Action) {begin(world,id,action);finish(world,id);}
    fn refused(world:&mut World,id:PlayerId,action:Action)->Option<Failure> {world.apply(id,Turn {acts:Vec::new(),action}).action_failure}
    fn relax(pastime:PastimeId,hours:u8)->Action {Action::Relax {pastime,hours}}
    /// Runs the world to the next turn of the day and through it.
    fn next_day(world:&mut World) {
        without_wakes(world);
        let at=SimTime((world.time.day()+1)*MINUTES_PER_DAY-T0_MINUTE_OF_DAY);
        world.schedule(at,EventKind::DayStart);world.run_until(at);without_wakes(world);
    }
    fn tie(world:&mut World,from:PlayerId,to:PlayerId,affinity:i32) {
        let relations=&mut world.players[from.index()].relations;
        relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to,familiarity:Permille::ONE,trust:Signed::new(0),affinity:Signed::new(affinity),respect:Permille::ZERO,friend:false,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
        relations.sort_by_key(|tie|tie.to);
    }
    fn warm(world:&mut World,a:PlayerId,b:PlayerId) {tie(world,a,b,400);tie(world,b,a,400);}
    fn told(world:&World,name:ChronicleName)->Vec<(Vec<PlayerId>,i32)> {
        let kind=world.content.runtime.chronicle(name).unwrap();
        world.chronicle.iter().filter(|event|event.kind==kind).map(|event|(event.actors.clone(),event.value)).collect()
    }
    fn holds(world:&World,id:PlayerId,condition:ConditionId)->bool {world.players[id.index()].conditions.iter().any(|held|held.kind==condition)}
    fn stresses(world:&World)->Vec<u16> {world.players.iter().map(|player|player.nerve.stress).collect()}
    fn fade(world:&World)->u16 {u16::try_from(world.bridge().stress_fade).unwrap()}
    /// Puts a plan to someone and has them take it up.
    /// A promise between two people that nothing settles while a test runs, for events that must name one.
    fn standing(world:&mut World,from:PlayerId,to:PlayerId)->CommitmentId {
        let start=SimTime(300*MINUTES_PER_DAY);
        agreed(world,from,to,Proposal::Meet {at:TOWN,window:Window {start,end:start.plus_minutes(60)}})
    }
    fn agreed(world:&mut World,from:PlayerId,to:PlayerId,proposal:Proposal)->CommitmentId {
        world.propose(from,to,proposal,None).unwrap();
        let message=*world.players[to.index()].standing.inbox.last().unwrap();
        world.reply(to,message,true).unwrap();
        world.standing.messages[message.index()].commitment
    }

    #[test]
    fn recorded_promise_strain_distinguishes_physical_unavailability_from_broken_word() {
        for reason in [BreakReason::NoShow,BreakReason::GoodsUnavailable,BreakReason::InsufficientCol,BreakReason::LeftEarly] {
            for (breaker_came,wronged_came) in [(false,false),(false,true),(true,false),(true,true)] {
                let mut current=world(2);
                let promise=standing(&mut current,P[0],P[1]);
                current.players[0].body.location=if breaker_came {TOWN} else {FIELD};
                current.players[1].body.location=if wronged_came {TOWN} else {FIELD};
                let top=current.stress_top();
                for person in &mut current.players {person.nerve.stress=top-5;}
                // A person may owe several duties. The terminated duty supplies its own reason.
                current.standing.commitments.get_mut(promise.index()).expect("commitment remains mutable").obligations=vec![
                    Obligation {who:P[0],duty:Duty::BePresent,status:OStatus::Met},
                    Obligation {who:P[0],duty:Duty::Pay(10),status:OStatus::Broken(reason.clone())},
                    Obligation {who:P[1],duty:Duty::BePresent,status:OStatus::Met},
                ];
                let mut previous=current.clone();
                let kind=previous.content.runtime.chronicle(ChronicleName::CommitmentBroken).unwrap();
                std::sync::Arc::make_mut(&mut previous.content).chronicle_kinds[kind.index()].consequences.clear();
                let status=OStatus::Broken(reason.clone());
                current.record_obligation(Receipt::CommitmentBroken {breaker:P[0],wronged:vec![P[1]].into_iter().collect(),promise},current.players[0].body.location,&status);
                previous.record_with_causes(Receipt::CommitmentBroken {breaker:P[0],wronged:vec![P[1]].into_iter().collect(),promise},previous.players[0].body.location,None,vec![crate::receipt::promise_reason(promise)],None);
                if reason==BreakReason::InsufficientCol {previous.strain(P[0],StressCauseName::Debt);}
                if !matches!(reason,BreakReason::GoodsUnavailable|BreakReason::InsufficientCol)&&(reason!=BreakReason::NoShow||!breaker_came) {
                    previous.strain(P[0],if reason==BreakReason::InsufficientCol {StressCauseName::Debt} else {StressCauseName::Betrayed});
                    if reason!=BreakReason::NoShow||wronged_came {previous.strain(P[1],StressCauseName::Betrayed);}
                }
                assert_eq!(current.players,previous.players,"{reason:?}, breaker came={breaker_came}, wronged came={wronged_came}");
                assert_eq!(current.chronicle,previous.chronicle,"nested nerve events retain their order");
            }
        }
    }

    #[test]
    fn recording_a_promise_event_without_terminating_a_duty_does_not_apply_conditional_strain() {
        let mut world=world(2);
        let promise=standing(&mut world,P[0],P[1]);
        world.record(Receipt::CommitmentBroken {breaker:P[0],wronged:vec![P[1]].into_iter().collect(),promise},TOWN);
        assert_eq!(stresses(&world),[0,0]);
    }

    #[test]
    fn stress_lands_by_its_cause_and_by_who_it_lands_on() {
        let mut world=world(3);
        world.strain(P[0],StressCauseName::Betrayed);
        world.strain(P[0],StressCauseName::Fear);
        assert_eq!(world.players[0].nerve.stress,15,"a cause the pack does not weigh puts nothing on anyone");
        world.players[1].sheet.traits.push((SCARRED,1));
        world.strain(P[0],StressCauseName::NearDeath);world.strain(P[1],StressCauseName::NearDeath);
        assert_eq!(stresses(&world),[35,10,0],"a cause lands as hard as this person takes that cause");
        world.players[2].life=Life::Dead {at:world.time,event:EventId(0)};
        world.strain(P[2],StressCauseName::SawDeath);
        assert_eq!(world.players[2].nerve.stress,0);
        assert!(told(&world,ChronicleName::NerveBroken).is_empty());
    }

    #[test]
    fn stress_wears_a_person_down_and_at_the_top_breaks_their_nerve_for_some_days() {
        let mut world=world(2);
        let (top,fade)=(world.stress_top(),fade(&world));
        world.players[0].nerve.stress=top-30;
        world.strain(P[0],StressCauseName::Betrayed);
        assert!(holds(&world,P[0],WORN)&&!world.withdrawn(&world.players[0]));
        world.strain(P[0],StressCauseName::SawDeath);
        assert_eq!(world.players[0].nerve.stress,top,"stress stops at the top of its scale");
        assert!(holds(&world,P[0],BROKEN)&&!holds(&world,P[0],WORN));
        assert_eq!(told(&world,ChronicleName::NerveBroken),[(vec![P[0]],i32::from(top))]);
        assert_eq!(world.observe(P[0]).me.leisure.withdrawn_until,Some(3));
        assert_eq!(world.observe(P[1]).here.life.leisure.withdrawn,Vec::<PlayerId>::new(),"a stranger keeping to themselves is one of the crowd");
        tie(&mut world,P[1],P[0],0);
        assert_eq!(world.observe(P[1]).here.life.leisure.withdrawn,[P[0]],"whoever knows them and is with them sees it");
        world.strain(P[0],StressCauseName::Betrayed);
        assert_eq!(told(&world,ChronicleName::NerveBroken).len(),1,"a nerve already broken is not told of again");
        for day in 1..=2 {
            next_day(&mut world);
            assert!(world.withdrawn(&world.players[0])&&holds(&world,P[0],BROKEN),"day {day}");
        }
        assert!(told(&world,ChronicleName::NerveMended).is_empty());
        next_day(&mut world);
        assert_eq!((world.players[0].nerve.stress,world.withdrawn(&world.players[0])),(top-3*fade,false));
        assert_eq!(told(&world,ChronicleName::NerveMended),[(vec![P[0]],i32::from(top-3*fade))]);
        assert_eq!(world.observe(P[0]).me.leisure.withdrawn_until,None);
        world.validate_leisure().unwrap();
    }

    #[test]
    fn a_nerve_still_at_the_top_when_its_days_are_done_stays_broken() {
        let mut world=world(1);
        world.players[0].nerve.stress=world.stress_top();world.strain(P[0],StressCauseName::Betrayed);
        for _ in 0..3 {world.players[0].nerve.stress=world.stress_top()+fade(&world);next_day(&mut world);}
        assert_eq!((world.players[0].nerve.leisure.withdrawn_until,told(&world,ChronicleName::NerveMended).len(),told(&world,ChronicleName::NerveBroken).len()),(6,0,1));
    }

    #[test]
    fn a_friends_death_is_mourned_by_how_warm_the_tie_was_and_stress_does_not_fade_while_it_is() {
        let mut world=world(4);
        for (who,affinity) in [(P[0],300),(P[1],1000),(P[2],299)] {tie(&mut world,who,P[3],affinity);}
        let death=world.record(Receipt::Death {who:P[3],cause:crate::state::DeathCause::Unknown,danger:None,believed_danger:None},world.players[3].body.location);
        world.players[3].life=Life::Dead {at:world.time,event:death};
        world.learn_death(P[0],P[3]);world.learn_death(P[1],P[3]);
        assert_eq!(stresses(&world),[20,45,0,0]);
        assert_eq!(told(&world,ChronicleName::Grief),[(vec![P[0],P[3]],20),(vec![P[1],P[3]],45)]);
        assert_eq!([0,1,2].map(|at|holds(&world,P[at],GRIEVING)),[true,true,false]);
        assert_eq!(world.observe(P[0]).me.leisure.mourning_until,Some(4));
        let fade=fade(&world);
        world.players[2].nerve.stress=20;
        for day in 1..=3 {
            next_day(&mut world);
            assert_eq!(stresses(&world)[..2],[20,45],"day {day}");
            assert!(holds(&world,P[0],GRIEVING),"day {day}");
        }
        assert_eq!(world.players[2].nerve.stress,20u16.saturating_sub(3*fade),"whoever does not mourn settles as ever");
        next_day(&mut world);
        assert_eq!(stresses(&world)[..2],[20-fade,45-fade]);
        assert_eq!(world.observe(P[0]).me.leisure.mourning_until,None);
    }

    #[test]
    fn a_day_begun_rough_or_longing_for_home_weighs_on_a_person() {
        let mut world=world(2);
        world.players[0].traits.insert(LONGING,Permille::new(700));world.players[1].traits.insert(LONGING,Permille::new(600));
        world.apply_condition(P[0],ROUGH,1);
        next_day(&mut world);
        assert_eq!(stresses(&world),[5,0],"a night slept rough is felt in the morning");
        next_day(&mut world);
        assert_eq!(stresses(&world),[5u16.saturating_sub(fade(&world))+10,0],"only whoever longs for outside is homesick when its day comes round");
        assert_eq!([holds(&world,P[0],HOMESICK),holds(&world,P[1],HOMESICK)],[true,false]);
    }

    #[test]
    fn an_hour_of_a_pastime_eases_by_what_it_is_worth_to_this_person_here_and_today() {
        let mut world=world(1);
        let bath=world.content.pastimes[BATH.index()].clone();
        world.players[0].nerve.stress=50;
        act(&mut world,P[0],relax(BATH,1));
        // 14 an hour, in a town's bathhouse (comfort 2, 4% a point): 15.12.
        assert_eq!((world.players[0].nerve.stress,world.players[0].wallet,world.money_sinks),(35,285,15));
        assert!(holds(&world,P[0],CLEAN),"it leaves what it leaves");
        world.players[0].nerve.stress=50;
        act(&mut world,P[0],relax(BATH,1));
        // The second in a day is 15% staler: 12.85.
        assert_eq!(world.players[0].nerve.stress,38);
        // Two baths make a regular, who likes one a tenth more and then 6% more again.
        assert_eq!((world.players[0].nerve.leisure.lifestyle.clone(),told(&world,ChronicleName::LifestyleEarned)),(vec![(BATH_REGULAR,1)],vec![(vec![P[0]],i32::from(BATH_REGULAR.0))]));
        assert_eq!((world.enjoys(P[0],&bath),world.stat(P[0],Stat::Enjoys(BATH),1000)),(1166,1060));
        world.players[0].nerve.stress=50;
        act(&mut world,P[0],relax(BATH,1));
        // 14 × 1.166 × 0.70 × 1.08 = 12.34.
        assert_eq!(world.players[0].nerve.stress,38);
        let seen=world.observe(P[0]).me.leisure;
        assert_eq!((seen.recent.len(),seen.minutes_today,seen.lifestyle),(3,180,vec![SheetTrait {kind:BATH_REGULAR,level:1}]));
        world.validate_leisure().unwrap();
        let total:u64=world.players.iter().map(|player|u64::from(player.wallet)).sum();
        assert_eq!(total+world.money_sinks,world.money_initial+world.money_sources,"a fee leaves the world");
    }

    #[test]
    fn freshness_falls_with_each_repeat_inside_its_days_and_no_further_than_its_floor() {
        let rules=pack(1).leisure;
        let fresh=|recent:&[(PastimeId,u32)],today|freshness(&rules,recent.iter().copied(),BATH,today);
        assert_eq!(fresh(&[],5),1000);
        assert_eq!(fresh(&[(BATH,5),(DRINKING,5),(BATH,3)],5),700);
        assert_eq!(fresh(&[(BATH,2),(BATH,3)],5),850,"what was had three days ago is fresh again");
        assert_eq!(fresh(&[(BATH,5);6],5),400);
    }

    #[test]
    fn a_pastime_is_refused_where_what_it_needs_is_not() {
        let mut world=world(1);
        for (action,failure) in [(relax(BATH,0),Failure::InvalidParams),(relax(PastimeId(99),1),Failure::InvalidParams),(relax(SPARRING,1),Failure::NotAllowedHere),(relax(NAP,1),Failure::NotAllowedHere),(relax(WALK,1),Failure::NotAllowedHere)] {
            assert_eq!(refused(&mut world,P[0],action.clone()),Some(failure),"{action:?}");
        }
        world.players[0].wallet=10;world.money_sinks=290;
        assert_eq!(refused(&mut world,P[0],relax(BATH,1)),Some(Failure::InsufficientCol));
        world.players[0].wallet=300;world.money_sinks=0;world.players[0].sheet.age=19;
        assert_eq!(refused(&mut world,P[0],relax(DRINKING,1)),Some(Failure::NotAllowedHere),"nobody under twenty is served");
        // Out in the field at ten in the morning.
        world.players[0].body.location=FIELD;world.time=SimTime(MINUTES_PER_DAY-T0_MINUTE_OF_DAY+600);
        for pastime in [BATH,DRINKING] {assert_eq!(refused(&mut world,P[0],relax(pastime,1)),Some(Failure::NotAllowedHere));}
        assert_eq!(refused(&mut world,P[0],relax(NAP,1)),Some(Failure::NotAllowedHere),"nobody naps in a field that is still a danger to them");
        world.players[0].body.level=4;world.players[0].body.fatigue=500;world.players[0].nerve.stress=30;
        act(&mut world,P[0],relax(NAP,1));
        assert_eq!((world.players[0].nerve.stress,world.players[0].body.fatigue),(24,350),"a nap rests as well as eases");
        world.time=SimTime(2*MINUTES_PER_DAY-T0_MINUTE_OF_DAY+1200);
        assert_eq!(refused(&mut world,P[0],relax(NAP,1)),Some(Failure::NotAllowedHere),"nor by night");
        assert!(world.players[0].activity.is_none());
    }

    #[test]
    fn what_is_had_at_home_asks_the_home_for_it_and_a_home_saves_the_fee() {
        let mut world=world(1);
        let offers=|world:&World|world.observe(P[0]).here.life.leisure.pastimes;
        for pastime in [EVENING_IN,COOKING] {assert_eq!(refused(&mut world,P[0],relax(pastime,1)),Some(Failure::NotAllowedHere),"{pastime:?} without a home");}
        world.players[0].home.dwelling=Some(DwellingId(0));world.dwellings[0].tenants.push(P[0]);
        // The loft has a bath and no kitchen: the town's kitchen is no kitchen of one's own.
        let comfort=world.home_comfort(P[0]);
        assert_eq!(offers(&world),[PastimeOffer {pastime:BATH,fee:0,comfort},PastimeOffer {pastime:DRINKING,fee:24,comfort:2},PastimeOffer {pastime:EVENING_IN,fee:0,comfort}]);
        world.players[0].nerve.stress=30;
        act(&mut world,P[0],relax(BATH,1));
        assert_eq!((world.players[0].wallet,world.money_sinks),(300,0));
        world.players[0].body.location=FIELD;
        assert!(offers(&world).is_empty(),"a home is where it is");
    }

    #[test]
    fn a_view_is_found_by_searching_and_then_worth_the_walk() {
        let mut world=world(2);
        for player in &mut world.players {player.body.location=FIELD;}
        assert_eq!(refused(&mut world,P[0],relax(WALK,1)),Some(Failure::NotAllowedHere));
        world.explore_leisure(P[0],FIELD,EpisodeId(0));world.explore_leisure(P[0],FIELD,EpisodeId(1));world.explore_leisure(P[0],TOWN,EpisodeId(2));
        assert_eq!(told(&world,ChronicleName::VistaFound),[(vec![P[0]],0)]);
        let vista=world.content.runtime.fact(FactName::Vista).unwrap();
        assert_eq!(world.players[0].beliefs.iter().filter(|belief|belief.key.kind==vista).map(|belief|(belief.key.a,belief.value)).collect::<Vec<_>>(),[(u32::from(FIELD.0),1)]);
        assert_eq!(world.observe(P[0]).here.life.leisure.pastimes,[PastimeOffer {pastime:WALK,fee:0,comfort:0}]);
        assert!(world.observe(P[1]).here.life.leisure.pastimes.is_empty(),"someone who does not know of it sees nothing there");
        world.players[0].nerve.stress=30;
        act(&mut world,P[0],relax(WALK,1));
        assert_eq!(world.players[0].nerve.stress,21);
    }

    #[test]
    fn someone_warm_at_the_same_thing_in_the_same_place_is_company() {
        let mut world=world(3);
        warm(&mut world,P[0],P[1]);
        for player in &mut world.players {player.nerve.stress=60;}
        for id in [P[1],P[2]] {begin(&mut world,id,relax(DRINKING,2));}
        act(&mut world,P[0],relax(DRINKING,2));
        world.complete_episode(P[1]);world.complete_episode(P[2]);
        // 12 an hour for two hours in a tavern is 25.92; a quarter more in company is 32.4.
        assert_eq!(stresses(&world),[28,28,35]);
        let today=world.time.day();
        assert_eq!(world.players.iter().map(|player|player.nerve.leisure.company).collect::<Vec<_>>(),[Some((today,P[1])),Some((today,P[0])),None]);
    }

    #[test]
    fn temperament_makes_a_pastime_more_to_whoever_leans_its_way() {
        let mut world=world(2);
        let (bath,drinking)=(world.content.pastimes[BATH.index()].clone(),world.content.pastimes[DRINKING.index()].clone());
        // Three levels toward company, and four toward keeping to oneself.
        world.players[0].traits.insert(SOCIABILITY,Permille::new(800));world.players[1].traits.insert(SOCIABILITY,Permille::new(100));
        assert_eq!([P[0],P[1]].map(|id|(world.enjoys(id,&bath),world.enjoys(id,&drinking))),[(1000,1180),(1200,1000)]);
    }

    #[test]
    fn a_person_sees_what_can_be_had_where_they_stand_and_who_is_at_it() {
        let mut world=world(2);
        let offers=|world:&World|world.observe(P[0]).here.life.leisure;
        assert_eq!(offers(&world).pastimes,[PastimeOffer {pastime:BATH,fee:15,comfort:2},PastimeOffer {pastime:DRINKING,fee:24,comfort:2}]);
        assert_eq!((offers(&world).market_day,offers(&world).feast,offers(&world).at_leisure),(false,None,Vec::new()));
        begin(&mut world,P[1],relax(DRINKING,1));
        assert_eq!(offers(&world).at_leisure,Vec::new(),"a stranger at a pastime is one of the crowd");
        tie(&mut world,P[0],P[1],0);
        assert_eq!(offers(&world).at_leisure,[AtLeisure {player:P[1],pastime:DRINKING}],"someone known is seen at it");
        world.time=SimTime(5*MINUTES_PER_DAY);
        assert!(offers(&world).market_day);
        world.time=SimTime(20*MINUTES_PER_DAY);
        assert_eq!(offers(&world).feast,Some(FeastDayId(0)));
    }

    #[test]
    fn each_day_draws_its_weather_from_the_floors_shares() {
        let mut world=world(1);
        let draws=|world:&mut World|(1..=60u32).map(|day|{world.time=SimTime(day*MINUTES_PER_DAY);world.drawn_weather()}).collect::<Vec<_>>();
        let drawn=draws(&mut world);
        assert_eq!(drawn,draws(&mut world),"a day's weather is the day's, whenever it is asked for");
        let clear=drawn.iter().filter(|weather|**weather==Weather::Clear).count();
        assert!(drawn.iter().all(|weather|matches!(weather,Weather::Clear|Weather::Rain))&&(24..=48).contains(&clear),"{clear} clear days of 60 at six in ten");
        let mut other=World::new(&pack(1),battle_pack(),5);
        assert_ne!(drawn,draws(&mut other),"another world has its own weather");
        let mut bare=pack(1);bare.floor_lives.clear();
        let mut world=world_of(&bare);world.weather=Weather::Fog;
        next_day(&mut world);
        assert_eq!(world.weather(),Weather::Fog,"a pack that says nothing of its weather keeps the sky it has");
    }

    #[test]
    fn a_town_has_its_market_day_each_week_and_the_year_its_feasts() {
        let mut world=world(1);
        let market:Vec<u32>=(0..15).filter(|day|{world.time=SimTime(day*MINUTES_PER_DAY);world.is_market_day(TOWN)}).collect();
        assert_eq!(market,[5,12]);
        assert!(!world.is_market_day(FIELD));
        let content=&world.content;
        assert_eq!([20,21,385].map(|day|content.feast_on(day).map(|feast|feast.id)),[Some(FeastDayId(0)),None,Some(FeastDayId(0))]);
    }

    #[test]
    fn a_clear_day_eases_whoever_is_out_in_the_fields_as_it_begins() {
        for (weather,eased) in [(Weather::Clear,2),(Weather::Rain,0)] {
            let mut content=pack(2);content.floor_lives[0].weather=vec![(weather,1000)];
            let mut world=world_of(&content);
            world.players[0].body.location=FIELD;
            for player in &mut world.players {player.nerve.stress=30;}
            next_day(&mut world);
            let fade=fade(&world);
            assert_eq!((world.weather(),stresses(&world)),(weather,vec![30-fade-eased,30-fade]));
            assert_eq!(world.observe(P[0]).here.life.weather,weather);
        }
    }

    #[test]
    fn a_feast_day_is_worth_more_in_company_and_is_felt_by_whoever_spent_it_alone() {
        let mut world=world(3);
        warm(&mut world,P[0],P[1]);
        world.time=SimTime(20*MINUTES_PER_DAY-T0_MINUTE_OF_DAY+60);
        for id in [P[0],P[1]] {world.players[id.index()].nerve.stress=60;}
        begin(&mut world,P[1],relax(DRINKING,2));act(&mut world,P[0],relax(DRINKING,2));world.complete_episode(P[1]);
        // The 32.4 of an evening in company, and half again for the day: 48.6.
        assert_eq!(stresses(&world),[12,12,0]);
        assert!(holds(&world,P[0],GOOD),"easy in themselves and lately pleased, they are in good spirits");
        next_day(&mut world);
        assert_eq!(told(&world,ChronicleName::FeastKept),[(vec![P[0],P[1]],0)],"two who kept it together are told of once");
        assert_eq!(told(&world,ChronicleName::FeastAlone),[(vec![P[2]],0)]);
        assert_eq!(world.players[2].nerve.stress,6);
        next_day(&mut world);
        assert_eq!((told(&world,ChronicleName::FeastKept).len(),told(&world,ChronicleName::FeastAlone).len()),(1,1),"the day after a feast is no feast");
    }

    #[test]
    fn an_evening_at_the_taverns_talk_beside_someone_warm_is_company_and_keeps_a_feast() {
        let mut world=world(3);
        warm(&mut world,P[0],P[1]);
        world.time=SimTime(20*MINUTES_PER_DAY-T0_MINUTE_OF_DAY+60);
        world.sat_together(&[P[0],P[1],P[2]]);
        assert_eq!(world.players.iter().map(|player|player.nerve.leisure.company).collect::<Vec<_>>(),[Some((20,P[1])),Some((20,P[0])),None],"a stranger at the same table is no company");
        next_day(&mut world);
        assert_eq!((told(&world,ChronicleName::FeastKept),told(&world,ChronicleName::FeastAlone)),(vec![(vec![P[0],P[1]],0)],vec![(vec![P[2]],0)]));
    }

    #[test]
    fn what_happened_to_someone_is_read_from_the_chronicle_once_and_can_be_undone() {
        let mut world=world(2);let promise=standing(&mut world,P[1],P[0]);
        world.record(Receipt::LastingInjury {injured:P[0],injury:0},TOWN);
        world.record(Receipt::CommitmentKept {keeper:P[1],beneficiaries:vec![P[0]].into_iter().collect(),promise},TOWN);
        next_day(&mut world);
        assert_eq!(world.players.iter().map(|player|player.nerve.leisure.lifestyle.clone()).collect::<Vec<_>>(),[vec![(SCARRED,1)],vec![(OATHKEEPER,1)]]);
        assert_eq!(told(&world,ChronicleName::LifestyleEarned),[(vec![P[0]],i32::from(SCARRED.0)),(vec![P[1]],i32::from(OATHKEEPER.0))]);
        assert_eq!(world.stat(P[0],Stat::StressGainFrom(a2_base::ids::StressCauseId(StressCauseName::NearDeath as u16)),1000),500,"a way of life modifies stats as any trait does");
        // Something that happens as the day turns is read the day after, and never twice.
        world.record(Receipt::LastingInjury {injured:P[0],injury:0},TOWN);
        next_day(&mut world);next_day(&mut world);
        assert_eq!(world.players[0].nerve.leisure.earning.iter().map(|entry|entry.count).collect::<Vec<_>>(),[2]);
        world.record(Receipt::CommitmentBroken {breaker:P[1],wronged:vec![P[0]].into_iter().collect(),promise},TOWN);
        next_day(&mut world);
        assert!(world.players[1].nerve.leisure.lifestyle.is_empty());
        assert_eq!(told(&world,ChronicleName::LifestyleLost),[(vec![P[1]],i32::from(OATHKEEPER.0))]);
        world.validate_leisure().unwrap();
    }

    #[test]
    fn packed_lifestyle_demotion_changes_the_effort_to_regain_a_habit() {
        for (share,retained,regained) in [(500,1,true),(0,0,false)] {
            let mut world=world(1);std::sync::Arc::make_mut(&mut world.content).world_physics.lifestyle_demotion_share=share;
            world.count_pastime(P[0],BATH,60);world.count_pastime(P[0],BATH,60);
            assert_eq!(world.players[0].nerve.leisure.lifestyle,[(BATH_REGULAR,1)]);
            world.time=SimTime(10*MINUTES_PER_DAY);world.fade_lifestyles(P[0]);
            assert!(world.players[0].nerve.leisure.lifestyle.is_empty());
            assert_eq!(world.players[0].nerve.leisure.earning[0].count,retained);
            world.count_pastime(P[0],BATH,60);
            assert_eq!(world.players[0].nerve.leisure.lifestyle.contains(&(BATH_REGULAR,1)),regained);
        }
    }

    #[test]
    fn a_way_of_life_left_alone_slips_and_one_that_was_not_chosen_stays() {
        let mut world=world(1);
        act(&mut world,P[0],relax(BATH,1));act(&mut world,P[0],relax(BATH,1));
        world.record(Receipt::LastingInjury {injured:P[0],injury:0},TOWN);
        for _ in 0..9 {next_day(&mut world);}
        assert_eq!(world.players[0].nerve.leisure.lifestyle,[(BATH_REGULAR,1),(SCARRED,1)]);
        for _ in 0..3 {next_day(&mut world);}
        assert_eq!(world.players[0].nerve.leisure.lifestyle,[(SCARRED,1)]);
        assert_eq!(told(&world,ChronicleName::LifestyleLost),[(vec![P[0]],i32::from(BATH_REGULAR.0))]);
        world.validate_leisure().unwrap();
    }

    #[test]
    fn time_spent_at_what_a_pastime_is_through_another_verb_counts_toward_its_way_of_life() {
        let mut world=world(1);
        world.count_pastime(P[0],BATH,60);world.count_pastime(P[0],BATH,60);
        assert_eq!((world.players[0].nerve.leisure.lifestyle.clone(),world.players[0].nerve.leisure.recent.len(),world.players[0].nerve.stress),(vec![(BATH_REGULAR,1)],0,0));
    }

    #[test]
    fn an_outing_both_come_to_is_kept_warms_the_tie_and_is_theirs_to_have() {
        let mut world=world(2);
        warm(&mut world,P[0],P[1]);
        let window=Window {start:world.time,end:world.time.plus_minutes(120)};
        let plan=agreed(&mut world,P[0],P[1],Proposal::Outing {pastime:DRINKING,at:TOWN,window});
        assert_eq!(world.standing.commitments.get(plan.index()).expect("commitment ID is valid").phase,CPhase::Closed);
        assert!(world.standing.commitments.get(plan.index()).expect("commitment ID is valid").obligations.iter().all(|obligation|obligation.status==OStatus::Met));
        assert_eq!(told(&world,ChronicleName::OutingKept),[(vec![P[0],P[1]],i32::from(DRINKING.0))]);
        assert_eq!([(0,1),(1,0)].map(|(from,to)|world.players[from].relations.iter().find(|tie|tie.to==P[to]).unwrap().affinity.get()),[430,430]);
        let until=world.time.plus_minutes(180);
        assert_eq!(world.players.iter().map(|player|player.nerve.leisure.outing).collect::<Vec<_>>(),[Some((DRINKING,P[1],until)),Some((DRINKING,P[0],until))]);
        assert_eq!(world.observe(P[0]).me.leisure.outing,Some(OutingStatus {pastime:DRINKING,with:P[1],until}));
        begin(&mut world,P[1],relax(DRINKING,1));act(&mut world,P[0],relax(DRINKING,1));
        assert_eq!((world.players[0].nerve.leisure.outing,world.players[0].nerve.leisure.company),(None,Some((world.time.day(),P[1]))));
    }

    #[test]
    fn a_plan_to_spend_time_together_is_refused_when_it_is_no_such_thing() {
        let mut world=world(2);
        let window=Window {start:world.time,end:world.time.plus_minutes(120)};
        let outing=|pastime|Proposal::Outing {pastime,at:TOWN,window:window.clone()};
        for pastime in [NAP,SPARRING,PastimeId(99)] {assert_eq!(world.propose(P[0],P[1],outing(pastime),None),Err(Failure::InvalidParams),"{pastime:?}");}
        assert_eq!(world.propose(P[0],P[1],Proposal::Spar {at:FIELD,window:window.clone()},None),Err(Failure::NotAllowedHere),"a bout is fought where nothing else will join it");
        world.time=SimTime(200);
        assert_eq!(world.propose(P[0],P[1],outing(DRINKING),None),Err(Failure::InvalidParams),"its time has gone");
        assert!(world.standing.commitments.is_empty()&&world.standing.messages.is_empty());
    }

    #[test]
    fn whoever_does_not_come_broke_their_word_and_a_plan_nobody_came_to_lapses() {
        let window=Window {start:SimTime(60),end:SimTime(120)};
        let mut world=world(2);
        let plan=agreed(&mut world,P[0],P[1],Proposal::Outing {pastime:DRINKING,at:TOWN,window:window.clone()});
        world.players[1].body.location=FIELD;
        world.run_until(SimTime(120));
        assert_eq!(world.standing.commitments.get(plan.index()).expect("commitment ID is valid").obligations.iter().map(|obligation|obligation.status.clone()).collect::<Vec<_>>(),[OStatus::Met,OStatus::Broken(BreakReason::NoShow)]);
        assert_eq!(told(&world,ChronicleName::OutingBroken),[(vec![P[1],P[0]],i32::from(DRINKING.0))]);
        assert_eq!(stresses(&world),[15,15],"it weighs on the one who waited and on the one who did not come");

        let mut world=world_of(&pack(2));
        let plan=agreed(&mut world,P[0],P[1],Proposal::Spar {at:TOWN,window});
        for player in &mut world.players {player.body.location=FIELD;}
        world.run_until(SimTime(120));
        assert!(world.standing.commitments.get(plan.index()).expect("commitment ID is valid").obligations.iter().all(|obligation|obligation.status==OStatus::Void));
        assert_eq!((stresses(&world),told(&world,ChronicleName::OutingBroken).len(),told(&world,ChronicleName::CommitmentBroken).len()),(vec![0,0],0,0));
    }

    #[test]
    fn whoever_did_not_come_is_recorded_with_the_plan_that_kept_them_and_the_company_they_like() {
        let mut world=world(2);
        let window=Window {start:SimTime(60),end:SimTime(120)};
        agreed(&mut world,P[0],P[1],Proposal::Outing {pastime:DRINKING,at:TOWN,window});
        world.players[1].body.location=FIELD;
        world.players[1].mind.traits=vec![a2_protocol::TraitStatus {kind:TraitId(1),value:Permille::new(400)}];
        let plan=[a2_protocol::Reason {reference:a2_protocol::ReasonRef::Trait(TraitId(0)),weight:300},a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(EventId(0)),weight:1000}];
        world.players[1].mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method:MethodId(0),step:0,steps:a2_base::FixedVec::new(),last_step_at:SimTime::ZERO,assumptions:a2_base::FixedVec::new(),utility:0,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:plan.into_iter().collect()}).into();
        world.run_until(SimTime(120));
        let broken=world.chronicle.iter().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::OutingBroken)).expect("the outing was not kept");
        assert_eq!(world.content.chronicle_kinds[broken.kind.index()].schema.decided_by.as_deref(),Some("absentee"));
        assert_eq!(broken.reasons,vec![
            a2_protocol::Reason {reference:a2_protocol::ReasonRef::Trait(TraitId(0)),weight:300},
            a2_protocol::Reason {reference:a2_protocol::ReasonRef::Trait(TraitId(1)),weight:-400},
        ],"the plan they were on is for staying away and the company they like is against; the plan's own causes are not reasons here");
    }

    #[test]
    fn an_accepted_party_invitation_that_nobody_joins_lapses_without_betrayal() {
        let mut world=world(2);
        warm(&mut world,P[0],P[1]);
        world.propose(P[0],P[1],Proposal::PartyInvite,None).unwrap();
        let message=*world.players[1].standing.inbox.last().unwrap();
        for player in &mut world.players {player.body.location=FIELD;}
        world.reply(P[1],message,true).unwrap();
        let plan=world.standing.messages[message.index()].commitment;
        let deadline=world.standing.commitments.get(plan.index()).expect("commitment ID is valid").window.end;

        world.run_until(deadline);

        assert!(world.standing.commitments.get(plan.index()).expect("commitment ID is valid").obligations.iter().all(|obligation|obligation.status==OStatus::Void));
        assert!(told(&world,ChronicleName::CommitmentBroken).is_empty());
        assert_eq!(stresses(&world),[0,0]);
    }

    #[test]
    fn a_promise_the_rules_failed_for_someone_who_came_is_not_theirs_to_answer_for() {
        let mut world=world(2);
        let promise=standing(&mut world,P[0],P[1]);
        for id in [P[0],P[1]] {world.record(Receipt::CommitmentKept {keeper:id,beneficiaries:vec![].into_iter().collect(),promise},TOWN);}
        let plan=agreed(&mut world,P[0],P[1],Proposal::Meet {at:TOWN,window:Window {start:SimTime(60),end:SimTime(120)}});
        world.players[1].body.location=FIELD;
        world.run_until(SimTime(120));
        // Whoever came to any agreement to meet kept their word; the one who was elsewhere broke theirs.
        assert_eq!(world.standing.commitments.get(plan.index()).expect("commitment ID is valid").obligations.iter().map(|obligation|obligation.status.clone()).collect::<Vec<_>>(),[OStatus::Met,OStatus::Broken(BreakReason::NoShow)]);
        assert_eq!((told(&world,ChronicleName::CommitmentBroken).iter().map(|(actors,_)|actors[0]).collect::<Vec<_>>(),told(&world,ChronicleName::CommitmentKept).iter().filter(|(actors,_)|actors.len()>1).map(|(actors,_)|actors[0]).collect::<Vec<_>>()),(vec![P[1]],vec![P[0]]));
        assert_eq!(stresses(&world),[15,15],"once for the one who waited, once for the one who did not come");
        // A meeting nobody came to lapses, and nobody is wronged by it.
        let mut nobody=self::world(2);
        let lapsed=agreed(&mut nobody,P[0],P[1],Proposal::Meet {at:TOWN,window:Window {start:SimTime(60),end:SimTime(120)}});
        for player in &mut nobody.players {player.body.location=FIELD;}
        nobody.run_until(SimTime(120));
        assert!(nobody.standing.commitments.get(lapsed.index()).expect("commitment ID is valid").obligations.iter().all(|obligation|obligation.status==OStatus::Void));
        assert_eq!(stresses(&nobody),[0,0]);
        next_day(&mut world);
        assert_eq!(world.players.iter().map(|player|player.nerve.leisure.lifestyle.clone()).collect::<Vec<_>>(),[vec![(OATHKEEPER,2)],Vec::new()],"the one who came has one more promise kept, and only the one who was elsewhere broke their word");
    }

    #[test]
    fn a_bout_is_a_real_fight_to_the_first_clean_blow_and_leaves_no_mark() {
        let mut world=world(2);
        warm(&mut world,P[0],P[1]);
        let before:Vec<_>=world.players.iter().map(|player|(player.body.hp,player.fighting.injuries.clone(),player.nerve.stress)).collect();
        let (gear,practice)=(world.items.clone(),world.players.iter().map(|player|player.fighting.build.proficiency.clone()).collect::<Vec<_>>());
        let window=Window {start:world.time,end:world.time.plus_minutes(120)};
        let plan=agreed(&mut world,P[0],P[1],Proposal::Spar {at:TOWN,window});
        assert_eq!(world.standing.commitments.get(plan.index()).expect("commitment ID is valid").phase,CPhase::Closed);
        let bouts=told(&world,ChronicleName::Spar);
        assert_eq!(bouts.len(),1);
        let mut fought=bouts[0].0.clone();fought.sort();
        assert_eq!(fought,[P[0],P[1]]);
        assert_eq!(world.players.iter().map(|player|(player.body.hp,player.fighting.injuries.clone(),player.nerve.stress)).collect::<Vec<_>>(),before,"nothing a bout does to a body or a nerve leaves the ring");
        assert_eq!(world.items,gear,"nor to a blade");
        assert_ne!(world.players.iter().map(|player|player.fighting.build.proficiency.clone()).collect::<Vec<_>>(),practice,"what it leaves is practice with the weapon in hand");
        assert_eq!((world.fight_count,world.fights.len()),(1,1));
        assert_eq!((world.fights[0].count,world.fights[0].players.clone()),(0,vec![P[0],P[1]]));
        for (who,with) in [(0,1),(1,0)] {
            let leisure=&world.players[who].nerve.leisure;
            assert_eq!((leisure.recent.iter().map(|had|had.pastime).collect::<Vec<_>>(),leisure.company),(vec![SPARRING],Some((world.time.day(),P[with]))));
        }
        world.validate_fights().expect("the bout kept is the bout fought");
        world.validate_leisure().unwrap();
    }

    #[test]
    fn a_snapshot_keeps_what_leisure_has_been() {
        let (content,battle)=(pack(2),battle_pack());
        let mut world=world_of(&content);
        act(&mut world,P[0],relax(BATH,1));act(&mut world,P[0],relax(BATH,1));
        world.players[1].nerve.stress=world.stress_top();world.strain(P[1],StressCauseName::Betrayed);
        world.weather=Weather::Rain;
        let restored=World::restore(&content,battle,&world.snapshot()).unwrap();
        assert_eq!(restored.hash(),world.hash());
        assert_eq!((restored.players[0].nerve.leisure.clone(),restored.players[1].nerve.leisure.clone(),restored.weather()),(world.players[0].nerve.leisure.clone(),world.players[1].nerve.leisure.clone(),Weather::Rain));
    }
    #[test]
    fn packed_withdrawal_onset_changes_daily_stress_settling() {
        let settles=|onset:u32| {
            let mut content=pack(1);let habit=HabitId(u16::try_from(content.habits.len()).unwrap());
            content.habits.push(a2_content::HabitDef {id:habit,name:"dependence".into(),title:"Dependence".into(),describe:String::new(),gain_per_use:0,fade_per_day:0,tolerance_at:400,dependence_at:700,without:GRIEVING,dry_days_to_clear:10});
            content.world_physics.withdrawal_hold_after_days=onset;
            let mut world=world_of(&content);let last_use_day=world.time.day();
            world.players[0].habits.push(crate::state::HabitState {kind:habit,level:800,last_use_day});
            world.players[0].nerve.stress=50;world.time=world.time.plus_minutes(MINUTES_PER_DAY);
            let fading=fade(&world);world.mend();
            (world.observe(P[0]).me.stress,fading)
        };
        let (ordinary,fading)=settles(2);
        assert!(fading>0);assert_eq!(ordinary,50-fading);
        assert_eq!(settles(1).0,50,"earlier withdrawal holds the day's stress before it can settle");
    }

}

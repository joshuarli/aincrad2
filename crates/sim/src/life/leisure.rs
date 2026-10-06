//! Nerve and leisure: what puts stress on a person and what eases it, the pastimes and
//! the days they are had on, and what a person comes to be known for by how they live.

use a2_base::ids::*;
use a2_base::fixed::{mul_div, Permille};
use a2_base::{SimTime, Weather};
use a2_content::runtime::{ChronicleName, DriftName, FactName, RelRuleName, TraitName};
use a2_content::stats::{ConditionSlot, Stat, StressCause};
use a2_content::{Company, Content, DwellingFeature, ItemKind, LeisureDef, LifestyleDef, LifestyleSource, LifestyleUnit, LocationKind, PastimeDef, PastimeGift, PastimeNeed, PastimeWant, TemperamentEnd};
use a2_protocol::{Action, AtLeisure, Failure, LeisureStatus, LocalLeisure, OutingStatus, PastimeDone, PastimeOffer, Proposal, SheetTrait, Window};
use serde::{Deserialize, Serialize};
use crate::rng::{stream, RngTag};
use crate::state::{BreakReason, CPhase, Commitment, Duty, EventKind, FactKey, Belief, Obligation, OStatus, Player, Source};
use crate::World;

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
    /// The days a pastime was had on, as far as any rule counted them.
    pub fn days_at(&self,content:&Content,pastime:PastimeId)->u8 {
        self.earning.iter().filter(|entry|content.lifestyles[usize::from(entry.rule)].source==LifestyleSource::Pastime(pastime)).map(|entry|entry.days).max().unwrap_or(0)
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

/// How much a person enjoys a pastime, permille of the ordinary: more for each level of a
/// trait the pastime is liked by, more for each level they lean toward an end of
/// temperament it suits, and then as their own stat for it says. `held` is the level a
/// trait is held at, `leaning` where they stand on an axis, `stat` their value of a stat.
pub(crate) fn enjoyment(content:&Content,pastime:&PastimeDef,held:impl Fn(TraitId)->u8,leaning:impl Fn(TraitId)->Option<Permille>,stat:impl Fn(Stat,i32)->i32)->i64 {
    let mut liking=1000i64;
    for &(liked,amount) in &pastime.liked_by {liking+=i64::from(held(liked))*i64::from(amount);}
    if let Some(taste)=content.taste(pastime.id) {
        for &(axis,high,amount) in &taste.temperament {
            let Some(value)=leaning(axis) else {continue;};
            let (end,level)=content.temperament_level(value);
            if (end==TemperamentEnd::High)==high {liking+=i64::from(level)*i64::from(amount);}
        }
    }
    i64::from(stat(Stat::Enjoys(pastime.id),i32::try_from(liking).expect("a liking fits"))).max(0)
}
/// How fresh a pastime is to someone who has had `recent`, permille: each time it was had
/// within the window takes a share off, down to the floor.
pub(crate) fn freshness(rules:&LeisureDef,recent:impl Iterator<Item=(PastimeId,u32)>,pastime:PastimeId,today:u32)->i64 {
    let repeats=recent.filter(|(had,day)|*had==pastime&&today.saturating_sub(*day)<u32::from(rules.fresh_days)).count();
    (1000-i64::from(rules.stale_per_repeat)*i64::try_from(repeats).expect("few pastimes are remembered")).max(i64::from(rules.stale_floor))
}
/// What `minutes` of a pastime eases, in thousandths of a point of stress, so that someone
/// comparing two pastimes sees differences a whole point would hide.
pub(crate) fn eases(rules:&LeisureDef,pastime:&PastimeDef,minutes:u32,enjoys:i64,fresh:i64,company:bool,comfort:u8,feast:bool)->i64 {
    let mut worth=i64::from(pastime.eases_per_hour)*i64::from(minutes)*1000;
    for share in [enjoys,fresh,1000+if company {i64::from(rules.company_bonus)} else {0},1000+i64::from(comfort)*i64::from(rules.comfort_step),1000+if feast {i64::from(rules.feast_bonus)} else {0}] {worth=mul_div(worth,share,1000);}
    mul_div(worth,1,60)
}
/// Whether a pastime is ever had in company: one had alone is worth no more for it.
pub(crate) fn shared(pastime:&PastimeDef)->bool {pastime.company!=Company::Alone}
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
        let (leisure,today)=(&player.leisure,self.time.day());
        LeisureStatus {lifestyle:leisure.lifestyle.iter().map(|&(kind,level)|SheetTrait {kind,level}).collect(),recent:leisure.recent.iter().map(|had|PastimeDone {pastime:had.pastime,day:had.day}).collect(),
            minutes_today:if leisure.minutes.0==today {leisure.minutes.1} else {0},withdrawn_until:Some(leisure.withdrawn_until).filter(|until|*until>today),mourning_until:Some(leisure.mourning_until).filter(|until|*until>today),
            outing:leisure.outing.filter(|(_,_,until)|*until>self.time).map(|(pastime,with,until)|OutingStatus {pastime,with,until}),asked_day:leisure.asked_day}
    }
    /// What leisure finds where someone stands: the pastimes they could begin now, and who is at one.
    pub(crate) fn observe_leisure_here(&self,player:&Player)->LocalLeisure {
        if !player.is_alive()||self.content.pastimes.is_empty() {return LocalLeisure::default();}
        let here=player.body.location;
        let others=||self.players.iter().filter(|other|other.id!=player.id&&other.is_alive()&&other.body.location==here);
        LocalLeisure {withdrawn:others().filter(|other|self.withdrawn(other)).map(|other|other.id).collect(),market_day:self.is_market_day(here),feast:self.content.feast_on(self.time.day()).map(|feast|feast.id),
            pastimes:self.content.pastimes.iter().filter_map(|pastime|{self.pastime_hour(player,pastime).ok()?;let place=self.pastime_place(player,pastime).ok()?;Some(PastimeOffer {pastime:pastime.id,fee:place.fee,comfort:place.comfort})}).collect(),
            at_leisure:others().filter_map(|other|match other.activity.as_ref().map(|activity|&activity.action) {Some(Action::Relax {pastime,..})=>Some(AtLeisure {player:other.id,pastime:*pastime}),_=>None}).collect()}
    }
    /// Whether someone's nerve has broken and still keeps them to themselves.
    pub(crate) fn withdrawn(&self,player:&Player)->bool {player.leisure.withdrawn_until>self.time.day()}

    // ── The day ──────────────────────────────────────────────────────────────

    pub(crate) fn day_leisure(&mut self) {
        self.weather=self.drawn_weather();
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
            let shaken=shaken_at.is_some_and(|base|i32::from(self.players[raw].stress)>=self.stat(id,Stat::ShakenAt,base));
            let here=content.locations[self.players[raw].body.location.index()].kind;
            let player=&mut self.players[raw];
            player.leisure.days=player.leisure.days.saturating_add(1);
            if shaken {player.leisure.shaken_days=player.leisure.shaken_days.saturating_add(1);}
            // A clear day is felt by whoever is out under it as it begins.
            if self.weather==Weather::Clear&&here==LocationKind::Field {player.stress=player.stress.saturating_sub(rules.clear_eases);}
            let held:Vec<ConditionId>=player.conditions.iter().map(|held|held.kind).collect();
            for &(condition,cause) in &rules.daily {if held.contains(&condition) {self.strain(id,cause);}}
            if held.iter().any(|kind|content.habits.iter().any(|habit|habit.without==*kind)) {self.strain(id,StressCause::Craving);}
            if let (Some(homesick),Some(longing))=(&rules.homesick,longing)&&homesick.every_days>0&&today>0&&today.is_multiple_of(u32::from(homesick.every_days))
                &&self.players[raw].traits.get(&longing).is_some_and(|value|i32::from(value.get())>=i32::from(homesick.from)) {
                self.strain(id,StressCause::Homesick);
                if self.mood_is_free(id,homesick.condition) {self.apply_condition(id,homesick.condition,1);}
            }
            if let Some((yesterday,feast))=feast {self.feast_kept(id,yesterday,feast);}
            // A roof of one's own, and people under it, make this world more of a home.
            if week_begins&&let Some(dwelling)=self.players[raw].home.dwelling {
                self.apply_drift(id,DriftName::Housed);
                if self.dwellings[dwelling.index()].tenants.len()>1 {self.apply_drift(id,DriftName::Household);}
            }
            self.fade_lifestyles(id);
            self.nerve_day(id);
        }
    }
    pub(crate) fn spawn_leisure(&mut self,_player:PlayerId) {}

    /// One draw a day from the floor's shares. A pack that says nothing of its weather keeps the sky it has.
    fn drawn_weather(&self)->Weather {
        let Some(life)=self.content.floor_lives.first() else {return self.weather;};
        let total:u32=life.weather.iter().map(|(_,share)|u32::from(*share)).sum();
        if total==0 {return self.weather;}
        let roll=stream(self.seed,RngTag::Weather,u64::from(self.time.day()),u64::from(life.floor)).range(0,total);
        let mut reached=0;
        life.weather.iter().find(|(_,share)|{reached+=u32::from(*share);roll<reached}).map(|(kind,_)|*kind).expect("a roll below the whole falls in a share")
    }
    /// Whether today is market day in a town: the day of the week its square fills.
    pub fn is_market_day(&self,location:LocationId)->bool {self.content.town(location).and_then(|town|town.market_day).is_some_and(|day|self.time.day()%7==u32::from(day))}
    /// Today's weather, the same everywhere.
    pub fn weather(&self)->Weather {self.weather}

    // ── Stress in ────────────────────────────────────────────────────────────

    /// Says that something put stress on someone. Every part of the world says so here
    /// and nowhere else: the cause's authored amount, scaled by how hard things land on
    /// this person and how hard this cause does.
    pub fn strain(&mut self,player:PlayerId,cause:StressCause) {self.strain_by(player,cause,i64::from(self.content.leisure.strain_of(cause)));}
    fn strain_by(&mut self,player:PlayerId,cause:StressCause,amount:i64) {
        if amount<=0||!self.players[player.index()].is_alive() {return;}
        let felt=mul_div(mul_div(amount,self.rate(player,Stat::StressGain),1000),self.rate(player,Stat::StressGainFrom(cause)),1000);
        let top=i64::from(self.stress_top());
        let stress=&mut self.players[player.index()].stress;
        *stress=u16::try_from((i64::from(*stress)+felt).min(top.max(i64::from(*stress)))).expect("stress fits");
        self.settle_nerve(player);
    }
    /// The top of the scale stress is kept on: the fight rules' own where there are any,
    /// and otherwise the level at which a nerve breaks.
    fn stress_top(&self)->u16 {
        match self.battle.core.stress {
            Some(gauge)=>u16::try_from(self.battle.gauges[gauge.index()].max_base.max(0)).expect("a stress scale fits"),
            None=>self.content.leisure.broken.as_ref().map_or(u16::MAX,|broken|broken.at),
        }
    }
    /// Whether the day's fade passes this person by: they mourn, or want something they depend on.
    pub(crate) fn stress_held(&self,id:PlayerId)->bool {
        let (player,today)=(&self.players[id.index()],self.time.day());
        today<player.leisure.mourning_until||player.habits.iter().any(|known|{
            let habit=&self.content.habits[known.kind.index()];
            let dry=today.saturating_sub(known.last_use_day);
            known.level.saturating_sub(habit.fade_per_day)>=habit.dependence_at&&dry>=2&&dry<u32::from(habit.dry_days_to_clear)
        })
    }
    /// Someone's word was broken: it weighs on whoever broke it and on whoever it was given
    /// to, and a plan to spend time together that came to nothing is told as that.
    pub(crate) fn word_broken(&mut self,commitment:CommitmentId,by:PlayerId,others:&[PlayerId],reason:&BreakReason) {
        self.strain(by,if *reason==BreakReason::InsufficientCol {StressCause::Debt} else {StressCause::Betrayed});
        for &other in others {self.strain(other,StressCause::Betrayed);}
        let (pastime,location)=match &self.commitments[commitment.index()] {
            Commitment {proposal:Proposal::Outing {pastime,at,..},..}=>(i32::from(pastime.0),*at),
            Commitment {proposal:Proposal::Spar {at,..},..}=>match self.content.pastimes.iter().find(|pastime|pastime.needs==Some(PastimeNeed::Partner)) {Some(bout)=>(i32::from(bout.id.0),*at),None=>return},
            _=>return,
        };
        let mut actors=vec![by];actors.extend(others.iter().copied().take(1));
        self.record(ChronicleName::OutingBroken,actors,location,None,Some(commitment),pastime);
    }
    pub(crate) fn death_leisure(&mut self,dead:PlayerId) {
        let content=self.content.clone();
        let Some(grief)=&content.leisure.grief else {return;};
        let (today,base,location)=(self.time.day(),i64::from(content.leisure.strain_of(StressCause::FriendDied)),self.players[dead.index()].body.location);
        for raw in 0..self.players.len() {
            let player=&self.players[raw];
            if !player.is_alive() {continue;}
            let Some(tie)=player.relations.binary_search_by_key(&dead,|tie|tie.to).ok().map(|at|&player.relations[at]) else {continue;};
            let warmth=i64::from(tie.affinity.get());
            if warmth<i64::from(grief.from) {continue;}
            let id=player.id;
            // From the cause's own amount, for a tie just warm enough, to the most for the warmest there can be.
            let amount=base+mul_div((i64::from(grief.warmest)-base).max(0),warmth-i64::from(grief.from),(1000-i64::from(grief.from)).max(1));
            self.players[raw].leisure.mourning_until=today+u32::from(grief.days)+1;
            self.record(ChronicleName::Grief,vec![id,dead],location,None,None,i32::try_from(amount).expect("a grief fits"));
            self.strain_by(id,StressCause::FriendDied,amount);
            if !self.withdrawn(&self.players[raw]) {self.apply_condition(id,grief.condition,1);}
            self.apply_drift(id,DriftName::Bereaved);
        }
    }

    // ── Stress out, and what it does ─────────────────────────────────────────

    fn holds(&self,id:PlayerId,condition:ConditionId)->bool {self.players[id.index()].conditions.iter().any(|held|held.kind==condition)}
    /// Whether a mood may be put on someone without pushing out another they hold.
    fn mood_is_free(&self,id:PlayerId,mood:ConditionId)->bool {
        self.players[id.index()].conditions.iter().all(|held|held.kind==mood||self.content.conditions[held.kind.index()].slot!=Some(ConditionSlot::Mood))
    }
    /// What stress has come to for someone, as soon as it has: at the top a nerve breaks,
    /// and they keep to town for some days; short of that they are worn down.
    fn settle_nerve(&mut self,id:PlayerId) {
        let content=self.content.clone();
        let (rules,today,stress)=(&content.leisure,self.time.day(),self.players[id.index()].stress);
        let withdrawn=self.withdrawn(&self.players[id.index()]);
        if let Some(broken)=&rules.broken&&stress>=broken.at&&!withdrawn {
            self.players[id.index()].leisure.withdrawn_until=today+u32::from(broken.days)+1;
            self.apply_condition(id,broken.condition,1);
            self.record(ChronicleName::NerveBroken,vec![id],self.players[id.index()].body.location,None,None,i32::from(stress));
        } else if let Some(worn)=&rules.worn_down&&stress>=worn.at&&!withdrawn&&today>=self.players[id.index()].leisure.mourning_until&&!self.holds(id,worn.condition) {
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
        let leisure=&self.players[id.index()].leisure;
        let (withdrawn_until,mourning)=(leisure.withdrawn_until,today<leisure.mourning_until);
        if let Some(broken)=&rules.broken&&withdrawn_until>0 {
            if today<withdrawn_until {self.apply_condition(id,broken.condition,1);return;}
            if self.players[id.index()].stress>=broken.at {
                // Still at the top: the days begin again, and nothing new is told of it.
                self.players[id.index()].leisure.withdrawn_until=today+u32::from(broken.days)+1;self.apply_condition(id,broken.condition,1);return;
            }
            self.players[id.index()].leisure.withdrawn_until=0;
            self.record(ChronicleName::NerveMended,vec![id],self.players[id.index()].body.location,None,None,i32::from(self.players[id.index()].stress));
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
        let pleased=player.leisure.recent.last().is_some_and(|had|had.day+1>=today);
        let wanting=player.conditions.iter().any(|held|rules.unfed.contains(&held.kind)||rules.unrested.contains(&held.kind));
        if player.stress<good.at&&pleased&&!wanting&&player.body.fatigue<content.tuning.fatigue_penalty_at&&today>=player.leisure.mourning_until&&self.mood_is_free(id,good.condition) {self.apply_condition(id,good.condition,1);}
    }

    // ── Pastimes ─────────────────────────────────────────────────────────────

    fn knows_vista(&self,player:&Player,location:LocationId)->bool {
        let Some(kind)=self.content.runtime.fact(FactName::Vista) else {return false;};
        player.beliefs.binary_search_by_key(&FactKey {kind,a:u32::from(location.0),b:0},|belief|belief.key).is_ok_and(|at|player.beliefs[at].value==1)
    }
    /// Where someone would have a pastime, if what it needs is where they stand.
    fn pastime_place(&self,player:&Player,pastime:&PastimeDef)->Result<Place,Failure> {
        let (content,here)=(&self.content,player.body.location);
        let town=content.town(here);
        let home=player.home.dwelling.map(|dwelling|&content.dwellings[dwelling.index()]).filter(|dwelling|dwelling.location==here);
        let own=||Place {fee:0,comfort:self.home_comfort(player.id)};
        let public=|charge:u32|Place {fee:charge.max(u32::from(pastime.fee)),comfort:content.leisure.town_comfort};
        let open=Place {fee:u32::from(pastime.fee),comfort:0};
        let mut place=match pastime.needs {
            None=>open,
            Some(PastimeNeed::Tavern)=>{town.ok_or(Failure::NotAllowedHere)?;public(0)},
            Some(PastimeNeed::Feature(feature))=>if home.is_some_and(|dwelling|dwelling.features.contains(&feature)) {own()} else {
                let town=town.ok_or(Failure::NotAllowedHere)?;
                public(match feature {DwellingFeature::Bath=>u32::from(town.bathhouse_fee.ok_or(Failure::NotAllowedHere)?),DwellingFeature::Kitchen=>u32::from(town.kitchen_fee),_=>return Err(Failure::NotAllowedHere)})
            },
            // A hidden water is found by those who fish it; nobody idles at one they were only told of.
            Some(PastimeNeed::Water)=>if content.waters.iter().any(|water|water.location==here&&!water.hidden) {open} else {return Err(Failure::NotAllowedHere);},
            Some(PastimeNeed::Vista)=>if content.vistas.iter().any(|vista|vista.location==here)&&self.knows_vista(player,here) {open} else {return Err(Failure::NotAllowedHere);},
            // A bout is proposed to someone and fought when both have come.
            Some(PastimeNeed::Partner)=>return Err(Failure::NotAllowedHere),
        };
        for want in content.taste(pastime.id).map_or(&[][..],|taste|&taste.wants) {
            match want {
                PastimeWant::Home=>{if home.is_none() {return Err(Failure::NotAllowedHere);}place=own();},
                PastimeWant::Field=>{let field=&content.locations[here.index()];if field.kind!=LocationKind::Field||field.level_max>u16::from(player.body.level) {return Err(Failure::NotAllowedHere);}},
                PastimeWant::Book=>if !player.inventory.keys().any(|kind|content.items[kind.index()].kind==ItemKind::Book)&&!player.unique_items.iter().any(|item|matches!(content.items[self.items[item.index()].kind.index()].kind,ItemKind::Book|ItemKind::Guide)) {return Err(Failure::MissingItems);},
                PastimeWant::Daylight|PastimeWant::MarketDay=>{},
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
        self.players[id.index()].wallet-=place.fee;self.money_sinks+=u64::from(place.fee);
        let with=if shared(def) {self.company_at(id,pastime,SimTime(self.time.0.saturating_sub(minutes)))} else {None};
        self.had(id,def,minutes,place.comfort,with);
        Ok(())
    }
    /// Someone warm to `id` who is at the same pastime in the same place, or has finished
    /// it there since `since`: the first by id.
    fn company_at(&self,id:PlayerId,pastime:PastimeId,since:SimTime)->Option<PlayerId> {
        let (me,from)=(&self.players[id.index()],self.content.leisure.company_from);
        me.relations.iter().filter(|tie|tie.friend||tie.affinity.get()>=from).map(|tie|&self.players[tie.to.index()]).find(|other|other.is_alive()&&other.body.location==me.body.location
            &&(matches!(other.activity.as_ref().map(|activity|&activity.action),Some(Action::Relax {pastime:theirs,..}) if *theirs==pastime)||other.leisure.last.is_some_and(|(theirs,at,ended)|theirs==pastime&&at==me.body.location&&ended>=since))).map(|other|other.id)
    }
    /// How much `id` enjoys a pastime, permille of the ordinary.
    pub fn enjoys(&self,id:PlayerId,pastime:&PastimeDef)->i64 {
        let player=&self.players[id.index()];
        enjoyment(&self.content,pastime,|kind|player.sheet.traits.iter().chain(&player.leisure.lifestyle).find(|held|held.0==kind).map_or(0,|held|held.1),|axis|player.traits.get(&axis).copied(),|stat,base|self.stat(id,stat,base))
    }
    /// Someone has had `minutes` of a pastime: stress eases, the pastime leaves its
    /// condition and gives what it also gives, and it is remembered and counted.
    fn had(&mut self,id:PlayerId,pastime:&PastimeDef,minutes:u32,comfort:u8,with:Option<PlayerId>) {
        let content=self.content.clone();
        let (rules,today,taste)=(&content.leisure,self.time.day(),content.taste(pastime.id));
        let fresh=freshness(rules,self.players[id.index()].leisure.recent.iter().map(|had|(had.pastime,had.day)),pastime.id,today);
        let feast=taste.is_some_and(|taste|taste.feast)&&content.feast_on(today).is_some();
        let eased=mul_div(eases(rules,pastime,minutes,self.enjoys(id,pastime),fresh,with.is_some(),comfort,feast),1,1000);
        let here=self.players[id.index()].body.location;
        let player=&mut self.players[id.index()];
        player.stress=u16::try_from((i64::from(player.stress)-eased).max(0)).expect("stress fits");
        let leisure=&mut player.leisure;
        if leisure.recent.len()>=RECENT_PASTIMES {leisure.recent.remove(0);}
        leisure.recent.push(Had {pastime:pastime.id,day:today});
        leisure.last=Some((pastime.id,here,self.time));
        let already=if leisure.minutes.0==today {leisure.minutes.1} else {0};
        leisure.minutes=(today,already.saturating_add(u16::try_from(minutes).unwrap_or(u16::MAX)));
        if let Some(with)=with {leisure.company=Some((today,with));}
        if leisure.outing.is_some_and(|(planned,..)|planned==pastime.id) {leisure.outing=None;}
        if let Some(left)=pastime.leaves {self.apply_condition(id,left,1);}
        match pastime.also_gives {
            Some(PastimeGift::Skill(skill))=>self.grow_skill_of(id,skill,u16::try_from(mul_div(i64::from(rules.practice_per_hour),i64::from(minutes),60)).expect("practice fits")),
            Some(PastimeGift::Habit(habit))=>self.use_habit(id,habit),
            None=>{},
        }
        if taste.is_some_and(|taste|taste.rests) {
            let rested=mul_div(i64::from(minutes)*i64::from(content.tuning.rest_fatigue_per_hour),self.rate(id,Stat::RestRate),60_000);
            let body=&mut self.players[id.index()].body;
            body.fatigue=u16::try_from((i64::from(body.fatigue)-rested).max(0)).expect("fatigue fits");
        }
        for (rule,def) in content.lifestyles.iter().enumerate() {
            if def.source==LifestyleSource::Pastime(pastime.id) {self.count_toward(id,rule,u16::try_from(minutes).unwrap_or(u16::MAX));}
        }
        self.cheer(id);
    }

    // ── Lifestyle traits ─────────────────────────────────────────────────────

    /// Counts something toward a lifestyle trait: `amount` is the minutes spent where the
    /// rule counts hours, and ignored where it counts times or days.
    fn count_toward(&mut self,id:PlayerId,rule:usize,amount:u16) {
        let (today,unit)=(self.time.day(),self.content.lifestyles[rule].unit);
        let key=u8::try_from(rule).expect("a pack has few lifestyle rules");
        let earning=&mut self.players[id.index()].leisure.earning;
        let at=match earning.binary_search_by_key(&key,|entry|entry.rule) {Ok(at)=>at,Err(at)=>{earning.insert(at,Earning {rule:key,days:0,count:0,last_day:today});at}};
        let entry=&mut earning[at];
        let new_day=entry.days==0||entry.last_day!=today;
        if new_day {entry.days=entry.days.saturating_add(1);}
        entry.count=entry.count.saturating_add(match unit {LifestyleUnit::Hours=>amount,LifestyleUnit::Times=>1,LifestyleUnit::Days=>u16::from(new_day)});
        entry.last_day=today;
        self.recognise(id,rule);
    }
    /// Holds someone's lifestyle trait at the level their count has reached, and tells of a level gained or lost.
    fn recognise(&mut self,id:PlayerId,rule:usize) {
        let def=&self.content.lifestyles[rule];
        let (earns,key)=(def.earns,u8::try_from(rule).expect("a pack has few lifestyle rules"));
        let leisure=&mut self.players[id.index()].leisure;
        let level=leisure.earning.iter().find(|entry|entry.rule==key).map_or(0,|entry|level_reached(def,entry.count));
        let held=leisure.level(earns);
        if level==held {return;}
        match (leisure.lifestyle.binary_search_by_key(&earns,|known|known.0),level) {
            (Ok(at),0)=>{leisure.lifestyle.remove(at);},
            (Ok(at),_)=>leisure.lifestyle[at].1=level,
            (Err(at),_)=>leisure.lifestyle.insert(at,(earns,level)),
        }
        self.record(if level>held {ChronicleName::LifestyleEarned} else {ChronicleName::LifestyleLost},vec![id],self.players[id.index()].body.location,None,None,i32::from(earns.0));
    }
    /// A lifestyle trait someone has left alone too long slips a level, and the wait begins again.
    fn fade_lifestyles(&mut self,id:PlayerId) {
        let content=self.content.clone();
        let (fade,today)=(u32::from(content.leisure.lifestyle_fade_days),self.time.day());
        if fade==0 {return;}
        for at in 0..self.players[id.index()].leisure.earning.len() {
            let entry=self.players[id.index()].leisure.earning[at];
            let def=&content.lifestyles[usize::from(entry.rule)];
            let level=level_reached(def,entry.count);
            if !def.fades||level==0||today.saturating_sub(entry.last_day)<fade {continue;}
            // Back to where the level below began; from the first level, to half of what it took.
            let fallen=if level>1 {threshold(def,level-1)} else {threshold(def,1)/2};
            let kept=&mut self.players[id.index()].leisure.earning[at];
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
        let happened:Vec<(ChronicleKindId,PlayerId)>=self.chronicle[from..].iter().filter(|event|event.time<now).filter_map(|event|event.actors.first().map(|actor|(event.kind,*actor))).collect();
        for (kind,actor) in happened {
            if !self.players[actor.index()].is_alive() {continue;}
            for (rule,def) in content.lifestyles.iter().enumerate() {
                if def.lost_by==Some(kind) {
                    let key=u8::try_from(rule).expect("a pack has few lifestyle rules");
                    if let Some(entry)=self.players[actor.index()].leisure.earning.iter_mut().find(|entry|entry.rule==key) {entry.count=0;}
                    self.recognise(actor,rule);
                }
                if def.source==LifestyleSource::Event(kind) {self.count_toward(actor,rule,1);}
            }
        }
    }

    // ── The calendar ─────────────────────────────────────────────────────────

    /// How someone spent the feast day that has ended: in company at something, or alone, which is felt.
    fn feast_kept(&mut self,id:PlayerId,day:u32,feast:FeastDayId) {
        let player=&self.players[id.index()];
        let location=player.body.location;
        match player.leisure.company.filter(|(kept,_)|*kept==day) {
            // Two who kept it together are told of once.
            Some((_,with))=>if id<with||self.players[with.index()].leisure.company!=Some((day,id)) {self.record(ChronicleName::FeastKept,vec![id,with],location,None,None,i32::from(feast.0));},
            None=>{self.record(ChronicleName::FeastAlone,vec![id],location,None,None,i32::from(feast.0));self.strain(id,StressCause::Alone);},
        }
    }
    /// The vistas a search of the place finds: whoever finds one knows of it, and can tell of it.
    pub(crate) fn explore_leisure(&mut self,player:PlayerId,location:LocationId,_episode:EpisodeId) {
        let Some(kind)=self.content.runtime.fact(FactName::Vista) else {return;};
        if !self.content.vistas.iter().any(|vista|vista.location==location)||self.knows_vista(&self.players[player.index()],location) {return;}
        self.learn(player,Belief {key:FactKey {kind,a:u32::from(location.0),b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
        self.record(ChronicleName::VistaFound,vec![player],location,None,None,0);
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
        let id=CommitmentId(u32::try_from(self.commitments.len()).expect("commitments fit"));
        let duty=|who|Obligation {who,duty:Duty::BePresent,status:OStatus::Pending};
        self.commitments.push(Commitment {id,created:self.time,created_by:from,recipient:to,proposal,window:window.clone(),location:Some(at),obligations:vec![duty(from),duty(to)],phase:CPhase::Proposed,via:None});
        self.compact_commitment_refs(from);self.compact_commitment_refs(to);
        self.players[from.index()].commitments.push(id);self.players[to.index()].commitments.push(id);
        self.players[from.index()].leisure.asked_day=Some(self.time.day());
        self.send_proposal_message(from,to,id);
        self.schedule(window.end,EventKind::CommitmentDeadline {id});
        self.record(ChronicleName::CommitmentProposed,vec![from,to],self.players[from.index()].body.location,None,Some(id),0);
        Ok(())
    }
    /// Both have come to where they said they would, in time. An outing is kept, and
    /// theirs to have; a bout is fought there and then.
    pub(crate) fn settle_leisure(&mut self,id:CommitmentId) {
        let commitment=self.commitments[id.index()].clone();
        let (pair,location)=([commitment.created_by,commitment.recipient],self.players[commitment.created_by.index()].body.location);
        for index in 0..commitment.obligations.len() {self.terminal_obligation(id,index,OStatus::Met);}
        match commitment.proposal {
            Proposal::Outing {pastime,..}=>{
                let event=self.record(ChronicleName::OutingKept,pair.to_vec(),location,None,Some(id),i32::from(pastime.0));
                let until=self.time.plus_minutes(u32::from(self.content.leisure.outing_window_minutes));
                for (who,with) in [(pair[0],pair[1]),(pair[1],pair[0])] {
                    if self.content.runtime.rel_rule(RelRuleName::Outing).is_some() {self.relation_effect(who,with,RelRuleName::Outing,event,Some(id));}
                    self.players[who.index()].leisure.outing=Some((pastime,with,until));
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
        let event=self.record(ChronicleName::Spar,told,location,None,Some(commitment),i32::from(bout.winner.is_some()));
        if let Some(fight)=bout.fight&&let Some(kept)=self.fights.iter_mut().find(|kept|kept.id==fight) {kept.events.push(event);}
        for (who,with) in [(pair[0],pair[1]),(pair[1],pair[0])] {
            if content.runtime.rel_rule(RelRuleName::Spar).is_some() {self.relation_effect(who,with,RelRuleName::Spar,event,Some(commitment));}
            if let Some(pastime)=content.pastimes.iter().find(|pastime|pastime.needs==Some(PastimeNeed::Partner)) {
                let warm=self.players[who.index()].relations.iter().any(|tie|tie.to==with&&(tie.friend||tie.affinity.get()>=content.leisure.company_from));
                self.had(who,pastime,a2_base::time::MINUTES_PER_HOUR,0,warm.then_some(with));
            }
        }
    }
    /// Lets someone who was only waiting decide again now.
    fn rouse(&mut self,player:PlayerId) {
        if !matches!(self.players[player.index()].activity.as_ref().map(|activity|&activity.action),Some(Action::Wait {..})) {return;}
        self.finish_wait(player);
        let generation=self.players[player.index()].wake_gen.checked_add(1).expect("wake generations exhausted");
        self.players[player.index()].wake_gen=generation;
        self.schedule(self.time,EventKind::Wake {player,generation});
    }

    pub(crate) fn validate_leisure(&self)->Result<(),String> {
        let content=&self.content;
        for player in &self.players {
            let leisure=&player.leisure;
            if leisure.recent.len()>RECENT_PASTIMES||leisure.recent.iter().any(|had|had.pastime.index()>=content.pastimes.len()||had.day>self.time.day()) {return Err("remembered pastimes violated".into());}
            if leisure.earning.windows(2).any(|pair|pair[0].rule>=pair[1].rule)||leisure.earning.iter().any(|entry|usize::from(entry.rule)>=content.lifestyles.len()||entry.last_day>self.time.day()) {return Err("lifestyle counts violated".into());}
            if leisure.lifestyle.windows(2).any(|pair|pair[0].0>=pair[1].0) {return Err("lifestyle traits out of order".into());}
            for &(kind,level) in &leisure.lifestyle {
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

//! Medicine: wounds that stay open until someone dresses them, how well each was dressed,
//! infection, bleeding out, tending for pay, and foraging.
//!
//! A wound that broke the skin can go bad for as long as it is open, by a chance drawn
//! once a day. An infection is a chain of conditions, and so is bleeding out: both end by
//! the scheduler, and what follows the last of either is decided here. One verb tends
//! people, whoever's hands do it; the quality of what it leaves is the hand's, the
//! kit's and the place's.
use crate::tuning_trace::SkillLearningSource;

use crate::receipt::Receipt;
use a2_base::ids::*;
use a2_base::fixed::{ceil_div,mul_div};
use a2_base::{Permille, SimTime};
use a2_battle::ids::SpeciesId;
use a2_battle::{BattlePack, Carryover};
use a2_content::runtime::{ChronicleName, FactName, RelRuleName, SkillName, VerbName};
use a2_content::stats::Stat;
use a2_content::{CarePlace, Content, ItemKind, Origin, RemedyKind};
use a2_protocol::{Care, CareQuote, Failure, Graded, Hurt, LocalCare, MedicineStatus, PracticeQuote};
use serde::{Deserialize, Serialize};
use crate::bridge::Wounding;
use crate::rng::RngTag;
use a2_content::DrawKind;
use crate::chance::Odds;
use crate::state::{Belief, DeathCause, FactKey, Player, Source};
use crate::World;

const MINUTES_PER_DAY:u32=1440;

/// What a person's part in medicine has come to, counted for the telling and never read
/// by any rule. `dressed_own` and `dressed_others` are the wounds this hand dressed, on
/// its owner and on other people, by the quality of the dressing (crude first), and
/// `fight_dressed` how many of all those were bound in a fight; `town_dressed` the
/// wounds of theirs a town's healer dressed. `infections` are wounds of theirs that
/// went bad, `cured` the infections this hand ended, `staunched` the bleedings out it
/// stopped and `limbs_taken` the limbs it took off. `patients` and `fees` are the
/// visits to their practice and what those paid; `paid` and `paid_town` what they paid
/// a medic and a town's healer. `forage_minutes`, `foraged` and `forage_finds` are the
/// time spent foraging, the things it turned up and the hidden places it led to.
/// `kit_trips` are the times they left a safe place carrying a medkit.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Casebook { pub dressed_own:[u16;5], pub dressed_others:[u16;5], pub fight_dressed:u16, pub town_dressed:u16, pub infections:u16, pub cured:u16, pub staunched:u16, pub limbs_taken:u16,
    pub patients:u16, pub fees:u32, pub paid:u32, pub paid_town:u32, pub forage_minutes:u32, pub foraged:u16, pub forage_finds:u16, pub kit_trips:u16 }

/// `kit` is how many dressings are left in the kit a person has open: one of the kits
/// they carry of that kind and grade, which is gone when its last dressing is. A kit
/// that has been sold or put by since is simply no longer open. `practice` is the safe
/// place they tend people for pay in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Medicine { pub kit:Option<(ItemKindId,u8,u8)>, pub practice:Option<LocationId>, pub tally:Casebook }

/// What fouls a wound made by a creature of `species`: the fouling of the largest share
/// among those whose tag the species carries, as one more than its place among the
/// pack's fouls. 0 for nothing.
pub(crate) fn creature_foul(content:&Content,battle:&BattlePack,species:Option<SpeciesId>)->u8 {
    let Some(species)=species else {return 0;};
    let carries=|tag:&String|battle.species[species.index()].tags.iter().any(|id|battle.tags[id.index()]==*tag);
    content.medicine.fouls.iter().enumerate().filter(|(_,foul)|foul.creature.as_ref().is_some_and(carries)).max_by_key(|(at,foul)|(foul.share,std::cmp::Reverse(*at))).map_or(0,|(at,_)|u8::try_from(at+1).expect("fouls fit"))
}

/// Whose hands a treatment is in, what they have to do it with and what it comes to.
/// `hand` is `None` for a town's healer. `kit` is who holds what the wounds are dressed
/// with, and its kind and grade.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct CarePlan {pub hand:Option<PlayerId>,pub level:u8,pub kit:Option<(PlayerId,ItemKindId,u8)>,pub quality:u8,pub fee:u32,pub staunch:bool,
    /// The stage of the patient's infection, and whether this care ends it.
    pub stage:Option<usize>,pub cures:bool,
    /// The limb this care takes off, where it cannot end the last stage of an infection in one.
    pub takes:Option<u8>}

impl World {
    fn foul_share(&self,foul:u8)->u16 {self.content.medicine.fouls.get(usize::from(foul).wrapping_sub(1)).map_or(1000,|foul|foul.share)}
    /// What fouls a wound taken at `location` from `creature`: the creature's fouling or
    /// the place's, whichever is the worse.
    pub(crate) fn foul_at(&self,location:LocationId,creature:u8)->u8 {
        let fouls=&self.content.medicine.fouls;
        let place=fouls.iter().enumerate().filter(|(_,foul)|foul.place==Some(location)).max_by_key(|(at,foul)|(foul.share,std::cmp::Reverse(*at))).map_or(0,|(at,_)|u8::try_from(at+1).expect("fouls fit"));
        if self.foul_share(place)>self.foul_share(creature) {place} else {creature}
    }
    /// Whether a wound of this kind breaks the skin: one that bleeds, or a part lost.
    fn breaks_skin(&self,wound:Option<u8>)->bool {wound.is_none_or(|wound|self.battle.wounds[usize::from(wound)].bleed>0)}
    /// The minute a wound dressed (or left open) now at `quality` will have mended, and
    /// the minute its skin will have closed. A wound that wants setting and has not had
    /// it takes at least as long as the fight rules say an unset one does.
    fn healing(&self,wound:&Wounding,quality:u8,hand:Option<PlayerId>)->(Option<SimTime>,SimTime) {
        let rules=&self.content.medicine;
        let def=wound.wound.map(|wound|&self.battle.wounds[usize::from(wound)]);
        // How it is dressed tells only on a wound whose skin is broken.
        let mut share=if wound.open_until.is_some() {i64::from(rules.mend_share[usize::from(quality).min(a2_content::QUALITIES-1)])} else {1000};
        if def.is_some_and(|def|def.needs_treatment)&&!wound.treated {share=share.max(i64::from(self.bridge().untreated_heal));}
        // A practised hand has it mending sooner still, as it always did.
        let sooner=1000+hand.map_or(0,|hand|i64::from(self.aid_level(hand))*i64::from(self.content.apothecary.aid_mends)+i64::from(self.guild_work_effect(hand,a2_protocol::GuildWork::Infirmary).max(0)));
        let after=|days:u32|self.time.plus_minutes(u32::try_from(mul_div(mul_div(i64::from(days)*i64::from(MINUTES_PER_DAY),share,1000),1000,sooner)).expect("a mending fits"));
        match def.filter(|_|!wound.permanent) {
            Some(def)=>{let mends=after(u32::from(def.heal_days));(Some(mends),mends)},
            None=>(None,after(u32::from(rules.close_days))),
        }
    }
    /// The prognosis for one supporting course from this hand. Closed serious
    /// injuries qualify only while the trained course advances their real deadline;
    /// supporting permanent damage or repeating finished care offers no benefit.
    pub(crate) fn support_until(&self,wound:&Wounding,hand:PlayerId)->Option<SimTime> {
        if wound.permanent||wound.treated||wound.severity<2||self.breaks_skin(wound.wound)
            ||self.content.apothecary.aid_mends==0||self.aid_level(hand)==0 {return None;}
        wound.mends.zip(self.healing(wound,0,Some(hand)).0).and_then(|(known,mends)|(mends<known).then_some(mends))
    }
    /// Skin care and bone setting retain their separate benefits from supporting
    /// a closed injury: setting is useful without a trained hand.
    fn care_sets(&self,wound:&Wounding,hand:Option<PlayerId>)->bool {
        wound.untended(&self.battle)||hand.and_then(|hand|self.support_until(wound,hand)).is_some()
    }
    /// What medicine makes of a wound a fight has just left: one that broke the skin is
    /// open, fouled by what made it, and dressed only if it was bound in the fight, at
    /// `bound` quality.
    pub(crate) fn open_wound(&self,wound:&mut Wounding,foul:u8,bound:u8) {
        if !self.content.medicine.on()||wound.wound.is_none()&&wound.condition!=a2_battle::record::Condition::Gone||!self.breaks_skin(wound.wound) {return;}
        wound.foul=foul;wound.tended=self.time;
        let bled=wound.wound.is_some_and(|kind|self.battle.wounds[usize::from(kind)].treat_tags.iter().position(|tag|self.battle.tags[tag.index()]=="treat:bleed").is_some_and(|dimension|wound.care&(1u64<<dimension)!=0));
        wound.dressing=if wound.treated||bled {bound.clamp(1,5)} else {0};
        wound.open_until=Some(self.time);
        let (mends,closes)=self.healing(wound,wound.dressing,None);
        if wound.mends.is_some() {wound.mends=mends;}
        wound.open_until=Some(closes);
    }
    /// How well each of a fight's people had a wound bound in it, and by whom: the most
    /// practised of the others who tended anyone, or their own hand, with the best
    /// dressing that hand used in the fight.
    pub(crate) fn fight_dressings(&self,party:&[PlayerId],outcome:&a2_battle::Outcome)->Vec<(u8,PlayerId)> {
        let rules=&self.content.medicine;
        if !rules.on() {return party.iter().map(|id|(0,*id)).collect();}
        let tended=|slot:usize|outcome.contribution.iter().find(|share|share.actor==outcome.carryover[slot].actor).is_some_and(|share|share.tended>0);
        let kit=|slot:usize|outcome.carryover[slot].consumed.iter().filter_map(|(item,_)|{
            let kind=ItemKindId(u16::try_from(self.links.consumables.iter().position(|known|*known==Some(*item))?).ok()?);
            let grade=self.players[party[slot].index()].apothecary.belt.iter().find(|place|place.0==kind)?.1;
            rules.kit_points(kind,grade)
        }).max().unwrap_or(0);
        (0..party.len()).map(|slot|{
            let binder=(0..party.len()).filter(|other|*other!=slot&&tended(*other)).max_by_key(|other|(self.aid_level(party[*other]),std::cmp::Reverse(*other))).unwrap_or(slot);
            (rules.quality(self.aid_level(party[binder]),kit(binder),CarePlace::Fight),party[binder])
        }).collect()
    }
    /// Counts wounds a hand dressed, on its owner or on someone else.
    pub(crate) fn count_dressed(&mut self,hand:PlayerId,patient:PlayerId,quality:u8,wounds:u16,fight:bool) {
        if wounds==0||quality==0 {return;}
        let tally=&mut self.players[hand.index()].medicine.tally;
        let counts=if hand==patient {&mut tally.dressed_own} else {&mut tally.dressed_others};
        let at=usize::from(quality.clamp(1,5))-1;
        counts[at]=counts[at].saturating_add(wounds);
        if fight {tally.fight_dressed=tally.fight_dressed.saturating_add(wounds);}
    }
    /// Detached tissue has no active blood supply; only a real severable stump bleeds.
    /// Skin closure stops blood loss without completing unrelated treatment dimensions.
    fn bleeding_rate(&self,wound:&Wounding)->i32 {
        if wound.treated||wound.prosthetic.is_some()||wound.open_until.is_some_and(|until|until<=self.time) {return 0;}
        match wound.wound {
            Some(kind) if wound.condition!=a2_battle::Condition::Gone=>{
                let def=&self.battle.wounds[usize::from(kind)];
                if def.treat_tags.iter().enumerate().any(|(dimension,tag)|self.battle.tags[tag.index()]=="treat:bleed"&&wound.care&(1u64<<dimension)!=0) {return 0;}
                if def.clots>0&&wound.bled.saturating_add(crate::bridge::elapsed_blood_upkeeps(self.time.0.saturating_sub(wound.blood_checked.0),&self.battle))>=def.clots {0}else{def.bleed}
            }
            None if wound.condition==a2_battle::Condition::Gone=>self.battle.bridge.as_ref().map_or(0,|bridge|{let body=&self.battle.bodies[self.battle.species[bridge.player_species.index()].body.index()];if body.parts[usize::from(wound.part)].severable {body.stump_bleed}else{0}}),
            _=>0,
        }
    }
    /// The fight or trap that dealt the wound this person is bleeding from fastest, where it was recorded.
    fn bleeding_blow(&self,id:PlayerId)->Option<EventId> {
        self.players[id.index()].fighting.injuries.iter().filter_map(|wound|{
            let bleed=self.bleeding_rate(wound);
            (bleed>0).then_some((bleed,std::cmp::Reverse(wound.id),wound.dealt_in?))
        }).max_by_key(|(bleed,id,_)|(*bleed,*id)).map(|(_,_,blow)|blow)
    }
    fn needs_bleeding_rescue(&self,wound:&Wounding)->bool {
        let bleed=self.bleeding_rate(wound);bleed>0&&wound.wound.is_none_or(|kind|self.battle.wounds[usize::from(kind)].clots==0&&self.content.medicine.heavy_bleed>0&&bleed>=i32::from(self.content.medicine.heavy_bleed))
    }

    /// Someone has come out of a fight alive. With a part cut off and its stump unbound,
    /// or a wound that runs and will not clot left open, they are bleeding out: for a
    /// time by the blood they have left, and then they die of it.
    pub(crate) fn after_fight_bleeding(&mut self,id:PlayerId,fresh:&[Wounding],carry:&Carryover) {
        let rules=&self.content.medicine;
        let Some(condition)=rules.bleeding_out.filter(|_|rules.on()) else {return;};
        if !fresh.iter().chain(self.players[id.index()].fighting.injuries.iter()).any(|wound|self.needs_bleeding_rescue(wound)) {return;}
        let whole=self.battle.core.blood.map_or(0,|blood|i64::from(self.battle.gauges[blood.index()].max_base)).max(1);
        let safety=ceil_div(i64::from(carry.stabilized_ticks),i64::from(self.battle.rules.nerve_ticks_per_minute.max(1)));
        let minutes=safety+mul_div(i64::from(rules.bleed_minutes),i64::from(carry.blood.max(0)).min(whole),whole).max(i64::from(rules.bleed_floor)).max(1);
        // Someone already bleeding out has no more time for a second wound.
        let left=self.players[id.index()].conditions.iter().find(|held|held.kind==condition).map(|held|i64::from(held.until.0-self.time.0));
        let minutes=u32::try_from(left.map_or(minutes,|left|left.min(minutes)).max(1)).expect("a bleed's time fits");
        self.apply_condition_lasting(id,condition,1,minutes);
    }
    /// The stage of the infection a person carries, counted from 0.
    pub fn infection_stage(&self,player:&Player)->Option<usize> {player.conditions.iter().find_map(|held|self.content.medicine.stage(held.kind))}
    pub fn bleeding_out(&self,player:&Player)->bool {self.content.medicine.bleeding_out.is_some_and(|condition|player.conditions.iter().any(|held|held.kind==condition))}
    /// A condition has run its whole time and been taken off. Says whether medicine has
    /// settled what follows it, so that nothing else does.
    ///
    /// A death waits for the end of whatever its bearer is in the middle of: an episode
    /// is resolved whole, and the people in it are found again only at its end.
    pub(crate) fn ran_its_course(&mut self,id:PlayerId,condition:ConditionId)->bool {
        let content=std::sync::Arc::clone(&self.content);
        let rules=&content.medicine;
        if !rules.on()||!self.players[id.index()].is_alive() {return false;}
        let bleed=rules.bleeding_out==Some(condition);
        let Some(stage)=rules.stage(condition).or(bleed.then_some(0)) else {return false;};
        if bleed&&!self.players[id.index()].fighting.injuries.iter().any(|wound|self.needs_bleeding_rescue(wound)) {return true;}
        let last=bleed||stage+1==rules.stages.len();
        if !bleed {
            // The body may throw an infection off unaided, the likelier the faster it mends.
            let chance=mul_div(i64::from(rules.throws_off.get(stage).copied().unwrap_or(0)),self.rate(id,Stat::MendingRate),1000).clamp(0,1000);
            if self.chance(DrawKind::Infection,id,u64::from(id.0),(u64::from(self.time.0)<<8)|0x80|u64::try_from(stage).expect("stages fit"),Odds::roll(Permille::new(i32::try_from(chance).expect("clamped")))).happened() {
                self.end_infection(id,0);
                let location=self.players[id.index()].body.location;
                self.record(Receipt::InfectionCured {patient:id,stage:i32::try_from(stage+1).expect("stages fit")},location);
                return true;
            }
            if !last {
                let location=self.players[id.index()].body.location;
                self.record(Receipt::InfectionWorsened {patient:id,stage:i32::try_from(stage+2).expect("stages fit")},location);
                return false;
            }
        }
        // Only what was begun before the time ran out is waited for: nobody outlives it by keeping busy.
        if let Some(ends)=self.players[id.index()].activity.as_ref().filter(|activity|activity.started<self.time&&activity.ends>=self.time).map(|activity|activity.ends) {
            self.apply_condition_lasting(id,condition,1,ends.0-self.time.0);
            return true;
        }
        if bleed {self.medical_death(id,ChronicleName::BledOut,DeathCause::Bleeding);return true;}
        // The last stage has run out. In a limb it may take the limb and leave the life.
        let part=self.players[id.index()].fighting.injuries.iter().find(|wound|wound.infected).map(|wound|wound.part).filter(|part|self.limb(*part));
        if let Some(part)=part&&self.chance(DrawKind::RotLimb,id,u64::from(id.0),(u64::from(self.time.0)<<8)|0x40,Odds::roll(Permille::new(i32::from(rules.rot_limb.min(1000))))).happened() {
            let lost=self.lose_limb(id,part,0);
            let location=self.players[id.index()].body.location;
            self.record(Receipt::LimbLostToRot {patient:id,injury_encoding:lost},location);
            return true;
        }
        self.medical_death(id,ChronicleName::DiedOfInfection,DeathCause::Infection);
        true
    }
    /// Whether a part of a person's body is one that can come off.
    fn limb(&self,part:u8)->bool {
        let Some(bridge)=self.battle.bridge.as_ref() else {return false;};
        self.battle.bodies[self.battle.species[bridge.player_species.index()].body.index()].parts.get(usize::from(part)).is_some_and(|def|def.severable)
    }
    /// Ends whatever infection a person carries: the condition goes and the wound it was
    /// in is clean, dressed at `quality` if that is better than it was.
    fn end_infection(&mut self,id:PlayerId,quality:u8) {
        for stage in self.content.medicine.stages.clone() {self.lift_condition(id,stage);}
        let now=self.time;
        for wound in self.players[id.index()].fighting.injuries.iter_mut().filter(|wound|wound.infected) {
            wound.infected=false;wound.tended=now;wound.dressing=wound.dressing.max(quality);
        }
        // What was only kept from closing by the infection closes now if its time has come.
        self.players[id.index()].fighting.injuries.retain(|injury|injury.mends.is_none_or(|mends|mends>now));
    }
    /// A limb comes off: what was recorded of it and of everything below it goes, and
    /// the loss is carried in their place, its stump dressed at `quality` (0 for one
    /// nobody dressed). Whatever infection there was went with it. Returns the loss as a
    /// chronicle value.
    fn lose_limb(&mut self,id:PlayerId,part:u8,quality:u8)->i32 {
        self.tallies.note(crate::instrumentation::Stage::TreatmentLost,None,Err(crate::instrumentation::Reason::Late));
        self.end_infection(id,0);
        let mut gone=self.parts_below(part);gone.push(part);
        let worn:Vec<ItemId>=self.players[id.index()].fighting.injuries.iter().filter(|known|gone.contains(&known.part)).filter_map(|known|known.prosthetic).collect();
        for item in worn {self.destroy_item(item,crate::ledger::Loss::Lost);}
        self.players[id.index()].fighting.injuries.retain(|known|!gone.contains(&known.part));
        let mut loss=Wounding::fresh(part,None,3,true,true,self.time,None);
        loss.dressing=quality;loss.open_until=Some(self.time);
        loss.open_until=Some(self.healing(&loss,quality,None).1);
        let value=loss.chronicle_value();
        self.add_wounding(id,loss);
        let counts=&mut self.combat_metrics.injuries;counts.permanent=counts.permanent.saturating_add(1);
        value
    }
    /// Someone dies of what no fight is going on to end: the bleed or the infection is
    /// told, then the death, with whoever of their company is by them as its witnesses
    /// and heirs. The company they leave is put in order as an episode's end would.
    fn medical_death(&mut self,id:PlayerId,told:ChronicleName,cause:DeathCause) {
        self.tallies.note(crate::instrumentation::Stage::TreatmentLost,None,Err(crate::instrumentation::Reason::Late));
        let location=self.players[id.index()].body.location;
        let by:Vec<PlayerId>=self.group_members(id).into_iter().filter(|member|self.players[member.index()].body.location==location).collect();
        let heirs:Vec<PlayerId>=by.iter().copied().filter(|member|*member!=id).collect();
        let witnesses=i32::try_from(heirs.len()).expect("a company fits");
        let receipt=match told {ChronicleName::BledOut=>Receipt::BledOut {deceased:id,heirs_present:witnesses},ChronicleName::DiedOfInfection=>Receipt::DiedOfInfection {deceased:id,heirs_present:witnesses},_=>unreachable!("medical deaths are bleeding or infection")};
        let event=self.record(receipt,location);
        // The blow that is killing them is what put them in danger: the infection's wound, or the one bleeding fastest.
        let blow=if matches!(cause,DeathCause::Bleeding) {self.bleeding_blow(id)} else {self.players[id.index()].fighting.injuries.iter().find(|wound|wound.infected).and_then(|wound|wound.dealt_in)};
        let (cause,wound_origin)=if matches!(cause,DeathCause::Bleeding) {
            self.players[id.index()].fighting.injuries.iter().filter_map(|wound|{
                let origin=wound.origin?;let bleed=self.bleeding_rate(wound);
                (bleed>0).then_some((bleed,std::cmp::Reverse(wound.id),origin))
            }).max_by_key(|(bleed,id,_)|(*bleed,*id)).map_or((cause,None),|(_,_,origin)|(World::death_cause_from_source(origin.source),Some(origin)))
        } else {(cause,None)};
        // What the dead was leading their company in: its end is theirs to bring, and dies with them.
        let led=self.players[id.index()].activity.as_ref().filter(|_|self.group_leader(id)==Some(id)).map(|activity|(activity.id,activity.ends));
        self.players[id.index()].body.hp=0;
        let outing=self.players[id.index()].expedition;
        self.die(id,location,&by,&heirs,&std::iter::once(event).chain(blow).map(crate::receipt::event_reason).collect::<Vec<_>>(),cause);
        if let Some(origin)=wound_origin {let crate::state::Life::Dead {event,..}=self.players[id.index()].life else {unreachable!("death receipt just recorded");};self.delayed_player_killing(id,origin,event,&by);}
        // No fight is waiting to be logged: the outing they were on can be judged over now.
        if let Some(outing)=outing {self.expedition_settle(outing);}
        let mut waiting=Vec::new();
        if let Some(party)=self.players[id.index()].party {
            let living:Vec<PlayerId>=self.parties[party.index()].members.iter().copied().filter(|member|self.players[member.index()].is_alive()).collect();
            self.parties[party.index()].members=living.clone();
            if living.len()<2 {self.parties[party.index()].active=false;for &member in &living {self.players[member.index()].party=None;}}
            else if !self.players[self.parties[party.index()].leader.index()].is_alive() {self.parties[party.index()].leader=living[0];}
            waiting=living;
        }
        if let Some(raid)=self.players[id.index()].raid&&self.raids[raid.index()].leader==id {
            let living:Vec<PlayerId>=self.raids[raid.index()].members.iter().copied().filter(|member|self.players[member.index()].is_alive()).collect();
            if let Some(&next)=living.first() {self.raids[raid.index()].leader=next;}
            waiting.extend(living);
        }
        // What they were leading goes on without them and ends when it was to: by whoever
        // leads the company now, or by each of the others for themself if it is one no more.
        if let Some((episode,ends))=led {
            let mut enders:Vec<PlayerId>=heirs.iter().copied().filter(|member|self.players[member.index()].is_alive()&&self.players[member.index()].activity.as_ref().is_some_and(|activity|activity.id==episode)).map(|member|self.group_leader(member).unwrap_or(member)).collect();
            enders.sort();enders.dedup();
            for ender in enders {let generation=self.players[ender.index()].wake_gen;self.schedule(ends,crate::state::EventKind::Wake {player:ender,generation});}
        }
        // Whoever was waiting on the dead to say what came next is asked for themself.
        waiting.sort();waiting.dedup();
        waiting.retain(|member|self.players[member.index()].activity.is_none()&&!self.decision_queue.contains(member));
        self.decision_queue.extend(waiting);
    }

    /// The best thing to dress a wound with that any of `holders` carries, by the points
    /// it adds: who holds it, what it is and at what grade. The first holder wins a tie.
    fn best_kit(&self,holders:&[PlayerId])->Option<(PlayerId,ItemKindId,u8,i32)> {
        let rules=&self.content.medicine;
        let mut best:Option<(PlayerId,ItemKindId,u8,i32)>=None;
        for &holder in holders {
            for held in &self.players[holder.index()].larder.pantry {
                let Some(points)=rules.kit_points(held.kind,held.grade) else {continue;};
                if best.is_none_or(|known|points>known.3) {best=Some((holder,held.kind,held.grade,points));}
            }
        }
        best
    }
    /// Where a hand that tends someone in `location` is doing it.
    fn care_place(&self,hand:PlayerId,location:LocationId)->CarePlace {
        if !self.content.locations[location.index()].safe {CarePlace::Road}
        else if self.players[hand.index()].medicine.practice==Some(location) {CarePlace::Practice}
        else {CarePlace::Town}
    }
    /// Whether a medic is present and has free hands. Waiting and ordinary rest
    /// at the practice allow a patient; productive work requires those same hands.
    fn practising(&self,medic:&Player,location:LocationId)->bool {
        medic.is_alive()&&medic.body.location==location&&medic.medicine.practice==Some(location)&&self.aid_level(medic.id)>0
            &&matches!(medic.activity.as_ref().map(|activity|&activity.action),None|Some(a2_protocol::Action::Wait {..}|a2_protocol::Action::Rest {..}))
    }
    /// The named patient's timed course reserves their practitioner. Followers hold
    /// copies of that same episode while waiting; those copies are not extra patients.
    fn booked_practitioners(&self,requester:PlayerId)->Vec<PlayerId> {
        let completing=self.players[requester.index()].activity.as_ref().map(|activity|activity.id);
        let mut booked:Vec<PlayerId>=self.maybe_under_a_medic().iter().map(|id|&self.players[id.index()]).filter(|player|player.id!=requester&&player.is_alive()).filter_map(|player|match player.activity.as_ref().map(|activity|&activity.action) {
            Some(a2_protocol::Action::Treat {care:Care::Medic {medic},..}) if player.activity.as_ref().map(|activity|activity.id)!=completing=>Some(*medic),_=>None,
        }).collect();
        booked.sort_unstable();booked.dedup();booked
    }
    fn practice_available(&self,medic:&Player,location:LocationId,booked:&[PlayerId])->bool {
        self.practising(medic,location)&&booked.binary_search(&medic.id).is_err()
    }
    /// What tending `patient` would come to now, in the hands `care` names, for `actor`
    /// who asks for it and pays for it.
    pub(crate) fn care_plan(&self,actor:PlayerId,patient:PlayerId,care:Care)->Result<CarePlan,Failure> {
        let rules=&self.content.medicine;
        let requester=self.players.get(actor.index()).filter(|player|player.is_alive()).ok_or(Failure::TargetUnavailable)?;
        let location=requester.body.location;
        let other=self.players.get(patient.index()).ok_or(Failure::TargetUnavailable)?;
        if !other.is_alive()||other.body.location!=location {return Err(Failure::TargetUnavailable);}
        let unset=other.fighting.injuries.iter().any(|injury|injury.untended(&self.battle));
        if !rules.on() {
            // A pack without medicine has only bones to set, in a safe place, by the actor.
            if care!=Care::Own||!self.content.locations[location.index()].safe {return Err(Failure::NotAllowedHere);}
            if !unset {return Err(Failure::InvalidParams);}
            return Ok(CarePlan {hand:Some(actor),level:self.aid_level(actor),kit:None,quality:0,fee:0,staunch:false,stage:None,cures:false,takes:None});
        }
        let (hand,level,kit,quality)=match care {
            Care::Own=>{
                let mut company:Vec<PlayerId>=self.group_members(actor).into_iter().filter(|member|self.players[member.index()].is_alive()&&self.players[member.index()].body.location==location).collect();
                if !company.contains(&actor) {company.push(actor);}
                let hand=company.iter().copied().max_by_key(|member|(self.aid_level(*member),*member==actor,std::cmp::Reverse(*member))).expect("the actor is of their own company");
                // The hand's own kit first, then the patient's, then anyone's.
                let mut holders=vec![hand];
                for member in std::iter::once(patient).chain(company.iter().copied()) {if !holders.contains(&member) {holders.push(member);}}
                let kit=self.best_kit(&holders);
                let level=self.aid_level(hand);
                (Some(hand),level,kit,rules.quality(level,kit.map_or(0,|kit|kit.3),self.care_place(hand,location)))
            }
            Care::Medic {medic}=>{
                let keeper=self.players.get(medic.index()).ok_or(Failure::TargetUnavailable)?;
                if medic==actor||!self.practice_available(keeper,location,&self.booked_practitioners(actor)) {return Err(Failure::TargetUnavailable);}
                let kit=self.best_kit(&[medic]);
                let level=self.aid_level(medic);
                (Some(medic),level,kit,rules.quality(level,kit.map_or(0,|kit|kit.3),CarePlace::Practice))
            }
            Care::Town=>{
                if !self.content.healer_at(location) {return Err(Failure::NotAllowedHere);}
                (None,0,None,rules.town_quality.clamp(1,5))
            }
        };
        let staunch=self.bleeding_out(other);
        let stage=self.infection_stage(other);
        // A town's healer ends any infection, dearly. Anyone else ends what their work is good enough for.
        let cures=stage.is_some_and(|stage|hand.is_none()||rules.cures_at.get(stage).is_some_and(|needed|quality>=*needed));
        let takes=stage.filter(|stage|!cures&&stage+1==rules.stages.len()).and_then(|_|other.fighting.injuries.iter().find(|wound|wound.infected)).map(|wound|wound.part).filter(|part|self.limb(*part));
        let dresses=other.fighting.injuries.iter().any(|wound|wound.open(self.time)&&wound.dressing<quality);
        let sets=other.fighting.injuries.iter().any(|wound|self.care_sets(wound,hand));
        if !(staunch||sets||dresses||cures||takes.is_some()) {return Err(Failure::InvalidParams);}
        let ends=stage.filter(|_|cures||takes.is_some());
        let fee=match care {Care::Own=>0,Care::Medic {..}=>rules.practice_fee(staunch,ends),Care::Town=>rules.town_fee(staunch,ends)};
        if self.players[actor.index()].wallet<fee {return Err(Failure::InsufficientCol);}
        Ok(CarePlan {hand,level,kit:kit.map(|kit|(kit.0,kit.1,kit.2)),quality,fee,staunch,stage,cures,takes})
    }
    /// Checks that a treatment can begin and says how long it takes: the verb's time,
    /// and less for a practised hand.
    pub fn start_treat(&self,actor:PlayerId,patient:PlayerId,care:Care)->Result<u32,Failure> {
        let plan=self.care_plan(actor,patient,care)?;
        let verb=self.content.runtime.verb(VerbName::Treat).unwrap_or_else(||panic!("treat requires an authored verb definition"));
        let quicker=1000-i64::from(plan.level)*i64::from(self.content.apothecary.aid_speed);
        Ok(u32::try_from(mul_div(i64::from(self.content.verbs[verb.index()].min_minutes),quicker.max(i64::from(self.content.world_physics.treatment_min_time_share)),1000)).expect("no longer than the verb").max(1))
    }
    /// The treatment is done. Whatever the plan found is seen to: the bleed stopped, every
    /// open wound the care betters dressed, what wanted setting set, the infection ended
    /// or the limb it was in taken off; and the fee paid.
    pub(crate) fn complete_treat(&mut self,actor:PlayerId,patient:PlayerId,care:Care)->Result<(),Failure> {
        let plan=self.care_plan(actor,patient,care)?;
        let content=std::sync::Arc::clone(&self.content);
        let rules=&content.medicine;
        let location=self.players[actor.index()].body.location;
        let helper=plan.hand.filter(|hand|*hand!=patient);
        if let Some((holder,kind,grade))=plan.kit {self.spend_use(holder,kind,grade,1)?;}
        if plan.fee>0 {
            self.ledger.service(crate::ledger::Service::Care,u64::from(plan.fee));self.players[actor.index()].wallet-=plan.fee;
            match plan.hand {
                Some(medic)=>{
                    let earner=&mut self.players[medic.index()];
                    earner.wallet=earner.wallet.checked_add(plan.fee).expect("a fee fits a purse");
                    earner.medicine.tally.fees=earner.medicine.tally.fees.saturating_add(plan.fee);
                    earner.medicine.tally.patients=earner.medicine.tally.patients.saturating_add(1);
                    let tally=&mut self.players[actor.index()].medicine.tally;tally.paid=tally.paid.saturating_add(plan.fee);
                    self.note_group_earnings(medic,plan.fee);
                    self.record(Receipt::PatientSeen {healer:medic,patient,fee:i32::try_from(plan.fee).expect("a fee fits")},location);
                }
                None=>{
                    self.money_sinks+=u64::from(plan.fee);self.ledger.money_sink(crate::ledger::MoneySink::Care,u64::from(plan.fee));
                    let tally=&mut self.players[actor.index()].medicine.tally;tally.paid_town=tally.paid_town.saturating_add(plan.fee);
                }
            }
        }
        if plan.hand.is_none() {self.record(Receipt::HealerVisited {patient,fee:i32::try_from(plan.fee).expect("a fee fits")},location);}
        let mut done=0u16;
        if plan.staunch&&let Some(condition)=rules.bleeding_out&&self.lift_condition(patient,condition) {
            done+=1;
            // Read before the care dresses the wounds, which changes how fast they bleed.
            let blow=self.bleeding_blow(patient);
            match helper {
                Some(hand)=>{
                    let tally=&mut self.players[hand.index()].medicine.tally;tally.staunched=tally.staunched.saturating_add(1);
                    self.record_with_causes(Receipt::BleedingStoppedBy {healer:hand,patient,quality:i32::from(plan.quality)},location,Some(Vec::new()),blow.map(crate::receipt::event_reason).into_iter().collect(),None);
                }
                None=>{
                    if plan.hand.is_some() {let tally=&mut self.players[patient.index()].medicine.tally;tally.staunched=tally.staunched.saturating_add(1);}
                    self.record_with_causes(Receipt::BleedingStopped {patient,quality:i32::from(plan.quality)},location,Some(Vec::new()),blow.map(crate::receipt::event_reason).into_iter().collect(),None);
                }
            }
        }
        // Every wound the care betters is dressed, and what wanted setting is set.
        let mut dressed=0u16;
        for at in 0..self.players[patient.index()].fighting.injuries.len() {
            let mut wound=self.players[patient.index()].fighting.injuries[at];
            let sets=if rules.on() {self.care_sets(&wound,plan.hand)} else {wound.untended(&self.battle)};
            let dresses=rules.on()&&wound.open(self.time)&&wound.dressing<plan.quality;
            if !sets&&!dresses {continue;}
            if let Some(kind)=wound.wound {
                let def=&self.battle.wounds[usize::from(kind)];
                for (dimension,tag) in def.treat_tags.iter().enumerate() {
                    let name=&self.battle.tags[tag.index()];
                    if sets&&name!="treat:bleed"||dresses&&name=="treat:bleed" {wound.care|=1u64<<dimension;}
                }
                let needed=if def.treat_tags.len()==64 {u64::MAX} else {(1u64<<def.treat_tags.len())-1};
                wound.treated=wound.care&needed==needed;
            } else if sets||dresses {wound.treated=true;}
            if dresses {wound.dressing=plan.quality;wound.tended=self.time;dressed+=1;}
            if rules.on() {
                let (mends,closes)=self.healing(&wound,wound.dressing,plan.hand);
                if let (Some(known),Some(mends))=(wound.mends,mends) {wound.mends=Some(known.min(mends));}
                if wound.open_until.is_some() {wound.open_until=Some(wound.mends.unwrap_or(closes));}
            } else {
                let days=u32::from(self.battle.wounds[usize::from(wound.wound.expect("an untended wound is a wound"))].heal_days);
                let set=self.set_until(actor,days);
                wound.mends=Some(wound.mends.map_or(set,|mends|mends.min(set)));
            }
            self.players[patient.index()].fighting.injuries[at]=wound;
            done+=1;
        }
        match plan.hand {
            Some(hand)=>self.count_dressed(hand,patient,plan.quality,dressed,false),
            None=>{let tally=&mut self.players[patient.index()].medicine.tally;tally.town_dressed=tally.town_dressed.saturating_add(dressed);}
        }
        if let Some(stage)=plan.stage {
            let told=i32::try_from(stage+1).expect("stages fit");
            if plan.cures {
                self.end_infection(patient,plan.quality);done+=1;
                if let Some(hand)=plan.hand {let tally=&mut self.players[hand.index()].medicine.tally;tally.cured=tally.cured.saturating_add(1);}
                match helper {
                    Some(hand)=>{self.record(Receipt::InfectionCuredBy {healer:hand,patient,stage:told},location);}
                    None=>{self.record(Receipt::InfectionCured {patient,stage:told},location);}
                }
            } else if let Some(part)=plan.takes {
                let lost=self.lose_limb(patient,part,plan.quality);done+=1;
                if let Some(hand)=plan.hand {let tally=&mut self.players[hand.index()].medicine.tally;tally.limbs_taken=tally.limbs_taken.saturating_add(1);}
                match helper {
                    Some(hand)=>{self.record(Receipt::LimbTakenBy {healer:hand,patient,injury_encoding:lost},location);}
                    None=>{self.record(Receipt::LimbTaken {patient,injury_encoding:lost},location);}
                }
            }
        }
        assert!(done>0,"a validated treatment course must improve its patient");
        let Some(hand)=plan.hand else {return Ok(());};
        // Seeing to oneself is told as that, where the pack tells of it.
        let own=hand==patient&&content.runtime.chronicle(ChronicleName::TendedSelf).is_some();
        let receipt=if own {Receipt::TendedSelf {patient:hand,wounds_treated:i32::from(done)}} else {Receipt::Treated {medic:hand,patient:(hand!=patient).then_some(patient),wounds_treated:i32::from(done)}};
        let event=self.record(receipt,location);
        if let Some(hand)=helper {
            self.relation_effect(patient,hand,RelRuleName::TreatedMe,event,None);self.witness_incidents(event,&[patient]);
            let shelf=&mut self.players[hand.index()].apothecary.shelf;shelf.aided_out=shelf.aided_out.saturating_add(1);
            // Whoever was tended knows now how good the hand was.
            if let (Some(kind),Some(skill))=(content.runtime.fact(FactName::PlayerSkill),content.runtime.skill(SkillName::FirstAid)) {
                let value=i32::from(self.skill(hand,SkillName::FirstAid));
                self.learn(patient,Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind,a:hand.0,b:u32::from(skill.0)},value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
            }
        }
        // A timed course is one practice opportunity, however many wounds it sees to.
        self.grow_skill(hand,SkillName::FirstAid,content.apothecary.aid_gain,SkillLearningSource::Treatment,if hand==actor {self.players[actor.index()].activity.as_ref().filter(|activity|matches!(activity.action,a2_protocol::Action::Treat {..})).map(|activity|self.time.0-activity.started.0)} else {Some(0)});
        Ok(())
    }
    /// A poultice put on someone who is inflamed draws it out: the stages a poultice
    /// ends, and no further. Says whether there was such an infection to end.
    pub(crate) fn poultice_draws(&mut self,by:PlayerId,patient:PlayerId)->bool {
        let Some(stage)=self.infection_stage(&self.players[patient.index()]).filter(|stage|*stage<usize::from(self.content.medicine.poultice_cures)) else {return false;};
        self.end_infection(patient,0);
        let location=self.players[patient.index()].body.location;
        let tally=&mut self.players[by.index()].medicine.tally;tally.cured=tally.cured.saturating_add(1);
        let told=i32::try_from(stage+1).expect("stages fit");
        if by==patient {self.record(Receipt::InfectionCured {patient,stage:told},location);} else {self.record(Receipt::InfectionCuredBy {healer:by,patient,stage:told},location);}
        true
    }

    /// How many dressings a person has of a kit of this kind and grade: what is left in
    /// the one they have open and all of every other they carry.
    pub(crate) fn uses_held(&self,player:&Player,kind:ItemKindId,grade:u8)->u32 {
        let held=player.larder.pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(0,|held|u32::from(held.qty));
        let each=u32::from(self.content.medicine.uses(kind));
        match player.medicine.kit {Some((open,at,left)) if (open,at)==(kind,grade)&&held>0=>(held-1)*each+u32::from(left).min(each),_=>held*each}
    }
    /// Uses `count` of something carried at a grade. A kit that holds several dressings
    /// is opened by the first and goes when its last is used; a kit opened and then set
    /// aside for another is not gone back to.
    pub(crate) fn spend_use(&mut self,id:PlayerId,kind:ItemKindId,grade:u8,count:u16)->Result<(),Failure> {
        let each=self.content.medicine.uses(kind);
        if each<=1 {return self.take_graded(id,kind,grade,count, Some(crate::ledger::Loss::Used));}
        if self.uses_held(&self.players[id.index()],kind,grade)<u32::from(count) {return Err(Failure::MissingItems);}
        for _ in 0..count {
            let open=self.players[id.index()].medicine.kit.filter(|(open,at,_)|(*open,*at)==(kind,grade)&&self.players[id.index()].larder.pantry.iter().any(|held|(held.kind,held.grade)==(kind,grade)));
            let left=open.map_or(each,|(_,_,left)|left.min(each))-1;
            if left==0 {self.take_graded(id,kind,grade,1, Some(crate::ledger::Loss::Used))?;}
            self.players[id.index()].medicine.kit=(left>0).then_some((kind,grade,left));
        }
        Ok(())
    }

    /// Opens a practice where the actor stands, or closes the one they keep.
    pub(crate) fn keep_practice(&mut self,id:PlayerId,open:bool)->Result<(),Failure> {
        let rules=&self.content.medicine;
        if !rules.on() {return Err(Failure::NotAllowedHere);}
        let location=self.players[id.index()].body.location;
        let kept=self.players[id.index()].medicine.practice;
        if !open {
            let Some(at)=kept else {return Err(Failure::InvalidParams);};
            self.set_practice(id,None);
            self.record(Receipt::PracticeClosed {healer:id},at);
            return Ok(());
        }
        let place=&self.content.locations[location.index()];
        if !place.safe||!matches!(place.kind,a2_content::LocationKind::Town|a2_content::LocationKind::Village) {return Err(Failure::NotAllowedHere);}
        if self.aid_level(id)<rules.practice_level.max(1) {return Err(Failure::MissingSkill);}
        if kept==Some(location) {return Err(Failure::InvalidParams);}
        self.set_practice(id,Some(location));
        self.record(Receipt::PracticeOpened {healer:id,aid_level:i32::from(self.aid_level(id))},location);
        Ok(())
    }

    /// What grows in a place and is to be had by going off the path for it, ascending.
    pub fn forageable(content:&Content,location:LocationId)->Vec<ItemKindId> {
        let mut found:Vec<ItemKindId>=content.ingredients.iter().filter(|ingredient|ingredient.from==Origin::Forage(location)).map(|ingredient|ingredient.item).collect();
        found.sort();found.dedup();found
    }
    /// Checks that `id` can forage where they stand and says how many minutes it takes.
    pub(crate) fn start_forage(&self,id:PlayerId,hours:u8)->Result<u32,Failure> {
        let rules=&self.content.medicine;
        let place=&self.content.locations[self.players[id.index()].body.location.index()];
        if !rules.on()||rules.forage_per_hour==0||place.safe||place.kind!=a2_content::LocationKind::Field {return Err(Failure::NotAllowedHere);}
        if hours==0||hours>6 {return Err(Failure::InvalidParams);}
        Ok(u32::from(hours)*60)
    }
    /// How many things `minutes` of foraging turn up for this person, permille of one.
    fn forage_yield(&self,id:PlayerId,minutes:u32)->i64 {
        let rules=&self.content.medicine;
        let better=1000+mul_div(i64::from(self.reach(id,SkillName::Foraging)),i64::from(rules.forage_skill),1000)+i64::from(self.aid_level(id))*i64::from(rules.forage_aid);
        mul_div(mul_div(i64::from(rules.forage_per_hour),i64::from(minutes),60),better,1000)
    }
    /// The foraging is done. Whatever the place met them with has been fought; those
    /// still standing who were not driven off take up what they found, as good as
    /// their eye for it, and may have come on a hidden way out of a place where
    /// something grows.
    pub(crate) fn complete_forage(&mut self,id:PlayerId,minutes:u32,episode:EpisodeId,members:&[PlayerId])->u16 {
        let content=std::sync::Arc::clone(&self.content);
        let rules=&content.medicine;
        let location=self.players[id.index()].body.location;
        let place=&content.locations[location.index()];
        let rate=u16::try_from(mul_div(i64::from(place.encounters_per_hour),i64::from(rules.forage_encounters),1000)).expect("a share of a rate fits");
        let encounter=self.encounters(id,location,minutes,rate,episode);
        let grows=self.countryside_forageable(location);
        let tiring=content.runtime.verb(VerbName::Forage).map_or(0,|verb|content.verbs[verb.index()].fatigue_per_hour);
        let step=i64::from(content.angling.grade_step.max(1))*i64::from(content.world_physics.forage_grade_skill_divisor);
        let mut found=0u16;
        for &member in members {
            if !self.players[member.index()].is_alive() {continue;}
            self.fatigue(member,minutes,tiring);
            let tally=&mut self.players[member.index()].medicine.tally;tally.forage_minutes=tally.forage_minutes.saturating_add(minutes);
            if !encounter.retreated {
                let mut rng=self.chance_stream(RngTag::Forage,u64::from(member.0),u64::from(episode.0));
                let reach=i64::from(self.reach(member,SkillName::Foraging));
                if !grows.is_empty() {
                    let finds=self.forage_yield(member,minutes);
                    let whole=mul_div(finds,1,1000)+i64::from(rng.range(self,DrawKind::ForageYield,member,0,1000)<u32::try_from(finds.rem_euclid(1000)).expect("a remainder fits"));
                    for _ in 0..whole {
                        let kind=grows[rng.range(self,DrawKind::ForageKind,member,0,u32::try_from(grows.len()).expect("kinds fit")) as usize];
                        let kind=self.identify_find(member,kind,u16::try_from(reach).expect("foraging reach fits"),&mut rng);
                        // As good as the eye that picked it: plain from anyone, better with practice.
                        let grade=u8::try_from((i64::from(a2_content::making::PLAIN)+mul_div(reach,1,step)-i64::from(rng.range(self,DrawKind::ForageGrade,member,0,u32::from(content.world_physics.forage_grade_jitter_span)))).clamp(1,5)).expect("a grade fits");
                        match self.gain_graded(member,kind,grade,1, Some(crate::ledger::Source::Found)) {
                            Ok(())=>{self.gathered_named_find(member,kind);self.note_first(member,a2_model::whimsy::First::Plant(kind));found+=1;let tally=&mut self.players[member.index()].medicine.tally;tally.foraged=tally.foraged.saturating_add(1);}
                            Err(_)=>{self.ledger.item_source(kind,crate::ledger::Source::Found,1);self.ledger.item_loss(kind,crate::ledger::Loss::Discarded,1);self.left_behind(member,location,kind);break;}
                        }
                    }
                }
                for key in content.keys.iter().filter(|key|key.from==Origin::Forage(location)) {if rng.roll(self,DrawKind::ForageKey,member,key.chance) {self.hand_key(member,key.item,location, crate::ledger::Source::Found);}}
                if !grows.is_empty() {
                    let ways=self.search_ways(member,episode,RngTag::Forage,self.reach(member,SkillName::Searching).max(self.reach(member,SkillName::Foraging)),mul_div(i64::from(rules.forage_discovery),i64::from(minutes),i64::from(content.tuning.explore_minutes.max(1))));
                    for way in ways {
                        let tally=&mut self.players[member.index()].medicine.tally;tally.forage_finds=tally.forage_finds.saturating_add(1);
                        self.record(Receipt::ForageFound {finder:member,origin:location},way);
                    }
                }
            }
            self.grow_skill(member,SkillName::Foraging,u16::try_from(mul_div(i64::from(rules.forage_gain),i64::from(minutes),60).min(1000)).expect("a gain fits"),SkillLearningSource::Foraging,Some(minutes));
            self.observe_facts(member);
        }
        self.record(Receipt::Forage {foragers:members.iter().copied().collect(),gathered:i32::from(found)},location);
        encounter.wins
    }

    /// The day's turn for medicine: what has closed over is closed, and every wound
    /// still open on someone who carries no infection yet may go bad.
    pub(crate) fn day_medicine(&mut self) {
        let content=std::sync::Arc::clone(&self.content);
        let rules=&content.medicine;
        let Some(&first)=rules.stages.first().filter(|_|rules.on()) else {return;};
        let (now,day)=(self.time,self.time.day());
        for raw in 0..self.players.len() {
            if !self.players[raw].is_alive()||self.players[raw].fighting.injuries.is_empty() {continue;}
            for wound in &mut self.players[raw].fighting.injuries {if wound.open_until.is_some_and(|until|until<=now)&&!wound.infected {wound.open_until=None;}}
            if self.infection_stage(&self.players[raw]).is_some() {continue;}
            let id=self.players[raw].id;
            let turned=(0..self.players[raw].fighting.injuries.len()).find(|at|{
                let wound=&self.players[raw].fighting.injuries[*at];
                if !wound.open(now) {return false;}
                let days=u32::try_from(mul_div(i64::from(now.0.saturating_sub(wound.tended.0)),1,i64::from(MINUTES_PER_DAY))).expect("days fit");
                let chance=rules.infection_chance(wound.dressing,days,wound.severity,self.foul_share(wound.foul));
                self.chance(DrawKind::Infection,id,u64::from(id.0),(u64::from(day)<<8)|u64::try_from(*at).expect("wounds fit"),Odds::roll(Permille::new(i32::from(chance)))).happened()
            });
            let Some(at)=turned else {continue;};
            self.players[raw].fighting.injuries[at].infected=true;
            let value=self.players[raw].fighting.injuries[at].chronicle_value();
            let tally=&mut self.players[raw].medicine.tally;tally.infections=tally.infections.saturating_add(1);
            self.apply_condition(id,first,1);
            let location=self.players[raw].body.location;
            self.record(Receipt::WoundInfected {patient:id,injury_encoding:value},location);
        }
    }
    /// Someone has set out from a safe place: whether they carry a medkit is counted.
    pub(crate) fn departed_with_kit(&mut self,id:PlayerId) {
        let player=&self.players[id.index()];
        if !player.larder.pantry.iter().any(|held|self.content.remedy_kind(held.kind)==Some(RemedyKind::Medkit)) {return;}
        let tally=&mut self.players[id.index()].medicine.tally;tally.kit_trips=tally.kit_trips.saturating_add(1);
    }

    /// What anyone standing by can see of how a person is hurt.
    pub(crate) fn observe_hurt(&self,player:&Player)->Hurt {
        let open=||player.fighting.injuries.iter().filter(|wound|wound.open(self.time));
        Hurt {bleeding:self.bleeding_out(player),open:u8::try_from(open().count()).unwrap_or(u8::MAX),dressing:open().map(|wound|wound.dressing).min().unwrap_or(0),
            unset:player.fighting.injuries.iter().any(|wound|wound.untended(&self.battle)),infection:self.infection_stage(player).map_or(0,|stage|u8::try_from(stage+1).expect("stages fit"))}
    }
    pub(crate) fn observe_medicine(&self,player:&Player)->MedicineStatus {
        let kit=player.medicine.kit.filter(|(kind,grade,_)|player.larder.pantry.iter().any(|held|(held.kind,held.grade)==(*kind,*grade))).map(|(kind,grade,left)|Graded {kind,grade,qty:u16::from(left)});
        MedicineStatus {kit,practice:player.medicine.practice,hand:self.aid_level(player.id)}
    }
    /// Who tends people for pay where a person stands, and for how much.
    pub(crate) fn observe_care_here(&self,player:&Player)->LocalCare {
        let rules=&self.content.medicine;
        let location=player.body.location;
        if !rules.on()||!self.content.locations[location.index()].safe {return LocalCare::default();}
        let stages=0..rules.stages.len();
        let healer=self.content.healer_at(location).then(||CareQuote {visit:rules.town_fee(false,None),staunch:u32::from(rules.staunch_fee),cures:stages.clone().map(|stage|rules.town_fee(false,Some(stage))-rules.town_fee(false,None)).collect(),quality:rules.town_quality});
        let nearby:Vec<&Player>=self.practices_at(location).iter().map(|id|&self.players[id.index()]).filter(|medic|medic.id!=player.id&&self.practising(medic,location)).collect();
        let booked=if nearby.is_empty() {Vec::new()} else {self.booked_practitioners(player.id)};
        let practices=nearby.into_iter().filter(|medic|self.practice_available(medic,location,&booked)).map(|medic|PracticeQuote {medic:medic.id,
            supports_closed_wound:player.fighting.injuries.iter().any(|wound|self.support_until(wound,medic.id).is_some()),
            quote:CareQuote {visit:rules.practice_fee(false,None),staunch:rules.practice_fee(true,None)-rules.practice_fee(false,None),cures:stages.clone().map(|stage|rules.practice_fee(false,Some(stage))-rules.practice_fee(false,None)).collect(),quality:0}}).collect();
        LocalCare {healer,practices}
    }
    pub(crate) fn validate_medicine(&self)->Result<(),String> {
        let rules=&self.content.medicine;
        for player in &self.players {
            let carry=&player.fighting;
            for (i,wound) in player.fighting.injuries.iter().enumerate() {
                let failed=if wound.id.0>=player.fighting.next_injury {Some(format!("is not below the next injury id {}",player.fighting.next_injury))}
                    else if player.fighting.injuries[..i].iter().any(|known|known.id==wound.id) {Some("is held twice".to_string())}
                    else if wound.blood_checked>self.time {Some(format!("had its bleeding checked at minute {}, after now",wound.blood_checked.0))}
                    else if wound.origin.is_some_and(|origin|match origin.source {crate::bridge::WorldDamageSource::Player(id)=>id.index()>=self.players.len(),crate::bridge::WorldDamageSource::Boss(id)=>id.index()>=self.bosses.len(),crate::bridge::WorldDamageSource::Monster {monster,..}=>monster.index()>=self.content.monsters.len(),_=>false}) {Some(format!("names an unknown origin {:?}",wound.origin))}
                    else {None};
                if let Some(failed)=failed {return Err(format!("persistent injury identity or origin violated: {} ({})'s injury {} {failed}",self.player_name(player.id),player.id.0,wound.id.0));}
            }
            // The admitted maximum reads injury care and made parts, so validate those
            // references before building the retained body's physiology.
            let body=self.battle.bridge.as_ref().map(|bridge|&self.battle.bodies[self.battle.species[bridge.player_species.index()].body.index()]);
            for wound in carry.injuries.iter() {
                let prosthetic_bad=wound.prosthetic.is_some_and(|id|self.items.get(id.index()).is_none_or(|item|item.owner!=crate::state::ItemOwner::Player(player.id)||self.links.prosthetics.get(item.kind.index()).copied().flatten().is_none_or(|made|body.is_some_and(|body|self.battle.prosthetics[made.index()].part_tags.iter().any(|tag|!body.parts[usize::from(wound.part)].tags.contains(tag))))));
                if wound.damage<0||body.is_some_and(|body|usize::from(wound.part)>=body.parts.len())||wound.wound.is_some_and(|kind|usize::from(kind)>=self.battle.wounds.len())||prosthetic_bad {
                    let held=wound.prosthetic.map(|id|format!("{id:?} owned by {:?}",self.items.get(id.index()).map(|item|&item.owner)));
                    return Err(format!("persistent injury anatomy or prosthetic violated: {} ({})'s injury {} part {} wound {:?} prosthetic {}",self.player_name(player.id),player.id.0,wound.id.0,wound.part,wound.wound,held.as_deref().unwrap_or("none")));
                }
            }
            let blood_valid=carry.blood.is_none_or(|blood|blood>=0)&&self.battle.bridge.as_ref().is_none_or(|bridge|self.carried_blood_valid(carry.blood,bridge.player_species,||self.combatant(player.id,a2_battle::ActorId(0),false,&[])));
            let safety=self.battle.core.stabilized.map_or(0,|status|self.battle.statuses[status.index()].duration);
            // A world death can precede any battle measurement; a living retained life
            // state always has measured blood and must never regain it through admission.
            if !blood_valid||carry.blood.is_some()&&carry.life.is_none()||carry.life.is_some_and(|life|life!=a2_battle::LifeState::Dead)&&carry.blood.is_none()||carry.life==Some(a2_battle::LifeState::Dead)&&player.is_alive()||carry.stabilization_checked>self.time||carry.stabilized_ticks>safety||carry.stabilized_ticks>0&&carry.life!=Some(a2_battle::LifeState::Downed) {return Err("persistent battle physiology violated".into());}
            if player.fighting.injuries.iter().any(|wound|wound.dressing>5||usize::from(wound.foul)>rules.fouls.len()||wound.tended>self.time) {return Err("wound dressing violated".into());}
            if player.fighting.injuries.iter().filter(|wound|wound.infected).count()>1 {return Err("more than one wound holds the infection".into());}
            if player.is_alive()&&player.fighting.injuries.iter().any(|wound|wound.infected)&&self.infection_stage(player).is_none() {return Err("an infected wound with no infection".into());}
            if player.medicine.practice.is_some_and(|at|at.index()>=self.locations.len()||!self.content.locations[at.index()].safe) {return Err("a practice is kept in a safe place".into());}
            if player.medicine.kit.is_some_and(|(kind,grade,left)|kind.index()>=self.content.items.len()||!(1..=5).contains(&grade)||left==0||left>=rules.uses(kind)) {return Err("open kit violated".into());}
        }
        Ok(())
    }
}

/// The word for how well a wound is dressed, crude to fine; "open" for one nobody has dressed.
pub fn dressing_word(quality:u8)->&'static str {["open","crudely dressed","roughly dressed","soundly dressed","well dressed","finely dressed"][usize::from(quality.min(5))]}

/// Whether an item is of a kind that a wound is dressed with.
pub fn dresses(content:&Content,item:ItemKindId)->bool {content.items.get(item.index()).is_some_and(|def|def.kind==ItemKind::Consumable)&&content.medicine.dressings.iter().any(|kit|kit.item==item)}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::combat::tests::{battle_pack, fixture_content};
    use crate::state::Life;
    use a2_content::stats::ConditionSlot;
    use a2_content::*;
    use a2_protocol::{Act, Action, Turn};

    pub(crate) const FIELD:LocationId=LocationId(0);
    pub(crate) const TOWN:LocationId=LocationId(1);
    pub(crate) const HOLLOW:LocationId=LocationId(2);
    pub(crate) const FIRST_AID:SkillId=SkillId(2);
    pub(crate) const FORAGING:SkillId=SkillId(3);
    pub(crate) const MEDKIT:ItemKindId=ItemKindId(4);
    pub(crate) const BANDAGE:ItemKindId=ItemKindId(5);
    pub(crate) const POULTICE:ItemKindId=ItemKindId(6);
    pub(crate) const THYME:ItemKindId=ItemKindId(7);
    const DAY:u32=1440;

    /// The combat fixture with medicine in it: a town beside the field and a hollow hidden
    /// off it, a medkit, a bandage and a poultice, a herb that grows in the field, the
    /// bleed and the three stages of an infection, and the shipped numbers. Nothing is
    /// met while foraging and nothing throws an infection off, so that what a test sees
    /// is what it did.
    pub(crate) fn clinic_content(count:u16)->Content {
        let mut c=fixture_content(count);
        c.locations.push(LocationDef {id:TOWN,name:"town".into(),kind:LocationKind::Town,safe:true,level_min:1,level_max:1,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:vec![],monument:false});
        c.locations.push(LocationDef {id:HOLLOW,name:"hollow".into(),kind:LocationKind::Field,safe:false,level_min:1,level_max:4,hidden:true,difficulty:1000,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:vec![],monument:false});
        c.edges=vec![EdgeDef {id:EdgeId(0),from:FIELD,to:TOWN,minutes:30,hidden:false,encounter_rate:0,difficulty:0,opens:Default::default()},EdgeDef {id:EdgeId(1),from:FIELD,to:HOLLOW,minutes:30,hidden:true,encounter_rate:0,difficulty:0,opens:Default::default()}];
        c.skills.push(SkillDef {id:FIRST_AID,name:"first-aid".into()});c.skills.push(SkillDef {id:FORAGING,name:"foraging".into()});
        for (id,name,kind) in [(MEDKIT,"Field Medkit",ItemKind::Consumable),(BANDAGE,"Linen Bandage",ItemKind::Consumable),(POULTICE,"Poultice",ItemKind::Consumable),(THYME,"Hill Thyme",ItemKind::Ingredient)] {
            c.items.push(ItemKindDef {id,name:name.into(),kind,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:90,sell_price:20,weapon_type:None, armor_slot:if kind==a2_content::ItemKind::Armor {Some(a2_base::ArmorSlot::Torso)}else{None}});
        }
        c.items[1].heal=0;
        for (item,kind) in [(MEDKIT,RemedyKind::Medkit),(BANDAGE,RemedyKind::Bandage),(POULTICE,RemedyKind::Poultice)] {c.remedies.push(RemedyDef {item,kind,potency:1000,heals:0,eases:0,condition:None});}
        c.ingredients.push(IngredientDef {item:THYME,group:Some(FoodGroup::Greens),from:Origin::Forage(FIELD)});
        let mut condition=|name:&str,slot:ConditionSlot,lasts_minutes:u16,then:Option<ConditionId>|{let id=ConditionId(u16::try_from(c.conditions.len()).unwrap());c.conditions.push(ConditionDef {id,name:name.into(),title:name.into(),slot:Some(slot),describe:String::new(),lasts_minutes,graded:false,modifiers:Vec::new(),in_a_fight:None,then});id};
        let bleeding=condition("bleeding-out",ConditionSlot::Bleeding,180,None);
        let septic=condition("septic",ConditionSlot::Infection,2160,None);
        let fevered=condition("fevered",ConditionSlot::Infection,2880,Some(septic));
        let inflamed=condition("inflamed",ConditionSlot::Infection,2880,Some(fevered));
        c.medicine=MedicineDef {hand_points:1,place_points:[-2,0,2,3],quality_step:3,kit_per_grade:1,dressings:vec![DressingDef {item:MEDKIT,points:4,uses:4},DressingDef {item:BANDAGE,points:2,uses:1}],
            mend_share:[1400,1250,1100,1000,900,800],close_days:10,chance:[60,30,12,4,2,1],rise:[40,10,2,0,0,0],severity_share:[500,1000,1600],fouls:vec![FoulDef {creature:Some("beast".into()),place:None,share:1400,word:"a bite".into()}],
            stages:vec![inflamed,fevered,septic],throws_off:vec![0,0,0],cures_at:vec![2,4,5],poultice_cures:1,rot_limb:0,
            bleeding_out:Some(bleeding),bleed_minutes:180,bleed_floor:30,heavy_bleed:3,town_quality:3,visit_fee:60,staunch_fee:40,cure_fees:vec![60,200,500],practice_share:700,practice_level:1,
            forage_per_hour:1500,forage_skill:1000,forage_aid:100,forage_gain:12,forage_encounters:0,forage_discovery:1500};
        c.apothecary.aid_step=250;c.apothecary.aid_gain=15;c.apothecary.aid_speed=100;c.apothecary.aid_mends=0;c.apothecary.per_grade=150;
        c.angling.grade_step=150;
        for (name,kind,min,max) in [("treat",VerbKind::Action,45,45),("forage",VerbKind::Action,60,360),("practise",VerbKind::Act,0,0),("wait",VerbKind::Action,1,360),("explore",VerbKind::Action,120,120)] {c.verbs.push(VerbDef {id:VerbId(u16::try_from(c.verbs.len()).unwrap()),name:name.into(),kind,resolver:name.into(),describe:String::new(),min_minutes:min,max_minutes:max,fatigue_per_hour:0,learns:vec![],chronicles:vec![]});}
        for name in ["treated","wound-infected","infection-worsened","infection-cured","infection-cured-by","limb-taken","limb-taken-by","limb-lost-to-rot","died-of-infection","bled-out","bleeding-stopped","bleeding-stopped-by","patient-seen","healer-visited","practice-opened","practice-closed","forage","forage-found","discovery","explore","fight-fought"] {
            if c.chronicle_kinds.iter().any(|kind|kind.name==name) {continue;}
            c.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(c.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});
        }
        c.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(c.rel_rules.len()).unwrap()),name:"treated-me".into(),trust:50,affinity:50,respect:10,familiarity:1,memory:false});
        // A way found is a way known.
        for (name,args,value) in [("location-exists",vec![FactType::Location],FactType::Bool),("route",vec![FactType::Location,FactType::Location],FactType::Minutes)] {
            if c.facts.iter().any(|fact|fact.name==name) {continue;}
            c.facts.push(FactKindDef {id:FactKindId(u16::try_from(c.facts.len()).unwrap()),name:name.into(),args,value,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:Some(name.into()),track:false,floor:1,cap:64});
        }
        c.tuning.explore_minutes=120;c.tuning.max_episode_minutes=360;c.population.wallet=300;
        c
    }
    /// A world of that content in which nobody wakes: the only events are the ones a test causes.
    pub(crate) fn clinic(count:u16)->World {let mut world=World::new(&clinic_content(count),battle_pack(),4);world.queue.clear();world}
    fn part(world:&World,name:&str)->u8 {
        let pack=&world.battle;
        u8::try_from(pack.bodies[pack.species[world.bridge().player_species.index()].body.index()].parts.iter().position(|def|def.name==name).unwrap()).unwrap()
    }
    /// A wound of the named kind on the named part as a fight that ended now would have
    /// left it, fouled by nothing; with no kind, the part cut off. `bound` is the quality
    /// it was bound at in the fight, 0 for one nobody bound.
    pub(crate) fn hurt(world:&mut World,id:PlayerId,on:&str,kind:Option<&str>,bound:u8)->usize {
        let def=kind.map(|name|world.battle.wounds.iter().position(|def|def.name==name).unwrap());
        // As a fight's aftermath has it: a wound that wants setting and has not had it takes the longer.
        let unset=world.bridge().untreated_heal;
        let (severity,permanent,days)=def.map_or((3,true,0),|at|{let def=&world.battle.wounds[at];(def.severity,def.permanent,u32::from(def.heal_days)*if def.needs_treatment&&bound==0 {u32::try_from(unset).unwrap()} else {1000}/1000)});
        let mut wound=Wounding::fresh(part(world,on),def.map(|at|u8::try_from(at).unwrap()),severity,permanent,bound>0,world.time,(!permanent).then(||SimTime(world.time.0+days*DAY)));
        world.open_wound(&mut wound,0,bound);
        world.add_wounding(id,wound);
        world.players[id.index()].fighting.injuries.len()-1
    }
    fn begin(world:&mut World,id:PlayerId,action:Action)->Result<(),Failure> {
        let report=world.apply(id,Turn {acts:Vec::new(),action});
        assert!(report.act_failures.is_empty());
        report.action_failure.map_or(Ok(()),Err)
    }
    /// Straight to the end of an action: nobody decides anything in between.
    fn act(world:&mut World,id:PlayerId,action:Action)->Result<(),Failure> {
        begin(world,id,action)?;
        let ends=world.players[id.index()].activity.as_ref().expect("the action began").ends;
        world.move_clock(ends);world.complete_episode(id);world.queue.retain(|_,event|!matches!(event,crate::state::EventKind::Wake {..}));world.decision_queue.clear();
        world.players[id.index()].failures.first().cloned().map_or(Ok(()),Err)
    }
    fn instant(world:&mut World,id:PlayerId,act:Act)->Result<(),Failure> {
        let report=world.apply(id,Turn {acts:vec![act],action:Action::Wait {minutes:1}});
        if let Some(activity)=world.players[id.index()].activity.clone() {world.move_clock(activity.ends);world.complete_episode(id);}
        world.queue.retain(|_,event|!matches!(event,crate::state::EventKind::Wake {..}));world.decision_queue.clear();
        report.act_failures.first().map_or(Ok(()),|(_,failure)|Err(failure.clone()))
    }
    fn treat(world:&mut World,by:PlayerId,patient:PlayerId,care:Care)->Result<(),Failure> {act(world,by,Action::Treat {patient,care})}
    fn told(world:&World,name:&str)->Vec<(Vec<PlayerId>,i32)> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).map(|event|(event.actors.clone(),event.value)).collect()}
    fn train(world:&mut World,id:PlayerId,proficiency:i32) {world.players[id.index()].slots[2]=Some(FIRST_AID);world.players[id.index()].proficiency.insert(FIRST_AID,Permille::new(proficiency));}
    #[test]
    fn a_dying_medic_finishes_treatment_before_the_condition() {
        let mut content=clinic_content(2);
        content.medicine.throws_off.fill(0);
        // The patient wakes to a decision when the treatment ends.
        for name in ["policy-potion-by-boldness","policy-retreat-by-boldness","policy-talk-by-sociability","policy-share-by-greed"] {
            content.curves.push(CurveDef {id:CurveId(content.curves.len() as u16),name:name.into(),curve:a2_base::fixed::Curve::new(&[(0,0),(1000,0)]).unwrap()});
        }
        let terminal=*content.medicine.stages.last().unwrap();
        let mut world=World::new(&content,battle_pack(),4);
        world.queue.clear();
        for player in &mut world.players {player.body.location=TOWN;}
        train(&mut world,ME,500);
        hurt(&mut world,FRIEND,"left-arm",Some("cut"),0);
        world.time=SimTime(1);
        world.apply_condition_lasting(ME,terminal,1,1);
        begin(&mut world,ME,Action::Treat {patient:FRIEND,care:Care::Own}).unwrap();
        let until=world.players[0].activity.as_ref().unwrap().ends;
        world.run_until(until);
        assert!(!world.players[0].is_alive());
        assert!(world.players[1].fighting.injuries[0].dressing>0);
    }

    #[test]
    fn packed_treatment_minimum_sets_the_fastest_practised_care() {
        let mut world=clinic(1);let patient=PlayerId(0);train(&mut world,patient,500);
        hurt(&mut world,patient,"left-arm",Some("gash"),0);
        std::sync::Arc::make_mut(&mut world.content).apothecary.aid_speed=500;
        let verb=world.content.runtime.verb(VerbName::Treat).unwrap();let minutes=world.content.verbs[verb.index()].min_minutes;
        assert_eq!(world.start_treat(patient,patient,Care::Own).unwrap(),u32::try_from(mul_div(i64::from(minutes),100,1000)).unwrap().max(1));
        std::sync::Arc::make_mut(&mut world.content).world_physics.treatment_min_time_share=500;
        assert_eq!(world.start_treat(patient,patient,Care::Own).unwrap(),u32::try_from(mul_div(i64::from(minutes),500,1000)).unwrap().max(1));
    }

    #[test]
    fn tuning_trace_records_actual_treatment_time_and_instant_medic_practice_separately() {
        let mut world=clinic(2);world.players[ME.index()].body.location=TOWN;world.players[FRIEND.index()].body.location=TOWN;
        train(&mut world,ME,0);hurt(&mut world,ME,"left-arm",Some("cut"),0);world.enable_tuning_trace().unwrap();
        treat(&mut world,ME,ME,Care::Own).unwrap();let events=world.take_tuning_trace();
        assert!(events.iter().any(|event|matches!(event,crate::tuning_trace::TuningEvent::SkillGain {player,skill,source:SkillLearningSource::Treatment,practice_minutes:Some(minutes),..} if *player==ME&&*skill==FIRST_AID&&*minutes>0)));
        train(&mut world,ME,500);world.players[ME.index()].medicine.practice=Some(TOWN);hurt(&mut world,FRIEND,"left-arm",Some("cut"),0);
        treat(&mut world,FRIEND,FRIEND,Care::Medic {medic:ME}).unwrap();let events=world.take_tuning_trace();
        assert!(events.iter().any(|event|matches!(event,crate::tuning_trace::TuningEvent::SkillGain {player,source:SkillLearningSource::Treatment,practice_minutes:Some(0),..} if *player==ME)));
    }
    fn stage(world:&World,id:PlayerId)->Option<usize> {world.infection_stage(&world.players[id.index()])}
    const ME:PlayerId=PlayerId(0);
    const FRIEND:PlayerId=PlayerId(1);

    #[test]
    fn treatment_practice_is_one_course_even_when_several_wounds_are_dressed() {
        let mut single=clinic(2);
        let mut several=clinic(2);
        for world in [&mut single,&mut several] {
            train(world,ME,0);
            world.players[ME.index()].body.location=TOWN;
            hurt(world,ME,"left-arm",Some("cut"),0);
        }
        hurt(&mut several,ME,"right-arm",Some("gash"),0);
        hurt(&mut several,ME,"torso",Some("puncture"),0);
        treat(&mut single,ME,ME,Care::Own).unwrap();
        treat(&mut several,ME,ME,Care::Own).unwrap();
        assert_eq!(told(&single,"treated").last().unwrap().1,1);
        assert_eq!(told(&several,"treated").last().unwrap().1,3);
        assert_eq!(several.players[ME.index()].proficiency[&FIRST_AID],single.players[ME.index()].proficiency[&FIRST_AID],"one treatment course earns the authored practice regardless of wound count");
        let proficiency=several.players[ME.index()].proficiency[&FIRST_AID];
        let receipts=several.chronicle.len();
        assert_eq!(treat(&mut several,ME,ME,Care::Own),Err(Failure::InvalidParams));
        assert_eq!(several.players[ME.index()].proficiency[&FIRST_AID],proficiency);
        assert_eq!(several.chronicle.len(),receipts);
    }

    #[test]
    fn a_serious_closed_wound_can_receive_one_course_of_practised_care() {
        let mut world=clinic(2);
        for id in [ME,FRIEND] {world.players[id.index()].body.location=TOWN;}
        train(&mut world,FRIEND,500);
        world.players[FRIEND.index()].medicine.practice=Some(TOWN);
        std::sync::Arc::make_mut(&mut world.content).apothecary.aid_mends=100;
        let at=hurt(&mut world,ME,"left-arm",Some("sprain"),0);
        let before=world.players[ME.index()].fighting.injuries[at];
        assert_eq!((before.open_until,before.treated),(None,false));
        assert!(world.observe(ME).here.life.care.practices.iter().any(|quote|quote.medic==FRIEND&&quote.supports_closed_wound),"the patient can ask about the practitioner's beneficial support without knowing their skill");
        assert_eq!(world.start_treat(ME,ME,Care::Own),Err(Failure::InvalidParams),"an untrained hand has no structural benefit to offer");
        assert_eq!(world.start_treat(ME,ME,Care::Town),Err(Failure::InvalidParams),"the town quote offers dressing, not a trained hand's structural improvement");
        treat(&mut world,ME,ME,Care::Medic {medic:FRIEND}).unwrap();
        let after=world.players[ME.index()].fighting.injuries[at];
        assert!(after.treated);
        assert_eq!((after.open_until,after.dressing),(None,0),"supporting a closed wound does not open or dress its skin");
        assert!(after.mends<before.mends,"a practised course brings its structural healing forward");
        let proficiency=world.players[FRIEND.index()].proficiency[&FIRST_AID];
        assert!(world.observe(ME).here.life.care.practices.iter().all(|quote|!quote.supports_closed_wound),"a completed supporting course is not advertised again");
        assert_eq!(treat(&mut world,ME,ME,Care::Medic {medic:FRIEND}),Err(Failure::InvalidParams));
        assert_eq!(world.players[FRIEND.index()].proficiency[&FIRST_AID],proficiency);
        world.players[ME.index()].fighting.injuries.clear();
        hurt(&mut world,ME,"left-arm",Some("nerve-damage"),0);
        assert_eq!(world.start_treat(ME,ME,Care::Medic {medic:FRIEND}),Err(Failure::InvalidParams),"permanent structural damage cannot be reversed by a treatment course");
    }

    #[test]
    fn a_practitioner_accepts_one_timed_patient_and_finishes_that_reservation() {
        let mut world=clinic(3);
        let medic=PlayerId(2);
        for player in &mut world.players {player.body.location=TOWN;}
        train(&mut world,medic,250);
        world.players[medic.index()].medicine.practice=Some(TOWN);
        for id in [ME,FRIEND] {hurt(&mut world,id,"left-arm",Some("cut"),0);}
        let care=Care::Medic {medic};
        begin(&mut world,ME,Action::Treat {patient:ME,care}).unwrap();
        assert!(world.observe(FRIEND).here.life.care.practices.is_empty(),"the observer cannot offer a practitioner already tending someone");
        assert_eq!(world.start_treat(FRIEND,FRIEND,care),Err(Failure::TargetUnavailable));
        let wallet=world.players[ME.index()].wallet;
        world.time=world.players[ME.index()].activity.as_ref().unwrap().ends;
        world.complete_episode(ME);
        assert!(world.players[ME.index()].failures.is_empty(),"the patient completing their own reservation is accepted");
        assert_eq!(wallet-world.players[ME.index()].wallet,42);
        assert_eq!(world.players[medic.index()].medicine.tally.patients,1);
        assert_eq!(world.observe(FRIEND).here.life.care.practices.len(),1);
        begin(&mut world,medic,Action::Treat {patient:FRIEND,care:Care::Own}).unwrap();
        assert_eq!(world.start_treat(FRIEND,FRIEND,care),Err(Failure::TargetUnavailable),"productive work makes the hand unavailable");
        assert!(world.observe(FRIEND).here.life.care.practices.is_empty());
        world.players[medic.index()].activity=None;
        begin(&mut world,medic,Action::Wait {minutes:60}).unwrap();
        assert!(world.start_treat(FRIEND,FRIEND,care).is_ok(),"waiting at the practice permits a patient");
        world.players[medic.index()].life=Life::Dead {at:world.time,event:EventId(0)};
        assert_eq!(world.start_treat(FRIEND,FRIEND,care),Err(Failure::TargetUnavailable));
    }

    #[test]
    fn a_companys_shared_patient_episode_is_one_practitioner_reservation() {
        let mut world=clinic(4);
        let medic=PlayerId(2);
        let outsider=PlayerId(3);
        for player in &mut world.players {player.body.location=TOWN;}
        train(&mut world,medic,250);
        world.players[medic.index()].medicine.practice=Some(TOWN);
        let content=std::sync::Arc::make_mut(&mut world.content);
        if !content.chronicle_kinds.iter().any(|kind|kind.name=="party-formed") {
            content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:"party-formed".into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema("party-formed"),consequences:crate::tests::shipped_consequences("party-formed")});
            content.resolve_runtime().unwrap();
        }
        world.join_party(ME,FRIEND).unwrap();
        for id in [ME,FRIEND,outsider] {hurt(&mut world,id,"left-arm",Some("cut"),0);}
        let waiting_wound=world.players[FRIEND.index()].fighting.injuries[0];
        let wallets=[ME,FRIEND,medic].map(|id|world.players[id.index()].wallet);
        let care=Care::Medic {medic};
        let minutes=world.start_treat(ME,ME,care).unwrap();
        begin(&mut world,ME,Action::Treat {patient:ME,care}).unwrap();
        assert_eq!(world.players[ME.index()].activity.as_ref().unwrap().ends.0-world.time.0,minutes);
        assert_eq!(world.players[ME.index()].activity.as_ref().unwrap().id,world.players[FRIEND.index()].activity.as_ref().unwrap().id);
        assert_eq!(world.start_treat(outsider,outsider,care),Err(Failure::TargetUnavailable));
        world.time=world.players[ME.index()].activity.as_ref().unwrap().ends;
        world.complete_episode(ME);
        assert!(world.players[ME.index()].failures.is_empty(),"followers sharing the patient's course are not another reservation");
        assert_eq!(world.players[medic.index()].medicine.tally.patients,1);
        assert_eq!([ME,FRIEND,medic].map(|id|world.players[id.index()].wallet),[wallets[0]-42,wallets[1],wallets[2]+42]);
        assert_eq!(world.players[FRIEND.index()].fighting.injuries[0],waiting_wound,"only the named patient receives care; followers wait through the same episode");
        assert_eq!(world.players[medic.index()].proficiency[&FIRST_AID],Permille::new(262),"one gain of fifteen on the remaining750 practice points");
        assert!(world.players[ME.index()].activity.is_none()&&world.players[FRIEND.index()].activity.is_none());
        world.complete_episode(FRIEND);
        assert_eq!(world.players[medic.index()].medicine.tally.patients,1);
        assert_eq!(world.players[medic.index()].proficiency[&FIRST_AID],Permille::new(262));
        assert_eq!(world.observe(outsider).here.life.care.practices.len(),1);
    }

    #[test]
    fn a_wound_that_broke_the_skin_is_open_until_dressed_and_mends_by_how_it_was() {
        let mut world=clinic(2);
        let days=|world:&World,name:&str|u32::from(world.battle.wounds.iter().find(|wound|wound.name==name).unwrap().heal_days);
        let (gash,bruise,bone)=(days(&world,"gash"),days(&world,"bruise"),days(&world,"fracture"));
        let cut=hurt(&mut world,ME,"left-arm",Some("gash"),0);
        let knock=hurt(&mut world,ME,"torso",Some("bruise"),0);
        let wounds=world.players[0].fighting.injuries.clone();
        assert_eq!((wounds[cut].dressing,wounds[cut].open(world.time),wounds[cut].mends),(0,true,Some(SimTime(gash*DAY*1400/1000))),"left open it takes two fifths longer");
        assert_eq!((wounds[knock].open(world.time),wounds[knock].open_until,wounds[knock].mends),(false,None,Some(SimTime(bruise*DAY))),"a bruise breaks no skin and mends as it always did");
        let seen=world.observe(ME).me.injuries;
        assert_eq!((seen[cut].open,seen[cut].dressing,seen[cut].infected,seen[cut].severable,seen[knock].open,seen[knock].severable),(true,0,false,true,false,false));
        assert_eq!(world.observe(FRIEND).here.players[0].hurt,Hurt {bleeding:false,open:1,dressing:0,unset:false,infection:0});
        // Bound in the fight by an untrained hand with a bandage: crude, and a quarter longer.
        let bound=hurt(&mut world,FRIEND,"left-arm",Some("gash"),1);
        assert_eq!((world.players[1].fighting.injuries[bound].dressing,world.players[1].fighting.injuries[bound].mends),(1,Some(SimTime(gash*DAY*1250/1000))));
        // Bare hands on the road: crude. Nothing is left to do after, so a second go is refused.
        treat(&mut world,ME,ME,Care::Own).unwrap();
        let after=world.players[0].fighting.injuries[cut];
        assert_eq!((after.dressing,after.tended,after.mends),(1,SimTime(45),Some(SimTime(45+gash*DAY*1250/1000).min(wounds[cut].mends.unwrap()))));
        assert_eq!(treat(&mut world,ME,ME,Care::Own),Err(Failure::InvalidParams));
        // With a medkit on the road it is rough; in a town, sound, and mends in its days from the dressing.
        world.add_graded(ME,MEDKIT,2,1, Some(crate::ledger::Source::Birth)).unwrap();
        treat(&mut world,ME,ME,Care::Own).unwrap();
        assert_eq!(world.players[0].fighting.injuries[cut].dressing,2);
        assert_eq!((world.players[0].medicine.kit,world.uses_held(&world.players[0],MEDKIT,2)),(Some((MEDKIT,2,3)),3),"one dressing out of the kit's four");
        world.players[0].body.location=TOWN;
        treat(&mut world,ME,ME,Care::Own).unwrap();
        let sound=world.players[0].fighting.injuries[cut];
        assert_eq!((sound.dressing,sound.mends),(3,Some(SimTime(world.time.0+gash*DAY).min(after.mends.unwrap()))));
        assert_eq!(world.players[0].medicine.tally.dressed_own,[1,1,1,0,0]);
        // A practised hand does better with the same kit in the same place, and is quicker about it.
        world.players[1].body.location=TOWN;train(&mut world,FRIEND,500);
        assert_eq!(world.aid_level(FRIEND),3);
        let before=world.time;
        treat(&mut world,FRIEND,ME,Care::Own).unwrap();
        assert_eq!((world.players[0].fighting.injuries[cut].dressing,world.time.0-before.0),(4,45*700/1000),"three levels, a medkit and a town are nine points; three levels are three tenths off the time");
        assert_eq!((world.players[1].medicine.tally.dressed_others,world.uses_held(&world.players[0],MEDKIT,2)),([0,0,0,1,0],1),"the patient's kit, in the medic's hands");
        assert_eq!(told(&world,"treated").last(),Some(&(vec![FRIEND,ME],1)));
        // A bone is set by the same verb, and takes its days from the setting; it was never open.
        let broken=hurt(&mut world,ME,"right-arm",Some("fracture"),0);
        assert_eq!(world.players[0].fighting.injuries[broken].mends,Some(SimTime(world.time.0+bone*DAY*2)),"unset, twice its days");
        let set_at=world.time.0;
        treat(&mut world,ME,ME,Care::Own).unwrap();
        let set=world.players[0].fighting.injuries[broken];
        assert_eq!((set.treated,set.dressing,set.open_until,set.mends),(true,0,None,Some(SimTime(set_at+45+bone*DAY))));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_kit_holds_its_dressings_and_goes_with_the_last() {
        let mut world=clinic(1);
        world.add_graded(ME,MEDKIT,3,2, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(ME,BANDAGE,2,2, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(world.uses_held(&world.players[0],MEDKIT,3),8);
        for left in [7u32,6,5,4,3] {world.spend_use(ME,MEDKIT,3,1).unwrap();assert_eq!(world.uses_held(&world.players[0],MEDKIT,3),left);}
        assert_eq!(world.players[0].larder.pantry.iter().find(|held|held.kind==MEDKIT).map(|held|held.qty),Some(1),"the first kit went with its fourth dressing");
        assert_eq!(world.players[0].medicine.kit,Some((MEDKIT,3,3)));
        assert_eq!(world.observe(ME).me.medicine.kit,Some(Graded {kind:MEDKIT,grade:3,qty:3}));
        assert_eq!(world.spend_use(ME,MEDKIT,3,4),Err(Failure::MissingItems));
        world.spend_use(ME,MEDKIT,3,3).unwrap();
        assert_eq!((world.uses_held(&world.players[0],MEDKIT,3),world.players[0].medicine.kit),(0,None));
        assert!(!world.players[0].larder.pantry.iter().any(|held|held.kind==MEDKIT));
        // A bandage is one dressing and is simply used.
        world.spend_use(ME,BANDAGE,2,1).unwrap();
        assert_eq!(world.uses_held(&world.players[0],BANDAGE,2),1);
        // The best of what is carried is what a wound is dressed with: a better-made kit before a plain one.
        world.add_graded(ME,MEDKIT,2,1, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(ME,MEDKIT,4,1, Some(crate::ledger::Source::Birth)).unwrap();
        hurt(&mut world,ME,"left-arm",Some("gash"),0);
        treat(&mut world,ME,ME,Care::Own).unwrap();
        assert_eq!((world.players[0].fighting.injuries[0].dressing,world.players[0].medicine.kit),(3,Some((MEDKIT,4,3))),"a superior kit is six points on the road");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn an_untreated_wound_goes_bad_more_readily_each_day_and_a_sound_dressing_rarely_does() {
        // Four hundred people with the same gash: half leave it open and half have it soundly dressed.
        let mut world=clinic(400);
        for raw in 0..400u32 {hurt(&mut world,PlayerId(raw),"left-arm",Some("gash"),if raw%2==0 {0} else {3});}
        let infected=|world:&World,dressed:bool|world.players.iter().filter(|player|(player.id.0%2==1)==dressed&&world.infection_stage(player).is_some()).count();
        let mut open_by_day=Vec::new();
        for day in 1..=5u32 {
            world.run_until(SimTime(day*DAY));
            let before=infected(&world,false);
            world.day_medicine();
            open_by_day.push((infected(&world,false)-before,200-before));
        }
        // Of those still clean, a larger share turns each day: 10%, 14%, 18%, 22%, 26% by the rule.
        let share=|(turned,clean):(usize,usize)|turned*1000/clean.max(1);
        assert!(share(open_by_day[0])<share(open_by_day[2])&&share(open_by_day[2])<share(open_by_day[4]),"{open_by_day:?}");
        assert!((60..=150).contains(&share(open_by_day[0]))&&(180..=340).contains(&share(open_by_day[4])),"{open_by_day:?}");
        assert!(infected(&world,false)>=100,"most of what is left open for five days goes bad: {}",infected(&world,false));
        assert!(infected(&world,true)<=8,"a sound dressing rarely does: {}",infected(&world,true));
        // What went bad is the wound, and it is told once for each person.
        let first=world.players.iter().find(|player|world.infection_stage(player)==Some(0)).unwrap();
        assert!(first.fighting.injuries[0].infected&&first.medicine.tally.infections==1);
        assert_eq!(told(&world,"wound-infected").len(),infected(&world,false)+infected(&world,true));
        assert_eq!(world.observe(first.id).me.injuries[0].infected,true);
        // The same days again from the same seed turn the same wounds.
        let again=|| {let mut world=clinic(400);for raw in 0..400u32 {hurt(&mut world,PlayerId(raw),"left-arm",Some("gash"),0);}world.time=SimTime(DAY);world.day_medicine();world.players.iter().filter(|player|world.infection_stage(player).is_some()).map(|player|player.id).collect::<Vec<_>>()};
        assert_eq!(again(),again());
        world.validate_invariants().unwrap();
    }

    #[test]
    fn what_fouled_a_wound_and_how_grave_it_is_tell_on_its_chance() {
        let world=clinic(1);
        let rules=&world.content.medicine;
        // The fixture's boar is a beast: a bite.
        assert_eq!((world.links.monster_foul[0],world.foul_at(FIELD,world.links.monster_foul[0]),world.foul_share(1),world.foul_share(0)),(1,1,1400,1000));
        assert_eq!(rules.infection_chance(0,0,2,world.foul_share(1)),84);
        assert!(rules.infection_chance(0,3,3,1000)>rules.infection_chance(0,3,2,1000)&&rules.infection_chance(0,3,2,1000)>rules.infection_chance(0,3,1,1000));
    }

    #[test]
    fn an_infection_worsens_by_stages_and_kills_unless_someone_ends_it() {
        let mut world=clinic(2);
        let inflamed=world.content.medicine.stages[0];
        let sicken=|world:&mut World,id:PlayerId,on:&str|{let at=hurt(world,id,on,Some("gash"),0);world.players[id.index()].fighting.injuries[at].infected=true;world.apply_condition(id,inflamed,1);};
        // Left alone in the torso: two days inflamed, two fevered, a day and a half septic, and dead.
        sicken(&mut world,ME,"torso");
        world.run_until(SimTime(2880-1));assert_eq!(stage(&world,ME),Some(0));
        world.run_until(SimTime(2880));assert_eq!(stage(&world,ME),Some(1));
        world.run_until(SimTime(5760));assert_eq!(stage(&world,ME),Some(2));
        // Its days are up, and the morning's mending leaves it: a wound gone bad does not close by itself.
        world.players[0].fighting.injuries[0].mends=Some(SimTime(100));world.mend();
        assert!(world.players[0].fighting.injuries.len()==1&&world.players[0].fighting.injuries[0].infected);
        world.run_until(SimTime(5760+2160-1));assert!(world.players[0].is_alive());
        world.run_until(SimTime(5760+2160));
        assert!(matches!(world.players[0].life,Life::Dead {..})&&world.players[0].body.hp==0);
        assert_eq!((told(&world,"infection-worsened"),told(&world,"died-of-infection").len(),told(&world,"death")),(vec![(vec![ME],2),(vec![ME],3)],1,vec![(vec![ME],i32::try_from(world.content.monsters.len()+world.content.bosses.len()+2).unwrap())]));
        world.validate_invariants().unwrap();
        // In a limb, where the pack says rot always takes the limb: the limb goes and the life stays.
        let mut content=clinic_content(2);content.medicine.rot_limb=1000;
        let mut world=World::new(&content,battle_pack(),4);world.queue.clear();
        sicken(&mut world,ME,"left-arm");hurt(&mut world,ME,"left-hand",Some("cut"),0);
        world.run_until(SimTime(5760+2160));
        let player=&world.players[0];
        assert!(player.is_alive()&&stage(&world,ME).is_none());
        assert_eq!(player.fighting.injuries.iter().map(|wound|(wound.part,wound.wound,wound.permanent,wound.infected)).collect::<Vec<_>>(),[(part(&world,"left-arm"),None,true,false)],"the arm, and the hand that hung from it");
        assert_eq!(told(&world,"limb-lost-to-rot"),[(vec![ME],player.fighting.injuries[0].chronicle_value())]);
        // A body that always throws it off never gets past the first stage.
        let mut content=clinic_content(2);content.medicine.throws_off=vec![1000,1000,1000];
        let mut world=World::new(&content,battle_pack(),4);world.queue.clear();
        sicken(&mut world,ME,"torso");
        world.run_until(SimTime(2880));
        assert!(stage(&world,ME).is_none()&&!world.players[0].fighting.injuries.iter().any(|wound|wound.infected));
        assert_eq!(told(&world,"infection-cured"),[(vec![ME],1)]);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn an_infection_is_ended_cheaply_early_and_dearly_late() {
        let mut world=clinic(3);let medic=PlayerId(2);
        let stages=world.content.medicine.stages.clone();
        let sicken=|world:&mut World,id:PlayerId,on:&str,stage:usize|{let at=hurt(world,id,on,Some("gash"),0);world.players[id.index()].fighting.injuries[at].infected=true;world.apply_condition(id,stages[stage],1);at};
        // Inflamed: bare hands do not end it, a medkit does, and so does a poultice.
        let at=sicken(&mut world,ME,"torso",0);
        treat(&mut world,ME,ME,Care::Own).unwrap();
        assert_eq!((stage(&world,ME),world.players[0].fighting.injuries[at].dressing,world.players[0].fighting.injuries[at].infected),(Some(0),1,true),"dressed crudely, and still bad");
        world.add_graded(ME,POULTICE,2,2, Some(crate::ledger::Source::Birth)).unwrap();
        instant(&mut world,ME,Act::Use {kind:POULTICE,grade:2,on:None}).unwrap();
        assert_eq!((stage(&world,ME),world.players[0].fighting.injuries[at].infected,told(&world,"infection-cured")),(None,false,vec![(vec![ME],1)]));
        assert_eq!(instant(&mut world,ME,Act::Use {kind:POULTICE,grade:2,on:None}),Err(Failure::InvalidParams),"a poultice is not spent on someone with nothing for it to draw");
        sicken(&mut world,FRIEND,"torso",0);
        world.add_graded(ME,MEDKIT,2,1, Some(crate::ledger::Source::Birth)).unwrap();
        treat(&mut world,ME,FRIEND,Care::Own).unwrap();
        assert_eq!((stage(&world,FRIEND),told(&world,"infection-cured-by"),world.players[0].medicine.tally.cured),(None,vec![(vec![ME,FRIEND],1)],2));
        // Fevered: a poultice does nothing for it, and a medkit in untrained hands does not end it.
        let fever=sicken(&mut world,ME,"torso",1);
        assert_eq!(instant(&mut world,ME,Act::Use {kind:POULTICE,grade:2,on:None}),Err(Failure::InvalidParams));
        treat(&mut world,ME,ME,Care::Own).unwrap();
        assert_eq!((stage(&world,ME),world.players[0].fighting.injuries[fever].dressing),(Some(1),2));
        // A medic of three levels with a kit, in a town: that is good work, and ends a fever.
        for id in [ME,medic] {world.players[id.index()].body.location=TOWN;}
        train(&mut world,medic,500);world.add_graded(medic,MEDKIT,2,1, Some(crate::ledger::Source::Birth)).unwrap();
        world.players[0].party=None;
        let wallet=world.players[0].wallet;
        assert_eq!(treat(&mut world,ME,ME,Care::Medic {medic}),Err(Failure::TargetUnavailable),"they keep no practice");
        instant(&mut world,medic,Act::Practise {open:true}).unwrap();
        treat(&mut world,ME,ME,Care::Medic {medic}).unwrap();
        assert_eq!((stage(&world,ME),world.players[0].fighting.injuries[fever].dressing,wallet-world.players[0].wallet),(None,4,(60+200)*700/1000),"seven tenths of what the town asks to be seen and to end a fever");
        // Septic in a limb, and only crude care to hand: the limb comes off, and that ends it.
        world.players[1].body.location=FIELD;
        let arm=sicken(&mut world,FRIEND,"left-arm",2);
        world.players[1].fighting.injuries[arm].dressing=5;
        let lost=world.players[1].fighting.injuries.len();
        treat(&mut world,FRIEND,FRIEND,Care::Own).unwrap();
        let friend=&world.players[1];
        assert!(stage(&world,FRIEND).is_none()&&friend.is_alive());
        let stump=friend.fighting.injuries.iter().find(|wound|wound.wound.is_none()).expect("the arm is gone");
        assert_eq!((stump.part,stump.permanent,stump.treated,stump.dressing,stump.open(world.time),friend.fighting.injuries.len()<=lost),(part(&world,"left-arm"),true,true,1,true,true));
        assert_eq!(told(&world,"limb-taken"),[(vec![FRIEND],stump.chronicle_value())]);
        // Septic in the torso, crude care: nothing ends it but better hands. The town's healer does, dearly.
        let body=sicken(&mut world,FRIEND,"torso",2);
        world.players[1].fighting.injuries[body].dressing=5;
        assert_eq!(treat(&mut world,FRIEND,FRIEND,Care::Own),Err(Failure::InvalidParams),"there is nothing their hands can do for it");
        assert_eq!(treat(&mut world,FRIEND,FRIEND,Care::Town),Err(Failure::NotAllowedHere),"no healer in a field");
        world.players[1].body.location=TOWN;world.players[1].wallet=500;
        assert_eq!(treat(&mut world,FRIEND,FRIEND,Care::Town),Err(Failure::InsufficientCol));
        world.players[1].wallet=560;
        let sunk=world.money_sinks;
        treat(&mut world,FRIEND,FRIEND,Care::Town).unwrap();
        assert_eq!((stage(&world,FRIEND),world.players[1].wallet,world.money_sinks-sunk,told(&world,"healer-visited")),(None,0,560,vec![(vec![FRIEND],560)]));
        world.validate_medicine().unwrap();
    }

    #[test]
    fn a_followers_medical_death_preserves_the_order_of_scheduled_arrivals() {
        let mut content=clinic_content(3);
        for name in ["travel","travel-arrived"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        let mut world=crate::combat::tests::world_of(&content);world.queue.clear();
        world.parties.push(crate::state::Party {id:PartyId(0),leader:ME,members:vec![ME,FRIEND],pending_members:Vec::new(),active:true,suspended:false,hunts:0,loot_cursor:0});
        for member in [ME,FRIEND] {world.players[member.index()].party=Some(PartyId(0));}
        for player in &mut world.players {player.body.location=TOWN;}
        for member in [ME,PlayerId(2)] {assert_eq!(world.apply(member,a2_protocol::Turn {acts:Vec::new(),action:Action::Travel {to:FIELD}}).action_failure,None);}
        world.time=SimTime(10);
        world.medical_death(FRIEND,ChronicleName::BledOut,DeathCause::Bleeding);
        let arrivals:Vec<PlayerId>=world.queue.values().filter_map(|event|match event {crate::EventKind::Wake {player,generation} if world.players[player.index()].wake_gen==*generation=>Some(*player),_=>None}).collect();
        world.time=SimTime(30);world.queue.clear();
        for arrival in arrivals {world.complete_episode(arrival);}
        assert_eq!(told(&world,"travel-arrived").into_iter().map(|(actors,_)|actors).collect::<Vec<_>>(),vec![vec![ME],vec![PlayerId(2)]],"a follower's death does not move the surviving leader behind a later departure");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_leader_who_bleeds_out_on_the_road_leaves_the_rest_to_finish_the_walk() {
        for size in [2u32,3] {
            let mut content=clinic_content(3);
            for name in ["travel","travel-arrived"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
            let mut world=crate::combat::tests::world_of(&content);world.queue.clear();
            let members:Vec<PlayerId>=(0..size).map(PlayerId).collect();
            world.parties.push(crate::state::Party {id:PartyId(0),leader:ME,members:members.clone(),pending_members:Vec::new(),active:true,suspended:false,hunts:0,loot_cursor:0});
            for member in &members {world.players[member.index()].party=Some(PartyId(0));world.players[member.index()].body.location=TOWN;}
            assert_eq!(world.apply(ME,a2_protocol::Turn {acts:Vec::new(),action:Action::Travel {to:FIELD}}).action_failure,None);
            // Ten minutes out, with twenty still to walk, the one leading them dies of a bleed.
            world.time=SimTime(10);world.players[0].body.hp=0;
            world.medical_death(ME,ChronicleName::BledOut,DeathCause::Bleeding);
            assert!(world.players[1].activity.is_some(),"the walk goes on without them");
            world.validate_invariants().unwrap();
            // The first of those left leads now, and is woken at the end of the walk for all of them.
            let next=members[1];let generation=world.players[next.index()].wake_gen;
            // The dead's own waking is still on the scheduler and is stale: only a waking of the generation its person is at does anything.
            let live:Vec<(SimTime,PlayerId)>=world.queue.iter().filter_map(|((time,_),event)|match event {crate::EventKind::Wake {player,generation} if world.players[player.index()].wake_gen==*generation=>Some((*time,*player)),_=>None}).collect();
            assert_eq!((live,generation>0),(vec![(SimTime(30),next)],true));
            world.time=SimTime(30);world.queue.clear();world.complete_episode(next);
            for follower in &members[1..] {let player=&world.players[follower.index()];assert_eq!((player.body.location,player.activity.is_none()),(FIELD,true));}
            world.validate_invariants().unwrap();
        }
    }

    /// The blow that opened the wound is what a bleeding that was stopped, and one that was not, both cite.
    #[test]
    fn a_stopped_or_fatal_bleeding_cites_the_fight_that_dealt_the_wound() {
        let whole=i32::from(battle_pack().gauges[battle_pack().core.blood.unwrap().index()].max_base);
        let carry=|blood:i32|Carryover {lost_equipment:Vec::new(),stabilized_ticks:0,next_injury:0,equipment:Vec::new(),nerve_armed:0,nerve_reprieve_ticks:0,actor:a2_battle::ActorId(0),vitality:10,vitality_max:100,vitality_start:100,blood,gauges:Vec::new(),injuries:Vec::new(),integrity:Vec::new(),dropped:Vec::new(),broken:Vec::new(),consumed:Vec::new(),proficiency:Vec::new(),alive:true,status:a2_battle::LifeState::Active,statuses:Vec::new(),kills:0};
        let causes=|world:&World,name:&str|{
            let event=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name==name).unwrap();
            event.reasons.iter().filter_map(|reason|match reason.reference {a2_protocol::ReasonRef::Event(cause)=>Some(cause),_=>None}).collect::<Vec<_>>()
        };
        for stopped in [true,false] {
            let mut world=clinic(2);
            let blow=world.record(Receipt::FightFought {members:std::iter::once(ME).collect()},world.players[0].body.location);
            let stump=hurt(&mut world,ME,"left-arm",None,0);
            world.players[0].fighting.injuries[stump].dealt_in=Some(blow);
            let fresh=[world.players[0].fighting.injuries[stump]];
            world.after_fight_bleeding(ME,&fresh,&carry(whole));
            if stopped {
                world.time=SimTime(100);
                treat(&mut world,FRIEND,ME,Care::Own).unwrap();
                assert_eq!(causes(&world,"bleeding-stopped-by"),vec![blow]);
            } else {
                world.run_until(SimTime(180));
                let bled_out=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="bled-out").unwrap().id;
                assert_eq!(causes(&world,"death"),vec![bled_out,blow],"the bleeding and the fight that opened it");
            }
        }
    }
    #[test]
    fn an_unbound_severed_part_kills_in_the_stated_time_and_a_bound_one_does_not() {
        let whole=i32::from(battle_pack().gauges[battle_pack().core.blood.unwrap().index()].max_base);
        let carry=|blood:i32|Carryover {lost_equipment:Vec::new(),stabilized_ticks:0,next_injury:0,equipment:Vec::new(),nerve_armed:0,nerve_reprieve_ticks:0,actor:a2_battle::ActorId(0),vitality:10,vitality_max:100,vitality_start:100,blood,gauges:Vec::new(),injuries:Vec::new(),integrity:Vec::new(),dropped:Vec::new(),broken:Vec::new(),consumed:Vec::new(),proficiency:Vec::new(),alive:true,status:a2_battle::LifeState::Active,statuses:Vec::new(),kills:0};
        let bleeding=|world:&World,id:PlayerId|world.bleeding_out(&world.players[id.index()]);
        // An arm cut off and nobody to bind it: three hours with all their blood, and dead at the end of them.
        let mut world=clinic(2);
        let stump=hurt(&mut world,ME,"left-arm",None,0);
        let fresh=[world.players[0].fighting.injuries[stump]];
        world.after_fight_bleeding(ME,&fresh,&carry(whole));
        assert!(bleeding(&world,ME));
        assert_eq!(world.observe(FRIEND).here.players[0].hurt.bleeding,true);
        world.run_until(SimTime(179));assert!(world.players[0].is_alive());
        world.run_until(SimTime(180));
        assert!(matches!(world.players[0].life,Life::Dead {at:SimTime(180),..}));
        assert_eq!((told(&world,"bled-out").len(),told(&world,"death")),(1,vec![(vec![ME],i32::try_from(world.content.monsters.len()+world.content.bosses.len()+1).unwrap())]));
        world.validate_invariants().unwrap();
        // With half their blood already gone, half the time; with almost none, the half hour everyone has.
        for (blood,minutes) in [(whole/2,90),(1,30),(0,30)] {
            let mut world=clinic(2);
            let stump=hurt(&mut world,ME,"left-arm",None,0);
            let fresh=[world.players[0].fighting.injuries[stump]];
            world.after_fight_bleeding(ME,&fresh,&carry(blood));
            world.run_until(SimTime(minutes-1));assert!(world.players[0].is_alive(),"{blood}");
            world.run_until(SimTime(minutes));assert!(!world.players[0].is_alive(),"{blood}");
        }
        // Bound in the fight: no bleed, and alive long after.
        let mut world=clinic(2);
        let stump=hurt(&mut world,ME,"left-arm",None,1);
        let fresh=[world.players[0].fighting.injuries[stump]];
        world.after_fight_bleeding(ME,&fresh,&carry(whole/4));
        assert!(!bleeding(&world,ME));
        world.run_until(SimTime(3*DAY));
        assert!(world.players[0].is_alive());
        assert_eq!((world.players[0].fighting.injuries[0].dressing,world.players[0].fighting.injuries[0].open(world.time)),(1,true),"crudely bound, and open for days yet");
        // A deep cut that runs and will not clot bleeds a person out as surely; a gash that clots does not.
        let mut world=clinic(2);
        let (deep,shallow)=(hurt(&mut world,ME,"torso",Some("deep-cut"),0),hurt(&mut world,FRIEND,"torso",Some("gash"),0));
        let (mine,theirs)=([world.players[0].fighting.injuries[deep]],[world.players[1].fighting.injuries[shallow]]);
        world.after_fight_bleeding(ME,&mine,&carry(whole));world.after_fight_bleeding(FRIEND,&theirs,&carry(whole));
        assert_eq!((bleeding(&world,ME),bleeding(&world,FRIEND)),(true,false));
        // Stopped by a companion with bare hands, on the spot: alive, and the stump crudely dressed.
        let mut world=clinic(2);
        let stump=hurt(&mut world,ME,"left-arm",None,0);
        let fresh=[world.players[0].fighting.injuries[stump]];
        world.after_fight_bleeding(ME,&fresh,&carry(whole));
        world.time=SimTime(100);
        treat(&mut world,FRIEND,ME,Care::Own).unwrap();
        assert!(!bleeding(&world,ME));
        assert_eq!((told(&world,"bleeding-stopped-by"),world.players[1].medicine.tally.staunched,world.players[0].fighting.injuries[0].dressing),(vec![(vec![FRIEND,ME],1)],1,1));
        world.run_until(SimTime(DAY));
        assert!(world.players[0].is_alive(),"the end scheduled for the bleed found nothing to end");
        // Stopping it crudely leaves a wound very likely to go bad: a grave wound, crudely dressed.
        let rules=&world.content.medicine;
        let clean=(0..10u32).fold(1000i64,|left,day|mul_div(left,i64::from(1000-rules.infection_chance(1,day,3,1000)),1000));
        assert!(clean<400,"over the ten days a stump takes to close, most go bad: {clean} in a thousand stay clean");
        // A treatment begun before the time ran out is waited for, and saves them; one begun after does not.
        let mut world=clinic(2);
        let stump=hurt(&mut world,ME,"left-arm",None,0);
        let fresh=[world.players[0].fighting.injuries[stump]];
        world.after_fight_bleeding(ME,&fresh,&carry(whole));
        let (condition,deadline)=(world.content.medicine.bleeding_out.unwrap(),SimTime(180));
        world.time=SimTime(170);
        begin(&mut world,ME,Action::Treat {patient:ME,care:Care::Own}).unwrap();
        world.time=deadline;world.end_condition(ME,condition,deadline);
        assert!(world.players[0].is_alive()&&bleeding(&world,ME),"the bleed waits on the hands already at work");
        world.time=SimTime(215);world.complete_episode(ME);world.decision_queue.clear();
        assert!(!bleeding(&world,ME));
        world.end_condition(ME,condition,SimTime(215));
        assert!(world.players[0].is_alive());
        // Begun at the minute it runs out, or keeping busy with something else: dead when that is done.
        let mut world=clinic(2);
        let stump=hurt(&mut world,ME,"left-arm",None,0);
        let fresh=[world.players[0].fighting.injuries[stump]];
        world.after_fight_bleeding(ME,&fresh,&carry(whole));
        world.time=SimTime(100);
        begin(&mut world,ME,Action::Wait {minutes:200}).unwrap();
        world.time=deadline;world.end_condition(ME,condition,deadline);
        assert!(world.players[0].is_alive());
        world.time=SimTime(300);world.complete_episode(ME);world.decision_queue.clear();
        begin(&mut world,ME,Action::Wait {minutes:200}).unwrap();
        world.end_condition(ME,condition,SimTime(300));
        assert!(!world.players[0].is_alive(),"nobody outlives a bleed by starting something else");
    }

    #[test]
    fn a_company_whose_leader_bleeds_out_as_they_set_off_still_arrives() {
        let whole=i32::from(battle_pack().gauges[battle_pack().core.blood.unwrap().index()].max_base);
        let carry=Carryover {lost_equipment:Vec::new(),stabilized_ticks:0,next_injury:0,equipment:Vec::new(),nerve_armed:0,nerve_reprieve_ticks:0,actor:a2_battle::ActorId(0),vitality:10,vitality_max:100,vitality_start:100,blood:whole,gauges:Vec::new(),injuries:Vec::new(),integrity:Vec::new(),dropped:Vec::new(),broken:Vec::new(),consumed:Vec::new(),proficiency:Vec::new(),alive:true,status:a2_battle::LifeState::Active,statuses:Vec::new(),kills:0};
        let mut world=clinic(2);
        {let content=std::sync::Arc::make_mut(&mut world.content);
            for name in ["party-formed","travel","travel-arrived"] {if !content.chronicle_kinds.iter().any(|kind|kind.name==name) {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}}
            content.resolve_runtime().unwrap();}
        // The friend answers for themself, so the test says when they are asked.
        world.setup_external(FRIEND,0).unwrap();world.queue.clear();world.decision_queue.clear();world.pending=None;
        world.join_party(ME,FRIEND).unwrap();world.queue.clear();world.decision_queue.clear();
        let stump=hurt(&mut world,ME,"left-arm",None,0);
        let fresh=[world.players[0].fighting.injuries[stump]];
        world.after_fight_bleeding(ME,&fresh,&carry);
        world.run_until(SimTime(179));
        // In the minute their blood runs out they lead the two of them onto the road.
        world.time=SimTime(180);
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:Action::Travel {to:TOWN}}).action_failure,None);
        assert!(world.players[FRIEND.index()].activity.as_ref().is_some_and(|activity|activity.action==Action::Travel {to:TOWN}),"the friend walks with them");
        world.run_until(SimTime(180));
        assert!(!world.players[ME.index()].is_alive()&&world.players[FRIEND.index()].party.is_none());
        world.run_until(SimTime(211));
        assert_eq!((world.players[FRIEND.index()].body.location,world.players[FRIEND.index()].activity.is_none()),(TOWN,true),"the road they were on is still walked to its end");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_stump_bleeds_a_fighter_dry_unless_it_is_bound() {
        use a2_battle::{ActorId, Battle, Injury, PartId, Recorder};
        let pack=battle_pack();
        let world=clinic(1);
        let arm=PartId(part(&world,"left-arm"));
        let blood=pack.core.blood.unwrap();
        // The same fight entered with the arm already gone: once with its stump bound, once not.
        let entered=|bound:bool|{
            let mut setup=world.encounter_setup(&[ME],MonsterId(0),1,EpisodeId(0),0);
            setup.combatants[0].injuries=vec![Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0,part:arm,wound:None,severity:3,permanent:true,treated:bound,prosthetic:None}];
            setup.combatants[0].consumables.clear();
            setup
        };
        let body=&pack.bodies[pack.species[pack.bridge.as_ref().unwrap().player_species.index()].body.index()];
        assert!(body.stump_bleed>0&&body.stump_treat.is_some(),"a person's stump bleeds, and something binds it");
        let after=|bound:bool|a2_battle::resolve(pack,&entered(bound),&mut a2_battle::Doctrine::new(pack),Recorder::Off).carryover.remove(0);
        let (open,bound)=(after(false),after(true));
        assert!(open.blood<bound.blood||!open.alive,"an open stump costs blood a bound one does not: {} against {}",open.blood,bound.blood);
        assert_eq!(bound.injuries.iter().find(|injury|injury.part==arm).map(|injury|injury.treated),Some(true),"a bound stump comes out bound");
        if open.alive {assert_eq!(open.injuries.iter().find(|injury|injury.part==arm).map(|injury|injury.treated),Some(false));}
        // Left to itself it empties a person in the time the rule says: all their blood at ten an upkeep.
        let battle=Battle::new(pack,&entered(false),Recorder::Off);
        let whole=battle.state().actors[0].gauges[blood.index()].max;
        let upkeeps=u32::try_from(whole/body.stump_bleed).unwrap();
        assert!(upkeeps*pack.rules.upkeep_ticks<=400,"a few hundred ticks: {}",upkeeps*pack.rules.upkeep_ticks);
        let _=ActorId(0);
    }

    #[test]
    fn a_hurt_hand_that_is_lost_in_a_later_fight_stays_lost_when_the_old_hurt_would_have_mended() {
        let pack=battle_pack();
        let mut world=clinic(1);
        let hand=part(&world,"left-hand");
        let mends=world.time.plus_minutes(2*MINUTES_PER_DAY);
        let mut hurt=crate::bridge::Wounding::fresh(hand,None,1,false,true,world.time,Some(mends));
        hurt.condition=a2_battle::record::Condition::Crippled;
        world.players[ME.index()].fighting.injuries=vec![hurt];
        let mut carry=a2_battle::resolve(pack,&world.encounter_setup(&[ME],MonsterId(0),1,EpisodeId(0),0),&mut a2_battle::Doctrine::new(pack),a2_battle::Recorder::Off).carryover.remove(0);
        carry.injuries=vec![a2_battle::Injury {id:hurt.id,origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Gone,damage:0,detached:true,care:0,part:a2_battle::PartId(hand),wound:None,severity:3,permanent:true,treated:true,prosthetic:None}];
        world.retain_carried_injuries(ME,&carry,&[]);
        world.time=mends.plus_minutes(MINUTES_PER_DAY);
        world.mend();
        assert_eq!(world.players[ME.index()].fighting.injuries.iter().filter(|injury|injury.bare_loss()&&injury.treated).count(),1,"the loss is on record, and its stump is bound");
    }

    #[test]
    fn a_practice_is_opened_by_someone_with_the_skill_and_its_patients_pay() {
        let mut world=clinic(3);let medic=PlayerId(2);
        for id in [ME,FRIEND,medic] {world.players[id.index()].body.location=TOWN;}
        assert_eq!(instant(&mut world,medic,Act::Practise {open:true}),Err(Failure::MissingSkill),"the skill is in no slot");
        train(&mut world,medic,250);
        world.players[medic.index()].body.location=FIELD;
        assert_eq!(instant(&mut world,medic,Act::Practise {open:true}),Err(Failure::NotAllowedHere),"a practice is kept in a town");
        world.players[medic.index()].body.location=TOWN;
        assert_eq!(instant(&mut world,medic,Act::Practise {open:false}),Err(Failure::InvalidParams),"there is none to close");
        instant(&mut world,medic,Act::Practise {open:true}).unwrap();
        assert_eq!(instant(&mut world,medic,Act::Practise {open:true}),Err(Failure::InvalidParams),"it is open already");
        assert_eq!((world.players[medic.index()].medicine.practice,told(&world,"practice-opened")),(Some(TOWN),vec![(vec![medic],2)]));
        // What the town offers someone standing in it: its healer, and the practice, at seven tenths.
        let care=world.observe(ME).here.life.care;
        assert_eq!(care.healer,Some(CareQuote {visit:60,staunch:40,cures:vec![60,200,500],quality:3}));
        assert_eq!(care.practices,[PracticeQuote {medic,supports_closed_wound:false,quote:CareQuote {visit:42,staunch:28,cures:vec![42,140,350],quality:0}}]);
        assert!(world.observe(medic).here.life.care.practices.is_empty(),"nobody is their own patient for pay");
        assert_eq!((world.observe(medic).me.medicine.practice,world.observe(medic).me.medicine.hand),(Some(TOWN),2));
        // A patient with an open wound: dressed at the practice by a hand of two levels with a kit.
        world.add_graded(medic,MEDKIT,2,1, Some(crate::ledger::Source::Birth)).unwrap();
        let at=hurt(&mut world,ME,"left-arm",Some("gash"),0);
        let (mine,theirs)=(world.players[0].wallet,world.players[medic.index()].wallet);
        treat(&mut world,ME,ME,Care::Medic {medic}).unwrap();
        assert_eq!((world.players[0].fighting.injuries[at].dressing,mine-world.players[0].wallet,world.players[medic.index()].wallet-theirs),(4,42,42),"two levels, a kit and a practice are nine points");
        let tally=world.players[medic.index()].medicine.tally;
        assert_eq!((tally.patients,tally.fees,tally.dressed_others,world.players[0].medicine.tally.paid),(1,42,[0,0,0,1,0],42));
        assert_eq!((told(&world,"patient-seen"),told(&world,"treated").last().cloned()),(vec![(vec![medic,ME],42)],Some((vec![medic,ME],1))));
        assert_eq!(world.uses_held(&world.players[medic.index()],MEDKIT,2),3,"out of the medic's own kit");
        assert_eq!(treat(&mut world,ME,ME,Care::Medic {medic}),Err(Failure::InvalidParams),"nothing is left for them to do, and nothing is paid for it");
        // A patient who cannot pay is not seen; the town's healer leaves a sound dressing for sixty.
        let other=hurt(&mut world,FRIEND,"left-arm",Some("gash"),0);
        world.players[1].wallet=41;
        assert_eq!(treat(&mut world,FRIEND,FRIEND,Care::Medic {medic}),Err(Failure::InsufficientCol));
        world.players[1].wallet=60;
        treat(&mut world,FRIEND,FRIEND,Care::Town).unwrap();
        assert_eq!((world.players[1].fighting.injuries[other].dressing,world.players[1].wallet,world.players[1].medicine.tally.town_dressed,world.players[1].medicine.tally.paid_town),(3,0,1,60));
        // A medic who has gone out is not in; and one who closes keeps none.
        hurt(&mut world,ME,"right-arm",Some("gash"),0);
        world.players[medic.index()].body.location=FIELD;
        assert!(world.observe(ME).here.life.care.practices.is_empty());
        assert_eq!(treat(&mut world,ME,ME,Care::Medic {medic}),Err(Failure::TargetUnavailable));
        world.players[medic.index()].body.location=TOWN;
        instant(&mut world,medic,Act::Practise {open:false}).unwrap();
        assert_eq!((world.players[medic.index()].medicine.practice,told(&world,"practice-closed").len()),(None,1));
        world.validate_medicine().unwrap();
    }

    #[test]
    fn foraging_finds_what_grows_and_teaches_whoever_has_given_it_a_slot() {
        let mut world=clinic(2);
        world.players[0].body.location=TOWN;
        assert_eq!(act(&mut world,ME,Action::Forage {hours:2}),Err(Failure::NotAllowedHere),"nothing grows in a town");
        world.players[0].body.location=FIELD;
        assert_eq!(act(&mut world,ME,Action::Forage {hours:0}),Err(Failure::InvalidParams));
        assert_eq!(World::forageable(&world.content,FIELD),[THYME]);
        // Six hours at one and a half an hour: nine things, plain or crude from an eye with no practice.
        act(&mut world,ME,Action::Forage {hours:6}).unwrap();
        let held=|world:&World,id:PlayerId|world.players[id.index()].larder.pantry.iter().filter(|held|held.kind==THYME).map(|held|u32::from(held.qty)).sum::<u32>();
        assert_eq!((held(&world,ME),world.players[0].medicine.tally.foraged,world.players[0].medicine.tally.forage_minutes),(9,9,360));
        assert!(world.players[0].larder.pantry.iter().all(|held|held.grade<=2));
        assert_eq!(told(&world,"forage"),[(vec![ME],9)]);
        // With the skill slotted and half learned it finds half as much again, better, and learns by it.
        world.players[1].slots[2]=Some(FORAGING);world.players[1].proficiency.insert(FORAGING,Permille::new(500));
        act(&mut world,FRIEND,Action::Forage {hours:6}).unwrap();
        assert!((13..=14).contains(&held(&world,FRIEND)),"{}",held(&world,FRIEND));
        assert!(world.players[1].larder.pantry.iter().any(|held|held.grade>=3));
        assert!(world.skill(FRIEND,SkillName::Foraging)>500);
        assert_eq!(world.skill(ME,SkillName::Foraging),0,"in no slot, it is not learned");
        // A hand with first aid knows what it is looking for: a tenth more a level.
        let mut world=clinic(1);train(&mut world,ME,500);
        act(&mut world,ME,Action::Forage {hours:6}).unwrap();
        assert!((11..=12).contains(&held(&world,ME)),"{}",held(&world,ME));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn packed_forage_grade_controls_change_quality_without_changing_the_gathering_work() {
        let mut base=clinic(1);
        base.players[ME.index()].slots[2]=Some(FORAGING);
        base.players[ME.index()].proficiency.insert(FORAGING,Permille::new(450));
        let mut ordinary=base.clone();
        act(&mut ordinary,ME,Action::Forage {hours:6}).unwrap();
        let quantity=|world:&World|world.players[ME.index()].larder.pantry.iter().filter(|held|held.kind==THYME).map(|held|u32::from(held.qty)).sum::<u32>();
        let expected=quantity(&ordinary);
        assert!(expected>0);
        assert!(ordinary.players[ME.index()].larder.pantry.iter().filter(|held|held.kind==THYME).all(|held|(2..=3).contains(&held.grade)));
        for (divisor,jitter,grade) in [(1,1,5),(2,1,3),(4,1,2)] {
            let mut world=base.clone();
            let physics=&mut std::sync::Arc::make_mut(&mut world.content).world_physics;
            physics.forage_grade_skill_divisor=divisor;physics.forage_grade_jitter_span=jitter;
            act(&mut world,ME,Action::Forage {hours:6}).unwrap();
            assert_eq!(quantity(&world),expected,"grading does not change gathered quantity");
            assert!(world.players[ME.index()].larder.pantry.iter().filter(|held|held.kind==THYME).all(|held|held.grade==grade),"divisor {divisor}, jitter {jitter}");
            assert_eq!((world.players[ME.index()].medicine.tally.forage_minutes,world.skill(ME,SkillName::Foraging)),(ordinary.players[ME.index()].medicine.tally.forage_minutes,ordinary.skill(ME,SkillName::Foraging)));
        }
        let mut varied=base;
        std::sync::Arc::make_mut(&mut varied.content).world_physics.forage_grade_jitter_span=4;
        act(&mut varied,ME,Action::Forage {hours:6}).unwrap();
        assert_eq!(quantity(&varied),expected);
        assert!(varied.players[ME.index()].larder.pantry.iter().any(|held|held.kind==THYME&&held.grade==1),"a wider grade draw can produce crude finds");
    }

    #[test]
    fn a_forager_finds_a_hidden_way_more_readily_than_an_explorer_in_the_same_hours() {
        // The hollow is hard to find: an explorer with no eye for it has no chance at all,
        // and one half trained has half a chance each time they search.
        let found=|forage:bool|{
            let mut found=0;
            for seed in 0..200u64 {
                let mut content=clinic_content(1);content.locations[HOLLOW.index()].difficulty=1500;
                let mut world=World::new(&content,battle_pack(),seed);world.queue.clear();
                world.players[0].slots[1]=Some(SkillId(1));world.players[0].proficiency.insert(SkillId(1),Permille::new(800));
                world.locations[FIELD.index()].pool=0;
                // Two hours of either: one exploring, or two hours off the path.
                if forage {act(&mut world,ME,Action::Forage {hours:2}).unwrap();} else {act(&mut world,ME,Action::Explore).unwrap();}
                if world.knows_route(ME,FIELD,HOLLOW) {
                    found+=1;
                    assert_eq!((told(&world,"forage-found").len(),world.players[0].medicine.tally.forage_finds),(usize::from(forage),u16::from(forage)));
                    assert_eq!(told(&world,"discovery").len(),1,"found through the same discovery as any hidden place");
                }
            }
            found
        };
        let (exploring,foraging)=(found(false),found(true));
        // Three chances in ten for the explorer and half again as many for the forager.
        assert!((40..=80).contains(&exploring)&&(70..=110).contains(&foraging)&&foraging>exploring,"{exploring} exploring, {foraging} foraging");
        // Where nothing grows, going off the path finds nothing of the kind.
        let mut content=clinic_content(1);content.ingredients.clear();content.locations[HOLLOW.index()].difficulty=0;
        let mut world=World::new(&content,battle_pack(),4);world.queue.clear();
        act(&mut world,ME,Action::Forage {hours:6}).unwrap();
        assert!(!world.knows_route(ME,FIELD,HOLLOW)&&!world.players[0].larder.pantry.iter().any(|held|held.kind==THYME));
    }

    #[test]
    fn whoever_sets_out_with_a_medkit_is_counted() {
        let mut world=clinic(2);
        for id in [ME,FRIEND] {world.players[id.index()].body.location=TOWN;}
        world.add_graded(ME,MEDKIT,2,1, Some(crate::ledger::Source::Birth)).unwrap();
        for id in [ME,FRIEND] {begin(&mut world,id,Action::Travel {to:FIELD}).unwrap();}
        assert_eq!((world.players[0].medicine.tally.kit_trips,world.players[1].medicine.tally.kit_trips),(1,0));
    }
}

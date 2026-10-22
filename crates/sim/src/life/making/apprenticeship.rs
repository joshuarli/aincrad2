//! Apprenticeship: a standing arrangement over lessons. A master takes an apprentice for
//! a term; the apprentice works beside the master, and whenever the master finishes a
//! piece of work in the term's skill with the apprentice at hand, the apprentice has a
//! lesson in it for less than a lesson on its own costs. The master's work goes faster for
//! the help. The skill is the term's, the station and the recipe the master's own work's:
//! nothing here knows one trade from another.

use a2_base::ids::*;
use a2_base::fixed::mul_div;
use a2_base::{Permille, SimTime};
use a2_content::runtime::RelRuleName;
use a2_content::RecipeDef;
use a2_protocol::{ApprenticeshipStatus, Failure, Proposal, Window};
use serde::{Deserialize, Serialize};
use crate::receipt::Receipt;
use crate::state::*;
use crate::tuning_trace::SkillLearningSource;
use crate::World;

/// An apprenticeship that is under way: the agreement that opened it, who is master and
/// who apprentice, in what skill, what a lesson costs, when it began and when its days are
/// out, the place it was agreed at, and how many lessons there have been and on what day
/// the last was. A person is master in at most one and apprentice in at most one.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Term { pub term:CommitmentId, pub master:PlayerId, pub apprentice:PlayerId, pub skill:SkillId, pub fee:u32, pub began:SimTime, pub ends:SimTime, pub at:LocationId, pub lessons:u16, pub last_lesson_day:Option<u32> }

/// How an apprenticeship ended. Whatever ended it, the apprentice keeps what they learned
/// and holds what they held: a term moves no goods, and each lesson was paid for when it
/// was given, so nothing is owed either way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// The term ran its days with the lessons it asks, or the apprentice came to know as
    /// much as the master.
    Graduated,
    /// The apprentice ended it, stopped practising the skill, or died.
    Left,
    /// The master ended it, stopped practising the skill, died, left the floor, ran out of
    /// col, or the term ran out short of lessons.
    Released,
}

pub(crate) fn terms_backing(terms:&Vec<Term>)->u64 {crate::memory::vec_backing(terms)}

impl World {
    /// The term `id` is master in, if any.
    pub fn term_as_master(&self,id:PlayerId)->Option<&Term> {self.apprenticeships.iter().find(|term|term.master==id)}
    /// The term `id` is apprentice in, if any.
    pub fn term_as_apprentice(&self,id:PlayerId)->Option<&Term> {self.apprenticeships.iter().find(|term|term.apprentice==id)}

    /// A master offers a term. What the one asked could follow and whether they are taken
    /// already is theirs to know: it is weighed when the two meet, not when they are asked.
    pub(crate) fn propose_apprenticeship(&mut self,master:PlayerId,apprentice:PlayerId,skill:SkillId,fee:u32,days:u16,at:LocationId,window:&Window)->Result<(),Failure> {
        let rules=&self.content.materials_rules.apprenticeship;
        if master==apprentice||skill.index()>=self.content.skills.len()||days==0||days>rules.max_days||fee>i32::MAX as u32 {return Err(Failure::InvalidParams);}
        if !self.players[master.index()].slots.contains(&Some(skill)) {return Err(Failure::MissingSkill);}
        if self.term_as_master(master).is_some() {return Err(Failure::InvalidParams);}
        let duty=|who,duty|Obligation {who,duty,status:OStatus::Pending};
        let obligations=vec![duty(master,Duty::BePresent),duty(apprentice,Duty::BePresent)];
        self.commit_proposal(master,apprentice,Proposal::Apprenticeship {skill,fee,days,at,window:window.clone()},(window.clone(),Some(at),obligations),None)
    }
    /// The two have met. The term opens if the master still practises the skill, the
    /// apprentice does, and neither is already taken: someone not yet practising it is
    /// waited for until the window closes. Otherwise nothing comes of it.
    pub(crate) fn settle_apprenticeship(&mut self,id:CommitmentId) {
        let commitment=self.standing.commitments.get(id.index()).expect("commitment ID is valid").clone();
        let Proposal::Apprenticeship {skill,fee,days,at,..}=commitment.proposal else {unreachable!("only an apprenticeship is settled as one");};
        let (master,apprentice)=(commitment.created_by,commitment.recipient);
        let taken=self.term_as_master(master).is_some()||self.term_as_apprentice(apprentice).is_some();
        if taken||!self.players[master.index()].slots.contains(&Some(skill)) {
            for index in 0..commitment.obligations.len() {self.terminal_obligation(id,index,OStatus::Void);}
            return;
        }
        if !self.players[apprentice.index()].slots.contains(&Some(skill)) {return;}
        let ends=SimTime(self.time.0.checked_add(u32::from(days)*a2_base::time::MINUTES_PER_DAY).expect("a term's end fits the clock"));
        // Terms are kept in the order they opened, which is the order of their agreements.
        let place=self.apprenticeships.partition_point(|term|term.term<id);
        self.apprenticeships.insert(place,Term {term:id,master,apprentice,skill,fee,began:self.time,ends,at,lessons:0,last_lesson_day:None});
        for index in 0..commitment.obligations.len() {self.terminal_obligation(id,index,OStatus::Met);}
        self.record(Receipt::Apprenticed {master,apprentice,term:id,skill},self.players[master.index()].body.location);
    }

    /// Whether the apprentice of a term is at the master's side: alive, at the same place,
    /// and not about something that takes them from it.
    fn at_hand(&self,term:&Term)->bool {
        let (master,apprentice)=(&self.players[term.master.index()],&self.players[term.apprentice.index()]);
        apprentice.is_alive()&&apprentice.body.location==master.body.location&&apprentice.activity.as_ref().is_none_or(|activity|!World::leaves_the_table(&activity.action))
    }
    /// How long a piece of work in `craft` takes `id` when it would take `minutes` alone:
    /// less with their apprentice at hand doing the plain work of it.
    pub(crate) fn with_apprentice_labour(&self,id:PlayerId,craft:SkillId,minutes:u32)->u32 {
        if self.term_as_master(id).is_none_or(|term|term.skill!=craft||!self.at_hand(term)) {return minutes;}
        let saved=mul_div(i64::from(minutes),i64::from(self.content.materials_rules.apprenticeship.labour),1000);
        u32::try_from((i64::from(minutes)-saved).max(1)).expect("a shortened duration fits")
    }
    /// The master has finished a piece of work in `craft` by `def`: an apprentice at hand
    /// who has had no lesson today and can pay for one has it. They learn the recipe if a
    /// book teaches it and they could follow it, and the lesson's worth of the skill, as far
    /// as work of that tier can take anyone and never past what the master knows. It is
    /// told as any lesson is.
    pub(crate) fn apprentice_lesson(&mut self,master:PlayerId,craft:SkillId,def:&RecipeDef,tier:a2_content::ItemRarity) {
        let today=self.time.day();
        let Some(at)=self.apprenticeships.iter().position(|term|term.master==master&&term.skill==craft) else {return;};
        let term=self.apprenticeships[at].clone();
        if term.last_lesson_day==Some(today)||!self.at_hand(&term)||!self.players[term.apprentice.index()].slots.contains(&Some(craft)) {return;}
        if self.players[term.apprentice.index()].wallet<term.fee {return;}
        let apprentice=term.apprentice;
        self.players[apprentice.index()].wallet-=term.fee;
        self.players[master.index()].wallet=self.players[master.index()].wallet.checked_add(term.fee).expect("wallet overflow");
        self.ledger.service(crate::ledger::Service::Teaching,u64::from(term.fee));self.note_group_earnings(master,term.fee);
        let known=|world:&World,who:PlayerId|world.players[who.index()].proficiency.get(&craft).map_or(0,|held|held.get());
        // What the work could teach anyone, and never past what the master knows.
        let ceiling=self.craft_ceiling(tier).min(known(self,master));
        if known(self,apprentice)<ceiling {self.grow_skill_capped(apprentice,craft,self.content.materials_rules.apprenticeship.lesson_gain,SkillLearningSource::Apprenticeship,None,ceiling);}
        if !self.content.trade_recipe(def)&&!self.knows_recipe(apprentice,def.id)&&self.can_learn(apprentice,def.id) {
            self.learn_recipe(apprentice,def.id);
            let confidence=Permille::new(i32::from(self.content.tuning.confidence_tell));
            let keys:Vec<ItemKindId>=def.keys.iter().map(|(key,_)|*key).collect();
            for key in keys {self.learn_key_source(apprentice,key,Source::Told(master),confidence);}
        }
        let held=&mut self.apprenticeships[at];held.lessons=held.lessons.saturating_add(1);held.last_lesson_day=Some(today);
        let event=self.record(Receipt::LessonGiven {teacher:master,pupil:apprentice,lesson:term.term,recipe:def.id},self.players[master.index()].body.location);
        self.relation_effect(apprentice,master,RelRuleName::TaughtMe,event,Some(term.term));
        // Someone who has come to know as much as their master has nothing left to learn of them.
        if known(self,apprentice)>=known(self,master) {self.end_term(at,Outcome::Graduated);}
    }

    /// Ends the term at `at` as it ended, and tells it. A graduate counts to the master's
    /// name, and the master whose graduates first reach the pack's number is told of.
    pub(crate) fn end_term(&mut self,at:usize,outcome:Outcome) {
        let term=self.apprenticeships.remove(at);
        let (master,apprentice,lessons)=(term.master,term.apprentice,i32::from(term.lessons));
        let location=self.players[master.index()].body.location;
        let (term_id,skill)=(term.term,term.skill);
        match outcome {
            Outcome::Graduated=>{
                self.record(Receipt::ApprenticeGraduated {master,apprentice,term:term_id,skill,lessons},location);
                let graduates=&mut self.players[master.index()].making.graduates;*graduates=graduates.saturating_add(1);let graduates=*graduates;
                if graduates==self.content.materials_rules.apprenticeship.pupils_for_name {self.record(Receipt::MasterOfPupils {master,skill,pupils:i32::from(graduates)},location);}
            }
            Outcome::Left=>{self.record(Receipt::ApprenticeLeft {master,apprentice,term:term_id,skill,lessons},location);}
            Outcome::Released=>{self.record(Receipt::ApprenticeReleased {master,apprentice,term:term_id,skill,lessons},location);}
        }
    }
    /// Either of the two ends their term: the apprentice leaves it, the master releases them.
    pub(crate) fn end_apprenticeship(&mut self,id:PlayerId,with:PlayerId)->Result<(),Failure> {
        let found=self.apprenticeships.iter().enumerate().find_map(|(at,term)|match (term.master==id&&term.apprentice==with,term.apprentice==id&&term.master==with) {(true,_)=>Some((at,Outcome::Released)),(_,true)=>Some((at,Outcome::Left)),_=>None});
        let (at,outcome)=found.ok_or(Failure::InvalidParams)?;
        self.end_term(at,outcome);
        Ok(())
    }
    /// A day begins: a term whose days are out ends graduated if it had its lessons and
    /// released if not; a term whose apprentice no longer practises its skill is left; and
    /// a master who no longer practises it, has left the floor the term was agreed on or
    /// has no col left releases their apprentice.
    pub(crate) fn day_apprenticeships(&mut self) {
        let mut at=0;
        while at<self.apprenticeships.len() {
            let term=&self.apprenticeships[at];
            let (master,apprentice)=(&self.players[term.master.index()],&self.players[term.apprentice.index()]);
            let floor=|location:LocationId|self.content.runtime.floor_of(location);
            let outcome=if self.time>=term.ends {Some(if term.lessons>=self.content.materials_rules.apprenticeship.graduation_lessons {Outcome::Graduated} else {Outcome::Released})}
                else if !apprentice.slots.contains(&Some(term.skill)) {Some(Outcome::Left)}
                else if !master.slots.contains(&Some(term.skill))||floor(master.body.location)!=floor(term.at)||master.wallet==0 {Some(Outcome::Released)}
                else {None};
            match outcome {Some(outcome)=>self.end_term(at,outcome),None=>at+=1}
        }
    }
    /// A death ends whatever term the dead were in, before anything of theirs is settled:
    /// a dead master's apprentice is released, a dead apprentice has left.
    pub(crate) fn apprenticeships_after_death(&mut self,dead:PlayerId) {
        while let Some(at)=self.apprenticeships.iter().position(|term|term.master==dead||term.apprentice==dead) {
            let outcome=if self.apprenticeships[at].master==dead {Outcome::Released} else {Outcome::Left};
            self.end_term(at,outcome);
        }
    }
    pub(crate) fn observe_apprenticeships(&self,id:PlayerId)->Vec<ApprenticeshipStatus> {
        self.apprenticeships.iter().filter(|term|term.master==id||term.apprentice==id)
            .map(|term|ApprenticeshipStatus {term:term.term,master:term.master,apprentice:term.apprentice,skill:term.skill,fee:term.fee,began:term.began,ends:term.ends,lessons:term.lessons,last_lesson_day:term.last_lesson_day}).collect()
    }
    pub(crate) fn validate_apprenticeships(&self)->Result<(),String> {
        let terms=&self.apprenticeships;
        if terms.windows(2).any(|pair|pair[0].term>=pair[1].term) {return Err("apprenticeships out of order".into());}
        for (at,term) in terms.iter().enumerate() {
            let alive=|who:PlayerId|self.players.get(who.index()).is_some_and(|player|player.is_alive());
            if term.master==term.apprentice||!alive(term.master)||!alive(term.apprentice)||term.skill.index()>=self.content.skills.len()||term.ends<=term.began||term.term.index()>=self.standing.commitments.len() {return Err(format!("apprenticeship {} violated",term.term.0));}
            if terms[at+1..].iter().any(|other|other.master==term.master||other.apprentice==term.apprentice) {return Err(format!("someone holds two apprenticeships in one role ({})",term.term.0));}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::Stock;
    use a2_content::{ApprenticeshipDef, ChronicleKindDef, FloorDef, RelRuleDef};
    use a2_protocol::{Act, Action, Turn};
    use crate::life::crafting::tests::{events, follow, make, recipe, FIELD, ME, OTHER, SMITHING, TOWN};

    const MASTER:PlayerId=ME;
    const APPRENTICE:PlayerId=OTHER;
    const FEE:u32=20;

    /// The crafting fixture with the rules an apprenticeship runs on, the kinds it is told
    /// by, and the field on a floor of its own, so that a master can be said to have left.
    fn pack()->a2_content::Content {
        let mut content=crate::life::crafting::tests::pack();
        content.materials_rules.lesson_minutes=60;
        content.materials_rules.apprenticeship=ApprenticeshipDef {fee:u16::try_from(FEE).unwrap(),days:14,max_days:60,labour:250,lesson_gain:40,graduation_lessons:2,pupils_for_name:1,crafts:vec![SMITHING]};
        for name in ["lesson-given","apprenticed","apprentice-graduated","apprentice-left","apprentice-released","master-of-pupils"] {
            let id=ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap());
            content.chronicle_kinds.push(ChronicleKindDef {id,name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:Vec::new()});
        }
        content.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:"taught-me".into(),trust:60,affinity:40,respect:120,familiarity:40,memory:false});
        let floor=|number,location|FloorDef {number,locations:vec![location],monsters:Vec::new(),boss:None,items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
        content.floors=vec![floor(1,TOWN),floor(2,FIELD)];
        content
    }
    /// The master practises smithing well and knows every recipe; the apprentice has a free slot.
    fn world()->World {
        let mut world=World::new(&pack(),&a2_battle::BattlePack::default(),7);
        world.queue.clear();
        follow(&mut world,MASTER,SMITHING,500);
        for recipe in 0..world.content.recipes.len() {world.learn_recipe(MASTER,RecipeId(u16::try_from(recipe).unwrap()));}
        world.add_stock(MASTER,Stock::Wood,40,Some(crate::ledger::Source::Birth)).unwrap();
        world
    }
    fn offer(world:&World,days:u16)->Proposal {Proposal::Apprenticeship {skill:SMITHING,fee:FEE,days,at:TOWN,window:Window {start:world.time,end:world.time.plus_minutes(60)}}}
    fn accept(world:&mut World,to:PlayerId) {let message=*world.players[to.index()].standing.inbox.last().unwrap();world.reply(to,message,true).unwrap();}
    /// Opens a term between the two, the apprentice taking up the skill to learn it.
    fn open(world:&mut World) {
        world.propose(MASTER,APPRENTICE,offer(world,14),None).unwrap();accept(world,APPRENTICE);
        follow(world,APPRENTICE,SMITHING,0);
        world.settle_commitments(MASTER);
        assert_eq!(world.apprenticeships.len(),1,"the term opened");
    }
    /// Leaves someone `keep` col, the rest spent where nobody has it, as money conservation asks.
    fn spend(world:&mut World,id:PlayerId,keep:u32) {
        let gone=world.players[id.index()].wallet-keep;
        world.pay_sink(id,gone,crate::ledger::MoneySink::Lost).unwrap();
    }
    fn skill(world:&World,id:PlayerId)->u16 {world.players[id.index()].proficiency.get(&SMITHING).map_or(0,|held|held.get())}
    /// Works the hafts through and says how long they took.
    fn hafts(world:&mut World)->u32 {
        let report=world.apply(MASTER,Turn {acts:Vec::new(),action:make(recipe(world,"hafts"))});
        assert_eq!(report.action_failure,None);
        let activity=world.players[MASTER.index()].activity.clone().unwrap();
        world.time=activity.ends;world.sync_fame_fixture();world.complete_episode(MASTER);world.queue.retain(|&(time,_),_|time>activity.ends);
        world.validate_invariants().unwrap();
        activity.ends.0-activity.started.0
    }

    #[test]
    fn a_term_opens_once_both_have_met_and_the_apprentice_practises_the_skill() {
        let mut world=world();
        assert_eq!(world.propose(APPRENTICE,MASTER,offer(&world,14),None),Err(Failure::MissingSkill),"only someone who practises it takes an apprentice in it");
        for days in [0,61] {assert_eq!(world.propose(MASTER,APPRENTICE,offer(&world,days),None),Err(Failure::InvalidParams),"a term of {days} days");}
        world.propose(MASTER,APPRENTICE,offer(&world,14),None).unwrap();accept(&mut world,APPRENTICE);
        world.settle_commitments(MASTER);
        assert!(world.apprenticeships.is_empty(),"someone who has not taken up the skill is waited for");
        follow(&mut world,APPRENTICE,SMITHING,0);
        world.settle_commitments(MASTER);
        let term=world.apprenticeships[0].clone();
        assert_eq!((term.master,term.apprentice,term.skill,term.fee,term.lessons,term.ends),(MASTER,APPRENTICE,SMITHING,FEE,0,world.time.plus_minutes(14*1440)));
        assert_eq!(events(&world,"apprenticed").iter().map(|event|(event.actors.clone(),event.value,event.commitment)).collect::<Vec<_>>(),[(vec![MASTER,APPRENTICE],i32::from(SMITHING.0),Some(term.term))]);
        // Both see it, as either of them.
        for id in [MASTER,APPRENTICE] {assert_eq!(world.observe(id).me.making.apprenticeships.iter().map(|seen|(seen.term,seen.master,seen.apprentice,seen.lessons)).collect::<Vec<_>>(),[(term.term,MASTER,APPRENTICE,0)]);}
        assert_eq!(world.propose(MASTER,APPRENTICE,offer(&world,14),None),Err(Failure::InvalidParams),"a master has one apprentice at a time");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn nothing_comes_of_an_offer_to_someone_already_apprenticed() {
        let mut world=world();
        world.propose(MASTER,APPRENTICE,offer(&world,14),None).unwrap();
        let offered=*world.players[MASTER.index()].standing.commitments.last().unwrap();
        accept(&mut world,APPRENTICE);follow(&mut world,APPRENTICE,SMITHING,0);
        // Before they meet, the apprentice has been taken by another master.
        world.apprenticeships.push(Term {term:CommitmentId(0),master:PlayerId(1),apprentice:APPRENTICE,skill:SMITHING,fee:0,began:world.time,ends:world.time.plus_minutes(60),at:TOWN,lessons:0,last_lesson_day:None});
        world.settle_commitments(MASTER);
        assert!(world.standing.commitments.get(offered.index()).expect("commitment ID is valid").obligations.iter().all(|duty|duty.status==OStatus::Void));
        assert_eq!(world.apprenticeships.len(),1);
    }

    #[test]
    fn a_lesson_is_given_when_the_master_works_with_the_apprentice_at_hand_and_their_hands_save_time() {
        let mut world=world();open(&mut world);
        let term=world.apprenticeships[0].term;
        let wallets=|world:&World|(world.players[MASTER.index()].wallet,world.players[APPRENTICE.index()].wallet);
        let (master_col,apprentice_col)=wallets(&world);
        // Thirty minutes of work, a quarter of it done by the apprentice.
        assert_eq!(hafts(&mut world),23);
        assert_eq!(wallets(&world),(master_col+FEE,apprentice_col-FEE),"a lesson is paid for when it is given");
        assert!(skill(&world,APPRENTICE)>0);
        assert_eq!((world.apprenticeships[0].lessons,world.apprenticeships[0].last_lesson_day),(1,Some(world.time.day())));
        assert_eq!(events(&world,"lesson-given").iter().map(|event|(event.actors.clone(),event.commitment)).collect::<Vec<_>>(),[(vec![MASTER,APPRENTICE],Some(term))]);
        // A second piece of work the same day is helped with and teaches nothing more.
        let learned=skill(&world,APPRENTICE);
        assert_eq!(hafts(&mut world),23);
        assert_eq!((world.apprenticeships[0].lessons,skill(&world,APPRENTICE),wallets(&world).1),(1,learned,apprentice_col-FEE));
        // The next day, with the apprentice out after game, the master works alone and nobody learns.
        world.time=SimTime((world.time.day()+1)*1440+600);
        world.players[APPRENTICE.index()].activity=Some(Activity {id:EpisodeId(99),action:Action::Hunt {hours:2},started:world.time,ends:world.time.plus_minutes(120),attribution:Default::default(),expedition:None});
        assert_eq!(hafts(&mut world),30);
        assert_eq!(world.apprenticeships[0].lessons,1);
        // Back at the forge but short of the fee, they are given no lesson.
        world.players[APPRENTICE.index()].activity=None;spend(&mut world,APPRENTICE,FEE-1);
        hafts(&mut world);
        assert_eq!((world.apprenticeships[0].lessons,skill(&world,APPRENTICE)),(1,learned));
    }

    /// The same arrangement serves a cook at a kitchen as it serves a smith at a bench: the
    /// skill is the term's, and the station and the recipe are the master's own work's.
    #[test]
    fn a_cook_takes_an_apprentice_as_a_smith_does() {
        use crate::life::crafting::tests::{COOKING, GREENS, TROUT};
        let mut world=world();
        follow(&mut world,MASTER,COOKING,600);
        let proposal=Proposal::Apprenticeship {skill:COOKING,fee:FEE,days:14,at:TOWN,window:Window {start:world.time,end:world.time.plus_minutes(60)}};
        world.propose(MASTER,APPRENTICE,proposal,None).unwrap();accept(&mut world,APPRENTICE);
        follow(&mut world,APPRENTICE,COOKING,0);
        world.settle_commitments(MASTER);
        assert_eq!(world.apprenticeships.iter().map(|term|term.skill).collect::<Vec<_>>(),[COOKING]);
        world.add_graded(MASTER,TROUT,2,2,Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(MASTER,GREENS,2,1,Some(crate::ledger::Source::Birth)).unwrap();
        let stew=recipe(&world,"stew");
        let report=world.apply(MASTER,Turn {acts:Vec::new(),action:make(stew)});
        assert_eq!(report.action_failure,None);
        let activity=world.players[MASTER.index()].activity.clone().unwrap();
        assert_eq!(activity.ends.0-activity.started.0,45,"an hour at the pot, a quarter of it the apprentice's");
        world.time=activity.ends;world.sync_fame_fixture();world.complete_episode(MASTER);world.queue.retain(|&(time,_),_|time>activity.ends);
        let cooking=world.players[APPRENTICE.index()].proficiency.get(&COOKING).map_or(0,|held|held.get());
        assert!(cooking>0,"a lesson in cooking");
        assert!(world.knows_recipe(APPRENTICE,stew),"a book teaches the stew and the apprentice could follow it: the lesson teaches it");
        assert_eq!(events(&world,"lesson-given").iter().map(|event|(event.actors.clone(),event.value)).collect::<Vec<_>>(),[(vec![MASTER,APPRENTICE],i32::from(stew.0))]);
        world.validate_invariants().unwrap();
    }

    /// A smith's apprentice learns at the forge as at the bench: tempering is a smith's work too.
    #[test]
    fn a_smiths_apprentice_has_a_lesson_at_a_tempering() {
        let mut world=world();open(&mut world);
        // A tempering can fail, less often the better the smith: a full master's always takes.
        follow(&mut world,MASTER,SMITHING,1000);
        let weapon=world.players[MASTER.index()].weapon.unwrap();
        world.add_stock(MASTER,Stock::Metal,4,Some(crate::ledger::Source::Birth)).unwrap();
        let temper=recipe(&world,"temper-1");
        let report=world.apply(MASTER,Turn {acts:Vec::new(),action:Action::Make {recipe:temper,item:Some(weapon),patient:None,commission:None}});
        assert_eq!(report.action_failure,None);
        let activity=world.players[MASTER.index()].activity.clone().unwrap();
        world.time=activity.ends;world.sync_fame_fixture();world.complete_episode(MASTER);world.queue.retain(|&(time,_),_|time>activity.ends);
        assert_eq!(world.items[weapon.index()].plus,1);
        assert_eq!(events(&world,"lesson-given").iter().map(|event|(event.actors.clone(),event.value)).collect::<Vec<_>>(),[(vec![MASTER,APPRENTICE],i32::from(temper.0))]);
        assert_eq!(world.apprenticeships[0].lessons,1);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_lesson_teaches_no_further_than_the_master_knows_and_whoever_catches_up_graduates() {
        let mut world=world();open(&mut world);
        follow(&mut world,MASTER,SMITHING,30);follow(&mut world,APPRENTICE,SMITHING,20);
        hafts(&mut world);
        assert!(skill(&world,APPRENTICE)>30,"the master learned from the work too");
        assert_eq!(skill(&world,APPRENTICE),skill(&world,MASTER),"no further than the master");
        assert!(world.apprenticeships.is_empty());
        assert_eq!(events(&world,"apprentice-graduated").iter().map(|event|(event.actors.clone(),event.second)).collect::<Vec<_>>(),[(vec![MASTER,APPRENTICE],Some(1))]);
        assert_eq!(world.players[MASTER.index()].making.graduates,1);
        assert_eq!(events(&world,"master-of-pupils").iter().map(|event|(event.actors.clone(),event.second)).collect::<Vec<_>>(),[(vec![MASTER],Some(1))],"one graduate makes a name in this pack");
    }

    #[test]
    fn a_term_ends_graduated_left_or_released_and_says_which() {
        let told=|world:&World|["apprentice-graduated","apprentice-left","apprentice-released"].map(|name|events(world,name).len());
        // Its days out with the lessons it asks: graduated.
        let mut world=world();open(&mut world);
        world.apprenticeships[0].lessons=2;world.time=world.apprenticeships[0].ends;world.day_apprenticeships();
        assert_eq!((told(&world),world.apprenticeships.len()),([1,0,0],0));
        // Its days out short of them: released.
        let mut world=self::world();open(&mut world);
        world.apprenticeships[0].lessons=1;world.time=world.apprenticeships[0].ends;world.day_apprenticeships();
        assert_eq!(told(&world),[0,0,1]);
        // Ended by the apprentice: left. By the master: released. By anyone else: refused.
        let ended=|world:&mut World,id:PlayerId,with:PlayerId|crate::life::making::materials::tests::act(world,id,Act::EndApprenticeship {with});
        let mut world=self::world();open(&mut world);
        assert_eq!(ended(&mut world,APPRENTICE,APPRENTICE),Err(Failure::InvalidParams));
        ended(&mut world,APPRENTICE,MASTER).unwrap();
        assert_eq!(told(&world),[0,1,0]);
        let mut world=self::world();open(&mut world);
        ended(&mut world,MASTER,APPRENTICE).unwrap();
        assert_eq!(told(&world),[0,0,1]);
        // An apprentice who gives up the skill has left it.
        let mut world=self::world();open(&mut world);
        world.players[APPRENTICE.index()].slots[1]=None;world.day_apprenticeships();
        assert_eq!(told(&world),[0,1,0]);
        world.validate_invariants().unwrap();
    }

    /// The master is lost to the apprentice by death, by leaving the floor or by going broke.
    /// Each time the term ends released, and the apprentice keeps their skill, their recipes
    /// and their goods, and owes and is owed nothing.
    #[test]
    fn an_apprentice_who_loses_their_master_is_released_and_keeps_what_they_have() {
        for loss in ["death","departure","insolvency"] {
            let mut world=world();open(&mut world);
            hafts(&mut world);
            let held=|world:&World|{let player=&world.players[APPRENTICE.index()];(player.proficiency.clone(),player.slots,player.making.clone(),player.inventory.clone(),player.unique_items.clone(),player.wallet)};
            let before=held(&world);
            match loss {
                "death"=>{world.players[MASTER.index()].body.hp=0;world.die(MASTER,TOWN,&[],&[],&[],crate::state::DeathCause::Unknown);}
                "departure"=>{world.players[MASTER.index()].body.location=FIELD;world.day_apprenticeships();}
                _=>{spend(&mut world,MASTER,0);world.day_apprenticeships();}
            }
            assert!(world.apprenticeships.is_empty(),"{loss} ends the term");
            assert_eq!(events(&world,"apprentice-released").iter().map(|event|(event.actors.clone(),event.second)).collect::<Vec<_>>(),[(vec![MASTER,APPRENTICE],Some(1))],"{loss} releases the apprentice");
            assert_eq!(held(&world),before,"after {loss} the apprentice keeps what they learned and held");
            assert!(world.observe(APPRENTICE).me.making.apprenticeships.is_empty());
            let owed=world.players[APPRENTICE.index()].standing.commitments.iter().any(|id|world.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations.iter().any(|duty|duty.status==OStatus::Pending));
            assert!(!owed,"nothing is owed either way after {loss}");
            world.validate_invariants().unwrap();
        }
        // An apprentice who dies has left.
        let mut world=world();open(&mut world);
        world.players[APPRENTICE.index()].body.hp=0;world.die(APPRENTICE,TOWN,&[],&[],&[],crate::state::DeathCause::Unknown);
        assert_eq!(events(&world,"apprentice-left").len(),1);
        world.validate_invariants().unwrap();
    }
}

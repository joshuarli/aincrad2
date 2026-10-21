//! The retained work contest is replayed from the same engine inputs, under the same pack.
use serde::{Deserialize,Serialize};
use a2_base::{SimTime,ids::*};
use a2_battle::{Setup,Recorder};
use a2_battle::work::Kind;
use crate::World;

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub enum Subject {Recipe(RecipeId),Fish(ItemKindId),Game(GameId)}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct Record {
    pub id:WorkBoutId,pub time:SimTime,pub player:PlayerId,pub location:LocationId,
    pub subject:Subject,pub profile:a2_battle::WorkProfileId,pub skill:u16,pub stress:u16,pub setup:Setup,pub product:Option<a2_protocol::Graded>,pub grade:u8,pub digest:[u8;32],
}
impl Record {pub fn replay(&self,pack:&a2_battle::BattlePack,recorder:Recorder)->a2_battle::Outcome {a2_battle::work::resolve(pack,&pack.work[self.profile.index()],&self.setup,self.skill,recorder)}}
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct Work {
    pub records:Vec<Record>,pub count:u32,pub cooking:u32,pub fishing:u32,pub stalking:u32,
    /// Each cook's first attempt is kept once even if its detailed record later makes room.
    pub attempted:Vec<(PlayerId,RecipeId)>,
}
impl World {
    pub(crate) fn prepare_cooking_bout(&self,id:PlayerId,recipe:RecipeId,commission:bool)->Option<Record> {
        let profile=self.links.cooking_bouts.get(recipe.index()).copied().flatten()?;
        if !commission&&self.work.attempted.binary_search(&(id,recipe)).is_ok() {return None;}
        Some(self.work_record(id,Subject::Recipe(recipe),profile))
    }
    pub(crate) fn named_fish_bout(&mut self,id:PlayerId,fish:ItemKindId)->Option<bool> {
        let profile=self.links.fishing_bouts.get(fish.index()).copied().flatten()?;
        Some(self.work_bout(id,Subject::Fish(fish),profile)>=self.content.world_physics.rare_fish_success_grade)
    }
    /// The taking of one head of game, as a bout: its grade is the kill's.
    pub(crate) fn stalking_bout(&mut self,id:PlayerId,game:GameId)->u8 {
        let profile=self.links.game_bouts.get(game.index()).copied().flatten().expect("every game has its stalking bout");
        self.work_bout(id,Subject::Game(game),profile)
    }
    fn work_bout(&mut self,id:PlayerId,subject:Subject,profile:a2_battle::WorkProfileId)->u8 {
        let record=self.work_record(id,subject,profile);let grade=record.grade;self.keep_work_record(record);grade
    }
    pub(crate) fn work_record(&self,id:PlayerId,subject:Subject,profile:a2_battle::WorkProfileId)->Record {
        let def=&self.battle.work[profile.index()];
        let skill=match subject {Subject::Recipe(recipe)=>self.players[id.index()].proficiency.get(&self.content.recipes[recipe.index()].craft).map_or(0,|value|u16::try_from(a2_base::fixed::mul_div(i64::from(value.get()),self.rate(id,a2_content::stats::Stat::Reach(self.content.recipes[recipe.index()].craft)),1000).clamp(0,1000)).expect("proficiency fits")),Subject::Fish(fish)=>{
            let strength=self.content.fish.iter().find(|def|def.item==fish).and_then(|def|def.strength).expect("a named fish has authored strength");
            let pull=i64::from(self.reach(id,a2_content::runtime::SkillName::Fishing))+i64::from(self.rod_shift(&self.players[id.index()]))*i64::from(self.content.angling.rod_pull);
            u16::try_from((pull+i64::from(self.content.angling.contest_even)-i64::from(strength)).clamp(0,1000)).expect("contest reach fits")
        },Subject::Game(game)=>{
            let player=&self.players[id.index()];
            a2_model::reckon::stalk_contest(&self.content,self.reach(id,a2_content::runtime::SkillName::Stalking),self.game_tool_shift(player),self.stat(id,a2_content::stats::Stat::Notice,0),self.content.game[game.index()].wariness)
        }};
        let seed=a2_base::rng::stream_key(self.seed,crate::rng::RngTag::BattleSeed as u64,(2u64<<32)|u64::from(self.work.count),u64::from(id.0));
        let setup=a2_battle::work::setup(&self.battle,def,seed,skill,self.players[id.index()].nerve.stress);
        let outcome=a2_battle::work::resolve(&self.battle,def,&setup,skill,Recorder::Off);
        let grade=a2_battle::work::grade(def,&outcome);
        Record {id:WorkBoutId(self.work.count),time:self.time,player:id,location:self.players[id.index()].body.location,subject,profile,skill,stress:self.players[id.index()].nerve.stress,setup,product:None,grade,digest:outcome.state_digest}
    }
    pub(crate) fn keep_work_record(&mut self,record:Record) {
        match record.subject {
            Subject::Recipe(recipe)=>{self.work.cooking=self.work.cooking.checked_add(1).expect("work count fits");if let Err(at)=self.work.attempted.binary_search(&(record.player,recipe)) {self.work.attempted.insert(at,(record.player,recipe));}},
            Subject::Fish(_)=>self.work.fishing=self.work.fishing.checked_add(1).expect("work count fits"),
            Subject::Game(_)=>self.work.stalking=self.work.stalking.checked_add(1).expect("work count fits"),
        }
        self.work.count=self.work.count.checked_add(1).expect("work count fits");
        self.work.records.push(record);
        let bound=usize::from(self.bridge().retained_fights);
        if self.work.records.len()>bound {
            let kind=|subject:Subject|match subject {Subject::Recipe(_)=>Kind::Cooking,Subject::Fish(_)=>Kind::Line,Subject::Game(_)=>Kind::Stalk};
            let remove=self.work.records.iter().enumerate().find(|(_,record)|self.work.records.iter().filter(|other|kind(other.subject)==kind(record.subject)).count()>1).map_or(0,|(at,_)|at);
            self.work.records.remove(remove);
        }
    }
    pub(crate) fn validate_work(&self)->Result<(),String> {self.validate_work_with(&mut crate::bridge::ReplayKeys::new(&self.battle))}
    pub(crate) fn validate_work_with(&self,replays:&mut crate::bridge::ReplayKeys)->Result<(),String> {
        if self.work.cooking.checked_add(self.work.fishing).and_then(|sum|sum.checked_add(self.work.stalking))!=Some(self.work.count)||self.work.records.len()>usize::from(self.battle.bridge.as_ref().map_or(0,|bridge|bridge.retained_fights))||self.work.attempted.windows(2).any(|p|p[0]>=p[1])||self.work.attempted.iter().any(|(player,recipe)|player.index()>=self.players.len()||recipe.index()>=self.content.recipes.len()) {return Err("work bout accounting violated".into());}
        if self.work.records.windows(2).any(|p|p[0].id>=p[1].id) {return Err("work bout order violated".into());}
        let mut checked=self.replay_checks.lock();
        let mut passed=Vec::with_capacity(self.work.records.len());
        for record in &self.work.records {
            let valid_subject=match record.subject {Subject::Recipe(id)=>id.index()<self.content.recipes.len(),Subject::Fish(id)=>id.index()<self.content.items.len(),Subject::Game(id)=>id.index()<self.content.game.len()};
            if record.id.0>=self.work.count||record.time>self.time||record.player.index()>=self.players.len()||record.location.index()>=self.locations.len()||record.profile.index()>=self.battle.work.len()||record.skill>1000||!valid_subject||record.product.as_ref().is_some_and(|product|product.kind.index()>=self.content.items.len()||product.qty==0||!(1..=5).contains(&product.grade))||!(1..=5).contains(&record.grade) {return Err("work bout identity violated".into());}
            // The setup and the replay read only the record and the pack.
            let key=replays.work_key(record);
            passed.push(key);
            if checked.work.binary_search(&key).is_ok() {continue;}
            let profile=&self.battle.work[record.profile.index()];
            if record.setup!=a2_battle::work::setup(&self.battle,profile,record.setup.seed,record.skill,record.stress)||!matches!((record.subject,profile.kind),(Subject::Recipe(_),Kind::Cooking)|(Subject::Fish(_),Kind::Line)|(Subject::Game(_),Kind::Stalk)) {return Err("work bout setup violated".into());}
            let outcome=record.replay(&self.battle,Recorder::Off);
            if outcome.state_digest!=record.digest||a2_battle::work::grade(&self.battle.work[record.profile.index()],&outcome)!=record.grade {return Err("work bout replay differs".into());}
        }
        passed.sort_unstable();
        checked.work=passed;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::Path,sync::OnceLock};
    fn packs()->&'static (a2_content::Content,a2_battle::BattlePack) {
        static PACKS:OnceLock<(a2_content::Content,a2_battle::BattlePack)>=OnceLock::new();
        PACKS.get_or_init(|| {let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");(a2_cardinal::compile(&path).unwrap(),a2_cardinal::battle::compile_battle(&path).unwrap())})
    }
    #[test]
    fn work_bouts_use_the_engine_and_a_timely_reading_preserves_quality() {
        let (_,pack)=packs();
        assert_eq!(pack.work.iter().filter(|p|p.kind==Kind::Cooking).count(),6);
        assert_eq!(pack.work.iter().filter(|p|p.kind==Kind::Line).count(),32);
        for profile in &pack.work {
            let solve=|skill| {let setup=a2_battle::work::setup(pack,profile,42,skill,0);a2_battle::work::resolve(pack,profile,&setup,skill,Recorder::Full)};
            let novice=solve(0);let master=solve(1000);
            assert_eq!(master.state_digest,solve(1000).state_digest);
            assert!(a2_battle::work::grade(profile,&master)>a2_battle::work::grade(profile,&novice),"{}: master {}, novice {}",profile.name,a2_battle::work::grade(profile,&master),a2_battle::work::grade(profile,&novice));
            assert!(novice.carryover[0].statuses.iter().any(|status|profile.phases.iter().any(|phase|phase.mishap==*status)),"a missed reading leaves a permanent mishap");
            assert_eq!(master.log.events.iter().filter(|event|matches!(event.kind,a2_battle::record::EventKind::ActionResolved {actor,ability,..} if actor==a2_battle::ActorId(1)&&profile.phases.iter().any(|phase|phase.ability==ability))).count(),3);
        }
    }
    #[test]
    fn retained_work_replays_and_round_trips_without_harming_the_body() {
        let (content,battle)=packs();let mut world=World::new(content,battle,16);let player=PlayerId(0);
        let recipe=content.recipes.iter().find(|recipe|recipe.name=="plain-stew").unwrap();
        world.players[0].proficiency.insert(recipe.craft,a2_base::Permille::ONE);
        let before=world.players[0].body.clone();
        let bout=world.prepare_cooking_bout(player,recipe.id,false).unwrap();let grade=bout.grade;world.keep_work_record(bout);
        assert!(grade>=3);assert_eq!(world.players[0].body,before);assert_eq!(world.work.cooking,1);
        assert!(world.prepare_cooking_bout(player,recipe.id,false).is_none());assert_eq!(world.work.count,1);
        let bout=world.prepare_cooking_bout(player,recipe.id,true).unwrap();world.keep_work_record(bout);assert_eq!(world.work.count,2);
        let fish=content.fish.iter().find(|fish|fish.named).unwrap().item;
        assert!(world.named_fish_bout(player,fish).is_some());assert_eq!(world.work.fishing,1);
        world.validate_work().unwrap();
        let restored=World::restore(content,battle,&world.snapshot()).unwrap();assert_eq!(world.hash(),restored.hash());
        let mut corrupt=world.clone();corrupt.work.records[0].digest[0]^=1;assert!(World::restore(content,battle,&corrupt.snapshot()).unwrap_err().contains("work bout replay differs"));
        // A bout that passed once and then changed is replayed again, not taken as passed.
        assert!(corrupt.validate_work().unwrap_err().contains("work bout replay differs"));
        let mut retimed=world.clone();retimed.work.records[0].skill+=1;assert!(retimed.validate_work().is_err());
        world.validate_work().unwrap();
    }

    #[test]
    fn packed_rare_fish_success_grade_changes_the_catch_boundary_without_changing_the_contest() {
        let (content,battle)=packs();let player=PlayerId(0);
        let fish=content.fish.iter().filter(|fish|fish.named).max_by_key(|fish|fish.strength).unwrap().item;
        let base=World::new(content,battle,16);
        let profile=base.links.fishing_bouts[fish.index()].unwrap();
        let grade=base.work_record(player,Subject::Fish(fish),profile).grade;
        assert!(grade<5,"the novice fixture needs a grade below the ceiling");
        let mut ordinary=base.clone();
        assert_eq!(ordinary.named_fish_bout(player,fish),Some(grade>=3));
        let mut accepted=base.clone();
        std::sync::Arc::make_mut(&mut accepted.content).world_physics.rare_fish_success_grade=grade;
        assert_eq!(accepted.named_fish_bout(player,fish),Some(true));
        let mut rejected=base;
        std::sync::Arc::make_mut(&mut rejected.content).world_physics.rare_fish_success_grade=grade+1;
        assert_eq!(rejected.named_fish_bout(player,fish),Some(false));
        assert_eq!(accepted.work.records,ordinary.work.records);
        assert_eq!(rejected.work.records,ordinary.work.records);
        assert_eq!((accepted.work.fishing,rejected.work.fishing),(1,1));
    }
    #[test]
    fn ordinary_make_runs_a_kept_first_cooking_contest_from_real_ingredients() {
        let (content,battle)=packs();let mut world=World::new(content,battle,17);let player=PlayerId(0);
        let recipe=content.recipes.iter().find(|recipe|recipe.name=="boiled-eggs").unwrap();
        let cooking=content.runtime.skill(a2_content::runtime::SkillName::Cooking).unwrap();
        world.players[0].slots[1]=Some(cooking);world.players[0].proficiency.insert(cooking,a2_base::Permille::ONE);
        for &(need,qty) in &recipe.ingredients {let a2_content::IngredientNeed::Item(kind)=need else {panic!("named ingredient")};world.add_graded(player,kind,4,qty,Some(crate::ledger::Source::Birth)).unwrap();}
        world.finish_make(player,recipe.id,None,None,None).unwrap();
        let a2_content::Made::Item(dish)=recipe.makes else {panic!("dish")};
        assert!(world.players[0].larder.pantry.iter().any(|held|held.kind==dish));
        assert_eq!(world.work.records.len(),1);assert_eq!(world.work.records[0].subject,Subject::Recipe(recipe.id));
        assert!(recipe.ingredients.iter().all(|(need,_)|matches!(need,a2_content::IngredientNeed::Item(kind) if !world.players[0].larder.pantry.iter().any(|held|held.kind==*kind))));
    }
    #[test]
    fn a_changed_contest_grade_is_checked_before_ingredients_or_payment() {
        let (content,pack)=packs();let mut battle=pack.clone();
        for profile in &mut battle.work {profile.read_base=0;profile.read_skill=0;}
        let mut world=World::new(content,&battle,18);let player=PlayerId(0);
        let recipe=content.recipes.iter().find(|recipe|recipe.name=="boiled-eggs").unwrap();
        let cooking=content.runtime.skill(a2_content::runtime::SkillName::Cooking).unwrap();
        world.players[0].slots[1]=Some(cooking);world.players[0].proficiency.insert(cooking,a2_base::Permille::ONE);
        for &(need,qty) in &recipe.ingredients {let a2_content::IngredientNeed::Item(kind)=need else {panic!("named ingredient")};world.add_graded(player,kind,4,qty,Some(crate::ledger::Source::Birth)).unwrap();}
        let a2_content::Made::Item(dish)=recipe.makes else {panic!("dish")};
        world.add_graded(player,dish,1,u16::MAX,Some(crate::ledger::Source::Birth)).unwrap();
        let before=world.snapshot();
        assert_eq!(world.finish_make(player,recipe.id,None,None,None),Err(a2_protocol::Failure::InvalidParams));
        assert_eq!(world.snapshot(),before);
    }

    #[test]
    fn appetite_and_craft_raise_subjective_work_reach_and_the_taste_of_a_meal() {
        let (content,battle)=packs();let mut world=World::new(content,battle,19);let me=PlayerId(0);
        let cooking=content.runtime.skill(a2_content::runtime::SkillName::Cooking).unwrap();
        let smithing=content.runtime.skill(a2_content::runtime::SkillName::Smithing).unwrap();
        let condition=|name:&str|content.conditions.iter().find(|def|def.name==name).unwrap().id;
        let recipe=content.recipes.iter().find(|recipe|recipe.name=="boiled-eggs").unwrap();
        world.players[0].proficiency.insert(cooking,a2_base::Permille::new(480));
        let ordinary=world.prepare_cooking_bout(me,recipe.id,false).unwrap();
        world.apply_condition(me,condition("inspired-appetite"),4);
        let inspired=world.prepare_cooking_bout(me,recipe.id,false).unwrap();
        assert!(inspired.skill>ordinary.skill);assert!(inspired.grade>ordinary.grade);
        let a2_content::Made::Item(dish)=recipe.makes else {panic!("dish")};
        world.add_graded(me,dish,3,1,Some(crate::ledger::Source::Birth)).unwrap();world.eat_or_drink(me,dish,3).unwrap();
        let group=content.dishes.iter().find(|def|def.item==dish).unwrap().savour;
        let savour=content.fare.as_ref().unwrap().savour(group).unwrap();
        assert!(world.players[0].conditions.iter().any(|held|held.kind==savour&&held.grade>=4));
        let reach=world.rate(me,a2_content::stats::Stat::Reach(smithing));
        world.apply_condition(me,condition("inspired-craft"),4);
        assert!(world.rate(me,a2_content::stats::Stat::Reach(smithing))>reach);
        assert!(!world.players[0].conditions.iter().any(|held|held.kind==condition("inspired-appetite")));
        assert_eq!(world.observe_view_minding(me,world.players[0].mind.status()).stat(content,a2_content::stats::Stat::Reach(smithing),1000),a2_model::view::AgentView::from_observation(&world.observe(me)).stat(content,a2_content::stats::Stat::Reach(smithing),1000));
    }

}

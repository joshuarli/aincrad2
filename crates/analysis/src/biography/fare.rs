//! What the table and the cup add to a life story: the firsts and the thresholds as they
//! were chronicled, a promise made drunk with what became of it, and two lines read from
//! what the person's eating and drinking came to.
use a2_base::{SimTime,ids::{CommitmentId,EventId,ItemKindId,PlayerId}};
use hashbrown::{HashMap,HashSet};
use a2_content::runtime::ScaleName;
use a2_sim::state::{ChronicleEvent,Life};
use crate::told::{Entity,Told};
use super::{Candidate,Context,Role,Telling,Theme};

#[derive(Clone,Copy)]
struct Outcome {id:EventId,time:SimTime}

pub(super) struct PromiseOutcomes(HashMap<(PlayerId,CommitmentId),[Vec<Outcome>;3]>);
impl PromiseOutcomes {
    #[cfg(test)]
    pub(super) fn read(world:&a2_sim::World,content:&a2_content::Content)->Self {
        let wanted:HashSet<_>=world.chronicle.held(..).filter(|event|content.chronicle_kinds[event.kind.index()].name=="drunk-promise")
            .filter_map(|event|event.actors.first().copied().zip(event.commitment)).collect();
        let mut outcomes:HashMap<(PlayerId,CommitmentId),[Vec<Outcome>;3]>=HashMap::new();
        if wanted.is_empty() {return Self(outcomes);}
        for event in world.chronicle.held(..) {
            let category=match content.chronicle_kinds[event.kind.index()].name.as_str() {
                "commitment-broken"=>0,"commitment-kept"=>1,"commitment-withdrawn"=>2,_=>continue,
            };
            if let (Some(&actor),Some(commitment))=(event.actors.first(),event.commitment) && wanted.contains(&(actor,commitment)) {
                outcomes.entry((actor,commitment)).or_default()[category].push(Outcome {id:event.id,time:event.time});
            }
        }
        Self(outcomes)
    }
    fn outcome(&self,promise:&ChronicleEvent,player:PlayerId)->Option<(Outcome,&'static str)> {
        let outcomes=self.0.get(&(player,promise.commitment?))?;
        ["biography-drunk-promise-broken","biography-drunk-promise-kept","biography-drunk-promise-withdrawn"].into_iter().enumerate()
            .find_map(|(category,template)|outcomes[category].iter().rev().find(|event|(event.time,event.id)>(promise.time,promise.id)).map(|event|(*event,template)))
    }
}

#[derive(Default)]
pub(super) struct PromiseWanted(HashSet<(PlayerId,CommitmentId)>);
impl PromiseWanted {
    pub(super) fn push(&mut self,content:&a2_content::Content,event:&ChronicleEvent) {
        if content.chronicle_kinds[event.kind.index()].name=="drunk-promise" {
            if let Some(key)=event.actors.first().copied().zip(event.commitment) {self.0.insert(key);}
        }
    }
    pub(super) fn outcomes(self)->PromiseOutcomeBuilder {PromiseOutcomeBuilder {wanted:self.0,outcomes:HashMap::new()}}
    #[cfg(test)]
    pub(super) fn finish(self,world:&a2_sim::World,content:&a2_content::Content)->PromiseOutcomes {
        let mut outcomes=self.outcomes();
        if !outcomes.wanted.is_empty() {for event in world.chronicle.held(..) {outcomes.push(content,&event);}}
        outcomes.finish()
    }
}

pub(super) struct PromiseOutcomeBuilder {wanted:HashSet<(PlayerId,CommitmentId)>,outcomes:HashMap<(PlayerId,CommitmentId),[Vec<Outcome>;3]>}
impl PromiseOutcomeBuilder {
    pub(super) fn push(&mut self,content:&a2_content::Content,event:&ChronicleEvent) {
        if self.wanted.is_empty() {return;}
        let category=match content.chronicle_kinds[event.kind.index()].name.as_str() {
            "commitment-broken"=>0,"commitment-kept"=>1,"commitment-withdrawn"=>2,_=>return,
        };
        if let (Some(&actor),Some(commitment))=(event.actors.first(),event.commitment) && self.wanted.contains(&(actor,commitment)) {
            self.outcomes.entry((actor,commitment)).or_default()[category].push(Outcome {id:event.id,time:event.time});
        }
    }
    pub(super) fn finish(self)->PromiseOutcomes {PromiseOutcomes(self.outcomes)}
}

impl Context<'_> {
    fn dish(&self,value:i32)->Told {
        let kind=ItemKindId(u16::try_from(value).expect("a meal's chronicle names its dish"));
        Told::naming(&self.content.items[kind.index()].name,Entity::Kind(kind))
    }
    fn habit(&self,value:i32)->Told {self.content.habits[usize::try_from(value).expect("a habit's chronicle names it")].title.to_lowercase().into()}
    fn drunk_promise_outcome(&self,promise:&ChronicleEvent,player:PlayerId)->Option<(Outcome,&'static str)> {
        self.promise_outcomes.outcome(promise,player)
    }
    pub(super) fn fare_turn(&self,event:&ChronicleEvent,player:PlayerId)->Option<(Telling,Theme)> {
        let primary=event.actors.first().copied()?;
        let personal=primary==player;
        let other=event.actors.get(1).copied();
        match self.kind(event) {
            "fine-meal" if personal=>Some((self.point(event,"biography-fine-meal",&[("{dish}",self.dish(event.value))]),Theme::Table)),
            "taste-of-home" if personal=>Some((self.point(event,"biography-taste-of-home",&[("{dish}",self.dish(event.value))]),Theme::Table)),
            "meal-shared" if personal=>Some((self.point(event,"biography-meal-shared",&[("{dish}",self.dish(event.value)),("{other}",self.player(other?))]),Theme::Table)),
            "meal-shared" if event.actors.contains(&player)=>Some((self.point(event,"biography-meal-shared-with",&[("{dish}",self.dish(event.value)),("{other}",self.player(primary))]),Theme::Relationships)),
            "victory-meal" if personal=>Some((self.point(event,"biography-victory-meal",&[("{dish}",self.dish(event.value))]),Theme::Table)),
            "meal-recalled" if personal=>Some((self.point(event,"biography-meal-recalled",&[("{dish}",self.dish(event.value))]),Theme::Table)),
            "first-drunk" if personal=>Some((self.point(event,"biography-first-drunk",&[]),Theme::Cup)),
            "secret-slipped" if personal=>Some((self.point(event,"biography-secret-slipped",&[("{other}",self.player(other?))]),Theme::Cup)),
            "secret-slipped" if event.actors.contains(&player)=>Some((self.point(event,"biography-secret-heard",&[("{other}",self.player(primary))]),Theme::Relationships)),
            "drunk-promise" if personal=>{
                let outcome=self.drunk_promise_outcome(event,player);
                let mut line=self.point(event,outcome.map_or("biography-drunk-promise",|(_,template)|template),&[("{other}",self.player(other?))]);
                if let Some((settled,_))=outcome {line.to=settled.time;line.evidence.push(settled.id);}
                Some((line,Theme::Promises))
            }
            "became-dependent" if personal=>Some((self.point(event,"biography-became-dependent",&[("{habit}",self.habit(event.value))]),Theme::Cup)),
            "got-out" if personal=>Some((self.point(event,"biography-got-out",&[("{habit}",self.habit(event.value))]),Theme::Cup)),
            _=>None,
        }
    }
    /// The lines no one event carries: a life in which more days went by without a proper
    /// meal than with one, and a habit of the cup that had come to tolerance by the end.
    /// They stand at the end of the life and weigh least, so they are told only where
    /// there is room.
    pub(super) fn fare_lines(&self,player:PlayerId)->Vec<Candidate> {
        let Some(fare)=self.content.fare.as_ref() else {return Vec::new();};
        let person=&self.world.players[player.index()];
        let at=match person.life {Life::Alive=>self.world.time,Life::Dead {at,..}=>at};
        let line=|template:&'static str,values:Vec<(&'static str,Told)>,theme:Theme|Candidate {line:self.tallied(at,at,template,values),theme,score:0,mandatory:false,role:Role::Filler};
        let mut lines=Vec::new();
        let unfed=person.larder.tally.days-person.larder.tally.fed_days;
        if u32::from(unfed)*2>u32::from(person.larder.tally.days) {lines.push(line("biography-table",vec![("{days}",self.count(usize::from(unfed)))],Theme::Table));}
        for habit in [fare.alcohol,fare.caffeine] {
            let level=person.habits.iter().find(|known|known.kind==habit).map_or(0,|known|known.level);
            if level<self.content.habits[habit.index()].tolerance_at {continue;}
            let word=crate::scales::read(self.content,ScaleName::Habit,i32::from(level)).word();
            lines.push(line("biography-habit",vec![("{word}",word.into()),("{habit}",self.habit(i32::from(habit.0)))],Theme::Cup));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use a2_base::ids::{CommitmentId,EventId,LocationId,PlayerId};
    use a2_base::SimTime;
    use a2_content::Content;
    use a2_sim::World;
    use a2_sim::state::{ChronicleEvent,HabitState};
    use crate::biography::BiographyIndex;

    struct Told {content:Content,world:World}
    impl Told {
        fn new()->Told {
            let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
            content.population.count=4;
            let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();world.time=SimTime(30*1440);
            Told {content,world}
        }
        fn record(&mut self,day:u32,kind:&str,actors:&[u32],commitment:Option<u32>,value:i32)->EventId {
            let id=EventId(u32::try_from(self.world.chronicle.len()).unwrap());
            self.world.chronicle.push(ChronicleEvent {id,time:SimTime(day*1440),kind:self.content.chronicle_kinds.iter().find(|definition|definition.name==kind).unwrap().id,actors:actors.iter().copied().map(PlayerId).collect(),location:LocationId(0),reasons:vec![],item:None,commitment:commitment.map(CommitmentId),value,expedition:None,fact:None,second:None});
            id
        }
        /// Each line that could be told of a life as what it stands on and what it says, before any is chosen.
        fn lines(&self,player:u32)->Vec<(Vec<EventId>,String)> {
            BiographyIndex::candidates_of(&self.world,&self.content,&vec![100;self.world.chronicle.len()],PlayerId(player)).into_iter().map(|line|(line.evidence,line.text)).collect()
        }
    }

    #[test]
    fn a_promise_made_drunk_is_told_with_what_became_of_it() {
        let mut told=Told::new();
        let kept=told.record(1,"drunk-promise",&[0,1],Some(0),0);
        told.record(2,"commitment-kept",&[1,0],Some(0),0);
        let went=told.record(3,"commitment-kept",&[0,1],Some(0),0);
        let rash=told.record(4,"drunk-promise",&[0,2],Some(1),0);
        let failed=told.record(5,"commitment-broken",&[0,2],Some(1),0);
        let open=told.record(6,"drunk-promise",&[3,0],Some(2),0);
        let back=told.record(7,"drunk-promise",&[2,0],Some(3),0);
        let sober=told.record(8,"commitment-withdrawn",&[2,0],Some(3),0);
        let outcome=|player:u32,evidence:&[EventId]|told.lines(player).into_iter().find(|(stands,_)|stands==evidence).unwrap_or_else(||panic!("{evidence:?} is told of {player}")).1;
        // Each ending has its own telling, and the promise still open has the plain one.
        let endings=[outcome(0,&[kept,went]),outcome(0,&[rash,failed]),outcome(2,&[back,sober]),outcome(3,&[open])];
        for (index,ending) in endings.iter().enumerate() {assert!(endings[..index].iter().all(|other|other!=ending),"{endings:?}");}
        // Whoever it was made to is not said to have made it.
        assert!(!told.lines(1).iter().any(|(stands,_)|stands.contains(&kept)));
    }

    #[test]
    fn drunk_promise_prefers_breakage_and_last_record_over_latest_time() {
        let mut told=Told::new();
        let promise=told.record(3,"drunk-promise",&[0,1],Some(0),0);
        told.record(8,"commitment-broken",&[0,1],Some(0),0);
        let last=told.record(6,"commitment-broken",&[0,1],Some(0),0);
        told.record(10,"commitment-kept",&[0,1],Some(0),0);
        told.record(11,"commitment-withdrawn",&[0,1],Some(0),0);
        told.record(12,"commitment-broken",&[1,0],Some(0),0);
        told.record(2,"commitment-broken",&[0,1],Some(0),0);
        told.record(13,"commitment-broken",&[0,1],Some(1),0);
        let expected=told.lines(0);
        assert!(expected.iter().any(|(evidence,_)|evidence==&[promise,last]));
        told.world.chronicle.seal(told.world.chronicle.len(),|event|event.id==promise);
        assert!(told.world.chronicle.get(last.index()).is_none());
        let line=|lines:Vec<(Vec<EventId>,String)>|lines.into_iter().find(|(evidence,_)|evidence.first()==Some(&promise));
        assert_eq!(line(told.lines(0)),line(expected));
    }

    #[test]
    fn sealed_outcome_preserves_whole_biography() {
        let mut told=Told::new();
        let promise=told.record(1,"drunk-promise",&[0,1],Some(0),0);
        let outcome=told.record(2,"commitment-kept",&[0],Some(0),0);
        let scores=vec![100;told.world.chronicle.len()];
        let expected=BiographyIndex::new(&told.world,&told.content,&scores);
        assert!(expected.lines(PlayerId(0)).iter().any(|line|line.evidence==[promise,outcome]));
        told.world.chronicle.seal(2,|event|event.id==promise);
        assert!(told.world.chronicle.get(outcome.index()).is_none());
        let actual=BiographyIndex::new(&told.world,&told.content,&scores);
        for player in (0..told.world.players.len()).map(|id|PlayerId(id as u32)) {
            assert_eq!(actual.lines(player),expected.lines(player));
            assert_eq!(actual.chapters(player),expected.chapters(player));
            assert_eq!(actual.opening(player),expected.opening(player));
            assert_eq!(actual.closing(player),expected.closing(player));
            assert_eq!(actual.nerve(player),expected.nerve(player));
        }
    }

    #[test]
    fn outcome_index_uses_time_and_id_as_threshold_not_record_order() {
        let mut told=Told::new();
        let promise=told.record(3,"drunk-promise",&[0,1],Some(0),0);
        told.record(4,"commitment-broken",&[0,1],Some(0),0);
        told.world.chronicle.last_mut().unwrap().id=EventId(50);
        told.record(4,"commitment-broken",&[1,0],Some(0),0);
        let later=told.record(4,"commitment-broken",&[0,1],Some(0),0);
        told.record(2,"commitment-broken",&[0,1],Some(0),0);
        let index=super::PromiseOutcomes::read(&told.world,&told.content);
        let mut threshold=told.world.chronicle.get(promise.index()).unwrap().clone();
        threshold.id=EventId(2);
        assert_eq!(index.outcome(&threshold,PlayerId(0)).unwrap().0.id,later);
        threshold.time=SimTime(4*1440);threshold.id=EventId(2);
        assert_eq!(index.outcome(&threshold,PlayerId(0)).unwrap().0.id,later);
        threshold.id=later;
        assert_eq!(index.outcome(&threshold,PlayerId(0)).unwrap().0.id,EventId(50));
        threshold.id=EventId(50);
        assert!(index.outcome(&threshold,PlayerId(0)).is_none());
    }

    #[test]
    fn shared_wanted_matches_independent_outcomes_for_sealed_and_shifted_logs() {
        let mut told=Told::new();
        told.record(3,"drunk-promise",&[0,1,0],Some(0),0);
        told.record(8,"commitment-broken",&[0,1],Some(0),0);
        told.record(6,"commitment-broken",&[0,1],Some(0),0);
        told.record(9,"commitment-kept",&[0,1],Some(0),0);
        told.record(10,"commitment-withdrawn",&[2,0],Some(1),0);
        told.record(2,"drunk-promise",&[2,0],Some(1),0);
        for variant in 0..4 {
            let mut world=told.world.clone();
            if variant>=2 {world.chronicle[1].id=EventId(30);world.chronicle[2].id=EventId(1);}
            if variant!=0 {world.chronicle.seal(3,|event|variant==3&&event.id==EventId(30));world.chronicle.seal(6,|_|false);}
            let expected=super::PromiseOutcomes::read(&world,&told.content);
            let mut wanted=super::PromiseWanted::default();
            for event in world.chronicle.held(..) {wanted.push(&told.content,&event);}
            let mut outcomes=wanted.outcomes();
            let causes=crate::history::Causes::new(&world);
            super::super::cognitive_choices_observing(&world,&told.content,&causes,|event|outcomes.push(&told.content,event));
            let actual=outcomes.finish();
            for event in world.chronicle.held(..) {
                for player in [PlayerId(0),PlayerId(1),PlayerId(2)] {
                    let result=|index:&super::PromiseOutcomes|index.outcome(&event,player).map(|(outcome,template)|(outcome.id,outcome.time,template));
                    assert_eq!(result(&actual),result(&expected));
                }
            }
        }
        let mut no_promises=told.world.clone();
        no_promises.chronicle[0].kind=no_promises.chronicle[1].kind;
        no_promises.chronicle[5].kind=no_promises.chronicle[1].kind;
        let mut incomplete=told.world.chronicle[0].clone();incomplete.id=EventId(6);incomplete.actors.clear();no_promises.chronicle.push(incomplete);
        let mut incomplete=told.world.chronicle[5].clone();incomplete.id=EventId(7);incomplete.commitment=None;no_promises.chronicle.push(incomplete);
        let mut wanted=super::PromiseWanted::default();
        for event in no_promises.chronicle.held(..) {wanted.push(&told.content,&event);}
        assert!(wanted.0.is_empty());
        assert!(wanted.finish(&no_promises,&told.content).0.is_empty());
        assert!(super::PromiseOutcomes::read(&no_promises,&told.content).0.is_empty());
    }

    #[test]
    fn firsts_thresholds_and_what_a_life_at_table_came_to_are_told() {
        let mut told=Told::new();
        let fare=told.content.fare.clone().unwrap();
        let dish=told.content.items[0].clone();
        let home=told.record(1,"taste-of-home",&[0],None,i32::from(dish.id.0));
        let slip=told.record(2,"secret-slipped",&[0,1,2],None,0);
        let hooked=told.record(3,"became-dependent",&[0],None,i32::from(fare.alcohol.0));
        let lines=told.lines(0);
        let line=|event:EventId|lines.iter().find(|(stands,_)|stands==&[event]).unwrap_or_else(||panic!("{event:?} is told: {lines:?}")).1.clone();
        assert!(line(home).contains(&dish.name),"the dish by name: {}",line(home));
        assert!(line(hooked).contains(&told.content.habits[fare.alcohol.index()].title.to_lowercase()),"the habit by name: {}",line(hooked));
        // Everyone at the table has the slip in their life, the speaker's told differently from the hearers'.
        let heard:Vec<String>=[1,2].map(|player|told.lines(player).into_iter().find(|(stands,_)|stands==&[slip]).expect("a hearer is told of it").1).into();
        assert!(line(slip)!=heard[0]&&heard[0]==heard[1]);
        // Nothing is said of a table that was mostly laid, or of a habit short of tolerance.
        told.record(4,"first-drunk",&[3],None,0);
        let untold=told.lines(3).len();
        told.world.players[3].larder.tally=a2_sim::life::Tally {days:10,fed_days:5,..Default::default()};
        told.world.players[3].habits=vec![HabitState {kind:fare.alcohol,level:told.content.habits[fare.alcohol.index()].tolerance_at-1,last_use_day:0}];
        assert_eq!(told.lines(3).len(),untold);
        told.world.players[3].larder.tally.fed_days=4;
        told.world.players[3].habits[0].level+=1;
        assert_eq!(told.lines(3).len(),untold+2,"more days without than with, and a habit at its tolerance");
    }
}

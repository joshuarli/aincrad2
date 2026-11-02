//! What a render reads from a frozen world once, for every reader of that world while the render is under way.
//!
//! A history page reads the same few worlds (one for each tab, and the final world twice over) through many
//! surfaces, and some of what they ask for is found by reading the whole chronicle: the shape of its cause
//! relation, the floors it completed. Inside `scoped` the first reader of a world finds the answer and the rest are
//! handed it, and a scope reads each world against the one content its run was made with. The same goes for a kept
//! fight, which every tab of the run holds alike and which is resolved again to be told. Outside a scope every reader
//! reads the chronicle itself, resolves the fight itself, and gets the same answer.
use std::any::{Any,TypeId};
use std::cell::{OnceCell,RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::collections::BTreeMap;
use a2_base::ids::FightId;
use a2_battle::{BattlePack,Outcome,Recorder};
use a2_battle_text::Dossier;
use crate::fights::PromotableBeat;
use a2_sim::World;
use a2_sim::bridge::FightRecord;
use a2_sim::state::ChronicleEvent;
use crate::floors::Clear;
use crate::history::CauseShape;
use crate::knowledge::{Dealings,Travel};
use crate::retelling::Landmarks;
use crate::ties::Ties;
use a2_content::Content;

/// Which world a reader holds: where it stands, where its chronicle stands and how long that is. A world is borrowed for as
/// long as the scope it is read in, so none of these changes under a reader; the three together keep a world that was dropped
/// and another that took its place apart.
#[derive(Clone,Copy,PartialEq,Eq)]
struct WorldKey {world:*const World,chronicle:a2_sim::state::LogIdentity}
impl WorldKey {
    fn of(world:&World)->Self {Self {world:std::ptr::from_ref(world),chronicle:world.chronicle.identity()}}
}

/// What has been read of one world so far.
struct Frozen {
    shape:OnceCell<Arc<CauseShape>>,
    clears:OnceCell<Vec<Clear>>,
    landmarks:OnceCell<Rc<Landmarks>>,
    ties:OnceCell<Rc<Ties>>,
    travels:OnceCell<Rc<Vec<Travel>>>,
    dealings:OnceCell<Rc<Vec<Dealings>>>,
    /// What callers outside this crate have found of the world, one answer for each type.
    found:RefCell<Vec<(TypeId,Rc<dyn Any>)>>,
}

/// What one scope has read.
#[derive(Default)]
struct Scope {
    worlds:Vec<(WorldKey,Rc<Frozen>)>,
    /// Each kept fight resolved so far, with the digest of the record it was resolved from.
    fights:BTreeMap<FightId,([u8;32],Rc<Outcome>)>,
    /// What the narrator found worth a life in each kept fight, with the dossier it was told with.
    narrated:BTreeMap<FightId,(Dossier,Rc<Vec<PromotableBeat>>)>,
}

thread_local! {
    /// What the scope this thread is in has read, if it is in one.
    static SCOPE:RefCell<Option<Scope>>=const {RefCell::new(None)};
}

/// Runs `read` with what it asks of each world found once. The scope is this thread's and ends with `read`, however it ends. Read
/// inside a scope that is already open, it is part of that scope: what the outer found is there for it.
pub fn scoped<R>(read:impl FnOnce()->R)->R {
    if SCOPE.with(|scope|scope.borrow().is_some()) {return read();}
    struct Restore(Option<Scope>);
    impl Drop for Restore {fn drop(&mut self) {SCOPE.with(|scope|*scope.borrow_mut()=self.0.take());}}
    let _restore=Restore(SCOPE.with(|scope|scope.borrow_mut().replace(Scope::default())));
    read()
}

/// Forgets what the scope found of `world`, for a reader done with it; a later read finds it again.
pub fn release(world:&World) {
    let key=WorldKey::of(world);
    SCOPE.with(|scope|if let Some(scope)=scope.borrow_mut().as_mut() {scope.worlds.retain(|(known,_)|*known!=key);});
}

/// The record of `world` in the scope, made when it is first read; nothing outside a scope.
fn of(world:&World)->Option<Rc<Frozen>> {
    let key=WorldKey::of(world);
    SCOPE.with(|scope|{
        let mut scope=scope.borrow_mut();
        let worlds=&mut scope.as_mut()?.worlds;
        if let Some((_,known))=worlds.iter().find(|(known,_)|*known==key) {return Some(known.clone());}
        let frozen=Rc::new(Frozen {shape:OnceCell::new(),clears:OnceCell::new(),landmarks:OnceCell::new(),ties:OnceCell::new(),travels:OnceCell::new(),dealings:OnceCell::new(),found:RefCell::default()});
        worlds.push((key,frozen.clone()));
        Some(frozen)
    })
}

/// The shape of the cause relation of the world's chronicle.
pub(crate) fn cause_shape(world:&World)->Arc<CauseShape> {
    match of(world) {
        Some(frozen)=>frozen.shape.get_or_init(||Arc::new(CauseShape::of(world))).clone(),
        None=>Arc::new(CauseShape::of(world)),
    }
}

/// The floors the world completed, as `read` finds them. A scope reads each world against the one content the run was made with.
pub(crate) fn clears(world:&World,read:impl FnOnce()->Vec<Clear>)->Vec<Clear> {
    match of(world) {
        Some(frozen)=>frozen.clears.get_or_init(read).clone(),
        None=>read(),
    }
}

/// What the chronicle says of its own past, for the retellings of its events.
pub(crate) fn landmarks(world:&World)->Rc<Landmarks> {
    match of(world) {
        Some(frozen)=>frozen.landmarks.get_or_init(||Rc::new(Landmarks::of(world))).clone(),
        None=>Rc::new(Landmarks::of(world)),
    }
}

/// What the people of the world were to one another.
pub fn ties(world:&World,content:&Content)->Rc<Ties> {
    match of(world) {
        Some(frozen)=>frozen.ties.get_or_init(||Rc::new(Ties::new(world,content))).clone(),
        None=>Rc::new(Ties::new(world,content)),
    }
}

/// How every fact of note travelled.
pub fn travels(world:&World,content:&Content)->Rc<Vec<Travel>> {
    match of(world) {
        Some(frozen)=>frozen.travels.get_or_init(||Rc::new(crate::knowledge::travels(world,content))).clone(),
        None=>Rc::new(crate::knowledge::travels(world,content)),
    }
}

/// What each person did with what they knew, from `travels`, which are the world's.
pub fn dealings(world:&World,content:&Content,travels:&[Travel])->Rc<Vec<Dealings>> {
    match of(world) {
        Some(frozen)=>frozen.dealings.get_or_init(||Rc::new(crate::knowledge::dealings_all(world,content,travels))).clone(),
        None=>Rc::new(crate::knowledge::dealings_all(world,content,travels)),
    }
}

/// What `make` finds of the world, found once for every reader of the world in a scope. One answer is kept for each type `T`, so a
/// caller names what it keeps with a type of its own.
pub fn memo<T:'static>(world:&World,make:impl FnOnce()->T)->Rc<T> {
    let Some(frozen)=of(world) else {return Rc::new(make());};
    let kind=TypeId::of::<T>();
    let known=frozen.found.borrow().iter().find(|(held,_)|*held==kind).map(|(_,value)|value.clone());
    if let Some(known)=known {return known.downcast::<T>().unwrap_or_else(|_|unreachable!("an answer is kept under the type it is of"));}
    let made=Rc::new(make());
    frozen.found.borrow_mut().push((kind,made.clone()));
    made
}

/// A kept fight resolved again, keeping what `recorder` keeps. Every world of a run that holds the fight holds it as it was recorded,
/// and a page tells a fight in full, so inside a scope it is resolved once, keeping everything, for whoever asks: the record's digest
/// says it is the same fight.
pub fn resolved(pack:&BattlePack,fight:&FightRecord,recorder:Recorder)->Rc<Outcome> {
    let known=SCOPE.with(|scope|scope.borrow().as_ref().map(|scope|scope.fights.get(&fight.id).cloned()));
    let Some(known)=known else {return Rc::new(fight.resolve(pack,recorder));};
    if let Some((digest,outcome))=known&&digest==fight.digest {return outcome;}
    let outcome=Rc::new(fight.resolve(pack,Recorder::Full));
    SCOPE.with(|scope|{
        if let Some(scope)=scope.borrow_mut().as_mut() {scope.fights.insert(fight.id,(fight.digest,outcome.clone()));}
    });
    outcome
}

/// What the narrator finds worth a life in a kept fight told with `dossier`, as `make` finds it. The same fight told with the same
/// dossier is told the same, so a scope tells it once however many worlds hold it.
pub(crate) fn narrated(fight:FightId,dossier:&Dossier,make:impl FnOnce()->Vec<PromotableBeat>)->Rc<Vec<PromotableBeat>> {
    let known=SCOPE.with(|scope|scope.borrow().as_ref().map(|scope|scope.narrated.get(&fight).cloned()));
    let Some(known)=known else {return Rc::new(make());};
    if let Some((told_with,beats))=known&&told_with==*dossier {return beats;}
    let beats=Rc::new(make());
    SCOPE.with(|scope|{
        if let Some(scope)=scope.borrow_mut().as_mut() {scope.narrated.insert(fight,(dossier.clone(),beats.clone()));}
    });
    beats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::Causes;

    #[test]
    fn inside_a_scope_a_world_is_read_once_and_outside_it_every_reader_reads_it() {
        let (content,world)=crate::test_run::twelve_days();
        let outside=(Causes::new(world).shape(),Causes::new(world).shape());
        assert!(!Arc::ptr_eq(&outside.0,&outside.1),"without a scope each reader reads the chronicle");
        let floors=crate::floors::clears(world,content);
        scoped(|| {
            let (first,second)=(Causes::new(world).shape(),Causes::new(world).shape());
            assert!(Arc::ptr_eq(&first,&second),"the second reader is handed what the first found");
            assert_eq!(crate::floors::clears(world,content),floors,"what is handed over is what a reading finds");
            assert_eq!(crate::floors::clears(world,content),floors);
            let other=world.clone();
            assert!(!Arc::ptr_eq(&Causes::new(&other).shape(),&first),"another world is another reading");
        });
        assert!(!Arc::ptr_eq(&Causes::new(world).shape(),&Causes::new(world).shape()),"the scope ended with its reader");
    }

    #[test]
    fn a_scope_resolves_a_kept_fight_once_and_keeps_all_of_it_for_whoever_asks() {
        let (_,world)=crate::test_run::twelve_days();
        let fight=world.fights.first().expect("twelve days keep a fight");
        let alone=crate::fights::replay(&world.battle,fight);
        assert!(!Rc::ptr_eq(&alone,&crate::fights::replay(&world.battle,fight)),"without a scope each reader resolves the fight");
        scoped(|| {
            let (full,logged)=(crate::fights::replay(&world.battle,fight),resolved(&world.battle,fight,Recorder::Log));
            assert!(Rc::ptr_eq(&full,&logged),"one resolution serves the reader who wants less");
            assert_eq!(*full,*alone,"what is handed over is what resolving finds");
            assert_eq!(full.state_digest,fight.digest);
            let mut other=fight.clone();other.digest=[1;32];
            assert!(!Rc::ptr_eq(&resolved(&world.battle,&other,Recorder::Log),&full),"another record of the same number is another fight");
        });
    }

    #[test]
    fn what_a_caller_finds_of_a_world_is_found_once_for_each_type_in_a_scope() {
        let (_,world)=crate::test_run::twelve_days();
        assert!(!Rc::ptr_eq(&memo(world,Vec::<u8>::new),&memo(world,Vec::<u8>::new)),"outside a scope nothing is kept");
        scoped(|| {
            let first=memo(world,||vec![1u8]);
            assert!(Rc::ptr_eq(&first,&memo(world,||vec![2u8])),"the second asker is handed the first answer");
            assert_eq!(*memo(world,||String::from("other type")),"other type","another type is another answer");
            scoped(|| assert!(Rc::ptr_eq(&first,&memo(world,Vec::<u8>::new)),"a scope inside a scope is the same scope"));
        });
    }
}

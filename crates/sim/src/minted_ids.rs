use a2_base::holds_ids;
use a2_base::ids::{HoldsIds, Rewrite};

use crate::state::{Activity, EpisodeAttribution, Life, Player, Raid};

holds_ids!(Player {
    activity, group, expedition, unique_items, weapon, armor, fighting, beliefs, incidents, relations, romance, mind, larder,
    nerve, making, life, scene, last_outcome,
});
impl HoldsIds for Life {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { if let Life::Dead {event, ..} = self { event.rewrite_ids(rewrite); } }
}
holds_ids!(crate::state::Obligation {duty});
impl HoldsIds for crate::state::Duty {
    fn rewrite_ids<R:Rewrite>(&mut self,rewrite:&R) {
        use crate::state::Duty;
        match self {
            Duty::Give(bundle)=>bundle.rewrite_ids(rewrite),
            Duty::Make {item,..}=>item.rewrite_ids(rewrite),
            Duty::ReturnItem(item)=>item.rewrite_ids(rewrite),
            Duty::GuildBacking {..}|Duty::GuildPact {..}|Duty::Membership(_)|Duty::Dues {..}|Duty::BePresent|Duty::Deliver|Duty::Pay(_)=>{}
        }
    }
}
holds_ids!(Activity { id, action, attribution, expedition });
holds_ids!(EpisodeAttribution { harm, wrong_belief_causes });
holds_ids!(Raid { muster });
holds_ids!(crate::state::ScenePresence { walk_of });
holds_ids!(crate::guilds::Membership { last_grievance });
impl HoldsIds for crate::fighting::FightingCarry {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) {
        self.injuries.rewrite_ids(rewrite);
        for (item, _) in &mut self.equipment { item.rewrite_ids(rewrite); }
    }
}
holds_ids!(crate::mind::Mind { recent_shock, goals, intention });
holds_ids!(crate::bridge::Wounding { origin, dealt_in, prosthetic });
holds_ids!(crate::bridge::WoundOrigin { source, episode });
impl HoldsIds for crate::bridge::WorldDamageSource {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { if let crate::bridge::WorldDamageSource::Monster {episode, ..} = self { episode.rewrite_ids(rewrite); } }
}
holds_ids!(crate::relationships::Romance { evidence });
holds_ids!(crate::life::Larder { remembered, lots });
holds_ids!(crate::life::lots::LotHeld { lot });
holds_ids!(crate::life::lots::Lot { origin, of });
holds_ids!(crate::life::leisure::Nerve { course });
holds_ids!(crate::life::nerve::Course { losses, marks, wakes });
holds_ids!(crate::life::nerve::KeptWake { event });
holds_ids!(crate::life::nerve::MarkGrade { event });
holds_ids!(crate::life::Making { handed });
holds_ids!(crate::life::making::Batch { vintage });
holds_ids!(crate::expedition::Expedition { id, detail });
holds_ids!(crate::expedition::Detail { log });
holds_ids!(crate::expedition::LogEntry { what });
impl HoldsIds for crate::expedition::Logged {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) {
        match self {
            crate::expedition::Logged::Fight {fight, ..} => fight.rewrite_ids(rewrite),
            crate::expedition::Logged::Event {event, ..} => event.rewrite_ids(rewrite),
        }
    }
}
holds_ids!(crate::bridge::FightRecord { id, episode, expedition, events, rewards });
holds_ids!(crate::bridge::FightReward { loot });
impl HoldsIds for crate::bridge::FightLoot {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { if let crate::bridge::FightLoot::Unique {item} = self { item.rewrite_ids(rewrite); } }
}
holds_ids!(crate::bridge::work::Record { id });

#[cfg(test)]
pub(crate) mod paths {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use serde::ser::{self, Serialize};

    #[derive(Default)]
    struct Walk {path: Vec<&'static str>, settled: BTreeMap<String, u64>, seen: (u64, u64)}

    /// Every place in `value` that serializes a minted id that is not provisional, as a path of
    /// type and field names, with how many it holds.
    pub(crate) fn settled_paths<T: Serialize>(value: &T) -> BTreeMap<String, u64> {
        let walk = RefCell::new(Walk::default());
        a2_base::ids::minted_walk(|| value.serialize(Walker(&walk)).expect("a walk cannot fail"));
        walk.into_inner().settled
    }

    #[derive(Clone, Copy)]
    struct Walker<'a>(&'a RefCell<Walk>);
    #[derive(Debug)]
    struct Never;
    impl std::fmt::Display for Never { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("never") } }
    impl std::error::Error for Never {}
    impl ser::Error for Never { fn custom<T: std::fmt::Display>(_: T) -> Self { Never } }

    impl Walker<'_> {
        fn leaf(self) -> Result<(), Never> {
            let (seen, provisional) = a2_base::ids::minted_so_far();
            let mut walk = self.0.borrow_mut();
            let settled = (seen - walk.seen.0) - (provisional - walk.seen.1);
            walk.seen = (seen, provisional);
            if settled > 0 {
                let path = walk.path.iter().filter(|part| !part.starts_with(char::is_uppercase)).copied().collect::<Vec<_>>().join(".");
                *walk.settled.entry(path).or_default() += settled;
            }
            Ok(())
        }
        fn within<T: ?Sized + Serialize>(self, name: &'static str, value: &T) -> Result<(), Never> {
            self.0.borrow_mut().path.push(name);
            value.serialize(self)?;
            self.0.borrow_mut().path.pop();
            Ok(())
        }
    }

    macro_rules! leaves {
        ($($method:ident($kind:ty)),*) => { $(fn $method(self, _: $kind) -> Result<(), Never> { self.leaf() })* };
    }

    impl<'a> ser::Serializer for Walker<'a> {
        type Ok = (); type Error = Never;
        type SerializeSeq = Self; type SerializeTuple = Self; type SerializeTupleStruct = Self; type SerializeTupleVariant = Self;
        type SerializeMap = Self; type SerializeStruct = Self; type SerializeStructVariant = Self;
        leaves!(serialize_bool(bool), serialize_i8(i8), serialize_i16(i16), serialize_i32(i32), serialize_i64(i64), serialize_u8(u8),
            serialize_u16(u16), serialize_u32(u32), serialize_u64(u64), serialize_f32(f32), serialize_f64(f64), serialize_char(char),
            serialize_str(&str), serialize_bytes(&[u8]));
        fn serialize_none(self) -> Result<(), Never> { Ok(()) }
        fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Result<(), Never> { value.serialize(self) }
        fn serialize_unit(self) -> Result<(), Never> { Ok(()) }
        fn serialize_unit_struct(self, _: &'static str) -> Result<(), Never> { Ok(()) }
        fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<(), Never> { Ok(()) }
        fn serialize_newtype_struct<T: ?Sized + Serialize>(self, name: &'static str, value: &T) -> Result<(), Never> { self.within(name, value) }
        fn serialize_newtype_variant<T: ?Sized + Serialize>(self, name: &'static str, _: u32, variant: &'static str, value: &T) -> Result<(), Never> {
            self.0.borrow_mut().path.push(name);
            self.within(variant, value)?;
            self.0.borrow_mut().path.pop();
            Ok(())
        }
        fn serialize_seq(self, _: Option<usize>) -> Result<Self, Never> { Ok(self) }
        fn serialize_tuple(self, _: usize) -> Result<Self, Never> { Ok(self) }
        fn serialize_tuple_struct(self, name: &'static str, _: usize) -> Result<Self, Never> { self.0.borrow_mut().path.push(name); Ok(self) }
        fn serialize_tuple_variant(self, name: &'static str, _: u32, variant: &'static str, _: usize) -> Result<Self, Never> { self.0.borrow_mut().path.extend([name, variant]); Ok(self) }
        fn serialize_map(self, _: Option<usize>) -> Result<Self, Never> { Ok(self) }
        fn serialize_struct(self, name: &'static str, _: usize) -> Result<Self, Never> { self.0.borrow_mut().path.push(name); Ok(self) }
        fn serialize_struct_variant(self, name: &'static str, _: u32, variant: &'static str, _: usize) -> Result<Self, Never> { self.0.borrow_mut().path.extend([name, variant]); Ok(self) }
    }
    impl ser::SerializeSeq for Walker<'_> {
        type Ok = (); type Error = Never;
        fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Never> { value.serialize(*self) }
        fn end(self) -> Result<(), Never> { Ok(()) }
    }
    impl ser::SerializeTuple for Walker<'_> {
        type Ok = (); type Error = Never;
        fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Never> { value.serialize(*self) }
        fn end(self) -> Result<(), Never> { Ok(()) }
    }
    impl ser::SerializeTupleStruct for Walker<'_> {
        type Ok = (); type Error = Never;
        fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Never> { value.serialize(*self) }
        fn end(self) -> Result<(), Never> { self.0.borrow_mut().path.pop(); Ok(()) }
    }
    impl ser::SerializeTupleVariant for Walker<'_> {
        type Ok = (); type Error = Never;
        fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Never> { value.serialize(*self) }
        fn end(self) -> Result<(), Never> { let mut walk = self.0.borrow_mut(); walk.path.pop(); walk.path.pop(); Ok(()) }
    }
    impl ser::SerializeMap for Walker<'_> {
        type Ok = (); type Error = Never;
        fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Result<(), Never> { self.within("<key>", key) }
        fn serialize_value<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Never> { value.serialize(*self) }
        fn end(self) -> Result<(), Never> { Ok(()) }
    }
    impl ser::SerializeStruct for Walker<'_> {
        type Ok = (); type Error = Never;
        fn serialize_field<T: ?Sized + Serialize>(&mut self, field: &'static str, value: &T) -> Result<(), Never> { self.within(field, value) }
        fn end(self) -> Result<(), Never> { self.0.borrow_mut().path.pop(); Ok(()) }
    }
    impl ser::SerializeStructVariant for Walker<'_> {
        type Ok = (); type Error = Never;
        fn serialize_field<T: ?Sized + Serialize>(&mut self, field: &'static str, value: &T) -> Result<(), Never> { self.within(field, value) }
        fn end(self) -> Result<(), Never> { let mut walk = self.0.borrow_mut(); walk.path.pop(); walk.path.pop(); Ok(()) }
    }
}


#[cfg(test)]
mod tests {
    use a2_base::ids::{HoldsIds, MintedId, Rewrite};

    use crate::World;

    struct Provisional;
    impl Rewrite for Provisional { fn id<I: MintedId>(&self, id: I) -> I { I::provisional(id.bits()) } }

    fn lived(days: u32) -> World {
        let mut content = crate::tests::shipped_pack().clone();
        content.population.count = 150;
        content.resolve_runtime().unwrap();
        let mut world = World::new(&content, crate::combat::tests::battle_pack(), 7);
        world.run_until(a2_base::SimTime(days * a2_base::time::MINUTES_PER_DAY));
        world
    }

    fn every_id_rewritten<T: HoldsIds + serde::Serialize + Clone>(what: &str, value: &T) {
        let mut rewritten = value.clone();
        rewritten.rewrite_ids(&Provisional);
        let missed = super::paths::settled_paths(&rewritten);
        assert!(missed.is_empty(), "{what} holds minted ids the rewrite does not reach: {missed:?}");
    }

    #[test]
    fn the_rewrite_reaches_items_in_actions_plans_and_book_beliefs() {
        use a2_base::ids::{FactKindId,ItemId,PlayerId};
        use a2_base::{Permille,SimTime};
        use a2_protocol::{Action,BoundStep};
        let action=Action::Repair {item:ItemId(7)};
        let activity=crate::state::Activity {id:a2_base::ids::EpisodeId(0),action:action.clone(),started:SimTime::ZERO,ends:SimTime(1),attribution:Default::default(),expedition:None};
        every_id_rewritten("activity action",&activity);
        every_id_rewritten("plan action",&BoundStep::Action(action));
        let belief=crate::state::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::state::FactKey {kind:FactKindId(0),a:PlayerId(0).0,b:0},value:1,confidence:Permille::ONE,source:crate::state::Source::Book(ItemId(7)),hops:1,learned:SimTime::ZERO,contested:false};
        every_id_rewritten("book belief",&belief);
    }

    #[test]
    fn the_rewrite_reaches_every_minted_id_a_company_keeps() {
        let world = lived(8);
        every_id_rewritten("players", &world.players);
        every_id_rewritten("raids", &world.raids);
        every_id_rewritten("expeditions", &world.expeditions);
        every_id_rewritten("fights", &world.fights);
        every_id_rewritten("batches", &world.batches);
        every_id_rewritten("work records", &world.work.records);
        every_id_rewritten("items", &world.items);
        every_id_rewritten("lots", &world.lots);
        let events: Vec<_> = world.chronicle.iter().cloned().collect();
        every_id_rewritten("chronicle", &events);
    }

}

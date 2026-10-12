//! The ground outings stood on, ordered from safe ground at the top, the field under it, then
//! each level of the labyrinth: the order a place's way is drawn in.
use a2_base::ids::LocationId;
use a2_content::{Content,LocationKind as Kind};
use a2_sim::World;

/// The levels a drawing stands on, ascending from safe ground. Only the levels some
/// place of the drawing stands on are drawn.
pub(super) struct Strata<'a> {world:&'a World,content:&'a Content,depths:Vec<i64>}
impl<'a> Strata<'a> {
    pub(super) fn new(world:&'a World,content:&'a Content,places:impl IntoIterator<Item=LocationId>)->Self {
        let mut strata=Strata {world,content,depths:Vec::new()};
        let mut depths:Vec<i64>=places.into_iter().map(|place|strata.depth(place)).collect();
        depths.sort_unstable();depths.dedup();
        strata.depths=depths;
        strata
    }
    fn depth(&self,place:LocationId)->i64 {
        match self.content.locations[place.index()].kind {Kind::Town|Kind::Village=>0,Kind::Field=>1,Kind::Labyrinth|Kind::Boss=>1+i64::from(self.world.depth_of(place))}
    }
    /// How far down the ground a place's level sits, the highest ground first.
    pub(super) fn y(&self,place:LocationId)->i64 {
        i64::try_from(self.depths.binary_search(&self.depth(place)).expect("a place's level is drawn")).expect("levels fit")
    }
}

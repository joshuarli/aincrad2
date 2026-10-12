//! The ground a drawing of outings stands on: safe ground at the top, the field under it,
//! then each level of the labyrinth, with the room a stop and the marks strung after it
//! take. An expedition's route and a place's worn routes are both drawn on it, so the
//! two read alike.
use a2_base::ids::LocationId;
use a2_content::{Content,LocationKind as Kind};
use a2_sim::World;
use minijinja::{context,Value};

/// How far apart the levels sit, where the first stop stands, and the room a stop and a mark take.
pub(super) const BAND:i64=34;
pub(super) const TOP:i64=22;
pub(super) const LEFT:i64=132;
const STOP:i64=24;
const BEAD:i64=11;
/// The narrowest a drawing is; a longer one keeps its scale and scrolls sideways.
pub(super) const NARROW:i64=640;

/// The levels a drawing stands on, ascending from safe ground. Only the levels some
/// place of the drawing stands on are drawn.
pub(super) struct Strata<'a> {world:&'a World,content:&'a Content,depths:Vec<i64>,boss:Vec<bool>}
impl<'a> Strata<'a> {
    pub(super) fn new(world:&'a World,content:&'a Content,places:impl IntoIterator<Item=LocationId>+Clone)->Self {
        let mut strata=Strata {world,content,depths:Vec::new(),boss:Vec::new()};
        let mut depths:Vec<i64>=places.clone().into_iter().map(|place|strata.depth(place)).collect();
        depths.sort_unstable();depths.dedup();
        strata.boss=depths.iter().map(|level|places.clone().into_iter().any(|place|strata.depth(place)==*level&&content.locations[place.index()].kind==Kind::Boss)).collect();
        strata.depths=depths;
        strata
    }
    fn depth(&self,place:LocationId)->i64 {
        match self.content.locations[place.index()].kind {Kind::Town|Kind::Village=>0,Kind::Field=>1,Kind::Labyrinth|Kind::Boss=>1+i64::from(self.world.depth_of(place))}
    }
    fn row(&self,place:LocationId)->i64 {
        i64::try_from(self.depths.binary_search(&self.depth(place)).expect("a place's level is drawn")).expect("levels fit")
    }
    /// How far down the page a place's level sits.
    pub(super) fn y(&self,place:LocationId)->i64 {TOP+BAND*self.row(place)}
    /// How tall the drawing is.
    pub(super) fn height(&self)->i64 {TOP+BAND*i64::try_from(self.depths.len()).expect("levels fit")+6}
    /// Each level as the template draws it: where it sits, what ground it is and what it is called.
    pub(super) fn levels(&self)->Vec<Value> {
        self.depths.iter().zip(&self.boss).enumerate().map(|(row,(level,boss))|context! {
            y=>TOP+BAND*i64::try_from(row).expect("levels fit"),
            ground=>match level {0=>"haven",1=>"field",_ if *boss=>"boss",_=>"labyrinth"},
            // A level below the field is numbered as an outing's depth is told, the boss room's too.
            name=>match level {0=>"Safe ground".to_owned(),1=>"Field".to_owned(),level if *boss=>format!("Boss room, level {}",level-1),level=>format!("Labyrinth, level {}",level-1)},
        }).collect()
    }
}

/// How much room a stop takes along the page: its marks, or its name where that is wider.
pub(super) fn room(marks:usize,name:Option<&str>)->i64 {
    let marks=STOP+BEAD*i64::try_from(marks).expect("marks fit");
    marks.max(name.map_or(0,|name|i64::try_from(name.chars().count()).expect("a name fits")*6+12))
}
/// Where the `index`th mark strung after the stop at `stop` stands.
pub(super) fn bead_x(stop:i64,index:usize)->i64 {stop+STOP/2+4+BEAD*i64::try_from(index).expect("marks fit")}

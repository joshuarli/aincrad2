//! The ground a person has walked.
use a2_base::ids::*;
use a2_content::Content;
use serde::{Deserialize, Serialize};

/// Two bits to each id of a kind in the pack. The words are laid out for the pack when
/// the world is made, so marking a bit moves nothing; only an id the pack did not have
/// then asks for more of them.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
struct Pairs(Vec<u64>);
impl Pairs {
    fn sized(count:usize)->Self {Self(vec![0;count.div_ceil(32)])}
    fn get(&self,index:usize,second:bool)->bool {let bit=index*2+usize::from(second);self.0.get(bit>>6).is_some_and(|word|word>>(bit&63)&1==1)}
    /// Marks or clears a bit, and says whether that changed it.
    fn set(&mut self,index:usize,second:bool,on:bool)->bool {
        let bit=index*2+usize::from(second);
        if self.0.len()<=bit>>6 {if !on {return false;}self.0.resize((bit>>6)+1,0);}
        let word=&mut self.0[bit>>6];let before=*word;
        if on {*word|=1<<(bit&63);}else{*word&=!(1<<(bit&63));}
        *word!=before
    }
    /// The ids whose bit is marked, ascending.
    fn marked(&self,second:bool)->impl Iterator<Item=usize>+'_ {
        self.0.iter().enumerate().flat_map(move |(at,&word)|(0..32).filter(move |pair|word>>(pair*2+usize::from(second))&1==1).map(move |pair|(at<<5)+pair))
    }
}

/// What a person knows of the ground for having walked it. Nothing on it is hearsay and
/// nothing on it is forgotten: a place is on it once they have stood there or at the
/// other end of a way to it, and a way once they have stood at an end of it and seen
/// it, found it, or walked it. Whether a way was barred is as they last saw it: one that
/// has opened since is news to them until they stand before it again.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Map {
    /// By location: known to be there, and stood in. Nowhere is stood in that is not known.
    places:Pairs,
    /// By edge: on the map, and barred when last seen. No way is barred that is not on it.
    ways:Pairs,
}
impl Map {
    pub fn new(content:&Content)->Self {Self {places:Pairs::sized(content.locations.len()),ways:Pairs::sized(content.edges.len())}}
    /// Whether the map shows that a place is there: stood in, or at the far end of a way on it.
    pub fn shows(&self,place:LocationId)->bool {self.places.get(place.index(),false)}
    pub fn been(&self,place:LocationId)->bool {self.places.get(place.index(),true)}
    /// The places the map shows, ascending.
    pub fn shown(&self)->impl Iterator<Item=LocationId>+'_ {self.places.marked(false).map(|index|LocationId(u16::try_from(index).expect("a location id fits")))}
    /// The places stood in, ascending.
    pub fn places(&self)->impl Iterator<Item=LocationId>+'_ {self.places.marked(true).map(|index|LocationId(u16::try_from(index).expect("a location id fits")))}
    pub fn has_way(&self,edge:EdgeId)->bool {self.ways.get(edge.index(),false)}
    /// Whether the way is on the map and was barred when last seen.
    pub fn shut(&self,edge:EdgeId)->bool {self.ways.get(edge.index(),true)}
    /// Whether the way is on the map and was open when last seen.
    pub fn open(&self,edge:EdgeId)->bool {self.has_way(edge)&&!self.shut(edge)}
    /// The ways on the map, ascending.
    pub fn ways(&self)->impl Iterator<Item=EdgeId>+'_ {self.ways.marked(false).map(|index|EdgeId(u16::try_from(index).expect("an edge id fits")))}
    /// Marks a place as known to be there, and says whether that is new.
    pub fn show(&mut self,place:LocationId)->bool {self.places.set(place.index(),false,true)}
    /// Marks a place as stood in.
    pub fn stand_in(&mut self,place:LocationId) {self.show(place);self.places.set(place.index(),true,true);}
    /// Puts a way on the map as it was seen.
    pub fn draw(&mut self,edge:EdgeId,open:bool) {self.ways.set(edge.index(),false,true);self.ways.set(edge.index(),true,!open);}
    /// Whether the map names nothing past the pack's `places` and `ways`.
    pub fn within(&self,places:usize,ways:usize)->bool {
        self.places.marked(false).chain(self.places.marked(true)).all(|place|place<places)&&self.ways.marked(false).chain(self.ways.marked(true)).all(|way|way<ways)
            &&self.places.marked(true).all(|place|self.places.get(place,false))&&self.ways.marked(true).all(|way|self.ways.get(way,false))
    }
    pub fn backing(&self)->u64 {crate::vec_backing(&self.places.0)+crate::vec_backing(&self.ways.0)}
}


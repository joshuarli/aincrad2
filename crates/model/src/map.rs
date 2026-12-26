//! The ground a person has walked.
use a2_base::ids::*;
use a2_content::Content;
use serde::{Deserialize, Serialize};

/// Every other bit of a word, which is the ones a [`Pairs`] keeps one of its two flags in.
const EVERY_OTHER:u64=0x5555_5555_5555_5555;

/// Two bits to each id of a kind in the pack. The words are laid out for the pack when
/// the world is made, so marking a bit moves nothing; only an id the pack did not have
/// then asks for more of them.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
struct Pairs(Vec<u64>);
impl Pairs {
    fn sized(count:usize)->Self {Self(vec![0;count.div_ceil(32)])}
    #[inline] fn get(&self,index:usize,second:bool)->bool {let bit=index*2+usize::from(second);self.0.get(bit>>6).is_some_and(|word|word>>(bit&63)&1==1)}
    /// Marks or clears a bit, and says whether that changed it.
    fn set(&mut self,index:usize,second:bool,on:bool)->bool {
        let bit=index*2+usize::from(second);
        if self.0.len()<=bit>>6 {if !on {return false;}self.0.resize((bit>>6)+1,0);}
        let word=&mut self.0[bit>>6];let before=*word;
        if on {*word|=1<<(bit&63);}else{*word&=!(1<<(bit&63));}
        *word!=before
    }
    /// The ids whose bit is marked, ascending. Reads 32 ids a word and lifts out the marked
    /// ones, so a scan of a hundred floors' pack costs a word a 32 ids rather than a test of
    /// each: a decision reads the map several times, and the pack is mostly not on it.
    #[inline] fn marked(&self,second:bool)->impl Iterator<Item=usize>+'_ {
        let shift=u64::from(second);
        self.0.iter().enumerate().flat_map(move |(at,&word)|Marked {bits:(word>>shift)&EVERY_OTHER,base:at<<5})
    }
}

/// The marked ids of one word, ascending: the lowest set bit names the id, and clearing it
/// makes the next lowest the next id.
struct Marked {bits:u64,base:usize}
impl Iterator for Marked {
    type Item=usize;
    fn next(&mut self)->Option<usize> {
        let lowest=self.bits.trailing_zeros() as usize;
        if lowest>=64 {return None;}
        self.bits&=self.bits-1;
        Some(self.base+lowest/2)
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
    #[inline] pub fn shows(&self,place:LocationId)->bool {self.places.get(place.index(),false)}
    #[inline] pub fn been(&self,place:LocationId)->bool {self.places.get(place.index(),true)}
    /// The places the map shows, ascending.
    pub fn shown(&self)->impl Iterator<Item=LocationId>+'_ {self.places.marked(false).map(|index|LocationId(u16::try_from(index).expect("a location id fits")))}
    /// The places stood in, ascending.
    pub fn places(&self)->impl Iterator<Item=LocationId>+'_ {self.places.marked(true).map(|index|LocationId(u16::try_from(index).expect("a location id fits")))}
    #[inline] pub fn has_way(&self,edge:EdgeId)->bool {self.ways.get(edge.index(),false)}
    /// Whether the way is on the map and was barred when last seen.
    #[inline] pub fn shut(&self,edge:EdgeId)->bool {self.ways.get(edge.index(),true)}
    /// Whether the way is on the map and was open when last seen.
    #[inline] pub fn open(&self,edge:EdgeId)->bool {self.has_way(edge)&&!self.shut(edge)}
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_reads_back_in_id_order_however_it_was_walked() {
        let mut map=Map::default();
        for place in [LocationId(9),LocationId(2),LocationId(4),LocationId(2),LocationId(63),LocationId(64)] {map.show(place);}
        assert_eq!(map.shown().collect::<Vec<_>>(),vec![LocationId(2),LocationId(4),LocationId(9),LocationId(63),LocationId(64)]);
        map.stand_in(LocationId(4));
        assert_eq!(map.places().collect::<Vec<_>>(),vec![LocationId(4)]);
        assert!(map.shows(LocationId(4))&&map.been(LocationId(4)));
        assert!(map.shows(LocationId(2))&&!map.been(LocationId(2)));
        for edge in [EdgeId(7),EdgeId(1),EdgeId(3)] {map.draw(edge,true);}
        map.draw(EdgeId(3),false);
        assert_eq!(map.ways().collect::<Vec<_>>(),vec![EdgeId(1),EdgeId(3),EdgeId(7)]);
        assert!(map.open(EdgeId(1))&&!map.open(EdgeId(3)),"the last sight of a way wins");
        assert!(map.has_way(EdgeId(3))&&!map.has_way(EdgeId(5)));
        assert!(map.within(100,100));
    }

    #[test]
    fn restore_rejects_a_map_that_breaks_its_bits() {
        let mut map=Map::default();
        map.show(LocationId(3));map.stand_in(LocationId(5));map.draw(EdgeId(2),true);
        assert!(map.within(16,16));
        let mut past=map.clone();past.show(LocationId(20));
        assert!(!past.within(16,16),"a place past the pack is not a map");
        let mut way=map.clone();way.draw(EdgeId(20),true);
        assert!(!way.within(16,16),"a way past the pack is not a map");
        let mut unshown=map.clone();unshown.places.set(7,true,true);
        assert!(!unshown.within(16,16),"nowhere is stood in that is not known");
        let mut unmarked=map.clone();unmarked.ways.set(6,true,true);
        assert!(!unmarked.within(16,16),"no way is barred that is not on it");
    }
}

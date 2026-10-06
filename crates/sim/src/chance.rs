//! Person-bound chance, including continuation of existing multi-draw streams.

use a2_base::{Permille, ids::PlayerId, rng::{Pcg32, RngTag}};
use a2_content::{DrawKind, GoodDraw};
use crate::World;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DrawOdds { Roll(Permille), Range { lo:u32, hi:u32 } }
/// The result and the odds actually used, before any resolver interprets the draw.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Drawn { pub value:u32, pub odds:DrawOdds, pub good:GoodDraw }
impl Drawn {
    pub fn happened(self)->bool {assert!(matches!(self.odds,DrawOdds::Roll(_)),"a ranged draw has no success flag");self.value!=0}
}
/// An operation may continue a stream whose previous draws belong to the same key.
/// Keeping the generator preserves rejection draws and conditionally consumed draws.
pub struct Odds<'a> { draw:DrawOdds, continuation:Option<&'a mut ChanceStream> }
impl Odds<'_> {
    pub fn roll(odds:Permille)->Self {Self {draw:DrawOdds::Roll(odds),continuation:None}}
    pub fn range(lo:u32,hi:u32)->Self {Self {draw:DrawOdds::Range {lo,hi},continuation:None}}
}

pub(crate) struct ChanceStream { tag:RngTag, a:u64, b:u64, rng:Pcg32 }
impl ChanceStream {
    pub(crate) fn roll(&mut self,world:&World,kind:DrawKind,person:PlayerId,odds:Permille)->bool {
        world.chance(kind,person,self.a,self.b,Odds {draw:DrawOdds::Roll(odds),continuation:Some(self)}).happened()
    }
    pub(crate) fn range(&mut self,world:&World,kind:DrawKind,person:PlayerId,lo:u32,hi:u32)->u32 {
        world.chance(kind,person,self.a,self.b,Odds {draw:DrawOdds::Range {lo,hi},continuation:Some(self)}).value
    }
}
impl World {
    /// Resolves a draw with the authored stream and direction, retaining its actual odds.
    pub fn chance(&self,kind:DrawKind,person:PlayerId,a:u64,b:u64,odds:Odds<'_>)->Drawn {
        assert_eq!(self.players[person.index()].id,person,"chance names an existing person");
        let rule=self.content.chance_rule(kind);
        let mut fresh;
        let rng=match odds.continuation {
            Some(stream)=>{
                assert_eq!((stream.tag,stream.a,stream.b),(rule.tag,a,b),"chance continuation keeps its stream key");
                &mut stream.rng
            },
            None=>{fresh=crate::rng::stream(self.seed,rule.tag,a,b);&mut fresh},
        };
        let value=match odds.draw {DrawOdds::Roll(odds)=>u32::from(rng.roll(odds)),DrawOdds::Range {lo,hi}=>rng.range(lo,hi)};
        Drawn {value,odds:odds.draw,good:rule.good}
    }
    pub(crate) fn chance_stream(&self,tag:RngTag,a:u64,b:u64)->ChanceStream {
        ChanceStream {tag,a,b,rng:crate::rng::stream(self.seed,tag,a,b)}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rolls_ranges_and_continuations_equal_the_original_streams() {
        let world=World::new(&crate::tests::fixture(),crate::combat::tests::battle_pack(),723);
        for rule in &world.content.chance_rules {
            for (a,b) in [(0,0),(17,35),(u64::MAX,1<<63)] {
                let mut original=crate::rng::stream(world.seed,rule.tag,a,b);
                let mut routed=world.chance_stream(rule.tag,a,b);
                for hi in [1,3,1000,2_147_483_649,u32::MAX] {
                    assert_eq!(routed.range(&world,rule.kind,PlayerId(0),0,hi),original.range(0,hi));
                    for odds in [Permille::ZERO,Permille::new(537),Permille::ONE] {
                        assert_eq!(routed.roll(&world,rule.kind,PlayerId(0),odds),original.roll(odds));
                    }
                }
                let odds=Permille::new(615);
                let drawn=world.chance(rule.kind,PlayerId(0),a,b,Odds::roll(odds));
                assert_eq!(drawn.happened(),crate::rng::stream(world.seed,rule.tag,a,b).roll(odds));
                assert_eq!((drawn.odds,drawn.good),(DrawOdds::Roll(odds),rule.good));
            }
        }
    }
}

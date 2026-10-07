//! Person-bound chance, including continuation of existing multi-draw streams.

use a2_base::{Permille, ids::PlayerId, rng::{Pcg32, RngTag}};
use a2_content::{DrawKind, GoodDraw};
use crate::World;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DrawOdds { Roll(Permille), Range { lo:u32, hi:u32 } }
/// The result and the odds actually used, before any resolver interprets the draw.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Drawn { pub value:u32, pub odds:DrawOdds, pub good:GoodDraw, pub lean:i16 }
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
    pub(crate) fn draw(&mut self,world:&World,kind:DrawKind,person:PlayerId,draw:DrawOdds)->Drawn {world.chance(kind,person,self.a,self.b,Odds {draw,continuation:Some(self)})}

    pub(crate) fn roll(&mut self,world:&World,kind:DrawKind,person:PlayerId,odds:Permille)->bool {
        world.chance(kind,person,self.a,self.b,Odds {draw:DrawOdds::Roll(odds),continuation:Some(self)}).happened()
    }
    pub(crate) fn range(&mut self,world:&World,kind:DrawKind,person:PlayerId,lo:u32,hi:u32)->u32 {
        world.chance(kind,person,self.a,self.b,Odds {draw:DrawOdds::Range {lo,hi},continuation:Some(self)}).value
    }
}
impl World {
    pub(crate) fn chance_lean(&self,kind:DrawKind,person:PlayerId)->i32 {
        let limit=self.content.renown.karma_limit;
        if limit==0 {0} else {i32::try_from(a2_base::fixed::mul_div(i64::from(self.players[person.index()].renown.karma),i64::from(self.content.chance_rule(kind).lean),i64::from(limit))).expect("lean fits")}
    }
    pub(crate) fn chance_roll_odds(&self,kind:DrawKind,person:PlayerId,odds:Permille)->Permille {
        let direction=match self.content.chance_rule(kind).good {GoodDraw::Failure|GoodDraw::Lower=>-1,GoodDraw::Success|GoodDraw::Higher=>1,GoodDraw::Choice=>0};
        Permille::new(i32::from(odds.get())+self.chance_lean(kind,person)*direction)
    }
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
        let lean=i64::from(self.chance_lean(kind,person));
        let direction=match rule.good {GoodDraw::Failure|GoodDraw::Lower=>-1,GoodDraw::Success|GoodDraw::Higher=>1,GoodDraw::Choice=>0};
        let draw=match odds.draw {DrawOdds::Roll(odds)=>DrawOdds::Roll(self.chance_roll_odds(kind,person,odds)),range=>range};
        let value=match draw {DrawOdds::Roll(odds)=>u32::from(rng.roll(odds)),DrawOdds::Range {lo,hi}=>{
            let (value,fraction)=rng.range_with_fraction(lo,hi);
            let fractional=a2_base::fixed::mul_div(i64::from(fraction),1000,1i64<<32);
            let shifted=a2_base::fixed::mul_div(i64::from(value)*1000+fractional+i64::from(hi-lo)*lean*direction,1,1000);
            u32::try_from(shifted.clamp(i64::from(lo),i64::from(hi.saturating_sub(1)))).expect("range fits")
        }};
        Drawn {value,odds:draw,good:rule.good,lean:i16::try_from(lean*direction).expect("lean fits")}
    }
    /// Unordered choices carry local merit instead of pretending their IDs rank outcomes.
    pub(crate) fn chance_weight(&self,kind:DrawKind,person:PlayerId,weight:u32,merit:i32)->u32 {
        let limit=self.content.renown.karma_limit;if limit==0 {return weight;}
        let lean=a2_base::fixed::mul_div(i64::from(self.players[person.index()].renown.karma),i64::from(self.content.chance_rule(kind).lean),i64::from(limit));
        u32::try_from((i64::from(weight)+a2_base::fixed::mul_div(i64::from(weight),lean*i64::from(merit.clamp(-1000,1000)),1_000_000)).max(1)).expect("choice weight fits")
    }
    pub(crate) fn chance_stream(&self,tag:RngTag,a:u64,b:u64)->ChanceStream {
        ChanceStream {tag,a,b,rng:crate::rng::stream(self.seed,tag,a,b)}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn karma_shifts_small_ranges_by_probability_without_an_extra_draw() {
        let mut world=World::new(&crate::tests::fixture(),crate::combat::tests::battle_pack(),723);
        std::sync::Arc::make_mut(&mut world.content).renown.karma_limit=1000;
        world.players[0].renown.karma=1000;
        let mut baseline=0;let mut favoured=0;
        for key in 0..10_000 {
            let mut original=crate::rng::stream(world.seed,RngTag::Forage,key,0);
            let mut routed=world.chance_stream(RngTag::Forage,key,0);
            if original.range(0,3)==0 {baseline+=1;}
            if routed.range(&world,DrawKind::ForageYield,PlayerId(0),0,3)==0 {favoured+=1;}
            assert_eq!(original.range(0,1000),routed.range(&world,DrawKind::ForageKind,PlayerId(0),0,1000));
        }
        assert!((350..650).contains(&(favoured-baseline)),"the authored 50 per thousand lean shifts a cumulative boundary by five percent");
    }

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

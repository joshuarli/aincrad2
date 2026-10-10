//! How a thief weighs a person to lift from and how much to reach for.
//!
//! The weighing reads only what the thief can perceive or hold: the visible level and
//! kit of the other person, who else is standing there, and the thief's own ties and
//! purse. It never reads the other person's purse, which nobody can see; the resolver
//! checks the reach against what is really held. Decision code and the resolver call
//! the same reckoning, so the grounds a theft records are the grounds it was chosen on.
use a2_base::fixed::mul_div;
use a2_content::Content;
use a2_protocol::PerceivedPlayer;
use serde::{Deserialize,Serialize};
use crate::view::AgentView;

/// The scale of every permille term and of the neutral level edge.
const FULL:i64=1000;

/// What a thief has before them when weighing one person.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TheftSight {
    pub thief_level:u8,
    pub thief_col:u32,
    pub victim_level:u8,
    /// What a vendor pays for the weapon the person visibly carries, or 0 for none.
    pub victim_kit_price:u32,
    /// How many others, besides thief and person, are in sight.
    pub bystanders:u32,
    /// The thief's feeling and trust toward the person, each -1000..=1000; 0 for a stranger.
    pub affinity:i16,
    pub trust:i16,
}

/// The four grounds a thief may choose a person on, with the codes the chronicle records.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Ground {Resentment,Purse,Unnoticed,Alone}
impl Ground {
    pub const fn code(self)->i32 {match self {Self::Resentment=>1,Self::Purse=>2,Self::Unnoticed=>3,Self::Alone=>4}}
}

/// The terms of one weighing, kept for the reader. Permille terms run 0..=1000.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct TheftTerms {
    /// How much the thief holds against the person.
    pub resentment:u16,
    /// What the thief takes the person's purse to hold, in col.
    pub believed_purse:u32,
    /// How little the person is thought likely to notice a hand, the thief's level against theirs.
    pub unnoticed:u16,
    /// How few eyes are on the two of them.
    pub alone:u16,
    /// The believed purse as a share of the full purse, permille.
    pub purse:u16,
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Weighing {
    pub terms:TheftTerms,
    /// The weighted sum of the four terms; the higher, the likelier target.
    pub score:i64,
    /// The col the thief reaches for, before the real purse is felt.
    pub ask:u32,
}

impl Weighing {
    /// The ground that weighed most in the score. Ties go to the earlier ground; none
    /// when nothing weighed at all.
    pub fn leading_ground(&self,content:&Content)->Option<Ground> {
        let rules=&content.crime;
        let shares=[
            (Ground::Resentment,i64::from(rules.theft_weight_resentment)*i64::from(self.terms.resentment)),
            (Ground::Purse,i64::from(rules.theft_weight_purse)*i64::from(self.terms.purse)),
            (Ground::Unnoticed,i64::from(rules.theft_weight_unnoticed)*i64::from(self.terms.unnoticed)),
            (Ground::Alone,i64::from(rules.theft_weight_alone)*i64::from(self.terms.alone)),
        ];
        shares.into_iter().fold(None,|best:Option<(Ground,i64)>,(ground,share)|match best {
            Some((_,held)) if held>=share=>best,
            _=>(share>0).then_some((ground,share)),
        }).map(|(ground,_)|ground)
    }
}

/// What a thief sees of one person standing in the same place.
pub fn sight(view:&AgentView<'_>,content:&Content,other:&PerceivedPlayer)->TheftSight {
    let tie=view.relationships.with(other.player);
    TheftSight {
        thief_level:view.me.level,
        thief_col:view.me.col,
        victim_level:other.level,
        victim_kit_price:other.weapon.as_ref().map_or(0,|weapon|u32::from(content.items[weapon.kind.index()].sell_price)),
        bystanders:u32::try_from(view.here.players.iter().filter(|seen|seen.player!=other.player).count()).expect("company fits"),
        affinity:tie.as_ref().map_or(0,|tie|tie.affinity),
        trust:tie.as_ref().map_or(0,|tie|tie.trust),
    }
}

pub fn weigh(content:&Content,sight:&TheftSight)->Weighing {
    let rules=&content.crime;
    let resentment=(-i64::from(sight.affinity)).max(-i64::from(sight.trust)).clamp(0,FULL);
    let believed_purse=i64::from(sight.victim_level)*i64::from(rules.theft_purse_per_level)
        +mul_div(i64::from(sight.victim_kit_price),i64::from(rules.theft_purse_kit_share),FULL);
    let purse=if rules.theft_purse_scale==0 {0} else {mul_div(believed_purse,FULL,i64::from(rules.theft_purse_scale)).min(FULL)};
    // An equal is an even chance of being missed; each level the thief stands above
    // the person tilts it toward the thief.
    let unnoticed=(FULL/2+(i64::from(sight.thief_level)-i64::from(sight.victim_level))*i64::from(rules.theft_level_edge)).clamp(0,FULL);
    let alone=mul_div(FULL,1,1+i64::from(sight.bystanders));
    let score=i64::from(rules.theft_weight_resentment)*resentment+i64::from(rules.theft_weight_purse)*purse
        +i64::from(rules.theft_weight_unnoticed)*unnoticed+i64::from(rules.theft_weight_alone)*alone;
    // The poorer the thief, the larger the share of the purse they reach for.
    let need=if rules.theft_need_col==0 {0} else {FULL-mul_div(i64::from(sight.thief_col),FULL,i64::from(rules.theft_need_col)).min(FULL)};
    let share=i64::from(rules.theft_take_share)+mul_div(need,i64::from(rules.theft_need_share),FULL);
    let ask=mul_div(believed_purse,share,FULL).clamp(i64::from(rules.theft_col),i64::from(rules.theft_take_cap).max(i64::from(rules.theft_col)));
    Weighing {
        terms:TheftTerms {
            resentment:u16::try_from(resentment).expect("clamped term fits"),
            believed_purse:u32::try_from(believed_purse).expect("believed purse fits"),
            unnoticed:u16::try_from(unnoticed).expect("clamped term fits"),
            alone:u16::try_from(alone).expect("clamped term fits"),
            purse:u16::try_from(purse).expect("clamped term fits"),
        },
        score,
        ask:u32::try_from(ask).expect("clamped ask fits"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content()->Content {
        let mut content=Content::empty("theft");
        let rules=&mut content.crime;
        rules.theft_col=20;
        rules.theft_weight_resentment=1000;rules.theft_weight_purse=600;rules.theft_weight_unnoticed=300;rules.theft_weight_alone=400;
        rules.theft_purse_per_level=10;rules.theft_purse_kit_share=300;rules.theft_purse_scale=400;rules.theft_level_edge=100;
        rules.theft_take_share=250;rules.theft_need_share=500;rules.theft_need_col=200;rules.theft_take_cap=150;
        content
    }
    fn stranger()->TheftSight {TheftSight {thief_level:5,thief_col:300,victim_level:5,victim_kit_price:0,bystanders:0,affinity:0,trust:0}}

    #[test]
    fn a_grudge_outweighs_a_fuller_purse() {
        let content=content();
        let grudge=weigh(&content,&TheftSight {affinity:-500,..stranger()});
        let flush=weigh(&content,&TheftSight {victim_level:20,victim_kit_price:300,..stranger()});
        assert_eq!(grudge.terms.resentment,500);
        assert!(grudge.score>flush.score);
        assert_eq!(grudge.leading_ground(&content),Some(Ground::Resentment));
    }
    #[test]
    fn resentment_is_the_worse_of_dislike_and_distrust() {
        let content=content();
        assert_eq!(weigh(&content,&TheftSight {affinity:200,trust:-700,..stranger()}).terms.resentment,700);
        assert_eq!(weigh(&content,&TheftSight {affinity:900,trust:400,..stranger()}).terms.resentment,0);
    }
    #[test]
    fn company_and_a_higher_level_person_lower_the_odds_of_going_unseen() {
        let content=content();
        let alone=weigh(&content,&stranger());
        let watched=weigh(&content,&TheftSight {bystanders:3,..stranger()});
        let sharper=weigh(&content,&TheftSight {victim_level:9,..stranger()});
        assert_eq!((alone.terms.alone,watched.terms.alone),(1000,250));
        assert!(sharper.terms.unnoticed<alone.terms.unnoticed&&alone.terms.unnoticed==500);
        assert!(alone.score>watched.score&&alone.score>sharper.score);
    }
    #[test]
    fn the_believed_purse_comes_from_level_and_visible_kit() {
        let content=content();
        let plain=weigh(&content,&TheftSight {victim_level:10,..stranger()});
        let armed=weigh(&content,&TheftSight {victim_level:10,victim_kit_price:200,..stranger()});
        assert_eq!((plain.terms.believed_purse,armed.terms.believed_purse),(100,160));
        assert_eq!((plain.terms.purse,armed.terms.purse),(250,400));
    }
    #[test]
    fn a_needier_thief_reaches_for_more_and_never_beyond_the_cap_or_below_the_floor() {
        let content=content();
        let rich=weigh(&content,&TheftSight {victim_level:20,thief_col:500,..stranger()});
        let broke=weigh(&content,&TheftSight {victim_level:20,thief_col:0,..stranger()});
        assert_eq!((rich.ask,broke.ask),(50,150));
        assert_eq!(weigh(&content,&TheftSight {victim_level:1,thief_col:500,..stranger()}).ask,20,"a thin purse is still worth the floor");
        assert_eq!(weigh(&content,&TheftSight {victim_level:200,thief_col:0,..stranger()}).ask,150);
    }
    #[test]
    fn the_leading_ground_is_the_heaviest_and_none_when_nothing_weighs() {
        let mut content=content();
        let flat=TheftSight {thief_level:0,victim_level:0,..stranger()};
        let rules=&mut content.crime;rules.theft_weight_resentment=0;rules.theft_weight_purse=0;rules.theft_weight_unnoticed=400;rules.theft_weight_alone=500;
        // Going unnoticed is 500 of 1000 and being alone is 1000: 400*500 against 500*1000.
        assert_eq!(weigh(&content,&flat).leading_ground(&content),Some(Ground::Alone));
        let rules=&mut content.crime;rules.theft_weight_unnoticed=1000;rules.theft_weight_alone=500;
        assert_eq!(weigh(&content,&flat).leading_ground(&content),Some(Ground::Unnoticed),"equal weight goes to the earlier ground");
        let rules=&mut content.crime;rules.theft_weight_unnoticed=0;rules.theft_weight_alone=0;
        assert_eq!(weigh(&content,&flat).leading_ground(&content),None);
    }
}

//! Who a person is in a fight, as far as their own sheet says it: the style they fight
//! in and what they are afraid of. Everything here is read off what a person holds and
//! knows of themself, so a decision may ask it of its own view and the world of anyone.

use a2_base::fixed::Permille;
use a2_base::ids::TraitId;
use crate::{Content,LocationKind,StyleNeed,TraitAbout};

impl Content {
    /// The style a person fights in: the first, in the pack's order, whose every need
    /// they meet, as an index into `styles`. `held` is the level they hold a trait at (0
    /// for not at all), `stands` where they stand on a temperament axis, and `proficiency`
    /// how well they know the kind of weapon in hand, permille, if they have one; `slotted`
    /// is whether they have a skill in one of their slots.
    pub fn fighting_style(&self,held:impl Fn(TraitId)->u8,stands:impl Fn(TraitId)->Option<Permille>,proficiency:Option<i32>,slotted:impl Fn(a2_base::ids::SkillId)->bool)->Option<usize> {
        self.styles.iter().position(|style|style.needs.iter().all(|need|match need {
            StyleNeed::Temperament {axis,end,level}=>stands(*axis).is_some_and(|value|{let (leans,far)=self.temperament_level(value);leans==*end&&far>=*level}),
            StyleNeed::Holds {any,level}=>any.iter().any(|kind|held(*kind)>=*level),
            StyleNeed::Proficiency(least)=>proficiency.is_some_and(|known|known>=i32::from(*least)),
            StyleNeed::Slotted(skill)=>slotted(*skill),
        }))
    }

    /// How afraid a place of `kind` makes someone holding `traits`: the level of the worst
    /// fear of theirs that is of such places, 0 when none is.
    pub fn fear_of_place(&self,traits:impl Iterator<Item=(TraitId,u8)>,kind:LocationKind)->u8 {
        traits.filter(|(held,_)|matches!(&self.traits[held.index()].about,TraitAbout::Feared(feared) if feared.places.contains(&kind))).map(|(_,level)|level).max().unwrap_or(0)
    }

    /// How many levels more dangerous than it is believed to be a place of `kind` seems to
    /// someone holding `traits`.
    pub fn feared_danger(&self,traits:impl Iterator<Item=(TraitId,u8)>,kind:LocationKind)->i32 {
        i32::from(self.fear_of_place(traits,kind))*i32::from(self.fighting.feared_danger_per_level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::ScaleId;
    use crate::{FearedDef,FightingDef,ScaleDef,ScaleRung,StyleDef,TemperamentEnd,TraitDef,TraitFamily};

    const COURAGE:TraitId=TraitId(0);
    const FEINT:TraitId=TraitId(1);
    const RIPOSTE:TraitId=TraitId(2);
    const DARK:TraitId=TraitId(3);
    const HEIGHTS:TraitId=TraitId(4);

    fn content()->Content {
        let mut content=Content::empty("fighting");
        content.scales.push(ScaleDef {better: crate::ScaleBetter::Neither, id:ScaleId(0),name:"temperament-level".into(),quantity:"temperament".into(),describe:String::new(),below:String::new(),rungs:[50,150,250,350,450].into_iter().map(|at|ScaleRung {at,rank:None,word:String::new()}).collect()});
        content.traits.push(TraitDef::axis(COURAGE,"boldness"));
        for (id,name) in [(FEINT,"knack-feint"),(RIPOSTE,"knack-riposte")] {content.traits.push(TraitDef {family:TraitFamily::Knack,about:TraitAbout::Knack(name.into()),..TraitDef::axis(id,name)});}
        let fear=|id:TraitId,name:&str,places:Vec<LocationKind>|TraitDef {family:TraitFamily::Fear,about:TraitAbout::Feared(FearedDef {what:name.into(),creatures:Vec::new(),places,ground:Vec::new()}),..TraitDef::axis(id,name)};
        content.traits.push(fear(DARK,"afraid-of-the-dark",vec![LocationKind::Labyrinth,LocationKind::Boss]));
        content.traits.push(fear(HEIGHTS,"afraid-of-heights",Vec::new()));
        let style=|name:&str,needs:Vec<StyleNeed>|StyleDef {name:name.into(),fights_as:name.into(),needs,carries:Vec::new()};
        content.styles=vec![
            style("careful",vec![StyleNeed::Temperament {axis:COURAGE,end:TemperamentEnd::Low,level:2}]),
            style("fencer",vec![StyleNeed::Holds {any:vec![RIPOSTE,FEINT],level:1}]),
            style("trained-fencer",vec![StyleNeed::Holds {any:vec![FEINT],level:3},StyleNeed::Proficiency(400)]),
            style("trained",vec![StyleNeed::Proficiency(600)]),
            style("reckless",vec![StyleNeed::Temperament {axis:COURAGE,end:TemperamentEnd::High,level:4}]),
        ];
        content.fighting=FightingDef {afraid:None,feared_danger_per_level:2};
        content.resolve_runtime().unwrap();
        content
    }

    #[test]
    fn a_person_fights_in_the_first_style_whose_every_need_they_meet() {
        let content=content();
        let style=|courage:i32,held:&[(TraitId,u8)],proficiency:Option<i32>|content.fighting_style(|kind|held.iter().find(|(known,_)|*known==kind).map_or(0,|(_,level)|*level),|axis|(axis==COURAGE).then_some(Permille::new(courage)),proficiency,|_|false).map(|at|content.styles[at].name.as_str());
        assert_eq!(style(500,&[],Some(0)),None,"nobody in particular fights as anybody does");
        assert_eq!(style(350,&[],None),Some("careful"));
        assert_eq!(style(351,&[],None),None,"a lean of one level is not two");
        assert_eq!(style(100,&[(RIPOSTE,5)],Some(1000)),Some("careful"),"the earlier style wins whatever else holds");
        assert_eq!(style(500,&[(FEINT,1)],None),Some("fencer"),"any one of the traits named will do");
        assert_eq!(style(500,&[(RIPOSTE,2)],Some(900)),Some("fencer"));
        assert_eq!(style(500,&[],Some(599)),None);
        assert_eq!(style(500,&[],Some(600)),Some("trained"));
        assert_eq!(style(500,&[],None),None,"with nothing in hand there is nothing to be trained in");
        assert_eq!(style(850,&[],Some(600)),Some("trained"));
        assert_eq!(style(850,&[],Some(100)),Some("reckless"));
        assert_eq!(style(849,&[],Some(100)),None);
        // Every need of a style has to hold, not one of them.
        let both=Content {styles:content.styles[2..3].to_vec(),..content.clone()};
        let style=|held:&[(TraitId,u8)],proficiency:i32|both.fighting_style(|kind|held.iter().find(|(known,_)|*known==kind).map_or(0,|(_,level)|*level),|_|None,Some(proficiency),|_|false).is_some();
        assert_eq!((style(&[(FEINT,3)],400),style(&[(FEINT,2)],400),style(&[(FEINT,3)],399),style(&[(RIPOSTE,5)],1000)),(true,false,false,false));
    }

    #[test]
    fn a_feared_kind_of_place_seems_more_dangerous_by_the_level_of_the_worst_fear_of_it() {
        let content=content();
        let danger=|held:&[(TraitId,u8)],kind:LocationKind|content.feared_danger(held.iter().copied(),kind);
        assert_eq!(danger(&[],LocationKind::Labyrinth),0);
        assert_eq!(danger(&[(DARK,1)],LocationKind::Labyrinth),2);
        assert_eq!(danger(&[(DARK,3)],LocationKind::Boss),6);
        assert_eq!(danger(&[(DARK,3)],LocationKind::Field),0,"a fear is of the places it names");
        assert_eq!(danger(&[(HEIGHTS,5),(RIPOSTE,5)],LocationKind::Labyrinth),0,"a fear of nothing this world holds, and what is no fear, weigh nothing");
        assert_eq!(content.fear_of_place([(HEIGHTS,5),(DARK,2)].into_iter(),LocationKind::Labyrinth),2);
    }
}

//! Compile the authored causes and bounded nerve outcome tables.
use super::*;
use a2_content::stats::ModifierDef;
pub(super) const OWNS:&[&str]=&["stress-cause","nerve-entry","nerve"];
const CAUSE:&[Field]=&[req("title",T)];
const ENTRY:&[Field]=&[req("title",T),req("level",W),req("held",F),req("persistent",F),req("weight",W),req("needs",T),req("effect",T),req("mark",T),req("amount",W),req("days",W),opt("rel-rule",T),opt("fight",T),many("leans",TW)];
const RULES:&[Field]=&[req("support-fatigue",W),req("gain-share",W),many("level",&[Is::Whole,Is::Text]),many("level-effect",&[Is::Whole,Is::Text,Is::Whole]).with(&[("kind",Is::Text,false)]),req("shaken-morale",W),req("hold-odds",W),req("resolve-step",W),req("reprieve-minutes",W),req("comfort-eases",W),req("bath-share",W),req("drink-return",W),req("confide-eases",W),req("wake-cost",W),req("confide-days",W),req("trust-from",W),req("witness-strain",W),req("quiet-eases",W),req("camp-eases",W)];
pub(super) fn shape(category:&str)->Option<&'static [Field]> {match category {"stress-cause"=>Some(CAUSE),"nerve-entry"=>Some(ENTRY),"nerve"=>Some(RULES),_=>None}}
pub(super) fn compile(d:&Decl,name:&str,pack:&mut Content)->Result<()> {
    match d.source.category() {
        "stress-cause"=>pack.stress_causes.push(StressCauseDef {id:StressCauseId(d.id("stress-cause",name)?),name:name.into(),title:d.text("title")}),
        "nerve-entry"=>pack.nerve_entries.push(NerveEntryDef {persistent:d.flag("persistent"),id:NerveEntryId(d.id("nerve-entry",name)?),fight:d.opt_text("fight").map(|name|d.listed("fight nerve effect",&name,NerveFightEffect::parse)).transpose()?,name:name.into(),title:d.text("title"),level:d.whole("level")?,held:d.flag("held"),weight:d.whole("weight")?,need:d.listed("nerve requirement",&d.text("needs"),NerveNeed::parse)?,effect:d.listed("nerve effect",&d.text("effect"),NerveEffect::parse)?,mark:TraitId(d.id("trait",&d.text("mark"))?),amount:d.whole("amount")?,days:d.whole("days")?,relation:d.opt_text("rel-rule").map(|name|d.id("rel-rule",&name).map(RelRuleId)).transpose()?,leans:d.all("leans").map(|node|Ok((TraitId(d.id("trait",value(node,0))?),d.at(node,1)?))).collect::<Result<_>>()?}),
        "nerve"=>pack.nerve=NerveRules {support_fatigue:d.whole("support-fatigue")?,gain_share:{let share:u16=d.whole("gain-share")?;if share>1000 {return Err(d.source.error("gain-share must be 0..1000"));}Permille::new(i32::from(share))},levels:d.all("level").map(|node|Ok(NerveLevelDef {at:d.at(node,0)?,title:value(node,1).into(),modifiers:Vec::<ModifierDef>::new()})).collect::<Result<_>>()?,shaken_morale:d.whole("shaken-morale")?,hold_odds:d.whole("hold-odds")?,resolve_step:d.whole("resolve-step")?,reprieve_minutes:d.whole("reprieve-minutes")?,comfort_eases:d.whole("comfort-eases")?,bath_share:d.whole("bath-share")?,drink_return:d.whole("drink-return")?,confide_eases:d.whole("confide-eases")?,wake_cost:d.whole("wake-cost")?,confide_days:d.whole("confide-days")?,trust_from:d.whole("trust-from")?,witness_strain:d.whole("witness-strain")?,quiet_eases:d.whole("quiet-eases")?,camp_eases:d.whole("camp-eases")?},
        _=>unreachable!(),
    }
    if d.source.category()=="nerve" {if pack.nerve.levels.len()!=5 {return Err(d.source.error("nerve requires five levels"));}for node in d.all("level-effect") {let level:usize=d.at(node,0)?;if !(1..=5).contains(&level) {return Err(d.source.error("level effect requires 1..5"));}let stat=a2_content::stats::Stat::parse(value(node,1),|name|d.id("skill",name).ok().map(SkillId),|name|d.id("habit",name).ok().map(HabitId),|name|d.id("weapon-type",name).ok().map(WeaponTypeId),|name|d.id("pastime",name).ok().map(PastimeId),|name|d.id("stress-cause",name).ok().map(StressCauseId)).map_err(|error|d.source.error(error.to_string()))?;pack.nerve.levels[level-1].modifiers.push(ModifierDef {stat,kind:match node.prop("kind").and_then(|value|value.as_string()) {Some("flat")=>a2_content::stats::ModifierKind::Flat,None|Some("scale")=>a2_content::stats::ModifierKind::Scale,Some(_)=>return Err(d.source.error("level effect kind must be flat or scale"))},amount:d.at(node,2)?,per_level:false});}}
    Ok(())
}
pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    let Some(source)=nodes.iter().find(|node|node.category()=="nerve") else {return Ok(());};
    if pack.nerve.levels.len()!=5||pack.nerve.levels.first().is_some_and(|row|row.at==0)||pack.nerve.levels.windows(2).any(|pair|pair[0].at>=pair[1].at)||pack.nerve.levels.last().is_some_and(|row|row.at>100) {return Err(source.error("nerve requires five ascending thresholds within 1..100"));}
    if pack.nerve.shaken_morale>1000||pack.nerve.hold_odds>1000||pack.nerve.bath_share>1000||pack.nerve.drink_return>1000||pack.nerve.trust_from>1000 {return Err(source.error("nerve chances, shares and trust stay within 0..1000"));}
    for name in a2_content::stats::StressCauseName::ALL {if !pack.stress_causes.iter().any(|row|row.name==name.name()) {return Err(source.error(format!("missing stress cause {}",name.name())));}}
    for level in &pack.nerve.levels {for modifier in &level.modifiers {if i32::from(modifier.amount).abs()>1000||matches!(modifier.stat,a2_content::stats::Stat::Fight(_))&&modifier.kind!=a2_content::stats::ModifierKind::Flat||modifier.stat==a2_content::stats::Stat::Steadiness {return Err(source.error("standing nerve effects must be bounded and cannot shift their own thresholds"));}}}
    for level in 1..=5 {for held in [false,true] {if !pack.nerve_entries.iter().any(|row|row.level==level&&row.held==held&&row.need==NerveNeed::Any&&row.effect!=NerveEffect::Fear&&row.weight>0) {return Err(source.error("each nerve level requires an unconditional break and hold"));}}}
    for level in 1..=5 {if !pack.nerve_entries.iter().any(|row|row.level==level&&!row.held&&row.need==NerveNeed::Any&&row.fight.is_some()) {return Err(source.error("each nerve level requires an unconditional fight break"));}}
    for row in &pack.nerve_entries {if row.held&&row.fight.is_some() {return Err(source.error("holding has no fight break effect"));}if matches!(row.effect,NerveEffect::Drink|NerveEffect::Gamble)&&row.amount>1000 {return Err(source.error("purse shares stay within 0..1000"));}if matches!(row.effect,NerveEffect::Snap|NerveEffect::Quarrel|NerveEffect::Accuse|NerveEffect::Cling)&&row.relation.is_none() {return Err(source.error("relational nerve effects require a rel-rule"));}if !(1..=5).contains(&row.level)||row.weight==0||row.held!=(row.effect==NerveEffect::Hold) {return Err(source.error("nerve entries need a level, positive weight, and matching held effect"));}}
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::tests::Fixture;
    #[test]
    fn general_gain_share_is_required_and_bounded() {
        let fixture=Fixture::new();let file=fixture.dir.join("rules/world/nerve.kdl");
        let source=std::fs::read_to_string(&file).unwrap();
        assert_eq!(crate::compile(&fixture.dir).unwrap().nerve.gain_share.get(),500);
        for value in [0,1000] {
            std::fs::write(&file,source.replace("gain-share 500",&format!("gain-share {value}"))).unwrap();
            assert_eq!(crate::compile(&fixture.dir).unwrap().nerve.gain_share.get(),value);
        }
        for value in [-1,1001] {
            std::fs::write(&file,source.replace("gain-share 500",&format!("gain-share {value}"))).unwrap();
            assert!(crate::compile(&fixture.dir).is_err());
        }
        std::fs::write(&file,source.replace("    gain-share 500\n","")).unwrap();
        assert!(crate::compile(&fixture.dir).is_err());
    }
}

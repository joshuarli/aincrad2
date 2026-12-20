//! Who a player asks to be, in the pack's own words and within the points everyone is made from.
use std::collections::BTreeMap;
use serde::{Deserialize,Serialize};
use a2_content::{Content,TraitDef,TraitFamily,sheet::Sheet};

/// A character sheet by name. Traits are the levels held, beyond or in place of what the background brings.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case",deny_unknown_fields)]
pub struct Birth {pub background:String,pub age:u8,pub comfort_food:String,#[serde(default)] pub traits:BTreeMap<String,u8>}

/// What a sheet may be made of. A trait's costs are for holding it at each level from 1 to 5; a flaw gives points back.
#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="kebab-case")]
pub struct Makings {pub budget:u8,pub most_given_back:i32,pub backgrounds:Vec<Background>,pub comfort_foods:Vec<String>,pub traits:Vec<Trait>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="kebab-case")]
pub struct Background {pub name:String,pub youngest:u8,pub oldest:u8,pub cost:i32,pub brings:BTreeMap<String,u8>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="kebab-case")]
pub struct Trait {pub name:String,#[serde(serialize_with="family_name")] pub family:TraitFamily,pub about:String,pub costs:[i32;5],pub opposite:Option<String>}

fn family_name<S:serde::Serializer>(family:&TraitFamily,to:S)->Result<S::Ok,S::Error> {to.serialize_str(family.name())}
/// Whether points can buy a trait or be had back for it. Temperament and natures are dealt, and the rest is earned.
fn chosen(definition:&TraitDef)->bool {
    definition.weight!=0&&matches!(definition.family,TraitFamily::Gift|TraitFamily::Aptitude|TraitFamily::Knack|TraitFamily::Appetite|TraitFamily::Keeping|TraitFamily::Flaw|TraitFamily::Fear)
}
pub fn makings(content:&Content)->Makings {
    let name=|kind:a2_base::ids::TraitId|content.traits[kind.index()].name.clone();let budget=content.population.sheet_budget;
    Makings {budget,most_given_back:a2_content::sheet::refund_cap(content,budget),comfort_foods:content.comfort_foods.clone(),
        backgrounds:content.backgrounds.iter().map(|held|Background {name:held.name.clone(),youngest:held.age_min,oldest:held.age_max,cost:i32::from(held.cost),brings:held.grants.iter().map(|(kind,level)|(name(*kind),*level)).collect()}).collect(),
        traits:content.traits.iter().filter(|held|chosen(held)).map(|held|Trait {name:held.name.clone(),family:held.family,about:held.describe.clone(),costs:[1,2,3,4,5].map(|level|held.cost(level)),opposite:held.opposite.map(name)}).collect()}
}
impl Birth {
    /// The sheet this names, held to the rules and the budget of a dealt one.
    pub fn sheet(&self,content:&Content)->Result<Sheet,String> {
        let background=content.backgrounds.iter().find(|held|held.name==self.background).ok_or_else(||format!("there is no background {}",self.background))?;
        let food=content.comfort_foods.iter().position(|held|*held==self.comfort_food).ok_or_else(||format!("there is no dish {}",self.comfort_food))?;
        let mut sheet=Sheet {background:background.id,age:self.age,comfort_food:a2_base::ids::ComfortFoodId(u16::try_from(food).expect("dishes fit")),budget:content.population.sheet_budget,traits:Vec::new()};
        for &(kind,level) in &background.grants {sheet.hold(kind,level);}
        for (name,level) in &self.traits {
            let held=content.traits.iter().find(|held|held.name==*name).ok_or_else(||format!("there is no trait {name}"))?;
            if !chosen(held) {return Err(format!("{name} is dealt or earned, not chosen"));}
            sheet.hold(held.id,*level);
        }
        a2_content::sheet::validate(content,&sheet)?;Ok(sheet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::PlayerId;

    #[test]
    fn a_chosen_person_is_held_to_what_everyone_is_made_from() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content=a2_cardinal::compile(&root).unwrap();
        let dealt=a2_sim::sheet::generate(&content,7,PlayerId(3));
        let innate=|kind:a2_base::ids::TraitId|content.traits[kind.index()].family==TraitFamily::Innate;
        let birth=Birth {background:content.backgrounds[dealt.background.index()].name.clone(),age:dealt.age,comfort_food:content.comfort_foods[dealt.comfort_food.index()].clone(),
            traits:dealt.traits.iter().filter(|(kind,_)|!innate(*kind)).map(|(kind,level)|(content.traits[kind.index()].name.clone(),*level)).collect()};
        let sheet=birth.sheet(&content).unwrap();
        assert_eq!(sheet.traits,dealt.traits.iter().copied().filter(|(kind,_)|!innate(*kind)).collect::<Vec<_>>(),"a dealt sheet can be written by name");
        let refused=|change:&dyn Fn(&mut Birth)|{let mut other=birth.clone();change(&mut other);other.sheet(&content).expect_err("refused")};
        assert!(refused(&|birth|birth.age=200).contains("age"));
        assert!(refused(&|birth|birth.background="king".into()).contains("no background king"));
        assert!(refused(&|birth|{birth.traits.insert("evil".into(),1);}).contains("not chosen"));
        assert!(refused(&|birth|birth.traits.clear()).contains("budget"),"points are spent out, as a dealt sheet's are");
        let makings=makings(&content);
        assert_eq!(makings.budget,content.population.sheet_budget);
        assert!(makings.traits.iter().all(|held|held.name!="evil")&&birth.traits.keys().all(|held|makings.traits.iter().any(|known|known.name==*held)));
    }
}

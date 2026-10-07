//! A person's character sheet: who they were outside and what they are made of, bought
//! from a budget of points, and what any sheet is held to, whether it was dealt in a
//! world or written in a pack.

use a2_base::ids::*;
use a2_base::fixed::mul_div;
use serde::{Deserialize,Serialize};
use crate::{Content,TraitFamily};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Sheet {
    pub background:BackgroundId, pub age:u8, pub comfort_food:ComfortFoodId,
    /// The points the sheet was built from. What it holds costs exactly this.
    pub budget:u8,
    /// Every trait held that is not a temperament axis, at its level 1..=5, ascending by trait.
    pub traits:Vec<(TraitId,u8)>,
}

impl Sheet {
    /// The level `kind` is held at; 0 is not holding it.
    pub fn level(&self,kind:TraitId)->u8 {self.traits.binary_search_by_key(&kind,|held|held.0).map_or(0,|at|self.traits[at].1)}
    /// Holds `kind` at `level`, in place of whatever level it was held at.
    pub fn hold(&mut self,kind:TraitId,level:u8) {
        match self.traits.binary_search_by_key(&kind,|held|held.0) {Ok(at)=>self.traits[at].1=level,Err(at)=>self.traits.insert(at,(kind,level))}
    }
}

/// The level of `kind` the sheet's background comes with, which is free.
fn granted(content:&Content,sheet:&Sheet,kind:TraitId)->u8 {
    content.backgrounds[sheet.background.index()].grants.iter().find(|(given,_)|*given==kind).map_or(0,|(_,level)|*level)
}
/// What each held trait costs beyond what the background gave of it; negative for a flaw.
fn prices<'a>(content:&'a Content,sheet:&'a Sheet)->impl Iterator<Item=i32>+'a {
    sheet.traits.iter().map(|&(kind,level)|{let def=&content.traits[kind.index()];def.cost(level)-def.cost(granted(content,sheet,kind).min(level))})
}
/// The points a sheet spends: its background, and every trait it holds above what the
/// background came with, flaws counting against the rest.
pub fn cost(content:&Content,sheet:&Sheet)->i32 {i32::from(content.backgrounds[sheet.background.index()].cost)+prices(content,sheet).sum::<i32>()}
/// The points a sheet's flaws and fears give back.
pub fn refund(content:&Content,sheet:&Sheet)->i32 {-prices(content,sheet).filter(|price|*price<0).sum::<i32>()}
/// The most a sheet built from `budget` may be given back.
pub fn refund_cap(content:&Content,budget:u8)->i32 {i32::try_from(mul_div(i64::from(budget),i64::from(content.population.refund_cap),1000)).expect("a share of a budget fits")}

/// Whether a sheet is one a person may have, however it was come by: dealt, or authored.
pub fn validate(content:&Content,sheet:&Sheet)->Result<(),String> {
    let background=content.backgrounds.get(sheet.background.index()).ok_or("sheet names no background of the pack")?;
    if !(background.age_min..=background.age_max).contains(&sheet.age) {return Err("sheet age is outside its background's".into());}
    // A dealt sheet takes one of its background's dishes; a written one may name its own.
    if sheet.comfort_food.index()>=content.comfort_foods.len() {return Err("sheet comfort food is no dish of the pack".into());}
    if sheet.traits.windows(2).any(|pair|pair[0].0>=pair[1].0) {return Err("sheet traits are not in ascending order".into());}
    if sheet.traits.iter().any(|&(kind,level)|!(1..=5).contains(&level)||content.traits.get(kind.index()).is_none_or(|def|def.family==TraitFamily::Temperament)) {return Err("sheet holds something that is no trait at a level from 1 to 5".into());}
    if sheet.traits.iter().any(|&(kind,level)|content.traits[kind.index()].family==TraitFamily::Innate&&level!=1) {return Err("an innate nature is present at level one or absent".into());}
    if sheet.traits.iter().any(|(kind,_)|content.traits[kind.index()].opposite.is_some_and(|opposite|sheet.level(opposite)>0)) {return Err("sheet holds a trait and its opposite".into());}
    if sheet.traits.iter().filter(|(kind,_)|content.traits[kind.index()].family==TraitFamily::Knack).count()>1 {return Err("sheet holds more than one knack".into());}
    if background.grants.iter().any(|&(kind,level)|sheet.level(kind)<level) {return Err("sheet lacks what its background comes with".into());}
    let spent=cost(content,sheet);
    if spent!=i32::from(sheet.budget) {return Err(format!("sheet costs {spent} of a budget of {}",sheet.budget));}
    if refund(content,sheet)>refund_cap(content,sheet.budget) {return Err("sheet is given back more than its budget allows".into());}
    Ok(())
}

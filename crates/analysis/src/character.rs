//! Who a person is, in the words the pack has for it: the life they had outside, where
//! they stand on each temperament axis, and what their sheet holds at which level. The
//! report, the text client and a life story all say it through here, so they say it alike.
//!
//! A temperament axis reads as the word for how far it leans and has no word in the
//! middle; anything else a person holds reads as its word and its level, `Hardy II`.

use a2_base::Permille;
use a2_base::ids::{BackgroundId,TraitId};
use a2_content::{BackgroundDef,Content,TemperamentEnd,TraitDef,TraitFamily};
use crate::scales::numeral;

/// A first line with an age said in it. The line is written for an age said with a
/// consonant first; one said with a vowel first, which `first` decides, takes "an".
fn aged(line:&str,first:u8,said:&str)->String {
    let line=if matches!(first,8|11|18|80..=89) {
        let rest=line.strip_prefix("a {age}").map_or_else(||line.to_owned(),|rest|format!("an {{age}}{rest}"));
        rest.replace(" a {age}"," an {age}")
    } else {line.to_owned()};
    line.replace("{age}",said)
}
/// A background's first line with the age in it: "a 17-year-old high-school student …".
pub fn first_line(content:&Content,background:BackgroundId,age:u8)->String {aged(&content.backgrounds[background.index()].first_line,age,&age.to_string())}
/// A background's first line as it reads of everyone who had that life: "a 15-to-18-year-old …".
pub fn first_line_of_all(def:&BackgroundDef)->String {
    aged(&def.first_line,def.age_min,&if def.age_min==def.age_max {def.age_min.to_string()} else {format!("{}-to-{}",def.age_min,def.age_max)})
}

/// The word for where `value` stands on a temperament axis and how far along it that is,
/// 1 to 5. Nothing is said of a value in the middle band.
pub fn temperament_word(content:&Content,axis:TraitId,value:Permille)->Option<(&str,u8)> {
    let (end,level)=content.temperament_level(value);
    content.traits[axis.index()].word(end,level).map(|word|(word,level))
}

/// What holding `def` at `level` is called. A trait that names no levels goes by its title.
pub fn word(def:&TraitDef,level:u8)->&str {def.word(TemperamentEnd::High,level).unwrap_or(&def.title)}

/// A held trait as a sheet lists it: `Hardy II`.
pub fn held(content:&Content,kind:TraitId,level:u8)->String {format!("{} {}",word(&content.traits[kind.index()],level),numeral(level))}

/// What a sheet holds, as a reader meets it: each family it holds any of, in the order
/// the families are defined, and within one the traits in the order of the pack.
pub fn by_family(content:&Content,traits:&[(TraitId,u8)])->Vec<(TraitFamily,Vec<(TraitId,u8)>)> {
    TraitFamily::ALL.iter().filter_map(|&family|{
        let of:Vec<(TraitId,u8)>=traits.iter().copied().filter(|(kind,_)|content.traits[kind.index()].family==family).collect();
        (!of.is_empty()).then_some((family,of))
    }).collect()
}

/// What a family of traits is called: one of them, and the heading over several. The
/// families are a closed set the rules define, so their words are written here and not in a pack.
pub fn family_words(family:TraitFamily)->(&'static str,&'static str) {
    match family {
        TraitFamily::Temperament=>("Temperament","Temperament"),TraitFamily::Gift=>("Gift","Gifts"),TraitFamily::Flaw=>("Flaw","Flaws"),TraitFamily::Fear=>("Fear","Fears"),
        TraitFamily::Aptitude=>("Aptitude","Aptitudes"),TraitFamily::Knack=>("Knack","Knacks"),TraitFamily::Appetite=>("Appetite","Appetite"),TraitFamily::Keeping=>("Keeping","Keeping"),
        TraitFamily::Lifestyle=>("Lifestyle","Lifestyle"),TraitFamily::Innate=>("Innate","Innate"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shipped_person_reads_as_the_packs_words_for_them() {
        let content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        let named=|name:&str|content.traits.iter().find(|def|def.name==name).unwrap().id;
        let axis=&content.traits[named("boldness").index()];
        assert_eq!(temperament_word(&content,axis.id,Permille::new(500)),None,"the middle of an axis has no word");
        assert_eq!(temperament_word(&content,axis.id,Permille::new(770)),Some((axis.levels[2].as_str(),3)));
        assert_eq!(temperament_word(&content,axis.id,Permille::new(120)),Some((axis.low[3].as_str(),4)));
        assert_eq!(held(&content,named("hardy"),2),"Hardy II");
        let background=content.backgrounds.iter().find(|def|def.name=="high-schooler").unwrap();
        let line=first_line(&content,background.id,17);
        assert!(line.starts_with("a 17-year-old ")&&!line.contains('{'),"{line}");
        assert!(first_line(&content,background.id,18).starts_with("an 18-year-old ")&&first_line_of_all(background).starts_with(&format!("a {}-to-{}-year-old ",background.age_min,background.age_max)));
        assert_eq!((aged("once a {age}-year-old, now a {age}-year-old",80,"80"),aged("a {age}-year-old",8,"8-to-9"),aged("a {age}-year-old",81,"81")),("once an 80-year-old, now an 80-year-old".to_owned(),"an 8-to-9-year-old".to_owned(),"an 81-year-old".to_owned()));
        // A sheet is ascending by trait; it is read family by family.
        let mut sheet=vec![(named("aptitude-sword"),1),(named("afraid-of-insects"),1),(named("hardy"),2),(named("quick-study"),1)];sheet.sort();
        let read=by_family(&content,&sheet);
        assert_eq!(read.iter().map(|(family,held)|(family_words(*family).1,held.len())).collect::<Vec<_>>(),[("Gifts",2),("Fears",1),("Aptitudes",1)]);
        assert_eq!(read[0].1,[(named("quick-study"),1),(named("hardy"),2)]);
    }
}

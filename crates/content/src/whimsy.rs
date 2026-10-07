//! Small authored discoveries and the breadth of an ordinary life.
use a2_base::{Weather, ids::*};
use serde::{Deserialize, Serialize};
spelled!(MomentOccasion { Walk => "walk", Forage => "forage", Fish => "fish", Vista => "vista", Evening => "evening" });
spelled!(Inspiration { Wonder => "wonder", Stillness => "stillness", Delight => "delight", Appetite => "appetite", Craft => "craft", Resolve => "resolve" });
spelled!(JournalDomain { Moment => "moment", Dish => "dish", Fish => "fish", Plant => "plant", Place => "place", Song => "song", Keepsake => "keepsake" });
spelled!(Way { Cultured => "cultured", Naturalist => "naturalist", Gourmand => "gourmand", Rambler => "rambler", Collector => "collector" });
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct MomentDef {
    pub id:MomentId, pub name:String, pub title:String, pub describe:String,
    pub location:LocationId, pub occasion:MomentOccasion, pub flavour:Inspiration,
    pub condition:ConditionId, pub weather:Option<Weather>, pub hours:(u8,u8), pub days:(u16,u16),
    pub song:bool, pub notice:u16, pub temperament:Option<(TraitId,u16)>, pub keepsake:Option<ItemKindId>,
}
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WayDef { pub way:Way, pub trait_kind:TraitId, pub first:u16, pub step:u16, pub fade_days:u16 }
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct WhimsyDef { pub notice:u16, pub chance:u16, pub echo_chance:u16, pub cooldown_minutes:u16, pub first_grade:u8, pub picnic_grade:u8, pub echo_grade:u8, pub keepsake_comfort:u16 }

spelled!(SmallRuleKind { FillsMore => "fills-more", NoKitchen => "no-kitchen", SoundSleep => "sound-sleep", EndsHangover => "ends-hangover", GivesLight => "gives-light", SteadiesNerve => "steadies-nerve", LiftsTable => "lifts-table", GradeGentler => "grade-gentler", Warms => "warms", Wakes => "wakes", EasesHomesick => "eases-homesick", SettlesStomach => "settles-stomach", SharpensNotice => "sharpens-notice", LoosensTongue => "loosens-tongue", KeepsWalking => "keeps-walking" });
spelled!(AfterWeather { Rain => "rain", Fog => "fog", Snow => "snow", Heat => "heat", Storm => "storm" });
spelled!(CreatureResponse { LeavesFight => "leaves-fight", StopsToEat => "stops-to-eat", DrivenOff => "driven-off", Enraged => "enraged" });
/// One authored effect, shared by a raw find and any fare that features it.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ItemRuleDef { pub item:ItemKindId, pub kind:SmallRuleKind, pub amount:u16, pub condition:Option<ConditionId> }
/// The double is a real ingredient. Skill distinguishes it before picking; its harm
/// follows its own item identity through the pantry, trade and cooking.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LookAlikeDef { pub item:ItemKindId, pub difficulty:u16, pub chance:u16, pub harm:Option<ConditionId>, pub cooked_as:ItemKindId, pub trained:String }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FindDef { pub item:ItemKindId, pub location:LocationId, pub weather:Option<Weather>, pub after:Option<AfterWeather>, pub hours:(u8,u8), pub lookalike:Option<LookAlikeDef> }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CreatureTasteDef { pub monster:MonsterId, pub loves:ItemKindId, pub loved_response:CreatureResponse, pub hates:ItemKindId, pub hated_response:CreatureResponse, pub note:String }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct GiftRule { pub item:ItemKindId, pub welcomes:Vec<(TraitId,u16)>, pub slights:Vec<(TraitId,u16)> }
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct CountrysideDef { pub finds:Vec<FindDef>, pub rules:Vec<ItemRuleDef>, pub tastes:Vec<CreatureTasteDef>, pub gifts:Vec<GiftRule> }
impl crate::Content {
    pub fn small_rule(&self,item:ItemKindId)->Option<&ItemRuleDef> {self.countryside.rules.iter().find(|rule|rule.item==item)}
    /// Validated both on compilation and pack loading, so malformed packs cannot
    /// smuggle a missing item or a second rule into a resolver.
    pub fn validate_countryside(&self)->Result<(),String> {
        if !self.countryside.rules.is_empty()&&self.fare.is_none() {return Err("countryside foods require fare rules".into());}
        for rule in &self.countryside.rules {let required=match rule.kind {SmallRuleKind::EndsHangover=>Some("hungover"),SmallRuleKind::SettlesStomach=>Some("food-poisoned"),_=>None};if required.is_some_and(|name|!self.conditions.iter().any(|condition|condition.name==name)) {return Err("countryside remedy requires its named condition".into());}}
        let mut items=std::collections::BTreeSet::new();
        for rule in &self.countryside.rules {
            if rule.item.index()>=self.items.len()||!items.insert(rule.item)||rule.condition.is_some_and(|kind|kind.index()>=self.conditions.len()) {return Err("invalid or duplicate countryside item rule".into());}
            use SmallRuleKind::*;
            let valid=match rule.kind {FillsMore=>(2..=3).contains(&rule.amount),GivesLight=>(30..=120).contains(&rule.amount),Warms|SharpensNotice|KeepsWalking=>(120..=360).contains(&rule.amount),Wakes=>(120..=240).contains(&rule.amount),_=>rule.amount==0};
            let conditioned=matches!(rule.kind,SoundSleep|GivesLight|SteadiesNerve|LiftsTable|Warms|Wakes|SharpensNotice|KeepsWalking);
            if !valid||conditioned!=rule.condition.is_some() {return Err("invalid countryside rule amount or condition".into());}
        }
        let mut finds=std::collections::BTreeSet::new();
        let mut doubles=std::collections::BTreeSet::new();
        for find in &self.countryside.finds {
            if find.location.index()>=self.locations.len()||!finds.insert(find.item)||!items.contains(&find.item)||self.ingredients.iter().find(|raw|raw.item==find.item).is_none_or(|raw|raw.from!=crate::Origin::Forage(find.location))||find.hours.0>=24||find.hours.1>=24 {return Err("invalid countryside find origin or hours".into());}
            if let Some(double)=&find.lookalike {if double.item.index()>=self.items.len()||double.item==find.item||!doubles.insert(double.item)||double.difficulty>1000||double.chance>1000||double.harm.is_some_and(|kind|kind.index()>=self.conditions.len())||double.trained.trim().is_empty()||self.ingredients.iter().find(|raw|raw.item==double.item).is_none_or(|raw|raw.from!=crate::Origin::Forage(find.location)) {return Err("invalid countryside look-alike".into());}}
        }
        for find in &self.countryside.finds {if let Some(double)=&find.lookalike {let dish=double.cooked_as;if self.items.get(dish.index()).is_none_or(|item|item.kind!=crate::ItemKind::Food)||!self.recipes.iter().any(|recipe|recipe.makes==crate::Made::Item(dish)&&recipe.ingredients.iter().any(|(need,_)|*need==crate::IngredientNeed::Item(double.item))) {return Err("a cooked double needs a dish recipe using the actual double".into());}}}
        if finds.iter().any(|item|doubles.contains(item)) {return Err("a look-alike cannot also be a true find".into());}
        let mut creatures=std::collections::BTreeSet::new();
        for taste in &self.countryside.tastes {
            if taste.monster.index()>=self.monsters.len()||taste.loves.index()>=self.items.len()||taste.hates.index()>=self.items.len()||taste.loves==taste.hates||!creatures.insert(taste.monster)||!matches!(taste.loved_response,CreatureResponse::LeavesFight|CreatureResponse::StopsToEat)||!matches!(taste.hated_response,CreatureResponse::DrivenOff|CreatureResponse::Enraged) {return Err("invalid creature taste".into());}
        }
        let mut gifts=std::collections::BTreeSet::new();
        for gift in &self.countryside.gifts {if gift.item.index()>=self.items.len()||!gifts.insert(gift.item)||gift.welcomes.iter().chain(&gift.slights).any(|(axis,at)|axis.index()>=self.traits.len()||*at>1000||self.traits[axis.index()].family!=crate::TraitFamily::Temperament) {return Err("invalid countryside gift rule".into());}}
        Ok(())
    }
}

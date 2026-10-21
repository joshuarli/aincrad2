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
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LookAlikeOutcome { CookedDish { item:ItemKindId }, Poisonous }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LookAlikeDef { pub item:ItemKindId, pub difficulty:u16, pub chance:u16, pub harm:ConditionId, pub outcome:LookAlikeOutcome, pub trained:String }
impl LookAlikeDef {
    pub const fn cooked_dish(&self)->Option<ItemKindId> {match self.outcome {LookAlikeOutcome::CookedDish {item}=>Some(item),LookAlikeOutcome::Poisonous=>None}}
}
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
        let garden_double_at=|item,location|self.garden.plots.iter().any(|plot|plot.location==location)&&self.garden.crops.iter().any(|crop|crop.stray.as_ref().is_some_and(|stray|stray.item==item));
        let garden_pair_at=|item,double,location|self.garden.plots.iter().any(|plot|plot.location==location)&&self.garden.crops.iter().any(|crop|crop.item==item&&crop.stray.as_ref().is_some_and(|stray|stray.item==double));
        for find in &self.countryside.finds {
            let source=self.ingredients.iter().find(|raw|raw.item==find.item).map(|raw|raw.from);
            let origin=match source {
                Some(crate::Origin::Forage(location))=>location==find.location&&items.contains(&find.item),
                Some(crate::Origin::Garden)=>find.lookalike.as_ref().is_some_and(|double|garden_pair_at(find.item,double.item,find.location)),
                _=>false,
            };
            if find.location.index()>=self.locations.len()||find.item.index()>=self.items.len()||!finds.insert(find.item)||!origin||find.hours.0>=24||find.hours.1>=24 {return Err("invalid countryside find origin or hours".into());}
            if let Some(double)=&find.lookalike {
                let source=self.ingredients.iter().find(|raw|raw.item==double.item).map(|raw|raw.from);
                let origin=match source {Some(crate::Origin::Forage(location))=>location==find.location,Some(crate::Origin::Garden)=>garden_double_at(double.item,find.location),_=>false};
                if double.item.index()>=self.items.len()||double.item==find.item||!doubles.insert(double.item)||double.difficulty>1000||double.chance>1000||double.harm.index()>=self.conditions.len()||double.trained.trim().is_empty()||!origin {return Err("invalid countryside look-alike".into());}
            }
        }
        let poisonous_doubles:std::collections::BTreeSet<_>=self.countryside.finds.iter().filter_map(|find|find.lookalike.as_ref()).filter(|double|matches!(double.outcome,LookAlikeOutcome::Poisonous)).map(|double|double.item).collect();
        for ingredient in &self.ingredients {
            if ingredient.group.is_none()&&!poisonous_doubles.contains(&ingredient.item) {return Err("a non-food ingredient must be a poisonous look-alike".into());}
            if ingredient.group.is_some()&&poisonous_doubles.contains(&ingredient.item) {return Err("a poisonous look-alike must not have a food group".into());}
        }
        for find in &self.countryside.finds {if let Some(double)=&find.lookalike {match double.outcome {
            LookAlikeOutcome::CookedDish {item:dish}=>if self.items.get(dish.index()).is_none_or(|item|item.kind!=crate::ItemKind::Food)||!self.recipes.iter().any(|recipe|recipe.makes==crate::Made::Item(dish)&&recipe.ingredients.iter().any(|(need,_)|*need==crate::IngredientNeed::Item(double.item))) {return Err("a cooked double needs a dish recipe using the actual double".into());},
            LookAlikeOutcome::Poisonous=>if self.recipes.iter().any(|recipe|self.made_to_swallow(recipe.id)&&recipe.ingredients.iter().any(|(need,_)|match need {
                crate::IngredientNeed::Item(item)=>*item==double.item,
                crate::IngredientNeed::AnyOf(group)=>self.ingredients.iter().any(|ingredient|ingredient.item==double.item&&ingredient.group==Some(*group)),
            })) {return Err("a poisonous look-alike cannot be used in a food or drink recipe".into());},
        }}}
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

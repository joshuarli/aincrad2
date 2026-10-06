//! Small authored discoveries and the breadth of an ordinary life.
use a2_base::{Weather, ids::*};
use serde::{Deserialize, Serialize};
spelled!(MomentOccasion { Walk => "walk", Forage => "forage", Fish => "fish", Vista => "vista", Evening => "evening" });
spelled!(Inspiration { Wonder => "wonder", Stillness => "stillness", Delight => "delight" });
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
pub struct WhimsyDef { pub notice:u16, pub chance:u16, pub echo_chance:u16, pub cooldown_minutes:u16, pub first_grade:u8, pub echo_grade:u8, pub keepsake_comfort:u16 }

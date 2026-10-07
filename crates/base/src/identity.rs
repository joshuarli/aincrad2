//! Identity shared by content, controllers and the simulation.

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
#[repr(u8)]
pub enum Gender { Man, Woman }

impl Gender {
    pub fn name(self)->&'static str {match self {Self::Man=>"man",Self::Woman=>"woman"}}
    pub fn parse(name:&str)->Option<Self> {match name {"man"=>Some(Self::Man),"woman"=>Some(Self::Woman),_=>None}}
}

//! Authored terms for persistent travelling bands.
use serde::{Deserialize,Serialize};
use a2_base::ids::GroupNameId;
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct BandRules {
    pub loot:a2_base::GroupLoot, pub names:Vec<String>,
    /// Phrases that set apart bands drawn to the same name ("of the Old Bridge").
    pub epithets:Vec<String>,
    pub dues:u8, pub store_places:u16,
    pub invitation_affinity:i16, pub leave_affinity:i16, pub reserve_col:u32,
}
impl BandRules {
    /// The name a band goes by. A band is the `serial`th to take its bank name: the first
    /// bears the name alone, each later one adds an epithet, and once the epithets are used
    /// up the name is told with a number. Distinct (name, serial) pairs give distinct titles.
    /// Which epithet a name starts with is offset by the name, so the bands that come second
    /// to each name do not all share one epithet.
    pub fn title(&self,name:GroupNameId,serial:u32)->String {
        let base=&self.names[name.index()];
        let Some(later)=serial.checked_sub(1) else {return base.clone();};
        let bank=u32::try_from(self.epithets.len()).expect("epithet bank fits");
        if bank==0 {return format!("{base} {}",u64::from(serial)+1);}
        let epithet=&self.epithets[usize::try_from((u64::from(later)+u64::from(name.0)*7)%u64::from(bank)).expect("epithet index fits")];
        match later/bank {0=>format!("{base} {epithet}"),round=>format!("{base} {epithet} {}",round+1)}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn rules(names:&[&str],epithets:&[&str])->BandRules {BandRules {names:names.iter().map(|name|(*name).to_owned()).collect(),epithets:epithets.iter().map(|epithet|(*epithet).to_owned()).collect(),..Default::default()}}
    #[test]
    fn every_serial_of_every_name_has_its_own_title() {
        for rules in [rules(&["Lantern Company","Long Road"],&["of the Mill","of the Well","of the Gate"]),rules(&["Lantern Company","Long Road"],&[])] {
            let mut seen=std::collections::BTreeSet::new();
            for name in 0..2 {for serial in 0..40 {assert!(seen.insert(rules.title(GroupNameId(name),serial)),"name {name} serial {serial}");}}
        }
    }
    #[test]
    fn the_first_band_to_a_name_bears_it_alone() {
        let rules=rules(&["Lantern Company"],&["of the Mill"]);
        assert_eq!(rules.title(GroupNameId(0),0),"Lantern Company");
        assert_eq!(rules.title(GroupNameId(0),1),"Lantern Company of the Mill");
        assert_eq!(rules.title(GroupNameId(0),2),"Lantern Company of the Mill 2");
    }
}

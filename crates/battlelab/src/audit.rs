//! Versioned, complete semantic inventory; empty vectors explicitly mean unrestricted.
use serde_json::{json,Value};
use crate::lab::Lab;
pub fn inventory(lab:&Lab)->Value {
    let pack=&lab.pack;
    json!({"schema":1,"pack_format":a2_battle::pack::BATTLE_PACK_FORMAT,"fingerprint":pack.fingerprint(),
        "empty_semantics":"An empty requirement is unrestricted; an absent optional field is not applicable. Tissue compatibility requires every declared tissue.",
        "release":"Due usable sources commit together before the first resolution on the tick; startup source loss cancels, released blows persist; victory follows the complete resolution batch.",
        "limits":{"parts":64,"gear_instances":256,"sources":256,"actors":65536,"sides":64,"treatment_dimensions":64,"legal_choices":"complete","wound_candidates":"complete","armor_layers":"complete"},
        "abilities":pack.abilities.iter().enumerate().map(|(id,ability)|json!({"id":id,"contract":ability,
            "emitting_equipment":pack.equipment.iter().enumerate().filter(|(_,gear)|gear.abilities.contains(&a2_battle::AbilityId(id as u16))||matches!(&gear.kind,a2_battle::pack::EquipKind::Weapon(weapon) if pack.families[weapon.family.index()].abilities.contains(&a2_battle::AbilityId(id as u16)))).map(|(id,_)|id).collect::<Vec<_>>(),
            "emitting_species":pack.species.iter().enumerate().filter(|(_,species)|species.abilities.contains(&a2_battle::AbilityId(id as u16))).map(|(id,_)|id).collect::<Vec<_>>(),
            "instance_scope":"definition + source clock + mounted gear or carried item; cooldown and charges belong to that instance"
        })).collect::<Vec<_>>(),
        "families":pack.families,"spec_nodes":pack.spec_nodes,"equipment":pack.equipment,"body_plans":pack.bodies,"species":pack.species,"wounds":pack.wounds,"statuses":pack.statuses,
        "bosses":pack.bridge.as_ref().map(|bridge|&bridge.bosses),"narrative_claims":lab.text,
        "tags":pack.tags,"capacities":pack.capacities,"channels":pack.channels,"slots":pack.slots
    })
}

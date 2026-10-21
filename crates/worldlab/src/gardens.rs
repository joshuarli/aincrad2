//! What the gardens came to in a world: the plots planted, the harvests brought in and
//! where their produce went, and the crops lost and who brought one in after a loss.
//! Read from the world's garden state and counts, which no rule reads.

use a2_content::{CropLoss, PlotHolder};
use a2_sim::World;
use serde_json::{json, Value};

const DAY:u32=1440;
/// How recently a garden must have been sown to count as planted.
const PLANTED_WITHIN_DAYS:u32=30;

pub(crate) fn report(world:&World)->Value {
    let content=&world.content;
    let garden=&world.garden;
    if content.garden.plots.is_empty() {return json!({"status":"unobserved","reason":"the pack has no gardens"});}
    let hall=|dwelling:a2_base::ids::DwellingId|world.groups.iter().any(|group|group.guild.halls.contains(&dwelling));
    let since=world.time.0.saturating_sub(PLANTED_WITHIN_DAYS*DAY);
    let (mut gardens,mut held,mut planted,mut standing,mut allotments,mut allotments_in_use,mut commons,mut commons_in_use)=(0u32,0u32,0u32,0u32,0u32,0u32,0u32,0u32);
    for plot in &content.garden.plots {
        let state=&garden.plots[plot.id.index()];
        match plot.holder {
            PlotHolder::Dwelling(dwelling)=>{
                gardens+=1;
                if world.dwellings[dwelling.index()].tenants.is_empty()&&!hall(dwelling) {continue;}
                held+=1;
                planted+=u32::from(state.last_sown.is_some_and(|sown|sown.0>=since));
                standing+=u32::from(state.crop.is_some());
            }
            PlotHolder::Town {..}=>{allotments+=1;allotments_in_use+=u32::from(state.crop.is_some());}
            PlotHolder::Commons=>{commons+=1;commons_in_use+=u32::from(state.crop.is_some());}
        }
    }
    let tally=&garden.tally;
    let by_cause=|counts:&[u32;5]|CropLoss::ALL.iter().map(|cause|(cause.name().to_owned(),json!(counts[*cause as usize]))).collect::<serde_json::Map<String,Value>>();
    let awaiting=|cause:CropLoss|garden.after_loss.iter().filter(|(who,lost)|*lost==cause&&world.players[who.index()].is_alive()).count();
    let held_now:u32=garden.grown.iter().map(|held|u32::from(held.qty)).sum();
    json!({"status":"measured",
        "definition":"a garden of a dwelling someone lives in or a guild holds as its hall is planted when it was sown in the last thirty days; produce is followed from a harvest out of the pantry it went into, what is of no harvest leaving first",
        "numerator":planted,"denominator":held,"value_milli":if held>0 {Some(u64::from(planted)*1000/u64::from(held))} else {None},
        "plots":{"dwelling_gardens":gardens,"held_gardens":held,"held_gardens_planted":planted,"held_gardens_standing":standing,"allotments":allotments,"allotments_in_use":allotments_in_use,"commons":commons,"commons_in_use":commons_in_use},
        "crops":{"sown":tally.sown,"tended":tally.tended,"harvests":tally.harvests,"produce_brought_in":tally.produce,"seed_saved":tally.seed_saved,"lost":by_cause(&tally.lost),
            "brought_in_after_a_loss":by_cause(&tally.recovered),"blights_survived":tally.recovered[CropLoss::Blight as usize],"living_awaiting_a_harvest_after_blight":awaiting(CropLoss::Blight)},
        "strays":{"spotted":tally.strays_spotted,"taken_for_the_crop":tally.strays_taken,"kept_for_medicine":tally.strays_kept},
        "produce_went":{"cooked":tally.cooked,"brewed":tally.brewed,"made_into_remedies":tally.remedies,"made_into_other":tally.made,"eaten_raw":tally.eaten,"sold_to_a_shop":tally.sold,
            "passed_to_cooks":tally.passed_to_cooks,"passed_to_mixers":tally.passed_to_mixers,"passed_to_others":tally.passed_to_others,"still_held":held_now},
        "reached":{"cooks":tally.cooked+tally.passed_to_cooks,"brewers":tally.brewed,"apothecaries":tally.remedies,"mixers_by_hand":tally.passed_to_mixers}})
}

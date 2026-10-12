//! What proposers expected of the people they asked, read against how those people answered.
//!
//! The forecast is the answer the proposer expected, which a promise's proposal records. The
//! outcome is the promise's own: refused, left to lapse, or taken up. Only proposals put to
//! someone count: dues and tabs that run up without being asked have no answer to forecast.
use std::collections::BTreeMap;
use a2_content::runtime::ChronicleName;
use a2_content::Content;
use a2_protocol::ProposalClass;
use a2_sim::state::CPhase;
use a2_sim::World;

/// The width of a band of expected answers, per mille.
pub const BAND_WIDTH: i32 = 200;
/// How many bands of that width cover 0 to 1000 per mille; the last holds 1000 as well.
pub const BANDS: u8 = 5;

/// The band an expected answer falls in: 0 for 0 to 199 per mille, up to 4 for 800 to 1000.
pub fn band_of(expected: i32) -> u8 {
    u8::try_from((expected.max(0) / BAND_WIDTH).min(i32::from(BANDS) - 1)).expect("a band fits")
}

/// The name of a class of proposal in a metric key.
pub fn class_name(class: ProposalClass) -> &'static str {
    match class {
        ProposalClass::Commercial => "commercial",
        ProposalClass::Practical => "practical",
        ProposalClass::Social => "social",
        ProposalClass::Information => "information",
        ProposalClass::Command => "command",
    }
}

/// The name of a band in a metric key: its range in per mille, or `none` for no forecast.
pub fn band_name(band: Option<u8>) -> String {
    match band {
        None => "none".to_owned(),
        Some(band) => {
            let low = i32::from(band) * BAND_WIDTH;
            let high = if band + 1 == BANDS { 1000 } else { low + BAND_WIDTH - 1 };
            format!("{low}-{high}")
        }
    }
}

/// Proposals of one class forecast in one band (`None`: no forecast was recorded), and how many
/// of them were taken up, refused and left unanswered. Those still awaiting an answer are in
/// `proposals` and in none of the three.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ForecastRow {
    pub class: ProposalClass,
    pub band: Option<u8>,
    pub proposals: u32,
    pub accepted: u32,
    pub refused: u32,
    pub unanswered: u32,
}

/// Every class in every band, in class then band order, `None` first, with the counts as the
/// chronicle and the promises record them.
pub fn forecast_rows(world: &World, content: &Content) -> Vec<ForecastRow> {
    let mut rows: BTreeMap<(ProposalClass, Option<u8>), ForecastRow> = BTreeMap::new();
    for class in ProposalClass::ALL {
        for band in std::iter::once(None).chain((0..BANDS).map(Some)) {
            rows.insert((class, band), ForecastRow { class, band, proposals: 0, accepted: 0, refused: 0, unanswered: 0 });
        }
    }
    let Some(proposed) = content.runtime.chronicle(ChronicleName::CommitmentProposed) else { return rows.into_values().collect(); };
    let mut asked = vec![false; world.standing.commitments.len()];
    for message in &world.standing.messages {asked[message.commitment.index()] = true;}
    for event in world.chronicle.iter().filter(|event| event.kind == proposed) {
        let Some(promise) = event.commitment.filter(|promise| asked.get(promise.index()).copied().unwrap_or(false)) else { continue; };
        let commitment = &world.standing.commitments[promise.index()];
        let row = rows.get_mut(&(commitment.proposal.class(), event.second.map(band_of))).expect("every class and band has a row");
        row.proposals += 1;
        match commitment.phase {
            CPhase::Proposed => {}
            CPhase::Refused => row.refused += 1,
            CPhase::Expired => row.unanswered += 1,
            CPhase::Open | CPhase::Closed => row.accepted += 1,
        }
    }
    rows.into_values().collect()
}

/// The rows as metric keys, `forecast.<class>.<band>.proposals` and `.accepted`, zero where
/// nothing was proposed so that a batch reads the same keys in every seed.
pub fn measure(world: &World, content: &Content, values: &mut BTreeMap<String, i64>) {
    for row in forecast_rows(world, content) {
        let stem = format!("forecast.{}.{}", class_name(row.class), band_name(row.band));
        values.insert(format!("{stem}.proposals"), i64::from(row.proposals));
        values.insert(format!("{stem}.accepted"), i64::from(row.accepted));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_answers_fall_in_bands_of_two_hundred_and_a_thousand_is_in_the_last() {
        assert_eq!([0, 199, 200, 399, 400, 799, 800, 999, 1000].map(band_of), [0, 0, 1, 1, 2, 3, 4, 4, 4]);
        assert_eq!([None, Some(0), Some(4)].map(band_name), ["none", "0-199", "800-1000"]);
    }
}

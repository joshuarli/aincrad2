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
    use a2_base::ids::PlayerId;
    use a2_protocol::{Act, Action, Proposal, Turn, Window};

    fn row(rows: &[ForecastRow], class: ProposalClass, band: Option<u8>) -> (u32, u32, u32, u32) {
        let row = rows.iter().find(|row| row.class == class && row.band == band).expect("every class and band has a row");
        (row.proposals, row.accepted, row.refused, row.unanswered)
    }

    #[test]
    fn expected_answers_fall_in_bands_of_two_hundred_and_a_thousand_is_in_the_last() {
        assert_eq!([0, 199, 200, 399, 400, 799, 800, 999, 1000].map(band_of), [0, 0, 1, 1, 2, 3, 4, 4, 4]);
        assert_eq!([None, Some(0), Some(4)].map(band_name), ["none", "0-199", "800-1000"]);
    }

    /// A small world in which one person asks a friend three times: a practical ask that is taken up,
    /// the same ask again once that is on record (expected 666 per mille) and refused, and a friendship
    /// still unanswered. Every figure is read off the chronicle and the promises.
    #[test]
    fn health_rows_count_proposals_by_class_and_band_of_forecast_exactly() {
        let mut content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count = 12;
        content.population.cast = false;
        let battle = a2_cardinal::battle::compile_battle_unlocked(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap().0;
        let mut world = crate::test_run::told_world(&content, &battle, 5);
        let asker = PlayerId(0);
        let asked = world.players[0].relations[0].to;
        let town = world.players[0].body.location;
        world.players[asked.index()].body.location = town;
        let meet = |world: &World, from: u32| Proposal::Meet { at: town, window: Window { start: world.time.plus_minutes(30 + from), end: world.time.plus_minutes(300 + from) } };
        let wait = Action::Wait { minutes: 1 };
        let reply = |world: &mut World, accept: bool| {
            let message = *world.players[asked.index()].standing.inbox.last().expect("the ask arrived");
            let report = world.apply(asked, Turn { acts: vec![Act::Reply { message, accept }], action: Action::Wait { minutes: 1 } });
            assert!(report.act_failures.is_empty(), "{:?}", report.act_failures);
        };
        for (from, accept) in [(0, true), (1, false)] {
            let proposal = meet(&world, from);
            let report = world.apply(asker, Turn { acts: vec![Act::Propose { to: asked, proposal, via: None }], action: wait.clone() });
            assert!(report.act_failures.is_empty(), "{:?}", report.act_failures);
            reply(&mut world, accept);
        }
        let report = world.apply(asker, Turn { acts: vec![Act::Propose { to: asked, proposal: Proposal::Friend, via: None }], action: wait });
        assert!(report.act_failures.is_empty(), "{:?}", report.act_failures);
        let rows = forecast_rows(&world, &content);
        assert_eq!(row(&rows, ProposalClass::Practical, None), (1, 1, 0, 0));
        assert_eq!(row(&rows, ProposalClass::Practical, Some(3)), (1, 0, 1, 0));
        assert_eq!(row(&rows, ProposalClass::Social, None), (1, 0, 0, 0));
        assert_eq!(rows.iter().map(|row| row.proposals).sum::<u32>(), 3);
        let mut values = BTreeMap::new();
        measure(&world, &content, &mut values);
        assert_eq!((values["forecast.practical.600-799.proposals"], values["forecast.practical.600-799.accepted"], values["forecast.practical.none.accepted"]), (1, 0, 1));
        assert_eq!(values["forecast.command.none.proposals"], 0);
    }
}

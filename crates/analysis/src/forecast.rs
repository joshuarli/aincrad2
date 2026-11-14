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
pub fn forecast_rows(world: &World, content: &Content) -> Vec<ForecastRow> { forecast_rows_with_view(world, content, None) }

/// As `forecast_rows`, reading the chronicle through the batch view when one is at hand.
pub(crate) fn forecast_rows_with_view(world: &World, content: &Content, view: Option<&a2_model::chronicle::ChronicleViewCell<'_>>) -> Vec<ForecastRow> {
    let mut rows: BTreeMap<(ProposalClass, Option<u8>), ForecastRow> = BTreeMap::new();
    for class in ProposalClass::ALL {
        for band in std::iter::once(None).chain((0..BANDS).map(Some)) {
            rows.insert((class, band), ForecastRow { class, band, proposals: 0, accepted: 0, refused: 0, unanswered: 0 });
        }
    }
    let Some(proposed) = content.runtime.chronicle(ChronicleName::CommitmentProposed) else { return rows.into_values().collect(); };
    let mut asked = vec![false; world.standing.commitments.len()];
    for message in &world.standing.messages {asked[message.commitment.index()] = true;}
    crate::walk::for_each_event(world,view,|_,event| {
        if event.kind != proposed { return; }
        let Some(promise) = event.commitment.filter(|promise| asked.get(promise.index()).copied().unwrap_or(false)) else { return; };
        let commitment = &world.standing.commitments.get(promise.index()).expect("commitment ID is valid");
        let row = rows.get_mut(&(commitment.proposal.class(), event.second.map(band_of))).expect("every class and band has a row");
        row.proposals += 1;
        match commitment.phase {
            CPhase::Proposed => {}
            CPhase::Refused => row.refused += 1,
            CPhase::Expired => row.unanswered += 1,
            CPhase::Open | CPhase::Closed => row.accepted += 1,
        }
    });
    rows.into_values().collect()
}

/// The rows as metric keys, `forecast.<class>.<band>.proposals` and `.accepted`, zero where
/// nothing was proposed so that a batch reads the same keys in every seed.
pub fn measure(world: &World, content: &Content, values: &mut BTreeMap<String, i64>) { measure_with_view(world, content, values, None) }

/// As `measure`, reading the chronicle through the batch view when one is at hand.
pub(crate) fn measure_with_view(world: &World, content: &Content, values: &mut BTreeMap<String, i64>, view: Option<&a2_model::chronicle::ChronicleViewCell<'_>>) {
    for row in forecast_rows_with_view(world, content, view) {
        let stem = format!("forecast.{}.{}", class_name(row.class), band_name(row.band));
        values.insert(format!("{stem}.proposals"), i64::from(row.proposals));
        values.insert(format!("{stem}.accepted"), i64::from(row.accepted));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::PlayerId;
    use a2_protocol::{Proposal, Window};
    use a2_sim::state::CPhase;

    fn row(rows: &[ForecastRow], class: ProposalClass, band: Option<u8>) -> (u32, u32, u32, u32) {
        let row = rows.iter().find(|row| row.class == class && row.band == band).expect("every class and band has a row");
        (row.proposals, row.accepted, row.refused, row.unanswered)
    }

    #[test]
    fn expected_answers_fall_in_bands_of_two_hundred_and_a_thousand_is_in_the_last() {
        assert_eq!([0, 199, 200, 399, 400, 799, 800, 999, 1000].map(band_of), [0, 0, 1, 1, 2, 3, 4, 4, 4]);
        assert_eq!([None, Some(0), Some(4)].map(band_name), ["none", "0-199", "800-1000"]);
    }

    /// Four promises put to someone, one tab that ran up unasked, and the forecasts and phases they
    /// ended in; every figure is read off the chronicle and the promises.
    #[test]
    fn health_rows_count_proposals_by_class_and_band_of_forecast_exactly() {
        use a2_base::ids::{CommitmentId, EventId, MessageId};
        use a2_sim::state::{Commitment, Message};
        let mut content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count = 3;
        content.population.cast = false;
        let battle = a2_cardinal::battle::compile_battle_unlocked(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap().0;
        let mut world = crate::test_run::told_world(&content, &battle, 5);
        world.chronicle.clear();
        let proposed = content.chronicle_kinds.iter().find(|kind| kind.name == "commitment-proposed").unwrap().id;
        let window = Window { start: world.time, end: world.time.plus_minutes(60) };
        // (what was proposed, whether it was put to someone, its forecast, where it ended)
        let promises = [
            (Proposal::Meet { at: content.population.start, window: window.clone() }, true, None, CPhase::Closed),
            (Proposal::Meet { at: content.population.start, window: window.clone() }, true, Some(666), CPhase::Refused),
            (Proposal::Meet { at: content.population.start, window: window.clone() }, true, Some(1000), CPhase::Open),
            (Proposal::Friend, true, Some(166), CPhase::Expired),
            (Proposal::Friend, true, Some(100), CPhase::Proposed),
            (Proposal::Pay { amount: 10, at: content.population.start, window: window.clone() }, false, None, CPhase::Open),
        ];
        for (raw, (proposal, asked, forecast, phase)) in promises.into_iter().enumerate() {
            let id = CommitmentId(u32::try_from(raw).unwrap());
            world.standing.commitments.push(Commitment { receipt: None, id, created: world.time, created_by: PlayerId(0), recipient: PlayerId(1), proposal, window: window.clone(), location: None, obligations: Vec::new(), phase, via: None });
            if asked {world.standing.messages.push(Message { id: MessageId(id.0), from: PlayerId(0), to: PlayerId(1), created: world.time, commitment: id, read: true, appeal: 0 });}
            let event = EventId(u32::try_from(world.chronicle.len()).unwrap());
            world.chronicle.push(a2_sim::ChronicleEvent { id: event, time: world.time, kind: proposed, actors: vec![PlayerId(0), PlayerId(1)], location: content.population.start, reasons: Vec::new(), item: None, commitment: Some(id), fact: None, value: 0, second: forecast, expedition: None });
        }
        let rows = forecast_rows(&world, &content);
        assert_eq!(row(&rows, ProposalClass::Practical, None), (1, 1, 0, 0));
        assert_eq!(row(&rows, ProposalClass::Practical, Some(3)), (1, 0, 1, 0));
        assert_eq!(row(&rows, ProposalClass::Practical, Some(4)), (1, 1, 0, 0));
        assert_eq!(row(&rows, ProposalClass::Social, Some(0)), (2, 0, 0, 1));
        assert_eq!(row(&rows, ProposalClass::Commercial, None), (0, 0, 0, 0), "a tab that ran up unasked is no proposal");
        assert_eq!(rows.iter().map(|row| row.proposals).sum::<u32>(), 5);
        let mut values = BTreeMap::new();
        measure(&world, &content, &mut values);
        world.chronicle.seal(2, |_| false);world.chronicle.seal(4, |_| false);
        assert_eq!(forecast_rows(&world, &content), rows);
        let mut sealed = BTreeMap::new();measure(&world, &content, &mut sealed);assert_eq!(sealed, values);
        assert_eq!((values["forecast.practical.600-799.proposals"], values["forecast.practical.600-799.accepted"], values["forecast.practical.800-1000.accepted"]), (1, 0, 1));
        assert_eq!((values["forecast.social.0-199.proposals"], values["forecast.command.none.proposals"]), (2, 0));
    }
}

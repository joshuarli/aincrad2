//! Quantities said in words. The simulation counts in thousandths and points; a reader is
//! given the word a content-defined scale has for a figure, and the figure only behind it.
//! Every word comes from the pack: nothing here names a rung.

use a2_base::fixed::mul_div;
use a2_content::runtime::ScaleName;
use a2_content::{Content, ScaleDef};

/// What a scale's figures count, which an explainer says beside them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Measure {
    /// Points out of a full amount: "200 to 399 of 1000".
    Of(i32),
    /// Whole days.
    Days,
    /// Points with nothing to set them against.
    Plain,
}

impl Measure {
    /// `amount` with what it counts: "312", "3 days".
    fn amount(self, amount: i32) -> String {
        match self { Measure::Days => format!("{amount} day{}", if amount == 1 { "" } else { "s" }), Measure::Of(_) | Measure::Plain => amount.to_string() }
    }
    /// What follows a range of amounts ending on `last`: " of 1000", " days".
    fn after(self, last: i32) -> String {
        match self { Measure::Of(full) => format!(" of {full}"), Measure::Days => if last == 1 { " day".into() } else { " days".into() }, Measure::Plain => String::new() }
    }
}

/// One of the pack's scales, with what its figures count.
#[derive(Clone, Copy, Debug)]
pub struct Scale<'a> { pub def: &'a ScaleDef, pub measure: Measure }

/// One figure read on a scale.
#[derive(Clone, Copy, Debug)]
pub struct Reading<'a> { scale: Scale<'a>, value: i32 }

/// The pack's scale of that name. Shares and levels are kept in thousandths, a belief's
/// age is counted in days, and what stress and armor are counted against is not the
/// world pack's to say: a caller that knows the top gives it with [`Scale::of`].
pub fn scale(content: &Content, name: ScaleName) -> Scale<'_> {
    let id = content.runtime.scale(name).unwrap_or_else(|| panic!("the pack defines no {} scale", name.name()));
    let measure = match name {
        ScaleName::BeliefAge => Measure::Days,
        ScaleName::Stress | ScaleName::ArmorProtection | ScaleName::GearGrade | ScaleName::FareGrade => Measure::Plain,
        // A temperament is read on how far it stands from the middle of its axis.
        ScaleName::TemperamentLevel => Measure::Of(500),
        ScaleName::BeliefConfidence | ScaleName::Fatigue | ScaleName::Habit | ScaleName::HealthBetweenFights | ScaleName::HomeComfort
            | ScaleName::Respect | ScaleName::SkillProficiency | ScaleName::SuccessChance | ScaleName::Trust | ScaleName::Warmth => Measure::Of(1000),
    };
    Scale { def: &content.scales[id.index()], measure }
}

/// `value` read on the pack's scale of that name.
pub fn read(content: &Content, name: ScaleName, value: i32) -> Reading<'_> { scale(content, name).read(value) }

impl<'a> Scale<'a> {
    /// The same scale with its figures counted out of `full`.
    pub fn of(self, full: i32) -> Self { Scale { measure: Measure::Of(full), ..self } }
    pub fn read(self, value: i32) -> Reading<'a> { Reading { scale: self, value } }
    /// A rung as a reader meets it: `II (Journeyman)` where the rung has a rank, else its word.
    fn rung(rank: Option<&str>, word: &str) -> String { rank.map_or_else(|| word.to_owned(), |rank| format!("{rank} ({word})")) }
    /// Every rung from the bottom with the figure it begins at:
    /// "Untrained below 1 · I (Novice) from 1 · II (Journeyman) from 200, of 1000".
    pub fn ladder(self) -> String {
        let def = self.def;
        let mut rungs: Vec<String> = Vec::with_capacity(def.rungs.len() + 1);
        rungs.push(def.rungs.first().map_or_else(|| def.below.clone(), |first| format!("{} below {}", def.below, first.at)));
        rungs.extend(def.rungs.iter().map(|rung| format!("{} from {}", Self::rung(rung.rank.as_deref(), &rung.word), rung.at)));
        let counted = match self.measure { Measure::Of(full) => format!(", of {full}"), Measure::Days => ", in whole days".into(), Measure::Plain => String::new() };
        format!("{}{counted}", rungs.join(" · "))
    }
}

impl<'a> Reading<'a> {
    pub fn scale(&self) -> Scale<'a> { self.scale }
    pub fn word(&self) -> &'a str { self.scale.def.read(self.value).1 }
    /// Whether the figure reads at the scale's good end, its bad end or neither.
    pub fn leaning(&self) -> Option<bool> { self.scale.def.leaning(self.value) }
    pub fn rank(&self) -> Option<&'a str> { self.scale.def.read(self.value).0 }
    /// What a sheet says in place of the figure: `II (Journeyman)`, or the word alone on
    /// a scale without ranks.
    pub fn short(&self) -> String { Scale::rung(self.rank(), self.word()) }
    /// The figures that read as this one does: "200 to 399 of 1000", "below 100 of 1000",
    /// "9 days and more".
    pub fn range(&self) -> String {
        let measure = self.scale.measure;
        let span = |low: i32, high: i32| if low == high { format!("{low}{}", measure.after(high)) } else { format!("{low} to {high}{}", measure.after(high)) };
        match (self.scale.def.bounds(self.value), measure) {
            ((Some(low), Some(next)), _) => span(low, next - 1),
            ((Some(low), None), Measure::Of(full)) if full >= low => span(low, full),
            ((Some(low), None), _) => format!("{} and more", measure.amount(low)),
            ((None, Some(first)), _) => format!("below {first}{}", measure.after(first)),
            ((None, None), _) => "every value".into(),
        }
    }
    /// The figure behind the word, for whoever asks: "Journeyman: 200 to 399 of 1000; this
    /// smith stands at 312." `subject` is whose figure it is, as the sentence names them.
    pub fn explain(&self, subject: &str) -> String {
        format!("{}: {}; {subject} stands at {}.", self.word(), self.range(), self.scale.measure.amount(self.value))
    }
    /// A line a rule draws on the scaled quantity, by the word it falls in with the figure
    /// beside it: "Journeyman (300 of 1000)".
    pub fn threshold(&self) -> String { format!("{} ({}{})", self.word(), self.value, self.scale.measure.after(self.value)) }
}

/// Thousandths as a percentage, with one decimal only when it is needed: "70%", "12.5%".
pub fn percent(thousandths: i64) -> String {
    let (whole, tenth) = (mul_div(thousandths.abs(), 1, 10), thousandths.abs().rem_euclid(10));
    let sign = if thousandths < 0 { "-" } else { "" };
    if tenth == 0 { format!("{sign}{whole}%") } else { format!("{sign}{whole}.{tenth}%") }
}

/// As [`percent`], with the sign always said: "+15%", "-12.5%".
pub fn signed_percent(thousandths: i64) -> String { if thousandths < 0 { percent(thousandths) } else { format!("+{}", percent(thousandths)) } }

/// Thousandths as a multiple where that reads better than a percentage: "2 times",
/// "1.5 times". A multiple that is not a round half is left a percentage.
pub fn times(thousandths: i64) -> String {
    if thousandths < 1500 || thousandths.rem_euclid(500) != 0 { return percent(thousandths); }
    let whole = mul_div(thousandths, 1, 1000);
    if thousandths.rem_euclid(1000) == 0 { format!("{whole} times") } else { format!("{whole}.5 times") }
}

/// Thousandths as the plain number something is multiplied by: "3", "0.2", "1.25".
pub fn factor(thousandths: i64) -> String {
    let (whole, part) = (mul_div(thousandths.abs(), 1, 1000), thousandths.abs().rem_euclid(1000));
    let sign = if thousandths < 0 { "-" } else { "" };
    if part == 0 { format!("{sign}{whole}") } else { format!("{sign}{whole}.{}", format!("{part:03}").trim_end_matches('0')) }
}

/// A grade from 1 to 5 as the numeral a sheet shows.
pub fn numeral(grade: u8) -> &'static str {
    ["I", "II", "III", "IV", "V"].get(usize::from(grade).wrapping_sub(1)).copied().unwrap_or_else(|| panic!("grade {grade} is outside 1 to 5"))
}

/// A length of time as a reader counts it: "10 hours", "1 hour", "40 minutes", "1 h 30 min".
pub fn duration(minutes: u32) -> String {
    let (hours, rest) = (mul_div(i64::from(minutes), 1, 60), i64::from(minutes).rem_euclid(60));
    match (hours, rest) {
        (0, rest) => format!("{rest} minute{}", if rest == 1 { "" } else { "s" }),
        (hours, 0) => format!("{hours} hour{}", if hours == 1 { "" } else { "s" }),
        (hours, rest) => format!("{hours} h {rest} min"),
    }
}

/// How long something still has to run, to the nearest hour: "3 h left", "under an hour left".
pub fn time_left(minutes: u32) -> String {
    if minutes < 60 { "under an hour left".into() } else { format!("{} h left", mul_div(i64::from(minutes) + 30, 1, 60)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::ScaleId;
    use a2_content::ScaleRung;

    fn rung(at: i32, rank: Option<&str>, word: &str) -> ScaleRung { ScaleRung { at, rank: rank.map(str::to_owned), word: word.into() } }
    fn ranked() -> ScaleDef {
        ScaleDef {better: a2_content::ScaleBetter::Neither,  id: ScaleId(0), name: "craft".into(), quantity: "craft".into(), describe: String::new(), below: "Raw".into(),
            rungs: vec![rung(1, Some("I"), "Prentice"), rung(200, Some("II"), "Hand"), rung(850, Some("III"), "Elder")] }
    }
    fn unranked() -> ScaleDef {
        ScaleDef {better: a2_content::ScaleBetter::Neither,  id: ScaleId(1), name: "regard".into(), quantity: "regard".into(), describe: String::new(), below: "chill".into(),
            rungs: vec![rung(100, None, "mild"), rung(500, None, "glad")] }
    }

    #[test]
    fn a_ranked_rung_reads_as_its_numeral_and_word_and_an_unranked_one_as_its_word() {
        let (ranked, unranked) = (ranked(), unranked());
        let craft = Scale { def: &ranked, measure: Measure::Of(1000) };
        let regard = Scale { def: &unranked, measure: Measure::Of(1000) };
        assert_eq!(craft.read(312).short(), "II (Hand)");
        assert_eq!((craft.read(312).rank(), craft.read(312).word()), (Some("II"), "Hand"));
        assert_eq!(regard.read(640).short(), "glad");
        assert_eq!(craft.read(0).short(), "Raw", "below the first rung there is a word and no rank");
        assert_eq!(craft.read(312).explain("this smith"), "Hand: 200 to 849 of 1000; this smith stands at 312.");
        assert_eq!(craft.read(300).threshold(), "Hand (300 of 1000)");
        assert_eq!(craft.ladder(), "Raw below 1 · I (Prentice) from 1 · II (Hand) from 200 · III (Elder) from 850, of 1000");
        assert_eq!(regard.ladder(), "chill below 100 · mild from 100 · glad from 500, of 1000");
    }

    #[test]
    fn each_rung_runs_from_its_own_figure_to_one_short_of_the_next() {
        let ranked = ranked();
        let craft = Scale { def: &ranked, measure: Measure::Of(1000) };
        for (value, short, range) in [(i32::MIN, "Raw", "below 1 of 1000"), (0, "Raw", "below 1 of 1000"), (1, "I (Prentice)", "1 to 199 of 1000"), (199, "I (Prentice)", "1 to 199 of 1000"),
            (200, "II (Hand)", "200 to 849 of 1000"), (849, "II (Hand)", "200 to 849 of 1000"), (850, "III (Elder)", "850 to 1000 of 1000"), (1000, "III (Elder)", "850 to 1000 of 1000")] {
            let reading = craft.read(value);
            assert_eq!((reading.short().as_str(), reading.range().as_str()), (short, range), "{value}");
        }
        let unranked = unranked();
        let regard = Scale { def: &unranked, measure: Measure::Of(1000) };
        assert_eq!(regard.read(-250).explain("this bond"), "chill: below 100 of 1000; this bond stands at -250.", "a negative figure reads as the word below the first rung");
        assert_eq!(regard.read(99).word(), "chill");
        assert_eq!(regard.read(100).word(), "mild");
    }

    #[test]
    fn a_scale_says_what_its_figures_count() {
        let unranked = unranked();
        let days = Scale { def: &unranked, measure: Measure::Days };
        assert_eq!(days.read(100).explain("this belief"), "mild: 100 to 499 days; this belief stands at 100 days.");
        assert_eq!(days.read(500).range(), "500 days and more");
        assert_eq!(days.ladder(), "chill below 100 · mild from 100 · glad from 500, in whole days");
        let plain = Scale { def: &unranked, measure: Measure::Plain };
        assert_eq!(plain.read(500).explain("this person"), "glad: 500 and more; this person stands at 500.");
        assert_eq!(plain.of(600).read(500).range(), "500 to 600 of 600");
        assert_eq!(plain.of(500).read(500).range(), "500 of 500", "a rung one figure wide is that figure");
        assert_eq!(plain.read(120).threshold(), "mild (120)");
        let one = ScaleDef { rungs: vec![rung(1, None, "day-old")], ..unranked.clone() };
        let young = Scale { def: &one, measure: Measure::Days };
        assert_eq!(young.read(0).explain("this belief"), "chill: below 1 day; this belief stands at 0 days.");
        assert_eq!(young.read(1).explain("this belief"), "day-old: 1 day and more; this belief stands at 1 day.");
        let bare = ScaleDef { rungs: Vec::new(), ..unranked };
        assert_eq!(Scale { def: &bare, measure: Measure::Plain }.read(7).range(), "every value");
    }

    #[test]
    fn thousandths_are_said_as_percentages_multiples_numerals_and_hours() {
        for (thousandths, said) in [(700, "70%"), (125, "12.5%"), (0, "0%"), (1000, "100%"), (5, "0.5%"), (-15, "-1.5%"), (-200, "-20%"), (2500, "250%")] { assert_eq!(percent(thousandths), said); }
        assert_eq!((signed_percent(150), signed_percent(-150), signed_percent(0)), ("+15%".into(), "-15%".into(), "+0%".into()));
        for (thousandths, said) in [(2000, "2 times"), (1500, "1.5 times"), (3500, "3.5 times"), (1250, "125%"), (1000, "100%"), (800, "80%")] { assert_eq!(times(thousandths), said); }
        for (thousandths, said) in [(3000, "3"), (200, "0.2"), (1250, "1.25"), (15, "0.015"), (100_000, "100"), (-500, "-0.5"), (0, "0")] { assert_eq!(factor(thousandths), said); }
        assert_eq!([1, 2, 3, 4, 5].map(numeral), ["I", "II", "III", "IV", "V"]);
        for (minutes, said) in [(600, "10 hours"), (60, "1 hour"), (40, "40 minutes"), (1, "1 minute"), (90, "1 h 30 min"), (1440, "24 hours")] { assert_eq!(duration(minutes), said); }
        for (minutes, said) in [(0, "under an hour left"), (59, "under an hour left"), (60, "1 h left"), (89, "1 h left"), (90, "2 h left"), (600, "10 h left")] { assert_eq!(time_left(minutes), said); }
    }

    #[test]
    fn the_shipped_pack_reads_every_scale_it_is_asked_for() {
        let content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        for &name in ScaleName::ALL {
            let scale = scale(&content, name);
            assert!(scale.def.rungs.len() >= 2 && !scale.ladder().contains("  "), "{}: {}", name.name(), scale.ladder());
            let reading = scale.read(scale.def.rungs[1].at);
            assert_eq!(reading.word(), scale.def.rungs[1].word);
            assert!(reading.explain("this one").starts_with(&format!("{}: {}", reading.word(), scale.def.rungs[1].at)), "{}", reading.explain("this one"));
        }
        assert!(read(&content, ScaleName::BeliefAge, 0).range().starts_with("below ") && read(&content, ScaleName::BeliefAge, 0).range().contains(" day"), "a belief's age is counted in days");
        assert!(read(&content, ScaleName::SkillProficiency, 1).rank().is_some(), "skills are ranked");
        assert!(read(&content, ScaleName::Warmth, 1000).rank().is_none(), "warmth is a word alone");
    }
}

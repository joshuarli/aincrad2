//! Mentions: the stretches of narrated text that name something a reader may want to
//! follow. The narrator says who or what a stretch refers to, in the fight's own terms;
//! whoever renders the text decides what a mention becomes, so a page can make links
//! without the narrator knowing anything about pages or about the world behind the fight.
//! What can be mentioned is everyone and everything in the fight and every term of the
//! rules the text uses, so a page can explain a status or a margin as readily as it
//! links a person.

use std::ops::Range;

use a2_battle::ids::*;

#[cfg(feature = "presentation")]
use crate::sheet::escape;

/// What a stretch of text refers to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mention {
    /// One combatant of the fight, by name or as one of its kind.
    Combatant(ActorId),
    /// A kind of creature, where the text speaks of the kind and not of one of them.
    Species(SpeciesId),
    /// A piece of equipment. `provenance` is the key the setup carried for the piece, or
    /// zero where nothing is known of it beyond its kind.
    Equipment { equipment: EquipmentId, provenance: u32 },
    /// A consumable used during the fight.
    Consumable(ItemRef),
    /// A person outside the fight, such as the maker of a weapon, by the key the dossier gave.
    Outsider(u32),
    /// A status a combatant can be under.
    Status(StatusId),
    /// A kind of wound.
    Wound(WoundId),
    /// A part of a body, within the body plan it belongs to.
    Part { body: BodyPlanId, part: PartId },
    /// A technique, or any other action a combatant can take.
    Ability(AbilityId),
    Gauge(GaugeId),
    Stat(StatId),
    /// A way damage is delivered.
    Channel(ChannelId),
    /// A family of weapons that share their techniques.
    Family(FamilyId),
    /// What a technique looks like to someone watching it begin.
    Cue(CueId),
    Attribute(AttributeId),
    Capacity(CapacityId),
    Stance(StanceId),
    /// A made part worn where a lost one was.
    Prosthetic(ProstheticId),
    /// Something a combatant can know about an opponent.
    Fact(FactKey),
    /// A notion of the rules themselves.
    Concept(Concept),
    /// A figure: the vitality one blow took from one combatant. It names nothing a reader
    /// could follow; whoever renders the text may set the figure off by how large it is.
    Damage { target: ActorId, amount: i32 },
}

/// The engine's own notions, which no pack defines: text that uses one of its words (a
/// graze, a margin, a crippled part) says here which notion the word stands for.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Concept {
    // How a blow came out.
    Miss,
    Graze,
    Hit,
    Precise,
    // The two ways of guarding.
    Block,
    Parry,
    // What a part has come to.
    Sound,
    Wounded,
    Crippled,
    Gone,
    Severed,
    Death,
    // The stages of a blow's calculation.
    Timing,
    Choice,
    Stat,
    Reading,
    Margin,
    Location,
    Guard,
    Armor,
    Barrier,
    Damage,
    Wound,
    Threshold,
    Capacity,
    // Words the calculation uses.
    Tick,
    Integrity,
    Severity,
    Depth,
    Specificity,
    Perturbation,
    Posture,
    CalledShot,
    Helpless,
    Coverage,
    Protection,
    Stage,
    /// A stretch of a fight between two pauses.
    Exchange,
}

impl Concept {
    pub const ALL: [Concept; 38] = [
        Concept::Miss, Concept::Graze, Concept::Hit, Concept::Precise, Concept::Block, Concept::Parry, Concept::Sound, Concept::Wounded,
        Concept::Crippled, Concept::Gone, Concept::Severed, Concept::Death, Concept::Timing, Concept::Choice, Concept::Stat, Concept::Reading,
        Concept::Margin, Concept::Location, Concept::Guard, Concept::Armor, Concept::Barrier, Concept::Damage, Concept::Wound, Concept::Threshold,
        Concept::Capacity, Concept::Tick, Concept::Integrity, Concept::Severity, Concept::Depth, Concept::Specificity, Concept::Perturbation,
        Concept::Posture, Concept::CalledShot, Concept::Helpless, Concept::Coverage, Concept::Protection, Concept::Stage, Concept::Exchange,
    ];
}

/// A mention within a piece of text: the bytes it covers, which are always whole characters.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Span {
    pub range: Range<usize>,
    pub mention: Mention,
}

#[cfg(feature = "presentation")]
/// What a mention becomes when text is rendered as HTML.
pub trait Links {
    /// The markup for `label`, the unescaped text of the mention as the narrator wrote it.
    /// The markup is spliced into the page as it is, so it must escape everything it holds.
    fn link(&self, mention: Mention, label: &str) -> String;
}

#[cfg(feature = "presentation")]
/// Mentions rendered as the plain escaped text they stand for.
pub struct Plain;

#[cfg(feature = "presentation")]
impl Links for Plain {
    fn link(&self, _: Mention, label: &str) -> String { escape(label) }
}

#[cfg(feature = "presentation")]
impl<F: Fn(Mention, &str) -> String> Links for F {
    fn link(&self, mention: Mention, label: &str) -> String { self(mention, label) }
}

#[cfg(feature = "presentation")]
/// `text` as HTML, with each mention in `spans` (in order, not overlapping) rendered by
/// `links` and everything between them escaped.
pub fn render(text: &str, spans: &[Span], links: &dyn Links) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for span in spans {
        out.push_str(&escape(&text[at..span.range.start]));
        out.push_str(&links.link(span.mention, &text[span.range.clone()]));
        at = span.range.end;
    }
    out.push_str(&escape(&text[at..]));
    out
}

/// Text under construction that remembers which stretches are mentions.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Marked {
    text: String,
    spans: Vec<Span>,
}

impl Marked {
    /// `label` as the text of one mention.
    pub fn mention(label: &str, mention: Mention) -> Marked {
        Marked { text: label.to_owned(), spans: vec![Span { range: 0..label.len(), mention }] }
    }

    /// `label` as a word for one of the rules' own notions.
    pub fn concept(label: &str, concept: Concept) -> Marked { Marked::mention(label, Mention::Concept(concept)) }

    /// `label` as a mention when there is something for it to mention, else as plain text:
    /// for words that name a pack entry only in packs that have one.
    pub fn maybe(label: &str, mention: Option<Mention>) -> Marked {
        match mention { Some(mention) => Marked::mention(label, mention), None => label.into() }
    }

    pub fn push(&mut self, part: impl Into<Marked>) {
        let part = part.into();
        let base = self.text.len();
        self.text.push_str(&part.text);
        self.spans.extend(part.spans.into_iter().map(|span| Span { range: base + span.range.start..base + span.range.end, mention: span.mention }));
    }

    pub fn as_str(&self) -> &str { &self.text }

    /// The text with `part` set in at byte `at`, which must lie between characters and
    /// outside every mention.
    pub fn spliced(self, at: usize, part: Marked) -> Marked {
        let grown = part.text.len();
        let (before, after): (Vec<Span>, Vec<Span>) = self.spans.into_iter().partition(|span| span.range.end <= at);
        let mut spans = before;
        spans.extend(part.spans.into_iter().map(|span| Span { range: at + span.range.start..at + span.range.end, mention: span.mention }));
        spans.extend(after.into_iter().map(|span| Span { range: span.range.start + grown..span.range.end + grown, mention: span.mention }));
        Marked { text: format!("{}{}{}", &self.text[..at], part.text, &self.text[at..]), spans }
    }

    pub fn into_parts(self) -> (String, Vec<Span>) { (self.text, self.spans) }

    /// Capitalizes the first letter of every sentence in the text, as sentences are
    /// recognized by a full stop and a space, keeping each mention on the same words.
    pub fn capitalized(self) -> Marked {
        let mut text = String::with_capacity(self.text.len());
        // Where in the old text a letter was replaced, and by how many bytes the text grew there.
        let mut edits: Vec<(usize, isize)> = Vec::new();
        let mut start = 0;
        for sentence in self.text.split_inclusive(". ") {
            // A sentence that opens on a figure ("13 blows went each way") keeps its words as they are.
            match sentence.char_indices().find(|(_, c)| c.is_alphanumeric()).filter(|(_, c)| c.is_alphabetic()) {
                Some((at, first)) if first.is_lowercase() => {
                    let upper: String = first.to_uppercase().collect();
                    text.push_str(&sentence[..at]);
                    text.push_str(&upper);
                    text.push_str(&sentence[at + first.len_utf8()..]);
                    edits.push((start + at, upper.len() as isize - first.len_utf8() as isize));
                }
                _ => text.push_str(sentence),
            }
            start += sentence.len();
        }
        let moved = |position: usize| position.checked_add_signed(edits.iter().filter(|(at, _)| *at < position).map(|(_, grown)| *grown).sum()).expect("an edit never moves a position before the start");
        let spans = self.spans.into_iter().map(|span| Span { range: moved(span.range.start)..moved(span.range.end), mention: span.mention }).collect();
        Marked { text, spans }
    }
}

impl From<&str> for Marked {
    fn from(text: &str) -> Marked { Marked { text: text.to_owned(), spans: Vec::new() } }
}

impl From<String> for Marked {
    fn from(text: String) -> Marked { Marked { text, spans: Vec::new() } }
}

/// Joins text and marked text into one `Marked`.
macro_rules! marked {
    ($($part:expr),* $(,)?) => {{
        let mut joined = $crate::mention::Marked::default();
        $(joined.push($part);)*
        joined
    }};
}
pub(crate) use marked;

#[cfg(test)]
mod tests {
    use super::*;

    fn named(actor: u16, label: &str) -> Marked { Marked::mention(label, Mention::Combatant(ActorId(actor))) }

    #[test]
    fn spans_follow_their_words_through_joins_and_capitalization() {
        let told = marked!("the ", named(1, "wolf"), " bit ", named(0, "ñandú"), ". ", named(2, "ren"), " ran.").capitalized();
        assert_eq!(told.as_str(), "The wolf bit ñandú. Ren ran.");
        let (text, spans) = told.into_parts();
        let words: Vec<&str> = spans.iter().map(|span| &text[span.range.clone()]).collect();
        assert_eq!(words, ["wolf", "ñandú", "Ren"]);
    }

    #[test]
    fn a_clause_set_into_a_sentence_keeps_every_mention_on_its_words() {
        let told = marked!(named(1, "wolf"), " bit ", named(0, "Ren"), "; ", named(0, "Ren"), " bled.").spliced(12, marked!(", a ", Marked::concept("grazing", Concept::Graze), " bite"));
        assert_eq!(told.as_str(), "wolf bit Ren, a grazing bite; Ren bled.");
        let (text, spans) = told.into_parts();
        let words: Vec<&str> = spans.iter().map(|span| &text[span.range.clone()]).collect();
        assert_eq!(words, ["wolf", "Ren", "grazing", "Ren"]);
    }

    #[test]
    fn capitalizing_a_letter_that_changes_width_moves_later_spans() {
        // 'ǆ' is two bytes and its capital 'ǅ' is too, but 'ŉ' (two bytes) becomes the three bytes of "ʼN".
        let told = marked!("ŉ ", named(0, "x")).capitalized();
        assert_eq!(told.as_str(), "ʼN x");
        let (text, spans) = told.into_parts();
        assert_eq!(&text[spans[0].range.clone()], "x");
    }

    #[cfg(feature = "presentation")]
    #[test]
    fn rendering_escapes_text_and_leaves_markup_to_the_links() {
        let (text, spans) = marked!("<a> & ", named(3, "<b>"), " 'c'").into_parts();
        assert_eq!(render(&text, &spans, &Plain), "&lt;a&gt; &amp; &lt;b&gt; &#39;c&#39;");
        let linked = render(&text, &spans, &|mention: Mention, label: &str| format!("[{mention:?}:{}]", escape(label)));
        assert_eq!(linked, "&lt;a&gt; &amp; [Combatant(ActorId(3)):&lt;b&gt;] &#39;c&#39;");
    }
}

//! The cards of the story pack on a tab's pages. A card is a recognised episode told as of the tab's moment (`a2_analysis::cards`): the cards
//! of tier A lead the front page, those of tiers A and B are chapters (the chapter is the card, with its title, lead, dek, dated beats, reasons,
//! cost and ending), and tier C is a line each among what else was said. What a card rests on is claimed, so that no later surface tells it again.
use std::collections::BTreeSet;
use std::sync::Arc;
use hashbrown::{HashMap,HashSet};
use a2_analysis::cards::{Card,Ranked,Tier};
use a2_base::ids::EventId;
use a2_story::WhyKind;
use crate::story_cards as ranking;
use super::told::{roster,say};
use super::threads::Story;
use super::{htok,ltok,ptok,tokens,Chapter,ChapterParagraph,Tab};

/// How many events a line asks chips of: the most notable of what it rests on.
const CHIPPED:usize=8;

fn fill(tab:&Tab,name:&str,values:&[(&str,String)])->String {say(&tab.saved.world.telling,name,values)}

/// The cards of a tab's moment, ranked once from the episodes that completed in the stretch it tells.
pub(super) fn ranked(tab:&Tab)->Arc<Ranked> {
    tab.ranked.get_or_init(||{
        let among:Vec<a2_story::StoryMatch>=tab.saved.recognised.matches.iter().filter(|matched|tab.tells(tab.saved.world.chronicle[matched.completed.index()].time)).cloned().collect();
        Arc::new(ranking::ranked_among(&tab.saved,&tab.told.reckoning,&among,tab.cause_parts()).expect("the cards of a tab are told"))
    }).clone()
}

/// The cards that are chapters, best first: tier A, then tier B, as many as there is room for among the tab's chapters.
pub(super) fn chaptered(ranked:&Ranked,room:usize)->Vec<&Card> {ranked.tier(Tier::A).chain(ranked.tier(Tier::B)).take(room).collect()}

/// The heading of the lines of what else was said: the pack's, or the telling pack's "meanwhile" where the pack says none.
pub(super) fn also_title(tab:&Tab)->String {
    let said=&tab.saved.story_program.definition.glue.also_this_stretch;
    if said.is_empty() {fill(tab,"meanwhile-title",&[])} else {said.clone()}
}

/// The events a card's own lines stand on: its core and the stages it tells as beats, reasons and costs. The scores it was reckoned from (the
/// calls a leader sounded, the hearers of a rumour) rest on more, and chips for those would say things the lines do not.
fn shown(card:&Card)->Vec<EventId> {
    let mut events=vec![card.core];
    events.extend(card.beats.iter().map(|beat|beat.event).chain(card.feels.iter().map(|feel|feel.event)).chain(card.whys.iter().map(|why|why.event)));
    let mut seen=HashSet::new();
    events.retain(|event|seen.insert(*event));
    events.truncate(CHIPPED);
    events
}

/// How the lord fell, when the card is the story of a march that took one: the fall the card rests on, as the fight records it.
fn fall_of<'a>(tab:&'a Tab,card:&Card)->Option<&'a a2_analysis::episodes::Fall> {
    tab.told.falls.iter().find(|fall|card.events.contains(&fall.event))
}

/// A card's lead. The card of a march that took a lord is led by how the fight ended, not by the card's own account of the march: the
/// card knows only who led and who went in, so it would credit the leader with a kill that was another's, or a dead man's. The fight
/// records who struck the last blow, who fell and who ran, and the lead says it.
fn lead_of(tab:&Tab,card:&Card)->String {
    match fall_of(tab,card) {
        Some(fall)=>super::told::fall_said(&tab.saved,fall),
        None=>tokens(&card.lead),
    }
}

/// A card's lead and dek as one passage. The dek of a march that took a lord counts the calls that mustered it, which the raid's own sheet tells.
fn passage(tab:&Tab,card:&Card)->String {
    let mut text=lead_of(tab,card);
    if fall_of(tab,card).is_none() {
        if let Some(dek)=&card.dek {let dek=tokens(dek);if !dek.is_empty() {text.push(' ');text.push_str(&dek);}}
    }
    text
}

/// Titles that are unique within a tab and equal in every tab: a second card of a title is told by the day its core fell on.
pub(super) fn titles(tab:&Tab,cards:&[&Card])->Vec<String> {
    let world=&tab.saved.world;
    let mut seen=HashMap::<String,usize>::new();
    for card in cards {*seen.entry(card.title.text.clone()).or_default()+=1;}
    cards.iter().map(|card|{
        let title=card.title.text.clone();
        if seen[&title]>1 {format!("{title}, day {}",world.chronicle[card.core.index()].time.day())} else {title}
    }).collect()
}

/// What a reason of a card is called. Only a motive is a why: what came before and the circumstance an act was done in are told under their own
/// names, so that a fact is never offered as a cause.
fn why_label(kind:WhyKind)->&'static str {
    match kind {WhyKind::Motive=>"Why",WhyKind::Precedent=>"Before",WhyKind::Circumstance=>"Background"}
}

/// A card as a chapter. `elsewhere` holds the events another chapter already tells (a death has a card of its own) with that chapter's place and
/// title; a line resting on one of them is a link to it and is not told again.
pub(super) fn chapter(tab:&Tab,card:&Card,title:String,elsewhere:&HashMap<EventId,(usize,String)>)->Chapter {
    let saved=&tab.saved;let world=&saved.world;
    let mut chapter=Chapter::new(title);
    let core=&world.chronicle[card.core.index()];
    let place=match a2_analysis::floors::of_location(&saved.content,core.location).map(|floor|floor.number) {
        Some(floor)=>fill(tab,"thread-where",&[("{place}",ltok(core.location)),("{floor}",floor.to_string())]),
        None=>fill(tab,"thread-where-bare",&[("{place}",ltok(core.location))]),
    };
    let days=card.events.iter().map(|id|world.chronicle[id.index()].time.day());
    let (first,last)=(days.clone().min().unwrap_or(0),days.max().unwrap_or(0));
    let when=if first==last {fill(tab,"thread-days-one",&[("{day}",first.to_string())])} else {fill(tab,"thread-days",&[("{first}",first.to_string()),("{last}",last.to_string())])};
    chapter.add(fill(tab,"thread-meta",&[("{where}",place),("{when}",when),("{cast}",roster(&world.telling,card.principals.len(),|at|ptok(card.principals[at])))]),[card.core]);
    // The beats another chapter tells are a link to it. The clear and the last blow are told in the lead, with the spoils, so that the
    // kill comes first and once.
    let in_the_lead:Vec<EventId>=fall_of(tab,card).into_iter().flat_map(|fall|std::iter::once(fall.event).chain(fall.struck.map(|(_,id)|id))).collect();
    // A widowing is the death told again: the lead says whom was lost and the death's own line says how, and the marriage is the card's
    // reason. A card that holds the death does not hold the widowing as a line of its own.
    let kind_of=|event:EventId|saved.content.runtime.chronicle_name(world.chronicle[event.index()].kind);
    let holds_the_death=card.beats.iter().any(|beat|kind_of(beat.event)==Some(a2_content::runtime::ChronicleName::Death));
    let beats:Vec<&a2_analysis::cards::CardBeat>=card.beats.iter()
        .filter(|beat|!elsewhere.contains_key(&beat.event)&&!in_the_lead.contains(&beat.event)&&!(holds_the_death&&kind_of(beat.event)==Some(a2_content::runtime::ChronicleName::Widowed))).collect();
    let linked=card.beats.iter().find_map(|beat|elsewhere.get(&beat.event));
    let lead=match linked {
        Some((at,title))=>fill(tab,"front-linked",&[("{sentence}",lead_of(tab,card)),("{link}",htok(*at,title))]),
        None=>lead_of(tab,card),
    };
    chapter.add(lead,[card.core]);
    // The dek of a march that took a lord counts the calls that mustered it: the raid's own sheet tells them.
    if fall_of(tab,card).is_none() {
        if let Some(dek)=&card.dek {let dek=tokens(dek);if !dek.is_empty() {chapter.add(dek,[card.core]);}}
    }
    let mut seen=BTreeSet::new();
    for beat in beats {
        let day=world.chronicle[beat.event.index()].time.day();
        let text=tokens(&beat.told);
        let text=if seen.insert(day) {fill(tab,"thread-stage",&[("{day}",day.to_string()),("{sentence}",text)])} else {text};
        chapter.add(text,[beat.event]);
    }
    // Reasons are told as the record gives them; where it gives none, the card says what it lacks.
    for why in card.whys.iter().filter(|why|why.kind!=WhyKind::Motive||!tokens(&why.told).is_empty()) {
        chapter.paragraphs.push(ChapterParagraph {text:tokens(&why.told),evidence:vec![why.event],claimless:false,label:Some(why_label(why.kind))});
    }
    if card.whys.is_empty() {
        if let Some(gap)=&card.gap {chapter.paragraphs.push(ChapterParagraph {text:gap.clone(),evidence:Vec::new(),claimless:false,label:Some("Why")});}
    }
    for feel in &card.feels {
        chapter.paragraphs.push(ChapterParagraph {text:tokens(&feel.told),evidence:vec![feel.event],claimless:false,label:Some("Cost")});
    }
    // The ending is the dek's own words when the dek tells it; otherwise it is a line of its own.
    if let Some(outcome)=&card.outcome {
        let ending=tokens(outcome);
        if !ending.is_empty()&&!card.dek.as_ref().is_some_and(|dek|tokens(dek).contains(&ending)) {
            chapter.paragraphs.push(ChapterParagraph {text:ending,evidence:Vec::new(),claimless:false,label:Some("Ending")});
        }
    }
    chapter
}

/// A card that is a chapter, as the front page has it: its passage with a link to its chapter, resting on what it rests on. The front page
/// leads with the cards of tier A, and tells a fall of a floor's lord by the card that tells it, whatever its tier.
pub(super) struct Lead {pub(super) text:String,pub(super) evidence:Vec<EventId>,pub(super) events:HashSet<EventId>,pub(super) tier_a:bool}

/// The leads of the chapters `cards` are, which stand from the third chapter on (after the overview and the front page), in the same order.
pub(super) fn leads(tab:&Tab,ranked:&Ranked,cards:&[&Card],titles:&[String])->Vec<Lead> {
    let led=ranked.tier(Tier::A).count().min(cards.len());
    cards.iter().zip(titles).enumerate().map(|(at,(card,title))|Lead {
        text:fill(tab,"front-linked",&[("{sentence}",passage(tab,card)),("{link}",htok(2+at,title))]),
        evidence:shown(card),
        events:card.events.iter().copied().collect(),
        tier_a:at<led,
    }).collect()
}

/// The cards of tier C, and those of tiers A and B there was no room to make chapters of, a line each: the lead and the dek, resting on the
/// events the card rests on, worth its score.
pub(super) fn lines(tab:&Tab,ranked:&Ranked,chapters:usize)->Vec<Story> {
    ranked.tier(Tier::A).chain(ranked.tier(Tier::B)).skip(chapters).chain(ranked.tier(Tier::C)).map(|card|{
        // The events the lines stand on come first, since a line offers chips for the first few of its evidence; the rest are claimed with them.
        let mut evidence=shown(card);
        let seen:HashSet<EventId>=evidence.iter().copied().collect();
        evidence.extend(card.events.iter().copied().filter(|event|!seen.contains(event)));
        Story {text:passage(tab,card),evidence,weight:card.score.total}
    }).collect()
}

/// Every event the chapters and the front page of these cards tell.
pub(super) fn events(cards:&[&Card])->HashSet<EventId> {cards.iter().flat_map(|card|card.events.iter().copied()).collect()}

/// Every event any card of the tab rests on, whether the page has room for the card or not: a scene a storylet has told as itself is not told
/// again as a thread of the grouping, so that the page's room goes to what no storylet has.
pub(super) fn covered(ranked:&Ranked)->HashSet<EventId> {ranked.placed.iter().flat_map(|placed|placed.card.events.iter().copied()).collect()}

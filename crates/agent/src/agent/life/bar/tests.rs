use super::*;
use a2_base::ids::{FactKindId, ItemKindId, LocationId, MessageId, PlayerId};
use a2_base::SimTime;
use a2_content::{BarDef, FactKindDef, FactType};
use a2_protocol::*;
use crate::agent::fixtures::{pack, subjective, trace, view};

/// The fixture's facts priced, an `ingredient-harm` fact beside them, and bars that post two
/// rumours and weigh news for resale at half as much again.
fn priced() -> Content {
    let mut content = pack();
    content.bar = BarDef { rumour_lines: 2, rumour_resale: 1500 };
    content.facts[1].price = 30;
    content.facts[2].price = 60;
    content.facts.push(FactKindDef { id: FactKindId(3), name: "ingredient-harm".into(), args: vec![], value: FactType::Level, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 20, lie_allowed: false, truth: None, track: false });
    content
}
fn fact(kind: u16, a: u32, b: u32) -> FactRef { FactRef { kind: FactKindId(kind), a, b } }
fn held(fact: FactRef, value: i32, confidence: i32) -> BeliefStatus {
    BeliefStatus { retained_confidence: Permille::new(confidence), evidence: Default::default(), fact, value, confidence: Permille::new(confidence), source: BeliefSource::Observed, learned: SimTime::ZERO, last_confirmed: SimTime::ZERO, hops: 0 }
}
fn offered(actor: &Observation, content: &Content) -> Vec<Candidate> {
    let mut content = content.clone();
    let subject = subjective(actor, &mut content);
    candidates(&Deliberation::new(&subject, &content), &content)
}
fn bar_kept(actor: &Observation, rumours: Vec<RumourLine>) -> CounterStatus {
    CounterStatus { at: actor.me.location, kind: CounterKind::Bar, menu: vec![MenuLine { kind: ItemKindId(0), price: 5 }], shift: 6, served: 0, takings: 0, rumours }
}

#[test]
fn a_keeper_posts_the_dearest_news_they_hold_and_a_patron_buys_what_bears_on_them() {
    let content = priced();
    // A bartender who holds a danger, a way and a warning surely, and a second danger too faintly to sell.
    let mut keeper = view();
    keeper.beliefs = vec![held(fact(1, 1, 0), 3, 1000), held(fact(1, 2, 0), 4, 300), held(fact(2, 1, 2), 40, 1000), held(fact(3, 5, 0), 1, 800)];
    keeper.me.counter = Some(bar_kept(&keeper, Vec::new()));
    let posted = vec![RumourLine { fact: fact(1, 1, 0), price: 30 }, RumourLine { fact: fact(2, 1, 2), price: 60 }];
    assert_eq!(offered(&keeper, &content), [Candidate { score: 0, acts: vec![Act::PostRumours { rumours: posted.clone() }], action: None }], "the two dearest, each at what it is worth at the confidence held");
    keeper.me.counter = Some(bar_kept(&keeper, posted.clone()));
    assert!(offered(&keeper, &content).is_empty(), "what is posted already is not posted again");
    // A patron at the bar holding a mushroom the bar sells a warning about buys the warning, and only that.
    let warning = RumourLine { fact: fact(3, 5, 0), price: 16 };
    let mut patron = view();
    patron.me.col = 1000;
    patron.here.life.counters = vec![CounterQuote { keeper: PlayerId(7), kind: CounterKind::Bar, servings: Vec::new(), places: 4, rumours: vec![RumourLine { fact: fact(1, 1, 0), price: 30 }, warning.clone()] }];
    assert!(offered(&patron, &content).is_empty(), "nothing posted bears on someone who holds nothing it speaks of");
    patron.me.larder.pantry = vec![Graded { kind: ItemKindId(5), grade: 2, qty: 1 }];
    assert_eq!(offered(&patron, &content), [Candidate { score: 20, acts: vec![Act::BuyRumour { keeper: PlayerId(7), fact: warning.fact.clone() }], action: None }]);
    // Taking the thing for harmless, too faintly for a plan to rest on, is no reason not to ask.
    patron.beliefs = vec![held(fact(3, 5, 0), 0, 100)];
    assert_eq!(offered(&patron, &content).len(), 1);
    // Knowing it already, or with no place left at the bar, they buy nothing.
    patron.beliefs = vec![held(fact(3, 5, 0), 1, 900)];
    assert!(offered(&patron, &content).is_empty());
    patron.beliefs.clear();
    patron.here.life.counters[0].places = 0;
    assert!(offered(&patron, &content).is_empty());
}

#[test]
fn a_bartender_weighs_news_they_lack_at_what_it_will_fetch() {
    let content = priced();
    let offer = |actor: &mut Observation| {
        actor.inbox = vec![InboxMessage { id: MessageId(0), from: PlayerId(1), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::Exchange { give: Bundle { goods: vec![Good::Fact { fact: fact(2, 1, 2) }] }, want: Bundle { goods: vec![Good::Col { amount: 40 }] }, at: LocationId(0), window: Window { start: SimTime::ZERO, end: SimTime(600) } }), via: None, appeal: 0 }];
        trace(actor, &content).proposals.remove(0).utility
    };
    let mut patron = view();
    patron.me.col = 1000;
    let plain = offer(&mut patron);
    let mut bartender = patron.clone();
    bartender.me.counter = Some(bar_kept(&bartender, Vec::new()));
    assert!(offer(&mut bartender) > plain, "the news sells again over the counter");
}

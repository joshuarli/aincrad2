use super::*;
fn world()->World {
    let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=8;content.population.cast=false;content.resolve_runtime().unwrap();
    let mut world=World::new(&content,&a2_cardinal::battle::compile_battle(&directory).unwrap(),71);
    let town=world.content.locations.iter().find(|location|location.kind==LocationKind::Town).unwrap().id;
    for person in &mut world.players {person.body.location=town;person.beliefs.clear();person.activity=None;}
    world
}
fn coins(amount:u32)->Bundle {Bundle {goods:vec![Good::Col {amount}]}}
fn crime_key(world:&World,person:PlayerId)->FactKey {world.deed_key(person,"thief")}
#[test]
fn unseen_theft_moves_col_without_teaching_the_victim_or_marking_the_thief() {
    let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
    let (thief,victim)=(PlayerId(0),PlayerId(1));let purse=world.players[0].wallet;let victims=world.players[1].wallet;
    world.lift(thief,victim,coins(10)).unwrap();let key=crime_key(&world,thief);
    assert_eq!((world.players[0].wallet,world.players[1].wallet),(purse+10,victims-10));
    assert_eq!(world.players[0].renown.mark,Mark::Clear);assert!(world.crimes.ledger[0].witnesses.is_empty());
    assert!(world.knowledge_of(victim,&key).is_none());assert!(world.knowledge_of(thief,&key).is_some());
    assert!(world.subjective_crime(thief).attempted_today);world.ledger.validate(&world.ledger_holdings()).unwrap();
}
#[test]
fn seen_theft_has_direct_evidence_and_testimony_can_post_it() {
    let mut world=world();let rules=&mut std::sync::Arc::make_mut(&mut world.content).crime;rules.lift_notice=1000;rules.accusation_base=1000;rules.accusation_threshold=1;
    let remote=world.content.locations.iter().find(|location|location.id!=world.players[0].body.location).unwrap().id;
    for (raw,person) in world.players.iter_mut().enumerate() {person.sheet.traits.clear();person.conditions.clear();if raw>1 {person.body.location=remote;}}
    let (thief,witness)=(PlayerId(0),PlayerId(1));world.lift(thief,witness,coins(10)).unwrap();
    let key=crime_key(&world,thief);assert!(world.knowledge_of(witness,&key).is_some());
    world.accuse(witness,thief,key.into()).unwrap();assert_eq!(world.players[0].renown.mark,Mark::Orange);
    let accusation=&world.crimes.accusations[0];assert!(!world.chronicle[accusation.event.index()].reasons.iter().filter(|reason|matches!(reason.reference,ReasonRef::Event(_))).collect::<Vec<_>>().is_empty());
    assert_eq!(world.subjective_crime(witness).postings[0].person,thief);
}
#[test]
fn duplicated_theft_bundle_fails_without_moving_money() {
    let mut world=world();let purse=world.players[1].wallet;let before=world.snapshot();
    assert_eq!(world.lift(PlayerId(0),PlayerId(1),Bundle {goods:vec![Good::Col {amount:purse},Good::Col {amount:purse}]}),Err(Failure::InsufficientCol));
    assert_eq!(world.snapshot(),before);
}
#[test]
fn a_store_theft_moves_a_stowed_piece_without_revealing_its_hidden_taker() {
    let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.take_notice=0;
    let (thief,owner)=(PlayerId(0),PlayerId(1));let home=world.content.dwellings[0].id;let at=world.content.dwellings[0].location;
    world.dwellings[home.index()].tenants=vec![thief,owner];
    for person in [thief,owner] {world.players[person.index()].home.dwelling=Some(home);world.players[person.index()].body.location=at;}
    let kind=world.content.books.first().unwrap().item;let item=world.create_item(kind,owner,crate::ledger::Source::Birth);let goods=Bundle {goods:vec![Good::Item {item}]};
    world.stow(owner,&goods).unwrap();world.steal(thief,StoreTarget::Home(home),goods).unwrap();
    assert!(world.dwellings[home.index()].store.is_empty());assert_eq!(world.items[item.index()].owner,ItemOwner::Player(thief));
    assert!(world.crimes.ledger[0].witnesses.is_empty());assert!(world.knowledge_of(owner,&crime_key(&world,thief)).is_none());world.ledger.validate(&world.ledger_holdings()).unwrap();
}
#[test]
fn an_open_robbery_teaches_its_victim_and_conserves_the_taken_col() {
    let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.robbery_fear=0;let (robber,victim)=(PlayerId(0),PlayerId(1));let before=(world.players[0].wallet,world.players[1].wallet);
    world.rob(robber,victim,coins(1)).unwrap();assert_eq!((world.players[0].wallet,world.players[1].wallet),(before.0+1,before.1-1));
    assert!(world.knowledge_of(victim,&world.deed_key(robber,"robber")).is_some());assert!(world.crimes.ledger[0].witnesses.contains(&victim));world.ledger.validate(&world.ledger_holdings()).unwrap();
}
#[test]
fn stolen_weapon_retains_owners_and_is_recognised_only_when_visible() {
    let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
    let (thief,victim)=(PlayerId(0),PlayerId(1));let item=world.players[1].weapon.unwrap();
    world.lift(thief,victim,Bundle {goods:vec![Good::Item {item}]}).unwrap();
    assert_eq!(world.items[item.index()].owner,ItemOwner::Player(thief));assert!(world.items[item.index()].owners.contains(&victim));
    world.recognise_stolen_items();assert!(world.crimes.ledger[0].recognised.is_empty());
    world.players[0].weapon=Some(item);world.recognise_stolen_items();
    assert!(world.crimes.ledger[0].recognised.contains(&(victim,item)));assert!(world.knowledge_of(victim,&crime_key(&world,thief)).is_some());
    world.validate_invariants().unwrap();
}
#[test]
fn bribed_silence_is_conserved_and_explicit_testimony_breaks_it() {
    let mut world=world();let (briber,witness)=(PlayerId(0),PlayerId(1));let key=crime_key(&world,briber);
    world.learn_with_causes(briber,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false},&[]);
    world.learn_with_causes(witness,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false},&[]);
    let at=world.players[0].body.location;let window=Window {start:world.time.plus_minutes(1),end:world.time.plus_minutes(60)};
    world.propose(briber,witness,Proposal::Bribe {amount:10,purpose:BribePurpose::Silence {fact:key.into()},at,window},None).unwrap();
    let message=*world.players[1].standing.inbox.last().unwrap();world.reply(witness,message,true).unwrap();world.time=world.time.plus_minutes(1);world.settle_commitments(briber);
    assert!(world.players[briber.index()].renown.karma<0&&world.players[witness.index()].renown.karma<0);
    assert!(!world.can_tell_crime_fact(witness,key));world.ledger.validate(&world.ledger_holdings()).unwrap();
    world.break_silence(witness,key);assert!(world.can_tell_crime_fact(witness,key));assert!(world.crimes.bribes[0].broken.is_some());
    world.ledger.validate(&world.ledger_holdings()).unwrap();
}
#[test]
fn posting_uses_held_denial_and_falls_without_reading_the_secret_ledger() {
    let mut world=world();let (person,accuser,answerer)=(PlayerId(0),PlayerId(1),PlayerId(2));let key=crime_key(&world,person);
    let rules=&mut std::sync::Arc::make_mut(&mut world.content).crime;rules.accusation_base=1000;rules.accusation_threshold=1;
    for (holder,value) in [(accuser,1),(answerer,0)] {world.learn(holder,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});}
    world.accuse(accuser,person,key.into()).unwrap();assert!(world.crimes.ledger.is_empty());
    world.answer_posting(answerer,PostingId(0),vec![key.into()]).unwrap();assert_eq!(world.players[0].renown.mark,Mark::Clear);assert!(world.crimes.postings[0].fell.is_some());
    assert!(world.knowledge_of(answerer,&world.deed_key(accuser,"false-accuser")).is_some());
}
#[test]
fn bounty_escrow_and_orange_penance_conserve_col() {
    let mut world=world();let (wanted,payer)=(PlayerId(0),PlayerId(1));world.mark_criminal(wanted,Mark::Orange);
    let before=world.ledger_holdings().col;world.post_bounty(payer,wanted,30).unwrap();assert_eq!(world.crime_col(),30);assert_eq!(world.ledger_holdings().col,before);
    world.ledger.validate(&world.ledger_holdings()).unwrap();
    world.validate_invariants().unwrap();
    std::sync::Arc::make_mut(&mut world.content).crime.penance_days=2;
    world.crime_day();assert_eq!(world.players[0].renown.mark,Mark::Orange);
    world.players[0].renown.restitution=0;world.time=world.time.plus_minutes(2*1440);world.crime_day();assert_eq!(world.players[0].renown.mark,Mark::Clear);
    world.mark_criminal(wanted,Mark::Red);world.time=world.time.plus_minutes(90*1440);world.crime_day();assert_eq!(world.players[0].renown.mark,Mark::Red);
}
#[test]
fn recognising_an_innocent_buyer_does_not_reveal_the_secret_previous_thief() {
    let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
    let (thief,victim,buyer)=(PlayerId(0),PlayerId(1),PlayerId(2));let item=world.players[1].weapon.unwrap();
    world.lift(thief,victim,Bundle {goods:vec![Good::Item {item}]}).unwrap();world.transfer_item(item,ItemOwner::Player(buyer));world.players[2].weapon=Some(item);
    world.recognise_stolen_items();assert!(world.knowledge_of(victim,&crime_key(&world,thief)).is_none());
    assert!(world.knowledge_of(victim,&crime_key(&world,buyer)).is_some());
}
#[test]
fn refusing_a_bribe_keeps_the_money_and_learns_the_offer() {
    let mut world=world();let (briber,witness)=(PlayerId(0),PlayerId(1));let key=crime_key(&world,briber);
    world.learn(briber,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});
    let before=world.players.iter().map(|person|person.wallet).collect::<Vec<_>>();let at=world.players[0].body.location;
    let window=Window {start:world.time.plus_minutes(1),end:world.time.plus_minutes(60)};
    world.propose(briber,witness,Proposal::Bribe {amount:10,purpose:BribePurpose::Silence {fact:key.into()},at,window},None).unwrap();let message=*world.players[1].standing.inbox.last().unwrap();
    world.reply(witness,message,false).unwrap();assert_eq!(world.players.iter().map(|person|person.wallet).collect::<Vec<_>>(),before);
    assert!(world.knowledge_of(witness,&world.deed_key(briber,"briber")).is_some());assert!(world.crimes.bribes.is_empty());
}
#[test]
fn a_false_testimony_offer_reveals_no_reply_until_its_recipient_accepts() {
    let mut world=world();let (briber,witness)=(PlayerId(0),PlayerId(1));let key=crime_key(&world,briber);let at=world.players[0].body.location;
    for (who,value) in [(briber,1),(witness,0)] {world.learn(who,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});}
    let window=Window {start:world.time.plus_minutes(1),end:world.time.plus_minutes(60)};
    world.propose(briber,witness,Proposal::Bribe {amount:10,purpose:BribePurpose::FalseWitness {fact:key.into(),value:0},at,window},None).unwrap();
    let message=*world.players[1].standing.inbox.last().unwrap();let before=world.snapshot();assert_eq!(world.reply(witness,message,true),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
    assert_eq!(world.knowledge_of(briber,&key).unwrap().value,1);assert!(world.crimes.bribes.is_empty());
}
#[test]
fn orange_restitution_returns_a_recognised_unique_item_before_clearing() {
    let mut world=world();let rules=&mut std::sync::Arc::make_mut(&mut world.content).crime;rules.lift_notice=1000;rules.accusation_base=1000;rules.accusation_threshold=1;rules.penance_days=2;
    let remote=world.content.locations.iter().find(|location|location.id!=world.players[0].body.location).unwrap().id;
    for (raw,person) in world.players.iter_mut().enumerate() {person.sheet.traits.clear();person.conditions.clear();if raw>1 {person.body.location=remote;}}
    let (thief,victim)=(PlayerId(0),PlayerId(1));let item=world.players[1].weapon.unwrap();
    world.lift(thief,victim,Bundle {goods:vec![Good::Item {item}]}).unwrap();world.accuse(victim,thief,crime_key(&world,thief).into()).unwrap();
    world.time=world.time.plus_minutes(2*1440);world.crime_day();
    assert_eq!(world.items[item.index()].owner,ItemOwner::Player(victim));assert_eq!(world.players[0].renown.mark,Mark::Clear);
    assert!(world.crimes.postings[0].fell.is_none());assert!(world.crimes.postings[0].penance.is_some());world.ledger.validate(&world.ledger_holdings()).unwrap();
}

#[test]
fn npc_quotes_and_settlement_use_public_terms_not_carrier_knowledge() {
    let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
    let (thief,victim,innocent)=(PlayerId(0),PlayerId(1),PlayerId(2));let piece=world.players[victim.index()].weapon.unwrap();let kind=world.items[piece.index()].kind;
    world.lift(thief,victim,Bundle {goods:vec![Good::Item {item:piece}]}).unwrap();
    let expected=world.vendor_payment(thief,u32::from(world.content.items[kind.index()].sell_price));
    let quoted=world.observe(thief).here.vendors.into_iter().find_map(|vendor|vendor.buyback.iter().find(|quote|quote.kind==kind).map(|quote|(vendor.vendor,quote.unit_price))).unwrap();
    assert_eq!(quoted.1,expected);
    let mut sold=world.clone();let purse=sold.players[0].wallet;let report=sold.apply(thief,a2_protocol::Turn {acts:vec![a2_protocol::Act::Sell {vendor:quoted.0,item:kind,qty:1}],action:a2_protocol::Action::Wait {minutes:1}});
    assert!(report.act_failures.is_empty());assert_eq!(sold.players[0].wallet,purse+expected);sold.ledger.validate(&sold.ledger_holdings()).unwrap();
    world.transfer_item(piece,ItemOwner::Player(innocent));
    let ordinary=world.vendor_payment(innocent,u32::from(world.content.items[kind.index()].sell_price));
    let quote=world.observe(innocent).here.vendors.into_iter().find_map(|vendor|vendor.buyback.iter().find(|quote|quote.kind==kind).map(|quote|(vendor.vendor,quote.unit_price))).unwrap();
    assert_eq!(quote.1,ordinary);
    let purse=world.players[2].wallet;let report=world.apply(innocent,a2_protocol::Turn {acts:vec![a2_protocol::Act::Sell {vendor:quote.0,item:kind,qty:1}],action:a2_protocol::Action::Wait {minutes:1}});
    assert!(report.act_failures.is_empty());assert_eq!(world.players[2].wallet,purse+ordinary);world.ledger.validate(&world.ledger_holdings()).unwrap();
}

#[test]
fn an_orange_cursor_removes_the_town_services_that_will_not_admit_its_holder() {
    let mut world=world();let actor=PlayerId(0);assert!(!world.observe(actor).here.vendors.is_empty());world.mark_criminal(actor,Mark::Orange);let seen=world.observe(actor);
    assert!(seen.here.inn.is_none());assert!(seen.here.vendors.is_empty());assert!(seen.here.life.care.healer.is_none());
}

#[test]
fn ordinary_theft_feels_remorse_but_an_innate_evil_nature_does_not() {
    let mut ordinary=world();std::sync::Arc::make_mut(&mut ordinary.content).crime.lift_notice=0;
    let evil=ordinary.content.runtime.trait_kind(a2_content::runtime::TraitName::Evil).unwrap();ordinary.players[0].sheet.traits.retain(|(kind,_)|*kind!=evil);ordinary.players[0].nerve.stress=0;
    let mut untroubled=ordinary.clone();untroubled.players[0].sheet.hold(evil,1);
    ordinary.lift(PlayerId(0),PlayerId(1),coins(1)).unwrap();untroubled.lift(PlayerId(0),PlayerId(1),coins(1)).unwrap();
    assert!(ordinary.players[0].nerve.stress>0);assert_eq!(untroubled.players[0].nerve.stress,0);
    assert!(ordinary.players[0].renown.karma<0&&untroubled.players[0].renown.karma<0);
}

#[test]
fn a_kept_loan_enters_the_secret_ledger_without_telling_the_lender_its_custody() {
    let mut world=world();let (lender,borrower)=(PlayerId(0),PlayerId(1));let at=world.players[0].body.location;
    let kind=world.content.books.first().unwrap().item;let book=world.create_item(kind,lender,crate::ledger::Source::Birth);
    let window=Window {start:world.time.plus_minutes(1),end:world.time.plus_minutes(60)};
    world.propose(lender,borrower,Proposal::Loan {item:book,at,window},None).unwrap();let message=*world.players[borrower.index()].standing.inbox.last().unwrap();world.reply(borrower,message,true).unwrap();
    world.time=world.time.plus_minutes(1);world.settle_commitments(lender);assert_eq!(world.items[book.index()].owner,ItemOwner::Player(borrower));
    world.players[borrower.index()].body.location=world.content.locations.iter().find(|location|!location.safe).unwrap().id;world.time=world.time.plus_minutes(60);world.queue.clear();world.deadline(CommitmentId(0));
    assert!(world.crimes.ledger.iter().any(|crime|crime.thief==borrower&&crime.goods.goods==vec![Good::Item {item:book}]));
    assert!(world.knowledge_of(lender,&crime_key(&world,borrower)).is_none());assert_eq!(world.players[borrower.index()].renown.mark,Mark::Clear);
    world.ledger.validate(&world.ledger_holdings()).unwrap();
}
#[test]
fn first_time_witness_is_invariant_to_secret_previous_thefts() {
    let mut clean=world();let mut secret=clean.clone();let thief=PlayerId(0);let witness=PlayerId(1);let deed=secret.crime_deed("thief");
    secret.players[0].renown.deeds=vec![0;secret.content.deeds.len()];secret.players[0].renown.deeds[deed.index()]=17;
    for state in [&mut clean,&mut secret] {std::sync::Arc::make_mut(&mut state.content).crime.lift_notice=u16::MAX;for person in &mut state.players {person.sheet.traits.clear();person.conditions.clear();}state.lift(thief,witness,coins(1)).unwrap();}
    let key=crime_key(&clean,thief);assert_eq!(clean.knowledge_of(witness,&key),secret.knowledge_of(witness,&key));assert_eq!(clean.knowledge_of(witness,&key).unwrap().value,1);
}
#[test]
fn buyer_quote_ignores_seller_only_hidden_theft_knowledge() {
    let mut world=world();let seller=PlayerId(0);let item=world.players[1].weapon.unwrap();world.transfer_item(item,ItemOwner::Player(seller));
    let before=world.npc_sale_item_price(seller,item);let key=crime_key(&world,seller);
    world.learn(seller,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});
    assert_eq!(world.npc_sale_item_price(seller,item),before);
}
#[test]
fn an_unnoticed_theft_is_absent_from_the_victims_journal_as_well_as_beliefs() {
    let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;world.lift(PlayerId(0),PlayerId(1),coins(1)).unwrap();
    assert!(world.journal(PlayerId(1)).iter().all(|entry|world.content.runtime.chronicle_name(entry.kind)!=Some(a2_content::runtime::ChronicleName::Stole)));assert!(world.journal(PlayerId(0)).iter().any(|entry|world.content.runtime.chronicle_name(entry.kind)==Some(a2_content::runtime::ChronicleName::Stole)));
}
fn last_event<'a>(world:&'a World,name:&str)->&'a crate::state::ChronicleEvent {
    world.chronicle.iter().rev().find(|event|world.content.chronicle_kinds[event.kind.index()].name==name).unwrap_or_else(||panic!("no {name} event"))
}
fn deed_belief(world:&mut World,who:PlayerId,key:crate::state::FactKey) {
    world.learn(who,crate::state::Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:a2_base::Permille::ONE,source:crate::state::Source::Observed,hops:0,learned:world.time,contested:false});
}
fn offer_silence(world:&mut World,briber:PlayerId,witness:PlayerId,amount:u32)->crate::state::FactKey {
    let key=crime_key(world,briber);
    for who in [briber,witness] {deed_belief(world,who,key);}
    let at=world.players[briber.index()].body.location;
    let window=a2_protocol::Window {start:world.time.plus_minutes(1),end:world.time.plus_minutes(60)};
    world.propose(briber,witness,a2_protocol::Proposal::Bribe {amount,purpose:BribePurpose::Silence {fact:key.into()},at,window},None).unwrap();
    key
}
#[test]
fn an_offered_bribe_records_the_belief_of_the_deed_it_would_bury() {
    let mut world=world();
    let key=offer_silence(&mut world,PlayerId(0),PlayerId(1),50);
    assert_eq!(last_event(&world,"bribe-offered").reasons,vec![Reason {reference:ReasonRef::Belief(key.into()),weight:1000}]);
}
#[test]
fn a_taken_bribe_records_greed_for_it_and_the_sum_over_the_price() {
    let mut world=world();let (briber,witness)=(PlayerId(0),PlayerId(1));
    let greed=world.content.runtime.trait_kind(a2_content::runtime::TraitName::Greed).unwrap();
    world.players[1].mind.traits=vec![a2_protocol::TraitStatus {kind:greed,value:a2_base::Permille::new(700)}];
    let key=offer_silence(&mut world,briber,witness,100);
    let message=*world.players[1].standing.inbox.last().unwrap();world.reply(witness,message,true).unwrap();
    world.time=world.time.plus_minutes(1);world.settle_commitments(briber);
    let price=i32::from(world.content.crime.bribe_price);
    let reasons=&last_event(&world,"bribe-taken").reasons;
    assert!(reasons.contains(&Reason {reference:ReasonRef::Trait(greed),weight:700}),"{reasons:?}");
    assert!(reasons.contains(&Reason {reference:ReasonRef::Belief(key.into()),weight:100-price}),"{reasons:?}");
}
#[test]
fn a_refused_bribe_records_the_nature_that_will_not_sell_and_the_sum_short_of_the_price() {
    let mut world=world();let (briber,witness)=(PlayerId(0),PlayerId(1));
    let vain=world.content.runtime.trait_kind(a2_content::runtime::TraitName::Vain).unwrap();world.players[1].sheet.hold(vain,1);
    let key=offer_silence(&mut world,briber,witness,10);
    let message=*world.players[1].standing.inbox.last().unwrap();world.reply(witness,message,false).unwrap();
    let price=i32::from(world.content.crime.bribe_price);
    let reasons=&last_event(&world,"bribe-refused").reasons;
    assert!(reasons.contains(&Reason {reference:ReasonRef::Trait(vain),weight:-1000}),"{reasons:?}");
    assert!(reasons.contains(&Reason {reference:ReasonRef::Belief(key.into()),weight:10-price}),"{reasons:?}");
}
#[test]
fn a_refused_challenge_records_the_name_the_challenger_has_with_the_refuser() {
    let mut world=world();let (challenger,refuser)=(PlayerId(0),PlayerId(1));
    let key=crime_key(&world,challenger);deed_belief(&mut world,refuser,key);
    let boldness=world.content.runtime.trait_kind(a2_content::runtime::TraitName::Boldness).unwrap();
    world.players[1].mind.traits=vec![a2_protocol::TraitStatus {kind:boldness,value:a2_base::Permille::new(300)}];
    let at=world.players[0].body.location;
    let window=a2_protocol::Window {start:world.time,end:world.time.plus_minutes(60)};
    world.propose_duel(challenger,refuser,a2_protocol::DuelTerms::FirstBlood,true,at,&window,None).unwrap();
    world.refused_duel(CommitmentId(0));
    let reasons=&last_event(&world,"duel-refused").reasons;
    assert!(reasons.contains(&Reason {reference:ReasonRef::Trait(boldness),weight:300}),"{reasons:?}");
    assert!(reasons.iter().any(|reason|matches!(&reason.reference,ReasonRef::Belief(fact) if crate::state::FactKey::from(fact)==key&&reason.weight<0)),"a thief's name weighs against taking up their challenge: {reasons:?}");
}
#[test]
fn a_reach_into_a_thin_purse_takes_all_it_holds_and_an_empty_one_is_refused() {
    let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
    let (thief,victim)=(PlayerId(0),PlayerId(1));world.players[1].wallet=7;let purse=world.players[0].wallet;
    world.lift(thief,victim,coins(50)).unwrap();
    assert_eq!((world.players[0].wallet,world.players[1].wallet),(purse+7,0));
    assert_eq!(world.crimes.ledger[0].goods,coins(7));assert_eq!(world.chronicle[world.crimes.ledger[0].event.index()].value,7);
    assert_eq!(world.lift(thief,victim,coins(50)),Err(Failure::InsufficientCol));
}
#[test]
fn a_lift_records_what_weighed_with_the_thief_and_the_leading_ground() {
    for (ground,weights) in [(1,[1000,0,0,0]),(2,[0,1000,0,0]),(3,[0,0,1000,0]),(4,[0,0,0,1000])] {
        let mut world=world();let rules=&mut std::sync::Arc::make_mut(&mut world.content).crime;rules.lift_notice=0;
        [rules.theft_weight_resentment,rules.theft_weight_purse,rules.theft_weight_unnoticed,rules.theft_weight_alone]=weights;
        // A grudge held against the person is what resentment weighs.
        let tie=world.players[0].relations.iter().position(|tie|tie.to==PlayerId(1));
        match tie {Some(slot)=>world.players[0].relations[slot].affinity=a2_base::Signed::new(-600),None=>{
            let mut sour=crate::state::Relationship {reliability:[0;4],routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(1),familiarity:Permille::ONE,trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(-600),respect:Permille::ZERO,friend:false,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None};
            sour.familiarity=Permille::ONE;let at=world.players[0].relations.partition_point(|tie|tie.to<PlayerId(1));world.players[0].relations.insert(at,sour);
        }}
        world.lift(PlayerId(0),PlayerId(1),coins(5)).unwrap();
        let record=&world.crimes.ledger[0];let terms=record.weighed.expect("a lift from a person is weighed");
        assert_eq!(terms.resentment,600);
        assert_eq!(world.chronicle[record.event.index()].second,Some(ground),"weights {weights:?}");
    }
}
#[test]
fn a_store_theft_was_not_weighed_and_names_no_ground() {
    let mut world=world();std::sync::Arc::make_mut(&mut world.content).crime.take_notice=0;
    let (thief,owner)=(PlayerId(0),PlayerId(1));let home=world.content.dwellings[0].id;let at=world.content.dwellings[0].location;
    world.dwellings[home.index()].tenants=vec![thief,owner];
    for person in [thief,owner] {world.players[person.index()].home.dwelling=Some(home);world.players[person.index()].body.location=at;}
    let kind=world.content.books.first().unwrap().item;let item=world.create_item(kind,owner,crate::ledger::Source::Birth);let goods=Bundle {goods:vec![Good::Item {item}]};
    world.stow(owner,&goods).unwrap();world.steal(thief,StoreTarget::Home(home),goods).unwrap();
    let record=&world.crimes.ledger[0];assert!(record.weighed.is_none());assert_eq!(world.chronicle[record.event.index()].second,None);
}
#[test]
fn the_resolver_weighs_a_lift_on_the_sight_the_deciding_thief_had() {
    let mut world=world();
    // Company, a grudge and a drawn weapon, so every term of the sight is exercised.
    let sour=crate::state::Relationship {reliability:[0;4],routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(1),familiarity:Permille::ONE,trust:a2_base::Signed::new(-300),affinity:a2_base::Signed::new(-600),respect:Permille::ZERO,friend:false,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None};
    world.players[0].relations.retain(|tie|tie.to!=PlayerId(1));let at=world.players[0].relations.partition_point(|tie|tie.to<PlayerId(1));world.players[0].relations.insert(at,sour);
    let view=world.observe_view_minding(PlayerId(0),world.players[0].mind.status());
    let other=view.here.players.iter().find(|seen|seen.player==PlayerId(1)).expect("the other person is in sight").clone();
    assert!(other.weapon.is_some()&&view.here.players.len()>2);
    assert_eq!(theft::sight(&view,&world.content,&other),world.theft_sight(PlayerId(0),PlayerId(1)));
}
#[test]
fn a_theft_in_a_crowd_is_seen_by_no_more_eyes_than_a_company_has() {
    let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=120;content.population.cast=false;content.resolve_runtime().unwrap();
    let mut world=World::new(&content,&a2_cardinal::battle::compile_battle(&directory).unwrap(),71);
    let town=world.content.locations.iter().find(|location|location.kind==LocationKind::Town).unwrap().id;
    for person in &mut world.players {person.body.location=town;person.beliefs.clear();person.activity=None;person.sheet.traits.clear();person.conditions.clear();}
    std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=u16::MAX;
    let (thief,victim)=(PlayerId(0),PlayerId(1));
    world.lift(thief,victim,coins(10)).unwrap();
    let witnesses=&world.crimes.ledger[0].witnesses;
    assert_eq!(witnesses.len(),THEFT_EYES,"a sure notice is had by every eye drawn, and no more are drawn than a company holds");
    assert!(witnesses.windows(2).all(|pair|pair[0]<pair[1])&&!witnesses.contains(&thief));
    assert!(witnesses.iter().all(|witness|world.players[witness.index()].body.location==town));
}

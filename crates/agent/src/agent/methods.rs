//! Method binding, assumptions and persistent step advancement.
use super::*;

// Immediate purchases must still fit after other work changed the pack. Future
// purchases beyond a timed step are checked when that step is reached.
pub(super) fn planned_purchases_fit(view: &AgentView<'_>, content: &Content, intention: &IntentionStatus) -> bool {
    life::purchases_fit(view, content, intention.steps.iter().skip(usize::from(intention.step))
        .take_while(|step| matches!(step, BoundStep::Act(_)))
        .filter_map(|step| if let BoundStep::Act(act) = step { Some(act) } else { None }))
}

pub(super) fn hunt_fatigue_budget(view: &AgentView<'_>, content: &Content) -> u16 {
    content.tuning.emergency_fatigue.min(content.tuning.fatigue_penalty_at).saturating_sub(view.me.fatigue)
}

// An income hunt must finish its return and sale before recovery resets fatigue.
// Its stopping condition and ordinary combat recovery share the same hour budget.
pub(super) fn hunt_fatigue_budget_exhausted(view: &AgentView<'_>, content: &Content) -> bool {
    content.tuning.hunt_fatigue > 0 && hunt_fatigue_budget(view, content) < content.tuning.hunt_fatigue
}

pub(super) fn hunt_hours(view: &AgentView<'_>, content: &Content) -> u8 {
    let verb = content.runtime.verb(VerbName::Hunt).map(|id| &content.verbs[id.index()]).expect("hunt verb exists");
    let maximum = verb.max_minutes.min(content.tuning.max_episode_minutes);
    let max_hours = u8::try_from(mul_div(i64::from(maximum), 1, i64::from(MINUTES_PER_HOUR))).expect("hunt duration fits").max(1);
    let remaining = hunt_fatigue_budget(view, content);
    let affordable = if content.tuning.hunt_fatigue == 0 { max_hours } else {
        u8::try_from(mul_div(i64::from(remaining), 1, i64::from(content.tuning.hunt_fatigue)).min(i64::from(max_hours))).expect("bounded fatigue duration").max(1)
    };
    max_hours.min(affordable)
}

// Attendance lasts until the session ends. Wait for a join time that respects
// the session calendar, verb duration bounds and episode budget; keep the actual
// HangOut step in the intention so this intervening wait cannot complete it.
pub(super) fn tavern_attendance(view: &AgentView<'_>, content: &Content) -> Option<(u8, Action)> {
    let sessions = &content.locations[view.me.location.index()].tavern_sessions;
    // A house that turns the person away is not sat in.
    if sessions.is_empty() || view.here.life.tavern.as_ref().is_some_and(|tavern| tavern.barred) { return None; }
    let verb = content.runtime.verb(VerbName::HangOut).map(|id| &content.verbs[id.index()]).expect("tavern attendance verb exists");
    let maximum = verb.max_minutes.min(content.tuning.max_episode_minutes);
    if maximum < verb.min_minutes || maximum == 0 { return None; }
    let minute = view.time.minute_of_day;
    let (slot, (start, end)) = sessions.iter().enumerate()
        .filter(|(_, (_, end))| u32::from(*end) > minute && u32::from(*end) - minute >= u32::from(verb.min_minutes))
        .min_by_key(|(slot, (start, end))| (*start, *end, *slot))?;
    let slot = u8::try_from(slot).expect("bounded tavern sessions");
    let join = u32::from((*start).max(end.saturating_sub(maximum)));
    let action = if minute < join {
        Action::Wait { minutes: u16::try_from((join - minute).min(u32::from(content.tuning.max_episode_minutes))).expect("bounded session wait") }
    } else { Action::HangOut { slot } };
    Some((slot, action))
}

/// The bulk a person would part with to another person and what it is worth to them:
/// all they hold beyond what they keep back of the first stock they have any to spare
/// of, at what a shop charges for it.
fn spare_bulk(view: &AgentView<'_>, content: &Content) -> Option<(Good, u32)> {
    let (stock, spare) = a2_base::Stock::ALL.iter().zip(stock_spare(view, content)).find(|(_, spare)| *spare > 0)?;
    let amount = u16::try_from(spare).expect("no more than is held");
    Some((Good::Stock { stock: *stock, amount }, stock_worth(view, content, *stock).0.checked_mul(spare).expect("material sale overflow")))
}

pub(super) fn bind_step(view: &Deliberation, content: &Content, goal: &GoalStatus, step: &StepDef, runtime: &RuntimeStep, depth: u8) -> Option<Vec<BoundStep>> {
    use crate::instrumentation::Reason as Diagnostic;
    view.binding_refusal.set(None);
    let selector=runtime.selector;
    // Classify a generic absence only when binding could not name a specific refusal.
    let absent=||match step.operator {
        StepOperator::Attend=>Diagnostic::NoPendingMeeting,
        StepOperator::Subgoal(_)=>Diagnostic::NoEligibleMethod,
        StepOperator::Verb(id)=>match content.runtime.verb_name(id) {
            Some(VerbName::Travel)=>Diagnostic::NoEligibleDestination,
            Some(VerbName::Make)=>Diagnostic::NoFeasibleRecipe,
            Some(VerbName::Propose)=>Diagnostic::NoEligiblePartner,
            Some(VerbName::NpcService|VerbName::Buy)=>Diagnostic::NoEligibleSupplier,
            Some(VerbName::CopyGuide)=>Diagnostic::NoReadableBook,
            Some(VerbName::WriteGuide|VerbName::Tell)=>Diagnostic::NoUsefulFact,
            Some(VerbName::TakeQuest|VerbName::TurnIn)=>Diagnostic::NoEligibleQuest,
            _=>Diagnostic::NoEligibleTarget,
        },
    };
    let result=(||{match step.operator {
        StepOperator::Attend => {
            let c = view.commitments.iter().filter(|c| matches!(c.state, CommitmentState::Accepted | CommitmentState::Active))
                .filter(|c| selector != Some(Selector::RaidMeeting) || matches!(c.proposal, Proposal::RaidSignup { .. })
                    && c.obligations.iter().any(|obligation| obligation.player == view.me.id && obligation.duty == ObligationDuty::Attend))
                .min_by_key(|c| (c.window.as_ref().map(|w| w.start), c.id));
            let c=view.binding_option(c,Diagnostic::NoPendingMeeting)?;
            Some(vec![BoundStep::Attend { commitment: c.id }])
        }
        StepOperator::Subgoal(id) => {
            assert!(depth == 0, "subgoal depth exceeds one");
            if content.is_retired(id) { return None; }
            let def = &content.goals[id.index()];
            let sub = GoalStatus { kind: id, origin: goal.origin.clone(), abandonment: Vec::new(), target: target(view, content, id), priority: goal.priority, progress: Permille::ZERO, failures: 0, created: now(view) };
            let mut candidates: Vec<_> = def.methods.iter().filter_map(|id| {
                let method = &content.methods[id.index()];
                let (utility, allowed) = super::utility(view, content, &method.considerations, sub.priority);
                if !allowed { return None; }
                Some((utility, *id))
            }).collect();
            candidates.sort_by_key(|(score, id)| (std::cmp::Reverse(*score), *id));
            candidates.into_iter().find_map(|(_, id)| bind_method(view, content, &sub, id, depth + 1))
        }
        StepOperator::Verb(id) => {
            if content.is_retired(id) { return None; }
            let verb = &content.verbs[id.index()];
            let location=||view.binding_option(location_selector(view,content,selector.unwrap_or(Selector::BestHuntingZone)),match selector {Some(Selector::BossRoom|Selector::OwnRaidBossRoom)=>Diagnostic::UnknownRoom,Some(Selector::WorkStation|Selector::TemperingStation)=>Diagnostic::StationUnavailable,_=>Diagnostic::NoNeed});
            let weapon=||view.binding_option(view.me.weapon.as_ref().map(|w|w.item),Diagnostic::MissingItems);
            let minutes = verb.min_minutes.max(1);
            let bound = match content.runtime.verb_name(verb.id).expect("registered method verb") {
                VerbName::Travel => {
                    let to = if selector == Some(Selector::BestTrainingZone) && content.runtime.goal_name(goal.kind) == Some(GoalName::ClearBoss) {
                        view.binding_option(boss_training_zone(view, content), Diagnostic::NoNeed)?
                    } else { location()? };
                    view.binding_option(route(view,content,to),if view.here.barred.iter().any(|barred|barred.to==to) {Diagnostic::RouteBarred}else{Diagnostic::UnknownRoute})?;
                    BoundStep::Action(Action::Travel { to })
                },
                VerbName::Hunt => {
                    if content.locations[view.me.location.index()].safe {return view.binding_none(Diagnostic::NotAllowedHere);}
                    BoundStep::Action(Action::Hunt { hours: hunt_hours(view, content) })
                },
                VerbName::Fish => BoundStep::Action(life::water::fish_here(view, content, selector == Some(Selector::NamedFishWater))?),
                VerbName::Stalk => BoundStep::Action(life::game::stalk_here(view, content)?),
                VerbName::Rest => BoundStep::Action(Action::Rest { hours: u8::try_from(mul_div(i64::from(verb.max_minutes.min(content.tuning.max_episode_minutes)), 1, i64::from(MINUTES_PER_HOUR))).expect("rest duration fits").max(1) }),
                VerbName::Explore => {
                    if content.locations[view.me.location.index()].safe { return Some(Vec::new()); }
                    BoundStep::Action(Action::Explore)
                },
                VerbName::HangOut => {
                    let (slot, _) = tavern_attendance(view, content)?;
                    BoundStep::Action(Action::HangOut { slot })
                },
                VerbName::Make => match runtime.argument.unwrap_or(StepArgument::Practice) {
                    StepArgument::Temper => {
                        let recipe=view.binding_option(next_tempering(view,content),Diagnostic::NoNeed)?;
                        if !can_follow(view,content,recipe) {return view.binding_none(Diagnostic::UnknownRecipe);}
                        if station_here(view,recipe.station).is_none() {return view.binding_none(Diagnostic::StationUnavailable);}
                        let short=shortfall(view,content,recipe);
                        if short.total()>0 {return view.binding_none(if short.fuel.iter().any(|amount|*amount>0) {Diagnostic::MissingFuel}else{Diagnostic::MissingKeys});}
                        BoundStep::Action(Action::Make { recipe: recipe.id, item: Some(weapon()?), patient: None, commission: None })
                    }
                    StepArgument::Practice => BoundStep::Action(Action::Make { recipe: choose_recipe_in(view, content, true)?.id, item: None, patient: None, commission: None }),
                    other => panic!("unregistered making purpose {other:?}"),
                },
                VerbName::Repair => BoundStep::Action(Action::Repair { item: weapon()? }),
                VerbName::WriteGuide => {
                    if !view.me.inventory.iter().any(|i|content.items[i.kind.index()].kind==ItemKind::Page) {return view.binding_none(Diagnostic::MissingItems);}
                    let facts = guide_facts(view, content);
                    if facts.is_empty() {return view.binding_none(Diagnostic::NoNeed);}
                    BoundStep::Action(Action::WriteGuide { facts })
                }
                VerbName::NpcService => {
                    let vendor = view.binding_option(view.here.vendors.iter().find(|vendor|content.vendors[vendor.vendor.index()].smith),Diagnostic::NoKnownSupplier)?;
                    let service = match runtime.argument.unwrap_or(StepArgument::Upgrade) {
                        StepArgument::Upgrade => {
                            // The shop's smith quotes only what it will do, and only to someone who has brought what the work asks.
                            let plus = u8::try_from(goal.target).ok()?;
                            let fee = vendor.services.iter().find_map(|quote| match quote { NpcServiceQuote::Upgrade { item, plus: quoted, fee, .. } if Some(*item) == weapon() && *quoted == plus => Some(*fee), _ => None })?;
                            if life::means(view,content).spare()<fee {return view.binding_none(Diagnostic::InsufficientCol);}
                            if shortfall(view,content,content.tempering(plus)?).total()>0 {return view.binding_none(Diagnostic::MissingItems);}
                            NpcService::Upgrade { plus }
                        }
                        StepArgument::Repair => {
                            if uncommitted_col(view)<u32::from(content.tuning.npc_repair_fee) {return view.binding_none(Diagnostic::InsufficientCol);}
                            NpcService::Repair
                        }
                        other => panic!("unregistered service kind {other:?}"),
                    };
                    BoundStep::Act(Act::NpcService { vendor: vendor.vendor, service, item: weapon()? })
                }
                VerbName::CopyGuide => BoundStep::Action(Action::CopyGuide { item: view.me.inventory.iter().find(|i| content.items[i.kind.index()].kind == ItemKind::Guide)?.item? }),
                VerbName::FightBoss => BoundStep::Action(Action::FightBoss),
                VerbName::Wait => BoundStep::Action(Action::Wait { minutes }),
                VerbName::AnnounceRaid => {
                    let boss=&content.bosses[view.binding_option(raid_target(view,content),Diagnostic::UnknownRoom)?.index()];
                    if let Some(existing) = raid_attendance(view, boss.id) {
                        if existing.proposer != view.me.id || existing.recipient != view.me.id { return None; }
                        return Some(vec![BoundStep::Act(Act::AnnounceRaid { boss: boss.id, at: *existing.location.as_ref()?, window: existing.window.clone()? })]);
                    }
                    if !can_announce_raid(view, content, boss.id) { return None; }
                    let at=view.binding_option(muster_town(view,content,boss.id),Diagnostic::UnknownRoute)?;
                    let start = now(view).plus_minutes(u32::from(content.tuning.raid_notice_minutes));
                    BoundStep::Act(Act::AnnounceRaid { boss: boss.id, at, window: Window { start, end: start.plus_minutes(u32::from(content.tuning.max_episode_minutes)) } })
                }
                VerbName::Propose => {
                    let mut to = match selector.unwrap_or(Selector::FriendToAccompany) {
                        Selector::BestKnownSmith => view.binding_option(best_smith(view,content),Diagnostic::NoKnownSupplier)?,
                        Selector::BestKnownMaterialSeller => view.binding_option(material_seller(view,content),Diagnostic::NoEligibleSupplier)?,
                        Selector::CatchBuyer => life::water::catch_buyer(view, content)?,
                        // Whoever here has a use for something on the stall and has not just turned it down.
                        Selector::WaresBuyer => view.binding_option(view.here.players.iter().filter(|player|player.player!=view.me.id)
                            .filter(|player|offer_for(view,content,player).is_some_and(|(give,price)|can_propose(view,content,player.player,&Proposal::Exchange {give,want:Bundle {goods:vec![Good::Col {amount:price}]},at:view.me.location,window:window(view,content)})))
                            .map(|player|player.player).min(),Diagnostic::NoBuyer)?,
                        Selector::UpgradedWeaponSeller => view.here.players.iter().filter(|player| player.player != view.me.id)
                            .filter(|player| player.weapon.as_ref().is_some_and(|weapon| i32::from(weapon.plus) >= goal.target && weapon.durability > 0 && takes_weapon(view, content, weapon.kind, weapon.plus, weapon.durability)))
                            .min_by_key(|player| (player.weapon.as_ref().expect("filtered weapon").plus, player.player))?.player,
                        Selector::MatchingTargetItemSeller => view.here.players.iter().filter(|player| player.player != view.me.id)
                            .filter(|player| player.weapon.as_ref().is_some_and(|weapon| i32::from(weapon.kind.0) == goal.target && weapon.durability > 0))
                            .min_by_key(|player| (player.weapon.as_ref().expect("filtered weapon").plus, player.player))?.player,
                        // News goes first to a bartender serving here, who sells it on over the counter.
                        Selector::FactBuyers => view.here.life.counters.iter().filter(|quote| quote.kind == a2_protocol::CounterKind::Bar && quote.keeper != view.me.id).map(|quote| quote.keeper).min()
                            .or_else(|| friend(view).filter(|id| view.here.players.iter().any(|p| p.player == *id))).or_else(|| view.here.players.iter().map(|p| p.player).min())?,
                        Selector::FriendToAccompany | Selector::PartyCandidates => {
                            let eligible = |id| match runtime.argument.unwrap_or(StepArgument::PartyInvite) {
                                StepArgument::PartyInvite => party_invite_available(view, id) && can_propose(view, content, id, &Proposal::PartyInvite),
                                StepArgument::Friend => !view.relationships.is_friend(id) && can_propose(view, content, id, &Proposal::Friend),
                                StepArgument::Meet => can_propose(view, content, id, &Proposal::Meet { at: view.me.location, window: window(view, content) }),
                                _ => true,
                            };
                            let class = match runtime.argument.unwrap_or(StepArgument::PartyInvite) { StepArgument::Meet => ProposalClass::Practical, _ => ProposalClass::Social };
                            friend(view).filter(|id| eligible(*id)).or_else(|| (selector == Some(Selector::PartyCandidates))
                                .then(|| view.here.players.iter().map(|p| p.player).filter(|id| eligible(*id)).min_by_key(|id|(std::cmp::Reverse(name_standing(view,content,*id)+expectation(view,content,*id,class)),*id))).flatten())?
                        },
                        Selector::RaidMeeting => {
                            let organizer=joinable_raid(view, content).map(|(_, organizer, _)| organizer)?;
                            if known_dead(view,organizer) {return view.binding_none(Diagnostic::Dead);}
                            if !view.here.players.iter().any(|player|player.player==organizer)
                                && !view.relationships.is_friend(organizer) {return view.binding_none(Diagnostic::NotAtLocation);}
                            organizer
                        }
                        unknown => panic!("unregistered player selector {unknown:?}"),
                    };
                    let proposal = match runtime.argument.unwrap_or(StepArgument::PartyInvite) {
                        StepArgument::Friend => Proposal::Friend,
                        StepArgument::PartyInvite => Proposal::PartyInvite,
                        StepArgument::Meet => Proposal::Meet { at: view.me.location, window: window(view, content) },
                        StepArgument::RaidSignUp => Proposal::RaidSignup { boss: joinable_raid(view, content).filter(|(_, organizer, _)| *organizer == to)?.0 },
                        StepArgument::BuyUpgradedWeapon | StepArgument::BuyTargetItem => {
                            let seller = view.here.players.iter().find(|player| player.player == to)?;
                            let weapon = seller.weapon.as_ref()?;
                            let payment = equipment_value(content, weapon.kind, weapon.plus);
                            if payment > i64::from(uncommitted_col(view)) || payment > i64::from(i32::MAX) { return None; }
                            let payment = u32::try_from(payment).expect("affordable equipment payment");
                            Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: payment }] }, want: Bundle { goods: vec![Good::Item { item: weapon.item }] }, at: view.me.location, window: window(view, content) }
                        }
                        StepArgument::BuyMaterials => {
                            let kind = missing_upgrade_material(view, content)?;
                            let qty = u16::try_from(next_tempering(view, content).map_or(0, |recipe| kept_for(view, content, recipe, kind)).saturating_sub(carried(view, kind))).ok().filter(|qty| *qty > 0)?;
                            let payment = u32::from(content.items[kind.index()].sell_price).checked_mul(u32::from(qty)).expect("material payment overflow");
                            if payment>uncommitted_col(view) {return view.binding_none(Diagnostic::InsufficientCol);}
                            Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: payment }] }, want: Bundle { goods: vec![good_for(content, kind, qty)] }, at: view.me.location, window: window(view, content) }
                        }
                        StepArgument::SellWares => {
                            let buyer = view.here.players.iter().find(|player| player.player == to)?;
                            let (give, price) = offer_for(view, content, buyer)?;
                            Proposal::Exchange { give, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location, window: window(view, content) }
                        }
                        StepArgument::SellFact => {
                            let fact = guide_facts(view, content).into_iter().max_by_key(|fact| (content.facts[fact.kind.index()].price, std::cmp::Reverse((fact.kind, fact.a, fact.b))))?;
                            let held = view.knowledge_of(content, &fact).expect("selected held fact");
                            let price = u32::try_from(mul_pm(i32::from(content.facts[fact.kind.index()].price), held.confidence)).expect("priced knowledge nonnegative");
                            Proposal::Exchange { give: Bundle { goods: vec![Good::Fact { fact }] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location, window: window(view, content) }
                        }
                        StepArgument::SellCatch => life::water::catch_offer(view, content)?,
                        StepArgument::SellGuide => {
                            let guide = view.me.inventory.iter().find(|entry| content.items[entry.kind.index()].kind == ItemKind::Guide)?.item?;
                            let price = guide_facts(view, content).iter()
                                .filter_map(|fact| view.knowledge_of(content, fact))
                                .map(|belief| u32::try_from(mul_pm(i32::from(content.facts[belief.fact.kind.index()].price), belief.confidence)).expect("nonnegative guide fact value"))
                                .sum::<u32>();
                            Proposal::Exchange { give: Bundle { goods: vec![Good::Item { item: guide }] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location, window: window(view, content) }
                        }
                        StepArgument::SellMaterials => {
                            let material = view.me.inventory.iter().filter(|entry| entry.qty > 0 && content.items[entry.kind.index()].kind == ItemKind::Material)
                                .min_by_key(|entry| entry.kind);
                            let (give, price) = match material {
                                Some(material) => (Good::Items { kind: material.kind, qty: material.qty }, material_price(view, content, material.kind).checked_mul(u32::from(material.qty)).expect("material sale overflow")),
                                None => spare_bulk(view, content)?,
                            };
                            Proposal::Exchange { give: Bundle { goods: vec![give] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location, window: window(view, content) }
                        }
                        StepArgument::Exchange => {
                            let valuable = guide_facts(view, content).into_iter().find(|f| content.facts[f.kind.index()].price > 0);
                            let material = view.me.inventory.iter().find(|i| content.items[i.kind.index()].kind == ItemKind::Material);
                            let (give, price) = if Some(goal.kind) == content.runtime.goal(GoalName::Discover) {
                                let (to, fact) = information_supply(view, content)?;
                                let price = u32::from(content.facts[fact.kind.index()].price);
                                if price>uncommitted_col(view) {return view.binding_none(Diagnostic::InsufficientCol);}
                                let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: price }] }, want: Bundle { goods: vec![Good::Fact { fact }] }, at: view.me.location, window: window(view, content) };
                                if !can_propose(view, content, to, &proposal) { return None; }
                                return Some(vec![BoundStep::Act(Act::Propose { to, proposal, via: None })]);
                            } else if let Some(item) = material {
                                (Good::Items { kind: item.kind, qty: item.qty }, content.items[item.kind.index()].sell_price.checked_mul(u32::from(item.qty)).expect("material price overflow"))
                            } else if let Some(bulk) = spare_bulk(view, content) {
                                bulk
                            } else {
                                let fact = valuable?;
                                let price = u32::from(content.facts[fact.kind.index()].price);
                                (Good::Fact { fact }, price)
                            };
                            Proposal::Exchange { give: Bundle { goods: vec![give] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location, window: window(view, content) }
                        }
                        StepArgument::Commission => {
                            if uncommitted_col(view)<u32::from(content.tuning.player_repair_fee) {return view.binding_none(Diagnostic::InsufficientCol);}
                            let recipe = content.tempering(u8::try_from(goal.target).ok()?)?;
                            Proposal::Commission { recipe: recipe.id, item: Some(weapon()?), materials: materials_for(view, content, recipe)?, payment: Bundle { goods: vec![Good::Col { amount: u32::from(content.tuning.player_repair_fee) }] }, at: location_selector(view, content, Selector::BestKnownSmithLocation)?, window: window(view, content) }
                        },
                        unknown => panic!("unregistered proposal kind {unknown:?}"),
                    };
                    if !can_propose(view, content, to, &proposal) {
                        if selector != Some(Selector::FactBuyers) { return None; }
                        to = view.here.players.iter().map(|player| player.player).filter(|id| *id != view.me.id && can_propose(view, content, *id, &proposal)).min()?;
                    }
                    BoundStep::Act(Act::Propose { to, proposal, via: None })
                }
                VerbName::Sell => {
                    // Bulk goes first, by the unit, where the town trades in it: the stock whose spare fetches most.
                    if let (Some(market), Some(vendor)) = (&view.here.life.market, view.here.vendors.first())
                        && let Some((_, stock, amount)) = a2_base::Stock::ALL.iter().zip(stock_spare(view, content)).filter(|(_, spare)| *spare > 0)
                            .map(|(stock, spare)| (u64::from(spare) * u64::from(market.sell[stock.index()]), *stock, spare)).filter(|(fetched, _, _)| *fetched > 0).max_by_key(|(fetched, stock, _)| (*fetched, std::cmp::Reverse(stock.index()))) {
                        return Some(vec![BoundStep::Act(Act::SellStock { vendor: vendor.vendor, stock, amount: u16::try_from(amount).expect("no more than is held") })]);
                    }
                    let (vendor, item, quantity) = view.here.vendors.iter().flat_map(|vendor| vendor.buyback.iter().map(move |quote| (vendor.vendor, quote)))
                        .filter(|(_, quote)| quote.unit_price > 0)
                        .filter_map(|(vendor, quote)| {
                            let owned = view.me.inventory.iter().filter(|entry| entry.item.is_none() && entry.kind == quote.kind).map(|entry| u32::from(entry.qty)).sum::<u32>();
                            let surplus = owned.saturating_sub(reserved_material(view, content, quote.kind));
                            (surplus > 0).then_some((vendor, quote.kind, u16::try_from(surplus).expect("owned stack bounded")))
                        }).min_by_key(|(vendor, item, _)| (*item, *vendor))?;
                    BoundStep::Act(Act::Sell { vendor, item, qty: quantity })
                }
                // What the next piece of work is short of, from a shop here that sells it.
                VerbName::Buy if runtime.argument == Some(StepArgument::CraftSupplies) => {
                    let (location, kind, qty) = supply_run(view, content)?;
                    if location != view.me.location { return None; }
                    let vendor = view.here.vendors.iter().filter(|vendor| vendor.stock.iter().any(|stock| stock.kind == kind)).map(|vendor| vendor.vendor).min()?;
                    BoundStep::Act(Act::Buy { vendor, item: kind, qty })
                }
                VerbName::Buy => {
                    if content.runtime.goal_complete(goal.kind) == Condition::WeaponPlusAtLeast { return None; }
                    let wanted = match runtime.argument.unwrap_or(StepArgument::Page) {
                        StepArgument::Page => ItemKind::Page, StepArgument::Remedy => ItemKind::Consumable,
                        StepArgument::Material => ItemKind::Material, StepArgument::Weapon => ItemKind::Weapon, StepArgument::Armor => ItemKind::Armor,
                        unknown => panic!("unregistered purchase argument {unknown:?}"),
                    };
                    let means=life::means(view,content);
                    let candidate = view.here.vendors.iter().flat_map(|v| v.stock.iter().map(move |s| (v, s)))
                        .filter(|(_, s)| {
                            let item=&content.items[s.kind.index()];
                            if item.kind!=wanted || content.is_retired(s.kind) {return false;}
                            let optional=match wanted {ItemKind::Weapon=>working_equipment_owned(view,content,wanted),ItemKind::Armor=>working_armor_owned(view,content,item.armor_slot.expect("armor has a slot")),_=>false};
                            let affordable=if optional {means.spare()} else {means.free};
                            !content.is_retired(s.kind) && item.kind == wanted && s.buy_price <= affordable && (content.runtime.goal_complete(goal.kind) != Condition::OwnsTargetItem || i32::from(s.kind.0) == goal.target)
                        })
                        .filter(|(_, stock)| wanted != ItemKind::Armor || content.items[stock.kind.index()].defense > owned_armor_defense(view, content,content.items[stock.kind.index()].armor_slot.expect("armor has a slot")))
                        // A weapon is bought to be better than the one in hand: the one a known supplier is gone to for.
                        .filter(|(_, stock)| wanted != ItemKind::Weapon || content.runtime.goal_complete(goal.kind) == Condition::OwnsTargetItem || weapon_supply(view, content).is_some_and(|(_, kind, _)| kind == stock.kind))
                        .min_by_key(|(vendor, stock)| (wanted == ItemKind::Weapon && content.items[stock.kind.index()].weapon_type != own_weapon_type(view, content), std::cmp::Reverse(if wanted == ItemKind::Armor {
                            let item=&content.items[stock.kind.index()];item.defense-owned_armor_defense(view,content,item.armor_slot.expect("armor has a slot"))
                        } else { 0 }), stock.buy_price, stock.kind, vendor.vendor))?;
                    BoundStep::Act(Act::Buy { vendor: candidate.0.vendor, item: candidate.1.kind, qty: 1 })
                }
                VerbName::TakeQuest | VerbName::TurnIn => {
                    let quest = view.here.quest_givers.iter().find(|q| if content.runtime.verb_name(verb.id) == Some(VerbName::TurnIn) { q.accepted && !q.completed } else { !q.accepted && !q.completed && wants_reward(view, content, q.reward) })?;
                    BoundStep::Act(if content.runtime.verb_name(verb.id) == Some(VerbName::TurnIn) { Act::TurnIn { quest: quest.quest } } else { Act::TakeQuest { quest: quest.quest } })
                }
                VerbName::Tell => {
                    let introduction = runtime.argument == Some(StepArgument::OwnOccupation);
                    let (to, facts) = if introduction {
                        // Someone with a trade says so by introducing themself: a Tell that asserts nothing, to whoever here knows them least.
                        view.mind.career?;
                        let to = view.here.players.iter().filter(|player| player.player != view.me.id)
                            .filter(|player| !view.me.party.as_ref().is_some_and(|party| party.members.contains(&player.player)))
                            .min_by_key(|player| (view.relationships.with(player.player).map_or(Permille::ZERO, |edge| edge.familiarity), player.player))?.player;
                        (to, Vec::new())
                    } else if runtime.argument == Some(StepArgument::RaidMeeting) {
                        let facts = raid_recruitment_facts(view, content)?;
                        let to = view.here.players.iter().filter(|player| raid_recruit(view, content, player)).map(|player| player.player).min()?;
                        (to, facts)
                    } else {
                        {
                        let to = friend(view).filter(|id| view.here.players.iter().any(|player| player.player == *id))?;
                        // What the friend is taken to hold already, at the value held, is left out before the few are kept.
                        (to, guide_facts(view, content).into_iter().filter(|fact| !super::presumes_viewer_fact(view, content, to, fact)).take(usize::from(content.tuning.gossip_facts)).collect())
                    }
                    };
                    if facts.is_empty() && !introduction { return None; }
                    BoundStep::Act(Act::Tell { to, facts: facts.into_iter().map(|fact| Assertion {cite_source:true, fact, value: None }).collect(), incidents:Vec::new(),via: None })
                },
                VerbName::LeaveParty => BoundStep::Act(Act::LeaveParty),
                unknown => panic!("unregistered method operator {unknown:?}"),
            };
            if let BoundStep::Act(act @ (Act::Buy { .. } | Act::BuyStock { .. })) = &bound
                && !life::purchases_fit(view, content, std::iter::once(act)) { return view.binding_none(Diagnostic::NoRoom); }
            let bound = if let Some(until) = runtime.until {
                let BoundStep::Action(action) = bound else { panic!("only actions can repeat"); };
                BoundStep::Repeat { action, until, goal: goal.kind, target: goal.target }
            } else { bound };
            Some(vec![bound])
        }
    }})();
    if result.is_none()&&view.binding_refusal.get().is_none() {view.binding_refusal.set(Some(absent()));}
    view.note(crate::instrumentation::Stage::StepBinding,None,if result.is_some() {Ok(())}else{Err(view.binding_refusal.get().expect("an absent step has its local cause"))});
    result
}

pub(super) fn bind_method(view: &Deliberation, content: &Content, goal: &GoalStatus, method: MethodId, depth: u8) -> Option<Vec<BoundStep>> {
    view.binding_refusal.set(None);
    if content.is_retired(method) { return None; }
    let definition = &content.methods[method.index()];
    assert!(!definition.steps.is_empty() && definition.steps.len() <= MAX_INTENTION_STEPS, "method exceeds intention step budget");
    // Skip only steps already satisfied in this view. Stop at the first actual
    // mutation or episode so later state-dependent work can bind after it succeeds.
    let mut executable = false;
    for (index, step) in definition.steps.iter().enumerate() {
        let Some(bound)=bind_step(view, content, goal, step, content.runtime.step(method,index), depth) else {
            view.note(crate::instrumentation::Stage::MethodBinding,None,Err(view.binding_refusal.get().unwrap_or(crate::instrumentation::Reason::NoEligibleMethod)));return None;
        };
        if bound.iter().any(|step| !matches!(step, BoundStep::Action(Action::Travel { to }) if *to == view.me.location)) {
            executable = true;
            break;
        }
    }
    if !executable {view.note(crate::instrumentation::Stage::MethodBinding,None,Err(crate::instrumentation::Reason::NoNeed));return None;}
    view.note(crate::instrumentation::Stage::MethodBinding,None,Ok(()));
    Some(definition.steps.iter().enumerate().map(|(step, _)| BoundStep::Pending {
        method: (method),
        goal: goal.kind, target: goal.target,
        step: u8::try_from(step).expect("bounded method"),
    }).collect())
}

pub(super) fn step_goal(parent: &GoalStatus, kind: &GoalKindId, target: i32) -> GoalStatus {
    GoalStatus { kind: *kind, target, ..parent.clone() }
}

pub(super) fn materialize(view: &Deliberation, content: &Content, intention: &mut IntentionStatus) {
    let Some(goal) = view.mind.goals.get(usize::from(intention.goal)) else { return; };
    let mut cursor = usize::from(intention.step);
    let mut expansions = 0;
    while cursor < intention.steps.len() {
        if let BoundStep::Pending { method, step, goal: kind, target } = &intention.steps[cursor] {
            let definition = &content.methods[method.index()].steps[usize::from(*step)];
            let context = step_goal(goal, kind, *target);
            let depth = u8::from(*method != intention.method);
            // One accepted invitation may leave the dungeon too dangerous. Recruit
            // again before binding travel, using the remaining real local candidates.
            // This repeats an authored invitation cycle without assuming acceptance.
            if *method == intention.method && content.runtime.step(*method, usize::from(*step)).selector == Some(Selector::FrontierTarget)
                && content.methods[method.index()].considerations.iter().any(|weighted| content.runtime.input(weighted.consideration) == Input::RecruitmentFrontierInformationGain)
                && frontier(view, content).is_none() && recruitment_frontier(view, content).is_some() {
                if let Some(steps) = bind_method(view, content, &context, *method, depth) {
                    intention.steps = steps.into_iter().collect();
                    intention.step = 0;
                    cursor = 0;
                    expansions += 1;
                    assert!(expansions <= 2 * MAX_INTENTION_STEPS, "method expansion exceeds bounded subgoal budget");
                    continue;
                }
            }
            let bound = if definition.operator == StepOperator::Attend {
                let request = intention.steps.iter().take(cursor).rev().find_map(|step| match step {
                    BoundStep::Act(act @ (Act::Propose { .. } | Act::AnnounceRaid { .. })) => Some(act), _ => None,
                });
                match request {
                    Some(Act::AnnounceRaid { boss, at, window }) => announced_raid_commitment(view, *boss, *at, window)
                        .map(|commitment| vec![BoundStep::Attend { commitment: commitment.id }]),
                    Some(Act::Propose { to, proposal, .. }) => applied_proposal(view, *to, proposal)
                        .filter(|commitment| content.runtime.step(*method,usize::from(*step)).selector != Some(Selector::RaidMeeting) || matches!(commitment.proposal, Proposal::RaidSignup { .. })
                            && commitment.obligations.iter().any(|obligation| obligation.player == view.me.id && obligation.duty == ObligationDuty::Attend))
                        .map(|commitment| vec![BoundStep::Attend { commitment: commitment.id }]),
                    _ => bind_step(view, content, &context, definition, content.runtime.step(*method,usize::from(*step)), depth),
                }
            } else { bind_step(view, content, &context, definition, content.runtime.step(*method,usize::from(*step)), depth) };
            let Some(bound) = bound else { break; };
            intention.steps.remove(cursor);
            for (offset, step) in bound.into_iter().enumerate() { intention.steps.insert(cursor+offset,step); }
            expansions += 1;
            assert!(expansions <= 2 * MAX_INTENTION_STEPS, "method expansion exceeds bounded subgoal budget");
            assert!(intention.steps.len() <= MAX_INTENTION_STEPS, "expanded method exceeds intention step budget");
            continue;
        }
        match &intention.steps[cursor] {
            BoundStep::Act(_) => cursor += 1,
            // A response can resolve attendance before this pending step is bound.
            // Its terminal receipt proves completion; spending another wait episode
            // would delay the next invitation or journey for no remaining duty.
            BoundStep::Attend { commitment } if view.commitments.iter().find(|held| held.id == *commitment)
                .is_none_or(|held| !matches!(held.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)) => {
                if cursor == usize::from(intention.step) { intention.step = u8::try_from(cursor + 1).expect("bounded method"); }
                cursor += 1;
            }
            BoundStep::Repeat { until, goal: kind, target, .. } if condition(view, content, &step_goal(goal, kind, *target), *until) => {
                if cursor == usize::from(intention.step) { intention.step = u8::try_from(cursor + 1).expect("bounded method"); }
                cursor += 1;
            }
            BoundStep::Action(Action::Travel { to }) if *to == view.me.location => {
                if cursor == usize::from(intention.step) { intention.step = u8::try_from(cursor + 1).expect("bounded method"); }
                cursor += 1;
            }
            _ => break,
        }
    }
    for assumption in assumptions(view, content, intention.steps.iter()) {
        if !intention.assumptions.iter().any(|a| a.fact == assumption.fact) && intention.assumptions.len() < 4 {
            intention.assumptions.push(assumption);
        }
    }
}

fn scored_methods(view: &Deliberation, content: &Content) -> Vec<CandidateScore> {
    let mut candidates = Vec::new();
    for (slot, goal) in view.mind.goals.iter().enumerate() {
        if content.is_retired(goal.kind) { continue; }
        for &id in &content.goals[goal.kind.index()].methods {
            if content.is_retired(id) { continue; }
            let method = &content.methods[id.index()];
            let (utility, allowed, terms) = scores(view, content, &method.considerations, goal.priority);
            candidates.push(CandidateScore { id: id.0, goal: Some(u8::try_from(slot).expect("bounded goals")), utility,
                allowed, terms });
        }
    }
    candidates
}

struct PartlyScored {ceiling:i32,sum:i32,slot:u8,id:MethodId,weighed:u8}

struct RankedMethods<'d,'a,'v> {view:&'d Deliberation<'a,'v>,content:&'d Content,partly:Vec<PartlyScored>,scored:Vec<CandidateScore>}

impl<'d,'a,'v> RankedMethods<'d,'a,'v> {
    fn new(view:&'d Deliberation<'a,'v>,content:&'d Content)->Self {
        let mut partly=Vec::new();
        for (slot,goal) in view.mind.goals.iter().enumerate() {
            if content.is_retired(goal.kind) {continue;}
            for &id in &content.goals[goal.kind.index()].methods {
                if content.is_retired(id) {continue;}
                partly.push(PartlyScored {ceiling:utility_ceiling(content,&content.methods[id.index()].considerations,goal.priority),sum:goal.priority,slot:u8::try_from(slot).expect("bounded goals"),id,weighed:0});
            }
        }
        let mut ranked=RankedMethods {view,content,partly,scored:Vec::new()};
        while let Some(index)=ranked.partly.iter().position(|partly|content.methods[partly.id.index()].considerations.is_empty()) {ranked.settle(index);}
        ranked
    }

    fn note(&self,slot:u8,result:Result<(),crate::instrumentation::Reason>) {
        let (view,content)=(self.view,self.content);
        view.note(crate::instrumentation::Stage::MethodScore,None,result);
        if content.runtime.goal_name(view.mind.goals[usize::from(slot)].kind)==Some(GoalName::ClearBoss) {
            view.note(crate::instrumentation::Stage::BossQualification,view.diagnostic_boss(content),result);
        }
    }

    fn weigh_next(&mut self,index:usize) {
        let considerations=&self.content.methods[self.partly[index].id.index()].considerations;
        let reference=&considerations[usize::from(self.partly[index].weighed)];
        let weighed=weigh(self.view,self.content,reference);
        let partly=&mut self.partly[index];
        partly.sum=partly.sum.checked_add(weighed.contribution).expect("utility sum overflow");
        partly.ceiling=partly.ceiling-contribution_ceiling(self.content,reference.consideration)+weighed.contribution;
        partly.weighed+=1;
        if let Some(refusal)=weighed.refusal {
            let slot=self.partly.swap_remove(index).slot;
            self.note(slot,Err(refusal));
        } else if usize::from(partly.weighed)==considerations.len() {self.settle(index);}
    }

    fn settle(&mut self,index:usize) {
        let PartlyScored {sum,slot,id,..}=self.partly.swap_remove(index);
        self.note(slot,Ok(()));
        self.scored.push(CandidateScore {id:id.0,goal:Some(slot),utility:sum,allowed:true,terms:Vec::new()});
    }

    fn next(&mut self,floor:Option<i32>)->Option<CandidateScore> {
        loop {
            let first=self.scored.iter().enumerate().min_by_key(|(_,c)|(std::cmp::Reverse(c.utility),c.id,c.goal)).map(|(index,c)|(index,c.utility));
            let open=self.partly.iter().enumerate().max_by_key(|(_,partly)|partly.ceiling).map(|(index,partly)|(index,partly.ceiling))
                .filter(|&(_,ceiling)|floor.is_none_or(|floor|ceiling>floor)&&first.is_none_or(|(_,utility)|ceiling>=utility));
            match (open,first) {
                (Some((index,_)),_)=>self.weigh_next(index),
                (None,Some((index,_)))=>return Some(self.scored.swap_remove(index)),
                (None,None)=>return None,
            }
        }
    }
}

fn order_methods(candidates: &mut [CandidateScore]) {
    candidates.sort_by_key(|c| (std::cmp::Reverse(c.utility), c.id, c.goal));
}

/// Whether an active goal has a method whose considerations pass and whose steps bind
/// against this subjective view, regardless of its utility rank or the retained intention.
pub fn has_bindable_method_view(view: &AgentView<'_>, content: &Content) -> bool {
    let view = &Deliberation::new(view, content);
    view.mind.goals.iter().filter(|goal| !content.is_retired(goal.kind)).any(|goal| {
        content.goals[goal.kind.index()].methods.iter().copied().filter(|id| !content.is_retired(*id)).any(|id| {
            let method = &content.methods[id.index()];
            utility(view, content, &method.considerations, goal.priority).1
                && bind_method(view, content, goal, id, 0).is_some()
        })
    })
}

pub(super) fn method_candidates(view: &Deliberation, content: &Content) -> Vec<CandidateScore> {
    let mut candidates = scored_methods(view, content);
    for candidate in &mut candidates {
        if !candidate.allowed { continue; }
        let goal = &view.mind.goals[usize::from(candidate.goal.expect("method candidate has a goal"))];
        let method = &content.methods[usize::from(candidate.id)];
        candidate.allowed = bind_method(view, content, goal, method.id, 0).is_some();
    }
    order_methods(&mut candidates);
    candidates
}

/// Select the first viable candidate in the same score order without binding candidates
/// that cannot outrank it. The winning bound steps are reused by the new intention.
pub(super) fn best_method_candidate(view: &Deliberation, content: &Content, minimum_utility: Option<i32>) -> Option<(CandidateScore, Vec<BoundStep>)> {
    let mut candidates=RankedMethods::new(view,content);
    let rank=|candidate:&CandidateScore,result|{
        let goal=&view.mind.goals[usize::from(candidate.goal.expect("method candidate has a goal"))];
        let boss=if content.runtime.goal_name(goal.kind)==Some(GoalName::ClearBoss) {view.diagnostic_boss(content)}else{None};
        view.note(crate::instrumentation::Stage::MethodRank,boss,result);
    };
    while let Some(mut candidate)=candidates.next(minimum_utility) {
        if minimum_utility.is_some_and(|minimum|candidate.utility<=minimum) {
            rank(&candidate,Err(crate::instrumentation::Reason::Utility));
            break;
        }
        if !candidate.allowed {rank(&candidate,Err(crate::instrumentation::Reason::Utility));continue;}
        let goal=&view.mind.goals[usize::from(candidate.goal.expect("method candidate has a goal"))];
        let method=&content.methods[usize::from(candidate.id)];
        if let Some(steps)=bind_method(view,content,goal,method.id,0) {
            rank(&candidate,Ok(()));
            // The visible roster tips a plan when, without what it adds, a rival or the plan in hand would stand.
            let roster=super::roster::weighed(view,content,&method.considerations);
            if roster!=0 {
                let rival=std::iter::from_fn(||candidates.next(minimum_utility)).find(|other|other.allowed).map_or(i32::MIN,|other|other.utility).max(minimum_utility.unwrap_or(i32::MIN));
                let boss=if content.runtime.goal_name(goal.kind)==Some(GoalName::ClearBoss) {view.diagnostic_boss(content)}else{None};
                view.note(crate::instrumentation::Stage::RosterWeighed,boss,if candidate.utility-roster<=rival {Ok(())}else{Err(crate::instrumentation::Reason::Utility)});
            }
            candidate.terms=scores(view,content,&method.considerations,goal.priority).2;
            return Some((candidate,steps));
        }
        rank(&candidate,Err(view.binding_refusal.get().unwrap_or(crate::instrumentation::Reason::NoEligibleMethod)));
    }
    None
}

pub(super) fn career_candidates(view: &Deliberation, content: &Content) -> Vec<CandidateScore> {
    let mut result: Vec<_> = content.careers.iter().filter(|c| !content.is_retired(c.id)).map(|c| {
        let (utility, allowed, terms) = scores(view, content, &c.considerations, 0);
        CandidateScore { id: c.id.0, goal: None, utility, allowed, terms }
    }).collect();
    result.sort_by_key(|c| (std::cmp::Reverse(c.utility), c.id));
    result
}

pub(super) fn assumptions<'s>(view: &AgentView<'_>, content: &Content, steps: impl Iterator<Item=&'s BoundStep> + Clone) -> a2_base::FixedVec<AssumptionStatus,4> {
    let targets: Vec<_> = steps.clone().filter_map(|s| match s { BoundStep::Action(Action::Travel { to }) | BoundStep::Repeat { action: Action::Travel { to }, .. } => Some(*to), _ => None }).collect();
    let fighting_boss = steps.clone().any(|step| match step {
        BoundStep::Action(Action::FightBoss) | BoundStep::Repeat { action: Action::FightBoss, .. } => true,
        BoundStep::Pending { method, step, .. } => match content.methods[method.index()].steps[usize::from(*step)].operator {
            StepOperator::Verb(id) => content.runtime.verb_name(id) == Some(VerbName::FightBoss), _ => false,
        },
        _ => false,
    });
    // Only the kinds an assumption can be of are read; the order within each kind is kept,
    // and the stable sort below orders kinds apart.
    let assumed = |kind: &FactKindId| match content.runtime.fact_name(*kind) {
        Some(FactName::BossPattern) => fighting_boss,
        Some(FactName::LocationExists | FactName::ZoneDanger) => !targets.is_empty(),
        _ => false,
    };
    let kinds = (0..content.facts.len()).map(|index| FactKindId(u16::try_from(index).expect("fact kinds fit their id"))).filter(assumed);
    let mut relevant: Vec<_> = kinds.flat_map(|kind| view.beliefs.of_kind(kind)).filter(|b| {
        if b.confidence.get() < content.tuning.assumption_confidence { return false; }
        let name = content.runtime.fact_name(b.fact.kind);
        (fighting_boss && name == Some(FactName::BossPattern))
            || targets.iter().any(|target| b.fact.a == u32::from(target.0) && matches!(name, Some(FactName::LocationExists | FactName::ZoneDanger)))
    }).collect();
    // Final-phase knowledge is the most consequential assumption in a boss plan.
    relevant.sort_by_key(|b| (content.runtime.fact_name(b.fact.kind) != Some(FactName::BossPattern), std::cmp::Reverse(b.fact.b), b.fact.kind, b.fact.a));
    relevant.into_iter().take(4).map(|b| AssumptionStatus { fact: b.fact.clone(), value: b.value, confidence_min: Permille::new(i32::from(content.tuning.assumption_confidence)) }).collect()
}

// The actor's exact self-sign-up proves announcement succeeded even if a
// recipient's response wakes the organizer before the time action completes.
pub(super) fn announced_raid_commitment<'a>(view: &'a AgentView<'_>, boss: BossId, at: LocationId, window: &Window) -> Option<&'a CommitmentStatus> {
    view.commitments.iter().filter(|commitment| commitment.proposer == view.me.id && commitment.recipient == view.me.id
        && commitment.proposal == (Proposal::RaidSignup { boss })
        && commitment.location.as_ref().is_some_and(|location| *location == at)
        && commitment.window.as_ref() == Some(window)
        && commitment.obligations.iter().any(|obligation| obligation.player == view.me.id && obligation.duty == ObligationDuty::Attend))
        .max_by_key(|commitment| commitment.id)
}

pub(super) fn applied_raid_announcement(view: &AgentView<'_>, boss: BossId, at: LocationId, window: &Window) -> bool {
    announced_raid_commitment(view, boss, at, window).is_some()
}

pub(super) fn planned_episode_succeeded(view: &AgentView<'_>, intention: &IntentionStatus) -> bool {
    if let Some(BoundStep::Act(act)) = intention.steps.get(usize::from(intention.step)) {
        match act {
            Act::Propose { to, proposal, .. } => return applied_proposal(view, *to, proposal).is_some(),
            Act::AnnounceRaid { boss, at, window } => return applied_raid_announcement(view, *boss, *at, window),
            _ => {},
        }
    }
    if now(view) <= intention.last_step_at { return false; }
    let Some(outcome) = &view.last_outcome else { return false; };
    if let Some(step) = intention.steps.get(usize::from(intention.step)) {
        match step {
            BoundStep::Act(Act::Propose { to, proposal, .. }) => return applied_proposal(view, *to, proposal).is_some(),
            BoundStep::Act(_) | BoundStep::Pending { .. } | BoundStep::Attend { .. } => return false,
            BoundStep::Action(action) | BoundStep::Repeat { action, .. } => return match (action, &outcome.action) {
                // A journey of several hops goes well as long as each hop ends where it was headed.
                (Action::Travel { to }, Action::Travel { to: hop }) => *to == view.me.location || *hop == view.me.location,
                (Action::Hunt { .. }, Action::Hunt { .. }) => true,
                (Action::HangOut { .. }, Action::HangOut { .. }) => true,
                _ => *action == outcome.action,
            },
        }
    }
    false
}

pub(super) fn advance(view: &Deliberation, content: &Content, intention: &mut IntentionStatus) {
    // Receipts prove instant acts completed; reaching a journey's destination
    // proves arrival even when a paid gate leaves the clock unchanged.
    while let Some(step) = intention.steps.get(usize::from(intention.step)) {
        let applied = match step {
            BoundStep::Act(Act::Propose { to, proposal, .. }) => applied_proposal(view, *to, proposal).is_some(),
            BoundStep::Act(Act::AnnounceRaid { boss, at, window }) => applied_raid_announcement(view, *boss, *at, window),
            BoundStep::Action(Action::Travel { to }) => *to == view.me.location,
            _ => false,
        };
        if !applied { break; }
        intention.step = intention.step.checked_add(1).expect("bounded intention");
    }
    if now(view) <= intention.last_step_at { return; }
    let Some(outcome) = &view.last_outcome else { return; };
    let mut cursor = usize::from(intention.step);
    while cursor < intention.steps.len() {
        match &intention.steps[cursor] {
            BoundStep::Act(_) => cursor += 1,
            BoundStep::Action(Action::Travel { to }) if *to == view.me.location => cursor += 1,
            BoundStep::Attend { commitment } if view.commitments.iter().find(|c| c.id == *commitment).is_none_or(|c| !matches!(c.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)) => cursor += 1,
            _ => break,
        }
    }
    match intention.steps.get(cursor) {
        Some(BoundStep::Repeat { action, until, goal: kind, target }) => {
            let same_operator = match (action, &outcome.action) {
                (Action::Hunt { .. }, Action::Hunt { .. }) => true,
                _ => *action == outcome.action,
            };
            if same_operator && view.mind.goals.get(usize::from(intention.goal)).is_some_and(|goal| condition(view, content, &step_goal(goal, kind, *target), *until)) {
                intention.step = u8::try_from(cursor + 1).expect("bounded intention");
            }
        }
        Some(BoundStep::Action(action)) => {
            let matches = match action {
                Action::Travel { .. } => matches!(outcome.action, Action::Travel { .. }),
                Action::HangOut { .. } => matches!(outcome.action, Action::HangOut { .. }),
                _ => outcome.action == *action,
            };
            if matches {
                let completed = !matches!(action, Action::Travel { .. });
                intention.step = u8::try_from(cursor + usize::from(completed)).expect("bounded intention");
            }
        }
        Some(BoundStep::Pending { .. }) | None if matches!(outcome.action, Action::Wait { .. } | Action::HangOut { .. } | Action::Travel { .. }) => {
            intention.step = u8::try_from(cursor).expect("bounded intention");
        }
        _ => {}
    }
    intention.last_step_at = now(view);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{review,review_with_cause,decide,subjective,pack,view,zone_belief,tempering,forge};
    use a2_content::*;

    #[test]
    fn methods_ranked_by_ceiling_choose_what_scoring_every_method_chooses() {
        let mut content=pack();
        for (id,curve,weight) in [(2,0,400),(3,1,700),(4,0,300),(5,1,250),(6,0,1000),(7,1,700)] {
            content.considerations.push(ConsiderationDef {says:String::new(),id:ConsiderationId(id),name:format!("weighed-{id}"),input:"trait".into(),argument:Some(ConsiderationArgument::Trait(TraitId(1))),curve:CurveId(curve),weight});
        }
        let weighed=|ids:&[(u16,bool)]|ids.iter().map(|&(id,gate)|WeightedConsideration {consideration:ConsiderationId(id),gate}).collect::<Vec<_>>();
        let unbound=vec![StepDef {operator:StepOperator::Verb(VerbId(1)),selector:None,argument:None,until:None}];
        let methods=[(weighed(&[(0,true),(2,false)]),true),(weighed(&[(1,false),(3,false)]),false),(weighed(&[(4,false)]),true),(weighed(&[(3,true),(5,false)]),false),(weighed(&[(0,false),(1,false)]),true),(weighed(&[]),true),(weighed(&[(6,false)]),true),(weighed(&[(7,false)]),true)];
        for (id,(considerations,binds)) in methods.into_iter().enumerate() {
            let id=MethodId(u16::try_from(id+1).unwrap());
            let steps=if binds {content.methods[0].steps.clone()} else {unbound.clone()};
            content.methods.push(MethodDef {id,name:format!("method-{}",id.0),considerations,steps,..content.methods[0].clone()});
            content.goals[0].methods.push(id);
        }
        let mut agree=|content:&mut Content|{
            let mut actor=view();actor.mind=review(&actor,content);
            for boldness in [0,250,500,1000] {for sociability in [0,1,250,405,600,999,1000] {
                actor.mind.traits[0].value=Permille::new(boldness);
                actor.mind.traits[1].value=Permille::new(sociability);
                let seen=subjective(&actor,content);
                let deliberation=Deliberation::new(&seen,content);
                let every=method_candidates(&deliberation,content);
                for minimum in [None,Some(-1000),Some(0),Some(600),Some(1000),Some(1300),Some(2000)] {
                    let expected=every.iter().take_while(|candidate|minimum.is_none_or(|minimum|candidate.utility>minimum)).find(|candidate|candidate.allowed).map(|candidate|(candidate.id,candidate.goal,candidate.utility));
                    let chosen=best_method_candidate(&deliberation,content,minimum).map(|(candidate,_)|(candidate.id,candidate.goal,candidate.utility));
                    assert_eq!(chosen,expected,"boldness {boldness}, sociability {sociability}, minimum {minimum:?}");
                }
            }}
        };
        agree(&mut content);
        content.goals[0].methods=vec![MethodId(7),MethodId(8)];
        agree(&mut content);
    }

    #[test]
    fn successive_instant_hub_journeys_finish_without_replaying_the_previous_destination() {
        let mut content=pack();content.tuning.gate_fee=5;
        let town=content.locations[0].clone();
        for id in 3..5 {content.locations.push(LocationDef {id:LocationId(id),name:format!("hub-{id}"),..town.clone()});}
        let floor=|number,locations|FloorDef {number,locations,boss:None,monsters:Vec::new(),items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
        content.floors=vec![floor(1,vec![LocationId(0),LocationId(1),LocationId(2)]),floor(2,vec![LocationId(3)]),floor(3,vec![LocationId(4)])];
        let mut actor=view();actor.mind=review(&actor,&content);
        let mut intention=actor.mind.intention.take().unwrap();
        intention.steps=[BoundStep::Action(Action::Travel {to:LocationId(3)}),BoundStep::Action(Action::Travel {to:LocationId(4)}),BoundStep::Action(Action::Wait {minutes:30})].into();
        intention.step=0;intention.last_step_at=now(&AgentView::from_observation(&actor));
        let started=intention.last_step_at;
        for (arrived,next) in [(LocationId(3),Action::Travel {to:LocationId(4)}),(LocationId(4),Action::Wait {minutes:30})] {
            actor.me.location=arrived;actor.here.location=arrived;
            actor.here.routes=vec![RouteStatus {to:if arrived==LocationId(3) {LocationId(4)} else {LocationId(3)},minutes:0,fee:5}];
            actor.last_outcome=Some(ActionOutcome {action:Action::Travel {to:arrived},minutes:0,encounters_won:0,damage_taken:0,remedies_used:0,col:-5,xp:0,loot:Vec::new(),learned:Vec::new(),events:Vec::new()});
            let seen=subjective(&actor,&mut content);
            assert_eq!(now(&seen),started,"a paid gate takes no minutes");
            advance(&Deliberation::new(&seen,&content),&content,&mut intention);
            actor.mind.intention=Some(intention.clone());
            let seen=subjective(&actor,&mut content);
            assert_eq!(super::super::actions::next_action(&Deliberation::new(&seen,&content),&content,&mut Vec::new()),Some(next));
        }
    }

    #[test]
    fn dungeon_scout_recruits_again_until_actual_company_makes_entry_safe() {
        let (content, mut actor) = crate::agent::fixtures::dungeon_scout_fixture();
        let complete_wait = |actor: &mut Observation, action: Action| {
            let Action::Wait { minutes } = action else { panic!("recruitment waits for an actual response"); };
            let at = now(&AgentView::from_observation(actor)).plus_minutes(u32::from(minutes));
            actor.time = Clock { day: at.day(), minute_of_day: at.minute_of_day() };
            actor.last_outcome = Some(ActionOutcome { action: Action::Wait { minutes }, minutes: u32::from(minutes), encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        };
        actor.beliefs[1].value = 8;
        for id in 2..4 { actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, player: PlayerId(id), level: 8, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), weapon: None, party: None, raid: None, missing_parts: Vec::new() }); }
        actor.mind = review(&actor, &content);
        let first = decide(&actor, &content);
        assert!(first.acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(1), proposal: Proposal::PartyInvite, .. })));
        // Recruits attach when the leader's current episode ends, then the leader wakes.
        complete_wait(&mut actor, first.action);
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: actor.me.id, members: vec![actor.me.id, PlayerId(1)], next_action: None });
        actor.here.players[0].party = Some(PartyId(0));
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: actor.me.id, recipient: PlayerId(1), proposal: Proposal::PartyInvite, state: CommitmentState::Kept, obligations: vec![], offered_items: vec![], window: None, location: Some(actor.me.location) });
        actor.mind = review(&actor, &content);
        let second = decide(&actor, &content);
        assert!(second.acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(2), proposal: Proposal::PartyInvite, .. })));
        assert!(!matches!(second.action, Action::Travel { to: LocationId(2) }));
        complete_wait(&mut actor, second.action);
        actor.me.party.as_mut().unwrap().members.push(PlayerId(2));
        actor.here.players[1].party = Some(PartyId(0));
        actor.commitments.push(CommitmentStatus { id: CommitmentId(1), proposer: actor.me.id, recipient: PlayerId(2), proposal: Proposal::PartyInvite, state: CommitmentState::Kept, obligations: vec![], offered_items: vec![], window: None, location: Some(actor.me.location) });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });
        actor.me.location = LocationId(2);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 30 }];
        actor.here.inn = None;
        actor.time.minute_of_day += 30;
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(2) }, minutes: 30, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Explore);
    }

    #[test]
    fn dungeon_scout_does_not_reuse_a_departed_recruits_kept_invitation() {
        let (mut content, mut actor) = crate::agent::fixtures::dungeon_scout_fixture();
        actor.beliefs[1].value = 8;
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: actor.me.id, members: vec![actor.me.id, PlayerId(3)], next_action: None });
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, player: PlayerId(2), level: 8, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, player: PlayerId(3), level: 8, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), weapon: None, party: Some(PartyId(0)), raid: None, missing_parts: Vec::new() });
        let until = SimTime::ZERO.plus_minutes(u32::from(content.tuning.max_episode_minutes));
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: actor.me.id, recipient: PlayerId(1), proposal: Proposal::PartyInvite, state: CommitmentState::Kept, obligations: vec![], offered_items: vec![], window: Some(Window { start: SimTime::ZERO, end: until }), location: Some(actor.me.location) });
        actor.mind.intention = None;
        actor.mind = review(&actor, &content);
        let turn = decide(&actor, &content);
        assert!(turn.acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(2), proposal: Proposal::PartyInvite, .. })));
        assert!(!turn.acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(1), proposal: Proposal::PartyInvite, .. })));
        assert!(!matches!(turn.action, Action::Travel { to: LocationId(2) }));
        let scene = subjective(&actor, &mut content);
        assert!(!party_invite_available(&scene, PlayerId(1)));
        actor.time = Clock { day: until.day(), minute_of_day: until.minute_of_day() };
        let scene = subjective(&actor, &mut content);
        assert!(party_invite_available(&scene, PlayerId(1)), "a departed member can be recruited again after the prior receipt's window");
    }

    #[test]
    fn step_binding_counts_passes_and_preserves_specific_and_generic_refusals() {
        use crate::instrumentation::{DecisionTallies,Tallies,Stage,Reason as Diagnostic};
        let mut content=pack();
        content.verbs.push(VerbDef {id:VerbId(2),name:"propose".into(),kind:VerbKind::Act,resolver:"propose".into(),describe:String::new(),min_minutes:0,max_minutes:0,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
        let mut actor=view();actor.mind=review(&actor,&content);
        let observed=subjective(&actor,&mut content);let mut local=DecisionTallies::default();
        let counted=Deliberation::counted(&observed,&content,Some(&local));
        let goal=&actor.mind.goals[0];
        let travel=&content.methods[0].steps[0];
        assert_eq!(bind_step(&counted,&content,goal,travel,&crate::agent::fixtures::runtime_step(travel),0),Some(vec![BoundStep::Action(Action::Travel {to:LocationId(1)})]));
        let hunt=&content.methods[0].steps[1];
        assert_eq!(bind_step(&counted,&content,goal,hunt,&crate::agent::fixtures::runtime_step(hunt),0),None);
        let propose=StepDef {operator:StepOperator::Verb(VerbId(2)),selector:None,argument:None,until:None};
        assert_eq!(bind_step(&counted,&content,goal,&propose,&crate::agent::fixtures::runtime_step(&propose),0),None);
        let mut tallies=Tallies::new(0);tallies.merge(&mut local);
        let steps=tallies.count(Stage::StepBinding);
        assert_eq!((steps.attempts,steps.passed,steps.reasons),(3,1,vec![(Diagnostic::NotAllowedHere,1),(Diagnostic::NoEligiblePartner,1)]));
    }

    #[test]
    fn bindable_method_query_matches_trace_across_gates_binding_and_retirement() {
        let mut content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.mind.intention = None;
        let original = content.methods[0].clone();
        content.methods.clear();
        for id in 0..3 {
            let mut method = original.clone();
            method.id = MethodId(id);
            method.name = format!("bindability-{id}");
            if id == 0 { method.steps = vec![StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None }]; }
            if id == 1 { method.considerations = vec![WeightedConsideration { consideration: ConsiderationId(1), gate: true }]; }
            content.methods.push(method);
        }
        for confidence in [0, 600, 1000] {
            actor.mind.traits[0].value = Permille::new(confidence);
            for mask in 0..8 {
                content.goals[0].methods = (0..3).rev().filter(|id| mask & (1 << id) != 0).map(MethodId).collect();
                for retired in [None, Some(MethodId(2).into()), Some(GoalKindId(0).into())] {
                    content.retired = retired.into_iter().collect();
                    let scene = subjective(&actor, &mut content);
                    let expected = trace_view(&scene, &content).methods.iter().any(|candidate| candidate.allowed);
                    assert_eq!(has_bindable_method_view(&scene, &content), expected, "{confidence} {mask} {retired:?}");
                }
            }
        }
        actor.mind.goals.clear();
        let scene = subjective(&actor, &mut content);
        assert!(!has_bindable_method_view(&scene, &content));
    }

    #[test]
    fn choosing_a_method_and_tracing_it_agree_after_gates_and_binding_failures() {
        let mut content = pack();
        let original = content.methods[0].clone();
        content.methods.clear();
        for id in 0..4 {
            let mut method = original.clone();
            method.id = MethodId(id);
            method.name = format!("choice-{id}");
            method.considerations = vec![WeightedConsideration { consideration: ConsiderationId(0), gate: false }];
            if id == 0 { method.steps = vec![StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None }]; }
            if id == 1 { method.considerations.push(WeightedConsideration { consideration: ConsiderationId(1), gate: true }); }
            content.methods.push(method);
        }
        content.goals[0].methods = vec![MethodId(3), MethodId(2), MethodId(1), MethodId(0)];
        let mut actor = view();
        actor.mind.traits[0].value = Permille::ONE;
        actor.mind = review(&actor, &content);
        let chosen = actor.mind.intention.as_ref().expect("the lower viable method is chosen");
        assert_eq!(chosen.method, MethodId(2), "an unbindable first choice and a failed gate do not block the next viable one, with ties in ID order");
        assert_eq!(chosen.steps[0], BoundStep::Action(Action::Travel { to: LocationId(1) }));
        assert!(matches!(chosen.steps[1], BoundStep::Pending { method: MethodId(2), step: 1, .. }));
        let traced = crate::agent::fixtures::trace(&actor, &content);
        assert_eq!(traced.methods.iter().map(|candidate| (candidate.id, candidate.allowed)).collect::<Vec<_>>(), vec![(0, false), (1, false), (2, true), (3, true)]);
        let winner = traced.methods.iter().find(|candidate| candidate.allowed).unwrap();
        assert_eq!((winner.id, winner.utility), (chosen.method.0, chosen.utility));
        for reason in top_reasons(winner.terms.clone()) { assert!(chosen.reasons.iter().any(|chosen| *chosen == reason)); }
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
    }

    #[test]
    fn travel_completion_advances_the_same_intention_to_its_late_bound_hunt() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, started);
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 1 });
        let first = actor.mind.clone();
        assert_eq!(review(&actor, &content), first);
    }

    #[test]
    fn follower_leaves_an_advertised_hunt_that_exceeds_its_own_risk_tolerance() {
        let content = pack();
        let mut actor = view();
        actor.me.location = LocationId(2);
        actor.beliefs[1].value = 10;
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: PlayerId(1), members: vec![], next_action: Some(Action::Hunt { hours: 1 }) });
        assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty));
        actor.me.party.as_mut().unwrap().suspended = true;
        assert!(!decide(&actor, &content).acts.contains(&Act::LeaveParty));
    }

    #[test]
    fn planned_hunting_finishes_before_fatigue_weakens_attacks() {
        let mut content = pack();
        content.verbs[1].max_minutes = 360;
        content.tuning.hunt_fatigue = 200;
        content.tuning.emergency_fatigue = 1000;
        content.tuning.fatigue_penalty_at = 700;
        content.methods[0].steps.remove(0);
        let mut actor = view();
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.me.fatigue = 100;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 3 });
        content.tuning.hunt_fatigue = 0;
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 6 });
    }

    #[test]
    fn a_planned_hunt_recovers_when_one_hour_would_weaken_attacks() {
        let mut content = pack();
        content.tuning.hunt_fatigue = 200;
        content.tuning.emergency_fatigue = 1000;
        content.tuning.fatigue_penalty_at = 700;
        content.methods[0].steps.remove(0);
        content.methods[0].steps[0].until = Some("level-at-least".into());
        let mut actor = view();
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        actor.mind = review(&actor, &content);
        actor.me.fatigue = 700;
        let intention = actor.mind.intention.clone();
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention, intention);
        assert!(!health_emergency(&subjective(&actor,&mut content), &content));
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: PlayerId(1), members: vec![], next_action: Some(Action::Travel { to: LocationId(0) }) });
        let following = decide(&actor, &content);
        assert!(!following.acts.contains(&Act::LeaveParty));
        assert!(matches!(following.action, Action::Wait { .. }));
        actor.me.party = None;
        actor.me.location = LocationId(0);
        actor.here.location = actor.me.location;
        assert_eq!(decide(&actor, &content).action, Action::Rest { hours: 6 });
        assert_eq!(actor.mind.intention, intention);
        content.tuning.hunt_fatigue = 0;
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        assert!(matches!(decide(&actor, &content).action, Action::Hunt { .. }));
    }

    #[test]
    fn hunting_for_income_sells_when_the_safe_hunt_budget_is_exhausted_before_recovering() {
        let mut content = pack();
        content.tuning.hunt_fatigue = 26;
        content.tuning.emergency_fatigue = 1000;
        content.tuning.fatigue_penalty_at = 700;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "hide".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        content.goals[0].name = "earn-col".into();
        content.goals[0].complete = "wallet-at-least".into();
        content.methods[0].steps[1].until = Some("fatigue-high".into());
        content.methods[0].steps.push(StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("nearest-safe-town".into()), argument: None, until: None });
        content.verbs.push(VerbDef { id: VerbId(2), name: "sell".into(), kind: VerbKind::Act, resolver: "sell".into(), describe: "Sell".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods[0].steps.push(StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None });
        let mut actor = view();
        actor.me.col = 0;
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        actor.time.minute_of_day += 60;
        actor.me.fatigue = 673;
        actor.last_outcome.as_mut().unwrap().action = Action::Hunt { hours: 1 };
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 1 });
        actor.time.minute_of_day += 60;
        actor.me.fatigue = 699;
        actor.me.inventory.push(InventoryEntry { item: None, kind: ItemKindId(0), qty: 3, plus: 0, durability: 0, grade: 0 });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.time.minute_of_day += 20;
        actor.me.location = LocationId(0);
        actor.here.location = actor.me.location;
        actor.here.inn.as_mut().unwrap().fee = 10;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(1), minutes: 20 }];
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![], buyback: vec![BuybackQuote { kind: actor.me.inventory[0].kind, unit_price: 5 }], services: vec![] });
        actor.last_outcome.as_mut().unwrap().action = Action::Travel { to: LocationId(0) };
        actor.mind = review(&actor, &content);
        let sale = decide(&actor, &content);
        assert!(sale.acts.contains(&Act::Sell { vendor: VendorId(0), item: ItemKindId(0), qty: 3 }));
        assert!(!matches!(sale.action, Action::Rest { .. }));
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, started);
        actor.me.inventory.clear();
        actor.me.col = 15;
        actor.time.minute_of_day += 360;
        actor.last_outcome.as_mut().unwrap().action = sale.action;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Rest { hours: 6 });
    }

    #[test]
    fn repeated_hunting_keeps_the_plan_and_finishes_before_emergency_recovery() {
        let mut content = pack();
        content.methods[0].steps[1].until = Some("fatigue-high".into());
        content.methods[0].steps.push(StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("nearest-safe-town".into()), argument: None, until: None });
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let adopted = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        actor.time.minute_of_day += 60;
        actor.last_outcome.as_mut().unwrap().action = Action::Hunt { hours: 1 };
        actor.me.fatigue = 400;
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, adopted);
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 1 });
        actor.time.minute_of_day += 60;
        actor.me.fatigue = 800;
        let (mind, cause) = review_with_cause(&actor, &content);
        actor.mind = mind;
        assert_eq!(cause, ReviewCause::Emergency);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, adopted);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        assert!(matches!(actor.mind.intention.as_ref().unwrap().steps.get(usize::from(actor.mind.intention.as_ref().unwrap().step)), Some(BoundStep::Pending { .. })));
    }

    #[test]
    fn leveling_during_a_quest_keeps_the_return_and_turn_in_plan() {
        let mut content = pack();
        content.methods[0].steps[1].until = Some("quest-items-owned".into());
        content.methods[0].steps.push(StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("quest-for".into()), argument: None, until: None });
        content.verbs.push(VerbDef { id: VerbId(2), name: "turn-in".into(), kind: VerbKind::Act, resolver: "turn-in".into(), describe: "TurnIn".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods[0].steps.push(StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None });
        let mut actor = view();
        actor.me.quests.push(QuestStatus { quest: QuestId(0), description: "Collect".into(), location: actor.me.location, needs: ItemRequirement { kind: ItemKindId(0), qty: 2 }, reward: ItemKindId(1), accepted: true, completed: false });
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        actor.time.minute_of_day += 60;
        actor.me.level += 1;
        actor.last_outcome.as_mut().unwrap().action = Action::Hunt { hours: 1 };
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, started);
        assert_eq!(actor.mind.goals[0].target, 4);
        actor.me.inventory.push(InventoryEntry { item: None, kind: actor.me.quests[0].needs.kind, qty: 2, plus: 0, durability: 0, grade: 0 });
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.me.location = actor.me.quests[0].location;
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::TurnIn { quest: QuestId(0) }));
        assert!(matches!(turn.action, Action::Wait { .. }));
    }

    #[test]
    fn broken_weapon_maintenance_preserves_the_persistent_plan() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "weapon".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 10, defense: 0, per_plus: 1, max_plus: 3, durability: 100, heal: 0, buy_price: 100, sell_price: 25, weapon_type: None, armor_slot: None });
        let mut actor = view();
        actor.me.weapon = Some(EquipmentStatus { item: ItemId(0), kind: ItemKindId(0), plus: 0, durability: 0, grade: 0 });
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(1), proficiency: Permille::new(500) });
        actor.mind = review(&actor, &content);
        let planned = actor.mind.intention.clone();
        assert_eq!(decide(&actor, &content).action, Action::Repair { item: ItemId(0) });
        assert_eq!(review(&actor, &content).intention, planned);
    }

    #[test]
    fn a_subgoal_finishes_at_its_captured_target_and_resumes_the_parent_method() {
        let mut content = pack();
        content.methods[0].steps[1].until = Some("level-at-least".into());
        content.goals.push(GoalDef { id: GoalKindId(1), name: "parent-purpose".into(), complete: "ongoing".into(), abandon_after_failures: 3, abandon_if: vec![], methods: vec![MethodId(1)] });
        content.methods.push(MethodDef {says: String::new(),  id: MethodId(1), name: "prepare-and-return".into(), goal: GoalKindId(1), min_minutes: 360, considerations: vec![], steps: vec![StepDef { operator: StepOperator::Subgoal(GoalKindId(0)), selector: None, argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("nearest-safe-town".into()), argument: None, until: None }] });
        content.careers[0].goals = vec![(GoalKindId(1), 600)];
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let adopted = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        actor.time.minute_of_day += 60;
        actor.me.level = 4;
        actor.last_outcome.as_mut().unwrap().action = Action::Hunt { hours: 1 };
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, adopted);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
    }

    #[test]
    fn follower_recovery_forecasts_advertised_work_instead_of_its_private_hunt() {
        let mut content = pack();
        content.tuning.hunt_fatigue = 200;
        content.tuning.fatigue_penalty_at = 700;
        content.tuning.emergency_fatigue = 850;
        // The raid in these views is on a boss, so the pack has one.
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:0,raid_min_size:0 });
        for in_raid in [false, true] {
            let mut actor = view();
            actor.mind = review(&actor, &content);
            actor.me.fatigue = 640;
            let leader = PlayerId(1);
            if in_raid {
                actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(0), leader, members: vec![], next_action: Some(Action::Travel { to: LocationId(1) }) });
            } else {
                actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader, members: vec![], next_action: Some(Action::Travel { to: LocationId(1) }) });
            }
            let following = decide(&actor, &content);
            assert!(!following.acts.contains(&Act::LeaveParty));
            assert!(matches!(following.action, Action::Wait { .. }));

            if in_raid { actor.me.raid.as_mut().unwrap().next_action = Some(Action::Wait { minutes: 120 }); }
            else { actor.me.party.as_mut().unwrap().next_action = Some(Action::Wait { minutes: 120 }); }
            let independent = decide(&actor, &content);
            assert!(independent.acts.contains(&Act::LeaveParty));
            assert_eq!(independent.action, Action::Rest { hours: 6 });

            actor.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::Wait { minutes: 300 })].into();
            if in_raid { actor.me.raid.as_mut().unwrap().next_action = Some(Action::Hunt { hours: 1 }); }
            else { actor.me.party.as_mut().unwrap().next_action = Some(Action::Hunt { hours: 1 }); }
            let recovering = decide(&actor, &content);
            assert!(recovering.acts.contains(&Act::LeaveParty));
            assert_eq!(recovering.action, Action::Rest { hours: 6 });

            if in_raid { actor.me.raid.as_mut().unwrap().next_action = Some(Action::Travel { to: LocationId(1) }); }
            else { actor.me.party.as_mut().unwrap().next_action = Some(Action::Travel { to: LocationId(1) }); }
            actor.me.hp = 1;
            assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty));
            actor.me.hp = actor.me.hp_max;
            actor.me.fatigue = content.tuning.emergency_fatigue;
            assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty));
        }
    }

    #[test]
    fn completing_a_method_cycle_preserves_an_unfinished_ongoing_intention() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.mind = review(&actor, &content);
        let initial = actor.mind.intention.clone().unwrap();
        actor.time.minute_of_day += 60;
        actor.last_outcome = Some(ActionOutcome { action: Action::Hunt { hours: 1 }, minutes: 60, encounters_won: 1, damage_taken: 0, remedies_used: 0, col: 1, xp: 1, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        let renewed = actor.mind.intention.as_ref().unwrap();
        assert_eq!(renewed.started, initial.started);
        assert_eq!(renewed.protected_until, initial.protected_until);
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 1 });
    }

    #[test]
    fn repeated_hunting_returns_to_its_bound_source_after_a_recovery_detour() {
        let mut content = pack();
        content.methods[0].steps[1].until = Some("level-at-least".into());
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::Travel { to: LocationId(1) }), BoundStep::Repeat { action: Action::Hunt { hours: 1 }, until: Condition::LevelAtLeast, goal: actor.mind.goals[0].kind, target: actor.mind.goals[0].target }].into();
        actor.mind.intention.as_mut().unwrap().step = 1;
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
    }

    #[test]
    fn training_rejects_a_trivial_source_while_cash_hunting_can_still_use_it() {
        let mut content = pack();
        content.tuning.xp_danger = vec![(-3, 0), (-2, 50), (-1, 120), (0, 200), (1, 300), (2, 450), (3, 650)];
        let mut actor = view();
        actor.me.level = 6;
        actor.beliefs = vec![zone_belief(1, 1), zone_belief(2, 6)];
        assert_eq!(training_zone(&Deliberation::new(&subjective(&actor,&mut content), &content), &content), Some(LocationId(2)));
        actor.beliefs.pop();
        assert_eq!(training_zone(&Deliberation::new(&subjective(&actor,&mut content), &content), &content), None);
        assert_eq!(hunting_zone(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, false), Some(LocationId(1)));
        assert_eq!(input(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Input::NeedsNewTrainingZone, None), 1000);
    }

    #[test]
    fn boss_training_prefers_its_floor_only_among_usable_equal_share_ground() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        let floor = |number, locations| a2_content::FloorDef {number, locations, monsters: Vec::new(), boss: None, items: Vec::new(), vendors: Vec::new(), quests: Vec::new()};
        content.floors = vec![floor(1, vec![LocationId(0), LocationId(1)]), floor(2, vec![LocationId(2)])];
        content.tuning.xp_danger = vec![(-3, 0), (-1, 120), (0, 200), (1, 300)];
        actor.beliefs[0].value = 8;
        actor.here.routes = vec![RouteStatus { to: LocationId(1), minutes: 10, fee: 0 }, RouteStatus { to: LocationId(2), minutes: 30, fee: 0 }];
        let step = StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("best-training-zone".into()), argument: None, until: None };
        let bound = |actor: &Observation, content: &mut Content, name: &str, at| {
            content.goals[0].name = name.into();
            let scene = subjective(actor, content);
            let goal = GoalStatus { kind: GoalKindId(0), origin: GoalOrigin::Career(CareerId(0)), target: 0, priority: 1000, progress: Permille::ZERO, failures: 0, abandonment: Vec::new(), created: SimTime(0) };
            assert_eq!(bind_step(&Deliberation::new(&scene, content), content, &goal, &step, &crate::agent::fixtures::runtime_step(&step), 0),
                Some(vec![BoundStep::Action(Action::Travel { to: LocationId(at) })]));
        };
        bound(&actor, &mut content, "clear-boss", 2);
        bound(&actor, &mut content, "level-up", 1);
        actor.beliefs[1].value = 7;
        bound(&actor, &mut content, "clear-boss", 1);
        actor.beliefs[1].value = 99;
        bound(&actor, &mut content, "clear-boss", 1);
        actor.beliefs[1].value = 8;
        actor.here.routes[1].fee = u32::MAX;
        bound(&actor, &mut content, "clear-boss", 1);
        actor.here.routes[1].fee = 0;
        actor.mind.unproductive_training.push(UnproductiveTrainingStatus { location: LocationId(2), day: actor.time.day });
        bound(&actor, &mut content, "clear-boss", 1);
    }

    #[test]
    fn completed_empty_training_replans_to_other_known_ground_without_abandoning_its_goal() {
        let mut content = pack();
        content.tuning.xp_danger=vec![(-3,0),(-2,50),(0,200)];
        content.methods[0].steps[0].selector = Some("best-training-zone".into());
        content.methods[0].steps[1].until = Some("level-at-least".into());
        let mut actor = view();
        actor.beliefs = vec![zone_belief(1, 4), zone_belief(2, 4)];
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus { fee: 0, to: LocationId(2), minutes: 30 }];
        actor.mind = review(&actor, &content);
        actor.mind.intention.as_mut().unwrap().step = 1;
        let original_goal = actor.mind.goals[0].clone();
        actor.time.minute_of_day += 60;
        actor.last_outcome = Some(ActionOutcome { action: Action::Hunt { hours: 1 }, minutes: 60, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        assert!(!crate::agent::fixtures::trace(&actor,&content).retention.unwrap().retained);
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.goals[0].kind, original_goal.kind);
        assert_eq!(actor.mind.goals[0].target, original_goal.target);
        assert_eq!(actor.mind.goals[0].failures, 0);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });
    }

    #[test]
    fn interrupted_hunts_and_useful_resource_hunts_do_not_report_empty_training_ground() {
        let mut content = pack();
        content.tuning.xp_danger=vec![(-3,0),(-2,50),(0,200)];
        content.methods[0].steps[0].selector = Some("best-training-zone".into());
        content.methods[0].steps[1].until = Some("level-at-least".into());
        for (minutes, wins, damage, col, xp, loot) in [
            (30, 0, 0, 0, 0, vec![]),
            (60, 0, 1, 0, 0, vec![]),
            (60, 1, 0, 0, 0, vec![]),
            (60, 0, 0, 1, 0, vec![]),
            (60, 0, 0, 0, 1, vec![]),
            (60, 0, 0, 0, 0, vec![InventoryEntry { item: None, kind: ItemKindId(0), qty: 1, plus: 0, durability: 0, grade: 0 }]),
        ] {
            let mut actor = view();
            actor.me.location = LocationId(1);
            actor.here.location = actor.me.location;
            actor.mind = review(&actor, &content);
            actor.mind.intention.as_mut().unwrap().step = 1;
            actor.time.minute_of_day += 60;
            actor.last_outcome = Some(ActionOutcome { action: Action::Hunt { hours: 1 }, minutes, encounters_won: wins, damage_taken: damage, remedies_used: 0, col, xp, loot, learned: vec![], events: vec![] });
            actor.mind = review(&actor, &content);
            assert!(matches!(decide(&actor, &content).action, Action::Hunt { .. }), "a productive or interrupted attempt is not proof that the ground is empty");
        }
    }

    #[test]
    fn empty_training_is_remembered_through_waiting_then_retried_on_the_next_calendar_day() {
        let mut content=pack();
        content.tuning.xp_danger=vec![(-3,0),(-2,50),(0,200)];
        content.methods[0].steps[0].selector=Some("best-training-zone".into());
        content.methods[0].steps[1].until=Some("level-at-least".into());
        let mut actor=view();
        actor.me.location=LocationId(1);actor.here.location=actor.me.location;
        actor.beliefs=vec![zone_belief(1,4)];
        actor.mind=review(&actor,&content);
        actor.time.minute_of_day+=60;
        actor.last_outcome=Some(ActionOutcome {action:Action::Hunt {hours:1},minutes:60,encounters_won:0,damage_taken:0,remedies_used:0,col:0,xp:0,loot:vec![],learned:vec![],events:vec![]});
        actor.mind=review(&actor,&content);
        assert_eq!(actor.mind.unproductive_training,vec![UnproductiveTrainingStatus {location:LocationId(1),day:0}]);
        assert_eq!(actor.mind.goals.len(),1);
        assert!(!matches!(decide(&actor,&content).action,Action::Hunt {..}));
        actor.time.minute_of_day+=60;
        actor.last_outcome=Some(ActionOutcome {action:Action::Wait {minutes:60},minutes:60,encounters_won:0,damage_taken:0,remedies_used:0,col:0,xp:0,loot:vec![],learned:vec![],events:vec![]});
        actor.mind=review(&actor,&content);
        assert!(!matches!(decide(&actor,&content).action,Action::Hunt {..}));
        actor.time.day=1;actor.time.minute_of_day=0;
        actor.mind=review(&actor,&content);
        assert!(actor.mind.unproductive_training.is_empty());
        assert!(matches!(decide(&actor,&content).action,Action::Hunt {..}));
    }

    #[test]
    fn empty_cash_hunts_do_not_create_training_memory_and_own_returns_clear_it() {
        let mut content=pack();
        content.methods[0].steps[1].until=Some("wallet-at-least".into());
        let mut actor=view();actor.me.location=LocationId(1);actor.here.location=actor.me.location;
        actor.me.col=0;
        actor.mind=review(&actor,&content);
        actor.time.minute_of_day+=60;
        actor.last_outcome=Some(ActionOutcome {action:Action::Hunt {hours:1},minutes:60,encounters_won:0,damage_taken:0,remedies_used:0,col:0,xp:0,loot:vec![],learned:vec![],events:vec![]});
        actor.mind=review(&actor,&content);
        assert!(actor.mind.unproductive_training.is_empty());
        assert!(matches!(decide(&actor,&content).action,Action::Hunt {..}));
        actor.mind.unproductive_training=vec![UnproductiveTrainingStatus {location:LocationId(1),day:0}];
        actor.last_outcome.as_mut().unwrap().col=1;
        actor.mind=review(&actor,&content);
        assert!(actor.mind.unproductive_training.is_empty());
    }

    #[test]
    fn a_scout_finishes_authored_exploration_after_charting_a_waypoint_and_renews_successful_discovery() {
        let mut content=pack();
        content.goals[0].name="discover".into();content.goals[0].complete="known-locations-at-least".into();
        content.verbs.push(VerbDef {id:VerbId(2),name:"explore".into(),kind:VerbKind::Action,resolver:"explore".into(),describe:"Explore".into(),min_minutes:60,max_minutes:60,fatigue_per_hour:0,learns:vec![],chronicles:vec![]});
        content.methods[0].steps[0].selector=Some("frontier-target".into());
        content.methods[0].steps[1].operator=StepOperator::Verb(VerbId(2));
        let mut actor=view();actor.mind=review(&actor,&content);
        assert_eq!(decide(&actor,&content).action,Action::Travel {to:LocationId(1)});
        actor.time.minute_of_day+=20;actor.me.location=LocationId(1);actor.here.location=actor.me.location;
        actor.map.places=vec![LocationId(0),LocationId(1),LocationId(2)];
        actor.here.routes=vec![RouteStatus {fee:0,to:LocationId(0),minutes:20},RouteStatus {fee:0,to:LocationId(2),minutes:30}];
        actor.last_outcome=Some(ActionOutcome {action:Action::Travel {to:LocationId(1)},minutes:20,encounters_won:0,damage_taken:0,remedies_used:0,col:0,xp:0,loot:vec![],learned:vec![],events:vec![]});
        actor.mind=review(&actor,&content);
        assert_eq!(decide(&actor,&content).action,Action::Explore);
        actor.time.minute_of_day+=60;actor.me.explored_locations.push(LocationId(1));
        actor.last_outcome.as_mut().unwrap().action=Action::Explore;
        let (mind,_,transitions)=crate::agent::fixtures::review_with_transitions(&actor,&content);
        assert!(transitions.iter().any(|transition|matches!(transition,GoalTransition::Achieved(_))));
        assert_eq!(mind.goals.len(),1);assert_eq!(mind.goals[0].target,4);
        actor.mind=mind;
        let same_minute=review(&actor,&content);
        assert_eq!(same_minute.goals,actor.mind.goals,"a repeated review cannot renew a still-unmet target");
        actor.mind.goals[0].failures=3;
        let failed=review(&actor,&content);
        assert!(failed.goals.is_empty(),"failed discovery is not reproposed in the same breath");
    }

    #[test]
    fn a_planned_commission_prevents_an_optional_sale_of_the_same_materials() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "ore".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        tempering(&mut content, 1, 4);
        let mut actor = view();
        actor.me.inventory.push(InventoryEntry { item: None, kind: ItemKindId(0), qty: 4, plus: 0, durability: 0, grade: 0 });
        let commission = Act::Propose { to: PlayerId(1), proposal: Proposal::Commission { recipe: RecipeId(0), item: Some(ItemId(0)), materials: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 4 }] }, payment: Bundle { goods: vec![Good::Col { amount: 20 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, via: None };
        let offer = Act::Propose { to: PlayerId(1), proposal: Proposal::Exchange { give: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 4 }] }, want: Bundle { goods: vec![Good::Col { amount: 16 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, via: Some(StoryletId(0)) };
        assert!(!offer_respects_resources(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &offer, &[commission]));
    }

    #[test]
    fn work_in_hand_for_a_customer_is_done_before_another_appointment_is_kept() {
        let mut content = pack();
        content.tuning.obligation_base = 2000;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25, weapon_type: None, armor_slot: None });
        tempering(&mut content, 1, 0);
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(1), proficiency: Permille::ONE });
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(3)), kind: ItemKindId(0), qty: 1, plus: 0, durability: 100, grade: 0 });
        actor.here.life.stations = vec![forge()];
        let smith = actor.me.id;
        let hours = window(&subjective(&actor,&mut content), &content);
        // A meeting agreed earlier is due in the same hours as the order.
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: PlayerId(2), recipient: smith, proposal: Proposal::Meet { at: actor.me.location, window: hours.clone() }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(hours.clone()), location: Some(actor.me.location) });
        actor.mind = review(&actor, &content);
        assert!(matches!(decide(&actor, &content).action, Action::Wait { .. }), "with nothing else in hand the meeting is waited for");
        actor.commitments.push(CommitmentStatus { id: CommitmentId(1), proposer: PlayerId(1), recipient: smith, proposal: Proposal::Commission { recipe: RecipeId(0), item: Some(ItemId(3)), materials: Bundle { goods: vec![] }, payment: Bundle { goods: vec![] }, at: actor.me.location, window: hours.clone() }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Make { recipe: RecipeId(0), item: Some(ItemId(3)) }, state: ObligationState::Pending }], offered_items: vec![], window: Some(hours), location: Some(actor.me.location) });
        assert_eq!(decide(&actor, &content).action, Action::Make { recipe: RecipeId(0), item: Some(ItemId(3)), patient: None, commission: Some(CommitmentId(1)) }, "the customer's piece is in hand: it is worked first");
    }

    #[test]
    fn a_follower_leaves_to_perform_ready_commission_work_at_the_same_town_however_little_they_care() {
        let mut content = pack();
        content.tuning.obligation_base = 2000;
        content.tuning.method_margin = 1000;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25, weapon_type: None, armor_slot: None });
        tempering(&mut content, 1, 0);
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(1), proficiency: Permille::ONE });
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(3)), kind: ItemKindId(0), qty: 1, plus: 0, durability: 100, grade: 0 });
        actor.here.life.stations = vec![forge()];
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: PlayerId(2), members: vec![], next_action: Some(Action::HangOut { slot: 0 }) });
        let smith = actor.me.id;
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: PlayerId(1), recipient: smith, proposal: Proposal::Commission { recipe: RecipeId(0), item: Some(ItemId(3)), materials: Bundle { goods: vec![] }, payment: Bundle { goods: vec![] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Make { recipe: RecipeId(0), item: Some(ItemId(3)) }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        actor.mind = review(&actor, &content);
        let working = decide(&actor, &content);
        assert!(working.acts.contains(&Act::LeaveParty));
        assert_eq!(working.action, Action::Make { recipe: RecipeId(0), item: Some(ItemId(3)), patient: None, commission: Some(CommitmentId(0)) });
        // The customer's piece is in the smith's hands: the work is done even by someone
        // who would not have kept a mere appointment, since nothing else gives it back.
        content.tuning.obligation_base = 0;
        let grudging = decide(&actor, &content);
        assert!(grudging.acts.contains(&Act::LeaveParty));
        assert_eq!(grudging.action, working.action);
        // Without the piece in hand there is no work to leave for.
        actor.me.inventory.clear();
        let staying = decide(&actor, &content);
        assert!(!staying.acts.contains(&Act::LeaveParty));
        assert!(matches!(staying.action, Action::Wait { .. }));
    }

    #[test]
    fn commission_work_reserves_the_clients_higher_tier_materials_after_handover() {
        let mut content = pack();
        tempering(&mut content, 2, 2);
        let mut actor = view();
        let client = PlayerId(1);
        let smith = actor.me.id;
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: client, recipient: smith, proposal: Proposal::Commission { recipe: RecipeId(0), item: Some(ItemId(0)), materials: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 2 }] }, payment: Bundle { goods: vec![] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Make { recipe: RecipeId(0), item: Some(ItemId(0)) }, state: ObligationState::Pending }], offered_items: vec![], window: None, location: Some(actor.me.location) });
        assert_eq!(reserved_material(&subjective(&actor,&mut content), &content, ItemKindId(0)), 2);
    }

    #[test]
    fn a_tavern_plan_rebinds_a_session_that_elapsed_during_a_reply_wake() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "hang-out".into();
        content.verbs[1].resolver = "hang-out".into();
        content.verbs[1].kind = VerbKind::Action;
        content.verbs[1].min_minutes = 1;
        content.verbs[1].max_minutes = 240;
        content.locations[0].tavern_sessions = vec![(600, 660), (720, 780)];
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.time.day = 1;
        actor.time.minute_of_day = 650;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::HangOut { slot: 0 });
        actor.time.minute_of_day = 700;
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 20 });
        actor.time.minute_of_day = 720;
        assert_eq!(decide(&actor, &content).action, Action::HangOut { slot: 1 });
        actor.time.minute_of_day = 800;
        assert!(matches!(decide(&actor, &content).action, Action::Wait { .. }));
    }

    #[test]
    fn waiting_for_a_future_tavern_session_respects_the_episode_limit() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "hang-out".into();
        content.verbs[1].resolver = "hang-out".into();
        content.verbs[1].kind = VerbKind::Action;
        content.locations[0].tavern_sessions = vec![(1200, 1320)];
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.time.day = 1;
        actor.time.minute_of_day = 600;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: content.tuning.max_episode_minutes });
    }
}

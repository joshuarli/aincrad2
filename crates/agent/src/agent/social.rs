//! Proposal values, reply reasons and commitment checks.
use a2_base::fixed::mul_div_wide;
use super::*;

/// Curves already clamp beyond their endpoints; narrowing their input domain has
/// the same result while keeping money arithmetic exact until normalization.
pub(super) fn score_input(value: i64) -> i32 {
    i32::try_from(value.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).expect("bounded curve input")
}

/// What a piece is worth: a shop's price for its kind, or for what no shop sells what
/// goes into making one, and what tempering it this far costs.
pub(super) fn equipment_value(content: &Content, kind: ItemKindId, plus: u8) -> i64 {
    (1..=plus).filter_map(|step| content.tempering(step)).map(|recipe| recipe_cost(content, recipe)).sum::<i64>() + i64::from(shop_worth(content, kind))
}

/// What a piece offered to the person is worth to them: all of it if they would wear or
/// wield it over what they have, and otherwise only what a shop would give for it.
fn offered_value(view: &AgentView<'_>, content: &Content, kind: ItemKindId, plus: u8, durability: u16) -> i64 {
    let item = &content.items[kind.index()];
    let wanted = match item.kind {
        ItemKind::Weapon => takes_weapon(view, content, kind, plus, durability) && view.me.weapon.as_ref().is_none_or(|held| weapon_attack(content, kind, plus, durability) > weapon_attack(content, held.kind, held.plus, held.durability)),
        ItemKind::Armor => equipment_works(content,kind,durability) && item.defense > owned_armor_defense(view, content,item.armor_slot.expect("armor has a slot")),
        // A tool is wanted by someone with the skill it serves who has none like it, and a furnishing by someone with a home to put it in.
        ItemKind::Tool => !view.me.inventory.iter().any(|entry| entry.kind == kind) && content.tools.iter().any(|tool| tool.item == kind && match tool.kind { a2_content::ToolKind::Light=>true, a2_content::ToolKind::Rod => skill_id(content, SkillName::Fishing).is_some_and(|skill| view.me.skills.iter().any(|slotted| slotted.skill == skill)), a2_content::ToolKind::Game => skill_id(content, SkillName::Stalking).is_some_and(|skill| view.me.skills.iter().any(|slotted| slotted.skill == skill)) }),
        ItemKind::Furnishing => view.me.home.is_some() && !view.me.inventory.iter().any(|entry| entry.kind == kind),
        _ => true,
    };
    if wanted { equipment_value(content, kind, plus) } else { i64::from(item.sell_price) }
}

pub(super) fn bundle_value(view: &AgentView<'_>, content: &Content, bundle: &Bundle) -> i64 {
    bundle_value_for(view, content, bundle, true)
}

pub(super) fn bundle_value_for(view: &AgentView<'_>, content: &Content, bundle: &Bundle, incoming: bool) -> i64 {
    bundle.goods.iter().map(|g| match g {
        Good::Col { amount } => i64::from(*amount),
        // Bulk is worth what a shop would charge for it as far as the person has a use for it,
        // and beyond that only what a shop would pay; to a dealer, what comes in beyond their
        // own use is worth what someone who burns it would pay them.
        Good::Stock { stock, amount } => {
            let (buy, sell) = stock_worth(view, content, *stock);
            let (held, needed, amount) = (i64::from(view.me.making.stocks[stock.index()]), i64::from(stock_needed(view, content)[stock.index()]), i64::from(*amount));
            let used = if incoming { (needed - held).clamp(0, amount) } else { (amount - (held - needed).max(0)).clamp(0, amount) };
            let rest = if incoming && deals_in_bulk(view, content) { bulk_price(content, buy, sell, false) } else { sell };
            used * i64::from(buy) + (amount - used) * i64::from(rest)
        }
        // Graded things are worth what a vendor pays for them, more for an ingredient coming to a cook.
        // A dish offered is worth what a shop would charge for one as good to someone who keeps none as
        // good by them, and nothing to someone who does; a drink offered is worth what a shop asks to
        // someone who would keep one by them, and nothing to someone already provided for.
        Good::Graded { kind, grade, qty } => {
            let class = content.items[kind.index()].kind;
            if incoming && class == ItemKind::Food { return life::larder::served_value(view, content, *kind, *grade, *qty); }
            if incoming && class == ItemKind::Drink {
                let wanted = life::larder::would_keep(view, content, *kind).min(u32::from(*qty));
                return i64::from(shop_worth(content, *kind)) * i64::from(wanted);
            }
            life::water::graded_value(&Deliberation::new(view, content), content, *kind, *grade, *qty, incoming)
        }
        // A part is worth what the cheapest way of making one costs; one offered is worth that only as far as the person's own craft wants more of it.
        Good::Parts { part, qty } => {
            let wanted = if incoming { u32::from(*qty).min(parts_needed(view, content, *part).saturating_sub(u32::from(view.me.making.parts[part.index()]))) } else { u32::from(*qty) };
            part_worth(content, *part) * i64::from(wanted)
        }
        Good::Items { kind, qty } => {
            let item = &content.items[kind.index()];
            if incoming && item.kind==ItemKind::Armor {return offered_value(view,content,*kind,0,item.durability)*i64::from(*qty);}
            if item.kind != ItemKind::Material { return i64::from(item.buy_price) * i64::from(*qty); }
            let required = next_tempering(view, content).map_or(0, |recipe| kept_for(view, content, recipe, *kind));
            let owned = view.me.inventory.iter().filter(|entry| entry.kind == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>();
            let quantity = u32::from(*qty);
            let needed = if incoming { quantity.min(required.saturating_sub(owned)) }
                else { quantity.saturating_sub(owned.saturating_sub(required)) };
            i64::from(needed) * i64::from(item.buy_price) + i64::from(quantity - needed) * i64::from(item.sell_price)
        },
        Good::Item { item } => {
            let known = view.me.inventory.iter().find(|entry| entry.item == Some(*item)).map(|entry| (entry.kind, entry.plus))
                .or_else(|| view.here.players.iter().filter_map(|player| player.weapon.as_ref()).find(|weapon| weapon.item == *item).map(|weapon| (weapon.kind, weapon.plus)));
            // A book is worth its price to whoever could learn from it, and what a shop
            // would give for it to anyone else, its reader included once it is read.
            let kind = known.map(|(kind, _)| kind).or_else(|| view.commitments.iter().flat_map(|commitment| &commitment.offered_items).find(|offered| offered.item == *item).map(|offered| offered.kind));
            if let Some(book) = kind.and_then(|kind| content.book(kind)) {
                let useful = book.craft.is_none_or(|craft| view.me.skills.iter().any(|held| held.skill == craft && held.proficiency.get() >= book.min_proficiency))
                    && book.teaches.iter().any(|recipe| view.me.making.recipes.binary_search(recipe).is_err());
                return if useful { i64::from(super::life::book_worth(content, book)) } else { i64::from(content.items[book.item.index()].sell_price) };
            }
            if let Some(offered) = view.commitments.iter().flat_map(|commitment| &commitment.offered_items).find(|offered| offered.item == *item) {
                let trust = offered.author.as_ref().and_then(|author| view.relationships.with(*author)).map_or(0, |edge| i32::from(edge.trust)+i32::from(edge.reliability[0]));
                let reliability = Permille::new(i32::from(content.agent_scoring.information_reliability_midpoint) + trust);
                let information = offered.facts.iter().map(|fact| {
                    let known = view.knowledge_of(content, fact).map_or(Permille::ZERO, |belief| belief.confidence);
                    let novel = Permille::new(1000 - i32::from(known.get()));
                    i64::from(mul_pm(mul_pm(i32::from(content.facts[fact.kind.index()].price), novel), reliability))
                }).sum::<i64>();
                (if incoming { offered_value(view, content, offered.kind, offered.plus, offered.durability) } else { equipment_value(content, offered.kind, offered.plus) }) + information
            } else { known.map_or(0, |(kind, plus)| equipment_value(content, kind, plus)) }
        },
        Good::Fact { fact } => {
            let price = i32::from(content.facts[fact.kind.index()].price);
            let confidence = view.knowledge_of(content, fact).map_or(Permille::ZERO, |belief| belief.confidence);
            // Information is retained by the seller; its personal cost is secrecy.
            let fraction = if incoming { Permille::new(1000 - i32::from(confidence.get())) }
                else { Permille::new(trait_value(view, content, TraitName::Greed)) };
            // A bartender sells news on over the counter, so what they lack is worth more to them than to anyone else.
            let resale = if incoming && view.me.counter.as_deref().is_some_and(|counter| counter.kind == a2_protocol::CounterKind::Bar) { i64::from(content.bar.rumour_resale) } else { 1000 };
            a2_base::fixed::mul_div(i64::from(mul_pm(price, fraction)), resale, 1000)
        },
    }).sum()
}

pub(super) fn name_standing(view:&AgentView<'_>,content:&Content,person:PlayerId)->i32 {
    let name=a2_model::renown::held(content,person,&view.beliefs);
    score_input(mul_div(i64::from(name.standing),i64::from(content.renown.proposal_weight),1000))
}

/// What the impressions the person holds of `of` add to their willingness to depend on them: to
/// propose to them, to count them trustworthy, to go to them as a smith or a seller. Nothing
/// where they hold none that weighs there.
pub(super) fn approach(view:&AgentView<'_>,content:&Content,of:PlayerId)->i32 {
    a2_model::impression::weight(view.me.impressions,&content.impressions,of,a2_content::ImpressionHook::Approach)
}
/// What the person expects of `of`'s answer to a proposal of `class`, per mille, from the answers
/// of theirs on record: none where there is none, and then it weighs nowhere.
pub(super) fn expected_answer(view:&AgentView<'_>,content:&Content,of:PlayerId,class:ProposalClass)->Option<i32> {
    view.relationships.with(of)?.answers.expected(class,content.tuning.answer_prior)
}
/// What the expected answer adds to a key that ranks whom to turn to with a proposal of `class`.
pub(super) fn expectation(view:&AgentView<'_>,content:&Content,of:PlayerId,class:ProposalClass)->i32 {
    expected_answer(view,content,of,class).map_or(0,|expected|expected_answer_weight(expected,content.tuning.expect_weight))
}
/// Whether what the person holds of `of` turns them from depending on them: an impression weighs
/// against it and their own trust of that person does not make it up. Trust alone never does
/// this, so someone held in no such impression is approached exactly as before.
pub(super) fn turned_from(view:&AgentView<'_>,content:&Content,of:PlayerId)->bool {
    let against=approach(view,content,of);
    against<0&&i32::from(view.relationships.with(of).map_or(0,|edge|edge.trust))+against<0
}

pub(super) fn same_proposal_purpose(first: &Proposal, second: &Proposal) -> bool {
    match (first, second) {
        (Proposal::Exchange { give: a, want: b, at: c, .. }, Proposal::Exchange { give: x, want: y, at: z, .. }) => a == x && b == y && c == z,
        (Proposal::Commission { recipe: a, item: b, .. }, Proposal::Commission { recipe: x, item: y, .. }) => a == x && b == y,
        (Proposal::Meet { at: a, .. }, Proposal::Meet { at: b, .. })
        | (Proposal::GuildOrder { at: a, .. }, Proposal::GuildOrder { at: b, .. }) => a == b,
        (Proposal::Date { at:a,.. }, Proposal::Date { at:b,.. })

        | (Proposal::Intimacy { at:a,.. }, Proposal::Intimacy { at:b,.. })
        =>a==b,
        (Proposal::Marriage {at:a,exclusive:x,..},Proposal::Marriage {at:b,exclusive:y,..})=>a==b&&x==y,
        (Proposal::Reconcile {at:a,incident:x,..},Proposal::Reconcile {at:b,incident:y,..})=>a==b&&x==y,
        (Proposal::Pay { amount: a, at: b, .. }, Proposal::Pay { amount: x, at: y, .. }) => a == x && b == y,
        (Proposal::Escort { to: a, .. }, Proposal::Escort { to: b, .. }) => a == b,
        (Proposal::RaidSignup { boss: a }, Proposal::RaidSignup { boss: b }) => a == b,
        (Proposal::Membership, Proposal::Membership) | (Proposal::Friend, Proposal::Friend) | (Proposal::PartyInvite, Proposal::PartyInvite) => true,
        (Proposal::Lesson { recipe: a, .. }, Proposal::Lesson { recipe: b, .. }) => a == b,
        (Proposal::Apprenticeship { skill: a, .. }, Proposal::Apprenticeship { skill: b, .. }) => a == b,
        (Proposal::Loan { item: a, .. }, Proposal::Loan { item: b, .. }) => a == b,
        (Proposal::Meal { at: a, .. }, Proposal::Meal { at: b, .. }) => a == b,
        _ => false,
    }
}

// Completed attendance results remain needed until the whole intention ends,
// including results from its completed prefix. They share slots with active work.
// So does the person's own refused proposal until its window closes: the world keeps
// it on their list so the refusal still answers any repeat of the offer.
pub(super) fn commitment_slots_used(view: &AgentView<'_>) -> usize {
    view.commitments.iter().filter(|commitment| !(matches!(commitment.proposal,Proposal::Membership|Proposal::GuildBacking {..}|Proposal::GuildPact {..}|Proposal::GuildMerger {..})&&commitment.state==CommitmentState::Active)&&matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
        || commitment.state == CommitmentState::Refused && commitment.proposer == view.me.id && commitment.window.as_ref().is_some_and(|window| now(view) < window.end)
        || view.mind.intention.as_ref().is_some_and(|intention| intention.steps.iter().any(|step| matches!(step, BoundStep::Attend { commitment: id } if *id == commitment.id)))).count()
}

pub(super) fn can_propose(view: &AgentView<'_>, content: &Content, to: PlayerId, proposal: &Proposal) -> bool {
    let active = |commitment: &&CommitmentStatus| matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active);
    commitment_slots_used(view) < 8
        && !turned_from(view, content, to)
        // Someone whose answers to this kind of proposal have mostly been no is not asked again.
        && !expected_answer(view, content, to, proposal.class()).is_some_and(|expected| expected < i32::from(content.tuning.approach_floor))
        && (!romance::shared(proposal) || romance::proposal_allowed(&Deliberation::new(view,content),content,to,proposal))
        && (!matches!(proposal,Proposal::PartyInvite)||willing_to_party_view(view,to))
        && !matches!(proposal, Proposal::RaidSignup { boss } if raid_attendance(view, *boss).is_some())
        && !matches!(proposal, Proposal::Commission { item: Some(item), .. } if view.commitments.iter().filter(active).any(|commitment| {
            commitment.proposer == view.me.id && (matches!(commitment.proposal, Proposal::Commission { item: Some(pledged), .. } if pledged == *item)
                || commitment.obligations.iter().any(|obligation| obligation.player == view.me.id && obligation.state == ObligationState::Pending
                    && matches!(&obligation.duty, ObligationDuty::Give { goods } if goods.goods.iter().any(|good| matches!(good, Good::Item { item: pledged } if pledged == item)))))
        }))
        && !view.commitments.iter().any(|commitment| commitment.proposer == view.me.id && commitment.recipient == to
            && same_proposal_purpose(&commitment.proposal, proposal)
            && (matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
                || matches!(commitment.state, CommitmentState::Refused | CommitmentState::Broken)
                    && commitment.window.as_ref().is_some_and(|window| now(view) < window.end)))
        && !view.relationships.with(to).is_some_and(|relationship| relationship.memories.iter()
            .filter(|memory| memory.class.refused_my_proposal && now(view) < memory.time.plus_minutes(u32::from(content.tuning.max_episode_minutes)))
            .any(|memory| {
                // Once an exact refusal is evicted, its memory no longer identifies
                // the terms. Pause contact for one authored episode from the reply;
                // visible records still permit a different purpose with this peer.
                !view.commitments.iter().any(|commitment| commitment.proposer == view.me.id && commitment.recipient == to
                    && commitment.state == CommitmentState::Refused && commitment.window.as_ref().is_some_and(|window| window.start <= memory.time && memory.time <= window.end))
            }))
}

pub(super) fn applied_proposal<'a>(view: &'a AgentView<'_>, to: PlayerId, proposal: &Proposal) -> Option<&'a CommitmentStatus> {
    view.commitments.iter().filter(|commitment| commitment.recipient == to && commitment.proposal == *proposal
        && (commitment.proposer == view.me.id || matches!(proposal, Proposal::RaidSignup { .. })
            && commitment.obligations.iter().any(|obligation| obligation.player == view.me.id && obligation.duty == ObligationDuty::Attend)))
        .filter(|commitment| matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
            || commitment.window.as_ref().is_none_or(|window| now(view) < window.end))
        .max_by_key(|commitment| commitment.id)
}

// Meeting attendance is only a prerequisite for a raid-clearing plan. A terminal
// signup succeeds when the actor actually belongs to a raid for that boss;
// individual absences do not invalidate a raid that did form.
pub(super) fn failed_social_commitment<'a>(view: &'a AgentView<'_>, intention: &IntentionStatus) -> Option<&'a CommitmentStatus> {
    intention.steps.iter().take(usize::from(intention.step) + 1).find_map(|step| {
        let commitment = match step {
            BoundStep::Act(Act::Propose { to, proposal, .. }) => view.commitments.iter()
                .filter(|commitment| commitment.recipient == *to && commitment.proposal == *proposal
                    && (commitment.proposer == view.me.id || matches!(proposal, Proposal::RaidSignup { .. })
                        && commitment.obligations.iter().any(|obligation| obligation.player == view.me.id && obligation.duty == ObligationDuty::Attend)))
                .filter(|commitment| commitment.window.as_ref().is_none_or(|window| intention.last_step_at < window.end)).max_by_key(|commitment| commitment.id),
            BoundStep::Act(Act::AnnounceRaid { boss, at, window }) => announced_raid_commitment(view, *boss, *at, window),
            BoundStep::Attend { commitment } => view.commitments.iter().find(|candidate| candidate.id == *commitment),
            _ => None,
        }?;
        let failed = if let Proposal::RaidSignup { boss } = commitment.proposal {
            !view.me.raid.as_ref().is_some_and(|raid| raid.boss == boss)
                && (matches!(commitment.state, CommitmentState::Kept | CommitmentState::Refused | CommitmentState::Expired | CommitmentState::Broken | CommitmentState::Withdrawn)
                    || commitment.obligations.iter().any(|obligation| obligation.player == view.me.id && obligation.duty == ObligationDuty::Attend
                        && matches!(obligation.state, ObligationState::Broken | ObligationState::Withdrawn | ObligationState::Cancelled)))
        } else { matches!(commitment.state, CommitmentState::Refused | CommitmentState::Expired | CommitmentState::Broken) };
        failed.then_some(commitment)
    })
}

pub(super) fn social_step_failed(view: &AgentView<'_>, intention: &IntentionStatus) -> bool {
    failed_social_commitment(view, intention).is_some()
}

// Only a full, uneventful hunt with no returns establishes an empty attempt.
// Being interrupted or retreating says nothing about whether the ground has work.
pub(super) fn completed_empty_hunt(view: &AgentView<'_>) -> bool {
    view.last_outcome.as_ref().is_some_and(|outcome| {
        let Action::Hunt { hours }=outcome.action else {return false;};
        hours>0 && outcome.minutes>=u32::from(hours)*MINUTES_PER_HOUR
            && outcome.encounters_won==0 && outcome.xp==0 && outcome.col<=0 && outcome.loot.is_empty()
            && outcome.damage_taken==0 && outcome.remedies_used==0 && outcome.learned.is_empty()
            && !outcome.events.iter().any(|event|matches!(event.as_str(),"slipped-past"|"flight"|"retreated"|"boss-attempt"|"boss-retreat"))
    })
}

// The calendar offers a new opportunity to retry; this is memory of a person's
// own attempt, not a claim about the population of creatures in any place.
pub(super) fn remember_training_outcome(view: &Deliberation, content: &Content, mind: &mut MindStatus) {
    mind.unproductive_training.retain(|ground|ground.day==view.time.day);
    if let Some(outcome)=&view.last_outcome && matches!(outcome.action,Action::Hunt {..})
        && (outcome.encounters_won>0 || outcome.xp>0 || outcome.col>0 || !outcome.loot.is_empty()) {
        mind.unproductive_training.retain(|ground|ground.location!=view.me.location);
    }
    let Some(intention)=view.mind.intention.as_ref() else {return;};
    if now(view)<=intention.last_step_at || !completed_empty_hunt(view) {return;}
    let slot=usize::from(intention.step);
    let Some(BoundStep::Repeat {action,until,goal:kind,target})=intention.steps.get(slot) else {return;};
    if !matches!(until,Condition::LevelAtLeast|Condition::RaidLevelReady)
        || !matches!(action,Action::Hunt {..}) {return;}
    if view.mind.goals.get(usize::from(intention.goal)).is_none_or(|parent|condition(view,content,&step_goal(parent,kind,*target),*until)) {return;}
    let source=intention.steps.iter().take(slot).rev().find_map(|step|if let BoundStep::Action(Action::Travel {to})=step {Some(*to)} else {None}).unwrap_or(view.me.location);
    if source!=view.me.location {return;}
    if let Err(index)=mind.unproductive_training.binary_search_by_key(&source,|ground|ground.location) {
        assert!(mind.unproductive_training.len()<content.locations.len(),"training memories are bounded by known locations");
        mind.unproductive_training.insert(index,UnproductiveTrainingStatus {location:source,day:view.time.day});
    }
}

// A training attempt can run out of work while its parent purpose remains unmet.
// Cash and material hunts retain their source despite trivial XP.
pub(super) fn training_source_exhausted(view: &Deliberation, content: &Content, intention: &IntentionStatus) -> bool {
    let slot = usize::from(intention.step);
    let Some(BoundStep::Repeat { action: Action::Hunt { .. }, until, goal: kind, target }) = intention.steps.get(slot) else { return false; };
    if !matches!(until, Condition::LevelAtLeast | Condition::RaidLevelReady) { return false; }
    if view.mind.goals.get(usize::from(intention.goal)).is_some_and(|parent| condition(view, content, &step_goal(parent, kind, *target), *until)) { return false; }
    let source = intention.steps.iter().take(slot).rev().find_map(|step| if let BoundStep::Action(Action::Travel { to }) = step { Some(*to) } else { None }).unwrap_or(view.me.location);
    training_share(view, content, source) == Some(0)
        || view.mind.unproductive_training.binary_search_by_key(&source,|ground|ground.location)
            .is_ok_and(|index|view.mind.unproductive_training[index].day==view.time.day)
        || source==view.me.location && now(view)>intention.last_step_at && completed_empty_hunt(view)
}

pub(super) fn proposal_value(view: &AgentView<'_>, content: &Content, proposal: &Proposal) -> i32 {
    match proposal {
        Proposal::Exchange { give, want, .. } => {
            let acquired = bundle_value_for(view, content, give, true);
            let surrendered = bundle_value_for(view, content, want, false);
            let difference=acquired-surrendered;
            // Complete bundle values stay exact until commercial surplus is normalised.
            let surplus=score_input(mul_div_wide(difference,1000,surrendered.max(1)));
            content.runtime.curve(CurveName::ProposalExchangeSurplus).map(|id| &content.curves[id.index()]).expect("commercial surplus curve exists").curve.eval(surplus)
        },
        Proposal::Commission { payment, .. } | Proposal::Escort { payment, .. } => score_input(bundle_value(view, content, payment)),
        Proposal::Pay { amount, .. } => score_input(i64::from(*amount)),
        Proposal::GuildAttackOrder {..}=>view.me.group.as_ref().filter(|group|group.guild.standards.contains(&a2_protocol::GuildStandard::BloodOath)).map_or(content.agent_scoring.guild_attack_without_oath_value,|group|i32::from(group.guild.standing.total)),
        Proposal::GuildBacking {..}|Proposal::GuildPact {..}|Proposal::GuildMerger {..}=>super::guild_politics::proposal_value(view,content,proposal).unwrap_or(0),
        Proposal::GuildOrder {..}=>view.me.group.as_ref().map_or(0,|group|i32::from(group.guild.standing.total))+trait_value(view,content,TraitName::Loyalty),
        Proposal::PartyInvite => trait_value(view, content, TraitName::Sociability) + level_goal_priority(view, content) / 2,
        Proposal::Membership | Proposal::Friend | Proposal::Meet { .. } => trait_value(view, content, TraitName::Sociability),
        Proposal::RaidSignup { .. } => trait_value(view, content, TraitName::Ambition),
        Proposal::Tenancy { dwelling } => super::life::tenancy_value(view, content, *dwelling),
        Proposal::Lesson { recipe, fee, .. } => super::life::lesson_value(view, content, *recipe, *fee, None),
        Proposal::Apprenticeship { skill, fee, .. } => super::life::apprenticeship_value(view, content, *skill, *fee),
        Proposal::Loan { item, .. } => super::life::loan_value(view, content, *item),
        // Time with someone draws the sociable, and a bout the bold.
        Proposal::Outing { .. } => trait_value(view, content, TraitName::Sociability),
        Proposal::Spar { .. } => trait_value(view, content, TraitName::Boldness),
        Proposal::Date {..}|Proposal::Marriage {..}|Proposal::Intimacy {..}|Proposal::Reconcile {..}=>trait_value(view,content,TraitName::Sociability),
        Proposal::Duel {terms,..} => if *terms==a2_protocol::DuelTerms::Death {0} else {trait_value(view,content,TraitName::Boldness)},
        Proposal::Bribe {amount,purpose,..} => super::renown::bribe_value(view,content,*amount,purpose),
        Proposal::Meal {..} => super::life::larder::meal_invitation_value(view,content),
    }
}

fn proposal_score_and_without_memory(view: &Deliberation, content: &Content, message: &InboxMessage, proposal: &Proposal) -> (ProposalScore,i32) {
    let edge = view.relationships.with(message.from);
    let trust = edge.as_ref().map_or(0, |r| {
        let reliable=content.tuning.withhold_reply_reliability==0;
        let competence=if reliable&&matches!(proposal,Proposal::Exchange {..}|Proposal::Commission {..}|Proposal::Lesson {..}) {i32::from(r.reliability[1])}else{0};
        let promise=if reliable&&matches!(proposal,Proposal::Meet {..}|Proposal::Exchange {..}|Proposal::Pay {..}|Proposal::Commission {..}|Proposal::Escort {..}|Proposal::Loan {..}|Proposal::Lesson {..}|Proposal::Outing {..}|Proposal::Spar {..}|Proposal::RaidSignup {..}) {i32::from(r.reliability[3])}else{0};
        i32::from(r.trust)+competence+promise
    });
    let affinity = edge.as_ref().map_or(0, |r| i32::from(r.affinity));
    // A caller has already committed to the trip. An applicant to that live call
    // adds a recruit, rather than asking the caller to take on another trip.
    let recruit_fit=if let Proposal::RaidSignup {boss}=proposal {
        view.commitments.iter().any(|call|call.proposer==view.me.id&&call.recipient==view.me.id&&call.proposal==*proposal
            && matches!(call.state,CommitmentState::Accepted|CommitmentState::Active)
            && call.window.as_ref().is_some_and(|window|now(view)<window.start)
            && call.obligations.iter().any(|duty|duty.player==view.me.id&&duty.duty==ObligationDuty::Attend&&duty.state==ObligationState::Pending))
            .then(||!known_dead(view,message.from)&&view.here.players.iter().find(|player|player.player==message.from)
                .is_some_and(|player|u16::from(player.level)>=super::routes::level_asked_of(view,content,&content.bosses[boss.index()])&&player.raid.is_none()&&player.nerve_band<2))
    } else {None};
    let mut terms = Vec::new();
    // Only deeds and luck held of the proposer weigh here.
    let (deed,luck)=(content.runtime.fact(FactName::Deed),content.runtime.fact(FactName::Luck));
    for belief in view.beliefs.matching(|kind,_|Some(kind)==deed||Some(kind)==luck).filter(|belief|belief.fact.a==message.from.0) {
        if Some(belief.fact.kind)==content.runtime.fact(FactName::Deed) {
            if content.tuning.withhold_reply_deeds!=0 {continue;}
            let name=a2_model::renown::name(content,message.from,[belief.clone()]);
            let weight=mul_div(i64::from(name.standing),i64::from(content.renown.proposal_weight),1000);
            terms.push(Reason {reference:ReasonRef::Belief(belief.fact),weight:score_input(weight)});
        } else if Some(belief.fact.kind)==content.runtime.fact(FactName::Luck)&&matches!(proposal,Proposal::PartyInvite|Proposal::RaidSignup {..}) {
            let weight=mul_div(i64::from(belief.value),i64::from(belief.confidence.get())*i64::from(content.renown.proposal_weight),1_000_000);
            terms.push(Reason {reference:ReasonRef::Belief(belief.fact),weight:score_input(weight)});
        }
    }
    let fellow=view.me.group.as_ref().is_some_and(|group|group.members.contains(&message.from))&&edge.as_ref().is_some_and(|edge|edge.affinity>0&&edge.trust>=0);
    let proposal_worth=super::guild_politics::social_stance_value(view,content,message.from)+i32::from(if fellow {content.guilds.member_weight}else{0})+(if let Proposal::Duel {terms,..}=proposal {super::renown::duel_value(view,content,message.from,*terms)}else if let Proposal::Lesson {recipe,fee,..}=proposal {super::life::lesson_value(view,content,*recipe,*fee,Some(message.from))}else{proposal_value(view,content,proposal)}) + if matches!(proposal, Proposal::PartyInvite) { dungeon_invitation_value(view, content, message.from) } else { 0 }
        +if matches!(proposal,Proposal::Membership) {super::cohesion::prestige_advantage(view,content,message.from)}else{0}
        +if gives_unknown_standing_boss_room(view,content,proposal) {boss_goal_priority(view,content)}else{0}
        +if let Proposal::Escort {to,payment,window}=proposal {
            if payment.goods.is_empty()&&window.start<=now(view)&&now(view)<window.end&&view.me.party.is_none()&&view.me.raid.is_none()
                &&view.here.players.iter().any(|seen|seen.player==message.from&&seen.party.is_none()&&seen.raid.is_none())
                &&willing_to_party_view(view,message.from)
                &&route(view,content,*to).is_some_and(|(_,minutes)|minutes<=window.end.0-now(view).0) {
                escort_discovery_value(view,content,*to).clamp(0,1000)
            } else {0}
        } else {0};
    for mark in &view.me.nerve.marks {let weight=a2_content::stats::modified(a2_content::stats::Stat::ProposalValue,proposal_worth,content.world_physics.fight_attribute_step,[(content.traits[mark.kind.index()].modifiers.as_slice(),mark.level)])-proposal_worth;if weight!=0 {terms.push(Reason {reference:ReasonRef::Trait(mark.kind),weight});}}
    // What the person holds the proposer to be, from their own incidents of them, for or against.
    terms.extend(a2_model::impression::weighed(view.me.impressions,&content.impressions,message.from,a2_content::ImpressionHook::Reply)
        .map(|(impression,weight)|Reason {reference:ReasonRef::Impression {impression,about:message.from},weight}));
    if let Some(ref edge) = edge {
        for (slot, memory) in edge.memories.iter().enumerate().filter(|(_, m)| m.class.broken || m.class.betrayal) {
            terms.push(Reason { reference: ReasonRef::Memory { about: edge.player, slot: u8::try_from(slot).expect("bounded memory ring") }, weight: -i32::from(memory.weight).abs() });
        }
    }
    if matches!(proposal, Proposal::Exchange { .. } | Proposal::Commission { .. } | Proposal::Escort { .. }) {
        let greed = view.mind.traits.iter().find(|trait_| Some(trait_.kind) == content.runtime.trait_kind(TraitName::Greed));
        let motivation = content.runtime.curve(CurveName::ProposalCommercialByGreed).map(|id| &content.curves[id.index()]).expect("commercial motivation curve exists")
            .curve.eval(greed.map_or(0, |trait_| i32::from(trait_.value.get())));
        if let Some(greed) = greed { terms.push(Reason { reference: ReasonRef::Trait(greed.kind), weight: motivation }); }
        else { assert_eq!(motivation, 0, "absent commercial trait cannot add motivation"); }
    }
    // A proposal put well is worth more than the same proposal put badly.
    if message.appeal != 0 { terms.push(Reason { reference: ReasonRef::Appeal(message.from), weight: i32::from(message.appeal) * i32::from(content.tuning.persuasion_weight) }); }
    // Drink loosens: the same proposal is worth more to someone drunk.
    terms.extend(super::life::larder::loosened(view, content));
    let mut risk = match proposal {
        Proposal::Membership if view.me.group.is_some()=> {
            let group=view.me.group.as_ref().expect("member has own company terms");
            if group.members.contains(&message.from)||view.here.players.iter().any(|seen|seen.player==message.from&&seen.group==Some(group.group)) {
                i32::from(content.tuning.proposal_threshold)+1000
            } else {
                // Delivered offers have passed the resolver's transfer rules;
                // each member still weighs their own attachment before consenting.
                super::cohesion::value(view,content)
            }
        },
        Proposal::PartyInvite if view.me.party.is_some() || view.me.raid.is_some() => i32::from(content.tuning.proposal_threshold) + 1000,
        Proposal::Friend if edge.is_some_and(|edge| edge.friend) => i32::from(content.tuning.proposal_threshold) + 1000,
        // Work the person could not do is not work they should promise.
        // Nor is work whose hours at the station neither they nor what the order pays could cover.
        Proposal::Commission { recipe, payment, .. } if content.recipes.get(recipe.index()).is_none_or(|recipe| !can_follow(view, content, recipe)
            || !affords_station(view, content, recipe, payment.goods.iter().filter_map(|good| if let Good::Col { amount } = good { Some(*amount) } else { None }).sum())) => 1000,
        // Nobody sits down to a dish they know harms, nor at the table of someone whose meal made them ill.
        Proposal::Meal { dish, .. } if super::life::larder::knows_harm(view, content, *dish) || super::life::larder::left_house(view, message.from) => i32::from(content.tuning.proposal_threshold) + 1000,
        Proposal::RaidSignup { .. } if recruit_fit==Some(true)=>0,
        Proposal::RaidSignup { .. } => 1000 - trait_value(view, content, TraitName::Boldness),
        Proposal::Escort { to, .. } => zone_danger(view, content, *to).map_or(0, |d| (d - i32::from(view.me.level)).max(0) * content.agent_scoring.danger_level_weight),
        // An order for a key that is not in hand is only worth taking by someone who knows where to get one.
        Proposal::Exchange { want, .. } if want.goods.iter().any(|good| matches!(good, Good::Items { kind, qty } if content.key(*kind).is_some()
            && view.me.inventory.iter().filter(|entry| entry.kind == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>() < u32::from(*qty) && !super::life::could_hunt(view, content, *kind))) => i32::from(content.tuning.proposal_threshold) + 1000,
        // So is an order for a gathered ingredient not in hand at the grade asked or better: only
        // by someone who knows where it is to be had, or has it growing.
        Proposal::Exchange { want, .. } if want.goods.iter().any(|good| matches!(good, Good::Graded { kind, grade, qty } if content.gathered(*kind)
            && view.me.larder.pantry.iter().filter(|held| held.kind == *kind && held.grade >= *grade).map(|held| u32::from(held.qty)).sum::<u32>() < u32::from(*qty)
            && !super::life::wants::could_gather(view, content, *kind))) => i32::from(content.tuning.proposal_threshold) + 1000,
        _ => 0,
    };
    if let Proposal::Exchange { want, .. } = proposal
        && let Some(weapon) = &view.me.weapon
        && want.goods.iter().any(|good| matches!(good, Good::Item { item } if *item == weapon.item))
        && !view.me.inventory.iter().any(|entry| entry.item.is_some_and(|item| item != weapon.item) && entry.durability > 0 && content.items[entry.kind.index()].kind == ItemKind::Weapon) {
        let lost_progress = view.mind.goals.iter().filter(|goal| matches!(content.runtime.goal_complete(goal.kind),
            Condition::LevelAtLeast | Condition::WeaponPlusAtLeast | Condition::ProficiencyAtLeast | Condition::BossDefeated))
            .map(|goal| goal.priority).max().unwrap_or(0);
        risk += lost_progress;
    }
    let conflict = match proposal {
        Proposal::Meet { at, .. } | Proposal::Exchange { at, .. } | Proposal::Pay { at, .. } | Proposal::Commission { at, .. } | Proposal::Outing { at, .. } | Proposal::Spar { at, .. } | Proposal::Duel {at,..} | Proposal::Bribe {at,..}
            if route(view, content, *at).is_none() => i32::from(content.tuning.proposal_threshold) + 1000,
        _ => 0,
    };
    let base=i64::from(view.stat(content,a2_content::stats::Stat::ProposalValue,proposal_worth))+i64::from(trust)+i64::from(affinity)-i64::from(risk)-i64::from(conflict);
    let base=base-terms.iter().filter(|reason|matches!(reason.reference,ReasonRef::Trait(kind) if view.me.nerve.marks.iter().any(|mark|mark.kind==kind))).map(|reason|i64::from(reason.weight)).sum::<i64>();
    let utility=score_input(base+terms.iter().map(|reason|i64::from(reason.weight)).sum::<i64>());
    let without_memory=score_input(base+terms.iter().filter(|reason|!matches!(reason.reference,ReasonRef::Memory {..})).map(|reason|i64::from(reason.weight)).sum::<i64>());
    let consent=match proposal {
        Proposal::Exchange {give,want,..} if paid_navigation_purchase(content,give,want)
            =>give.goods.iter().any(|good|{let Good::Fact {fact}=good else {unreachable!("navigation purchase contains only facts")};!usable_navigation(view,content,fact)}),
        Proposal::Membership=>view.me.group.as_ref().is_none_or(|group|!group.members.contains(&message.from)
            &&!view.here.players.iter().any(|seen|seen.player==message.from&&seen.group==Some(group.group))),
        // Regard cannot give a read or unreadable recipe book something new to teach.
        Proposal::Loan {item,..} if view.commitments.iter().flat_map(|commitment|&commitment.offered_items)
            .find(|offered|offered.item==*item).and_then(|offered|content.book(offered.kind)).is_some_and(|book|book.craft.is_some())
            =>super::life::loan_value(view,content,*item)>=0,
        Proposal::Bribe {amount,purpose,..}=>super::renown::bribe_value(view,content,*amount,purpose)>=0,
        Proposal::Duel {terms,..}=>super::renown::duel_value(view,content,message.from,*terms)>=0,
        // Nor can regard open a term the person could not take: the world would void it the
        // moment it was agreed, and the master, seeing no refusal, would only offer it again.
        Proposal::Apprenticeship {skill,fee,..}=>super::life::could_take_apprenticeship(view,content,*skill,*fee),
        _=>true,
    };
    let relationship_fits = !romance::shared(proposal) || romance::proposal_allowed(view,content,message.from,proposal)
        && life::outweighs(view,content,utility + life::ease_urge(view,content,false),&Action::Wait {minutes:romance::minutes(content,proposal).expect("shared relationship proposal")});
    (ProposalScore {message:message.id,utility,accept:consent&&recruit_fit!=Some(false)&&relationship_fits&&utility>=i32::from(content.tuning.proposal_threshold),terms},without_memory)
}

// Social regard cannot turn already usable navigation into new information.
// This consent rule applies only to navigation claims bought exclusively for col.
fn paid_navigation_purchase(content:&Content,give:&Bundle,want:&Bundle)->bool {
    !give.goods.is_empty()&&give.goods.iter().all(|good|matches!(good,Good::Fact {fact} if matches!(content.runtime.fact_name(fact.kind),Some(FactName::LocationExists|FactName::Route))))
        &&want.goods.iter().all(|good|matches!(good,Good::Col {..}))&&want.goods.iter().any(|good|matches!(good,Good::Col {amount} if *amount>0))
}

fn gives_unknown_standing_boss_room(view:&AgentView<'_>,content:&Content,proposal:&Proposal)->bool {
    let Proposal::Exchange {give,want,..}=proposal else {return false;};
    let (Some(boss),Some(exists))=(super::routes::standing_boss(view,content),content.runtime.fact(FactName::LocationExists)) else {return false;};
    let room=FactRef {kind:exists,a:u32::from(boss.location.0),b:0};
    paid_navigation_purchase(content,give,want)&&!usable_navigation(view,content,&room)&&give.goods.contains(&Good::Fact {fact:room})
}

fn usable_navigation(view:&AgentView<'_>,content:&Content,fact:&FactRef)->bool {
    let Some(held)=view.knowledge_of(content,fact).filter(|held|held.confidence.get()>=content.tuning.assumption_confidence) else {return false;};
    let valid=|raw:u32|usize::try_from(raw).ok().is_some_and(|id|id<content.locations.len());
    match content.runtime.fact_name(fact.kind) {
        Some(FactName::LocationExists)=>fact.b==0&&valid(fact.a)&&held.value>0,
        Some(FactName::Route)=>valid(fact.a)&&valid(fact.b)&&fact.a!=fact.b
            &&!view.map.way(LocationId(u16::try_from(fact.a).expect("valid location id")),LocationId(u16::try_from(fact.b).expect("valid location id"))).is_some_and(|way|!way.open)
            &&route_belief_is_way(content,fact.a,fact.b,held.value),
        _=>false,
    }
}

pub(super) fn proposal_score(view: &Deliberation, content: &Content, message: &InboxMessage, proposal: &Proposal) -> ProposalScore {
    proposal_score_and_without_memory(view,content,message,proposal).0
}

pub(super) fn window(view: &AgentView<'_>, content: &Content) -> Window {
    let start = now(view);
    Window { start, end: start.plus_minutes(u32::from(content.tuning.max_episode_minutes)) }
}

pub(super) fn guide_facts(view: &AgentView<'_>, content: &Content) -> Vec<FactRef> {
    let mut facts: Vec<_> = view.knowledge_where(content, |kind, confidence| confidence.get() >= content.tuning.assumption_confidence && content.facts[kind.index()].price > 0)
        .collect();
    facts.sort_by_key(|b| (std::cmp::Reverse(content.facts[b.fact.kind.index()].news), b.fact.kind, b.fact.a, b.fact.b));
    facts.into_iter().take(16).map(|b| b.fact.clone()).collect()
}

// The episode's total fatigue applies during combat, so budget the entire hunt
// against the first attack penalty as well as the emergency recovery threshold.

pub(super) fn obligation_score(view: &Deliberation, content: &Content, c: &CommitmentStatus, alternative: i32) -> ObligationScore {
    let partner = if c.proposer == view.me.id { &c.recipient } else { &c.proposer };
    let relationship = view.relationships.with(*partner).map_or(0, |r| i32::from(r.trust) + i32::from(r.affinity));
    let keep = i32::from(content.tuning.obligation_base)
        + mul_pm(i32::from(content.tuning.obligation_loyalty_weight), Permille::new(trait_value(view, content, TraitName::Loyalty)))
        + i32::try_from(mul_div(i64::from(relationship), i64::from(content.tuning.obligation_relationship_weight), 1000)).expect("relationship score fits")
        + if romance::shared(&c.proposal) {proposal_value(view,content,&c.proposal) + relationship + life::ease_urge(view,content,false)} else {0}
        // Someone who can see others signed to the same call keeps their name on it the more firmly.
        + super::roster::kept_by(view, content, c)
        + if matches!(c.proposal, Proposal::RaidSignup { .. }) {boss_goal_priority(view, content)} else {0}
        + if let Proposal::Escort {to,payment,window}=&c.proposal {
            if payment.goods.is_empty()&&window.start<=now(view)&&now(view)<window.end
                &&route(view,content,*to).is_some_and(|(_,minutes)|minutes<=window.end.0-now(view).0) {
                escort_discovery_value(view,content,*to)
            } else {0}
        } else {0};
    let travel = c.location.as_ref().and_then(|l| route(view, content, *l)).map(|(_, minutes)| minutes);
    let horizon = view.mind.intention.as_ref().and_then(|i| i.steps.get(usize::from(i.step))).map_or(0, |step| match step {
        BoundStep::Action(Action::Hunt { hours } | Action::Rest { hours }) | BoundStep::Repeat { action: Action::Hunt { hours } | Action::Rest { hours }, .. } => u32::from(*hours) * MINUTES_PER_HOUR,
        BoundStep::Action(Action::Explore) => u32::from(content.tuning.exploration_minutes(content.locations[view.me.location.index()].kind)),
        BoundStep::Action(Action::Wait { minutes }) => u32::from(*minutes),
        _ => 0,
    });
    let due = if let Some(owed) = tab_owed(view, c) {
        // A debt is paid where it is owed whenever debtor and creditor stand there together
        // with the col, so it is gone to only with the col in hand and its last day within
        // a day's margin of the road there: nobody waits days at a door for it, and nobody
        // walks there with nothing to pay.
        c.window.as_ref().is_some_and(|w| w.start <= now(view) && now(view) <= w.end && view.me.col >= owed
            && travel.is_some_and(|t| w.end <= now(view).plus_minutes(t.checked_add(MINUTES_PER_DAY).expect("obligation horizon overflow"))))
    } else {
        !matches!(c.proposal,Proposal::Membership|Proposal::GuildBacking {..}|Proposal::GuildPact {..}|Proposal::GuildMerger {..})&&c.window.as_ref().is_none_or(|w| travel.is_some_and(|t| w.start <= now(view).plus_minutes(t.checked_add(horizon).expect("obligation horizon overflow"))) && now(view) <= w.end)
    };
    // A promise the plan in hand was made to keep is not that plan's rival: whoever called a
    // muster and is still gathering people for it does not weigh the muster against the gathering.
    let alternative = if of_plan_in_hand(view, c) { 0 } else { alternative };
    ObligationScore { commitment: c.id, keep, alternative, due }
}

/// How much the person wants a boss to fall, by the priority of the goal that asks it: a place in a raid is the way to it.
/// How much the person wants to rise a level: an invitation to hunt together serves that wish in safer company.
fn level_goal_priority(view: &AgentView<'_>, content: &Content) -> i32 {
    view.mind.goals.iter().filter(|goal| !content.is_retired(goal.kind) && content.runtime.goal_complete(goal.kind) == Condition::LevelAtLeast).map(|goal| goal.priority).max().unwrap_or(0)
}

fn boss_goal_priority(view: &AgentView<'_>, content: &Content) -> i32 {
    view.mind.goals.iter().filter(|goal| content.runtime.goal_complete(goal.kind) == Condition::BossDefeated).map(|goal| goal.priority).max().unwrap_or(0)
}

/// What this person owes on an open promise to pay that they made: a debt, such as a tab.
fn tab_owed(view: &AgentView<'_>, c: &CommitmentStatus) -> Option<u32> {
    let Proposal::Pay { amount, .. } = c.proposal else { return None; };
    (c.proposer == view.me.id && c.obligations.iter().any(|duty| duty.player == view.me.id && duty.state == ObligationState::Pending)).then_some(amount)
}

/// Whether the plan in hand holds this promise as one of its own steps: a meeting it
/// goes on to attend, a muster it called, or a call it answered.
pub(super) fn of_plan_in_hand(view: &AgentView<'_>, c: &CommitmentStatus) -> bool {
    view.mind.intention.as_ref().is_some_and(|intention| intention.steps.iter().any(|step| match step {
        BoundStep::Attend { commitment } => *commitment == c.id,
        BoundStep::Act(Act::AnnounceRaid { boss, at, window }) => super::methods::announced_raid_commitment(view, *boss, *at, window).is_some_and(|called| called.id == c.id),
        BoundStep::Act(Act::Propose { to, proposal: proposal @ Proposal::RaidSignup { .. }, .. }) => c.recipient == *to && c.proposal == *proposal
            && c.obligations.iter().any(|obligation| obligation.player == view.me.id && obligation.duty == ObligationDuty::Attend),
        _ => false,
    }))
}

pub fn reply_evidence_view(view:&AgentView<'_>,content:&Content,message:MessageId)->(Vec<Reason>,Vec<Reason>) {
    let view=Deliberation::new(view,content);
    let Some(entry)=view.inbox.iter().find(|entry|entry.id==message) else{return (Vec::new(),Vec::new());};
    let MessageContent::Proposal(proposal)=&entry.content else{return (Vec::new(),Vec::new());};
    let (score,without_memory)=proposal_score_and_without_memory(&view,content,entry,proposal);
    if score.accept||without_memory<i32::from(content.tuning.proposal_threshold) {return (score.terms,Vec::new());}
    let causes=score.terms.iter().filter_map(|reason|match &reason.reference {
        ReasonRef::Memory {about,slot}=>view.relationships.with(*about).and_then(|edge|edge.memories.iter().nth(usize::from(*slot)))
            .map(|memory|Reason {reference:ReasonRef::Event(memory.event),weight:reason.weight}),
        _=>None,
    }).take(8).collect();
    (score.terms,causes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{runtime_step,review,review_with_cause,decide,trace,goal_reasons,reply_reasons,subjective,pack,view,zone_belief,raid_planning_fixture,tempering,forge};
    use a2_content::*;

    #[test]
    fn a_raid_place_is_kept_as_firmly_as_the_wish_for_its_boss_to_fall() {
        let (mut content, mut actor) = raid_planning_fixture();
        actor.mind = review(&actor, &content);
        let caller = PlayerId(1);
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: caller, recipient: caller, proposal: Proposal::RaidSignup { boss: BossId(0) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: actor.me.id, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(Window { start: SimTime(60), end: SimTime(360) }), location: Some(actor.me.location) });
        let priority = actor.mind.goals.iter().find(|goal| goal.kind == GoalKindId(0)).expect("the career's goal is held").priority;
        assert!(priority > 0);
        let keep = |actor: &Observation, content: &mut Content| obligation_score(&Deliberation::new(&subjective(actor, content), content), content, &actor.commitments[0], 0).keep;
        let without = keep(&actor, &mut content);
        content.goals[0].complete = "boss-defeated".into();
        assert_eq!(keep(&actor, &mut content), without + priority);
    }

    #[test]
    fn practical_proposals_use_craft_and_promise_reliability_without_changing_affection() {
        let mut content=pack();let mut actor=view();let sender=PlayerId(1);
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:sender,affinity:200,trust:300,respect:0,familiarity:Permille::ONE,friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
        let proposal=Proposal::Exchange {give:Bundle {goods:Vec::new()},want:Bundle {goods:Vec::new()},at:LocationId(0),window:Window {start:SimTime::ZERO,end:SimTime(60)}};
        let message=InboxMessage {id:MessageId(0),from:sender,time:SimTime::ZERO,content:MessageContent::Proposal(proposal.clone()),via:None,appeal:0};
        let score=|actor:&Observation,content:&mut Content| {let held=subjective(actor,content);proposal_score(&Deliberation::new(&held,content),content,&message,&proposal).utility};
        let before=score(&actor,&mut content);
        actor.relationships[0].reliability[1]=-300;actor.relationships[0].reliability[3]=-200;
        let after=score(&actor,&mut content);
        assert_eq!(before-after,500);assert_eq!(actor.relationships[0].affinity,200);assert_eq!(actor.relationships[0].trust,300);
    }

    #[test]
    fn craft_book_loan_consent_uses_own_recipes_despite_friendship_and_fame() {
        let mut content=pack();let mut actor=view();let lender=PlayerId(1);let item=ItemId(7);let craft=SkillId(1);let recipe=RecipeId(0);
        let book_kind=ItemKindId(0);let guide_kind=ItemKindId(1);
        for (kind,class) in [(book_kind,ItemKind::Book),(guide_kind,ItemKind::Guide)] {
            content.items.push(ItemKindDef {id:kind,name:format!("loan-{class:?}"),kind:class,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:150,sell_price:37,weapon_type:None, armor_slot: None});
        }
        content.recipes.push(RecipeDef {id:recipe,name:"plain fittings".into(),craft,station:Station::Forge,tier:ItemRarity::Common,makes:Made::Part(a2_base::Part::Fittings),quantity:1,difficulty:0,minutes:30,fuel:Vec::new(),parts:Vec::new(),keys:Vec::new(),ingredients:Vec::new(),servings:None,batch_days:0,ages:false,needs_cask:false});
        content.books.push(BookDef {item:book_kind,craft:Some(craft),teaches:vec![recipe],facts:Vec::new(),min_proficiency:300,from:Origin::Shop(None),copies:None,price:Some(150)});
        let deed_kind=FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(FactKindDef {id:deed_kind,name:"deed".into(),args:vec![FactType::Player,FactType::Deed],value:FactType::Yield,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:true,floor:0,cap:24});
        content.deeds.push(DeedDef {id:DeedKindId(0),name:"kept-word".into(),describe:"Kept word.".into(),witness:DeedWitness::LocalAudience,unit:DeedUnit::Event,every:1,weight:100,regard:400,news:Permille::ONE,decay_per_day:0});
        content.renown.proposal_weight=1000;
        let fame=FactRef {kind:deed_kind,a:lender.0,b:0};
        actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:fame.clone(),value:100,confidence:Permille::ONE,source:BeliefSource::Observed,learned:SimTime::ZERO,last_confirmed:SimTime::ZERO,hops:0});actor.beliefs.sort_by_key(|belief|(belief.fact.kind,belief.fact.a,belief.fact.b));
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:lender,affinity:1000,trust:1000,respect:0,familiarity:Permille::ONE,friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
        actor.me.skills.push(SkillStatus {slot:1,skill:craft,proficiency:Permille::new(500)});actor.me.making.recipes.push(recipe);
        let window=Window {start:SimTime::ZERO,end:SimTime(120)};let proposal=Proposal::Loan {item,at:actor.me.location,window:window.clone()};
        let offer=InboxMessage {id:MessageId(0),from:lender,time:SimTime::ZERO,content:MessageContent::Proposal(proposal.clone()),via:None,appeal:0};actor.inbox.push(offer.clone());
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:lender,recipient:actor.me.id,proposal:proposal.clone(),state:CommitmentState::Proposed,obligations:Vec::new(),offered_items:vec![OfferedItem {item,kind:book_kind,plus:0,durability:0,facts:Vec::new(),author:None}],window:Some(window),location:Some(actor.me.location)});
        let score=|actor:&Observation,content:&mut Content| {let held=subjective(actor,content);proposal_score(&Deliberation::new(&held,content),content,&offer,&proposal)};
        let known=score(&actor,&mut content);
        assert!(known.utility>=i32::from(content.tuning.proposal_threshold),"friendship and held kept-word claims outweigh the negative loan value");
        assert!(known.terms.iter().any(|reason|reason.reference==ReasonRef::Belief(fame.clone())&&reason.weight>0));
        // Each link into the answer can be withheld on its own: the held name, and how reliably the lender has kept promises.
        content.tuning.withhold_reply_deeds=1;
        assert!(!score(&actor,&mut content).terms.iter().any(|reason|reason.reference==ReasonRef::Belief(fame.clone())),"a withheld name is not weighed");
        content.tuning.withhold_reply_deeds=0;
        actor.relationships.iter_mut().find(|edge|edge.player==lender).unwrap().reliability=[0,0,0,50];
        let reliable=score(&actor,&mut content).utility;
        content.tuning.withhold_reply_reliability=1;let unreliable=score(&actor,&mut content).utility;content.tuning.withhold_reply_reliability=0;
        assert!(reliable>unreliable,"a kept-promise record raises the score only while it is weighed");
        actor.relationships.iter_mut().find(|edge|edge.player==lender).unwrap().reliability=[0;4];
        assert!(!known.accept,"knowing every recipe leaves nothing to borrow a craft book for");
        actor.me.making.recipes.clear();
        assert!(score(&actor,&mut content).accept,"a readable book teaching an unknown recipe remains worth borrowing");
        actor.me.skills.retain(|held|held.skill!=craft);
        assert!(!score(&actor,&mut content).accept,"a friend's fame cannot make an unreadable craft book useful");
        actor.commitments[0].offered_items[0].kind=guide_kind;
        assert!(score(&actor,&mut content).accept,"a Guide loan retains its existing proposal scoring");
    }

    #[test]
    fn an_attached_member_rejects_lateral_poaching_but_can_choose_a_known_prestige_advantage() {
        let mut content=pack();let mut actor=view();let sender=PlayerId(2);
        super::super::cohesion::tests::attached(&mut actor,&mut content);
        actor.here.players.push(PerceivedPlayer {player:sender,group:Some(GroupId(1)),rank:Some(GuildRank::Officer),spouse:None,mark:Mark::Clear,gender:a2_base::Gender::Man,age:20,nerve_band:0,asked_turnback:false,level:3,weapon:None,missing_parts:Vec::new(),party:None,raid:None,hurt:Hurt::default()});
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:sender,affinity:200,trust:300,respect:0,familiarity:Permille::ONE,friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
        actor.me.registry=Some(RegistryStatus {reviews:Vec::new(),day:0,names:Vec::new(),guilds:vec![GuildRegistryEntry {leader:Some(sender),group:GroupId(1),name:"Other".into(),level:1,prestige:100_000_000,red:false}]});
        let offer=InboxMessage {id:MessageId(0),from:sender,time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::Membership),via:None,appeal:0};
        let accepts=|actor:&Observation,content:&mut Content| {let held=subjective(actor,content);proposal_score(&Deliberation::new(&held,content),content,&offer,&Proposal::Membership).accept};
        assert!(!accepts(&actor,&mut content));
        actor.me.registry.as_mut().unwrap().guilds[0].prestige=1_000_000_000;
        assert!(accepts(&actor,&mut content),"ambition can outweigh attachment for a known superior name");
        actor.me.group.as_mut().unwrap().guild.prestige=1_000_000_000;
        assert!(!accepts(&actor,&mut content),"a lateral move offers no prestige advantage");
        actor.me.group.as_mut().unwrap().guild.prestige=100_000_000;
        actor.here.players[0].group=None;
        assert!(!accepts(&actor,&mut content),"a Registry entry alone does not identify the recruiter's company");
        actor.here.players[0].group=Some(GroupId(1));actor.me.registry=None;
        assert!(!accepts(&actor,&mut content),"an unseen public rating supplies no advantage");
        actor.me.group.as_mut().unwrap().guild.standing=GuildStanding {legitimacy:0,dependency:0,coercion:0,outside_option:None,total:-10_000,grievances:-10_000,..Default::default()};
        assert!(accepts(&actor,&mut content),"grievances still permit consenting departure");
    }

    #[test]
    fn poaching_replies_weigh_own_company_loyalty_and_held_relationships() {
        let mut content=pack();let mut actor=view();let sender=PlayerId(2);let leader=PlayerId(1);
        let loyalty=TraitId(u16::try_from(content.traits.len()).unwrap());content.traits.push(TraitDef::axis(loyalty,"loyalty"));
        actor.mind.traits.push(TraitStatus {kind:loyalty,value:Permille::new(300)});
        actor.me.group=Some(GroupStatus {group:GroupId(0),name:"Company".into(),leader:Some(leader),members:vec![actor.me.id,leader],purse:0,dues:1,owed:0,loot:a2_base::GroupLoot::ByTurn,address:actor.me.location,loot_due:Vec::new(),store:Vec::new(),guild:GuildStatus {level:1,capacity:12,prestige:12000,registration_shortfall:0,registration_members:5,registration_fee:600,rule:GuildRule::Founder,officers:Vec::new(),halls:Vec::new(),works:Vec::new(),standards:Vec::new(),standards_changed:None,squads:Vec::new(),combat_commands:Vec::new(),aim:None,probation_days:0,open_admission:true,shelter:false,red:false,rank:GuildRank::Member,attack_order:None,knowledge_day:u32::MAX,standing:GuildStanding {legitimacy:0,dependency:0,coercion:0,outside_option:None,total:-300,..Default::default()},backing:None,grievances:Vec::new(),meeting:None,stances:Vec::new(),pool_count:0,missed_fees:0,next_level_fee:None,next_level_mark:None}});
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:Some(GuildRank::Officer),spouse:None,gender:a2_base::Gender::Man,age:20,asked_turnback:false,nerve_band:0,group:Some(GroupId(1)),hurt:Default::default(),player:sender,level:3,weapon:None,party:None,raid:None,missing_parts:Vec::new()});
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:leader,affinity:0,trust:0,respect:0,familiarity:Permille::ONE,friend:false,seen:None,dead:false,occupation:None,memories:Vec::new()});
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:sender,affinity:200,trust:300,respect:0,familiarity:Permille::ONE,friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
        let offer=InboxMessage {id:MessageId(0),from:sender,time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::Membership),via:None,appeal:0};
        actor.inbox.push(offer.clone());
        let score=|actor:&Observation,content:&mut Content| {let held=subjective(actor,content);proposal_score(&Deliberation::new(&held,content),content,&offer,&Proposal::Membership)};
        assert!(score(&actor,&mut content).accept,"a dissatisfied member can consent to a trusted recruiter's lawful transfer offer");
        actor.me.group.as_mut().unwrap().guild.level=0;
        assert!(score(&actor,&mut content).accept,"band members can accept a registered guild's lawful transfer offer");
        actor.me.group.as_mut().unwrap().guild.level=1;
        actor.me.group.as_mut().unwrap().guild.standing.total=700;
        assert!(!score(&actor,&mut content).accept,"the member's own good standing weighs against leaving");
        actor.me.group.as_mut().unwrap().guild.standing.total=0;
        actor.relationships[0].affinity=500;actor.relationships[0].trust=500;
        assert!(!score(&actor,&mut content).accept,"held affection and trust for the current leader weigh against leaving");
        actor.relationships[0].affinity=0;actor.relationships[0].trust=0;
        actor.mind.traits.last_mut().unwrap().value=Permille::ONE;
        assert!(!score(&actor,&mut content).accept,"personal loyalty can outweigh the new offer");
        actor.mind.traits.last_mut().unwrap().value=Permille::new(300);
        actor.relationships[1].affinity=-500;actor.relationships[1].trust=-500;
        assert!(!score(&actor,&mut content).accept,"transfer consent still depends on the inviter's held relationship");
        actor.relationships[1].affinity=200;actor.relationships[1].trust=300;
        actor.here.players[0].group=Some(GroupId(0));
        assert!(!score(&actor,&mut content).accept,"an existing fellow's membership offer is not a transfer");
        actor.relationships[1].affinity=1000;actor.relationships[1].trust=1000;
        assert!(!score(&actor,&mut content).accept,"strong ties cannot make same-company membership a legal transfer");
    }

    #[test]
    fn avoiding_an_encounter_is_not_an_empty_training_attempt() {
        let mut content=pack();content.tuning.xp_danger=vec![(-3,0),(-2,50),(0,200)];
        content.methods[0].steps[0].selector=Some("best-training-zone".into());
        content.methods[0].steps[1].until=Some("level-at-least".into());
        let mut actor=view();actor.me.location=LocationId(1);actor.here.location=actor.me.location;
        actor.mind=review(&actor,&content);
        let started=actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day+=60;
        actor.last_outcome=Some(ActionOutcome {action:Action::Hunt {hours:1},minutes:60,encounters_won:0,damage_taken:0,remedies_used:0,col:0,xp:0,loot:vec![],learned:vec![],events:vec!["slipped-past".into()]});
        assert!(!completed_empty_hunt(&subjective(&actor,&mut content)));
        actor.mind=review(&actor,&content);
        assert!(actor.mind.unproductive_training.is_empty());
        assert_eq!(actor.mind.intention.as_ref().unwrap().started,started);
        assert!(matches!(decide(&actor,&content).action,Action::Hunt {..}));
    }

    #[test]
    fn an_invitation_to_hunt_together_serves_the_wish_to_rise_a_level() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,asked_turnback:false,nerve_band:0,group:None,hurt:Default::default(),player:PlayerId(1),level:3,weapon:None,party:None,raid:None,missing_parts:Vec::new()});
        actor.inbox.push(InboxMessage { id: MessageId(0), from: PlayerId(1), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::PartyInvite), via: None, appeal: 0 });
        let wanting = trace(&actor, &content).proposals[0].utility;
        let priority = actor.mind.goals[0].priority;
        actor.mind.goals.clear();
        actor.mind.intention = None;
        assert_eq!(wanting - trace(&actor, &content).proposals[0].utility, priority / 2);
    }

    #[test]
    fn dungeon_invitation_values_the_recipients_own_blocked_goal() {
        let (mut content, mut actor) = crate::agent::fixtures::dungeon_scout_fixture();
        content.tuning.proposal_threshold = 700;
        actor.inbox.push(InboxMessage { id: MessageId(0), from: PlayerId(1), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::PartyInvite), via: None, appeal: 0 });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: true }));
        let utility = trace(&actor, &content).proposals[0].utility;
        let mut no_purpose = actor.clone();
        no_purpose.mind.goals.clear();
        no_purpose.mind.intention = None;
        assert!(!trace(&no_purpose, &content).proposals[0].accept);
        let mut remote = actor.clone();
        remote.here.players.clear();
        assert!(!trace(&remote, &content).proposals[0].accept);
        actor.beliefs[1].value = 8;
        assert_eq!(trace(&actor, &content).proposals[0].utility, utility, "partial company still helps the recipient, but proves no destination safe");
        actor.beliefs[1].value = 20;
        assert!(!trace(&actor, &content).proposals[0].accept, "company cannot substitute for the recipient's own strength");
    }

    #[test]
    fn frontier_escort_consent_values_only_its_known_useful_destination() {
        let (mut content,mut actor)=crate::agent::fixtures::dungeon_scout_fixture();
        content.tuning.proposal_threshold=600;
        let proposal=Proposal::Escort {to:LocationId(2),payment:Bundle {goods:vec![]},window:Window {start:SimTime(0),end:SimTime(360)}};
        actor.inbox.push(InboxMessage {id:MessageId(0),from:PlayerId(1),time:SimTime(0),content:MessageContent::Proposal(proposal),via:None,appeal:0});
        let scored=trace(&actor,&content).proposals.remove(0);
        assert_eq!(scored.utility,600);assert!(scored.accept);
        let mut no_goal=actor.clone();no_goal.mind.goals.clear();no_goal.mind.intention=None;
        assert!(!trace(&no_goal,&content).proposals[0].accept);
        let mut explored=actor.clone();explored.me.explored_locations.push(LocationId(2));
        assert!(!trace(&explored,&content).proposals[0].accept);
        let mut late=actor.clone();late.time.day=1;late.time.minute_of_day=0;assert!(!trace(&late,&content).proposals[0].accept);
        actor.beliefs[1].value=20;assert!(!trace(&actor,&content).proposals[0].accept);
    }

    #[test]
    fn accepted_frontier_escort_leads_its_recipient_to_the_public_destination() {
        let (content,mut actor)=crate::agent::fixtures::dungeon_scout_fixture();
        actor.me.party=Some(PartyStatus {id:PartyId(0),suspended:false,leader:actor.me.id,members:vec![actor.me.id,PlayerId(1)],next_action:None});
        actor.here.players[0].party=Some(PartyId(0));
        actor.mind.intention.as_mut().unwrap().utility=400;
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:PlayerId(1),recipient:actor.me.id,proposal:Proposal::Escort {to:LocationId(2),payment:Bundle {goods:vec![]},window:Window {start:SimTime(0),end:SimTime(360)}},state:CommitmentState::Accepted,obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}],offered_items:vec![],window:Some(Window {start:SimTime(0),end:SimTime(360)}),location:Some(LocationId(2))});
        assert_eq!(decide(&actor,&content).action,Action::Travel {to:LocationId(2)});
    }

    #[test]
    fn a_strangers_deed_changes_acceptance_and_is_a_reply_reason() {
        let mut content=pack();let mut actor=view();let sender=PlayerId(1);
        content.renown.proposal_weight=1000;
        let kind=FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(FactKindDef {id:kind,name:"deed".into(),args:vec![FactType::Player,FactType::Deed],value:FactType::Yield,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:true,floor:0,cap:24});
        content.deeds.push(DeedDef {id:DeedKindId(0),name:"saved-life".into(),describe:"Saved a life.".into(),witness:DeedWitness::AllPresent,unit:DeedUnit::Event,every:1,weight:900,regard:900,news:Permille::ONE,decay_per_day:0});content.resolve_runtime().unwrap();
        actor.inbox.push(InboxMessage {id:MessageId(9),from:sender,time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::Friend),via:None,appeal:0});
        let before=trace(&actor,&content).proposals.into_iter().find(|proposal|proposal.message==MessageId(9)).unwrap().utility;
        let fact=FactRef {kind,a:sender.0,b:0};actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:fact.clone(),value:1,confidence:Permille::ONE,source:BeliefSource::Told {source:PlayerId(2)},learned:SimTime::ZERO,last_confirmed:SimTime::ZERO,hops:1});actor.beliefs.sort_by_key(|belief|(belief.fact.kind,belief.fact.a,belief.fact.b));
        let after=trace(&actor,&content).proposals.into_iter().find(|proposal|proposal.message==MessageId(9)).unwrap();
        assert!(after.utility>before);assert!(after.accept);assert!(after.terms.iter().any(|reason|reason.reference==ReasonRef::Belief(fact.clone())));
    }
    #[test]
    fn a_permanent_mark_changes_an_offer_and_the_reply_explains_which_mark() {
        use a2_content::stats::{ModifierDef,ModifierKind,Stat};
        let mut content=pack();let mut actor=view();let sender=PlayerId(1);
        actor.inbox.push(InboxMessage {id:MessageId(0),from:sender,time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::PartyInvite),via:None,appeal:0});
        assert!(trace(&actor,&content).proposals[0].accept);
        let mut mark=content.traits[0].clone();mark.name="a-permanent-mark".into();mark.id=TraitId(u16::try_from(content.traits.len()).unwrap());mark.family=TraitFamily::Lifestyle;mark.modifiers=vec![ModifierDef {stat:Stat::ProposalValue,kind:ModifierKind::Scale,amount:-1000,per_level:true}];let kind=mark.id;content.traits.push(mark);
        actor.me.leisure.lifestyle.push(a2_protocol::SheetTrait {kind,level:1});actor.me.nerve.marks.push(a2_protocol::SheetTrait {kind,level:1});
        let scored=&trace(&actor,&content).proposals[0];assert!(!scored.accept);assert!(scored.terms.iter().any(|reason|reason.reference==ReasonRef::Trait(kind)&&reason.weight<0));
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:false}));
    }
    #[test]
    fn reply_evidence_preserves_the_matching_proposals_memory_reasons() {
        let content=pack();let mut actor=view();actor.mind=review(&actor,&content);
        let sender=PlayerId(1);
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:sender,trust:0,affinity:0,respect:0,familiarity:Permille::ONE,friend:false,
            memories:vec![MemoryStatus {kind:"broken-promise".into(),event:EventId(3),time:SimTime::ZERO,weight:70,text:"broken promise".into()}],seen:None,dead:false,occupation:None});
        actor.inbox.push(InboxMessage {id:MessageId(9),from:sender,time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::Friend),via:None, appeal: 0});
        let expected=trace(&actor,&content).proposals.into_iter().find(|proposal|proposal.message==MessageId(9)).unwrap().terms;
        assert_eq!(expected.len(),1);assert_eq!(expected[0].weight,-70);
        assert_eq!(reply_reasons(&actor,&content,MessageId(9)),expected);
        assert!(reply_reasons(&actor,&content,MessageId(10)).is_empty());
    }

    #[test]
    fn proposal_refusal_cites_memory_of_broken_commitment() {
        let content = pack();
        let mut actor = view();
        let other = PlayerId(1);
        actor.inbox.push(InboxMessage { id: MessageId(0), from: other, time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::PartyInvite), via: None, appeal: 0 });
        assert!(trace(&actor, &content).proposals[0].accept);
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: other, familiarity: Permille::ZERO, affinity: 0, trust: 0, respect: 0, friend: true, memories: vec![MemoryStatus { kind: "commitment-broken".into(), event: EventId(7), time: SimTime::ZERO, weight: 800, text: "failed to attend".into() }], seen: None, dead: false, occupation: None });
        let scored = &trace(&actor, &content).proposals[0];
        assert!(!scored.accept);
        assert!(matches!(&scored.terms[0].reference, ReasonRef::Memory { about, slot: 0 } if *about == other));
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn an_applicant_to_ones_own_live_call_is_scored_as_a_recruit() {
        let (mut content,mut actor)=raid_planning_fixture();
        content.tuning.proposal_threshold=400;
        content.traits.push(TraitDef::axis(TraitId(4),"ambition"));
        actor.mind.traits.iter_mut().find(|held|held.kind==TraitId(0)).unwrap().value=Permille::new(243);
        actor.mind.traits.push(TraitStatus {kind:TraitId(4),value:Permille::new(822)});
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:actor.me.id,recipient:actor.me.id,proposal:Proposal::RaidSignup {boss:BossId(0)},state:CommitmentState::Accepted,
            obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}],offered_items:vec![],window:Some(Window {start:SimTime(120),end:SimTime(360)}),location:Some(actor.me.location)});
        actor.inbox=vec![InboxMessage {id:MessageId(0),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::RaidSignup {boss:BossId(0)}),via:None,appeal:0}];
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:true}),"a qualified applicant supports the caller's existing raid rather than asking the caller to join another raid");
        actor.here.players[0].level=7;
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:false}));
        actor.here.players[0].level=8;actor.here.players[0].raid=Some(RaidId(1));
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:false}));
        actor.here.players[0].raid=None;
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:PlayerId(1),trust:-900,affinity:0,respect:0,familiarity:Permille::ZERO,friend:false,memories:vec![],seen:None,dead:false,occupation:None});
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:false}),"the live-call role does not bypass distrust");
        actor.relationships.clear();actor.commitments.clear();
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:false}),"without an own live call the ordinary invitation score remains");
    }

    #[test]
    fn an_applicant_whose_nerve_has_gone_is_not_taken_on_as_a_recruit() {
        let (mut content,mut actor)=raid_planning_fixture();
        content.tuning.proposal_threshold=400;
        content.traits.push(TraitDef::axis(TraitId(4),"ambition"));
        actor.mind.traits.iter_mut().find(|held|held.kind==TraitId(0)).unwrap().value=Permille::new(243);
        actor.mind.traits.push(TraitStatus {kind:TraitId(4),value:Permille::new(822)});
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:actor.me.id,recipient:actor.me.id,proposal:Proposal::RaidSignup {boss:BossId(0)},state:CommitmentState::Accepted,
            obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}],offered_items:vec![],window:Some(Window {start:SimTime(120),end:SimTime(360)}),location:Some(actor.me.location)});
        actor.inbox=vec![InboxMessage {id:MessageId(0),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::RaidSignup {boss:BossId(0)}),via:None,appeal:0}];
        actor.here.players[0].nerve_band=1;
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:true}),"a shaken applicant still has the nerve for the raid");
        actor.here.players[0].nerve_band=2;
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:false}),"an applicant whose nerve has gone is refused");
    }

    #[test]
    fn a_guide_offer_is_valued_from_advertised_keys_and_the_buyers_own_knowledge() {
        let mut content = pack();
        content.tuning.proposal_threshold = 50;
        content.facts[1].price = 200;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "guide".into(), kind: ItemKind::Guide, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 0, sell_price: 0, weapon_type: None, armor_slot: None });
        let mut actor = view();
        let seller = PlayerId(1);
        let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Item { item: ItemId(7) }] }, want: Bundle { goods: vec![Good::Col { amount: 40 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) };
        actor.inbox.push(InboxMessage { id: MessageId(0), from: seller, time: SimTime::ZERO, content: MessageContent::Proposal(proposal.clone()), via: None, appeal: 0 });
        let fact = FactRef { kind: FactKindId(1), a: 9, b: 0 };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: seller, recipient: (actor.me.id), proposal, state: CommitmentState::Proposed, obligations: vec![], window: None, location: None,
            offered_items: vec![OfferedItem { item: ItemId(7), kind: ItemKindId(0), plus: 0, durability: 0, facts: vec![fact], author: None }] });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: true }));
        actor.beliefs.push(zone_belief(9, 5));
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn a_raider_buys_the_way_to_the_boss_room_they_mean_to_clear() {
        let (mut content,mut actor)=raid_planning_fixture();
        content.facts[0].price=40;content.facts[2].price=60;content.tuning.proposal_threshold=400;
        actor.map=MapStatus::default();actor.here.routes.retain(|r|r.to!=LocationId(2));
        let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Fact {fact:FactRef {kind:FactKindId(0),a:2,b:0}},Good::Fact {fact:FactRef {kind:FactKindId(2),a:0,b:2}}]},want:Bundle {goods:vec![Good::Col {amount:100}]},at:actor.me.location,window:window(&subjective(&actor,&mut content),&content)};
        actor.inbox=vec![InboxMessage {id:MessageId(0),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(proposal),via:None,appeal:0}];
        actor.mind=review(&actor,&content);
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:false}),"at its own price the way is no bargain to someone with no boss in mind");
        content.goals[0].complete="boss-defeated".into();actor.mind=review(&actor,&content);
        assert!(actor.mind.goals.iter().any(|goal|goal.kind==GoalKindId(0)),"the buyer wants the boss down");
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:true}),"a raider pays for the way to the room of the boss they mean to clear");
    }

    #[test]
    fn paid_known_navigation_is_refused_despite_friendship_and_fame() {
        let mut content=pack();content.facts[0].price=40;content.facts[2].price=60;content.tuning.persuasion_weight=10;
        let mut actor=view();let seller=PlayerId(1);
        content.facts.push(FactKindDef {id:FactKindId(3),name:"deed".into(),args:vec![FactType::Player,FactType::Deed],value:FactType::Yield,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:true,floor:0,cap:24});
        content.deeds.push(DeedDef {id:DeedKindId(0),name:"kept-word".into(),describe:"Kept word.".into(),witness:DeedWitness::LocalAudience,unit:DeedUnit::Event,every:1,weight:100,regard:400,news:Permille::ONE,decay_per_day:0});content.renown.proposal_weight=1000;
        actor.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(3),a:seller.0,b:0},value:100,..zone_belief(0,0)});
        actor.map.places=vec![LocationId(0),LocationId(2)];actor.map.ways=vec![MapWay {from:LocationId(0),to:LocationId(2),minutes:30,open:true}];
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:seller,trust:1000,affinity:1000,respect:1000,familiarity:Permille::ONE,friend:true,memories:vec![],seen:None,dead:false,occupation:None});
        let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Fact {fact:FactRef {kind:FactKindId(0),a:2,b:0}},Good::Fact {fact:FactRef {kind:FactKindId(2),a:0,b:2}}]},want:Bundle {goods:vec![Good::Col {amount:40}]},at:actor.me.location,window:window(&subjective(&actor,&mut content),&content)};
        actor.inbox.push(InboxMessage {id:MessageId(0),from:seller,time:SimTime::ZERO,content:MessageContent::Proposal(proposal.clone()),via:None,appeal:100});
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:false}),"social regard cannot make already usable navigation novel");
        actor.map.ways[0].open=false;
        actor.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(2),a:0,b:2},value:30,..zone_belief(0,0)});actor.beliefs.sort_by_key(|b|(b.fact.kind,b.fact.a,b.fact.b));
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:true}),"a blocked mapped way may need a paid correction");
        actor.beliefs.retain(|b|b.fact.kind!=FactKindId(2));actor.map=MapStatus::default();actor.here.routes.retain(|r|r.to!=LocationId(2));
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:true}),"a novel room and way still use ordinary willingness");
        actor.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(0),a:2,b:0},value:0,..zone_belief(0,0)});actor.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(2),a:0,b:2},value:0,..zone_belief(0,0)});actor.beliefs.sort_by_key(|b|(b.fact.kind,b.fact.a,b.fact.b));
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:true}),"confident false room and invalid way beliefs do not prohibit correction");
        let mut ordinary=proposal.clone();let Proposal::Exchange {give,..}=&mut ordinary else {unreachable!()};give.goods=vec![Good::Fact {fact:FactRef {kind:FactKindId(1),a:2,b:0}}];actor.inbox[0].content=MessageContent::Proposal(ordinary);
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:true}),"other fact exchanges retain their existing consent rules");
        content.items.push(ItemKindDef {id:ItemKindId(0),name:"physical goods".into(),kind:ItemKind::Weapon,rarity:ItemRarity::Common,attack:20,defense:0,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:80,sell_price:20,weapon_type:None, armor_slot: None});
        let mut physical=proposal;let Proposal::Exchange {give,..}=&mut physical else {unreachable!()};give.goods=vec![Good::Items {kind:ItemKindId(0),qty:1}];actor.inbox[0].content=MessageContent::Proposal(physical);
        assert!(decide(&actor,&content).acts.contains(&Act::Reply {message:MessageId(0),accept:true}),"physical goods retain their existing consent rules");
    }

    #[test]
    fn fair_material_trade_accepts_surplus_and_protects_the_buyers_own_upgrade_needs() {
        let mut content = pack();
        content.tuning.proposal_threshold = 400;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "material".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        tempering(&mut content, 1, 2);
        let mut actor = view();
        actor.mind.traits.push(TraitStatus { kind: TraitId(3), value: Permille::new(500) });
        actor.me.inventory.push(InventoryEntry { item: None, kind: ItemKindId(0), qty: 4, plus: 0, durability: 0, grade: 0 });
        let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: 10 }] }, want: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 2 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) };
        actor.inbox.push(InboxMessage { id: MessageId(0), from: PlayerId(1), time: SimTime::ZERO, content: MessageContent::Proposal(proposal), via: None, appeal: 0 });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: true }));
        actor.me.inventory[0].qty = 2;
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn bulk_is_worth_a_shops_price_only_as_far_as_the_person_has_a_use_for_it() {
        let mut content = pack();
        content.tuning.proposal_threshold = 400;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "material".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        // Their next tempering asks two of hide; a town charges twenty for a unit and pays five.
        tempering(&mut content, 1, 2);
        content.stock_markets.push(a2_content::StockMarketDef { location: LocationId(0), prices: [20; 5] });
        content.materials_rules.stock_spread = 750;
        let mut actor = view();
        actor.mind.traits.push(TraitStatus { kind: TraitId(3), value: Permille::new(500) });
        let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Stock { stock: a2_base::Stock::Hide, amount: 2 }] }, want: Bundle { goods: vec![Good::Col { amount: 32 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) };
        actor.inbox.push(InboxMessage { id: MessageId(0), from: PlayerId(1), time: SimTime::ZERO, content: MessageContent::Proposal(proposal), via: None, appeal: 0 });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: true }), "two they need, for a fifth under the shop");
        actor.me.making.stocks[a2_base::Stock::Hide.index()] = 2;
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }), "two they have no use for are worth what a shop would give");
    }

    #[test]
    fn large_valid_exchange_bundles_clamp_utility_without_overflow() {
        let mut content = pack();
        let actor = view();
        let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: i32::MAX as u32 }, Good::Col { amount: i32::MAX as u32 }] }, want: Bundle { goods: vec![Good::Col { amount: 1 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) };
        assert_eq!(proposal_value(&subjective(&actor,&mut content), &content, &proposal), 1000);
        let gift = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: i32::MAX as u32 }] }, want: Bundle { goods: vec![] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) };
        assert_eq!(proposal_value(&subjective(&actor,&mut content), &content, &gift), 1000);
    }

    #[test]
    fn party_invite_plans_do_not_invite_an_existing_member_again() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.verbs[1].resolver = "propose".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("friend-to-accompany".into()), argument: Some("party-invite".into()), until: None }];
        let mut actor = view();
        let friend = PlayerId(1);
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: friend, trust: 100, affinity: 100, respect: 0, familiarity: Permille::ZERO, friend: true, memories: vec![], seen: None, dead: false, occupation: None });
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: (actor.me.id), members: vec![friend], next_action: None });
        actor.mind = review(&actor, &content);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::PartyInvite, .. })));
        assert!(actor.mind.intention.is_none());
    }

    #[test]
    fn guides_include_priced_information_instead_of_free_status_news() {
        let mut content = pack();
        content.facts[1].price = 35;
        let mut actor = view();
        actor.beliefs[0].fact.kind = FactKindId(0);
        let facts = guide_facts(&subjective(&actor,&mut content), &content);
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].kind, FactKindId(1));
    }

    #[test]
    fn a_service_advertisement_is_an_introduction_that_asserts_nothing() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "tell".into();
        content.verbs[1].resolver = "tell".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("service-customers".into()), argument: Some("own-occupation".into()), until: None }];
        let mut actor = view();
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(1), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        assert!(actor.mind.career.is_some(), "someone with a trade to speak of");
        let turn = decide(&actor, &content);
        assert!(turn.acts.iter().any(|act| matches!(act, Act::Tell { to: PlayerId(1), facts, .. } if facts.is_empty())));
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(2), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: actor.here.players[0].player, trust: 0, affinity: 0, respect: 0, familiarity: Permille::new(100), friend: false, memories: vec![], seen: None, dead: false, occupation: None });
        actor.mind.intention = None;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { to: PlayerId(2), .. })));
        actor.relationships[0].familiarity = Permille::ZERO;
        actor.mind.intention = None;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { to: PlayerId(1), .. })));
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: (actor.me.id), members: vec![actor.here.players[0].player], next_action: None });
        actor.mind.intention = None;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { to: PlayerId(2), .. })));
    }

    #[test]
    fn an_agent_already_in_a_party_declines_another_invitation() {
        let content = pack();
        let mut actor = view();
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: (actor.me.id), members: vec![], next_action: None });
        actor.inbox.push(InboxMessage { id: MessageId(0), from: PlayerId(1), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::PartyInvite), via: None, appeal: 0 });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn a_selected_vendor_sale_prevents_an_optional_trade_pledging_the_same_stack() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "hide".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 4, weapon_type: None, armor_slot: None });
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "sell".into();
        content.verbs[1].resolver = "sell".into();
        content.verbs[1].kind = VerbKind::Act;
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        content.storylets.push(StoryletDef { id: StoryletId(0), name: "offer-surplus".into(), roles: vec![], requires: vec![], considerations: vec![], verb: None, offer: Some(OfferKind::SellMaterials), window_minutes: 360, quantity: 5, price_multiplier: 1000, base_price: 0, weight: 100, cooldown_minutes: 0, present: "offer-surplus".into() });
        let mut actor = view();
        actor.me.inventory.push(InventoryEntry { item: None, kind: ItemKindId(0), qty: 5, plus: 0, durability: 0, grade: 0 });
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![], buyback: vec![BuybackQuote { kind: actor.me.inventory[0].kind, unit_price: 4 }], services: vec![] });
        let sale = Act::Sell { vendor: VendorId(0), item: ItemKindId(0), qty: 5 };
        let trade = Act::Propose { to: PlayerId(1), proposal: Proposal::Exchange { give: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 5 }] }, want: Bundle { goods: vec![Good::Col { amount: 20 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, via: Some(StoryletId(0)) };
        actor.opportunities.push(Opportunity { storylet: StoryletId(0), description: "sell surplus".into(), cast: vec![], act: trade.clone() });
        actor.mind = review(&actor, &content);
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&sale));
        assert!(!turn.acts.contains(&trade));
        assert!(!offer_respects_resources(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &trade, std::slice::from_ref(&sale)));
        actor.me.inventory[0].qty = 10;
        assert!(offer_respects_resources(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &trade, &[sale]));
    }

    #[test]
    fn fair_payment_for_the_sole_training_weapon_does_not_cover_lost_progress() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "weapon".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 10, defense: 0, per_plus: 0, max_plus: 1, durability: 100, heal: 0, buy_price: 100, sell_price: 50, weapon_type: None, armor_slot: None });
        content.tuning.proposal_threshold = 400;
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.me.weapon = Some(EquipmentStatus { item: ItemId(0), kind: ItemKindId(0), plus: 0, durability: 100, grade: 0 });
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(0)), kind: actor.me.weapon.as_ref().unwrap().kind, qty: 1, plus: 0, durability: 100, grade: 0 });
        actor.mind.traits.push(TraitStatus { kind: TraitId(3), value: Permille::new(500) });
        actor.inbox.push(InboxMessage { id: MessageId(0), from: PlayerId(1), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: 100 }] }, want: Bundle { goods: vec![Good::Item { item: ItemId(0) }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }), via: None, appeal: 0 });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn a_maker_who_takes_an_order_looks_again_at_once_for_what_was_handed_over() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25, weapon_type: None, armor_slot: None });
        tempering(&mut content, 1, 0);
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(1), proficiency: Permille::ONE });
        actor.here.life.stations = vec![forge()];
        content.tuning.proposal_threshold = 0;
        actor.mind.traits.push(TraitStatus { kind: TraitId(3), value: Permille::new(500) });
        let order = Proposal::Commission { recipe: RecipeId(0), item: Some(ItemId(3)), materials: Bundle { goods: vec![] }, payment: Bundle { goods: vec![Good::Col { amount: 50 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) };
        actor.inbox.push(InboxMessage { id: MessageId(0), from: PlayerId(1), time: SimTime::ZERO, content: MessageContent::Proposal(order), via: None, appeal: 0 });
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::Reply { message: MessageId(0), accept: true }));
        assert_eq!(turn.action, Action::Wait { minutes: 1 });
        // Someone who could not do the work turns it down and goes on as they were.
        actor.me.skills.pop();
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
        assert_ne!(turn.action, Action::Wait { minutes: 1 });
    }

    #[test]
    fn a_ready_commission_uses_a_safe_workshop_then_returns_to_the_unsafe_meeting() {
        let mut content = pack();
        content.tuning.obligation_base = 2000;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "ore".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        content.items.push(ItemKindDef { id: ItemKindId(1), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25, weapon_type: None, armor_slot: None });
        tempering(&mut content, 1, 4);
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(1), proficiency: Permille::ONE });
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(3)), kind: ItemKindId(1), qty: 1, plus: 0, durability: 100, grade: 0 });
        actor.me.making.stocks[a2_base::Stock::Hide.index()] = 4;
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        let smith = actor.me.id;
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: PlayerId(1), recipient: smith, proposal: Proposal::Commission { recipe: RecipeId(0), item: Some(ItemId(3)), materials: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 4 }] }, payment: Bundle { goods: vec![] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Make { recipe: RecipeId(0), item: Some(ItemId(3)) }, state: ObligationState::Pending }, ObligationStatus { player: smith, duty: ObligationDuty::Return { item: ItemId(3) }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        actor.mind = review(&actor, &content);
        let mut before_handover = actor.clone();
        before_handover.me.inventory.remove(0);
        before_handover.me.location = LocationId(0);
        before_handover.here.location = before_handover.me.location;
        before_handover.here.routes = vec![RouteStatus {fee:0, to: LocationId(1), minutes: 20 }];
        assert_eq!(decide(&before_handover, &content).action, Action::Travel { to: LocationId(1) });
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.me.location = LocationId(0);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(1), minutes: 20 }];
        actor.here.life.stations = vec![forge()];
        assert_eq!(decide(&actor, &content).action, Action::Make { recipe: RecipeId(0), item: Some(ItemId(3)), patient: None, commission: Some(CommitmentId(0)) });
        actor.commitments[0].obligations[0].state = ObligationState::Kept;
        actor.me.inventory[0].plus = 1;
        actor.me.making.stocks[a2_base::Stock::Hide.index()] = 0;
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
        actor.me.location = actor.commitments[0].location.unwrap();
        actor.here.location = actor.me.location;
        assert!(matches!(decide(&actor, &content).action, Action::Wait { .. }));
    }

    #[test]
    fn accepting_one_party_invitation_defers_travel_and_declines_the_other() {
        let mut content = pack();
        let mut actor = view();
        for id in 0..2 { actor.inbox.push(InboxMessage { id: MessageId(id), from: PlayerId(id + 1), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::PartyInvite), via: None, appeal: 0 }); }
        let turn = finish_turn(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, vec![], Action::Travel { to: LocationId(1) });
        assert_eq!(turn.acts.iter().filter(|act| matches!(act, Act::Reply { accept: true, .. })).count(), 1);
        assert!(matches!(turn.action, Action::Wait { .. }));
    }

    #[test]
    fn nobody_invites_someone_to_a_party_on_their_way_out_of_the_place() {
        let mut content = pack();
        let actor = view();
        let invite = Act::Propose { to: PlayerId(1), proposal: Proposal::PartyInvite, via: Some(StoryletId(0)) };
        let mut turn = |action| finish_turn(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, vec![invite.clone()], action);
        // Whoever said yes would wait where they were asked for someone already gone.
        assert!(turn(Action::Travel { to: LocationId(1) }).acts.is_empty());
        assert_eq!(turn(Action::Wait { minutes: 30 }).acts, vec![invite.clone()]);
    }

    #[test]
    fn a_locally_visible_party_member_is_not_an_available_invitation_target() {
        let mut actor = view();
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(1), level: 1, weapon: None, party: Some(PartyId(1)), raid: None, missing_parts: Vec::new() });
        assert!(!party_invite_available(&AgentView::from_observation(&actor), PlayerId(1)));
    }

    #[test]
    fn an_applied_proposal_is_not_repeated_on_a_same_time_reply_wake() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.verbs[1].resolver = "propose".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("friend-to-accompany".into()), argument: Some("meet".into()), until: None }, StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None }];
        let mut actor = view();
        let partner = PlayerId(1);
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: partner, trust: 100, affinity: 100, respect: 0, familiarity: Permille::ONE, friend: true, memories: vec![], seen: None, dead: false, occupation: None });
        actor.mind = review(&actor, &content);
        let initial = actor.mind.intention.as_ref().unwrap().started;
        let Act::Propose { proposal, .. } = &decide(&actor, &content).acts.iter().find(|act| matches!(act, Act::Propose { .. })).unwrap().clone() else { unreachable!() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(3), proposer: (actor.me.id), recipient: partner, proposal: proposal.clone(), state: CommitmentState::Proposed, obligations: vec![], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, initial);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { .. })));
        assert!(matches!(actor.mind.intention.as_ref().unwrap().steps[usize::from(actor.mind.intention.as_ref().unwrap().step)], BoundStep::Attend { commitment: CommitmentId(3) }));
    }

    #[test]
    fn retained_plan_results_share_the_eight_proposal_slots_until_the_plan_ends() {
        let mut content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let intention = actor.mind.intention.as_mut().unwrap();
        intention.steps = [BoundStep::Attend { commitment: CommitmentId(7) }, BoundStep::Action(Action::Wait { minutes: 60 }), BoundStep::Attend { commitment: CommitmentId(7) }].into();
        intention.step = 1;
        for id in 0..8 {
            actor.commitments.push(CommitmentStatus { id: CommitmentId(id), proposer: (actor.me.id), recipient: PlayerId(id + 100), proposal: Proposal::Friend,
                state: match id % 3 { 0 => CommitmentState::Proposed, 1 => CommitmentState::Accepted, _ => CommitmentState::Active }, obligations: vec![], offered_items: vec![], window: None, location: Some(actor.me.location) });
        }
        for terminal in [CommitmentState::Kept, CommitmentState::Broken, CommitmentState::Withdrawn, CommitmentState::Refused, CommitmentState::Expired] {
            actor.commitments[7].state = terminal;
            assert!(!can_propose(&subjective(&actor,&mut content), &content, PlayerId(1), &Proposal::Friend));
            let mut ended = actor.clone();
            ended.mind.intention = None;
            assert!(can_propose(&subjective(&ended,&mut content), &content, PlayerId(1), &Proposal::Friend));

            let mut one_slot = actor.clone();
            one_slot.commitments.remove(0);
            assert!(can_propose(&subjective(&one_slot,&mut content), &content, PlayerId(1), &Proposal::Friend));
            let selected = Act::Propose { to: PlayerId(2), proposal: Proposal::Friend, via: None };
            let offer = Act::Propose { to: PlayerId(1), proposal: Proposal::Friend, via: None };
            assert!(!offer_respects_resources(&Deliberation::new(&subjective(&one_slot,&mut content), &content), &content, &offer, &[selected]));
        }
    }

    #[test]
    fn an_unanswered_party_invitation_prevents_travel_and_ignores_other_completed_deals() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs.push(VerbDef { id: VerbId(2), name: "propose".into(), kind: VerbKind::Act, resolver: "propose".into(), describe: "Invite".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods[0].steps.insert(0, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: Some("party-candidates".into()), argument: Some("party-invite".into()), until: None });
        content.methods[0].steps.insert(1, StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None });
        let mut actor = view();
        let partner = PlayerId(1);
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: partner, level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        for (id, proposal, state) in [(0, Proposal::Friend, CommitmentState::Kept), (1, Proposal::PartyInvite, CommitmentState::Proposed)] {
            actor.commitments.push(CommitmentStatus { id: CommitmentId(id), proposer: (actor.me.id), recipient: partner, proposal, state, obligations: vec![], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        }
        actor.time.minute_of_day += 60;
        actor.last_outcome = Some(ActionOutcome { action: Action::Wait { minutes: 60 }, minutes: 60, encounters_won: 0, xp: 0, damage_taken: 0, remedies_used: 0, col: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert!(matches!(actor.mind.intention.as_ref().unwrap().steps[usize::from(actor.mind.intention.as_ref().unwrap().step)], BoundStep::Attend { commitment: CommitmentId(1) }));
        assert!(matches!(decide(&actor, &content).action, Action::Wait { .. }));
    }

    #[test]
    fn a_tavern_plan_waits_until_attendance_fits_the_authored_verb_without_losing_its_intention() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "hang-out".into();
        content.verbs[1].resolver = "hang-out".into();
        content.verbs[1].kind = VerbKind::Action;
        content.verbs[1].min_minutes = 1;
        content.verbs[1].max_minutes = 240;
        content.locations[0].tavern_sessions = vec![(420, 780), (900, 960)];
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.time.day = 2;
        actor.time.minute_of_day = 460;
        actor.me.policy = { let seen = subjective(&actor,&mut content); policy(&Deliberation::new(&seen, &content), &content) };
        let original_policy = actor.me.policy.clone();
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        let waiting = decide(&actor, &content);
        assert_eq!(waiting.action, Action::Wait { minutes: 80 });
        assert!(!waiting.acts.iter().any(|act| matches!(act, Act::SetPolicy { .. })));
        actor.time.minute_of_day = 540;
        actor.last_outcome = Some(ActionOutcome { action: waiting.action, minutes: 80, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, started);
        assert_eq!(actor.mind.goals[0].failures, 0);
        assert_eq!(actor.me.policy, original_policy);
        assert_eq!(decide(&actor, &content).action, Action::HangOut { slot: 0 });
        actor.mind.intention = None;
        actor.time.minute_of_day = 460;
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 80 });
        actor.time.minute_of_day = 540;
        assert_eq!(decide(&actor, &content).action, Action::HangOut { slot: 0 });
        content.verbs[1].min_minutes = 30;
        actor.time.minute_of_day = 760;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 140 });
        actor.time.minute_of_day = 900;
        assert_eq!(decide(&actor, &content).action, Action::HangOut { slot: 1 });
    }

    #[test]
    fn an_outstanding_guild_order_blocks_a_fresh_window_only_for_the_same_destination() {
        let mut content=pack();let mut actor=view();let partner=PlayerId(1);let destination=LocationId(1);
        let start=now(&subjective(&actor,&mut content));
        let old_window=Window {start,end:start.plus_minutes(60)};
        let fresh_window=Window {start:start.plus_minutes(1),end:start.plus_minutes(120)};
        let repeat=Proposal::GuildOrder {at:destination,window:fresh_window.clone()};
        let elsewhere=Proposal::GuildOrder {at:LocationId(2),window:fresh_window};
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:actor.me.id,recipient:partner,proposal:Proposal::GuildOrder {at:destination,window:old_window.clone()},state:CommitmentState::Proposed,offered_items:Vec::new(),location:Some(destination),window:Some(old_window),obligations:vec![ObligationStatus {player:partner,duty:ObligationDuty::Attend,state:ObligationState::Pending}]});
        for state in [CommitmentState::Proposed,CommitmentState::Accepted,CommitmentState::Active] {
            actor.commitments[0].state=state.clone();
            let held=subjective(&actor,&mut content);
            assert!(!can_propose(&held,&content,partner,&repeat),"outstanding {state:?} order already serves this destination");
            assert!(can_propose(&held,&content,partner,&elsewhere),"a different destination has a different purpose");
        }
        actor.commitments[0].state=CommitmentState::Kept;
        actor.commitments[0].obligations[0].state=ObligationState::Kept;
        actor.time.minute_of_day+=120;
        let later=start.plus_minutes(120);
        let fresh=Proposal::GuildOrder {at:destination,window:Window {start:later,end:later.plus_minutes(60)}};
        assert!(can_propose(&subjective(&actor,&mut content),&content,partner,&fresh));
    }

    #[test]
    fn an_evicted_refusal_pauses_contact_until_the_authored_episode_horizon() {
        let mut content = pack();
        let mut actor = view();
        let partner = PlayerId(1);
        let response = now(&subjective(&actor,&mut content));
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: partner, trust: 0, affinity: 0, respect: 0, familiarity: Permille::ZERO, friend: false, memories: vec![MemoryStatus { kind: "refused-my-proposal".into(), event: EventId(0), time: response, weight: 10, text: "declined".into() }], seen: None, dead: false, occupation: None });
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: (actor.me.id), recipient: partner, proposal: Proposal::PartyInvite, state: CommitmentState::Refused, obligations: vec![], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        assert!(can_propose(&subjective(&actor,&mut content), &content, PlayerId(1), &Proposal::Friend));
        actor.commitments.clear();
        assert!(!can_propose(&subjective(&actor,&mut content), &content, PlayerId(1), &Proposal::Friend));
        assert!(can_propose(&subjective(&actor,&mut content), &content, PlayerId(2), &Proposal::PartyInvite));
        actor.time.minute_of_day += u32::from(content.tuning.max_episode_minutes);
        assert!(can_propose(&subjective(&actor,&mut content), &content, PlayerId(1), &Proposal::PartyInvite));
    }

    #[test]
    fn an_invitation_method_can_select_another_partner_after_a_refusal() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.verbs[1].resolver = "propose".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("party-candidates".into()), argument: Some("party-invite".into()), until: None }, StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None }];
        let mut actor = view();
        for id in 1..3 { actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(id), level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() }); }
        actor.mind = review(&actor, &content);
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: (actor.me.id), recipient: actor.here.players[0].player, proposal: Proposal::PartyInvite, state: CommitmentState::Refused, obligations: vec![], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        actor.mind = review(&actor, &content);
        let turn = decide(&actor, &content);
        assert!(turn.acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(2), proposal: Proposal::PartyInvite, .. })));
        assert!(!turn.acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(1), .. })));
    }

    #[test]
    fn souring_from_refusals_changes_party_partner_until_own_relationship_recovers() {
        let mut content=pack();content.goals[0].complete="ongoing".into();content.verbs[1].name="propose".into();
        content.verbs[1].resolver = "propose".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps=vec![StepDef {operator:StepOperator::Verb(VerbId(1)),selector:Some("party-candidates".into()),argument:Some("party-invite".into()),until:None},StepDef {operator:StepOperator::Attend,selector:None,argument:None,until:None}];
        let mut actor=view();for id in 1..3 {actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player:PlayerId(id),level:3,weapon:None,party:None,raid:None, missing_parts: Vec::new() });}
        let response=now(&subjective(&actor,&mut content));actor.time.minute_of_day+=u32::from(content.tuning.max_episode_minutes);
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:actor.here.players[0].player,trust:0,affinity:-20,respect:0,familiarity:Permille::new(100),friend:false,memories:vec![MemoryStatus {kind:"refused-my-proposal".into(),event:EventId(0),time:response,weight:10,text:"declined".into()}],seen:None,dead:false,occupation:None});
        actor.mind=review(&actor,&content);let turn=decide(&actor,&content);
        assert!(turn.acts.iter().any(|act|matches!(act,Act::Propose {to:PlayerId(2),proposal:Proposal::PartyInvite,..})));assert!(!turn.acts.iter().any(|act|matches!(act,Act::Propose {to:PlayerId(1),proposal:Proposal::PartyInvite,..})));
        assert!(can_propose(&subjective(&actor,&mut content),&content,PlayerId(1),&Proposal::Friend));
        actor.relationships[0].affinity=0;actor.mind.intention=None;actor.mind=review(&actor,&content);
        assert!(decide(&actor,&content).acts.iter().any(|act|matches!(act,Act::Propose {to:PlayerId(1),proposal:Proposal::PartyInvite,..})));
        actor.relationships[0].affinity = -20;actor.relationships[0].trust=20;actor.mind.intention=None;actor.mind=review(&actor,&content);
        assert!(decide(&actor,&content).acts.iter().any(|act|matches!(act,Act::Propose {to:PlayerId(1),proposal:Proposal::PartyInvite,..})));
    }

    /// Two people here, equally known and equally liked, a method that invites one of them to a party,
    /// and the answers the first has given the person deciding.
    fn invitation_between_two(first_answers: Answers) -> (Observation, Content) {
        let mut content = pack();
        // The values the pack ships with.
        (content.tuning.answer_prior, content.tuning.approach_floor, content.tuning.expect_weight) = (2, 200, 200);
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.verbs[1].resolver = "propose".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("party-candidates".into()), argument: Some("party-invite".into()), until: None }, StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None }];
        let mut actor = view();
        for id in 1..3 {
            actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(id), level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
            actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:if id==1 {first_answers} else {Answers::default()},fights:0,player:PlayerId(id),trust:0,affinity:0,respect:0,familiarity:Permille::new(100),friend:false,memories:Vec::new(),seen:None,dead:false,occupation:None});
        }
        actor.mind = review(&actor, &content);
        (actor, content)
    }
    /// Whom the person invites under this pack, their plan taken up afresh under it.
    fn invited(actor: &Observation, content: &Content) -> Vec<PlayerId> {
        let mut actor = actor.clone();
        actor.mind.intention = None;
        actor.mind = review(&actor, content);
        decide(&actor, content).acts.iter().filter_map(|act| match act { Act::Propose { to, proposal: Proposal::PartyInvite, .. } => Some(*to), _ => None }).collect()
    }
    fn refused_by_the_first(times: u16) -> Answers {
        let mut answers = Answers::default();
        answers.social.refused = times;
        answers
    }

    #[test]
    fn after_refusals_of_one_class_the_proposer_approaches_someone_else_and_with_no_weight_does_not() {
        let (actor, mut content) = invitation_between_two(refused_by_the_first(4));
        // Equal otherwise, the one who has said no four times is under the floor and the other is asked.
        assert_eq!(expected_answer(&subjective(&actor, &mut content), &content, PlayerId(1), ProposalClass::Social), Some(166));
        assert_eq!(invited(&actor, &content), vec![PlayerId(2)]);
        let meet = Proposal::Meet { at: actor.me.location, window: window(&subjective(&actor, &mut content), &content) };
        assert!(can_propose(&subjective(&actor, &mut content), &content, PlayerId(1), &meet), "another class is not held against them");
        // With the expected answer off, nothing tells them apart and the lower ID is asked, as before any answer.
        content.tuning.expect_weight = 0;
        content.tuning.approach_floor = 0;
        assert_eq!(invited(&actor, &content), vec![PlayerId(1)]);
    }

    #[test]
    fn a_weaker_expectation_that_is_above_the_floor_only_moves_the_ranking_and_the_weight_zero_takes_it_back() {
        // One refusal in three: 500 * 2 / 3 = 333 per mille, over the floor, under an even chance.
        let (actor, mut content) = invitation_between_two(refused_by_the_first(1));
        assert_eq!(invited(&actor, &content), vec![PlayerId(2)], "the ranking prefers the one expected to say yes");
        content.tuning.expect_weight = 0;
        assert_eq!(invited(&actor, &content), vec![PlayerId(1)]);
        content.tuning.expect_weight = 200;
        content.tuning.approach_floor = 400;
        assert!(!can_propose(&subjective(&actor, &mut content), &content, PlayerId(1), &Proposal::PartyInvite), "under the floor, they are not asked at all");
    }

    #[test]
    fn with_no_answers_on_record_every_decision_equals_the_one_made_with_the_switches_off() {
        let (actor, mut content) = invitation_between_two(Answers::default());
        let on = invited(&actor, &content);
        assert_eq!(on, vec![PlayerId(1)], "the fixture does propose");
        content.tuning.expect_weight = 0;
        content.tuning.approach_floor = 0;
        assert_eq!(on, invited(&actor, &content));
        // A person who has only ever been accepted is not expected to refuse, and is ranked at least as high.
        let mut accepted = Answers::default();
        accepted.social.accepted = 3;
        let (actor, content) = invitation_between_two(accepted);
        assert_eq!(invited(&actor, &content), vec![PlayerId(1)]);
    }

    #[test]
    fn a_friend_invitation_does_not_substitute_an_unrelated_stranger() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.verbs[1].resolver = "propose".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("friend-to-accompany".into()), argument: Some("party-invite".into()), until: None }];
        let mut actor = view();
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(1), level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.is_none());
        content.methods[0].steps[0].selector = Some("party-candidates".into());
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.is_some());
    }

    #[test]
    fn commissions_cannot_pledge_the_same_unique_weapon_to_different_smiths() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "ore".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        let mut actor = view();
        actor.me.inventory.push(InventoryEntry { item: None, kind: ItemKindId(0), qty: 12, plus: 0, durability: 0, grade: 0 });
        let proposal = Proposal::Commission { recipe: RecipeId(0), item: Some(ItemId(0)), materials: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 4 }] }, payment: Bundle { goods: vec![Good::Col { amount: 20 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) };
        let planned = Act::Propose { to: PlayerId(1), proposal: proposal.clone(), via: None };
        let duplicate = Act::Propose { to: PlayerId(2), proposal: proposal.clone(), via: Some(StoryletId(0)) };
        assert!(!offer_respects_resources(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &duplicate, &[planned]));
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: (actor.me.id), recipient: PlayerId(1), proposal: proposal.clone(), state: CommitmentState::Proposed, obligations: vec![], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        assert!(!can_propose(&subjective(&actor,&mut content), &content, PlayerId(2), &proposal));
    }

    #[test]
    fn a_pending_commission_return_preserves_payment_before_replacement_shopping() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25, weapon_type: None, armor_slot: None });
        content.items.push(ItemKindDef { id: ItemKindId(1), name: "potion".into(), kind: ItemKind::Consumable, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 100, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        let mut actor = view();
        actor.me.col = 100;
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: ItemKindId(0), buy_price: 100, sell_price: 25 }], buyback: vec![], services: vec![] });
        let customer = actor.me.id;
        let smith = PlayerId(1);
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: customer, recipient: smith, proposal: Proposal::Commission { recipe: RecipeId(0), item: Some(ItemId(0)), materials: Bundle { goods: vec![] }, payment: Bundle { goods: vec![Good::Col { amount: 20 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Return { item: ItemId(0) }, state: ObligationState::Pending }, ObligationStatus { player: customer, duty: ObligationDuty::Give { goods: Bundle { goods: vec![Good::Col { amount: 20 }] } }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        let waiting = decide(&actor, &content);
        assert!(!waiting.acts.iter().any(|act| matches!(act, Act::Buy { .. })));
        assert_eq!(waiting.action, Action::Wait { minutes: 360 });
        actor.commitments[0].obligations[0].state = ObligationState::Cancelled;
        actor.here.vendors[0].stock[0].buy_price = 80;
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        actor.here.vendors[0].stock[0].buy_price = 100;
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Buy { .. })));
        actor.commitments[0].state = CommitmentState::Broken;
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
    }

    #[test]
    fn every_formed_raid_member_can_plan_the_known_boss_without_another_signup() {
        let mut content = pack();
        content.goals[0].name = "clear-boss".into();
        content.goals[0].complete = "boss-defeated".into();
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:0,raid_min_size:0 });
        content.verbs.push(VerbDef { id: VerbId(2), name: "fight-boss".into(), kind: VerbKind::Action, resolver: "fight-boss".into(), describe: "Fight".into(), min_minutes: 1, max_minutes: 180, fatigue_per_hour: 200, learns: vec![], chronicles: vec![] });
        content.considerations.push(ConsiderationDef {says: String::new(),  id: ConsiderationId(2), name: "formed-raid-member".into(), input: "formed-raid-member".into(), argument: None, curve: CurveId(0), weight: 0 });
        content.methods[0].name = "continue-formed-raid".into();
        content.methods[0].considerations = vec![WeightedConsideration { consideration: ConsiderationId(2), gate: true }];
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("own-raid-boss-room".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.me.level = 8;
        let leader = actor.me.id;
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(0), leader, members: (0..6).map(PlayerId).collect(), next_action: None });
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        let travel = decide(&actor, &content);
        assert_eq!(travel.action, Action::Travel { to: LocationId(2) });
        assert!(!travel.acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::RaidSignup { .. }, .. } | Act::AnnounceRaid { .. })));
        actor.time.minute_of_day += 30;
        actor.me.location = LocationId(2);
        actor.here.location = actor.me.location;
        actor.last_outcome = Some(ActionOutcome { action: travel.action, minutes: 30, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::FightBoss);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, started);
        assert_eq!(action_minutes(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &Action::FightBoss), 180);
        let mut follower = view();
        follower.me.level = 8;
        follower.me.raid = actor.me.raid.clone();
        follower.me.raid.as_mut().unwrap().leader = PlayerId(1);
        follower.me.raid.as_mut().unwrap().next_action = Some(Action::Travel { to: LocationId(2) });
        follower.mind = actor.mind.clone();
        follower.mind.intention = None;
        follower.mind = review(&follower, &content);
        assert_eq!(follower.mind.intention.as_ref().unwrap().method, MethodId(0));
        let following = decide(&follower, &content);
        assert!(!following.acts.contains(&Act::LeaveParty));
        assert!(matches!(following.action, Action::Wait { .. }));
        let mut outside = follower.clone();
        outside.me.raid = None;
        outside.mind.intention = None;
        assert_eq!(input(&Deliberation::new(&subjective(&outside,&mut content), &content), &content, Input::FormedRaidMember, None), 0);
        assert!(!trace(&outside, &content).methods[0].allowed);
        let mut unknown_route = follower.clone();
        unknown_route.here.routes.clear();
        let mut known_room = zone_belief(2, 1);
        known_room.fact.kind = FactKindId(0);
        unknown_route.beliefs.push(known_room);
        unknown_route.mind.intention = None;
        assert!(!trace(&unknown_route, &content).methods[0].allowed);

        let mut stronger_content = content.clone();
        stronger_content.goals.push(GoalDef { id: GoalKindId(1), name: "upgrade-weapon".into(), complete: "ongoing".into(), abandon_after_failures: 3, abandon_if: vec![], methods: vec![MethodId(1)] });
        stronger_content.careers[0].goals.push((GoalKindId(1), 1500));
        stronger_content.methods.push(MethodDef {says: String::new(),  id: MethodId(1), name: "gather-materials".into(), goal: GoalKindId(1), min_minutes: 60, considerations: vec![], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("best-hunting-zone".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }] });
        let mut stronger = follower;
        stronger.beliefs[0].value = 9;
        stronger.time.day = 1;
        stronger.mind = review(&stronger, &stronger_content);
        assert_eq!(stronger.mind.intention.as_ref().unwrap().method, MethodId(1));
        assert!(decide(&stronger, &stronger_content).acts.contains(&Act::LeaveParty));
        actor.me.hp = 1;
        assert_ne!(decide(&actor, &content).action, Action::FightBoss);
        actor.me.hp = actor.me.hp_max;
        actor.me.location = LocationId(0);
        actor.here.location = actor.me.location;
        actor.here.routes.clear();
        actor.beliefs.clear();
        let mut unprepared = actor.clone();
        unprepared.mind.intention = None;
        assert!(!trace(&unprepared, &content).methods.iter().any(|candidate| candidate.allowed));
    }

    #[test]
    fn a_raider_called_to_another_muster_on_the_same_boss_stays_and_withdraws_that_signup() {
        let mut content = pack();
        content.goals[0].name = "clear-boss".into();
        content.goals[0].complete = "boss-defeated".into();
        for (id, location) in [(0, 2), (1, 1)] {
            content.bosses.push(BossDef { id: BossId(id), name: format!("boss {id}"), location: LocationId(location), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:0,raid_min_size:0 });
        }
        content.verbs.push(VerbDef { id: VerbId(2), name: "fight-boss".into(), kind: VerbKind::Action, resolver: "fight-boss".into(), describe: "Fight".into(), min_minutes: 1, max_minutes: 180, fatigue_per_hour: 200, learns: vec![], chronicles: vec![] });
        content.considerations.push(ConsiderationDef {says: String::new(),  id: ConsiderationId(2), name: "formed-raid-member".into(), input: "formed-raid-member".into(), argument: None, curve: CurveId(0), weight: 0 });
        content.methods[0].name = "continue-formed-raid".into();
        content.methods[0].considerations = vec![WeightedConsideration { consideration: ConsiderationId(2), gate: true }];
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("own-raid-boss-room".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None }];
        let mut follower = view();
        follower.me.level = 8;
        follower.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(0), leader: PlayerId(1), members: (0..6).map(PlayerId).collect(), next_action: Some(Action::Travel { to: LocationId(2) }) });
        follower.mind = review(&follower, &content);
        let soon = SimTime(follower.time.day * MINUTES_PER_DAY + follower.time.minute_of_day - T0_MINUTE_OF_DAY + 20);
        let signup = |boss| CommitmentStatus { id: CommitmentId(3), proposer: PlayerId(4), recipient: PlayerId(4), proposal: Proposal::RaidSignup { boss: BossId(boss) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: follower.me.id, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(Window { start: soon, end: SimTime(soon.0 + 300) }), location: Some(LocationId(1)) };
        let mut elsewhere = follower.clone();
        elsewhere.commitments.push(signup(1));
        assert!(decide(&elsewhere, &content).acts.contains(&Act::LeaveParty), "a promise to another boss's muster still takes a follower away");
        let mut same_boss = follower.clone();
        same_boss.commitments.push(signup(0));
        let staying = decide(&same_boss, &content);
        assert!(!staying.acts.contains(&Act::LeaveParty));
        assert!(staying.acts.contains(&Act::Withdraw { commitment: CommitmentId(3) }));
        assert!(matches!(staying.action, Action::Wait { .. }));
        let mut leader_busy = follower.clone();
        leader_busy.me.raid.as_mut().unwrap().next_action = Some(Action::Rest { hours: 1 });
        let waiting = decide(&leader_busy, &content);
        assert!(!waiting.acts.contains(&Act::LeaveParty), "a raider whose own next step is the raid's waits out the leader's errand");
        assert!(matches!(waiting.action, Action::Wait { .. }));
    }

    #[test]
    fn a_kept_signup_that_did_not_form_a_raid_fails_before_the_boss_trip() {
        for organizing in [true, false] {
            let (content, mut actor) = raid_planning_fixture();
            actor.mind = review(&actor, &content);
            let participant = actor.me.id;
            let organizer = if organizing { participant } else { actor.here.players[0].player };
            actor.commitments.push(CommitmentStatus { id: CommitmentId(7), proposer: organizer, recipient: organizer, proposal: Proposal::RaidSignup { boss: BossId(0) }, state: CommitmentState::Kept,
                obligations: vec![ObligationStatus { player: participant, duty: ObligationDuty::Attend, state: ObligationState::Kept }], offered_items: vec![], window: Some(Window { start: SimTime(60), end: SimTime(120) }), location: Some(actor.me.location) });
            let intention = actor.mind.intention.as_mut().unwrap();
            intention.steps = [BoundStep::Attend { commitment: CommitmentId(7) }, BoundStep::Action(Action::Travel { to: LocationId(2) }), BoundStep::Action(Action::FightBoss)].into();
            intention.step = 0;
            actor.time.minute_of_day += 120;
            actor.last_outcome = Some(ActionOutcome { action: Action::Wait { minutes: 120 }, minutes: 120, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
            let (mind, cause) = review_with_cause(&actor, &content);
            assert_eq!(cause, ReviewCause::Failure);
            assert_eq!(mind.goals[0].failures, 1);
            assert!(goal_reasons(&actor, &content, &actor.mind.goals[0]).iter().any(|reason| reason.reference == ReasonRef::Commitment(CommitmentId(7))));
            let mut replanned = actor.clone();
            replanned.mind = mind;
            assert!(!matches!(decide(&replanned, &content).action, Action::FightBoss | Action::Travel { to: LocationId(2) }));
            actor.mind.intention.as_mut().unwrap().step = 1;
            assert_eq!(review_with_cause(&actor, &content).1, ReviewCause::Failure);
            actor.mind.intention.as_mut().unwrap().step = 2;
            assert_eq!(review_with_cause(&actor, &content).1, ReviewCause::Failure);
            actor.mind.intention.as_mut().unwrap().step = 0;
            // Absentees can make the aggregate commitment Broken despite enough
            // actual attendees forming a raid. Own membership proves the purpose.
            actor.commitments[0].state = CommitmentState::Broken;
            actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(0), leader: (actor.me.id), members: (0..6).map(PlayerId).collect(), next_action: None });
            let (formed, cause) = review_with_cause(&actor, &content);
            assert_ne!(cause, ReviewCause::Failure);
            assert_eq!(formed.goals[0].failures, 0);
            actor.mind = formed;
            assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });
        }
    }

    #[test]
    fn a_reachable_trusted_meeting_is_joined_instead_of_creating_a_competing_announcement() {
        let (mut content, mut actor) = raid_planning_fixture();
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method, MethodId(1));
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::Propose { to: PlayerId(1), proposal: Proposal::RaidSignup { boss: BossId(0) }, via: None }));
        assert!(!turn.acts.iter().any(|act| matches!(act, Act::AnnounceRaid { .. })));
        let goal = actor.mind.goals[0].clone();
        actor.time.minute_of_day += 120;
        assert!(bind_step(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &goal, &content.methods[0].steps[0], &runtime_step(&content.methods[0].steps[0]), 0).is_some());
        actor.time.minute_of_day -= 120;
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: actor.here.players[0].player, trust: -1, affinity: 0, respect: 0, familiarity: Permille::ZERO, friend: false, memories: vec![], seen: None, dead: false, occupation: None });
        assert!(bind_step(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &goal, &content.methods[0].steps[0], &runtime_step(&content.methods[0].steps[0]), 0).is_some());
        actor.relationships[0].trust = 0;
        actor.here.players.clear();
        assert!(bind_step(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &goal, &content.methods[0].steps[0], &runtime_step(&content.methods[0].steps[0]), 0).is_none(),"a known reachable meeting still takes priority before its caller is contacted");
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: actor.relationships[0].player, level: 8, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.beliefs.iter_mut().find(|belief| belief.fact.kind == FactKindId(4)).unwrap().value = 1;
        actor.beliefs.iter_mut().find(|belief| belief.fact.kind == FactKindId(3)).unwrap().value = 10;
        assert!(bind_step(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &goal, &content.methods[0].steps[0], &runtime_step(&content.methods[0].steps[0]), 0).is_some());
    }

    #[test]
    fn accepted_raid_membership_advances_the_shared_signup_and_reuses_an_organizers_live_window() {
        let (mut content, mut actor) = raid_planning_fixture();
        actor.mind = review(&actor, &content);
        let organizer = actor.here.players[0].player;
        let participant = actor.me.id;
        let deadline = Window { start: SimTime(120), end: SimTime(360) };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(4), proposer: organizer, recipient: organizer, proposal: Proposal::RaidSignup { boss: BossId(0) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: organizer, duty: ObligationDuty::Attend, state: ObligationState::Pending }, ObligationStatus { player: participant, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(deadline.clone()), location: Some(actor.me.location) });
        let mut intention = actor.mind.intention.clone().unwrap();
        intention.steps = [BoundStep::Act(Act::Propose { to: organizer, proposal: Proposal::RaidSignup { boss: BossId(0) }, via: None }), BoundStep::Attend { commitment: CommitmentId(4) }].into();
        actor.mind.intention = Some(intention.clone());
        assert!(planned_episode_succeeded(&subjective(&actor,&mut content), &intention));
        assert!(!can_propose(&subjective(&actor,&mut content), &content, organizer, &Proposal::RaidSignup { boss: BossId(0) }));
        advance(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &mut intention);
        assert_eq!(intention.step, 1);
        actor.mind.intention = Some(intention);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::RaidSignup { .. }, .. })));
        actor.commitments[0].proposer = participant;
        actor.commitments[0].recipient = participant;
        actor.commitments[0].obligations.remove(0);
        let goal = &actor.mind.goals[0];
        let rebound = bind_step(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, goal, &content.methods[0].steps[0], &runtime_step(&content.methods[0].steps[0]), 0).unwrap();
        assert!(matches!(&rebound[0], BoundStep::Act(Act::AnnounceRaid { window, .. }) if *window == deadline));
    }

    #[test]
    fn organizing_attendance_waits_for_its_exact_announcement_not_an_unrelated_invite() {
        let (mut content, mut actor) = raid_planning_fixture();
        actor.beliefs.retain(|belief| belief.fact.kind.0 < 3);
        actor.here.players.clear();
        content.verbs.push(VerbDef { id: VerbId(4), name: "fight-boss".into(), kind: VerbKind::Action, resolver: "fight-boss".into(), describe: "Fight".into(), min_minutes: 1, max_minutes: 180, fatigue_per_hour: 200, learns: vec![], chronicles: vec![] });
        content.methods[0].steps.extend([
            StepDef { operator: StepOperator::Attend, selector: Some("raid-meeting".into()), argument: None, until: None },
            StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("boss-room".into()), argument: None, until: None },
            StepDef { operator: StepOperator::Verb(VerbId(4)), selector: None, argument: None, until: None },
        ]);
        actor.mind = review(&actor, &content);
        let BoundStep::Act(Act::AnnounceRaid { boss, at, window }) = &actor.mind.intention.as_ref().unwrap().steps[0] else { panic!("organizer announces before attending"); };
        let (boss, at, announced_window) = (*boss, *at, window.clone());
        let organizer = actor.me.id;
        actor.commitments.push(CommitmentStatus { id: CommitmentId(3), proposer: PlayerId(1), recipient: organizer, proposal: Proposal::PartyInvite, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: organizer, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(Window { start: SimTime::ZERO, end: SimTime(180) }), location: Some(actor.me.location) });
        let without_announcement = actor.clone();
        actor.commitments.push(CommitmentStatus { id: CommitmentId(7), proposer: organizer, recipient: organizer, proposal: Proposal::RaidSignup { boss }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: organizer, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(announced_window.clone()), location: Some(at) });
        actor.time.minute_of_day += 120;
        actor.last_outcome = Some(ActionOutcome { action: Action::Wait { minutes: 120 }, minutes: 120, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 240 });
        assert!(matches!(actor.mind.intention.as_ref().unwrap().steps[1], BoundStep::Attend { commitment: CommitmentId(7) }));
        actor.time.minute_of_day += 120;
        actor.commitments[0].state = CommitmentState::Kept;
        actor.commitments[0].obligations[0].state = ObligationState::Kept;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 120 });

        actor.time.minute_of_day += 480;
        actor.commitments[1].state = CommitmentState::Kept;
        actor.commitments[1].obligations[0].state = ObligationState::Kept;
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: (boss), leader: organizer, members: (0..6).map(PlayerId).collect(), next_action: None });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });

        let mut absent = without_announcement;
        let attend = content.methods[0].steps[1].clone();
        assert!(bind_step(&Deliberation::new(&subjective(&absent,&mut content), &content), &content, &absent.mind.goals[0], &attend, &runtime_step(&attend), 0).is_none());
        let generic = StepDef { selector: None, ..attend.clone() };
        assert!(matches!(bind_step(&Deliberation::new(&subjective(&absent,&mut content), &content), &content, &absent.mind.goals[0], &generic, &runtime_step(&generic), 0).unwrap()[0], BoundStep::Attend { commitment: CommitmentId(3) }));
        absent.time.minute_of_day += 120;
        absent.last_outcome = actor.last_outcome.clone();
        absent.mind = review(&absent, &content);
        assert!(matches!(absent.mind.intention.as_ref().unwrap().steps[1], BoundStep::Pending { step: 1, .. }));
        assert!(!matches!(decide(&absent, &content).action, Action::Travel { to: LocationId(2) } | Action::FightBoss));
        absent.time.minute_of_day += 240;
        absent.commitments[0].state = CommitmentState::Kept;
        absent.commitments[0].obligations[0].state = ObligationState::Kept;
        let (replanned, cause) = review_with_cause(&absent, &content);
        assert_eq!(cause, ReviewCause::Failure);
        assert_eq!(replanned.goals[0].failures, 1);
        absent.mind = replanned;
        assert!(!matches!(decide(&absent, &content).action, Action::Travel { to: LocationId(2) } | Action::FightBoss));
    }

    #[test]
    fn a_new_raid_call_is_told_to_local_recruits_before_its_first_wait() {
        let (mut content,mut actor)=raid_planning_fixture();
        content.tuning.raid_notice_minutes=360;actor.beliefs.retain(|belief|belief.fact.kind.0<3);
        actor.mind=review(&actor,&content);let turn=decide(&actor,&content);
        let announcement=turn.acts.iter().position(|act|matches!(act,Act::AnnounceRaid {..})).expect("the caller opens the meeting");
        let told=turn.acts.iter().position(|act|matches!(act,Act::Tell {to:PlayerId(1),..})).expect("nearby recruits hear the call before the caller waits");
        assert!(announcement<told);assert!(actor.commitments.is_empty());
        let Act::AnnounceRaid {boss,..}=&turn.acts[announcement] else {unreachable!()};
        let Act::Tell {facts,..}=&turn.acts[told] else {unreachable!()};
        assert!(facts.iter().all(|assertion|assertion.value.is_none()));
        assert!(facts.iter().any(|assertion|assertion.fact==FactRef {kind:FactKindId(3),a:u32::from(boss.0),b:actor.me.id.0}));
        assert!(facts.iter().any(|assertion|assertion.fact==FactRef {kind:FactKindId(4),a:u32::from(boss.0),b:actor.me.id.0}));
        for id in 2..40 {actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,asked_turnback:false,nerve_band:0,group:None,hurt:Default::default(),player:PlayerId(id),level:8,weapon:None,party:None,raid:None,missing_parts:Vec::new()});}
        actor.inbox.push(InboxMessage {id:MessageId(0),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::Friend),via:None,appeal:0});
        let crowded=decide(&actor,&content);assert_eq!(crowded.acts.len(),MAX_ACTS_PER_TURN);
        let reply=crowded.acts.iter().position(|act|matches!(act,Act::Reply {message:MessageId(0),..})).expect("the reply retains its turn budget");
        let first_tell=crowded.acts.iter().position(|act|matches!(act,Act::Tell {..})).unwrap();assert!(reply<first_tell);
    }

    #[test]
    fn a_planned_raid_announcement_reserves_its_slot_and_prevents_another_offer() {
        let (mut content, mut actor) = raid_planning_fixture();
        content.tuning.raid_notice_minutes = 360;
        actor.beliefs.retain(|belief| belief.fact.kind.0 < 3);
        actor.here.players.clear();
        content.storylets.push(StoryletDef { id: StoryletId(0), name: "announce-meeting".into(), roles: vec![], requires: vec![], considerations: vec![], verb: None, offer: Some(OfferKind::AnnounceRaid), window_minutes: 60, quantity: 0, price_multiplier: 1000, base_price: 0, weight: 100, cooldown_minutes: 0, present: "announce-meeting".into() });
        let offer = Act::AnnounceRaid { boss: BossId(0), at: actor.me.location, window: Window { start: now(&subjective(&actor,&mut content)).plus_minutes(720), end: now(&subjective(&actor,&mut content)).plus_minutes(780) } };
        actor.opportunities.push(Opportunity { storylet: StoryletId(0), description: "announce meeting".into(), cast: vec![], act: offer.clone() });
        actor.mind = review(&actor, &content);
        let turn = decide(&actor, &content);
        assert_eq!(turn.acts.iter().filter(|act| matches!(act, Act::AnnounceRaid { .. })).count(), 1);
        assert!(turn.acts.iter().any(|act| matches!(act, Act::AnnounceRaid { window, .. } if window.start == now(&subjective(&actor,&mut content)).plus_minutes(360))));
        assert!(!turn.acts.contains(&offer));
        let selected = turn.acts.iter().find(|act| matches!(act, Act::AnnounceRaid { .. })).unwrap().clone();
        let mut another_boss = content.bosses[0].clone();
        another_boss.id = BossId(1);
        another_boss.name = "another-boss".into();
        content.bosses.push(another_boss);
        let other_meeting = Act::AnnounceRaid { boss: BossId(1), at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) };
        assert!(!offer_respects_resources(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &other_meeting, std::slice::from_ref(&selected)));

        for id in 0..8 {
            actor.commitments.push(CommitmentStatus { id: CommitmentId(id), proposer: (actor.me.id), recipient: PlayerId(id + 100), proposal: Proposal::Friend, state: CommitmentState::Accepted, obligations: vec![], offered_items: vec![], window: None, location: Some(actor.me.location) });
        }
        assert!(!can_announce_raid(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, BossId(0)));
        actor.mind.intention = None;
        actor.mind = review(&actor, &content);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::AnnounceRaid { .. })));
        actor.commitments.pop();
        assert!(can_announce_raid(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, BossId(0)));
        let proposal = Act::Propose { to: PlayerId(2), proposal: Proposal::Friend, via: None };
        assert!(!offer_respects_resources(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &offer, std::slice::from_ref(&proposal)));
        assert!(!offer_respects_resources(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &proposal, &[selected]));
    }

    #[test]
    fn exploration_horizon_reaches_a_meeting_later_in_a_dungeon_than_in_a_field() {
        let mut content=pack();content.tuning.explore_minutes=120;content.tuning.dungeon_explore_minutes=60;
        let mut actor=view();actor.me.location=LocationId(1);actor.here.location=actor.me.location;
        actor.mind=review(&actor,&content);
        actor.mind.intention.as_mut().unwrap().steps=[BoundStep::Action(Action::Explore)].into();
        actor.mind.intention.as_mut().unwrap().step=0;
        let start=now(&subjective(&actor,&mut content)).plus_minutes(90);
        let window=Window {start,end:start.plus_minutes(60)};
        let commitment=CommitmentStatus {id:CommitmentId(0),proposer:PlayerId(1),recipient:actor.me.id,proposal:Proposal::Meet {at:actor.me.location,window:window.clone()},state:CommitmentState::Accepted,obligations:Vec::new(),offered_items:Vec::new(),window:Some(window),location:Some(actor.me.location)};
        let due=|actor:&Observation,content:&mut Content|obligation_score(&Deliberation::new(&subjective(actor,content),content),content,&commitment,0).due;
        assert!(due(&actor,&mut content),"a two-hour field search would overlap the meeting");
        content.locations[1].kind=LocationKind::Labyrinth;
        assert!(!due(&actor,&mut content),"a one-hour dungeon search leaves time before the meeting");
    }

    #[test]
    fn a_muster_is_not_weighed_against_the_plan_that_called_it_and_is_told_with_the_ways_into_its_place() {
        let mut content = pack();
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:8,raid_min_size:0 });
        for (id, name, value) in [(3, "raid-meeting", FactType::Time), (4, "raid-meeting-location", FactType::Location)] {
            content.facts.push(FactKindDef { id: FactKindId(id), name: name.into(), args: vec![FactType::Boss, FactType::Player], value, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        }
        let mut actor = view();
        actor.me.level = 8;
        actor.mind = review(&actor, &content);
        let (organizer, at) = (actor.me.id, actor.me.location);
        let window = Window { start: SimTime(60), end: SimTime(360) };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: organizer, recipient: organizer, proposal: Proposal::RaidSignup { boss: BossId(0) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: organizer, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(window.clone()), location: Some(at) });
        // A plan worth far more than any promise, which has nothing to do with the muster.
        let utility = 50_000;
        actor.mind.intention.as_mut().unwrap().utility = utility;
        actor.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::Wait { minutes: 60 })].into();
        let weighed = |actor: &Observation, content: &mut Content| {let commitment = actor.commitments[0].clone();obligation_score(&Deliberation::new(&subjective(actor, content), content), content, &commitment, utility)};
        let unrelated = weighed(&actor, &mut content);
        assert!(unrelated.due && unrelated.keep < unrelated.alternative, "an unrelated plan worth more is preferred to the promise");
        // The same plan, when it is the one that called the muster, when it answered the call, and when it goes on to attend.
        for step in [BoundStep::Act(Act::AnnounceRaid { boss: BossId(0), at, window: window.clone() }), BoundStep::Attend { commitment: CommitmentId(0) }] {
            actor.mind.intention.as_mut().unwrap().steps = [step, BoundStep::Action(Action::Wait { minutes: 60 })].into();
            let own = weighed(&actor, &mut content);
            assert_eq!((own.alternative, own.keep >= own.alternative), (0, true));
        }
        // What the caller says of the muster: when, whose, where the boss is, and the ways into the place it gathers, the shortest first.
        let place = u32::from(at.0);
        let facts = [FactRef { kind: FactKindId(3), a: 0, b: organizer.0 }, FactRef { kind: FactKindId(4), a: 0, b: organizer.0 }, FactRef { kind: FactKindId(0), a: 2, b: 0 }];
        for (fact, value) in facts.iter().cloned().zip([60, i32::from(at.0), 1]) {actor.beliefs.push(BeliefStatus { fact, value, ..zone_belief(0, 0) });}
        let ways = [(FactRef { kind: FactKindId(2), a: 9, b: place }, 40), (FactRef { kind: FactKindId(2), a: place, b: 8 }, 15), (FactRef { kind: FactKindId(2), a: 8, b: 9 }, 5)];
        for (fact, value) in ways.iter().cloned() {actor.beliefs.push(BeliefStatus { fact, value, ..zone_belief(0, 0) });}
        let told = crate::agent::actions::raid_recruitment_facts(&subjective(&actor, &mut content), &content).expect("a live call of their own");
        assert_eq!(told, [&facts[..], &[ways[1].0.clone(), ways[0].0.clone()]].concat(), "the way that does not touch the place is not part of the call");
    }

    #[test]
    fn explicit_raid_recruitment_reaches_local_peers_with_only_the_matching_held_meeting() {
        let mut content = pack();
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:8,raid_min_size:0 });
        for (id, name, value) in [(3, "raid-meeting", FactType::Time), (4, "raid-meeting-location", FactType::Location)] {
            content.facts.push(FactKindDef { id: FactKindId(id), name: name.into(), args: vec![FactType::Boss, FactType::Player], value, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        }
        let mut actor = view();
        actor.me.level = 8;
        actor.mind = review(&actor, &content);
        actor.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::Wait { minutes: 60 })].into();
        content.verbs.push(VerbDef { id: VerbId(2), name: "tell".into(), kind: VerbKind::Act, resolver: "tell".into(), describe: "Tell".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(2)), selector: Some("service-customers".into()), argument: Some("raid-meeting".into()), until: None }];
        let organizer = actor.me.id;
        let deadline = Window { start: SimTime(60), end: SimTime(360) };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: organizer, recipient: organizer, proposal: Proposal::RaidSignup { boss: BossId(0) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: organizer, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(deadline), location: Some(actor.me.location) });
        let facts = [FactRef { kind: FactKindId(3), a: 0, b: 0 }, FactRef { kind: FactKindId(4), a: 0, b: 0 }, FactRef { kind: FactKindId(0), a: 2, b: 0 }];
        for (fact, value) in facts.iter().cloned().zip([60, 0, 1]) {
            actor.beliefs.push(BeliefStatus { fact, value, ..zone_belief(0, 0) });
        }
        for id in (1..=8).rev() {
            actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(id), level: if id <= 6 { 8 } else { 1 }, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        }
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: actor.here.players[0].player, affinity: 100, trust: 100, respect: 0, familiarity: Permille::ONE, friend: true, memories: vec![], seen: None, dead: false, occupation: None });
        let turn = decide(&actor, &content);
        let recipients: Vec<_> = turn.acts.iter().filter_map(|act| if let Act::Tell { to, facts: assertions, incidents:_,via: None } = act {
            assert_eq!(assertions.iter().map(|assertion| assertion.fact.clone()).collect::<Vec<_>>(), facts);
            assert!(assertions.iter().all(|assertion| assertion.value.is_none()));
            Some(*to)
        } else { None }).collect();
        assert_eq!(recipients, vec![PlayerId(1), PlayerId(2), PlayerId(3), PlayerId(4), PlayerId(5), PlayerId(6), PlayerId(8)]);
        let goal = &actor.mind.goals[0];
        let bound = bind_step(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, goal, &content.methods[0].steps[0], &runtime_step(&content.methods[0].steps[0]), 0).unwrap();
        assert!(matches!(&bound[0], BoundStep::Act(Act::Tell { to: PlayerId(1), facts: assertions, .. }) if assertions.len()==3));
        let announcement = Act::AnnounceRaid { boss: BossId(0), at: actor.me.location, window: actor.commitments[0].window.clone().unwrap() };
        actor.mind.intention.as_mut().unwrap().steps.insert(0, BoundStep::Act(announcement));
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::AnnounceRaid { .. })));
        let mut advanced = actor.mind.intention.clone().unwrap();
        advance(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &mut advanced);
        assert_eq!(advanced.step, 1);
        assert_eq!(advanced.started, actor.mind.intention.as_ref().unwrap().started);
        actor.mind.intention = Some(advanced);
        let one_tell = turn.acts.iter().find(|act| matches!(act, Act::Tell { .. })).unwrap().clone();
        let repeated = finish_decision(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, vec![one_tell], Action::Wait { minutes: 60 }, false, true).0;
        assert_eq!(repeated.acts.len(), 7);
        for id in 10..50 {
            actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(id), level: 8, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        }
        actor.inbox.push(InboxMessage { id: MessageId(0), from: actor.here.players[0].player, time: now(&subjective(&actor,&mut content)), content: MessageContent::Proposal(Proposal::Friend), via: None, appeal: 0 });
        let bounded = finish_decision(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, vec![], Action::Wait { minutes: 60 }, false, true).0;
        assert_eq!(bounded.acts.len(), MAX_ACTS_PER_TURN);
        assert!(matches!(bounded.acts[0], Act::Reply { message: MessageId(0), .. }));
        assert_eq!(bounded.acts.iter().filter(|act| matches!(act, Act::Tell { .. })).count(), MAX_ACTS_PER_TURN-1);
        actor.inbox.clear();
        actor.beliefs.iter_mut().find(|belief| belief.fact.kind == FactKindId(4)).unwrap().value = 9;
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { .. })));
        actor.beliefs.iter_mut().find(|belief| belief.fact.kind == FactKindId(4)).unwrap().value = 0;
        actor.time.minute_of_day += 360;
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { .. })));
        actor.time.minute_of_day -= 360;
        actor.mind.intention = None;
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { .. })));
        actor.commitments[0].proposer = actor.here.players[0].player;
        actor.commitments[0].recipient = actor.here.players[0].player;
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { .. })));
    }

    #[test]
    fn attendance_waits_for_the_remaining_window_instead_of_polling_a_past_start() {
        let mut content = pack();
        let mut actor = view();
        let end = now(&subjective(&actor,&mut content)).plus_minutes(300);
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: (actor.me.id), recipient: PlayerId(1), proposal: Proposal::Meet { at: actor.me.location, window: Window { start: now(&subjective(&actor,&mut content)), end } }, state: CommitmentState::Active,
            obligations: vec![], offered_items: vec![], window: Some(Window { start: now(&subjective(&actor,&mut content)), end }), location: Some(actor.me.location) });
        actor.time.minute_of_day += 20;
        assert_eq!(attend(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, CommitmentId(0)), Some(Action::Wait { minutes: 280 }));
        actor.commitments[0].window.as_mut().unwrap().start = now(&subjective(&actor,&mut content)).plus_minutes(60);
        assert_eq!(attend(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, CommitmentId(0)), Some(Action::Wait { minutes: 60 }));
    }
}

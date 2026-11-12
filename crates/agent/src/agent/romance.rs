//! Adult relationship choices over public profiles and the person's own bond and evidence.
use super::*;

pub(super) fn shared(proposal:&Proposal)->bool {
    matches!(proposal, Proposal::Date {..}|Proposal::Marriage {..}|Proposal::Intimacy {..}|Proposal::Reconcile {..})
}

pub(super) fn minutes(content:&Content, proposal:&Proposal)->Option<u16> {
    let rules = &content.relationships;
    match proposal {
        Proposal::Date {..}=>Some(rules.date_minutes),
        Proposal::Marriage {..}=>Some(rules.wedding_minutes),
        Proposal::Intimacy {..}=>Some(rules.intimacy_minutes),
        Proposal::Reconcile {..}=>Some(rules.reconcile_minutes),
        _=>None,
    }
}

pub(super) fn cost(content:&Content, proposal:&Proposal)->u32 {
    match proposal { Proposal::Date {..}=>content.relationships.date_cost, Proposal::Marriage {..}=>content.relationships.wedding_cost, _=>0 }
}

fn spouse(view:&AgentView<'_>)->Option<PlayerId> {
    view.me.romance.marriage.as_ref().map(|bond|bond.other(view.me.id).expect("own marriage names the observer"))
}

fn compatible(view:&AgentView<'_>, partner:&PerceivedPlayer)->bool {
    view.me.alive && partner.player != view.me.id && view.me.sheet.age() >= 18 && partner.age >= 18
        && view.me.romance.preference.accepts(partner.gender) && !known_dead(view, partner.player)
}

// Attraction competes with the person's loyalty and the public promise they would
// breach. A poor bond can make that promise costly without revealing a hidden affair.
fn affair_willing(view:&AgentView<'_>, content:&Content, partner:&PerceivedPlayer)->bool {
    let rules = &content.relationships;
    let own = spouse(view).filter(|_|view.me.romance.marriage.as_ref().is_some_and(|bond|bond.exclusive));
    if own.is_none_or(|spouse|spouse == partner.player) && partner.spouse.is_none_or(|spouse|spouse == view.me.id) { return true; }
    let trust = own.and_then(|spouse|view.relationships.with(spouse)).map_or(0, |tie|i32::from(tie.trust));
    let deficit = if own.is_some() { (i32::from(rules.marriage_trust) - trust).max(0) } else { 0 };
    let attraction = trait_value(view, content, TraitName::Sociability) + trait_value(view, content, TraitName::Boldness) + deficit;
    let fidelity = mul_pm(i32::from(rules.faithfulness), Permille::new(trait_value(view, content, TraitName::Loyalty)));
    attraction - fidelity >= i32::from(rules.affair_interest)
}

// The same subjective eligibility gates are used for proposing and replying. The
// resolver separately checks actual availability and concurrent acceptances.
pub(super) fn proposal_allowed(view:&Deliberation, content:&Content, to:PlayerId, proposal:&Proposal)->bool {
    let Some(duration) = minutes(content, proposal) else { return true; };
    let Some(partner) = view.here.players.iter().find(|seen|seen.player == to) else { return false; };
    let (at, window) = match proposal {
        Proposal::Date {at,window}|Proposal::Marriage {at,window,..}|Proposal::Intimacy {at,window}|Proposal::Reconcile {at,window,..}=>(*at,window),
        _=>unreachable!("shared relationship proposal"),
    };
    if duration == 0 || !compatible(view, partner) || view.me.romance.episode.is_some()
        || at != view.me.location || !content.locations[at.index()].safe || window.end < now(view).plus_minutes(u32::from(duration))
        || window.start > window.end || view.me.party.is_some() || view.me.raid.is_some()
        || view.me.nerve.collapse_until.is_some() || view.me.nerve.wandering_until.is_some()
        || partner.raid.is_some() || partner.party.is_some() || partner.nerve_band >= 2
        || cost(content, proposal) > life::means(view, content).spare() { return false; }
    let Some(tie) = view.relationships.with(to).filter(|tie|!tie.dead) else { return false; };
    let rules = &content.relationships;
    if tie.familiarity.get() < rules.familiarity { return false; }
    match proposal {
        Proposal::Date {..}=>tie.affinity >= rules.date_affinity && affair_willing(view,content,partner)
            && !view.me.leisure.mourning_until.is_some_and(|until|view.time.day < until),
        Proposal::Marriage {..}=>spouse(view).is_none() && partner.spouse.is_none()
            && tie.affinity >= rules.marriage_affinity && tie.trust >= rules.marriage_trust
            && view.me.romance.courtships.iter().any(|courtship|courtship.partner == to && courtship.dates >= u16::from(rules.dates_before_marriage))
            && !view.me.leisure.mourning_until.is_some_and(|until|view.time.day < until),
        Proposal::Intimacy {..}=>tie.affinity >= rules.intimacy_affinity && affair_willing(view, content, partner),
        Proposal::Reconcile {incident,..}=>spouse(view) == Some(to) && view.me.romance.evidence.iter().any(|evidence|evidence.incident==Some(*incident) && (evidence.accused == to || evidence.accused == view.me.id) && evidence.confronted && evidence.answered && !evidence.forgiven),
        _=>unreachable!("shared relationship proposal"),
    }
}

fn company_score(view:&AgentView<'_>, content:&Content, to:PlayerId)->i32 {
    let tie = view.relationships.with(to);
    trait_value(view, content, TraitName::Sociability)
        + tie.map_or(0, |tie|i32::from(tie.affinity) + i32::from(tie.trust))
        + life::ease_urge(view, content, false)
}

pub(super) fn candidates(view:&Deliberation, content:&Content)->Vec<life::Candidate> {
    let rules = &content.relationships;
    if rules.date_minutes == 0 || !view.me.alive { return Vec::new(); }
    let mut offered = Vec::new();
    let own_spouse = spouse(view);
    let cooldown = u32::from(rules.cooldown_days) * MINUTES_PER_DAY;
    // A sourced accusation is a request for an answer. The person knows their own
    // participation, so honesty versus concealment is decided without world truth.
    for evidence in &view.me.romance.evidence {
        if evidence.accused != view.me.id || !evidence.confronted || evidence.answered { continue; }
        let (AffairSource::Disclosure {speaker,..}|AffairSource::Rumor {speaker,..}) = evidence.source else { continue; };
        if !view.here.players.iter().any(|seen|seen.player == speaker) { continue; }
        let participated = view.me.romance.evidence.iter().any(|own|own.accused == view.me.id && own.lover == evidence.lover && own.claim && matches!(own.source,AffairSource::Participant))
            || view.me.romance.marriage.as_ref().is_some_and(|bond|bond.other(view.me.id) != Some(evidence.lover)
                && view.me.romance.courtships.iter().any(|courtship|courtship.partner == evidence.lover && courtship.last_intimacy.is_some_and(|time|time >= bond.began)));
        let confess = participated && trait_value(view, content, TraitName::Loyalty) >= i32::from(rules.faithfulness);
        offered.push(life::Candidate {score:i32::from(content.tuning.obligation_base), acts:vec![Act::AnswerAccusation {to:speaker,lover:evidence.lover,confess}], action:None});
        break;
    }
    // Disclosure needs a held claim, someone to tell and time to reconsider it.
    // Participants who value their promise can volunteer the breach to their spouse;
    // other claims travel only through a trusted companion already standing here.
    if let Some(evidence) = view.me.romance.evidence.iter().filter(|evidence|!evidence.disclosed && evidence.claim
        && now(view) >= evidence.learned.plus_minutes(cooldown)).min_by_key(|evidence|(evidence.learned,evidence.accused,evidence.lover)) {
        let participant = matches!(evidence.source,AffairSource::Participant);
        let confidant = if participant && evidence.accused == view.me.id && trait_value(view,content,TraitName::Loyalty) >= i32::from(rules.faithfulness) {
            own_spouse.filter(|spouse|view.here.players.iter().any(|seen|seen.player == *spouse))
        } else if evidence.accused != view.me.id {
            view.relationships.iter().filter(|tie|tie.friend && tie.trust >= rules.marriage_trust && tie.affinity >= rules.date_affinity
                && tie.player != evidence.accused && tie.player != evidence.lover && view.here.players.iter().any(|seen|seen.player == tie.player))
                .min_by_key(|tie|(std::cmp::Reverse(tie.trust),tie.player)).map(|tie|tie.player)
        } else { None };
        if let Some(to) = confidant {
            offered.push(life::Candidate {score:trait_value(view,content,TraitName::Sociability),acts:vec![Act::TellAffair {to,accused:evidence.accused,lover:evidence.lover,claim:true}],action:None});
        }
    }
    if let Some(evidence)=view.me.romance.evidence.iter().find(|e|e.accused!=view.me.id&&e.incident.is_some()&&e.confronted&&e.answered&&!e.forgiven&&e.confidence.get()<rules.accusation_confidence
        &&view.relationships.with(e.accused).is_some_and(|tie|tie.affinity>=rules.marriage_affinity)) {
        offered.push(life::Candidate {score:trait_value(view,content,TraitName::Loyalty),acts:vec![Act::ForgiveIncident {incident:evidence.incident.expect("incident tested")}],action:None});
    }
    if let Some(partner) = own_spouse {
        if view.here.players.iter().any(|seen|seen.player == partner) {
            if let Some(evidence) = view.me.romance.evidence.iter().filter(|evidence|evidence.accused == partner && evidence.claim && !evidence.forgiven
                && evidence.confidence.get() >= rules.accusation_confidence).min_by_key(|evidence|(evidence.learned,evidence.lover)) {
                let trust = view.relationships.with(partner).map_or(0, |tie|tie.trust);
                if !evidence.confronted {
                    offered.push(life::Candidate {score:i32::from(content.tuning.obligation_base),acts:vec![Act::AccuseAffair {accused:partner,lover:evidence.lover}],action:None});
                } else if evidence.answered && trust <= rules.separation_trust && trait_value(view, content, TraitName::Loyalty) < i32::from(rules.faithfulness) {
                    offered.push(life::Candidate {score:i32::from(content.tuning.obligation_base),acts:vec![Act::Separate],action:None});
                    return offered;
                }
            }
        }
    }
    if view.me.romance.episode.is_some() || group_follower(view) || leads_company(view) || !content.locations[view.me.location.index()].safe { return offered; }
    if let Some(partner) = own_spouse.and_then(|spouse|view.here.players.iter().find(|seen|seen.player == spouse)) {
        let needs_care = partner.nerve_band > 0 || partner.hurt.bleeding || partner.hurt.open > 0 || partner.hurt.unset || partner.hurt.infection > 0;
        if rules.care_minutes > 0 && needs_care && view.me.romance.last_care.is_none_or(|last|now(view) >= last.plus_minutes(cooldown)) {
            let action = Action::CareForSpouse;
            let score = company_score(view, content, partner.player) + i32::from(content.tuning.obligation_base)
                + mul_pm(i32::from(content.tuning.obligation_loyalty_weight), Permille::new(trait_value(view, content, TraitName::Loyalty)));
            if life::outweighs(view, content, score, &action) { offered.push(life::Candidate {score, acts:Vec::new(), action:Some(action)}); }
        }
    }
    if view.me.romance.asked_day.is_some_and(|day|view.time.day < day.saturating_add(u32::from(rules.cooldown_days)))
        || view.inbox.iter().any(|message|matches!(&message.content,MessageContent::Proposal(proposal) if shared(proposal)))
        || view.commitments.iter().any(|promise|shared(&promise.proposal) && matches!(promise.state,CommitmentState::Proposed|CommitmentState::Accepted|CommitmentState::Active)) { return offered; }
    let start = now(view);
    let window = Window {start,end:start.plus_minutes(u32::from(rules.invitation_days) * MINUTES_PER_DAY)};
    let mut peers:Vec<_> = view.here.players.iter().filter(|seen|compatible(view, seen)).collect();
    peers.sort_by_key(|seen|(std::cmp::Reverse(company_score(view, content, seen.player)),seen.player));
    for partner in peers {
        let courtship = view.me.romance.courtships.iter().find(|courtship|courtship.partner == partner.player);
        let eligible_again = courtship.is_none_or(|courtship|now(view) >= courtship.last_intimacy.unwrap_or(courtship.last_date).plus_minutes(cooldown));
        if !eligible_again { continue; }
        let at = view.me.location;
        let proposal = if own_spouse == Some(partner.player) {
            if view.me.romance.evidence.iter().any(|evidence|(evidence.accused == partner.player || evidence.accused == view.me.id) && evidence.confronted && evidence.answered && !evidence.forgiven) {
                Proposal::Reconcile {incident:view.me.romance.evidence.iter().find(|evidence|(evidence.accused==partner.player||evidence.accused==view.me.id)&&evidence.confronted&&evidence.answered&&!evidence.forgiven).and_then(|evidence|evidence.incident).expect("answered incident"),at,window:window.clone()}
            } else {Proposal::Intimacy {at,window:window.clone()}}
        } else if own_spouse.is_some() || partner.spouse.is_some() {
            if courtship.is_some_and(|courtship|courtship.dates > 0) {Proposal::Intimacy {at,window:window.clone()}}
            else {Proposal::Date {at,window:window.clone()}}
        }
        else if courtship.is_some_and(|courtship|courtship.dates >= u16::from(rules.dates_before_marriage))
            && view.relationships.with(partner.player).is_some_and(|tie|tie.affinity >= rules.marriage_affinity && tie.trust >= rules.marriage_trust) {Proposal::Marriage {exclusive:true,at,window:window.clone()}}
        else {Proposal::Date {at,window:window.clone()}};
        if !proposal_allowed(view, content, partner.player, &proposal) || !can_propose(view, content, partner.player, &proposal) { continue; }
        let duration = minutes(content, &proposal).expect("shared relationship proposal");
        let action = Action::Wait {minutes:duration};
        let score = company_score(view, content, partner.player);
        if !life::outweighs(view, content, score, &action) { continue; }
        offered.push(life::Candidate {score,acts:vec![Act::Propose {to:partner.player,proposal,via:None}],action:Some(action)});
        break;
    }
    offered
}

#[cfg(test)]
mod tests {
    use super::*;

    fn couple() -> (Content, Observation) {
        let mut content = fixtures::pack();
        content.relationships.date_minutes = 60;
        content.relationships.wedding_minutes = 60;
        content.relationships.intimacy_minutes = 60;
        content.relationships.reconcile_minutes = 60;
        content.relationships.care_minutes = 60;
        content.relationships.date_affinity = 100;
        content.relationships.marriage_affinity = 200;
        content.relationships.marriage_trust = 200;
        content.relationships.intimacy_affinity = 200;
        content.relationships.familiarity = 500;
        content.relationships.dates_before_marriage = 2;
        content.relationships.invitation_days = 1;
        content.relationships.cooldown_days = 1;
        content.relationships.accusation_confidence = 650;
        content.tuning.obligation_base = 1000;
        let mut actor = fixtures::view();
        actor.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None, player:PlayerId(1), gender:a2_base::Gender::Woman, age:20, spouse:None,
            level:3, group:None, nerve_band:0, asked_turnback:false, weapon:None, missing_parts:Vec::new(), party:None, raid:None, hurt:Default::default() });
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player:PlayerId(1), affinity:300, trust:300, respect:0, familiarity:Permille::ONE,
            friend:true, memories:Vec::new(), seen:None, dead:false, occupation:None });
        (content, actor)
    }

    fn admissible(actor:&Observation, content:&mut Content, proposal:&Proposal)->bool {
        let seen = fixtures::subjective(actor, content);
        proposal_allowed(&Deliberation::new(&seen, content), content, PlayerId(1), proposal)
    }

    #[test]
    fn romantic_replies_require_adults_compatible_profiles_and_courtship() {
        let (mut content, mut actor) = couple();
        let date = Proposal::Date { at:actor.me.location, window:Window { start:SimTime::ZERO, end:SimTime(120) } };
        assert!(admissible(&actor, &mut content, &date));
        actor.me.sheet.age = 17;
        assert!(!admissible(&actor, &mut content, &date));
        actor.me.sheet.age = 20;
        actor.here.players[0].age = 17;
        assert!(!admissible(&actor, &mut content, &date));
        actor.here.players[0].age = 20;
        actor.here.players[0].gender = actor.me.gender;
        assert!(admissible(&actor, &mut content, &date));
        actor.here.players[0].gender = a2_base::Gender::Woman;
        let marriage = Proposal::Marriage { exclusive:true, at:actor.me.location, window:Window { start:SimTime::ZERO, end:SimTime(120) } };
        assert!(!admissible(&actor, &mut content, &marriage));
        actor.me.romance.courtships.push(CourtshipStatus { partner:PlayerId(1), dates:2, last_date:SimTime::ZERO, last_intimacy:None });
        assert!(admissible(&actor, &mut content, &marriage));
        actor.here.players[0].spouse = Some(PlayerId(2));
        assert!(!admissible(&actor, &mut content, &marriage));
    }

    #[test]
    fn a_partner_whose_nerve_has_gone_is_not_asked_on_a_date() {
        let (mut content, mut actor) = couple();
        let date = Proposal::Date { at:actor.me.location, window:Window { start:SimTime::ZERO, end:SimTime(120) } };
        actor.here.players[0].nerve_band = 1;
        assert!(admissible(&actor, &mut content, &date));
        actor.here.players[0].nerve_band = 2;
        assert!(!admissible(&actor, &mut content, &date));
    }

    #[test]
    fn hidden_affairs_cannot_produce_a_confrontation() {
        let (mut content, mut actor) = couple();
        actor.me.romance.marriage = Some(MarriageStatus { exclusive:true, id:MarriageId(0), first_spouse:actor.me.id, second_spouse:PlayerId(1), began:SimTime::ZERO, ended:None });
        let seen = fixtures::subjective(&actor, &mut content);
        assert!(!candidates(&Deliberation::new(&seen, &content), &content).iter().flat_map(|candidate|&candidate.acts)
            .any(|act|matches!(act,Act::AccuseAffair {..}|Act::Separate)));
    }

    #[test]
    fn replies_accept_one_episode_and_do_not_open_another_invitation() {
        let (content, mut actor) = couple();
        let date = Proposal::Date {at:actor.me.location,window:Window {start:SimTime::ZERO,end:SimTime(120)}};
        for id in 0..2 {
            actor.inbox.push(InboxMessage {id:MessageId(id),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(date.clone()),via:None,appeal:0});
        }
        let turn = fixtures::decide(&actor, &content);
        assert_eq!(turn.acts.iter().filter(|act|matches!(act,Act::Reply {accept:true,..})).count(),1);
        assert!(!turn.acts.iter().any(|act|matches!(act,Act::Propose {proposal,..} if shared(proposal))));
        assert_eq!(turn.action,Action::Wait {minutes:1});
        actor.me.sheet.age = 17;
        let turn = fixtures::decide(&actor, &content);
        assert!(turn.acts.iter().filter(|act|matches!(act,Act::Reply {..})).all(|act|matches!(act,Act::Reply {accept:false,..})));
    }

    #[test]
    fn a_relationship_and_new_commission_cannot_claim_the_same_turn() {
        let (mut content,mut actor)=couple();
        content.items.push(a2_content::ItemKindDef {id:ItemKindId(0),name:"blade".into(),kind:ItemKind::Weapon,rarity:a2_content::ItemRarity::Common,attack:20,defense:0,per_plus:4,max_plus:6,durability:100,heal:0,buy_price:100,sell_price:25,weapon_type:None, armor_slot: None});
        fixtures::tempering(&mut content,1,0);
        actor.me.skills.push(SkillStatus {slot:1,skill:SkillId(1),proficiency:Permille::ONE});
        actor.here.life.stations=vec![fixtures::forge()];
        content.tuning.proposal_threshold=0;
        let window=Window {start:SimTime::ZERO,end:SimTime(120)};
        let date=Proposal::Date {at:actor.me.location,window:window.clone()};
        let work=Proposal::Commission {recipe:RecipeId(0),item:Some(ItemId(3)),materials:Bundle {goods:Vec::new()},payment:Bundle {goods:vec![Good::Col {amount:50}]},at:actor.me.location,window};
        for proposals in [[date.clone(),work.clone()],[work.clone(),date.clone()]] {
            actor.inbox=proposals.into_iter().enumerate().map(|(id,proposal)|InboxMessage {id:MessageId(u32::try_from(id).unwrap()),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(proposal),via:None,appeal:0}).collect();
            let turn=fixtures::decide(&actor,&content);
            assert_eq!(turn.acts.iter().filter(|act|matches!(act,Act::Reply {accept:true,..})).count(),1,"new work cannot displace an episode accepted in the same reply pass");
        }
    }

    #[test]
    fn accepted_relationship_attendance_uses_its_shared_action_and_duration() {
        let (mut content, mut actor) = couple();
        let window=Window {start:SimTime::ZERO,end:SimTime(120)};
        actor.commitments.push(CommitmentStatus {id:CommitmentId(4),proposer:PlayerId(0),recipient:PlayerId(1),proposal:Proposal::Date {at:actor.me.location,window:window.clone()},state:CommitmentState::Accepted,
            obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}],offered_items:Vec::new(),window:Some(window),location:Some(actor.me.location)});
        actor.me.romance.episode=Some(CommitmentId(4));
        let seen=fixtures::subjective(&actor,&mut content);
        let view=Deliberation::new(&seen,&content);
        let action=attend(&view,&content,CommitmentId(4)).expect("accepted date can start");
        assert_eq!(action,Action::Relationship {commitment:CommitmentId(4)});
        assert_eq!(action_minutes(&view,&content,&action),u32::from(content.relationships.date_minutes));
    }

    #[test]
    fn a_reserved_relationship_declines_later_group_and_work_invitations() {
        let (mut content,mut actor)=couple();
        content.items.push(a2_content::ItemKindDef {id:ItemKindId(0),name:"blade".into(),kind:ItemKind::Weapon,rarity:a2_content::ItemRarity::Common,attack:20,defense:0,per_plus:4,max_plus:6,durability:100,heal:0,buy_price:100,sell_price:25,weapon_type:None, armor_slot: None});
        fixtures::tempering(&mut content,1,0);
        actor.me.skills.push(SkillStatus {slot:1,skill:SkillId(1),proficiency:Permille::ONE});
        actor.here.life.stations=vec![fixtures::forge()];
        content.tuning.proposal_threshold=0;
        let window=Window {start:SimTime::ZERO,end:SimTime(120)};
        actor.commitments.push(CommitmentStatus {id:CommitmentId(4),proposer:actor.me.id,recipient:PlayerId(1),proposal:Proposal::Date {at:actor.me.location,window:window.clone()},state:CommitmentState::Accepted,
            obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}],offered_items:Vec::new(),window:Some(window.clone()),location:Some(actor.me.location)});
        actor.me.romance.episode=Some(CommitmentId(4));
        assert_eq!(fixtures::decide(&actor,&content).action,Action::Relationship {commitment:CommitmentId(4)});
        let work=Proposal::Commission {recipe:RecipeId(0),item:Some(ItemId(3)),materials:Bundle {goods:Vec::new()},payment:Bundle {goods:vec![Good::Col {amount:50}]},at:actor.me.location,window:window.clone()};
        for proposal in [Proposal::PartyInvite,Proposal::Meet {at:actor.me.location,window:window.clone()},work] {
            actor.inbox=vec![InboxMessage {id:MessageId(5),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(proposal),via:None,appeal:0}];
            let turn=fixtures::decide(&actor,&content);
            assert!(turn.acts.contains(&Act::Reply {message:MessageId(5),accept:false}),"a reserved shared episode protects its participants' availability");
            assert_eq!(turn.action,Action::Relationship {commitment:CommitmentId(4)});
        }
    }

    #[test]
    fn care_changes_a_choice_when_the_spouses_visible_state_needs_it() {
        let (content,mut actor)=couple();
        actor.me.romance.marriage=Some(MarriageStatus {exclusive:true,id:MarriageId(0),first_spouse:actor.me.id,second_spouse:PlayerId(1),began:SimTime::ZERO,ended:None});
        actor.here.players[0].spouse=Some(actor.me.id);
        actor.here.players[0].hurt.open=1;
        assert_eq!(fixtures::decide(&actor,&content).action,Action::CareForSpouse);
        actor.me.romance.last_care=Some(SimTime::ZERO);
        assert_ne!(fixtures::decide(&actor,&content).action,Action::CareForSpouse);
        actor.me.romance.last_care=None;
        actor.here.players[0].hurt.open=0;
        assert_ne!(fixtures::decide(&actor,&content).action,Action::CareForSpouse);
    }

    #[test]
    fn a_sourced_false_accusation_is_answered_from_own_history() {
        let (content,mut actor)=couple();
        actor.me.romance.evidence.push(AffairBelief {incident:None,accused:actor.me.id,lover:PlayerId(2),claim:true,confidence:Permille::ONE,
            source:AffairSource::Disclosure {speaker:PlayerId(1),event:EventId(4)},learned:SimTime::ZERO,confronted:true,answered:false,forgiven:false,disclosed:false});
        let turn=fixtures::decide(&actor,&content);
        assert!(turn.acts.contains(&Act::AnswerAccusation {to:PlayerId(1),lover:PlayerId(2),confess:false}));
        actor.me.romance.evidence[0].answered=true;
        assert!(!fixtures::decide(&actor,&content).acts.iter().any(|act|matches!(act,Act::AnswerAccusation {..})));
    }

    #[test]
    fn fidelity_and_the_subjective_bond_change_affair_willingness() {
        let (mut content,mut actor)=couple();
        content.relationships.faithfulness=750;
        content.relationships.affair_interest=700;
        content.traits.push(a2_content::TraitDef::axis(TraitId(4),"loyalty"));
        actor.mind.traits.push(TraitStatus {kind:TraitId(4),value:Permille::ONE});
        actor.me.romance.marriage=Some(MarriageStatus {exclusive:true,id:MarriageId(0),first_spouse:actor.me.id,second_spouse:PlayerId(2),began:SimTime::ZERO,ended:None});
        let mut spouse_tie=actor.relationships[0].clone();spouse_tie.player=PlayerId(2);spouse_tie.trust=content.relationships.marriage_trust;
        actor.relationships.push(spouse_tie);
        let date=Proposal::Date {at:actor.me.location,window:Window {start:SimTime::ZERO,end:SimTime(120)}};
        assert!(!admissible(&actor,&mut content,&date),"a satisfactory bond and loyalty outweigh the alternative company");
        actor.relationships[1].trust=-600;
        assert!(admissible(&actor,&mut content,&date),"a perceived severe trust deficit changes the same person's choice");
        let marriage=Proposal::Marriage {exclusive:true,at:actor.me.location,window:Window {start:SimTime::ZERO,end:SimTime(120)}};
        assert!(!admissible(&actor,&mut content,&marriage),"interest in someone else cannot authorize a second marriage");
    }

    #[test]
    fn a_public_observation_can_cause_an_accusation_without_private_knowledge() {
        let (content,mut actor)=couple();
        actor.me.romance.marriage=Some(MarriageStatus {exclusive:true,id:MarriageId(0),first_spouse:actor.me.id,second_spouse:PlayerId(1),began:SimTime::ZERO,ended:None});
        actor.me.romance.evidence.push(AffairBelief {incident:None,accused:PlayerId(1),lover:PlayerId(2),claim:true,confidence:Permille::new(650),
            source:AffairSource::Observation {event:EventId(4)},learned:SimTime::ZERO,confronted:false,answered:false,forgiven:false,disclosed:false});
        assert!(fixtures::decide(&actor,&content).acts.contains(&Act::AccuseAffair {accused:PlayerId(1),lover:PlayerId(2)}));
        actor.me.romance.evidence[0].confidence=Permille::new(649);
        assert!(!fixtures::decide(&actor,&content).acts.iter().any(|act|matches!(act,Act::AccuseAffair {..})));
    }

    #[test]
    fn a_participant_can_disclose_a_breach_once_after_reconsidering_it() {
        let (mut content,mut actor)=couple();
        content.relationships.faithfulness=750;
        content.traits.push(a2_content::TraitDef::axis(TraitId(4),"loyalty"));
        actor.mind.traits.push(TraitStatus {kind:TraitId(4),value:Permille::ONE});
        actor.me.romance.marriage=Some(MarriageStatus {exclusive:true,id:MarriageId(0),first_spouse:actor.me.id,second_spouse:PlayerId(1),began:SimTime::ZERO,ended:None});
        actor.me.romance.evidence.push(AffairBelief {incident:None,accused:actor.me.id,lover:PlayerId(2),claim:true,confidence:Permille::ONE,
            source:AffairSource::Participant,learned:SimTime::ZERO,confronted:false,answered:false,forgiven:false,disclosed:false});
        let disclosure=Act::TellAffair {to:PlayerId(1),accused:actor.me.id,lover:PlayerId(2),claim:true};
        assert!(!fixtures::decide(&actor,&content).acts.contains(&disclosure));
        actor.time.day=1;
        assert!(fixtures::decide(&actor,&content).acts.contains(&disclosure));
        actor.me.romance.evidence[0].disclosed=true;
        assert!(!fixtures::decide(&actor,&content).acts.contains(&disclosure));
    }

    #[test]
    fn earlier_dates_do_not_end_courtship_before_wedding_trust_is_established() {
        let (content,mut actor)=couple();
        actor.time.day=1;
        actor.relationships[0].trust=content.relationships.marriage_trust - 1;
        actor.me.romance.courtships.push(CourtshipStatus {partner:PlayerId(1),dates:2,last_date:SimTime::ZERO,last_intimacy:None});
        assert!(fixtures::decide(&actor,&content).acts.iter().any(|act|matches!(act,Act::Propose {proposal:Proposal::Date {..},..})));
        actor.relationships[0].trust=content.relationships.marriage_trust;
        assert!(fixtures::decide(&actor,&content).acts.iter().any(|act|matches!(act,Act::Propose {proposal:Proposal::Marriage {..},..})));
    }

    #[test]
    fn company_competes_with_work_and_waits_until_mourning_has_ended() {
        let (mut content, mut actor) = couple();
        actor.mind.intention = Some(IntentionStatus { goal:0, method:MethodId(0), step:0, steps:[BoundStep::Action(Action::Explore)].into(),
            last_step_at:SimTime::ZERO, assumptions:[].into(), utility:10_000, started:SimTime::ZERO, protected_until:SimTime::ZERO, failures:0, reasons:[].into() });
        let offered = |actor:&Observation, content:&mut Content| {
            let seen = fixtures::subjective(actor, content);
            candidates(&Deliberation::new(&seen, content), content).into_iter().any(|candidate|candidate.acts.iter().any(|act|matches!(act,Act::Propose {proposal:Proposal::Date {..},..})))
        };
        assert!(!offered(&actor, &mut content));
        actor.mind.intention = None;
        assert!(offered(&actor, &mut content));
        actor.me.leisure.mourning_until = Some(actor.time.day + 1);
        assert!(!offered(&actor, &mut content));
        actor.me.leisure.mourning_until = Some(actor.time.day);
        assert!(offered(&actor, &mut content));
    }
}

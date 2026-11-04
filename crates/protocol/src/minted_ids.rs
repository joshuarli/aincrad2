use a2_base::holds_ids;
use a2_base::ids::{HoldsIds, Rewrite};

use crate::observation::{ActionOutcome, BoundStep, GoalOrigin, GoalStatus, HandedDown, IntentionStatus, LossStatus, Reason, ReasonRef, RememberedMeal, ShockStatus};
use crate::romance::{AffairBelief, AffairSource};
use crate::turn::{Act,Action,Bundle,Gift,Good,Proposal,Turn};

impl HoldsIds for ReasonRef {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) {
        if let ReasonRef::Event(event) = self { event.rewrite_ids(rewrite); }
    }
}
holds_ids!(Reason { reference });
impl HoldsIds for GoalOrigin {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) {
        if let GoalOrigin::Event(event) = self { event.rewrite_ids(rewrite); }
    }
}
holds_ids!(GoalStatus { origin });
holds_ids!(LossStatus { event, supported });
holds_ids!(ShockStatus { event });
holds_ids!(ActionOutcome { action });
holds_ids!(RememberedMeal { event });
holds_ids!(HandedDown { event });
impl HoldsIds for AffairSource {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) {
        match self {
            AffairSource::Participant => {}
            AffairSource::Observation {event} | AffairSource::Disclosure {event, ..} | AffairSource::Rumor {event, ..} => event.rewrite_ids(rewrite),
        }
    }
}
holds_ids!(AffairBelief { incident, source });
holds_ids!(IntentionStatus { steps, reasons });
impl HoldsIds for BoundStep {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) {
        match self {
            BoundStep::Act(act)=>act.rewrite_ids(rewrite),
            BoundStep::Action(action)|BoundStep::Repeat {action,..}=>action.rewrite_ids(rewrite),
            BoundStep::Attend {..}|BoundStep::Pending {..}=>{}
        }
    }
}
impl HoldsIds for Good {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { if let Good::Item {item} = self { item.rewrite_ids(rewrite); } }
}
holds_ids!(Bundle { goods });
impl HoldsIds for Gift {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { if let Gift::Keepsake {item} = self { item.rewrite_ids(rewrite); } }
}
impl HoldsIds for Act {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) {
        match self {
            Act::ForgiveIncident {incident} => incident.rewrite_ids(rewrite),
            Act::GiveKeepsake {item, ..} | Act::Equip {item} | Act::Read {item} | Act::NpcService {item, ..} | Act::Furnish {item} => item.rewrite_ids(rewrite),
            Act::GiveGift {gift, ..} => gift.rewrite_ids(rewrite),
            Act::Propose {proposal, ..} => proposal.rewrite_ids(rewrite),
            Act::Lift {goods, ..} | Act::Steal {goods, ..} | Act::Rob {goods, ..} | Act::Stow {goods} | Act::Take {goods} | Act::GroupStow {goods} | Act::GroupTake {goods} => goods.rewrite_ids(rewrite),
            _ => {}
        }
    }
}
impl HoldsIds for Proposal {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) {
        match self {
            Proposal::Reconcile {incident, ..} => incident.rewrite_ids(rewrite),
            Proposal::Loan {item, ..} => item.rewrite_ids(rewrite),
            Proposal::Exchange {give, want, ..} => {give.rewrite_ids(rewrite);want.rewrite_ids(rewrite);}
            Proposal::Commission {item, materials, payment, ..} => {item.rewrite_ids(rewrite);materials.rewrite_ids(rewrite);payment.rewrite_ids(rewrite);}
            Proposal::Escort {payment, ..} => payment.rewrite_ids(rewrite),
            _ => {}
        }
    }
}

holds_ids!(Turn {acts,action});
impl HoldsIds for Action {
    fn rewrite_ids<R:Rewrite>(&mut self,rewrite:&R) {
        match self {
            Action::Repair {item}|Action::CopyGuide {item}=>item.rewrite_ids(rewrite),
            Action::Make {item,..}=>item.rewrite_ids(rewrite),
            _=>{}
        }
    }
}

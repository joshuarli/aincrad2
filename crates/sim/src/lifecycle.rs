use a2_base::ids::{EpisodeId,PlayerId};
use a2_protocol::ActionOutcome;
use serde::{Deserialize,Serialize};

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct EpisodeTransition {
    pub player:PlayerId,
    pub episode:EpisodeId,
    pub outcome:EpisodeTransitionOutcome,
}

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum EpisodeTransitionOutcome {
    Completed {evidence:ActionOutcome},
    Interrupted,
    Death,
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_protocol::{Action,Turn};
    use crate::World;

    fn world()->World {
        let content=crate::tests::fixture();
        World::new(&content,&a2_battle::BattlePack::default(),7)
    }

    #[test]
    fn interrupted_activity_emits_a_causal_transition_without_tuning_capture() {
        let mut world=world();let actor=PlayerId(0);world.enable_lifecycle_capture();
        assert!(world.apply(actor,Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        let episode=world.players[actor.index()].activity.as_ref().unwrap().id;
        world.time=SimTime(10);world.finish_wait(actor);
        assert_eq!(world.take_episode_transitions(),vec![EpisodeTransition {player:actor,episode,outcome:EpisodeTransitionOutcome::Interrupted}]);
    }

    #[test]
    fn death_ends_the_current_activity_with_distinct_evidence() {
        let mut world=world();let actor=PlayerId(0);world.enable_lifecycle_capture();
        assert!(world.apply(actor,Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        let episode=world.players[actor.index()].activity.as_ref().unwrap().id;
        let location=world.players[actor.index()].body.location;
        world.die(actor,location,&[],&[],&[],crate::DeathCause::Unknown);
        assert_eq!(world.take_episode_transitions(),vec![EpisodeTransition {player:actor,episode,outcome:EpisodeTransitionOutcome::Death}]);
    }
}

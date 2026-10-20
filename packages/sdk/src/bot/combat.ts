import type { BattleAbilitySource, BattleOptionTarget, Observation, Turn } from "../raw/generated";
import { actorCanChoose, ready, type BotResult, type ObservationEvidence } from "./types";

export interface BattleSourceChoice {
  readonly instance: BattleAbilitySource["instance"];
  readonly generation: BattleAbilitySource["generation"];
}

export interface BattleTargetChoice {
  readonly actor: number | null;
  readonly aim?: string;
}

export interface BattleMoveChoice {
  readonly option: number;
  readonly source: BattleSourceChoice;
  readonly targetGroup: number;
  readonly target: BattleTargetChoice;
}

export interface CombatEvidence {
  readonly observedAt: Observation["time"];
  readonly encounter: number;
  readonly tick: number;
  readonly offeredOption: number;
  readonly source: BattleAbilitySource;
  readonly targetGroup: number;
  readonly offeredTarget: BattleOptionTarget;
}

export type CombatDecision = BotResult<Turn, CombatEvidence>;

export function chooseBattleMove(observation: Observation, choice: BattleMoveChoice): CombatDecision {
  if (observation.run_end !== undefined && observation.run_end !== null) {
    return { status: "refused", failure: { kind: "run-ended" } };
  }
  if (!observation.self.alive) return { status: "refused", failure: { kind: "actor-dead" } };
  const battle = observation.battle;
  if (battle === undefined || battle === null) return { status: "refused", failure: { kind: "battle-not-pending" } };
  const option = battle.options[choice.option];
  if (option === undefined) return { status: "refused", failure: { kind: "unoffered-option" } };
  if (option.target_group !== choice.targetGroup) {
    return { status: "refused", failure: { kind: "unoffered-target-group" } };
  }
  const source = option.sources.find((candidate) => candidate.instance === choice.source.instance
    && candidate.generation === choice.source.generation);
  if (source === undefined) return { status: "refused", failure: { kind: "unoffered-source" } };
  const targetGroup = battle.target_groups[option.target_group];
  if (targetGroup === undefined) return { status: "refused", failure: { kind: "unoffered-target-group" } };
  const target = targetGroup.find((candidate) => (candidate.actor ?? null) === choice.target.actor);
  if (target === undefined) return { status: "refused", failure: { kind: "unoffered-target" } };
  if (choice.target.aim !== undefined && !target.aims.includes(choice.target.aim)) {
    return { status: "refused", failure: { kind: "unoffered-aim" } };
  }
  return ready(
    {
      acts: [],
      action: {
        "battle-move": {
          option: choice.option,
          instance: source.instance,
          target: choice.target.actor,
          ...(choice.target.aim === undefined ? {} : { aim: choice.target.aim }),
        },
      },
    } satisfies Turn,
    {
      observedAt: observation.time,
      encounter: battle.encounter,
      tick: battle.tick,
      offeredOption: choice.option,
      source,
      targetGroup: option.target_group,
      offeredTarget: target,
    },
  );
}

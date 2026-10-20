import { chooseBattleMove } from "../src/bot/combat";
import { runBotExample, requireBotDecision } from "./bot-runtime";

const result = await runBotExample(({ observation }) => {
  const battle = observation.battle;
  if (battle === undefined || battle === null) throw new Error("combat example requires an offered battle choice");
  for (const [optionIndex, option] of battle.options.entries()) {
    const source = option.sources[0];
    const target = battle.target_groups[option.target_group]?.[0];
    if (source === undefined || target === undefined) continue;
    return requireBotDecision(chooseBattleMove(observation, {
      option: optionIndex,
      source: { instance: source.instance, generation: source.generation },
      targetGroup: option.target_group,
      target: { actor: target.actor ?? null, ...(target.aims[0] === undefined ? {} : { aim: target.aims[0] }) },
    }));
  }
  throw new Error("battle observation contains no source and target pair");
});

console.log(JSON.stringify(result));

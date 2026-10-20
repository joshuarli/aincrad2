import { navigateKnownMap } from "../src/bot/navigation";
import { runBotExample, requireBotDecision } from "./bot-runtime";

const result = await runBotExample(({ observation }) => {
  const destination = observation.map.ways
    .filter((way) => way.from === observation["self"].location && way.open && observation.map.places.includes(way.to))
    .sort((left, right) => left.minutes - right.minutes || Number(left.to) - Number(right.to))[0]?.to;
  if (destination === undefined) return { acts: [], action: "explore" };
  return requireBotDecision(navigateKnownMap(observation, destination));
});

console.log(JSON.stringify(result));

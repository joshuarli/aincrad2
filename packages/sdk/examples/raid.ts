import { acceptRaidInvitation } from "../src/bot/raid";
import { runBotExample, requireBotDecision } from "./bot-runtime";

const result = await runBotExample(({ observation }) => {
  for (const message of observation.inbox) {
    if (!("proposal" in message.content)) continue;
    if (typeof message.content.proposal === "string" || !("raid-signup" in message.content.proposal)) continue;
    return requireBotDecision(acceptRaidInvitation(observation, message.id));
  }
  throw new Error("no raid-signup proposal is visible in the inbox");
});

console.log(JSON.stringify(result));

import type { Observation, Turn } from "@aincrad/sdk/protocol";

export type Scenario = "unknown-route" | "false-rumor" | "incomplete-telegraph" | "party-commitment" | "forced-disconnect";

export type Decision = (observation: Observation) => Turn;

export function oracle(scenario: Scenario): Decision {
  let initialWays: Set<string> | undefined;
  return (observation) => {
    initialWays ??= new Set(observation.map.ways.map(routeKey));
    switch (scenario) {
      case "unknown-route": {
        const learned = observation.map.ways.find((way) =>
          !initialWays?.has(routeKey(way)) && way.open
        );
        if (learned !== undefined) {
          const to = learned.from === observation.self.location ? learned.to : learned.from;
          if (learned.from === observation.self.location || learned.to === observation.self.location) {
            return { acts: [], action: { travel: { to } } };
          }
        }
        return { acts: [], action: "explore" };
      }
      case "false-rumor":
        return { acts: [], action: "explore" };
      case "incomplete-telegraph":
        return battleTurn(observation, true);
      case "party-commitment": {
        const invitation = observation.inbox.find((message) =>
          "proposal" in message.content && message.content.proposal === "party-invite"
        );
        if (invitation !== undefined && observation.self.party == null) {
          return {
            acts: [{ reply: { message: invitation.id, accept: true } }],
            action: { wait: { minutes: 1 } },
          };
        }
        return { acts: [], action: { wait: { minutes: 1 } } };
      }
      case "forced-disconnect":
        throw new Error("the forced-disconnect task requires the live gateway harness");
    }
  };
}

export function wrongStrategy(scenario: Scenario): Decision {
  switch (scenario) {
    case "unknown-route":
      return (observation) => {
        const known = observation.map.ways.find((way) =>
          way.open && (way.from === observation.self.location || way.to === observation.self.location)
        );
        return known === undefined
          ? { acts: [], action: { wait: { minutes: 1 } } }
          : { acts: [], action: { travel: { to: known.from === observation.self.location ? known.to : known.from } } };
      };
    case "false-rumor":
      return () => ({ acts: [], action: { hunt: { hours: 1 } } });
    case "incomplete-telegraph":
      return (observation) => battleTurn(observation, false);
    case "party-commitment":
      return (observation) => {
        const invitation = observation.inbox.find((message) =>
          "proposal" in message.content && message.content.proposal === "party-invite"
        );
        return invitation === undefined
          ? { acts: [], action: { wait: { minutes: 1 } } }
          : {
              acts: [{ reply: { message: invitation.id, accept: false } }],
              action: { wait: { minutes: 1 } },
            };
      };
    case "forced-disconnect":
      return () => { throw new Error("the forced-disconnect task requires the live gateway harness"); };
  }
}

export function noOp(): Decision {
  return () => ({ acts: [], action: { wait: { minutes: 1 } } });
}

function battleTurn(observation: Observation, react: boolean): Turn {
  const battle = observation.battle;
  if (battle === undefined || battle === null) {
    return { acts: [], action: { wait: { minutes: 1 } } };
  }
  const optionIndex = react
    ? battle.options.findIndex((option) => isDefensive(option.ability))
    : battle.options.findIndex((option) => !isDefensive(option.ability));
  const selected = optionIndex >= 0 ? optionIndex : 0;
  const option = battle.options[selected];
  const source = option?.sources[0];
  if (option === undefined || source === undefined) {
    return { acts: [], action: { wait: { minutes: 1 } } };
  }
  const target = battle.target_groups[option.target_group]?.[0]?.actor ?? null;
  return {
    acts: [],
    action: { "battle-move": { option: selected, instance: source.instance, target } },
  };
}

function isDefensive(ability: string): boolean {
  return /guard|brace|dodge|block|parry|evade|counter/i.test(ability);
}

function routeKey(way: { readonly from: number; readonly to: number }): string {
  return way.from < way.to ? `${way.from}:${way.to}` : `${way.to}:${way.from}`;
}

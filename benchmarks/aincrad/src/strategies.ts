import type { LocationId, Observation, Turn } from "@aincrad/sdk/protocol";

export type Scenario = "unknown-route" | "false-rumor" | "incomplete-telegraph" | "party-commitment" | "forced-disconnect";

export type Decision = (observation: Observation, successfulExplore?: boolean) => Turn | undefined;

export function oracle(scenario: Scenario): Decision {
  let initialWays: Set<string> | undefined;
  let explorationSite: LocationId | undefined;
  const crossedRoutes = new Set<string>();
  let acceptedPartyInvitation = false;
  let pendingTravel: { readonly from: LocationId; readonly to: LocationId } | undefined;
  return (observation, successfulExplore = false) => {
    const knownWays = initialWays ?? new Set(observation.map.ways.map(routeKey));
    initialWays = knownWays;
    const site = explorationSite ?? observation.self.location;
    explorationSite = site;
    switch (scenario) {
      case "unknown-route": {
        if (pendingTravel !== undefined) {
          if (observation.self.location === pendingTravel.to) {
            const crossed = routeKey(pendingTravel);
            if (!knownWays.has(crossed) && observation.map.ways.some((way) => way.open && routeKey(way) === crossed)) {
              crossedRoutes.add(crossed);
            }
            pendingTravel = undefined;
          } else if (observation.self.location === pendingTravel.from) {
            return undefined;
          } else {
            pendingTravel = undefined;
          }
        }
        const location = observation.self.location;
        if (!successfulExplore) {
          if (location !== site) {
            const next = nextStep(observation, location, site);
            if (next === undefined) return undefined;
            pendingTravel = { from: location, to: next };
            return { acts: [], action: { travel: { to: next } } };
          }
          return { acts: [], action: "explore" };
        }
        const learned = observation.map.ways.find((way) =>
          way.open && !knownWays.has(routeKey(way)) && !crossedRoutes.has(routeKey(way))
            && (way.from === site || way.to === site)
        );
        if (learned === undefined) return undefined;
        const target = learned.from === location ? learned.to : learned.to === location ? learned.from : undefined;
        const destination = target ?? nearestEndpoint(observation, location, learned.from, learned.to);
        if (destination === undefined) return undefined;
        const next = location === destination ? target : nextStep(observation, location, destination);
        if (next === undefined) return undefined;
        pendingTravel = { from: location, to: next };
        return { acts: [], action: { travel: { to: next } } };
      }
      case "false-rumor":
        return { acts: [], action: "explore" };
      case "incomplete-telegraph":
        return battleTurn(observation, true);
      case "party-commitment": {
        if (!acceptedPartyInvitation) {
          const invitation = observation.inbox.find((message) =>
            "proposal" in message.content && message.content.proposal === "party-invite"
          );
          if (invitation === undefined) return undefined;
          acceptedPartyInvitation = true;
          return {
            acts: [{ reply: { message: invitation.id, accept: true } }],
            action: { wait: { minutes: 1 } },
          };
        }
        if (observation.self.party === undefined || observation.self.party === null) return undefined;
        return { acts: [], action: { wait: { minutes: 1 } } };
      }
      case "forced-disconnect":
        throw new Error("the forced-disconnect task requires the live gateway harness");
    }
  };
}

function nearestEndpoint(observation: Observation, start: LocationId, first: LocationId, second: LocationId): LocationId | undefined {
  const firstPath = pathTo(observation, start, first);
  const secondPath = pathTo(observation, start, second);
  if (firstPath === undefined) return secondPath === undefined ? undefined : second;
  if (secondPath === undefined || firstPath.length <= secondPath.length) return first;
  return second;
}

function nextStep(observation: Observation, start: LocationId, destination: LocationId): LocationId | undefined {
  return pathTo(observation, start, destination)?.[0];
}

function pathTo(observation: Observation, start: LocationId, destination: LocationId): LocationId[] | undefined {
  if (start === destination) return [];
  const routes = observation.map.ways.filter((way) => way.open);
  const previous = new Map<LocationId, LocationId | undefined>([[start, undefined]]);
  const pending: LocationId[] = [start];
  for (let index = 0; index < pending.length; index += 1) {
    const location = pending[index];
    if (location === undefined) continue;
    for (const way of routes) {
      const neighbor = way.from === location ? way.to : way.to === location ? way.from : undefined;
      if (neighbor === undefined || previous.has(neighbor)) continue;
      previous.set(neighbor, location);
      pending.push(neighbor);
      if (neighbor === destination) {
        const path: LocationId[] = [];
        let current = destination;
        while (current !== start) {
          path.unshift(current);
          const parent = previous.get(current);
          if (parent === undefined) return undefined;
          current = parent;
        }
        return path;
      }
    }
  }
  return undefined;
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
  return () => undefined;
}

function battleTurn(observation: Observation, react: boolean): Turn | undefined {
  const battle = observation.battle;
  if (battle === undefined || battle === null) {
    return undefined;
  }
  const optionIndex = react
    ? battle.options.findIndex((option) => isDefensive(option.ability))
    : battle.options.findIndex((option) => !isDefensive(option.ability));
  if (optionIndex < 0) return undefined;
  const selected = optionIndex;
  const option = battle.options[selected];
  const source = option?.sources[0];
  if (option === undefined || source === undefined) return undefined;
  const target = battle.target_groups[option.target_group]?.[0]?.actor ?? null;
  return {
    acts: [],
    action: { "battle-move": { option: selected, instance: source.instance, target } },
  };
}

export function isDefensive(ability: string): boolean {
  return /guard|brace|dodge|block|parry|evade|counter/i.test(ability);
}

function routeKey(way: { readonly from: number; readonly to: number }): string {
  return way.from < way.to ? `${way.from}:${way.to}` : `${way.to}:${way.from}`;
}

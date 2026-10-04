import type { ItemId, LocationId, PlayerId } from "./generated/index.js";

/**
 * IDs are branded numbers in TypeScript so that a `PlayerId` can never be
 * passed where a `LocationId` is expected. Values decoded from the simulation
 * already carry the right type; these constructors are for tests, fixtures and
 * user input that has been validated.
 */
export const playerId = (n: number): PlayerId => n as PlayerId;
export const locationId = (n: number): LocationId => n as LocationId;
export const itemId = (n: number): ItemId => n as ItemId;

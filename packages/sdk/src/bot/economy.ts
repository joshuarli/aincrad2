import type { ItemKindId, Observation, Turn, VendorId } from "../raw/generated";
import { actorCanChoose, ready, type BotResult, type ObservationEvidence } from "./types";

export interface PurchaseEvidence {
  readonly vendor: Observation["here"]["vendors"][number];
  readonly item: ItemKindId;
  readonly quantity: number;
  readonly unitPrice: number;
  readonly totalPrice: number;
  readonly wallet: number;
}

export type EconomyDecision = BotResult<Turn, ObservationEvidence<PurchaseEvidence>>;

export function buyFromVisibleVendor(
  observation: Observation,
  vendorId: VendorId,
  item: ItemKindId,
  quantity: number,
): EconomyDecision {
  const unavailable = actorCanChoose(observation);
  if (unavailable !== undefined) return { status: "refused", failure: unavailable };
  if (!Number.isInteger(quantity) || quantity < 1 || quantity > 65_535) {
    return { status: "refused", failure: { kind: "invalid-quantity" } };
  }
  const vendor = observation.here.vendors.find((candidate) => candidate.vendor === vendorId);
  if (vendor === undefined) return { status: "refused", failure: { kind: "vendor-not-visible" } };
  const quote = vendor.stock.find((candidate) => candidate.kind === item);
  if (quote === undefined) return { status: "refused", failure: { kind: "quote-not-offered" } };
  const totalPrice = quote.buy_price * quantity;
  if (!Number.isSafeInteger(totalPrice)) return { status: "refused", failure: { kind: "invalid-quantity" } };
  if (totalPrice > observation.self.col) return { status: "refused", failure: { kind: "unaffordable" } };
  return ready(
    { acts: [{ buy: { vendor: vendorId, item, qty: quantity } }], action: { wait: { minutes: 1 } } } satisfies Turn,
    {
      observedAt: observation.time,
      observation: { vendor, item, quantity, unitPrice: quote.buy_price, totalPrice, wallet: observation.self.col },
    },
  );
}

export interface SaleEvidence {
  readonly vendor: Observation["here"]["vendors"][number];
  readonly item: ItemKindId;
  readonly quantity: number;
  readonly unitPrice: number;
  readonly totalPrice: number;
  readonly available: number;
}

export type SaleDecision = BotResult<Turn, ObservationEvidence<SaleEvidence>>;

export function sellToVisibleVendor(
  observation: Observation,
  vendorId: VendorId,
  item: ItemKindId,
  quantity: number,
): SaleDecision {
  const unavailable = actorCanChoose(observation);
  if (unavailable !== undefined) return { status: "refused", failure: unavailable };
  if (!Number.isInteger(quantity) || quantity < 1 || quantity > 65_535) {
    return { status: "refused", failure: { kind: "invalid-quantity" } };
  }
  const vendor = observation.here.vendors.find((candidate) => candidate.vendor === vendorId);
  if (vendor === undefined) return { status: "refused", failure: { kind: "vendor-not-visible" } };
  const quote = vendor.stock.find((candidate) => candidate.kind === item);
  if (quote === undefined) return { status: "refused", failure: { kind: "quote-not-offered" } };
  const available = observation.self.inventory
    .filter((entry) => entry.kind === item)
    .reduce((total, entry) => total + entry.qty, 0);
  if (quantity > available) return { status: "refused", failure: { kind: "insufficient-items" } };
  const totalPrice = quote.sell_price * quantity;
  if (!Number.isSafeInteger(totalPrice)) return { status: "refused", failure: { kind: "invalid-quantity" } };
  return ready(
    { acts: [{ sell: { vendor: vendorId, item, qty: quantity } }], action: { wait: { minutes: 1 } } } satisfies Turn,
    { observedAt: observation.time, observation: { vendor, item, quantity, unitPrice: quote.sell_price, totalPrice, available } },
  );
}

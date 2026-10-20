import { buyFromVisibleVendor, sellToVisibleVendor } from "../src/bot/economy";
import { runBotExample, requireBotDecision } from "./bot-runtime";

const result = await runBotExample(({ observation }) => {
  for (const vendor of observation.here.vendors) {
    const purchase = vendor.stock.find((quote) => quote.buy_price <= observation["self"].col);
    if (purchase !== undefined) {
      return requireBotDecision(buyFromVisibleVendor(observation, vendor.vendor, purchase.kind, 1));
    }
    const sale = vendor.stock.find((quote) => observation["self"].inventory.some((entry) => entry.kind === quote.kind && entry.qty > 0));
    if (sale !== undefined) {
      return requireBotDecision(sellToVisibleVendor(observation, vendor.vendor, sale.kind, 1));
    }
  }
  throw new Error("no visible vendor quote can support a trade");
});

console.log(JSON.stringify(result));

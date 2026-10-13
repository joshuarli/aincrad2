/* views/self.js: the screens about the person and their goods, in the open folio: You, Pack, Shop, Policy, Make, Home (review3/f 07-you, 08-pack, 09-shop;
   Policy, Make and Home extend the same system), and the acts behind them. Everything shown is a row of G.data (data.js) or G.self (data-self.js, whose header says where each row came from); nothing is invented.

   State: this lane keeps one slice, s.self = { slots, armorWear, plus, home, made }, created when an act first needs it (a view reads it with defaults).
     slots      [{skill, since} | null] x 3   the skill in each slot; `since` is the count of won fights when it was slotted (a skill grows only while slotted)
     armorWear  {head, torso, arms, legs, shield}  durability of what is worn (the weapon in hand keeps s.weaponWear)    plus {weapon}  the temper of the weapon in hand
     home       {id, name, tenure, paidThrough, store: [{item, qty, ...}]} | null          made  the last thing the person made
   Where things are kept (the sim's own rule): remedies, food, drink, ingredients and seeds are the pantry (s.pantry, the belt is a view of it: s.belt hangs
   some of the same stock within reach); spare gear, tools, books and a hunt's materials are s.pack; the weapon in hand and what is worn are s.equipment.
   Places in the pack (the sim's household rules): a spare piece of gear or a book is one; a remedy takes a place for every three; any other stack a place for
   every ten; a bulk stock (hide, bone) a place for every twenty units. The weapon in hand and what is worn take none.

   Acts: set-skill-slot {slot, skill}, buy {vendor, item, qty}, sell {vendor, item, qty}, repair {vendor, target}, upgrade {vendor}, equip {item, at}, use {item},
         consume {item}, belt {item, on}, stow {item, qty, at}, take {item, qty, at}, set-policy {...} (replaces the core act: it also takes tavern_talk),
         make {recipe}, rent {dwelling}, move-out {}.  It also wraps two core acts: `battle-move` (a draught drunk in a fight leaves the pantry as well as the belt, as the
         sim does) and `hunt` (a hunt fought by habit drinks a draught when health ends below potion_below, which is the reflex the policy sets).
*/
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data, X = () => G.self;

    // ---- the slice and small readers --------------------------------------------------------------------------------------------
    const fresh = () => ({ slots: [{ skill: 'combat', since: 0 }, null, null], armorWear: {}, plus: { weapon: 0 }, home: null, made: null });
    const mine = (s) => s.self || fresh();
    const own = (s) => (s.self = s.self || fresh());
    const wins = (s) => s.journal.filter((j) => /brought down/.test(j.text)).length;
    // Combat grew by 6 of 1,000 in each hunt won (the captured plays: 6, 12, 18); no other skill was practised in them.
    const COMBAT_PER_WIN = 6;
    const profOf = (s, slot) => (slot && slot.skill === 'combat' ? COMBAT_PER_WIN * Math.max(0, wins(s) - slot.since) : 0);
    const word = (scale, v) => { let w = scale.below; for (const [r, name] of scale.rungs) if (v >= r) w = name; return w; };
    const roman = (n) => ['', 'I', 'II', 'III', 'IV', 'V'][n] || String(n);
    const partName = (p) => fmt.cap(String(p).replace(/-/g, ' '));
    const at = (t) => `${fmt.clock(t)} on day ${fmt.day(t)}`;

    const kindOf = (n) => X().kinds[n] || (X().dishes[n] ? 'food' : 'unclassified');
    const rarityOf = (n) => X().rarity[n] || (/Practice /.test(n) ? 'poor' : 'common');
    const isGear = (n) => !!X().gear[n];
    const SPARE = new Set(['weapon', 'armor', 'book', 'page']);
    const FOOD = new Set(['food', 'drink', 'ingredient', 'seed']);       // kept in the pantry
    const goesToPantry = (n) => FOOD.has(kindOf(n)) || kindOf(n) === 'consumable';
    const STOCK = () => X().stocks;                                        // loot name -> bulk stock
    const PACK_PLACES = () => D().start.packPlaces;

    // The places a list of {item, qty} takes, by the sim's household rules (see the header).
    function placeCount(entries) {
        let n = 0; const units = {};
        for (const e of entries) {
            const stock = STOCK()[e.item];
            if (stock) { units[stock] = (units[stock] || 0) + e.qty; continue; }
            const k = kindOf(e.item);
            n += SPARE.has(k) ? e.qty : Math.ceil(e.qty / (k === 'consumable' ? 3 : 10));
        }
        return n + Object.values(units).reduce((t, u) => t + Math.ceil(u / 20), 0);
    }
    const packUsed = (s) => placeCount([...s.pack, ...s.pantry]);
    G.packPlaces = (s) => ({ used: packUsed(s), max: PACK_PLACES() });   // the rail may read this instead of counting entries
    const stockUnits = (s, stock) => s.pack.filter((e) => STOCK()[e.item] === stock).reduce((t, e) => t + e.qty, 0);
    const pantryQty = (s, n) => s.pantry.filter((e) => e.item === n).reduce((t, e) => t + e.qty, 0);
    const heldQty = (s, n) => pantryQty(s, n) + s.pack.filter((e) => e.item === n).reduce((t, e) => t + e.qty, 0);
    const wornNames = (s) => Object.values(s.equipment).filter(Boolean);
    const maxOf = (n) => (X().gear[n] || {}).integrity || 100;
    const slotKey = (g) => (g.slot === 'main-hand' ? 'weapon' : g.slot);
    const SLOTS = [['weapon', 'Weapon'], ['head', 'Head'], ['torso', 'Torso'], ['arms', 'Arms'], ['legs', 'Legs'], ['shield', 'Shield']];
    const wearOf = (s, key) => (key === 'weapon' ? s.weaponWear : mine(s).armorWear[key] ?? maxOf(s.equipment[key]));
    const plusOf = (s) => (mine(s).plus || {}).weapon || 0;
    const weaponLabel = (s) => `${s.equipment.weapon}${plusOf(s) ? ' +' + plusOf(s) : ''}`;

    // ---- the vendors of the place ----------------------------------------------------------------------------------------------
    const vendorsAt = (s) => D().places[s.loc].vendors;
    const vendorKind = (v) => v.slug.split('-').pop();
    const vendorLabel = (s, v) => {
        const k = vendorKind(v);
        if (k === 'tavern') return X().taverns[D().places[s.loc].name] || 'The tavern';
        return { grocer: 'The grocer', general: 'The general store', potions: 'The potion seller', smith: 'The smith' }[k] || fmt.cap(k);
    };
    const GROUPS = [['weapon', 'Weapons'], ['armor', 'Armor'], ['consumable', 'Remedies and field tools'], ['tool', 'Tools'], ['book', 'Books'], ['page', 'Pages'], ['drink', 'Drinks'], ['ingredient', 'Ingredients'],
        ['seed', 'Seeds and cuttings'], ['material', 'Materials'], ['unclassified', 'Other wares']];

    // ---- conditions --------------------------------------------------------------------------------------------------------------
    function addCondition(s, key, grade) {
        const def = D().conditions[key];
        s.conditions = s.conditions.filter((c) => c.key !== key);
        s.conditions.push({ key, grade, until: def.lasts ? s.t + def.lasts : 1e9 });
    }
    const hasCondition = (s, key) => s.conditions.some((c) => c.key === key && c.until > s.t);

    // =====================================================================================================================================
    // ACTS
    // =====================================================================================================================================
    // ---- skills -----------------------------------------------------------------------------------------------------------------
    G.defineAct('set-skill-slot', (s, a, api) => {
        const slot = Number(a.slot), skill = a.skill, me = own(s);
        if (![0, 1, 2].includes(slot)) throw api.fail('invalid-params', `There is no slot ${a.slot}. A person has three.`);
        if (slot === 2 && s.level < 2) throw api.fail('invalid-params', 'The third slot opens at level 2.', `You are level ${s.level}. Nothing changed.`);
        if (!X().skills.includes(skill)) throw api.fail('invalid-params', `${skill} is not a skill the pack knows.`);
        if (me.slots.some((x, i) => x && x.skill === skill && i !== slot)) throw api.fail('invalid-params', `${fmt.cap(skill)} is already in another slot.`, 'A skill sits in one slot at a time. Nothing changed.');
        const old = me.slots[slot];
        if (old && old.skill === skill) return {};
        me.slots[slot] = { skill, since: wins(s) };
        const lost = old ? `${fmt.cap(old.skill)} left slot ${slot + 1}; what it had learned is erased.` : '';
        return { feed: `Slotted ${fmt.cap(skill)} in slot ${slot + 1}${old ? `, replacing ${fmt.cap(old.skill)}` : ''}.`, kind: 'event' };
    });

    // ---- buying and selling -----------------------------------------------------------------------------------------------------
    function vendorOf(s, api, slug) {
        const v = vendorsAt(s).find((x) => x.slug === slug);
        if (!v) throw api.fail('not-allowed-here', 'No such merchant stands where you are.', 'Nothing was spent.');
        return v;
    }
    function addPantry(s, n, qty, grade) {
        const e = s.pantry.find((x) => x.item === n && x.grade === grade);
        if (e) e.qty += qty; else s.pantry.push({ item: n, grade, qty });
    }
    function addPack(s, n, qty, extra) {
        if (SPARE.has(kindOf(n))) { for (let i = 0; i < qty; i++) s.pack.push({ item: n, qty: 1, ...(isGear(n) ? { wear: maxOf(n) } : {}), ...extra }); return; }
        const e = s.pack.find((x) => x.item === n);
        if (e) e.qty += qty; else s.pack.push({ item: n, qty });
    }
    // Takes `qty` of something held out of the pantry or the pack (the belt follows the pantry); false if there is not that much.
    function removeHeld(s, n, qty) {
        if (heldQty(s, n) < qty) return false;
        let need = qty;
        for (const list of [s.pantry, s.pack]) {
            for (const e of list.filter((x) => x.item === n)) { const t = Math.min(e.qty, need); e.qty -= t; need -= t; }
            for (let i = list.length - 1; i >= 0; i--) if (list[i].qty <= 0) list.splice(i, 1);
        }
        const hung = s.belt.find((b) => b.item === n);
        if (hung) { hung.qty = Math.min(hung.qty, pantryQty(s, n)); if (hung.qty <= 0) s.belt.splice(s.belt.indexOf(hung), 1); }
        return true;
    }
    G.defineAct('buy', (s, a, api) => {
        const v = vendorOf(s, api, a.vendor), n = a.item, qty = a.qty === undefined ? 1 : Number(a.qty);
        const row = v.sells.find(([name]) => name === n);
        if (!row) throw api.fail('missing-items', `${vendorLabel(s, v)} does not sell ${n}.`, 'Nothing was spent.');
        if (!(Number.isInteger(qty) && qty >= 1 && qty <= 99)) throw api.fail('invalid-params', 'Buy one to ninety-nine at a time.');
        const cost = row[1] * qty;
        if (s.col < cost) throw api.fail('insufficient-col', `${n} is ${row[1]} col${qty > 1 ? ' each' : ''}; you have ${s.col}.`, `You are ${cost - s.col} col short. Nothing was spent.`);
        const used = packUsed(s), max = PACK_PLACES();
        // The shop lets food and drink into the pantry without asking for room (the sim does); everything else must fit.
        if (!FOOD.has(kindOf(n))) {
            const after = placeCount([...s.pack, ...s.pantry, { item: n, qty }]);
            if (after > Math.max(max, used)) throw api.fail('no-room', `There is no room in your pack for ${n}${qty > 1 ? ' ×' + qty : ''}.`, `${used} of ${max} places are taken. Stow, sell or use something first. Nothing was spent.`);
        }
        s.col -= cost;
        if (goesToPantry(n)) addPantry(s, n, qty, 2); else addPack(s, n, qty);
        return { feed: `Bought ${n}${qty > 1 ? ' ×' + qty : ''} for ${cost} col.`, kind: 'buy' };
    });
    G.defineAct('sell', (s, a, api) => {
        const v = vendorOf(s, api, a.vendor), n = a.item, qty = a.qty === undefined ? 1 : Number(a.qty);
        const row = v.buys.find(([name]) => name === n);
        if (!row) throw api.fail('missing-items', `${vendorLabel(s, v)} does not buy ${n}.`, 'It buys: ' + v.buys.map(([name, c]) => `${name} ${c} col`).join(', ') + '.');
        // The weapon in hand is not for sale (the sim answers missing-items for the only blade held).
        if (!(Number.isInteger(qty) && qty >= 1) || heldQty(s, n) < qty) throw api.fail('missing-items', `You hold no spare ${n}${qty > 1 ? ' ×' + qty : ''} to sell.`, s.equipment.weapon === n ? 'The one in your hand is not for sale.' : 'Nothing was sold.');
        removeHeld(s, n, qty);
        s.col += row[1] * qty;
        return { feed: `Sold ${n}${qty > 1 ? ' ×' + qty : ''} for ${row[1] * qty} col.`, kind: 'buy' };
    });

    // ---- the shop's work on a piece: a repair mends to the share the pack's shops are good for, a smith tempers --------------------
    function pieceAt(s, target) {
        const me = mine(s);
        if (target === 'weapon') return { name: s.equipment.weapon, get: () => s.weaponWear, set: (v) => { s.weaponWear = v; } };
        if (SLOTS.some(([k]) => k === target) && s.equipment[target]) return { name: s.equipment[target], get: () => wearOf(s, target), set: (v) => { own(s).armorWear[target] = v; } };
        const m = /^pack:(\d+)$/.exec(String(target)), e = m && s.pack[Number(m[1])];
        if (e && isGear(e.item)) return { name: e.item, get: () => e.wear ?? maxOf(e.item), set: (v) => { e.wear = v; } };
        return null;
    }
    const mendTo = (n) => Math.floor((maxOf(n) * X().smith.repairTo) / 1000);
    G.defineAct('repair', (s, a, api) => {
        const v = vendorOf(s, api, a.vendor), piece = pieceAt(s, a.target);
        if (!piece) throw api.fail('missing-items', 'You hold no such piece to mend.', 'Nothing was spent.');
        const fee = v.repair;
        if (s.col < fee) throw api.fail('insufficient-col', `${vendorLabel(s, v)} mends for ${fee} col; you have ${s.col}.`, `You are ${fee - s.col} col short. Nothing was spent.`);
        const before = piece.get(), to = mendTo(piece.name);
        s.col -= fee;
        piece.set(Math.max(before, to));
        const now = piece.get();
        return { feed: now > before ? `Mended ${piece.name}, ${before} to ${now} of ${maxOf(piece.name)}, for ${fee} col.` : `Paid ${fee} col to have ${piece.name} looked over: at ${before}, past what a shop mends (${to}).`, kind: 'buy' };
    });
    const nextQuote = (s) => X().smith.quotes[String(plusOf(s) + 1)] || null;
    G.defineAct('upgrade', (s, a, api) => {
        const v = vendorOf(s, api, a.vendor);
        if (v.slug !== X().smith.vendor) throw api.fail('not-allowed-here', `${vendorLabel(s, v)} does not temper blades.`, 'Only a smith does. Nothing was spent.');
        const plus = plusOf(s) + 1, q = X().smith.quotes[String(plus)];
        if (!q) throw api.fail('not-allowed-here', `The smith has quoted nothing past +${plus - 1} in the plays this prototype was captured from.`, 'Nothing was spent.');
        if (!q.tried) throw api.fail('not-allowed-here', `A temper to +${plus} was quoted (${q.col} col and ${q.stock} ${q.units}, "${q.odds}") but never tried in the captured plays, so the prototype cannot say what comes of it.`, 'Nothing was spent.');
        if (s.col < q.col) throw api.fail('insufficient-col', `A temper to +${plus} is ${q.col} col; you have ${s.col}.`, `You are ${q.col - s.col} col short. Nothing was spent.`);
        const have = stockUnits(s, q.stock);
        if (have < q.units) throw api.fail('missing-items', `A temper to +${plus} takes ${q.units} ${q.stock}; you hold ${have}.`, 'Hunt for hides, then come back. Nothing was spent.');
        let need = q.units;
        for (const e of s.pack.filter((x) => STOCK()[x.item] === q.stock)) { const t = Math.min(e.qty, need); e.qty -= t; need -= t; }
        s.pack = s.pack.filter((e) => e.qty > 0);
        s.col -= q.col;
        own(s).plus.weapon = plus;
        return { feed: `Tempered ${s.equipment.weapon} to +${plus} for ${q.col} col and ${q.units} ${q.stock}.`, kind: 'buy', journal: `${D().me.name} had ${s.equipment.weapon} tempered to +${plus} at Tolbana.` };
    });

    // ---- wearing, using, hanging on the belt --------------------------------------------------------------------------------------
    G.defineAct('equip', (s, a, api) => {
        const i = a.at !== undefined ? Number(a.at) : s.pack.findIndex((e) => e.item === a.item), e = s.pack[i], me = own(s);
        if (!e || e.item !== a.item) throw api.fail('missing-items', `You do not hold ${a.item} to put on.`);
        const g = X().gear[a.item];
        if (!g) throw api.fail('invalid-params', `${a.item} is not worn or wielded.`);
        const key = slotKey(g), old = s.equipment[key];
        let oldWear, oldPlus = 0;
        if (key === 'weapon') { oldWear = s.weaponWear; oldPlus = me.plus.weapon || 0; s.weaponWear = e.wear ?? maxOf(a.item); me.plus.weapon = e.plus || 0; }
        else { oldWear = me.armorWear[key]; me.armorWear[key] = e.wear ?? maxOf(a.item); }
        s.pack.splice(i, 1);
        if (old) s.pack.push({ item: old, qty: 1, wear: oldWear ?? maxOf(old), ...(oldPlus ? { plus: oldPlus } : {}) });
        s.equipment[key] = a.item;
        return { feed: `Equipped ${a.item}${old ? `, replacing ${old}` : ''}.`, kind: 'event' };
    });
    G.defineAct('use', (s, a, api) => {
        const n = a.item, r = X().remedies[n];
        if (!r) throw api.fail('invalid-params', `${n} is not a remedy.`, 'Foods are eaten with consume.');
        if (!pantryQty(s, n)) throw api.fail('missing-items', `You hold no ${n}.`);
        const bits = [], def = r.condition && D().conditions[r.condition];
        if (r.heals) {
            // A quick draught on top of another still at work gives back three tenths, in the pack's own rule.
            const full = r.kind === 'quick-draught' && hasCondition(s, 'draught-sick') ? Math.floor((r.heals * 3) / 10) : r.heals;
            const heal = Math.min(full, s.hpMax - s.hp);
            s.hp += heal; bits.push(`${heal} health back${full < r.heals ? ' (another draught was still at work)' : ''}`);
            if (r.kind === 'quick-draught') addCondition(s, 'draught-sick', 0);
            if (r.kind === 'slow-draught') bits.push('a steeped draught works over hours; the prototype lets all of it land now');
        }
        if (r.eases) { s.stress = Math.max(0, s.stress - r.eases); bits.push(`${r.eases} stress eased`); }
        if (def) {
            addCondition(s, r.condition, 2);
            bits.push(def.title.toLowerCase());
            // Dressings and salves quicken what is mending; the pack gives their rate in thousandths per grade of the remedy.
            if (def.mending && s.injuries.length) { s.injuries.forEach((i) => { i.mendsAt = s.t + Math.round((i.mendsAt - s.t) * 1000 / (1000 + def.mending * 2)); }); bits.push('wounds mend sooner'); }
        }
        if (!bits.length) throw api.fail('invalid-params', `The prototype has no effect captured for ${n}.`, 'It stays in the pack.');
        removeHeld(s, n, 1);
        return { feed: `Used ${n}: ${bits.join(', ')}.`, kind: 'event' };
    });
    G.defineAct('consume', (s, a, api) => {
        const n = a.item, k = kindOf(n);
        if (!pantryQty(s, n)) throw api.fail('missing-items', `You hold no ${n}.`);
        if (k !== 'food' && k !== 'drink') throw api.fail('invalid-params', `${n} is not eaten or drunk as it is.`, k === 'ingredient' ? 'Cook it first (Make).' : 'It is not food.');
        const e = s.pantry.find((x) => x.item === n);
        const grade = e.grade;
        removeHeld(s, n, 1);
        if (k === 'food') {
            // A meal sets the person's hunger back to the start of the well-fed run, at the grade of the dish (a plainer dish lowers the grade).
            s.conditions = s.conditions.filter((c) => !['well-fed', 'peckish', 'hungry'].includes(c.key));
            s.conditions.push({ key: 'well-fed', grade, until: s.t + D().conditions['well-fed'].lasts });
        }
        return { feed: `${k === 'food' ? 'Ate' : 'Drank'} ${n}.`, kind: 'event' };
    });
    G.defineAct('belt', (s, a, api) => {
        const n = a.item, hung = s.belt.find((b) => b.item === n);
        if (a.on === false) {
            if (!hung) throw api.fail('missing-items', `${n} does not hang on your belt.`);
            s.belt.splice(s.belt.indexOf(hung), 1);
            return { feed: `Took ${n} off the belt.`, kind: 'event' };
        }
        if (kindOf(n) !== 'consumable') throw api.fail('invalid-params', `${n} is not a remedy or field tool; only those hang on the belt.`);
        if (!pantryQty(s, n)) throw api.fail('missing-items', `You hold no ${n} to hang.`);
        if (hung) { hung.qty = pantryQty(s, n); return {}; }
        if (s.belt.length >= D().start.beltPlaces) throw api.fail('no-room', `The belt has ${D().start.beltPlaces} places and all are taken.`, 'One kind of remedy to a place. Take something down first.');
        s.belt.push({ item: n, grade: 2, qty: pantryQty(s, n) });
        return { feed: `Hung ${n} on the belt.`, kind: 'event' };
    });

    // ---- the home's store ------------------------------------------------------------------------------------------------------------
    const homeIn = (s) => mine(s).home;
    const storePlaces = (h) => ({ 'let-room': 4, lease: 10 }[h.tenure]);
    function needHome(s, api) {
        const h = own(s).home;
        if (!h) throw api.fail('not-allowed-here', 'You have no home to keep goods in.', 'Rent a place first (Home).');
        if (s.loc !== 0) throw api.fail('not-allowed-here', `Your home is in ${D().places[0].name}; you are in ${D().places[s.loc].name}.`);
        return h;
    }
    G.defineAct('stow', (s, a, api) => {
        const h = needHome(s, api), n = a.item, qty = a.qty === undefined ? 1 : Number(a.qty);
        if (!(Number.isInteger(qty) && qty >= 1) || heldQty(s, n) < qty) throw api.fail('missing-items', `You do not hold ${n}${qty > 1 ? ' ×' + qty : ''} to stow.`);
        if (wornNames(s).includes(n) && heldQty(s, n) < 1) throw api.fail('missing-items', 'What you wear or wield cannot be stowed.');
        const extra = a.at !== undefined && s.pack[Number(a.at)] ? { wear: s.pack[Number(a.at)].wear, plus: s.pack[Number(a.at)].plus } : {};
        if (placeCount([...h.store, { item: n, qty }]) > storePlaces(h)) throw api.fail('no-room', `Your store has ${storePlaces(h)} places and ${n} would not fit.`, `${placeCount(h.store)} are taken. Take something out first.`);
        if (a.at !== undefined && s.pack[Number(a.at)] && s.pack[Number(a.at)].item === n) s.pack.splice(Number(a.at), 1); else removeHeld(s, n, qty);
        const e = h.store.find((x) => x.item === n && !SPARE.has(kindOf(n)));
        if (e) e.qty += qty; else h.store.push({ item: n, qty, ...extra });
        return { feed: `Stowed ${n}${qty > 1 ? ' ×' + qty : ''} at ${h.name}.`, kind: 'event' };
    });
    G.defineAct('take', (s, a, api) => {
        const h = needHome(s, api), n = a.item, qty = a.qty === undefined ? 1 : Number(a.qty);
        const i = a.at !== undefined ? Number(a.at) : h.store.findIndex((e) => e.item === n), e = h.store[i];
        if (!e || e.item !== n || e.qty < qty) throw api.fail('missing-items', `Your store holds no ${n}${qty > 1 ? ' ×' + qty : ''}.`);
        if (!FOOD.has(kindOf(n)) && placeCount([...s.pack, ...s.pantry, { item: n, qty }]) > Math.max(PACK_PLACES(), packUsed(s))) throw api.fail('no-room', `There is no room in your pack for ${n}.`, `${packUsed(s)} of ${PACK_PLACES()} places are taken.`);
        e.qty -= qty; if (e.qty <= 0) h.store.splice(i, 1);
        if (goesToPantry(n)) addPantry(s, n, qty, 2); else addPack(s, n, qty, { wear: e.wear, plus: e.plus });
        return { feed: `Took ${n}${qty > 1 ? ' ×' + qty : ''} from the store.`, kind: 'event' };
    });

    // ---- policy ------------------------------------------------------------------------------------------------------------------------------
    // Replaces the core act of the same name only to take tavern_talk too (the protocol's seven fields); the rest is unchanged.
    G.defineAct('set-policy', (s, a, api) => {
        const allowed = { fights: ['habit', 'by-hand'], encounters: ['avoid-stronger', 'take-weaker', 'always-fight'], lodging: ['rough', 'bunk', 'room'], share: ['open', 'guarded', 'secretive'] };
        const said = [];
        for (const [k, v] of Object.entries(a)) {
            if (allowed[k]) { if (!allowed[k].includes(v)) throw api.fail('invalid-params', `${k} cannot be ${v}.`); }
            else if (k === 'potion_below' || k === 'retreat_below') { if (!(Number.isInteger(v) && v >= 0 && v <= 1000)) throw api.fail('invalid-params', `${k} is thousandths of health, 0 to 1000.`); }
            else if (k === 'tavern_talk') { if (!(Number.isInteger(v) && v >= 1 && v <= 4)) throw api.fail('invalid-params', 'tavern_talk is conversations a session, one to four.'); }
            else throw api.fail('invalid-params', `${k} is not a policy field.`);
            s.policy[k] = v;
            said.push(`${k.replace(/_/g, ' ')} ${typeof v === 'number' && k !== 'tavern_talk' ? v / 10 + '%' : v}`);
        }
        return said.length ? { feed: `Policy: ${said.join(', ')}.`, kind: 'event' } : {};
    });

    // A draught drunk in a fight comes off the belt; the sim holds one stock, so the pantry gives it up too.
    const fightMove = G.acts['battle-move'];
    G.defineAct('battle-move', (s, a, api) => {
        const beltQty = () => s.belt.filter((b) => b.item === 'Herbal Draught').reduce((t, b) => t + b.qty, 0);
        const before = beltQty(), pantryBefore = pantryQty(s, 'Herbal Draught');
        const out = fightMove(s, a, api);
        const drank = before - beltQty();
        if (drank > 0 && pantryQty(s, 'Herbal Draught') === pantryBefore) removeHeld(s, 'Herbal Draught', drank);
        return out;
    });
    // A hunt fought by habit never waits for the person; the reflex that acts for them afterwards is the draught: health below potion_below, and one is held.
    const huntAct = G.acts.hunt;
    G.defineAct('hunt', (s, a, api) => {
        const out = huntAct(s, a, api);
        if (s.dead || s.fight || !s.result || s.result.kind !== 'hunt' || !s.result.habit || s.policy.fights !== 'habit') return out;
        const share = (1000 * s.hp) / s.hpMax;
        if (share < s.policy.potion_below && pantryQty(s, 'Herbal Draught') > 0) {
            const r = X().remedies['Herbal Draught'], heal = Math.min(r.heals, s.hpMax - s.hp);
            const pct = Math.round(share / 10);
            s.hp += heal; removeHeld(s, 'Herbal Draught', 1); addCondition(s, 'draught-sick', 0);
            s.result.drank = { at: pct, heal };
            return { ...out, entries: [...(out.entries || []), { text: `Your habit drank Herbal Draught at ${pct}% health: ${heal} back.`, kind: 'event' }] };
        }
        return out;
    });

    // ---- making ----------------------------------------------------------------------------------------------------------------------------
    const recipe = (slug) => X().fare.find((r) => r.slug === slug);
    const stationAt = (s, name) => D().places[s.loc].stations.find((x) => x.name === name);
    const buyable = (s, ing) => { for (const v of vendorsAt(s)) { const r = v.sells.find(([n]) => n === ing); if (r) return r[1]; } return null; };
    G.defineAct('make', (s, a, api) => {
        const r = recipe(a.recipe);
        if (!r) throw api.fail('invalid-params', `${a.recipe} is not plain fare. Skilled work needs a slotted craft and a recipe from a book; you hold none.`);
        const st = stationAt(s, r.station);
        if (!st) throw api.fail('not-allowed-here', `There is no ${r.station} at ${D().places[s.loc].name}.`, 'Plain fare is cooked at a kitchen or a campfire.');
        const lacking = r.ingredients.filter(([n, q]) => pantryQty(s, n) < q);
        if (lacking.length) throw api.fail('missing-items', `${r.makes} needs ${lacking.map(([n, q]) => `${n}${q > 1 ? ' ×' + q : ''}`).join(', ')}.`,
            lacking.some(([n]) => buyable(s, n) === null) ? 'Some of it is not sold here.' : 'The grocer sells them. Nothing was spent.');
        if (s.col < st.fee) throw api.fail('insufficient-col', `The ${r.station} here is ${st.fee} col; you have ${s.col}.`, 'Nothing was spent.');
        r.ingredients.forEach(([n, q]) => removeHeld(s, n, q));
        s.col -= st.fee;
        addPantry(s, r.makes, r.servings, 1);
        own(s).made = { recipe: r.slug, t: s.t + r.minutes, minutes: r.minutes, servings: r.servings, fee: st.fee, at: s.loc };
        return { minutes: r.minutes, feed: `Made ${r.makes}, ${r.servings} servings, at the ${r.station}${st.fee ? ` for ${st.fee} col` : ''}.`, kind: 'make', journal: `${D().me.name} cooked ${r.makes} at ${D().places[s.loc].name}.` };
    });

    // ---- a home ---------------------------------------------------------------------------------------------------------------------------------
    G.defineAct('rent', (s, a, api) => {
        const d = X().dwellings.find((x) => x.id === Number(a.dwelling)), me = own(s);
        if (!d) throw api.fail('invalid-params', `There is no dwelling ${a.dwelling}.`);
        if (s.loc !== 0) throw api.fail('not-allowed-here', `${d.name} is in ${D().places[0].name}; you are in ${D().places[s.loc].name}.`, 'A dwelling is taken where it stands. Nothing was spent.');
        if (me.home) throw api.fail('invalid-params', `You already have a home: ${me.home.name}.`, 'Move out first. Nothing was spent.');
        if (s.col < d.col) throw api.fail('insufficient-col', `${d.name} is ${d.col} col now; you have ${s.col}.`, `You are ${d.col - s.col} col short. Nothing was spent.`);
        s.col -= d.col;
        me.home = { id: d.id, name: d.name, tenure: d.tenure, comfort: d.comfort, weekly: d.col, paidThrough: fmt.day(s.t) + 6, rentedAt: s.t, store: [] };
        return { feed: `Rented ${d.name} for ${d.col} col, paid through day ${me.home.paidThrough}.`, kind: 'event', journal: `${D().me.name} took ${d.name} as a home.` };
    });
    G.defineAct('move-out', (s, a, api) => {
        const me = own(s);
        if (!me.home) throw api.fail('not-allowed-here', 'You have no home to give up.');
        if (me.home.store.length) throw api.fail('not-allowed-here', 'Your store still holds goods.', 'Take them out first: what the pack does with goods left behind was not captured.');
        const name = me.home.name; me.home = null;
        return { feed: `Moved out of ${name}.`, kind: 'event', journal: `${D().me.name} gave up ${name}.` };
    });
    // =====================================================================================================================================
    // VIEWS: the open folio's self pages (review3/f 07-you, 08-pack, 09-shop; Policy, Make and Home extend the same system). Each page is the same spread: a plate
    // and what the body holds on the left, the telling and its lines on the right, a gauge or two in the foot. Names carry their card and sheet; every action is a
    // visible button; a list that may be long is a pager or a tail with its one 'All <things>' button.
    // =====================================================================================================================================
    const SKILL_GLYPH = { combat: 'strike', smithing: 'make', searching: 'search', tailoring: 'make', carpentry: 'make', cooking: 'make', mixing: 'gem', fishing: 'explore', 'first-aid': 'heart', foraging: 'explore', stalking: 'hunt', gardening: 'star' };
    const lcFirst = (t) => (t ? t.charAt(0).toLowerCase() + t.slice(1) : t);
    const NUMBER_WORD = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve'];
    const countWord = (n) => NUMBER_WORD[n] || String(n);
    const NOUN = { consumable: 'remedy', tool: 'tool', book: 'book', page: 'page', drink: 'drink', ingredient: 'ingredient', seed: 'seed', material: 'material', food: 'dish', weapon: 'weapon', armor: 'armor' };
    const rarityVar = (n) => `var(--rarity-${rarityOf(n)})`;
    const itemArt = (n) => (D().items[n] ? ui.icon(D().items[n].icon) : '');
    // The one number or two that say what a thing is, in the mocks' lower case.
    const statLine = (n) => {
        const g = X().gear[n], r = X().remedies[n];
        if (g && g.power !== undefined) return `attack ${g.power} · ${g.family} · ${g.hands === 2 ? 'two hands' : 'one hand'}`;
        if (g && g.covers) { const p = g.protection || {}; return `${g.slot} · slash ${p.slash || 0} · pierce ${p.pierce || 0} · blunt ${p.blunt || 0}`; }
        if (r && r.heals) return `heals ${r.heals}`;
        if (r) return fmt.words(r.kind);
        return '';
    };
    // What a ware is, under its name: its numbers, or its rarity and what sort of thing it is.
    const wareNote = (n) => statLine(n) || `${rarityOf(n)} ${NOUN[kindOf(n)] || kindOf(n)}`;

    // 'All <things>' for a list the page draws a part of itself: it registers the list with the shared modal of everything and returns the button that opens it.
    // The entry is { items, render, title, bodyCls?, colW? }; the modal chooses the columns, so every item is shown and nothing scrolls.
    const GRID = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z"/></svg>';
    function registerAll(key, items, o) { ui.alls[`all:${key}`] = { kind: 'list', items, o: { ...o, key }, title: o.title, colW: o.colW || 280 }; return `fold:all:${key}`; }
    function everything(key, items, o) {
        registerAll(key, items, o);
        return raw(`<button type="button" class="btn allbtn" data-key="all-${ui.esc(key)}" data-ref="fold:all:${ui.esc(key)}">${GRID}${ui.esc(o.label)}</button>`);
    }
    // Always-visible tabs in the folio's own type: ui.state['tab:<key>'] holds the choice.
    const folioTabs = (list, key, o = {}) => {
        const on = ui.tab(key, list[0] && list[0].id);
        return html`<div class="tabs${o.cls ? ' ' + o.cls : ''}" data-key="tabs-${key}">${list.map((t) => html`<button type="button" class="${t.id === on ? 'on' : ''}" data-key="tab-${key}-${t.id}" data-ui='${JSON.stringify({ [`tab:${key}`]: t.id })}'>${t.label}${t.count != null ? html`<span class="n">${t.count}</span>` : ''}</button>`)}</div>`;
    };
    const fixTab = (key, ids) => { if (!ids.includes(ui.state[`tab:${key}`])) ui.state[`tab:${key}`] = ids[0]; };
    const factsStrip = (list) => html`<dl class="facts3 sfacts">${list.map(([k, v, o = {}]) => html`<div${o.wide ? raw(' class="wide"') : ''}><dt>${k}</dt><dd${o.col ? raw(' class="col"') : ''}>${v}${o.unit ? html` <span class="u">${o.unit}</span>` : ''}</dd></div>`)}</dl>`;
    const placeCells = (used, max) => html`<span class="cells" data-tip="Places in the pack\n${used} of ${max}${used > max ? '\nOver full: a shop lets food in without asking for room' : ''}" tabindex="0">${Array.from({ length: Math.max(max, used) }, (_, i) => html`<i class="${i < used ? 'on' : ''}${i >= max ? ' over' : ''}"></i>`)}</span>`;
    const SMALL = { size: 'sm', cls: 'sm' };
    const btn = (act, args, label, o = {}) => ui.btn(act, args, label, { cls: 'sm' + (o.cls ? ' ' + o.cls : ''), tip: o.tip, off: o.off });

    // The scenes this lane adds (a 588 x 224 box under the shared sky): the shelves of a shop, and the person's own body with what they wield and hang at the belt.
    ui.scenes.shelf = (k) => {
        const wood = 'color-mix(in srgb, var(--ink) 62%, var(--brass))', plank = 'color-mix(in srgb, var(--ink) 40%, var(--brass))';
        const bottle = (x, y, h, c) => `<g><rect x="${x}" y="${y - h}" width="16" height="${h}" rx="5" style="fill:${c}" opacity=".9"/><rect x="${x + 5}" y="${y - h - 9}" width="6" height="11" rx="2" style="fill:${c}"/><rect x="${x + 4}" y="${y - h - 12}" width="8" height="4" rx="1" style="fill:var(--brass)"/></g>`;
        const scroll = (x, y, w) => `<g><rect x="${x}" y="${y - 22}" width="${w}" height="22" rx="10" style="fill:color-mix(in srgb, var(--col) 30%, #fff)"/><ellipse cx="${x + w}" cy="${y - 11}" rx="5" ry="11" style="fill:color-mix(in srgb, var(--col) 40%, var(--ink))" opacity=".6"/></g>`;
        const book = (x, y, w, h, c) => `<rect x="${x}" y="${y - h}" width="${w}" height="${h}" rx="2" style="fill:${c}"/><rect x="${x + 3}" y="${y - h + 6}" width="${w - 6}" height="3" style="fill:var(--brass)" opacity=".7"/>`;
        const green = 'color-mix(in srgb, var(--hp-high) 70%, var(--ink))', amber = 'color-mix(in srgb, var(--col) 80%, var(--ink))', red = 'color-mix(in srgb, var(--c-battle) 60%, var(--ink))', blue = 'color-mix(in srgb, var(--c-player) 60%, var(--ink))';
        return `<rect width="588" height="224" style="fill:${wood}"/><circle cx="470" cy="20" r="150" fill="url(#${k}-glow)" opacity=".55"/>`
            + `<rect x="0" y="108" width="588" height="9" style="fill:${plank}"/><rect x="0" y="200" width="588" height="9" style="fill:${plank}"/>`
            + `${bottle(30, 108, 40, green)}${bottle(60, 108, 52, amber)}${bottle(92, 108, 36, green)}${scroll(130, 108, 90)}${scroll(228, 108, 70)}${book(316, 108, 22, 64, red)}${book(342, 108, 20, 56, blue)}${book(366, 108, 24, 70, green)}${bottle(420, 108, 46, amber)}${bottle(452, 108, 40, green)}${bottle(486, 108, 54, red)}${bottle(520, 108, 38, amber)}`
            + `${book(28, 200, 26, 70, blue)}${book(58, 200, 22, 60, red)}${book(84, 200, 24, 76, amber)}${scroll(130, 200, 110)}${bottle(262, 200, 44, green)}${bottle(294, 200, 36, amber)}${scroll(340, 200, 80)}${book(440, 200, 24, 68, green)}${book(468, 200, 22, 58, blue)}${book(494, 200, 26, 72, red)}${bottle(540, 200, 40, green)}`;
    };
    ui.scenes.body = (k) => {
        const s = G.state;
        const hang = s && s.belt ? s.belt.slice(0, 4) : [];
        const sword = s && s.equipment && s.equipment.weapon
            ? '<g><path d="M248 150L330 96" style="stroke:color-mix(in srgb, var(--far) 40%, #fff);stroke-width:5;stroke-linecap:round"/><path d="M238 142l14 16" style="stroke:var(--brass);stroke-width:5;stroke-linecap:round"/><circle cx="236" cy="140" r="4" style="fill:var(--brass)"/></g>' : '';
        const bottles = hang.map((b, i) => `<g transform="translate(${236 + i * 22} 190)"><rect x="0" y="0" width="16" height="26" rx="6" style="fill:color-mix(in srgb, var(--hp-high) 70%, var(--ink))" opacity=".95"/><rect x="5" y="-8" width="6" height="10" rx="2" style="fill:color-mix(in srgb, var(--hp-high) 70%, var(--ink))"/><rect x="4" y="-11" width="8" height="4" rx="1" style="fill:var(--brass)"/></g>`).join('');
        return `${ui.scenes.person(k)}${sword}${bottles}`;
    };

    // A dwelling is a thing the person may know of: its card, and its sheet with the one button that rents it.
    ui.know.dwelling = (id) => {
        const d = X().dwellings.find((x) => x.id === Number(id));
        if (!d) return null;
        const s = G.state, mineHome = (s.self || {}).home;
        return {
            kind: 'place', know: 'dwelling', id: d.id, title: d.name,
            tip: [`${d.tenure === 'lease' ? 'A lease' : 'A room to let'} · ${d.comfort}`, `${d.col} col a week · ${d.free} free ${d.free === 1 ? 'bed' : 'beds'}`, d.features.length ? d.features.join(' · ') : ''].filter(Boolean),
            sheet: () => ({ eyebrow: d.tenure === 'lease' ? 'A lease' : 'A room to let', lede: fmt.first(d.text),
                facts: [['Weekly', `${d.col} col`], ['Beds free', String(d.free)], ['Comfort', d.comfort], ['To furnish', `${d.slots} places`]],
                sections: [{ title: 'The drawback', body: [html`<p class="detail">${d.drawback}</p>`] }],
                actions: mineHome && mineHome.id === d.id ? undefined : ui.primary('rent', { dwelling: d.id }, `Rent, ${d.col} col`) }),
        };
    };

    // ---- 07 · You: the simulation's player sheet in a self view -------------------------------------------------------------------------
    // The sheet's grammar: a kind line, the lede, a facts strip, then Life (the lines of the whole life, newest first), the lanes of the life (level, purse, fatigue and
    // stress over the days; the game keeps no karma or fame the person could read, so those lanes are not drawn), Closest (the person's ties) and what they were dealt.
    // The body is the left leaf: its portrait, what is worn and carried, and the seven temperaments with their poles. Exact figures are allowed: it is the person's own sheet.
    //
    // The history the lanes draw is kept here: every act is followed by a snapshot of level, purse, stress and fatigue (s.self.hist, [t, level, col, stress, fatigue]).
    const baseAct = G.act;
    G.act = (name, args) => {
        const pre = G.state;
        if (pre && !pre.dead && pre.seat) { const h = (pre.self = pre.self || fresh()).hist = pre.self.hist || []; if (!h.length) h.push([pre.t, pre.level, pre.col, pre.stress, pre.fatigue]); }
        const r = baseAct(name, args);
        const s = G.state;
        if (s && s.seat && s.self && s.self.hist) {
            const h = s.self.hist, last = h[h.length - 1];
            if (!last || last[1] !== s.level || last[2] !== s.col || last[3] !== s.stress || last[4] !== s.fatigue || last[0] !== s.t) { h.push([s.t, s.level, s.col, s.stress, s.fatigue]); G.save(); G.render(); }
        }
        return r;
    };

    // The life, in the sheet's grammar: dated lines, the minor folded. A hunt's three journal lines are one; hunts of one day on one ground are one line.
    function lifeLines(s) {
        const lines = [], by = new Map();
        const skip = (j) => /^.* fought at |hunted the wilds at .*winning/.test(j.text);
        s.journal.filter((j) => !skip(j)).forEach((j) => {
            const m = /^(.*) brought down (.*) in a hunt at (.*)\.$/.exec(j.text);
            if (m) {
                const key = `${fmt.day(j.t)}|${m[3]}`;
                if (by.has(key)) { const e = by.get(key); e.n += 1; e.foes.push(m[2]); e.t2 = j.t; return; }
                const e = { t: j.t, t2: j.t, n: 1, foes: [m[2]], place: m[3], hunt: true };
                by.set(key, e); lines.push(e); return;
            }
            lines.push({ t: j.t, text: j.text });
        });
        return lines.map((e) => (e.hunt ? { t: e.t, text: e.n === 1 ? `Brought down ${e.foes[0]} in a hunt at ${e.place}.` : `Brought down ${e.n} foes in hunts at ${e.place}: ${[...new Set(e.foes)].join(', ')}.`, brief: e.n === 1 ? undefined : `Brought down ${e.n} foes in hunts at ${e.place}.` } : e));
    }

    // The four lanes of the life on one axis of days: a dotted line while a figure has not moved, a step line when it has, a dot at the figure now, the day line.
    function lanesFigure(s, hist) {
        const W = 598, X0 = 160, X1 = 586, ROW = 22, today = fmt.day(s.t), days = Math.max(7, today + 1), span = days * 1440;
        const x = (t) => (X0 + (Math.min(t, span) / span) * (X1 - X0)).toFixed(1);
        const rows = [
            ['Level', `${s.level}`, hist.map((h) => [h[0], h[1]]), 1, Math.max(2, s.level), 'var(--xp)'],
            ['Purse', `${fmt.n(s.col)} col`, hist.map((h) => [h[0], h[2]]), Math.min(...hist.map((h) => h[2])), Math.max(...hist.map((h) => h[2])), 'var(--col)'],
            ['Fatigue', `${fmt.n(s.fatigue)} / 1,000`, hist.map((h) => [h[0], h[4] === undefined ? s.fatigue : h[4]]), 0, 1000, 'var(--fatigue)'],
            ['Stress', `${s.stress} / 100`, hist.map((h) => [h[0], h[3]]), 0, 100, 'var(--stress)'],
        ];
        const text = (xx, yy, str, o = '') => `<text x="${xx}" y="${yy}"${o} style="font:${o.includes('end') ? '400' : '600'} 15px var(--serif);fill:${o.includes('end') ? 'var(--muted)' : 'var(--ink)'}">${ui.esc(str)}</text>`;
        let svg = '';
        rows.forEach(([label, now, pts, lo, hi, color], i) => {
            const top = i * ROW, y = (v) => (hi === lo ? top + ROW / 2 : top + ROW - 5 - ((v - lo) / (hi - lo)) * (ROW - 10)).toFixed(1);
            if (i % 2 === 1) svg += `<rect x="0" y="${top}" width="${W}" height="${ROW}" style="fill:var(--sunken)" opacity=".5"/>`;
            svg += `<line x1="0" y1="${top + ROW}" x2="${W}" y2="${top + ROW}" style="stroke:var(--rule)"/>`;
            svg += text(4, top + 16, label) + text(150, top + 16, now, ' text-anchor="end"');
            let d = '';
            pts.forEach(([t, v], k) => { d += k === 0 ? `M${x(t)} ${y(v)}` : `H${x(t)}V${y(v)}`; });
            d += `H${X1}`;
            const moved = new Set(pts.map((p) => p[1])).size > 1;
            svg += `<path d="${d}" style="stroke:${color};stroke-width:1.6;fill:none;${moved ? '' : 'stroke-dasharray:2 5;stroke-linecap:round'}" opacity="${moved ? 1 : 0.7}"/>`;
            svg += `<circle cx="${x(s.t)}" cy="${y(pts[pts.length - 1][1])}" r="4" style="fill:${color};stroke:var(--surface);stroke-width:1.5"/>`;
        });
        const bottom = rows.length * ROW, step = days <= 8 ? 1 : Math.ceil(days / 7);
        svg += `<line x1="${x(s.t)}" y1="0" x2="${x(s.t)}" y2="${bottom}" style="stroke:var(--accent);stroke-width:1"/>`;
        for (let d = 0; d <= days; d += step) svg += `<line x1="${x(d * 1440)}" y1="${bottom}" x2="${x(d * 1440)}" y2="${bottom + 4}" style="stroke:var(--muted)"/><text x="${x(d * 1440)}" y="${bottom + 17}" text-anchor="middle" style="font:${d === today ? '600' : '400'} 14px var(--serif);fill:${d === today ? 'var(--accent)' : 'var(--muted)'}">${d}</text>`;
        return raw(`<svg class="lanes" viewBox="0 0 ${W} ${bottom + 22}" role="img" aria-label="Your life on one axis of days: level, purse, fatigue and stress, day 0 to ${days}">${svg}</svg>`);
    }

    // The closest, drawn round the person: one spoke each for up to four names.
    function closestFigure(list) {
        const SPOTS = { 1: [[148, 10, 'start']], 2: [[118, 10, 'end'], [178, 10, 'start']], 3: [[118, 10, 'end'], [178, 10, 'start'], [148, 74, 'start']], 4: [[118, 10, 'end'], [178, 10, 'start'], [118, 70, 'end'], [178, 70, 'start']] };
        const spots = SPOTS[Math.min(4, list.length)] || [];
        const mark = spots.map(([px, py, anchor], i) => `<line x1="148" y1="38" x2="${px}" y2="${py}" style="stroke:var(--c-player);stroke-width:1.4" opacity=".5"/><circle cx="${px}" cy="${py}" r="5" style="fill:var(--tier-0)"/><text x="${px + (anchor === 'end' ? -10 : 10)}" y="${py + 4}" text-anchor="${anchor}" style="font:400 15px var(--serif);fill:var(--c-player)">${ui.esc(list[i].name)}</text>`).join('');
        return raw(`<svg viewBox="8 0 248 82" role="img" aria-label="The ${list.length} you are closest to, around you">${mark}<circle cx="148" cy="38" r="8" style="fill:var(--ink)"/><text x="162" y="54" style="font:italic 400 15px var(--serif);fill:var(--muted)">you</text></svg>`);
    }

    G.views.you = (s, route) => {
        const me = D().me, L = X().scales, sl = mine(s), capped = !D().levels[s.level + 1];
        const hist = sl.hist && sl.hist.length ? sl.hist : [[D().start.t, D().start.level, D().start.col, D().start.stress, D().start.fatigue]];
        const life = [...lifeLines(s), { t: D().start.t, text: `Took the seat at ${D().places[D().start.loc].name}, level ${D().start.level}, ${fmt.n(D().start.col)} col.` }].sort((a, b) => a.t - b.t).reverse();
        const rel = Object.values((s.people && s.people.rel) || {});
        // The ties the person began with, then whoever else they have come to hold close.
        const known = new Set(rel.map((r) => Number(r.id)));
        const closest = rel.concat((D().friends || []).filter((f) => !known.has(f.id)).map((f) => ({ id: f.id, name: f.name, friend: 1, fam: 0, warmth: f.warmth })))
            .sort((a, b) => (b.friend - a.friend) || (b.fam - a.fam));
        const tie = (id) => (D().friends || []).find((f) => f.id === Number(id));
        const conds = s.conditions.filter((c) => c.until > s.t && D().conditions[c.key]);
        const hunger = conds.find((c) => ['well-fed', 'peckish', 'hungry'].includes(c.key));
        const comfort = /comfort food: ([^·]+)$/.exec(me.background);
        const used = packUsed(s), max = PACK_PLACES();
        const comfortName = comfort ? comfort[1].trim().replace(/^./, (c) => c.toUpperCase()) : '';
        const occupation = lcFirst(me.background.split(' · ')[0]);
        const hurtParts = [...new Set(s.injuries.map((i) => i.part.replace(/-/g, ' ')))];
        const armor = ['head', 'torso', 'arms', 'legs'].filter((k) => s.equipment[k]).map((k) => s.equipment[k]);
        const legend = html`<span class="l1"><b class="nm">Your body</b>${hurtParts.length ? `Hurt: the ${hurtParts.join(', ')}.` : 'Unhurt.'} ${armor.length ? `Worn: ${armor.join(', ')}` : 'Nothing is worn'}${s.equipment.shield ? `, and ${s.equipment.shield} is held.` : ', and no shield is held.'}</span>`;

        // What the person has on them, in one run of small caps and names.
        const belongs = html`<p class="belongs"><span class="sc">Equipped</span> ${s.equipment.weapon ? ui.item(s.equipment.weapon) : html`<span class="muted">nothing</span>`}${plusOf(s) ? ` +${plusOf(s)}` : ''}
            <span class="sc">Belt</span> ${s.belt.length ? s.belt.map((b, i) => html`${i ? ', ' : ''}${ui.item(b.item)} ×${b.qty}`) : html`<span class="muted">empty</span>`}
            <span class="sc">Pack</span> ${used} of ${max} places
            ${comfort ? html`<span class="sc">Comfort</span> ${ui.icon(comfortName.toLowerCase().replace(/[^a-z0-9]+/g, '-'))}<span class="ref" data-kind="item" data-rarity="${rarityOf(comfortName)}" data-tip="${comfortName}\nYour comfort food: not in the pack's shops" tabindex="0">${comfortName}</span>` : ''}
            <span class="sc">Fed</span> ${hunger ? html`${ui.condition(hunger.key)}${hunger.grade ? ' ' + roman(hunger.grade) : ''}${hunger.until < 1e8 ? `, for ${Math.max(1, Math.round((hunger.until - s.t) / 60))} hours` : ''}` : html`<span class="muted">not recorded</span>`}</p>`;

        // The temperaments: each an axis between two named poles, the person's place on it in pips, the word that says it.
        const axes = ((G.peopleData || {}).axes) || [];
        const pips = (a) => {
            const lowAt = a.low.indexOf(a.word), highAt = a.high.indexOf(a.word);
            const leftN = lowAt >= 0 ? lowAt + 1 : 0, rightN = highAt >= 0 ? highAt + 1 : 0;
            return html`<span class="pips ten"><span class="side">${Array.from({ length: 5 }, (_, j) => html`<i class="${j >= 5 - leftN ? 'on' : ''}"></i>`)}</span><span class="side">${Array.from({ length: 5 }, (_, j) => html`<i class="${j < rightN ? 'on' : ''}"></i>`)}</span></span>`;
        };
        const temper = axes.length
            ? html`<section class="sect tmp" data-key="temper"><div class="lh"><span class="sc">Temperament</span></div><div class="temper">${axes.map((a) => html`<div class="tr" data-tip="${a.title}\n${a.describe}\nYou are ${a.word.toLowerCase()}." tabindex="0"><span class="k">${a.title}</span><span class="po l">${a.low[4]}</span>${pips(a)}<span class="po r">${a.high[4]}</span><span class="w">${a.word}</span></div>`)}</div></section>`
            : html`<section class="sect tmp" data-key="temper"><div class="lh"><span class="sc">Temperament</span></div><p class="belongs">${me.temperament.join(', ')}.</p></section>`;

        // On the sheet's row the newest line stands alone (a hunt's foes are left to the whole life); the whole life lists every line in full.
        const lifeRow = (l, brief) => html`<div class="lifeline"><span class="when">Day ${fmt.day(l.t)}</span><span>${ui.mentions(brief && l.brief ? l.brief : l.text)}</span></div>`;
        const closeRow = (r) => { const t = tie(r.id); return html`<div class="t1"><span>${ui.person(r.id)} <span class="muted">${t ? t.tie : r.friend ? 'friend' : r.warmth}</span></span></div>`; };
        const shared = (() => {
            const ties = closest.map((r) => tie(r.id)).filter(Boolean);
            if (!ties.length || ties.length !== closest.length) return '';
            const same = ties.every((t) => t.warmth === ties[0].warmth && t.trust === ties[0].trust && t.respect === ties[0].respect);
            return same ? `${closest.length === 1 ? 'Warmth' : closest.length === 2 ? 'Both: warmth' : closest.length === 3 ? 'All three: warmth' : `All ${closest.length}: warmth`} ${ties[0].warmth} · trust ${ties[0].trust} · respect ${ties[0].respect}.` : '';
        })();

        const traitList = (list, label) => list.map((t, i) => html`${i ? ', ' : ''}${ui.trait(t.name, { label: label ? label(t) : undefined })}<sup>${t.level}</sup>`);
        const aptitudes = traitList(me.aptitudes, (t) => t.name.replace(/ Aptitude$/, ''));
        const slotWord = (i) => {
            const sk = sl.slots[i];
            if (sk) { const p = profOf(s, sk); return html`${fmt.cap(sk.skill)} <small class="muted">${p ? word(L.proficiency, p) : L.proficiency.below}</small>`; }
            return i === 2 && s.level < 2 ? html`<span class="muted">opens at level 2</span>` : html`<span class="muted">empty</span>`;
        };
        const aptitude = (sk) => me.aptitudes.some((t) => t.name.toLowerCase().startsWith(sk));
        const skillRow = (sk) => {
            const at = sl.slots.findIndex((x) => x && x.skill === sk), p = at >= 0 ? profOf(s, sl.slots[at]) : 0;
            return html`<div class="skrow${at >= 0 ? ' held' : ''}" data-key="sk-${sk}"><span class="skn" data-tip="${fmt.cap(sk)}${aptitude(sk) ? '\nYou have an aptitude for it' : ''}\nA skill grows only while slotted; slotting another in its place erases what it had learned">${ui.glyph(SKILL_GLYPH[sk] || 'star')}${fmt.cap(sk)}${aptitude(sk) ? ' ·' : ''}${at >= 0 ? html` <small class="muted">${p ? word(L.proficiency, p) : L.proficiency.below}</small>` : ''}</span><span class="sks">${[0, 1, 2].map((i) => html`<button type="button" class="pc${at === i ? ' on' : ''}${i === 2 && s.level < 2 ? ' off' : ''}" data-key="sk-${sk}-${i}" data-act="set-skill-slot" data-args='${JSON.stringify({ slot: i, skill: sk })}' data-tip="Slot ${i + 1}${i === 2 && s.level < 2 ? '\nOpens at level 2' : ''}">${i + 1}</button>`)}</span></div>`;
        };

        const skills = html`<section class="sect skl" data-key="skills"><div class="lh"><span class="sc">Skills</span><span class="fine">a skill grows only while slotted</span></div><p class="belongs">${[0, 1, 2].map((i) => html`${i ? ' · ' : ''}<span class="sc">${i + 1}</span> ${slotWord(i)}`)} ${everything('you-skills', X().skills, { render: skillRow, label: `All ${X().skills.length} skills`, title: 'The skills and their three slots', colW: 340 })}</p></section>`;
        return {
            title: 'You',
            kind: `You · level ${s.level} · ${occupation}, age ${me.age}`,
            heading: ui.person(me.id),
            tone: 'player',
            plate: ui.plate({ scene: 'body', tone: 'field', top: true, ph: 170, phc: 100, key: 'body', legend }),
            left: html`${belongs}${temper}${skills}${ui.diary(s)}`,
            main: html`${G.failureBox(route)}${ui.story(`${fmt.cap(me.outside)}.`, { sm: true, key: 'story' })}
                ${factsStrip([['Level', s.level], ['Experience', fmt.n(s.xp), { unit: capped ? '' : `/ ${fmt.n(s.xpNext)}` }], ['Now at', ui.place(s.loc), { wide: true }], ['Band', s.band || 'none'], ['Won', wins(s), { unit: wins(s) === 1 ? 'fight' : 'fights' }], ['Home', mine(s).home ? ui.ref('place', mine(s).home.name, { id: mine(s).home.id, know: 'dwelling' }) : 'none']])}
                <div class="figure" data-key="lanes"><div class="liferow"><b>Life</b>${life.length > 1 ? everything('you-life', life, { render: (l) => lifeRow(l), label: 'The whole life', title: 'The whole life', colW: 340 }) : ''}<div class="lifetail">${lifeRow(life[0], true)}</div></div>${lanesFigure(s, hist)}</div>
                <div class="sect fill closebox" data-key="closest"><div class="lh"><span class="sc">Closest</span><span class="fine">${shared || 'as you hold it'}</span></div>
                    ${closest.length ? html`<div class="closest fill">${closestFigure(closest.slice(0, 4))}<div class="tie3 fill">${ui.pager(closest, { key: 'you-closest', noun: 'ties', title: 'Everyone you hold close', render: closeRow })}</div></div>` : html`<p class="unheard">No one yet.</p>`}</div>
                <div class="chars" data-key="chars"><div class="rows">
                    <div class="rubric"><span class="sc">Gifts</span><span>${traitList(me.gifts)}.</span></div>
                    <div class="rubric anchor"><span class="sc">Aptitudes</span><span>${aptitudes}${me.knacks.length ? html`; the knack ${traitList(me.knacks)}` : ''}.</span></div>
                    <div class="rubric"><span class="sc">Flaw</span><span>${traitList(me.flaws)}.${me.keeping.length ? html` <span class="muted">Keeping:</span> ${traitList(me.keeping)}.` : ''}</span></div>
                </div></div>`,
        };
    };

    // ---- 08 · Pack ------------------------------------------------------------------------------------------------------------------------
    // The body as it is dressed: worn pieces in their six places, what is carried (with its verbs on the row), the belt's four hooks on the left, the store at home.
    const SLOT_GLYPH = {
        head: '<path d="M5 15v-3a7 7 0 0 1 14 0v3zM3 15h18"/>',
        torso: '<path d="M8 4L3 8l2 4 3-1v9h8v-9l3 1 2-4-5-4q-2 2-4 0-2 2-4 0z"/>',
        arms: '<path d="M8 4h8l1 6-2 4v6H9v-6l-2-4z"/>',
        legs: '<path d="M8 3h8l1 8-2 10h-3l-1-8-1 8H7L6 11z"/>',
        shield: '<path d="M12 3l7 3v6c0 4-3 7-7 9-4-2-7-5-7-9V6z"/>',
    };
    G.views.pack = (s, route) => {
        const used = packUsed(s), max = PACK_PLACES(), home = mine(s).home, here = D().places[s.loc];
        const spare = [];
        s.pack.forEach((e, i) => spare.push({ n: e.item, qty: e.qty, i, where: 'pack', e }));
        s.pantry.forEach((e, i) => spare.push({ n: e.item, qty: e.qty, i, where: 'pantry', e }));
        const hung = (n) => s.belt.some((b) => b.item === n);
        const wornCount = SLOTS.filter(([k]) => s.equipment[k]).length;
        const acts = (t) => {
            const k = kindOf(t.n), a = [];
            if (isGear(t.n)) a.push(btn('equip', { item: t.n, at: t.i }, slotKey(X().gear[t.n]) === 'weapon' ? 'Wield' : 'Wear'));
            if (X().remedies[t.n]) a.push(btn('use', { item: t.n }, 'Use'));
            if (k === 'food' || k === 'drink') a.push(btn('consume', { item: t.n }, k === 'drink' ? 'Drink' : 'Eat'));
            if (k === 'consumable') a.push(btn('belt', { item: t.n, on: !hung(t.n) }, hung(t.n) ? 'Unhang' : 'Belt'));
            if (home) a.push(btn('stow', t.where === 'pack' ? { item: t.n, at: t.i } : { item: t.n }, 'Stow'));
            return a.length ? html`<span class="acts">${a}</span>` : '';
        };
        const wornRow = ([key, label]) => {
            const n = s.equipment[key];
            if (!n) return html`<div class="slot empty" data-key="worn-${key}"><span class="ico"><svg viewBox="0 0 24 24" aria-hidden="true">${raw(SLOT_GLYPH[key] || '')}</svg></span><span class="one"><span class="sl">${label}</span><span class="it">Nothing</span></span><span></span></div>`;
            const v = wearOf(s, key), top = maxOf(n);
            return html`<div class="slot" data-key="worn-${key}" style="--ic:${rarityVar(n)}"><span class="ico">${itemArt(n)}</span><span><span class="sl">${label}</span><br><span class="it">${ui.item(n, { noIcon: true, label: key === 'weapon' ? weaponLabel(s) : n })}</span><span class="wear">${ui.meter('blade' + (v / top < 0.5 ? ' low' : ''), (100 * v) / top, `Durability ${v} of ${top}`)}<span class="fine">${v} / ${top}</span></span></span><span class="st2">${statLine(n)}</span></div>`;
        };
        const keptAt = (t) => (t.where === 'pack' ? 'In the pack' : hung(t.n) ? 'Kept on the belt' : 'In the pantry');
        const carriedRow = (t) => {
            const places = placeCount([{ item: t.n, qty: t.qty }]);
            return html`<div class="slot" style="--ic:${rarityVar(t.n)}" data-key="carried-${t.where}-${t.i}"><span class="ico">${itemArt(t.n)}</span><span><span class="sl">${keptAt(t)} · ${places} ${places === 1 ? 'place' : 'places'}</span><br><span class="it">${ui.item(t.n, { noIcon: true })}${t.qty > 1 ? html` ×${t.qty}` : ''}${isGear(t.n) && t.e.wear !== undefined ? html` <span class="fine">${t.e.wear} / ${maxOf(t.n)}</span>` : ''}</span></span><span class="st2">${[statLine(t.n), X().remedies[t.n] && t.qty > 1 ? `holds ${t.qty}` : ''].filter(Boolean).join(' · ')}${acts(t)}</span></div>`;
        };
        const hooks = Array.from({ length: D().start.beltPlaces }, (_, i) => s.belt[i]);
        const stored = home ? home.store : [];
        const storeRow = (e, i) => ui.line(itemArt(e.item), html`${e.item}${e.qty > 1 ? ` ×${e.qty}` : ''}`, [], { ic: rarityVar(e.item), ico: '36px', act: 'take', args: { item: e.item, at: i }, key: `store-${i}`, sub: 'Take it out of the store' });
        const sentence = s.equipment.weapon ? `The ${X().gear[s.equipment.weapon] ? X().gear[s.equipment.weapon].family : 'weapon'} is wielded; ${s.belt.length ? `${s.belt.map((b) => `${b.item} ×${b.qty}`).join(', ')} hang${s.belt.length === 1 && s.belt[0].qty === 1 ? 's' : ''} at the belt.` : 'nothing hangs at the belt.'}` : `No weapon is in hand; ${s.belt.length ? `${s.belt.map((b) => `${b.item} ×${b.qty}`).join(', ')} at the belt.` : 'nothing hangs at the belt.'}`;
        const beltBox = html`<section class="sect" data-key="belt"><div class="lh"><span class="sc">The belt</span><span class="fine">${s.belt.length} of ${D().start.beltPlaces} places</span></div>
            <div class="hooks">${hooks.map((b, i) => (b ? html`<span class="hk on" data-key="hook-${i}" data-ref="item:${b.item}" tabindex="0">${itemArt(b.item)}<b class="q">×${b.qty}</b></span>` : html`<span class="hk" data-key="hook-${i}" aria-label="An empty hook"></span>`))}
            ${s.belt.length ? html`<span class="hooknote">${s.belt.map((b, i) => html`${i ? '; ' : ''}${ui.item(b.item)}${X().remedies[b.item] && X().remedies[b.item].heals ? html`, <span class="muted">+${X().remedies[b.item].heals} each</span>` : ''}`)}</span>` : html`<span class="hooknote muted">Nothing hangs at the belt.</span>`}</div></section>`;
        const storeBox = home ? html`<section class="sect fill storebox" data-key="store"><div class="lh"><span class="sc">Stored at home</span><span class="fine">${placeCount(home.store)} of ${storePlaces(home)} places</span></div>${stored.length ? ui.pager(stored, { key: 'pack-store', noun: 'stored things', title: `Stored at ${home.name}`, render: storeRow }) : html`<p class="unheard">The store is empty.</p>`}</section>` : '';
        const shopsHere = here.vendors.length;
        return {
            title: 'Pack',
            kind: `What you wear and carry${s.belt.length ? ` · belt: ${s.belt.map((b) => `${b.item} ×${b.qty}`).join(', ')}` : ''}`,
            heading: html`Pack ${placeCells(used, max)}`,
            tone: 'item',
            plate: ui.plate({ scene: 'body', tone: 'field', top: true, ph: 220, phc: 150, key: 'pack-body', legend: html`<span class="l1"><b class="nm">Your body</b>${sentence}</span>` }),
            left: html`${beltBox}${storeBox}${ui.diary(s)}`,
            main: html`${G.failureBox(route)}${factsStrip([['Places', used, { unit: `/ ${max}` }], ['Belt', s.belt.length, { unit: `/ ${D().start.beltPlaces}` }], ['Weapon', s.weaponWear, { unit: `/ ${maxOf(s.equipment.weapon)}` }], ['Purse', fmt.n(s.col), { wide: true, col: true, unit: 'col' }]])}
                ${ui.sect(`Worn · ${wornCount}`, html`<div class="worn">${SLOTS.map(wornRow)}</div>`, { key: 'worn' })}
                <div class="sect fill carriedbox" data-key="carried"><div class="lh"><span class="sc">Carried · ${spare.length}</span></div>${spare.length ? ui.pager(spare, { key: 'pack-carried', all: 'All carried things', title: 'Everything you carry', render: carriedRow }) : html`<p class="unheard">Nothing carried.</p>`}</div>
                <div class="two2 packverbs" data-key="verbs">${ui.line('shop', 'Shop.', [], { hash: '#/shop', ic: 'var(--c-place)', ico: '40px', sub: shopsHere ? `wares at ${shopsHere === 1 ? 'the ' + G.vendorName(here.vendors[0]).toLowerCase().replace(/^the /, '') : shopsHere + ' counters'}` : 'no counter here', off: !shopsHere })}${ui.line('make', 'Make.', [], { hash: '#/make', ic: 'var(--fatigue)', ico: '40px', sub: here.stations.length ? `at one of ${here.stations.length} stations` : 'no station here', off: !here.stations.length })}</div>`,
        };
    };

    // ---- 09 · Shop ------------------------------------------------------------------------------------------------------------------------
    // The shelf plate, the purse and the other counters on the left; the vendors and the sorts of ware as tabs and the wares as a three-by-three on the right. The whole
    // shelf of a counter is one button, 'All 29 wares'; a ware's price is its button. What a shop does to a piece (mend, temper) and what it buys are tabs of lines.
    const CAT_LABEL = { weapon: 'Weapons', armor: 'Armor', consumable: 'Remedies and tools', tool: 'Tools', book: 'Books', page: 'Pages', drink: 'Drinks', ingredient: 'Ingredients', seed: 'Seeds', material: 'Materials', unclassified: 'Other wares' };
    G.views.shop = (s, route) => {
        const place = D().places[s.loc], vendors = place.vendors;
        const used = packUsed(s), max = PACK_PLACES();
        if (!vendors.length) return {
            title: 'Shop', kind: `Shop · ${place.name}`, heading: ui.place(place.id), tone: 'item',
            plate: ui.plate({ scene: 'shelf', tone: 'town', ph: 190, phc: 120, key: 'shelf', title: 'No shop here', caption: 'Nobody sells anything in this place.' }),
            main: html`${G.failureBox(route)}${ui.story('No one keeps a counter here.', { sm: true })}${ui.line('map', 'Choose a way.', [], { hash: '#/travel', ic: 'var(--c-place)', ico: '40px', sub: 'the map and the ways out' })}`,
        };
        const def = (vendors.find((v) => vendorKind(v) === 'general') || vendors[0]).slug;
        const vendorOrder = [vendors.find((v) => v.slug === def)].concat(vendors.filter((v) => v.slug !== def));
        fixTab('vendor', vendorOrder.map((v) => v.slug));
        const cur = vendors.find((v) => v.slug === ui.state['tab:vendor']) || vendors.find((v) => v.slug === def);
        const isSmith = cur.slug === X().smith.vendor;
        const held = new Map();
        [...s.pantry, ...s.pack].forEach((e) => held.set(e.item, (held.get(e.item) || 0) + e.qty));
        const pieces = [];
        SLOTS.forEach(([k]) => { if (s.equipment[k]) pieces.push({ target: k, name: s.equipment[k], label: k === 'weapon' ? weaponLabel(s) : s.equipment[k], v: wearOf(s, k) }); });
        s.pack.forEach((e, i) => { if (isGear(e.item)) pieces.push({ target: 'pack:' + i, name: e.item, label: e.item, v: e.wear ?? maxOf(e.item) }); });
        const quote = isSmith ? nextQuote(s) : null;
        // The sorts of ware: weapons, armor and books stand alone; a sort of fewer than three wares joins the remedies and tools (or 'Other wares' where a counter has none).
        const byKind = new Map();
        cur.sells.forEach((w) => { const k = kindOf(w[0]); byKind.set(k, (byKind.get(k) || []).concat([w])); });
        const small = (k) => byKind.get(k).length < 3 && k !== 'weapon' && k !== 'armor' && k !== 'book';
        const home_ = byKind.has('consumable') ? 'consumable' : 'unclassified';
        const sorted = new Map();
        GROUPS.forEach(([k]) => { if (!byKind.has(k)) return; const to = small(k) && k !== home_ ? home_ : k; sorted.set(to, (sorted.get(to) || []).concat(byKind.get(k))); });
        const cats = [...sorted.entries()];
        // What a counter does to a piece and what it buys are pages of their own, reached from the lines on the left; the tabs are the sorts of ware.
        const tabList = cats.map(([k, l]) => ({ id: k, label: CAT_LABEL[k], count: l.length }));
        const SIDE = ['mend', 'sell'];
        if (!tabList.some((t) => t.id === ui.state['tab:shopcat']) && !SIDE.includes(ui.state['tab:shopcat'])) ui.state['tab:shopcat'] = tabList[0].id;
        if (ui.state['tab:shopcat'] === 'sell' && !cur.buys.length) ui.state['tab:shopcat'] = tabList[0].id;
        const tab = ui.tab('shopcat', tabList[0].id);
        const title = vendorLabel(s, cur);

        // The tile of a ware on the page; the row of it in the window of everything.
        const buyBtn = (n, price, cls) => html`<button type="button" class="pill col buy${s.col < price ? ' off' : ''}${cls ? ' ' + cls : ''}" data-key="buy-${cur.slug}-${n}" data-act="buy" data-args='${JSON.stringify({ vendor: cur.slug, item: n, qty: 1 })}' data-tip="Buy ${n}\n${price} col; you have ${s.col}">${price} col</button>`;
        const noteOf = (n) => [wareNote(n), X().remedies[n] && held.get(n) ? `holds ${held.get(n)}` : ''].filter(Boolean).join(' · ');
        const tile = ([n, price]) => html`<div class="ware" data-rarity="${rarityOf(n)}" data-key="ware-${n}"><span class="pic" data-ref="item:${n}" tabindex="0">${itemArt(n)}</span><span class="wn">${ui.item(n, { noIcon: true })}</span><span class="ws">${noteOf(n)}</span>${buyBtn(n, price)}</div>`;
        const everyWare = cats.flatMap(([k, list]) => list.map(([n, price]) => ({ n, price, k })));
        everyWare.forEach((w, i) => { w.first = i === 0 || everyWare[i - 1].k !== w.k; w.count = everyWare.filter((x) => x.k === w.k).length; });
        const wareRow = (w) => html`${w.first ? html`<div class="lh"><span class="sc">${CAT_LABEL[w.k]} · ${w.count}</span></div>` : ''}<div class="wrow" data-rarity="${rarityOf(w.n)}" style="--ic:${rarityVar(w.n)}"><span class="ico" data-ref="item:${w.n}">${itemArt(w.n)}</span><span class="tx"><span class="ln">${ui.item(w.n, { noIcon: true })}</span><span class="sub">${noteOf(w.n)}</span></span>${buyBtn(w.n, w.price)}</div>`;
        const allRef = registerAll(`shop-all-${cur.slug}`, everyWare, { render: wareRow, title: `All wares at ${lcFirst(title)}`, colW: 280 });

        let body;
        if (tab === 'mend') {
            const lines = pieces.map((p) => {
                const to = Math.max(p.v, mendTo(p.name)), full = p.v >= mendTo(p.name);
                return ui.line(itemArt(p.name), `Mend ${p.label}`, [{ text: `${cur.repair} col`, tone: 'col' }], { act: 'repair', args: { vendor: cur.slug, target: p.target }, ic: rarityVar(p.name), ico: '36px', key: `mend-${p.target}`, off: full, sub: full ? `${p.v} / ${maxOf(p.name)}, past what a shop mends (${mendTo(p.name)})` : `${p.v} / ${maxOf(p.name)}, to ${to}` });
            });
            if (quote) lines.push(ui.line(itemArt(s.equipment.weapon), `Temper ${weaponLabel(s)} to +${plusOf(s) + 1}`, [{ text: `${quote.col} col`, tone: 'col' }, `${quote.units} ${quote.stock}`], { act: 'upgrade', args: { vendor: cur.slug }, ic: rarityVar(s.equipment.weapon), ico: '36px', key: 'temper', off: stockUnits(s, quote.stock) < quote.units, sub: `you hold ${stockUnits(s, quote.stock)} ${quote.stock} · odds “${quote.odds}”` }));
            body = ui.pager(lines, { key: `shop-mend-${cur.slug}`, noun: 'pieces', title: 'Everything a counter can mend', render: (l) => l });
        } else if (tab === 'sell') {
            const lines = cur.buys.map(([n, price]) => ui.line(itemArt(n), `Sell ${n}`, [{ text: `${price} col`, tone: 'col' }], { act: 'sell', args: { vendor: cur.slug, item: n, qty: 1 }, ic: rarityVar(n), ico: '36px', key: `sell-${n}`, off: !heldQty(s, n), sub: heldQty(s, n) ? `${heldQty(s, n)} spare` : 'no spare' }));
            body = ui.pager(lines, { key: `shop-sell-${cur.slug}`, noun: 'goods bought', title: 'Everything this counter buys', render: (l) => l });
        } else {
            const list = (cats.find(([k]) => k === tab) || cats[0])[1];
            body = ui.pager(list, { key: `shop-${cur.slug}-${tab}`, bodyCls: 'wares', all: `All ${cur.sells.length} wares`, open: allRef, title: `All wares at ${lcFirst(title)}`, render: tile });
        }

        const others = vendorOrder.filter((v) => v.slug !== cur.slug);
        const blade = s.equipment.weapon;
        const free = max - used;
        return {
            title: 'Shop',
            kind: `Shop · ${place.name}`,
            heading: title,
            tone: 'item',
            plate: ui.plate({ scene: 'shelf', tone: 'town', ph: 190, phc: 120, key: 'shelf', title, caption: `${cur.sells.length} wares on the shelves.` }),
            left: html`<section class="sect" data-key="purse"><div class="purse2"><span class="sc">Your purse</span><b class="col">${fmt.n(s.col)} <i>col</i></b></div><span class="fine">${free >= 0 ? `and ${countWord(free)} free ${free === 1 ? 'place' : 'places'} in your pack` : `and your pack is ${-free} over its ${max} places`}</span></section>
                <section class="sect" data-key="elsewhere"><div class="lh"><span class="sc">Elsewhere here</span></div>
                    ${blade ? ui.line(itemArt(blade), `Mend your ${X().gear[blade] && X().gear[blade].family !== 'sword' ? X().gear[blade].family : 'blade'}`, [{ text: `${cur.repair} col`, tone: 'col' }], { act: 'repair', args: { vendor: cur.slug, target: 'weapon' }, ic: rarityVar(blade), ico: '38px', key: 'mend-blade', sub: `${weaponLabel(s)}, ${s.weaponWear} / ${maxOf(blade)}` }) : ''}
                    ${pieces.length > 1 || quote ? ui.line('make', quote ? 'Mend and temper' : 'Mend a piece', [`${pieces.length + (quote ? 1 : 0)} ${pieces.length + (quote ? 1 : 0) === 1 ? 'piece' : 'pieces'}`], { set: { 'tab:shopcat': 'mend' }, cur: tab === 'mend', ic: 'var(--fatigue)', ico: '38px', key: 'to-mend', sub: 'every piece you wear or carry' }) : ''}
                    ${cur.buys.length ? ui.line('coin', 'Sell to this counter', [`${cur.buys.length} ${cur.buys.length === 1 ? 'good' : 'goods'}`], { set: { 'tab:shopcat': 'sell' }, cur: tab === 'sell', ic: 'var(--col)', ico: '38px', key: 'to-sell', sub: 'what it will buy from you' }) : ''}
                    ${others.map((v) => ui.line(vendorKind(v) === 'tavern' ? 'relax' : 'shop', vendorLabel(s, v), [`${v.sells.length} wares`], { set: { 'tab:vendor': v.slug }, ic: vendorKind(v) === 'tavern' ? 'var(--c-player)' : 'var(--c-place)', ico: '38px', key: `vendor-${v.slug}`, sub: 'another counter' }))}</section>
                ${ui.diary(s)}`,
            main: html`${G.failureBox(route)}${folioTabs(vendorOrder.map((v) => ({ id: v.slug, label: vendorLabel(s, v), count: v.sells.length })), 'vendor', { cls: 'vendors' })}${folioTabs(tabList, 'shopcat', { cls: 'cats2' })}${body}`,
        };
    };

    // ---- Policy (no mock: the same system) ----------------------------------------------------------------------------------------------
    // Seven standing choices, each a line with its picture, what it says now and its answers beside it (all visible); the health the thresholds read is a bar in the
    // left leaf with the two marks on it, and the foot says what they come to.
    function nearestInn(s) {
        if (D().places[s.loc].inn) return { id: s.loc, minutes: 0 };
        const seen = new Map([[s.loc, 0]]), queue = [s.loc];
        while (queue.length) {
            const idn = queue.shift();
            for (const r of D().places[idn].routes) {
                if (seen.has(r.to) || !D().places[r.to]) continue;
                seen.set(r.to, seen.get(idn) + r.minutes);
                if (D().places[r.to].inn) return { id: r.to, minutes: seen.get(r.to) };
                queue.push(r.to);
            }
        }
        return null;
    }
    const choiceHtml = (act, field, value, opts) => html`<span class="choice">${opts.map(([v, label, tip]) => html`<button type="button" class="pc${v === value ? ' on' : ''}" data-key="pc-${field}-${v}" data-act="${act}" data-args='${JSON.stringify({ [field]: v })}'${tip ? raw(` data-tip="${ui.esc(tip)}"`) : ''}>${label}</button>`)}</span>`;
    G.views.policy = (s, route) => {
        const p = s.policy, hpMax = s.hpMax;
        const drinkAt = Math.round((p.potion_below * hpMax) / 1000), leaveAt = Math.round((p.retreat_below * hpMax) / 1000);
        const inn = nearestInn(s), innPlace = inn && D().places[inn.id], bed = innPlace && (innPlace.beds.find((b) => b.bed === p.lodging) || innPlace.beds[0]);
        const pct = (field, list) => choiceHtml('set-policy', field, p[field], list.map((v) => [v, `${v / 10}%`, `${Math.round((v * hpMax) / 1000)} of ${hpMax} health`]));
        const row = (glyph, ic, label, tip, value, control) => ui.line(glyph, label, [control], { ic, ico: '36px', key: `pol-${label}`, sub: value, tip: `${label}\n${tip}` });
        const beds = ['rough', 'bunk', 'room'].map((b) => { const bb = (D().places[s.loc].beds || []).find((x) => x.bed === b); return [b, `${fmt.cap(b)}${bb ? ' ' + bb.col : ''}`]; });
        const rows = [
            row('strike', 'var(--c-battle)', 'Fights', 'Habit: a fight never waits, your reflexes fight it.\nBy hand: it stops and asks you for each move; if the clock runs out your habit takes the move.', p.fights === 'habit' ? 'your habit fights, and never waits' : 'it stops and asks you for each move', choiceHtml('set-policy', 'fights', p.fights, [['habit', 'Habit'], ['by-hand', 'By hand']])),
            row('heart', 'var(--hp-high)', 'Drink below', `Under ${p.potion_below / 10}% of health. In a fight your habit drinks when the clock runs out; after a hunt left to habit it drinks one if you end below.`, `${p.potion_below / 10}% · ${drinkAt} of ${hpMax} health`, pct('potion_below', [0, 200, 300, 400, 500, 600])),
            row('leave', 'var(--accent)', 'Leave below', 'Read whenever your habit takes a fight move.', `${p.retreat_below / 10}% · ${leaveAt} of ${hpMax} health`, pct('retreat_below', [0, 200, 300, 400, 500])),
            row('search', 'var(--c-creature)', 'Encounters', 'When your side notices a foe first.\nNot read by the core slice: the captured hunts have no such moment.', fmt.words(p.encounters), choiceHtml('set-policy', 'encounters', p.encounters, [['avoid-stronger', 'Avoid stronger'], ['take-weaker', 'Take weaker'], ['always-fight', 'Always fight']])),
            row('bed', 'var(--c-place)', 'Lodging', 'Where you lie down away from home.\nResting, and the standing policy when the clock runs out, use this bed.', bed ? `${innPlace.name}${inn.minutes ? `, ${inn.minutes} min away` : ''}` : 'no inn known', choiceHtml('set-policy', 'lodging', p.lodging, beds)),
            row('relax', 'var(--c-player)', 'Tavern talk', 'Conversations wanted a session, one to four.\nThe Tavern picks your session by this and by sharing.', `${p.tavern_talk} a session`, choiceHtml('set-policy', 'tavern_talk', p.tavern_talk, [1, 2, 3, 4].map((v) => [v, String(v)]))),
            row('people', 'var(--nerve)', 'Sharing', 'Open: eligible facts are shared.\nGuarded: secrets of 300 or more are withheld even from friends.\nSecretive: only reputation. Lies take an explicit tell.', p.share, choiceHtml('set-policy', 'share', p.share, [['open', 'Open'], ['guarded', 'Guarded'], ['secretive', 'Secretive']])),
        ];
        const drinkHigher = p.potion_below >= p.retreat_below;
        const marks = html`<div class="polbar" data-key="polbar"><span class="meter hp" style="--share:100" data-tip="Your health, drawn whole\n${hpMax}"></span><i style="--at:${p.potion_below / 10}"></i><b class="${drinkHigher ? 'hi' : 'lo'}" style="--at:${p.potion_below / 10}">drink ${drinkAt}</b><i style="--at:${p.retreat_below / 10}"></i><b class="leave ${drinkHigher ? 'lo' : 'hi'}" style="--at:${p.retreat_below / 10}">leave ${leaveAt}</b></div>`;
        return {
            title: 'Policy',
            kind: 'Standing policy · acts for you when no answer comes',
            heading: html`Policy ${ui.hint('When no answer comes\nThese reflexes act for you inside a fight, a hunt or a night. The same for every person; each change is an instant act.')}`,
            tone: 'player',
            plate: ui.plate({ scene: 'person', tone: 'field', ph: 190, phc: 120, key: 'habit', title: 'Your habit', caption: 'What acts for you when you do not answer.' }),
            left: html`<section class="sect" data-key="reads"><div class="lh"><span class="sc">What the thresholds read</span><span class="fine">${hpMax} health</span></div>${marks}</section>${ui.diary(s)}`,
            main: html`${G.failureBox(route)}${ui.story(p.fights === 'habit' ? 'Your habit fights for you, and drinks and leaves by the marks you set.' : 'You fight by hand; your habit only takes a move when the clock runs out.', { sm: true, key: 'story' })}
                <div class="polrows" data-key="polrows">${rows}</div>`,
            footR: ui.gauges([
                { label: 'Drink', value: drinkAt, max: hpMax, kind: 'hp', text: `${drinkAt}`, unit: `/ ${hpMax}`, tip: `Your habit drinks under ${p.potion_below / 10}% of health` },
                { label: 'Leave', value: leaveAt, max: hpMax, kind: 'stress', text: `${leaveAt}`, unit: `/ ${hpMax}`, tip: `Your habit leaves a fight under ${p.retreat_below / 10}% of health` },
                { label: 'Tavern talk', purse: p.tavern_talk, unit: 'a session' },
            ], { title: 'Your habit acts below' }),
        };
    };

    // ---- Make (no mock) -----------------------------------------------------------------------------------------------------------------
    // The stations of the place as tabs; at a kitchen or a campfire the dishes are illustrated lines (what it takes, what it costs, a visible Make), the pantry is
    // the left leaf's list with a visible Eat or Drink on each. Skilled work needs a slotted craft and a recipe from a book, which the person does not hold.
    G.views.make = (s, route) => {
        const place = D().places[s.loc], stations = place.stations;
        const food = s.pantry.filter((e) => kindOf(e.item) === 'food' || kindOf(e.item) === 'drink');
        const hunger = s.conditions.find((x) => ['well-fed', 'peckish', 'hungry'].includes(x.key) && x.until > s.t);
        const foodRow = (e) => ui.line(itemArt(e.item), html`${e.item} ×${e.qty}`, [], { act: 'consume', args: { item: e.item }, ic: rarityVar(e.item), ico: '34px', key: `eat-${e.item}`, sub: `grade ${roman(e.grade)} · ${kindOf(e.item) === 'drink' ? 'drink one' : 'eat one'}` });
        const pantry = html`<section class="sect fill pantrybox" data-key="pantry"><div class="lh"><span class="sc">The pantry</span><span class="fine">${food.reduce((n, e) => n + e.qty, 0)} servings</span></div>${food.length ? ui.pager(food, { key: 'make-pantry', noun: 'pantry things', title: 'Everything in the pantry to eat', render: foodRow }) : html`<p class="unheard">The pantry holds nothing to eat.</p>`}</section>`;
        if (!stations.length) return {
            title: 'Make', kind: `Make · ${place.name}`, heading: ui.place(place.id), tone: 'item',
            plate: ui.plate({ scene: 'room', tone: 'town', ph: 190, phc: 120, key: 'kitchen', title: 'No station here', caption: 'Nothing is set up to make anything.' }),
            left: html`${pantry}${ui.diary(s)}`,
            main: html`${G.failureBox(route)}${ui.story('There is no station in this place.', { sm: true })}${ui.line('map', 'Choose a way.', [], { hash: '#/travel', ic: 'var(--c-place)', ico: '40px', sub: 'the map and the ways out' })}`,
        };
        const plainStations = new Set(['kitchen', 'campfire']);
        const def = stations.some((x) => x.name === 'kitchen') ? 'kitchen' : stations[0].name;
        if (!stations.some((x) => x.name === ui.state['tab:make'])) ui.state['tab:make'] = def;
        const cur = stations.find((x) => x.name === ui.state['tab:make']);
        const plain = plainStations.has(cur.name), rows = plain ? X().fare.filter((r) => r.station === cur.name) : [];
        const stationName = fmt.cap(cur.name.replace(/-/g, ' '));
        const priceOf = (r) => { let t = 0; for (const [n, q] of r.ingredients) { const c = buyable(s, n); if (c === null) return null; t += c * q; } return t + cur.fee; };
        const tabs = folioTabs(stations.map((x) => ({ id: x.name, label: fmt.cap(x.name.replace(/-/g, ' ')) })), 'make', { cls: 'cats2' });
        const mats = (r) => html`${r.ingredients.map(([n, q], i) => html`${i ? ', ' : ''}<span class="${pantryQty(s, n) < q ? 'lack' : ''}">${D().items[n] ? ui.item(n, { noIcon: true }) : n}${q > 1 ? ` ×${q}` : ''}</span>`)}`;
        const dish = (r) => {
            const lack = r.ingredients.some(([n, q]) => pantryQty(s, n) < q), cost = priceOf(r);
            return ui.line(itemArt(r.makes), r.makes, [{ text: r.minutes >= 60 ? `${r.minutes / 60} h` : `${r.minutes} min`, tone: 'fat' }, `${r.servings} servings`, cost === null ? 'not sold here' : { text: `${cost} col`, tone: 'col' }],
                { act: 'make', args: { recipe: r.slug }, ic: rarityVar(r.makes), ico: '38px', key: `dish-${r.slug}`, off: lack, sub: html`needs ${mats(r)}` });
        };
        const body = plain
            ? (rows.length ? ui.pager(rows, { key: `make-${cur.name}`, all: 'All recipes', title: `All recipes at the ${cur.name.replace(/-/g, ' ')}`, render: dish }) : html`<p class="unheard">Nothing plain is cooked at the ${cur.name.replace(/-/g, ' ')}.</p>`)
            : html`<p class="unheard">${ui.hint(`The ${cur.name.replace(/-/g, ' ')}\nSkilled work needs its craft slotted and a recipe from a book. Only combat is slotted and you hold no book.`)} Not for you yet: skilled work needs a craft slotted and a recipe from a book.</p>`;
        return {
            title: 'Make',
            kind: `Make · ${place.name}`,
            heading: stationName,
            tone: 'item',
            plate: ui.plate({ scene: 'room', tone: 'town', ph: 190, phc: 120, key: 'kitchen', title: `The ${cur.name.replace(/-/g, ' ')}`, caption: cur.fee ? `${cur.fee} col an hour.` : 'It costs nothing to use.' }),
            left: html`${pantry}${ui.diary(s)}`,
            main: html`${G.failureBox(route)}${factsStrip([['Fee', cur.fee ? cur.fee : 'free', { unit: cur.fee ? 'col' : '', col: true }], ['Hunger', hunger ? `${D().conditions[hunger.key].title}${hunger.grade ? ' ' + roman(hunger.grade) : ''}` : 'not recorded', { wide: true }], ['Purse', fmt.n(s.col), { unit: 'col', col: true }]])}${tabs}${body}`,
        };
    };

    // ---- Home (no mock) -----------------------------------------------------------------------------------------------------------------
    G.views.home = (s, route) => {
        const home = mine(s).home, town = D().places[0];
        const bunk = (town.beds || []).find((b) => b.bed === 'bunk');
        const dwelling = (d) => ui.line('home', ui.ref('place', d.name, { id: d.id, know: 'dwelling' }),
            [{ text: `${d.col} col a week`, tone: 'col' }],
            { act: home && home.id === d.id ? undefined : 'rent', args: { dwelling: d.id }, ic: home && home.id === d.id ? 'var(--good)' : 'var(--accent)', ico: '36px', key: `dw-${d.id}`, cur: !!home && home.id === d.id, off: !home || home.id !== d.id ? s.col < d.col || !!home : false,
                sub: `${home && home.id === d.id ? 'yours · ' : ''}${d.tenure === 'lease' ? 'a lease' : 'a room'} · ${d.comfort} · ${d.free} of ${d.beds} beds free${d.features.length ? ' · ' + d.features.join(' · ') : ''}` });
        const storeRow = (e, i) => ui.line(itemArt(e.item), html`${e.item}${e.qty > 1 ? ` ×${e.qty}` : ''}`, [], { act: 'take', args: { item: e.item, at: i }, ic: rarityVar(e.item), ico: '34px', key: `store-${i}`, sub: s.loc === 0 ? 'Take it out of the store' : `kept in ${town.name}` });
        const store = home ? html`<section class="sect fill storebox" data-key="store"><div class="lh"><span class="sc">The store</span><span class="fine">${placeCount(home.store)} of ${storePlaces(home)} places</span></div>${home.store.length ? ui.pager(home.store, { key: 'home-store', noun: 'stored things', title: `Stored at ${home.name}`, render: storeRow }) : html`<p class="unheard">Nothing is stored here.</p>`}</section>` : '';
        const story = home ? (d0) => fmt.first(d0.text) : null;
        const d0 = home ? X().dwellings.find((d) => d.id === home.id) : null;
        return {
            title: 'Home',
            kind: `Home · ${town.name}`,
            heading: home ? ui.ref('place', home.name, { id: home.id, know: 'dwelling' }) : 'No home',
            tone: 'place',
            plate: ui.plate({ scene: 'room', tone: 'town', ph: 190, phc: 120, key: 'home', title: home ? home.name : 'A place of your own', caption: home ? `Paid through day ${home.paidThrough}.` : 'Nothing is rented yet.' }),
            left: html`${store}${ui.diary(s)}`,
            main: html`${G.failureBox(route)}${ui.story(home && d0 ? story(d0) : `Without a home a bunk at the inn is ${bunk ? bunk.col : '?'} col a night, ${bunk ? bunk.col * 7 : '?'} a week.`, { sm: true, key: 'story' })}
                ${factsStrip([['Rent', home ? home.weekly : 'none', { unit: home ? 'col a week' : '', col: !!home }], ['Paid through', home ? `day ${home.paidThrough}` : 'none'], ['Store', home ? placeCount(home.store) : 'none', { unit: home ? `/ ${storePlaces(home)}` : '' }], ['Purse', fmt.n(s.col), { wide: true, col: true, unit: 'col' }]])}
                ${home ? ui.line('leave', 'Move out.', [], { act: 'move-out', args: {}, ic: 'var(--muted)', ico: '36px', key: 'move-out', sub: home.store.length ? 'Take what is stored out first' : 'give the place up; nothing is refunded' }) : ''}
                <div class="sect fill dwellings" data-key="dwellings"><div class="lh"><span class="sc">Places to take</span><span class="fine">${town.name}</span></div>${ui.pager(X().dwellings, { key: 'home', all: 'All dwellings', title: 'All dwellings', render: dwelling })}</div>`,
        };
    };
})();

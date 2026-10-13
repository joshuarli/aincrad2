/* views/self.js: the screens about the person and their goods: You, Pack, Shop, Policy, Make, Home (20-you .. 25-home), and the acts behind
   them. Everything shown is a row of G.data (data.js) or G.self (data-self.js, whose header says where each row came from); nothing is invented.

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

    // ---- shared drawing: pictures first; the words are the hover cards (ui.itemTile and ui.ref carry the id, so every name opens its sheet) ----------
    const choice = (act, field, value, opts) => html`<span class="choice">${opts.map(([v, label, tip]) => html`<button type="button" class="${v === value ? 'on' : ''}" data-act="${act}" data-args='${JSON.stringify({ [field]: v })}'${tip ? raw(` data-tip="${ui.esc(tip)}"`) : ''}>${label}</button>`)}</span>`;
    const cells = (used, max) => html`<span class="cells" data-tip="Places in the pack\n${used} of ${max}${used > max ? '\nOver full: a shop lets food in without asking for room' : ''}" tabindex="0">${Array.from({ length: Math.max(max, used) }, (_, i) => html`<i class="${i < used ? (i >= max ? 'over' : 'taken') : ''}"></i>`)}</span>`;
    // A tile with one small button under it: what can be done to the thing (a price to buy, a verb to use).
    const tcol = (tile, button) => html`<span class="tcol">${tile}${button}</span>`;
    const tbtn = (act, args, label, o = {}) => raw(`<button type="button" class="tbtn${o.tone ? ' ' + o.tone : ''}${o.off ? ' off' : ''}" data-act="${ui.esc(act)}" data-args='${ui.esc(JSON.stringify(args || {}))}'${o.tip ? ` data-tip="${ui.esc(o.tip)}"` : ''}>${ui.esc(label)}</button>`);
    const blank = (label) => html`<span class="itile blank" data-tip="${label}\nNothing" tabindex="0">·</span>`;
    const wearBadge = (v, max) => ui.badge(`${v}`, { tone: v / max < 0.5 ? 'bad' : '', tip: `Durability ${v} of ${max}` });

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
    // VIEWS: instruments. A kind line, the heading, a strip of up to four figures, then compact tables of real numbers and names. The right column is the
    // day's log (the shell draws it), so a view returns none. Names and art go through the shared helpers by id: each shows its card and opens its sheet.
    // =====================================================================================================================================
    const SKILL_GLYPH = { combat: 'strike', smithing: 'make', searching: 'search', tailoring: 'make', carpentry: 'make', cooking: 'make', mixing: 'gem', fishing: 'explore', 'first-aid': 'heart', foraging: 'explore', stalking: 'hunt', gardening: 'star' };
    const art = (n, o = {}) => ui.itemTile(n, { size: 'sm', ...o });
    // The one number or two that say what a thing is.
    const statLine = (n) => {
        const g = X().gear[n], r = X().remedies[n];
        if (g && g.power !== undefined) return `Attack ${g.power} · ${g.family} · ${g.hands === 2 ? 'two hands' : 'one hand'}`;
        if (g && g.covers) { const p = g.protection || {}; return `Slash ${p.slash || 0} · pierce ${p.pierce || 0} · blunt ${p.blunt || 0}`; }
        if (r && r.heals) return `Heals ${r.heals}`;
        if (r) return fmt.cap(fmt.words(r.kind));
        const k = kindOf(n);
        return k === 'unclassified' ? '' : fmt.cap(k);
    };
    const durCell = (v, max) => html`<span class="dur">${ui.meter('dur' + (v / max < 0.5 ? ' low' : ''), (100 * v) / max, `Durability ${v} of ${max}`)} ${v} / ${max}</span>`;
    const where = (s, t) => (t.where === 'pack' ? 'Pack' : s.belt.some((b) => b.item === t.n) ? 'Pantry · belt' : 'Pantry');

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

    // ---- 20 · You: the simulation's player sheet, adapted to a self view ---------------------------------------------------------------------
    // The sheet's grammar: a kind line, the lede, a facts strip, then two columns. Left: Life (dated lines from the journal), the lanes of the life
    // (level, purse, stress over the days: the game keeps no karma or fame the person could read, so those lanes are not drawn), Closest (the person's ties).
    // Right: purse, what is worn and carried, what they are, the gauges, the body state, what they have done. Exact figures are allowed: it is the person's own sheet.
    //
    // The history the lanes draw is kept here: every act is followed by a snapshot of level, purse and stress (s.self.hist, [t, level, col, stress]).
    const baseAct = G.act;
    G.act = (name, args) => {
        const pre = G.state;
        if (pre && !pre.dead && pre.seat) { const h = (pre.self = pre.self || fresh()).hist = pre.self.hist || []; if (!h.length) h.push([pre.t, pre.level, pre.col, pre.stress]); }
        const r = baseAct(name, args);
        const s = G.state;
        if (s && s.seat && s.self && s.self.hist) {
            const h = s.self.hist, last = h[h.length - 1];
            if (!last || last[1] !== s.level || last[2] !== s.col || last[3] !== s.stress || last[0] !== s.t) { h.push([s.t, s.level, s.col, s.stress]); G.save(); G.render(); }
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
        return lines.map((e) => (e.hunt ? { t: e.t, text: e.n === 1 ? `Brought down ${e.foes[0]} in a hunt at ${e.place}.` : `Brought down ${e.n} foes in hunts at ${e.place}: ${[...new Set(e.foes)].join(', ')}.` } : e));
    }

    // A lane: a step line over the days. `pts` [[t, v]], the axis [0, span] in minutes. Empty (no path) when there are fewer than two points.
    function lane(label, note, pts, span, lo, hi, cls) {
        const W = 470, H = 18, x = (t) => ((t / span) * W).toFixed(0), y = (v) => (hi === lo ? H - 2 : (H - 2 - ((v - lo) / (hi - lo)) * (H - 4))).toFixed(0);
        let d = '';
        pts.forEach(([t, v], i) => { d += i === 0 ? `M${x(t)} ${y(v)}` : `H${x(t)}V${y(v)}`; });
        if (pts.length) d += `H${W}`;
        return html`<div class="lane"><div class="lk"><b>${label}</b>${note ? html`<span>${note}</span>` : ''}</div><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="${label} over the days">${pts.length >= 1 ? raw(`<path class="line ${cls}" d="${d}"/>`) : ''}</svg></div>`;
    }

    G.views.you = (s, route) => {
        const me = D().me, L = X().scales, sl = mine(s), here = D().places[s.loc], capped = !D().levels[s.level + 1];
        const healthPm = Math.round((1000 * s.hp) / s.hpMax), failure = G.failureBox(route);
        const today = fmt.day(s.t), days = Math.max(1, today + 1), span = days * 1440;
        const hist = (sl.hist && sl.hist.length ? sl.hist : [[D().start.t, D().start.level, D().start.col, D().start.stress]]);
        const series = (i) => hist.map((h) => [h[0], h[i]]).filter((p, k, a) => k === 0 || p[1] !== a[k - 1][1]);
        const peak = Math.max(...hist.map((h) => h[3]));
        const ticks = Array.from({ length: days + 1 }, (_, d) => d).filter((d) => days <= 10 || d % 5 === 0);
        const life = lifeLines(s);
        const rel = Object.values((s.people && s.people.rel) || {});
        const closest = rel.slice().sort((a, b) => (b.friend - a.friend) || (b.fam - a.fam)).slice(0, 8);
        const tie = (id) => (D().friends || []).find((f) => f.id === Number(id));
        const eat = [...new Set(s.feed.filter((f) => /^(Ate|Drank) /.test(f.text)).map((f) => f.text.replace(/^(Ate|Drank) /, '').replace(/\.$/, '')))].filter((n) => D().items[n]);
        const sum = (re) => s.feed.reduce((n, f) => { const m = re.exec(f.text); return m ? n + Number(m[1]) : n; }, 0);
        const count = (re) => s.feed.filter((f) => re.test(f.text)).length;
        const bought = count(/^Bought /), boughtCol = sum(/^Bought .* for (\d+) col/), sold = count(/^Sold /), soldCol = sum(/^Sold .* for (\d+) col/);
        const madeN = count(/^Made /), madeServ = sum(/^Made .*, (\d+) servings/), temp = count(/^Tempered /);
        const conds = s.conditions.filter((c) => c.until > s.t && D().conditions[c.key]);
        const parts = new Map();
        s.injuries.forEach((i) => { const l = parts.get(i.part) || []; l.push(i); parts.set(i.part, l); });
        const comfort = /comfort food: ([^·]+)$/.exec(me.background);
        const kv = (k, v) => html`<div class="kv"><span class="k">${k}</span><span>${v}</span></div>`;
        const dot = (list) => list.map((x, i) => html`${i ? ' · ' : ''}${x}`);
        const trait = (kind) => dot(X().traits.filter((t) => kind.includes(t.kind)).map((t) => html`${ui.trait(t.name)} <small class="muted">${t.level}</small>`));
        const gauge = (label, shown_, kind, share, tip) => html`<div class="gauge"><div class="g-k"><span>${label}</span><b>${shown_}</b></div>${ui.meter(kind, share, tip)}</div>`;
        const itemRow = (n, extra) => html`<span>${ui.item(n)}${extra ? html`<span class="n">${extra}</span>` : ''}</span>`;
        const pantryNames = s.pantry.filter((e) => !s.belt.some((b) => b.item === e.item));
        const packed = [...s.pack, ...pantryNames];
        // The twelve skills, all visible: each with a button for each of the three slots (the slot it holds is the heavy one).
        const aptitude = (sk) => X().traits.some((t) => t.kind === 'Aptitudes' && t.name.toLowerCase() === sk);
        const skillChip = (sk) => {
            const at = sl.slots.findIndex((x) => x && x.skill === sk), p = at >= 0 ? profOf(s, sl.slots[at]) : 0;
            return html`<div class="skchip${at >= 0 ? ' held' : ''}"><span class="skn" data-tip="${fmt.cap(sk)}${aptitude(sk) ? '\nYou have an aptitude for it' : ''}\nA skill grows only while slotted; slotting another in its place erases what it had learned">${fmt.cap(sk)}${aptitude(sk) ? ' ·' : ''}${at >= 0 ? html` <small class="muted">${p ? word(L.proficiency, p) : L.proficiency.below}</small>` : ''}</span><span class="sks">${[0, 1, 2].map((i) => html`<button type="button" class="skb${at === i ? ' on' : ''}${i === 2 && s.level < 2 ? ' off' : ''}" data-key="sk-${sk}-${i}" data-act="set-skill-slot" data-args='${JSON.stringify({ slot: i, skill: sk })}' data-tip="Slot ${i + 1}${i === 2 && s.level < 2 ? '\nOpens at level 2' : ''}">${i + 1}</button>`)}</span></div>`;
        };
        const tab = ui.tab('you', 'kit');
        const tabs = ui.tabs([{ id: 'kit', label: 'Kit' }, { id: 'skills', label: 'Skills' }, { id: 'traits', label: 'As dealt' }, { id: 'done', label: 'Done' }], 'you');
        const tabRows = {
            kit: [html`<div class="row"><span>Purse</span><span class="value">${fmt.n(s.col)} col</span></div>`,
                html`<div class="subhead"><span>Equipped</span></div><div class="items">${SLOTS.filter(([k]) => s.equipment[k]).map(([k]) => itemRow(s.equipment[k], k === 'weapon' ? `${s.weaponWear} / ${maxOf(s.equipment[k])}${plusOf(s) ? ' +' + plusOf(s) : ''}` : `${wearOf(s, k)} / ${maxOf(s.equipment[k])}`))}</div>`,
                html`<div class="subhead"><span>Belt</span><span>${s.belt.length} of ${D().start.beltPlaces} places</span></div><div class="items">${s.belt.length ? s.belt.map((b) => itemRow(b.item, `×${b.qty}`)) : html`<span class="muted">empty</span>`}</div>`,
                html`<div class="subhead"><span>Pack</span><span>${packUsed(s) > PACK_PLACES() ? `carrying ${packUsed(s)}, over the ${PACK_PLACES()} places it holds` : `${packUsed(s)} of ${PACK_PLACES()} places`}</span></div><div class="items">${packed.length ? packed.map((e) => itemRow(e.item, e.qty > 1 ? `×${e.qty}` : '')) : html`<span class="muted">nothing</span>`}</div>`],
            traits: [kv('Temperament', dot(me.temperament)), kv('Gifts', trait(['Gifts', 'Aptitudes'])), kv('Knacks', trait(['Knack', 'Keeping'])), kv('Flaws', trait(['Flaw'])),
                comfort ? kv('Comfort food', html`<span>${ui.icon('gyudon')}<span class="ref" data-tip="${comfort[1].trim()}\nYour comfort food: not in the pack's shops">${comfort[1].trim()}</span></span>`) : '', home0(s) ? kv('Home', home0(s)) : ''].filter(Boolean),
            done: [bought || sold ? kv('Trade', `${bought ? `Bought ${bought} for ${fmt.n(boughtCol)} col` : ''}${bought && sold ? '; ' : ''}${sold ? `sold ${sold} for ${fmt.n(soldCol)} col` : ''}.`) : '', madeN ? kv('Cooking', `${madeN} dish${madeN === 1 ? '' : 'es'} made, ${madeServ} servings.`) : '', temp ? kv('Smithing', `${temp} weapon${temp === 1 ? '' : 's'} tempered.`) : '',
                eat.length ? kv('Tasted', html`<span class="chips">${eat.map((n) => ui.ref('item', '', { id: n, rarity: rarityOf(n), icon: D().items[n].icon }))}</span>`) : ''].filter(Boolean),
        };
        const body = tab === 'skills' ? ui.pager(X().skills, { key: 'you-skills', grid: true, cls: 'skillgrid', render: skillChip })
            : ui.pager(tabRows[tab] && tabRows[tab].length ? tabRows[tab] : [html`<p class="unheard">Nothing yet.</p>`], { key: `you-${tab}`, render: (r) => r });
        const lifeRow = (l) => html`<div class="row dated"><span class="when">Day ${fmt.day(l.t)}</span><span>${ui.mentions(l.text)}</span></div>`;
        const cx = 190, cy = 70, ring = closest.slice(0, 6).map((r, i, a) => { const t = (-90 + (360 / Math.max(a.length, 1)) * i) * (Math.PI / 180); return { r, x: cx + 140 * Math.cos(t), y: cy + 50 * Math.sin(t) }; });
        const ego = ring.length ? raw(`<svg class="ego" viewBox="0 0 380 150" role="img" aria-label="The people closest to you">${ring.map(({ r, x, y }) => `<path class="${r.friend ? 'warm heavy' : 'trade light'}" d="M${cx} ${cy}L${x.toFixed(0)} ${y.toFixed(0)}"/>`).join('')}<circle class="self" cx="${cx}" cy="${cy}" r="6"/>${ring.map(({ r, x, y }) => `<a class="ref" data-ref="player:${r.id}" data-kind="player"><circle class="t0${r.dead ? ' gone' : ''}" cx="${x.toFixed(0)}" cy="${y.toFixed(0)}" r="4.5"/><text class="${r.friend ? 'near' : ''}${r.dead ? ' gone' : ''}" x="${(x + (x >= cx ? 9 : -9)).toFixed(0)}" y="${(y + (y > cy + 30 ? 14 : 4)).toFixed(0)}" text-anchor="${x >= cx ? 'start' : 'end'}">${ui.esc(r.name)}${r.dead ? '†' : ''}</text></a>`).join('')}</svg>`) : '';
        const closeRow = (r) => { const t = tie(r.id); return html`<div class="row person"><span>${ui.person(r.id)}${r.occ ? html`<span class="detail">${r.occ}</span>` : ''}</span><span class="detail">${t ? `${t.tie}, ${t.warmth}` : r.friend ? 'friend' : r.warmth}</span></div>`; };
        return {
            title: 'You',
            main: html`<article class="sheet youpage fill">
                <div class="yhead"><p class="kind">You · Floor 1 · day ${today}</p>
                    <h1 class="title">${ui.person(me.id)}</h1>
                    <p class="lede">${fmt.cap(me.outside)}.</p>
                    <dl class="facts"><div><dt>Level</dt><dd>${s.level}</dd></div><div><dt>Experience</dt><dd>${capped ? fmt.n(s.xp) : `${fmt.n(s.xp)} / ${fmt.n(s.xpNext)}`}</dd></div><div><dt>Now at</dt><dd>${ui.place(s.loc)}</dd></div>${s.band ? html`<div><dt>Band</dt><dd>${s.band}</dd></div>` : ''}</dl>${failure}</div>
                <div class="ycols fill">
                  <div class="col">
                    <section class="section fill"><h2>Life</h2>${life.length ? ui.tail(life, { key: 'you-life', render: lifeRow }) : html`<p class="unheard">Nothing yet.</p>`}</section>
                    <div class="group lanesgroup"><div class="lanes">${lane('Level', '', series(1), span, 1, Math.max(2, s.level), 's-xp')}${lane('Purse', '', series(2), span, Math.min(...hist.map((h) => h[2])), Math.max(...hist.map((h) => h[2])) || 1, 's-col')}${lane('Stress', `peak ${peak}`, series(3), span, 0, Math.max(10, peak), 's-stress')}</div>
                        <div class="axis">${ticks.map((d) => html`<span style="left:${(100 * d) / days}%">${d}</span>`)}</div></div>
                    <section class="section fill"><h2>Closest <a class="more-link" href="#/people">the people you know</a></h2><div class="egobox">${ego}</div>${closest.length ? ui.pager(closest, { key: 'you-closest', render: closeRow }) : html`<p class="unheard">No one yet.</p>`}</section>
                  </div>
                  <div class="col">
                    <div class="gauges">${gauge('Health', `${s.hp} / ${s.hpMax}`, 'hp', healthPm / 10, `${word(L.health, healthPm)}: ${s.hp} of ${s.hpMax}`)}${gauge('Fatigue', `${s.fatigue} / 1000`, 'fatigue', s.fatigue / 10, `${word(L.fatigue, s.fatigue)}: ${s.fatigue} of 1000`)}${gauge('Stress', `${s.stress} / 100`, 'stress', s.stress, `${word(L.stress, s.stress)}: ${s.stress} of 100; shaken from ${X().nerve.shakenAt}`)}</div>
                    <div class="bodyline">${kv('Body', html`${conds.length ? dot(conds.map((c) => html`${ui.condition(c.key)}${c.grade ? ' ' + roman(c.grade) : ''}`)) : html`<span class="muted">no condition</span>`}${parts.size ? html` · ${dot([...parts].map(([p, l]) => html`the ${p.replace(/-/g, ' ')} ${[...new Set(l.map((i) => i.wound || 'hurt'))].join(', ')} <small class="muted">mends by day ${fmt.day(Math.max(...l.map((i) => i.mendsAt)))}</small>`))}` : ''}${s.fatigue >= 550 ? html` ${here.inn ? ui.link('#/rest', 'Rest at the inn', { btn: true, quiet: false }) : ui.link('#/travel', 'Choose a way back', { btn: true, quiet: false })}` : ''}`)}</div>
                    ${tabs}
                    <div class="tabbody fill">${body}</div>
                  </div>
                </div>
            </article>`,
        };
    };
    function home0(s) { const h = mine(s).home; return h ? html`${ui.ref('place', h.name, { id: h.id, know: 'dwelling' })} <small class="muted">paid through day ${h.paidThrough}</small>` : null; }

    // ---- 21 · Pack ---------------------------------------------------------------------------------------------------------------------
    // Fitted: Worn, Carried and Store are always-visible tabs; a long list pages (ui.pagedTable). Nothing scrolls, nothing is behind a toggle.
    const head = (s, kind, title, facts, failure) => html`<div class="yhead">${ui.kind(kind)}<h1 class="display">${title}</h1>${ui.facts(facts)}${failure || ''}</div>`;
    const fixTab = (key, ids) => { if (!ids.includes(ui.state[`tab:${key}`])) ui.state[`tab:${key}`] = ids[0]; };
    G.views.pack = (s, route) => {
        const used = packUsed(s), max = PACK_PLACES(), home = mine(s).home, failure = G.failureBox(route);
        const spare = [];
        s.pack.forEach((e, i) => spare.push({ n: e.item, qty: e.qty, i, where: 'pack', e }));
        s.pantry.forEach((e, i) => spare.push({ n: e.item, qty: e.qty, i, where: 'pantry', e }));
        const spareFor = (key) => spare.filter((t) => isGear(t.n) && slotKey(X().gear[t.n]) === key);
        const hung = (n) => s.belt.some((b) => b.item === n);
        const acts = (t) => {
            const k = kindOf(t.n), a = [];
            if (isGear(t.n)) a.push(tbtn('equip', { item: t.n, at: t.i }, slotKey(X().gear[t.n]) === 'weapon' ? 'Wield' : 'Wear'));
            if (X().remedies[t.n]) a.push(tbtn('use', { item: t.n }, 'Use'));
            if (k === 'food' || k === 'drink') a.push(tbtn('consume', { item: t.n }, k === 'drink' ? 'Drink' : 'Eat'));
            if (k === 'consumable') a.push(tbtn('belt', { item: t.n, on: !hung(t.n) }, hung(t.n) ? 'Unhang' : 'Belt'));
            if (home) a.push(tbtn('stow', t.where === 'pack' ? { item: t.n, at: t.i } : { item: t.n }, 'Stow'));
            return html`<span class="acts">${a}</span>`;
        };
        const worn = SLOTS.map(([key, label]) => {
            const n = s.equipment[key], sp = spareFor(key)[0];
            const swap = sp ? tbtn('equip', { item: sp.n, at: sp.i }, key === 'weapon' ? 'Swap' : 'Wear', { tip: sp.n }) : '';
            if (!n) return [label, '', html`<span class="muted">Nothing</span>`, '', '', swap];
            return [label, art(n, { stat: ui.statOf(n) }), html`${ui.item(n, { noIcon: true, label: key === 'weapon' ? weaponLabel(s) : n })}`, durCell(wearOf(s, key), maxOf(n)), html`<span class="detail">${statLine(n)}</span>`, swap];
        });
        const carried = spare.map((t) => [art(t.n, { qty: t.qty > 1 ? t.qty : undefined }), ui.item(t.n, { noIcon: true }), String(t.qty), where(s, t), `${placeCount([{ item: t.n, qty: t.qty }])}`, acts(t)]);
        const store = home ? home.store.map((e, i) => [art(e.item), ui.item(e.item, { noIcon: true }), String(e.qty), '', tbtn('take', { item: e.item, at: i }, 'Take')]) : [];
        const ids = ['worn', 'carried'].concat(home ? ['store'] : []);
        fixTab('pack', ids);
        const tab = ui.tab('pack', 'worn');
        const tabs = ui.tabs([{ id: 'worn', label: 'Worn', count: SLOTS.filter(([k]) => s.equipment[k]).length }, { id: 'carried', label: 'Carried', count: carried.length }].concat(home ? [{ id: 'store', label: 'Store', count: home.store.length }] : []), 'pack');
        const body = tab === 'worn' ? ui.pagedTable(['', '', 'Item', 'Durability', 'Stats', ''], worn, { key: 'pack-worn', align: 'lllllr', cls: 'goods' })
            : tab === 'carried' ? (carried.length ? ui.pagedTable(['', 'Item', 'Qty', 'Kept', 'Places', ''], carried, { key: 'pack-carried', align: 'llrllr', cls: 'goods' }) : html`<p class="unheard">Nothing carried.</p>`)
            : (store.length ? ui.pagedTable(['', 'Item', 'Qty', '', ''], store, { key: 'pack-store', align: 'llrlr', cls: 'goods' }) : html`<p class="unheard">The store is empty.</p>`);
        return {
            title: 'Pack',
            main: html`${head(s, `What you wear and carry${s.belt.length ? ` · belt: ${s.belt.map((b) => `${b.item} ×${b.qty}`).join(', ')}` : ''}`, html`Pack ${cells(used, max)}`, [['Places', `${used} / ${max}`, used > max ? 'bad' : ''], ['Belt', `${s.belt.length} / ${D().start.beltPlaces}`], ['Weapon', `${s.weaponWear} / ${maxOf(s.equipment.weapon)}`], ['Purse', `${fmt.n(s.col)} col`, 'col']], failure)}
                <div class="packbar">${tabs}<span class="also">${ui.verb('Shop', { glyph: 'shop', hash: '#/shop', cls: 'sm' })}${ui.verb('Make', { glyph: 'make', hash: '#/make', cls: 'sm' })}</span></div><div class="tabbody fill">${body}</div>`,
        };
    };

    // ---- 22 · Shop ---------------------------------------------------------------------------------------------------------------------
    // Vendor tabs, category tabs (always visible), a find box, and a page of wares with Buy on every row.
    document.addEventListener('input', (e) => { if (e.target && e.target.matches && e.target.matches('[data-selffind]')) { ui.state.shopFind = e.target.value; ui.state.shopFindFocus = true; G.render(); } });
    const CAT_LABEL = { weapon: 'Weapons', armor: 'Armor', consumable: 'Remedies', tool: 'Tools', book: 'Books', page: 'Pages', drink: 'Drinks', ingredient: 'Ingredients', seed: 'Seeds', material: 'Materials', unclassified: 'Other' };
    G.views.shop = (s, route) => {
        const place = D().places[s.loc], vendors = place.vendors;
        if (!vendors.length) return { title: 'Shop', main: html`${head(s, 'Shop', ui.place(place.id), [['Purse', `${fmt.n(s.col)} col`, 'col']], G.failureBox(route))}<p class="unheard">No shop here.</p>${ui.link('#/travel', 'Choose a way', { btn: true })}` };
        const def = (vendors.find((v) => vendorKind(v) === 'general') || vendors[0]).slug;
        fixTab('vendor', [def].concat(vendors.map((v) => v.slug)));
        const cur = vendors.find((v) => v.slug === ui.state['tab:vendor']) || vendors.find((v) => v.slug === def);
        const used = packUsed(s), max = PACK_PLACES(), isSmith = cur.slug === X().smith.vendor, failure = G.failureBox(route);
        const pieces = [];
        SLOTS.forEach(([k]) => { if (s.equipment[k]) pieces.push({ target: k, name: s.equipment[k], label: k === 'weapon' ? weaponLabel(s) : s.equipment[k], v: wearOf(s, k) }); });
        s.pack.forEach((e, i) => { if (isGear(e.item)) pieces.push({ target: 'pack:' + i, name: e.item, label: e.item, v: e.wear ?? maxOf(e.item) }); });
        const quote = isSmith ? nextQuote(s) : null;
        const held = new Map();
        [...s.pantry, ...s.pack].forEach((e) => held.set(e.item, (held.get(e.item) || 0) + e.qty));
        const find = (ui.state.shopFind || '').trim().toLowerCase();
        const cats = GROUPS.map(([k]) => [k, cur.sells.filter(([n]) => kindOf(n) === k)]).filter(([, l]) => l.length);
        const ware = ([n, price]) => [art(n, { stat: ui.statOf(n) || undefined }), ui.item(n, { noIcon: true }), html`<span class="detail">${statLine(n)}</span>`, held.get(n) ? html`<span class="detail">hold ${held.get(n)}</span>` : '', ui.col(price), tbtn('buy', { vendor: cur.slug, item: n, qty: 1 }, 'Buy', { off: s.col < price })];
        const tabList = cats.map(([k, l]) => ({ id: k, label: CAT_LABEL[k], count: l.length })).concat([{ id: 'mend', label: quote ? 'Mend · temper' : 'Mend', count: pieces.length + (quote ? 1 : 0) }], cur.buys.length ? [{ id: 'sell', label: 'Sell' }] : []);
        fixTab('shopcat', tabList.map((t) => t.id));
        const tab = ui.tab('shopcat', tabList[0].id);
        const tabs = ui.tabs(tabList, 'shopcat');
        const WH = ['', 'Ware', 'Stat', '', 'Price', ''];
        let body;
        if (find) {
            const hits = cur.sells.filter(([n]) => n.toLowerCase().includes(find));
            body = hits.length ? ui.pagedTable(WH, hits.map(ware), { key: 'shop-find', align: 'lllrrr', cls: 'goods' }) : html`<p class="unheard">Nothing here matches.</p>`;
        } else if (tab === 'mend') {
            const work = pieces.map((p) => [art(p.name), ui.item(p.name, { noIcon: true, label: p.label }), durCell(p.v, maxOf(p.name)), p.v >= maxOf(p.name) ? '' : `to ${Math.max(p.v, mendTo(p.name))}`, ui.col(cur.repair), tbtn('repair', { vendor: cur.slug, target: p.target }, 'Mend', { off: p.v >= mendTo(p.name), tip: p.v >= mendTo(p.name) ? `A shop mends to ${mendTo(p.name)} of ${maxOf(p.name)}` : '' })]);
            if (quote) work.push([art(s.equipment.weapon), ui.item(s.equipment.weapon, { noIcon: true, label: weaponLabel(s) }), html`<span class="detail">${quote.units} ${quote.stock} (you hold ${stockUnits(s, quote.stock)}) · "${quote.odds}"</span>`, `to +${plusOf(s) + 1}`, ui.col(quote.col), tbtn('upgrade', { vendor: cur.slug }, 'Temper', { off: stockUnits(s, quote.stock) < quote.units })]);
            body = ui.pagedTable(['', 'Piece', 'Now', 'Quote', 'Cost', ''], work, { key: 'shop-mend', align: 'lllrrr', cls: 'goods' });
        } else if (tab === 'sell') {
            body = ui.pagedTable(['', 'It buys', 'You hold', 'Price', ''], cur.buys.map(([n, price]) => [art(n), ui.item(n, { noIcon: true }), html`<span class="detail">${heldQty(s, n) ? `${heldQty(s, n)} spare` : 'no spare'}</span>`, ui.col(price), tbtn('sell', { vendor: cur.slug, item: n, qty: 1 }, 'Sell', { off: !heldQty(s, n) })]), { key: 'shop-sell', align: 'lllrr', cls: 'goods' });
        } else {
            const list = (cats.find(([k]) => k === tab) || cats[0])[1];
            body = ui.pagedTable(WH, list.map(ware), { key: `shop-${cur.slug}-${tab}`, align: 'lllrrr', cls: 'goods' });
        }
        return {
            title: 'Shop',
            main: html`${head(s, `Shop · ${place.name}`, vendorLabel(s, cur), [['Purse', `${fmt.n(s.col)} col`, 'col'], ['Wares', String(cur.sells.length)], ['Mends for', `${cur.repair} col`, 'col'], ['Pack', `${used} / ${max}`, used > max ? 'bad' : '']], failure)}
                <div class="shopbar">${ui.tabs(vendors.map((v) => ({ id: v.slug, label: vendorLabel(s, v), count: v.sells.length })), 'vendor')}<input class="find" type="search" data-key="shop-find" data-selffind placeholder="Find a ware" value="${find}" aria-label="Find a ware"></div>
                ${tabs}<div class="tabbody fill">${body}</div>`,
        };
    };

    // ---- 23 · Policy -------------------------------------------------------------------------------------------------------------------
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
    G.views.policy = (s, route) => {
        const p = s.policy, hpMax = s.hpMax, failure = G.failureBox(route);
        const drinkAt = Math.round((p.potion_below * hpMax) / 1000), leaveAt = Math.round((p.retreat_below * hpMax) / 1000);
        const inn = nearestInn(s), innPlace = inn && D().places[inn.id], bed = innPlace && (innPlace.beds.find((b) => b.bed === p.lodging) || innPlace.beds[0]);
        const pct = (field, list) => choice('set-policy', field, p[field], list.map((v) => [v, `${v / 10}%`, `${Math.round((v * hpMax) / 1000)} of ${hpMax} health`]));
        const row = (label, tip, value, control) => [html`<span data-tip="${label}\n${tip}" tabindex="0"><b>${label}</b></span>`, html`<span class="detail">${value}</span>`, control];
        const talks = html`<span class="choice">${[1, 2, 3, 4].map((v) => html`<button type="button" class="${v === p.tavern_talk ? 'on' : ''}" data-act="set-policy" data-args='${JSON.stringify({ tavern_talk: v })}'>${v}</button>`)}</span>`;
        const rows = [
            row('Fights', 'Habit: a fight never waits, your reflexes fight it.\nBy hand: it stops and asks you for each move; if the clock runs out your habit takes the move.', p.fights === 'habit' ? 'by habit' : 'by hand', choice('set-policy', 'fights', p.fights, [['habit', 'Habit'], ['by-hand', 'By hand']])),
            row('Drink below', `Under ${p.potion_below / 10}% of health. In a fight your habit drinks when the clock runs out; after a hunt left to habit it drinks one if you end below.`, `${p.potion_below / 10}% · ${drinkAt} of ${hpMax}`, pct('potion_below', [0, 200, 300, 400, 500, 600])),
            row('Leave below', 'Read whenever your habit takes a fight move.', `${p.retreat_below / 10}% · ${leaveAt} of ${hpMax}`, pct('retreat_below', [0, 200, 300, 400, 500])),
            row('Encounters', 'When your side notices a foe first.\nNot read by the core slice: the captured hunts have no such moment.', fmt.words(p.encounters), choice('set-policy', 'encounters', p.encounters, [['avoid-stronger', 'Avoid stronger'], ['take-weaker', 'Take weaker'], ['always-fight', 'Always fight']])),
            row('Lodging', 'Where you lie down away from home.\nResting, and the standing policy when the clock runs out, use this bed.', bed ? `${innPlace.name}${inn.minutes ? `, ${inn.minutes} min away` : ''}` : 'no inn known', choice('set-policy', 'lodging', p.lodging, ['rough', 'bunk', 'room'].map((b) => { const bb = (D().places[s.loc].beds || []).find((x) => x.bed === b); return [b, `${fmt.cap(b)}${bb ? ' ' + bb.col : ''}`]; }))),
            row('Tavern talk', 'Conversations wanted a session, one to four.\nThe Tavern picks your session by this and by sharing.', `${p.tavern_talk} a session`, talks),
            row('Sharing', 'Open: eligible facts are shared.\nGuarded: secrets of 300 or more are withheld even from friends.\nSecretive: only reputation. Lies take an explicit tell.', p.share, choice('set-policy', 'share', p.share, [['open', 'Open'], ['guarded', 'Guarded'], ['secretive', 'Secretive']])),
        ];
        return {
            title: 'Policy',
            main: html`${head(s, 'Standing policy · acts for you when no answer comes', html`Policy ${ui.hint('When no answer comes\nThese reflexes act for you inside a fight, a hunt or a night. The same for every person; each change is an instant act.')}`, [['Fights', p.fights === 'habit' ? 'Habit' : 'By hand'], ['Drinks below', `${drinkAt} / ${hpMax}`], ['Leaves below', `${leaveAt} / ${hpMax}`], ['Lodging', bed ? `${fmt.cap(bed.bed)}${bed.col ? ` · ${bed.col} col` : ''}` : fmt.cap(p.lodging)]], failure)}
                <div class="hpbar"><span class="meter hp" style="--share:100" data-tip="Your health, drawn whole\n${hpMax}"></span><i style="--at:${p.potion_below / 10}"></i><b style="--at:${p.potion_below / 10}">drink ${drinkAt}</b><i style="--at:${p.retreat_below / 10}"></i><b class="low" style="--at:${p.retreat_below / 10}">leave ${leaveAt}</b></div>
                ${ui.pagedTable(null, rows, { key: 'policy', cls: 'controls fill' })}`,
        };
    };

    // ---- 24 · Make ---------------------------------------------------------------------------------------------------------------------
    G.views.make = (s, route) => {
        const place = D().places[s.loc], stations = place.stations, failure = G.failureBox(route);
        if (!stations.length) return { title: 'Make', main: html`${head(s, 'Make', ui.place(place.id), [['Purse', `${fmt.n(s.col)} col`, 'col']], failure)}<p class="unheard">No station here.</p>` };
        const plainStations = new Set(['kitchen', 'campfire']);
        const ids = stations.map((x) => x.name).concat(['pantry']);
        const def = stations.some((x) => x.name === 'kitchen') ? 'kitchen' : stations[0].name;
        if (!ids.includes(ui.state['tab:make'])) ui.state['tab:make'] = def;
        const tab = ui.tab('make', def);
        const cur = stations.find((x) => x.name === tab) || stations.find((x) => x.name === def);
        const plain = plainStations.has(cur.name), rows = plain ? X().fare.filter((r) => r.station === cur.name) : [];
        const priceOf = (r) => { let t = 0; for (const [n, q] of r.ingredients) { const c = buyable(s, n); if (c === null) return null; t += c * q; } return t + cur.fee; };
        const food = s.pantry.filter((e) => kindOf(e.item) === 'food' || kindOf(e.item) === 'drink');
        const hunger = s.conditions.find((x) => ['well-fed', 'peckish', 'hungry'].includes(x.key) && x.until > s.t);
        const tabs = ui.tabs(stations.map((x) => ({ id: x.name, label: fmt.cap(x.name.replace(/-/g, ' ')), count: x.fee ? `${x.fee} col` : 'free' })).concat([{ id: 'pantry', label: 'Pantry', count: food.length }]), 'make');
        let body;
        if (tab === 'pantry') body = food.length ? ui.pagedTable(null, food.map((e) => [art(e.item), ui.item(e.item, { noIcon: true }), `×${e.qty}`, html`<span class="detail">grade ${roman(e.grade)}</span>`, tbtn('consume', { item: e.item }, kindOf(e.item) === 'drink' ? 'Drink' : 'Eat')]), { key: 'make-pantry', align: 'llrlr', cls: 'goods' }) : html`<p class="unheard">The pantry holds nothing to eat.</p>`;
        else if (plain) body = ui.pagedTable(['', 'Dish', 'Time', 'Servings', 'Cost', 'Materials', ''], rows.map((r) => {
            const lack = r.ingredients.some(([n, q]) => pantryQty(s, n) < q), cost = priceOf(r);
            return [art(r.makes), ui.item(r.makes, { noIcon: true }), r.minutes >= 60 ? `${r.minutes / 60} h` : `${r.minutes} min`, String(r.servings), cost === null ? html`<span class="detail">not sold here</span>` : ui.col(cost),
                html`<span class="mats">${r.ingredients.map(([n, q]) => D().items[n] ? ui.itemTile(n, { size: 'sm', qty: q > 1 ? q : undefined, off: pantryQty(s, n) < q }) : html`<span class="itile sm blank" data-tip="${n}\nNot sold here" tabindex="0">?</span>`)}</span>`, tbtn('make', { recipe: r.slug }, 'Make', { off: lack })];
        }), { key: `make-${cur.name}`, align: 'llrrrll', cls: 'goods' });
        else body = html`<p class="unheard">${ui.hint('The ' + cur.name.replace(/-/g, ' ') + '\nSkilled work needs its craft slotted and a recipe from a book. Only combat is slotted and you hold no book.')} Not for you yet.</p>`;
        return {
            title: 'Make',
            main: html`${head(s, `Make · ${place.name}`, fmt.cap(cur.name.replace(/-/g, ' ')), [['Purse', `${fmt.n(s.col)} col`, 'col'], ['Fee', cur.fee ? `${cur.fee} col` : 'free', 'col'], ['Pantry', `${food.reduce((n, e) => n + e.qty, 0)} servings`], ['Hunger', hunger ? `${D().conditions[hunger.key].title}${hunger.grade ? ' ' + roman(hunger.grade) : ''}` : 'not recorded']], failure)}
                ${tabs}<div class="tabbody fill">${body}</div>`,
        };
    };

    // ---- 25 · Home ---------------------------------------------------------------------------------------------------------------------
    G.views.home = (s, route) => {
        const home = mine(s).home, failure = G.failureBox(route);
        const bunk = (D().places[0].beds || []).find((b) => b.bed === 'bunk');
        const rows = X().dwellings.map((d) => [html`${ui.ref('place', d.name, { id: d.id, know: 'dwelling' })}`, d.tenure === 'lease' ? 'Lease' : 'Room', fmt.cap(d.comfort), `${d.free} of ${d.beds}`, html`<span class="detail">${d.features.join(' · ')}</span>`, ui.col(d.col), home && home.id === d.id ? html`<span class="tag good">yours</span>` : tbtn('rent', { dwelling: d.id }, 'Rent', { off: s.col < d.col || !!home })]);
        return {
            title: 'Home',
            main: html`${head(s, `Home · ${D().places[0].name}`, html`${home ? ui.ref('place', home.name, { id: home.id, know: 'dwelling' }) : 'No home'} ${bunk ? ui.hint(`Without a home\nA bunk at the inn is ${bunk.col} col a night, ${bunk.col * 7} a week.`) : ''}${home ? ui.btn('move-out', {}, 'Move out') : ''}`, [['Rent', home ? `${home.weekly} col a week` : 'none', 'col'], ['Paid through', home ? `day ${home.paidThrough}` : 'none'], ['Store', home ? `${placeCount(home.store)} / ${storePlaces(home)}` : 'none'], ['Purse', `${fmt.n(s.col)} col`, 'col']], failure)}
                <div class="tabbody fill">${ui.pagedTable(['Dwelling', 'Kind', 'Comfort', 'Beds free', 'Features', 'Weekly', ''], rows, { key: 'home', align: 'lllllrr', cls: 'goods' })}</div>`,
        };
    };
})();

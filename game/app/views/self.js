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
        return { feed: `${fmt.cap(skill)} slotted in slot ${slot + 1}. ${lost}`.trim(), kind: 'event' };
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
        return { feed: `Bought ${n}${qty > 1 ? ' ×' + qty : ''} at ${vendorLabel(s, v)} for ${cost} col.`, kind: 'buy' };
    });
    G.defineAct('sell', (s, a, api) => {
        const v = vendorOf(s, api, a.vendor), n = a.item, qty = a.qty === undefined ? 1 : Number(a.qty);
        const row = v.buys.find(([name]) => name === n);
        if (!row) throw api.fail('missing-items', `${vendorLabel(s, v)} does not buy ${n}.`, 'It buys: ' + v.buys.map(([name, c]) => `${name} ${c} col`).join(', ') + '.');
        // The weapon in hand is not for sale (the sim answers missing-items for the only blade held).
        if (!(Number.isInteger(qty) && qty >= 1) || heldQty(s, n) < qty) throw api.fail('missing-items', `You hold no spare ${n}${qty > 1 ? ' ×' + qty : ''} to sell.`, s.equipment.weapon === n ? 'The one in your hand is not for sale.' : 'Nothing was sold.');
        removeHeld(s, n, qty);
        s.col += row[1] * qty;
        return { feed: `Sold ${n}${qty > 1 ? ' ×' + qty : ''} to ${vendorLabel(s, v)} for ${row[1] * qty} col.`, kind: 'buy' };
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
        return { feed: now > before ? `${vendorLabel(s, v)} mended ${piece.name}: ${before} to ${now} of ${maxOf(piece.name)}, ${fee} col.` : `${vendorLabel(s, v)} looked over ${piece.name} for ${fee} col: it is at ${before} and a shop mends only to ${to} of ${maxOf(piece.name)}.`, kind: 'buy' };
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
        return { feed: `The smith tempered ${s.equipment.weapon} to +${plus}: ${q.col} col and ${q.units} ${q.stock}.`, kind: 'buy', journal: `${D().me.name} had ${s.equipment.weapon} tempered to +${plus} at Tolbana.` };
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
        return { feed: `${key === 'weapon' ? 'Took up' : 'Put on'} ${a.item}${old ? `; ${old} went into the pack` : ''}.`, kind: 'event' };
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
        return { feed: `${k === 'food' ? 'Ate' : 'Drank'} one serving of ${n}.`, kind: 'event' };
    });
    G.defineAct('belt', (s, a, api) => {
        const n = a.item, hung = s.belt.find((b) => b.item === n);
        if (a.on === false) {
            if (!hung) throw api.fail('missing-items', `${n} does not hang on your belt.`);
            s.belt.splice(s.belt.indexOf(hung), 1);
            return { feed: `Took ${n} down from the belt.`, kind: 'event' };
        }
        if (kindOf(n) !== 'consumable') throw api.fail('invalid-params', `${n} is not a remedy or field tool; only those hang on the belt.`);
        if (!pantryQty(s, n)) throw api.fail('missing-items', `You hold no ${n} to hang.`);
        if (hung) { hung.qty = pantryQty(s, n); return {}; }
        if (s.belt.length >= D().start.beltPlaces) throw api.fail('no-room', `The belt has ${D().start.beltPlaces} places and all are taken.`, 'One kind of remedy to a place. Take something down first.');
        s.belt.push({ item: n, grade: 2, qty: pantryQty(s, n) });
        return { feed: `Hung ${n} on the belt, in reach in a fight.`, kind: 'event' };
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
        return { feed: `Stowed ${n}${qty > 1 ? ' ×' + qty : ''} in the store at ${h.name}.`, kind: 'event' };
    });
    G.defineAct('take', (s, a, api) => {
        const h = needHome(s, api), n = a.item, qty = a.qty === undefined ? 1 : Number(a.qty);
        const i = a.at !== undefined ? Number(a.at) : h.store.findIndex((e) => e.item === n), e = h.store[i];
        if (!e || e.item !== n || e.qty < qty) throw api.fail('missing-items', `Your store holds no ${n}${qty > 1 ? ' ×' + qty : ''}.`);
        if (!FOOD.has(kindOf(n)) && placeCount([...s.pack, ...s.pantry, { item: n, qty }]) > Math.max(PACK_PLACES(), packUsed(s))) throw api.fail('no-room', `There is no room in your pack for ${n}.`, `${packUsed(s)} of ${PACK_PLACES()} places are taken.`);
        e.qty -= qty; if (e.qty <= 0) h.store.splice(i, 1);
        if (goesToPantry(n)) addPantry(s, n, qty, 2); else addPack(s, n, qty, { wear: e.wear, plus: e.plus });
        return { feed: `Took ${n}${qty > 1 ? ' ×' + qty : ''} out of the store.`, kind: 'event' };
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
        return said.length ? { feed: `Standing policy: ${said.join(', ')}.`, kind: 'policy-set' } : {};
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
            return { ...out, feed: `${out.feed || ''} Your habit drank a draught at ${pct}%: ${heal} health back.`.trim() };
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
        return { minutes: r.minutes, feed: `Cooked ${r.makes} at the ${r.station}: ${r.servings} servings, ${G.fmt.span(r.minutes)}${st.fee ? `, ${st.fee} col` : ''}.`, kind: 'make', journal: `${D().me.name} cooked ${r.makes} at ${D().places[s.loc].name}.` };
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
        return { feed: `Took ${d.name}: ${d.col} col now, ${d.col} a week, paid through day ${me.home.paidThrough}.`, kind: 'event', journal: `${D().me.name} took ${d.name} as a home.` };
    });
    G.defineAct('move-out', (s, a, api) => {
        const me = own(s);
        if (!me.home) throw api.fail('not-allowed-here', 'You have no home to give up.');
        if (me.home.store.length) throw api.fail('not-allowed-here', 'Your store still holds goods.', 'Take them out first: what the pack does with goods left behind was not captured.');
        const name = me.home.name; me.home = null;
        return { feed: `Gave up ${name}. The rent already paid is not returned.`, kind: 'event', journal: `${D().me.name} gave up ${name}.` };
    });
    // =====================================================================================================================================
    // VIEWS: a picture first, a word second. Names are passed to the shared helpers by id, so each shows its hover card and opens its sheet.
    // =====================================================================================================================================
    const SKILL_GLYPH = { combat: 'strike', smithing: 'make', searching: 'search', tailoring: 'make', carpentry: 'make', cooking: 'make', mixing: 'gem', fishing: 'explore', 'first-aid': 'heart', foraging: 'explore', stalking: 'hunt', gardening: 'star' };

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

    // ---- 20 · You ----------------------------------------------------------------------------------------------------------------------
    G.views.you = (s, route) => {
        const me = D().me, L = X().scales, sl = mine(s), here = D().places[s.loc], capped = !D().levels[s.level + 1];
        const healthPm = Math.round((1000 * s.hp) / s.hpMax), picking = ui.state.slotPick;
        const fatigueWord = word(L.fatigue, s.fatigue), bunk = here.beds && here.beds.find((b) => b.bed === 'bunk');
        const failure = G.failureBox(route);
        const accent = failure || (s.fatigue >= 550 ? ui.now(`You are ${fatigueWord}.`, null, here.inn ? ui.link('#/rest', 'Rest at the inn', { btn: true, quiet: false }) : ui.link('#/travel', 'Choose a way back', { btn: true, quiet: false })) : '');
        const dial = (label, kind, value, max, glyph, words) => ui.dial({ label, kind, value, max, glyph, show: value, tip: `${label} ${fmt.n(value)} of ${fmt.n(max)}\n${words}` });
        const conds = s.conditions.filter((c) => c.until > s.t && D().conditions[c.key]);
        const ORD = ['First', 'Second', 'Third'];
        const profWord = (slot) => { const p = profOf(s, slot); return p ? word(L.proficiency, p) : L.proficiency.below; };
        const slotTile = (i) => {
            const slot = sl.slots[i], locked = i === 2 && s.level < 2;
            if (locked) return ui.verb('Closed', { glyph: 'plus', off: true, tip: `${ORD[i]} slot\nOpens at level 2` });
            if (!slot) return ui.verb('Empty', { glyph: 'plus', set: { slotPick: picking === i ? null : i }, on: picking === i, tip: `${ORD[i]} slot\nEmpty: slot a skill` });
            const p = profOf(s, slot);
            return ui.verb(fmt.cap(slot.skill), { glyph: SKILL_GLYPH[slot.skill] || 'star', cost: profWord(slot), set: { slotPick: picking === i ? null : i }, on: picking === i, tip: `${ORD[i]} slot · ${fmt.cap(slot.skill)}\n${p ? `${p} of 1,000` : 'Untrained'}\nChange: what it had learned is erased` });
        };
        const aptitude = (sk) => X().traits.some((t) => t.kind === 'Aptitudes' && t.name.toLowerCase() === sk);
        const byPart = [...new Set(s.injuries.map((i) => partName(i.part)))];
        return {
            title: 'You',
            main: html`<h1 class="display">${ui.person(me.id)} ${ui.badge(`Level ${s.level}`, { tone: 'xp', tip: `Level ${s.level}\n${G.xpToText(s)}` })}</h1>
                ${accent}
                <div class="selfrow">
                    <div class="bodycol">${ui.body(s.injuries, { caption: false })}${byPart.length ? html`<div class="chips">${byPart.slice(0, 4).map((p) => ui.badge(p, { tone: 'bad', tip: `${p}\nMends by day ${fmt.day(Math.max(...s.injuries.filter((i) => partName(i.part) === p).map((i) => i.mendsAt)))}` }))}</div>` : ''}</div>
                    <div class="bigdials">${dial('Health', 'hp', s.hp, s.hpMax, 'heart', word(L.health, healthPm))}${dial('Fatigue', 'fatigue', s.fatigue, 1000, 'fatigue', fatigueWord)}${dial('Stress', 'stress', s.stress, 100, 'stress', `${word(L.stress, s.stress)}\nShaken from ${X().nerve.shakenAt}`)}</div>
                </div>
                <div class="vgrid slots">${[0, 1, 2].map(slotTile)}</div>
                ${picking !== null && picking !== undefined && !(picking === 2 && s.level < 2) ? html`<div class="more-tray">${X().skills.map((sk) => { const other = sl.slots.some((x, j) => x && x.skill === sk && j !== picking); return ui.verb(fmt.cap(sk), { glyph: SKILL_GLYPH[sk] || 'star', act: 'set-skill-slot', args: { slot: picking, skill: sk }, cls: 'sm' + (other ? ' off' : ''), tip: `${fmt.cap(sk)}${aptitude(sk) ? '\nYou have an aptitude for it' : ''}${other ? '\nAlready in another slot' : '\nA skill grows only while slotted; this erases what the slot had learned'}` }); })}</div>` : ''}
                <div class="chips traits">${X().traits.map((t) => ui.trait(t.name === 'Sword' || t.name === 'Mixing' || t.name === 'Searching' ? t.name : t.name))}${conds.map((c) => ui.condition(c.key.toString()))}</div>`,
            right: html`<section class="module"><div class="chips">${ui.badge(`Level ${s.level}`, { tone: 'xp' })}${ui.badge(capped ? `${fmt.n(s.xp)} XP` : `${fmt.n(s.xp)} / ${fmt.n(s.xpNext)}`, { tone: 'xp', tip: G.xpToText(s) })}${ui.col(s.col)}</div>${ui.meter('xp', capped ? 100 : (100 * s.xp) / s.xpNext, G.xpToText(s))}</section>
                <section class="module"><div class="tiles">${SLOTS.filter(([k]) => s.equipment[k]).map(([k]) => ui.itemTile(s.equipment[k], { badge: String(wearOf(s, k)) }))}</div></section>`,
        };
    };

    // ---- 21 · Pack ---------------------------------------------------------------------------------------------------------------------
    G.views.pack = (s, route) => {
        const used = packUsed(s), max = PACK_PLACES(), home = mine(s).home, failure = G.failureBox(route);
        const spare = [];
        s.pack.forEach((e, i) => spare.push({ n: e.item, qty: e.qty, i, where: 'pack', e }));
        s.pantry.forEach((e, i) => spare.push({ n: e.item, qty: e.qty, i, where: 'pantry', e }));
        const spareFor = (key) => spare.filter((t) => isGear(t.n) && slotKey(X().gear[t.n]) === key);
        const action = (t) => {
            const k = kindOf(t.n);
            if (isGear(t.n)) return tbtn('equip', { item: t.n, at: t.i }, slotKey(X().gear[t.n]) === 'weapon' ? 'Wield' : 'Wear');
            if (X().remedies[t.n]) return tbtn('use', { item: t.n }, 'Use');
            if (k === 'food' || k === 'drink') return tbtn('consume', { item: t.n }, k === 'drink' ? 'Drink' : 'Eat');
            return '';
        };
        const hung = (n) => s.belt.some((b) => b.item === n);
        return {
            title: 'Pack',
            main: html`<h1 class="display">Pack ${cells(used, max)}</h1>
                ${failure}
                <div class="slots6">${SLOTS.map(([key, label]) => {
                    const n = s.equipment[key];
                    if (!n) { const sp = spareFor(key)[0]; return tcol(blank(label), sp ? tbtn('equip', { item: sp.n, at: sp.i }, key === 'weapon' ? 'Wield' : 'Wear', { tip: sp.n }) : ''); }
                    const sp = spareFor(key)[0];
                    return tcol(ui.itemTile(n, { size: 'lg', badge: `${wearOf(s, key)}`, tone: wearOf(s, key) / maxOf(n) < 0.5 ? 'bad' : '' }), sp ? tbtn('equip', { item: sp.n, at: sp.i }, 'Swap', { tip: `Swap for ${sp.n}` }) : '');
                })}</div>
                <div class="belt4"><span class="mark">${ui.glyph('pack')}</span>${Array.from({ length: D().start.beltPlaces }, (_, i) => { const b = s.belt[i]; return b ? tcol(ui.itemTile(b.item, { qty: b.qty }), tbtn('belt', { item: b.item, on: false }, 'Down', { tip: 'Take down from the belt' })) : tcol(blank('Belt'), ''); })}</div>
                <div class="tiles carry">${spare.filter((t) => !(isGear(t.n) && false)).map((t) => tcol(ui.itemTile(t.n, { qty: t.qty, badge: t.e.wear !== undefined ? `${t.e.wear}` : undefined }), html`${action(t)}${kindOf(t.n) === 'consumable' && !hung(t.n) ? tbtn('belt', { item: t.n, on: true }, 'Belt', { tip: 'Hang on the belt' }) : ''}${home ? tbtn('stow', t.where === 'pack' ? { item: t.n, at: t.i } : { item: t.n }, 'Stow') : ''}`))}</div>
                ${spare.length ? '' : html`<p class="unheard">Nothing carried.</p>`}`,
            right: home ? html`<section class="module"><div class="chips">${ui.badge(`${placeCount(home.store)} / ${storePlaces(home)}`, { tip: `Store at ${home.name}` })}</div><div class="tiles">${home.store.map((e, i) => tcol(ui.itemTile(e.item, { qty: e.qty }), tbtn('take', { item: e.item, at: i }, 'Take')))}</div></section>` : '',
        };
    };

    // ---- 22 · Shop ---------------------------------------------------------------------------------------------------------------------
    const VENDOR_GLYPH = { tavern: 'relax', grocer: 'make', general: 'shop', potions: 'heart', smith: 'make' };
    G.views.shop = (s, route) => {
        const place = D().places[s.loc], vendors = place.vendors;
        if (!vendors.length) return { title: 'Shop', main: html`<h1 class="display">${ui.place(place.id)}</h1>${G.failureBox(route) || ''}<p class="unheard">No shop here.</p>${ui.link('#/travel', 'Choose a way', { btn: true })}`, right: '' };
        const def = (vendors.find((v) => vendorKind(v) === 'general') || vendors[0]).slug;
        const cur = vendors.find((v) => v.slug === ui.state.vendor) || vendors.find((v) => v.slug === def);
        const used = packUsed(s), max = PACK_PLACES(), isSmith = cur.slug === X().smith.vendor, failure = G.failureBox(route);
        const pieces = [];
        SLOTS.forEach(([k]) => { if (s.equipment[k]) pieces.push({ target: k, name: s.equipment[k], v: wearOf(s, k) }); });
        s.pack.forEach((e, i) => { if (isGear(e.item)) pieces.push({ target: 'pack:' + i, name: e.item, v: e.wear ?? maxOf(e.item) }); });
        const worn = pieces.filter((p) => p.v < maxOf(p.name));
        const quote = isSmith ? nextQuote(s) : null;
        const held = new Map();
        [...s.pantry, ...s.pack].forEach((e) => held.set(e.item, (held.get(e.item) || 0) + e.qty));
        const groups = GROUPS.map(([k, title]) => [title, cur.sells.filter(([n]) => kindOf(n) === k)]).filter(([, l]) => l.length);
        return {
            title: 'Shop',
            main: html`<div class="vgrid vtabs">${vendors.map((v) => ui.verb(vendorLabel(s, v), { glyph: VENDOR_GLYPH[vendorKind(v)] || 'shop', set: { vendor: v.slug }, on: v.slug === cur.slug, cls: 'sm', tip: `${vendorLabel(s, v)}\n${v.sells.length} wares` }))}</div>
                ${failure}
                ${worn.length || quote ? html`<div class="tiles work">${worn.map((p) => tcol(ui.itemTile(p.name, { badge: `${p.v}`, tone: 'bad' }), tbtn('repair', { vendor: cur.slug, target: p.target }, `Mend ${cur.repair}`, { tone: 'col', off: p.v >= mendTo(p.name), tip: p.v >= mendTo(p.name) ? `A shop mends to ${mendTo(p.name)} of ${maxOf(p.name)}` : `Mends to ${mendTo(p.name)} of ${maxOf(p.name)}` })))}
                    ${quote ? tcol(ui.itemTile(s.equipment.weapon, { size: 'lg', badge: `+${plusOf(s) + 1}` }), tbtn('upgrade', { vendor: cur.slug }, `Temper ${quote.col}`, { tone: 'col', off: stockUnits(s, quote.stock) < quote.units, tip: `${quote.col} col and ${quote.units} ${quote.stock}\nChance: ${quote.odds}\nYou hold ${stockUnits(s, quote.stock)} ${quote.stock}` })) : ''}</div>` : ''}
                ${groups.map(([title, list]) => html`<div class="group">${title}</div><div class="tiles stock">${list.map(([n, price]) => tcol(ui.itemTile(n, { qty: held.get(n) ? held.get(n) : undefined }), tbtn('buy', { vendor: cur.slug, item: n, qty: 1 }, `${price}`, { tone: 'col', off: s.col < price, tip: `Buy ${n}\n${price} col` })))}</div>`)}
                ${cur.buys.length ? html`<div class="group">Sells back</div><div class="tiles">${cur.buys.map(([n, price]) => tcol(ui.itemTile(n), tbtn('sell', { vendor: cur.slug, item: n, qty: 1 }, `${price}`, { tone: 'col', off: !heldQty(s, n), tip: `Sell ${n}\n${price} col${heldQty(s, n) ? '' : '\nYou hold no spare'}` })))}</div>` : ''}`,
            right: html`<section class="module"><div class="chips">${ui.col(s.col)}${cells(used, max)}</div></section>
                <section class="module"><div class="tiles">${[...held].slice(0, 12).map(([n, q]) => ui.itemTile(n, { qty: q }))}</div></section>`,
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
        const row = (glyph, label, tip, control) => html`<div class="prow"><span class="plabel" data-tip="${label}\n${tip}" tabindex="0">${ui.glyph(glyph)}<b>${label}</b></span>${control}</div>`;
        const talks = html`<span class="choice">${[1, 2, 3, 4].map((v) => html`<button type="button" class="${v === p.tavern_talk ? 'on' : ''}" data-act="set-policy" data-args='${JSON.stringify({ tavern_talk: v })}'>${v}</button>`)}</span>`;
        return {
            title: 'Policy',
            main: html`<h1 class="display">Policy ${ui.hint('When no answer comes\nThese reflexes act for you inside a fight, a hunt or a night. The same for every person; each change is an instant act.')}</h1>
                ${failure}
                ${row('strike', 'Fights', 'Habit: a fight never waits, your reflexes fight it.\nBy hand: it stops and asks you for each move; if the clock runs out your habit takes the move.', choice('set-policy', 'fights', p.fights, [['habit', 'Habit'], ['by-hand', 'By hand']]))}
                <div class="hpbar"><span class="meter hp" style="--share:100" data-tip="Your health, drawn whole\n${hpMax}"></span><i style="--at:${p.potion_below / 10}"></i><b style="--at:${p.potion_below / 10}">drink ${drinkAt}</b><i style="--at:${p.retreat_below / 10}"></i><b class="low" style="--at:${p.retreat_below / 10}">leave ${leaveAt}</b></div>
                ${row('heart', 'Drink below', `Under ${p.potion_below / 10}% of health: ${drinkAt} of ${hpMax}.\nIn a fight your habit drinks when the clock runs out; after a hunt left to habit it drinks one if you end below.`, pct('potion_below', [0, 200, 300, 400, 500, 600]))}
                ${row('leave', 'Leave below', `Under ${p.retreat_below / 10}%: ${leaveAt} of ${hpMax}.\nRead whenever your habit takes a fight move.`, pct('retreat_below', [0, 200, 300, 400, 500]))}
                ${row('pace', 'Encounters', 'When your side notices a foe first.\nNot read by the core slice: the captured hunts have no such moment.', choice('set-policy', 'encounters', p.encounters, [['avoid-stronger', 'Avoid stronger'], ['take-weaker', 'Take weaker'], ['always-fight', 'Always fight']]))}
                ${row('bed', 'Lodging', 'Where you lie down away from home.\nResting, and the standing policy when the clock runs out, use this bed.', choice('set-policy', 'lodging', p.lodging, ['rough', 'bunk', 'room'].map((b) => { const bb = (D().places[s.loc].beds || []).find((x) => x.bed === b); return [b, `${fmt.cap(b)}${bb ? ' ' + (bb.col ? bb.col : '0') : ''}`]; })))}
                ${row('talk', 'Tavern talk', 'Conversations wanted a session, one to four.\nThe Tavern picks your session by this and by sharing.', talks)}
                ${row('info', 'Sharing', 'Open: eligible facts are shared.\nGuarded: secrets of 300 or more are withheld even from friends.\nSecretive: only reputation. Lies take an explicit tell.', choice('set-policy', 'share', p.share, [['open', 'Open'], ['guarded', 'Guarded'], ['secretive', 'Secretive']]))}`,
            right: ui.card({ head: 'If no answer comes', glyph: 'bed', tip: 'What the standing policy does when the decision clock runs out' }, s.fight ? html`<p class="detail">Your habit takes the move.</p>` : bed ? html`<div class="chips">${ui.place(innPlace.id)}${ui.badge(bed.bed)}${ui.badge(bed.col ? `${bed.col} col` : 'free', { tone: bed.col ? 'col' : '' })}${ui.badge('6 h')}${inn.minutes ? ui.badge(`walk ${inn.minutes} min`) : ''}</div>` : html`<p class="detail">No inn is known.</p>`),
        };
    };

    // ---- 24 · Make ---------------------------------------------------------------------------------------------------------------------
    G.views.make = (s, route) => {
        const place = D().places[s.loc], stations = place.stations, failure = G.failureBox(route);
        if (!stations.length) return { title: 'Make', main: html`<h1 class="display">${ui.place(place.id)}</h1><p class="unheard">No station here.</p>`, right: '' };
        const plainStations = new Set(['kitchen', 'campfire']);
        const cur = stations.find((x) => x.name === ui.state.station) || stations.find((x) => x.name === 'kitchen') || stations[0];
        const plain = plainStations.has(cur.name), rows = plain ? X().fare.filter((r) => r.station === cur.name) : [];
        const made = mine(s).made, lastDish = made && X().fare.find((r) => r.slug === made.recipe);
        const priceOf = (r) => { let t = 0; for (const [n, q] of r.ingredients) { const c = buyable(s, n); if (c === null) return null; t += c * q; } return t + cur.fee; };
        const food = s.pantry.filter((e) => kindOf(e.item) === 'food' || kindOf(e.item) === 'drink');
        return {
            title: 'Make',
            main: html`<div class="vgrid vtabs">${stations.map((x) => ui.verb(fmt.cap(x.name.replace(/-/g, ' ')), { glyph: 'make', set: { station: x.name }, on: x.name === cur.name, off: !plainStations.has(x.name), cls: 'sm', cost: { text: x.fee ? `${x.fee} col` : 'free', tone: 'col' }, tip: plainStations.has(x.name) ? `The ${x.name}\nPlain fare: no book, no slotted craft` : `The ${x.name.replace(/-/g, ' ')}\nNeeds its craft slotted and a recipe from a book; you hold none` }))}</div>
                ${failure}
                ${plain ? html`<div class="rgrid">${rows.map((r) => {
                    const lack = r.ingredients.some(([n, q]) => pantryQty(s, n) < q), cost = priceOf(r);
                    return html`<div class="rtile">${ui.itemTile(r.makes, { size: 'lg' })}<div class="chips">${ui.badge(r.minutes >= 60 ? `${r.minutes / 60} h` : `${r.minutes} min`, { tip: `${r.servings} servings` })}${ui.badge(cost === null ? 'not sold' : `${cost} col`, { tone: 'col', tip: cost === null ? 'Some of it is not sold here' : `Ingredients at this town's shops plus ${cur.fee} col; what you hold costs nothing` })}</div>
                        <div class="ings">${r.ingredients.map(([n, q]) => D().items[n] ? ui.itemTile(n, { size: 'sm', badge: q > 1 ? `×${q}` : undefined, off: pantryQty(s, n) < q }) : html`<span class="itile sm blank" data-tip="${n}\nNot sold here" tabindex="0">?</span>`)}</div>
                        ${tbtn('make', { recipe: r.slug }, 'Make', { off: lack })}</div>`;
                })}</div>` : html`<p class="unheard">${ui.hint('The ' + cur.name + '\nSkilled work needs its craft slotted and a recipe from a book. Only combat is slotted and you hold no book.')} Not for you yet.</p>`}
                ${made && lastDish ? html`<div class="chips">${ui.itemTile(lastDish.makes, { qty: made.servings, size: 'sm' })}${ui.badge(`${made.minutes} min`)}</div>` : ''}`,
            right: html`<section class="module"><div class="chips">${ui.col(s.col)}</div><div class="tiles">${food.length ? food.map((e) => tcol(ui.itemTile(e.item, { qty: e.qty }), tbtn('consume', { item: e.item }, kindOf(e.item) === 'drink' ? 'Drink' : 'Eat'))) : ''}</div></section>`,
        };
    };

    // ---- 25 · Home ---------------------------------------------------------------------------------------------------------------------
    G.views.home = (s, route) => {
        const home = mine(s).home, failure = G.failureBox(route);
        const bunk = (D().places[0].beds || []).find((b) => b.bed === 'bunk');
        return {
            title: 'Home',
            main: html`<h1 class="display">${home ? ui.ref('place', home.name, { id: home.id, know: 'dwelling' }) : 'Home'} ${bunk ? ui.hint(`Without a home\nA bunk at the inn is ${bunk.col} col a night, ${bunk.col * 7} a week.`) : ''}</h1>
                ${failure}
                ${home ? html`<div class="chips">${ui.badge(`to day ${home.paidThrough}`, { tip: `Paid through day ${home.paidThrough}` })}${ui.badge(`${home.weekly} / wk`, { tone: 'col' })}${ui.badge(`store ${placeCount(home.store)} / ${storePlaces(home)}`, { tip: 'Places in the store' })}${ui.btn('move-out', {}, 'Move out')}</div>` : ''}
                <div class="dgrid">${X().dwellings.map((d) => html`<div class="dtile${home && home.id === d.id ? ' mine' : ''}">${ui.ref('place', d.name, { id: d.id, know: 'dwelling' })}<div class="chips">${ui.badge(`${d.col} / wk`, { tone: 'col', tip: `${d.col} col now and a week; the first week is paid on taking it` })}${ui.badge(d.tenure === 'lease' ? 'lease' : d.comfort, { tip: `${d.tenure === 'lease' ? 'A lease' : 'A room to let'} · ${d.comfort}` })}</div>${home && home.id === d.id ? html`<span class="tag good">yours</span>` : tbtn('rent', { dwelling: d.id }, 'Rent', { off: s.col < d.col || !!home })}</div>`)}</div>`,
            right: html`<section class="module"><div class="chips">${ui.col(s.col)}${s.loc !== 0 ? ui.place(0) : ''}</div></section>`,
        };
    };
})();

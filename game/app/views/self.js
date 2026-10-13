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

    // ---- shared drawing ---------------------------------------------------------------------------------------------------------
    const gearLine = (n) => {
        const g = X().gear[n];
        if (!g) return '';
        if (g.power !== undefined) return `${g.family} · power ${g.power} · ${g.hands === 2 ? 'two hands' : 'one hand'} · durability ${g.integrity}`;
        const p = g.protection || {};
        return `${g.slot} · slash ${p.slash || 0} · pierce ${p.pierce || 0} · blunt ${p.blunt || 0} · durability ${g.integrity}`;
    };
    const itemRef = (n, extra, label) => {
        const it = D().items[n] || {};
        const lines = [n, it.lede, gearLine(n), extra].filter(Boolean).join('\n');
        return ui.ref('item', label || n, { rarity: rarityOf(n), tip: lines, icon: it.icon });
    };
    const tile = (n, qty, extra) => html`<span class="gtile" data-rarity="${rarityOf(n)}" data-tip="${[n, (D().items[n] || {}).lede, gearLine(n), extra].filter(Boolean).join('\n')}" tabindex="0">${ui.icon((D().items[n] || {}).icon)}${qty > 1 ? html`<b>${qty}</b>` : ''}</span>`;
    const choice = (act, field, value, opts) => html`<span class="choice">${opts.map(([v, label, tip]) => html`<button type="button" class="${v === value ? 'on' : ''}" data-act="${act}" data-args='${JSON.stringify({ [field]: v })}'${tip ? raw(` data-tip="${ui.esc(tip)}"`) : ''}>${label}</button>`)}</span>`;
    const tabs = (key, current, list) => html`<div class="tabs" role="tablist">${list.map(([id, label, note, off]) => html`<button type="button" role="tab" class="${id === current ? 'on' : ''}${off ? ' off' : ''}" data-ui='${JSON.stringify({ [key]: id })}'>${label}${note ? html`<small>${note}</small>` : ''}</button>`)}</div>`;
    const head = (s, kind, title, lede) => html`${ui.when(s)}<div class="kind" style="margin-top:var(--s3)">${kind}</div><h1 class="display" style="margin-top:var(--s2)">${title}</h1>${lede ? html`<p class="lede">${lede}</p>` : ''}`;
    const cells = (used, max) => html`<span class="cells" data-tip="Places in the pack: ${used} of ${max}${used > max ? '\nOver full: the shops let a stack of food in without asking for room' : ''}">${Array.from({ length: Math.max(max, used) }, (_, i) => html`<i class="${i < used ? (i >= max ? 'over' : 'taken') : ''}"></i>`)}</span>`;
    const durMeter = (v, max, tip) => ui.meter('dur' + (v / max < 0.5 ? ' low' : ''), (100 * v) / max, tip);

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
    // VIEWS
    // =====================================================================================================================================
    // ---- a ladder: a gauge and the pack's own rungs under it -----------------------------------------------------------------------------
    // `scale` is a row of G.self.scales, `v` the figure on the scale's own unit, `top` its top (1000, or 100 for stress), `marks` [{at, label, bad}] drawn on the track.
    function ladder({ label, shown, of, v, top, scale, meter, marks = [], note, tip }) {
        const here = word(scale, v), pos = (r) => (100 * r) / top;
        return html`<div class="ladder${marks.length ? ' marked' : ''}"><div class="top"><span>${label}</span><b>${shown} <span class="muted">of ${of}${note ? ' · ' + note : ''}</span></b></div>
            <span class="track">${meter}${scale.rungs.map(([r]) => html`<i style="--at:${pos(r)}"></i>`)}${marks.map((m) => html`<i class="${m.bad ? 'mark' : 'set'}" style="--at:${m.at}"></i><b style="--at:${m.at}">${m.label}</b>`)}</span>
            <span class="words"><i class="first${here === scale.below ? ' is' : ''}" style="--at:0">${scale.below}</i>${scale.rungs.map(([r, w]) => html`<i class="${w === here ? 'is' : ''}" style="--at:${pos(r)}">${w}</i>`)}</span></div>`;
    }

    // ---- 20 · You ---------------------------------------------------------------------------------------------------------------------------------
    function skillRows(s) {
        const me = mine(s), P = X().scales.proficiency, picking = ui.state.slotPick;
        const ORD = ['First', 'Second', 'Third'];
        const aptitude = (sk) => X().traits.some((t) => t.kind === 'Aptitudes' && t.name.toLowerCase() === sk);
        return [0, 1, 2].map((i) => {
            const slot = me.slots[i], locked = i === 2 && s.level < 2;
            const body = slot
                ? html`<strong>${fmt.cap(slot.skill)}</strong> <span class="detail">${(() => { const p = profOf(s, slot); return p ? `${word(P, p)} · ${p} of 1,000` : P.below; })()}</span>`
                : html`${locked ? 'Closed' : 'Empty'} <span class="detail">${locked ? 'opens at level 2' : 'nothing growing'}</span>`;
            return html`<div class="srow${slot ? '' : ' empty'}"><span class="part">${ORD[i]}</span><span class="grow">${body}</span>${locked ? '' : ui.setUi({ slotPick: picking === i ? null : i }, slot ? 'Change' : 'Slot a skill')}</div>
                ${picking === i && !locked ? html`<div class="chooser">${X().skills.map((sk) => {
                    const other = me.slots.some((x, j) => x && x.skill === sk && j !== i);
                    return ui.btn('set-skill-slot', { slot: i, skill: sk }, html`${fmt.cap(sk)}${aptitude(sk) ? ' · aptitude' : ''}`, { cls: other ? 'off' : '', tip: other ? 'Already in another slot' : aptitude(sk) ? `You have an aptitude for ${sk}` : '' });
                })}<span class="note">A skill grows only while it is slotted; putting another in its place erases what it had learned. The third slot opens at level 2.</span></div>` : ''}`;
        });
    }

    G.views.you = (s, route) => {
        const me = D().me, X_ = X(), L = X_.scales, sl = mine(s);
        const healthPm = Math.round((1000 * s.hp) / s.hpMax), capped = !D().levels[s.level + 1];
        const fatigueWord = word(L.fatigue, s.fatigue), here = D().places[s.loc], bunk = here.beds && here.beds.find((b) => b.bed === 'bunk');
        const failure = G.failureBox(route);
        let accent = failure;
        if (!accent && s.fatigue >= 550) {
            accent = ui.now(`You are ${fatigueWord}.`, `Fatigue ${fmt.n(s.fatigue)} of 1,000. From 750 you are spent, and from 900 exhausted.${here.inn ? ` A bunk at the inn is ${bunk.col} col; the rough is free.` : ' There is no inn here.'}`,
                here.inn ? html`${ui.link('#/rest', 'Rest at the inn', { btn: true, quiet: false })}` : html`${ui.link('#/travel', 'Choose a way back', { btn: true, quiet: false })}`);
        } else if (!accent && healthPm < 700) {
            accent = ui.now(`Your health is ${word(L.health, healthPm)}.`, `${s.hp} of ${s.hpMax}. ${s.injuries.length ? 'Wounds are still mending.' : ''}`, here.inn ? ui.link('#/rest', 'Rest at the inn', { btn: true, quiet: false }) : '');
        }
        const conds = s.conditions.filter((c) => c.until > s.t).map((c) => ({ c, d: D().conditions[c.key] })).filter((x) => x.d);
        const byPart = new Map();
        s.injuries.forEach((i) => { const l = byPart.get(i.part) || []; l.push(i); byPart.set(i.part, l); });
        const marks = [{ at: s.policy.potion_below / 10, label: 'drink' }, { at: s.policy.retreat_below / 10, label: 'leave' }];
        const groups = ['Gifts', 'Flaw', 'Aptitudes', 'Knack', 'Keeping'];
        return {
            title: 'You',
            main: html`${head(s, 'You', me.name, me.outside.replace(/^a /, 'A '))}
                ${ui.facts([['Level', String(s.level)], ['Experience', capped ? fmt.n(s.xp) : `${fmt.n(s.xp)} of ${fmt.n(s.xpNext)}`, 'xp'], ['Purse', `${fmt.n(s.col)} col`, 'col'], ['Background', me.background.split(' · ').slice(0, 2).join(', ')]])}
                ${accent}
                ${ladder({ label: 'Health', shown: s.hp, of: s.hpMax, v: healthPm, top: 1000, scale: L.health, meter: ui.meter('hp', healthPm / 10, `Health ${s.hp} / ${s.hpMax}`), marks, note: word(L.health, healthPm) })}
                ${ladder({ label: 'Fatigue', shown: fmt.n(s.fatigue), of: '1,000', v: s.fatigue, top: 1000, scale: L.fatigue, meter: ui.meter('fatigue', s.fatigue / 10, `Fatigue ${s.fatigue} / 1,000`), note: fatigueWord })}
                ${ladder({ label: 'Stress · nerve', shown: s.stress, of: '100', v: s.stress, top: 100, scale: L.stress, meter: ui.meter('stress', s.stress, `Stress ${s.stress} / 100`), marks: [{ at: X_.nerve.shakenAt, label: `shaken from ${X_.nerve.shakenAt}`, bad: true }], note: word(L.stress, s.stress) })}
                <div class="cols" style="margin-top:var(--s4)"><div>
                    <section class="section" style="margin-top:0"><h2>The body</h2><div class="bodybox">${ui.body(s.injuries)}<div>
                        ${byPart.size ? [...byPart].map(([part, list]) => {
                            const wounds = list.map((i) => i.wound || 'hurt'), mend = Math.max(...list.map((i) => i.mendsAt));
                            const kinds = [...new Set(wounds)].map((w) => { const n = wounds.filter((x) => x === w).length; return n > 1 ? `${n} × ${w}` : w; });
                            return html`<div class="srow"><span class="part">${partName(part)}</span><span class="grow">${kinds.join(', ')} <span class="detail">light · mends day ${fmt.day(mend)}, ${fmt.clock(mend)}</span></span></div>`;
                        }) : html`<p class="unheard">Nothing is hurt.</p>`}
                        <a class="more" href="#/here">${here.care ? 'The town’s healer: ' + here.care.replace(/^the town's healer \(/, '').replace(/\)$/, '') + '.' : 'There is no healer here.'}</a></div></div></section>
                    <section class="section"><h2>Conditions</h2>${conds.length ? conds.map(({ c, d }) => ui.row(html`<span class="ref" data-tip="${d.title}\n${d.text}" tabindex="0">${d.title}${c.grade ? ' ' + roman(c.grade) : ''}</span>`, c.until >= 1e9 ? 'lasting' : `${fmt.span(Math.max(1, c.until - s.t))} left`)) : html`<p class="unheard">No condition is on you.</p>`}</section>
                </div><div>
                    <section class="section" style="margin-top:0"><h2>Skills · three slots</h2>${skillRows(s)}<a class="more">${(() => { const w = wins(s); return w ? `Combat has grown ${COMBAT_PER_WIN} of 1,000 for each of the ${w} fights you won.` : 'A skill grows only while it is slotted.'; })()}</a></section>
                    <section class="section"><h2>As dealt</h2>${groups.map((g) => { const list = X_.traits.filter((t) => t.kind === g); return html`<div class="row traits"><span class="k">${g}</span><span class="v">${list.map((t, i) => html`${i ? ' · ' : ''}<span class="trait${g === 'Flaw' ? ' flaw' : ''}" data-tip="${t.full}${t.level === 'I' ? '' : ' ' + t.level}\n${t.text}" tabindex="0">${t.name}</span> <small>${t.level}</small>`)}</span></div>`; })}</section>
                </div></div>`,
            right: html`<section class="section"><h2>Level ${s.level} <span class="aside">${capped ? 'as far as the captured plays go' : G.xpToText(s)}</span></h2>
                    ${ui.meter('xp', capped ? 100 : (100 * s.xp) / s.xpNext, G.xpToText(s))}
                    <div class="levels" style="margin-top:var(--s2)">${Object.values(D().levels).map((l) => html`<div class="row${l.level === s.level ? ' now-level' : ''}"><span>Level ${l.level}</span><span class="detail">${l.hpmax} health · ${fmt.n(l.xpnext)} XP to the next</span></div>`)}
                    <a class="more">Levels past ${Math.max(...Object.keys(D().levels).map(Number))} were not captured.</a></div></section>
                <section class="section"><h2>By the numbers</h2>${ui.row('Health', html`${s.hp} / ${s.hpMax}`)}${ui.row('Fatigue', html`${fmt.n(s.fatigue)} / 1,000`)}${ui.row('Stress', html`${s.stress} / 100`)}${ui.row('Purse', ui.col(s.col))}${ui.row('Pack', html`${packUsed(s)} of ${PACK_PLACES()} places`)}</section>
                <section class="section"><h2>Worn <span class="aside"><a href="#/pack">pack</a></span></h2>${SLOTS.filter(([k]) => s.equipment[k]).map(([k, label]) => ui.row(html`<span class="detail">${label}</span> ${itemRef(s.equipment[k], '', k === 'weapon' ? weaponLabel(s) : null)}`, html`${wearOf(s, k)} / ${maxOf(s.equipment[k])}`))}</section>
                <section class="section"><h2>Standing policy <span class="aside"><a href="#/policy">policy</a></span></h2>${ui.row('Drinks below', `${s.policy.potion_below / 10}% · ${Math.round((s.policy.potion_below * s.hpMax) / 1000)} health`)}${ui.row('Leaves a fight below', `${s.policy.retreat_below / 10}% · ${Math.round((s.policy.retreat_below * s.hpMax) / 1000)} health`)}${ui.row('Fights', s.policy.fights === 'habit' ? 'by habit' : 'by hand')}</section>`,
        };
    };

    // ---- 21 · Pack -------------------------------------------------------------------------------------------------------------------------------
    function packGroups(s) {
        // Every thing carried and not worn, with where it lives and what can be done to it.
        const out = [];
        s.pack.forEach((e, i) => { if (!STOCK()[e.item]) out.push({ n: e.item, qty: e.qty, i, where: 'pack', wear: e.wear, plus: e.plus }); });
        s.pantry.forEach((e, i) => out.push({ n: e.item, qty: e.qty, i, where: 'pantry', grade: e.grade }));
        return out;
    }
    function rowActs(s, t, home) {
        const k = kindOf(t.n), acts = [];
        if (isGear(t.n)) acts.push(ui.btn('equip', { item: t.n, at: t.i }, SLOTS.find(([key]) => key === slotKey(X().gear[t.n]))[0] === 'weapon' ? 'Wield' : 'Wear'));
        if (X().remedies[t.n]) acts.push(ui.btn('use', { item: t.n }, 'Use'));
        if (k === 'consumable') { const hung = s.belt.some((b) => b.item === t.n); acts.push(ui.btn('belt', { item: t.n, on: !hung }, hung ? 'Take down' : 'Hang on belt')); }
        if (k === 'food' || k === 'drink') acts.push(ui.btn('consume', { item: t.n }, k === 'drink' ? 'Drink' : 'Eat'));
        acts.push(ui.btn('stow', t.where === 'pack' ? { item: t.n, at: t.i } : { item: t.n }, 'Stow', { tip: home ? '' : 'Needs a home with a store' }));
        return acts;
    }
    G.views.pack = (s, route) => {
        const used = packUsed(s), max = PACK_PLACES(), me = mine(s), home = me.home;
        const w = s.equipment.weapon, wear = s.weaponWear, wmax = maxOf(w), carried = packGroups(s);
        const spareFor = (key) => s.pack.map((e, i) => ({ e, i })).filter(({ e }) => isGear(e.item) && slotKey(X().gear[e.item]) === key);
        const idle = SLOTS.map(([k]) => (!s.equipment[k] ? spareFor(k)[0] : null)).find(Boolean);
        const failure = G.failureBox(route);
        let accent = failure;
        if (!accent && idle) accent = ui.now(html`You carry ${itemRef(idle.e.item)} and do not ${slotKey(X().gear[idle.e.item]) === 'weapon' ? 'wield' : 'wear'} it.`, gearLine(idle.e.item), ui.btn('equip', { item: idle.e.item, at: idle.i }, slotKey(X().gear[idle.e.item]) === 'weapon' ? 'Wield it' : 'Put it on', { quiet: false }));
        else if (!accent && wear < mendTo(w)) accent = ui.now(html`${itemRef(w, '', weaponLabel(s))} is at ${wear} of ${wmax}.`, `A shop mends it to ${mendTo(w)} for ${D().places[s.loc].vendors[0] ? D().places[s.loc].vendors[0].repair : 20} col${vendorsAt(s).length ? '' : '; there is no shop here'}. Wear takes a little with every fight.`, vendorsAt(s).length ? ui.link('#/shop', 'To the shop', { btn: true, quiet: false }) : '');
        const hung = (n) => s.belt.find((b) => b.item === n);
        const units = ['hide', 'bone'].map((st) => [st, stockUnits(s, st)]);
        const sections = [['Gear', carried.filter((t) => SPARE.has(kindOf(t.n)) && kindOf(t.n) !== 'book' && kindOf(t.n) !== 'page')], ['Remedies and field tools', carried.filter((t) => kindOf(t.n) === 'consumable')],
            ['Food and drink', carried.filter((t) => kindOf(t.n) === 'food' || kindOf(t.n) === 'drink')], ['Ingredients and seeds', carried.filter((t) => kindOf(t.n) === 'ingredient' || kindOf(t.n) === 'seed')],
            ['Tools and books', carried.filter((t) => ['tool', 'book', 'page', 'material', 'unclassified'].includes(kindOf(t.n)))]];
        return {
            title: 'Pack',
            main: html`${head(s, 'Pack', 'What you wear and carry')}
                ${accent}
                ${ui.facts([['Places', html`${used} of ${max}`, used > max ? 'bad' : ''], ['Belt', `${s.belt.length} of ${D().start.beltPlaces}`], ['Weapon', `${wear} of ${wmax}`], ['Purse', `${fmt.n(s.col)} col`, 'col']])}
                <section class="section worn"><h2>Worn <span class="aside">six slots</span></h2>
                    ${SLOTS.map(([key, label]) => {
                        const n = s.equipment[key], spares = spareFor(key);
                        if (!n) return html`<div class="srow empty"><span class="part">${label}</span><span class="grow what">Nothing${spares.length ? '' : html` <span class="detail" style="display:inline">· nothing carried fits here</span>`}</span>${spares.slice(0, 2).map(({ e, i }) => ui.btn('equip', { item: e.item, at: i }, `${key === 'weapon' ? 'Wield' : 'Wear'} ${e.item}`))}</div>`;
                        const v = wearOf(s, key);
                        return html`<div class="srow"><span class="part">${label}</span><span class="grow"><span class="what">${itemRef(n, '', key === 'weapon' ? weaponLabel(s) : null)}</span><span class="detail">${gearLine(n)}</span></span>${durMeter(v, maxOf(n), `Durability ${v} / ${maxOf(n)}`)}<span class="detail" style="width:60px;text-align:right">${v} / ${maxOf(n)}</span>${spares.slice(0, 1).map(({ e, i }) => ui.btn('equip', { item: e.item, at: i }, 'Swap for ' + e.item))}</div>`;
                    })}</section>
                <section class="section carried"><h2>Carried <span class="aside">${cells(used, max)}</span></h2>
                    ${sections.map(([title, list]) => list.length ? html`<div class="group">${title}</div>${list.map((t) => html`<div class="srow"><span class="grow"><span class="what">${itemRef(t.n, t.where === 'pantry' && t.grade ? `Grade ${roman(t.grade)}` : '', null)}${t.qty > 1 ? ` ×${t.qty}` : ''}${t.plus ? ` +${t.plus}` : ''}</span><span class="detail">${(() => { const n = placeCount([{ item: t.n, qty: t.qty }]); return `${n} place${n === 1 ? '' : 's'}${t.wear !== undefined ? ` · durability ${t.wear} / ${maxOf(t.n)}` : ''}${hung(t.n) ? ' · on the belt' : ''}${t.where === 'pantry' && t.grade ? ' · grade ' + roman(t.grade) : ''}`; })()}</span></span><span class="acts">${rowActs(s, t, !!home)}</span></div>`)}` : '')}
                    ${units.map(([st, u]) => (u ? html`<div class="group">Bulk stock: ${st}</div><div class="srow"><span class="grow"><span class="what">${u} units of ${st}</span><span class="detail">${s.pack.filter((e) => STOCK()[e.item] === st).map((e) => `${e.item} ×${e.qty}`).join(', ')} · ${Math.ceil(u / 20)} place${Math.ceil(u / 20) === 1 ? '' : 's'}</span></span></div>` : ''))}
                    ${carried.length || units.some(([, u]) => u) ? '' : html`<p class="unheard">You carry nothing but what you wear and the draughts on your belt.</p>`}</section>
                ${home ? html`<section class="section carried"><h2>Store at ${home.name} <span class="aside">${placeCount(home.store)} of ${storePlaces(home)} places</span></h2>${home.store.length ? home.store.map((e, i) => html`<div class="srow"><span class="grow"><span class="what">${itemRef(e.item)}${e.qty > 1 ? ` ×${e.qty}` : ''}</span></span><span class="acts">${ui.btn('take', { item: e.item, at: i }, 'Take out')}</span></div>`) : html`<p class="unheard">Nothing is kept there.</p>`}</section>` : ''}`,
            right: html`<section class="section"><h2>The belt <span class="aside">${s.belt.length} of ${D().start.beltPlaces}</span></h2><div class="tiles">${Array.from({ length: D().start.beltPlaces }, (_, i) => { const b = s.belt[i]; return b ? tile(b.item, b.qty, 'On the belt: in reach in a fight') : html`<span class="gtile empty" data-tip="A place on the belt, empty"></span>`; })}</div>
                    <a class="more">One kind of remedy or field tool to a place. A draught on the belt is the same stock as the one in the pantry.</a></section>
                <section class="section"><h2>Places</h2>${cells(used, max)}<div style="margin-top:var(--s2)">${[...carried.map((t) => [t.n, placeCount([{ item: t.n, qty: t.qty }])]), ...units.filter(([, u]) => u).map(([st, u]) => [`${fmt.cap(st)} stock`, Math.ceil(u / 20)])].map(([n, p]) => ui.row(n, `${p}`))}
                    <a class="more">The weapon in hand and what is worn take no place. A spare piece or a book is one, a remedy a place for every three, other stacks a place for every ten, bulk stock a place for every twenty units.</a></div></section>
                <section class="section"><h2>Materials</h2><div class="bars">${units.map(([st, u]) => html`<div class="bar"><span>${fmt.cap(st)}</span>${ui.meter('xp', Math.min(100, u * 2.5), `${u} units of ${st}`)}<b>${u}</b></div>`)}</div>
                    <a class="more">${stockUnits(s, 'hide') >= (X().smith.quotes['1'].units) ? 'Enough hide for the smith’s first temper.' : 'The smith at a larger town asks for hide.'}</a></section>
                <section class="section"><h2>Purse</h2>${ui.row('You hold', ui.col(s.col))}${ui.row('A mend', `to ${mendTo(w)} of ${wmax}`)}${vendorsAt(s).length ? ui.row('Shops here', html`<a href="#/shop">${vendorsAt(s).length}</a>`) : ui.row('Shops here', 'none')}</section>`,
        };
    };

    // ---- 22 · Shop -------------------------------------------------------------------------------------------------------------------------------
    G.views.shop = (s, route) => {
        const place = D().places[s.loc], vendors = place.vendors;
        if (!vendors.length) {
            return { title: 'Shop', main: html`${head(s, 'Shop', 'No shops here', `${place.name} sells nothing. Shops stand in the towns.`)}${ui.now('Nothing is sold at ' + place.name + '.', 'Walk to a town to buy, sell or mend.', ui.link('#/travel', 'Choose a way', { btn: true, quiet: false }))}`,
                right: html`<section class="section"><h2>Purse</h2>${ui.row('You hold', ui.col(s.col))}</section>` };
        }
        const def = (vendors.find((v) => vendorKind(v) === 'general') || vendors[0]).slug;
        const cur = vendors.find((v) => v.slug === ui.state.vendor) || vendors.find((v) => v.slug === def);
        const used = packUsed(s), max = PACK_PLACES(), isSmith = cur.slug === X().smith.vendor;
        const failure = G.failureBox(route);
        const pieces = [];
        SLOTS.forEach(([k]) => { if (s.equipment[k]) pieces.push({ target: k === 'weapon' ? 'weapon' : k, name: s.equipment[k], v: wearOf(s, k), label: k === 'weapon' ? weaponLabel(s) : s.equipment[k] }); });
        s.pack.forEach((e, i) => { if (isGear(e.item)) pieces.push({ target: 'pack:' + i, name: e.item, v: e.wear ?? maxOf(e.item), label: e.item }); });
        const worth = pieces.filter((p) => p.v < mendTo(p.name));
        const quote = isSmith ? nextQuote(s) : null;
        let accent = failure;
        if (!accent && worth.length) {
            const p = worth[0];
            accent = ui.now(html`${itemRef(p.name, '', p.label)} is at ${p.v} of ${maxOf(p.name)}.`, `${vendorLabel(s, cur)} mends it to ${mendTo(p.name)} for ${cur.repair} col. A shop never mends past ${X().smith.repairTo / 10}% of full.`, ui.btn('repair', { vendor: cur.slug, target: p.target }, `Mend ${p.name} · ${cur.repair} col`, { quiet: false }));
        } else if (!accent && quote) {
            const have = stockUnits(s, quote.stock), ready = have >= quote.units && s.col >= quote.col;
            accent = ui.now(html`The smith quotes ${itemRef(s.equipment.weapon, '', weaponLabel(s))} to +${plusOf(s) + 1}.`, `${quote.col} col and ${quote.units} ${quote.stock}, and the chance is "${quote.odds}". You hold ${have} ${quote.stock}.${quote.tried ? '' : ' This temper was never tried in the captured plays.'}`,
                ui.btn('upgrade', { vendor: cur.slug }, `Temper to +${plusOf(s) + 1}`, { quiet: !ready ? true : false, cls: ready ? '' : 'off' }));
        }
        const wares = GROUPS.map(([k, title]) => [title, cur.sells.filter(([n]) => kindOf(n) === k)]).filter(([, l]) => l.length);
        const held = new Map();
        [...s.pantry, ...s.pack].forEach((e) => held.set(e.item, (held.get(e.item) || 0) + e.qty));
        const buys = cur.buys;
        return {
            title: 'Shop',
            main: html`${head(s, `Shop · ${place.name}`, vendorLabel(s, cur))}
                ${tabs('vendor', cur.slug, vendors.map((v) => [v.slug, vendorLabel(s, v), `${v.sells.length}`]))}
                ${accent}
                ${ui.facts([['Purse', `${fmt.n(s.col)} col`, 'col'], ['Wares', String(cur.sells.length)], ['Mends for', `${cur.repair} col`, 'col'], ['Pack', `${used} of ${max} places`, used > max ? 'bad' : '']])}
                ${pieces.some((p) => p.v < maxOf(p.name)) ? html`<section class="section"><h2>Mending <span class="aside">to ${X().smith.repairTo / 10}% of full at most</span></h2>${pieces.filter((p) => p.v < maxOf(p.name)).map((p) => html`<div class="offer"><span class="name">${itemRef(p.name, '', p.label)} <span class="detail">${p.v} of ${maxOf(p.name)}${p.v >= mendTo(p.name) ? ' · past what a shop can mend' : ` · mends to ${mendTo(p.name)}`}</span></span><span class="end"><span class="price">${cur.repair} col</span>${ui.btn('repair', { vendor: cur.slug, target: p.target }, 'Mend', { cls: p.v >= mendTo(p.name) ? 'off' : '' })}</span></div>`)}</section>` : ''}
                ${isSmith ? html`<section class="section"><h2>Tempering</h2>${(() => {
                    if (!quote) return html`<p class="unheard">${itemRef(s.equipment.weapon, '', weaponLabel(s))} is at +${plusOf(s)}; the smith’s quote past that was not captured.</p>`;
                    const have = stockUnits(s, quote.stock);
                    return html`<div class="offer"><span class="name">${itemRef(s.equipment.weapon, '', weaponLabel(s))} <span class="detail">to +${plusOf(s) + 1} · ${quote.units} ${quote.stock} (you hold ${have}) · chance "${quote.odds}"</span></span><span class="end"><span class="price">${quote.col} col</span>${ui.btn('upgrade', { vendor: cur.slug }, 'Temper', { cls: have >= quote.units && s.col >= quote.col ? '' : 'off' })}</span></div>`;
                })()}</section>` : html`<p class="unheard" style="margin-top:var(--s3)">Only a smith tempers a blade.</p>`}
                <section class="section"><h2>For sale <span class="aside">${cur.sells.length} wares</span></h2>
                    ${wares.map(([title, list]) => html`<div class="group">${title}</div><div class="wares">${list.map(([n, price]) => html`<div class="offer${held.get(n) ? ' held' : ''}"><span class="name"><span>${itemRef(n)}${held.get(n) ? html`<span class="detail">you hold ${held.get(n)}</span>` : ''}</span></span><span class="end"><span class="price">${price} col</span>${ui.btn('buy', { vendor: cur.slug, item: n, qty: 1 }, 'Buy', { cls: s.col < price ? 'off' : '' })}</span></div>`)}</div>`)}</section>
                <section class="section"><h2>${vendorLabel(s, cur)} buys</h2>${buys.length ? buys.map(([n, price]) => html`<div class="offer"><span class="name">${itemRef(n)} <span class="detail">${heldQty(s, n) ? `you hold ${heldQty(s, n)} spare` : 'you hold no spare'}</span></span><span class="end"><span class="price">${price} col</span>${ui.btn('sell', { vendor: cur.slug, item: n, qty: 1 }, 'Sell', { cls: heldQty(s, n) ? '' : 'off' })}</span></div>`) : html`<p class="unheard">It buys nothing from you.</p>`}</section>`,
            right: html`<section class="section"><h2>Purse</h2>${ui.row('You hold', ui.col(s.col))}${ui.row('Pack', html`${used} of ${max} places`)}${cells(used, max)}</section>
                <section class="section"><h2>You hold</h2>${held.size ? html`<div class="tiles">${[...held].map(([n, q]) => tile(n, q))}</div>` : html`<p class="unheard">Nothing but what you wear.</p>`}
                    <div style="margin-top:var(--s2)">${SLOTS.filter(([k]) => s.equipment[k]).map(([k, label]) => ui.row(html`<span class="detail">${label}</span> ${itemRef(s.equipment[k], '', k === 'weapon' ? weaponLabel(s) : null)}`, html`${wearOf(s, k)} / ${maxOf(s.equipment[k])}`))}</div></section>
                <section class="section"><h2>The town’s shops</h2>${vendors.map((v) => html`<div class="row"><span>${vendorLabel(s, v)}</span><span class="detail">${v.sells.length} wares</span></div>`)}<a class="more">${place.care ? 'The healer: ' + place.care.replace(/^the town's healer \(/, '').replace(/\)$/, '') + '.' : ''}</a></section>`,
        };
    };

    // ---- 23 · Policy -----------------------------------------------------------------------------------------------------------------------------
    // What a standing policy does when the decision clock runs out, in this prototype: the same walk acts.js makes (nearest inn, then a six hour rest).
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
        const draughts = pantryQty(s, 'Herbal Draught');
        const shareText = { open: 'Eligible held facts are shared with whoever you talk to.', guarded: 'Secrets of 300 or more are withheld even from friends.', secretive: 'Only reputation is shared, and of people only who has died.' };
        const reads = (tag, text, good) => html`<div class="reads"><span class="tag${good ? ' good' : ''}">${tag}</span>${text}</div>`;
        const pips = (n) => html`<span class="talk">${[1, 2, 3, 4].map((v) => html`<button type="button" class="${v === n ? 'on' : ''}" data-act="set-policy" data-args='${JSON.stringify({ tavern_talk: v })}'>${v}</button>`)}</span>`;
        const pctChoice = (field, list) => choice('set-policy', field, p[field], list.map((v) => [v, `${v / 10}%`, `${Math.round((v * hpMax) / 1000)} of ${hpMax} health`]));
        return {
            title: 'Policy',
            main: html`${head(s, 'Policy', 'When no answer comes', 'These reflexes act for you inside a fight, a hunt or a night, where no one asks. They are the same for every person; you change them with an instant act and they take effect at once.')}
                ${failure || ui.now(p.fights === 'habit' ? 'Your fights are left to habit.' : 'Your fights wait for you.', p.fights === 'habit' ? 'A fight never waits: your reflexes fight it, and the hour comes back as a result.' : 'A fight stops and asks you for each move. If the clock runs out first, your habit takes the move.', choice('set-policy', 'fights', p.fights, [['habit', 'Habit'], ['by-hand', 'By hand']]))}
                <section class="section"><h2>Health: when to drink, when to leave</h2>
                    <div class="hpbar"><span class="meter hp" style="--share:100" data-tip="Your health, drawn as the whole bar: ${hpMax}"></span><i style="--at:${p.potion_below / 10}"></i><b style="--at:${p.potion_below / 10}">drink ${drinkAt}</b><i style="--at:${p.retreat_below / 10}"></i><b class="low" style="--at:${p.retreat_below / 10}">leave ${leaveAt}</b></div>
                    <div class="reflex"><div><div class="what">Drink a draught below</div><div class="says">Under <b>${p.potion_below / 10}%</b> of your health, which is <b>${drinkAt} of ${hpMax}</b>. You hold ${draughts} Herbal Draught${draughts === 1 ? '' : 's'}.</div>
                        ${reads('wired', 'In a fight your habit takes the move when the clock runs out; after a hunt you left to habit, it drinks one if you end below this.', true)}</div>${pctChoice('potion_below', [0, 200, 300, 400, 500, 600])}</div>
                    <div class="reflex"><div><div class="what">Leave a fight below</div><div class="says">Under <b>${p.retreat_below / 10}%</b>, which is <b>${leaveAt} of ${hpMax}</b>, your habit flees if it can. Thresholds are thousandths of health.</div>
                        ${reads('wired', 'Read whenever your habit takes a fight move (the fight clock, or "Let your habit take the move").', true)}</div>${pctChoice('retreat_below', [0, 200, 300, 400, 500])}</div></section>
                <section class="section"><h2>Reflexes</h2>
                    <div class="reflex"><div><div class="what">Encounters</div><div class="says">When your side notices a foe first: avoid the stronger, take the weaker, or fight whatever comes.</div>${reads('not read yet', 'The captured hunts have no moment of noticing first, so the core slice does not read this. It is kept for when it does.')}</div>${choice('set-policy', 'encounters', p.encounters, [['avoid-stronger', 'Avoid stronger'], ['take-weaker', 'Take weaker'], ['always-fight', 'Always fight']])}</div>
                    <div class="reflex"><div><div class="what">Lodging</div><div class="says">Where you lie down away from a home. ${bed ? html`If the clock runs out now you ${inn.minutes ? html`walk ${fmt.span(inn.minutes)} to ${ui.place(inn.id)} and ` : ''}rest six hours on a <b>${bed.bed}</b>${bed.col ? ` for ${bed.col} col` : ' for nothing'}.` : 'No inn is known to walk to.'}</div>${reads('wired', 'Resting, and the standing policy when the decision clock runs out, lie down on this bed.', true)}</div>
                        ${choice('set-policy', 'lodging', p.lodging, ['rough', 'bunk', 'room'].map((b) => { const bb = (D().places[s.loc].beds || []).find((x) => x.bed === b); return [b, `${fmt.cap(b)}${bb ? ' ' + (bb.col ? bb.col + ' col' : 'free') : ''}`]; }))}</div>
                    <div class="reflex"><div><div class="what">Tavern talk</div><div class="says">How many conversations you want from a session at a tavern, one to four.</div>${reads('wired', 'The Tavern screen picks the session you sit by this and by how you share.', true)}</div>${pips(p.tavern_talk)}</div>
                    <div class="reflex"><div><div class="what">Sharing</div><div class="says">${shareText[p.share]} Lies are never told by this setting: a lie takes an explicit tell.</div>${reads('wired', 'The Tavern screen picks the session you sit by this and by the number of talks.', true)}</div>${choice('set-policy', 'share', p.share, [['open', 'Open'], ['guarded', 'Guarded'], ['secretive', 'Secretive']])}</div></section>`,
            right: html`<section class="section"><h2>If the clock ran out now</h2>
                    ${s.fight ? html`<p class="detail">The fight is waiting: your habit takes the move. ${G.habitMove ? 'It would ' + (G.habitMove(s) || '').replace(/-/g, ' ') + '.' : ''}</p>`
                        : bed ? html`<p class="detail">${inn.minutes ? `You would walk ${fmt.span(inn.minutes)} to ${innPlace.name} and ` : `At ${innPlace.name} you would `}rest six hours on a ${bed.bed}${bed.col ? ` (${bed.col} col)` : ''}, ${s.col < bed.col ? 'which you cannot afford, so the rough bed instead' : 'then the realm goes on'}.</p>` : html`<p class="detail">No inn is known.</p>`}
                    <p class="expire"><button type="button" class="btn quiet" data-do="expire">${s.fight ? 'Let your habit take the move' : 'Let the clock run out'}</button></p></section>
                <section class="section"><h2>Now</h2>${ui.row('Fights', p.fights === 'habit' ? 'by habit' : 'by hand')}${ui.row('Drinks below', `${p.potion_below / 10}% · ${drinkAt}`)}${ui.row('Leaves below', `${p.retreat_below / 10}% · ${leaveAt}`)}${ui.row('Encounters', p.encounters.replace(/-/g, ' '))}${ui.row('Lodging', p.lodging)}${ui.row('Tavern talk', String(p.tavern_talk))}${ui.row('Sharing', p.share)}</section>
                <section class="section"><h2>What it has done</h2>${(() => { const l = s.feed.filter((f) => f.kind === 'policy' || f.kind === 'policy-set' || /habit/.test(f.text)).slice(-6).reverse(); return l.length ? l.map((f) => html`<div class="row dated"><span class="when">${fmt.clock(f.t)}</span><span class="detail">${f.text}</span></div>`) : html`<p class="unheard">Nothing yet.</p>`; })()}</section>`,
        };
    };

    // ---- 24 · Make -------------------------------------------------------------------------------------------------------------------------------
    G.views.make = (s, route) => {
        const place = D().places[s.loc], stations = place.stations, failure = G.failureBox(route);
        if (!stations.length) return { title: 'Make', main: html`${head(s, 'Make', 'No station here', `${place.name} has no station to work at.`)}${ui.now('Nothing can be made at ' + place.name + '.', 'A kitchen, a campfire or a bench stands in a town or a camp.', ui.link('#/travel', 'Choose a way', { btn: true, quiet: false }))}`, right: html`<section class="section"><h2>Pantry</h2><p class="unheard">Nothing to cook.</p></section>` };
        const plainStations = new Set(['kitchen', 'campfire']);
        const cur = stations.find((x) => x.name === ui.state.station) || stations.find((x) => x.name === 'kitchen') || stations[0];
        const plain = plainStations.has(cur.name);
        const rows = plain ? X().fare.filter((r) => r.station === cur.name) : [];
        const made = mine(s).made;
        const priceOf = (r) => { let t = 0; for (const [n, q] of r.ingredients) { const c = buyable(s, n); if (c === null) return null; t += c * q; } return t; };
        const lastDish = made && X().fare.find((r) => r.slug === made.recipe);
        return {
            title: 'Make',
            main: html`${head(s, `Make · ${place.name}`, 'A station')}
                ${tabs('station', cur.name, stations.map((x) => [x.name, fmt.cap(x.name.replace(/-/g, ' ')), x.fee ? `${x.fee} col` : 'free', !plainStations.has(x.name)]))}
                ${failure || ui.now(plain ? `Only plain fare can be made here, and only by you.` : `The ${cur.name.replace(/-/g, ' ')} is not for you yet.`, plain
                    ? 'Plain fare is a dish no book teaches, at a kitchen or a campfire. The station takes its fee once for the dish, and the dish is as long as it takes.'
                    : 'Skilled work needs its craft slotted and a recipe from a book. Only combat is slotted, and you hold no book.', plain ? '' : html`${ui.link('#/you', 'Skill slots', { btn: true })}${ui.link('#/shop', 'Books at the shops', { btn: true })}`)}
                ${plain ? html`<section class="section"><h2>Plain fare at the ${cur.name} <span class="aside">${rows.length} dishes</span></h2>${rows.map((r) => {
                    const lack = r.ingredients.filter(([n, q]) => !(pantryQty(s, n) >= q)), cost = priceOf(r), it = D().items[r.makes] || {};
                    const unmakeable = r.ingredients.some(([n]) => !X().kinds[n] && !D().items[n]);
                    return html`<div class="offer"><span class="name"><span><span class="what">${itemRef(r.makes)}</span> <span class="detail">${fmt.span(r.minutes)} · ${r.servings} servings</span>
                        <span class="detail"><span class="ingredients">${r.ingredients.map(([n, q]) => { const have = pantryQty(s, n), ing = D().items[n]; return html`<span class="${have >= q ? '' : 'lacking'}" data-tip="${n}\nYou hold ${have}${buyable(s, n) === null ? '\nNot sold here' : `\nSold here for ${buyable(s, n)} col`}">${ing ? ui.icon(ing.icon) : ''}${n}${q > 1 ? ' ×' + q : ''}</span>`; })}</span></span></span></span>
                        <span class="end"><span class="price">${cost === null ? 'not sold here' : `${cost + cur.fee} col`}</span>${ui.btn('make', { recipe: r.slug }, 'Make', { cls: lack.length ? 'off' : '' })}</span></div>`;
                })}<a class="more">The price is the ingredients at this town’s shops plus the station’s ${cur.fee} col; what you already hold costs nothing. The grocer is a tab in the <a href="#/shop">Shop</a>.</a></section>` : html`<section class="section"><h2>What the ${cur.name.replace(/-/g, ' ')} makes</h2><p class="unheard">Nothing you can make: you hold no recipe book for it. The books are on sale at the shops (Hoops and Hinges, Straight Seams, The Joiner’s Rule, The Common Pot...).</p></section>`}
                ${made && lastDish ? html`<section class="section"><h2>What you last made</h2>${ui.row(html`${itemRef(lastDish.makes)} ×${made.servings}`, `${fmt.span(made.minutes)}${made.fee ? ` · ${made.fee} col` : ''} · ${at(made.t)}`)}${ui.row('In your pantry now', `${pantryQty(s, lastDish.makes)} servings`)}</section>` : ''}`,
            right: html`<section class="section"><h2>Pantry</h2>${(() => { const f = s.pantry.filter((e) => FOOD.has(kindOf(e.item))); return f.length ? f.map((e) => html`<div class="row"><span>${itemRef(e.item)} ×${e.qty} <span class="detail">grade ${roman(e.grade)}</span></span>${kindOf(e.item) === 'food' || kindOf(e.item) === 'drink' ? ui.btn('consume', { item: e.item }, kindOf(e.item) === 'drink' ? 'Drink' : 'Eat') : html`<span class="detail">cook it</span>`}</div>`) : html`<p class="unheard">The pantry holds nothing to eat.</p>`; })()}</section>
                <section class="section"><h2>This ${cur.name.replace(/-/g, ' ')}</h2>${ui.row('Fee', cur.fee ? ui.col(cur.fee) : 'free')}${ui.row('Purse', ui.col(s.col))}${ui.row('Pack', html`${packUsed(s)} of ${PACK_PLACES()} places`)}${ui.row('Hunger', (() => { const c = s.conditions.find((x) => ['well-fed', 'peckish', 'hungry'].includes(x.key) && x.until > s.t); return c ? html`${D().conditions[c.key].title}${c.grade ? ' ' + roman(c.grade) : ''}, ${fmt.span(Math.max(1, c.until - s.t))}` : 'not recorded'; })())}</section>
                <section class="section"><h2>Stations here</h2>${stations.map((x) => ui.row(fmt.cap(x.name.replace(/-/g, ' ')), x.fee ? `${x.fee} col` : 'free'))}</section>`,
        };
    };

    // ---- 25 · Home -------------------------------------------------------------------------------------------------------------------------------
    G.views.home = (s, route) => {
        const home = mine(s).home, here0 = s.loc === 0, failure = G.failureBox(route);
        const bunk = (D().places[0].beds || []).find((b) => b.bed === 'bunk');
        const week = bunk ? bunk.col * 7 : null;
        const days = home ? home.paidThrough - fmt.day(s.t) : 0;
        return {
            title: 'Home',
            main: html`${head(s, 'Home', home ? home.name : 'No home')}
                ${failure || (home ? ui.now(html`You live at ${home.name}.`, `${days >= 0 ? `Paid through day ${home.paidThrough}${days > 0 ? `, ${days} day${days === 1 ? '' : 's'} on` : ' (today)'}.` : `Paid through day ${home.paidThrough}; it is overdue. What the pack does about a missed week was not captured.`} A store of ${storePlaces(home)} places, comfort ${home.comfort}.`, ui.btn('move-out', {}, 'Move out'))
                    : ui.now('You have no home.', `You sleep at the inn: a bunk is ${bunk ? bunk.col : '?'} col a night${week ? `, ${week} a week` : ''}. A dwelling is a rent a week, and a store for your goods.`, ''))}
                <section class="section dwell"><h2>Rooms to let <span class="aside">${D().places[0].name}</span></h2>
                    ${here0 ? '' : html`<p class="unheard">You are in ${D().places[s.loc].name}; these are in ${D().places[0].name} and are taken where they stand.</p>`}
                    ${X().dwellings.map((d) => html`<div class="offer"><span class="name"><span><span class="what"><span class="ref" data-kind="place" data-tip="${d.name}\n${d.text}\nDrawback: ${d.drawback}" tabindex="0">${d.name}</span></span>
                        <span class="detail">${d.tenure === 'lease' ? 'a lease' : 'a room to let'} · ${d.comfort} · ${d.free} free ${d.free === 1 ? 'bed' : 'beds'} · ${d.slots} furnishing places</span>
                        ${d.features.length ? html`<span class="detail marks">${d.features.map((f) => html`<span class="tag">${f}</span>`)}</span>` : ''}</span></span>
                        <span class="end"><span class="price">${d.col} col</span>${home && home.id === d.id ? html`<span class="tag good">yours</span>` : ui.btn('rent', { dwelling: d.id }, 'Rent', { cls: s.col < d.col || home ? 'off' : '' })}</span></div>`)}
                    <a class="more">The price now is the price a week: the first week is paid when you take it.${week ? ` A bunk at the inn for a week is ${week} col.` : ''}</a></section>
                <section class="section"><h2>Furnishing</h2><p class="unheard">${home ? `${home.name} has ${X().dwellings.find((d) => d.id === home.id).slots} places to furnish.` : 'No home to furnish.'} The pack’s furnishings and what each gives were not captured, so nothing can be furnished in the prototype.</p></section>`,
            right: html`<section class="section"><h2>${home ? 'Store' : 'Home'}</h2>${home ? html`${ui.row('Places', `${placeCount(home.store)} of ${storePlaces(home)}`)}${home.store.length ? home.store.map((e, i) => html`<div class="row"><span>${itemRef(e.item)}${e.qty > 1 ? ` ×${e.qty}` : ''}</span>${ui.btn('take', { item: e.item, at: i }, 'Take out')}</div>`) : html`<p class="unheard">The store is empty. Stow goods from the <a href="#/pack">Pack</a>.</p>`}` : html`<p class="unheard">A home brings a store, and a bed that is yours.</p>`}</section>
                <section class="section"><h2>Against the inn</h2>${ui.row('Bunk, a night', bunk ? ui.col(bunk.col) : '—')}${ui.row('Bunk, a week', week ? ui.col(week) : '—')}${[...X().dwellings].sort((a, b) => a.col - b.col).slice(0, 3).map((d) => ui.row(d.name, html`${ui.col(d.col)} a week`))}</section>
                <section class="section"><h2>Purse</h2>${ui.row('You hold', ui.col(s.col))}${ui.row('Pack', html`${packUsed(s)} of ${PACK_PLACES()} places`)}</section>`,
        };
    };
})();

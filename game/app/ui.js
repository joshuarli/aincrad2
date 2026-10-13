/* ui.js: the helpers a view is written with, and the behavior every screen shares (clicks, hover cards, sheets, search).

   A VIEW returns HTML. Write it with the `html` tag: every `${value}` is escaped unless it is itself the result of
   another helper (or ui.raw), arrays join, and null/false are dropped. So a view never concatenates strings by hand:

       G.views.example = (s) => ({ main: ui.html`<h1 class="display">${s.name}</h1>${ui.verb('Walk', { glyph: 'travel', act: 'travel', args: { to: 1 }, cost: '40 min' })}` });

   PRIMITIVES (an instrument: real art and numbers first, small labels, hairline tables; every class is styled in app.css; all return safe HTML)
     ui.dayArc(t, {size, key, windows, until, clock})   .dayarc  the half-circle day: sun by day, moon by night, sky tinted from the tokens, windows on the arc, a sweep to `until`.
     ui.weather(word)                            .wx     the realm's weather word as a glyph (clear overcast rain fog wind snow).   ui.counted(key, n, {suffix, tone})  a figure that counts.
     ui.banner(placeId, inner)                   .banner  the place band of a place's sheet: data-banner="<id>" data-tone, art through --banner-image.   ui.settle() runs after every draw.
     THE FOLIO'S PARTS (app-folio.css; the contract is at the top of router.js and in README.md, 'Folio'):
     ui.plate({place | scene, title, caption, ph, phc, top, art, legend})   .plate  the picture of the moment (left leaf): painted scene, art slot, legend.   ui.scene(kind, {key})  a scene alone.
     ui.story(sentence, {sm})                    .lede + .initial  the story line with its illuminated initial.   ui.sect(title, body, {aside})  a titled run (.sect > .lh).
     ui.line(icon, text, chips, {sub, first, big, thumb, hash | act+args | set | ref, ...})   .go  the illustrated line: round icon plate or thumbnail, the line, its chips.
     ui.fork({say, sub, answers})                .letter  the one decision, with its wax seal.   ui.pill(text, tone)  a chip.
     ui.gauges([{label, value, max, kind, gain, prev, purse}], {title})   .foot > .gz  the gauges of a leaf's foot.   ui.diary(s)  the day's diary (views/folio.js).
     ui.glyph(name, cls)                         a line icon for state and verbs where there is no art (here map people pack you journal messages travel hunt
                                                 rest talk make relax wait explore shop home policy mind knowledge realm heart fatigue stress coin star gem gate
                                                 shield strike pace help leave search reset hold pause more minus plus info check bed body prev next lock)
     ui.verb(label, {glyph|icon, detail, cost, tip, act+args | hash | set, primary, off, on, cls})
                                                 .vtile   a compact tile: glyph, name, a SHORT detail (six words), cost chips at the right (cost: '10 col' |
                                                 ['10 col','1 h'] | {text, tone}). act+args calls G.act; hash is a link; set is a ui.state patch; tip is the card.
                                                 CHANGED: it is a 52px row-tile now (was a 112px square); `detail` is new; the signature is otherwise the same.
     ui.itemTile(name, {qty, price, stat, badge, size, rarity, off, icon, tip})
                                                 .itile   the pack's art at report scale (56px; size 'sm' 36, 'lg' 64, 'xl' 72) with its number chips: stat (top left,
                                                 e.g. ui.statOf(name): 'A 11', '+150'), qty or price (bottom right); rarity on the edge; the name is the card, a click
                                                 opens the sheet. icon and tip stand in for a thing the data has no record of.
     ui.foeTile(kind, {badge, tone, size})       .itile.foe  a creature the same way.   ui.statOf(name) the one number that says what a thing is.
     ui.personChip(id, {word, name})             .pchip   tier dot, name, one word (plain text now, no pill). Clicking opens the person's sheet.
     ui.table(head, rows, {align: 'lrr', cls})   .tbl     hairline rows for tabular things (people, ways, goods, beds). head: labels or null; rows: arrays of cells
                                                 (text or helpers), or {cells, cls, tip}. Do not give it a class another sheet uses (moves, deal).
     ui.facts([[k, v, cls]])                     .facts   the strip of up to four label/value pairs under the heading (cls: xp col good bad muted).
     ui.bar(label, value, max, kind, {text, tip})  .bar   a labelled bar with its figure ('Stamina ▬▬ 105 / 105').
     ui.kind(text)                               the muted small line above an H1 ('Floor 1 · town').   h2.sh is the small section heading.
     ui.dial({label, value, max, kind, tip, show, glyph})   .dial   a ring gauge with its value inside.   ui.meter(kind, share, tip)   .meter
     ui.stepper(key, value, {min, max, unit, tip})   .stepper   - n + ; the number lives in ui.state[key]; read it with ui.value(key, fallback, min, max).
     ui.hint(text)                               .hint    an 'i' glyph whose hover card says what the screen would otherwise explain ('Title\nline').
     ui.badge(text, {tone, tip})                 .badge   a small chip for a figure: tone col|xp|stat|good|bad.   ui.danger(level, {tip})   .danger   five pips.
     ui.ladder(scale, word)                      .rung    a pack ladder as pips with the rung in words.
     ui.card({head, glyph, aside, kind, tip, cls}, body)   .card   a bordered module with a head line.
     ui.graph({nodes, edges, height, cls})       .graph   places as nodes; node {id, x, y (0..100), label, state, sub, ref | hover, act+args | hash | set, go};
                                                 edge {a, b, label, dashed, go}.  ui.placeGraph(s, {walk, height}) and ui.minimap(s) draw the person's own map.
     (ui.moreTile / ui.moreTray are legacy: no More tile exists, the tray is always open. Show every action as a visible button.)
     ui.mentions(text)                           the names in a sentence (places, things, creatures, people) made into mentions: card and sheet. Used by the day log.
     G.dayLog(s) = ui.diary(s)                   the day's diary: the left leaf's default (views/folio.js). Put it in a view's `left` where the day belongs.

   NAMES (each wires the hover card and the click-through sheet; pass {id} to ui.ref for anything else):
     ui.ref(kind, text, {id, know, tip, rarity, tier, gone, icon, href})   kind: player|place|monster|item|boss (the colour); know names the record
     ui.item(name, {label, noIcon}), ui.place(id), ui.person(id), ui.foe(kind, {label, noIcon}), ui.trait(name), ui.condition(key)
     ui.know.<player|place|item|foe|trait|condition|fight>(id)   the record the hover card and the sheet are both drawn from: only what this person knows,
                                                 taken from G.data and G.state. A plain data-tip="Title\nline" stays for a short hint and wins over the record.
     G.sheet(kind, id)                           opens the stacked 'what you know' dialog (Esc closes one at a time, a click outside closes it).

   OTHER HELPERS (all on G.ui)
     html`..`, raw(str), esc(str)
     icon(slug, cls)                 the pack's picture for an item/creature, cut to what it draws (G.icons holds the cut)
     col(n)                          a purse figure in the colour of col
     btn(act, args, label, opts)     a button that calls G.act(act, args); opts {quiet, go, off, tip}.  primary(...) is the one ink button.
     link(hash, label, opts)         a link to a route ('#/here'); opts {btn, quiet}
     setUi(patch, label)             a button that merges a patch into ui.state and redraws
     section(title, body, opts), row(left, right, opts), stack(title, note, below), facts([[k, v, cls]])   the report's blocks
     now(say, detail, answers)       the one accent block that needs the person now (at most one a screen)
     when(s)                         the 'Day 0 · 18:00' + weather line (the clock lives in the strip: new screens do not repeat it)
     stub(id, title, decides)        the 'not built yet' body for a screen a later lane owns
   TIME: G.fmt.clock(t) 'HH:MM', G.fmt.day(t), G.fmt.stamp(t) 'Day 0 · 18:00', G.fmt.span(minutes) 'one hour'/'12 minutes'.

   BEHAVIOR (installed once, nothing to call):
     [data-act="name"] [data-args='{json}']   click -> G.act(name, args)
     [data-ui='{json}']                       click -> merge into G.ui.state (not persisted) and re-render
     [data-ref="kind:id"]                     hover -> the report's tip card; click -> the sheet.   [data-hover="kind:id"] is the card only.
     [data-tip="Title\nline\nline"]           hover/focus card for a short hint (data-kind / data-rarity colour its edge)
     '/' opens the find box (people, places and things this person knows: G.search.index is rebuilt each render)
*/
(function () {
    'use strict';
    const G = (window.G = window.G || {});
    const ui = (G.ui = G.ui || {});
    ui.state = ui.state || {}; // screen-local choices that are not the person's state (an open aim list, a half-typed search, a stepper)

    class Safe { constructor(s) { this.s = s; } toString() { return this.s; } }
    const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
    const part = (v) => (v instanceof Safe ? v.s : Array.isArray(v) ? v.map(part).join('') : v == null || v === false ? '' : esc(v));
    const html = (strings, ...vals) => new Safe(strings.reduce((out, str, i) => out + str + (i < vals.length ? part(vals[i]) : ''), ''));
    const raw = (s) => new Safe(s);
    ui.html = html; ui.raw = raw; ui.esc = esc; ui.Safe = Safe;
    const attr = (name, value) => (value === undefined || value === null || value === false ? '' : ` ${name}="${esc(value)}"`);
    const S = () => G.state, DD = () => G.data;

    // ---- formatting -------------------------------------------------------------------------------------------
    const fmt = (G.fmt = G.fmt || {});
    const two = (n) => String(n).padStart(2, '0');
    fmt.day = (t) => Math.floor(t / 1440);
    fmt.clock = (t) => `${two(Math.floor((t % 1440) / 60))}:${two(t % 60)}`;
    fmt.stamp = (t) => `Day ${fmt.day(t)} · ${fmt.clock(t)}`;
    fmt.n = (n) => Number(n).toLocaleString('en-US');
    fmt.span = (m) => {
        if (m === 60) return 'one hour';
        if (m % 60 === 0) return `${m / 60} hours`;
        if (m > 60) return `${Math.floor(m / 60)} h ${m % 60} min`;
        return `${m} minute${m === 1 ? '' : 's'}`;
    };
    fmt.words = (key) => String(key).replace(/-/g, ' ');
    fmt.cap = (s) => s.charAt(0).toUpperCase() + s.slice(1);
    fmt.num = (n) => ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten'][n] ?? String(n);
    // The first sentence of the pack's description: a sheet's one-sentence lede is the pack's own words, cut short, never reworded.
    fmt.first = (text) => { const m = /^.*?[.!?](?=\s|$)/.exec(text || ''); return m ? m[0] : text || ''; };

    // ---- glyphs: a small set of line icons, 24 px, drawn in currentColour; the rest of the picture is the pack's own icons ---------
    const GLYPH = {
        here: '<path d="M4 11l8-7 8 7v9h-5v-6H9v6H4z"/>',
        map: '<circle cx="6" cy="7" r="2.2"/><circle cx="18" cy="8" r="2.2"/><circle cx="12" cy="18" r="2.2"/><path d="M8 7.4l8 .4M7 9l4 7M17 10l-4 6"/>',
        people: '<circle cx="9" cy="8" r="3"/><path d="M3 20c0-3.3 2.7-6 6-6s6 2.7 6 6"/><circle cx="17" cy="9" r="2.3"/><path d="M16.5 14.3c2.7.1 4.5 2.3 4.5 5"/>',
        pack: '<path d="M6 8h12l1 12H5z"/><path d="M9 8V6.5a3 3 0 016 0V8"/>',
        you: '<circle cx="12" cy="8" r="3.6"/><path d="M5 20c0-4 3-7 7-7s7 3 7 7"/>',
        journal: '<path d="M6 3h12v18H6z"/><path d="M9 8h6M9 12h6M9 16h4"/>',
        messages: '<path d="M3 6h18v12H3z"/><path d="M3 7l9 6 9-6"/>',
        travel: '<path d="M12 3v18"/><path d="M5 6h10l3 3-3 3H5z"/><path d="M8 15h11v-0"/>',
        hunt: '<path d="M5 19L19 5"/><path d="M14 5h5v5"/><path d="M7 14l3 3"/><path d="M4 20l3-3"/>',
        rest: '<path d="M20 14.5A8 8 0 019.5 4a8 8 0 1010.5 10.5z"/>',
        talk: '<path d="M4 5h16v11h-9l-5 4v-4H4z"/>',
        make: '<path d="M4 20l8.5-8.5"/><path d="M11 6l5-2 4 4-2 5-3-3-4-4z"/>',
        relax: '<path d="M5 9h12v5a5 5 0 01-5 5h-2a5 5 0 01-5-5z"/><path d="M17 10h2a2 2 0 010 4h-2"/><path d="M9 3v2M13 3v2"/>',
        wait: '<path d="M7 3h10M7 21h10"/><path d="M8 3v4l4 5-4 5v4M16 3v4l-4 5 4 5v4"/>',
        explore: '<circle cx="12" cy="12" r="9"/><path d="M15.5 8.5l-2 5-5 2 2-5z"/>',
        shop: '<path d="M4 4h8l8 8-8 8-8-8z"/><circle cx="8.5" cy="8.5" r="1"/>',
        home: '<circle cx="8" cy="15" r="4"/><path d="M11 12l9-9M17 6l3 3"/>',
        policy: '<path d="M7 3h10v18H7z"/><path d="M10 8h4M10 12h4M10 16h2"/>',
        mind: '<path d="M9 18h6M10 21h4"/><path d="M12 3a6 6 0 00-3 11v2h6v-2a6 6 0 00-3-11z"/>',
        knowledge: '<path d="M12 6c-2-2-5-2-8-1v14c3-1 6-1 8 1 2-2 5-2 8-1V5c-3-1-6-1-8 1z"/><path d="M12 6v14"/>',
        realm: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>',
        heart: '<path d="M12 20s-8-5-8-11a4.5 4.5 0 018-2.8A4.5 4.5 0 0120 9c0 6-8 11-8 11z"/>',
        fatigue: '<path d="M6 6l6 6 6-6M6 13l6 6 6-6"/>',
        stress: '<path d="M3 12c3-6 4 6 7 0s4 6 7 0 2 3 4 0"/>',
        coin: '<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="4"/>',
        star: '<path d="M12 3l2.5 5.5 6 .8-4.4 4.1 1.1 6L12 16.5 6.8 19.4l1.1-6L3.5 9.3l6-.8z"/>',
        gem: '<path d="M12 3l8 6-8 12L4 9z"/><path d="M4 9h16"/>',
        gate: '<path d="M6 21V9a6 6 0 0112 0v12M6 21h12M12 9v12"/>',
        shield: '<path d="M12 3l8 3v6c0 5-4 8-8 9-4-1-8-4-8-9V6z"/>',
        strike: '<path d="M5 19L19 5"/><path d="M14 5h5v5"/><path d="M7 14l3 3"/><path d="M4 20l3-3"/>',
        pace: '<path d="M4 12h14M13 7l5 5-5 5"/>',
        help: '<path d="M12 5v14M5 12h14"/>',
        leave: '<path d="M10 4H5v16h5M14 8l5 4-5 4M19 12H9"/>',
        clear: '<circle cx="12" cy="12" r="4"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.6 5.6L7 7M17 17l1.4 1.4M5.6 18.4L7 17M17 7l1.4-1.4"/>',
        overcast: '<path d="M7 18h10a4 4 0 000-8 5.5 5.5 0 00-10.5 1.5A3.3 3.3 0 007 18z"/>',
        rain: '<path d="M7 14h10a3.5 3.5 0 000-7 5 5 0 00-9.5 1.3A3 3 0 007 14z"/><path d="M8 17l-1 3M12 17l-1 3M16 17l-1 3"/>',
        fog: '<path d="M4 9h16M6 13h14M4 17h12"/>',
        wind: '<path d="M3 9h11a2.5 2.5 0 10-2.5-2.5M3 14h15a2.5 2.5 0 11-2.5 2.5M3 18h7"/>',
        snow: '<path d="M12 3v18M4.5 7.5l15 9M19.5 7.5l-15 9"/>',
        lock: '<rect x="6" y="11" width="12" height="9" rx="1.5"/><path d="M8.5 11V8a3.5 3.5 0 017 0v3"/>',
        prev: '<path d="M15 6l-6 6 6 6"/>',
        next: '<path d="M9 6l6 6-6 6"/>',
        search: '<circle cx="10" cy="10" r="6"/><path d="M15 15l5 5"/>',
        reset: '<path d="M4 12a8 8 0 108-8M4 4v5h5"/>',
        hold: '<path d="M8 5v14M16 5v14"/>',
        pause: '<path d="M8 5v14M16 5v14"/>',
        more: '<circle cx="6" cy="12" r="1.3"/><circle cx="12" cy="12" r="1.3"/><circle cx="18" cy="12" r="1.3"/>',
        minus: '<path d="M6 12h12"/>',
        plus: '<path d="M6 12h12M12 6v12"/>',
        info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8v.1"/>',
        check: '<path d="M5 12.5l4.5 4.5L19 7"/>',
        close: '<path d="M6 6l12 12M18 6L6 18"/>',
        dice: '<rect x="4" y="4" width="16" height="16" rx="3.5"/><circle cx="9" cy="9" r="1.1"/><circle cx="15" cy="15" r="1.1"/><circle cx="12" cy="12" r="1.1"/>',
        bed: '<path d="M3 18V7M3 14h18v4M21 14v-2a3 3 0 00-3-3h-7v5"/><circle cx="7" cy="11" r="1.6"/>',
        body: '<circle cx="12" cy="5" r="2.5"/><path d="M12 8v7M7 10h10M9 21l3-6 3 6"/>',
    };
    ui.glyph = (name, cls = '') => raw(`<svg class="gl${cls ? ' ' + cls : ''}" viewBox="0 0 24 24" aria-hidden="true">${GLYPH[name] || ''}</svg>`);

    // ---- icons: the report cuts a 512 px square to what it draws with object-view-box; G.icons is that table ----
    ui.icon = (slug, cls = '') => {
        if (!slug) return raw('');
        const cut = (G.icons || {})[slug];
        return raw(`<img class="ic${cls ? ' ' + cls : ''}" src="icons/${esc(slug)}.webp" alt=""${cut ? ` style="object-view-box: ${cut}"` : ''}>`);
    };

    // ---- what the person knows: the one record the hover card and the sheet are both drawn from -------------------------------------
    // A record is { kind (the colour of the name), title, eyebrow, rarity, tier, gone, icon, tip: [lines], sheet() -> {lede, facts: [[k, v]], sections: [{title, body}], actions} }.
    // Everything in it is read from G.data (the captured pack text) and G.state (what this person has seen): nothing is worked out for them.
    const know = (ui.know = {});
    const X = () => G.self || {};
    const placeName = (id) => (DD().places[id] || {}).name || DD().names[id] || `place ${id}`;
    const rarityOf = (name) => (X().rarity || {})[name] || (/Practice /.test(name) ? 'poor' : 'common');
    const qty = (list, name) => (list || []).filter((x) => x.item === name).reduce((n, x) => n + (x.qty || 1), 0);
    const plural = (n, one, many) => `${n} ${n === 1 ? one : many || one + 's'}`;
    const vendorLabel = (v) => (G.vendorName ? G.vendorName(v) : fmt.cap(v.slug.replace(/-/g, ' ')));

    // Where a thing is sold, among the places this person has stood in (what they have seen the price of).
    function offers(name) {
        const s = S(), out = [];
        for (const id of s.stood || []) {
            const p = DD().places[id];
            if (p) for (const v of p.vendors || []) {
                const sell = (v.sells || []).find((x) => x[0] === name), buy = (v.buys || []).find((x) => x[0] === name);
                if (sell || buy) out.push({ place: id, vendor: v, buy: sell && sell[1], sell: buy && buy[1] });
            }
        }
        return out;
    }
    const priceLine = (o) => (o.buy != null ? `Buy ${o.buy}${o.sell != null ? ` · sell ${o.sell}` : ''} col` : `Sell ${o.sell} col`);

    know.item = (name) => {
        const it = DD().items[name], s = S();
        if (!it) return null;
        const rarity = rarityOf(name), gear = (X().gear || {})[name], remedy = (X().remedies || {})[name], dish = (X().dishes || {})[name];
        const kindWord = gear ? gear.family || (gear.covers ? 'armor' : gear.slot === 'main-hand' ? 'weapon' : gear.slot) : remedy ? fmt.words(remedy.kind) : (X().kinds || {})[name] || '';
        const power = gear && gear.power ? `Attack ${gear.power}` : '';
        const wear = gear && gear.integrity ? (name === s.equipment.weapon ? `Durability ${s.weaponWear} / ${gear.integrity}` : `Durability ${gear.integrity}`) : '';
        const heals = remedy && remedy.heals ? `Heals ${remedy.heals}` : '';
        const sold = offers(name);
        // What hangs on the belt is drawn from the pantry: it is a part of what is carried, not more of it.
        const carried = qty(s.pack, name) + qty(s.pantry, name);
        const held = { worn: Object.values(s.equipment).includes(name) ? 1 : 0, belt: Math.min(qty(s.belt, name), carried), pack: carried };
        const holdN = held.worn + held.pack;
        return {
            kind: 'item', know: 'item', id: name, title: name, rarity, icon: it.icon,
            tip: [`${fmt.cap(rarity)}${kindWord ? ' ' + kindWord : ''}`, power, heals, wear, sold[0] ? priceLine(sold[0]) : '', holdN ? `You hold ×${holdN}` : ''].filter(Boolean).slice(0, 4),
            sheet: () => ({
                eyebrow: `${fmt.cap(rarity)}${kindWord ? ' ' + kindWord : ''}`,
                lede: fmt.first((dish && dish.lede) || it.lede),
                facts: [['Rarity', fmt.cap(rarity)], kindWord && ['Kind', kindWord], power && ['Attack', gear.power], heals && ['Heals', remedy.heals], wear && ['Durability', gear.integrity]].filter(Boolean).slice(0, 4),
                sections: [
                    sold.length && { title: 'Where it is sold', body: sold.slice(0, 4).map((o) => ui.row(html`${vendorLabel(o.vendor)} <span class="detail">${placeName(o.place)}</span>`, priceLine(o))) },
                    holdN && { title: 'You hold', body: [held.worn && ui.row('Worn', '×1'), held.pack && ui.row('In the pack', `×${held.pack}`), held.belt && ui.row('On the belt', `×${held.belt}`)].filter(Boolean) },
                ].filter(Boolean),
            }),
        };
    };

    know.place = (id) => {
        const s = S(), p = DD().places[id], name = placeName(id), here = id === s.loc, stood = (s.stood || []).includes(Number(id));
        const gate = (DD().gates || []).some((g) => g.id === Number(id));
        const danger = G.believedDanger ? G.believedDanger(s, id) : null;
        const way = (DD().places[s.loc] || { routes: [] }).routes.find((r) => r.to === Number(id));
        const dangerLine = danger === null ? 'Danger not known' : `Danger level ${danger}`;
        const where = here ? 'You are here' : way ? `${way.minutes} minutes from here` : stood ? 'You have stood here' : gate ? 'A gate, barred when last seen' : 'You have not been';
        return {
            kind: 'place', know: 'place', id, title: name,
            tip: gate ? ['A gate to another floor', 'Barred when last seen'] : [where, stood || p ? dangerLine : ''].filter(Boolean),
            sheet: () => ({
                eyebrow: gate ? 'A gate to another floor' : 'Floor 1',
                lede: p && stood ? fmt.first(p.lede) : gate ? 'A gate from the town to another floor, barred when last seen.' : way || (s.knownWays || []).includes(Number(id)) ? 'A way leads there, and you have not been.' : 'You have not been there.',
                facts: [['Danger', danger === null ? 'not known' : `level ${danger}`], way && ['From here', `${way.minutes} min`], p && stood && p.inn && ['A bunk', (p.beds.find((b) => b.bed === 'bunk') || p.beds[0]).col ? `${(p.beds.find((b) => b.bed === 'bunk') || p.beds[0]).col} col` : 'free'], p && stood && here && ['People here', String((p.people || []).length)]].filter(Boolean).slice(0, 4),
                sections: [
                    p && stood && p.routes.length && { title: 'Ways out', body: p.routes.slice(0, 5).map((r) => ui.row(ui.place(r.to), `${r.minutes} min`)) },
                    p && stood && p.vendors.length && { title: 'Sold here', body: p.vendors.slice(0, 5).map((v) => ui.row(vendorLabel(v), plural(v.sells.length, 'thing'))) },
                ].filter(Boolean),
                actions: way ? ui.primary('travel', { to: Number(id) }, `Walk there, ${way.minutes} min`) : undefined,
            }),
        };
    };

    // Whom this person has seen or been told of. A person seen in a place they stood in has a level, an age and a weapon; a friend has a tie.
    const relOf = (id) => (S().people && S().people.rel[id]) || null;
    const seenAs = (id) => {
        for (const pl of Object.values(DD().places)) {
            if (!(S().stood || []).includes(pl.id)) continue;
            const f = (pl.people || []).find((x) => x.id === Number(id));
            if (f) return { ...f, place: pl.id };
        }
        return null;
    };
    ui.nameOfPerson = (id) => { const r = relOf(id), seen = seenAs(id); return (r && r.name) || ((G.peopleData || {}).names || {})[id] || DD().peopleNames[id] || (seen && seen.name) || `person ${id}`; };
    const ladderWords = (scale) => { const sc = ((G.peopleData || {}).scales || {})[scale]; return sc ? [sc.below, ...sc.rungs.map((r) => r[1])] : []; };
    ui.ladder = (scale, word) => {
        const words = ladderWords(scale), at = Math.max(0, words.indexOf(word));
        return html`<span class="rung" data-tip="${fmt.cap(scale)}: ${word}\n${words.join(' · ')}" tabindex="0"><span class="pips">${words.map((w, i) => html`<i class="${i <= at ? 'on' : ''}"></i>`)}</span><b>${word}</b></span>`;
    };
    know.player = (id) => {
        const s = S(), me = DD().me, isMe = Number(id) === me.id, r = isMe ? null : relOf(id), seen = isMe ? null : seenAs(id), name = isMe ? me.name : ui.nameOfPerson(id);
        const friend = !!(r && r.friend) || (DD().friends || []).some((f) => f.id === Number(id));
        const tie = (DD().friends || []).find((f) => f.id === Number(id));
        const level = isMe ? s.level : seen && seen.level, age = isMe ? me.age : seen && seen.age, occ = r && r.occ;
        const fell = r && r.dead ? `fell day ${r.fellDay ?? r.seenDay}` : '';
        const tip = [[level != null ? `level ${level}` : '', occ || '', fell, friend && !isMe ? 'friend' : ''].filter(Boolean).join(' · '), r && !isMe ? `${r.warmth}, ${r.trust}, ${r.respect}` : ''].filter(Boolean);
        return {
            kind: 'player', know: 'player', id: Number(id), title: name, tier: 0, gone: !!(r && r.dead),
            tip: tip.length ? tip : ['You have not met'],
            sheet: () => ({
                eyebrow: isMe ? 'You' : friend ? 'A friend' : 'Someone you know',
                lede: isMe ? fmt.cap(me.outside) + '.' : r && r.seenAt != null ? `${occ ? fmt.cap(`${/^[aeiou]/.test(occ) ? 'an' : 'a'} ${occ}`) + ', ' : ''}${occ ? 'last seen' : 'Last seen'} at ${placeName(r.seenAt)} on day ${r.seenDay}.` : seen ? `Seen at ${placeName(seen.place)}.` : 'You have only heard the name.',
                facts: [level != null && ['Level', level], age != null && ['Age', age], seen && seen.weapon && ['Carries', seen.weapon.replace("Recruit's Practice ", '')], isMe && s.band && ['Band', s.band], !isMe && tie && ['Tie', tie.tie], fell && ['Fell', `day ${r.fellDay ?? r.seenDay}`]].filter(Boolean).slice(0, 4),
                sections: [
                    r && !isMe && { title: 'What you are to each other', body: [['warmth', r.warmth], ['trust', r.trust], ['respect', r.respect]].map(([sc, w]) => ui.row(fmt.cap(sc), ui.ladder(sc, w))).concat([ui.row('Familiarity', `${r.fam}%`)]) },
                ].filter(Boolean),
                actions: isMe ? html`${ui.link('#/you', 'Open You', { btn: true })}` : html`${ui.link(`#/people?p=${id}`, 'Open', { btn: true })}${r && r.dead ? '' : html`${ui.link(`#/tavern?to=${id}`, 'Tell', { btn: true })}${ui.link(`#/propose?to=${id}`, 'Propose', { btn: true })}`}`,
            }),
        };
    };

    know.foe = (kind) => {
        const s = S(), f = DD().foes[kind];
        if (!f) return null;
        const met = (s.met || []).includes(kind);
        const downs = (s.journal || []).filter((l) => /brought down/.test(l.text) && l.text.includes(f.name)).length;
        const belief = (s.beliefs || []).map((b) => new RegExp(`^monster-technique\\(${f.name}\\) is yes: (\\w+)`).exec(b)).find(Boolean);
        const technique = belief ? (belief[1] === 'leaning' ? 'you lean towards it' : 'you doubt it') : '';
        return {
            kind: 'monster', know: 'foe', id: kind, title: f.name, icon: f.icon,
            tip: [met ? `Met${downs ? ` · brought down ${downs}` : ''}` : 'You have not met it', technique && `Its technique: ${technique}`].filter(Boolean),
            sheet: () => ({
                eyebrow: 'A creature',
                lede: fmt.first(f.lede),
                facts: [['Met', met ? 'yes' : 'no'], ['Brought down', String(downs)], technique && ['Its technique', technique]].filter(Boolean),
                sections: [],
            }),
        };
    };

    // A gift, flaw or aptitude of the person's: the pack's one-line description; `ui.traitEffects[name]` may add the effect words a screen holds.
    ui.traitEffects = ui.traitEffects || {};
    know.trait = (name) => {
        const t = (X().traits || []).find((x) => x.name === name || x.full === name);
        const effect = ui.traitEffects[name];
        const lede = t ? t.text : effect || '';
        return {
            kind: 'lore', know: 'trait', id: name, title: name,
            valence: t && /flaw/i.test(t.kind) ? 'bad' : 'good',
            tip: [t ? `${t.kind}${t.level ? ' ' + t.level : ''}` : '', effect || (t && t.text)].filter(Boolean),
            sheet: () => ({ eyebrow: t ? t.kind : 'A trait', lede, facts: [t && t.level && ['Level', t.level]].filter(Boolean), sections: effect && t ? [{ title: 'What it does', body: [html`<p class="detail">${effect}</p>`] }] : [] }),
        };
    };

    know.condition = (key) => {
        const c = DD().conditions[key] || (X().conditions || {})[key];
        if (!c) return null;
        const held = (S().conditions || []).find((x) => x.key === key && x.until > S().t);
        const left = held ? `${Math.ceil((held.until - S().t) / 60)} h left` : '';
        return { kind: 'status', know: 'condition', id: key, title: c.title, tip: [c.text, left].filter(Boolean), sheet: () => ({ eyebrow: 'A condition', lede: c.text, facts: [left && ['Left', left], c.lasts && ['Lasts', fmt.span(c.lasts)]].filter(Boolean), sections: [] }) };
    };

    // A fight, told from its day-log entry: the outcome and, for one fought by hand, every round.
    know.fight = (id) => {
        const e = (S().feed || []).find((x) => x.fight && String(x.id) === String(id));
        if (!e) return null;
        const f = e.fight, rounds = f.rounds || [];
        const outcome = f.outcome === 'won' ? 'Won' : f.outcome === 'left' ? 'Left the fight' : 'Nothing met';
        return {
            kind: 'battle', know: 'fight', id: e.id, title: f.name || 'A fight', icon: (DD().foes[f.foe] || {}).icon,
            tip: [outcome, rounds.length ? plural(rounds.length, 'round') : f.habit ? 'Fought by habit' : '', f.dmg ? `${f.dmg} damage taken` : 'Unhurt'].filter(Boolean),
            sheet: () => ({
                eyebrow: `${fmt.stamp(e.t)} · ${f.place}`,
                lede: f.outcome === 'won' ? `Brought down ${f.name}.` : f.outcome === 'left' ? `You left the fight with ${f.name}.` : 'Nothing came of the hour.',
                facts: [['Outcome', outcome], rounds.length && ['Rounds', rounds.length], ['Damage taken', f.dmg || 0], f.bands != null && ['Its bands left', `${f.foeHp} of ${f.bands}`]].filter(Boolean).slice(0, 4),
                // The fighters as cards and the moves in the report's log: drawn by the fight screen (views/fight.js), so a fight in the game and on the history page read alike.
                sections: rounds.length && G.fightSections ? G.fightSections(f) : [],
            }),
        };
    };

    // 'and n more': a sheet holding what the screen had no room for (ui.fold).
    know.fold = (id) => {
        const all = ui.alls[id];
        if (all) return { kind: 'lore', know: 'fold', id, all: true, title: all.title, tip: [], sheet: () => ({}) };
        const f = ui.folds[id];
        return f ? { kind: 'lore', know: 'fold', id, title: f.title, tip: [], sheet: () => { ui.inModal = true; try { return { eyebrow: '', lede: '', facts: [], sections: [{ title: '', body: [f.render()] }] }; } finally { ui.inModal = false; } } } : null;
    };

    const recordOf = (spec) => {
        const i = String(spec).indexOf(':'), kind = spec.slice(0, i), id = spec.slice(i + 1);
        const make = know[kind];
        return make ? make(kind === 'player' || kind === 'place' || kind === 'fight' ? Number(id) : id) : null;
    };

    // ---- names: a mention colours by what it is, shows a card on hover and opens its sheet on click ---------------------------------
    const KNOW_OF = { player: 'player', place: 'place', item: 'item', monster: 'foe', boss: 'foe' };
    ui.ref = (kind, text, o = {}) => {
        const tag = o.href ? 'a' : 'span';
        const tier = kind === 'player' ? (o.tier ?? 0) : null;
        const knowKind = o.know || KNOW_OF[kind], id = o.id;
        const wired = knowKind && id !== undefined && id !== null ? `${knowKind}:${id}` : null;
        return raw(`<${tag} class="ref"${attr('href', o.href)}${attr('data-kind', kind)}${attr('data-rarity', o.rarity)}${attr('data-tier', tier)}${o.gone ? ' data-gone="1"' : ''}${attr('data-valence', o.valence)}${attr('data-tip', o.tip)}${attr('data-ref', wired)}${o.tabindex === false ? '' : ' tabindex="0"'}>${part(ui.icon(o.icon))}${esc(text)}</${tag}>`);
    };
    ui.item = (name, o = {}) => {
        const it = DD().items[name] || {};
        return ui.ref('item', o.label || name, { id: name, rarity: o.rarity || rarityOf(name), tip: o.tip, icon: o.noIcon ? null : it.icon, href: o.href });
    };
    ui.place = (id, o = {}) => ui.ref('place', placeName(id), { id, tip: o.tip, href: o.href });
    ui.person = (id, o = {}) => { const r = know.player(id); return ui.ref('player', r.title, { id, tier: 0, gone: r.gone, tip: o.tip, href: o.href }); };
    ui.foe = (kind, o = {}) => {
        const f = DD().foes[kind];
        return ui.ref('monster', o.label || (f ? f.name : fmt.words(kind)), { id: kind, icon: o.noIcon ? null : f && f.icon, tip: o.tip });
    };
    ui.trait = (name, o = {}) => { const r = know.trait(name); return ui.ref('lore', o.label || name, { id: name, know: 'trait', valence: o.valence || r.valence, tip: o.tip }); };
    ui.condition = (key, o = {}) => { const r = know.condition(key); return r ? ui.ref('status', r.title, { id: key, know: 'condition', tip: o.tip }) : raw(''); };

    // ---- gauges ---------------------------------------------------------------------------------------------
    ui.meter = (kind, share, tip, o = {}) => {
        const s = Math.max(0, Math.min(100, Math.round(share)));
        const state = kind === 'hp' ? (s < 30 ? 'low' : s < 60 ? 'mid' : 'high') : null;
        return raw(`<span class="meter ${kind}"${attr('data-state', state)} style="--share:${s}"${attr('data-tip', tip)} role="img"${attr('aria-label', tip && tip.replace(/\n/g, ', '))}></span>`);
    };
    const RING = { hp: 'var(--hp-high)', fatigue: 'var(--fatigue)', stress: 'var(--stress)', stamina: 'var(--stamina)', nerve: 'var(--nerve)', xp: 'var(--xp)' };
    // Rings and numbers that change keep their last value (by key) so a redraw can sweep from it: the markup is drawn at the old value and ui.settle()
    // moves it to the new one after a frame. Under prefers-reduced-motion nothing sweeps.
    ui.reducedMotion = () => !!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);
    ui.memory = ui.memory || {};
    const remembered = (key, now) => { const was = ui.memory[key]; ui.memory[key] = now; return ui.reducedMotion() || was === undefined ? now : was; };
    ui.dial = ({ label, value, max, kind, tip, show, glyph, key }) => {
        const share = Math.max(0, Math.min(1, max ? value / max : 0));
        const r = 18; const c = 2 * Math.PI * r;
        const colour = kind === 'hp' ? (share < 0.3 ? 'var(--hp-low)' : share < 0.6 ? 'var(--hp-mid)' : 'var(--hp-high)') : RING[kind] || 'var(--muted)';
        const k = key || `dial:${label}:${kind}`;
        const from = remembered(k, share), shown = remembered(k + '#n', typeof show === 'number' ? show : null);
        const dash = (x) => `${(c * x).toFixed(1)} ${c.toFixed(1)}`;
        const number = typeof show === 'number' ? `<b data-count-to="${show}">${esc(shown === null ? show : Math.round(shown))}</b>` : `<b>${esc(show ?? Math.round(share * 100))}</b>`;
        return raw(`<span class="dial"${attr('data-tip', tip)} tabindex="0"><svg viewBox="0 0 44 44" aria-hidden="true"><circle class="track" cx="22" cy="22" r="${r}"/><circle class="arc" cx="22" cy="22" r="${r}" stroke="${colour}" style="stroke-dasharray:${dash(from)}" data-dash="${dash(share)}" transform="rotate(-90 22 22)"/></svg>${number}${glyph ? `<i class="dg" style="color:${colour}">${part(ui.glyph(glyph))}</i>` : `<i>${esc(label)}</i>`}</span>`);
    };
    // A figure that counts up or down to its new value (the purse): the badge is drawn at the old number and ui.settle() runs it to the new one.
    ui.counted = (key, value, o = {}) => {
        const shown = remembered(`num:${key}`, value);
        return raw(`<span${o.plain ? '' : ` class="badge${o.tone ? ' ' + o.tone : ''}"`}${attr('data-tip', o.tip)} data-count-to="${value}" data-suffix="${esc(o.suffix || '')}">${esc(fmt.n(Math.round(shown)))}${esc(o.suffix || '')}</span>`);
    };

    // ---- the day arc: a half circle of sky. The sun crosses it from 06:00 to 18:00; from 18:00 to 06:00 the moon crosses the same arc. The sky is tinted from the
    // page's own tokens (dawn, day, dusk, night); open proposal windows are laid on the arc, and the decision clock is a ring round the sun or moon. -----------------
    ui.dayPhase = (t) => { const h = (((t % 1440) + 1440) % 1440) / 60; return h >= 5 && h < 8 ? 'dawn' : h >= 8 && h < 17 ? 'day' : h >= 17 && h < 20 ? 'dusk' : 'night'; };
    const WEATHER = new Set(['clear', 'overcast', 'rain', 'fog', 'wind', 'snow']);
    // The realm's weather word (the pack's), as a glyph with its word in the hover card. Nothing is drawn for a word the glyph set does not know.
    ui.weather = (word) => { const w = String(word || '').toLowerCase(); return WEATHER.has(w) ? raw(`<span class="wx" data-tip="Weather\n${esc(w)}" tabindex="0">${part(ui.glyph(w))}</span>`) : raw(''); };

    const AX = 60, AY = 58, AR = 50; // the arc: centre, radius, in a 120 x 64 box
    const clamp = (x, lo, hi) => Math.max(lo, Math.min(hi, x));
    const dayOf = (t) => Math.floor(t / 1440) * 1440;
    // Where on the arc (0 at the left horizon, 1 at the right) the sun and the moon stand at minute t. Outside their half they wait just below the horizon.
    const sunAt = (t) => clamp(((((t % 1440) + 1440) % 1440) - 360) / 720, -0.15, 1.15);
    const moonAt = (t) => { const m = (((t % 1440) + 1440) % 1440); return m >= 1080 ? (m - 1080) / 720 : m < 360 ? (m + 360) / 720 : m < 720 ? 1.15 : -0.15; };
    const isDay = (t) => { const m = (((t % 1440) + 1440) % 1440); return m >= 360 && m < 1080; };
    const half = (t) => { const m = (((t % 1440) + 1440) % 1440), base = dayOf(t); return m >= 360 && m < 1080 ? [base + 360, base + 1080] : m >= 1080 ? [base + 1080, base + 1800] : [base - 360, base + 360]; };
    const pOf = (t, [from]) => clamp((t - from) / 720, 0, 1);
    const ARC_PATH = `M${AX - AR} ${AY} A${AR} ${AR} 0 0 1 ${AX + AR} ${AY}`;
    const degOf = (p) => `${(-180 + 180 * p).toFixed(1)}deg`;
    // opts: size 'small' | 'log' | 'large'; key (memory for the sweep); windows [{from, to, tip}] in absolute minutes; until (a sweep to a later minute: the ghost
    // body and the stretch of arc between); clock (draw the decision clock ring).
    ui.dayArc = (t, o = {}) => {
        const size = o.size || 'small', key = `arc:${o.key || size}`, ph = ui.dayPhase(t), hf = half(t);
        const sun = sunAt(t), moon = moonAt(t);
        const prev = ui.memory[key], still = ui.reducedMotion() || !prev;
        const near = (a, b) => (Math.abs(a - b) > 0.6 ? b : a); // a wrap from one day to the next happens below the horizon: no sweep back across the sky
        const fromSun = still ? sun : near(prev.sun, sun), fromMoon = still ? moon : near(prev.moon, moon);
        ui.memory[key] = { sun, moon };
        const day = isDay(t), body = day ? sun : moon;
        const sinA = Math.sin(Math.PI * clamp(body, 0, 1));
        const glow = day ? (0.18 + 0.5 * (1 - sinA)).toFixed(2) : '0.12';
        const seg = (p0, p1, cls, tip) => `<path class="${cls}" d="${ARC_PATH}" pathLength="100" stroke-dasharray="${Math.max(0.6, (p1 - p0) * 100).toFixed(1)} 200" stroke-dashoffset="${(-p0 * 100).toFixed(1)}"${tip ? ` data-tip="${esc(tip)}"` : ''}/>`;
        const windows = (o.windows || []).map((w) => { const a = Math.max(w.from, hf[0]), b = Math.min(w.to === null || w.to === undefined ? hf[1] : w.to, hf[1]); return b > a ? seg(pOf(a, hf), pOf(b, hf), 'win', w.tip) : ''; }).join('');
        let sweep = '', ghost = '';
        if (o.until && o.until > t) {
            // The stretch of sky between now and then, cut where the half of the day changes.
            const parts = []; let a = t;
            while (a < o.until && parts.length < 4) { const h2 = half(a), b = Math.min(o.until, h2[1]); parts.push([pOf(a, h2), pOf(b, h2), isDay(a)]); a = b; }
            const last = parts[parts.length - 1];
            sweep = parts.map(([p0, p1]) => seg(p0, p1, 'sweep')).join('');
            ghost = `<g class="orb ghost ${last[2] ? 'sun' : 'moon'}" style="--a:${degOf(last[1])}"><circle r="4"/></g>`;
        }
        const clock = o.clock ? `<circle class="clk" r="9" pathLength="100" style="stroke-dasharray:calc(var(--clock, 100) * 1) 100" transform="rotate(-90)"/>` : '';
        const id = `${(o.key || size)}`;
        const sunG = `<g class="orb sun" data-to="${degOf(sun)}" style="--a:${degOf(fromSun)}"><circle class="glow" r="15" fill="url(#glow-${id})" opacity="${day ? glow : 0}"/><circle class="disc" r="5"/>${day ? clock : ''}</g>`;
        const moonG = `<g class="orb moon" data-to="${degOf(moon)}" style="--a:${degOf(fromMoon)}"><circle class="halo" r="12" fill="url(#glow-${id})" opacity="${day ? 0 : glow}"/><path class="disc" d="M2 -5.1 A5.5 5.5 0 1 0 2 5.1 A7 7 0 0 1 2 -5.1Z"/>${day ? '' : clock}</g>`;
        const stars = [[28, 22], [44, 12], [78, 16], [94, 30], [64, 30], [18, 40]].map(([x, y]) => `<circle class="star" cx="${x}" cy="${y}" r="0.9"/>`).join('');
        const label = `${fmt.clock(t)}, ${ph}`;
        return raw(`<svg class="dayarc ${size}" data-phase="${ph}"${o.clock ? ' data-clock="1"' : ''} viewBox="0 0 120 64" role="img" aria-label="${esc(label)}">
            <defs><linearGradient id="sky-${id}" x1="0" x2="1" y1="0" y2="0"><stop offset="0" class="s1"/><stop offset=".5" class="s2"/><stop offset="1" class="s3"/></linearGradient>
            <radialGradient id="glow-${id}"><stop offset="0" class="g0"/><stop offset="1" class="g1"/></radialGradient>
            <clipPath id="clip-${id}"><rect x="0" y="0" width="120" height="${AY}"/></clipPath></defs>
            <path class="sky" d="${ARC_PATH} Z" fill="url(#sky-${id})"/>
            <g clip-path="url(#clip-${id})">${stars}<path class="track" d="${ARC_PATH}"/>${windows}${sweep}${ghost}${moonG}${sunG}</g>
            <line class="horizon" x1="4" x2="116" y1="${AY}" y2="${AY}"/></svg>`);
    };
    // After a draw: move every arc's bodies, every ring and every counted figure from where they were to where they are.
    ui.settle = () => {
        const calm = ui.reducedMotion();
        document.querySelectorAll('.dayarc .orb[data-to]').forEach((g) => { g.getBoundingClientRect(); g.style.setProperty('--a', g.dataset.to); });
        document.querySelectorAll('.dial .arc[data-dash]').forEach((c) => { c.getBoundingClientRect(); c.style.strokeDasharray = c.dataset.dash; });
        document.querySelectorAll('[data-count-to]').forEach((el) => {
            const to = Number(el.dataset.countTo), suffix = el.dataset.suffix || '', from = Number(String(el.textContent).replace(/[^\d.-]/g, '')) || 0;
            const say = (n) => { el.textContent = (el.dataset.suffix !== undefined ? fmt.n(n) : String(n)) + suffix; };
            if (calm || from === to) { say(to); return; }
            const t0 = performance.now(), dur = 700;
            const step = (now) => { const k = Math.min(1, (now - t0) / dur); say(Math.round(from + (to - from) * (1 - Math.pow(1 - k, 3)))); if (k < 1 && el.isConnected) requestAnimationFrame(step); };
            requestAnimationFrame(step);
        });
    };

    // ---- the place banner: a band at the head of a place's screen and of its sheet, a tinted placeholder for concept art. The art goes in through the CSS custom
    // property --banner-image (set on [data-banner="<place id>"]); nothing else about the band changes. Its tint follows the kind of place. ----------------------
    ui.placeTone = (id) => {
        const p = DD().places[id], name = (p && p.name) || DD().names[id] || '';
        return /boss|chamber|illfang/i.test(name) ? 'boss' : /hills?\b/i.test(name) ? 'hills' : /labyrinth|dungeon|forest|cave/i.test(name) ? 'labyrinth' : p && p.inn && p.vendors && p.vendors.length ? 'town' : 'field';
    };
    ui.banner = (id, inner, o = {}) => raw(`<header class="banner${o.cls ? ' ' + o.cls : ''}" data-banner="${esc(id)}" data-tone="${ui.placeTone(id)}"><span class="bg" aria-hidden="true"></span><div class="bt">${part(inner)}</div></header>`);

    // ---- THE FOLIO'S PARTS: the plate (the picture of the moment), the story line with its illuminated initial, the illustrated line, the fork card with its wax seal,
    // and the gauges of a leaf's foot. A view puts them in `main`, `plate`, `footL` and `footR` (router.js); every class is the open folio's own (app-folio.css), so the
    // markup can be lifted from review3/f/*.html unchanged. ------------------------------------------------------------------------------------------------
    // Scenes are painted placeholders drawn from the sky of the hour (body.t-dusk and its siblings set --s-top .. --lit); a lane adds its own by assigning
    // ui.scenes.<kind> = (id) => '<g>…</g>' in a 588 x 224 box, and concept art replaces them through --banner-image on [data-banner="<id>"].
    const SKY = (k) => `<defs><linearGradient id="${k}-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" style="stop-color:var(--s-top)"/><stop offset=".3" style="stop-color:var(--s-up)"/><stop offset=".55" style="stop-color:var(--s-mid)"/><stop offset=".76" style="stop-color:var(--s-low)"/><stop offset=".9" style="stop-color:var(--s-hor)"/></linearGradient><radialGradient id="${k}-glow"><stop offset="0" stop-color="#fff" stop-opacity=".9"/><stop offset=".25" style="stop-color:var(--lit)" stop-opacity=".75"/><stop offset="1" style="stop-color:var(--col)" stop-opacity="0"/></radialGradient><radialGradient id="${k}-vig" cx=".5" cy=".5" r=".75"><stop offset=".6" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#1f2420" stop-opacity=".34"/></radialGradient><filter id="${k}-blur" x="-20%" y="-50%" width="140%" height="200%"><feGaussianBlur stdDeviation="3.5"/></filter><linearGradient id="${k}-wheat" x1="0" y1="0" x2="0" y2="1"><stop offset="0" style="stop-color:color-mix(in srgb, var(--col) 50%, var(--s-low))"/><stop offset=".6" style="stop-color:color-mix(in srgb, var(--col) 62%, var(--far))"/><stop offset="1" style="stop-color:color-mix(in srgb, var(--col) 40%, var(--ink))"/></linearGradient></defs><rect width="588" height="224" fill="url(#${k}-sky)"/>`;
    const SUN = (k, x, y) => `<circle cx="${x}" cy="${y}" r="170" fill="url(#${k}-glow)" opacity=".8"/><circle cx="${x}" cy="${y}" r="17" fill="#fff" opacity=".95"/><circle cx="${x}" cy="${y}" r="27" style="fill:var(--lit)" opacity=".5"/>`;
    const CLOUDS = (k) => [[110, 30, 90], [290, 22, 120], [470, 52, 70], [50, 84, 60]].map(([x, y, w]) => `<ellipse cx="${x}" cy="${y}" rx="${w}" ry="${Math.round(w / 14)}" fill="#fff" opacity=".45" filter="url(#${k}-blur)"/><ellipse cx="${x + w * 0.18}" cy="${y + Math.round(w / 11)}" rx="${w * 0.8}" ry="${Math.round(w / 30)}" style="fill:var(--lit)" opacity=".4" filter="url(#${k}-blur)"/>`).join('');
    const GLOWS = (k, pts) => pts.map(([x, y]) => `<circle cx="${x}" cy="${y}" r="13" fill="url(#${k}-glow)" opacity=".85"/><circle cx="${x}" cy="${y}" r="2.2" fill="#fff6d6"/>`).join('');
    const HILL = (y, a, op, mix) => `<path d="M0 ${y}Q80 ${y - a} 170 ${y - a / 3}T360 ${y - a / 2}T588 ${y - a / 4}V224H0Z" style="fill:${mix}" opacity="${op}"/>`;
    ui.scenes = ui.scenes || {
        town: (k) => `${SUN(k, 470, 118)}${HILL(128, 26, 0.62, 'var(--far)')}${HILL(146, 20, 0.9, 'color-mix(in srgb, var(--far) 70%, var(--ink))')}<g style="fill:color-mix(in srgb, var(--ink) 60%, var(--far))"><path d="M60 170V120L72 106L84 120V170Z"/><path d="M110 170V100H134V170Z"/><path d="M106 100L122 56L138 100Z"/><rect x="121" y="42" width="2" height="16"/><rect x="116" y="47" width="12" height="2"/><path d="M146 170V128L160 114L174 128V170Z"/><path d="M190 172V116H228V172Z"/><path d="M186 116L209 98L232 116Z"/><path d="M244 170V132L256 120L268 132V170Z"/><path d="M280 170V90H304V170Z"/><path d="M300 170V124H340V170Z"/><path d="M296 124L320 108L344 124Z"/><path d="M40 176V148H400V178H40Z"/><path d="M40 148V142H50V148M62 148V142H72V148M170 148V142H180V148M196 148V142H206V148M340 148V142H350V148M362 148V142H372V148M384 148V142H394V148"/></g>${GLOWS(k, [[72, 150], [122, 120], [160, 140], [209, 140], [256, 142], [292, 120], [320, 140], [352, 150]])}<path d="M0 180Q120 160 260 172T588 168V224H0Z" style="fill:color-mix(in srgb, var(--far) 60%, var(--ink))"/>`,
        field: (k) => `${SUN(k, 470, 100)}${HILL(96, 20, 0.7, 'var(--far)')}<path d="M0 108q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0q4 -9 8 -2q4 -8 8 0V118H0Z" style="fill:color-mix(in srgb, var(--c-place) 52%, var(--ink))"/><rect y="112" width="588" height="112" fill="url(#${k}-wheat)"/>${Array.from({ length: 16 }, (_, i) => `<line x1="${-340 + i * 52}" y1="224" x2="${220 + i * 12}" y2="114" style="stroke:color-mix(in srgb, var(--col) 55%, var(--ink));stroke-width:1" opacity=".3"/>`).join('')}`,
        hills: (k) => `${SUN(k, 120, 110)}${HILL(110, 34, 0.6, 'var(--far)')}${HILL(140, 40, 0.85, 'color-mix(in srgb, var(--col) 36%, var(--far))')}${HILL(176, 34, 0.95, 'color-mix(in srgb, var(--col) 30%, var(--ink))')}<path d="M0 224V196Q150 180 300 192T588 186V224Z" style="fill:color-mix(in srgb, var(--c-place) 40%, var(--ink))"/>`,
        labyrinth: (k) => `<rect width="588" height="224" style="fill:color-mix(in srgb, var(--ink) 70%, var(--far))"/>${[60, 170, 280, 390, 500].map((x) => `<path d="M${x - 24} 224V90Q${x - 24} 40 ${x} 40Q${x + 24} 40 ${x + 24} 90V224Z" style="fill:color-mix(in srgb, var(--ink) 40%, var(--far))" opacity=".85"/>`).join('')}<circle cx="294" cy="150" r="90" fill="url(#${k}-glow)" opacity=".55"/><rect y="190" width="588" height="34" style="fill:color-mix(in srgb, var(--ink) 80%, var(--c-place))"/>`,
        boss: (k) => `<rect width="588" height="224" style="fill:color-mix(in srgb, var(--ink) 74%, var(--c-battle))"/><path d="M214 224V84Q214 30 294 30Q374 30 374 84V224Z" style="fill:color-mix(in srgb, var(--ink) 40%, var(--c-battle))"/><path d="M294 30V224" style="stroke:var(--brass);stroke-width:2"/><circle cx="294" cy="134" r="110" fill="url(#${k}-glow)" opacity=".4"/><rect y="196" width="588" height="28" style="fill:color-mix(in srgb, var(--ink) 85%, var(--c-battle))"/>`,
        person: (k) => `${SUN(k, 470, 110)}${HILL(158, 20, 0.62, 'var(--far)')}<g style="fill:color-mix(in srgb, var(--ink) 55%, var(--far))" opacity=".92"><path d="M380 162V138L388 126L396 138V148H420V136L430 122L440 136V144H490V162Z"/><path d="M400 138L409 108L418 138Z"/></g>${GLOWS(k, [[388, 150], [420, 150], [440, 150], [466, 150]])}${HILL(190, 18, 1, 'color-mix(in srgb, var(--far) 62%, var(--ink))')}<g transform="translate(210 224) scale(0.72) translate(-170 -224)"><g style="fill:color-mix(in srgb, var(--ink) 70%, var(--stress))"><path d="M74 224C76 160 118 124 170 120C224 124 264 160 266 224Z"/><rect x="159" y="94" width="22" height="34" rx="7"/><ellipse cx="170" cy="70" rx="24" ry="29"/><path d="M144 66C142 30 194 28 196 64C184 50 160 50 144 66Z"/></g></g>`,
        gates: (k) => `<rect width="588" height="224" style="fill:color-mix(in srgb, var(--s-low) 40%, var(--ink))"/>${[110, 230, 350, 470].map((x) => `<path d="M${x - 34} 224V110Q${x - 34} 64 ${x} 64Q${x + 34} 64 ${x + 34} 110V224Z" style="fill:color-mix(in srgb, var(--ink) 80%, var(--nerve))"/><path d="M${x} 64V224M${x - 34} 150H${x + 34}" style="stroke:var(--brass);stroke-width:2"/>`).join('')}<rect y="190" width="588" height="34" style="fill:color-mix(in srgb, var(--ink) 70%, var(--far))"/>`,
        room: (k) => `<rect width="588" height="224" style="fill:color-mix(in srgb, var(--col) 22%, var(--ink))"/><rect x="40" y="30" width="150" height="110" rx="4" fill="url(#${k}-sky)" opacity=".8"/><path d="M115 30V140M40 85H190" style="stroke:color-mix(in srgb, var(--ink) 70%, var(--col));stroke-width:5"/><circle cx="420" cy="80" r="110" fill="url(#${k}-glow)" opacity=".5"/><rect y="170" width="588" height="54" style="fill:color-mix(in srgb, var(--ink) 66%, var(--col))"/><rect x="250" y="146" width="220" height="14" rx="3" style="fill:color-mix(in srgb, var(--ink) 50%, var(--col))"/>`,
    };
    // A scene drawn in a box of any shape (a plate, a walk's thumbnail): the art is cropped to the box, never shrunk to it.
    ui.scene = (kind, o = {}) => {
        const k = `sc-${String(o.key || kind).replace(/[^\w-]/g, '')}`, draw = ui.scenes[kind] || ui.scenes.field;
        return raw(`<svg viewBox="0 0 588 224" preserveAspectRatio="xMidYMid slice"${o.label === undefined ? ' aria-hidden="true"' : ` role="img" aria-label="${esc(o.label)}"`}>${SKY(k)}${CLOUDS(k)}${draw(k)}<rect width="588" height="224" fill="url(#${k}-vig)"/></svg>`);
    };
    // The one evocative sentence a place's plate wears: the shortest after the first (the first is the story line). The pack's own words.
    ui.plateCaption = (id) => {
        const p = DD().places[id];
        const sentences = String((p && p.lede) || '').match(/[^.!?]+[.!?]/g) || [];
        const rest = sentences.slice(1).map((x) => x.trim()).filter((x) => x.length > 12);
        return rest.sort((a, b) => a.length - b.length)[0] || '';
    };
    // ui.plate({place | tone/scene, title, caption, ph, phc, top, art, legend, key, cls})
    //   place     a place id: its scene by kind of place, its name and one sentence of the pack for the legend
    //   scene     a ui.scenes kind when there is no place ('person', 'room', 'labyrinth'); tone tints the frame ('town' 'field' 'hills' 'labyrinth' 'boss')
    //   ph, phc   the plate's height at the 900 px step and at the 720 px step (a banner crops, it never shrinks); the 1080 px step is ph x 1.3
    //   top       the legend sits at the top (a foe plate); legend: html replaces the legend's contents, false draws none; art: html replaces the painted scene
    // The slot caption names the art to make; --banner-image on [data-banner="<id>"] drops it in with no layout change.
    ui.plate = (o = {}) => {
        const place = o.place === undefined ? null : o.place;
        const tone = o.tone || (place !== null ? ui.placeTone(place) : 'field');
        const scene = o.scene || (place !== null ? (tone === 'hills' ? 'hills' : tone) : 'field');
        const ph = o.ph || 220, phc = o.phc || 120, phl = o.phl || Math.round(ph * 1.3);
        const title = o.title !== undefined ? o.title : place !== null ? ((DD().places[place] || {}).name || DD().names[place] || `place ${place}`) : '';
        const caption = o.caption !== undefined ? o.caption : place !== null ? ui.plateCaption(place) : '';
        const id = String(place !== null ? place : o.key || scene);
        const legend = o.legend === false ? '' : o.legend !== undefined ? part(o.legend) : `<span class="l1"><b>${esc(title)}</b>${esc(caption)}</span>`;
        const art = o.art !== undefined ? part(o.art) : part(ui.scene(scene, { key: o.key || id }));
        return raw(`<div class="plate${o.top ? ' top' : ''}${o.cls ? ' ' + esc(o.cls) : ''}" style="--ph:${ph}px;--phc:${phc}px;--phl:${phl}px" data-banner="${esc(id)}" data-tone="${esc(tone)}"><div class="pv" role="img" aria-label="${esc(`Plate: ${title || scene}`)}">${art}</div><span class="slotcap">plate art · 588 × ${ph + 4}</span>${legend ? `<div class="legend">${legend}</div>` : ''}</div>`);
    };
    // The story line: the first letter is the illuminated initial, in the colour of the page's kind.  ui.story('It stands where it does because of gravel.', {sm: true})
    ui.story = (sentence, o = {}) => {
        const text = String(sentence), at = text.search(/[A-Za-z0-9]/), i = at < 0 ? 0 : at;
        return html`<p class="lede${o.cls ? ' ' + o.cls : ''}"${o.key ? raw(` data-key="${esc(o.key)}"`) : ''}>${text.slice(0, i)}<span class="initial${o.sm ? ' sm' : ''}" aria-hidden="true">${text.charAt(i)}</span>${o.rest !== undefined ? o.rest : text.slice(i + 1)}</p>`;
    };
    ui.pill = (text, tone) => html`<span class="pill${tone ? ' ' + tone : ''}">${text}</span>`;
    // A titled run of lines: a small-caps head with its rule, then the body.   ui.sect('In town', ui.line(...))
    ui.sect = (title, body, o = {}) => html`<div class="sect${o.cls ? ' ' + o.cls : ''}"${o.key ? raw(` data-key="${esc(o.key)}"`) : ''}><div class="lh"><span class="sc">${title}</span>${o.aside ? html`<span class="fine">${o.aside}</span>` : ''}</div>${body}</div>`;
    // An illustrated line: a round icon plate (or a landscape thumbnail), the line, an optional sub line and chips. It is a link, a button or plain text by what is given.
    //   ui.line(icon, text, chips, {sub, first, big, cur, off, ic, ico, thumb, hash | act+args | set | ref, tip, key, cls, chipIn})
    //   icon   a glyph name ('travel'), or html (ui.icon(slug) for the pack's art; a ui.scene for a thumbnail with thumb: true), or null for none
    //   chips  html, a string, or an array of strings / {text, tone}; tone: col xp fat st ink bad good. chipIn: 'name' puts them beside the line instead of at the edge.
    ui.line = (icon, text, chips, o = {}) => {
        const list = chips === undefined || chips === null || chips === false ? [] : [].concat(chips);
        const chipHtml = list.map((c) => (c instanceof ui.Safe ? c : typeof c === 'object' && c !== null ? ui.pill(c.text, c.tone) : ui.pill(c)));
        const pic = icon === undefined || icon === null || icon === false ? '' : o.thumb ? html`<span class="th">${icon}</span>` : html`<span class="ico">${typeof icon === 'string' && GLYPH[icon] !== undefined ? ui.glyph(icon) : icon}</span>`;
        const inName = o.chipIn === 'name' && chipHtml.length;
        const body = html`<span class="tx">${inName ? html`<span class="nl"><span class="ln">${text}</span>${chipHtml}</span>` : html`<span class="ln">${text}</span>`}${o.sub ? html`<span class="sub">${o.sub}</span>` : ''}</span>${chipHtml.length && !inName ? html`<span class="tail">${chipHtml}</span>` : ''}`;
        const style = [o.ic ? `--ic:${o.ic}` : '', o.ico ? `--ico:${o.ico}` : ''].filter(Boolean).join(';');
        const cls = `go${o.first ? ' first' : ''}${o.big ? ' big' : ''}${o.cur ? ' cur' : ''}${o.off ? ' off' : ''}${o.cls ? ' ' + o.cls : ''}`;
        const common = `class="${cls}"${style ? ` style="${esc(style)}"` : ''}${attr('data-tip', o.tip)}${attr('data-key', o.key)}`;
        if (o.act) return raw(`<button type="button" ${common} data-act="${esc(o.act)}" data-args='${esc(JSON.stringify(o.args || {}))}'>${part(pic)}${part(body)}</button>`);
        if (o.set) return raw(`<button type="button" ${common} data-ui='${esc(JSON.stringify(o.set))}'>${part(pic)}${part(body)}</button>`);
        if (o.hash) return raw(`<a ${common} href="${esc(o.hash)}">${part(pic)}${part(body)}</a>`);
        if (o.ref) return raw(`<button type="button" ${common} data-ref="${esc(o.ref)}">${part(pic)}${part(body)}</button>`);
        return raw(`<div ${common}>${part(pic)}${part(body)}</div>`);
    };
    // The fork: the one decision, as a letter with a wax seal and its answers. Each answer is a ui.line option set plus a label:
    //   ui.fork({say, sub, answers: [{label, act, args, primary, tone}, ...]})   tone 'good' (the accepting answer) or 'muted'; the first answer is the bold one.
    const SEAL = '<svg viewBox="0 0 48 48" aria-hidden="true" style="width:100%;height:100%;stroke:none;fill:none"><defs><radialGradient id="seal-fork" cx=".35" cy=".3"><stop offset="0" style="stop-color:color-mix(in srgb, var(--accent) 55%, #fff)"/><stop offset=".6" style="stop-color:var(--accent)"/><stop offset="1" style="stop-color:color-mix(in srgb, var(--accent) 70%, var(--ink))"/></radialGradient></defs><path d="M24 3l4 3 5-1 2 5 5 2-1 5 3 4-3 4 1 5-5 2-2 5-5-1-4 3-4-3-5 1-2-5-5-2 1-5-3-4 3-4-1-5 5-2 2-5 5 1z" fill="url(#seal-fork)"/><circle cx="24" cy="24" r="11" style="stroke:color-mix(in srgb, var(--accent) 40%, #fff);stroke-width:1.4;fill:none" opacity=".7"/><path d="M18 27c3 4 9 4 12 0M19 20h.1M29 20h.1" style="stroke:color-mix(in srgb, var(--accent) 35%, #fff);stroke-width:1.8;stroke-linecap:round;fill:none" opacity=".75"/></svg>';
    ui.fork = (o) => html`<div class="letter${o.cls ? ' ' + o.cls : ''}" data-key="${o.key || 'fork'}"><div class="lt"><div class="go" style="--ico:56px;border:0;padding:0"><span class="ico" style="background:none;box-shadow:none">${raw(SEAL)}</span><span class="tx"><span class="say">${o.say}</span>${o.sub ? html`<span class="sub">${o.sub}</span>` : ''}</span></div>
        <div class="two">${(o.answers || []).map((a, i) => ui.line(a.glyph || (a.tone === 'muted' || (i > 0 && a.tone !== 'good') ? 'close' : 'check'), a.label, null, { ...a, first: a.primary !== undefined ? a.primary : i === 0, ic: a.tone === 'muted' || (i > 0 && a.tone !== 'good') ? 'var(--muted)' : 'var(--good)', ico: '34px' }))}</div></div></div>`;
    // The foot of a leaf: the gauges of the body (left) or of what you hold (right), either side of the sundial.
    //   ui.gauges([{label, value, max, kind, text, unit, tip, gain, prev, purse}], {title, aside, cls})
    //   kind     the meter's: hp fatigue stress xp stamina focus morale blade; text overrides the figure; unit replaces '/ max' ('col'); purse: a counted figure, no bar;
    //   gain     {text, tone} under the bar ('+400'), prev: the share the bar was at, so the gain shows as a lighter stretch
    ui.gauges = (items, o = {}) => html`<div class="foot${o.cls ? ' ' + o.cls : ''}" data-key="${o.key || 'foot'}"><div class="lh"><span class="sc">${o.title || ''}</span>${o.aside ? html`<span class="fine">${o.aside}</span>` : ''}</div>
        <div class="gz">${items.map((g, i) => {
            const key = `g-${g.label}`;
            if (g.purse !== undefined) return html`<div class="g1 purse" data-key="${key}"${g.tip ? raw(` data-tip="${esc(g.tip)}" tabindex="0"`) : ''}><span class="k"><span>${g.label}</span></span><b>${ui.counted(`foot:${g.label}`, g.purse, { plain: true })} <i>${g.unit || ''}</i>${g.gain ? html` <i class="up ${g.gain.tone || ''}">${g.gain.text}</i>` : ''}</b></div>`;
            const share = g.share !== undefined ? g.share : g.max ? (100 * g.value) / g.max : 0;
            const meter = g.prev !== undefined ? raw(`<span class="meter ${esc(g.kind)}" data-gain="1" style="--share:${Math.max(0, Math.min(100, Math.round(share)))};--prev:${Math.max(0, Math.min(100, Math.round(g.prev)))}" role="img"${attr('aria-label', g.tip && g.tip.replace(/\n/g, ', '))}${attr('data-tip', g.tip)}></span>`) : ui.meter(g.kind, share, g.tip);
            return html`<div class="g1" data-key="${key}"><span class="k"><span>${g.label}</span><b>${g.text !== undefined ? g.text : html`${fmt.n(g.value)} <i>${g.unit || `/ ${fmt.n(g.max)}`}</i>`}</b></span>${meter}${g.gain ? html`<span class="gn"><i class="up ${g.gain.tone || ''}">${g.gain.text}</i></span>` : ''}</div>`;
        })}</div></div>`;

    ui.col = (n) => raw(`<span class="col" style="color:var(--col)">${fmt.n(n)} col</span>`);
    ui.badge = (text, o = {}) => raw(`<span class="badge${o.tone ? ' ' + o.tone : ''}"${attr('data-tip', o.tip)}>${esc(text)}</span>`);
    // Danger as five pips: filled up to the level the person believes; hollow and dashed when they do not know.
    ui.danger = (level, o = {}) => {
        const known = level !== null && level !== undefined;
        return raw(`<span class="danger${known ? '' : ' unknown'}"${o.tip === false ? '' : ` data-tip="${known ? `Danger level ${level}` : 'Danger not known'}" tabindex="0"`}>${Array.from({ length: 5 }, (_, i) => `<i class="${known && i < level ? 'on' : ''}"></i>`).join('')}</span>`);
    };
    ui.hint = (text) => raw(`<span class="hint" role="img" aria-label="more"${attr('data-tip', text)} tabindex="0">i</span>`);

    // ---- controls -------------------------------------------------------------------------------------------
    ui.btn = (act, args, label, o = {}) => raw(`<button type="button" class="btn${o.quiet === false ? '' : ' quiet'}${o.go ? ' go' : ''}${o.off ? ' off' : ''}${o.cls ? ' ' + o.cls : ''}" data-act="${esc(act)}" data-args='${esc(JSON.stringify(args || {}))}'${attr('data-tip', o.tip)}>${part(label)}</button>`);
    ui.primary = (act, args, label, o = {}) => ui.btn(act, args, label, { ...o, quiet: false });
    ui.link = (hash, label, o = {}) => raw(`<a href="${esc(hash)}" class="${o.btn ? 'btn' + (o.quiet === false ? '' : ' quiet') : ''}${o.go ? ' go' : ''}"${attr('data-tip', o.tip)}>${part(label)}</a>`);
    ui.setUi = (patch, label, o = {}) => raw(`<button type="button" class="btn quiet${o.cls ? ' ' + o.cls : ''}" data-ui='${esc(JSON.stringify(patch))}'>${part(label)}</button>`);

    // A verb as a compact tile: a glyph (or the pack's picture), its name, a short detail (six words at most), the cost chips at the right. The long
    // detail is the hover card (tip).
    ui.verb = (label, o = {}) => {
        const costs = o.cost === undefined || o.cost === null ? [] : [].concat(o.cost);
        const inner = `<span class="vg">${o.glyph ? part(ui.glyph(o.glyph)) : ''}${o.icon ? part(ui.icon(o.icon)) : ''}</span><span class="vt"><b class="vn">${esc(label)}</b>${o.detail ? `<small class="vd">${esc(o.detail)}</small>` : ''}</span><span class="vc">${costs.map((c) => part(typeof c === 'object' ? ui.badge(c.text, c) : ui.badge(c))).join('')}</span>`;
        const cls = `vtile${o.primary ? ' primary' : ''}${o.off ? ' off' : ''}${o.on ? ' on' : ''}${o.cls ? ' ' + o.cls : ''}`;
        if (o.act) return raw(`<button type="button" class="${cls}" data-act="${esc(o.act)}" data-args='${esc(JSON.stringify(o.args || {}))}'${attr('data-tip', o.tip)}>${inner}</button>`);
        if (o.set) return raw(`<button type="button" class="${cls}" data-ui='${esc(JSON.stringify(o.set))}'${attr('data-tip', o.tip)}>${inner}</button>`);
        if (o.hash) return raw(`<a class="${cls}" href="${esc(o.hash)}"${attr('data-tip', o.tip)}>${inner}</a>`);
        return raw(`<span class="${cls}"${attr('data-tip', o.tip)}>${inner}</span>`);
    };
    // LEGACY: there are no More tiles; every action is a visible button. A lane that still calls these gets no tile and a tray that is always open (every item visible), so
    // nothing is hidden behind a click while it moves its items into the screen itself.
    ui.moreTile = () => raw('');
    ui.moreTray = (key, items) => html`<div class="more-tray open" data-more-tray="${key}">${items.map((i) => ui.verb(i.label, { ...i, cls: 'sm' }))}</div>`;

    // An item as a picture. The chip says how many or how much; the rarity is the edge; the name is the hover card.
    ui.itemTile = (name, o = {}) => {
        const it = DD().items[name] || {};
        const rarity = o.rarity || rarityOf(name);
        // A thing the pack data holds no record of (the comfort food of the arrival) is a picture with a plain hint: o.icon and o.tip stand in for the record.
        if (!DD().items[name]) return raw(`<span class="itile${o.size ? ' ' + o.size : ''}" data-kind="item" data-rarity="${esc(rarity)}" data-tip="${esc(o.tip || name)}" tabindex="0">${part(ui.icon(o.icon))}</span>`);
        const chip = o.price != null ? ui.badge(`${fmt.n(o.price)}${o.priceUnit === undefined ? '' : o.priceUnit}`, { tone: 'col' }) : o.qty != null && o.qty !== 1 ? ui.badge(`×${o.qty}`) : o.badge ? ui.badge(o.badge, { tone: o.tone }) : '';
        const stat = o.stat ? ui.badge(o.stat, { tone: 'stat' }) : '';
        return raw(`<button type="button" class="itile${o.size ? ' ' + o.size : ''}${o.off ? ' off' : ''}" data-ref="item:${esc(name)}" data-kind="item" data-rarity="${esc(rarity)}" aria-label="${esc(name)}">${it.icon ? part(ui.icon(it.icon)) : `<span class="noic">${esc(name.charAt(0))}</span>`}${part(stat)}${part(chip)}</button>`);
    };
    // The one number that says what a thing is: attack for a weapon, durability for armour, what it heals. For an item tile's stat chip.
    ui.statOf = (name) => {
        const g = (X().gear || {})[name], r = (X().remedies || {})[name];
        return g && g.power ? `A ${g.power}` : g && g.covers ? `D ${Math.max(...Object.values(g.covers)) / 10}` : g && g.integrity ? `${g.integrity}` : r && r.heals ? `+${r.heals}` : '';
    };
    // A creature as a picture, like an item: the name is the hover card, the chip a count.
    ui.foeTile = (kind, o = {}) => {
        const f = DD().foes[kind] || {};
        return raw(`<button type="button" class="itile foe${o.size ? ' ' + o.size : ''}" data-ref="foe:${esc(kind)}" data-kind="monster" aria-label="${esc(f.name || kind)}">${f.icon ? part(ui.icon(f.icon)) : `<span class="noic">?</span>`}${o.badge ? part(ui.badge(o.badge, { tone: o.tone })) : ''}</button>`);
    };
    ui.personChip = (id, o = {}) => {
        const r = know.player(id), word = o.word ?? '';
        return raw(`<button type="button" class="pchip" data-ref="player:${esc(id)}" data-kind="player" data-tier="0"${r.gone ? ' data-gone="1"' : ''}><i class="tdot"></i><span class="pn">${esc(o.name || r.title)}</span>${word ? `<small>${esc(word)}</small>` : ''}</button>`);
    };
    ui.stepper = (key, value, o = {}) => {
        const { min = 1, max = 6, unit = '', tip } = o;
        const step = (to) => esc(JSON.stringify({ [key]: to }));
        return raw(`<span class="stepper"${attr('data-tip', tip)}><button type="button" class="step" data-key="step-${esc(key)}-less" data-ui='${step(Math.max(min, value - 1))}'${value <= min ? ' disabled' : ''} aria-label="less">${part(ui.glyph('minus'))}</button><b>${value}${unit ? `<small>${esc(unit)}</small>` : ''}</b><button type="button" class="step" data-key="step-${esc(key)}-more" data-ui='${step(Math.min(max, value + 1))}'${value >= max ? ' disabled' : ''} aria-label="more">${part(ui.glyph('plus'))}</button></span>`);
    };
    ui.value = (key, fallback, min, max) => Math.max(min, Math.min(max, Number.isFinite(ui.state[key]) ? ui.state[key] : fallback));

    // A bordered module with a head line (a glyph, a name, a chip at the right).
    ui.card = (o, body) => html`<article class="card${o.cls ? ' ' + o.cls : ''}"${o.kind ? raw(` data-kind="${esc(o.kind)}"`) : ''}${o.tip ? raw(` data-tip="${esc(o.tip)}"`) : ''}><header class="chead">${o.glyph ? ui.glyph(o.glyph) : ''}<span class="cname">${o.head}</span>${o.aside ? html`<span class="caside">${o.aside}</span>` : ''}</header>${body}</article>`;

    // Places as a graph: the dots are buttons or links laid over an SVG of the edges, so a node has a hover card, a click and a focus ring of its own.
    ui.graph = ({ nodes, edges = [], height = 360, cls = '', label = 'Places and the ways between them' }) => {
        const at = new Map(nodes.map((n) => [n.id, n]));
        const lines = edges.filter((e) => at.has(e.a) && at.has(e.b)).map((e) => ({ ...e, A: at.get(e.a), B: at.get(e.b) }));
        const svg = `<svg class="gedges" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">${lines.map((e) => `<line class="gedge${e.dashed ? ' dashed' : ''}${e.go ? ' go' : ''}" x1="${e.A.x}" y1="${e.A.y}" x2="${e.B.x}" y2="${e.B.y}"/>`).join('')}</svg>`;
        const edgeLabels = lines.filter((e) => e.label).map((e) => `<span class="gelabel" style="left:${(e.A.x + e.B.x) / 2}%;top:${(e.A.y + e.B.y) / 2}%">${esc(e.label)}</span>`).join('');
        const dot = (n) => {
            const head = `class="gnode ${n.state || 'stood'}${n.go ? ' go' : ''}${n.cls ? ' ' + n.cls : ''}" style="left:${n.x}%;top:${n.y}%"${attr('data-ref', n.ref)}${attr('data-hover', n.hover)}${attr('data-kind', n.ref || n.hover ? 'place' : null)}${attr('data-tip', n.tip)}`;
            const inner = `<i class="gdot"></i><span class="gname">${esc(n.label)}</span>${n.sub ? `<span class="gsub">${part(n.sub)}</span>` : ''}`;
            if (n.act) return `<button type="button" ${head} data-act="${esc(n.act)}" data-args='${esc(JSON.stringify(n.args || {}))}'>${inner}</button>`;
            if (n.set) return `<button type="button" ${head} data-ui='${esc(JSON.stringify(n.set))}'>${inner}</button>`;
            if (n.hash) return `<a ${head} href="${esc(n.hash)}">${inner}</a>`;
            return n.ref ? `<button type="button" ${head}>${inner}</button>` : `<span ${head} tabindex="0">${inner}</span>`;
        };
        return raw(`<div class="graph${cls ? ' ' + cls : ''}" style="--h:${height}px" role="group" aria-label="${esc(label)}">${svg}${edgeLabels}${nodes.map(dot).join('')}</div>`);
    };

    // A table for tabular things (people, ways, goods): hairline rules between data rows, a quiet small head. head is an array of labels (or null),
    // rows an array of arrays of cells (text or helper results; a row may be {cells, cls, tip}), o.align a string of l/r per column ('lrr'), o.cls extra classes.
    ui.table = (head, rows, o = {}) => {
        const al = (i) => (o.align && o.align[i] === 'r' ? ' class="r"' : '');
        return html`<table class="tbl${o.cls ? ' ' + o.cls : ''}">${head ? html`<thead><tr>${head.map((h, i) => html`<th${raw(al(i))}>${h}</th>`)}</tr></thead>` : ''}<tbody>${rows.map((r) => { const cells = Array.isArray(r) ? r : r.cells; return html`<tr${r.pi !== undefined ? raw(` data-pi="${r.pi}"`) : ''}${r.cls ? raw(` class="${esc(r.cls)}"`) : ''}${r.tip ? raw(` data-tip="${esc(r.tip)}"`) : ''}>${cells.map((c, i) => html`<td${raw(al(i))}>${c}</td>`)}</tr>`; })}</tbody></table>`;
    };
    // A labelled bar with its figure: 'Stamina ▬▬▬ 105 / 105'. kind is a meter kind (hp, stamina, nerve, xp, fatigue, stress); text is the figure shown.
    ui.bar = (label, value, max, kind, o = {}) => html`<div class="bar"><span class="bk">${label}</span>${ui.meter(kind, max ? (100 * value) / max : 0, o.tip)}<b class="bv">${o.text ?? `${value} / ${max}`}</b></div>`;

    // Names in a sentence become mentions. The index lists every place, thing, creature and person this person could have the name of; the longest name
    // wins ('Milk Coffee' before 'Coffee'), a person's or thing's name must match its case, a creature may be lower case ('the frenzy boar').
    ui.mentionIndex = () => {
        const d = DD(), seen = new Map(), add = (name, kind, id) => { if (name && name.length > 2 && !seen.has(name)) seen.set(name, [kind, id]); };
        Object.entries(d.names).forEach(([id, n]) => add(n, 'place', Number(id)));
        Object.values(d.places).forEach((p) => add(p.name, 'place', p.id));
        (d.gates || []).forEach((g) => add(g.name, 'place', g.id));
        Object.keys(d.items).forEach((n) => add(n, 'item', n));
        Object.entries(d.foes).forEach(([k, f]) => add(f.name, 'foe', k));
        Object.entries(d.peopleNames).forEach(([id, n]) => add(n, 'player', Number(id)));
        Object.entries(((G.peopleData || {}).names) || {}).forEach(([id, n]) => add(n, 'player', Number(id)));
        const rel = (S().people && S().people.rel) || {};
        Object.values(rel).forEach((r) => add(r.name, 'player', r.id));
        add(d.me.name, 'player', d.me.id);
        const names = [...seen.keys()].sort((a, b) => b.length - a.length);
        const lowerFoes = new Map(Object.entries(d.foes).map(([k, f]) => [f.name.toLowerCase(), k]));
        const re = new RegExp(`(?<![\\w'’])(${names.map((n) => n.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|')})(?![\\w])`, 'gi');
        return { re, seen, lowerFoes };
    };
    ui.mentions = (text, index) => {
        const ix = index || ui.mentionIndex(), out = [];
        let last = 0;
        String(text).replace(ix.re, (m, _g, at) => {
            const hit = ix.seen.get(m), foe = ix.lowerFoes.get(m.toLowerCase());
            const entity = hit || (foe ? ['foe', foe] : null);
            if (!entity) return m;
            out.push(esc(text.slice(last, at)));
            const [kind, id] = entity;
            out.push(part(kind === 'place' ? ui.place(id) : kind === 'item' ? ui.item(id, { noIcon: true }) : kind === 'foe' ? ui.foe(id, { label: m, noIcon: true }) : ui.person(id)));
            last = at + m.length;
            return m;
        });
        out.push(esc(String(text).slice(last)));
        return raw(out.join(''));
    };

    // ---- NOTHING SCROLLS AND NOTHING IS PAGED. The page is locked to the window (app.css), so a list, a table or a log shows the items that FIT, and when there are more it
    // offers one visible button, 'All 34 people' (or 'The whole day'), that opens a MODAL showing every item at once in as many columns as the window needs: no page numbers, no
    // counters, no scrolling. Each helper draws ALL its items and ui.fit() (after every draw, on resize, when a modal opens) hides what does not fit, in the same task, so the
    // reader never sees the long version. A region is bounded when it is a flex item with min-height: 0 (class .fill). The modal draws the same items with the same render.
    //   ui.pager(items, {key, render, cls, bodyCls, grid, noun, all, title, open})   render(item, i) returns one item's markup; noun ('people') makes the button 'All 34 people';
    //                                                  all overrides the label; title heads the modal; open: 'kind:id' opens that sheet instead (the fight's 'All rounds').
    //   ui.pagedTable(head, rows, {key, align, cls, noun, all, title})   the same for ui.table: the modal is the table in columns, the head over each.
    //   ui.tail(items, {key, render, noun, all, title, open})   the NEWEST items that fit (a log); the button opens the whole of it, oldest first.
    //   ui.fold(n, {id, title, render})                'and n more' that opens a sheet holding render() (legacy; prefer the three above).
    //   ui.tabs(tabs, key)                             categories: tabs = [{id, label, count?}]; the choice is ui.state['tab:' + key] (ui.tab(key, first)).
    //   Density steps down by itself at window heights under 860 and 760 px through the custom properties --pad-y, --nav-h, --tile-h, --banner-h, --doll (app.css).
    ui.folds = ui.folds || {};
    ui.alls = ui.alls || {};
    ui.inModal = false;
    const allId = (key) => `all:${key}`;
    const noun = (o, n) => o.all || `All ${n}${o.noun ? ' ' + o.noun : ''}`;
    const GRID = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z"/></svg>';
    const allBar = (o, n) => raw(`<div class="allbar" hidden><button type="button" class="btn allbtn" data-key="all-${esc(o.key)}" data-ref="${esc(o.open || 'fold:' + allId(o.key))}" data-label="${esc(noun(o, n))}">${GRID}${esc(noun(o, n))}</button></div>`);
    ui.pager = (items, o) => {
        ui.alls[allId(o.key)] = { kind: 'list', items, o, title: o.title || o.noun || 'Everything', colW: o.colW || 260 };
        if (ui.inModal) return html`<div class="allcol">${items.map((it, i) => o.render(it, i))}</div>`;
        return html`<div class="pager fill${o.cls ? ' ' + o.cls : ''}" data-pager="${o.key}"><div class="pbody${o.grid ? ' grid' : ''}${o.bodyCls ? ' ' + o.bodyCls : ''}" data-fit="page">${items.map((it, i) => html`<div class="pitem" data-pi="${i}">${o.render(it, i)}</div>`)}</div>${allBar(o, items.length)}</div>`;
    };
    ui.pagedTable = (head, rows, o) => {
        const list = rows.map((r) => (Array.isArray(r) ? { cells: r } : r));
        ui.alls[allId(o.key)] = { kind: 'table', head, rows: list, o, title: o.title || o.noun || 'Everything', colW: o.colW || Math.max(300, (head ? head.length : (list[0] ? list[0].cells.length : 2)) * 88) };
        if (ui.inModal) return ui.table(head, list, o);
        return html`<div class="pager fill table${o.cls ? ' ' + o.cls : ''}" data-pager="${o.key}"><div class="pbody" data-fit="page">${ui.table(head, list.map((r, i) => ({ ...r, pi: i })), o)}</div>${allBar(o, list.length)}</div>`;
    };
    ui.tail = (items, o) => {
        ui.alls[allId(o.key)] = { kind: 'list', items, o: { ...o, render: (it, i) => o.render(it, i, items) }, title: o.title || o.noun || 'Everything', colW: o.colW || 280 };
        const tag = o.tag === 'ol' ? 'ol' : 'div';
        return raw(`<div class="tail fill" data-fit-key="${esc(o.key)}"><${tag} class="tailbody ${esc(o.bodyCls || '')}" data-fit="tail">${items.map((it, i, arr) => part(o.render(it, i, arr))).join('')}</${tag}>${part(allBar(o, items.length))}</div>`);
    };
    ui.fold = (n, o) => { ui.folds[o.id] = o; return raw(`<button type="button" class="more-row" data-ref="fold:${esc(o.id)}">and ${n} more</button>`); };
    ui.tab = (key, first) => ui.state[`tab:${key}`] || first;
    ui.tabs = (tabs, key) => { const on = ui.tab(key, tabs[0] && tabs[0].id); return html`<nav class="cats" aria-label="Categories">${tabs.map((t) => html`<button type="button" class="${t.id === on ? 'on' : ''}" data-key="tab-${key}-${t.id}" data-ui='${JSON.stringify({ [`tab:${key}`]: t.id })}'>${t.label}${t.count != null ? html` <small>${t.count}</small>` : ''}</button>`)}</nav>`; };

    // Show the items that fit; if some do not, show the button that opens all of them. The button takes its room before the items are counted, or it would push
    // the last line out of its region once it appeared.
    function fitPage(root) {
        const body = root.querySelector(':scope > .pbody'), bar = root.querySelector(':scope > .allbar');
        if (!body) return;
        const items = Array.from(body.querySelectorAll('[data-pi]'));
        if (bar) bar.hidden = true;
        items.forEach((i) => { i.hidden = false; });
        if (!items.length || (body.clientHeight <= 0 && !parseFloat(getComputedStyle(body).maxHeight))) return;
        const capOf = () => Math.max(body.clientHeight, parseFloat(getComputedStyle(body).maxHeight) || 0) || body.clientHeight;
        root.dataset.hidden = '0';
        if (body.scrollHeight <= capOf() + 0.5) return;
        if (bar) bar.hidden = false;
        const cap = capOf();
        items.forEach((i) => { i.hidden = true; });
        let shown = 0;
        while (shown < items.length) { items[shown].hidden = false; if (shown > 0 && body.scrollHeight > cap + 0.5) { items[shown].hidden = true; break; } shown++; }
        root.dataset.hidden = String(items.length - shown);
        if (bar) bar.hidden = shown >= items.length;
    }
    function fitTail(root) {
        const body = root.querySelector(':scope > .tailbody'), bar = root.querySelector(':scope > .allbar');
        if (!body) return;
        const kids = Array.from(body.children);
        kids.forEach((k) => { k.hidden = false; });
        if (bar) bar.hidden = true;
        let hidden = 0;
        if (body.scrollHeight > body.clientHeight + 0.5) {
            if (bar) bar.hidden = false;
            while (hidden < kids.length - 1 && body.scrollHeight > body.clientHeight + 0.5) { kids[hidden].hidden = true; hidden++; }
        }
        root.dataset.hidden = String(hidden);
        if (bar) bar.hidden = hidden === 0;
    }
    ui.fit = (scope) => {
        const where = scope || document;
        where.querySelectorAll('[data-pager]').forEach(fitPage);
        where.querySelectorAll('.tail[data-fit-key]').forEach(fitTail);
        where.querySelectorAll('.modal[data-all]').forEach(fitAll);
    };
    // The modal of everything: the items in the fewest columns that let them all be seen at once. `find` narrows them (the box is there when the list is long).
    const plain = (markup) => String(markup).replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').toLowerCase();
    function allMarkup(entry, items, cols) {
        const per = Math.max(1, Math.ceil(items.length / cols)), chunks = Array.from({ length: Math.ceil(items.length / per) }, (_, i) => items.slice(i * per, (i + 1) * per));
        if (entry.kind === 'table') return `<div class="allcols" style="--n:${chunks.length || 1}">${chunks.map((ch) => `<div class="allcol">${String(ui.table(entry.head, ch, { ...entry.o, pi: undefined }))}</div>`).join('')}</div>`;
        return `<div class="allcols" style="--n:${chunks.length || 1}">${chunks.map((ch, c) => `<div class="allcol ${esc(entry.o.bodyCls || '')}">${ch.map((it, i) => String(entry.o.render(it, c * per + i))).join('')}</div>`).join('')}</div>`;
    }
    function fitAll(modal) {
        const entry = ui.alls[modal.dataset.all]; if (!entry) return;
        const body = modal.querySelector('.allbody'), input = modal.querySelector('.allfind input');
        const q = input ? input.value.trim().toLowerCase() : '';
        const source = entry.kind === 'table' ? entry.rows : entry.items;
        const text = (it) => plain(entry.kind === 'table' ? it.cells.map((c) => String(c)).join(' ') : entry.o.render(it, 0));
        const items = q ? source.filter((it) => text(it).includes(q)) : source;
        const maxCols = Math.max(1, Math.min(6, Math.floor(body.clientWidth / entry.colW) || 1));
        ui.inModal = true;
        try {
            for (let cols = 1; cols <= maxCols; cols++) {
                body.innerHTML = allMarkup(entry, items, cols);
                if (body.scrollHeight <= body.clientHeight + 1) break;
            }
        } finally { ui.inModal = false; }
        if (!items.length) body.innerHTML = '<p class="unheard">Nothing matches.</p>';
    }
    // While the window is resized, or the columns change at a route change, nothing animates: html.resizing turns every transition and animation off (app.css), and comes off
    // 200 ms after the last resize. The shell has no CSS transition on a layout property at all; this is the guard for the rest.
    let calmTimer = 0;
    ui.calm = (ms) => { document.documentElement.classList.add('resizing'); clearTimeout(calmTimer); calmTimer = setTimeout(() => document.documentElement.classList.remove('resizing'), ms || 200); };
    window.addEventListener('resize', () => { ui.calm(200); ui.fit(); });
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(() => ui.fit());
    document.addEventListener('input', (e) => { const m = e.target.closest && e.target.closest('.modal[data-all]'); if (m && e.target.matches('.allfind input')) fitAll(m); });

    // ---- SIDE PANELS: what a view puts in the sidebars of a 'focus' layout (see router.js). Both helpers fill the column and keep to it: the body is bounded, so put a ui.pager,
    // ui.tail or a short stack of ui.bar rows in it. ui.sidePanel(title, body, {cls, tabs}); ui.sideTabs([{id, label, body}], key, {title}) is a panel whose header has tabs.
    ui.sidePanel = (title, body, o = {}) => html`<section class="sidepanel${o.cls ? ' ' + o.cls : ''}"><header class="shead">${title ? html`<h2>${title}</h2>` : ''}${o.tabs || ''}</header><div class="sbody">${body}</div></section>`;
    ui.sideTabs = (tabs, key, o = {}) => {
        const on = ui.tab(key, tabs[0].id), cur = tabs.find((t) => t.id === on) || tabs[0];
        const head = html`<nav class="stabs" aria-label="Panel">${tabs.map((t) => html`<button type="button" class="${t.id === cur.id ? 'on' : ''}" data-key="stab-${key}-${t.id}" data-ui='${JSON.stringify({ [`tab:${key}`]: t.id })}'>${t.label}</button>`)}</nav>`;
        return ui.sidePanel(o.title || '', cur.body, { tabs: head, cls: o.cls });
    };

    // ---- layout pieces --------------------------------------------------------------------------------------
    ui.section = (title, body, o = {}) => html`<section class="section${o.cls ? ' ' + o.cls : ''}"><h2>${title}${o.aside ? html` <span class="aside">${o.aside}</span>` : ''}</h2>${body}${o.more ? html`<a class="more" href="${o.moreHref || '#'}">${o.more}</a>` : ''}</section>`;
    ui.row = (left, right, o = {}) => html`<div class="row${o.cls ? ' ' + o.cls : ''}"><span>${left}</span>${right == null ? '' : html`<span class="${o.rightCls || 'detail'}">${right}</span>`}</div>`;
    ui.stack = (title, note, below) => html`<div class="stack"><div class="top"><span>${title}</span><span class="detail">${note}</span></div>${below ? html`<div class="sub">${below}</div>` : ''}</div>`;
    ui.now = (say, detail, answers) => html`<div class="now"><div class="say">${say}</div>${detail ? html`<div class="detail">${detail}</div>` : ''}${answers ? html`<div class="answers">${answers}</div>` : ''}</div>`;
    ui.kind = (text) => html`<p class="kind">${text}</p>`;
    ui.facts = (list) => html`<ul class="facts">${list.map(([k, v, c]) => html`<li><div class="k">${k}</div><div class="v ${c || ''}">${v}</div></li>`)}</ul>`;
    ui.when = (s) => html`<div class="when"><span>${fmt.stamp(s.t)}</span><span>${(G.data.places[s.loc] || {}).weather || ''}</span></div>`;
    ui.stub = (id, title, decides, mock) => html`<div class="when"><span>Not built yet</span><span>screen ${id}</span></div><h1 class="display" style="margin-top:var(--s2)">${title}</h1>
        <div class="now"><div class="say">This screen is not built in the prototype yet.</div><div class="detail">${decides ? decides + ' ' : ''}Nothing you do here is lost: the rest of the game still works around it.</div>
        <div class="answers">${ui.link('#/here', 'Back to the place', { btn: true })}${mock ? html`<a class="btn quiet" href="${mock}.html">See the static mock</a>` : ''}</div></div>`;

    // ---- morph: draw the new markup INTO the old page instead of replacing it. A node that is still there keeps its scroll position, its focus, its hover, its running
    // animation, its loaded picture and whatever the reader selected; only what differs is changed. Elements are matched by KEY among their siblings: data-key if a view gives
    // one, else the id, else what makes a control that control (its act and arguments, its ref, its ui patch, its link); everything else is matched by place and tag. A view
    // gives a data-key to anything that can move within its parent (a list of rows, the entries of the log) and never reuses one in the same parent.
    const keyOfNode = (n) => {
        if (n.nodeType !== 1) return null;
        const d = n.dataset;
        return d.key || n.id || (d.act && `a:${d.act}${d.args || ''}`) || (d.ref && `r:${d.ref}`) || (d.ui && `u:${d.ui}`) || (n.tagName === 'A' && n.getAttribute('href') ? `h:${n.getAttribute('href')}` : null);
    };
    ui.keyOf = keyOfNode;
    const KEEP_ATTRS = new Set(['data-shell']);          // set by the shell after a draw, not by a view
    const TRANSIENT = new Set(['enter', 'fresh']);        // entrance classes: they come off when their animation ends (below), not when the next draw lacks them
    const BOOLEAN_PROPS = { value: 'value', checked: 'checked', selected: 'selected' };
    function syncAttrs(old, nu) {
        for (const a of Array.from(nu.attributes)) {
            if (a.name === 'class') {
                const keep = Array.from(old.classList).filter((c) => TRANSIENT.has(c) && !nu.classList.contains(c));
                const want = [...nu.classList, ...keep].join(' ');
                if (old.getAttribute('class') !== want) old.setAttribute('class', want);
            } else if (old.getAttribute(a.name) !== a.value) {
                old.setAttribute(a.name, a.value);
                if (BOOLEAN_PROPS[a.name] && a.name in old) old[BOOLEAN_PROPS[a.name]] = a.name === 'value' ? a.value : true;
            }
        }
        for (const a of Array.from(old.attributes)) if (!nu.hasAttribute(a.name) && !KEEP_ATTRS.has(a.name)) { old.removeAttribute(a.name); if (a.name === 'checked' && 'checked' in old) old.checked = false; }
    }
    const compatible = (a, b) => a.nodeType === b.nodeType && a.nodeName === b.nodeName;
    function morphNode(old, nu) {
        if (old.nodeType !== 1) { if (old.nodeValue !== nu.nodeValue) old.nodeValue = nu.nodeValue; return; }
        syncAttrs(old, nu);
        if (!old.isEqualNode(nu)) morphChildren(old, nu);
    }
    function morphChildren(oldP, newP) {
        const olds = Array.from(oldP.childNodes), keyed = new Map(), used = new Set();
        olds.forEach((n) => { const k = keyOfNode(n); if (k) { if (!keyed.has(k)) keyed.set(k, []); keyed.get(k).push(n); } });
        let ref = oldP.firstChild;
        for (const nu of Array.from(newP.childNodes)) {
            while (ref && used.has(ref)) ref = ref.nextSibling;
            const k = keyOfNode(nu);
            let match = null;
            if (k) { const list = keyed.get(k); match = (list && list.find((n) => !used.has(n))) || null; }
            else if (ref && !keyOfNode(ref) && compatible(ref, nu)) match = ref;
            if (match) {
                used.add(match);
                if (match !== ref) oldP.insertBefore(match, ref); else ref = ref.nextSibling;
                if (compatible(match, nu)) morphNode(match, nu); else { oldP.replaceChild(nu, match); used.add(nu); }
            } else { oldP.insertBefore(nu, ref); used.add(nu); }
        }
        olds.forEach((n) => { if (!used.has(n) && n.parentNode === oldP) oldP.removeChild(n); });
    }
    // Draw markup into a live element. The focused control, if it is replaced, is found again by its key.
    ui.morph = (parent, markup) => {
        const was = document.activeElement, inside = was && parent.contains(was) && was !== parent, wantKey = inside ? keyOfNode(was) : null;
        const tpl = document.createElement('template');
        tpl.innerHTML = String(markup);
        morphChildren(parent, tpl.content);
        if (inside && !was.isConnected && wantKey) {
            const again = Array.from(parent.querySelectorAll('*')).find((n) => keyOfNode(n) === wantKey);
            if (again && again.focus) again.focus({ preventScroll: true });
        }
    };
    // An entrance class has done its work when its animation ends.
    document.addEventListener('animationend', (e) => { const el = e.target; if (el.classList) TRANSIENT.forEach((c) => { if (el.classList.contains(c)) el.classList.remove(c); }); });

    // ---- clicks ---------------------------------------------------------------------------------------------
    document.addEventListener('click', (e) => {
        const el = e.target.closest && e.target.closest('[data-act],[data-ui],[data-open],[data-ref]');
        if (!el) { if (e.target.classList && e.target.classList.contains('modal-layer')) closeTop(); return; }
        const inSheet = !!el.closest('.modal');
        if (el.dataset.act) { e.preventDefault(); closeTip(); closeSheets(); ui.state.aimOpen = false; ui.state.logDay = null; G.act(el.dataset.act, el.dataset.args ? JSON.parse(el.dataset.args) : {}); }
        else if (el.dataset.ui) { e.preventDefault(); Object.assign(ui.state, JSON.parse(el.dataset.ui)); G.render(); }
        else if (el.dataset.open === 'search') { e.preventDefault(); ui.openSearch(); }
        else if (el.dataset.open === 'menu') { e.preventDefault(); if (G.menu) G.menu.toggle(el); }
        else if (el.dataset.ref) { e.preventDefault(); openSheet(el.dataset.ref, el); }
        else if (inSheet) closeSheets();
    });
    // A link inside a sheet leaves it, even to the screen already open (no hashchange then).
    document.addEventListener('click', (e) => { const a = e.target.closest && e.target.closest('.modal a[href^="#/"]'); if (a && !a.dataset.ref) closeSheets(); });

    // ---- hover cards: the report's `.tip` card and its placement (crates/worldlab/src/report/app.js, openTip). A card is one level deep: what it
    //      lists is words, never another mention. A name that shows its own title gets the facts alone; a tile or node, with no words on it,
    //      gets the kind line and the title above them. A plain data-tip="Title\nline" is the short hint and wins over the record. ----------------
    const HOVER_DELAY = 120;
    let tipEl = null, tipTarget = null, hoverTimer = 0;
    function closeTip() { clearTimeout(hoverTimer); hoverTimer = 0; if (tipEl) { tipEl.remove(); tipEl = null; } if (tipTarget) { tipTarget.removeAttribute('aria-describedby'); tipTarget = null; } }
    ui.closeTip = closeTip;
    // After a draw, an open card stays if the thing it points at is still on the page; it goes if the thing is gone.
    ui.closeTipIfGone = () => { if (tipTarget && !tipTarget.isConnected) closeTip(); };
    const tipLine = (cls, text) => { const p = document.createElement('p'); p.className = cls; p.textContent = text; return p; };
    function openTip(target, pointer) {
        const plain = target.getAttribute('data-tip');
        const spec = target.dataset.ref || target.dataset.hover;
        const rec = !plain && spec ? recordOf(spec) : null;
        if (!plain && !rec) return;
        if (!target.getClientRects().length) return;
        closeTip();
        const el = document.createElement('div');
        el.className = 'tip'; el.id = 'tip-0'; el.setAttribute('role', 'tooltip');
        if (rec) {
            el.dataset.kind = rec.kind;
            if (rec.rarity) el.dataset.rarity = rec.rarity;
            const named = target.textContent.trim() === rec.title;
            if (!named) { if (rec.eyebrow) el.append(tipLine('tip-kind', rec.eyebrow)); el.append(tipLine('tip-title', rec.title)); }
            rec.tip.forEach((l) => el.append(tipLine('tip-text', l)));
        } else {
            if (target.dataset.kind) el.dataset.kind = target.dataset.kind;
            if (target.dataset.rarity) el.dataset.rarity = target.dataset.rarity;
            const lines = plain.split('\n').filter((l) => l.trim().length);
            lines.forEach((l, i) => el.append(tipLine(i === 0 && lines.length > 1 ? 'tip-title' : 'tip-text', l)));
        }
        document.getElementById('tips').append(el);
        tipEl = el; tipTarget = target; target.setAttribute('aria-describedby', el.id);
        const rects = Array.from(target.getClientRects());
        const anchor = rects.find((r) => pointer && r.left <= pointer.clientX && pointer.clientX <= r.right && r.top <= pointer.clientY && pointer.clientY <= r.bottom) || rects[0];
        const box = el.getBoundingClientRect(); const edge = 8;
        const wide = document.documentElement.clientWidth - edge;
        const below = anchor.bottom + edge;
        const fits = below + box.height <= document.documentElement.clientHeight - edge;
        const top = fits ? below : Math.max(edge, anchor.top - box.height - edge);
        el.dataset.side = fits ? 'below' : 'above';
        const left = Math.min(Math.max(edge, anchor.left + anchor.width / 2 - box.width / 2), wide - box.width);
        el.style.transform = `translate(${left}px, ${top}px)`;
    }
    const TIPPED = '[data-tip],[data-ref],[data-hover]';
    document.addEventListener('pointerover', (e) => {
        if (e.pointerType === 'touch') return;
        const t = e.target.closest && e.target.closest(TIPPED);
        if (t === tipTarget) return;
        closeTip();
        if (t) { const pointer = { clientX: e.clientX, clientY: e.clientY }; hoverTimer = setTimeout(() => openTip(t, pointer), HOVER_DELAY); }
    });
    document.addEventListener('pointerout', (e) => { if (!e.relatedTarget || !(e.relatedTarget.closest && e.relatedTarget.closest(TIPPED))) closeTip(); });
    document.addEventListener('focusin', (e) => { const t = e.target.closest && e.target.closest(TIPPED); if (t) openTip(t, null); });
    document.addEventListener('focusout', closeTip);
    // The shell scrolls the day log to its latest entry on every draw (it marks the position it set in data-shell); that is not the reader moving the
    // page, so it leaves an open card alone.
    document.addEventListener('scroll', (e) => { const t = e.target; if (t && t.dataset && t.dataset.shell !== undefined && Number(t.dataset.shell) === t.scrollTop) return; closeTip(); }, { capture: true, passive: true });

    // ---- sheets: 'what you know' of a person, thing, place or creature, as the report's stacked dialog (.modal-layer > .modal). Opening one from
    //      inside another stacks it a step down and to the right; Esc or a click outside closes the top one; opening one already open returns to it. ----
    const stack = [];
    const CLOSE = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"/></svg>';
    function sheetHtml(rec, id) {
        const sh = rec.sheet();
        const sections = (sh.sections || []).slice(0, 2);
        const banner = rec.know === 'place' ? part(ui.banner(rec.id, '', { cls: 'in-sheet' })) : '';
        return `${banner}<header class="modal-head">${rec.icon ? part(ui.icon(rec.icon)) : ''}<div class="modal-title"><p class="label kind">${esc(sh.eyebrow || '')}</p><h2 id="modal-title-${stack.length}" class="title">${esc(rec.title)}</h2></div><button class="icon-button modal-close" type="button" aria-label="Close" title="Close (Esc)">${CLOSE}</button></header>
            <div class="modal-body"><div class="sheet">${sh.lede ? `<p class="lede">${esc(sh.lede)}</p>` : ''}${sh.facts && sh.facts.length ? part(ui.facts(sh.facts)) : ''}${sections.map((x) => (x.title ? part(ui.section(x.title, x.body)) : `<section class="section fill">${part(x.body)}</section>`)).join('')}${sh.actions ? `<div class="answers">${part(sh.actions)}</div>` : ''}</div></div>`;
    }
    function openSheet(spec, opener) {
        const rec = recordOf(spec);
        if (!rec) return false;
        closeTip();
        const at = stack.findIndex((x) => x.spec === spec);
        if (at >= 0) { while (stack.length > at + 1) closeTop(); focusTop(); return true; }
        const layer = document.createElement('div');
        layer.className = 'modal-layer';
        if (document.getElementById('app') && document.getElementById('app').classList.contains('ported')) layer.classList.add('ported'); // the folio's component styles reach into its windows
        layer.style.setProperty('--depth', String(Math.min(stack.length, 6)));
        const dialog = document.createElement('section');
        dialog.className = 'modal'; dialog.setAttribute('role', 'dialog'); dialog.setAttribute('aria-modal', 'true'); dialog.tabIndex = -1;
        dialog.dataset.kind = rec.kind; dialog.dataset.size = 'narrow';
        if (rec.rarity) dialog.dataset.rarity = rec.rarity;
        if (rec.gone) dialog.dataset.gone = '1';
        dialog.setAttribute('aria-labelledby', `modal-title-${stack.length}`);
        if (rec.all) {
            // The modal of everything: sized to the window, every item at once (fitAll chooses the columns), a find box when the list is long.
            const entry = ui.alls[rec.id], n = entry.kind === 'table' ? entry.rows.length : entry.items.length;
            dialog.dataset.size = 'all'; dialog.dataset.all = rec.id;
            dialog.innerHTML = `<header class="modal-head"><div class="modal-title"><h2 id="modal-title-${stack.length}" class="title">${esc(rec.title)}</h2></div>${n > 20 ? '<label class="allfind"><input type="search" placeholder="Find" aria-label="Find in this list" autocomplete="off"></label>' : ''}<button class="icon-button modal-close" type="button" aria-label="Close" title="Close (Esc)">${CLOSE}</button></header><div class="modal-body"><div class="allbody"></div></div>`;
        } else dialog.innerHTML = sheetHtml(rec, spec);
        layer.append(dialog);
        if (stack.length) stack[stack.length - 1].layer.inert = true;
        stack.push({ spec, layer, opener: opener || null });
        document.body.append(layer);
        for (const id of ['runfoot', 'app']) { const page = document.getElementById(id); if (page) page.inert = true; }
        document.documentElement.dataset.modal = '';
        ui.fit(layer);
        focusTop();
        return true;
    }
    function focusTop() { const top = stack[stack.length - 1]; if (top) top.layer.querySelector('.modal').focus({ preventScroll: true }); }
    function retire(layer) {
        layer.inert = true; layer.classList.add('closing');
        let done = false;
        const finish = () => { if (!done) { done = true; layer.remove(); } };
        layer.addEventListener('animationend', (ev) => { if (ev.target === layer) finish(); });
        setTimeout(finish, 400);
    }
    function closeTop() {
        closeTip();
        const top = stack.pop();
        if (!top) return;
        if (top.layer.contains(document.activeElement)) document.activeElement.blur(); // so the layer's removal, 400 ms on, moves no focus (and closes no card)
        retire(top.layer);
        const below = stack[stack.length - 1];
        if (below) below.layer.inert = false;
        else { for (const id of ['runfoot', 'app']) { const page = document.getElementById(id); if (page) page.inert = false; } delete document.documentElement.dataset.modal; }
        if (top.opener && top.opener.isConnected) top.opener.focus({ preventScroll: true }); else focusTop();
    }
    function closeSheets() { while (stack.length) closeTop(); }
    G.sheet = (kind, id) => openSheet(`${kind}:${id}`, document.activeElement);
    ui.closeSheets = closeSheets;
    ui.sheetsOpen = () => stack.length;
    window.addEventListener('hashchange', closeSheets);
    document.addEventListener('click', (e) => { if (e.target.closest && e.target.closest('.modal-close')) closeTop(); });
    document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && stack.length) { e.preventDefault(); closeTop(); } });

    // ---- the find box: only what this person knows. A small substring search over names the screens have shown
    //      (the report's own search is a MiniSearch index built from its TypeScript vendor source; it is not
    //      reused because it needs that build step). ----------------------------------------------------------------
    G.search = G.search || {};
    G.search.index = () => {
        const s = G.state, d = G.data, out = [];
        const stood = new Set([...(s.stood || [])]);
        Object.values(d.places).forEach((p) => { if (stood.has(p.id)) out.push({ kind: 'place', name: p.name, note: p.lede, hash: p.id === s.loc ? '#/here' : '#/map', tip: `${p.name}\n${p.lede}`, id: p.id }); });
        Object.keys(d.names).forEach((id) => { if (!stood.has(Number(id)) && (s.knownWays || []).includes(Number(id))) out.push({ kind: 'place', name: d.names[id], note: 'a way leads there; you have not been', hash: '#/map', id: Number(id) }); });
        (d.friends || []).forEach((f) => out.push({ kind: 'player', name: f.name, note: `${f.tie}, ${f.warmth}`, hash: '#/people', id: f.id }));
        const here = (d.places[s.loc] || {}).people || [];
        here.forEach((p) => out.push({ kind: 'player', name: p.name, note: `level ${p.level} · here`, hash: '#/people', id: p.id }));
        const held = [...(s.pack || []), ...(s.belt || []), ...(s.pantry || [])].map((x) => x.item);
        new Set(held).forEach((n) => out.push({ kind: 'item', name: n, note: (d.items[n] || {}).lede || '', hash: '#/pack' }));
        (s.met || []).forEach((k) => out.push({ kind: 'monster', name: (d.foes[k] || {}).name || k, note: (d.foes[k] || {}).lede || '', hash: '#/knowledge' }));
        return out;
    };
    ui.openSearch = () => {
        let dlg = document.getElementById('find');
        if (!dlg) {
            dlg = document.createElement('dialog'); dlg.id = 'find';
            dlg.innerHTML = '<form method="dialog"><input type="search" id="find-q" placeholder="Find a person, place or thing you know" autocomplete="off"><button class="btn quiet" value="close">Close</button></form><div id="find-r"></div>';
            document.body.append(dlg);
            const input = dlg.querySelector('#find-q'), out = dlg.querySelector('#find-r');
            const run = () => {
                const q = input.value.trim().toLowerCase();
                const hits = G.search.index().filter((e) => !q || e.name.toLowerCase().includes(q)).slice(0, 12);
                out.innerHTML = hits.length ? hits.map((e) => `<a class="hit" href="${esc(e.hash)}"><span class="ref" data-kind="${esc(e.kind)}"${e.kind === 'player' ? ' data-tier="0"' : ''}>${esc(e.name)}</span> <small>${esc(e.note.slice(0, 90))}</small></a>`).join('') : '<p class="detail">Nothing you know matches.</p>';
            };
            input.addEventListener('input', run);
            out.addEventListener('click', (e) => { if (e.target.closest('a.hit')) dlg.close(); });
            dlg.addEventListener('close', () => { input.value = ''; });
            run();
        }
        dlg.querySelector('#find-r').dispatchEvent(new Event('x'));
        dlg.showModal();
        const input = dlg.querySelector('#find-q'); input.focus(); input.dispatchEvent(new Event('input'));
    };
    document.addEventListener('keydown', (e) => {
        if (e.key === '/' && !/^(INPUT|TEXTAREA)$/.test((e.target || {}).tagName || '')) { e.preventDefault(); ui.openSearch(); }
    });
})();

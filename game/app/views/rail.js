/* views/rail.js: the parts of the shell every screen shares: the top strip (the one clock), the left rail (seven destinations and the
   You card: dials and the paper-doll), the foot of the context column (the last two feed lines), and the drawings other screens reuse:
   G.ui.placeGraph(s, opts), G.ui.minimap(s), G.ui.body(injuries). A lane draws its own right column in its view's `right` (at most two
   modules, graphic first); the shell appends the feed to it. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data;

    // The person's open proposal windows, as marks for the day arc.
    G.arcWindows = (s) => s.messages.filter((m) => m.state === 'proposed').map((m) => ({ from: m.start, to: m.end, tip: `${ui.nameOfPerson(m.frm)}’s proposal is open${m.end === null ? '' : `\nUntil ${fmt.clock(m.end)}`}` }));
    const wxOf = (s) => (D().places[s.loc] || {}).weather;
    const PHASE_WORD = { dawn: 'Dawn', day: 'Day', dusk: 'Dusk', night: 'Night' };

    // ---- the strip: the brand, the stamp, the decision clock as a thin bar and one word, and three small controls ----------------------
    const HELP = 'How this works\nHover a name, tile or dot for what you know of it; click it for the full sheet.\nThe bar is the realm’s clock. When it runs out, your standing policy answers for you.\nPress / to find a person, place or thing you know.';
    G.strip = (s) => {
        const live = s.seat && !s.dead;
        const word = G.paused ? 'held' : s.fight ? 'habit' : 'policy';
        return html`<a class="brand" href="#/here">Aincrad</a>${s.seat ? html`<span class="stamp" data-tip="${fmt.stamp(s.t)}\n${PHASE_WORD[ui.dayPhase(s.t)]}${wxOf(s) ? ' · ' + wxOf(s) : ''}" tabindex="0">${ui.dayArc(s.t, { size: 'small', key: 'strip', clock: !s.dead, windows: G.arcWindows(s) })}<span class="dn">Day ${fmt.day(s.t)}</span>${ui.weather(wxOf(s))}</span>` : ''}
            ${live ? html`<button type="button" class="stripclock" data-do="expire" data-tip="The decision clock\nWhen it runs out, ${s.fight ? 'your habit takes the move' : 'your standing policy answers for you'}.\nClick to let it run out."><span class="meter" data-clockbar style="--share:100"></span><span class="cw">${word}</span></button>
                <button type="button" class="ibtn${G.paused ? ' on' : ''}" data-do="hold" data-tip="${G.paused ? 'The clock is held\nClick to let it run.' : 'Hold the clock\nPrototype only: read a screen in peace.'}" aria-label="Hold the clock">${ui.glyph('hold')}</button>` : ''}
            <span class="sp"></span>
            ${G.sideTabbed ? html`<button type="button" class="ibtn" data-key="strip-log" data-ui='{"tab:side":"day"}' data-tip="The day’s log\nEverything that happened today." aria-label="The day’s log">${ui.glyph('journal')}</button>` : ''}
            <button type="button" class="ibtn" data-open="search" data-tip="Find\nA person, place or thing you know. Press /." aria-label="Find">${ui.glyph('search')}</button>
            <button type="button" class="ibtn" data-do="reset" data-tip="Start over\nDeal the person again." aria-label="Reset">${ui.glyph('reset')}</button>
            <button type="button" class="ibtn help" data-open="menu" data-tip="${HELP}" aria-label="Help and tutorial" aria-haspopup="menu">?</button>`;
    };

    // ---- the left rail -----------------------------------------------------------------------------------------
    const SLOTS = [['head', 'Head', 'a-head'], ['arms', 'Arms', 'a-arms'], ['torso', 'Torso', 'a-torso'], ['weapon', 'Weapon', 'a-weapon'], ['shield', 'Shield', 'a-shield'], ['legs', 'Legs', 'a-legs']];
    // Which paper-doll slot a wounded part of the body shows on.
    const SLOT_OF = (part) => (/head|neck|eye/.test(part) ? 'head' : /arm|hand/.test(part) ? 'arms' : /leg|foot/.test(part) ? 'legs' : 'torso');
    function doll(s) {
        const hurt = new Set(s.injuries.map((i) => SLOT_OF(i.part)));
        const vit = s.hp / s.hpMax;
        return html`<div class="doll" data-vit="${vit < 0.3 ? 'low' : vit < 0.6 ? 'mid' : 'high'}" aria-label="What is worn">${SLOTS.map(([key, label, area]) => {
            const name = s.equipment[key], it = name && D().items[name], bad = hurt.has(key) ? ' hurt' : '';
            if (!name) return html`<span class="slot empty${bad}" style="grid-area:${area}" data-tip="${label}: ${hurt.has(key) ? 'hurt' : 'nothing'}" tabindex="0"></span>`;
            return raw(`<button type="button" class="slot worn${bad}" style="grid-area:${area}" data-ref="item:${ui.esc(name)}" data-kind="item" data-rarity="${/Practice /.test(name) ? 'poor' : 'common'}" aria-label="${ui.esc(label + ': ' + name)}">${ui.icon(it && it.icon)}</button>`);
        })}</div>`;
    }
    G.rail = (s, route) => {
        const here = G.navFor[route.name] || route.name;
        const item = (n) => {
            const count = n.count ? n.count(s) : 0;
            // While the tutorial is on, a place the person has not been introduced to is dimmed with a lock (tutorial.js decides; the shell only draws it).
            if (G.tutorial && G.tutorial.locked(n.id)) return html`<a href="${n.hash}" class="nv locked" tabindex="-1" aria-disabled="true" data-key="nv-${n.id}" data-tip="Locked\nYou will meet this later."><span class="ng">${ui.glyph(n.glyph)}</span><span class="nl">${n.label}</span><span class="lk">${ui.glyph('lock')}</span></a>`;
            return html`<a href="${n.hash}" class="nv${n.id === here ? ' here' : ''}" data-key="nv-${n.id}"${s.fight && n.id !== 'here' ? ' tabindex="-1"' : ''}><span class="ng">${ui.glyph(n.glyph)}</span><span class="nl">${n.label}</span>${count ? html`<span class="count">${count}</span>` : ''}</a>`;
        };
        let lastGroup = null;
        const nav = G.nav.map((n) => { const head = n.group !== lastGroup ? html`<span class="grp" data-key="grp-${n.group}">${n.group}</span>` : ''; lastGroup = n.group; return html`${head}${item(n)}`; });
        const conditions = s.conditions.filter((c) => c.until > s.t && D().conditions[c.key]);
        return html`<nav class="side" aria-label="Screens">${nav}</nav>
        <section class="you" aria-label="You">
            <div class="yname">${ui.ref('player', D().me.name, { id: D().me.id, tier: 0 })}<span class="lv" data-tip="${G.xpToText(s)}">Lv ${s.level}</span></div>
            ${ui.meter('xp', !D().levels[s.level + 1] ? 100 : (100 * s.xp) / s.xpNext, `${fmt.n(s.xp)} XP · ${G.xpToText(s)}`)}
            <div class="dials">${ui.dial({ label: 'Health', glyph: 'heart', value: s.hp, max: s.hpMax, kind: 'hp', show: s.hp, tip: `Health\n${s.hp} / ${s.hpMax}` })}${ui.dial({ label: 'Fatigue', glyph: 'fatigue', value: s.fatigue, max: 1000, kind: 'fatigue', show: s.fatigue, tip: `Fatigue\n${s.fatigue} / 1,000` })}${ui.dial({ label: 'Stress', glyph: 'stress', value: s.stress, max: 100, kind: 'stress', show: s.stress, tip: `Stress\n${s.stress} / 100` })}</div>
            <div class="purse">${ui.counted('purse', s.col, { tone: 'col', tip: 'Your purse', suffix: ' col' })}${conditions.map((c) => raw(`<button type="button" class="cdot" data-ref="condition:${ui.esc(c.key)}" data-kind="status" aria-label="${ui.esc(D().conditions[c.key].title)}">${ui.glyph('check')}</button>`))}</div>
            ${G.tutorial && G.tutorial.hides('gear') ? '' : html`<div class="gearbox">${doll(s)}</div>`}
        </section>`;
    };

    // ---- a body diagram: the parts of a person, the hurt ones filled. Parts are the pack's names (torso, left-arm, right-leg...). ----
    const BODY = { head: ['circle', 30, 11, 9], neck: ['rect', 26, 20, 8, 6], torso: ['rect', 17, 26, 26, 38], 'left-arm': ['rect', 5, 28, 8, 30], 'right-arm': ['rect', 47, 28, 8, 30], 'left-hand': ['circle', 9, 63, 4.5], 'right-hand': ['circle', 51, 63, 4.5], 'left-leg': ['rect', 18, 66, 10, 46], 'right-leg': ['rect', 32, 66, 10, 46], 'left-eye': ['circle', 26.5, 10, 2.2], 'right-eye': ['circle', 33.5, 10, 2.2] };
    ui.body = (injuries, o = {}) => {
        const hurt = new Map();
        injuries.forEach((i) => hurt.set(i.part, [...(hurt.get(i.part) || []), i.wound || 'hurt']));
        const draw = (part) => {
            const [shape, a, b, c, d] = BODY[part], tip = hurt.has(part) ? `${part.replace(/-/g, ' ')}\n${hurt.get(part).join(', ')}` : part.replace(/-/g, ' ');
            const cls = `part${hurt.has(part) ? ' hurt' : ''}${part.endsWith('-eye') ? ' eye' : ''}`;
            return shape === 'circle' ? html`<circle class="${cls}" cx="${a}" cy="${b}" r="${c}" data-tip="${tip}" tabindex="0"/>` : html`<rect class="${cls}" x="${a}" y="${b}" width="${c}" height="${d}" rx="4" data-tip="${tip}" tabindex="0"/>`;
        };
        const unknown = [...hurt.keys()].filter((p) => !BODY[p]);
        return html`<figure class="body"><svg viewBox="0 0 60 116" role="img" aria-label="Where it hurts">${['torso', 'left-arm', 'right-arm', 'left-leg', 'right-leg', 'neck', 'head', 'left-hand', 'right-hand', 'left-eye', 'right-eye'].map(draw)}</svg>
            ${o.caption === false ? '' : html`<figcaption>${hurt.size ? [...hurt.keys()].map((p) => p.replace(/-/g, ' ')).join(', ') : 'unhurt'}${unknown.length ? ` (${unknown.join(', ')} not drawn)` : ''}</figcaption>`}</figure>`;
    };

    // ---- the map drawing (LEGACY: the whole-map screen still draws this SVG; new screens use ui.graph through ui.placeGraph) ------------
    // Positions are a schematic of the ways the person knows (the pack gives minutes, not coordinates): the ring of the town, West Field,
    // Horunka, Tolbana and East Hills, with the forest and the watch beat off it. [x, y, label dx, dy, anchor] in a 1000 x 600 box.
    const AT = { 0: [500, 120, 0, -14, 'middle'], 1: [150, 250, 0, -14, 'middle'], 5: [850, 250, 0, -14, 'middle'], 2: [150, 420, 0, -14, 'middle'], 3: [60, 540, 10, 24, 'start'], 6: [500, 470, 0, -14, 'middle'], 7: [500, 575, 0, 24, 'middle'] };
    ui.mapGraph = (s) => {
        const stood = new Set(s.stood), shown = new Set(s.stood);
        const edges = new Map();
        for (const id of s.stood) for (const r of D().places[id].routes) { shown.add(r.to); const key = [id, r.to].sort((a, b) => a - b).join('-'); edges.set(key, { a: id, b: r.to, m: r.minutes, both: stood.has(id) && stood.has(r.to) }); }
        return { stood, shown, edges: [...edges.values()].filter((e) => AT[e.a] && AT[e.b]) };
    };
    ui.mapSvg = (s, o = {}) => {
        const g = ui.mapGraph(s), big = !!o.big;
        const W = big ? 760 : 296, k = W / 1000, R = big ? 9 : 6;
        const dangerOf = (id) => { const l = s.beliefs.find((b) => b.startsWith(`zone-danger(${D().names[id]} (${id}))`)); return l ? 'danger ' + l.match(/level (\d+)/)[1] : 'danger not known'; };
        const reach = new Set((D().places[s.loc] || { routes: [] }).routes.map((r) => r.to));
        const P = (id) => [AT[id][0] * k, AT[id][1] * k];
        const edge = g.edges.map((e) => { const [x1, y1] = P(e.a), [x2, y2] = P(e.b); return html`<line class="${e.both ? '' : 'unseen'}" x1="${x1.toFixed(1)}" y1="${y1.toFixed(1)}" x2="${x2.toFixed(1)}" y2="${y2.toFixed(1)}"/>${big ? html`<text x="${((x1 + x2) / 2 + 6).toFixed(1)}" y="${((y1 + y2) / 2 - 4).toFixed(1)}">${e.m} min</text>` : ''}`; });
        const nodes = [...g.shown].filter((id) => AT[id]).map((id) => {
            const [x, y] = P(id), [, , dx, dy, anchor] = AT[id], here = id === s.loc, stood = g.stood.has(id), name = D().names[id] || `place ${id}`;
            const can = reach.has(id) && D().places[id];
            const tip = `${name}\n${stood ? (here ? 'You are here.' : 'You have stood here.') : 'A way leads there; you have not been.'}\n${dangerOf(id)}${can && !here ? '\nClick to walk there.' : ''}`;
            return html`<g class="node${here ? ' here' : ''}${stood ? ' stood' : ' unseen'}${can && !here ? ' go' : ''}" data-tip="${tip}" data-kind="place"${can && !here ? html` data-act="travel" data-args='{"to":${id}}'` : ''} tabindex="0"><circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${R}"/><text class="name" x="${(x + dx).toFixed(1)}" y="${(y + dy).toFixed(1)}" text-anchor="${anchor}">${name}</text>${big ? html`<text x="${(x + dx).toFixed(1)}" y="${(y + (dy > 0 ? dy + 14 : R + 16)).toFixed(1)}" text-anchor="${anchor}">${here ? 'you are here' : dangerOf(id)}</text>` : ''}</g>`;
        });
        // The drawing is cropped to the places shown, so it grows as the person walks.
        const shown = [...g.shown].filter((id) => AT[id]);
        const ys = shown.map((id) => P(id)[1] + (AT[id][3] > 0 ? 36 : 12) + (big ? 20 : 0)).concat(shown.map((id) => P(id)[1] - 28));
        const top = Math.min(...ys), height = Math.max(...ys) - top;
        const [tx, ty] = s.stood.includes(0) ? P(0) : [0, 0];
        const gates = s.stood.includes(0) ? html`<line class="gate" x1="${(tx + R).toFixed(1)}" y1="${ty.toFixed(1)}" x2="${(tx + (big ? 96 : 28)).toFixed(1)}" y2="${ty.toFixed(1)}"/>${big ? html`<text x="${(tx + 102).toFixed(1)}" y="${(ty + 4).toFixed(1)}">nine gates to other floors, barred</text>` : ''}` : '';
        return html`<svg class="mapsvg${big ? ' big' : ''}" viewBox="0 ${top.toFixed(1)} ${W} ${height.toFixed(1)}" role="img" aria-label="Places stood in and ways known">${gates}${edge}${nodes}</svg>`;
    };
    // THE SLIM BAR of a 'focus' or 'wide' layout: the twelve places as icons that still open on click and say their name on hover; it does not take room from the screen.
    G.railSlim = (s, route) => {
        const here = G.navFor[route.name] || route.name;
        return html`<nav aria-label="Screens">${G.nav.map((n) => {
            const count = n.count ? n.count(s) : 0, locked = G.tutorial && G.tutorial.locked(n.id);
            return html`<a href="${n.hash}" class="nv${n.id === here ? ' here' : ''}${locked ? ' locked' : ''}" data-key="sv-${n.id}"${locked ? html` tabindex="-1" aria-disabled="true"` : ''} data-tip="${locked ? 'Locked\nYou will meet this later.' : n.label}" aria-label="${n.label}">${ui.glyph(n.glyph)}${count ? html`<b class="count">${count}</b>` : ''}</a>`;
        })}</nav>`;
    };
    // The day log in a 'wide' layout's slim right column: the day's lines as kind glyphs with their time, the newest that fit.
    G.dayLogSlim = (s) => {
        const today = fmt.day(s.t), mine = s.feed.map((e, i) => ({ ...e, i })).filter((e) => fmt.day(e.t) === today).sort((a, b) => a.t - b.t || a.i - b.i);
        return html`<section class="daylog slim" aria-label="The day's log"><header class="dhead"><h2>${today}</h2></header>${mine.length ? ui.tail(mine, { key: 'logslim', bodyCls: 'entries', all: 'All', title: `Day ${today}`, render: (e) => html`<div class="le slim k-${CATEGORY[e.kind] || 'event'}" data-key="ls-${e.id ?? e.t}-${e.i}" data-tip="${fmt.clock(e.t)}\n${e.text}"><span class="lt">${fmt.clock(e.t)}</span><span class="lg">${ui.glyph(GLYPH_OF[CATEGORY[e.kind] || 'event'])}</span></div>` }) : ''}</section>`;
    };

    // ---- the day log: the right column on every screen. A diary of the person's day in the history page's grammar: the day and its arrows, a 24-hour
    // strip (a mark per entry coloured by kind, a needle for now, the open windows shaded), then the day's entries with the latest highlighted.
    // Every act and every realm event the person can perceive is an entry of s.feed (state.js). ----------------------------------------------------
    const CATEGORY = { travel: 'travel', route: 'travel', place: 'travel', explore: 'travel', hunt: 'fight', fight: 'fight', boss: 'fight', buy: 'trade', sell: 'trade', make: 'trade',
        message: 'social', lore: 'social', player: 'social', rest: 'rest', policy: 'rest', hurt: 'hurt', mend: 'hurt', death: 'hurt' };
    const GLYPH_OF = { travel: 'travel', fight: 'hunt', trade: 'coin', social: 'talk', rest: 'rest', hurt: 'body', event: 'info' };
    const categoryOf = (e) => CATEGORY[e.kind] || 'event';
    ui.logKinds = GLYPH_OF;

    // Consecutive minor entries of one kind on one day fold into one: 'Rested 8 hours', 'Waited 3 hours'.
    function foldDay(entries) {
        const out = [];
        for (const e of entries) {
            const last = out[out.length - 1];
            if (e.minor && last && last.minor === e.minor) { last.minutes += e.minutes || 0; last.n += 1; last.times.push(e.t); last.t2 = e.t; last.id = e.id; continue; }
            out.push({ ...e, n: 1, times: [e.t], minutes: e.minutes || 0 });
        }
        return out.map((e) => (e.n > 1 ? { ...e, text: `${e.minor === 'wait' ? 'Waited' : 'Rested'} ${fmt.span(e.minutes)}.` } : e));
    }
    G.dayLog = (s) => {
        const quiet = !!(G.tutorial && G.tutorial.hides('strip')); // the beginner view: today only, no strip, until the tour has shown it
        const today = fmt.day(s.t), first = s.feed.length ? Math.min(...s.feed.map((e) => fmt.day(e.t))) : today;
        const d = quiet ? today : Math.max(first, Math.min(today, ui.state.logDay === null || ui.state.logDay === undefined ? today : ui.state.logDay));
        const start = d * 1440, ix = ui.mentionIndex();
        const all = s.feed.map((e, i) => ({ ...e, i })).filter((e) => fmt.day(e.t) === d).sort((a, b) => a.t - b.t || (a.after ? 1 : 0) - (b.after ? 1 : 0) || a.i - b.i);
        const entries = foldDay(all);
        const pct = (t) => ((t - start) / 1440 * 100).toFixed(2);
        const windows = s.messages.filter((m) => m.state === 'proposed' && m.start < start + 1440 && (m.end === null || m.end > start)).map((m) => {
            const from = Math.max(start, m.start), to = m.end === null ? start + 1440 : Math.min(start + 1440, m.end);
            return html`<span class="win" style="left:${pct(from)}%;width:${(to - from) / 1440 * 100}%" data-tip="${ui.nameOfPerson(m.frm)}’s proposal is open\n${m.end === null ? 'No end is set' : `Until ${fmt.clock(m.end)}${fmt.day(m.end) !== d ? ` on day ${fmt.day(m.end)}` : ''}`}"></span>`;
        });
        const marks = all.map((e) => html`<i class="mk k-${categoryOf(e)}" style="left:${pct(e.t)}%" data-tip="${fmt.clock(e.t)}\n${e.text}"></i>`);
        // Entries the log has not drawn before arrive with a soft entrance (none on the first draw).
        const seenId = ui.logSeen; ui.logSeen = s.feed.reduce((m, e) => Math.max(m, e.id || 0), 0);
        const arcT = d === today ? s.t : (all.length ? all[all.length - 1].t : d * 1440 + 720);
        const last = d === today && entries.length ? entries[entries.length - 1] : null;
        const row = (e) => {
            const cat = categoryOf(e), hurt = !!e.hurt || e.kind === 'death';
            const body = html`<span class="lt">${fmt.clock(e.t)}</span><span class="lg">${ui.glyph(GLYPH_OF[cat])}</span><span class="lx">${ui.mentions(e.text, ix)}</span>${e.n > 1 ? html`<span class="lf" data-tip="Folded\n${e.times.map(fmt.clock).join(' · ')}">×${e.n}</span>` : ''}`;
            const cls = `le k-${cat}${hurt ? ' hurt' : ''}${last && e === last ? ' latest' : ''}${e.fight ? ' opens' : ''}${seenId !== undefined && e.id > seenId ? ' fresh' : ''}`;
            return e.fight ? html`<div class="${cls}" role="button" tabindex="0" data-ref="fight:${e.id}" data-key="le-${e.id}">${body}</div>` : html`<div class="${cls}" data-key="le-${e.id ?? e.t}-${e.i}">${body}</div>`;
        };
        return html`<section class="daylog${quiet ? ' quiet' : ''}" aria-label="The day's log">
            <header class="dhead">${quiet ? '' : html`<button type="button" class="step" data-ui='${JSON.stringify({ logDay: d - 1 })}'${d <= first ? ' disabled' : ''} aria-label="The day before">${ui.glyph('prev')}</button>`}
                <div class="mid">${ui.dayArc(arcT, { size: 'log', key: 'log', windows: G.arcWindows(s) })}<h2>Day ${d}${d === today || quiet ? '' : html` <button type="button" class="jump" data-ui='${JSON.stringify({ logDay: null })}'>today</button>`}</h2></div>
                ${quiet ? '' : html`<button type="button" class="step" data-ui='${JSON.stringify({ logDay: d + 1 })}'${d >= today ? ' disabled' : ''} aria-label="The day after">${ui.glyph('next')}</button>`}</header>
            ${quiet ? '' : html`<div class="daystrip" role="img" aria-label="The day, hour by hour">${windows}${marks}${d === today ? html`<b class="needle" style="left:${pct(s.t)}%"></b>` : ''}</div>
            <div class="dticks"><span>00</span><span>06</span><span>12</span><span>18</span><span>24</span></div>`}
            ${entries.length ? ui.tail(entries, { key: 'log', bodyCls: 'entries', render: row, all: 'The whole day', title: `Day ${d}` }) : html`<p class="unheard">Nothing yet this day.</p>`}
        </section>`;
    };

    // ---- places as a graph (ui.graph): where the person has been and the ways they know. Positions are a schematic of the ways the person knows
    // (the pack gives minutes, not coordinates): the ring of the town, West Field, Horunka, Tolbana and East Hills, with the forest and the watch beat
    // off it. They are scaled to fill the box, so the graph grows as the person walks.
    const POS = { 0: [500, 120], 1: [150, 250], 5: [850, 250], 2: [150, 420], 3: [60, 540], 6: [500, 470], 7: [500, 575] };
    // opts.walk: the screen is for choosing a way; clicking a place you can walk to walks there. Otherwise a click opens the place's sheet.
    ui.placeGraph = (s, o = {}) => {
        const g = ui.mapGraph(s), ids = [...g.shown].filter((id) => POS[id]);
        const reach = new Map((D().places[s.loc] || { routes: [] }).routes.map((r) => [r.to, r.minutes]));
        const xs = ids.map((id) => POS[id][0]), ys = ids.map((id) => POS[id][1]);
        const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
        const lo = o.walk ? 12 : 18, span = o.walk ? 76 : 64, nx = (x) => (x1 === x0 ? 50 : lo + ((x - x0) / (x1 - x0)) * span), ny = (y) => (y1 === y0 ? 50 : 14 + ((y - y0) / (y1 - y0)) * 68);
        const nodes = ids.map((id) => {
            const here = id === s.loc, stood = g.stood.has(id), can = reach.has(id) && D().places[id] && !here;
            const state = here ? 'here' : stood ? 'stood' : 'unseen';
            const base = { id, x: nx(POS[id][0]), y: ny(POS[id][1]), label: D().names[id] || `place ${id}`, state };
            return can && o.walk ? { ...base, hover: `place:${id}`, act: 'travel', args: { to: id }, go: true, sub: ui.danger(G.believedDanger(s, id), { tip: false }) } : { ...base, ref: `place:${id}`, sub: o.walk && !here ? ui.danger(G.believedDanger(s, id), { tip: false }) : '' };
        });
        const edges = [...g.edges].filter((e) => POS[e.a] && POS[e.b]).map((e) => ({ a: e.a, b: e.b, dashed: !e.both, go: !!o.walk && (e.a === s.loc || e.b === s.loc), label: o.walk && (e.a === s.loc || e.b === s.loc) ? `${e.m} min` : '' }));
        if (o.walk && s.stood.includes(0) && POS[0]) {
            const town = nodes.find((n) => n.id === 0);
            const barred = { id: 'gates', x: Math.min(92, town.x + 24), y: town.y, label: 'Gates', state: 'barred', sub: ui.badge(String(D().gates.length)), set: { gates: !ui.state.gates }, tip: 'Gates to other floors\nBarred when last seen. Click to try one.' };
            nodes.push(barred); edges.push({ a: 0, b: 'gates', dashed: true });
        }
        return ui.graph({ nodes, edges, height: o.height || 180, cls: o.walk ? 'walk' : 'compact' });
    };
    // The right column's map: the same graph, small. A click on a place opens what you know of it.
    ui.minimap = (s) => html`<section class="module minimap" aria-label="The map">${ui.placeGraph(s, { height: 190 })}</section>`;
})();

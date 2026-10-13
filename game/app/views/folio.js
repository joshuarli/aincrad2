/* views/folio.js: the shell's parts: the twelve ribbon bookmarks, the sundial at the gutter, the day's diary, the gauges of each leaf's foot, the footer line, and
   the composer (G.folio) that lays a view's props out as the two leaves. The drawings other screens reuse live here too: ui.placeGraph(s, opts), ui.minimap(s),
   ui.body(injuries). The view contract is documented at the top of router.js; the helpers a view writes with (ui.plate, ui.line, ui.fork, ui.story, ui.gauges) are in ui.js. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data;

    // The person's open proposal windows, as marks for the day arc and the sundial.
    G.arcWindows = (s) => s.messages.filter((m) => m.state === 'proposed').map((m) => ({ from: m.start, to: m.end, tip: `${ui.nameOfPerson(m.frm)}’s proposal is open${m.end === null ? '' : `\nUntil ${fmt.clock(m.end)}`}` }));
    const wxOf = (s) => (D().places[s.loc] || {}).weather;
    const PHASE_WORD = { dawn: 'Dawn', day: 'Day', dusk: 'Dusk', night: 'Night' };

    // ---- the ribbons: twelve places hung from the head of the folio in three colours; the open one hangs longer; Messages carries its count ------------------
    // A ribbon is a real link. While the tutorial is on, a place the person has not been introduced to is dimmed with a lock; a shut folio dims them all.
    G.ribbons = (s, route, o = {}) => {
        const here = G.navFor[route.name] || route.name;
        let lastGroup = null;
        const rib = (n) => {
            const count = n.count ? n.count(s) : 0, first = n.group !== lastGroup && lastGroup !== null;
            lastGroup = n.group;
            const locked = !o.shut && G.tutorial && G.tutorial.locked(n.id);
            const dim = o.shut || (s.fight && n.id !== 'here');
            const cur = !o.shut && n.id === here;
            const link = locked ? html`<a href="${n.hash}" class="nv locked" tabindex="-1" aria-disabled="true" data-tip="${n.label}\nLocked: you will meet this later.">${n.label}<span class="lk">${ui.glyph('lock')}</span></a>`
                : html`<a href="${n.hash}" class="nv${cur ? ' here' : ''}"${cur ? raw(' aria-current="page"') : ''}${dim ? raw(' tabindex="-1"') : ''}${o.shut ? raw(' aria-disabled="true"') : ''} data-tip="${n.tip || n.label}">${n.label}</a>`;
            return html`<span class="rib ${n.group}${first ? ' g' : ''}" data-key="rib-${n.id}">${link}${count && !o.shut ? html`<b class="rn" aria-label="${count} waiting">${count}</b>` : ''}</span>`;
        };
        return html`<nav class="ribs side${o.shut ? ' shut' : ''}" aria-label="The twelve places" data-key="ribs">${G.nav.map(rib)}</nav>`;
    };

    // ---- the sundial: the day as a half circle rising from the gutter. Left to right is midnight to midnight; the band is the sky of the hours, a brass arc is the day
    // spent, the sun (and the moon, a half day away) ride the band, and the ring about the body in the hour is the decision clock. Clicking it holds or releases the
    // clock. The time is read large in the middle, the weather stands at the left and the clock's word at the right. ------------------------------------------
    const BANDS = [[0, 5, 'color-mix(in srgb, var(--nerve) 52%, var(--ink))'], [5, 8, 'color-mix(in srgb, var(--c-creature) 42%, var(--col))'], [8, 17, 'color-mix(in srgb, var(--hp-mid) 62%, #fff)'], [17, 20, 'color-mix(in srgb, var(--accent) 66%, var(--col))'], [20, 24, 'color-mix(in srgb, var(--nerve) 52%, var(--ink))']];
    const CX = 150, CY = 142;
    const at = (h, r) => { const a = Math.PI * (1 - h / 24); return [CX + r * Math.cos(a), CY - r * Math.sin(a)]; };
    const f1 = (n) => n.toFixed(1);
    const arc = (h0, h1, r) => { const [x0, y0] = at(h0, r), [x1, y1] = at(h1, r); return `M${f1(x0)} ${f1(y0)}A${r} ${r} 0 0 1 ${f1(x1)} ${f1(y1)}`; };
    function sundialSvg(s, o) {
        const t = ((s.t % 1440) + 1440) % 1440, h = t / 60, day = h >= 6 && h < 18;
        const bands = BANDS.map(([a, b, c]) => `<path d="${arc(a, b, 112)}" style="stroke:${c};stroke-width:12;fill:none"/>`).join('');
        const ticks = Array.from({ length: 25 }, (_, i) => { const [x0, y0] = at(i, 118), [x1, y1] = at(i, i % 6 === 0 ? 124 : 121); return `<line x1="${f1(x0)}" y1="${f1(y0)}" x2="${f1(x1)}" y2="${f1(y1)}" style="stroke:var(--muted);stroke-width:${i % 6 === 0 ? 1.2 : 0.8}"/>`; }).join('');
        const labels = [[0, '00'], [6, '06'], [12, '12'], [18, '18'], [24, '24']].map(([i, w]) => { const [x, y] = i % 24 === 0 ? [i === 0 ? 10 : 290, 146] : at(i, 134); return `<text x="${f1(x)}" y="${f1(y + (i % 24 === 0 ? 0 : 4))}" text-anchor="middle">${w}</text>`; }).join('');
        // today's open proposal windows, drawn outside the band where they fall on today's face
        const wins = (o.windows || []).map((w) => { const d0 = Math.floor(s.t / 1440) * 1440, a = Math.max(w.from, d0), b = Math.min(w.to === null || w.to === undefined ? d0 + 1440 : w.to, d0 + 1440); return b > a ? `<path d="${arc((a - d0) / 60, (b - d0) / 60, 128)}" style="stroke:var(--accent);stroke-width:4;fill:none" opacity=".85"${w.tip ? ` data-tip="${ui.esc(w.tip)}"` : ''}/>` : ''; }).join('');
        const sunH = day ? h : (h + 12) % 24, moonH = day ? (h + 12) % 24 : h, live = day ? 'sun' : 'moon';
        const sun = (hh, big) => { const [x, y] = at(hh, 112), r = big ? 9.5 : 6; return `${big ? `<circle cx="${f1(x)}" cy="${f1(y)}" r="27" fill="url(#sd-sun)"/><g style="stroke:var(--col);stroke-width:1.4;stroke-linecap:round" opacity=".85">${Array.from({ length: 12 }, (_, i) => { const a = (Math.PI * 2 * i) / 12; return `<line x1="${f1(x + 13 * Math.cos(a))}" y1="${f1(y + 13 * Math.sin(a))}" x2="${f1(x + 18 * Math.cos(a))}" y2="${f1(y + 18 * Math.sin(a))}"/>`; }).join('')}</g>` : ''}<circle cx="${f1(x)}" cy="${f1(y)}" r="${r}" style="fill:var(--col);stroke:var(--surface);stroke-width:${big ? 2.5 : 1.5}" opacity="${big ? 1 : 0.75}"/>${big ? `<circle cx="${f1(x - 2.5)}" cy="${f1(y - 2.5)}" r="3.4" fill="#fff" opacity=".7"/>` : ''}`; };
        const moon = (hh, big) => { const [x, y] = at(hh, 112), r = big ? 9.5 : 6; return `${big ? `<circle cx="${f1(x)}" cy="${f1(y)}" r="24" fill="url(#sd-sun)" opacity=".45"/>` : ''}<circle cx="${f1(x)}" cy="${f1(y)}" r="${r}" fill="url(#sd-moon)" style="stroke:var(--surface);stroke-width:1.5" opacity="${big ? 1 : 0.75}"/><circle cx="${f1(x + r * 0.43)}" cy="${f1(y - r * 0.23)}" r="${r * 0.83}" style="fill:color-mix(in srgb, var(--nerve) 52%, var(--ink))" opacity=".6"/>`; };
        const [bx, by] = at(day ? sunH : moonH, 112);
        // a stretch of the day a view is about to spend (a night's sleep): drawn on the inner arc, with a dashed ghost of the body where it ends
        let ahead = '';
        if (o.until && o.until > s.t) {
            const d0 = Math.floor(s.t / 1440) * 1440, a = (s.t - d0) / 60, b = Math.min(24, (o.until - d0) / 60), [gx, gy] = at(b, 112);
            ahead = `<path class="until" d="${arc(a, b, 100)}" style="stroke:var(--ink);stroke-width:3.4;fill:none" opacity=".5"/><circle class="until ghost" cx="${f1(gx)}" cy="${f1(gy)}" r="8" style="fill:none;stroke:var(--ink);stroke-width:1.4;stroke-dasharray:3 3" opacity=".7"/>`;
        }
        const ring = o.clock ? `<circle class="clk" cx="${f1(bx)}" cy="${f1(by)}" r="15" pathLength="100" transform="rotate(-90 ${f1(bx)} ${f1(by)})"/>` : '';
        return `<svg class="dial dayarc" ${o.clock ? 'data-clock="1" ' : ''}width="260" height="128" viewBox="0 0 300 148" role="img" aria-label="${ui.esc(`The day: ${fmt.clock(s.t)}, ${ui.dayPhase(s.t)}`)}"><defs><radialGradient id="sd-sun"><stop offset="0" stop-color="#fff" stop-opacity=".95"/><stop offset=".35" style="stop-color:var(--lit)" stop-opacity=".9"/><stop offset="1" style="stop-color:var(--col)" stop-opacity="0"/></radialGradient><linearGradient id="sd-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" style="stop-color:var(--s-up)"/><stop offset=".55" style="stop-color:var(--s-mid)"/><stop offset="1" style="stop-color:var(--s-hor)"/></linearGradient><radialGradient id="sd-moon" cx=".4" cy=".35"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="color-mix(in srgb, var(--nerve) 20%, #fff)"/></radialGradient></defs>
            <path d="M50 142A100 100 0 0 1 250 142Z" fill="url(#sd-sky)" opacity=".34"/><path d="M50 142Q90 116 130 130T200 128T250 136V142H50Z" style="fill:var(--far)" opacity=".22"/><line x1="28" y1="142" x2="272" y2="142" style="stroke:var(--brass);stroke-width:1"/>${bands}${wins}
            <path d="${arc(0, h, 100)}" style="stroke:var(--brass);stroke-width:2;fill:none" opacity=".8"/><path d="${arc(h, 24, 100)}" style="stroke:var(--brass);stroke-width:1;fill:none;stroke-dasharray:1 4" opacity=".7"/>${ticks}${labels}
            ${ahead}${day ? moon(moonH, false) + sun(sunH, true) : sun(sunH, false) + moon(moonH, true)}${ring}</svg>`;
    }
    // o.until: a minute a view is about to spend the day up to (a sleep): the stretch is drawn on the dial.
    // o.shut: 'begin' (the seat is not taken: the dial reads the hour and says 'not begun') or 'end' (the book is shut on a life that ended).
    G.sundial = (s, o = {}) => {
        const live = !o.shut && s.seat && !s.dead;
        const held = !!G.paused, word = held ? 'held' : s.fight ? 'habit' : 'policy';
        const phase = PHASE_WORD[ui.dayPhase(s.t)], wx = wxOf(s);
        const face = html`${raw(sundialSvg(s, { windows: live ? G.arcWindows(s) : [], clock: live, until: o.until }))}<span class="tm">${fmt.clock(s.t)}</span><span class="ph">Day ${fmt.day(s.t)} · ${phase.toLowerCase()}</span>`;
        const tip = `${fmt.stamp(s.t)}\n${phase}${wx ? ' · ' + wx : ''}\n${live ? `The ring about the sun is the decision clock: when it runs out, ${s.fight ? 'your habit takes the move' : 'your standing policy answers for you'}.\nClick the sundial to ${held ? 'let the clock run' : 'hold the clock'}.` : 'The book is shut.'}`;
        const right = !live ? html`<span class="wx r">${o.shut === 'end' ? (s.dead ? 'fallen' : 'ended') : 'not begun'}</span>`
            : html`<button type="button" class="wx r" data-do="expire" data-tip="The decision clock\nWhen it runs out, ${s.fight ? 'your habit takes the move' : 'your standing policy answers for you'}.\nClick to let it run out now.">${word}${s.fight ? ` · tick ${s.fight.tick}` : ''}</button>`;
        return html`<div class="sundial" data-key="sundial">${live ? html`<button type="button" class="dialbtn" data-do="hold" aria-pressed="${held}" aria-label="${held ? 'The clock is held. Release it' : 'Hold the clock'}" data-tip="${tip}">${face}</button>` : html`<div class="dialbtn" data-tip="${tip}" tabindex="0">${face}</div>`}
            <span class="wx l">${wx || ''}</span>${right}</div>`;
    };

    // ---- the foot of each leaf: the body on the left, what you hold on the right (a view gives its own with ui.gauges) ---------------------------------------
    G.footBody = (s) => {
        const conditions = s.conditions.filter((c) => c.until > s.t && D().conditions[c.key]);
        const aside = conditions.length ? raw(conditions.map((c) => `<button type="button" class="cdot" data-ref="condition:${ui.esc(c.key)}" data-kind="status" aria-label="${ui.esc(D().conditions[c.key].title)}">${ui.glyph('check')}</button>`).join('')) : '';
        return ui.gauges([
            { label: 'Health', value: s.hp, max: s.hpMax, kind: 'hp', tip: `Health\n${s.hp} / ${s.hpMax}` },
            { label: 'Fatigue', value: s.fatigue, max: 1000, kind: 'fatigue', tip: `Fatigue\n${s.fatigue} / 1,000` },
            { label: 'Stress', value: s.stress, max: 100, kind: 'stress', tip: `Stress\n${s.stress} / 100` },
        ], { title: `Body · level ${s.level}`, aside, key: 'foot-l' });
    };
    G.footHold = (s) => {
        const top = !D().levels[s.level + 1];
        const gear = (G.self && G.self.gear && G.self.gear[s.equipment.weapon]) || null;
        const worn = gear && gear.integrity ? gear.integrity : 100;
        return ui.gauges([
            { label: 'Experience', value: s.xp, max: s.xpNext, kind: 'xp', share: top ? 100 : (100 * s.xp) / s.xpNext, tip: `Experience\n${fmt.n(s.xp)} XP · ${G.xpToText(s)}` },
            { label: 'Blade', value: s.weaponWear, max: worn, kind: 'blade', tip: `${s.equipment.weapon || 'No weapon'}\nDurability ${s.weaponWear} / ${worn}` },
            { label: 'Purse', purse: s.col, unit: 'col', tip: 'Your purse' },
        ], { title: 'Experience, blade, purse', key: 'foot-r' });
    };

    // ---- the footer line: the chronicle of the person, and the three things that are not places ---------------------------------------------------------
    const HELP = 'How this works\nHover a name, tile or dot for what you know of it; click it for the full sheet.\nThe ring on the sundial is the realm’s clock. When it runs out, your standing policy answers for you.\nPress / to find a person, place or thing you know.';
    G.runfoot = (s, shut) => html`<span>Aincrad <em>· ${shut === 'begin' ? 'a chronicle, not yet begun' : html`the chronicle of ${D().me.name}`}</em></span><span><a href="#find" data-open="search" data-tip="Find\nA person, place or thing you know. Press /.">Find /</a><a href="#begin" data-do="reset" data-tip="Begin again\nDeal the person again.">Begin again</a><a href="#help" class="help" data-open="menu" data-tip="${HELP}" aria-haspopup="menu">Help ?</a></span>`;


    // ---- the day's diary: the left leaf's default matter. A rail of times and dots by the kind of thing; what is ahead is drawn dashed. Every act and every realm event
    // the person can perceive is an entry of s.feed (state.js); a fight's line opens its sheet. 'The whole day' opens every line in a window. ---------------------------
    const CATEGORY = { travel: 'travel', route: 'travel', place: 'travel', explore: 'travel', hunt: 'fight', fight: 'fight', boss: 'fight', buy: 'trade', sell: 'trade', make: 'trade',
        message: 'social', lore: 'social', player: 'social', rest: 'rest', policy: 'rest', hurt: 'hurt', mend: 'hurt', death: 'hurt' };
    const GLYPH_OF = { travel: 'travel', fight: 'hunt', trade: 'coin', social: 'talk', rest: 'rest', hurt: 'body', event: 'info' };
    const DOT_OF = { travel: 'place', fight: 'fight', trade: 'trade', social: 'person', rest: 'rest', hurt: 'hurt', event: 'self' };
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
    // WHAT IS AHEAD TODAY. Only what the realm has told the person: the windows of proposals that close before midnight. A lane that knows more (the tavern's sessions)
    // registers a function that returns [{t, text | html, kind}] for the state: G.ahead.push((s) => [...]).
    G.ahead = G.ahead || [];
    function aheadOf(s) {
        const today = fmt.day(s.t), tonight = (today + 1) * 1440;
        const out = s.messages.filter((m) => m.state === 'proposed' && m.end !== null && m.end > s.t && m.end <= tonight)
            .map((m) => ({ t: m.end, kind: 'social', html: html`${ui.person(m.frm)}’s ask of you closes${fmt.day(m.end) !== today ? `, on day ${fmt.day(m.end)}` : ''}.` }));
        G.ahead.forEach((f) => (f(s) || []).forEach((a) => { if (a.t > s.t && a.t <= tonight) out.push({ t: a.t, kind: a.kind || 'event', html: a.html || ui.mentions(a.text) }); }));
        return out.sort((a, b) => a.t - b.t);
    }
    // ui.diary(s, {quiet}): `quiet` (the beginner view) shows today only, without the day arrows.
    ui.diary = (s, o = {}) => {
        const quiet = o.quiet !== undefined ? o.quiet : !!(G.tutorial && G.tutorial.hides('strip'));
        const today = fmt.day(s.t), first = s.feed.length ? Math.min(...s.feed.map((e) => fmt.day(e.t))) : today;
        const d = quiet ? today : Math.max(first, Math.min(today, ui.state.logDay === null || ui.state.logDay === undefined ? today : ui.state.logDay));
        const ix = ui.mentionIndex();
        const all = s.feed.map((e, i) => ({ ...e, i })).filter((e) => fmt.day(e.t) === d).sort((a, b) => a.t - b.t || (a.after ? 1 : 0) - (b.after ? 1 : 0) || a.i - b.i);
        const entries = foldDay(all), ahead = d === today ? aheadOf(s) : [];
        // Entries the diary has not drawn before arrive with a soft entrance (none on the first draw).
        const seenId = ui.logSeen; ui.logSeen = s.feed.reduce((m, e) => Math.max(m, e.id || 0), 0);
        const latest = d === today && entries.length ? entries[entries.length - 1] : null;
        const items = [...entries.map((e) => ({ e })), ...(ahead.length ? [{ sep: true }] : []), ...ahead.map((a) => ({ a }))];
        const row = (it) => {
            if (it.sep) return html`<li class="sep" data-key="le-sep"><span class="sc">Ahead today</span></li>`;
            if (it.a) return html`<li class="le ahead k-${DOT_OF[it.a.kind] || 'self'}" data-key="le-ahead-${it.a.t}"><span class="tm">${fmt.clock(it.a.t)}</span><span class="pt"></span><span class="tx">${it.a.html}</span></li>`;
            const e = it.e, cat = categoryOf(e), hurt = !!e.hurt || e.kind === 'death';
            const body = html`<span class="tm">${fmt.clock(e.t)}</span><span class="pt"></span><span class="tx">${ui.mentions(e.text, ix)}${e.n > 1 ? html` <span class="lf" data-tip="Folded\n${e.times.map(fmt.clock).join(' · ')}">×${e.n}</span>` : ''}</span>`;
            const cls = `le k-${DOT_OF[cat] || 'self'}${hurt ? ' hurt' : ''}${latest && e === latest ? ' latest' : ''}${e.fight ? ' opens' : ''}${seenId !== undefined && e.id > seenId ? ' fresh' : ''}`;
            return e.fight ? html`<li class="${cls}" role="button" tabindex="0" data-ref="fight:${e.id}" data-key="le-${e.id}">${body}</li>` : html`<li class="${cls}" data-key="le-${e.id ?? e.t}-${e.i}">${body}</li>`;
        };
        const title = d === today ? `The day so far · day ${d}` : `Day ${d}`;
        const arrows = quiet ? '' : html`<span class="fine dnav"><button type="button" class="step" data-ui='${JSON.stringify({ logDay: d - 1 })}'${d <= first ? ' disabled' : ''} aria-label="The day before">${ui.glyph('prev')}</button>${d === today ? '' : html`<button type="button" class="jump" data-ui='${JSON.stringify({ logDay: null })}'>today</button>`}<button type="button" class="step" data-ui='${JSON.stringify({ logDay: d + 1 })}'${d >= today ? ' disabled' : ''} aria-label="The day after">${ui.glyph('next')}</button></span>`;
        return html`<section class="diary daylog${quiet ? ' quiet' : ''} fill" aria-label="The day's diary" data-key="diary"><div class="lh"><span class="sc">${title}</span>${arrows}</div>
            ${items.length ? ui.tail(items, { key: 'log', tag: 'ol', bodyCls: 'day', render: row, all: 'The whole day', title: `Day ${d}` }) : html`<p class="unheard">Nothing yet this day.</p>`}</section>`;
    };
    G.dayLog = ui.diary;

    // ---- the composer: a view's props laid out as the two leaves --------------------------------------------------------------------------------------------
    const CORNER = '<path d="M3 37V12Q3 3 12 3H37" fill="none" stroke="currentColor" stroke-width="1.2"/><path d="M8 37V17Q8 8 17 8H37" fill="none" stroke="currentColor" stroke-width=".8" opacity=".6"/><circle cx="14" cy="14" r="2.2" fill="currentColor"/><path d="M19 3q5 5 0 10q-5-5 0-10z" fill="currentColor" opacity=".55"/><path d="M3 19q5 5 10 0q-5-5-10 0z" fill="currentColor" opacity=".55"/>';
    const corners = ['tl', 'tr', 'bl', 'br'].map((c) => `<svg class="cn ${c}" viewBox="0 0 40 40" aria-hidden="true">${CORNER}</svg>`).join('');
    // Returns {markup, ported, shut}. `out` is what the view returned; see router.js for the props.
    G.folio = (s, route, out) => {
        const ported = out.heading !== undefined || out.plate !== undefined;
        const shut = out.shut || (out.bare ? (s.seat ? 'end' : 'begin') : null);
        const reach = G.reach[route.name];
        const also = reach ? html`<div class="also">${reach(s).map((i) => ui.verb(i.label, { ...i, cls: 'sm' }))}</div>` : '';
        let plate = '', left, wide = false;
        if (ported) {
            plate = out.plate || '';
            left = out.left !== undefined ? out.left : ui.diary(s);
        } else {
            // A view that has not been ported: its centre fills the right leaf, its `left` and `right` panels become the left leaf (a place plate and the diary when it gives none).
            const side = [out.left, out.right].filter(Boolean);
            // The two old panels keep their old names (.lpanel and .ctx) so the lanes' own tests and styles still find them until the views are ported.
            if (side.length) { left = html`<div class="flowed">${out.left ? html`<div class="lpanel">${out.left}</div>` : ''}${out.right ? html`<div class="ctx">${ui.sideTabs([{ id: 'view', label: out.rightTitle || 'Log', body: out.right }, { id: 'day', label: 'Day', body: ui.diary(s) }], 'side')}</div>` : ''}</div>`; }
            else { plate = ui.plate({ place: s.loc, ph: 150, phc: 100 }); left = ui.diary(s); wide = true; }
        }
        const head = ported && out.heading !== undefined ? html`${out.kind ? html`<span class="kind">${out.kind}</span>` : ''}<h1 class="title">${out.heading}</h1><div class="orn"><i class="s"></i><i></i><i class="s"></i></div>` : '';
        const footL = out.footL === false ? '' : out.footL !== undefined ? out.footL : G.footBody(s);
        const footR = out.footR === false ? '' : out.footR !== undefined ? out.footR : G.footHold(s);
        const markup = html`${G.ribbons(s, route, { shut: !!shut })}${raw(corners)}
            <section class="page verso" data-key="verso" aria-label="The left leaf"><div class="lplate" data-key="lplate">${plate}</div><div class="lbody" data-key="lbody">${left}</div>${footL}</section>
            <main class="page recto stage" id="stage" data-key="stage">${head}${also}${out.main}${footR}</main>
            ${G.sundial(s, { shut, until: out.until })}`;
        return { markup, ported, shut, wide };
    };

    // Arrow keys walk the ribbons (they are all links, so Tab reaches each too); Home and End go to the first and last.
    document.addEventListener('keydown', (e) => {
        if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(e.key) || e.ctrlKey || e.metaKey || e.altKey) return;
        const here = e.target.closest && e.target.closest('.ribs a.nv');
        if (!here) return;
        const list = Array.from(document.querySelectorAll('.ribs a.nv:not(.locked)')), i = list.indexOf(here);
        const to = e.key === 'Home' ? 0 : e.key === 'End' ? list.length - 1 : (i + (e.key === 'ArrowRight' ? 1 : -1) + list.length) % list.length;
        e.preventDefault();
        list[to].focus();
    });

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

/* views/rail.js: the parts of the shell every screen shares: the top strip, the left rail (nav, the You card with dials, purse,
   paper-doll and belt), the foot of the context column (the day strip, the decision clock, the feed), and the drawings
   other screens reuse: G.ui.minimap(s), G.ui.mapSvg(s), G.ui.dayStrip(s). A lane draws its own right column in its view's `right`;
   the shell appends the foot to it. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data;

    // ---- the strip ----------------------------------------------------------------------------------------------
    G.strip = (s) => html`<a class="brand" href="#/here">Aincrad</a><span class="tag">prototype</span>
        <span class="where">${s.seat ? html`${fmt.stamp(s.t)} · ${ui.place(s.loc)}` : 'Day 0 · 18:00 · not yet seated'}</span><span class="sp"></span>
        ${s.seat && !s.dead ? html`<span class="stripclock" data-tip="The decision clock\nWhen it runs out your standing policy answers for you.">${s.fight ? 'your habit moves in' : 'your policy answers in'} <span class="meter" data-clockbar style="--share:100"></span> <span data-clocklabel></span></span>` : ''}
        <button type="button" class="btn quiet" data-open="search" data-tip="Find a person, place or thing you know\n(press / anywhere)">Find</button>
        <a href="screens.html" class="more-link" data-tip="The static mocks this prototype is drawn from">static mocks</a>
        <button type="button" class="btn quiet" data-do="reset" data-tip="Start over: deal the person again">reset</button>`;

    // ---- the left rail ------------------------------------------------------------------------------------------
    const SLOTS = [['head', 'Head', 'a-head'], ['arms', 'Arms', 'a-arms'], ['torso', 'Torso', 'a-torso'], ['weapon', 'Weapon', 'a-weapon'], ['shield', 'Shield', 'a-shield'], ['legs', 'Legs', 'a-legs']];
    function doll(s) {
        return html`<div class="doll" aria-label="What is worn">${SLOTS.map(([key, label, area]) => {
            const name = s.equipment[key], it = name && D().items[name];
            const wear = key === 'weapon' && name ? `\nDurability ${s.weaponWear} / 100` : '';
            return html`<span class="slot ${name ? 'worn' : 'empty'}" style="grid-area:${area}" data-tip="${label}: ${name || 'nothing'}${wear}"${name ? html` data-rarity="${/Practice /.test(name) ? 'poor' : 'common'}"` : ''} tabindex="0">${name ? ui.icon(it && it.icon) : raw('')}</span>`;
        })}</div>`;
    }
    function belt(s) {
        const places = D().start.beltPlaces, held = s.belt.filter((b) => b.qty > 0);
        return html`<div class="belt" aria-label="The belt">${Array.from({ length: places }, (_, i) => {
            const b = held[i], it = b && D().items[b.item];
            return b ? html`<span class="slot worn" data-rarity="common" data-tip="${b.item} ×${b.qty}\nOn the belt: in reach in a fight" tabindex="0">${ui.icon(it && it.icon)}<b>${b.qty}</b></span>` : html`<span class="slot empty" data-tip="A place on the belt, empty"></span>`;
        })}</div>`;
    }
    G.rail = (s, route) => {
        const here = G.navFor[route.name] || route.name;
        const item = (n) => {
            const count = n.count ? n.count(s) : 0;
            const built = !G.stubs || !G.stubs[n.id] || G.views[n.id] !== G.stubs[n.id].view;
            return html`<a href="${n.hash}" class="${n.id === here ? 'here' : ''}${built ? '' : ' unbuilt'}"${s.fight && n.id !== 'here' ? ' tabindex="-1"' : ''}${built ? '' : html` data-tip="Not built yet"`}>${n.label}${count ? html` <span class="count">${count}</span>` : ''}</a>`;
        };
        const capped = !D().levels[s.level + 1];
        const conditions = s.conditions.filter((c) => c.until > s.t).map((c) => D().conditions[c.key]).filter(Boolean);
        const hurt = s.injuries.map((i) => `${i.part.replace(/-/g, ' ')}${i.wound ? ' (' + i.wound + ')' : ''}`);
        const used = G.packPlaces ? G.packPlaces(s).used : 1 + s.pack.length;
        return html`<nav class="side" aria-label="Screens">${G.nav.filter((n) => n.group === 'main').map(item)}<span class="rule"></span>${G.nav.filter((n) => n.group === 'more').map(item)}</nav>
        <section class="you" aria-label="You">
            <div class="name">${ui.ref('player', D().me.name, { tier: 0, tip: `${D().me.name}\nLevel ${s.level}\n${D().me.outside}` })}</div>
            <div class="sub">${capped ? html`Level ${s.level} · ${fmt.n(s.xp)} XP` : html`Level ${s.level} · ${fmt.n(s.xp)} of ${fmt.n(s.xpNext)} XP`}</div>
            ${ui.meter('xp', capped ? 100 : (100 * s.xp) / s.xpNext, capped ? `Level ${s.level} is as far as the prototype's captured runs go` : `${fmt.n(s.xpNext - s.xp)} XP to level ${s.level + 1}`)}
            <div class="dials">${ui.dial({ label: 'Health', value: s.hp, max: s.hpMax, kind: 'hp', show: s.hp, tip: `Health ${s.hp} / ${s.hpMax}` })}${ui.dial({ label: 'Fatigue', value: s.fatigue, max: 1000, kind: 'fatigue', show: s.fatigue, tip: `Fatigue ${s.fatigue} / 1,000` })}${ui.dial({ label: 'Stress', value: s.stress, max: 100, kind: 'stress', show: s.stress, tip: `Stress ${s.stress} / 100` })}</div>
            <div class="purse"><small>Purse</small>${ui.col(s.col)}</div>
            <div class="gearbox">${doll(s)}<div class="belt-wrap"><small>Belt</small>${belt(s)}<small class="places" data-tip="Places in the pack: the weapon in hand, then what is carried">Pack ${used} of ${D().start.packPlaces}</small></div></div>
            ${conditions.length ? html`<div class="pills">${conditions.map((c) => html`<span class="pill" data-tip="${c.title}\n${c.text}">${c.title}</span>`)}</div>` : ''}
            ${hurt.length ? html`<div class="pills">${hurt.slice(0, 4).map((h) => html`<span class="pill bad" data-tip="Hurt: ${h}">${h}</span>`)}${hurt.length > 4 ? html`<span class="pill bad">+${hurt.length - 4}</span>` : ''}</div>` : ''}
        </section>`;
    };

    // ---- a body diagram: the parts of a person, the hurt ones filled. Parts are the pack's names (torso, left-arm, right-leg...). ----
    const BODY = { head: ['circle', 30, 11, 9], neck: ['rect', 26, 20, 8, 6], torso: ['rect', 17, 26, 26, 38], 'left-arm': ['rect', 5, 28, 8, 30], 'right-arm': ['rect', 47, 28, 8, 30], 'left-hand': ['circle', 9, 63, 4.5], 'right-hand': ['circle', 51, 63, 4.5], 'left-leg': ['rect', 18, 66, 10, 46], 'right-leg': ['rect', 32, 66, 10, 46], 'left-eye': ['circle', 26.5, 10, 2.2], 'right-eye': ['circle', 33.5, 10, 2.2] };
    ui.body = (injuries) => {
        const hurt = new Map();
        injuries.forEach((i) => hurt.set(i.part, [...(hurt.get(i.part) || []), i.wound || 'hurt']));
        const draw = (part) => {
            const [shape, a, b, c, d] = BODY[part], tip = hurt.has(part) ? `${part.replace(/-/g, ' ')}\n${hurt.get(part).join(', ')}` : part.replace(/-/g, ' ');
            const cls = `part${hurt.has(part) ? ' hurt' : ''}${part.endsWith('-eye') ? ' eye' : ''}`;
            return shape === 'circle' ? html`<circle class="${cls}" cx="${a}" cy="${b}" r="${c}" data-tip="${tip}" tabindex="0"/>` : html`<rect class="${cls}" x="${a}" y="${b}" width="${c}" height="${d}" rx="4" data-tip="${tip}" tabindex="0"/>`;
        };
        const unknown = [...hurt.keys()].filter((p) => !BODY[p]);
        return html`<figure class="body"><svg viewBox="0 0 60 116" role="img" aria-label="Where it hurts">${['torso', 'left-arm', 'right-arm', 'left-leg', 'right-leg', 'neck', 'head', 'left-hand', 'right-hand', 'left-eye', 'right-eye'].map(draw)}</svg>
            <figcaption>${hurt.size ? [...hurt.keys()].map((p) => p.replace(/-/g, ' ')).join(', ') : 'unhurt'}${unknown.length ? ` (${unknown.join(', ')} not drawn)` : ''}</figcaption></figure>`;
    };

    // ---- the foot of the context column ---------------------------------------------------------------------------
    ui.dayStrip = (s) => {
        const day = fmt.day(s.t), start = day * 1440, now = s.t - start;
        const windows = s.messages.filter((m) => m.state === 'proposed' && m.end !== null && m.end > start && m.start < start + 1440)
            .map((m) => html`<rect class="win" x="${Math.max(0, m.start - start) / 1440 * 100}" width="${(Math.min(1440, m.end - start) - Math.max(0, m.start - start)) / 1440 * 100}" y="14" height="6"><title>${D().peopleNames[m.frm]}'s proposal is open</title></rect>`);
        return html`<figure class="daystrip"><svg viewBox="0 0 100 34" preserveAspectRatio="none" role="img" aria-label="The day">
            <rect class="track" x="0" y="14" width="100" height="6" rx="3"/>${windows}
            ${[0, 6, 12, 18, 24].map((h) => html`<line x1="${h / 24 * 100}" x2="${h / 24 * 100}" y1="12" y2="22"/>`)}
            <line class="needle" x1="${now / 1440 * 100}" x2="${now / 1440 * 100}" y1="6" y2="26"/></svg>
            <div class="ticks"><span>00</span><span>06</span><span>12</span><span>18</span><span>24</span></div><figcaption>Day ${day} · ${fmt.clock(s.t)}. Open proposals shade the strip.</figcaption></figure>`;
    };
    G.ctxFoot = (s, route) => {
        if (s.dead) return '';
        const left = G.clockLeft(), total = s.fight ? G.fightClockMs : G.clockMs;
        const clockText = s.fight ? `The fight runs on. If no answer comes your habit takes the move: you leave below ${s.policy.retreat_below / 10}% of your health.`
            : `The realm moves on. If no answer comes your standing policy rests you on a ${s.policy.lodging === 'rough' ? 'rough bed' : s.policy.lodging}.`;
        const feed = s.feed.slice(-9).reverse();
        return html`<section class="section ctxfoot"><h2>The clock</h2>${ui.dayStrip(s)}
            <div class="clock"><span class="meter" data-clockbar style="--share:${left === null ? 0 : Math.round(100 * left / total)}"></span><span><span data-clocklabel>${left === null ? '' : Math.ceil(left / 1000) + ' s'}</span> ${clockText}</span></div>
            <p class="expire"><button type="button" class="btn quiet" data-do="expire">${s.fight ? 'Let your habit take the move' : 'Let the clock run out'}</button> <button type="button" class="btn quiet${G.paused ? ' on' : ''}" data-do="hold" data-tip="Prototype only: hold the decision clock while you read a screen">${G.paused ? 'Clock held' : 'Hold the clock'}</button></p></section>
            <section class="section feed"><h2>What just happened</h2>${feed.length ? feed.map((f) => html`<div class="row dated k-${f.kind || 'event'}"><span class="when">${fmt.day(f.t) === fmt.day(s.t) ? '' : 'D' + fmt.day(f.t) + ' '}${fmt.clock(f.t)}</span><span class="detail">${f.text}</span></div>`) : html`<p class="unheard">Nothing yet.</p>`}<a class="more" href="#/journal">The journal</a></section>`;
    };

    // ---- the map drawing: where the person has been, the ways they know, the gates barred ----------------------------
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
    ui.minimap = (s) => html`<section class="section minimap"><h2>The map <span class="aside">${s.stood.length} stood in, ${Math.max(0, ui.mapGraph(s).shown.size - s.stood.length)} more known</span></h2><div class="figure map">${ui.mapSvg(s)}<div class="caption">${s.stood.includes(0) ? 'Nine gates to other floors lead from the town, barred when last seen. ' : ''}Click a place to walk there.</div></div><a class="more" href="#/map">The whole map</a></section>`;
})();

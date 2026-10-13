/* router.js: hash routes, the three-column shell, and the contract every screen is written to.

   ROUTES are URL hashes: '#/here', '#/travel', '#/fight', '#/people/55?tab=ties'. A route is `name[/param...][?k=v]`.
   A SCREEN is registered as  G.views.<name> = (s, route) => ({ main, right, title, bare })  where
       s       the state (read it; change it only through G.act)
       route   { name, path: ['55'], query: { tab: 'ties' } }
       main    HTML for the centre column, the decision (write it with G.ui.html; see ui.js)
       right   RETIRED: the right column is the day's log (G.dayLog) on every screen. A view that still returns `right` has it flowed under its main
               until its lane moves it into the centre.
       title   the document title;   bare: true draws no rail and no context column (arrival, the end screens)
   A view is a pure function of the state: it must not change anything. Buttons call G.act(name, args) through data-act.
   A screen shows the refusal of its own act with G.failureBox(route) (an accent block; the refusal clears on the next successful act).

   NAV. G.nav is the left rail's list (at most seven); each item { id, label, glyph, hash, count?: (s) => n }. The screens not in the rail are
   reached from where they live (G.reach, below, and the tiles of each screen). A lane that builds a screen replaces its stub by assigning
   G.views[id]; nothing else changes. G.stubs lists the screens nobody has built.

   LAYOUTS (contextual sidebars). A view may return { main, left, right, rightTitle, layout }. `layout` is 'normal' (the default: left = the rail, nav and the You card; right =
   the day log), 'focus' (the rail becomes a slim bar of the twelve places that still open on click and does not take room; the left column is the view's `left` panel if it gives
   one and is gone if not; the right column is the view's `right` panel, with the day log one tab away ('Log | Day', also a button in the strip), or the day log if it gives none)
   or 'wide' (both sidebars slim, the stage takes the window: for maps and dungeons). The default for a route is G.layouts[route]; a view's own `layout` wins. The layout is
   decided per route, so the columns change at a route change and animate; nothing re-flows under the reader. Build the panels with ui.sidePanel(title, body) and
   ui.sideTabs([{id, label, body}], key); keep them to their column (ui.pager, ui.tail, ui.bar): nothing scrolls. 'dungeon' and 'dungeon-fight' are listed for when those
   screens exist (they do not yet).
   STABILITY. G.render draws with ui.morph, not innerHTML: a node that is still there keeps its scroll, focus, hover, animation and picture. Give a data-key to anything that can
   move within its parent (rows of a list); controls are matched by their act, ref, ui patch or link; never reuse a key within one parent. Entrance classes ('enter', 'fresh') are
   added only to genuinely new nodes and come off on animationend; do not add animations that replay on every draw. Size things by reserved space (min-height, tabular figures,
   fixed icon sizes), not by their content. No layout property animates (no CSS transition or animation on width, height, margin, padding, gap, top, left, grid columns or font size);
   html.resizing (set by ui.calm during a resize and for 200 ms after, and at a layout switch) turns every transition and animation off.
   NOTHING SCROLLS AND NOTHING IS PAGED. html and body do not scroll, the stage is a flex column with a fixed height, and nothing may exceed its region: a list is a ui.pager (or
   ui.pagedTable), a log a ui.tail: each shows the items that fit and one visible button, 'All 34 people', that opens a modal with EVERY item in columns (no page numbers, no
   counters); categories are ui.tabs; density steps down by custom properties at 860 and 760 px. Every action is a visible button: there is no 'More'.
   test-fit.html fails any route that scrolls, overflows or clips at 1280x720, 1440x900 and 1920x1080.

   GUARDS (the protocol's shape): not seated -> #/arrival; fallen -> #/death; a fight waiting -> #/fight (every other act is refused).
*/
(function () {
    'use strict';
    const G = (window.G = window.G || {});
    const ui = G.ui, { html, raw, esc } = ui, fmt = G.fmt;

    // THE RAIL: twelve places in three quiet groups, so it stays calm and fits at 720 px. A screen that is not here is reached from where it lives (Shop, Tavern and Make from
    // Here's tiles and the Pack; Explore from the Map; Propose from People).
    G.nav = [
        { id: 'here', label: 'Here', glyph: 'here', hash: '#/here', group: 'Play' },
        { id: 'map', label: 'Map', glyph: 'map', hash: '#/map', group: 'Play' },
        { id: 'journal', label: 'Journal', glyph: 'journal', hash: '#/journal', group: 'Play' },
        { id: 'messages', label: 'Messages', glyph: 'messages', hash: '#/messages', group: 'Play', count: (s) => s.messages.filter((m) => m.state === 'proposed').length },
        { id: 'you', label: 'You', glyph: 'you', hash: '#/you', group: 'You' },
        { id: 'pack', label: 'Pack', glyph: 'pack', hash: '#/pack', group: 'You' },
        { id: 'policy', label: 'Policy', glyph: 'policy', hash: '#/policy', group: 'You' },
        { id: 'mind', label: 'Mind', glyph: 'mind', hash: '#/mind', group: 'You' },
        { id: 'knowledge', label: 'Knowledge', glyph: 'knowledge', hash: '#/knowledge', group: 'You' },
        { id: 'people', label: 'People', glyph: 'people', hash: '#/people', group: 'World' },
        { id: 'home', label: 'Home', glyph: 'home', hash: '#/home', group: 'World' },
        { id: 'realm', label: 'Realm', glyph: 'realm', hash: '#/realm', group: 'World' },
    ];
    // Which rail item lights for which route: a screen that is not in the rail belongs to the one it is reached from.
    G.navFor = { travel: 'here', hunt: 'here', fight: 'here', result: 'here', rest: 'here', shop: 'here', tavern: 'here', make: 'here', explore: 'map', propose: 'people', waiting: 'here', away: 'here', history: 'realm', end: 'realm' };

    // SCREENS WITHOUT A TILE OF THEIR OWN. Nothing is hidden behind a click, so a screen that should offer a place that is neither in the rail nor a tile of its own is given a
    // visible row of tiles (G.reach[route] returns [{label, glyph, hash, tip}]) at the head of its stage. The Pack offers the Shop and Make; nothing else needs it.
    const to = (label, glyph, hash, tip) => ({ label, glyph, hash, tip });
    G.reach = {
    };

    // THE LAYOUT OF A ROUTE (a view's own `layout` wins). Only the exceptions are listed; everything else is 'normal'.
    G.layouts = { fight: 'focus', dungeon: 'wide', 'dungeon-fight': 'focus' };

    G.parse = (hash) => {
        const [pathPart, queryPart] = (hash || '').replace(/^#\/?/, '').split('?');
        const path = pathPart.split('/').filter(Boolean);
        const query = Object.fromEntries(new URLSearchParams(queryPart || ''));
        return { name: path[0] || '', path: path.slice(1), query };
    };
    G.route = () => G.parse(location.hash);

    // The refusal of an act, shown where it was tried.
    G.failureBox = (route) => {
        const f = G.state.failure;
        if (!f || f.route !== '#/' + route.name) return '';
        return ui.now(f.text, f.detail, ui.link('#/here', 'Back to the place', { btn: true }));
    };

    function guard(s, route) {
        if (!s.seat) return route.name === 'arrival' || route.name === 'realm' ? null : '#/arrival';
        if (route.name === 'arrival') return '#/here';
        if (s.dead) return route.name === 'death' || route.name === 'realm' || route.name === 'end' ? null : '#/death';
        if (s.fight) return route.name === 'fight' ? null : '#/fight';
        if (route.name === 'fight' || route.name === 'death') return '#/here';
        if (route.name === 'result' && !s.result) return '#/here';
        if (route.name === '') return '#/here';
        return null;
    }

    G.render = () => {
        const s = G.state;
        if (!s || !G.data) return;
        const route = G.route();
        const redirect = guard(s, route);
        if (redirect) { location.replace(redirect); return; }
        const view = G.views[route.name] || ((st) => ({ main: ui.stub(route.name, 'Nowhere', `There is no screen called "${route.name}".`) }));
        let out;
        try { out = view(s, route) || {}; } catch (e) { out = { main: html`<h1 class="display">This screen broke</h1><div class="now"><div class="say">${e.message}</div><div class="detail">${String(e.stack || '').split('\n').slice(0, 3).join(' / ')}</div></div>` }; console.error(e); }
        document.title = `${out.title || route.name} · Aincrad`;
        const app = document.getElementById('app');
        const routeChanged = ui.lastRoute !== undefined && ui.lastRoute !== route.name;
        app.dataset.route = route.name;
        app.dataset.bare = out.bare ? '1' : '';
        if (routeChanged) Object.keys(ui.state).forEach((k) => { if (/^(ft|pg):/.test(k)) delete ui.state[k]; }); // a new screen starts at its first page
        // The layout of the screen: the table below, a view's own `layout` over it. It is decided per route, so the columns change at a route change and not under the reader.
        const layout = out.bare ? 'normal' : out.layout || G.layouts[route.name] || 'normal';
        const tabbed = layout === 'focus' && !!out.right;
        G.sideTabbed = tabbed;
        if (app.dataset.layout && app.dataset.layout !== layout) ui.calm(300); // the columns change at a route change: nothing slides
        app.dataset.layout = layout;
        ui.morph(document.getElementById('strip'), String(G.strip(s)));
        if (out.bare) {
            app.dataset.left = '0';
            ui.morph(app, `<main class="stage bare">${out.main}</main>`);
        } else {
            const reach = G.reach[route.name], main = String(out.main);
            const also = reach ? html`<div class="also">${reach(s).map((i) => ui.verb(i.label, { ...i, cls: 'sm' }))}</div>` : '';
            // A screen that still returns `right` in a normal layout (a lane that has not adopted this) has it flowed under its main, so nothing it offers is lost.
            const moved = out.right && layout === 'normal' ? `<div class="flowed">${out.right}</div>` : '';
            const hasLeft = layout === 'normal' || (layout === 'focus' && !!out.left);
            app.dataset.left = hasLeft ? '1' : '0';
            const left = layout === 'normal' ? G.rail(s, route) : hasLeft ? String(out.left) : '';
            const right = layout === 'wide' ? G.dayLogSlim(s) : tabbed ? ui.sideTabs([{ id: 'view', label: out.rightTitle || 'Log', body: out.right }, { id: 'day', label: 'Day', body: G.dayLog(s) }], 'side') : G.dayLog(s);
            ui.morph(app, `<aside class="slimbar"${layout === 'normal' ? ' hidden' : ''} data-key="slim">${layout === 'normal' ? '' : G.railSlim(s, route)}</aside><aside class="lcol ${layout === 'normal' ? 'rail' : 'lpanel'}" data-key="lcol" aria-label="${layout === 'normal' ? 'You' : 'Side panel'}">${left}</aside><main class="stage" id="stage">${also}${main}${moved}</main><aside class="ctx${layout === 'wide' ? ' slim' : ''}" data-key="ctx" aria-label="The day's log">${right}</aside>`);
        }
        ui.closeTipIfGone();
        // The light of the hour behind the page, and a soft entrance when the screen changes (not when it is merely redrawn).
        document.body.dataset.phase = s.seat ? ui.dayPhase(s.t) : 'dusk';
        const stageEl = app.querySelector('.stage');
        if (stageEl && routeChanged) stageEl.classList.add('enter');
        ui.lastRoute = route.name;
        ui.fit();
        ui.settle();
        G.tick();
    };

    window.addEventListener('hashchange', () => {
        ui.state.gates = false;
        if (G.state && G.state.failure && G.state.failure.route !== '#/' + G.route().name) { G.state.failure = null; G.save(); }
        G.render();
    });

    document.addEventListener('click', (e) => {
        const el = e.target.closest && e.target.closest('[data-do]');
        if (!el) return;
        e.preventDefault();
        if (el.dataset.do === 'reset') G.reset();
        if (el.dataset.do === 'expire') G.expire();
        if (el.dataset.do === 'hold') { G.paused = !G.paused; G.render(); }
    });

    // `index.html?play=take-seat;travel:to=1;hunt:hours=1;battle-move:ability=slash` starts a fresh run and plays those acts first
    // (a click path as a link: for a lane's screenshots and bug reports). Arguments are k=v pairs, numbers stay numbers;
    // `go:route=travel` moves to that screen first, so a refusal is shown where it was tried; `ui:more=here` sets a screen-local choice (an open tray, a stepper).
    G.playScript = (text) => {
        G.state = G.fresh(); G.boot(G.state);
        const results = [];
        for (const step of text.split(';').filter(Boolean)) {
            const [name, rest] = [step.split(':')[0], step.split(':').slice(1).join(':')];
            const args = {};
            (rest || '').split(',').filter(Boolean).forEach((kv) => { const [k, v] = kv.split('='); args[k] = v === 'true' ? true : v === 'false' ? false : /^-?\d+$/.test(v) ? Number(v) : v; });
            // `edit:fight.vit=1` sets a number in the state (for a screenshot of a state that is hard to reach: a person nearly down).
            if (name === 'edit') { Object.entries(args).forEach(([path, v]) => { const keys = path.split('.'); const last = keys.pop(); keys.reduce((o, k) => o[k], G.state)[last] = v; }); G.save(); results.push([name, { ok: true }]); continue; }
            if (name === 'ui') { Object.assign(G.ui.state, args); results.push([name, { ok: true }]); continue; } // `ui:more=here` opens a tray, `ui:huntHours=2` sets a stepper
            if (name === 'go') { location.hash = '#/' + args.route; results.push([name, { ok: true }]); continue; } // the screen the next act is tried on
            results.push([name, G.act(name, args)]);
        }
        return results;
    };

    G.start = () => {
        const play = new URLSearchParams(location.search).get('play');
        const wanted = location.hash;
        if (play) { G.playScript(play); G.paused = true; if (wanted) location.hash = wanted; }
        else { G.state = G.load() || G.fresh(); if (!G.state.messages.length) G.boot(G.state); }
        G.save();
        if (!location.hash || location.hash === '#') location.replace(G.state.seat ? '#/here' : '#/arrival');
        G.render();
        setInterval(G.tick, 500);
        // `?sheet=place:1;item:Herbal Draught` opens those sheets, stacked in that order (a screenshot of what a click shows).
        const sheets = new URLSearchParams(location.search).get('sheet');
        if (sheets) setTimeout(() => sheets.split(';').forEach((spec) => { const i = spec.indexOf(':'); G.sheet(spec.slice(0, i), spec.slice(i + 1)); }), 200);
        // `?tip=.ref` opens the tooltip of the first match (a screenshot of what a hover shows).
        const tip = new URLSearchParams(location.search).get('tip');
        if (tip) setTimeout(() => { const el = document.querySelector(tip); if (el) { const r = el.getBoundingClientRect(); el.dispatchEvent(new PointerEvent('pointerover', { bubbles: true, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 })); } }, 300);
    };
})();

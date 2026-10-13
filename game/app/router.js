/* router.js: hash routes, the open folio, and the contract every screen is written to.

   ROUTES are URL hashes: '#/here', '#/travel', '#/fight', '#/people/55?tab=ties'. A route is `name[/param...][?k=v]`.
   A SCREEN is registered as  G.views.<name> = (s, route) => ({ ...props })  where
       s       the state (read it; change it only through G.act)
       route   { name, path: ['55'], query: { tab: 'ties' } }
   A view is a pure function of the state: it must not change anything. Buttons call G.act(name, args) through data-act (or a ui.line with act+args).

   THE FOLIO. There is no app frame. The whole window is an open book: twelve ribbon bookmarks across its head, a LEFT leaf (the plate, then what the view keeps
   there, by default the day's diary), a RIGHT leaf (the present: the kind line, the title, the story, the lines and forks), the sundial at the gutter and the
   gauges of the body in the foot of each leaf. The shell draws everything but the contents of the leaves. A PORTED view returns these props (all but `main` optional):

       title      the document title (plain text)
       kind       the kind line above the title: text or html ('Today · floor 1 · town · danger level 0')
       heading    the 32 px title: text or html. Returning `heading` (or `plate`) is what marks a view as PORTED: the shell then draws kind, heading and the
                  ornament above `main`, and the folio's component styles (app-folio.css: lines, forks, pills, gauges) apply in both leaves
       main       html for the right leaf under the title: ui.story(...), ui.line(...) runs, ui.fork(...), tables. It is a flex column the height of the leaf
                  above its foot: a list that may be long is a ui.pager / ui.pagedTable / ui.tail (class `fill`), which show what fits and one 'All <things>' button
       plate      the picture of the moment at the head of the left leaf: ui.plate({place | scene, ...}); omit it for none
       left       html for the left leaf under the plate. Omitted: the day's diary (ui.diary). Give your own ('Here with you', the foe's beat and log, belongings)
                  and put ui.diary(s) in it where the day belongs; it is a `fill` region, like any list
       footL      the gauges in the left foot: ui.gauges([...], {title}); omitted: the body (health, fatigue, stress and the conditions); false: none
       footR      the gauges in the right foot; omitted: experience, blade and purse; false: none
       tone       the kind of the page, which tints its initial and its plate frame: 'place' (default) | 'battle' | 'player' | 'item' | 'start'
       until      a minute the view is about to spend the day up to (a night's sleep): the sundial draws the stretch between now and then
       shut       the book is shut: ribbons dimmed and not walked, the sundial says 'not begun' ('begin') or 'fallen' ('end', and the plate is drained of colour)

   A view returns html with ui.html (see ui.js). `main` is inside `main.page.recto#stage`; the left leaf's content is inside `.lbody`. Regions are matched by
   data-key and by their place when the folio is drawn (ui.morph), so a redraw changes only what changed.

   THE SHIM (until a lane ports its views). A view that returns neither `heading` nor `plate` is drawn as it always was: its `main` fills the right leaf (it draws its
   own kind line and h1.display), its old `left` and `right` panels, if it returns any, are set side by side in the left leaf (no plate, no diary), and if it
   returns none the left leaf is a small plate of the place and the day's diary. `bare: true` shuts the book. `layout`, `rightTitle` and the focus and wide layouts
   are gone: everything is a spread. The old class vocabulary keeps its old look in such a view; the folio's classes (.go, .pill, .letter, .lede with an .initial...)
   apply only in a ported view (they sit under `.ported`). To port a view, read the 'Folio' section of README.md.

   NAV. G.nav is the ribbons; each item { id, label, glyph, group: 'play' | 'you' | 'world', hash, tip, count?: (s) => n }. A screen that is not a ribbon belongs to the
   one it is reached from (G.navFor, below), which hangs longer while it is open. A lane that builds a screen replaces its stub by assigning G.views[id].
   G.reach[route] (optional) returns [{label, glyph, hash, tip}] drawn as a row of tiles at the head of the right leaf, for a place that has no ribbon or line of its own.

   STABILITY. G.render draws with ui.morph, not innerHTML: a node that is still there keeps its scroll, focus, hover, animation and picture. Give a data-key to anything that
   can move within its parent (rows of a list); controls are matched by their act, ref, ui patch or link; never reuse a key within one parent. Entrance classes ('enter',
   'fresh') are added only to genuinely new nodes and come off on animationend; do not add animations that replay on every draw. Size things by reserved space (min-height,
   tabular figures, fixed icon sizes), not by their content. No layout property animates; html.resizing (set by ui.calm during a resize and for 200 ms after) turns every
   transition and animation off. The folio's metrics step by the window (1280 x 720, 1440 x 900, 1920 x 1080) through custom properties; nothing is scaled.
   NOTHING SCROLLS AND NOTHING IS PAGED. html and body do not scroll, a leaf is a flex column with a fixed height, and nothing may exceed its region: a list is a ui.pager (or
   ui.pagedTable), a log a ui.tail: each shows the items that fit and one visible button, 'All 34 people', that opens a modal with EVERY item in columns (no page numbers, no
   counters). Every action is a visible button: there is no 'More'. test-fit.html fails any route that scrolls, overflows or clips at 1280x720, 1440x900 and 1920x1080.

   GUARDS (the protocol's shape): not seated -> #/arrival; fallen -> #/death; a fight waiting -> #/fight (every other act is refused).
*/
(function () {
    'use strict';
    const G = (window.G = window.G || {});
    const ui = G.ui, { html, raw, esc } = ui, fmt = G.fmt;

    // THE RIBBONS: twelve places in three colours, so they stay calm and fit at 720 px. A screen that is not here is reached from where it lives (Shop, Tavern and Make from
    // Here's lines and the Pack; Explore from the Map; Propose from People).
    G.nav = [
        { id: 'here', label: 'Here', glyph: 'here', hash: '#/here', group: 'play', tip: 'Here\nThe place you stand in: who is here, what it offers, the ways out.' },
        { id: 'map', label: 'Map', glyph: 'map', hash: '#/map', group: 'play', tip: 'Map\nThe places you have stood in and the ways you know.' },
        { id: 'journal', label: 'Journal', glyph: 'journal', hash: '#/journal', group: 'play', tip: 'Journal\nWhat you have done, in the pack’s own words.' },
        { id: 'messages', label: 'Messages', glyph: 'messages', hash: '#/messages', group: 'play', tip: 'Messages\nWhat people ask of you, what you promised, what is offered.', count: (s) => s.messages.filter((m) => m.state === 'proposed').length },
        { id: 'you', label: 'You', glyph: 'you', hash: '#/you', group: 'you', tip: 'You\nYour sheet: the life so far, who is closest, what you were dealt.' },
        { id: 'pack', label: 'Pack', glyph: 'pack', hash: '#/pack', group: 'you', tip: 'Pack\nWhat you wear and what you carry.' },
        { id: 'policy', label: 'Policy', glyph: 'policy', hash: '#/policy', group: 'you', tip: 'Policy\nWhat acts for you when you do not answer.' },
        { id: 'mind', label: 'Mind', glyph: 'mind', hash: '#/mind', group: 'you', tip: 'Mind\nWhat you have in mind.' },
        { id: 'knowledge', label: 'Knowledge', glyph: 'knowledge', hash: '#/knowledge', group: 'you', tip: 'Knowledge\nWhat you know, and how sure you are of it.' },
        { id: 'people', label: 'People', glyph: 'people', hash: '#/people', group: 'world', tip: 'People\nWho you know, and what you are to each other.' },
        { id: 'home', label: 'Home', glyph: 'home', hash: '#/home', group: 'world', tip: 'Home\nA place of your own.' },
        { id: 'realm', label: 'Realm', glyph: 'realm', hash: '#/realm', group: 'world', tip: 'Realm\nThe world as a person may know it.' },
    ];
    // Which ribbon hangs longer for which route: a screen that is not a ribbon belongs to the one it is reached from.
    G.navFor = { travel: 'here', hunt: 'here', fight: 'here', result: 'here', rest: 'here', shop: 'here', tavern: 'here', make: 'here', explore: 'map', propose: 'people', waiting: 'here', away: 'here', history: 'realm', end: 'realm', arrival: 'here', death: 'here' };

    // SCREENS WITHOUT A LINE OF THEIR OWN. Nothing is hidden behind a click, so a screen that should offer a place that is neither a ribbon nor a line of its own is
    // given a visible row of tiles (G.reach[route] returns [{label, glyph, hash, tip}]) at the head of its right leaf.
    G.reach = {};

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
        if (routeChanged) Object.keys(ui.state).forEach((k) => { if (/^(ft|pg):/.test(k)) delete ui.state[k]; }); // a new screen starts at its first page
        const folio = G.folio(s, route, out);
        const tone = out.tone || (route.name === 'fight' ? 'battle' : 'place');
        app.dataset.route = route.name;
        app.dataset.bare = folio.shut ? '1' : '';
        app.dataset.spread = folio.wide ? 'wide' : '';
        app.className = `folio${folio.ported ? ' ported' : ''}${folio.shut === 'end' && s.dead ? ' dead' : ''}`;
        // The sky of the hour washes the book, and the kind of the page tints its initial and its plate frame.
        const phase = s.seat ? ui.dayPhase(s.t) : 'dusk';
        document.body.dataset.phase = phase;
        document.body.className = `t-${phase} k-${tone}`;
        // The leaves change proportion between a ported view and one that is not (a wide right leaf): nothing slides when they do.
        const spread = folio.ported ? 'ported' : folio.wide ? 'wide' : 'plain';
        if (ui.lastSpread !== undefined && ui.lastSpread !== spread) ui.calm(300);
        ui.lastSpread = spread;
        ui.morph(app, String(folio.markup));
        ui.morph(document.getElementById('runfoot'), String(G.runfoot(s, folio.shut)));
        ui.closeTipIfGone();
        // A soft entrance when the screen changes (not when it is merely redrawn).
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

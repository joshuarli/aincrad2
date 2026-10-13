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

   GUARDS (the protocol's shape): not seated -> #/arrival; fallen -> #/death; a fight waiting -> #/fight (every other act is refused).
*/
(function () {
    'use strict';
    const G = (window.G = window.G || {});
    const ui = G.ui, { html, raw, esc } = ui, fmt = G.fmt;

    G.nav = [
        { id: 'here', label: 'Here', glyph: 'here', hash: '#/here' },
        { id: 'map', label: 'Map', glyph: 'map', hash: '#/map' },
        { id: 'people', label: 'People', glyph: 'people', hash: '#/people' },
        { id: 'pack', label: 'Pack', glyph: 'pack', hash: '#/pack' },
        { id: 'you', label: 'You', glyph: 'you', hash: '#/you' },
        { id: 'journal', label: 'Journal', glyph: 'journal', hash: '#/journal' },
        { id: 'messages', label: 'Messages', glyph: 'messages', hash: '#/messages', count: (s) => s.messages.filter((m) => m.state === 'proposed').length },
    ];
    // Which rail item lights for which route: a screen that is not in the rail belongs to the one it is reached from.
    G.navFor = { travel: 'here', hunt: 'here', fight: 'here', result: 'here', rest: 'here', shop: 'here', tavern: 'here', make: 'here',
        propose: 'people', knowledge: 'people', home: 'you', policy: 'you', mind: 'you', realm: 'you' };

    // WHERE THE OTHER SCREENS ARE REACHED FROM. The rail holds seven places; the rest are one tile away from where they belong. A route in G.reach
    // gets a 'More' tile (ui.moreTile) at the top of its stage unless its own view already draws one; the tile opens a tray of these.
    // The Here view builds its own tray (the verbs of the place), so it is not listed.
    const to = (label, glyph, hash, tip) => ({ label, glyph, hash, tip });
    G.reach = {
        you: () => [to('Policy', 'policy', '#/policy', 'What acts for you when you do not answer'), to('Mind', 'mind', '#/mind', 'What your temperament leans towards'), to('Knowledge', 'knowledge', '#/knowledge', 'What you hold to be true'), to('Home', 'home', '#/home', 'A place of your own'), to('Realm', 'realm', '#/realm', 'The world as a person may know it')],
        pack: (s) => [to('Shop', 'shop', '#/shop', 'Buy, sell or repair where you stand'), to('Make', 'make', '#/make', 'Cook or craft at a station')],
        people: () => [to('Knowledge', 'knowledge', '#/knowledge', 'What you hold to be true'), to('Tavern', 'talk', '#/tavern', 'Talk and trade rumors'), to('Propose', 'messages', '#/propose', 'Ask something of someone')],
    };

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
        ui.closeTip();
        document.title = `${out.title || route.name} · Aincrad`;
        const app = document.getElementById('app');
        app.dataset.route = route.name;
        app.dataset.bare = out.bare ? '1' : '';
        document.getElementById('strip').innerHTML = String(G.strip(s));
        if (out.bare) {
            app.innerHTML = `<main class="stage bare">${out.main}</main>`;
        } else {
            const reach = G.reach[route.name], main = String(out.main);
            const more = reach && !main.includes('more-tile') ? html`<div class="more-top">${ui.moreTile(route.name)}${ui.moreTray(route.name, reach(s))}</div>` : '';
            // The right column is the day's log on every screen. A screen that still returns `right` (a lane that has not adopted this) has it flowed under its
            // main, so nothing it offers is lost.
            const moved = out.right ? `<div class="flowed">${out.right}</div>` : '';
            app.innerHTML = `<aside class="rail" aria-label="You">${G.rail(s, route)}</aside><main class="stage" id="stage">${more}${main}${moved}</main><aside class="ctx" aria-label="The day's log">${G.dayLog(s)}</aside>`;
            const entries = app.querySelector('.daylog .entries');
            if (entries) {
                entries.scrollTop = ui.state.logDay === null || ui.state.logDay === undefined || ui.state.logDay >= fmt.day(s.t) ? entries.scrollHeight : 0;
                entries.dataset.shell = String(entries.scrollTop);
            }
        }
        // The light of the hour behind the page, and a soft entrance when the screen changes (not when it is merely redrawn).
        document.body.dataset.phase = s.seat ? ui.dayPhase(s.t) : 'dusk';
        const stageEl = app.querySelector('.stage');
        if (stageEl && ui.lastRoute !== undefined && ui.lastRoute !== route.name) stageEl.classList.add('enter');
        ui.lastRoute = route.name;
        ui.settle();
        G.tick();
    };

    window.addEventListener('hashchange', () => {
        ui.state.more = null; ui.state.gates = false; // an open tray belongs to the screen it was opened on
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

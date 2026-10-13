/* router.js: hash routes, the three-column shell, and the contract every screen is written to.

   ROUTES are URL hashes: '#/here', '#/travel', '#/fight', '#/people/55?tab=ties'. A route is `name[/param...][?k=v]`.
   A SCREEN is registered as  G.views.<name> = (s, route) => ({ main, right, title, bare })  where
       s       the state (read it; change it only through G.act)
       route   { name, path: ['55'], query: { tab: 'ties' } }
       main    HTML for the centre column, the decision (write it with G.ui.html; see ui.js)
       right   HTML for the always-on context column (who is here, the log, your purse...); the shell adds the feed and clock below it
       title   the document title;   bare: true draws no rail and no context column (arrival, the end screens)
   A view is a pure function of the state: it must not change anything. Buttons call G.act(name, args) through data-act.
   A screen shows the refusal of its own act with G.failureBox(route) (an accent block; the refusal clears on the next successful act).

   NAV. G.nav is the left rail's list; each item { id, label, hash, group: 'main'|'more', count?: (s) => n }. A lane that builds a
   screen replaces its stub by assigning G.views[id]; nothing else changes. G.stubs lists the screens nobody has built.

   GUARDS (the protocol's shape): not seated -> #/arrival; fallen -> #/death; a fight waiting -> #/fight (every other act is refused).
*/
(function () {
    'use strict';
    const G = (window.G = window.G || {});
    const ui = G.ui, { html, raw, esc } = ui;

    G.nav = [
        { id: 'here', label: 'Here', hash: '#/here', group: 'main' },
        { id: 'map', label: 'Map', hash: '#/map', group: 'main' },
        { id: 'pack', label: 'Pack', hash: '#/pack', group: 'main' },
        { id: 'you', label: 'You', hash: '#/you', group: 'main' },
        { id: 'people', label: 'People', hash: '#/people', group: 'main' },
        { id: 'messages', label: 'Messages', hash: '#/messages', group: 'main', count: (s) => s.messages.filter((m) => m.state === 'proposed').length },
        { id: 'journal', label: 'Journal', hash: '#/journal', group: 'main', count: (s) => s.journal.length },
        { id: 'knowledge', label: 'What you know', hash: '#/knowledge', group: 'main', count: (s) => s.beliefs.length },
        { id: 'mind', label: 'Mind', hash: '#/mind', group: 'main' },
        { id: 'policy', label: 'Policy', hash: '#/policy', group: 'more' },
        { id: 'shop', label: 'Shop', hash: '#/shop', group: 'more' },
        { id: 'tavern', label: 'Tavern', hash: '#/tavern', group: 'more' },
        { id: 'make', label: 'Make', hash: '#/make', group: 'more' },
        { id: 'home', label: 'Home', hash: '#/home', group: 'more' },
        { id: 'realm', label: 'The realm', hash: '#/realm', group: 'more' },
    ];
    // Which nav item lights for which route (a route name that is not a nav id belongs to the item it came from).
    G.navFor = { travel: 'here', hunt: 'here', fight: 'here', result: 'here', rest: 'here', propose: 'people' };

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
        document.title = `${out.title || route.name} · Aincrad (prototype)`;
        const app = document.getElementById('app');
        app.dataset.route = route.name;
        app.dataset.bare = out.bare ? '1' : '';
        document.getElementById('strip').innerHTML = String(G.strip(s));
        if (out.bare) {
            app.innerHTML = `<main class="stage bare">${out.main}</main>`;
        } else {
            app.innerHTML = `<aside class="rail" aria-label="You">${G.rail(s, route)}</aside><main class="stage" id="stage">${out.main}</main><aside class="ctx" aria-label="Context">${out.right || ''}${G.ctxFoot(s, route)}</aside>`;
        }
        G.tick();
    };

    window.addEventListener('hashchange', () => {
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
    // `go:route=travel` moves to that screen first, so a refusal is shown where it was tried.
    G.playScript = (text) => {
        G.state = G.fresh(); G.boot(G.state);
        const results = [];
        for (const step of text.split(';').filter(Boolean)) {
            const [name, rest] = [step.split(':')[0], step.split(':').slice(1).join(':')];
            const args = {};
            (rest || '').split(',').filter(Boolean).forEach((kv) => { const [k, v] = kv.split('='); args[k] = v === 'true' ? true : v === 'false' ? false : /^-?\d+$/.test(v) ? Number(v) : v; });
            // `edit:fight.vit=1` sets a number in the state (for a screenshot of a state that is hard to reach: a person nearly down).
            if (name === 'edit') { Object.entries(args).forEach(([path, v]) => { const keys = path.split('.'); const last = keys.pop(); keys.reduce((o, k) => o[k], G.state)[last] = v; }); G.save(); results.push([name, { ok: true }]); continue; }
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
        // `?tip=.ref` opens the tooltip of the first match (a screenshot of what a hover shows).
        const tip = new URLSearchParams(location.search).get('tip');
        if (tip) setTimeout(() => { const el = document.querySelector(tip); if (el) { const r = el.getBoundingClientRect(); el.dispatchEvent(new PointerEvent('pointerover', { bubbles: true, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 })); } }, 300);
    };
})();

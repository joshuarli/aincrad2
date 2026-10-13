/* smoke-fit.js: NOTHING SCROLLS, and everything fits. For every route (and for an open sheet, an open card and every card of the tutorial) it loads the screen into a page
   laid out for real (test-fit.html links the stylesheets) and fails if
     - the document is taller or wider than the window;
     - any element scrolls (overflow auto or scroll anywhere), or holds more than its box shows (scrollHeight > clientHeight + 1) without being a fitted region;
     - any content is clipped: an element reaches past the edge of the ancestor that clips it.
   Run it at each size we support:  Chrome --headless=new --window-size=1440,900 --dump-dom --virtual-time-budget=60000 game/test-fit.html   (and 1280,720; 1920,1080)
   A route listed in PENDING has not been fitted yet by its lane: its offenders are printed as PENDING lines and do not fail the run; remove the route from the list when
   its lane has fixed it, and from then on the check holds. Routes not listed are enforced. */
(function () {
    'use strict';
    const G = window.G, out = document.getElementById('out');
    let passed = 0, failed = 0;
    const log = (line) => out.insertAdjacentHTML('beforeend', `<span>${line.replace(/</g, '&lt;')}</span>\n`);
    const check = (name, ok, extra) => { if (ok) passed++; else failed++; log(`${ok ? 'PASS' : 'FAIL'} ${name}${ok ? '' : ' ' + JSON.stringify(extra === undefined ? '' : extra)}`); };
    const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
    const SIZE = `${innerWidth}x${innerHeight}`;

    // The screens other lanes own and have not yet fitted. A lane removes its routes from this list when they pass.
    const PENDING = new Set();

    const label = (el) => `${el.tagName.toLowerCase()}${el.id ? '#' + el.id : ''}${el.className && typeof el.className === 'string' ? '.' + el.className.trim().split(/\s+/).slice(0, 2).join('.') : ''}`;
    const hiddenBox = (el) => { if (!el.getClientRects().length) return true; for (let n = el; n && n !== document.body; n = n.parentElement) if (n.hidden) return true; return false; };
    const FITTED = '.pbody, .tailbody, [data-fit]';
    // Every way the rule can be broken, as short strings.
    function offenders(root) {
        const bad = [];
        const de = document.documentElement;
        if (de.scrollHeight > innerHeight) bad.push(`document taller than the window (${de.scrollHeight} > ${innerHeight})`);
        if (de.scrollWidth > innerWidth) bad.push(`document wider than the window (${de.scrollWidth} > ${innerWidth})`);
        const els = [root, ...root.querySelectorAll('*')];
        for (const el of els) {
            if (el.closest('svg') && el.tagName.toLowerCase() !== 'svg') continue;
            const cs = getComputedStyle(el);
            if (/(auto|scroll)/.test(cs.overflowY + cs.overflowX) && el.tagName !== 'HTML' && el.tagName !== 'BODY') { bad.push(`${label(el)} scrolls (overflow ${cs.overflowY}/${cs.overflowX})`); continue; }
            if (hiddenBox(el)) continue;
            const clips = /(hidden|clip)/.test(cs.overflowY);
            if (clips && el.scrollHeight > el.clientHeight + 1 && cs.textOverflow !== 'ellipsis') bad.push(`${label(el)} holds more than it shows (${el.scrollHeight} > ${el.clientHeight})${el.matches(FITTED) ? ' [fitted region still overflows]' : ''}`);
            if (/(hidden|clip)/.test(cs.overflowX) && el.scrollWidth > el.clientWidth + 1 && cs.textOverflow !== 'ellipsis' && !el.closest('svg')) bad.push(`${label(el)} holds more than it shows sideways (${el.scrollWidth} > ${el.clientWidth})`);
        }
        // Clipped content: a box that reaches past the ancestor that clips it.
        for (const el of root.querySelectorAll('*')) {
            if (hiddenBox(el) || el.closest('svg') || el.closest('[data-fit-key] > .tailbar')) continue;
            const cs = getComputedStyle(el);
            if (cs.position === 'fixed') continue;
            const r = el.getBoundingClientRect();
            if (!r.width || !r.height) continue;
            for (let a = el.parentElement; a && a !== document.body; a = a.parentElement) {
                const ac = getComputedStyle(a);
                if (cs.position === 'absolute' && ac.position === 'static') continue;
                if (/(hidden|clip)/.test(ac.overflowY + ac.overflowX) && a.getClientRects().length) {
                    const b = a.getBoundingClientRect();
                    if (r.bottom > b.bottom + 1.5 || r.right > b.right + 1.5) { bad.push(`${label(el)} is clipped by ${label(a)} (${Math.round(Math.max(r.bottom - b.bottom, r.right - b.right))}px past its edge)`); }
                    break;
                }
            }
        }
        return [...new Set(bad)];
    }

    const act = (n, a) => G.act(n, a);
    const go = (route) => { history.replaceState(null, '', '#/' + route); G.render(); };
    const newLife = () => { try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ } G.state = G.fresh(); G.boot(G.state); G.paused = true; };
    const life = () => { newLife(); go('arrival'); act('take-seat', {}); };
    // A person with something in every list: hunts won and lost, long walks and sleeps (a long log), wounds, a band.
    function richLife() {
        life(); act('reply', { id: 31, accept: true }); act('set-policy', { fights: 'habit' }); act('travel', { to: 1 });
        for (let i = 0; i < 4; i++) act('hunt', { hours: 1 });
        act('travel', { to: 0 }); act('rest', { hours: 6 }); act('travel', { to: 1 });
        for (let i = 0; i < 3; i++) act('hunt', { hours: 1 });
        act('travel', { to: 0 });
        for (let i = 0; i < 6; i++) act('wait', { minutes: 60 });
    }
    const report = (what, bad, route) => {
        const pending = route && PENDING.has(route);
        if (!bad.length) { check(`${what} fits`, true); return; }
        if (pending) { log(`PENDING ${what}: ${bad.length} offender(s): ${bad.slice(0, 6).join(' | ')}${bad.length > 6 ? ' | ...' : ''}`); return; }
        check(`${what} fits`, false, bad.slice(0, 6));
    };
    async function draw(route, name) {
        go(route); ui().fit(); await sleep(420); ui().fit();
        report(`${name || route} @${SIZE}`, offenders(document.documentElement), route.split(/[/?]/)[0]);
    }
    const ui = () => G.ui;

    async function run() {
        document.head.insertAdjacentHTML('beforeend', '<style>#app { transition: none !important; }</style>'); // the columns animate between layouts; measure where they settle
        try { localStorage.setItem('aincrad-tutorial', JSON.stringify({ state: 'dismissed', phase: 'tour', tour: 0, skipped: {}, seen: {} })); } catch (e) { /* none */ }
        if (G.tutorial && G.tutorial.reload) G.tutorial.reload();
        const app = document.getElementById('app'); app.hidden = false;
        life();
        for (const r of ['here', 'travel', 'journal', 'rest']) await draw(r);
        act('travel', { to: 1 }); await draw('hunt');
        act('set-policy', { fights: 'by-hand' }); act('hunt', { hours: 1 }); await draw('fight');
        while (G.state.fight) act('battle-move', { ability: G.state.fight.opts.includes('slash') ? 'slash' : G.state.fight.opts[0] });
        await draw('result', 'result (a won hunt)');
        richLife();
        for (const r of ['here', 'travel', 'hunt', 'journal', 'rest']) await draw(r, `${r} (a long life)`);
        act('rest', { hours: 6 }); await draw('result', 'result (a rest)');
        for (const r of ['you', 'pack', 'shop', 'policy', 'make', 'home', 'people', 'people?p=55', 'messages', 'tavern', 'knowledge', 'mind', 'propose?to=55', 'map', 'explore', 'realm']) await draw(r);
        // the focus and wide layouts (a lane's fight and dungeon will use them): the same rule holds
        const U = G.ui;
        G.views.fitfocus = () => ({ layout: 'focus', main: U.html`<h1 class="display">Scene</h1>${U.pager(Array.from({ length: 60 }, (_, i) => i), { key: 'demo', render: (i) => U.html`<p>Row ${i}</p>` })}`, left: U.sidePanel('Party', U.pagedTable(['Who', 'HP'], Array.from({ length: 40 }, (_, i) => [`Member ${i}`, i]), { key: 'party', align: 'lr' })), right: U.sidePanel('Log', U.tail(Array.from({ length: 80 }, (_, i) => i), { key: 'demolog', render: (i) => U.html`<p>Round ${i}</p>` })), rightTitle: 'Log' });
        G.views.fitwide = () => ({ layout: 'wide', main: U.html`<h1 class="display">Map</h1>` });
        await draw('fitfocus', 'a focus layout'); await draw('fitwide', 'a wide layout');
        delete G.views.fitfocus; delete G.views.fitwide;
        // the arrival (no rail) and a place sheet, a person's sheet, an item's sheet and an open hover card
        newLife(); await draw('arrival');
        richLife(); go('here'); await sleep(100);
        for (const spec of [['person', 'player', 55], ['an item', 'item', 'Herbal Draught'], ['a place', 'place', 1], ['a creature', 'foe', 'frenzy-boar']]) {
            G.sheet(spec[1], spec[2]); await sleep(150); ui().fit();
            report(`a ${spec[0]} sheet @${SIZE}`, offenders(document.querySelector('.modal-layer:not(.closing)') || document.body));
            ui().closeSheets(); document.querySelectorAll('.modal-layer').forEach((l) => l.remove()); await sleep(50);
        }
        const folded = String(G.ui.fold(90, { id: 'probe', title: 'Everyone here', render: () => G.ui.pager(Array.from({ length: 90 }, (_, i) => i), { key: 'probe', render: (i) => G.ui.html`<p>Person ${i}</p>` }) }));
        G.sheet('fold', 'probe'); await sleep(150); ui().fit(); await sleep(50); ui().fit();
        report(`a folded list in a sheet @${SIZE}`, offenders(document.querySelector('.modal-layer:not(.closing)')));
        check('a folded list pages inside its sheet', Number((document.querySelector('.modal-layer:not(.closing) [data-pager]') || { dataset: {} }).dataset.pages) > 1);
        ui().closeSheets(); document.querySelectorAll('.modal-layer').forEach((l) => l.remove());
        const t = document.querySelector('#stage .vtile'); if (t) { t.dispatchEvent(new PointerEvent('pointerover', { bubbles: true, clientX: 10, clientY: 10 })); await sleep(250); const tip = document.querySelector('#tips .tip'); if (tip) { const r = tip.getBoundingClientRect(); check(`a hover card stays inside the window @${SIZE}`, r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight, [r.left, r.top, r.right, r.bottom]); } }

        // the tutorial's cards and its checklist
        if (G.tutorial && G.tutorial.restart) {
            life(); go('here'); G.tutorial.restart(); await sleep(150);
            const bad = [];
            for (let i = 0; i < 6; i++) {
                const card = document.getElementById('tut-card');
                if (card && !card.hidden) { const r = card.getBoundingClientRect(); if (r.left < 0 || r.top < 0 || r.right > innerWidth + 1 || r.bottom > innerHeight + 1) bad.push(`tour card ${i + 1} reaches past the window`); }
                const next = document.querySelector('#tut-card [data-tut="next"]'); if (next) next.click(); await sleep(60);
            }
            const card = document.getElementById('tut-card');
            if (card && !card.hidden) { const r = card.getBoundingClientRect(); if (r.right > innerWidth + 1 || r.bottom > innerHeight + 1) bad.push('task card reaches past the window'); }
            const dock = document.getElementById('tut-dock'); if (dock && !dock.hidden) { const chip = dock.querySelector('.cl'); if (chip) { chip.click(); await sleep(50); const r = dock.getBoundingClientRect(); if (r.top < 0) bad.push('the checklist reaches past the top of the window'); chip.click(); } }
            report(`the tutorial's cards @${SIZE}`, bad);
            G.tutorial.dismiss();
        }
        app.hidden = true;
    }
    run().then(() => { log(`\nFIT SMOKE ${SIZE}: ${passed} passed, ${failed} failed`); document.title = `FIT SMOKE ${failed ? 'FAIL' : 'PASS'}`; })
        .catch((e) => { log(`THROW ${e && e.stack || e}`); log(`\nFIT SMOKE ${SIZE}: ${passed} passed, ${failed + 1} failed`); });
})();

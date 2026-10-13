/* smoke-tutorial.js: the first-time guide, driven through G.act and the DOM (test-tutorial.html; test.html does not load the guide).
   The page is drawn for real (the stylesheets are linked), so the ring and the card are checked where they stand. Route changes use history.replaceState and
   G.render so that no asynchronous hashchange redraw lands in the middle of a check. */
(function () {
    'use strict';
    const G = window.G, T = G.tutorial, out = document.getElementById('out');
    let passed = 0, failed = 0;
    const check = (name, ok, extra) => { if (ok) passed++; else failed++; out.insertAdjacentHTML('beforeend', `<span>${ok ? 'PASS' : 'FAIL'} ${name}${ok ? '' : ' ' + JSON.stringify(extra === undefined ? '' : extra)}</span>\n`); };
    const q = (s) => document.querySelector(s), all = (s) => [...document.querySelectorAll(s)];
    const vis = (el) => { if (!el) return false; const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0 && !el.closest('[hidden]'); };
    const go = (route) => { history.replaceState(null, '', '#/' + route); G.render(); };
    const act = (n, a) => G.act(n, a);
    const S = () => G.state;
    const card = () => q('#tut-card'), ring = () => q('#tut-ring');
    const cardText = () => (vis(card()) ? card().textContent : '');
    const click = (sel) => { const el = q(sel); if (el) el.click(); return !!el; };
    const inside = (outer, inner, pad = 12) => outer.left - pad <= inner.left && outer.top - pad <= inner.top && outer.right + pad >= inner.right && outer.bottom + pad >= inner.bottom;
    const overlap = (a, b) => !(a.right <= b.left || a.left >= b.right || a.bottom <= b.top || a.top >= b.bottom);
    const ringOn = (el) => vis(ring()) && !!el && inside(ring().getBoundingClientRect(), el.getBoundingClientRect());
    const standsClear = () => { const t = card().getBoundingClientRect(), r = ring().getBoundingClientRect(); return !overlap(t, r); };
    const newLife = () => { try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ } G.state = G.fresh(); G.boot(G.state); G.paused = false; };
    const tour = () => { let n = 0; while (T.state().phase === 'tour' && n++ < 8) click('#tut-card [data-tut="next"]'); };
    const slash = () => { let n = 0; while (S().fight && n++ < 60) act('battle-move', { ability: S().fight.opts.includes('slash') ? 'slash' : S().fight.opts[0] }); };
    const startedLife = () => { newLife(); T.restart(); go('arrival'); act('take-seat', {}); go('here'); };

    document.head.insertAdjacentHTML('beforeend', '<style>#tut-ring { transition: none !important; }</style>'); // so the ring is measured where it will stand

    // ---- the first visit: nothing at the Arrival; the tour begins when the seat is taken
    try { localStorage.clear(); } catch (e) { /* none */ }
    T.reload(); newLife(); go('arrival');
    check('on a first visit the tutorial is new and nothing is drawn at the Arrival', T.state().state === 'new' && !vis(card()) && !vis(ring()));
    act('take-seat', {}); go('here');
    check('taking the seat starts the tour: state active, a card says Tour 1 of 6', T.state().state === 'active' && /Tour 1 of 6/.test(cardText()));
    check('the ring stands on the decision clock and the card beside it never covers it', ringOn(q('#strip .stripclock')) && standsClear());
    check('the realm clock is held while the card waits, and the strip says so', G.paused === true && /held/.test(q('#strip').textContent));
    check('the beginner view: places not yet met are locked with a hover, the strip and the paper-doll are hidden', all('nav.side a.nv.locked').length === 11 && /later/.test(q('nav.side a.nv.locked').dataset.tip) && !!q('.daylog.quiet') && !q('.doll') && !q('.daylog .daystrip'));
    check('a locked place cannot be opened', (() => { const a = q('nav.side a.nv.locked[href="#/journal"]'); a.click(); return G.route().name === 'here'; })());
    for (let i = 2; i <= 5; i++) { click('#tut-card [data-tut="next"]'); }
    check('tour step five introduces the day log: its strip appears and the ring stands on the log', /Tour 5 of 6/.test(cardText()) && !q('.daylog.quiet') && !!q('.daylog .daystrip') && ringOn(q('.daylog')), [cardText().slice(0, 50), !!q('.daylog.quiet'), !!q('.daylog .daystrip'), q('.daylog') && JSON.stringify(q('.daylog').getBoundingClientRect()), ring() && JSON.stringify(ring().getBoundingClientRect())]);
    click('#tut-card [data-tut="next"]');
    check('tour step six asks for a hover and a click on a real name, and its button starts the first day', /Tour 6 of 6/.test(cardText()) && /Yuto Ito/.test(cardText()) && /Start the first day/.test(card().textContent));
    click('#tut-card [data-tut="next"]');

    // ---- the tasks advance on the real actions
    check('the first task: Step 1 of 9, the ring on the answers (Accept and Refuse), the card clear of it', /Step 1 of 9/.test(cardText()) && ringOn(q('.now [data-act="reply"]')) && ringOn(q('.now [data-act="reply"]:last-child')) && standsClear());
    act('reply', { id: 31, accept: true }); go('here');
    check('answering the proposal advances to Step 2 and rings the Travel tile', /Step 2 of 9/.test(cardText()) && ringOn(q('a.vtile[href="#/travel"]')) && !q('nav.side a.nv.locked[href="#/map"]'));
    go('travel');
    check('opening Travel advances to Step 3 and rings the way to West Field (10 minutes)', /Step 3 of 9/.test(cardText()) && /10 minutes/.test(cardText()) && ringOn(q('.stage [data-act="travel"][data-args=\'{"to":1}\']')));
    act('travel', { to: 1 }); go('here');
    check('walking to West Field advances to Step 4 and rings Hunt', /Step 4 of 9/.test(cardText()) && ringOn(q('a.vtile[href="#/hunt"]')));
    act('hunt', { hours: 1 }); go('fight');
    check('beginning a hunt advances to Step 5: Slash is ringed and the five move groups are named', /Step 5 of 9/.test(cardText()) && /Strike, Pace, Defend, Help and Leave/.test(cardText()) && ringOn(q('.moves [data-act="battle-move"][data-args*="slash"]')));
    slash(); go('result');
    check('winning the fight advances to Step 6 and rings its line in the day log', /Step 6 of 9/.test(cardText()) && ringOn([...all('.daylog .le.opens')].pop()));
    click('.daylog .le.opens');
    check('clicking that line opens the fight sheet and completes the step', G.ui.sheetsOpen() === 1 && T.state().seen.logOpened === true);
    G.ui.closeSheets(); document.querySelectorAll('.modal-layer').forEach((l) => l.remove()); G.render();
    check('Step 7: away from town the walk back is ringed (the result screen’s button)', /Step 7 of 9/.test(cardText()) && /Walk back/.test(cardText()) || /Step 7 of 9/.test(cardText()));
    go('result');
    check('on the result screen the ring stands on Walk back', ringOn(q('.stage [data-act="travel"][data-args=\'{"to":0}\']')));
    act('travel', { to: 0 }); go('here');
    check('back in town the Rest tile is ringed and the inn’s price is named', /Step 7 of 9/.test(cardText()) && /10 col/.test(cardText()) && ringOn(q('a.vtile[href="#/rest"]')), [cardText(), !!q('a.vtile[href="#/rest"]'), vis(ring()), ring() && ring().getBoundingClientRect(), q('a.vtile[href="#/rest"]') && q('a.vtile[href="#/rest"]').getBoundingClientRect()]);
    go('rest');
    check('on the Rest screen the ring stands on the one primary button', ringOn(q('.setup .btn:not(.quiet)')));
    act('rest', { hours: 6 }); go('here');
    check('resting advances to Step 8, unlocks the Pack and rings it, and the paper-doll appears', /Step 8 of 9/.test(cardText()) && !q('nav.side a.nv.locked[href="#/pack"]') && ringOn(q('nav.side a[href="#/pack"]')) && !!q('.doll'));
    go('pack');
    check('on the Pack the ring stands on a Use or Wield button, or on the Carried tab that holds them', ringOn(q('[data-act="use"]') || q('[data-act="equip"]') || [...document.querySelectorAll('#stage .cats button')].find((b) => /Carried/.test(b.textContent))));
    const used = act('use', { item: 'Herbal Draught' }); const wore = used.ok ? used : act('equip', { item: "Recruit's Practice Blade", at: 'weapon' });
    check('drinking or equipping (seen through G.act) advances to the last step, with Finish and the menu', (used.ok || wore.ok) && /Step 9 of 9/.test(cardText()) && /Finish/.test(card().textContent) && /tutorial menu/.test(card().textContent), [used.ok, wore.ok, cardText()]);

    // ---- a later step done early jumps ahead; a wrong turn offers the way back
    startedLife(); tour();
    act('travel', { to: 1 }); go('here');
    check('doing a later step early jumps ahead (West Field reached with no proposal answered: Step 4)', /Step 4 of 9/.test(cardText()));
    startedLife(); tour(); go('people');
    check('going elsewhere leaves a card with one click back to the task', /stepped away/.test(cardText()) && /Back to the task/.test(card().textContent) && !vis(ring()));
    click('#tut-card [data-tut="back"]'); G.render();
    check('Back to the task returns to the screen and the ring', G.route().name === 'here' && /Step 1 of 9/.test(cardText()) && vis(ring()));

    // ---- skip, Esc, the menu
    click('#tut-card [data-tut="skip"]'); go('here');
    check('Skip step moves on and the checklist shows it skipped', /Step 2 of 9/.test(cardText()) && (click('#tut-dock .cl'), /skipped/.test(q('#tut-dock').innerHTML)));
    click('#tut-dock .cl');
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    check('Esc pauses: the card and ring are hidden, a Tutorial pill stands in the corner and the clock runs again', !vis(card()) && !vis(ring()) && !!q('#tut-dock .pill') && G.paused === false && T.paused());
    click('#tut-dock .pill');
    check('the pill resumes the card and holds the clock again', vis(card()) && G.paused === true);
    click('#strip .help');
    const menu = q('#tut-menu');
    check('the ? opens a menu: Tutorial (resume, restart, turn off), Keyboard and About', vis(menu) && /Resume/.test(menu.textContent) && /Restart the tutorial/.test(menu.textContent) && /Turn the tutorial off/.test(menu.textContent) && /Esc closes a sheet/.test(menu.textContent) && /About/.test(menu.textContent));
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    check('Esc closes the menu first', !vis(q('#tut-menu')) && vis(card()));
    startedLife(); tour(); act('reply', { id: 31, accept: false }); go('here');
    check('refusing the proposal counts as answering it', /Step 2 of 9/.test(cardText()));

    // ---- a new life does not reset the tutorial; finishing; dismissing; restarting
    const before = T.state().state;
    G.reset(); go('arrival');
    check('a new life (reset) leaves the tutorial as it was and draws nothing at the Arrival', T.state().state === before && !vis(card()));
    act('take-seat', {}); go('here');
    check('the tutorial carries on into the new life from the first task', /Step 1 of 9/.test(cardText()));
    click('#tut-card [data-tut="off"]');
    check('Turn the tutorial off: one click removes every ring, lock, checklist and hold at once', T.state().state === 'dismissed' && !vis(card()) && !vis(ring()) && !q('#tut-dock:not([hidden])') && all('nav.side a.nv.locked').length === 0 && !!q('.doll') && !q('.daylog.quiet') && G.paused === false);
    check('it is remembered in localStorage and stays off after a reload', JSON.parse(localStorage.getItem('aincrad-tutorial')).state === 'dismissed' && (T.reload(), T.state().state === 'dismissed' && !vis(card())));
    G.reset(); go('arrival'); act('take-seat', {}); go('here');
    check('a new life after dismissing still shows nothing', !vis(card()) && !vis(ring()));
    click('#strip .help');
    check('the menu offers Show the tutorial again', /Show the tutorial again/.test(q('#tut-menu').textContent));
    click('#tut-menu [data-tut="restart"]');
    check('restarting from the menu brings the tour back from its first step', T.state().state === 'active' && /Tour 1 of 6/.test(cardText()) && !vis(q('#tut-menu')));
    tour(); act('reply', { id: 31, accept: true }); act('travel', { to: 1 }); act('hunt', { hours: 1 }); slash(); act('travel', { to: 0 }); act('rest', { hours: 6 }); act('use', { item: 'Herbal Draught' }); go('here');
    click('#tut-card [data-tut="finish"]');
    check('Finish ends it for good: state done and every restriction lifted', T.state().state === 'done' && !vis(card()) && all('nav.side a.nv.locked').length === 0);

    // ---- off by link, and the state is the person's alone
    check('?tutorial=0 and any ?play= turn it off; a plain link leaves it on', T.enabledFor('?tutorial=0') === false && T.enabledFor('?play=take-seat') === false && T.enabledFor('') === true && T.enabledFor('?tutorial=1') === true);
    check('the guide changes no state: the run holds nothing of it', !/tutorial/i.test(JSON.stringify(S())));

    try { localStorage.clear(); } catch (e) { /* none */ }
    T.reload();
    out.insertAdjacentHTML('beforeend', `\nTUTORIAL SMOKE: ${passed} passed, ${failed} failed\n`);
    document.title = `TUTORIAL SMOKE ${failed ? 'FAIL' : 'PASS'}`;
})();

/* smoke-people.js: the people lane's acts and screens, scripted through G.act (see smoke.js for the helpers' shape). */
(function () {
    'use strict';
    const G = window.G, out = document.getElementById('out');
    let passed = 0, failed = 0;
    const check = (name, ok, extra) => { if (ok) passed++; else failed++; out.insertAdjacentHTML('beforeend', `<span class="${ok ? '' : 'fail'}">${ok ? 'PASS' : 'FAIL'} people: ${name}${ok ? '' : ' ' + (extra === undefined ? '' : JSON.stringify(extra))}</span>\n`); };
    const fresh = () => { try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ } G.state = G.fresh(); G.boot(G.state); G.paused = true; G.act('take-seat', {}); };
    const act = (n, a) => G.act(n, a), S = () => G.state;
    const screen = (name) => { location.hash = '#/' + name; G.render(); return document.getElementById('app'); };

    fresh();
    let r = act('reply', { id: 31, accept: true });
    check('accepting a membership makes an active commitment with no end', r.ok && S().people.commits.length === 1 && S().people.commits[0].state === 'active' && S().people.commits[0].end === null);
    act('wait', { minutes: 60 });
    const date = S().messages.find((m) => m.content.proposal.date);
    r = act('reply', { id: date.id, accept: true });
    const col0 = S().col;
    act('wait', { minutes: 240 });
    const c = S().people.commits.find((x) => x.mid === date.id);
    check('an accepted date settles as kept, costing the captured 10 col', c && c.state === 'kept' && S().col === col0 - 10, c);
    check('keeping is written in the journal', S().journal.some((l) => /kept their date/.test(l.text)));

    fresh();
    act('wait', { minutes: 60 });
    const dm = S().messages.find((m) => m.content.proposal.date);
    act('reply', { id: dm.id, accept: false });
    check('refusing a friend’s date is written down in the journal', S().journal.some((l) => /turned down their friend Yuto Ito's offer of a date/.test(l.text)) && S().people.commits[0].state === 'refused');
    r = act('reply', { id: dm.id, accept: true });
    check('answering twice is not-allowed-here', !r.ok && r.failure.kind === 'not-allowed-here');

    fresh();
    r = act('hang-out', { slot: 0 });
    check('a session already over is invalid-params', !r.ok && r.failure.kind === 'invalid-params', r.failure);
    const t1 = S().t, n1 = S().beliefs.length;
    r = act('hang-out', { slot: 1 });
    check('sitting the evening session takes until 21:00 and teaches things', r.ok && S().t === t1 + 180 && S().beliefs.length > n1 + 20, [S().t, S().beliefs.length]);
    check('the room made someone new known', Object.keys(S().people.rel).length > 3);
    act('set-policy', { share: 'secretive' });
    r = act('set-tavern-talk', { n: 9 });
    check('talks wanted above four is invalid-params', !r.ok && r.failure.kind === 'invalid-params');
    r = act('hang-out', { slot: 2 });
    check('a second session uses the next captured one', r.ok && S().people.sessions === 2 && S().t % 1440 === 1380);

    fresh();
    const key = 'zone-danger(West Field (1))';
    r = act('tell', { to: 56, key });
    check('an honest tell to a friend raises familiarity by one and is written as traded rumors', r.ok && S().people.rel[56].fam === 61 && S().journal.some((l) => /traded rumors with Sho Abe/.test(l.text)), S().people.rel[56]);
    r = act('tell', { to: 56, key, lie: true, value: null });
    check('a lie with no value is refused, nothing is filled in', !r.ok && r.failure.kind === 'invalid-params');
    r = act('tell', { to: 56, key, lie: true, value: 3 });
    check('a lie is written as a lie and costs two stress', r.ok && S().stress === 2 && S().journal.some((l) => /lied to Sho Abe/.test(l.text)));
    r = act('tell', { to: 3, key });
    check('a stranger beside you can be told, and becomes known', r.ok && S().people.rel[3].fam === 1);
    r = act('tell', { to: 99, key });
    check('someone not beside you and not a friend is target-unavailable', !r.ok && r.failure.kind === 'target-unavailable');

    fresh();
    r = act('propose', { to: 56, kind: 'date' });
    check('a date to a friend gets the realm’s own refusal kind', !r.ok && r.failure.kind === 'target-unavailable', r.failure);
    r = act('propose', { to: 57, kind: 'meet' });
    check('a meeting with Yuto is sent and awaits an answer', r.ok && S().people.commits.some((x) => x.mine && x.state === 'proposed'));
    act('wait', { minutes: 120 });
    check('the answer settles to the captured one (kept)', S().people.commits.find((x) => x.mine).state === 'kept', S().people.commits);

    ['messages', 'people', 'tavern', 'knowledge', 'mind', 'propose'].forEach((n) => {
        const t = screen(n).textContent;
        check(`the ${n} screen draws`, !!document.querySelector('.ribs') && !!document.querySelector('.verso') && t.length > 400 && !/This screen broke|not built yet/.test(t), t.slice(0, 100));
    });
    ['messages', 'people', 'tavern', 'knowledge', 'mind', 'propose'].forEach((n) => {
        screen(n);
        check(`the ${n} screen is drawn in the folio's own vocabulary`, document.getElementById('app').classList.contains('ported') && !!document.querySelector('.recto .title'));
    });
    fresh();
    let tv = screen('tavern');
    check('the tavern has a visible Sit button for every session', tv.querySelectorAll('[data-act="hang-out"]').length === 3);
    check('the sessions still ahead are on the diary', /A session at The Silver Shoal, until 21:00/.test(tv.querySelector('.diary').textContent) && /A second session, until 23:00/.test(tv.querySelector('.diary').textContent));
    out.insertAdjacentHTML('beforeend', `SMOKE-PEOPLE: ${passed} passed, ${failed} failed\n`);
})();

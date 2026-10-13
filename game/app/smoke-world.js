/* smoke-world.js: the world lane's scripted checks, loaded by test.html after smoke.js. Prints PASS/FAIL lines and one SMOKE-WORLD summary. */
(function () {
    'use strict';
    const G = window.G, out = document.getElementById('out');
    let passed = 0, failed = 0;
    const check = (name, ok, extra) => { if (ok) passed++; else failed++; out.insertAdjacentHTML('beforeend', `<span class="${ok ? '' : 'fail'}">${ok ? 'PASS' : 'FAIL'} world: ${name}${ok ? '' : ' ' + (extra === undefined ? '' : JSON.stringify(extra))}</span>\n`); };
    const fresh = () => { try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ } G.state = G.fresh(); G.boot(G.state); G.paused = true; };
    const act = (name, args) => G.act(name, args);
    const S = () => G.state;
    const app = document.getElementById('app');
    const stage = () => document.getElementById('stage') || app.querySelector('.stage') || app;
    const draw = (hash) => { location.hash = hash; G.render(); return stage().textContent; };
    const click = (sel) => { const el = document.querySelector(sel); if (el) el.click(); return !!el; };
    const seated = (to) => { fresh(); act('take-seat', {}); if (to !== undefined) act('travel', { to }); };

    // ---- explore
    seated();
    let before = JSON.stringify([S().t, S().col, S().xp, S().fatigue]);
    let r = act('explore', {});
    check('explore in the town is not-allowed-here and spends nothing', !r.ok && r.failure.kind === 'not-allowed-here' && JSON.stringify([S().t, S().col, S().xp, S().fatigue]) === before, r.failure);
    seated(1);
    r = act('explore', {});
    check('explore at West Field takes two hours and pays what the real run paid (+37 col, +800 XP, 20 damage)', r.ok && S().t === 1090 + 120 && S().col === 337 && S().xp === 880 && S().hp === 460, [S().t, S().col, S().xp, S().hp]);
    check('explore wounds, learns the ground and finds the view', S().injuries.length >= 4 && S().beliefs.some((b) => /^vista\(West Field/.test(b)) && S().journal.some((l) => /found the Rim at West Field/.test(l.text)));
    check('explore goes on to its own screen, which shows what it did and what it cost', location.hash === '#/explore' && /What it did the last time/.test(draw('#/explore')) && /Boar Hide/.test(stage().textContent));
    r = act('explore', {});
    check('a second explore pays the next captured row (+41 col, +400 XP, level 2)', r.ok && S().col === 337 + 41 && S().level === 2, [S().col, S().level]);
    seated(5); act('explore', {}); act('explore', {}); act('explore', {}); S().hp = 10; G.save();
    r = act('explore', {});
    check('an explore that costs more than the person has left ends the life, and nothing more is applied', !!S().dead && S().dead.by === 'what it met while exploring' && location.hash === '#/death' && !act('rest', { hours: 1 }).ok, [S().dead, location.hash]);

    // ---- the end of a life
    seated(5); act('hunt', { hours: 1 }); S().fight.vit = 1; G.save();
    let n = 0; while (S().fight && n++ < 80) act('battle-move', { ability: 'wait' });
    const death = S().dead ? draw('#/death') : '';
    check('a fight lost ends the life on the full death screen (name, how it ended, what the realm keeps)', !!S().dead && /How it ended/.test(death) && /What the realm keeps/.test(death) && /Be dealt again/.test(death), death.slice(0, 120));
    check('the death screen shows the person’s own record, and the other life only as a kept record', /Fatal fight/.test(death) && /How another life was kept/.test(death) && /never knowledge you had/.test(stage().textContent));
    check('the history page is a locked row while alive and opens only after death', (seated(), !/#\/history/.test((draw('#/realm'), stage().innerHTML)) && /Locked until your end/.test(stage().textContent)));
    seated(5); act('hunt', { hours: 1 }); S().fight.vit = 1; n = 0; while (S().fight && n++ < 80) act('battle-move', { ability: 'wait' });
    draw('#/realm');
    check('after death the realm links to the history page', !!S().dead && /#\/history/.test(stage().innerHTML) && /history page/.test(draw('#/history')));
    location.hash = '#/death'; G.render();
    check('the reset control starts a new life', click('#app [data-do="reset"]') && !S().dead && !S().seat && S().t === G.data.start.t && location.hash === '#/arrival', location.hash);

    // ---- the run's end
    seated();
    const ends = ['floor-cleared', 'all-dead', 'stalled'].map((w) => draw(`#/end?why=${w}`));
    check('each of the three endings has its own screen', /Floor 1 is cleared/.test(ends[0]) && /No one is left/.test(ends[1]) && /The front stalled/.test(ends[2]) && /Illfang/.test(ends[0]));
    seated(); S().t = 119 * 1440 + 1300; G.save();
    r = act('wait', { minutes: 360 });
    check('the front stalls at day 120: the run ends and the end screen is shown', r.ok && S().world && S().world.ended && S().world.ended.why === 'stalled' && location.hash === '#/end?why=stalled', location.hash);
    r = act('wait', { minutes: 60 });
    check('after the run has ended every act is refused', !r.ok && /run has ended/.test(r.failure.text));
    check('a run that has not ended says so on the screen', (seated(), /Your run has not ended/.test(draw('#/end?why=stalled'))));

    // ---- while you were away, and waiting
    seated(1);
    r = G.expire();
    check('when the clock runs out the standing policy acts and the digest is shown', r.ok && location.hash === '#/away' && S().world.away.entries.length === 1, location.hash);
    const away = draw('#/away');
    check('the digest tells what was done in the person’s name and the policy that did it', /While you were away/.test(away) && /What was done for you/.test(away) && /The policy that acted/.test(away) && /Rested 6 hours/.test(away), away.slice(0, 200));
    G.expire();
    check('a second unanswered clock adds to the same absence', S().world.away.entries.length === 2 && S().world.away.t1 - S().world.away.t0 >= 720);
    act('reply', { id: S().messages.find((m) => m.state === 'proposed').id, accept: false });
    check('answering a message does not end the absence', !!S().world.away);
    act('wait', { minutes: 60 });
    check('acting in time ends the absence', S().world.away === null);
    check('the waiting screen shows the clock, the stretch and what the policy would do', /Waiting/.test(draw('#/waiting')) && /If no answer comes/.test(stage().textContent) && /Let the clock run out/.test(stage().textContent));
    check('with no absence the digest page says so', /has not acted/.test((seated(), draw('#/away'))));

    // ---- the map and the journal
    seated(1); draw('#/map');
    check('the map lists the ways with minutes and danger as believed, unknown left unknown', /Ways you know/.test(stage().textContent) && /danger not known/.test(stage().textContent) && /not been/.test(stage().textContent));
    check('clicking Walk on the map walks the existing travel act', click('#app .w-way.near [data-act="travel"]') && S().loc === 0, S().loc);
    draw('#/map'); click('#app .w-ways .chip-btn');
    check('a barred gate on the map is refused as route-barred and shown there', !!S().failure && S().failure.kind === 'route-barred' && /barred/.test(stage().textContent), S().failure);
    seated(1); act('explore', {}); act('travel', { to: 0 });
    const journal = draw('#/journal');
    check('the journal draws a strip of days and the life as dated lines', /What you did/.test(journal) && /Fights won/.test(journal) && /Brought down Frenzy Boar/.test(journal) && !!document.querySelector('#stage .w-strip .cell i'));
    check('the realm draws the world as this person knows it, with the unheard left blank', /Aincrad, as you know it/.test(draw('#/realm')) && /You have heard of no boss/.test(stage().textContent));
    check('a stub no longer stands where the world screens are', ['map', 'realm', 'explore', 'journal'].every((id) => !G.stubs[id] || G.views[id] !== G.stubs[id].view) && !/not built/i.test(draw('#/realm')));

    // The core smoke's later checks expect a fresh seated person on the place.
    seated(); location.hash = '#/here'; G.render();
    out.insertAdjacentHTML('beforeend', `SMOKE-WORLD: ${passed} passed, ${failed} failed\n`);
})();

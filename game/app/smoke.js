/* smoke.js: scripted runs through G.act, checked. Each check prints PASS or FAIL; the last line is SMOKE: n passed, m failed.
   `fresh()` starts a new run (the first messages delivered, the seat not taken); `act(name, args)` is G.act; `S()` is the live state. */
(function () {
    'use strict';
    const G = window.G, out = document.getElementById('out');
    let passed = 0, failed = 0;
    const check = (name, ok, extra) => { if (ok) passed++; else failed++; out.insertAdjacentHTML('beforeend', `<span class="${ok ? '' : 'fail'}">${ok ? 'PASS' : 'FAIL'} ${name}${ok ? '' : ' ' + (extra === undefined ? '' : JSON.stringify(extra))}</span>\n`); };
    const fresh = () => { try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ } G.state = G.fresh(); G.boot(G.state); G.paused = true; };
    const act = (name, args) => G.act(name, args);
    const S = () => G.state;
    const slashThrough = (max = 60) => { let n = 0; while (S().fight && n++ < max) { const f = S().fight; act('battle-move', { ability: f.opts.includes('slash') ? 'slash' : f.opts.includes('advance') ? 'advance' : 'guard' }); } return n; };
    const play = (steps) => { fresh(); steps.forEach(([n, a]) => act(n, a)); return JSON.stringify([S().t, S().hp, S().xp, S().col, S().fatigue, S().loc, S().level, S().journal.length, (S().result || {}).dmg]); };

    // ---- the start
    fresh();
    check('data loaded: places, foes, fight tables', Object.keys(G.data.places).length >= 6 && Object.keys(G.data.foes).length === 4 && Object.keys(G.data.fights.table).length === 4);
    check('the first proposal is waiting (message 31 from Yuto Ito)', S().messages.length === 1 && S().messages[0].id === 31 && S().messages[0].state === 'proposed');
    location.hash = '#/here'; G.render();
    check('before the seat is taken the route guard sends to the arrival', location.hash === '#/arrival', location.hash);
    act('take-seat', {});
    check('take-seat seats the person on day 0 18:00 in the town', S().seat && S().t === 1080 && S().loc === 0);

    // ---- travel: a refusal costs nothing
    const before = JSON.stringify([S().t, S().col, S().fatigue, S().loc]);
    let r = act('travel', { to: 10 });
    check('a barred gate is refused with route-barred', !r.ok && r.failure.kind === 'route-barred', r.failure);
    check('the refusal spends nothing', JSON.stringify([S().t, S().col, S().fatigue, S().loc]) === before);
    r = act('travel', { to: 6 });
    check('a place no way leads to is unknown-route', !r.ok && r.failure.kind === 'unknown-route', r.failure);
    r = act('travel', { to: 1 });
    check('walking to West Field takes 10 minutes, a little fatigue, and 80 XP for a new place', r.ok && S().t === 1090 && S().fatigue === 6 && S().xp === 80 && S().loc === 1, [S().t, S().fatigue, S().xp]);

    // ---- hunt and fight (West Field: a frenzy boar)
    r = act('hunt', { hours: 2 });
    check('a longer hunt is invalid-params, as the realm answered', !r.ok && r.failure.kind === 'invalid-params');
    r = act('hunt', { hours: 1 });
    check('hunting by hand opens a fight with a frenzy boar and spends no time yet', r.ok && S().fight && S().fight.kind === 'frenzy-boar' && S().t === 1090, S().fight && S().fight.kind);
    r = act('rest', { hours: 1 });
    check('while a fight waits every other act is refused', !r.ok && r.failure.kind === 'not-allowed-here');
    r = act('battle-move', { ability: 'summon-dragon' });
    check('an option not offered is invalid-params and the question stands', !r.ok && r.failure.kind === 'invalid-params' && !!S().fight);
    const steps = slashThrough();
    check('the fight ends (the foe goes down) within a few rounds', !S().fight && steps < 40 && !!S().result, steps);
    check('the result is a won hunt paying the captured take (400 XP, 26 col)', S().result && S().result.outcome === 'won' && S().result.xp === 400 && S().result.col === 26 && S().xp === 480 && S().col === 326, S().result);
    check('an hour has passed and fatigue has risen', S().t === 1150 && S().fatigue > 150, [S().t, S().fatigue]);
    check('the journal tells it in the pack’s words', S().journal.some((l) => /brought down Frenzy Boar in a hunt at West Field/.test(l.text)));
    check('a first win teaches the ground’s materials', S().beliefs.some((b) => /zone-material\(West Field \(1\), Wolf Pelt\)/.test(b)));

    // ---- the realm moves on: rest at the inn
    act('travel', { to: 0 });
    r = act('rest', { hours: 6 });
    check('a night at the inn costs a bunk, restores health and fatigue, and passes six hours', r.ok && S().fatigue === 0 && S().hp === S().hpMax && S().col === 326 - 10 && S().t === 1160 + 360, [S().fatigue, S().hp, S().col, S().t]);
    check('the realm moved on: the first proposal lapsed and a new one arrived', S().messages.find((m) => m.id === 31).state === 'expired' && S().messages.length > 1);
    check('six hours in a bunk leave "Slept well"', S().conditions.some((c) => c.key === 'slept-well'));

    // ---- reply, band
    fresh(); act('take-seat', {});
    r = act('reply', { id: 31, accept: true });
    check('accepting the membership joins the band and changes what the realm sends', r.ok && S().band === 'West Wind' && S().branch === 'joined' && S().messages[0].state === 'accepted', S().band);
    r = act('reply', { id: 31, accept: false });
    check('a proposal answered cannot be answered again', !r.ok);

    // ---- the standing policy: the decision clock runs out
    fresh(); act('take-seat', {}); act('travel', { to: 1 });
    r = G.expire();
    check('when the clock runs out the standing policy walks to an inn and rests the person on their lodging', r.ok && S().loc === 0 && S().fatigue === 0 && S().result.source === 'policy' && S().col === 290, [S().loc, S().col]);
    check('the policy’s action is told in the feed', S().feed.some((f) => f.kind === 'policy' && /You did not answer/.test(f.text)));

    // ---- East Hills: a hill wolf, answered by a mix of moves
    fresh(); act('take-seat', {}); act('travel', { to: 5 });
    act('hunt', { hours: 1 });
    check('East Hills offers a hill wolf', S().fight && S().fight.kind === 'hill-wolf');
    let n = 0;
    while (S().fight && n++ < 80) { const f = S().fight; const pick = ['dodge', 'parry', 'slash', 'guard', 'slash'][n % 5]; act('battle-move', { ability: f.opts.includes(pick) ? pick : f.opts[0] }); }
    check('a fight answered with defends and strikes ends in a result or a death', !S().fight && (!!S().result || !!S().dead), n);

    // ---- a fight left, a fight by habit
    fresh(); act('take-seat', {}); act('travel', { to: 1 }); act('set-policy', { fights: 'habit' });
    r = act('hunt', { hours: 1 });
    check('with fights by habit a hunt resolves at once', r.ok && !S().fight && S().result && S().result.habit && S().t === 1150, S().result);

    // ---- the clock itself runs out (not only the button): the tick fires the standing policy; in a fight, the habit
    fresh(); act('take-seat', {}); G.paused = false; S().clock.until = Date.now() - 5; G.tick();
    check('when the decision clock reaches zero the tick makes the standing policy act', !!S().result && S().result.source === 'policy' && S().t > 1080 + 300, S().result && S().result.source);
    fresh(); act('take-seat', {}); act('travel', { to: 5 }); act('hunt', { hours: 1 }); G.paused = false; S().fight.clockUntil = Date.now() - 5; G.tick();
    check('in a fight the tick makes the habit take the move', S().fight ? S().fight.rounds[0].lines[0].habit === true : !!S().result, S().fight && S().fight.rounds);
    G.paused = true;

    // ---- the belt and the aim
    fresh(); act('take-seat', {}); act('travel', { to: 5 }); act('hunt', { hours: 1 });
    S().fight.vit = 60; r = act('battle-move', { ability: 'drink-draught' });
    check('a draught from the belt heals in the fight and is used up', r.ok && S().fight.vit > 60 && S().belt[0].qty === 1, [S().fight.vit, S().belt]);
    r = act('battle-move', { ability: 'aimed-cut', aim: 'the-moon' });
    check('an aim that was not offered is invalid-params', !r.ok && r.failure.kind === 'invalid-params');
    r = act('battle-move', { ability: 'aimed-cut', aim: 'head' });
    check('an aimed cut goes where it is aimed', r.ok && S().fight.rounds[S().fight.rounds.length - 1].lines[0].aim === 'head');
    n = 0; const xp = S().xp; while (S().fight && n++ < 80) act('battle-move', { ability: 'flee' });
    check('fleeing ends the fight or the person in the end, and a fled fight pays no experience', !S().fight && (S().dead || (S().result.outcome === 'left' && S().xp === xp) || S().result.outcome === 'won'), [n, S().result && S().result.outcome]);

    // ---- a level
    fresh(); act('take-seat', {}); act('set-policy', { fights: 'habit' }); act('travel', { to: 5 }); act('hunt', { hours: 1 }); act('hunt', { hours: 1 });
    check('two paid hours at East Hills reach level 2, with the health the pack gives it', S().level === 2 && S().hpMax === 800 && S().result.levelUp === 2, [S().level, S().hpMax, S().xp]);

    // ---- death is permanent
    fresh(); act('take-seat', {}); act('travel', { to: 5 }); act('hunt', { hours: 1 });
    S().fight.vit = 1; G.save();
    n = 0; while (S().fight && n++ < 80) act('battle-move', { ability: 'wait' });
    check('a person brought to nothing dies and nothing more is applied', !!S().dead && !S().fight, S().dead);
    r = act('travel', { to: 0 });
    check('after death every act is refused', !r.ok);
    location.hash = '#/here'; G.render();
    check('the route guard sends the dead to the death screen', location.hash === '#/death', location.hash);

    // ---- repeatability: the same clicks give the same run
    const path = [['take-seat'], ['travel', { to: 5 }], ['hunt', { hours: 1 }], ['battle-move', { ability: 'slash' }], ['battle-move', { ability: 'dodge' }], ['battle-move', { ability: 'slash' }], ['battle-move', { ability: 'slash' }], ['battle-move', { ability: 'slash' }], ['battle-move', { ability: 'slash' }], ['battle-move', { ability: 'slash' }], ['battle-move', { ability: 'slash' }]];
    check('a click path repeats exactly', play(path) === play(path));

    // ---- persistence
    fresh(); act('take-seat', {}); act('travel', { to: 1 });
    const saved = G.load();
    check('the state is kept in sessionStorage and reads back the same', saved && saved.t === S().t && saved.loc === 1 && saved.xp === 80);

    // ---- every screen draws, and says so when it is not built
    fresh(); act('take-seat', {});
    const routes = ['here', 'travel', 'map', 'hunt', 'rest', 'journal', 'you', 'pack', 'shop', 'policy', 'make', 'home', 'people', 'messages', 'tavern', 'knowledge', 'mind', 'realm'];
    const app = document.getElementById('app'); app.hidden = false;
    routes.forEach((name) => { location.hash = '#/' + name; G.render(); const stage = document.getElementById('stage') || app; check(`screen "${name}" draws without error`, stage.textContent.length > 40 && !/This screen broke/.test(stage.textContent), stage.textContent.slice(0, 120)); });
    check('a stub says it is not built yet', G.stubs && G.stubs.pack && /not built/i.test(String(G.stubs.pack.view(G.state).main)));
    act('travel', { to: 1 }); act('hunt', { hours: 1 }); location.hash = '#/fight'; G.render();
    check('the fight screen draws the moves as a menu of five groups', document.querySelectorAll('#stage .moves .gcol').length === 5 && /Strike/.test(document.getElementById('stage').textContent) && /Slash/.test(document.getElementById('stage').textContent));
    slashThrough(); location.hash = '#/result'; G.render();
    check('the result screen tells the take as two figures, the experience and the col', !!document.querySelector('#stage .take .xp') && !!document.querySelector('#stage .take .col') && /\+\d+/.test(document.querySelector('#stage .take').textContent));
    // ---- the same path by clicking: the buttons carry their act and arguments in the page
    fresh(); G.paused = true; location.hash = '#/arrival'; G.render(); app.hidden = false;
    const click = (sel) => { const el = document.querySelector(sel); if (el) el.click(); return !!el; };
    check('the arrival has a button that takes the seat', click('#app [data-act="take-seat"]') && S().seat);
    location.hash = '#/here'; G.render();
    check('the place offers Accept for the proposal waiting, and clicking it joins the band', click('#app .ask [data-act="reply"]') && S().band === 'West Wind');
    location.hash = '#/travel'; G.render();
    check('the travel graph has a node per way and clicking one walks', click('#app .gnode.go[data-act="travel"]') && S().loc === 1, S().loc);
    location.hash = '#/hunt'; G.render();
    check('the hunt screen starts a fight by a click', click('#app [data-act="hunt"]') && !!S().fight);
    location.hash = '#/fight'; G.render();
    check('a fight is answered by clicking a move', click('#app .moves [data-act="battle-move"]') && S().fight.rounds.length === 1);
    check('the aims are always visible, not behind a click, and showing them spends no move', document.querySelectorAll('#app .bt-foe .aim [data-act]').length > 4 && S().fight.rounds.length === 1);
    G.ui.state.aimOpen = false;
    check('the sundial carries the one decision clock: a ring about the sun that the tick sets, and nowhere else', !!document.querySelector('#app .sundial svg[data-clock] .clk') && !document.querySelector('#app [data-clockbar]') && document.querySelectorAll('#app [data-clock]').length === 1);
    check('the twelve places are ribbon bookmarks in three colours (4 place, 5 you, 3 world), real links, and Messages counts what is waiting', document.querySelectorAll('#app nav.ribs a.nv').length === 12 && document.querySelectorAll('#app .rib.play').length === 4 && document.querySelectorAll('#app .rib.you').length === 5 && document.querySelectorAll('#app .rib.world').length === 3 && [...document.querySelectorAll('#app nav.ribs a.nv')].every((a) => /^#\//.test(a.getAttribute('href'))) && !!document.querySelector('#app a.nv[href="#/messages"]'));

    // ---- every foe has a captured start: the dire wolf (third hunt, West Field) and the thornback wasp (second hunt, East Hills) play to an end
    for (const [zone, hunts, foe] of [[1, 3, 'dire-wolf'], [5, 2, 'thornback-wasp']]) {
        fresh(); act('take-seat', {}); act('travel', { to: zone });
        let threw = null, met = [], ended = true;
        try {
            for (let h = 0; h < hunts; h++) {
                const r = act('hunt', { hours: 1 });
                if (!r.ok) { ended = false; break; }
                if (S().fight) { met.push(S().fight.kind); slashThrough(); ended = ended && !S().fight; }
            }
        } catch (e) { threw = e; }
        check(`${hunts} hunts by hand at ${G.data.places[zone].name} meet the ${foe} and play out without throwing`, !threw && ended && met.includes(foe), threw ? String(threw) : met.join());
    }

    // ---- the shell: every route is reachable from the twelve rail places, the tiles of Here and the Pack's More tray; names open sheets; cards come from what the person knows.
    // It runs last (after the hover check below): every act and route change here queues an asynchronous redraw, which would close that card.
    const shellChecks = () => {
        // ---- the shim: a view that is not ported draws as it did. Its centre fills the right leaf, its old side panels fill the left leaf, and with none the left leaf is a plate and the diary.
        G.views.sidedemo = () => ({ main: G.ui.html`<h1 class="display">Scene</h1>`, left: G.ui.sidePanel('Party', G.ui.html`<p>Mio</p>`), right: G.ui.sidePanel('Log', G.ui.html`<p>Round 1</p>`), rightTitle: 'Log', layout: 'focus' });
        G.views.widedemo = () => ({ main: G.ui.html`<h1 class="display">Map</h1>`, layout: 'wide' });
        fresh(); act('take-seat', {}); history.replaceState(null, '', '#/sidedemo'); G.render();
        const appEl = document.getElementById('app');
        check('an old focus-layout view: its centre is the right leaf, its two side panels the left leaf, and there is no rail, plate or second column (the two panels keep their old names, .lpanel and .ctx)', document.querySelectorAll('#app .recto .display').length === 1 && document.querySelectorAll('#app .lbody .sidepanel').length >= 2 && /Round 1/.test(document.querySelector('#app .lbody').textContent) && !document.querySelector('#app .lplate .plate') && !appEl.classList.contains('ported') && document.querySelectorAll('#app nav.ribs a.nv').length === 12 && !document.querySelector('#app .rail, #app .slimbar') && document.querySelectorAll('#app .lbody .lpanel, #app .lbody .ctx').length === 2);
        history.replaceState(null, '', '#/widedemo'); G.render();
        check('an old wide-layout view is drawn in the folio like any other: a plate of the place and the diary on the left', !!document.querySelector('#app .lplate .plate[data-banner="0"]') && !!document.querySelector('#app .lbody .daylog') && G.layouts === undefined);
        history.replaceState(null, '', '#/here'); G.render();
        check('a ported view (it returns a heading or a plate) is drawn with the folio’s component styles: ported is set and the title is the shell’s', appEl.classList.contains('ported') && !!document.querySelector('#stage > h1.title') && !!document.querySelector('#stage > .kind') && !document.querySelector('#stage > .orn'));
        delete G.views.sidedemo; delete G.views.widedemo;
        // a view that is shut: the ribbons are dimmed and not walked, the sundial says so
        G.views.shutdemo = () => ({ main: G.ui.html`<p>The book is shut.</p>`, shut: 'end' });
        history.replaceState(null, '', '#/shutdemo'); G.render();
        check('a shut book dims every ribbon, takes them out of the tab order and says so on the sundial', !!document.querySelector('#app .ribs.shut') && [...document.querySelectorAll('#app .ribs a.nv')].every((a) => a.getAttribute('tabindex') === '-1') && /ended|fallen/.test(document.querySelector('#app .sundial .wx.r').textContent));
        delete G.views.shutdemo;
        // keyboard: the arrow keys walk the ribbons
        history.replaceState(null, '', '#/here'); G.render();
        const rib = document.querySelector('#app a.nv[href="#/here"]'); rib.focus();
        rib.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
        check('the arrow keys move focus from one ribbon to the next', document.activeElement && document.activeElement.getAttribute('href') === '#/map');

        // ---- vibrancy: the day arc, the weather, the place banner, rings that sweep
        fresh(); act('take-seat', {}); history.replaceState(null, '', '#/here'); G.render();
        const arc = (t, o) => String(G.ui.dayArc(t, o || { key: 'probe' + t }));
        check('the sundial reads the hour large, names the day and the phase, shows the weather and the clock’s word, and its hover card has the exact time', /18:00/.test(document.querySelector('#app .sundial .tm').textContent) && /Day 0 · dusk/.test(document.querySelector('#app .sundial .ph').textContent) && /clear/.test(document.querySelector('#app .sundial .wx.l').textContent) && /held|policy/.test(document.querySelector('#app .sundial .wx.r').textContent) && /Day 0 · 18:00/.test(document.querySelector('#app .sundial .dialbtn').dataset.tip) && /<svg[^>]*dial/.test(document.querySelector('#app .sundial').innerHTML));
        check('clicking the sundial holds the clock and clicking it again releases it (replacing the old pause button)', (() => { G.paused = false; G.render(); document.querySelector('#app .sundial .dialbtn').click(); const held = G.paused === true && /held/.test(document.querySelector('#app .sundial .wx.r').textContent); document.querySelector('#app .sundial .dialbtn').click(); const freed = G.paused === false; G.paused = true; G.render(); return held && freed; })());
        check('the sun crosses the arc by day (noon at the top), the moon by night, and the phases are dawn, day, dusk, night', /data-phase="day"/.test(arc(720)) && /orb sun" data-to="-90.0deg"/.test(arc(720)) && /data-phase="night"/.test(arc(120)) && /orb moon" data-to="-60.0deg"/.test(arc(120)) && /data-phase="dusk"/.test(arc(1080)) && /data-phase="dawn"/.test(arc(390)));
        check('an open proposal window is a mark on the arc, and a sweep to a later hour is drawn with its ghost body', /class="win"/.test(arc(1080, { key: 'w', windows: [{ from: 1080, to: 1440 }] })) && /class="sweep"/.test(arc(1080, { key: 's', until: 1440 })) && /orb ghost/.test(arc(1080, { key: 's2', until: 1440 })));
        check('the diary is headed by the day, a time column then the sentence in ruled rows, and what is ahead today is its own head with muted rows', /^The day so far$/.test(document.querySelector('.daylog .lh .sc').textContent) && /Day 0/.test(document.querySelector('.daylog .lh').textContent) && document.querySelectorAll('.daylog .day .le').length >= 1 && !!document.querySelector('.daylog .day .le .tm') && !document.querySelector('.daylog .day .le .pt') && !!document.querySelector('.daylog .day li.sep') && !!document.querySelector('.daylog .day .le.ahead'));
        check('the place is a banner strip with its hook, its art slot and a tint by kind of place, and no painted scene', !!document.querySelector('#app .plate[data-banner="0"][data-tone="town"] .slotcap') && !!document.querySelector('#app .plate .pv') && !document.querySelector('#app .plate svg') && G.ui.placeTone(1) === 'field' && G.ui.placeTone(5) === 'hills' && G.ui.placeTone(3) === 'labyrinth');
        act('travel', { to: 1 }); history.replaceState(null, '', '#/hunt'); G.render();
        check('Hunt and Rest carry the banner of the place, and Travel the map as a figure', !!document.querySelector('#app .plate[data-banner="1"][data-tone="field"]') && (history.replaceState(null, '', '#/travel'), G.render(), !!document.querySelector('#app .mapfig .graph .gnode')));
        act('travel', { to: 0 }); history.replaceState(null, '', '#/rest'); G.render();
        check('the Rest screen draws the night to come on the sundial: the stretch of the dial and a ghost of the body where it ends', !!document.querySelector('#app .sundial svg path.until') && !!document.querySelector('#app .sundial svg circle.until.ghost'));
        check('a figure that changes is drawn at its old value with its new one to count to (the purse in the foot)', (() => { const before = G.state.col; G.state.col = before + 26; history.replaceState(null, '', '#/here'); G.render(); const el = document.querySelector('#app .recto .foot .purse [data-count-to]'); const ok = el && el.dataset.countTo === String(before + 26); G.state.col = before; return !!ok; })());
        check('the realm’s weather word is a glyph', /class="wx"/.test(String(G.ui.weather('clear'))) && String(G.ui.weather('mist')) === '');

        // ---- the day log: the right column on every screen
        fresh(); act('take-seat', {}); act('set-policy', { fights: 'by-hand' }); act('travel', { to: 1 }); act('hunt', { hours: 1 }); slashThrough();
        history.replaceState(null, '', '#/result'); G.render();
        const log = () => document.querySelector('#app .daylog');
        check('a screen that keeps nothing else on the left has the day’s diary there, with the latest entry marked', !!log() && !!log().querySelector('.le.latest') && log().querySelectorAll('.le').length >= 4);
        check('a fight entry opens a sheet of the fight', !!log().querySelector('.le.opens'));
        log().querySelector('.le.opens').click();
        check('the fight sheet lists the moves that were made', document.querySelectorAll('.modal-layer:not(.closing) .modal').length === 1 && document.querySelectorAll('.modal .bt-log .round > h3').length - 1 === G.state.lastFight.rounds.length);
        G.ui.closeSheets();
        act('set-policy', { fights: 'habit' }); act('hunt', { hours: 1 }); history.replaceState(null, '', '#/result'); G.render();
        check('a wound is told in the accent, after the fight that caused it', !!log().querySelector('.le.hurt') && /wounded/.test(log().querySelector('.le.hurt').textContent));
        act('travel', { to: 0 });
        act('wait', { minutes: 60 }); act('wait', { minutes: 60 }); act('wait', { minutes: 60 });
        history.replaceState(null, '', '#/here'); G.render();
        const folded = [...log().querySelectorAll('.le')].find((e) => /Waited 3 hours/.test(e.textContent));
        check('consecutive minor entries fold into one (Waited 3 hours, ×3)', !!folded && /×3/.test(folded.textContent));
        for (let i = 0; i < 6; i++) act('wait', { minutes: 360 });
        history.replaceState(null, '', '#/here'); G.render();
        check('earlier days stay browsable with the day arrows', new RegExp(`day ${G.fmt.day(S().t)}`, 'i').test(log().querySelector('.lh').textContent) && !log().querySelector('.dnav .step[disabled][aria-label="The day before"]'));
        G.ui.state.logDay = 0; G.render();
        check('the day before shows that day’s entries and a way back to today, and nothing ahead', /Day 0/.test(log().querySelector('.lh .sc').textContent) && /Won against/.test(log().textContent) && !!log().querySelector('.jump') && !log().querySelector('.day li.sep'));
        check('names in an entry are mentions with a hover card and a sheet', !!log().querySelector('.le .ref[data-ref]'));
        G.ui.state.logDay = null; G.render();
        check('realm events are entries too: a condition wearing off, a wound mending, a proposal lapsing', S().feed.some((f) => f.kind === 'status' && /wore off/.test(f.text)) && S().feed.some((f) => f.kind === 'mend') && S().feed.some((f) => f.kind === 'message' && /lapsed/.test(f.text)));
        document.querySelectorAll('.modal-layer').forEach((l) => l.remove()); // layers still closing
    fresh(); act('take-seat', {}); act('travel', { to: 1 }); act('hunt', { hours: 1 }); slashThrough(); act('travel', { to: 0 });
    const hrefs = new Set();
    const collect = (route) => { history.replaceState(null, '', '#/' + route); G.render(); G.ui.state.more = route; G.render(); document.querySelectorAll('#app a[href^="#/"]').forEach((a) => hrefs.add(a.getAttribute('href').replace(/[?].*$/, '').slice(2))); G.ui.state.more = null; };
    ['here', 'pack', 'people', 'map'].forEach(collect);
    document.querySelectorAll('#app nav.side a').forEach((a) => hrefs.add(a.getAttribute('href').slice(2)));
    act('travel', { to: 1 }); collect('map'); act('travel', { to: 0 }); // explore is offered where there is something to explore: the map in the field
    const wanted = ['here', 'map', 'people', 'pack', 'you', 'journal', 'messages', 'travel', 'rest', 'tavern', 'make', 'shop', 'home', 'policy', 'mind', 'knowledge', 'explore', 'realm', 'propose'];
    check('every route that is not the realm’s own is reached from the rail, Here or a More tray', wanted.every((r) => hrefs.has(r)), wanted.filter((r) => !hrefs.has(r)));
    history.replaceState(null, '', '#/here'); G.render(); G.ui.state.more = null; G.render();
    check('Here shows everything the place offers as a visible illustrated line and has no More', !document.querySelector('#app .more-tile, #app .more-tray:not(.open)') && ['travel', 'rest', 'tavern', 'make', 'shop'].every((r) => !!document.querySelector(`#app #stage a.go[href="#/${r}"]`)) && !!document.querySelector('#app #stage button.go[data-act="wait"]') && document.querySelectorAll('#app #stage .go[data-act="travel"]').length === 2);
    history.replaceState(null, '', '#/here'); G.render();
    const chip = document.querySelector('#app .peoplehere .ref[data-ref]');
    chip.click();
    check('clicking a person chip opens their sheet in the report’s dialog', document.querySelectorAll('.modal-layer:not(.closing) .modal').length === 1 && /^\s*\S/.test(document.querySelector('.modal .title').textContent) && !!document.querySelector('.modal .kind') && document.querySelectorAll('.modal .facts li').length <= 4 && document.querySelectorAll('.modal .section').length <= 2);
    G.sheet('item', 'Herbal Draught');
    check('a second sheet stacks a step down and right', document.querySelectorAll('.modal-layer:not(.closing)').length === 2 && document.querySelectorAll('.modal-layer:not(.closing)')[1].style.getPropertyValue('--depth') === '1');
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    check('Escape closes one sheet at a time', G.ui.sheetsOpen() === 1);
    document.querySelector('.modal-layer').dispatchEvent(new MouseEvent('click', { bubbles: true }));
    check('a click outside closes the sheet and frees the page', G.ui.sheetsOpen() === 0 && !document.getElementById('app').inert);
    check('the dead are told by the day they fell', (() => { G.state.people.rel[55].dead = true; G.state.people.rel[55].fellDay = 3; const r = G.ui.know.player(55); G.state.people.rel[55].dead = false; delete G.state.people.rel[55].fellDay; return r.gone === true && /fell day 3/.test(r.tip[0]); })());
    check('a hover card is the record of what the person knows: the item’s grade, its stats and its price', (() => { const r = G.ui.know.item("Recruit's Practice Blade"); return /Poor sword/.test(r.tip[0]) && r.tip.some((l) => /Attack 11/.test(l)); })());
    check('a place the person has not been tells nothing it has not seen', (() => { const r = G.ui.know.place(6); const sh = r.sheet(); return /not been/.test(sh.lede) && !(sh.sections || []).length; })());
    };

    // ---- tooltips and the find box
    fresh(); act('take-seat', {}); location.hash = '#/here'; G.render();
    G.ui.openSearch();
    check('the find box opens and lists what this person knows', document.getElementById('find').open && document.querySelectorAll('#find-r .hit').length > 0);
    document.getElementById('find').close();
    check('the find box knows the people, places and things this person has met', G.search.index().some((e) => e.kind === 'player') && G.search.index().some((e) => e.kind === 'place') && G.search.index().some((e) => e.kind === 'item'));
    // Every hash change above queues a redraw, and a redraw that swaps the rail for a side panel (or back) removes the name under the pointer, which closes its card:
    // point at a name only once the queue of redraws has run dry (no draw for 300 ms), then give the card its delay.
    let draws = 0; const draw0 = G.render; G.render = function () { draws++; return draw0.apply(this, arguments); };
    let quiet = 0, last = -1;
    const waitQuiet = setInterval(() => {
        quiet = draws === last ? quiet + 100 : 0; last = draws;
        if (quiet < 300) return;
        clearInterval(waitQuiet);
        document.querySelector('#app .ref').dispatchEvent(new PointerEvent('pointerover', { bubbles: true, clientX: 10, clientY: 10 }));
        setTimeout(finish, 500);
    }, 100);
    const finish = () => {
        (() => { const r = document.querySelector('#app .ref'); check('pointing at a name opens the report’s tooltip card', !!document.querySelector('#tips .tip') && /\S/.test(document.querySelector('#tips .tip').textContent), [location.hash, r && r.getClientRects().length, (window.__closes || []).slice(-3)]); })();
        shellChecks();
        app.hidden = true;
        out.insertAdjacentHTML('beforeend', `\nSMOKE: ${passed} passed, ${failed} failed\n`);
        document.title = `SMOKE ${failed ? 'FAIL' : 'PASS'}`;
        try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ }
    };
})();

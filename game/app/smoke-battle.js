/* smoke-battle.js: the battle lane's scripted checks (the fight screen, its menu, its descriptions and its log), loaded by test.html after smoke.js.
   Prints PASS/FAIL lines and one SMOKE-BATTLE summary into the same output. */
(function () {
    'use strict';
    const G = window.G, out = document.getElementById('out');
    let passed = 0, failed = 0;
    const check = (name, ok, extra) => { if (ok) passed++; else failed++; out.insertAdjacentHTML('beforeend', `<span class="${ok ? '' : 'fail'}">${ok ? 'PASS' : 'FAIL'} battle: ${name}${ok ? '' : ' ' + (extra === undefined ? '' : JSON.stringify(extra))}</span>\n`); };
    const fresh = () => { try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ } G.state = G.fresh(); G.boot(G.state); G.paused = true; G.ui.state.aimOpen = false; G.ui.state.bGroup = 0; G.ui.state.bIdx = 0; G.ui.state.bFocus = 'ability'; G.ui.state.bAim = 0; };
    const act = (name, args) => G.act(name, args);
    const S = () => G.state;
    const q = (sel) => document.querySelector(sel);
    const all = (sel) => [...document.querySelectorAll(sel)];
    const text = (sel) => (q(sel) || {}).textContent || '';
    const key = (k) => document.body.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true }));
    const onFight = (to = 1) => { fresh(); act('take-seat', {}); act('travel', { to }); act('hunt', { hours: 1 }); location.hash = '#/fight'; G.render(); };

    // ---- the screen: a message window, the foe and you, the clock, the command menu and the log, with the tour's hooks
    onFight();
    check('the fight draws a message window, the foe, the party, the clock, the command window and the log', ['.bt-msg', '.bt-foe', '.bt-party', '.bt-time', '.bt-cmd', '.bt-fightlog'].every((s) => !!q('#app ' + s)));
    check('the tour hooks are stable: move-menu, move-slash, battle-log', !!q('[data-tour="move-menu"]') && !!q('[data-tour="move-slash"][data-act="battle-move"]') && !!q('[data-tour="battle-log"]') && q('[data-tour="move-slash"]').closest('[data-tour="move-menu"]') !== null);
    check('the foe is told in bands only, as the person perceives it, and you in exact gauges', /\d of 4 bands/.test(text('.bt-foe')) && /Vitality\s*\d+ \/ \d+/.test(text('.bt-party')) && /Stamina/.test(text('.bt-party')) && /Focus/.test(text('.bt-party')) && /Morale/.test(text('.bt-party')));

    // ---- every offered move says what it costs, how long it takes, what it does and what is known of it
    const f0 = S().fight, defs = G.data.battle.abilities;
    check('the pack defines every move the fight offers', f0.opts.every((a) => !!defs[a] && !!defs[a].phases), f0.opts.filter((a) => !defs[a]));
    const tips = all('.bt-cmd .clist .copt').map((e) => e.dataset.tip || '');
    check('every move of the open group has a hover card with cost, timing, power or effect, and what the person knows', tips.length >= 3 && tips.every((t) => /Cost: /.test(t) && /Timing: \d+ ticks/.test(t) && /Aims at: /.test(t) && /Your fights: /.test(t)), tips.map((t) => t.slice(0, 60)));
    // Walk the cursor over every move of every group: the persistent panel must say the same things.
    const panels = [];
    G.fightUi.menuOf(S().fight).forEach((g, gi) => g.list.forEach((a, ii) => { G.ui.state.bGroup = gi; G.ui.state.bIdx = ii; G.ui.state.bFocus = 'ability'; G.ui.state.aimOpen = false; G.render(); panels.push([a, text('#bt-desc'), q('#bt-time') ? q('#bt-time').textContent : '']); }));
    check('the panel for each of the moves shows cost, timing in ticks, who it aims at and your fights', panels.length === S().fight.opts.length && panels.every(([a, t]) => /Cost/.test(t) && /Timing\d+ticks/.test(t.replace(/\s+/g, '')) && /Aims at/.test(t) && /Your fights/.test(t)), panels.filter(([a, t]) => !/Cost/.test(t)).map((p) => p[0]));
    const slashPanel = panels.find((p) => p[0] === 'slash')[1];
    check('Slash is told from the pack: 100% of the weapon force (A 11), 10 + 2 + 18 ticks, 6 stamina', /100% of your blade’s force \(A 11\)/.test(slashPanel) && /30 ticks: 10 startup · 2 resolves · 18 recovery/.test(slashPanel) && /6 stamina/.test(slashPanel), slashPanel.slice(0, 200));
    check('a move nothing is known of says "not tried yet"', panels.filter(([a]) => a !== 'slash').every(([a, t]) => /Your fights\s*(not tried yet|took|healed|\d+ of)/.test(t)) && panels.some(([a, t]) => /not tried yet/.test(t)));
    check('the clock draws the move under the cursor against the blow it can read', panels.every(([a, t, c]) => /You/.test(c) && /ticks/.test(c)));

    // ---- the keyboard: arrows move the cursor, Enter confirms, Esc backs out, 1-9 jump
    onFight();
    key('ArrowDown');
    check('the arrow keys move the cursor down the moves and the panel follows', q('.bt-cmd .clist .copt.cur') && q('.bt-cmd .clist .copt.cur').dataset.i === '1' && /^Aimed cut/.test(text('#bt-desc')), text('#bt-desc').slice(0, 30));
    key('3');
    check('a number key jumps to that move', q('.bt-cmd .clist .copt.cur').dataset.i === '2' && /^Punch/.test(text('#bt-desc')));
    key('Escape');
    check('Esc moves the cursor back to the groups', !!q('.bt-cmd .cgroup.cur') && !q('.bt-cmd .clist .copt.cur'));
    key('ArrowDown');
    check('on the groups the arrows change group and the list of moves follows', q('.bt-cmd .cgroup.on').dataset.i === '1' && /Wait/.test(text('.bt-cmd .clist')), text('.bt-cmd .clist'));
    key('Enter');
    check('Enter on a group moves into its moves', !!q('.bt-cmd .clist .copt.cur'));
    key('Enter');
    check('Enter on a move makes the move under the cursor', S().fight.rounds.length === 1 && S().fight.rounds[0].lines[0].ability === 'wait', S().fight.rounds[0] && S().fight.rounds[0].lines[0]);
    onFight();
    key('Enter');
    check('Enter at the start of a fight slashes', S().fight.rounds.length === 1 && S().fight.rounds[0].lines[0].ability === 'slash');

    // ---- the aim: a diagram of the parts known, chosen by keys or by a click
    onFight();
    key('ArrowDown'); key('Enter');
    const aims = all('.bt-cmd .aims .copt').map((e) => e.dataset.part);
    check('Aimed cut opens the aims: the foe’s parts as a list and as a diagram, without spending a move', aims.length > 4 && !!q('.bt-foe .plate') && all('.plate .part.can').length > 3 && S().fight.rounds.length === 0, aims);
    check('the foe’s parts it can be aimed at are those the person was offered', aims.every((p) => S().fight.aims.includes(p)) && S().fight.aims.every((p) => aims.includes(p)));
    key('ArrowRight'); key('ArrowDown');
    check('the arrows move the aim cursor over the parts', q('.aims .copt.cur').dataset.i === '3', q('.aims .copt.cur') && q('.aims .copt.cur').dataset.i);
    const want = S().fight.aims.length && aims[3];
    key('Enter');
    check('Enter makes the aimed cut at the chosen part', S().fight.rounds.length === 1 && S().fight.rounds[0].lines[0].ability === 'aimed-cut' && S().fight.rounds[0].lines[0].aim === want, S().fight.rounds[0] && S().fight.rounds[0].lines[0]);
    onFight();
    key('ArrowDown'); key('Enter'); key('Escape');
    check('Esc backs out of the aim without a move', !q('.bt-cmd .aims') && S().fight.rounds.length === 0);

    // ---- the mouse: a hover moves the cursor and the panel without a redraw; a click makes the move
    onFight();
    const row = q('.bt-cmd .clist .copt[data-i="2"]');
    row.dispatchEvent(new MouseEvent('mouseover', { bubbles: true }));
    check('hovering a move shows it in the panel and keeps the same row on the page', q('.bt-cmd .clist .copt[data-i="2"]') === row && /^Punch/.test(text('#bt-desc')) && row.classList.contains('cur'));
    q('.bt-cmd .clist .copt[data-i="0"]').click();
    check('clicking a move makes it', S().fight.rounds.length === 1);

    // ---- the log: the report's structure, one move to a line
    G.render();
    const rounds = all('.bt-fightlog .round');
    check('the log has one section per round, headed "Round N", in the report’s classes', rounds.length === 1 && /^Round 1$/.test(rounds[0].querySelector('h3').textContent) && !!rounds[0].querySelector('ol.log > li'), rounds.length);
    check('each line is numbered on the left and its names are mentions with art', !!rounds[0].querySelector('li .n.us') && /^1$/.test(rounds[0].querySelector('.n').textContent) && !!rounds[0].querySelector('.said .ref[data-kind="player"]') && !!rounds[0].querySelector('.said .ref[data-kind="monster"] img.ic'));
    check('the newest round is highlighted', rounds[rounds.length - 1].classList.contains('latest'));
    check('the message window tells the same last beat in the same words', /slashed at the/.test(text('.bt-msg')));
    // Play on until the foe has hit, and until a wound was told, then read their colors.
    let n = 0; const target = S().fight;
    while (S().fight && n++ < 40 && !S().fight.rounds.some((r) => r.lines.some((l) => l.dmg))) act('battle-move', { ability: S().fight.opts.includes('guard') ? 'guard' : 'wait' });
    if (S().fight) G.render();
    const hit = S().fight && S().fight.rounds.some((r) => r.lines.some((l) => l.dmg));
    check('a blow against you is told with its damage figure, colored by size', !hit || (!!q('.bt-log .dmg[data-damage]') && /hit .* damage\./.test(text('.bt-log'))), text('.bt-log').slice(0, 200));
    const hitLine = all('.bt-log li.them details.hit')[0];
    check('a line with something to show opens one disclosure, closed by default, in the report’s calc grammar', !hit || (!!hitLine && !hitLine.open && !!hitLine.querySelector('dl.calc dt') && /Damage/.test(hitLine.textContent)));
    check('a wound is told in the rust accent with its severity', !S().fight || !S().fight.rounds.some((r) => r.lines.some((l) => l.wounds && l.wounds.length)) || !!q('.bt-log .wound[data-severity]'));

    // ---- the end: the fight ends, the result follows, the sheet tells the same log
    fresh(); act('take-seat', {}); act('travel', { to: 1 }); act('hunt', { hours: 1 }); location.hash = '#/fight'; G.render();
    n = 0; while (S().fight && n++ < 60) key('Enter');
    check('the fight played by Enter alone ends, and the result screen follows', !S().fight && !!S().result && G.route().name === 'result', [n, location.hash]);
    G.render();
    q('#app .daylog .le.opens').click();
    const sheet = q('.modal-layer:not(.closing) .modal');
    check('the fight sheet draws the fighters as the report’s cards and the log in rounds', !!sheet && sheet.querySelectorAll('.stacks .card').length === 2 && sheet.querySelectorAll('.bt-log .round').length >= 2 && !!sheet.querySelector('.bt-log li .n') && !!sheet.querySelector('.card.foe'), sheet && sheet.textContent.slice(0, 120));
    check('the sheet ends the log with the fall in bold when the foe fell', S().result.outcome !== 'won' || !!sheet.querySelector('.bt-log .kill'));
    G.ui.closeSheets();

    // ---- a draught is a move with its pack figures, and the belt is told
    onFight();
    G.ui.state.bGroup = 3; G.ui.state.bIdx = 0; G.render();
    check('Help lists the draught with the count on the belt and its pack figures (40 vitality, 12 if sick)', /Drink a draught \(2\)/.test(text('.bt-cmd .clist')) && /restores 40 vitality at once, 12 if/.test(text('#bt-desc')), text('#bt-desc'));

    out.insertAdjacentHTML('beforeend', `SMOKE-BATTLE: ${passed} passed, ${failed} failed\n`);
    fresh(); act('take-seat', {}); location.hash = '#/here'; G.render();
})();

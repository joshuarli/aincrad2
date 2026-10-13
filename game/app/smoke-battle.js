/* smoke-battle.js: the battle lane's scripted checks (the fight screen, its menu, its descriptions and its log), loaded by test.html after smoke.js.
   Prints PASS/FAIL lines and one SMOKE-BATTLE summary into the same output. */
(function () {
    'use strict';
    const G = window.G, out = document.getElementById('out');
    let passed = 0, failed = 0;
    const check = (name, ok, extra) => { if (ok) passed++; else failed++; out.insertAdjacentHTML('beforeend', `<span class="${ok ? '' : 'fail'}">${ok ? 'PASS' : 'FAIL'} battle: ${name}${ok ? '' : ' ' + (extra === undefined ? '' : JSON.stringify(extra))}</span>\n`); };
    const fresh = () => { try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ } G.state = G.fresh(); G.boot(G.state); G.paused = true; Object.assign(G.ui.state, { bCur: null, bAim: 0, bDesc: 'move' }); };
    const act = (name, args) => G.act(name, args);
    const S = () => G.state;
    const q = (sel) => document.querySelector(sel);
    const all = (sel) => [...document.querySelectorAll(sel)];
    const text = (sel) => (q(sel) || {}).textContent || '';
    const key = (k) => document.body.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true }));
    const KEY_LIST = '123456789abcdefgh'.split('');
    const onFight = (to = 1) => { fresh(); act('take-seat', {}); act('travel', { to }); act('hunt', { hours: 1 }); location.hash = '#/fight'; G.render(); };

    // ---- the screen: a message window, the foe and you, the clock, the command menu and the log, with the tour's hooks
    onFight();
    check('the fight draws a message window, the foe, the party, the clock, the command window and the log', ['.bt-msg', '.bt-foe', '.bt-party', '.bt-time', '.bt-cmd', '.bt-fightlog'].every((s) => !!q('#app ' + s)));
    check('the tour hooks are stable: move-menu, move-slash, battle-log', !!q('[data-tour="move-menu"]') && !!q('[data-tour="move-slash"][data-act="battle-move"]') && !!q('[data-tour="battle-log"]') && q('[data-tour="move-slash"]').closest('[data-tour="move-menu"]') !== null);
    check('the foe is told in bands only, as the person perceives it, and you in exact gauges', /\d of 4 bands/.test(text('.bt-foe')) && /Vitality\s*\d+ \/ \d+/.test(text('.bt-party')) && /Stamina/.test(text('.bt-party')) && /Focus/.test(text('.bt-party')) && /Morale/.test(text('.bt-party')));

    // ---- the focus layout: you on the left, what is known of the foe and the log on the right, the decision in the centre
    const lay = G.views.fight(S(), G.route());
    check('the fight asks for the focus layout with a left panel (you) and a right panel (the foe and the log)', lay.layout === 'focus' && /sidepanel/.test(String(lay.left)) && /bt-foecard/.test(String(lay.right)) && /bt-fightlog/.test(String(lay.right)) && /data-tour="battle-log"/.test(String(lay.right)));
    check('the left panel tells you: level, experience, the four gauges, what is hurt, the blade and a draught tile that drinks', ['Level', 'Experience', 'Vitality', 'Stamina', 'Focus', 'Morale', 'What is hurt'].every((w) => String(lay.left).includes(w)) && /data-act="battle-move"[^>]*drink-draught/.test(String(lay.left).replace(/&quot;/g, '"')) && /Recruit/.test(String(lay.left)));
    check('the right panel gives the pack’s first sentence of the foe, what your fights showed, and its cue now', /It shows/.test(String(lay.right)) && /Your fights/.test(String(lay.right)) && String(lay.right).includes(G.fmt.first(G.data.foes[S().fight.kind].lede).slice(0, 30)));

    // ---- every move is a visible button: five columns, nothing behind a group, no second step
    const f0 = S().fight, defs = G.data.battle.abilities;
    check('the pack defines every move the fight offers', f0.opts.every((a) => !!defs[a] && !!defs[a].phases), f0.opts.filter((a) => !defs[a]));
    const cells = all('.bt-cmd .cell');
    check('every move offered is a visible button at once, in the five columns Strike, Pace, Defend, Help, Leave', cells.length === f0.opts.length && all('.bt-cmd .gcol').length === 5 && ['Strike', 'Pace', 'Defend', 'Help', 'Leave'].every((t) => all('.bt-cmd .gcol > header').some((h) => h.textContent.trim() === t)) && f0.opts.every((a) => !!q(`.bt-cmd .cell[data-a="${a}"][data-act="battle-move"]`)), cells.map((c) => c.dataset.a));
    check('nothing is hidden behind a group, a "more" or a second level', !q('.bt-cmd .cgroup, .bt-cmd .more, .bt-cmd [data-ui], .bt-cmd .clist') && cells.every((c) => !c.hidden));
    check('a button carries its cost chips', cells.filter((c) => G.data.battle.abilities[c.dataset.a].cost).every((c) => !!c.querySelector('.cc .u')));
    const tips = cells.map((e) => e.dataset.tip || '');
    check('every button has a hover card with cost, timing, power or effect, and what the person knows', tips.every((t) => /Cost: /.test(t) && /Timing: \d+ ticks/.test(t) && /Aims at: /.test(t) && /Your fights: /.test(t)), tips.map((t) => t.slice(0, 60)));
    // Walk the cursor over every move: the persistent panel must say the same things.
    const panels = [];
    cells.forEach((c) => { G.ui.state.bCur = c.dataset.a; G.render(); panels.push([c.dataset.a, text('#bt-desc'), q('#bt-time') ? q('#bt-time').textContent : '']); });
    check('the panel for each of the moves shows cost, timing in ticks, who it aims at and your fights', panels.length === S().fight.opts.length && panels.every(([a, t]) => /Cost/.test(t) && /Timing\d+ticks/.test(t.replace(/\s+/g, '')) && /Aims at/.test(t) && /Your fights/.test(t)), panels.filter(([a, t]) => !/Cost/.test(t)).map((p) => p[0]));
    const slashPanel = panels.find((p) => p[0] === 'slash')[1];
    check('Slash is told from the pack: 100% of the weapon force (A 11), 10 + 2 + 18 ticks, 6 stamina', /100% of your blade’s force \(A 11\)/.test(slashPanel) && /30 ticks: 10 startup · 2 resolves · 18 recovery/.test(slashPanel) && /6 stamina/.test(slashPanel), slashPanel.slice(0, 200));
    check('a move nothing is known of says "not tried yet"', panels.filter(([a]) => a !== 'slash').every(([a, t]) => /Your fights\s*(not tried yet|took|healed|you were|\d+ of)/.test(t)) && panels.some(([a, t]) => /not tried yet/.test(t)));
    check('the clock draws the move under the cursor against the blow it can read', panels.every(([a, t, c]) => /You/.test(c) && /ticks/.test(c)));

    // ---- the keyboard: arrows move over the visible grid, Enter confirms, numbers and letters jump
    onFight();
    key('ArrowDown');
    check('the arrow keys move the cursor down a column and the panel follows', q('.bt-cmd .cell.cur').dataset.a === 'aimed-cut' && /^Aimed cut at the/.test(text('#bt-desc')), text('#bt-desc').slice(0, 30));
    key('ArrowRight');
    check('left and right move to the next column at the same height', q('.bt-cmd .cell.cur').dataset.a === 'watch', q('.bt-cmd .cell.cur').dataset.a);
    key('3');
    check('a number key jumps to that button', q('.bt-cmd .cell.cur').dataset.a === 'punch' && /^Punch/.test(text('#bt-desc')));
    key('a');
    check('a letter jumps on past the ninth', q('.bt-cmd .cell.cur').dataset.a === 'rally', q('.bt-cmd .cell.cur').dataset.a);
    key('4'); key('Enter');
    check('Enter makes the move under the cursor', S().fight.rounds.length === 1 && S().fight.rounds[0].lines[0].ability === 'wait', S().fight.rounds[0] && S().fight.rounds[0].lines[0]);
    onFight();
    key('Enter');
    check('Enter at the start of a fight slashes', S().fight.rounds.length === 1 && S().fight.rounds[0].lines[0].ability === 'slash');

    // ---- the aim: always-visible part buttons, one click for 'Aimed cut at the head'
    onFight();
    const offered = S().fight.aims, shownAims = all('.bt-foe .aim [data-act]').map((e) => JSON.parse(e.dataset.args).aim);
    check('every part an aimed cut may go to is a visible button beside the foe, with the diagram', !!q('.bt-foe .plate') && offered.every((p) => shownAims.includes(p)) && shownAims.every((p) => offered.includes(p)) && all('.plate .part.can').length > 3 && all('.bt-foe .rchip').length > 0, [offered, shownAims]);
    q('.plate .part[data-part="head"]').dispatchEvent(new MouseEvent('click', { bubbles: true }));
    check('one click on the head makes an aimed cut at the head', S().fight.rounds.length === 1 && S().fight.rounds[0].lines[0].ability === 'aimed-cut' && S().fight.rounds[0].lines[0].aim === 'head', S().fight.rounds[0] && S().fight.rounds[0].lines[0]);
    onFight();
    const part = q('.plate .part[data-part="left-foreleg"]');
    part.dispatchEvent(new MouseEvent('mouseover', { bubbles: true }));
    check('pointing at a part names it in the panel, marks it, and sets what the Aimed cut button does', /^Aimed cut at the left foreleg/.test(text('#bt-desc')) && part.classList.contains('sel') && JSON.parse(q('.bt-cmd .cell[data-a="aimed-cut"]').dataset.args).aim === 'left-foreleg' && q('.bt-cmd .cell.cur').dataset.a === 'aimed-cut');
    q('.bt-cmd .cell[data-a="aimed-cut"]').click();
    check('the Aimed cut button goes where the part last pointed at is', S().fight.rounds.length === 1 && S().fight.rounds[0].lines[0].aim === 'left-foreleg', S().fight.rounds[0] && S().fight.rounds[0].lines[0]);
    onFight();
    key('2'); key('.'); key('.');
    const second = G.fightUi.cursorOf(S().fight).aims[2];
    check('the period and comma step the aim over the parts and the panel names it', new RegExp(`^Aimed cut at the ${second.replace(/-/g, ' ')}`).test(text('#bt-desc')), text('#bt-desc').slice(0, 40));
    key('Enter');
    check('Enter makes the aimed cut at that part', S().fight.rounds.length === 1 && S().fight.rounds[0].lines[0].ability === 'aimed-cut' && S().fight.rounds[0].lines[0].aim === second, S().fight.rounds[0] && S().fight.rounds[0].lines[0]);
    onFight();
    const chip = q('.bt-foe .rchip');
    chip.click();
    check('a wider aim (a region) is one click too', S().fight.rounds.length === 1 && S().fight.rounds[0].lines[0].aim === chip.dataset.part, S().fight.rounds[0] && S().fight.rounds[0].lines[0]);

    // ---- the mouse: a hover moves the cursor and the panel without a redraw; a click makes the move
    onFight();
    const row = q('.bt-cmd .cell[data-a="punch"]');
    row.dispatchEvent(new MouseEvent('mouseover', { bubbles: true }));
    check('hovering a move shows it in the panel and keeps the same button on the page', q('.bt-cmd .cell[data-a="punch"]') === row && /^Punch/.test(text('#bt-desc')) && row.classList.contains('cur'));
    q('[data-tour="move-slash"]').click();
    check('clicking a move makes it', S().fight.rounds.length === 1 && S().fight.rounds[0].lines[0].ability === 'slash');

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
    G.ui.state.bCur = 'drink-draught'; G.render();
    check('the draught button shows the count on the belt and its pack figures (40 vitality, 12 if drunk lately)', /Draught ×2/.test(text('.bt-cmd .cell[data-a="drink-draught"]')) && /restores 40 vitality at once, 12 if one was drunk in the last 240 ticks/.test(text('#bt-desc')), text('#bt-desc'));

    out.insertAdjacentHTML('beforeend', `SMOKE-BATTLE: ${passed} passed, ${failed} failed\n`);
    fresh(); act('take-seat', {}); location.hash = '#/here'; G.render();

})();

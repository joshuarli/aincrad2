/* smoke-battle-layout.js: the fight screen's layout contract, measured with the page really laid out (test-battle.html links the stylesheets and the window is the page).
   Every region of the fight keeps its rectangle (within 1 px) whatever the cursor, a hover, a part pointed at, a resolved round, a long log or the end of the fight does:
   the foe's plate, your work, the log, the beat, the clock, the aim, the description, the right leaf's two columns of cards and the feet, and the window itself does not
   scroll. The description is held to the same rule as the others: whole, never clipped, for every move and every part. Run it at each size:
     Chrome --headless=new --window-size=1440,900 --dump-dom --virtual-time-budget=60000 game/test-battle.html   (and 1280,720; 1920,1080) */
(function () {
    'use strict';
    const G = window.G, out = document.getElementById('out');
    out.style.display = 'block';
    let passed = 0, failed = 0;
    const log = (line) => out.insertAdjacentHTML('beforeend', `<span>${line.replace(/</g, '&lt;')}</span>\n`);
    const check = (name, ok, extra) => { if (ok) passed++; else failed++; log(`${ok ? 'PASS' : 'FAIL'} battle layout: ${name}${ok ? '' : ' ' + JSON.stringify(extra === undefined ? '' : extra)}`); };
    const q = (s) => document.querySelector(s), all = (s) => [...document.querySelectorAll(s)];
    const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
    const S = () => G.state;
    const act = (n, a) => G.act(n, a);
    const key = (k) => document.body.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true }));
    const KEY_LIST = '123456789abcdefgh'.split('');
    const SIZE = `${innerWidth}x${innerHeight}`;

    const REGIONS = ['.bt-foe', '.bt-scene', '.bt-scene .plate', '.bt-foe .work', '.bt-fightlog', '.bt-beat', '.bt-time', '.bt-time .beads', '.bt-foe .aim', '.bt-desc',
        '.toolrow', '.bt-cmd', '.bt-cmd .ocol:nth-child(1)', '.bt-cmd .ocol:nth-child(2)', '.bt-cmd .ocol:nth-child(1) .opt:nth-of-type(2)', '.bt-cmd .ocol:nth-child(2) .gcol:nth-child(2) .opt:nth-of-type(3)',
        '.foot[data-key="foot-l"]', '.foot[data-key="foot-r"]', '.sundial'];
    const rects = () => Object.fromEntries(REGIONS.map((sel) => { const e = q(sel); if (!e) return [sel, null]; const r = e.getBoundingClientRect(); return [sel, [r.left, r.top, r.width, r.height]]; }));
    // Which cards are offered changes from round to round (a riposte opens, an advance appears), so across rounds the list of cards may grow or regroup: its top, left and width
    // hold, and the longest list is held to the leaf below. Everything else holds exactly.
    const FLEX = new Set(['.bt-cmd', '.bt-cmd .ocol:nth-child(1)', '.bt-cmd .ocol:nth-child(2)']), CARDS = new Set(['.bt-cmd .ocol:nth-child(1) .opt:nth-of-type(2)', '.bt-cmd .ocol:nth-child(2) .gcol:nth-child(2) .opt:nth-of-type(3)']);
    const moved = (a, b, skip, rounds) => REGIONS.filter((sel) => sel !== skip && !(rounds && CARDS.has(sel))).filter((sel) => !a[sel] || !b[sel] || a[sel].some((v, i) => !(rounds && FLEX.has(sel) && i === 3) && Math.abs(v - b[sel][i]) > 1));
    // The columns and the strip take a moment to settle into the focus layout: wait until the stage stops moving.
    const still = async () => { let last = ''; for (let i = 0; i < 60; i++) { await sleep(100); const r = q('.stage') ? q('.stage').getBoundingClientRect() : null, now = r ? [r.left, r.top, r.width, r.height].join() : ''; if (now === last && now) { await sleep(400); const r2 = q('.stage').getBoundingClientRect(); if ([r2.left, r2.top, r2.width, r2.height].join() === now) return; } last = now; } };
    const draw = async () => { G.render(); await sleep(30); G.ui.fit(); };

    async function run() {
        try { localStorage.setItem('aincrad-tutorial', JSON.stringify({ state: 'dismissed', phase: 'tour', tour: 0, skipped: {}, seen: {} })); } catch (e) { /* none */ }
        if (G.tutorial && G.tutorial.reload) G.tutorial.reload();
        document.getElementById('app').hidden = false;
        try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ }
        G.state = G.fresh(); G.boot(G.state); G.paused = true;
        act('take-seat', {}); act('set-policy', { fights: 'by-hand' }); act('travel', { to: 1 }); act('hunt', { hours: 1 });
        history.replaceState(null, '', '#/fight'); await draw();
        check('the stage does not slide or fade in on the fight: nothing about it is animating from the first frame', q('.stage').getAnimations().length === 0 && getComputedStyle(q('.stage')).transform === 'none', q('.stage').getAnimations().map((a) => a.animationName));
        await still();
        const base = rects();
        check(`the fight has layout (every region has size) @${SIZE}`, REGIONS.every((sel) => base[sel] && base[sel][2] > 0 && base[sel][3] > 0), REGIONS.filter((sel) => !base[sel] || !base[sel][2] || !base[sel][3]));
        check('the window does not scroll', document.documentElement.scrollHeight <= innerHeight && document.documentElement.scrollWidth <= innerWidth, [document.documentElement.scrollHeight, innerHeight]);
        const same = async (name, skip) => { await sleep(60); const now = rects(), m = moved(base, now, skip); check(name, m.length === 0, m.length ? [m[0], base[m[0]], now[m[0]]] : m); };

        key('ArrowDown'); await same('moving the cursor down a column moves nothing');
        key('ArrowRight'); key('ArrowRight'); key('ArrowUp'); await same('moving it across the columns moves nothing');
        all('.bt-cmd .opt').forEach((c) => c.dispatchEvent(new MouseEvent('mouseover', { bubbles: true })));
        await same('hovering every move moves nothing');
        for (let i = 0; i < 17; i++) key(KEY_LIST[i]);
        await same('jumping by number and letter to every button moves nothing');
        all('.bt-foe .aim [data-ai]').forEach((el) => el.dispatchEvent(new MouseEvent('mouseover', { bubbles: true })));
        await same('pointing at every part and region moves nothing');
        key('2'); for (let i = 0; i < 6; i++) key('.');
        await same('stepping the aim moves nothing');
        key('1'); key('Enter'); await draw(); await sleep(200); await same('a resolved round moves nothing');
        let n = 0, bad = null;
        while (S().fight && n++ < 25) { key('Enter'); await draw(); if (!S().fight) break; const m = moved(base, rects(), null, true); if (m.length) { bad = [`round ${S().fight.rounds.length}`, m]; break; } }
        check('every round of a long fight leaves every region where it was', n > 1 && !bad, bad);

        // A foe down, you nearly down and wounded in places, a long log: the strict case just before the end.
        act('hunt', { hours: 1 }); history.replaceState(null, '', '#/fight'); await draw(); await still();
        const b2 = rects();
        const f = S().fight;
        if (f) {
            f.foeHp = 0; f.vit = 9; f.myHurt = [['left-arm', 'crippled'], ['torso', 'wounded'], ['head', 'wounded'], ['right-leg', 'gone']]; f.foeHurt = f.aims.slice(0, 5).map((p, i) => [p, ['wounded', 'crippled', 'gone'][i % 3]]);
            for (let i = 0; i < 14; i++) f.rounds.push({ round: f.rounds.length + 1, lines: [{ us: true, n: 2 * i + 1, ability: 'slash', aim: null, strike: true, landed: true, wounds: [{ part: 'head', cond: 'crippled' }], heal: 0 }, { n: 2 * i + 2, dmg: 9, hurt: [{ part: 'torso', cond: 'wounded' }] }] });
            G.ui.state.bCur = 'guard'; await draw(); await sleep(300);
            const m2 = moved(b2, rects(), null, true);
            check('a foe down, you nearly down, wounded in places, and a log of many rounds move nothing', m2.length === 0, m2.length ? [m2[0], b2[m2[0]], rects()[m2[0]]] : m2);
            const t = q('.bt-fightlog .tail');
            check('the log is a tail: the newest rounds that fit and one "All rounds" button, with no scrolling', !!t && Number(t.dataset.hidden) > 0 && !!q('.bt-fightlog .allbar:not([hidden]) .allbtn') && /^All rounds$/.test((q('.bt-fightlog .allbtn') || {}).textContent || '') && q('.bt-fightlog .round.latest') && !q('.bt-fightlog .round.latest[hidden]'), t && t.dataset.hidden);
        } else check('a second fight to stretch', false);
        // The beat and your work are text that changes with the state: each has the room of its longest, so a long cue or a long tally moves nothing under it.
        act('hunt', { hours: 1 }); history.replaceState(null, '', '#/fight'); await draw(); await still();
        const g = S().fight;
        if (g) {
            const cues = Object.keys(G.data.terms.cue), box = (sel) => { const r = q(sel).getBoundingClientRect(); return [r.top, r.height]; };
            let worst = null; const base3 = box('.bt-time');
            for (const lands of [null, 2, 24]) for (const cue of cues) {
                g.cue = cue; g.lands = lands; await draw();
                const b = box('.bt-time'), d = q('.bt-desc').getBoundingClientRect();
                if (Math.abs(b[0] - base3[0]) > 1 || Math.abs(b[1] - base3[1]) > 1) { worst = [cue, lands, b, base3]; break; }
            }
            check('the beat keeps its room whatever the foe shows and whether its blow can be read', !worst, worst);
            g.cue = cues[0]; g.lands = 10;
            for (let i = 0; i < 30; i++) g.rounds.push({ round: g.rounds.length + 1, lines: [{ us: true, n: 2 * i + 1, ability: 'slash', aim: null, strike: true, landed: i % 2 === 0, wounds: [], heal: 0 }, { n: 2 * i + 2, dmg: 9, hurt: [] }] });
            await draw();
            const w = q('.bt-foe .work'), wr = w.getBoundingClientRect();
            check('a long tally of your work stays in its own room and moves nothing', wr.height === b2[ '.bt-foe .work' ][3] || Math.abs(wr.height - b2['.bt-foe .work'][3]) <= 1, [wr.height, b2['.bt-foe .work']]);
            // Every part of the foe hurt: the plate's legend still stands inside its plate.
            g.foeHurt = g.aims.map((p, i) => [p, ['wounded', 'crippled', 'gone'][i % 3]]); await draw();
            const pl = q('.bt-scene .plate').getBoundingClientRect(), lg = q('.bt-scene .legend').getBoundingClientRect();
            check('with every part hurt the plate tells all of it and the words stay inside the plate', lg.bottom <= pl.bottom + 1 && lg.top >= pl.top - 1, [lg.top, lg.bottom, pl.top, pl.bottom]);
        } else check('a third fight to stretch the beat', false);
        // The longest list the pack offers (eighteen moves: a riposte on top of the seventeen) fits the right leaf above its foot.
        {
            const f3 = S().fight || g;
            f3.opts = ['slash', 'aimed-cut', 'riposte', 'parry', 'punch', 'guard', 'dodge', 'wait', 'watch', 'flee', 'surrender', 'withdraw', 'disengage', 'protect', 'rally', 'drink-draught', 'warning', 'call-out'];
            await draw();
            const foot = q('.foot[data-key="foot-r"]').getBoundingClientRect(), cmd = q('.bt-cmd').getBoundingClientRect();
            const last = all('.bt-cmd .opt').map((o) => o.getBoundingClientRect().bottom);
            check('all eighteen moves stand above the right foot, every one in view', all('.bt-cmd .opt').length === 18 && Math.max(...last) <= foot.top + 1 && cmd.bottom <= foot.top + 1, [Math.max(...last), foot.top]);
        }
        // The description is never clipped: every move, and every part an aimed cut may go to.
        {
            const f2 = S().fight || g;
            const clipped = [];
            for (const a of f2.opts) { G.ui.state.bCur = a; G.ui.state.bDesc = 'move'; await draw(); const d = q('#bt-desc'); if (d.scrollHeight > d.clientHeight + 1) clipped.push([a, d.scrollHeight, d.clientHeight]); }
            for (let i = 0; i < f2.aims.length; i++) { Object.assign(G.ui.state, { bCur: 'aimed-cut', bAim: i, bDesc: 'part' }); await draw(); const d = q('#bt-desc'); if (d.scrollHeight > d.clientHeight + 1) clipped.push([f2.aims[i], d.scrollHeight, d.clientHeight]); }
            check('the description of every move and of every part is whole in its card, nothing cut', clipped.length === 0, clipped);
            const cards = all('.bt-cmd .opt').filter((o) => o.scrollHeight > o.clientHeight + 1 || [...o.querySelectorAll('.nm, .cs, .wh, .dz, .yr')].some((n) => n.scrollWidth > n.clientWidth + 1));
            check('every card shows its three lines whole, nothing cut', cards.length === 0, cards.map((c) => c.dataset.a));
            check('the clock, the aim and the log are whole in their regions', ['.bt-time', '.bt-foe .aim', '.bt-beat', '.bt-foe .work'].every((sel) => { const e = q(sel); return e.scrollHeight <= e.clientHeight + 1; }));
        }
        log(`\nBATTLE LAYOUT SMOKE ${SIZE}: ${passed} passed, ${failed} failed`);
        document.title = `BATTLE LAYOUT ${failed ? 'FAIL' : 'PASS'}`;
    }
    run().catch((e) => { log(`THROW ${e && e.stack || e}`); log(`\nBATTLE LAYOUT SMOKE ${SIZE}: ${passed} passed, ${failed + 1} failed`); });
})();

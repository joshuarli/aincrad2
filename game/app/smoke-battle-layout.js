/* smoke-battle-layout.js: the fight screen's layout contract, measured with the page really laid out (test-battle.html links the stylesheets and the window is the page).
   Every region of the fight keeps its rectangle (within 1 px) whatever the cursor, a hover, a part pointed at, a resolved round, a long log or the end of the fight does:
   the message window, the scene (the foe, its art, its info, its aim), your panel on the left, the foe card and the log on the right, the clock, the command window with its
   five columns and its description, and the window itself does not scroll. Run it at each size:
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

    const REGIONS = ['.bt-msg', '.bt-scene', '.bt-foe', '.bt-foe .art', '.bt-foe .info', '.bt-foe .aim', '.bt-foe .plate', '.bt-foe .regions', '.bt-time', '.bt-cmd', '.bt-cmd .grid',
        '.bt-cmd .gcol:nth-child(1)', '.bt-cmd .gcol:nth-child(5)', '.bt-cmd .cell:nth-child(2)', '.bt-cmd .gcol:nth-child(4) .cell:nth-child(6)', '.bt-desc',
        '.lpanel .sidepanel', '.bt-party', '.ctx .sidepanel', '.bt-foecard', '.bt-fightlog'];
    const rects = () => Object.fromEntries(REGIONS.map((sel) => { const e = q(sel); if (!e) return [sel, null]; const r = e.getBoundingClientRect(); return [sel, [r.left, r.top, r.width, r.height]]; }));
    const moved = (a, b, skip) => REGIONS.filter((sel) => sel !== skip).filter((sel) => !a[sel] || !b[sel] || a[sel].some((v, i) => Math.abs(v - b[sel][i]) > 1));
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
        all('.bt-cmd .cell').forEach((c) => c.dispatchEvent(new MouseEvent('mouseover', { bubbles: true })));
        await same('hovering every move moves nothing');
        for (let i = 0; i < 17; i++) key(KEY_LIST[i]);
        await same('jumping by number and letter to every button moves nothing');
        all('.bt-foe .aim [data-ai]').forEach((el) => el.dispatchEvent(new MouseEvent('mouseover', { bubbles: true })));
        await same('pointing at every part and region moves nothing');
        key('2'); for (let i = 0; i < 6; i++) key('.');
        await same('stepping the aim moves nothing');
        key('1'); key('Enter'); await draw(); await sleep(200); await same('a resolved round moves nothing');
        let n = 0, bad = null;
        while (S().fight && n++ < 25) { key('Enter'); await draw(); if (!S().fight) break; const m = moved(base, rects()); if (m.length) { bad = [`round ${S().fight.rounds.length}`, m]; break; } }
        check('every round of a long fight leaves every region where it was', n > 1 && !bad, bad);

        // A foe down, you nearly down and wounded in places, a long log: the strict case just before the end.
        act('hunt', { hours: 1 }); history.replaceState(null, '', '#/fight'); await draw(); await still();
        const b2 = rects();
        const f = S().fight;
        if (f) {
            f.foeHp = 0; f.vit = 9; f.myHurt = [['left-arm', 'crippled'], ['torso', 'wounded'], ['head', 'wounded'], ['right-leg', 'gone']]; f.foeHurt = f.aims.slice(0, 5).map((p, i) => [p, ['wounded', 'crippled', 'gone'][i % 3]]);
            for (let i = 0; i < 14; i++) f.rounds.push({ round: f.rounds.length + 1, lines: [{ us: true, n: 2 * i + 1, ability: 'slash', aim: null, strike: true, landed: true, wounds: [{ part: 'head', cond: 'crippled' }], heal: 0 }, { n: 2 * i + 2, dmg: 9, hurt: [{ part: 'torso', cond: 'wounded' }] }] });
            G.ui.state.bCur = 'guard'; await draw(); await sleep(300);
            const m2 = moved(b2, rects());
            check('a foe down, you nearly down, wounded in places, and a log of many rounds move nothing', m2.length === 0, m2.length ? [m2[0], b2[m2[0]], rects()[m2[0]]] : m2);
            const t = q('.bt-fightlog .tail');
            check('the log is a tail: the newest rounds that fit and one "All rounds" button, with no scrolling', !!t && Number(t.dataset.hidden) > 0 && !!q('.bt-fightlog .allbar:not([hidden]) .allbtn') && /^All rounds$/.test((q('.bt-fightlog .allbtn') || {}).textContent || '') && q('.bt-fightlog .round.latest') && !q('.bt-fightlog .round.latest[hidden]'), t && t.dataset.hidden);
        } else check('a second fight to stretch', false);
        log(`\nBATTLE LAYOUT SMOKE ${SIZE}: ${passed} passed, ${failed} failed`);
        document.title = `BATTLE LAYOUT ${failed ? 'FAIL' : 'PASS'}`;
    }
    run().catch((e) => { log(`THROW ${e && e.stack || e}`); log(`\nBATTLE LAYOUT SMOKE ${SIZE}: ${passed} passed, ${failed + 1} failed`); });
})();

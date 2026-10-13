/* smoke-layout.js: the page must not jerk. It measures the landmarks (the strip, the rail, the You card, the stage and its children, the controls, the day log) before and
   after an act, a click, a hover and a route change, with the page really laid out (test-layout.html links the stylesheets), and fails when something moves that should not.

   What must hold after an act on the same screen (the screen's own content may change; the frame may not):
     - the strip, the rail, the You card, the day log's frame and the stage's left edge and width move by no more than 1 px; the window does not scroll;
     - the day log keeps the reader's place (scrolled up stays up; at the bottom stays at the bottom with the newest entry in view);
     - a focused control is still focused (found again by its key) and a tooltip opens without moving anything;
     - nothing that breathes or pulses (an infinite animation) starts over because the page was drawn again.
   On the Fight screen the scene, the command window and the clock are strict too: they do not change size or position when the cursor moves, a move resolves or the log grows.
   `window.Layout` holds the measuring helpers; the numbers print as `MOVE` lines (open test-layout.html in a browser, or see .work/tmp for the runner). */
(function () {
    'use strict';
    const G = window.G, out = document.getElementById('out');
    let passed = 0, failed = 0;
    const log = (line) => out.insertAdjacentHTML('beforeend', `<span>${line.replace(/</g, '&lt;')}</span>\n`);
    const check = (name, ok, extra) => { if (ok) passed++; else failed++; log(`${ok ? 'PASS' : 'FAIL'} ${name}${ok ? '' : ' ' + JSON.stringify(extra === undefined ? '' : extra)}`); };
    const q = (s) => document.querySelector(s), all = (s) => [...document.querySelectorAll(s)];
    const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
    const r1 = (n) => Math.round(n * 10) / 10;

    // ---- measuring -----------------------------------------------------------------------------------------------------------------------
    const FRAME = ['#strip', '.rail', '.rail .you', '.ctx', '.daylog', '.daylog .dhead'];
    const viewRect = (el) => { const b = el.getBoundingClientRect(); return { x: r1(b.left), y: r1(b.top), w: r1(b.width), h: r1(b.height) }; };
    const docRect = (el) => { const b = el.getBoundingClientRect(); return { x: r1(b.left + scrollX), y: r1(b.top + scrollY), w: r1(b.width), h: r1(b.height) }; };
    const keyOf = (el) => (el.dataset && (el.dataset.key || (el.dataset.act && el.dataset.act + el.dataset.args) || el.dataset.ui || el.dataset.ref || el.dataset.hover)) || el.id || el.getAttribute('href') || `${el.tagName}.${String(el.className).split(' ')[0]}:${(el.textContent || '').trim().slice(0, 18)}`;
    function snapshot() {
        const frame = {};
        FRAME.forEach((sel) => { const el = q(sel); frame[sel] = el ? viewRect(el) : null; });
        const stage = q('.stage');
        const kids = stage ? [...stage.children].map((c, i) => ({ k: `${i}:${c.tagName}.${String(c.className).split(' ')[0]}`, r: docRect(c) })) : [];
        const controls = {};
        all('#stage [data-act], #stage [data-ui], #stage .vtile, #stage .itile').forEach((el) => { if (el.getClientRects().length) controls[keyOf(el)] = docRect(el); });
        const entries = q('.daylog .entries');
        const active = document.activeElement && document.activeElement.closest && document.activeElement.closest('#app') ? keyOf(document.activeElement) : null;
        return {
            frame, stage: stage ? viewRect(stage) : null, kids, controls, active, scrollY: scrollY, scrollX: scrollX,
            log: entries ? { top: Math.round(entries.scrollTop), bottom: Math.round(entries.scrollHeight - entries.clientHeight - entries.scrollTop), h: entries.scrollHeight } : null,
            anim: new Set(document.getAnimations().filter((a) => a.effect && a.effect.getTiming().iterations === Infinity)),
        };
    }
    const differ = (a, b, tol = 1) => !a !== !b || (a && b && (Math.abs(a.x - b.x) > tol || Math.abs(a.y - b.y) > tol || Math.abs(a.w - b.w) > tol || Math.abs(a.h - b.h) > tol));
    const delta = (a, b) => (a && b ? `dx ${r1(b.x - a.x)} dy ${r1(b.y - a.y)} dw ${r1(b.w - a.w)} dh ${r1(b.h - a.h)}` : 'appeared or vanished');
    // Everything that moved between two snapshots, and a shift score: the sum of how far each stage child and control moved or grew (0 is a still page).
    function compare(a, b, strict = []) {
        const moves = [];
        FRAME.forEach((sel) => { if (differ(a.frame[sel], b.frame[sel])) moves.push({ what: sel, d: delta(a.frame[sel], b.frame[sel]) }); });
        if (a.stage && b.stage && (Math.abs(a.stage.x - b.stage.x) > 1 || Math.abs(a.stage.w - b.stage.w) > 1)) moves.push({ what: '.stage (left edge or width)', d: delta(a.stage, b.stage) });
        if (a.scrollY !== b.scrollY || a.scrollX !== b.scrollX) moves.push({ what: 'window scroll', d: `${a.scrollY} to ${b.scrollY}` });
        let score = 0;
        a.kids.forEach((k, i) => { const n = b.kids[i]; if (n && n.k === k.k) score += Math.abs(n.r.y - k.r.y) + Math.abs(n.r.x - k.r.x) + Math.abs(n.r.h - k.r.h) + Math.abs(n.r.w - k.r.w); });
        Object.keys(a.controls).forEach((k) => { if (b.controls[k]) score += Math.abs(b.controls[k].x - a.controls[k].x) + Math.abs(b.controls[k].y - a.controls[k].y); });
        strict.forEach((sel) => { const x = a.strict && a.strict[sel], y = b.strict && b.strict[sel]; if (x && y && differ(x, y)) moves.push({ what: sel, d: delta(x, y) }); });
        return { moves, score: Math.round(score) };
    }
    // Run something and compare the page before and after it. `strict` are extra selectors whose rectangle must not change.
    async function measure(name, action, o = {}) {
        const strict = o.strict || [];
        await sleep(o.settle || 700);
        const a = snapshot(); a.strict = {}; strict.forEach((s) => { const el = q(s); if (el) a.strict[s] = docRect(el); });
        await action();
        await sleep(o.settle || 700);
        const b = snapshot(); b.strict = {}; strict.forEach((s) => { const el = q(s); if (el) b.strict[s] = docRect(el); });
        const res = compare(a, b, strict);
        const replayed = [...b.anim].filter((x) => !a.anim.has(x) && x.effect && x.effect.target && x.effect.target.isConnected).length;
        const log0 = a.log, log1 = b.log;
        log(`MOVE ${name}: score ${res.score}${res.moves.length ? ' | ' + res.moves.map((m) => `${m.what} ${m.d}`).join(' | ') : ''}${replayed ? ` | ${replayed} infinite animation(s) restarted` : ''}${log0 && log1 ? ` | log top ${log0.top}->${log1.top} bottom ${log0.bottom}->${log1.bottom}` : ''}${a.active !== b.active ? ` | focus ${a.active} -> ${b.active}` : ''}`);
        return { ...res, replayed, a, b, name };
    }
    window.Layout = { snapshot, compare, measure, sleep, docRect };

    // ---- the flows ----------------------------------------------------------------------------------------------------------------------------
    const act = (n, a) => G.act(n, a);
    const go = (route) => { history.replaceState(null, '', '#/' + route); G.render(); };
    const newLife = () => { try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ } G.state = G.fresh(); G.boot(G.state); G.paused = true; G.ui.logSeen = undefined; go('arrival'); act('take-seat', {}); go('here'); };
    const FIGHT_STRICT = ['.bt-scene', '.bt-cmd', '.bt-time'];

    async function run() {
        document.head.insertAdjacentHTML('beforeend', '<style>#app { transition: none !important; }</style>'); // the columns animate between layouts; measure where they settle
        const app = document.getElementById('app'); app.hidden = false;
        newLife();
        const frameOk = (r) => r.moves.length === 0;

        // an act on the same screen, with the page scrolled
        scrollTo(0, 60);
        let r = await measure('Accept (an act on Here, page scrolled 60px)', async () => { act('reply', { id: 31, accept: true }); });
        check('an act on Here moves nothing in the frame and does not scroll the window', frameOk(r) && r.replayed === 0, r.moves);
        scrollTo(0, 0);

        // a tooltip opens
        r = await measure('hover a tile (its card opens)', async () => { const t = q('.vtile'); t.dispatchEvent(new PointerEvent('pointerover', { bubbles: true, clientX: 10, clientY: 10 })); });
        check('opening a card moves nothing', frameOk(r) && r.score === 0, r);

        // a route change keeps the frame
        r = await measure('Here -> Travel (a route change)', async () => { go('travel'); });
        check('a route change leaves the strip, the rail and the log where they were', r.moves.filter((m) => m.what !== 'window scroll').length === 0, r.moves);
        r = await measure('walk to West Field and back to Here', async () => { act('travel', { to: 1 }); go('hunt'); });
        check('walking and changing screen keeps the frame', r.moves.filter((m) => m.what !== 'window scroll').length === 0, r.moves);

        // a control with focus keeps it; a stepper does not move
        const plus = q('.stepper .step:last-child'); plus.focus();
        r = await measure('Hunt stepper + (focused button clicked)', async () => { q('.stepper .step:last-child').click(); });
        check('a click on a stepper keeps the focus on it and moves nothing', r.b.active === r.a.active && frameOk(r) && r.score === 0, [r.a.active, r.b.active, r.moves, r.score]);

        // the day log keeps the reader's place
        newLife();
        for (let i = 0; i < 14; i++) act('wait', { minutes: 5 });
        go('here');
        await sleep(700);
        const ent = q('.daylog .entries'); ent.scrollTop = 0;
        r = await measure('a redraw with the day log scrolled to its top (a stepper-like data-ui click)', async () => { G.ui.state.logDay = null; G.render(); }, { settle: 500 });
        check('a redraw leaves a log scrolled up where it was', q('.daylog .entries').scrollTop === 0, q('.daylog .entries').scrollTop);
        q('.daylog .entries').scrollTop = q('.daylog .entries').scrollHeight; await sleep(100);
        r = await measure('a new entry arrives while the log is at its bottom', async () => { act('wait', { minutes: 5 }); }, { settle: 600 });
        check('a new entry leaves the reader at the newest line, and moves nothing else', r.b.log.bottom <= 2 && r.moves.length === 0, [r.b.log, r.moves]);
        const lastRow = all('.daylog .le').pop();
        check('the newest entry is inside the log pane (in view)', (() => { const e = q('.daylog .entries').getBoundingClientRect(), l = lastRow.getBoundingClientRect(); return l.bottom <= e.bottom + 1 && l.top >= e.top - 1; })());

        // NO RESIZE ANIMATIONS: no layout property of the shell has a CSS transition or animation, and a resize (or a change of layout at a route change) starts none.
        const LAYOUT_PROPS = /^(all|width|height|min-width|max-width|min-height|max-height|margin.*|padding.*|gap|row-gap|column-gap|grid-template.*|flex|flex-basis|font-size|top|left|right|bottom|inset.*|translate)$/;
        const shell = ['#strip', '#app', '.rail', '.lcol', '.stage', '.ctx', '.banner', '.vtile', '.dial', '.daylog', '.tbl td', '.sidepanel', '.pbody', '.tailbody', '.allbar'];
        const animating = [];
        for (const sel of shell) for (const el of all(sel).slice(0, 3)) {
            const cs = getComputedStyle(el);
            const props = cs.transitionProperty.split(',').map((p) => p.trim());
            if (parseFloat(cs.transitionDuration) > 0 && props.some((p) => LAYOUT_PROPS.test(p))) animating.push(`${sel} transitions ${props.filter((p) => LAYOUT_PROPS.test(p)).join(', ')}`);
            if (cs.animationName !== 'none' && /^(stage-in|le-in)$/.test(cs.animationName) === false && /width|height|margin|padding|gap|top|left/.test(cs.animationName)) animating.push(`${sel} animates ${cs.animationName}`);
        }
        check('no layout property of the shell has a CSS transition or animation', animating.length === 0, animating);
        const root = document.documentElement;
        window.dispatchEvent(new Event('resize')); await sleep(30);
        check('a resize event freezes all motion at once: html.resizing is set and nothing is animating', root.classList.contains('resizing') && document.getAnimations().length === 0, document.getAnimations().length);
        await sleep(420);
        check('and the guard comes off a moment after the last resize', !root.classList.contains('resizing'));
        newLife(); act('set-policy', { fights: 'by-hand' }); act('travel', { to: 1 }); act('hunt', { hours: 1 }); await sleep(450);
        document.getElementById('app').dataset.layout = 'normal'; root.classList.remove('resizing'); go('fight');
        check('a change of layout at a route change (the page to the fight) starts the guard, so the columns do not slide', root.classList.contains('resizing') && document.getAnimations().length === 0);
        newLife();

        // the fight
        newLife(); act('set-policy', { fights: 'by-hand' }); act('travel', { to: 1 }); act('hunt', { hours: 1 }); go('fight');
        await sleep(700);
        const cmdRow = q('.bt-cmd .cell');
        if (cmdRow) {
            r = await measure('Fight: the cursor moves to another move (mouseover)', async () => { const rows = all('.bt-cmd .cell'); (rows[1] || rows[0]).dispatchEvent(new MouseEvent('mouseover', { bubbles: true })); }, { strict: FIGHT_STRICT, settle: 400 });
            check('Fight: moving the cursor moves and resizes nothing (scene, command window, clock, frame)', frameOk(r), r.moves);
        }
        let n = 0, worst = 0, violations = [];
        while (G.state.fight && n++ < 40) {
            const rr = await measure(`Fight: move ${n} resolves`, async () => { const f = G.state.fight; act('battle-move', { ability: f.opts.includes('slash') ? 'slash' : f.opts[0] }); go('fight'); }, { strict: FIGHT_STRICT, settle: 700 });
            // the move that ends the fight leaves for the Result screen (a route change, and a layout change with it): only the moves that stay in the fight are held to it
            if (!G.state.fight) break;
            worst = Math.max(worst, rr.score); if (rr.moves.length) violations.push(rr.moves.map((m) => `${m.what} ${m.d}`).join('; '));
            if (!G.state.fight) break;
        }
        check('Fight: a move resolving and the log growing change nothing in the frame, the scene, the command window or the clock', violations.length === 0, violations.slice(0, 3));
        app.hidden = true;
    }

    run().then(() => {
        log(`\nLAYOUT SMOKE: ${passed} passed, ${failed} failed`);
        document.title = `LAYOUT SMOKE ${failed ? 'FAIL' : 'PASS'}`;
    }).catch((e) => { log(`THROW ${e && e.stack || e}`); log(`\nLAYOUT SMOKE: ${passed} passed, ${failed + 1} failed`); });
})();

/* tutorial.js: the first-time guide. A short TOUR (six callouts) and then a checklist of real actions on Mio's first hour that advance when the person does
   the thing. It never blocks: a ring marks the exact control, a small card with an arrow stands beside it, and the person clicks the real control.

   STATE (localStorage 'aincrad-tutorial', outside the run: a new life does not reset it)
     {state: 'new'|'active'|'done'|'dismissed', phase: 'tour'|'tasks', tour: n, skipped: {taskIndex: true}, seen: {...}}
     new        nothing shown; it starts when the person takes the seat
     active     the tour, then the tasks; the beginner view is on and the realm clock is held while a card waits
     done / dismissed   nothing is drawn, nothing is dimmed or locked, and it never comes back unless restarted from the '?' menu

   HOW A TASK IS DETECTED (state only; no act, state or datum is changed by this file)
     answer the proposal   the first message is no longer 'proposed'          open Travel   the Travel or Map screen was drawn (or West Field was reached)
     walk to West Field    s.stood has it                                      hunt an hour  a hunt was begun (s.counters.hunt)
     win the fight         a fight entry is in the day log (or a hunt result)  find it in the log   the fight line was clicked, or 'Got it'
     rest at the inn       a rest entry is in the day log                      open the Pack   a 'use' or 'equip' act succeeded (seen through G.act)
   The current step is the one after the furthest done or skipped step, so doing a later step early jumps ahead.

   BEGINNER VIEW (G.tutorial.locked / hides / quiet, read by the shell while active): ribbons for places not yet introduced are dimmed with a lock; the diary
   shows today only, without its day arrows, until the tour has shown it. All of it lifts when the tutorial ends.

   OFF: ?tutorial=0, any ?play=..., and test.html (which does not load this file). Esc pauses (a 'Tutorial' pill resumes); 'Turn the tutorial off' is on every card. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;
    const KEY = 'aincrad-tutorial';

    const enabledFor = (search) => { const q = new URLSearchParams(search); return q.get('tutorial') !== '0' && !q.has('play'); };
    // What the shell reads when the tutorial is not running: nothing is locked, hidden or quieted.
    G.tutorial = { enabledFor, enabled: false, locked: () => false, hides: () => false, quiet: () => false };
    if (!enabledFor(location.search)) return;

    // ---- storage ------------------------------------------------------------------------------------------------
    let memory = null;
    const fresh = () => ({ state: 'new', phase: 'tour', tour: 0, skipped: {}, seen: {} });
    const read = () => { try { const v = localStorage.getItem(KEY); return v ? JSON.parse(v) : memory; } catch (e) { return memory; } };
    const write = () => { memory = prog; try { localStorage.setItem(KEY, JSON.stringify(prog)); } catch (e) { /* storage refused: it lasts as long as the page */ } };
    let prog = Object.assign(fresh(), read() || {});
    let paused = false, heldByTutorial = false, listOpen = false, lastKey = '', anchored = null;

    // ---- the words ----------------------------------------------------------------------------------------------
    const proposal = (s) => s.messages.find((m) => m.state === 'proposed') || s.messages[0];
    const who = (s) => { const m = proposal(s); return m ? ui.nameOfPerson(m.frm) : 'Someone'; };
    const closes = (m) => (m && m.end !== null ? (m.end % 1440 === 0 ? 'midnight' : fmt.clock(m.end)) : 'no set time');
    const minutes = (from, to) => { const r = (D().places[from] || { routes: [] }).routes.find((x) => x.to === to); return r ? r.minutes : '';};
    const q = (sel) => document.querySelector(sel);
    const stage = (sel) => q('#stage ' + sel);

    const TOUR = [
        { find: () => q('#app .sundial'), text: () => 'This is the sundial, and the ring about its sun is the realm’s clock. The realm does not wait: when it runs out, your standing policy answers for you. We hold it while you learn; click the dial to hold or release it.' },
        { find: () => q('#app nav.ribs'), text: () => 'These ribbons are the places of your life. Some are dimmed for now; each one opens when you need it.' },
        { find: () => q('#app .verso .foot'), text: (s) => `That is Mio: bars for health (${s.hp} of ${s.hpMax}), tiredness and strain. Across the dial stand experience, the blade and ${s.col} col in the purse. Keep the green bar above zero.` },
        { find: () => stage('.letter') || stage('.now') || stage('.title'), text: (s) => (stage('.letter') || stage('.now') ? `The one thing that needs you wears a rust rule and a wax seal. Right now it is ${who(s)}’s proposal.` : 'Your choices are lines, each with what it costs. The one thing that needs you wears a rust rule.') },
        { find: () => q('.daylog'), text: () => 'Everything that happens is written here, on the left leaf, in time order. What is still ahead today stands apart, dashed; the latest line is at the foot.' },
        { find: () => stage('.letter .ref[data-ref]') || stage('.now .ref[data-ref]') || stage('.ref[data-ref]') || q('.daylog .ref[data-ref]'), text: (s) => `Hover any name for a card, and click it for its sheet. Try it on ${who(s)}.`, button: 'Start the first day' },
    ];

    const tile = (href) => stage(`a.go[href="${href}"]`) || stage(`a.vtile[href="${href}"]`);
    const atTown = (s) => s.loc === 0;
    const TASKS = [
        { label: (s) => `Answer ${who(s)}`, done: (s) => { const m = s.messages[0]; return !!m && m.state !== 'proposed'; },
          find: () => [...document.querySelectorAll('#stage .letter [data-act="reply"], #stage .now [data-act="reply"]')], back: '#/here',
          text: (s) => `${who(s)} asks you to join a band. Accept or refuse: nothing is lost by refusing. The window closes at ${closes(proposal(s))}.` },
        { label: () => 'Open Travel', done: (s, p) => !!p.seen.travelOpen || s.stood.includes(1),
          find: () => tile('#/travel'), back: '#/here',
          text: () => `Time to go out. Open Travel to see the ways from the ${D().places[0].name}.` },
        { label: () => 'Walk to West Field', done: (s) => s.stood.includes(1),
          find: () => stage('[data-act="travel"][data-args=\'{"to":1}\']'), back: '#/travel',
          text: () => `West Field is ${minutes(0, 1)} minutes away. Click it to walk there; a first visit is worth 80 XP.` },
        { label: () => 'Hunt an hour', done: (s) => Object.values(s.counters.hunt || {}).some((n) => n > 0),
          find: () => stage('[data-act="hunt"]') || tile('#/hunt'), back: '#/here',
          text: (s) => `West Field has things to fight. Hunt an hour for XP, col and materials. Danger here is level ${G.believedDanger(s, 1) ?? 1}.` },
        { label: () => 'Win the fight', done: (s) => s.feed.some((e) => e.fight) || (!s.fight && !!s.result && s.result.kind === 'hunt'),
          find: () => stage('.moves [data-act="battle-move"][data-args*="slash"]') || stage('.moves'), back: '#/fight',
          text: (s) => `The ${s.fight ? ((D().foes[s.fight.kind] || {}).name || 'creature').toLowerCase() : 'creature'} comes at you. Pick Slash. Moves come in five groups: Strike, Pace, Defend, Help and Leave; you make one a turn.` },
        { label: () => 'Find it in the diary', done: (s, p) => !!p.seen.logOpened,
          find: () => { const l = document.querySelectorAll('.daylog .le.opens'); return l[l.length - 1] || q('.daylog'); }, back: '#/here', manual: 'Got it',
          text: () => 'That fight is written in the diary on the left leaf. Click its line to see each move, or press Got it.' },
        { label: () => 'Rest at the inn', done: (s) => s.feed.some((e) => e.kind === 'rest'),
          find: (s, route) => {
              if (!atTown(s)) return stage('[data-act="travel"][data-args=\'{"to":0}\']') || (route === 'here' ? tile('#/travel') : null);
              return route === 'rest' ? stage('[data-act="rest"]:not([data-args*="heal"])') : tile('#/rest');
          }, back: '#/here',
          text: (s) => (atTown(s) ? `Sleep at the inn: a bunk is ${(D().places[0].beds.find((b) => b.bed === 'bunk') || {}).col} col, and a night takes tiredness and wounds with it.` : `Walk back to town, ${minutes(1, 0)} minutes, then sleep at the inn. Rest mends what the fight did.`) },
        { label: () => 'Open the Pack', done: (s, p) => !!p.seen.packActed,
          find: (s, route) => (route === 'pack' ? stage('[data-act="use"]') || stage('[data-act="equip"]') || [...document.querySelectorAll('#stage .cats button')].find((b) => /Carried/.test(b.textContent)) || stage('h1') : q('#app nav.ribs a[href="#/pack"]')), back: '#/here',
          text: () => `Open Pack to see what you carry. Drink a Herbal Draught or wield something; the pack holds ${D().start.packPlaces} places.` },
        { label: () => 'On your own', done: () => false, find: () => q('#runfoot .help'), back: '#/here', last: true,
          text: () => 'That was a first day. You are on your own now; the diary keeps the record. Help, at the foot of the book, opens this guide again.' },
    ];

    // ---- where the person is in it ---------------------------------------------------------------------------------
    const route = () => G.route().name;
    const bare = () => (document.getElementById('app') || {}).dataset && document.getElementById('app').dataset.bare === '1';
    const active = () => prog.state === 'active';
    const taskIndex = (s) => {
        let at = -1;
        TASKS.forEach((t, i) => { if (!t.last && (t.done(s, prog) || prog.skipped[i])) at = i; });
        return Math.min(TASKS.length - 1, at + 1);
    };
    const current = (s) => (prog.phase === 'tour' ? { tour: true, i: prog.tour, step: TOUR[prog.tour] } : { tour: false, i: taskIndex(s), step: TASKS[taskIndex(s)] });

    // ---- the beginner view, read by the shell ---------------------------------------------------------------------
    const stepNow = () => (G.state ? current(G.state) : null);
    G.tutorial.enabled = true;
    G.tutorial.hides = (what) => {
        if (!active()) return false;
        const c = stepNow(); if (!c) return false;
        if (what === 'strip') return c.tour && c.i < 4;                       // the diary's day arrows are shown at tour step five
        return false;
    };
    G.tutorial.quiet = () => active();
    G.tutorial.locked = (id) => {
        if (!active() || id === 'here') return false;
        const c = stepNow(); if (!c) return false;
        if (id === 'map') return c.tour || c.i < 1;
        if (id === 'pack') return c.tour || c.i < 7;
        return true;                                                           // people, you, journal, messages: after the tutorial
    };

    // ---- the realm clock is held while a card waits ----------------------------------------------------------------
    function holdClock(want) {
        if (want && !G.paused) { G.paused = true; heldByTutorial = true; redrawStrip(); }
        else if (!want && heldByTutorial) { G.paused = false; heldByTutorial = false; redrawStrip(); }
    }
    // The sundial says whether the clock is held: it is drawn again (in place) when the hold changes.
    const redrawStrip = () => { if (G.state) G.render(); };

    // ---- the drawing -----------------------------------------------------------------------------------------------
    let rootEl = null;
    const root = () => {
        if (rootEl) return rootEl;
        rootEl = document.createElement('div'); rootEl.id = 'tut-root';
        rootEl.innerHTML = '<div id="tut-ring" hidden></div><div id="tut-card" role="dialog" aria-label="Tutorial" hidden></div><div id="tut-dock" hidden></div><div id="tut-menu" role="menu" hidden></div>';
        document.body.append(rootEl);
        rootEl.addEventListener('click', onClick);
        return rootEl;
    };
    const $ = (id) => root().querySelector('#' + id);
    const visible = (el) => { if (!el || !el.isConnected) return false; const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; };

    function checklist(s) {
        const idx = taskIndex(s);
        return TASKS.map((t, i) => {
            const state = t.last ? (prog.state === 'done' ? 'done' : 'later') : t.done(s, prog) ? 'done' : prog.skipped[i] ? 'skipped' : i === idx && !(prog.phase === 'tour') ? 'next' : 'later';
            return `<li class="${state}"><span class="mk">${state === 'done' ? '✓' : state === 'next' ? '→' : state === 'skipped' ? '–' : '○'}</span>${ui.esc(t.label(s))}</li>`;
        }).join('');
    }
    function drawDock(s, show) {
        const dock = $('tut-dock');
        if (!show) { dock.hidden = true; return; }
        const done = TASKS.filter((t, i) => (t.last ? prog.state === 'done' : t.done(s, prog) || prog.skipped[i])).length;
        dock.hidden = false;
        dock.innerHTML = `${paused ? '<button type="button" class="pill" data-tut="resume">Tutorial</button>' : ''}<div class="list${listOpen ? ' open' : ''}"><button type="button" class="cl" data-tut="list" aria-expanded="${listOpen}">First day <b>${done} of ${TASKS.length}</b></button>${listOpen ? `<ol>${checklist(s)}</ol>` : ''}</div>`;
    }

    function cardHtml(s, c, lost) {
        const counter = c.tour ? `Tour ${c.i + 1} of ${TOUR.length}` : `Step ${c.i + 1} of ${TASKS.length}`;
        let text, primary;
        if (lost) { text = 'You have stepped away from the task.'; primary = '<button type="button" class="btn" data-tut="back">Back to the task</button>'; }
        else {
            text = c.step.text(s);
            if (c.tour) primary = `<button type="button" class="btn" data-tut="next">${c.step.button || 'Next'}</button>`;
            else if (c.step.last) primary = '<button type="button" class="btn" data-tut="finish">Finish</button><button type="button" class="btn quiet" data-tut="menu">Open the tutorial menu</button>';
            else primary = c.step.manual ? `<button type="button" class="btn" data-tut="got">${c.step.manual}</button>` : '';
        }
        const skip = c.step && c.step.last ? '' : '<button type="button" class="lnk" data-tut="skip">Skip step</button>';
        return `<span class="arrow"></span><p class="count">${counter}</p><p class="text">${ui.esc(text)}</p><div class="acts">${primary}</div><div class="foot">${skip}<button type="button" class="lnk" data-tut="off">Turn the tutorial off</button></div>`;
    }

    // Stand the card beside the target, never over it; the arrow points at the target's centre.
    function place(card, r) {
        const M = 12, G2 = 14, vw = innerWidth, vh = innerHeight, w = card.offsetWidth, h = card.offsetHeight;
        const cx = r.left + r.width / 2, cy = r.top + r.height / 2;
        const fits = (x, y) => x >= M && y >= M && x + w <= vw - M && y + h <= vh - M;
        const clampX = (x) => Math.max(M, Math.min(vw - w - M, x)), clampY = (y) => Math.max(M, Math.min(vh - h - M, y));
        const options = [['bottom', clampX(cx - w / 2), r.bottom + G2], ['top', clampX(cx - w / 2), r.top - G2 - h], ['right', r.right + G2, clampY(cy - h / 2)], ['left', r.left - G2 - w, clampY(cy - h / 2)]];
        let pick = options.find(([, x, y]) => fits(x, y));
        const hit = (x, y) => !(x + w < r.left - 4 || x > r.right + 4 || y + h < r.top - 4 || y > r.bottom + 4);
        if (!pick) {
            // A target as big as the window: a corner it does not cover.
            const corners = [['none', vw - w - M, vh - h - M], ['none', M, vh - h - M], ['none', vw - w - M, M], ['none', M, M]];
            pick = corners.find(([, x, y]) => !hit(x, y)) || corners[0];
        }
        const [side, x, y] = pick;
        card.style.transform = `translate(${Math.round(x)}px, ${Math.round(y)}px)`;
        card.dataset.side = side;
        const arrow = card.querySelector('.arrow');
        if (arrow) {
            if (side === 'bottom' || side === 'top') arrow.style.cssText = `left:${Math.max(16, Math.min(w - 28, cx - x - 6))}px;${side === 'bottom' ? 'top:-7px' : 'bottom:-7px'}`;
            else if (side === 'right' || side === 'left') arrow.style.cssText = `top:${Math.max(16, Math.min(h - 28, cy - y - 6))}px;${side === 'right' ? 'left:-7px' : 'right:-7px'}`;
            else arrow.style.cssText = 'display:none';
        }
    }

    function draw() {
        const s = G.state;
        const ring = $('tut-ring'), card = $('tut-card');
        const on = active() && !!s && s.seat && !s.dead && !bare();
        drawDock(s, on && prog.phase === 'tasks' || on && paused);
        if (!on || paused || ui.sheetsOpen()) { ring.hidden = true; card.hidden = true; anchored = null; return; }
        const c = current(s);
        let target = null;
        try { target = c.step.find(s, route()); } catch (e) { target = null; }
        // A step may mark several controls at once (Accept and Refuse): the ring then stands round the lot.
        const group = Array.isArray(target) ? target.filter(visible) : null;
        const lost = group ? group.length === 0 : !visible(target);
        const unionOf = (els) => { const rs = els.map((e) => e.getBoundingClientRect()); const l = Math.min(...rs.map((r) => r.left)), tp = Math.min(...rs.map((r) => r.top)), rt = Math.max(...rs.map((r) => r.right)), bt = Math.max(...rs.map((r) => r.bottom)); return { left: l, top: tp, right: rt, bottom: bt, width: rt - l, height: bt - tp }; };
        if (c.step.back === undefined && lost) c.step.back = '#/here';
        // The words change with the state (at the inn or not), so the card is redrawn whenever its markup differs; a new step re-anchors it.
        const key = `${prog.phase}:${c.i}:${lost}`, markup = cardHtml(s, c, lost);
        if (key !== lastKey) { lastKey = key; anchored = null; }
        if (card.dataset.markup !== markup) { card.innerHTML = markup; card.dataset.markup = markup; }
        card.hidden = false;
        if (lost) {
            ring.hidden = true;
            card.dataset.side = 'none'; card.classList.add('lost');
            card.style.transform = `translate(${Math.round(innerWidth / 2 - card.offsetWidth / 2)}px, ${Math.round(innerHeight - card.offsetHeight - 24)}px)`;
            return;
        }
        card.classList.remove('lost');
        const first = group ? group[0] : target;
        if (anchored !== first) { const r0 = first.getBoundingClientRect(); if (r0.top < 56 || r0.bottom > innerHeight - 8) first.scrollIntoView({ block: 'center', inline: 'nearest' }); anchored = first; }
        const r = group ? unionOf(group) : target.getBoundingClientRect(), pad = 5;
        const big = r.width * r.height > innerWidth * innerHeight * 0.3;
        ring.hidden = false; ring.classList.toggle('big', big);
        Object.assign(ring.style, { left: `${r.left - pad}px`, top: `${r.top - pad}px`, width: `${r.width + 2 * pad}px`, height: `${r.height + 2 * pad}px` });
        place(card, { left: r.left - pad, top: r.top - pad, right: r.right + pad, bottom: r.bottom + pad, width: r.width + 2 * pad, height: r.height + 2 * pad });
    }

    // ---- what the shell tells us ---------------------------------------------------------------------------------------
    function after() {
        const s = G.state;
        if (!s) return;
        if (prog.state === 'new' && s.seat && !bare()) { prog.state = 'active'; prog.phase = 'tour'; prog.tour = 0; write(); G.render(); return; }
        if (active()) {
            if (['travel', 'map'].includes(route()) && !prog.seen.travelOpen) { prog.seen.travelOpen = true; write(); }
            if (prog.phase === 'tasks') { /* the current step is derived; nothing to store */ }
        }
        const waiting = active() && s.seat && !s.dead && !paused && !bare();
        holdClock(waiting);
        draw();
        const d = document.body.dataset; if (active()) d.tutorial = 'on'; else delete d.tutorial;
    }

    function setState(next) {
        prog.state = next; write();
        if (next !== 'active') { paused = false; listOpen = false; holdClock(false); }
        G.render();
    }
    function restart() { prog = Object.assign(fresh(), { state: G.state && G.state.seat ? 'active' : 'new' }); write(); paused = false; listOpen = false; lastKey = ''; closeMenu(); G.render(); }
    function resume() { paused = false; lastKey = ''; closeMenu(); G.render(); }

    function onClick(e) {
        const el = e.target.closest('[data-tut]');
        if (!el) return;
        e.preventDefault();
        const s = G.state, a = el.dataset.tut;
        if (a === 'next') { if (prog.tour + 1 >= TOUR.length) { prog.phase = 'tasks'; } else prog.tour += 1; write(); lastKey = ''; G.render(); }
        else if (a === 'skip') { if (prog.phase === 'tour') { if (prog.tour + 1 >= TOUR.length) prog.phase = 'tasks'; else prog.tour += 1; } else prog.skipped[taskIndex(s)] = true; write(); lastKey = ''; G.render(); }
        else if (a === 'got') { prog.seen.logOpened = true; write(); lastKey = ''; G.render(); }
        else if (a === 'back') { const c = current(s); location.hash = c.step.back || '#/here'; G.render(); }
        else if (a === 'off') setState('dismissed');
        else if (a === 'finish') setState('done');
        else if (a === 'resume') resume();
        else if (a === 'restart') restart();
        else if (a === 'list') { listOpen = !listOpen; draw(); }
        else if (a === 'menu') toggleMenu(q('#runfoot .help'));
        closeMenuIfAction(a);
    }
    const closeMenuIfAction = (a) => { if (['off', 'restart', 'resume', 'finish'].includes(a)) closeMenu(); };

    // ---- the '?' menu --------------------------------------------------------------------------------------------------------
    function menuHtml() {
        const st = prog.state;
        const tut = st === 'active' ? `<button type="button" role="menuitem" data-tut="resume"${paused ? '' : ' disabled'}>Resume</button><button type="button" role="menuitem" data-tut="restart">Restart the tutorial</button><button type="button" role="menuitem" data-tut="off">Turn the tutorial off</button>`
            : `<button type="button" role="menuitem" data-tut="restart">${st === 'new' ? 'Start the tutorial' : 'Show the tutorial again'}</button>`;
        const label = st === 'active' ? 'Tutorial · on' : st === 'dismissed' ? 'Tutorial · off' : st === 'done' ? 'Tutorial · finished' : 'Tutorial';
        return `<p class="h">${label}</p>${tut}<p class="h">Keyboard</p><p class="t">Esc closes a sheet, or pauses the tutorial. / opens search. Tab moves between controls.</p><p class="h">About</p><p class="t">A click-through prototype of the Aincrad web client. Every name, number and line comes from a real run; nothing here is invented.</p>`;
    }
    function toggleMenu(button) {
        const m = $('tut-menu');
        if (!m.hidden) { closeMenu(); return; }
        m.innerHTML = menuHtml(); m.hidden = false;
        const r = (button || q('#runfoot .help')).getBoundingClientRect();
        // the menu stands above the footer line it opens from
        m.style.transform = `translate(${Math.round(Math.max(8, Math.min(innerWidth - m.offsetWidth - 8, r.right - m.offsetWidth)))}px, ${Math.round(Math.max(8, r.top - m.offsetHeight - 8))}px)`;
    }
    function closeMenu() { const m = root().querySelector('#tut-menu'); if (m) m.hidden = true; }
    G.menu = { toggle: toggleMenu, close: closeMenu };

    // ---- listeners -----------------------------------------------------------------------------------------------------------------
    document.addEventListener('click', (e) => {
        const lock = e.target.closest && e.target.closest('a.nv.locked');
        if (lock) { e.preventDefault(); e.stopPropagation(); return; }
        if (active() && e.target.closest && e.target.closest('[data-ref^="fight:"]') && !prog.seen.logOpened) { prog.seen.logOpened = true; write(); setTimeout(() => { if (G.state) { lastKey = ''; draw(); } }, 0); }
        const m = root().querySelector('#tut-menu');
        if (m && !m.hidden && !e.target.closest('#tut-menu') && !e.target.closest('.help')) closeMenu();
    }, true);
    document.addEventListener('keydown', (e) => {
        if (e.key !== 'Escape' || e.defaultPrevented) return;
        const m = root().querySelector('#tut-menu');
        if (m && !m.hidden) { closeMenu(); return; }
        const find = document.getElementById('find');
        if ((find && find.open) || ui.sheetsOpen()) return;
        if (active() && !paused && G.state && G.state.seat) { paused = true; holdClock(false); lastKey = ''; draw(); }
    });
    window.addEventListener('resize', () => draw());
    document.addEventListener('scroll', () => { if (active()) draw(); }, { capture: true, passive: true });
    setInterval(() => { if (active() && G.state) { const t = anchored; if (!t || !t.isConnected) lastKey = ''; draw(); } }, 300);

    // ---- wrapping the shell's three entry points (G.act, G.render, G.reset); none of them is changed in what it does ------------------
    const act0 = G.act;
    G.act = function (name) {
        const r = act0.apply(this, arguments);
        if (r && r.ok && (name === 'use' || name === 'equip') && !prog.seen.packActed) { prog.seen.packActed = true; write(); after(); }
        return r;
    };
    G.act.worldWrapped = act0.worldWrapped;
    const render0 = G.render;
    G.render = function () { render0.apply(this, arguments); after(); };
    const reset0 = G.reset;
    // A new life starts the first hour again, but the tutorial itself (on, off, finished) stays as it is.
    G.reset = function () { prog.seen = {}; prog.skipped = {}; write(); return reset0.apply(this, arguments); };

    // For the tests and the menu.
    Object.assign(G.tutorial, {
        state: () => JSON.parse(JSON.stringify(prog)),
        reload: () => { prog = Object.assign(fresh(), read() || {}); paused = false; lastKey = ''; G.render(); },
        restart, resume, dismiss: () => setState('dismissed'), finish: () => setState('done'),
        step: () => (G.state ? { ...current(G.state), index: current(G.state).i } : null),
        paused: () => paused,
        steps: { tour: TOUR.length, tasks: TASKS.length },
    });
})();

/* ui.js: the helpers a view is written with, and the behavior every screen shares (clicks, tooltips, search).

   A VIEW returns HTML. Write it with the `html` tag: every `${value}` is escaped unless it is itself the result of
   another helper (or ui.raw), arrays join, and null/false are dropped. So a view never concatenates strings by hand:

       G.views.example = (s) => ({ main: ui.html`<h1 class="display">${s.name}</h1>${ui.btn('travel', { to: 1 }, 'Walk')}` });

   THE HELPERS (all on G.ui, returning safe HTML):
     html`..`, raw(str), esc(str)
     icon(slug, cls)               the pack's picture for an item/creature, cut to what it draws (G.icons holds the cut)
     ref(kind, text, opts)         a name coloured by what it is: kind is player|place|monster|item|boss; opts {tip, rarity, tier, gone, icon, href}
     item(name), place(id), person(id), foe(kind)   a ref for something named in G.data, with its own words as the tooltip
     meter(kind, share, tip)       the report's gauge: kind is hp|stamina|nerve|fatigue|stress|xp; share 0..100
     dial({label, value, max, kind, tip})   a ring gauge for the left rail
     col(n)                        a purse figure in the colour of col
     btn(act, args, label, opts)   a button that calls G.act(act, args); opts {quiet, go, off, tip}
     link(hash, label, opts)       a link to a route ('#/here'); opts {btn, quiet}
     section(title, body, opts)    a titled block with the rule under its title; opts {more: html}
     row(left, right, opts)        a ruled row; opts {cls}
     stack(title, note, below)     a two-line ruled row for a narrow column
     now(say, detail, answers)     the one accent block that needs the person now (at most one a screen)
     facts([[k, v, cls]])          the figures strip
     when(s)                       the 'Day 0 · 18:00' + weather line at the head of a screen
     stub(id, title, decides)      the 'not built yet' view body for a screen a later lane owns
   TIME: G.fmt.clock(t) 'HH:MM', G.fmt.day(t), G.fmt.stamp(t) 'Day 0 · 18:00', G.fmt.span(minutes) 'one hour'/'12 minutes'.

   BEHAVIOR (installed once, nothing to call):
     [data-act="name"] [data-args='{json}']   click -> G.act(name, args)
     [data-ui='{json}']                       click -> merge into G.ui.state (not persisted) and re-render
     [data-tip="Title\nline\nline"]           hover/focus card, the report's `.tip` (data-kind / data-rarity colour its edge)
     '/' opens the find box (people, places and things this person knows: G.search.index is rebuilt each render)
*/
(function () {
    'use strict';
    const G = (window.G = window.G || {});
    const ui = (G.ui = G.ui || {});
    ui.state = ui.state || {}; // screen-local choices that are not the person's state (an open aim list, a half-typed search)

    class Safe { constructor(s) { this.s = s; } toString() { return this.s; } }
    const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
    const part = (v) => (v instanceof Safe ? v.s : Array.isArray(v) ? v.map(part).join('') : v == null || v === false ? '' : esc(v));
    const html = (strings, ...vals) => new Safe(strings.reduce((out, str, i) => out + str + (i < vals.length ? part(vals[i]) : ''), ''));
    const raw = (s) => new Safe(s);
    ui.html = html; ui.raw = raw; ui.esc = esc; ui.Safe = Safe;
    const attr = (name, value) => (value === undefined || value === null || value === false ? '' : ` ${name}="${esc(value)}"`);

    // ---- formatting -------------------------------------------------------------------------------------------
    const fmt = (G.fmt = G.fmt || {});
    const two = (n) => String(n).padStart(2, '0');
    fmt.day = (t) => Math.floor(t / 1440);
    fmt.clock = (t) => `${two(Math.floor((t % 1440) / 60))}:${two(t % 60)}`;
    fmt.stamp = (t) => `Day ${fmt.day(t)} · ${fmt.clock(t)}`;
    fmt.n = (n) => Number(n).toLocaleString('en-US');
    fmt.span = (m) => {
        if (m === 60) return 'one hour';
        if (m % 60 === 0) return `${m / 60} hours`;
        if (m > 60) return `${Math.floor(m / 60)} h ${m % 60} min`;
        return `${m} minute${m === 1 ? '' : 's'}`;
    };
    fmt.words = (key) => String(key).replace(/-/g, ' ');
    fmt.cap = (s) => s.charAt(0).toUpperCase() + s.slice(1);
    fmt.num = (n) => ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten'][n] ?? String(n);

    // ---- icons: the report cuts a 512 px square to what it draws with object-view-box; G.icons is that table ----
    ui.icon = (slug, cls = '') => {
        if (!slug) return raw('');
        const cut = (G.icons || {})[slug];
        return raw(`<img class="ic${cls ? ' ' + cls : ''}" src="icons/${esc(slug)}.webp" alt=""${cut ? ` style="object-view-box: ${cut}"` : ''}>`);
    };

    // ---- names -----------------------------------------------------------------------------------------------
    ui.ref = (kind, text, o = {}) => {
        const tag = o.href ? 'a' : 'span';
        const tier = kind === 'player' ? (o.tier ?? 0) : null;
        return raw(`<${tag} class="ref"${attr('href', o.href)}${attr('data-kind', kind)}${attr('data-rarity', o.rarity)}${attr('data-tier', tier)}${o.gone ? ' data-gone="1"' : ''}${attr('data-tip', o.tip)}${o.tabindex === false ? '' : ' tabindex="0"'}>${part(ui.icon(o.icon))}${esc(text)}</${tag}>`);
    };
    const kindOfItem = (name) => (/Practice /.test(name) ? 'poor' : 'common');
    ui.item = (name, o = {}) => {
        const it = G.data.items[name] || {};
        const price = it.lede ? it.lede : '';
        return ui.ref('item', o.label || name, { rarity: o.rarity || kindOfItem(name), tip: o.tip || `${name}\n${price}`.trim(), icon: o.noIcon ? null : it.icon, href: o.href });
    };
    ui.place = (id, o = {}) => {
        const p = G.data.places[id];
        const name = p ? p.name : G.data.names[id] || `place ${id}`;
        const gate = (G.data.gates || []).some((g) => g.id === Number(id));
        const tip = p ? `${p.name}\n${p.lede}` : gate ? `${name}\nA gate from the town to another floor. You have not seen it open.` : `${name}\nYou have not been there.`;
        return ui.ref('place', name, { tip: o.tip || tip, href: o.href });
    };
    ui.person = (id, o = {}) => {
        const name = G.data.peopleNames[id] || `person ${id}`;
        const friend = (G.data.friends || []).find((f) => f.id === Number(id));
        const known = friend ? `${friend.tie}\nwarmth ${friend.warmth} · trust ${friend.trust} · respect ${friend.respect} · familiarity ${friend.familiarity}%` : 'Level 1';
        return ui.ref('player', name, { tier: 0, tip: o.tip || `${name}\n${known}`, href: o.href });
    };
    ui.foe = (kind, o = {}) => {
        const f = G.data.foes[kind];
        return ui.ref('monster', o.label || (f ? f.name : fmt.words(kind)), { icon: f && f.icon, tip: o.tip || (f ? `${f.name}\n${f.lede}` : undefined) });
    };

    // ---- gauges ---------------------------------------------------------------------------------------------
    ui.meter = (kind, share, tip, o = {}) => {
        const s = Math.max(0, Math.min(100, Math.round(share)));
        const state = kind === 'hp' ? (s < 30 ? 'low' : s < 60 ? 'mid' : 'high') : null;
        return raw(`<span class="meter ${kind}"${attr('data-state', state)} style="--share:${s}"${attr('data-tip', tip)} role="img"${attr('aria-label', tip && tip.replace(/\n/g, ', '))}></span>`);
    };
    const RING = { hp: 'var(--hp-high)', fatigue: 'var(--fatigue)', stress: 'var(--stress)', stamina: 'var(--stamina)', nerve: 'var(--nerve)', xp: 'var(--xp)' };
    ui.dial = ({ label, value, max, kind, tip, show }) => {
        const share = Math.max(0, Math.min(1, max ? value / max : 0));
        const r = 18; const c = 2 * Math.PI * r;
        const colour = kind === 'hp' ? (share < 0.3 ? 'var(--hp-low)' : share < 0.6 ? 'var(--hp-mid)' : 'var(--hp-high)') : RING[kind] || 'var(--muted)';
        return raw(`<span class="dial"${attr('data-tip', tip)} tabindex="0"><svg viewBox="0 0 44 44" aria-hidden="true"><circle class="track" cx="22" cy="22" r="${r}"/><circle class="arc" cx="22" cy="22" r="${r}" stroke="${colour}" stroke-dasharray="${(c * share).toFixed(1)} ${c.toFixed(1)}" transform="rotate(-90 22 22)"/></svg><b>${esc(show ?? Math.round(share * 100))}</b><i>${esc(label)}</i></span>`);
    };
    ui.col = (n) => raw(`<span class="col" style="color:var(--col)">${fmt.n(n)} col</span>`);

    // ---- controls -------------------------------------------------------------------------------------------
    ui.btn = (act, args, label, o = {}) => raw(`<button type="button" class="btn${o.quiet === false ? '' : ' quiet'}${o.go ? ' go' : ''}${o.off ? ' off' : ''}${o.cls ? ' ' + o.cls : ''}" data-act="${esc(act)}" data-args='${esc(JSON.stringify(args || {}))}'${attr('data-tip', o.tip)}>${part(label)}</button>`);
    ui.primary = (act, args, label, o = {}) => ui.btn(act, args, label, { ...o, quiet: false });
    ui.link = (hash, label, o = {}) => raw(`<a href="${esc(hash)}" class="${o.btn ? 'btn' + (o.quiet === false ? '' : ' quiet') : ''}${o.go ? ' go' : ''}"${attr('data-tip', o.tip)}>${part(label)}</a>`);
    ui.setUi = (patch, label, o = {}) => raw(`<button type="button" class="btn quiet${o.cls ? ' ' + o.cls : ''}" data-ui='${esc(JSON.stringify(patch))}'>${part(label)}</button>`);

    // ---- layout pieces --------------------------------------------------------------------------------------
    ui.section = (title, body, o = {}) => html`<section class="section${o.cls ? ' ' + o.cls : ''}"><h2>${title}${o.aside ? html` <span class="aside">${o.aside}</span>` : ''}</h2>${body}${o.more ? html`<a class="more" href="${o.moreHref || '#'}">${o.more}</a>` : ''}</section>`;
    ui.row = (left, right, o = {}) => html`<div class="row${o.cls ? ' ' + o.cls : ''}"><span>${left}</span>${right == null ? '' : html`<span class="${o.rightCls || 'detail'}">${right}</span>`}</div>`;
    ui.stack = (title, note, below) => html`<div class="stack"><div class="top"><span>${title}</span><span class="detail">${note}</span></div>${below ? html`<div class="sub">${below}</div>` : ''}</div>`;
    ui.now = (say, detail, answers) => html`<div class="now"><div class="say">${say}</div>${detail ? html`<div class="detail">${detail}</div>` : ''}${answers ? html`<div class="answers">${answers}</div>` : ''}</div>`;
    ui.facts = (list) => html`<ul class="facts">${list.map(([k, v, c]) => html`<li><div class="k">${k}</div><div class="v ${c || ''}">${v}</div></li>`)}</ul>`;
    ui.when = (s) => html`<div class="when"><span>${fmt.stamp(s.t)}</span><span>${(G.data.places[s.loc] || {}).weather || ''}</span></div>`;
    ui.stub = (id, title, decides, mock) => html`<div class="when"><span>Not built yet</span><span>screen ${id}</span></div><h1 class="display" style="margin-top:var(--s2)">${title}</h1>
        <div class="now"><div class="say">This screen is not built in the prototype yet.</div><div class="detail">${decides ? decides + ' ' : ''}Nothing you do here is lost: the rest of the game still works around it.</div>
        <div class="answers">${ui.link('#/here', 'Back to the place', { btn: true })}${mock ? html`<a class="btn quiet" href="${mock}.html">See the static mock</a>` : ''}</div></div>`;

    // ---- clicks ---------------------------------------------------------------------------------------------
    document.addEventListener('click', (e) => {
        const el = e.target.closest && e.target.closest('[data-act],[data-ui],[data-open]');
        if (!el) return;
        if (el.dataset.act) { e.preventDefault(); closeTip(); ui.state.aimOpen = false; G.act(el.dataset.act, el.dataset.args ? JSON.parse(el.dataset.args) : {}); }
        else if (el.dataset.ui) { e.preventDefault(); Object.assign(ui.state, JSON.parse(el.dataset.ui)); G.render(); }
        else if (el.dataset.open === 'search') { e.preventDefault(); ui.openSearch(); }
    });

    // ---- tooltips: the report's `.tip` card and its placement (crates/worldlab/src/report/app.js, openTip), for a
    //      name or figure with data-tip. The first line is the title, the rest are the lines of the card. -------------
    const HOVER_DELAY = 120;
    let tipEl = null, tipTarget = null, hoverTimer = 0;
    function closeTip() { clearTimeout(hoverTimer); hoverTimer = 0; if (tipEl) { tipEl.remove(); tipEl = null; } if (tipTarget) { tipTarget.removeAttribute('aria-describedby'); tipTarget = null; } }
    ui.closeTip = closeTip;
    function openTip(target, pointer) {
        const text = target.getAttribute('data-tip');
        if (!text || !target.getClientRects().length) return;
        closeTip();
        const lines = text.split('\n').filter((l) => l.trim().length);
        const el = document.createElement('div');
        el.className = 'tip'; el.id = 'tip-0'; el.setAttribute('role', 'tooltip');
        if (target.dataset.kind) el.dataset.kind = target.dataset.kind;
        if (target.dataset.rarity) el.dataset.rarity = target.dataset.rarity;
        lines.forEach((l, i) => { const p = document.createElement('p'); p.className = i === 0 && lines.length > 1 ? 'tip-title' : 'tip-text'; p.textContent = l; el.append(p); });
        document.getElementById('tips').append(el);
        tipEl = el; tipTarget = target; target.setAttribute('aria-describedby', el.id);
        const rects = Array.from(target.getClientRects());
        const anchor = rects.find((r) => pointer && r.left <= pointer.clientX && pointer.clientX <= r.right && r.top <= pointer.clientY && pointer.clientY <= r.bottom) || rects[0];
        const box = el.getBoundingClientRect(); const edge = 8;
        const wide = document.documentElement.clientWidth - edge;
        const below = anchor.bottom + edge;
        const fits = below + box.height <= document.documentElement.clientHeight - edge;
        const top = fits ? below : Math.max(edge, anchor.top - box.height - edge);
        el.dataset.side = fits ? 'below' : 'above';
        const left = Math.min(Math.max(edge, anchor.left + anchor.width / 2 - box.width / 2), wide - box.width);
        el.style.transform = `translate(${left}px, ${top}px)`;
    }
    document.addEventListener('pointerover', (e) => {
        if (e.pointerType === 'touch') return;
        const t = e.target.closest && e.target.closest('[data-tip]');
        if (t === tipTarget) return;
        closeTip();
        if (t) { const pointer = { clientX: e.clientX, clientY: e.clientY }; hoverTimer = setTimeout(() => openTip(t, pointer), HOVER_DELAY); }
    });
    document.addEventListener('pointerout', (e) => { if (!e.relatedTarget || !(e.relatedTarget.closest && e.relatedTarget.closest('[data-tip]'))) closeTip(); });
    document.addEventListener('focusin', (e) => { const t = e.target.closest && e.target.closest('[data-tip]'); if (t) openTip(t, null); });
    document.addEventListener('focusout', closeTip);
    document.addEventListener('scroll', closeTip, { capture: true, passive: true });

    // ---- the find box: only what this person knows. A small substring search over names the screens have shown
    //      (the report's own search is a MiniSearch index built from its TypeScript vendor source; it is not
    //      reused because it needs that build step). ----------------------------------------------------------------
    G.search = G.search || {};
    G.search.index = () => {
        const s = G.state, d = G.data, out = [];
        const stood = new Set([...(s.stood || [])]);
        Object.values(d.places).forEach((p) => { if (stood.has(p.id)) out.push({ kind: 'place', name: p.name, note: p.lede, hash: p.id === s.loc ? '#/here' : '#/map', tip: `${p.name}\n${p.lede}`, id: p.id }); });
        Object.keys(d.names).forEach((id) => { if (!stood.has(Number(id)) && (s.knownWays || []).includes(Number(id))) out.push({ kind: 'place', name: d.names[id], note: 'a way leads there; you have not been', hash: '#/map', id: Number(id) }); });
        (d.friends || []).forEach((f) => out.push({ kind: 'player', name: f.name, note: `${f.tie}, ${f.warmth}`, hash: '#/people', id: f.id }));
        const here = (d.places[s.loc] || {}).people || [];
        here.forEach((p) => out.push({ kind: 'player', name: p.name, note: `level ${p.level} · here`, hash: '#/people', id: p.id }));
        const held = [...(s.pack || []), ...(s.belt || []), ...(s.pantry || [])].map((x) => x.item);
        new Set(held).forEach((n) => out.push({ kind: 'item', name: n, note: (d.items[n] || {}).lede || '', hash: '#/pack' }));
        (s.met || []).forEach((k) => out.push({ kind: 'monster', name: (d.foes[k] || {}).name || k, note: (d.foes[k] || {}).lede || '', hash: '#/knowledge' }));
        return out;
    };
    ui.openSearch = () => {
        let dlg = document.getElementById('find');
        if (!dlg) {
            dlg = document.createElement('dialog'); dlg.id = 'find';
            dlg.innerHTML = '<form method="dialog"><input type="search" id="find-q" placeholder="Find a person, place or thing you know" autocomplete="off"><button class="btn quiet" value="close">Close</button></form><div id="find-r"></div>';
            document.body.append(dlg);
            const input = dlg.querySelector('#find-q'), out = dlg.querySelector('#find-r');
            const run = () => {
                const q = input.value.trim().toLowerCase();
                const hits = G.search.index().filter((e) => !q || e.name.toLowerCase().includes(q)).slice(0, 12);
                out.innerHTML = hits.length ? hits.map((e) => `<a class="hit" href="${esc(e.hash)}"><span class="ref" data-kind="${esc(e.kind)}"${e.kind === 'player' ? ' data-tier="0"' : ''}>${esc(e.name)}</span> <small>${esc(e.note.slice(0, 90))}</small></a>`).join('') : '<p class="detail">Nothing you know matches.</p>';
            };
            input.addEventListener('input', run);
            out.addEventListener('click', (e) => { if (e.target.closest('a.hit')) dlg.close(); });
            dlg.addEventListener('close', () => { input.value = ''; });
            run();
        }
        dlg.querySelector('#find-r').dispatchEvent(new Event('x'));
        dlg.showModal();
        const input = dlg.querySelector('#find-q'); input.focus(); input.dispatchEvent(new Event('input'));
    };
    document.addEventListener('keydown', (e) => {
        if (e.key === '/' && !/^(INPUT|TEXTAREA)$/.test((e.target || {}).tagName || '')) { e.preventDefault(); ui.openSearch(); }
    });
})();

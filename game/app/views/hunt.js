/* views/hunt.js: how long to hunt, in the folio. The plate is the ground; the right leaf says what is believed of it (four facts, what it gives and the creatures
   met, as small lists or dashed medallions when nothing is known yet), your orders in a fight drawn on your own health bar (where you leave, where you drink), the
   hours and the one line that hunts. The realm accepts one hour at a time (longer answers invalid-params), so any more than one shows that refusal. What the
   person believes of the ground is only what they learned; what they do not know is told as such. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data;

    // A threshold on the health bar: a label with a tick, its end at the percentage, drawn to the left of the tick past the middle so it never leaves the leaf.
    const mark = (pct, text, below) => html`<em class="${below ? 'm2' : 'm1'}${pct > 55 ? ' r' : ''}" style="${pct > 55 ? `right:${100 - pct}%` : `left:${pct}%`}">${text}</em>`;

    G.views.hunt = (s, route) => {
        const p = D().places[s.loc];
        if (!D().hunts[s.loc]) {
            return { title: 'Hunt', kind: G.placeKicker(s, p), heading: `Hunt at ${p.name}`, plate: ui.plate({ place: p.id, ph: 200, phc: 184 }),
                main: html`${G.failureBox(route)}${ui.now(s.failure && s.failure.route === '#/hunt' ? '' : `There is nothing to hunt in ${p.name}.`, null, ui.link('#/travel', 'Choose a way', { btn: true }))}` };
        }
        const last = s.result && s.result.kind === 'hunt' ? s.result : null;
        const per = last ? last.fatigue[1] - last.fatigue[0] : 192;
        const materials = s.beliefs.filter((b) => b.startsWith(`zone-material(${p.name} (${p.id})`)).map((b) => b.match(/, (.+)\) is (\d+)/)).filter(Boolean);
        const danger = G.believedDanger(s, s.loc);
        const hours = ui.value('huntHours', 1, 1, 3), after = Math.min(1000, s.fatigue + hours * per);
        const hand = s.policy.fights === 'by-hand';
        const downs = (k) => s.journal.filter((l) => /brought down/.test(l.text) && l.text.includes(D().foes[k].name)).length;
        const technique = (k) => { const m = s.beliefs.map((b) => new RegExp(`^monster-technique\\(${D().foes[k].name}\\) is yes: (\\w+)`).exec(b)).find(Boolean); return m ? (m[1] === 'leaning' ? 'lean towards it' : 'doubt it') : 'not known'; };
        const retreat = s.policy.retreat_below / 10, potion = s.policy.potion_below / 10;
        const lo = Math.min(retreat, potion), hi = Math.max(retreat, potion);
        const health = (pct) => Math.round((s.hpMax * pct) / 100);
        const empty = (title, text) => html`<div class="empt"><span class="ring"></span><span><b>${title}</b><br><span class="muted">${text}</span></span></div>`;
        const filled = (title, rows) => html`<div class="empt filled"><span><b>${title}</b>${rows}</span></div>`;
        // The creature's picture on the hunting line only once it has been met; before that, the plain glyph.
        const metFoe = ((D().huntFoes || {})[s.loc] || []).find((k) => s.met.includes(k));
        return {
            title: `Hunt at ${p.name}`,
            kind: G.placeKicker(s, p),
            heading: html`Hunt at ${ui.place(p.id)}`,
            plate: ui.plate({ place: p.id, ph: 200, phc: 184 }),
            main: html`${ui.story(fmt.first(p.lede), { sm: true, key: 'story' })}
                <dl class="facts3 sfacts" data-key="facts"><div><dt>Danger</dt><dd>${danger === null ? 'not known' : `level ${danger}`}</dd></div><div><dt>You are</dt><dd>level ${s.level}</dd></div><div><dt>Fatigue</dt><dd>${fmt.n(s.fatigue)} <span class="u">/ 1,000</span></dd></div><div class="wide"><dt>Last hour cost</dt><dd>${last ? per : 'not known'}</dd></div></dl>
                ${G.failureBox(route)}
                <div class="two2" style="margin-top:12px" data-key="known">
                    ${materials.length ? filled('What it gives', materials.map(([, name, n]) => html`<span class="pr">${ui.item(name)}<span class="muted">${n} there</span></span>`)) : empty('What it gives', 'Nothing yet. You learn it by hunting.')}
                    ${s.met.length ? filled('Creatures met', s.met.map((k) => html`<span class="pr">${ui.foe(k)}<span class="muted">${downs(k)} down · ${technique(k)}</span></span>`)) : empty('Creatures met', 'None yet.')}
                </div>
                ${ui.sect('Your orders in a fight', html`<div class="line2"><span>Fights</span><span class="seg" data-tip="In a fight\nBy hand asks you for each move; by habit your policy fights for you.">${ui.btn('set-policy', { fights: 'by-hand' }, 'By hand', { cls: `sm${hand ? ' on' : ''}` })}${ui.btn('set-policy', { fights: 'habit' }, 'By habit', { cls: `sm${hand ? '' : ' on'}` })}</span></div>
                    <div class="pbar" role="img" aria-label="Your health, with where you leave a fight and where you drink a draught"><span class="a" style="width:${lo}%"></span><span class="b" style="width:${hi - lo}%"></span><span class="c"></span>${mark(retreat, `leaves a fight below ${retreat}% · ${health(retreat)} health`, false)}${mark(potion, `drinks a draught below ${potion}% · ${health(potion)} health`, true)}</div>`, { key: 'orders' })}
                <div class="sect" style="margin-top:14px" data-key="setup"><div class="toolrow" style="margin-bottom:6px"><span class="seg" style="align-items:center;gap:10px">${ui.stepper('huntHours', hours, { min: 1, max: 3, unit: 'h', tip: 'Hours to hunt\nThe realm takes one hour at a time; more answers invalid-params.' })}<span class="fine">one hour at a time</span></span>
                    <span class="fine" data-tip="Fatigue after\n${last ? `An hour last time cost ${per}.` : 'You have not hunted here yet, so an hour is a guess.'}">Fatigue after: <b class="fat">${after}</b> / 1,000, if an hour costs ${per}</span></div>
                    ${ui.line(metFoe ? ui.icon(D().foes[metFoe].icon) : 'hunt', `Hunt ${hours} h.`, [{ text: `${s.fatigue} → ${after} fatigue`, tone: 'fat' }], { act: 'hunt', args: { hours }, first: true, ic: 'var(--c-creature)', ico: '56px', key: 'hunt', sub: `an hour on ${p.name}${last ? '' : '; you have not hunted here, so the cost is a guess'}` })}</div>`,
        };
    };
})();

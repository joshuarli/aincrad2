/* views/hunt.js: how long to hunt, in the folio. The right leaf says what is believed of the ground (four facts, what it gives and the creatures met), your orders in a
   fight as ledger rows (where you leave, where you drink, by hand or by habit), the hours and the one button that hunts. The realm accepts one hour at a time (longer
   answers invalid-params), so any more than one shows that refusal. What the person believes of the ground is only what they learned; what they do not know is told as such. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;

    G.views.hunt = (s, route) => {
        const p = D().places[s.loc];
        if (!D().hunts[s.loc]) {
            return { title: 'Hunt', kind: G.placeKicker(s, p), heading: `Hunt at ${p.name}`, plate: ui.plate({ place: p.id }),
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
        const health = (pct) => Math.round((s.hpMax * pct) / 100);
        const gives = materials.length ? materials.map(([, name, n]) => html`<span>${ui.item(name)} <span class="detail">${n} there</span></span>`) : null;
        const met = s.met.length ? s.met.map((k) => html`<span>${ui.foe(k)} <span class="detail">${downs(k)} down · ${technique(k)}</span></span>`) : null;
        return {
            title: `Hunt at ${p.name}`,
            kind: G.placeKicker(s, p),
            heading: html`Hunt at ${ui.place(p.id)}`,
            plate: ui.plate({ place: p.id }),
            main: html`${ui.story(fmt.first(p.lede), { key: 'story' })}
                <dl class="facts" data-key="facts"><div><dt>Danger</dt><dd>${danger === null ? 'not known' : `level ${danger}`}</dd></div><div><dt>You are</dt><dd>level ${s.level}</dd></div><div><dt>Fatigue</dt><dd>${fmt.n(s.fatigue)} <span class="u">/ 1,000</span></dd></div><div><dt>Last hour cost</dt><dd>${last ? per : 'not known'}</dd></div></dl>
                ${G.failureBox(route)}
                ${ui.sect(`What ${p.name} holds`, html`<div class="row"><span>What it gives</span><span class="detail">${gives ? gives.map((x, i) => html`${i ? ' · ' : ''}${x}`) : 'Nothing yet. You learn it by hunting.'}</span></div>
                    <div class="row"><span>Creatures met</span><span class="detail">${met ? met.map((x, i) => html`${i ? ' · ' : ''}${x}`) : 'None yet.'}</span></div>`, { key: 'known' })}
                ${ui.sect('Your orders in a fight', html`<div class="row"><span>Fights</span><span class="btns" data-tip="In a fight\nBy hand asks you for each move; by habit your policy fights for you.">${ui.btn('set-policy', { fights: 'by-hand' }, 'By hand', { cls: `sm${hand ? ' on' : ''}` })}${ui.btn('set-policy', { fights: 'habit' }, 'By habit', { cls: `sm${hand ? '' : ' on'}` })}</span></div>
                    <div class="row"><span>Leaves below ${retreat}%</span><span class="detail">${health(retreat)} health</span></div>
                    <div class="row"><span>Drinks a draught below ${potion}%</span><span class="detail">${health(potion)} health</span></div>`, { key: 'orders' })}
                ${ui.sect('Hunt', html`<div class="setrow" data-key="setup">${ui.stepper('huntHours', hours, { min: 1, max: 3, unit: 'h', tip: 'Hours to hunt\nThe realm takes one hour at a time; more answers invalid-params.' })}<span class="detail">one hour at a time</span>
                        <span class="after" data-tip="Fatigue after\n${last ? `An hour last time cost ${per}.` : 'You have not hunted here yet, so an hour is a guess.'}">Fatigue after: <b class="fat">${after}</b> / 1,000, if an hour costs ${per}</span></div>
                    <div>${ui.line(null, `Hunt ${hours} h.`, [{ text: `${s.fatigue} → ${after} fatigue`, tone: 'fat' }], { act: 'hunt', args: { hours }, first: true, key: 'hunt', sub: `an hour on ${p.name}${last ? '' : '; you have not hunted here, so the cost is a guess'}` })}</div>`, { key: 'hunt-sect' })}`,
        };
    };
})();

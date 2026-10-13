/* views/hunt.js: how long to hunt. The ground as one card (the danger as pips, what it is believed to give as tiles), hours on a stepper, and go.
   The realm accepts one hour at a time (longer answers invalid-params), so any more than one shows that refusal. What the person believes of the
   ground is only what they learned; what they do not know is a blank tile. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui;
    const D = () => G.data;

    G.views.hunt = (s, route) => {
        const p = D().places[s.loc];
        if (!D().hunts[s.loc]) {
            return { title: 'Hunt', main: html`<h1 class="display">Hunt at ${p.name}</h1>${G.failureBox(route)}${ui.now(s.failure && s.failure.route === '#/hunt' ? '' : `There is nothing to hunt in ${p.name}.`, null, ui.link('#/travel', 'Choose a way', { btn: true }))}` };
        }
        const last = s.result && s.result.kind === 'hunt' ? s.result : null;
        const per = last ? last.fatigue[1] - last.fatigue[0] : 192;
        const materials = s.beliefs.filter((b) => b.startsWith(`zone-material(${p.name} (${p.id})`)).map((b) => b.match(/, (.+)\) is (\d+)/)).filter(Boolean);
        const technique = s.beliefs.filter((b) => b.startsWith('monster-technique')).length;
        const danger = G.believedDanger(s, s.loc);
        const hours = ui.value('huntHours', 1, 1, 3), after = Math.min(1000, s.fatigue + hours * per);
        const hand = s.policy.fights === 'by-hand';
        return {
            title: `Hunt at ${p.name}`,
            main: html`<h1 class="display">Hunt at ${ui.place(p.id)}</h1>
                ${G.failureBox(route)}
                ${ui.card({ head: 'The ground', glyph: 'hunt', aside: ui.danger(danger), tip: undefined }, html`<div class="tiles">
                    ${materials.length ? materials.map(([, name, n]) => ui.itemTile(name, { badge: n, size: 'lg' })) : html`<span class="itile lg blank" data-tip="What this ground gives\nNothing yet. You learn it by hunting.">?</span>`}
                    ${technique ? html`<a class="pchip more" href="#/knowledge" data-tip="A technique you lean towards\nSee what you know.">${technique} ${technique === 1 ? 'technique' : 'techniques'}</a>` : ''}
                    ${ui.hint(`Danger\n${danger === null ? 'Not known: nobody has told you and you have not seen it.' : `Level ${danger}, seen. You are level ${s.level}.`}`)}</div>`)}
                <div class="setup">
                    ${ui.stepper('huntHours', hours, { min: 1, max: 3, unit: 'h', tip: 'Hours to hunt\nThe realm took one hour at a time when this was captured; more answers invalid-params.' })}
                    ${ui.dial({ label: 'Fatigue after', glyph: 'fatigue', value: after, max: 1000, kind: 'fatigue', show: after, tip: `Fatigue after\n${last ? `An hour last time cost ${per}.` : 'You have not hunted here yet, so an hour is a guess.'} If every hour costs as much, you end at ${after} of 1,000.` })}
                    <span class="seg" data-tip="In a fight\nBy hand asks you for each move; by habit your policy fights for you. You leave below ${s.policy.retreat_below / 10}% of your health and drink a draught below ${s.policy.potion_below / 10}%.">${ui.btn('set-policy', { fights: 'by-hand' }, 'By hand', { cls: hand ? 'on' : '' })}${ui.btn('set-policy', { fights: 'habit' }, 'By habit', { cls: hand ? '' : 'on' })}</span>
                    <span class="sp"></span>${ui.primary('hunt', { hours }, `Hunt ${hours} h`)}
                </div>`,
            right: s.met.length ? html`<section class="module" aria-label="Foes you have met"><div class="tiles">${s.met.slice(0, 5).map((k) => ui.foeTile(k, { size: 'lg' }))}</div></section>` : '',
        };
    };
})();

/* views/rest.js: the inn. Time passes, fatigue and health come back, wounds mend as fast as the clock (rest) or four times as fast (rest to heal);
   what a bed costs and what a night leaves are the captured runs (data.js, rests). The lodging is a policy field, so choosing a bed is set-policy. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;

    G.views.rest = (s, route) => {
        const p = D().places[s.loc];
        if (!p.inn) return { title: 'Rest', main: html`<h1 class="display">Rest</h1>${ui.now(`${p.name} has no inn.`, null, ui.link('#/travel', 'Choose a way', { btn: true }))}` };
        const hours = ui.value('restHours', 6, 1, 6), hurt = s.injuries.length;
        const mend = hurt ? fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt))) : null;
        return {
            title: 'Rest at the inn',
            main: html`<h1 class="display">Rest ${ui.hint(`The inn\\nThe inn asks ${p.inn.fee} col for a bunk. Your lodging is part of your standing policy: it is where you sleep when you do not answer. Six hours leave a night's sleep behind them.`)}</h1>
                ${G.failureBox(route)}
                <div class="vgrid beds" aria-label="Choose a bed">${p.beds.map((b) => ui.verb(fmt.cap(b.bed), { glyph: 'bed', act: 'set-policy', args: { lodging: b.bed }, on: b.bed === s.policy.lodging, cost: b.col ? { text: `${b.col} col`, tone: 'col' } : 'free', tip: `${fmt.cap(b.bed)}\\n${b.comfort}\\n${b.bed === s.policy.lodging ? 'Your bed' : 'Click to sleep here'}` }))}</div>
                <div class="setup">
                    ${ui.stepper('restHours', hours, { min: 1, max: 6, unit: 'h', tip: 'Hours to rest\\nOne to six.' })}
                    <span class="sp"></span>
                    ${hurt ? ui.verb('Rest to heal', { glyph: 'heart', act: 'rest', args: { hours, heal: true }, cls: 'needs', tip: `Rest to heal\\nWounds that are mending mend four times as fast. Yours mend by day ${mend}.` }) : ''}
                    ${ui.primary('rest', { hours }, `Sleep ${hours} h`)}
                </div>`,
            right: hurt ? html`<section class="module" aria-label="Where it hurts">${ui.body(s.injuries, { caption: false })}</section>` : '',
        };
    };
})();

/* views/rest.js: the inn, in the folio. Time passes, fatigue and health come back, wounds mend as fast as the clock (rest) or four times as fast (rest to heal); what a
   bed costs and what a night leaves are the captured runs (data.js, rests). The lodging is a policy field, so choosing a bed is set-policy. The sundial shows the
   stretch of the night to come (the view's `until`). */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;

    G.views.rest = (s, route) => {
        const p = D().places[s.loc];
        if (!p.inn) return { title: 'Rest', kind: G.placeKicker(s, p), heading: 'Rest', plate: ui.plate({ place: p.id, ph: 190, phc: 120 }), main: html`${ui.now(`${p.name} has no inn.`, null, ui.link('#/travel', 'Choose a way', { btn: true }))}` };
        const hours = ui.value('restHours', 6, 1, 6), hurt = s.injuries.length;
        const mend = hurt ? fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt))) : null;
        const beds = p.beds.map((b) => {
            const mine = b.bed === s.policy.lodging;
            return ui.line('bed', `A ${b.bed}.`, [b.col ? { text: `${b.col} col`, tone: 'col' } : 'free', ...(mine ? [{ text: 'your bed', tone: 'ink' }] : [])],
                { act: 'set-policy', args: { lodging: b.bed }, cur: mine, key: `bed-${b.bed}`, ic: mine ? 'var(--ink)' : 'var(--c-place)', ico: '44px', sub: `comfort ${b.comfort}${mine ? '' : ' · choose it for the night'}`, tip: `${fmt.cap(b.bed)}\nYour lodging is part of your standing policy: it is where you sleep when you do not answer.` });
        });
        return {
            title: 'Rest at the inn',
            kind: `${p.name} · an inn`,
            heading: 'Rest at the inn',
            until: s.t + hours * 60,
            plate: ui.plate({ place: p.id, scene: 'room', title: p.name, caption: `The inn asks ${p.inn.fee} col for a bunk.`, ph: 190, phc: 120, key: 'inn' }),
            main: html`${ui.story(`The inn asks ${p.inn.fee} col for a bunk. Six hours leave a night's sleep behind them.`, { sm: true, key: 'story' })}
                <dl class="facts3 sfacts" data-key="facts"><div><dt>Fatigue</dt><dd>${s.fatigue} <span class="u">/ 1,000</span></dd></div><div><dt>Health</dt><dd>${s.hp} <span class="u">/ ${s.hpMax}</span></dd></div><div class="wide"><dt>Wounds</dt><dd class="${hurt ? 'bad' : ''}">${hurt ? `mend by day ${mend}` : 'none'}</dd></div><div><dt>Purse</dt><dd class="col">${fmt.n(s.col)} <span class="u">col</span></dd></div></dl>
                ${G.failureBox(route)}
                ${ui.sect('Where you sleep', html`<div class="beds">${beds}</div>`, { key: 'beds', aside: ui.hint(`The inn\nA night: fatigue back to 0, health full; wounds mend as the clock does, four times faster resting to heal.\nSix hours in a bunk: ${D().conditions['slept-well'].title}; on the rough: ${D().conditions['slept-rough'].title}.`) })}
                <div class="sect" data-key="setup"><div class="toolrow" style="margin-bottom:6px"><span class="seg" style="align-items:center;gap:10px">${ui.stepper('restHours', hours, { min: 1, max: 6, unit: 'h', tip: 'Hours to rest\nOne to six.' })}<span class="fine">to ${fmt.clock(s.t + hours * 60)}</span></span></div>
                    ${hurt ? ui.line('body', 'Rest to heal.', [{ text: 'wounds mend 4× faster', tone: 'bad' }], { act: 'rest', args: { hours, heal: true }, cls: 'needs', ic: 'var(--accent)', ico: '48px', key: 'heal', tip: `Rest to heal\nWounds that are mending mend four times as fast. Yours mend by day ${mend}.`, sub: `kept to a bed · your wounds mend by day ${mend}` }) : ''}
                    ${ui.line('rest', `Sleep ${hours} h.`, [{ text: `to ${fmt.clock(s.t + hours * 60)}` }], { act: 'rest', args: { hours }, first: true, ic: 'var(--c-player)', ico: '56px', key: 'sleep', sub: `a ${s.policy.lodging} at the inn` })}</div>`,
        };
    };
})();

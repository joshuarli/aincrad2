/* views/rest.js: the inn. Time passes, fatigue and health come back, wounds mend as fast as the clock (rest) or four times as fast (rest to heal);
   what a bed costs and what a night leaves are the captured runs (data.js, rests). The lodging is a policy field, so choosing a bed is set-policy. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;

    G.views.rest = (s, route) => {
        const p = D().places[s.loc];
        if (!p.inn) return { title: 'Rest', main: html`${ui.kind(`Floor 1 · ${G.placeKind(p)}`)}<h1 class="display">Rest</h1>${ui.now(`${p.name} has no inn.`, null, ui.link('#/travel', 'Choose a way', { btn: true }))}` };
        const hours = ui.value('restHours', 6, 1, 6), hurt = s.injuries.length;
        const mend = hurt ? fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt))) : null;
        return {
            title: 'Rest at the inn',
            main: html`${ui.banner(p.id, html`${ui.kind(`${p.name} · an inn`)}<h1 class="display">Rest ${ui.hint(`The inn\\nThe inn asks ${p.inn.fee} col for a bunk. Your lodging is part of your standing policy: it is where you sleep when you do not answer. Six hours leave a night's sleep behind them.`)}</h1>`)}
                ${ui.facts([['Fatigue', `${s.fatigue} / 1,000`], ['Health', `${s.hp} / ${s.hpMax}`], ['Wounds', hurt ? `mend by day ${mend}` : 'none', hurt ? 'bad' : 'muted'], ['Purse', `${fmt.n(s.col)} col`, 'col']])}
                ${G.failureBox(route)}
                <div class="split nightsplit">
                    <section>${ui.table(['Bed', 'Comfort', 'Price', ''], p.beds.map((b) => ({ cls: b.bed === s.policy.lodging ? 'on' : '', cells: [html`${ui.glyph('bed')} ${fmt.cap(b.bed)}`, b.comfort, b.col ? `${b.col} col` : 'free', b.bed === s.policy.lodging ? html`<span class="detail">your bed</span>` : ui.btn('set-policy', { lodging: b.bed }, 'Choose')] })), { align: 'llrr', cls: 'beds' })}</section>
                    <section class="nightarc" data-tip="The night\nSleeping ${hours} h ends at ${fmt.clock(s.t + hours * 60)}.">${ui.dayArc(s.t, { size: 'large', key: 'big', until: s.t + hours * 60, windows: G.arcWindows(s) })}</section>
                </div>
                <section><h2 class="sh">What a night does</h2>${ui.table(null, [
                    ['Fatigue', 'back to 0'], ['Health', 'full'], ['Wounds', 'mend as the clock; rest to heal, four times faster'],
                    ['Six hours in a bunk', ui.condition('slept-well')], ['Six hours on the rough', ui.condition('slept-rough')]], { align: 'll' })}</section>
                <div class="setup">
                    ${ui.stepper('restHours', hours, { min: 1, max: 6, unit: 'h', tip: 'Hours to rest\\nOne to six.' })}
                    <span class="sp"></span>
                    ${hurt ? ui.verb('Rest to heal', { glyph: 'heart', act: 'rest', args: { hours, heal: true }, detail: 'Wounds mend 4× faster', cls: 'needs', tip: `Rest to heal\\nWounds that are mending mend four times as fast. Yours mend by day ${mend}.` }) : ''}
                    ${ui.primary('rest', { hours }, `Sleep ${hours} h`)}
                </div>
                ${hurt ? html`<section class="mend"><h2 class="sh">Where it hurts</h2><div class="split-body">${ui.body(s.injuries, { caption: false })}</div></section>` : ''}`,
        };
    };
})();

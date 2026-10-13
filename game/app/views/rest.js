/* views/rest.js: the inn. Time passes, fatigue and health come back, wounds mend as fast as the clock (rest) or four times as fast (rest to heal);
   what a bed costs and what a night leaves are the captured runs (data.js, rests). The lodging is a policy field, so choosing a bed is set-policy. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;

    G.views.rest = (s, route) => {
        const p = D().places[s.loc];
        if (!p.inn) return { title: 'Rest', main: html`${ui.when(s)}<h1 class="display" style="margin-top:var(--s3)">Rest</h1>${ui.now(`${p.name} has no inn.`, 'Rest where a town keeps beds.', ui.link('#/travel', 'Choose a way', { btn: true }))}` };
        const bed = p.beds.find((b) => b.bed === s.policy.lodging) || p.beds[0];
        const mend = s.injuries.length ? Math.max(...s.injuries.map((i) => i.mendsAt)) : null;
        return {
            title: 'Rest at the inn',
            main: html`${ui.when(s)}
                <div class="kind" style="margin-top:var(--s3)">${p.name} · an inn</div>
                <h1 class="display" style="margin-top:var(--s2)">Rest at the inn</h1>
                ${G.failureBox(route)}
                ${ui.now('How long will you rest?', `You are on ${s.policy.lodging === 'rough' ? 'the rough' : 'a ' + s.policy.lodging} (${bed.col ? bed.col + ' col' : 'free'}; ${bed.comfort}). Fatigue ${s.fatigue} of 1,000, health ${s.hp} of ${s.hpMax}. Six hours leave a night's sleep behind them.`,
                    html`${ui.primary('rest', { hours: 6 }, 'Sleep six hours')}${ui.btn('rest', { hours: 2 }, 'Two hours')}${ui.btn('rest', { hours: 1 }, 'One hour')}${ui.link('#/here', 'Not now', { btn: true })}`)}
                <div class="cols" style="margin-top:var(--s4)">
                    <section class="section"><h2>Choose a bed</h2>
                        ${p.beds.map((b) => html`<div class="row ${b.bed === s.policy.lodging ? 'on' : ''}"><span>${fmt.cap(b.bed)} <span class="detail">${b.comfort}</span></span><span>${b.col ? b.col + ' col' : 'free'} ${ui.btn('set-policy', { lodging: b.bed }, b.bed === s.policy.lodging ? 'Chosen' : 'Choose', { cls: b.bed === s.policy.lodging ? 'on' : '' })}</span></div>`)}
                        <p class="detail" style="margin-top:var(--s2)">The inn asks ${p.inn.fee} col for a bunk. Your lodging is part of your standing policy: it is where you sleep when you do not answer.</p></section>
                    <section class="section"><h2>Or keep to a bed</h2>
                        ${ui.row(html`<span class="what">Rest to heal</span><br><span class="detail">Wounds that are mending mend four times as fast.</span>`, html`${ui.btn('rest', { hours: 6, heal: true }, 'Six hours')}`)}
                        ${s.injuries.length ? ui.row('Your wounds', `mend by day ${fmt.day(mend)}`) : ui.row('Your wounds', 'none')}
                        ${p.care ? ui.row(html`The town’s healer <span class="detail">${p.care.replace("the town's healer ", '')}</span>`, html`not built yet`) : ''}</section>
                </div>`,
            right: html`${s.injuries.length ? html`<section class="section"><h2>Where it hurts</h2>${ui.body(s.injuries)}</section>` : ''}<section class="section"><h2>What a night does</h2>
                    ${ui.row('Fatigue', 'back to 0')}${ui.row('Health', 'full')}${ui.row('Wounds', 'mend as the clock; rest to heal, four times faster')}${ui.row('Six hours in a bunk', html`<span class="ref" data-tip="${D().conditions['slept-well'].title}\n${D().conditions['slept-well'].text}" tabindex="0">Slept well</span>`)}${ui.row('Six hours on the rough', html`<span class="ref" data-tip="${D().conditions['slept-rough'].title}\n${D().conditions['slept-rough'].text}" tabindex="0">Slept rough</span>`)}</section>
                <section class="section"><h2>While you rest</h2><p class="detail">The realm does not stop: proposals arrive, and their windows run out. Rest long enough and some will have lapsed.</p>
                    ${s.messages.filter((m) => m.state === 'proposed').map((m) => ui.row(G.messageText(m), m.end ? 'until ' + fmt.clock(m.end) : ''))}</section>`,
        };
    };
})();

/* views/hunt.js: how long to hunt (04-hunt.html). The realm accepts one hour at a time (longer answers invalid-params), so the
   choice is an hour and again. What the person believes of the ground is only what they learned; what they do not know is said. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;

    G.views.hunt = (s, route) => {
        const p = D().places[s.loc];
        if (!D().hunts[s.loc]) {
            return { title: 'Hunt', main: html`${ui.when(s)}<h1 class="display" style="margin-top:var(--s3)">Hunt at ${p.name}</h1>${G.failureBox(route)}${ui.now(s.failure && s.failure.route === '#/hunt' ? '' : `There is nothing to hunt in ${p.name}.`, 'Walk to a field first.', ui.link('#/travel', 'Choose a way', { btn: true }))}` };
        }
        const last = s.result && s.result.kind === 'hunt' ? s.result : null;
        const hourCost = last ? last.fatigue[1] - last.fatigue[0] : null;
        const per = hourCost || 192;
        const materials = s.beliefs.filter((b) => b.startsWith(`zone-material(${p.name} (${p.id})`)).map((b) => b.match(/, (.+)\) is (\d+)/)).filter(Boolean);
        const technique = s.beliefs.filter((b) => b.startsWith('monster-technique'));
        const danger = G.believedDanger(s, s.loc);
        const proj = [0, 1, 2, 3, 4, 5].map((h) => Math.min(1000, s.fatigue + h * per));
        const chart = html`<figure class="figure fat"><svg viewBox="0 0 300 120" role="img" aria-label="Fatigue if every hour costs as much">
            <line x1="0" x2="300" y1="10" y2="10"/><text x="2" y="8">1,000</text>
            ${proj.map((v, i) => html`<rect class="bar${i === 0 ? ' now' : ''}" x="${14 + i * 48}" width="34" y="${110 - v / 1000 * 100}" height="${v / 1000 * 100}"/><text x="${31 + i * 48}" y="119" text-anchor="middle">${i === 0 ? 'now' : '+' + i + ' h'}</text><text class="v" x="${31 + i * 48}" y="${106 - v / 1000 * 100}" text-anchor="middle">${v}</text>`)}</svg>
            <figcaption class="caption">${hourCost ? `An hour last time cost ${hourCost}. If every hour costs as much:` : 'You have not hunted here yet, so you cannot say what an hour costs. A walk of ten minutes costs about six.'}</figcaption></figure>`;
        return {
            title: `Hunt at ${p.name}`,
            main: html`${ui.when(s)}
                <div class="kind" style="margin-top:var(--s3)">Floor 1 · ${p.id === 3 ? 'wood' : 'field'}</div>
                <h1 class="display" style="margin-top:var(--s2)">Hunt at ${ui.place(p.id)}</h1>
                ${G.failureBox(route)}
                ${ui.now('How long will you hunt?',
                    `${hourCost ? `An hour last time took you from ${last.fatigue[0]} to ${last.fatigue[1]} of 1,000 fatigue. ` : 'You have not hunted here, so you cannot say what an hour costs you. '}You leave a fight below ${s.policy.retreat_below / 10}% of your health${s.policy.fights === 'by-hand' ? ', unless you leave it sooner by hand' : ' (your habit fights; you will not be asked)'}.`,
                    html`${ui.primary('hunt', { hours: 1 }, 'Hunt an hour')}${ui.btn('hunt', { hours: 2 }, 'Two hours', { tip: 'The realm answered invalid-params to a hunt of more than one hour when this was captured.' })}${ui.link('#/here', 'Not now', { btn: true })}`)}
                <div class="cols" style="margin-top:var(--s4)">
                    <section class="section"><h2>What you believe about this ground</h2>
                        ${ui.row(html`Danger <span class="detail">${danger === null ? 'not seen' : 'seen, certain'}</span>`, html`<span class="value">${danger === null ? 'not known' : 'level ' + danger} <span class="detail">you are level ${s.level}</span></span>`)}
                        ${materials.length ? materials.map(([, name, n]) => ui.row(html`${ui.item(name)} <span class="detail">how much there is</span>`, html`<span class="value">${n}</span>`)) : html`<p class="unheard">Nothing yet of what this ground gives. You learn it by hunting.</p>`}
                        ${technique.length ? html`<a class="more" href="#/knowledge">and ${technique.length === 1 ? 'a technique' : technique.length + ' techniques'} you lean towards</a>` : ''}</section>
                    <section class="section"><h2>What you do not know</h2><div class="unknowns">
                        <div class="unk">How much of this ground is left to fight.</div><div class="unk">Whether the next fight pays as much as the last.</div><div class="unk">What else walks here besides what you met.</div></div>
                        <p class="detail" style="margin-top:var(--s3)">You learn these by hunting. Your own hours are the only account of it you have.</p></section>
                </div>
                <section class="section"><h2>Your standing orders for a fight</h2>
                    <div class="row"><span>Fights <span class="detail">by hand asks you for each move; by habit your policy fights for you</span></span><span class="seg">${ui.btn('set-policy', { fights: 'by-hand' }, 'By hand', { cls: s.policy.fights === 'by-hand' ? 'on' : '' })}${ui.btn('set-policy', { fights: 'habit' }, 'By habit', { cls: s.policy.fights === 'habit' ? 'on' : '' })}</span></div>
                    <div class="row"><span>Drinks a draught below <span class="detail">of health</span></span><span class="value">${s.policy.potion_below / 10}%</span></div>
                    <div class="row"><span>Leaves a fight below <span class="detail">of health</span></span><span class="value">${s.policy.retreat_below / 10}%</span></div></section>`,
            right: html`<section class="section"><h2>Fatigue, if you keep on</h2>${chart}</section>
                <section class="section"><h2>Level ${s.level}</h2>${ui.meter('xp', 100 * s.xp / s.xpNext, G.xpToText(s))}<p class="detail" style="margin-top:var(--s2)">${fmt.n(s.xp)} XP. Health ${s.hp} of ${s.hpMax}. ${ui.item("Recruit's Practice Blade", { noIcon: true })} at ${s.weaponWear} of 100.</p></section>
                <section class="section"><h2>Foes you have met</h2>${s.met.length ? s.met.map((k) => ui.row(ui.foe(k), '')) : html`<p class="unheard">None yet.</p>`}</section>`,
        };
    };
})();

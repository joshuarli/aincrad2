/* views/hunt.js: how long to hunt. Four facts about the ground and the person, what the ground is believed to give and the creatures met as two small
   tables, hours on a stepper with the fatigue they would leave, and go. The realm accepts one hour at a time (longer answers invalid-params), so any
   more than one shows that refusal. What the person believes of the ground is only what they learned; what they do not know is a blank row. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;

    G.views.hunt = (s, route) => {
        const p = D().places[s.loc];
        if (!D().hunts[s.loc]) {
            return { title: 'Hunt', main: html`${ui.kind(`Floor 1 · ${G.placeKind(p)}`)}<h1 class="display">Hunt at ${p.name}</h1>${G.failureBox(route)}${ui.now(s.failure && s.failure.route === '#/hunt' ? '' : `There is nothing to hunt in ${p.name}.`, null, ui.link('#/travel', 'Choose a way', { btn: true }))}` };
        }
        const last = s.result && s.result.kind === 'hunt' ? s.result : null;
        const per = last ? last.fatigue[1] - last.fatigue[0] : 192;
        const materials = s.beliefs.filter((b) => b.startsWith(`zone-material(${p.name} (${p.id})`)).map((b) => b.match(/, (.+)\) is (\d+)/)).filter(Boolean);
        const danger = G.believedDanger(s, s.loc);
        const hours = ui.value('huntHours', 1, 1, 3), after = Math.min(1000, s.fatigue + hours * per);
        const hand = s.policy.fights === 'by-hand';
        const downs = (k) => s.journal.filter((l) => /brought down/.test(l.text) && l.text.includes(D().foes[k].name)).length;
        const technique = (k) => { const m = s.beliefs.map((b) => new RegExp(`^monster-technique\\(${D().foes[k].name}\\) is yes: (\\w+)`).exec(b)).find(Boolean); return m ? (m[1] === 'leaning' ? 'lean towards it' : 'doubt it') : 'not known'; };
        return {
            title: `Hunt at ${p.name}`,
            main: html`${ui.banner(p.id, html`${ui.kind(`Floor 1 · ${G.placeKind(p)}`)}<h1 class="display">Hunt at ${ui.place(p.id)}</h1>`)}
                ${ui.facts([['Danger', danger === null ? 'not known' : `level ${danger}`], ['You are', `level ${s.level}`], ['Fatigue', `${fmt.n(s.fatigue)} / 1,000`], ['Last hour cost', last ? String(per) : 'not known']])}
                ${G.failureBox(route)}
                <div class="split">
                    <section><h2 class="sh">What it gives</h2>${materials.length ? ui.table(null, materials.map(([, name, n]) => [ui.item(name), `${n} there`]), { align: 'lr' }) : html`<p class="unheard">Nothing yet. You learn it by hunting.</p>`}</section>
                    <section><h2 class="sh">Creatures met</h2>${s.met.length ? ui.table(null, s.met.map((k) => [ui.foe(k), `${downs(k)} down`, technique(k)]), { align: 'lrl' }) : html`<p class="unheard">None yet.</p>`}</section>
                </div>
                <section><h2 class="sh">Your orders in a fight</h2>${ui.table(null, [
                    ['Fights', html`<span class="seg" data-tip="In a fight\nBy hand asks you for each move; by habit your policy fights for you.">${ui.btn('set-policy', { fights: 'by-hand' }, 'By hand', { cls: hand ? 'on' : '' })}${ui.btn('set-policy', { fights: 'habit' }, 'By habit', { cls: hand ? '' : 'on' })}</span>`],
                    ['Drinks a draught below', `${s.policy.potion_below / 10}% · ${Math.round(s.hpMax * s.policy.potion_below / 1000)} health`],
                    ['Leaves a fight below', `${s.policy.retreat_below / 10}% · ${Math.round(s.hpMax * s.policy.retreat_below / 1000)} health`]], { align: 'lr' })}</section>
                <div class="setup">
                    ${ui.stepper('huntHours', hours, { min: 1, max: 3, unit: 'h', tip: 'Hours to hunt\nThe realm took one hour at a time when this was captured; more answers invalid-params.' })}
                    ${ui.dial({ label: 'Fatigue after', glyph: 'fatigue', value: after, max: 1000, kind: 'fatigue', show: after, tip: `Fatigue after\n${last ? `An hour last time cost ${per}.` : 'You have not hunted here yet, so an hour is a guess.'} If every hour costs as much, you end at ${after} of 1,000.` })}
                    <span class="sp"></span>${ui.primary('hunt', { hours }, `Hunt ${hours} h`)}
                </div>`,
        };
    };
})();

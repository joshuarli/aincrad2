/* views/arrival.js: the seat you are dealt (static; copied from 40-arrival.html). Taking the seat is the first act. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui;
    // The tooltips are the history page's own words for this person's traits (experiments/visual/after/sheet-player-busiest.html).
    const TIP = {
        'Steady hands': 'Holding at level I leaves this permanent mark, deepening only to III. Works 1% faster at smithing per level; works 1% faster at carpentry per level.',
        Hardy: 'Tires 2% slower per level; rests off fatigue 1% faster per level; +1 endurance in a fight per level.',
        'Cool under pressure': 'Takes 2% less stress from near death per level; nerve thresholds 0.1% higher per level.',
        Persuasive: 'Persuades 1 point better per level.',
        'Capacious memory': 'Remembers 1 point more per level.',
        'Restful sleeper': 'Rests off fatigue 2% faster per level.',
        'Field sense': 'Finds 2% more per level; searches 1.5% better per level.',
        'Sword Aptitude': 'For the one-handed sword. Learns the one-handed sword 2% faster per level.',
        'Mixing Aptitude': 'For mixing. Learns mixing 2% faster per level.',
        'Searching Aptitude': 'For searching. Learns searching 2% faster per level.',
        Charge: 'For charge techniques. +1 might in a fight. Charge techniques: +4 accuracy, +12% weapon power, -6% startup time per level. Does nothing with a weapon that has no such technique.',
        'Travels light': 'Needs 1 point less comfort per level.',
        'Heavy-footed': '-1 agility in a fight per level; tires 1% faster per level.',
    };
    const pips = (level) => ({ I: 1, II: 2, III: 3 }[level] || 0) > 1 ? html`<span class="pips">${Array.from({ length: { II: 2, III: 3 }[level] }, () => html`<i class="on"></i>`)}</span>` : '';
    const list = (items, cls) => items.map((t, i) => html`${i ? html` <span class="sep">·</span> ` : ''}<a class="${cls}" data-tip="${t.name}\n${TIP[t.name] || ''}" tabindex="0">${t.name}</a>${pips(t.level)}`);
    G.views.arrival = (s) => {
        const me = G.data.me, st = G.data.start;
        return {
            bare: true, title: 'Arrival',
            main: html`<article class="sheet arrival">
                <div class="head"><div><p class="kind">Day 0 · 18:00 · ${G.data.places[0].name}</p><h1 class="title">${me.name}</h1></div><span class="kind">The slot you have been dealt</span></div>
                <p class="lede">${me.outside.charAt(0).toUpperCase() + me.outside.slice(1)}.</p>
                <section class="section"><h2>What you were dealt</h2>
                    <div class="deal"><span class="k">Outside</span><span>${me.background.replace(/ · comfort food: .*/, '')}. Comfort food: ${ui.ref('item', 'Gyudon', { rarity: 'epic', icon: 'gyudon', tip: 'Comfort food\nGyudon\nBeef and onion simmered in sweet soy and spooned over a bowl of hot rice, with pickled ginger on the side. It is eaten quickly, with the bowl lifted to the chin.' })}</span></div>
                    <div class="deal"><span class="k">Gifts</span><span class="list">${list(me.gifts, 'good')}</span></div>
                    <div class="deal"><span class="k">Aptitudes</span><span class="list">${list([...me.aptitudes, ...me.knacks, ...me.keeping], 'good')}</span></div>
                    <div class="deal"><span class="k">Flaw</span><span class="list">${list(me.flaws, 'bad')}</span></div>
                    <div class="deal"><span class="k">Temperament</span><span>${me.temperament.join(' · ')}</span></div>
                    <p class="more">You did not build this person. You are dealt them, as everyone here was.</p>
                </section>
                <div class="cols">
                    <section class="section carry"><h2>What you carry</h2>
                        <div class="row"><span>${ui.item("Recruit's Practice Blade")}</span><span class="detail">in hand</span></div>
                        <div class="row"><span>${ui.item('Herbal Draught', { label: 'Herbal Draught II' })} <span class="detail">×2</span></span><span class="detail">on your belt</span></div>
                        <div class="row"><span>Purse</span><span class="value">${ui.col(st.col)}</span></div>
                    </section>
                    <section class="section"><h2>Friends you start with</h2>
                        ${G.data.friends.map((f) => html`<div class="row"><span>${ui.person(f.id)}</span><span class="detail">${f.tie}</span></div>`)}
                    </section>
                </div>
                <div class="now" style="margin-top:var(--s5)">
                    <div class="premise">The logout button is gone: dying here is dying for real, and the only way out is to clear all one hundred floors of Aincrad.</div>
                    <ul class="accepts">
                        <li><b>One life.</b> If you fall, your name goes on the Monument of Life and the seat is closed.</li>
                        <li><b>The realm does not wait.</b> When you are away your standing policy acts in your name, and it promises no survival.</li>
                        <li><b>No special rules.</b> You hold the same verbs as everyone here, and everyone here is a person like you.</li>
                    </ul>
                    <div class="answers">${ui.primary('take-seat', {}, 'Take the seat')}${ui.link('#/realm', 'Not this life', { btn: true })}<span class="quiet-note">You arrive at 18:00. A friend is waiting with a question.</span></div>
                </div>
            </article>`,
        };
    };
})();

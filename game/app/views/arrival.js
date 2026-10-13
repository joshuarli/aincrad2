/* views/arrival.js: the seat you are dealt: a name and four facts, what you were dealt as a table (gifts, aptitudes, flaw, temperament), what you carry and
   the friends who wait. Taking the seat is the first act. */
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
    Object.assign(ui.traitEffects, TIP);
    G.views.arrival = (s) => {
        const me = G.data.me, st = G.data.start;
        const tags = (list, good) => list.map((x) => html`<span class="trait">${ui.trait(x.name, { valence: good ? 'good' : 'bad' })} <small>${x.level}</small></span>`);
        return {
            bare: true, title: 'Arrival',
            main: html`<article class="arrival">
                ${ui.kind(`Day 0 · 18:00 · ${G.data.places[0].name}`)}
                <h1 class="display">${me.name}</h1>
                <p class="lede">${me.outside.charAt(0).toUpperCase() + me.outside.slice(1)}.</p>
                ${ui.facts([['Age', String(me.age)], ['Level', String(st.level)], ['Health', String(st.hp)], ['Purse', `${st.col} col`, 'col']])}
                <h2 class="sh">What you were dealt</h2>
                ${ui.table(null, [['Gifts', html`<div class="tags">${tags(me.gifts, true)}</div>`], ['Aptitudes', html`<div class="tags">${tags([...me.aptitudes, ...me.knacks, ...me.keeping], true)}</div>`], ['Flaw', html`<div class="tags">${tags(me.flaws, false)}</div>`], ['Temperament', me.temperament.join(' · ')]], { cls: 'dealt' })}
                <div class="split">
                    <section><h2 class="sh">You carry</h2><div class="tiles">${ui.itemTile("Recruit's Practice Blade", { stat: ui.statOf("Recruit's Practice Blade") })}${ui.itemTile('Herbal Draught', { qty: 2, stat: ui.statOf('Herbal Draught') })}${ui.itemTile('Gyudon', { rarity: 'epic', icon: 'gyudon', tip: 'Comfort food\nGyudon\nBeef and onion simmered in sweet soy and spooned over a bowl of hot rice, with pickled ginger on the side. It is eaten quickly, with the bowl lifted to the chin.' })}</div></section>
                    <section><h2 class="sh">Friends who wait</h2>${ui.table(null, G.data.friends.map((f) => [ui.personChip(f.id), f.tie, f.warmth]), { align: 'lll' })}</section>
                </div>
                <p class="premise">The logout button is gone: dying here is dying for real. ${ui.hint('What you accept\nOne life. If you fall, your name goes on the Monument of Life and the seat is closed.\nThe realm does not wait. When you are away your standing policy acts in your name, and it promises no survival.\nNo special rules. You hold the same verbs as everyone here.')}</p>
                <div class="answers">${ui.primary('take-seat', {}, 'Take the seat')}${ui.link('#/realm', 'Not this life', { btn: true })}</div>
            </article>`,
        };
    };
})();

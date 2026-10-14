/* views/arrival.js: the seat you are dealt, in the shut folio: the ribbons greyed and the sundial reading 'not begun' until the seat is taken. The left leaf is the
   plate of the person, what they carry and a diary whose first page is blank; the right leaf is a name, what they were dealt (gifts, aptitudes, temper, who waits, the
   flaw and what keeps it), and two lines: take the seat, or not this life. Taking the seat is the first act. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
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
    const trait = (x, good) => html`${ui.ref('lore', x.name.replace(/ Aptitude$/, ''), { id: x.name, know: 'trait', valence: good ? 'good' : 'bad' })}<sup>${x.level}</sup>`;
    const list = (xs, good) => xs.map((x, i) => html`${i ? ', ' : ''}${trait(x, good)}`);
    // What a person carries, as ledger rows: the thing (its rarity colour, its picture), what it is.
    const carry = (name, o) => html`<div class="row" data-rarity="${o.rarity}" data-key="carry-${name}"><span>${o.icon}${o.link}</span><span class="detail">${o.sub}</span></div>`;

    G.views.arrival = (s) => {
        const me = G.data.me, st = G.data.start;
        const blade = "Recruit's Practice Blade";
        const outside = me.outside.charAt(0).toUpperCase() + me.outside.slice(1) + '.';
        const friends = G.data.friends;
        const names = friends.map((f, i) => html`${i ? (i === friends.length - 1 ? ' and ' : ', ') : ''}${ui.person(f.id)}`);
        const tie = [...new Set(friends.map((f) => f.tie))].join(', '), warmth = [...new Set(friends.map((f) => f.warmth))].join(', ');
        return {
            title: 'Arrival', shut: 'begin',
            kind: html`Day 0 · 18:00 · ${ui.place(0)}`,
            heading: me.name,
            plate: ui.plate({ tone: 'town', title: 'Day 0', caption: ui.plateCaption(0), key: 'arrival' }),
            left: html`${ui.sect('What you carry', html`
                    ${carry(blade, { rarity: 'poor', icon: ui.icon(G.data.items[blade].icon), link: ui.item(blade, { noIcon: true }), sub: `attack ${(G.self.gear[blade] || {}).power || ''}` })}
                    ${carry('Herbal Draught', { rarity: 'common', icon: ui.icon(G.data.items['Herbal Draught'].icon), link: ui.item('Herbal Draught', { noIcon: true, label: 'Herbal Draughts' }), sub: `×2 · +${((G.self.remedies || {})['Herbal Draught'] || {}).heals || 150} each` })}
                    ${carry('Gyudon', { rarity: 'epic', icon: ui.icon('gyudon'), link: ui.ref('item', 'Gyudon', { rarity: 'epic', tip: 'Comfort food\nGyudon\nBeef and onion simmered in sweet soy and spooned over a bowl of hot rice, with pickled ginger on the side. It is eaten quickly, with the bowl lifted to the chin.' }), sub: 'for comfort' })}`, { key: 'carry' })}
                <section class="diary" data-key="diary"><div class="lh"><span class="sc">The day so far</span><span class="fine">Day 0</span></div><ol class="day"><li class="ahead"><span class="tm">18:00</span><span class="tx">The first page is blank. The diary begins when you take the seat.</span></li></ol></section>`,
            footL: html`<div class="foot" data-key="foot-l"><div class="lh"><span class="sc">Where you begin</span></div><dl class="facts" style="margin-top:0"><div><dt>Health</dt><dd>${st.hp}</dd></div><div><dt>Level</dt><dd>${st.level}</dd></div><div><dt>Age</dt><dd>${me.age}</dd></div></dl></div>`,
            footR: html`<div class="foot" data-key="foot-r"><div class="lh"><span class="sc">What you hold</span></div><dl class="facts" style="margin-top:0"><div><dt>Purse</dt><dd>${fmt.n(st.col)} <span class="u">col</span></dd></div><div><dt>Pack</dt><dd>1 <span class="u">of ${st.packPlaces}</span></dd></div><div><dt>Belt</dt><dd>1 <span class="u">of ${st.beltPlaces}</span></dd></div></dl></div>`,
            main: html`${ui.story(outside, { key: 'story' })}
                <dl class="facts wide" data-key="rows">
                    <div><dt>Gifts</dt><dd>${list(me.gifts, true)}.</dd></div>
                    <div><dt>Aptitudes</dt><dd>${list(me.aptitudes, true)}${me.knacks.length ? html`; the knack ${list(me.knacks, true)}` : ''}.</dd></div>
                    <div><dt>Temper</dt><dd>${me.temperament.map((t, i) => (i ? t.toLowerCase() : t)).join(', ')}.</dd></div>
                    <div><dt>Waiting</dt><dd>${names}: ${tie}s, ${warmth} with you.</dd></div>
                    <div><dt>Flaw</dt><dd>${list(me.flaws, false)}.<br><span class="muted">Keeping:</span> ${list(me.keeping, true)}.</dd></div>
                </dl>
                <p class="note">The logout button is gone: dying here is dying for real.</p>
                ${ui.line(null, 'Take the seat.', null, { act: 'take-seat', args: {}, first: true, key: 'take-seat', tip: 'What you accept\nOne life. If you fall, your name goes on the Monument of Life and the seat is closed.\nThe realm does not wait. When you are away your standing policy acts in your name, and it promises no survival.\nNo special rules. You hold the same verbs as everyone here.' })}
                ${ui.line(null, 'Not this life.', null, { hash: '#/realm', key: 'not-this-life' })}`,
        };
    };
})();

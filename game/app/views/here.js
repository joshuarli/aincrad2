/* views/here.js: the Place, in the open folio. The left leaf holds the banner of the place, who is here (what fits and one button, 'All 34 people') and the day's
   diary; the right leaf is the present: the story line, the one decision as an ask, the ways out and what the place offers as ledger lines, every one visible.
   Also exports small helpers the other core screens use: G.believedDanger, G.vendorName, G.placeKind.

   THE WORKED EXAMPLE of a ported view (game/README.md, 'Folio'): the view returns { title, kind, heading, plate, left, main }; the shell supplies the ribbons,
   the sundial, the footer and, by default, the foot gauges. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data;

    // What the person believes about a ground's danger: the line the client printed when they learned it, or nothing.
    G.believedDanger = (s, id) => {
        const line = s.beliefs.find((b) => b.startsWith(`zone-danger(${D().names[id]} (${id}))`));
        return line ? Number(line.match(/level (\d+)/)[1]) : null;
    };
    const SHOP = { tavern: 'The tavern', grocer: 'Grocer', general: 'General store', potions: 'Potion seller', smith: 'Smith' };
    G.vendorName = (v) => SHOP[v.slug.split('-').pop()] || fmt.cap(v.slug.replace(/-/g, ' '));


    G.placeKind = (p) => (p.inn && p.vendors.length ? (p.id === 0 || p.id === 6 ? 'town' : 'village') : p.id === 3 ? 'wood' : 'field');
    // 'Today · floor 1 · town · danger level 0': the kind line of a place's screens.
    G.placeKicker = (s, p, lead = 'Today') => { const d = G.believedDanger(s, p.id); return `${lead} · floor 1 · ${G.placeKind(p)} · ${d === null ? 'danger not known' : `danger level ${d}`}`; };

    // The one thing that needs the person now: a refusal of what they tried, or a proposal waiting (the ask). A wound is not a block here: it marks the
    // line that mends it.
    function accent(s, route) {
        const failure = G.failureBox(route);
        if (failure) return failure;
        const m = s.messages.find((x) => x.state === 'proposed' && (x.end === null || x.end > s.t));
        if (!m) return '';
        const by = m.end === null ? 'Nothing is held for you if you wait.' : `Answer by ${m.end % 1440 === 0 ? 'midnight' : fmt.clock(m.end)}${fmt.day(m.end) !== fmt.day(s.t) && m.end % 1440 !== 0 ? ` on day ${fmt.day(m.end)}` : ''}. Nothing is lost by refusing, and nothing is held for you if you wait.`;
        const say = m.content.proposal === 'membership' ? html`${ui.person(m.frm)} asks you to join a band.` : html`${G.messageText(m)}.`;
        return ui.sect('Asked of you', ui.fork({ say, sub: by, answers: [
            { label: 'Accept.', act: 'reply', args: { id: m.id, accept: true } },
            { label: 'Refuse.', act: 'reply', args: { id: m.id, accept: false }, primary: false }] }), { key: 'asked' });
    }

    // What the place offers, in the order a person reaches for it. All of them are visible at once, as ledger lines: the button, what it does, its tags.
    function offers(s, p) {
        const hurt = s.injuries.length, mend = hurt ? fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt))) : null;
        const parts = hurt ? [...new Set(s.injuries.map((i) => i.part.replace(/-/g, ' ')))].slice(0, 3).join(', ') : '';
        const needs = hurt ? (p.inn ? 'rest' : 'travel') : null;
        const tavern = p.vendors.find((v) => /tavern$/.test(v.slug));
        const bed = p.inn && (p.beds.find((b) => b.bed === s.policy.lodging) || p.beds[0]);
        const cheapest = (list, key) => Math.min(...list.map((x) => x[key]));
        const woundTip = `\nYour ${parts} ${hurt > 1 ? 'are' : 'is'} hurt: mends by day ${mend}.`;
        const col = (n, unit) => ({ text: `${n} col${unit || ''}`, tone: 'col' });
        const list = [], add = (key, text, chips, o) => list.push(ui.line(null, text, chips, { key: `offer-${key}`, ...o }));
        if (D().hunts[p.id]) add('hunt', 'Hunt', [{ text: '1 h', tone: 'fat' }], { hash: '#/hunt', sub: 'XP, col and materials', tip: `Hunt\nFight what walks here for XP, col and materials.\nDanger ${G.believedDanger(s, p.id) ?? 'not known'}; you are level ${s.level}. Death here is permanent.` });
        if (p.inn) add('rest', 'Rest in a bunk', bed.col ? [col(bed.col)] : ['free'], { hash: '#/rest', cls: needs === 'rest' ? 'needs' : '', sub: `at the inn · a room is ${(p.beds.find((b) => b.bed === 'room') || {}).col ?? '?'} col`, tip: `Rest at the inn\n${p.beds.map((b) => (b.bed === 'rough' ? 'The rough is free' : `A ${b.bed} is ${b.col} col`)).join('\n')}${needs === 'rest' ? woundTip + ' Rest to heal mends it four times faster.' : '\nRest to heal mends wounds faster.'}` });
        if (p.vendors.length) add('shop', 'Buy', [`${new Set(p.vendors.flatMap((v) => v.sells.map((x) => x[0]))).size} wares`], { hash: '#/shop', sub: `at the ${p.vendors.map((v) => G.vendorName(v).toLowerCase().replace(/^the /, '')).join(', ')}`, tip: `Shop\n${p.vendors.map((v) => G.vendorName(v)).join(' · ')}` });
        if (p.pastimes.length) add('relax', 'Relax', [{ text: `from ${cheapest(p.pastimes, 'col')} col`, tone: 'col' }], { hash: '#/tavern', sub: `${p.pastimes.length} pastimes`, tip: `Relax\n${p.pastimes.slice(0, 3).map((x) => `${fmt.cap(x.name.toLowerCase())} · ${x.col} col`).join('\n')}` });
        if (tavern) add('talk', 'Talk', [], { hash: '#/tavern', sub: `at ${G.vendorName(tavern).toLowerCase() === 'the tavern' ? 'the tavern' : G.vendorName(tavern)} · ${tavern.sells.slice(0, 1).map(([n, c]) => `${n} ${c} col`).join('')}`, tip: `The tavern\nTalk and trade rumors with whoever is there.\n${tavern.sells.slice(0, 2).map(([n, c]) => `${n} ${c} col`).join(' · ')}` });
        if (p.stations.length) add('make', 'Make', [{ text: `${cheapest(p.stations, 'fee')} col an hour`, tone: 'col' }], { hash: '#/make', sub: `at one of ${p.stations.length} stations`, tip: `Make something\n${p.stations.slice(0, 4).map((x) => `The ${x.name} · ${x.fee} col an hour`).join('\n')}` });
        add('travel', 'Travel', [`${p.routes.length + (s.loc === 0 ? D().gates.length : 0)} ways`], { hash: '#/travel', sub: 'the map, the ways out and the gates', tip: `Travel\n${p.routes.map((r) => `${D().names[r.to] || 'place ' + r.to} · ${r.minutes} min`).join('\n')}${s.loc === 0 ? '\nNine gates to other floors, barred when last seen.' : ''}${needs === 'travel' ? woundTip + ' Choose a way back to an inn.' : ''}`, cls: needs === 'travel' ? 'needs' : '' });
        add('wait', 'Wait', [{ text: '1 h' }], { act: 'wait', args: { minutes: 60 }, sub: 'let the hour pass', tip: 'Wait\nThe realm moves on; so do the hours of a window.' });
        if (p.inn) add('home', 'Home', [], { hash: '#/home', sub: 'a place of your own', tip: 'Home\nA place of your own.' });
        return list;
    }

    // A way out: the minutes, what you believe of its danger, and what walking there is worth.
    function walks(s, p) {
        return p.routes.map((r) => {
            const been = s.stood.includes(r.to), d = G.believedDanger(s, r.to);
            return ui.line(null, `Walk to ${D().names[r.to] || 'place ' + r.to}, ${fmt.span(r.minutes)}.`,
                been ? [`since day ${fmt.day(s.arrived[r.to] || s.t)}`] : ['a first visit', { text: '+80 XP', tone: 'xp' }],
                { act: 'travel', args: { to: r.to }, key: `walk-${r.to}`, sub: d === null ? 'danger not known' : `danger level ${d}` });
        });
    }

    // Who is here with you: the name (hover card, sheet), level and weapon in muted type. What fits, and one button for the rest.
    function hereWith(s, p) {
        const here = p.people || [];
        if (!here.length) return html`<section class="peoplehere"><div class="lh"><span class="sc">Here with you</span></div><p class="unheard">Nobody is in sight.</p></section>`;
        const weaponName = (x) => String(x.weapon || '').replace("Recruit's Practice ", '').toLowerCase();
        const row = (x) => html`<div class="row"><span>${ui.person(x.id)}</span><span class="detail">${x.age} · ${weaponName(x)}</span></div>`;
        return html`<section class="peoplehere" data-key="here-with"><div class="lh"><span class="sc">Here with you</span></div>${ui.pager(here, { key: 'here-people', noun: 'people', title: `People at ${p.name}`, bodyCls: 'prs', render: row })}</section>`;
    }

    G.views.here = (s, route) => {
        const p = D().places[s.loc];
        const sentence = fmt.first(p.lede);
        return {
            title: p.name,
            kind: G.placeKicker(s, p),
            heading: ui.place(p.id),
            plate: ui.plate({ place: p.id }),
            left: html`${hereWith(s, p)}${ui.diary(s)}`,
            main: html`${ui.story(sentence, { key: 'story' })}${accent(s, route)}
                ${ui.sect('Ways out', walks(s, p), { key: 'ways' })}
                ${ui.sect(`In ${G.placeKind(p) === 'town' ? 'town' : 'the ' + G.placeKind(p)}`, offers(s, p), { key: 'offers' })}`,
        };
    };
})();

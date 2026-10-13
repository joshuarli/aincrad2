/* views/here.js: the Place, in the open folio. The left leaf holds the plate of the place, who is here (eight names and one button, 'All 34 people') and the day's
   diary; the right leaf is the present: the story line, the one decision as a fork, the ways out as walks with their thumbnails, and what the place offers as
   illustrated lines, every one visible. Also exports small helpers the other core screens use: G.believedDanger, G.vendorName, G.placeKind, G.placeFacts.

   THE WORKED EXAMPLE of a ported view (game/README.md, 'Folio'): the view returns { title, kind, heading, tone, plate, left, main }; the shell supplies the ribbons,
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

    G.placeKind = (p) => (p.inn && p.vendors.length ? (p.id === 0 || p.id === 6 ? 'town' : 'village') : p.id === 3 ? 'wood' : 'field');
    // 'Today · floor 1 · town · danger level 0': the kind line of a place's screens.
    G.placeKicker = (s, p, lead = 'Today') => { const d = G.believedDanger(s, p.id); return `${lead} · floor 1 · ${G.placeKind(p)} · ${d === null ? 'danger not known' : `danger level ${d}`}`; };

    // The one thing that needs the person now: a refusal of what they tried, or a proposal waiting (a fork with its wax seal). A wound is not a block here: it marks the
    // line that mends it.
    function accent(s, route) {
        const failure = G.failureBox(route);
        if (failure) return failure;
        const m = s.messages.find((x) => x.state === 'proposed' && (x.end === null || x.end > s.t));
        if (!m) return '';
        const by = m.end === null ? 'Nothing is held for you if you wait.' : `Answer by ${m.end % 1440 === 0 ? 'midnight' : fmt.clock(m.end)}${fmt.day(m.end) !== fmt.day(s.t) && m.end % 1440 !== 0 ? ` on day ${fmt.day(m.end)}` : ''}. Nothing is lost by refusing, and nothing is held for you if you wait.`;
        const say = m.content.proposal === 'membership' ? html`${ui.person(m.frm)} asks you to join a band.` : html`${G.messageText(m)}.`;
        return ui.fork({ say, sub: by, answers: [
            { label: 'Accept.', act: 'reply', args: { id: m.id, accept: true }, tone: 'good', primary: true },
            { label: 'Refuse.', act: 'reply', args: { id: m.id, accept: false }, tone: 'muted' }] });
    }

    // What the place offers, in the order a person reaches for it. All of them are visible at once, as illustrated lines.
    function offers(s, p) {
        const hurt = s.injuries.length, mend = hurt ? fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt))) : null;
        const parts = hurt ? [...new Set(s.injuries.map((i) => i.part.replace(/-/g, ' ')))].slice(0, 3).join(', ') : '';
        const needs = hurt ? (p.inn ? 'rest' : 'travel') : null;
        const tavern = p.vendors.find((v) => /tavern$/.test(v.slug));
        const bed = p.inn && (p.beds.find((b) => b.bed === s.policy.lodging) || p.beds[0]);
        const cheapest = (list, key) => Math.min(...list.map((x) => x[key]));
        const woundTip = `\nYour ${parts} ${hurt > 1 ? 'are' : 'is'} hurt: mends by day ${mend}.`;
        const col = (n, unit) => ({ text: `${n} col${unit || ''}`, tone: 'col' });
        const list = [], add = (key, icon, text, chips, o) => list.push(ui.line(icon, text, chips, { ico: '36px', chipIn: 'name', key: `offer-${key}`, ...o }));
        if (D().hunts[p.id]) add('hunt', 'hunt', 'Hunt', [{ text: '1 h', tone: 'fat' }], { ic: 'var(--c-creature)', hash: '#/hunt', sub: 'XP, col and materials', tip: `Hunt\nFight what walks here for XP, col and materials.\nDanger ${G.believedDanger(s, p.id) ?? 'not known'}; you are level ${s.level}. Death here is permanent.` });
        if (p.inn) add('rest', 'bed', 'Rest in a bunk', bed.col ? [col(bed.col)] : ['free'], { ic: 'var(--c-place)', hash: '#/rest', cls: needs === 'rest' ? 'needs' : '', sub: `at the inn · a room is ${(p.beds.find((b) => b.bed === 'room') || {}).col ?? '?'} col`, tip: `Rest at the inn\n${p.beds.map((b) => (b.bed === 'rough' ? 'The rough is free' : `A ${b.bed} is ${b.col} col`)).join('\n')}${needs === 'rest' ? woundTip + ' Rest to heal mends it four times faster.' : '\nRest to heal mends wounds faster.'}` });
        if (p.vendors.length) add('shop', ui.icon('herbal-draught'), 'Buy', [`${new Set(p.vendors.flatMap((v) => v.sells.map((x) => x[0]))).size} wares`], { ic: 'var(--rarity-common)', hash: '#/shop', sub: `at the ${p.vendors.map((v) => G.vendorName(v).toLowerCase().replace(/^the /, '')).join(', ')}`, tip: `Shop\n${p.vendors.map((v) => G.vendorName(v)).join(' · ')}` });
        if (p.pastimes.length) add('relax', 'dice', 'Relax', [{ text: `from ${cheapest(p.pastimes, 'col')} col`, tone: 'col' }], { ic: 'var(--stress)', hash: '#/tavern', sub: `${p.pastimes.length} pastimes`, tip: `Relax\n${p.pastimes.slice(0, 3).map((x) => `${fmt.cap(x.name.toLowerCase())} · ${x.col} col`).join('\n')}` });
        if (tavern) add('talk', 'relax', 'Talk', [], { ic: 'var(--c-player)', hash: '#/tavern', sub: `at ${G.vendorName(tavern).toLowerCase() === 'the tavern' ? 'the tavern' : G.vendorName(tavern)} · ${tavern.sells.slice(0, 1).map(([n, c]) => `${n} ${c} col`).join('')}`, tip: `The tavern\nTalk and trade rumors with whoever is there.\n${tavern.sells.slice(0, 2).map(([n, c]) => `${n} ${c} col`).join(' · ')}` });
        if (p.stations.length) add('make', 'make', 'Make', [{ text: `${cheapest(p.stations, 'fee')} col an hour`, tone: 'col' }], { ic: 'var(--fatigue)', hash: '#/make', sub: `at one of ${p.stations.length} stations`, tip: `Make something\n${p.stations.slice(0, 4).map((x) => `The ${x.name} · ${x.fee} col an hour`).join('\n')}` });
        add('travel', 'map', 'Travel', [`${p.routes.length + (s.loc === 0 ? D().gates.length : 0)} ways`], { ic: 'var(--c-place)', hash: '#/travel', sub: 'the map, the ways out and the gates', tip: `Travel\n${p.routes.map((r) => `${D().names[r.to] || 'place ' + r.to} · ${r.minutes} min`).join('\n')}${s.loc === 0 ? '\nNine gates to other floors, barred when last seen.' : ''}${needs === 'travel' ? woundTip + ' Choose a way back to an inn.' : ''}`, cls: needs === 'travel' ? 'needs' : '' });
        add('wait', 'wait', 'Wait', [{ text: '1 h' }], { ic: 'var(--muted)', act: 'wait', args: { minutes: 60 }, sub: 'let the hour pass', tip: 'Wait\nThe realm moves on; so do the hours of a window.' });
        if (p.inn) add('home', 'home', 'Home', [], { ic: 'var(--accent)', hash: '#/home', sub: 'a place of your own', tip: 'Home\nA place of your own.' });
        return list;
    }

    // A way out: a landscape thumbnail of where it leads, the minutes, what you believe of its danger, and what walking there is worth.
    function walks(s, p) {
        return p.routes.map((r) => {
            const been = s.stood.includes(r.to), d = G.believedDanger(s, r.to);
            return ui.line(ui.scene(ui.placeTone(r.to), { key: `th-${r.to}` }), `Walk to ${D().names[r.to] || 'place ' + r.to}, ${fmt.span(r.minutes)}.`,
                been ? [`since day ${fmt.day(s.arrived[r.to] || s.t)}`] : ['a first visit', { text: '+80 XP', tone: 'xp' }],
                { thumb: true, act: 'travel', args: { to: r.to }, key: `walk-${r.to}`, sub: d === null ? 'danger not known' : `danger level ${d}` });
        });
    }

    // Who is here with you: a weapon's picture, the name (hover card, sheet), level and weapon. What fits, and one button for the rest.
    function hereWith(s, p) {
        const here = p.people || [];
        if (!here.length) return html`<section class="peoplehere"><div class="lh"><span class="sc">Here with you</span></div><p class="unheard">Nobody is in sight.</p></section>`;
        const weaponName = (x) => String(x.weapon || '').replace("Recruit's Practice ", '').toLowerCase();
        const row = (x) => html`<div class="pr">${D().items[x.weapon] ? ui.icon(D().items[x.weapon].icon) : ''}${ui.person(x.id)}<span class="muted">${x.age} · ${weaponName(x)}</span></div>`;
        return html`<section class="peoplehere" data-key="here-with"><div class="lh"><span class="sc">Here with you · ${here.length}</span></div>${ui.pager(here, { key: 'here-people', noun: 'people', title: `People at ${p.name}`, bodyCls: 'prs', render: row })}</section>`;
    }

    G.views.here = (s, route) => {
        const p = D().places[s.loc];
        const sentence = fmt.first(p.lede);
        const lines = offers(s, p), rows = Math.ceil(lines.length / 2);
        return {
            title: p.name,
            kind: G.placeKicker(s, p),
            heading: ui.place(p.id),
            plate: ui.plate({ place: p.id, ph: 220, phc: 120 }),
            left: html`${hereWith(s, p)}${ui.diary(s)}`,
            main: html`${ui.story(sentence, { sm: true, key: 'story' })}${accent(s, route)}
                <div class="sect" data-key="ways" style="margin-top:6px"><div class="grid2 walks">${walks(s, p)}</div></div>
                ${ui.sect(`In ${G.placeKind(p) === 'town' ? 'town' : 'the ' + G.placeKind(p)}`, html`<div class="grid2 flowcols" style="--rows:${rows}">${lines}</div>`, { key: 'offers' })}`,
        };
    };
})();

/* views/here.js: the Place (01-here.html): where you stand, the one thing that needs you, the verbs, and in the right column who is
   here, what the town offers and the map. Also exports small helpers the other core screens use: G.believedDanger, G.vendorName. */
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
    const lowest = (v) => v.sells.slice(0, 2).map(([n, p]) => `${n} ${p}`).join(' · ');
    const kindOf = (p) => (p.inn && p.vendors.length ? (p.id === 0 || p.id === 6 ? 'town' : 'village') : p.id === 3 ? 'wood' : 'field');

    function accent(s, route) {
        const failure = G.failureBox(route);
        if (failure) return failure;
        const m = s.messages.find((x) => x.state === 'proposed' && (x.end === null || x.end > s.t));
        if (m) {
            const by = m.end === null ? 'Nothing is held for you if you wait.' : `Answer by ${m.end % 1440 === 0 ? 'midnight' : fmt.clock(m.end)}${fmt.day(m.end) !== fmt.day(s.t) && m.end % 1440 !== 0 ? ` on day ${fmt.day(m.end)}` : ''}. Nothing is lost by refusing, and nothing is held for you if you wait.`;
            const friend = (D().friends || []).some((f) => f.id === m.frm);
            const say = m.content.proposal === 'membership' ? html`${ui.person(m.frm)}${friend ? ', a friend,' : ''} asks you to join a band.` : html`${G.messageText(m)}.`;
            return ui.now(say, by, html`${ui.primary('reply', { id: m.id, accept: true }, 'Accept')}${ui.btn('reply', { id: m.id, accept: false }, 'Refuse')}${ui.link('#/messages', 'All messages', { btn: true })}`);
        }
        if (s.injuries.length) {
            const mend = Math.max(...s.injuries.map((i) => i.mendsAt));
            const parts = [...new Set(s.injuries.map((i) => i.part.replace(/-/g, ' ')))];
            const inn = D().places[s.loc].inn;
            return ui.now(html`Your ${parts.slice(0, 3).join(', ')} ${parts.length > 1 ? 'are' : 'is'} hurt. ${parts.length > 3 ? `And ${parts.length - 3} more. ` : ''}It mends by day ${fmt.day(mend)}.`,
                `${D().places[s.loc].care ? 'The town’s healer sees to a wound; ' : ''}rest mends it as the clock does, and rest to heal mends it four times faster.`,
                inn ? html`${ui.link('#/rest', 'Rest at the inn', { btn: true })}` : html`${ui.link('#/travel', 'Choose a way back', { btn: true })}`);
        }
        return '';
    }

    function verbs(s, p) {
        const ways = p.routes.map((r) => html`${ui.place(r.to)} ${r.minutes} minutes`);
        const tavern = p.vendors.find((v) => /tavern$/.test(v.slug));
        const rows = [];
        rows.push(html`<div class="row"><div><div class="what">Travel</div><div class="cost">${ways.map((w, i) => html`${i ? ' · ' : ''}${w}`)}</div></div>${ui.link('#/travel', 'Choose a way', { btn: true, go: true })}</div>`);
        if (D().hunts[p.id]) rows.push(html`<div class="row"><div><div class="what">Hunt</div><div class="cost">Fight what walks here for XP, col and materials. Danger ${G.believedDanger(s, p.id) ?? 'not known'}; you are level ${s.level}. Death here is permanent.</div></div>${ui.link('#/hunt', 'Hunt an hour', { btn: true, go: true })}</div>`);
        if (p.inn) {
            rows.push(html`<div class="row"><div><div class="what">Rest at the inn</div><div class="cost">${p.beds.map((b, i) => html`${i ? '; ' : ''}${b.bed === 'rough' ? 'the rough is free' : `a ${b.bed} is ${b.col} col`}`)}. Rest to heal mends wounds faster.</div></div>${ui.link('#/rest', 'Rest', { btn: true, go: true })}</div>`);
        }
        if (tavern) rows.push(html`<div class="row"><div><div class="what">Hang out at the tavern</div><div class="cost">Talk and trade rumors with whoever is there. ${tavern.sells.slice(0, 2).map(([n, c]) => `${n} ${c}`).join(' · ')}</div></div>${ui.link('#/tavern', 'Sit down', { btn: true, go: true })}</div>`);
        if (p.stations.length) rows.push(html`<div class="row"><div><div class="what">Make something</div><div class="cost">${p.stations.slice(0, 4).map((x) => `the ${x.name} ${x.fee} col an hour`).join(', ')}</div></div>${ui.link('#/make', 'Go to a station', { btn: true, go: true })}</div>`);
        if (p.pastimes.length) rows.push(html`<div class="row"><div><div class="what">Relax</div><div class="cost">${p.pastimes.slice(0, 3).map((x) => `${x.name.toLowerCase()} ${x.col}`).join(' · ')}</div></div>${ui.link('#/tavern', 'Choose', { btn: true, go: true })}</div>`);
        if (D().world && D().world.explore[p.id]) rows.push(html`<div class="row"><div><div class="what">Explore</div><div class="cost">Search nearby routes and hidden places, facing fewer encounters. Two hours.</div></div>${ui.link('#/explore', 'Explore', { btn: true, go: true })}</div>`);
        rows.push(html`<div class="row"><div><div class="what">Wait</div><div class="cost">Let an hour go by. The realm moves on; so do the hours of a window.</div></div>${ui.btn('wait', { minutes: 60 }, 'Wait an hour', { go: true })}</div>`);
        return rows;
    }

    G.views.here = (s, route) => {
        const p = D().places[s.loc];
        const danger = G.believedDanger(s, s.loc);
        const here = (p.people || []);
        const levelOnes = here.filter((x) => x.level === 1).length;
        const shown = here.slice(0, 6);
        const friendIds = new Set((D().friends || []).map((f) => f.id));
        const bunk = p.beds.find((b) => b.bed === 'bunk');
        const unbuilt = (id) => G.stubs[id] && G.views[id] === G.stubs[id].view;
        return {
            title: p.name,
            main: html`${ui.when(s)}
                <div class="kind" style="margin-top:var(--s3)">Floor 1 · ${kindOf(p)}</div>
                <h1 class="display" style="margin-top:var(--s2)">${p.name}</h1>
                <p class="lede">${p.lede}</p>
                ${accent(s, route)}
                ${ui.facts([['Danger', danger === null ? 'not known' : `level ${danger}`, ''], ['People here', String(here.length)], ['A bunk', bunk ? `${bunk.col} col` : 'no inn'], ['Ways out', String(p.routes.length + (s.loc === 0 ? D().gates.length : 0))]])}
                <section class="section verbs"><h2>What will you do?</h2>${verbs(s, p)}</section>
                ${p.waters.length || p.landmarks.length ? html`<section class="section"><h2>About the ground</h2>${p.waters.map((w) => ui.row(html`Water: ${w.replace(/ \(\d+\)/, '')}`, 'fishing, not built yet'))}${p.landmarks.map((l) => ui.row(html`Landmark: ${l.replace(/-/g, ' ')}`, 'the Monument of Life names the fallen'))}</section>` : ''}`,
            right: html`<section class="section"><h2>Here with you <span class="aside">${here.length} in sight</span></h2>
                    ${shown.map((x) => html`<div class="row"><span>${ui.ref('player', x.name, { tier: 0, tip: `${x.name}\nLevel ${x.level} · ${x.gender} · age ${x.age}\nCarries ${x.weapon}`, href: '#/people' })}${friendIds.has(x.id) ? html` <span class="detail">friend</span>` : ''}</span><span class="detail">${x.weapon.replace("Recruit's Practice ", '')}</span></div>`)}
                    ${here.length > shown.length ? html`<a class="more" href="#/people">and ${here.length - shown.length} more${levelOnes === here.length ? ', all level 1' : ''}</a>` : ''}
                    ${p.atLeisure.length ? html`<p class="detail" style="margin-top:var(--s2)">At leisure: ${p.atLeisure.map((x) => x.replace(/ \(\d+\)/g, '').toLowerCase().replace(/^(\w)/, (c) => c.toUpperCase())).join(' · ')}</p>` : ''}${here.length === 0 ? html`<p class="unheard">Nobody is in sight.</p>` : ''}</section>
                <section class="section"><h2>${p.inn || p.vendors.length ? (kindOf(p) === 'town' ? 'The town offers' : `${p.name} offers`) : 'What the ground offers'}</h2>
                    ${p.vendors.map((v) => ui.stack(G.vendorName(v), `${v.sells.length} things`, lowest(v)))}
                    ${p.care ? ui.stack('The healer', '10 col a visit', 'stops a bleed for 10 more; ends an infection for 60, 200 or 500') : ''}
                    ${p.stations.length ? html`<div class="row"><span>Stations <span class="detail">${p.stations.length}</span></span><span class="detail">from ${Math.min(...p.stations.map((x) => x.fee))} col an hour</span></div>` : ''}
                    ${p.quests.length ? html`<div class="row"><span>Quests <span class="detail">${p.quests.length}</span></span><span class="detail">${p.quests[0].replace(/:.*/, '')}</span></div>` : ''}
                    ${p.stations.length === 0 && p.vendors.length === 0 && !p.quests.length ? html`<p class="unheard">Nothing is sold here.</p>` : ''}
                    ${p.vendors.length ? html`<a class="more" href="#/shop">${unbuilt('shop') ? 'The shops (not built yet)' : 'The shops'}</a>` : ''}</section>
                ${ui.minimap(s)}`,
        };
    };
})();

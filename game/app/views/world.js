/* views/world.js: the world screens. Assigned after stubs.js and journal.js, so each replaces its stub or the earlier view (contract: router.js).

   Screens:  map (02-map)  explore (06-explore)  realm (42-the-realm)  death (12-death)  end (13-run-end)  journal (35-journal)
             away (41-while-you-were-away)  waiting (43-waiting)  history (the page the dead may open)
   Acts:     explore {}   and the standing policy's act is wrapped so that an unanswered clock ends on the digest (see "away")
   State:    one slice, s.world = { explored: {place: n}, last: {...}, away: {...} | null, ended: {why, t} | null }, made by the acts that write it.
             A view only reads it (W(s)); the acts are the only writers.
   Subjective only: a number is shown only once this person has met it (their own explores, the danger they were told). The public record of a death
   is shown only after the person's own end, and as another life's record, never as something they knew. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data, WD = () => G.data.world;
    const W = (s) => s.world || { explored: {}, last: null, away: null, ended: null };
    const ws = (s) => (s.world = s.world || { explored: {}, last: null, away: null, ended: null });
    const ME = () => D().me.name;
    const placeName = (id) => (D().places[id] ? D().places[id].name : D().names[id] || `place ${id}`);
    const placeId = (name) => Number(Object.keys(D().names).find((k) => D().names[k] === name));
    const foeKind = (name) => Object.keys(D().foes).find((k) => D().foes[k].name === name);
    const list = (xs) => xs.map((x, i) => html`${i ? (i === xs.length - 1 ? ' and ' : ', ') : ''}${x}`);
    const plural = (n, one, many) => `${fmt.num(n)} ${n === 1 ? one : many || one + 's'}`;
    G.navFor = Object.assign(G.navFor || {}, { explore: 'map', waiting: 'here', away: 'here', history: 'realm', end: 'realm' });

    // What this person believes of a ground: only lines they hold (danger, what it gives, a view).
    const beliefsOf = (s, id) => {
        const tag = `(${D().names[id]} (${id})`;
        const mats = s.beliefs.filter((b) => b.startsWith(`zone-material${tag}`)).map((b) => b.match(/, (.+)\) is (\d+)/)).filter(Boolean).map((m) => m[1]);
        return { danger: G.believedDanger(s, id), mats, vista: s.beliefs.some((b) => b.startsWith(`vista${tag}`)), venom: s.beliefs.some((b) => b.startsWith(`zone-venom${tag}`)) };
    };
    const pips = (n, max = 5) => html`<span class="pips" data-tip="${n === null ? 'Danger not known' : `Danger level ${n}`}">${Array.from({ length: max }, (_, i) => html`<i class="${n !== null && i < n ? 'on' : ''}"></i>`)}</span>`;
    const dangerWords = (n) => (n === null ? 'danger not known' : `danger ${n}`);
    const head = (s, kind, title, lede) => html`${ui.when(s)}<div class="kind" style="margin-top:var(--s3)">${kind}</div><h1 class="display" style="margin-top:var(--s2)">${title}</h1>${lede ? html`<p class="lede">${lede}</p>` : ''}`;

    // ---- the map (02-map.html) ------------------------------------------------------------------------------------------------
    G.views.map = (s, route) => {
        const g = ui.mapGraph(s), here = D().places[s.loc];
        const gates = s.stood.includes(0) ? D().gates : [];
        const unseen = [...g.shown].filter((id) => !g.stood.has(id));
        const ways = [];
        [...g.stood].sort((a, b) => (b === s.loc) - (a === s.loc) || a - b).forEach((id) => D().places[id].routes.forEach((r) => ways.push({ from: id, to: r.to, minutes: r.minutes })));
        const ground = (id) => {
            const b = beliefsOf(s, id), stood = g.stood.has(id);
            const bits = [b.mats.length ? html`gives ${list(b.mats.slice(0, 3).map((m) => ui.item(m, { noIcon: true })))}` : null, b.vista ? 'a view found' : null, b.venom ? 'venom here' : null].filter(Boolean);
            return ui.stack(html`${ui.place(id)}${id === s.loc ? html` <span class="detail">here</span>` : ''}`, html`${pips(b.danger)}`, stood ? (bits.length ? bits.map((x, i) => html`${i ? ' · ' : ''}${x}`) : html`${dangerWords(b.danger)}; nothing yet of what it gives`) : 'a way leads there; you have not been');
        };
        const known = ways.length + gates.length;
        return {
            title: 'The map',
            main: html`${head(s, 'Floor 1 · what you know of it', 'The map',
                html`You have stood in ${plural(g.stood.size, 'place')} and know ${plural(known, 'way')}. The rest of the floor is not drawn, because you have not seen it.`)}
                ${G.failureBox(route)}
                <div class="figure map">${ui.mapSvg(s, { big: true })}
                    <div class="caption"><div class="w-keys"><span class="w-key"><i class="stood"></i> stood in</span><span class="w-key"><i class="unseen"></i> a way leads there, not been</span><span class="w-key"><i class="here"></i> you are here</span><span class="w-key"><i class="gate"></i> barred when last seen</span></div>Click a place you can walk to from here. No fee is asked on any way you know.</div></div>
                <section class="section"><h2>Ways you know <span class="aside">${known}</span></h2>
                    <div class="w-ways">${ways.map((w) => {
                        const near = w.from === s.loc, b = beliefsOf(s, w.to), seen = g.stood.has(w.to), has = !!D().places[w.to];
                        return html`<div class="w-way${near ? ' near' : ''}"><span class="w-from">${ui.place(w.from)}</span><span class="w-arrow" aria-hidden="true">to</span><span>${ui.place(w.to)} ${seen ? '' : html`<span class="detail">not been</span>`}</span>
                            <span class="w-min">${w.minutes} min</span><span class="w-danger">${pips(b.danger)}<span class="detail">${dangerWords(b.danger)}</span></span>
                            <span class="w-go">${near ? ui.btn('travel', { to: w.to }, 'Walk', { off: !has, tip: has ? undefined : 'A way you know, but the prototype has not captured what stands there.' }) : ''}</span></div>`;
                    })}
                    ${gates.length ? html`<div class="w-way barred"><span class="w-from">${ui.place(0)}</span><span class="w-arrow" aria-hidden="true">to</span><span>${plural(gates.length, 'gate')} to other floors</span><span class="w-min">0 min</span><span class="w-danger"><span class="detail">barred when last seen</span></span><span class="w-go"></span></div>
                        <p class="detail" style="margin-top:var(--s2)">${gates.map((x, i) => html`${i ? ' ' : ''}${ui.btn('travel', { to: x.id }, x.name, { cls: 'chip-btn', tip: `${x.name}\nA gate from the town. Trying it shows the refusal; nothing is spent.` })}`)}</p>` : ''}
                    </div></section>
                <section class="section"><h2>What you do not know</h2><div class="unknowns">
                    <div class="unk">What lies off the ways you know. Nothing is drawn there, and nothing is guessed.</div>
                    <div class="unk">The danger of ${unseen.length ? list(unseen.slice(0, 3).map((id) => ui.place(id))) : 'any place you have not seen'}${unseen.length > 3 ? ` and ${unseen.length - 3} more` : ''}: nobody has told you and you have not seen it.</div>
                    <div class="unk">Whether a way is hidden near ${ui.place(s.loc)}. ${ui.link('#/explore', 'Explore to look')}</div></div></section>`,
            right: html`<section class="section"><h2>Places <span class="aside">${g.shown.size}</span></h2>${[...g.shown].filter((id) => D().names[id]).map(ground)}</section>
                <section class="section"><h2>Look further</h2>
                    ${ui.row(html`<span class="what">Explore</span><br><span class="detail">Search nearby routes and hidden places, facing fewer encounters. Two hours.</span>`, ui.link('#/explore', 'Explore', { btn: true }))}
                    ${ui.row(html`<span class="what">Choose a way</span><br><span class="detail">From ${here.name}: ${here.routes.map((r) => `${placeName(r.to)} ${r.minutes} min`).join(' · ')}</span>`, ui.link('#/travel', 'Ways', { btn: true }))}</section>`,
        };
    };

    // ---- explore (06-explore.html) ---------------------------------------------------------------------------------------------
    // The captured explores of a ground are a short table; after it the ground pays what its last rows paid (as hunts do).
    const exploreRow = (rows, n) => rows[n < rows.length ? n : rows.length - 3 + ((n - rows.length) % 3)];
    G.defineAct('explore', (s, args, api) => {
        const here = D().places[s.loc], rows = WD().explore[s.loc];
        if (!rows) throw api.fail('not-allowed-here', here.inn || here.vendors.length ? `There is nothing to search in ${here.name}.` : `The prototype has not captured exploring ${here.name}.`, 'Nothing was spent. Explore is for open ground outside the town.');
        const w = ws(s), n = w.explored[s.loc] || 0, row = exploreRow(rows, n), end = s.t + row.minutes;
        w.explored[s.loc] = n + 1;
        const before = { hp: s.hp, xp: s.xp, level: s.level, col: s.col, fatigue: s.fatigue };
        const ups = api.gainXp(row.xp);
        s.hp = ups.length ? s.hpMax : s.hp;
        s.hp = Math.max(0, s.hp - row.dmg);
        s.col += row.col; row.loot.forEach(([item, qty]) => api.give(item, qty));
        s.fatigue = Math.min(1000, s.fatigue + row.fat); s.weaponWear = Math.max(0, s.weaponWear - row.wear);
        row.foes.forEach((k) => { if (!s.met.includes(k)) s.met.push(k); });
        api.learn(row.learned);
        const hurt = row.inj.map(([part, severity, wound, rel]) => ({ part, severity, wound, mendsAt: end + rel }));
        hurt.forEach((i) => { if (!s.injuries.some((x) => x.part === i.part && x.wound === i.wound)) s.injuries.push(i); });
        const place = placeName(s.loc);
        // The journal lines are the pack's own, in the order the run wrote them.
        row.foes.forEach((k) => { s.journal.push({ t: end, text: `${ME()} fought at ${place}.` }); s.journal.push({ t: end, text: `${ME()} brought down ${D().foes[k].name} in a hunt at ${place}.` }); });
        if (row.vista) s.journal.push({ t: end, text: `${ME()} found ${row.vista} at ${place}.` });
        s.journal.push({ t: end, text: `${ME()} pushed into unmapped ground at ${place}.` });
        w.log = (w.log || []).concat([{ loc: s.loc, from: s.t, col: row.col, xp: row.xp, dmg: row.dmg }]);
        w.last = { loc: s.loc, n, from: s.t, minutes: row.minutes, won: row.won, foes: row.foes, dmg: row.dmg, col: row.col, xp: row.xp, loot: row.loot, vista: row.vista, wounds: hurt.map((i) => i.part), learned: row.learned.length, levelUp: ups.length ? ups[ups.length - 1] : null, hp: [before.hp, s.hp], fatigue: [before.fatigue, s.fatigue] };
        s.result = null;
        if (s.hp <= 0) { api.die('what it met while exploring'); return { minutes: row.minutes, route: '#/death' }; }
        return { minutes: row.minutes, route: '#/explore', kind: 'explore', feed: `Explored ${place} for two hours: ${plural(row.won, 'fight')} won, +${row.col} col${row.xp ? `, +${row.xp} XP` : ''}${row.dmg ? `, ${row.dmg} damage` : ''}${row.vista ? `, found ${row.vista}` : ''}${ups.length ? `. Level ${ups[ups.length - 1]}` : ''}.` };
    });

    G.views.explore = (s, route) => {
        const p = D().places[s.loc], rows = WD().explore[s.loc], w = W(s), mine = w.last && w.last.loc === s.loc ? w.last : null;
        const b = beliefsOf(s, s.loc), n = w.explored[s.loc] || 0;
        const ways = p.routes.length + (s.loc === 0 ? D().gates.length : 0);
        if (!rows) {
            return { title: 'Explore', main: html`${head(s, `Floor 1 · ${p.name}`, 'Explore')}${G.failureBox(route)}${ui.now(`There is nothing to search in ${p.name}.`, p.inn ? 'Explore is for open ground outside the town; here the realm answers not-allowed-here and spends nothing.' : 'The prototype has not captured exploring here.', ui.link('#/travel', 'Choose a way', { btn: true }))}`, right: ui.minimap(s) };
        }
        const maxDmg = Math.max(s.hpMax, 1);
        return {
            title: `Explore ${p.name}`,
            main: html`${head(s, `Floor 1 · ${p.name}`, html`Explore ${ui.place(s.loc)}`)}
                ${G.failureBox(route)}
                ${ui.now('Will you go looking for hidden ways?',
                    html`Search nearby routes and hidden places, facing fewer encounters. It takes two hours and takes no parameters; the encounters it brings are fought for you, as your habit fights. You are at ${s.hp} of ${s.hpMax} health and ${s.fatigue} of 1,000 fatigue. Death here is permanent.`,
                    html`${ui.primary('explore', {}, 'Explore for two hours')}${ui.link('#/map', 'Not now', { btn: true })}`)}
                ${ui.facts([['Danger', b.danger === null ? 'not known' : `level ${b.danger}`], ['Takes', 'two hours'], ['Ways out known', String(ways)], ['Explored here', n ? plural(n, 'time') : 'never']])}
                <div class="cols" style="margin-top:var(--s4)">
                    <section class="section"><h2>What you know</h2>
                        ${ui.row(html`Danger <span class="detail">${b.danger === null ? 'not seen' : 'seen, certain'}</span>`, html`<span class="value">${b.danger === null ? 'not known' : `level ${b.danger}`}</span>`)}
                        ${ui.row('Ways out', `${ways}, all known`)}${ui.row('Places stood in', String(s.stood.length))}
                        ${b.mats.length ? ui.stack('This ground gives', '', list(b.mats.map((m) => ui.item(m)))) : html`<p class="unheard">Nothing yet of what this ground gives.</p>`}
                        ${b.vista ? ui.row('A view', 'found; a walk to it is now a pastime here') : ''}</section>
                    <section class="section"><h2>What you do not know</h2><div class="unknowns">
                        <div class="unk">Whether a hidden way is here. Nothing is promised, and in the runs this was read from none was found.</div>
                        <div class="unk">What it will cost in wounds. ${n ? 'Your own explores are below.' : 'You have not explored, so there is no account of it.'}</div>
                        <div class="unk">What it will find: a view, materials, col, or nothing.</div></div></section>
                </div>
                ${mine ? html`<section class="section"><h2>What it did the last time</h2>
                    <div class="w-took">
                        <div class="w-tile"><span class="k">Fights won</span><span class="v">${[...new Set(mine.foes)].map((k) => html`<span class="w-foe">${ui.foe(k)}${mine.foes.filter((x) => x === k).length > 1 ? html` <b>×${mine.foes.filter((x) => x === k).length}</b>` : ''}</span>`)}</span></div>
                        <div class="w-tile"><span class="k">Purse</span><span class="v">${ui.col(mine.col)}</span></div>
                        <div class="w-tile"><span class="k">Experience</span><span class="v xp">${mine.xp ? `+${fmt.n(mine.xp)}` : 'none'}</span></div>
                        <div class="w-tile"><span class="k">Damage</span><span class="v ${mine.dmg ? 'bad' : ''}">${mine.dmg ? fmt.n(mine.dmg) : 'none'}</span></div></div>
                    <div class="w-loot">${mine.loot.length ? mine.loot.map(([it, q]) => html`<span class="w-lt">${ui.item(it)} <b>×${q}</b></span>`) : html`<span class="detail">No loot.</span>`}${mine.vista ? html`<span class="w-lt">${ui.place(s.loc, { tip: `${mine.vista}\nA view found at ${p.name}.` })} <b>found ${mine.vista}</b></span>` : ''}</div>
                    <p class="detail" style="margin-top:var(--s2)">${fmt.stamp(mine.from)} to ${fmt.clock(mine.from + mine.minutes)}.${mine.wounds.length ? ` It left you hurt: ${[...new Set(mine.wounds.map((x) => x.replace(/-/g, ' ')))].join(', ')}.` : ' It left no wound.'}${mine.levelUp ? ` Level ${mine.levelUp}.` : ''} ${mine.learned ? `You learned ${plural(mine.learned, 'thing')} of this ground (see ` : ''}${mine.learned ? html`${ui.link('#/knowledge', 'What you know')})` : ''}</p></section>` : ''}`,
            right: html`<section class="section"><h2>Health, if it goes as last time</h2>${mine ? html`<figure class="figure fat"><svg viewBox="0 0 300 70" role="img" aria-label="Health before and after the last explore">
                    <rect class="track" x="0" y="14" width="300" height="14" rx="3"/><rect class="hp" x="0" y="14" width="${300 * Math.min(1, s.hp / maxDmg)}" height="14" rx="3"/>
                    <rect class="loss" x="${300 * Math.min(1, s.hp / maxDmg) - Math.min(300 * mine.dmg / maxDmg, 300 * Math.min(1, s.hp / maxDmg))}" y="14" width="${Math.min(300 * mine.dmg / maxDmg, 300 * Math.min(1, s.hp / maxDmg))}" height="14" rx="3"/>
                    <text x="0" y="48">${s.hp} now</text><text x="300" y="48" text-anchor="end">${Math.max(0, s.hp - mine.dmg)} after another like it</text><text x="0" y="64">of ${s.hpMax}</text></svg></figure>` : html`<p class="unheard">You have not explored here, so you cannot say what it takes from you.</p>`}</section>
                ${s.injuries.length ? html`<section class="section"><h2>Where it hurts</h2>${ui.body(s.injuries)}</section>` : ''}
                <section class="section"><h2>Your explores here</h2>${n ? html`${(w.log || []).filter((x) => x.loc === s.loc).map((x, i) => ui.row(`${i + 1}. ${fmt.stamp(x.from)}`, html`${x.col} col${x.xp ? `, +${x.xp} XP` : ''}${x.dmg ? `, ${x.dmg} damage` : ''}`))}` : html`<p class="unheard">None yet.</p>`}</section>
                ${ui.minimap(s)}`,
        };
    };
    // ---- the realm, as this person may know it (42-the-realm.html) ------------------------------------------------------------
    G.views.realm = (s) => {
        const raids = s.beliefs.filter((b) => b.startsWith('raid-meeting')).length, fallen = s.beliefs.filter((b) => b.startsWith('boss-fallen')).length;
        const g = ui.mapGraph(s), gates = s.stood.includes(0) ? D().gates : [];
        const monument = s.stood.includes(0) || s.loc === 0;
        return {
            title: 'The realm',
            main: html`${ui.when(s)}<div class="kind" style="margin-top:var(--s3)">The realm</div>
                <h1 class="display" style="margin-top:var(--s2)">Aincrad, as you know it</h1>
                <p class="lede">Only what you have seen or been told is written here. What nobody has told you is left blank, not guessed.</p>
                <div class="figs"><span><span class="k">Day</span><span class="v">${fmt.day(s.t)}</span></span><span><span class="k">Floors walked</span><span class="v">1</span></span>
                    <span><span class="k">Bosses fallen, heard</span><span class="v">${fallen}</span></span><span><span class="k">People you knew, fallen</span><span class="v">0</span></span></div>
                <div class="cols" style="margin-top:var(--s4)">
                    <section class="section" style="margin-top:0"><h2>The boss still to fall</h2>
                        ${raids ? ui.row('Raid calls you have heard', html`<span class="value">${raids}</span>`) : html`<p class="unheard">You have heard of no boss and no raid. The realm may have one; nobody has told you.</p>`}
                        <p class="unheard" style="margin-top:var(--s3)">You have heard no word of how any of them ended.</p></section>
                    <section class="section" style="margin-top:0"><h2>People you knew</h2>
                        ${(D().friends || []).map((f) => ui.row(ui.person(f.id), `${f.tie}; last seen at ${placeName(0)}, day 0`))}
                        <p class="unheard" style="margin-top:var(--s3)">${monument ? 'The Monument of Life in the Town of Beginnings names every fall, of those you know. You have heard of none.' : 'You have not stood by the Monument of Life.'}</p></section>
                </div>
                <section class="section"><h2>Floors</h2>
                    ${ui.row(html`Floor 1 <span class="detail">${plural(g.stood.size, 'place')} walked</span>`, html`<span class="detail">${[...g.stood].map((id) => placeName(id)).join(' · ')}</span>`)}
                    ${ui.row(html`<span class="muted">Floors above</span>`, gates.length ? `you know no way up; ${plural(gates.length, 'gate')} stand barred` : 'you know no way up')}
                    ${gates.length ? html`<p class="detail" style="margin-top:var(--s2)">${gates.map((x, i) => html`${i ? ' · ' : ''}${ui.place(x.id)}`)}</p>` : ''}
                    <p class="unheard" style="margin-top:var(--s3)">The only way out is to clear all one hundred floors.</p></section>
                <section class="section"><h2>The whole record</h2>
                    ${s.dead ? ui.row('The history page keeps every day of the realm, and everyone who fell. It tells what you could not have known.', ui.link('#/history', 'Open the history page', { btn: true }))
                        : ui.row(html`The history page keeps every day of the realm, as an observer reads it. It tells what you could not have known, so it opens only after your own end.`, raw('<span class="btn quiet off w-locked" data-tip="Locked\nThe history page opens only after you have fallen. It would tell you what nobody has told you.">Locked until your end</span>'))}</section>`,
            right: html`<section class="section"><h2>How a run ends</h2>
                    ${[['floor-cleared', 'The floor is cleared', 'The front floor’s boss falls.'], ['all-dead', 'No one is left', 'Every person in the realm has died.'], ['stalled', 'The front stalled', 'The boss did not fall in time.']].map(([why, name, text]) => ui.stack(ui.link(`#/end?why=${why}`, name), '', text))}</section>
                <section class="section"><h2>Day ${fmt.day(s.t)} of ${W(s).ended ? 'a run that has ended' : 'the first floor'}</h2>
                    <figure class="figure"><svg viewBox="0 0 300 40" role="img" aria-label="Days since the first floor opened, of the ${WD().stalledAfterDays} the front may stand"><rect class="track" x="0" y="10" width="300" height="10" rx="3"/><rect class="fill" x="0" y="10" width="${Math.min(300, 300 * fmt.day(s.t) / WD().stalledAfterDays)}" height="10" rx="3"/><text x="0" y="36">day ${fmt.day(s.t)}</text><text x="300" y="36" text-anchor="end">${WD().stalledAfterDays}</text></svg>
                    <figcaption class="caption">The front floor’s boss must fall within ${WD().stalledAfterDays} days of its opening or the run is stalled.</figcaption></figure></section>
                ${ui.minimap(s)}`,
        };
    };

    // ---- the end of a life (12-death.html) ------------------------------------------------------------------------------------------
    G.views.death = (s) => {
        const d = s.dead || {}, name = ME(), by = d.by || null, kind = by && foeKind(by);
        const rec = WD().record;
        const lived = Math.round(((d.t || s.t) - D().start.t) / 60);
        const won = s.journal.filter((l) => /brought down/.test(l.text)).length;
        const wornOn = Object.entries(s.equipment).filter(([, v]) => v).map(([, v]) => v);
        const carried = [...wornOn.map((n) => [n, 'worn']), ...s.belt.map((b) => [b.item, 'on the belt']), ...s.pack.filter((x) => !wornOn.includes(x.item)).map((x) => [x.item, `in the pack${x.qty > 1 ? ` ×${x.qty}` : ''}`])];
        const arrived = s.arrived && s.arrived[d.where];
        const last = s.journal.slice(-5).reverse();
        const me = ui.ref('player', name, { tier: 0, gone: true });
        return {
            bare: true, title: name,
            main: html`<article class="endpage w-end"><div class="brand">Aincrad</div>
                <div class="kind">${fmt.stamp(d.t || s.t)}${d.where !== undefined ? html` · ${placeName(d.where)}` : ''}</div>
                <h1 class="display">${me}</h1>
                <p class="lede">${me} fell${by ? html` to ${kind ? ui.foe(kind) : by}` : ''}${d.where !== undefined ? html` at ${ui.place(d.where)}` : ''} at ${fmt.clock(d.t || s.t)} on day ${fmt.day(d.t || s.t)}, ${lived < 1 ? 'in the first hour' : `${plural(lived, 'hour')} after taking the seat`}, at level ${d.level || s.level}.</p>
                <dl class="stats"><div><dt>Level</dt><dd>${d.level || s.level}</dd></div><div><dt>Experience</dt><dd>${fmt.n(d.xp ?? s.xp)}</dd></div><div><dt>Hours lived</dt><dd>${fmt.n(lived)}</dd></div>
                    <div><dt>Fights won</dt><dd>${won}</dd></div><div><dt>Places stood in</dt><dd>${s.stood.length}</dd></div><div><dt>Purse left</dt><dd>${ui.col(s.col)}</dd></div></dl>
                <section class="section"><h2>How it ended</h2>
                    <div class="row"><span>${by ? html`<span class="tag bad" data-tip="${placeName(d.where)}${kind ? '\n' + D().foes[kind].lede.split('. ')[0] + '.' : ''}">Fatal fight · ${by}</span> ` : ''}${s.band ? html`<span class="tag">of ${s.band}</span>` : ''}</span></div>
                    ${arrived && arrived !== (d.t || s.t) ? html`<div class="row"><span>${me} came to ${ui.place(d.where)} at ${fmt.clock(arrived)} on day ${fmt.day(arrived)}.</span></div>` : ''}
                    <div class="row"><span>The last of what ${name} did:</span></div>
                    ${last.map((l) => html`<div class="row dated"><span class="when">${fmt.day(l.t) === fmt.day(d.t || s.t) ? '' : `D${fmt.day(l.t)} `}${fmt.clock(l.t)}</span><span class="detail">${l.text}</span></div>`)}
                    ${carried.length ? html`<div class="row"><span>Still on them: ${list(carried.map(([n, where]) => html`${ui.item(n)} <span class="detail">${where}</span>`))}.</span></div>` : ''}</section>
                <section class="section"><h2>What the realm keeps</h2>
                    <div class="row"><span>The name goes on the Monument of Life in the Town of Beginnings, and the seat is closed. Who mourns, who keeps a wake and who is left what is written by the realm after, and told on the history page.</span></div>
                    <details class="w-record"><summary>How another life was kept: ${ui.ref('player', rec.name, { tier: 3, gone: true })}, day ${rec.day}</summary>
                        <div class="row"><span>${ui.ref('player', rec.name, { tier: 3, gone: true })} fell to a ${ui.ref('monster', rec.foeName.toLowerCase(), { icon: rec.foe, tip: rec.foeName })} in ${ui.ref('place', rec.place)} at ${rec.clock} on day ${rec.day}, out alone against two. ${rec.life}</span></div>
                        <div class="row"><span><span class="tag bad">${rec.tag}</span> <span class="tag bad">${rec.alone}</span></span></div>
                        <div class="row"><span>Mourned by ${list(rec.mourners.map((n) => ui.ref('player', n, { tier: 2 })))} among the ${fmt.num(rec.mourned)}, ${plural(rec.wakes, 'wake')} kept. Left to ${ui.ref('player', rec.leftTo, { tier: 2 })}: ${rec.left}.</span></div>
                        <p class="detail">This is the public record the realm keeps of a life in the reference run. It is shown so you can see its shape; it was never knowledge you had.</p></details></section>
                <div class="onward"><span>The realm goes on without ${name}. A new life is dealt a new person.</span><span><a class="btn quiet" href="#/history">The history page</a> <button type="button" class="btn" data-do="reset">Be dealt again</button></span></div>
            </article>`,
        };
    };

    // ---- how a run ends (13-run-end.html) --------------------------------------------------------------------------------------------
    const ENDINGS = {
        'floor-cleared': ['Floor 1 is cleared', 'The boss of the front floor fell.'],
        'all-dead': ['No one is left', 'Every person in the realm has died.'],
        stalled: ['The front stalled', 'The boss of the front floor did not fall within 120 days of its opening for the first floor, 75 for each after.'],
    };
    G.views.end = (s, route) => {
        const why = route.query.why || (W(s).ended && W(s).ended.why) || null;
        const f = WD().floorCleared;
        if (!why || !ENDINGS[why]) {
            return { bare: true, title: 'The run', main: html`<article class="endpage w-end"><div class="brand">Aincrad</div><div class="kind">${fmt.stamp(s.t)}</div><h1 class="display">The run goes on</h1>
                <p class="lede">No ending has been told to you. A run ends in one of three ways, and when it does a controller stops being asked for turns.</p>
                <section class="section other"><h2>The three ways a run ends</h2>${Object.entries(ENDINGS).map(([k, [t, text]]) => html`<div class="row"><div><div class="what">${ui.link(`#/end?why=${k}`, t)}</div><div class="detail">${text}</div></div></div>`)}</section>
                <div class="onward"><span>Nothing is waiting on you.</span><a href="#/${s.dead ? 'death' : 'here'}">${s.dead ? 'Back' : 'Back to the place'}</a></div></article>` };
        }
        const [title] = ENDINGS[why];
        const others = Object.entries(ENDINGS).filter(([k]) => k !== why);
        const day = fmt.day(s.t), real = !!(W(s).ended || s.dead);
        const lede = why === 'floor-cleared'
            ? html`${ui.ref('boss', f.boss, { tip: `Floor 1 boss\nadvised power ${f.power}` })} fell in ${ui.ref('place', f.place)} on day ${f.day}, in the ${f.march} march, which ${ui.ref('player', f.caller, { tier: 2 })} called; ${ui.ref('player', f.with[0], { tier: 2, gone: true })} and ${ui.ref('player', f.with[1], { tier: 3 })} went in with them, and ${ui.ref('player', f.lastBlow, { tier: 3 })} struck the last blow.`
            : why === 'all-dead' ? html`Every person who was dealt a seat has fallen. Nobody in the realm is left to be asked for a turn.`
                : html`It is day ${day}. The boss of the front floor has not fallen in ${WD().stalledAfterDays} days of the floor’s opening, so the front has stalled and the run stops.`;
        const stats = why === 'floor-cleared' ? [['Floor', '1, the highest built'], ['It fell', `day ${f.day}`], [html`${ui.icon(f.dropIcon)}${ui.ref('item', f.drop, { rarity: 'epic' })}`, `${f.dropTo}’s now`]]
            : why === 'stalled' ? [['Floor', '1, the highest built'], ['Day', String(day)], ['The limit', `${WD().stalledAfterDays} days`]] : [['Floor', '1'], ['Day', String(day)], ['Alive', 'none']];
        return {
            bare: true, title,
            main: html`<article class="endpage w-end"><div class="brand">Aincrad</div><div class="kind">Day ${why === 'floor-cleared' ? f.day : day} · the run has ended</div><h1 class="display">${title}</h1>
                <p class="lede">${lede}</p>
                <dl class="stats">${stats.map(([k, v]) => html`<div><dt>${k}</dt><dd>${v}</dd></div>`)}</dl>
                ${real ? html`<div class="stopped"><div class="say">The run is over. No turn is asked of you now.</div><div class="detail">Nothing is waiting on you, and there is nothing to log out of. Every act is refused from here.</div></div>`
                    : html`<div class="now"><div class="say">This is how this ending is told. Your run has not ended.</div><div class="detail">${why === 'floor-cleared' ? 'The names and the day are the reference run’s, as its history page tells them; nothing a single person does here clears the floor. ' : why === 'stalled' ? `It comes when day ${WD().stalledAfterDays} passes with the front floor’s boss unfallen. ` : 'It comes when nobody is left. '}Nothing is asked of you.</div></div>`}
                <section class="section other"><h2>The other two ways a run ends</h2>${others.map(([k, [t, text]]) => html`<div class="row"><div><div class="what">${ui.link(`#/end?why=${k}`, t)}</div><div class="detail">${text}</div></div></div>`)}</section>
                <div class="onward"><span>The run is told in full on the history page${s.dead ? '' : ', which opens after your own end'}.</span><span>${s.dead ? html`<a class="btn quiet" href="#/history">The history page</a> ` : ''}${real ? html`<button type="button" class="btn" data-do="reset">Be dealt again</button>` : html`<a class="btn" href="#/realm">Back to the realm</a>`}</span></div></article>`,
        };
    };

    // The history page is a separate file written by the engine from a whole run; it is not bundled here (it holds what a person could not know).
    G.views.history = (s) => ({
        bare: !!s.dead, title: 'The history page',
        main: s.dead ? html`<article class="endpage w-end"><div class="brand">Aincrad</div><div class="kind">After the end</div><h1 class="display">The history page</h1>
                <p class="lede">The history page is the whole record of a run as an observer reads it: every day, everyone who fell, and what none of them could know. The engine writes it as one file from a finished run (<code>worldlab report</code>); the prototype does not bundle one, because it would hold the world a person could not see.</p>
                <div class="onward"><span>${ME()}’s own end is above. The page above all of it is the realm's.</span><span><a class="btn quiet" href="#/death">Back</a> <button type="button" class="btn" data-do="reset">Be dealt again</button></span></div></article>`
            : html`${head(s, 'The realm', 'The history page')}${ui.now('This page opens only after your own end.', 'It tells what you could not have known, so it stays shut while you live.', ui.link('#/realm', 'Back to the realm', { btn: true }))}`,
    });

    // The run ends by the engine's rule when the front stalls; once it has ended no turn is asked (the controller stops submitting).
    if (!G.act.worldWrapped) {
        const act = G.act;
        G.act = (name, args = {}) => {
            const live = G.state, ended = live.world && live.world.ended;
            if (ended && !live.dead) {
                live.failure = { kind: 'not-allowed-here', text: 'The run has ended. No turn is asked of you now.', detail: 'Reset deals you a person again.', act: name, args, t: live.t, route: '#/' + G.route().name };
                G.save(); G.render();
                return { ok: false, failure: live.failure };
            }
            const before = live.t, result = act(name, args);
            const s = G.state;
            if (result.ok && !s.dead && !(s.world && s.world.ended)) {
                // The absence ends when the person acts in time themselves (answering a message spends none).
                if (name !== 'standing-policy' && s.world && s.world.away && s.t !== before) { s.world.away = null; }
                if (fmt.day(s.t) >= WD().stalledAfterDays) { ws(s).ended = { why: 'stalled', t: s.t }; G.save(); location.hash = '#/end?why=stalled'; }
                else G.save();
            }
            return result;
        };
        G.act.worldWrapped = true;
    }

    // ---- the journal (35-journal.html) -------------------------------------------------------------------------------------------------
    // The journal's own lines, read into sentences: wins at one ground fold into one line; "fought at" and the hunt summary repeat what a win says.
    const readJournal = (s) => {
        const out = [];
        for (const l of s.journal) {
            const t = l.text;
            let m;
            if (/ fought at | hunted the wilds at .*winning/.test(t)) continue;
            if ((m = t.match(/brought down (.+) in a hunt at (.+)\.$/))) {
                const last = out[out.length - 1];
                if (last && last.kind === 'win' && last.place === m[2] && last.day === fmt.day(l.t) && last.t === l.t) { last.foes.push(m[1]); continue; }
                out.push({ t: l.t, day: fmt.day(l.t), kind: 'win', place: m[2], foes: [m[1]] });
            } else if ((m = t.match(/reached (.+)\.$/))) out.push({ t: l.t, day: fmt.day(l.t), kind: 'reach', place: m[1] });
            else if ((m = t.match(/left the fight with (.+) at (.+)\.$/))) out.push({ t: l.t, day: fmt.day(l.t), kind: 'left', place: m[2], foe: m[1] });
            else if ((m = t.match(/hunted the wilds at (.+), finding nothing/))) out.push({ t: l.t, day: fmt.day(l.t), kind: 'nothing', place: m[1] });
            else if ((m = t.match(/found (.+) at (.+)\.$/))) out.push({ t: l.t, day: fmt.day(l.t), kind: 'found', place: m[2], what: m[1] });
            else if ((m = t.match(/pushed into unmapped ground at (.+)\.$/))) out.push({ t: l.t, day: fmt.day(l.t), kind: 'explored', place: m[1] });
            else if (/slept off wounds|kept to a bed/.test(t)) out.push({ t: l.t, day: fmt.day(l.t), kind: 'rest', text: t, place: (t.match(/ at (.+?)[.,]/) || [])[1] });
            else out.push({ t: l.t, day: fmt.day(l.t), kind: 'other', text: t });
        }
        return out;
    };
    const sentence = (e) => {
        const at = (name) => (placeId(name) >= 0 && D().names[placeId(name)] ? ui.place(placeId(name)) : name);
        const foes = (xs, all = xs) => list(xs.map((n) => html`${foeKind(n) ? ui.foe(foeKind(n)) : n}${all.filter((x) => x === n).length > 1 ? ` ×${all.filter((x) => x === n).length}` : ''}`));
        switch (e.kind) {
            case 'win': return html`Brought down ${foes([...new Set(e.foes)], e.foes)} at ${at(e.place)}.`;
            case 'reach': return html`Reached ${at(e.place)}.`;
            case 'left': return html`Left the fight with ${foes([e.foe])} at ${at(e.place)}.`;
            case 'nothing': return html`Hunted the wilds at ${at(e.place)} and found nothing to fight.`;
            case 'found': return html`Found ${e.what} at ${at(e.place)}.`;
            case 'explored': return html`Pushed into unmapped ground at ${at(e.place)}.`;
            case 'rest': return html`${e.text.replace(ME() + ' ', '').replace(/^\w/, (c) => c.toUpperCase())}`;
            default: return html`${e.text.replace(ME() + ' ', '').replace(/^\w/, (c) => c.toUpperCase())}`;
        }
    };
    G.views.journal = (s) => {
        const entries = readJournal(s), today = fmt.day(s.t), first = Math.max(0, today - 9);
        const days = Array.from({ length: 10 }, (_, i) => first + i);
        const lapsed = s.messages.filter((m) => m.state === 'expired' && m.end !== null && m.end <= s.t);
        const lapsedDays = new Set(lapsed.map((m) => fmt.day(m.end)));
        const count = (d, f) => entries.filter((e) => e.day === d && f(e)).length;
        const lanes = [
            ['What you did', 'entries a day', (d) => count(d, () => true), ''],
            ['Fights won', 'foes brought down', (d) => entries.filter((e) => e.day === d && e.kind === 'win').reduce((n, e) => n + e.foes.length, 0), ''],
            ['Ground covered', 'places reached or explored', (d) => count(d, (e) => e.kind === 'reach' || e.kind === 'explored'), ''],
            ['Rested', 'beds and sleeps', (d) => count(d, (e) => e.kind === 'rest'), ''],
        ];
        const cell = (v, max, d, label) => html`<span class="cell${d === today ? ' today' : ''}${lapsedDays.has(d) ? ' lapsed' : ''}" data-tip="Day ${d} · ${v} ${label}${lapsedDays.has(d) ? '\nA proposal lapsed unanswered' : ''}"><i style="--h:${v ? Math.max(12, Math.round(100 * v / (max || 1))) : 0}"></i></span>`;
        const won = entries.filter((e) => e.kind === 'win').reduce((n, e) => n + e.foes.length, 0);
        const tally = {};
        entries.filter((e) => e.kind === 'win').forEach((e) => e.foes.forEach((n) => { tally[n] = (tally[n] || 0) + 1; }));
        const maxTally = Math.max(1, ...Object.values(tally));
        const rows = [...entries.map((e, i) => ({ t: e.t, i, day: e.day, body: sentence(e), kind: e.kind })), ...lapsed.map((m) => ({ t: m.end, i: -1, day: fmt.day(m.end), body: html`${ui.person(m.frm)}’s proposal lapsed unanswered.`, kind: 'lapsed' }))]
            .sort((a, b) => b.t - a.t || b.i - a.i);
        const dayList = [...new Set(rows.map((r) => r.day))];
        const all = ui.state.journalAll;
        return {
            title: 'Journal',
            main: html`${head(s, 'Journal', `${ME()}, ${today === 0 ? 'the first day' : `day ${today}`}`,
                html`${D().me.outside.replace(/^a /, 'A ')}. So far ${s.stood.length === 1 ? 'only in' : 'at'} ${list(s.stood.map((id) => ui.place(id)))}${s.band ? html`, of ${s.band}` : ''}.`)}
                ${ui.facts([['Level', String(s.level)], ['Days lived', String(today + 1)], ['Fights won', String(won)], ['Places reached', String(s.stood.length)], ['Band', s.band || 'none']])}
                <div class="w-strip">${lanes.map(([name, sub, f]) => { const vals = days.map(f), max = Math.max(1, ...vals); return html`<div class="lane2"><span class="lk"><b>${name}</b><span>${sub}</span></span><span class="cells">${vals.map((v, i) => cell(v, max, days[i], sub))}</span></div>`; })}
                    <div class="lane2 axis2"><span class="lk"></span><span class="cells">${days.map((d) => html`<span class="cell${d === today ? ' today' : ''}${lapsedDays.has(d) ? ' lapsed' : ''}">${d}</span>`)}</span></div>
                    <p class="detail">One column a day, the last ten. ${lapsedDays.size ? 'Rust marks a day a proposal lapsed unanswered.' : 'Nothing has lapsed unanswered.'}</p></div>
                ${rows.length === 0 ? html`<p class="unheard" style="margin-top:var(--s4)">Nothing yet. What you do is written here.</p>` : dayList.map((d) => html`<section class="section"><h2>Day ${d}${d === today ? html` <span class="aside">today</span>` : ''}</h2>
                    ${rows.filter((r) => r.day === d).slice(0, all ? 999 : 8).map((r) => html`<div class="row dated"><span class="when${r.kind === 'lapsed' ? ' accent' : ''}">${fmt.clock(r.t)}</span><span class="detail">${r.body}</span></div>`)}
                    ${!all && rows.filter((r) => r.day === d).length > 8 ? html`<a class="more" href="#/journal" data-ui='{"journalAll":true}'>and ${rows.filter((r) => r.day === d).length - 8} more this day</a>` : ''}</section>`)}
                ${s.journal.length ? html`<p class="detail" style="margin-top:var(--s3)">${s.journal.length} entries in all. ${all ? ui.setUi({ journalAll: false }, 'Fewer') : ui.setUi({ journalAll: true }, 'Every entry')}</p>` : ''}`,
            right: html`<section class="section"><h2>Foes brought down</h2>${Object.keys(tally).length ? Object.entries(tally).map(([n, c]) => html`<div class="row"><span>${foeKind(n) ? ui.foe(foeKind(n)) : n}</span><span class="w-tally"><i style="--w:${Math.round(100 * c / maxTally)}"></i><b>${c}</b></span></div>`) : html`<p class="unheard">None yet.</p>`}</section>
                <section class="section"><h2>Where you have been</h2>${s.stood.map((id) => ui.row(ui.place(id), id === s.loc ? 'here' : `since ${fmt.stamp(s.arrived[id] || s.t)}`))}</section>
                <section class="section"><h2>Open and answered</h2>${s.messages.length ? s.messages.slice(-6).reverse().map((m) => ui.row(G.messageText(m), m.state)) : html`<p class="unheard">No messages yet.</p>`}</section>`,
        };
    };

    // ---- while you were away (41-while-you-were-away.html) --------------------------------------------------------------------------------
    // The decision clock ran out, the standing policy acted for hours: the act is recorded so the digest can tell what was done in the person's name.
    const policyAct = G.acts['standing-policy'];
    G.defineAct('standing-policy', (s, args, api) => {
        const before = { t: s.t, loc: s.loc, col: s.col, hp: s.hp, fatigue: s.fatigue, level: s.level };
        const out = policyAct(s, args, api);
        const w = ws(s), end = s.t + out.minutes, st = (s.result && s.result.standing) || {};
        if (!w.away) w.away = { t0: before.t, loc0: before.loc, col0: before.col, hp0: before.hp, fatigue0: before.fatigue, entries: [] };
        w.away.t1 = end;
        w.away.entries.push({ from: before.t, to: end, fromLoc: before.loc, loc: s.loc, walked: st.walked || 0, bed: s.policy.lodging, fee: s.result ? -s.result.col : 0, said: st.said || '' });
        return { ...out, route: '#/away' };
    });

    G.views.away = (s, route) => {
        const a = W(s).away;
        if (!a) {
            return { title: 'While you were away', main: html`${head(s, 'Nothing while you were away', 'While you were away')}${ui.now('Your standing policy has not acted for you.', 'When the decision clock runs out it does, and this page tells what it did in your name.', html`${ui.link('#/waiting', 'How the clock works', { btn: true })}${ui.link('#/here', 'Back to the place', { btn: true })}`)}`, right: ui.minimap(s) };
        }
        const hours = Math.round((a.t1 - a.t0) / 60), acts = a.entries.length;
        const lapsed = s.messages.filter((m) => m.state === 'expired' && m.end !== null && m.end > a.t0 && m.end <= s.t);
        const open = s.messages.find((x) => x.state === 'proposed' && (x.end === null || x.end > s.t));
        const spent = a.col0 - s.col;
        const lastE = a.entries[a.entries.length - 1], walked = a.entries.reduce((n, e) => n + e.walked, 0);
        const pol = s.policy;
        const bedName = pol.lodging === 'rough' ? 'the rough bed' : `a ${pol.lodging}`;
        const lede = html`Your standing policy acted for you. ${walked ? html`It walked you to ${ui.place(lastE.loc)}, ` : html`It kept you at ${ui.place(lastE.loc)}, `}rested you on ${bedName}${lapsed.length ? html`, and let ${plural(lapsed.length, 'proposal')} lapse unanswered` : ''}.`;
        return {
            title: 'While you were away',
            main: html`${ui.when(s)}<div class="kind" style="margin-top:var(--s3)">You were away from ${fmt.stamp(a.t0)} to ${fmt.stamp(a.t1)}</div>
                <h1 class="display" style="margin-top:var(--s2)">While you were away</h1><p class="lede">${lede}</p>
                <div class="figs"><span><span class="k">Hours away</span><span class="v">${hours}</span></span><span><span class="k">Standing policy acted</span><span class="v">${acts === 1 ? 'once' : `${acts} times`}</span></span>
                    <span><span class="k">Purse</span><span class="v" style="color:var(--col)">${fmt.n(a.col0)} to ${fmt.n(s.col)} col</span></span><span><span class="k">Proposals lapsed</span><span class="v ${lapsed.length ? 'bad' : ''}">${lapsed.length}</span></span></div>
                ${open ? ui.now(html`${G.messageText(open)}.`, open.end === null ? 'Nothing is held for you if you wait.' : `Answer by ${fmt.clock(open.end)}${fmt.day(open.end) !== fmt.day(s.t) ? ` on day ${fmt.day(open.end)}` : ''}. Nothing is lost by refusing, and nothing is held for you if you wait.`,
                        html`${ui.primary('reply', { id: open.id, accept: true }, 'Accept')}${ui.btn('reply', { id: open.id, accept: false }, 'Refuse')}${ui.link('#/messages', 'All messages', { btn: true })}`)
                    : ui.now('Nothing is waiting on you.', 'Nothing was left unanswered that can still be answered. Choose what you do next; the clock has started again.', html`${ui.link('#/here', 'Back to the place', { btn: true })}${ui.link('#/result', 'What the rest left you', { btn: true })}`)}
                <div class="cols" style="margin-top:var(--s4)">
                    <section class="section" style="margin-top:0"><h2>What was done for you</h2>
                        ${a.entries.map((e) => html`<div class="row dated"><span class="when">${fmt.stamp(e.from).replace(' · ', ' ')}</span><span>${e.walked ? html`Walked from ${ui.place(e.fromLoc)} to ${ui.place(e.loc)}, ${fmt.span(e.walked)}. ` : ''}Rested ${fmt.span(e.to - e.from - e.walked)} at ${ui.place(e.loc)} on ${e.bed === 'rough' ? 'the rough bed' : `a ${e.bed}`}${e.fee ? html`, ${ui.col(e.fee)}` : ', free'}.</span></div>`)}
                        ${lapsed.map((m) => html`<div class="row dated"><span class="when accent">${fmt.stamp(m.end).replace(' · ', ' ')}</span><span>${ui.person(m.frm)}’s proposal lapsed unanswered.</span></div>`)}
                        <a class="more" href="#/journal">Every day of it, in your journal</a></section>
                    <section class="section" style="margin-top:0"><h2>The policy that acted</h2>
                        ${ui.row(html`<span class="detail">In a fight</span>`, `drinks below ${pol.potion_below / 10}%, leaves below ${pol.retreat_below / 10}%`)}
                        ${ui.row(html`<span class="detail">Fights</span>`, pol.fights === 'habit' ? 'by habit' : 'by hand')}
                        ${ui.row(html`<span class="detail">Foes</span>`, fmt.words(pol.encounters))}
                        ${ui.row(html`<span class="detail">Lodging</span>`, pol.lodging === 'rough' ? 'the rough bed' : `a ${pol.lodging}`)}
                        ${ui.row(html`<span class="detail">In company</span>`, `shares ${pol.share || 'openly'}`)}
                        <a class="more" href="#/policy">Change what acts for you</a></section></div>`,
            right: html`<section class="section"><h2>Hours away</h2><figure class="figure"><svg viewBox="0 0 300 52" role="img" aria-label="The stretch the policy acted over">
                    <rect class="track" x="0" y="14" width="300" height="12" rx="3"/>${a.entries.map((e) => { const x = 300 * (e.from - a.t0) / Math.max(1, a.t1 - a.t0), w = 300 * (e.to - e.from) / Math.max(1, a.t1 - a.t0); return html`<rect class="fill" x="${x}" y="14" width="${w}" height="12" rx="3"/>`; })}
                    <text x="0" y="46">${fmt.clock(a.t0)}</text><text x="300" y="46" text-anchor="end">${fmt.clock(a.t1)}</text></svg>
                    <figcaption class="caption">The shaded stretch is the policy’s. The realm kept its own clock throughout.</figcaption></figure></section>
                <section class="section"><h2>What you came back to</h2>${ui.row('Health', `${a.hp0} to ${s.hp} of ${s.hpMax}`)}${ui.row('Fatigue', `${a.fatigue0} to ${s.fatigue} of 1,000`)}${ui.row('Purse', spent > 0 ? `${spent} col spent` : 'unchanged')}${ui.row('Where you are', ui.place(s.loc))}</section>
                ${ui.minimap(s)}`,
        };
    };

    // ---- waiting (43-waiting.html) ---------------------------------------------------------------------------------------------------
    // What the standing policy would do now, worked out as the act does: the nearest inn by walking, then six hours on the lodging.
    const policyPlan = (s) => {
        const here = D().places[s.loc];
        if (here.inn) return { walk: 0, to: s.loc };
        const seen = new Map([[s.loc, 0]]), queue = [s.loc];
        while (queue.length) {
            const at = queue.shift();
            for (const r of D().places[at].routes) {
                if (seen.has(r.to) || !D().places[r.to]) continue;
                seen.set(r.to, seen.get(at) + r.minutes);
                if (D().places[r.to].inn) return { walk: seen.get(r.to), to: r.to };
                queue.push(r.to);
            }
        }
        return null;
    };
    G.views.waiting = (s) => {
        const r = s.result, left = G.clockLeft(), plan = policyPlan(s), pol = s.policy;
        const stretch = r && r.from !== undefined && s.t - r.from <= 240 ? { from: r.from, to: Math.min(r.from + r.minutes, s.t), what: r.kind === 'rest' ? `Resting at ${placeName(r.where)}` : r.kind === 'hunt' ? `Hunting at ${placeName(r.where)}` : 'The last stretch' } : null;
        const spanStart = stretch ? stretch.from : s.t - 120, spanEnd = s.t + 240, total = spanEnd - spanStart;
        const at = (t) => Math.round(100 * (t - spanStart) / total);
        const bed = plan ? (D().places[plan.to].beds.find((b) => b.bed === pol.lodging) || D().places[plan.to].beds[0]) : null;
        const bedName = pol.lodging === 'rough' ? 'the rough bed' : `a ${pol.lodging}`;
        const proposals = s.messages.filter((m) => m.state === 'proposed' && (m.end === null || m.end > s.t));
        return {
            title: 'Waiting',
            main: html`${ui.when(s)}<div class="kind" style="margin-top:var(--s3)">Floor 1 · ${ui.place(s.loc)}</div><h1 class="display" style="margin-top:var(--s2)">Waiting</h1>
                ${ui.now(left === null ? 'No decision is due.' : `Your answer is due in ${Math.ceil(left / 1000)} seconds.`, `Nothing needs you before then. If you have not answered when the decision clock runs out, your standing policy acts: ${plan ? (plan.walk ? `it walks you to ${placeName(plan.to)} (${fmt.span(plan.walk)}) and ` : '') + `rests you six hours on ${bedName}${bed && bed.col && pol.lodging !== 'rough' ? ` for ${bed.col} col` : ''}` : 'it has no inn to walk to'}.`,
                    html`${ui.btn('wait', { minutes: 60 }, 'Wait an hour', { quiet: true })}${ui.btn('wait', { minutes: 180 }, 'Wait three hours')}<button type="button" class="btn quiet" data-do="expire">Let the clock run out</button>${ui.link('#/policy', 'Change the policy', { btn: true })}`)}
                <div class="span" style="--at:${at(s.t)}"><span class="now-mark">${fmt.clock(s.t)}, now</span>
                    <div class="phases">${stretch ? html`<div class="phase done" style="--w:${at(stretch.to) - at(stretch.from)}"><div class="at"><b>${fmt.clock(stretch.from)}</b> to ${fmt.clock(stretch.to)}</div><p>${stretch.what}</p></div>` : html`<div class="phase done" style="--w:${at(s.t)}"><div class="at">earlier</div><p>Already behind you</p></div>`}
                        <div class="phase then" style="--w:${100 - at(s.t)}"><div class="at"><b>${fmt.clock(s.t)}</b> on</div><p>Yours to answer, or the policy’s</p></div></div></div>
                <div class="cols" style="margin-top:var(--s4)">
                    <section class="section tempo" style="margin-top:0"><h2>How time passes</h2>
                        ${ui.row(html`<span class="what">The realm keeps its own clock.</span> <span class="detail">One minute of the realm is one minute of yours. Closing this page changes nothing.</span>`)}
                        ${ui.row(html`<span class="what">Nobody stops for you.</span> <span class="detail">The others go on acting. Your turn is settled from what you answered, or from the policy.</span>`)}
                        ${ui.row(html`<span class="what">An answer can come early.</span> <span class="detail">Answer now and the clock starts again from your act.</span>`)}</section>
                    <section class="section" style="margin-top:0"><h2>If no answer comes</h2>
                        ${ui.row(html`<span class="detail">In a fight</span>`, `drinks below ${pol.potion_below / 10}%, leaves below ${pol.retreat_below / 10}%`)}
                        ${ui.row(html`<span class="detail">Fights</span>`, pol.fights === 'habit' ? 'by habit' : 'by hand')}
                        ${ui.row(html`<span class="detail">Otherwise</span>`, plan ? (plan.walk ? `walks to ${placeName(plan.to)}, sleeps six hours` : 'sleeps six hours where you stand') : 'waits where you stand')}
                        ${ui.row(html`<span class="detail">Lodging</span>`, bedName)}</section></div>`,
            right: html`<section class="section"><h2>What waits for you</h2>${proposals.length ? proposals.map((m) => ui.stack(G.messageText(m), m.end ? `until ${fmt.clock(m.end)}` : 'no end', m.said)) : html`<p class="unheard">Nothing is waiting.</p>`}<a class="more" href="#/messages">Messages</a></section>${ui.minimap(s)}`,
        };
    };
})();

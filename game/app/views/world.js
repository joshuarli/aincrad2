/* views/world.js: the world screens, in the open folio (game/README.md, 'Folio'): each returns { title, kind, heading, plate, left, main, shut }.
   Screens:  map (the graph is the plate; the ways are lines)  explore (one line to act, what it found as lines)  realm (the tower, the locked history page, how a run ends)
             death and end (the book shut: a name, one sentence, the public record written out, one button)  history  away (what the policy did, as lines)
             waiting (what the policy will do, as the day's next lines)
   Acts:     explore {}; the standing policy's act is wrapped so an unanswered clock ends on the away screen.
   State:    one slice, s.world = { explored: {place: n}, log, last, away: {...} | null, ended: {why, t} | null }, written only by the acts and the wrapper below.
   Subjective only: a number is shown only once this person has met it (their own explores, the danger they were told). The public record of a death is shown
   only after the person's own end and as another life's record, never as something they knew; ui.know.world is its hover card and sheet. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data, WD = () => G.data.world;
    const W = (s) => s.world || { explored: {}, last: null, away: null, ended: null };
    const ws = (s) => (s.world = s.world || { explored: {}, last: null, away: null, ended: null });
    const ME = () => D().me.name;
    const placeName = (id) => (D().places[id] ? D().places[id].name : D().names[id] || `place ${id}`);
    const plural = (n, one, many) => `${fmt.num(n)} ${n === 1 ? one : many || one + 's'}`;
    G.navFor = Object.assign(G.navFor || {}, { explore: 'map', waiting: 'here', away: 'here', history: 'you', end: 'you' });
    // The one way out of a finished life: a line that deals a new person (the router's data-do handler resets the run).
    const dealAgain = () => html`<button type="button" class="go first big" data-do="reset" data-key="deal"><span class="ico">${ui.glyph('reset')}</span><span class="tx"><span class="ln">Be dealt again.</span><span class="sub">a new person, a new seat</span></span></button>`;
    // A small-caps head with its rule, then a list directly under the leaf: a pager must be a child of the leaf to take the room that is left.
    const head = (title, key) => html`<div class="lh" data-key="${key}"><span class="sc">${title}</span></div>`;
    const factsOf = (title, items, key) => html`<div class="foot" data-key="${key}"><div class="lh"><span class="sc">${title}</span></div><dl class="facts3" style="margin-top:0">${items.map(([k, v, u]) => html`<div><dt>${k}</dt><dd>${v}${u ? html` <span class="u">${u}</span>` : ''}</dd></div>`)}</dl></div>`;


    // ---- the map: the graph is the plate; every way you know is a line, the gates a row of buttons --------------------------------------------------------
    G.views.map = (s, route) => {
        const g = ui.mapGraph(s), gates = s.stood.includes(0) ? D().gates : [], here = D().places[s.loc];
        const way = (from, r) => {
            const near = from === s.loc, known = !!D().places[r.to], been = g.stood.has(r.to), d = G.believedDanger(s, r.to);
            const where = been && known ? `${fmt.first(D().places[r.to].lede)} ` : 'A way leads there, and you have not been. ';
            const sub = html`${near ? '' : html`From ${ui.place(from)}. `}${where}<b>${d === null ? 'Danger not known.' : `Danger level ${d}.`}</b>`;
            const chips = [{ text: `+${Math.round(r.minutes * 0.6)} fatigue`, tone: 'fat' }, been ? `since day ${fmt.day(s.arrived[r.to] || s.t)}` : { text: '+80 XP', tone: 'xp' }];
            const text = `${near ? 'Walk to' : 'A way from ' + placeName(from) + ' to'} ${placeName(r.to)}, ${fmt.span(r.minutes)}.`;
            return near ? ui.line(ui.scene(ui.placeTone(r.to), { key: `th-${r.to}` }), text, chips, { thumb: true, big: true, act: 'travel', args: { to: r.to }, key: `way-${from}-${r.to}`, off: !known,
                    tip: known ? undefined : 'A way you know, but the prototype has not captured what stands there. Trying it shows the refusal.', sub })
                : ui.line(ui.scene(ui.placeTone(r.to), { key: `th-${r.to}` }), `From ${placeName(from)}: ${placeName(r.to)}, ${fmt.span(r.minutes)}.`, chips.slice(1), { thumb: true, key: `way-${from}-${r.to}`, cls: 'far', sub });
        };
        const ordered = [...g.stood].sort((a, b) => (b === s.loc) - (a === s.loc) || a - b);
        const lines = [];
        ordered.forEach((id) => D().places[id].routes.forEach((r) => lines.push(way(id, r))));
        const walks = lines.length;
        if (WD().explore[s.loc]) lines.push(ui.line('explore', `Explore the hidden ways near ${here.name}, two hours.`, [{ text: '2 h', tone: 'fat' }], { thumb: false, hash: '#/explore', key: 'way-explore', sub: 'A hidden way may not be there. Nothing is promised.' }));
        if (gates.length) lines.push(ui.line(ui.scene('gates', { key: 'th-gates' }), 'Try a gate to another floor.', [], { thumb: true, big: true, key: 'way-gates', sub: `${fmt.cap(fmt.num(gates.length))} gates, barred when last seen.` }));
        const known = walks + gates.length;
        const sentence = `You have stood in ${g.stood.size === 1 ? 'one place' : `${fmt.num(g.stood.size)} places`} and know ${known === 1 ? 'one way' : `${fmt.num(known)} ways`}.`;
        return {
            title: 'The map',
            kind: 'Map · what you know of the floor',
            heading: 'Floor 1',
            plate: ui.plate({ place: s.loc, art: ui.placeGraph(s, { walk: true, height: 300 }), legend: false, cls: 'mapplate', ph: 340, phc: 284, key: 'map' }),
            left: html`${gates.length ? ui.sect(`${fmt.cap(fmt.num(gates.length))} gates to other floors`, html`<div class="gatesrow" aria-label="Gates to other floors">${gates.map((x) => ui.btn('travel', { to: x.id }, x.name, { cls: 'sm', tip: `${x.name}\nA gate to another floor, barred when last seen. Trying it shows the realm’s answer; nothing is spent.` }))}</div>`, { key: 'gates' }) : ''}${ui.diary(s)}`,
            main: html`${ui.story(sentence, { sm: true, key: 'story' })}${G.failureBox(route)}
                ${ui.pager(lines, { key: 'ways', noun: 'ways', title: 'Every way you know', render: (x) => x })}
                <p class="unheard" data-key="rest">${g.stood.size === 1 ? 'The rest of the floor is unseen.' : `${fmt.num(g.stood.size)} places are stood in; the rest of the floor is unseen.`}</p>`,
        };
    };

    // ---- explore: what it costs, what it has found so far ---------------------------------------------------------------------------------------------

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
        const found = [row.vista, ...row.loot.map(([it, q]) => `${it} ×${q}`)].filter(Boolean);
        return { minutes: row.minutes, route: '#/explore', kind: 'explore', feed: `Explored ${place}: ${found.length ? `found ${found.join(', ')}` : 'found nothing'}; ${row.col} col${row.xp ? `, +${row.xp} XP` : ''}${row.dmg ? `, ${row.dmg} damage` : ''}${ups.length ? `. Level ${ups[ups.length - 1]}` : ''}.`, entry: { minutes: row.minutes },
            entries: hurt.length ? [{ text: `Hurt exploring: ${[...new Set(hurt.map((i) => i.part.replace(/-/g, ' ')))].join(', ')}.`, kind: 'hurt', hurt: [...new Set(hurt.map((i) => i.part))] }] : [] };
    });


    G.views.explore = (s, route) => {
        const p = D().places[s.loc], rows = WD().explore[s.loc], w = W(s), mine = w.last && w.last.loc === s.loc ? w.last : null;
        const kind = G.placeKicker(s, p, 'Explore');
        if (!rows) {
            return { title: 'Explore', kind, heading: ui.place(s.loc), plate: ui.plate({ place: s.loc, ph: 220, phc: 150 }),
                main: html`${ui.story(`There is nothing to search in ${p.name}. Exploring is for open ground outside the town.`, { sm: true, key: 'story' })}${G.failureBox(route)}
                    ${ui.line('map', 'Back to the map.', [], { hash: '#/map', key: 'back' })}` };
        }
        const log = (w.log || []).filter((x) => x.loc === s.loc), n = log.length;
        const worst = n ? Math.max(...log.map((x) => x.dmg)) : null;
        const finds = [];
        if (mine) {
            [...new Set(mine.foes)].forEach((k) => finds.push(ui.line(ui.icon(D().foes[k].icon), html`${ui.foe(k, { noIcon: true })} met and brought down`, [`×${mine.foes.filter((x) => x === k).length}`], { key: `find-${k}` })));
            mine.loot.forEach(([it, q]) => finds.push(ui.line(ui.icon(D().items[it] && D().items[it].icon), ui.item(it, { noIcon: true }), [`×${q}`], { key: `find-${it}` })));
            if (mine.vista) finds.push(ui.line('map', html`Found ${mine.vista} at ${ui.place(s.loc)}`, ['a view'], { key: 'find-vista', sub: 'A walk to it is now a pastime here.' }));
            finds.push(ui.line('coin', 'Purse', [{ text: `+${fmt.n(mine.col)} col`, tone: 'col' }], { key: 'find-col' }));
            finds.push(ui.line('star', mine.levelUp ? `Experience, and level ${mine.levelUp}` : 'Experience', [mine.xp ? { text: `+${fmt.n(mine.xp)} XP`, tone: 'xp' } : 'none'], { key: 'find-xp' }));
            finds.push(ui.line('heart', mine.wounds.length ? `Hurt: ${[...new Set(mine.wounds.map((x) => x.replace(/-/g, ' ')))].join(', ')}` : 'No wound', [mine.dmg ? { text: `${mine.dmg} damage`, tone: 'bad' } : 'none'], { key: 'find-dmg' }));
        }
        const risk = worst === null ? 'Risk not known.' : worst ? `Up to ${worst} damage so far.` : 'No damage so far.';
        return {
            title: `Explore ${p.name}`,
            kind,
            heading: ui.place(s.loc),
            plate: ui.plate({ place: s.loc, ph: 220, phc: 150 }),
            left: html`${n > 1 ? ui.sect(`Every time here · ${n}`, ui.pager(log.slice().reverse(), { key: 'xlog', noun: 'explorations', title: 'Explorations', render: (x, i) => ui.line(null, `${n - i} · ${fmt.stamp(x.from)}`, [{ text: `${x.col} col`, tone: 'col' }, x.xp ? { text: `+${x.xp} XP`, tone: 'xp' } : '', x.dmg ? { text: `${x.dmg} damage`, tone: 'bad' } : ''].filter(Boolean)) }), { key: 'xlog-sect', cls: 'xlog' }) : ''}${ui.diary(s)}`,
            main: html`${ui.story(`Search the ground about ${p.name} for hidden ways, two hours, facing fewer encounters. Its encounters are fought for you. Death here is permanent.`, { sm: true, key: 'story' })}${G.failureBox(route)}
                ${ui.line('explore', 'Explore for two hours.', [{ text: '2 h', tone: 'fat' }], { act: 'explore', args: {}, first: true, big: true, key: 'explore', ic: 'var(--c-place)', sub: `${risk} ${n ? `Explored here ${plural(n, 'time')}.` : 'Never explored here.'} Health ${s.hp} / ${s.hpMax}.`, tip: 'Explore\nSearch nearby routes and hidden places. Nothing is promised: a hidden way may not be there.' })}
                ${mine ? html`${head(`Found ${fmt.clock(mine.from)} to ${fmt.clock(mine.from + mine.minutes)}`, 'finds-head')}${ui.pager(finds, { key: 'finds', noun: 'finds', title: 'Finds', render: (x) => x })}` : ''}`,
        };
    };

    // ---- the realm: floors as a small table, the boss still to fall, the history page locked -------------------------------------------------------------------
    G.views.realm = (s) => {
        const raids = s.beliefs.filter((b) => b.startsWith('raid-meeting')).length, fallen = s.beliefs.filter((b) => b.startsWith('boss-fallen')).length;
        const gates = s.stood.includes(0) ? D().gates : [], g = ui.mapGraph(s);
        const boss = `${raids ? `${plural(raids, 'raid call')} heard` : 'the boss not heard of'}, still to fall`;
        const lines = [
            ui.line('realm', 'Floor 1', [`${plural(g.stood.size, 'place')} walked`], { key: 'floor-1', ic: 'var(--c-place)', sub: `Open. ${fmt.cap(boss)}.` }),
            ...(gates.length ? gates.map((x) => ui.line('gate', html`${ui.place(x.id)}, a gate above`, ['barred when last seen'], { key: `gate-${x.id}`, ic: 'var(--muted)', cls: 'far' })) : [ui.line('gate', 'Above', ['no way up known'], { key: 'above', ic: 'var(--muted)', cls: 'far' })]),
        ];
        const history = s.dead
            ? html`${ui.line('realm', 'The history page', [ui.state.worldCard === 'history' ? 'shown' : 'open'], { set: { worldCard: ui.state.worldCard === 'history' ? null : 'history' }, key: 'history', ic: 'var(--accent)', ico: '36px', sub: 'Every day of the realm, as an observer reads it.' })}
                ${ui.state.worldCard === 'history' ? html`<p class="rec" data-key="history-note">The engine writes it as one file from a finished run; the prototype does not bundle one.</p>` : ''}`
            : ui.line('realm', 'The history page', ['locked until your end'], { key: 'history', ic: 'var(--muted)', ico: '36px', cls: 'off', sub: 'It tells what you could not have known, and opens only after you have fallen.', tip: 'Locked\nThe history page opens only after you have fallen.' });
        const ends = Object.entries(ENDINGS).map(([k, [t, rule]]) => ui.line('leave', t, [], { hash: `#/end?why=${k}`, key: `end-${k}`, ic: 'var(--c-battle)', ico: '36px', sub: rule }));
        return {
            title: 'The realm',
            kind: 'The realm · as you know it',
            heading: html`Aincrad ${ui.hint('The realm as you know it\nOnly what you have seen or been told. What nobody has told you is left blank. The only way out is to clear all one hundred floors.')}`,
            plate: ui.plate({ scene: 'gates', tone: 'labyrinth', title: 'Aincrad', caption: 'The only way out is to clear all one hundred floors.', key: 'realm', ph: 220, phc: 150 }),
            main: html`${ui.story(`Day ${fmt.day(s.t)}. You have walked one floor of a hundred, and ${fallen ? `heard of ${plural(fallen, 'boss', 'bosses')} fallen` : 'heard of no boss fallen'}.`, { sm: true, key: 'story' })}
                ${ui.sect('The history page', history, { key: 'history-sect' })}
                ${ui.sect('How a run ends', html`<div class="grid2">${ends}</div>`, { key: 'ends-sect' })}
                ${head('The floors', 'floors-head')}${ui.pager(lines, { key: 'floors', noun: 'floors', title: 'Floors', render: (x) => x })}`,
        };
    };


    ui.know.world = (id) => {
        if (id === 'boss' || id === 'floor-cleared') {
            const f = WD().floorCleared;
            return { kind: 'boss', know: 'world', id, title: f.boss, eyebrow: 'Floor 1 boss', tip: [`Advised power ${f.power}`, `Fell day ${f.day} in ${f.place}`], icon: null,
                sheet: () => ({ eyebrow: 'Floor 1 boss', lede: `${f.boss} fell in ${f.place} on day ${f.day}, in the ${f.march} march, which ${f.caller} called. ${f.lastBlow} struck the last blow.`, facts: [['Advised power', String(f.power)], ['It fell', `day ${f.day}`], ['Dropped', `${f.drop}, ${f.dropTo}’s now`]], sections: [] }) };
        }
        const r = WD().record;
        return { kind: 'player', know: 'world', id, title: r.name, eyebrow: `Fell day ${r.day}`, tip: [`${r.foeName} ×2 in ${r.place}`, `Mourned by ${r.mourned}`], gone: true, tier: 3,
            sheet: () => ({ eyebrow: `Fell day ${r.day} · ${r.clock}`, lede: `${r.name} fell to a ${r.foeName.toLowerCase()} in ${r.place}, out alone against two. ${r.life}`, facts: [['Mourned by', String(r.mourned)], ['Wakes kept', String(r.wakes)], [`Left to ${r.leftTo}`, r.left]], sections: [] }) };
    };



    // ---- the end of a life, and how a run ends: the book is shut, the name told by itself, the public record written out, one line to begin again ------
    // What the world knows is another life's record, shown only after this person's own end; it is never something they knew.
    const record = () => {
        const r = WD().record;
        return html`<div class="sect" data-key="record"><div class="lh"><span class="sc">What the world knows</span><span class="fine">the realm’s public record of a life</span></div>
            <p class="rec">${ui.ref('player', r.name, { id: 'record', know: 'world', tier: 3, gone: true })} fell on day ${r.day} to ${r.foeName.toLowerCase()}s in ${r.place}. The record you see is another life’s, shown after your own end; it was never something you knew.</p>
            <dl class="facts3" data-key="record-facts"><div><dt>Mourned by</dt><dd>${r.mourned}</dd></div><div><dt>Wakes kept</dt><dd>${r.wakes}</dd></div><div class="wide"><dt>Left to</dt><dd>${ui.ref('player', r.leftTo, { tier: 2 })}: ${r.left}</dd></div></dl>
            <div class="belongs"><span class="sc">Mourned by</span> ${r.mourners.map((m) => ui.ref('player', m, { tier: 2 }))}</div>
            <div class="belongs"><span class="sc">Carried</span> ${r.carried.map((c) => html`<span class="carried">${ui.icon(r.carriedIcons[c])}${c}</span>`)}</div></div>`;
    };
    G.views.death = (s) => {
        const d = s.dead || {}, name = ME(), by = d.by || null, kind = by && Object.keys(D().foes).find((k) => D().foes[k].name === by);
        const at = d.t || s.t, lived = Math.round((at - D().start.t) / 60);
        const rest = html`ell${by ? html` to ${kind ? ui.foe(kind) : by}` : ''}${d.where !== undefined ? html` at ${ui.place(d.where)}` : ''}, ${lived < 1 ? 'in the first hour' : `${plural(lived, 'hour')} in`}, at level ${d.level || s.level}.`;
        return {
            title: name,
            shut: 'end',
            tone: 'battle',
            kind: `Day ${fmt.day(at)} · ${fmt.clock(at)} · ${placeName(d.where)}`,
            heading: ui.ref('player', name, { id: D().me.id, tier: 0, gone: true }),
            plate: ui.plate({ place: d.where !== undefined ? d.where : s.loc, caption: 'The hour the seat closed.', ph: 240, phc: 190 }),
            footL: factsOf('This life', [['Level', String(d.level || s.level)], ['Experience', fmt.n(d.xp || s.xp)], ['Age', String(D().me.age)]], 'foot-l'),
            footR: factsOf('Its end', [['Hours lived', String(lived)], ['Col held', fmt.n(s.col), 'col'], ['Fell', `day ${fmt.day(at)} · ${fmt.clock(at)}`]], 'foot-r'),
            main: html`${ui.story('Fell', { sm: true, key: 'story', rest })}
                <p class="epitaph" data-key="epitaph">The seat is closed and the name goes on the Monument of Life. Dying here is dying for real.</p>
                ${record()}
                ${dealAgain()}`,
        };
    };


    const ENDINGS = {
        'floor-cleared': ['Floor 1 is cleared', 'The boss of the front floor fell.'],
        'all-dead': ['No one is left', 'Every person in the realm has died.'],
        stalled: ['The front stalled', 'The boss of the front floor did not fall within 120 days of its opening for the first floor, 75 for each after.'],
    };

    G.views.end = (s, route) => {
        const why = route.query.why || (W(s).ended && W(s).ended.why) || null, f = WD().floorCleared, real = !!(W(s).ended || s.dead);
        const exit = real ? dealAgain() : ui.line('realm', 'Back to the realm.', [], { hash: '#/realm', first: true, big: true, key: 'back' });
        const plate = ui.plate({ scene: 'gates', tone: 'labyrinth', title: 'Aincrad', caption: 'The run, as the realm tells it.', key: 'end', ph: 240, phc: 190 });
        if (!why || !ENDINGS[why]) return { title: 'The run', kind: fmt.stamp(s.t), heading: 'The run goes on', plate, main: html`${ui.story('No ending has been told to you.', { sm: true, key: 'story' })}${exit}` };
        const [title, rule] = ENDINGS[why], day = fmt.day(s.t);
        // The story's first letter is the illuminated initial, so a sentence that opens with a name gives it as a lead and carries on in html.
        const lead = why === 'floor-cleared' ? f.boss.charAt(0) : why === 'all-dead' ? 'N' : 'T';
        const lede = why === 'floor-cleared' ? html`${ui.ref('boss', f.boss.slice(1), { id: 'floor-cleared', know: 'world' })} fell on day ${f.day}.`
            : why === 'all-dead' ? 'obody in the realm is left to be asked for a turn.' : `he front floor’s boss has not fallen in ${WD().stalledAfterDays} days.`;
        const facts = why === 'floor-cleared'
            ? [['Floor', '1, the highest built'], ['It fell', `day ${f.day} in ${f.place}`], ['Called by', ui.ref('player', f.caller, { tier: 2 })], ['Last blow', ui.ref('player', f.lastBlow, { tier: 3 })], ['Dropped', html`${ui.item(f.drop)} <span class="detail">${f.dropTo}’s now</span>`]]
            : [['Rule', rule], ['Day', String(day)], ['Floor', '1']];
        return {
            title,
            shut: real ? 'end' : undefined,
            tone: 'battle',
            kind: `Day ${why === 'floor-cleared' ? f.day : day} · ${real ? 'the run has ended' : 'how this ending is told'}`,
            heading: title,
            plate,
            main: html`${ui.story(lead, { sm: true, key: 'story', rest: html`${lede} ${real ? 'No turn is asked of you now.' : 'Your run has not ended.'}` })}
                <div class="sect" data-key="record"><div class="lh"><span class="sc">What the world knows</span><span class="fine">the realm’s record</span></div>
                    <dl class="endfacts">${facts.map(([k, v]) => html`<div><dt>${k}</dt><dd>${v}</dd></div>`)}</dl></div>
                ${exit}`,
        };
    };

    // The history page is a separate file the engine writes from a whole run; it is not bundled (it holds what a person could not see).
    // Only a person still alive reaches this route (a fallen one is kept on the death screen and the realm, where the page opens as a note).
    G.views.history = () => ({
        title: 'The history page',
        kind: 'The realm',
        heading: 'The history page',
        plate: ui.plate({ scene: 'gates', tone: 'labyrinth', title: 'The history page', caption: 'Every day of the realm, as an observer reads it.', key: 'history', ph: 220, phc: 150 }),
        main: html`${ui.story('It opens after your own end.', { sm: true, key: 'story' })}${ui.line('realm', 'Back to the realm.', [], { hash: '#/realm', key: 'back' })}`,
    });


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



    // ---- while you were away: the day log, with the clock: time, what the policy did, what it cost ---------------------------------------------------------
    G.views.away = (s) => {
        const a = W(s).away;
        if (!a) return { title: 'While you were away', kind: 'Nothing while you were away', heading: 'While you were away', plate: ui.plate({ place: s.loc, ph: 220, phc: 150 }),
            main: html`${ui.story('Your standing policy has not acted for you.', { sm: true, key: 'story' })}${ui.line('here', 'Back to the place.', [], { hash: '#/here', key: 'back' })}` };
        const lapsed = s.messages.filter((m) => m.state === 'expired' && m.end !== null && m.end > a.t0 && m.end <= s.t);
        const open = s.messages.find((x) => x.state === 'proposed' && (x.end === null || x.end > s.t));
        const at = (t) => `${fmt.day(t) === fmt.day(a.t0) ? '' : `D${fmt.day(t)} `}${fmt.clock(t)}`;
        const rows = [];
        a.entries.forEach((e) => {
            if (e.walked) rows.push({ t: e.from, line: ui.line('travel', html`Walked to ${ui.place(e.loc)}`, [`${e.walked} min`], { sub: at(e.from), key: `away-w-${e.from}` }) });
            rows.push({ t: e.from + e.walked, line: ui.line('bed', html`Slept at ${ui.place(e.loc)} on ${e.bed === 'rough' ? 'the rough bed' : `a ${e.bed}`}`, [fmt.span(e.to - e.from - e.walked), ...(e.fee ? [{ text: `${e.fee} col`, tone: 'col' }] : [])], { sub: at(e.from + e.walked), key: `away-s-${e.from}` }) });
        });
        lapsed.forEach((m) => rows.push({ t: m.end, line: ui.line('messages', html`${ui.person(m.frm)}’s proposal lapsed`, [{ text: 'unanswered', tone: 'bad' }], { sub: at(m.end), key: `away-m-${m.id}` }) }));
        rows.sort((x, y) => x.t - y.t);
        const spent = a.col0 - s.col, hours = Math.round((a.t1 - a.t0) / 60);
        const lede = `Your decision clock ran out, so what you set for ${s.policy.lodging === 'rough' ? 'the rough bed' : `a ${s.policy.lodging}`} and your fights were done in your name: ${plural(hours, 'hour')} away.`;
        return {
            title: 'While you were away',
            kind: `${fmt.stamp(a.t0)} to ${fmt.stamp(a.t1)}`,
            heading: 'While you were away',
            plate: ui.plate({ place: s.loc, ph: 220, phc: 150 }),
            main: html`${ui.story(lede, { sm: true, key: 'story' })}
                <dl class="facts3 sfacts" data-key="facts"><div><dt>Hours away</dt><dd>${hours}</dd></div><div><dt>Health</dt><dd>${a.hp0} → ${s.hp}</dd></div><div><dt>Fatigue</dt><dd>${a.fatigue0} → ${s.fatigue}</dd></div><div><dt>Purse</dt><dd>${spent > 0 ? `−${spent}` : 'unchanged'}${spent > 0 ? html` <span class="u">col</span>` : ''}</dd></div></dl>
                ${open ? ui.fork({ say: html`${G.messageText(open)}.`, sub: open.end !== null ? `Answer by ${fmt.clock(open.end)}${fmt.day(open.end) !== fmt.day(s.t) ? ` on day ${fmt.day(open.end)}` : ''}. Nothing is held for you if you wait.` : 'Nothing is held for you if you wait.', answers: [
                    { label: 'Accept.', act: 'reply', args: { id: open.id, accept: true }, tone: 'good', primary: true }, { label: 'Refuse.', act: 'reply', args: { id: open.id, accept: false }, tone: 'muted' }] }) : ''}
                ${head('What the policy did', 'did-head')}${ui.pager(rows.map((x) => x.line), { key: 'away', noun: 'steps', title: 'The whole absence', all: 'The whole absence', render: (x) => x })}
                ${open ? '' : html`<div class="grid2" data-key="exits">${ui.line('here', 'Back to the place.', [], { hash: '#/here', first: true, key: 'back' })}${ui.line('policy', 'What acted.', [], { hash: '#/policy', key: 'policy' })}</div>`}`,
        };
    };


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

    // ---- waiting: what the policy will do and when, as the day log's next rows ---------------------------------------------------------------------------------
    G.views.waiting = (s) => {
        const plan = policyPlan(s), pol = s.policy;
        const bed = plan && (D().places[plan.to].beds.find((b) => b.bed === pol.lodging) || D().places[plan.to].beds[0]);
        const bedName = pol.lodging === 'rough' ? 'the rough bed' : `a ${pol.lodging}`;
        const at = (t) => `${fmt.day(t) === fmt.day(s.t) ? '' : `D${fmt.day(t)} `}${fmt.clock(t)}`;
        const rows = [];
        if (plan) {
            if (plan.walk) rows.push(ui.line('travel', html`Walk to ${ui.place(plan.to)}`, [`${plan.walk} min`], { sub: at(s.t), key: 'wait-walk' }));
            rows.push(ui.line('bed', html`Sleep at ${ui.place(plan.to)} on ${bedName}`, ['6 h', ...(bed && bed.col && pol.lodging !== 'rough' ? [{ text: `${bed.col} col`, tone: 'col' }] : [])], { sub: at(s.t + plan.walk), key: 'wait-sleep' }));
        } else rows.push(ui.line('wait', 'Wait where you stand', [], { sub: at(s.t), key: 'wait-here' }));
        s.messages.filter((m) => m.state === 'proposed' && (m.end === null || m.end > s.t)).slice(0, 3).forEach((m) => rows.push(ui.line('messages', html`${ui.person(m.frm)}’s proposal closes`, ['if unanswered, lapses'], { sub: m.end ? at(m.end) : '', cls: 'far', key: `wait-m-${m.id}` })));
        return {
            title: 'Waiting',
            kind: `${fmt.stamp(s.t)} · ${placeName(s.loc)}`,
            heading: html`Waiting ${ui.hint('The realm keeps its own clock\nOne minute of the realm is one minute of yours; closing the page changes nothing. If you do not answer when the decision clock runs out, your standing policy acts.')}`,
            plate: ui.plate({ place: s.loc, ph: 220, phc: 150 }),
            main: html`${ui.story(`If you do not answer, your standing policy will ${plan ? (plan.walk ? 'walk, then rest' : 'rest') : 'wait where you stand'}.`, { sm: true, key: 'story' })}
                <dl class="facts3 sfacts" data-key="facts"><div><dt>Drinks below</dt><dd>${pol.potion_below / 10}%</dd></div><div><dt>Leaves below</dt><dd>${pol.retreat_below / 10}%</dd></div><div><dt>Fights</dt><dd>${pol.fights === 'habit' ? 'by habit' : 'by hand'}</dd></div></dl>
                ${head('What the policy will do', 'steps-head')}${ui.pager(rows, { key: 'waiting', noun: 'steps', title: 'Steps', render: (x) => x })}
                <div class="grid2" data-key="waits">${ui.line('wait', 'Wait an hour.', [], { act: 'wait', args: { minutes: 60 }, first: true, key: 'wait-1' })}${ui.line('wait', 'Wait three hours.', [], { act: 'wait', args: { minutes: 180 }, key: 'wait-3' })}
                    <button type="button" class="go" data-do="expire" data-key="expire"><span class="ico">${ui.glyph('hold')}</span><span class="tx"><span class="ln">Let the clock run out.</span><span class="sub">your policy acts at once</span></span></button></div>`,
        };
    };
})();

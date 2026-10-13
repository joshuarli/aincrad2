/* views/world.js: the world screens, in the plain language of the rest of the game: a picture, a word, a tile.
   Screens:  map (the graph is the screen)  explore (one tile, one result card)  realm (the tower and the locked history page)  death and end (a name, one sentence,
             one button, the public record behind a tile)  history  away (a short strip of dated rows)  waiting (the one word for what the policy will do)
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
    const dealAgain = () => raw('<button type="button" class="btn" data-do="reset">Be dealt again</button>');


    // ---- the map: the graph in a bordered card, then every way you know as a table ---------------------------------------------------------------------
    G.views.map = (s, route) => {
        const g = ui.mapGraph(s), gates = s.stood.includes(0) ? D().gates : [];
        const rows = [];
        [...g.stood].sort((a, b) => (b === s.loc) - (a === s.loc) || a - b).forEach((id) => D().places[id].routes.forEach((r) => {
            const near = id === s.loc, has = !!D().places[r.to], been = g.stood.has(r.to);
            rows.push({ cls: near ? '' : 'muted', cells: [html`${ui.place(id)} to ${ui.place(r.to)}`, `${r.minutes} min`, ui.danger(G.believedDanger(s, r.to)), been ? `since day ${fmt.day(s.arrived[r.to] || s.t)}` : 'not been', near ? ui.btn('travel', { to: r.to }, 'Walk', { off: !has, tip: has ? undefined : 'A way you know, but the prototype has not captured what stands there.' }) : ''] });
        }));
        const known = rows.length + gates.length;
        if (gates.length) rows.push(['Gates to other floors ×' + gates.length, '', '', 'barred when last seen', ui.setUi({ gates: !ui.state.gates }, ui.state.gates ? 'Hide' : 'Try one')]);
        if (WD().explore[s.loc]) rows.push([html`Hidden ways near ${ui.place(s.loc)}`, '2 h', '', 'not known', ui.link('#/explore', 'Explore', { btn: true })]);
        return {
            title: 'The map',
            main: html`${ui.kind('Floor 1 · what you know of it')}
                <h1 class="display">Map ${ui.hint('The map\nOnly places you have stood in and the ways you know are drawn. A hollow place is one a way leads to and you have not been. Click a place to walk there.')}</h1>
                ${ui.facts([['Stood in', String(g.stood.size)], ['Ways known', String(known)], ['Gates', gates.length ? `${gates.length} barred` : 'none seen'], ['Standing in', placeName(s.loc)]])}
                ${G.failureBox(route)}
                <div class="w-frame">${ui.placeGraph(s, { walk: true, height: 300 })}</div>
                ${ui.table(['Way', 'Minutes', 'Danger', 'Standing', ''], rows, { align: 'lrlll', cls: 'ways' })}
                ${ui.state.gates && gates.length ? html`<div class="more-tray gates">${gates.map((x) => ui.verb(x.name, { glyph: 'gate', act: 'travel', args: { to: x.id }, off: true, cls: 'sm', tip: `${x.name}\nA gate to another floor, barred when last seen. Trying it shows the realm’s answer.` }))}</div>` : ''}`,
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
        if (!rows) {
            return { title: 'Explore', main: html`${ui.kind(`Floor 1 · ${p.name}`)}<h1 class="display">Explore ${ui.hint('Explore\nSearch nearby routes and hidden places, facing fewer encounters. It is for open ground outside the town.')}</h1>${G.failureBox(route)}${ui.now(`Nothing to search in ${p.name}.`, null, ui.link('#/map', 'Back to the map', { btn: true }))}` };
        }
        const log = (w.log || []).filter((x) => x.loc === s.loc), n = log.length;
        const worst = n ? Math.max(...log.map((x) => x.dmg)) : null;
        const finds = [];
        if (mine) {
            [...new Set(mine.foes)].forEach((k) => finds.push([ui.foe(k), 'met and brought down', `×${mine.foes.filter((x) => x === k).length}`]));
            mine.loot.forEach(([it, q]) => finds.push([ui.itemTile(it, { qty: q, size: 'sm' }), ui.item(it, { noIcon: true }), `×${q}`]));
            if (mine.vista) finds.push([ui.place(s.loc, { tip: `${mine.vista}\nA view at ${p.name}: a walk to it is now a pastime here.` }), `found ${mine.vista}`, '1']);
            finds.push(['Purse', 'col', ui.col(mine.col)], ['Experience', mine.levelUp ? `level ${mine.levelUp}` : 'XP', mine.xp ? `+${fmt.n(mine.xp)}` : 'none'], ['Damage', mine.wounds.length ? [...new Set(mine.wounds.map((x) => x.replace(/-/g, ' ')))].join(', ') : 'no wound', mine.dmg ? String(mine.dmg) : 'none']);
        }
        return {
            title: `Explore ${p.name}`,
            main: html`${ui.kind(`Floor 1 · ${p.name}`)}
                <h1 class="display">Explore ${ui.place(s.loc)} ${ui.danger(G.believedDanger(s, s.loc))} ${ui.hint('Explore\nSearch nearby routes and hidden places, facing fewer encounters. Its encounters are fought for you. Death here is permanent. Nothing is promised: a hidden way may not be there.')}</h1>
                ${ui.facts([['Takes', '2 hours'], ['Risk', worst === null ? 'not known' : `up to ${worst} damage`, worst ? 'bad' : 'muted'], ['Explored here', n ? plural(n, 'time') : 'never'], ['Health', `${s.hp} / ${s.hpMax}`]])}
                ${G.failureBox(route)}
                <div class="w-go">${ui.primary('explore', {}, 'Explore for two hours')}</div>
                ${mine ? html`<section><h2 class="sh">Found ${fmt.clock(mine.from)} to ${fmt.clock(mine.from + mine.minutes)}</h2>${ui.table(null, finds, { align: 'llr' })}</section>` : ''}
                ${n > 1 ? html`<section><h2 class="sh">Every time here</h2>${ui.table(['', 'Col', 'XP', 'Damage'], log.map((x, i) => [`${i + 1} · ${fmt.stamp(x.from)}`, x.col, x.xp ? `+${x.xp}` : '', x.dmg || '']), { align: 'lrrr' })}</section>` : ''}`,
        };
    };

    // ---- the realm: floors as a small table, the boss still to fall, the history page locked -------------------------------------------------------------------
    G.views.realm = (s) => {
        const raids = s.beliefs.filter((b) => b.startsWith('raid-meeting')).length, fallen = s.beliefs.filter((b) => b.startsWith('boss-fallen')).length;
        const gates = s.stood.includes(0) ? D().gates : [], g = ui.mapGraph(s);
        const boss = html`${raids ? `${plural(raids, 'raid call')} heard` : 'not heard of'} <span class="detail">still to fall</span>`;
        const floors = [[html`<b>1</b>`, html`open · ${plural(g.stood.size, 'place')} walked`, boss, ''],
            ['Above', gates.length ? `barred when last seen · ${gates.length} gates` : 'no way up known', '', gates.length ? ui.setUi({ gates: !ui.state.gates }, ui.state.gates ? 'Hide' : 'Gates') : '']];
        return {
            title: 'The realm',
            main: html`${ui.kind('The realm · as you know it')}
                <h1 class="display">Aincrad ${ui.hint('The realm as you know it\nOnly what you have seen or been told. What nobody has told you is left blank. The only way out is to clear all one hundred floors.')}</h1>
                ${ui.facts([['Day', String(fmt.day(s.t))], ['Floors walked', '1'], ['Bosses fallen, heard', String(fallen)], ['Of those you knew, fallen', '0']])}
                ${ui.table(['Floor', 'State', 'Boss', ''], floors, { align: 'lll', cls: 'floors' })}
                ${ui.state.gates && gates.length ? html`<div class="more-tray gates">${gates.map((x) => ui.verb(x.name, { glyph: 'gate', off: true, cls: 'sm', tip: `${x.name}\nA gate to another floor, barred when last seen.` }))}</div>` : ''}
                <section>${ui.table(null, [
                    [html`${ui.glyph('realm')} The history page`, s.dead ? 'every day of the realm, as an observer reads it' : 'tells what you could not have known', s.dead ? ui.setUi({ worldCard: ui.state.worldCard === 'history' ? null : 'history' }, 'Open') : raw('<span class="btn quiet off" data-tip="Locked\nThe history page opens only after you have fallen.">Locked until your end</span>')],
                    [html`${ui.glyph('leave')} How a run ends`, Object.entries(ENDINGS).map(([k, [t]], i) => html`${i ? ' · ' : ''}${ui.link(`#/end?why=${k}`, t)}`), '']], { align: 'llr' })}
                ${s.dead ? endCard('history', html`<p class="detail">The engine writes it as one file from a finished run; the prototype does not bundle one.</p>`) : ''}</section>`,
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



    // ---- the end of a life, and how a run ends: when and where, one sentence, the public record as a compact table, one primary button ----------------
    const endCard = (key, body) => (ui.state.worldCard === key ? body : '');
    const worldRow = (key, text, body) => html`<section>${ui.table(null, [[html`${ui.glyph('realm')} What the world knows`, text, ui.setUi({ worldCard: ui.state.worldCard === key ? null : key }, ui.state.worldCard === key ? 'Hide' : 'Show')]], { align: 'llr' })}${endCard(key, body)}</section>`;
    G.views.death = (s) => {
        const d = s.dead || {}, name = ME(), by = d.by || null, kind = by && Object.keys(D().foes).find((k) => D().foes[k].name === by);
        const lived = Math.round(((d.t || s.t) - D().start.t) / 60), r = WD().record;
        const me = ui.ref('player', name, { id: D().me.id, tier: 0, gone: true });
        return {
            bare: true, title: name,
            main: html`<article class="endpage w-end">${ui.kind(`${fmt.stamp(d.t || s.t)} · ${placeName(d.where)}`)}<h1 class="display">${me}</h1>
                <p class="lede">Fell${by ? html` to ${kind ? ui.foe(kind) : by}` : ''}${d.where !== undefined ? html` at ${ui.place(d.where)}` : ''}, ${lived < 1 ? 'in the first hour' : `${plural(lived, 'hour')} in`}, at level ${d.level || s.level}.</p>
                ${worldRow('death', 'the realm’s public record of a life', ui.table(null, [[ui.ref('player', r.name, { id: 'record', know: 'world', tier: 3, gone: true }), `fell day ${r.day} to ${r.foeName.toLowerCase()}s in ${r.place}`], ['Mourned by', String(r.mourned)], ['Wakes kept', String(r.wakes)], [html`Left to ${ui.ref('player', r.leftTo, { tier: 2 })}`, r.left]], { align: 'll' }))}
                <div class="w-actions">${dealAgain()}</div></article>`,
        };
    };


    const ENDINGS = {
        'floor-cleared': ['Floor 1 is cleared', 'The boss of the front floor fell.'],
        'all-dead': ['No one is left', 'Every person in the realm has died.'],
        stalled: ['The front stalled', 'The boss of the front floor did not fall within 120 days of its opening for the first floor, 75 for each after.'],
    };

    G.views.end = (s, route) => {
        const why = route.query.why || (W(s).ended && W(s).ended.why) || null, f = WD().floorCleared, real = !!(W(s).ended || s.dead);
        const exit = real ? dealAgain() : ui.link('#/realm', 'Back to the realm', { btn: true, quiet: false });
        if (!why || !ENDINGS[why]) return { bare: true, title: 'The run', main: html`<article class="endpage w-end">${ui.kind(fmt.stamp(s.t))}<h1 class="display">The run goes on</h1><p class="lede">No ending has been told to you.</p><div class="w-actions">${exit}</div></article>` };
        const [title, rule] = ENDINGS[why], day = fmt.day(s.t);
        const lede = why === 'floor-cleared' ? html`${ui.ref('boss', f.boss, { id: 'floor-cleared', know: 'world' })} fell on day ${f.day}.`
            : why === 'all-dead' ? 'Nobody in the realm is left to be asked for a turn.' : `The front floor’s boss has not fallen in ${WD().stalledAfterDays} days.`;
        const table = why === 'floor-cleared'
            ? ui.table(null, [['Floor', '1, the highest built'], ['It fell', `day ${f.day} in ${f.place}`], ['Called by', ui.ref('player', f.caller, { tier: 2 })], ['Last blow', ui.ref('player', f.lastBlow, { tier: 3 })], ['Dropped', html`${ui.item(f.drop)} <span class="detail">${f.dropTo}’s now</span>`]], { align: 'll' })
            : ui.table(null, [['Rule', rule], ['Day', String(day)], ['Floor', '1']], { align: 'll' });
        return {
            bare: true, title,
            main: html`<article class="endpage w-end">${ui.kind(`Day ${why === 'floor-cleared' ? f.day : day} · ${real ? 'the run has ended' : 'how this ending is told'}`)}<h1 class="display">${title}</h1>
                <p class="lede">${lede} ${real ? 'No turn is asked of you now.' : 'Your run has not ended.'}</p>
                ${worldRow('end', 'the realm’s record', table)}
                <div class="w-actions">${exit}</div></article>`,
        };
    };

    // The history page is a separate file the engine writes from a whole run; it is not bundled (it holds what a person could not see).
    G.views.history = (s) => ({
        bare: !!s.dead, title: 'The history page',
        main: s.dead ? html`<article class="endpage w-end"><h1 class="display">The history page</h1><p class="lede">The engine writes it as one file from a finished run; the prototype does not bundle one.</p><div class="w-actions"><a class="btn quiet" href="#/death">Back</a>${dealAgain()}</div></article>`
            : html`${ui.kind('The realm')}<h1 class="display">The history page</h1>${ui.now('It opens after your own end.', null, ui.link('#/realm', 'Back to the realm', { btn: true }))}`,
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
        if (!a) return { title: 'While you were away', main: html`${ui.kind('Nothing while you were away')}<h1 class="display">While you were away</h1>${ui.now('Your standing policy has not acted for you.', null, ui.link('#/here', 'Back to the place', { btn: true }))}` };
        const lapsed = s.messages.filter((m) => m.state === 'expired' && m.end !== null && m.end > a.t0 && m.end <= s.t);
        const open = s.messages.find((x) => x.state === 'proposed' && (x.end === null || x.end > s.t));
        const at = (t) => `${fmt.day(t) === fmt.day(a.t0) ? '' : `D${fmt.day(t)} `}${fmt.clock(t)}`;
        const rows = [];
        a.entries.forEach((e) => {
            if (e.walked) rows.push({ t: e.from, cells: [at(e.from), html`${ui.glyph('travel')} Walked to ${ui.place(e.loc)}`, `${e.walked} min`] });
            rows.push({ t: e.from + e.walked, cells: [at(e.from + e.walked), html`${ui.glyph('bed')} Slept at ${ui.place(e.loc)} on ${e.bed === 'rough' ? 'the rough bed' : `a ${e.bed}`}`, html`${fmt.span(e.to - e.from - e.walked)}${e.fee ? html` · ${ui.col(e.fee)}` : ''}`] });
        });
        lapsed.forEach((m) => rows.push({ t: m.end, cls: 'lapsed', cells: [at(m.end), html`${ui.glyph('messages')} ${ui.person(m.frm)}’s proposal lapsed`, 'unanswered'] }));
        rows.sort((x, y) => x.t - y.t);
        const spent = a.col0 - s.col;
        return {
            title: 'While you were away',
            main: html`${ui.kind(`${fmt.stamp(a.t0)} to ${fmt.stamp(a.t1)}`)}
                <h1 class="display">While you were away ${ui.hint(`Your standing policy acted\nThe decision clock ran out, so what you set for ${s.policy.lodging === 'rough' ? 'the rough bed' : `a ${s.policy.lodging}`} and your fights was done in your name.`)}</h1>
                ${ui.facts([['Hours away', String(Math.round((a.t1 - a.t0) / 60))], ['Health', `${a.hp0} → ${s.hp}`, 'good'], ['Fatigue', `${a.fatigue0} → ${s.fatigue}`], ['Purse', spent > 0 ? `−${spent} col` : 'unchanged', spent > 0 ? 'col' : 'muted']])}
                ${open ? ui.now(html`${G.messageText(open)}. ${open.end !== null ? ui.hint(`Answer by ${fmt.clock(open.end)}${fmt.day(open.end) !== fmt.day(s.t) ? ` on day ${fmt.day(open.end)}` : ''}\nNothing is held for you if you wait.`) : ''}`, null, html`${ui.primary('reply', { id: open.id, accept: true }, 'Accept')}${ui.btn('reply', { id: open.id, accept: false }, 'Refuse')}`) : ''}
                <section>${ui.table(['Time', 'What the policy did', 'Result'], rows.slice(-6), { align: 'llr', cls: 'daylog-rows' })}</section>
                ${open ? '' : html`<div class="w-go">${ui.link('#/here', 'Back to the place', { btn: true, quiet: false })} ${ui.link('#/policy', 'What acted', { btn: true })}</div>`}`,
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
            if (plan.walk) rows.push([at(s.t), html`${ui.glyph('travel')} Walk to ${ui.place(plan.to)}`, `${plan.walk} min`]);
            rows.push([at(s.t + plan.walk), html`${ui.glyph('bed')} Sleep at ${ui.place(plan.to)} on ${bedName}`, html`6 h${bed && bed.col && pol.lodging !== 'rough' ? html` · ${ui.col(bed.col)}` : ''}`]);
        } else rows.push([at(s.t), html`${ui.glyph('wait')} Wait where you stand`, '']);
        s.messages.filter((m) => m.state === 'proposed' && (m.end === null || m.end > s.t)).slice(0, 3).forEach((m) => rows.push({ cls: 'muted', cells: [m.end ? at(m.end) : '', html`${ui.glyph('messages')} ${ui.person(m.frm)}’s proposal closes`, 'if unanswered, lapses'] }));
        return {
            title: 'Waiting',
            main: html`${ui.kind(`${fmt.stamp(s.t)} · ${placeName(s.loc)}`)}
                <h1 class="display">Waiting ${ui.hint('The realm keeps its own clock\nOne minute of the realm is one minute of yours; closing the page changes nothing. If you do not answer when the decision clock runs out, your standing policy acts.')}</h1>
                ${ui.facts([['If no answer', plan ? (plan.walk ? 'walk, then rest' : 'rest') : 'wait'], ['Drinks below', `${pol.potion_below / 10}%`], ['Leaves below', `${pol.retreat_below / 10}%`], ['Fights', pol.fights === 'habit' ? 'by habit' : 'by hand']])}
                <section>${ui.table(['When', 'What the policy will do', 'Cost'], rows, { align: 'llr', cls: 'daylog-rows' })}</section>
                <div class="w-go">${ui.btn('wait', { minutes: 60 }, 'Wait an hour')} ${ui.btn('wait', { minutes: 180 }, 'Wait three hours')} <button type="button" class="btn quiet" data-do="expire">Let the clock run out</button></div>`,
        };
    };
})();

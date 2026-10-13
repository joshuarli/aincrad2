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

    // ---- the map: the graph is the screen. A place you can walk to is a node to click; a place not been is hollow; the gates stand barred. ----------
    G.views.map = (s, route) => {
        const gates = s.stood.includes(0) ? D().gates : [];
        return {
            title: 'The map',
            main: html`<h1 class="display">Map ${ui.hint('The map\nOnly places you have stood in and the ways you know are drawn. A hollow place is one a way leads to and you have not been. Click a place to walk there.')}</h1>
                ${G.failureBox(route)}
                ${ui.placeGraph(s, { walk: true, height: 440 })}
                ${ui.state.gates && gates.length ? html`<div class="more-tray">${gates.map((g) => ui.verb(g.name, { glyph: 'gate', act: 'travel', args: { to: g.id }, cost: 'barred', cls: 'sm', tip: `${g.name}\nA gate from the town. Trying it shows the refusal; nothing is spent.` }))}</div>` : ''}`,
            right: html`<div class="vgrid">${ui.verb('Explore', { glyph: 'explore', hash: '#/explore', cost: '2 h', tip: 'Explore\nSearch nearby routes and hidden places, facing fewer encounters.' })}</div>`,
        };
    };

    // ---- explore: one tile, one result card ---------------------------------------------------------------------------------------------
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
        if (!rows) {
            return { title: 'Explore', main: html`<h1 class="display">Explore ${ui.hint('Explore\nSearch nearby routes and hidden places, facing fewer encounters. It is for open ground outside the town.')}</h1>${G.failureBox(route)}${ui.now(`Nothing to search in ${p.name}.`, null, ui.link('#/map', 'Back to the map', { btn: true }))}`, right: ui.minimap(s) };
        }
        const n = w.explored[s.loc] || 0, uniq = [...new Set(mine ? mine.foes : [])];
        return {
            title: `Explore ${p.name}`,
            main: html`<h1 class="display">${ui.place(s.loc)} ${ui.danger(G.believedDanger(s, s.loc))} ${ui.hint('Explore\nSearch nearby routes and hidden places, facing fewer encounters. Two hours; its encounters are fought for you. Death here is permanent. Nothing is promised: a hidden way may not be there.')}</h1>
                ${G.failureBox(route)}
                <div class="vgrid">${ui.verb('Explore', { glyph: 'explore', act: 'explore', args: {}, primary: true, cost: '2 h', tip: `Explore\n${n ? `You have explored here ${plural(n, 'time')}.` : 'You have not explored here, so you cannot say what it costs.'}` })}</div>
                ${mine ? ui.card({ head: `${fmt.clock(mine.from)} to ${fmt.clock(mine.from + mine.minutes)}`, glyph: 'explore', aside: mine.levelUp ? ui.badge(`level ${mine.levelUp}`, { tone: 'good' }) : '' }, html`
                    <div class="w-tiles">${uniq.map((k) => ui.foeTile(k, { badge: mine.foes.filter((x) => x === k).length > 1 ? `×${mine.foes.filter((x) => x === k).length}` : '' }))}${mine.loot.map(([it, q]) => ui.itemTile(it, { qty: q }))}</div>
                    <div class="w-chips">${ui.badge(`${fmt.n(mine.col)} col`, { tone: 'col' })}${mine.xp ? ui.badge(`+${fmt.n(mine.xp)} XP`, { tone: 'xp' }) : ''}${mine.dmg ? ui.badge(`${mine.dmg} damage`, { tone: 'bad' }) : ''}${mine.wounds.length ? ui.badge(`${mine.wounds.length} hurt`, { tone: 'bad', tip: [...new Set(mine.wounds.map((x) => x.replace(/-/g, ' ')))].join(', ') }) : ''}${mine.vista ? ui.badge(`found ${mine.vista}`, { tone: 'good', tip: `${mine.vista}\nA view at ${p.name}: a walk to it is now a pastime here.` }) : ''}</div>`) : ''}`,
            right: html`${s.injuries.length ? html`<section class="module">${ui.body(s.injuries)}</section>` : ''}${ui.minimap(s)}`,
        };
    };

    // ---- the realm: a small tower. Floor 1 stands on the ground; the gates above are barred; the boss to fall is a tile; the history page is a locked row. ---------
    G.views.realm = (s) => {
        const raids = s.beliefs.filter((b) => b.startsWith('raid-meeting')).length, fallen = s.beliefs.filter((b) => b.startsWith('boss-fallen')).length;
        const gates = s.stood.includes(0) ? D().gates : [];
        const g = ui.mapGraph(s);
        return {
            title: 'The realm',
            main: html`<h1 class="display">Aincrad ${ui.hint('The realm as you know it\nOnly what you have seen or been told. What nobody has told you is left blank. The only way out is to clear all one hundred floors.')}</h1>
                <div class="w-tower" role="img" aria-label="Floors, from the highest you know of down to the one you stand on">
                    <div class="w-floors above">${gates.length ? gates.map((x) => html`<span class="w-floor gate" data-hover="place:${x.id}" data-kind="place" tabindex="0">${ui.glyph('gate')}</span>`) : html`<span class="w-floor gate off" data-tip="Floors above\nYou know no way up.">${ui.glyph('gate')}</span>`}</div>
                    <div class="w-floors here"><span class="w-floor now">${ui.glyph('here')}<b>1</b><small>${plural(g.stood.size, 'place')}</small></span>
                        ${ui.verb('The boss', { glyph: 'strike', off: true, cost: raids ? `${raids} calls heard` : 'not heard', tip: `The boss to fall\n${raids ? `You have heard ${plural(raids, 'raid call')}.` : 'You have heard of no boss and no raid.'}\n${fallen ? `${plural(fallen, 'boss')} heard fallen.` : 'You have heard of none that fell.'}` })}</div></div>
                <div class="vgrid">${s.dead ? ui.verb('History page', { glyph: 'realm', set: { worldCard: ui.state.worldCard === 'history' ? null : 'history' }, on: ui.state.worldCard === 'history', cost: 'open' }) : ui.verb('History page', { glyph: 'realm', off: true, cost: 'locked', tip: 'Locked\nThe history page tells what you could not have known, so it opens only after your own end.' })}${ui.moreTile('realm')}</div>
                ${s.dead ? endCard('history', ui.card({ head: 'The history page', glyph: 'realm' }, html`<p class="detail">The engine writes it as one file from a finished run; the prototype does not bundle one.</p>`)) : ''}
                ${ui.moreTray('realm', Object.entries(ENDINGS).map(([k, [t, text]]) => ({ label: t, glyph: 'leave', hash: `#/end?why=${k}`, tip: `${t}\n${text}` })))}`,
            right: ui.minimap(s),
        };
    };

    // ui.know.world: the hover card and sheet of what the world keeps (a boss, a life's public record). Pack text only; nothing the person did not read at the end.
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

    // ---- the end of a life, and how a run ends: a name, one sentence, one button; the public record is a card behind a tile ---------------------------------
    const endCard = (key, body) => (ui.state.worldCard === key ? body : '');
    const worldTile = (key) => ui.verb('What the world knows', { glyph: 'realm', set: { worldCard: ui.state.worldCard === key ? null : key }, on: ui.state.worldCard === key, tip: 'What the world knows\nThe realm’s public record. It is not something you knew.' });
    G.views.death = (s) => {
        const d = s.dead || {}, name = ME(), by = d.by || null, kind = by && Object.keys(D().foes).find((k) => D().foes[k].name === by);
        const lived = Math.round(((d.t || s.t) - D().start.t) / 60), r = WD().record;
        const me = ui.ref('player', name, { id: D().me.id, tier: 0, gone: true });
        return {
            bare: true, title: name,
            main: html`<article class="endpage w-end"><h1 class="display">${me}</h1>
                <p class="lede">Fell${by ? html` to ${kind ? ui.foe(kind) : by}` : ''}${d.where !== undefined ? html` at ${ui.place(d.where)}` : ''} on day ${fmt.day(d.t || s.t)}, ${lived < 1 ? 'in the first hour' : `${plural(lived, 'hour')} in`}, at level ${d.level || s.level}.</p>
                <div class="w-actions">${dealAgain()}${worldTile('death')}</div>
                ${endCard('death', ui.card({ head: ui.ref('player', r.name, { id: 'record', know: 'world', tier: 3, gone: true }), glyph: 'realm', aside: ui.badge(`day ${r.day}`) }, html`<p class="detail">Fell to ${ui.ref('monster', r.foeName.toLowerCase(), { icon: r.foe, tip: r.foeName })} in ${ui.ref('place', r.place)}. Mourned by ${ui.badge(String(r.mourned))}, ${plural(r.wakes, 'wake')} kept; ${ui.ref('player', r.leftTo, { tier: 2 })} was left ${r.left}.</p>`))}</article>`,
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
        if (!why || !ENDINGS[why]) return { bare: true, title: 'The run', main: html`<article class="endpage w-end"><h1 class="display">The run goes on</h1><p class="lede">No ending has been told to you.</p><div class="w-actions">${exit}</div></article>` };
        const [title, rule] = ENDINGS[why], day = fmt.day(s.t);
        const lede = why === 'floor-cleared' ? html`${ui.ref('boss', f.boss, { id: 'floor-cleared', know: 'world' })} fell on day ${f.day}.`
            : why === 'all-dead' ? 'Nobody in the realm is left to be asked for a turn.' : `Day ${day}: the front floor’s boss has not fallen in ${WD().stalledAfterDays} days.`;
        return {
            bare: true, title,
            main: html`<article class="endpage w-end"><h1 class="display">${title}</h1><p class="lede">${lede} ${real ? 'No turn is asked of you now.' : ui.hint('How this ending is told\nYour run has not ended. It comes: ' + rule)}</p>
                <div class="w-actions">${exit}${worldTile('end')}</div>
                ${endCard('end', ui.card({ head: title, glyph: 'realm' }, why === 'floor-cleared'
                    ? html`<p class="detail">In the fifth march ${ui.ref('player', f.caller, { tier: 2 })} called, ${ui.ref('player', f.lastBlow, { tier: 3 })} struck the last blow, and ${ui.itemTile(f.drop, { icon: f.dropIcon, rarity: 'epic', size: 'sm' })} was ${f.dropTo}’s.</p>`
                    : html`<p class="detail">${rule}</p>`))}</article>`,
        };
    };

    // The history page is a separate file the engine writes from a whole run; it is not bundled (it holds what a person could not see).
    G.views.history = (s) => ({
        bare: !!s.dead, title: 'The history page',
        main: s.dead ? html`<article class="endpage w-end"><h1 class="display">The history page</h1><p class="lede">The engine writes it as one file from a finished run; the prototype does not bundle one.</p><div class="w-actions"><a class="btn quiet" href="#/death">Back</a>${dealAgain()}</div></article>`
            : html`<h1 class="display">The history page</h1>${ui.now('It opens after your own end.', null, ui.link('#/realm', 'Back to the realm', { btn: true }))}`,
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


    // ---- while you were away: a short strip of dated rows, then what waits ---------------------------------------------------------------------------
    G.views.away = (s) => {
        const a = W(s).away;
        if (!a) return { title: 'While you were away', main: html`<h1 class="display">While you were away</h1>${ui.now('Your standing policy has not acted for you.', null, ui.link('#/here', 'Back to the place', { btn: true }))}`, right: ui.minimap(s) };
        const lapsed = s.messages.filter((m) => m.state === 'expired' && m.end !== null && m.end > a.t0 && m.end <= s.t);
        const open = s.messages.find((x) => x.state === 'proposed' && (x.end === null || x.end > s.t));
        const rows = [];
        a.entries.forEach((e) => {
            if (e.walked) rows.push({ t: e.from, glyph: 'travel', body: html`Walked to ${ui.place(e.loc)} <span class="detail">${e.walked} min</span>` });
            rows.push({ t: e.from + e.walked, glyph: 'bed', body: html`Slept at ${ui.place(e.loc)} <span class="detail">${fmt.span(e.to - e.from - e.walked)}${e.fee ? ` · ${e.fee} col` : ''}</span>` });
        });
        lapsed.forEach((m) => rows.push({ t: m.end, glyph: 'messages', lapsed: true, body: html`${ui.person(m.frm)}’s proposal lapsed` }));
        rows.sort((x, y) => x.t - y.t);
        const spent = a.col0 - s.col;
        return {
            title: 'While you were away',
            main: html`<h1 class="display">While you were away ${ui.hint(`Your standing policy acted\nThe decision clock ran out, so what you set for ${s.policy.lodging === 'rough' ? 'the rough bed' : `a ${s.policy.lodging}`} and your fights was done in your name.`)}</h1>
                <div class="w-chips">${ui.badge(`${Math.round((a.t1 - a.t0) / 60)} h`, { tip: `${fmt.stamp(a.t0)} to ${fmt.stamp(a.t1)}` })}${spent > 0 ? ui.badge(`${spent} col`, { tone: 'col', tip: 'Spent while you were away' }) : ''}${lapsed.length ? ui.badge(`${lapsed.length} lapsed`, { tone: 'bad' }) : ''}</div>
                <div class="w-strip2">${rows.slice(-5).map((r) => html`<div class="w-arow${r.lapsed ? ' lapsed' : ''}"><span class="when">${fmt.clock(r.t)}</span>${ui.glyph(r.glyph)}<span>${r.body}</span></div>`)}</div>
                ${open ? ui.now(html`${G.messageText(open)}. ${open.end !== null ? ui.hint(`Answer by ${fmt.clock(open.end)}${fmt.day(open.end) !== fmt.day(s.t) ? ` on day ${fmt.day(open.end)}` : ''}\nNothing is held for you if you wait.`) : ''}`, null, html`${ui.primary('reply', { id: open.id, accept: true }, 'Accept')}${ui.btn('reply', { id: open.id, accept: false }, 'Refuse')}`)
                    : html`<div class="vgrid">${ui.verb('Back to the place', { glyph: 'here', hash: '#/here', primary: true })}${ui.verb('What acted', { glyph: 'policy', hash: '#/policy', tip: `Your policy\nDrinks below ${s.policy.potion_below / 10}%, leaves below ${s.policy.retreat_below / 10}%. Fights ${s.policy.fights === 'habit' ? 'by habit' : 'by hand'}.` })}</div>`}`,
            right: ui.minimap(s),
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
    // ---- waiting: the one word for what the policy will do. The decision clock itself lives in the strip. --------------------------------------------------
    G.views.waiting = (s) => {
        const plan = policyPlan(s), pol = s.policy;
        const word = plan ? (plan.walk ? 'Walk, then rest' : 'Rest') : 'Wait', glyph = plan ? (plan.walk ? 'travel' : 'bed') : 'wait';
        const bed = plan && (D().places[plan.to].beds.find((b) => b.bed === pol.lodging) || D().places[plan.to].beds[0]);
        const proposals = s.messages.filter((m) => m.state === 'proposed' && (m.end === null || m.end > s.t));
        return {
            title: 'Waiting',
            main: html`<h1 class="display">Waiting ${ui.hint('The realm keeps its own clock\nOne minute of the realm is one minute of yours; closing the page changes nothing. If you do not answer when the decision clock runs out, your standing policy acts.')}</h1>
                ${ui.card({ head: 'If no answer comes', glyph: 'policy', tip: `Your standing policy\n${plan ? `${plan.walk ? `Walks to ${placeName(plan.to)} (${fmt.span(plan.walk)}), then ` : ''}rests six hours on ${pol.lodging === 'rough' ? 'the rough bed' : `a ${pol.lodging}`}${bed && bed.col && pol.lodging !== 'rough' ? `, ${bed.col} col` : ''}.` : 'It has no inn to walk to.'}\nIn a fight: drinks below ${pol.potion_below / 10}%, leaves below ${pol.retreat_below / 10}%.` }, html`<div class="w-word">${ui.glyph(glyph)}<b>${word}</b></div>`)}
                <div class="vgrid">${ui.verb('Wait', { glyph: 'wait', act: 'wait', args: { minutes: 60 }, cost: '1 h' })}${ui.verb('Wait', { glyph: 'wait', act: 'wait', args: { minutes: 180 }, cost: '3 h' })}${raw(`<button type="button" class="vtile" data-do="expire"><span class="vg">${ui.glyph('hold')}</span><span class="vn">Let it run out</span><span class="vc"></span></button>`)}</div>`,
            right: html`${proposals.length ? html`<div class="chips">${proposals.slice(0, 3).map((m) => ui.personChip(m.frm, { word: m.end ? `until ${fmt.clock(m.end)}` : 'open' }))}</div>` : ''}${ui.minimap(s)}`,
        };
    };
})();

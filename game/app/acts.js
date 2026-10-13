/* acts.js: the rules of the core loop, as acts. Every outcome here is a row of G.data (captured from real runs of the pack,
   see data.js's header) picked by a seeded counter; nothing is computed that the pack did not print.

   Acts: take-seat, travel {to}, hunt {hours:1}, battle-move {ability, aim}, rest {hours, heal}, standing-policy {},
         wait {minutes}, reply {id, accept}, set-policy {fights|encounters|lodging|potion_below|retreat_below}, dismiss {}.
   A fight is a state of the person (s.fight) with its own contract; see startFight. Read state.js first.
*/
(function () {
    'use strict';
    const G = window.G, D = () => G.data;
    const name = (id) => (D().places[id] ? D().places[id].name : D().names[id] || `place ${id}`);
    const ME = () => D().me.name;
    const stamp = (s) => G.fmt.clock(s.t);

    // ---- take the seat ----------------------------------------------------------------------------------------
    G.defineAct('take-seat', (s, args, api) => {
        s.seat = true;
        api.feed(`${ME()} takes the seat at ${name(s.loc)}.`, 'event');
        return { route: '#/here' };
    });

    // ---- travel -----------------------------------------------------------------------------------------------
    G.defineAct('travel', (s, args, api) => {
        const to = Number(args.to);
        const here = D().places[s.loc];
        const gate = s.loc === 0 && D().gates.find((g) => g.id === to);
        if (gate) throw api.fail('route-barred', `The way to ${gate.name} is barred. You did not move.`, `It is there and has not opened. It is still ${stamp(s)}; nothing was spent.`);
        const way = here.routes.find((r) => r.to === to);
        if (!way) throw api.fail('unknown-route', `You know no way from ${here.name} to ${name(to)}.`, 'Nothing was spent.');
        if (!D().places[to]) throw api.fail('not-allowed-here', `${name(to)} is a way you know, but the prototype has not captured what stands there.`, 'It stays on the map as a place you have not stood in. Nothing was spent.');
        const first = !s.stood.includes(to);
        s.loc = to; s.fatigue = Math.min(1000, s.fatigue + Math.round(way.minutes * 0.6));
        if (first) { s.stood.push(to); }
        D().places[to].routes.forEach((r) => { if (!s.knownWays.includes(r.to)) s.knownWays.push(r.to); });
        const learned = first ? D().places[to].learned : [];
        api.learn(learned);
        s.arrived[to] = s.arrived[to] || s.t + way.minutes;
        const ups = first ? api.gainXp(80) : [];
        s.result = null;
        const text = `Walked to ${name(to)}, ${G.fmt.span(way.minutes)}${first ? ', +80 XP for a place new to you' : ''}.`;
        return { minutes: way.minutes, route: '#/here', feed: text, kind: 'travel', journal: `${ME()} reached ${name(to)}.`, ...(ups.length ? { feed: `${text} Level ${ups[ups.length - 1]}.` } : {}) };
    });

    // ---- hunt -------------------------------------------------------------------------------------------------
    function huntEntry(loc, n) {
        const table = D().hunts[loc];
        // After the captured hours the same ground pays what its last hours paid: the pack's takes thin out, they do not end.
        return table[n < table.length ? n : table.length - 6 + ((n - table.length) % 6)];
    }
    G.defineAct('hunt', (s, args, api) => {
        const here = D().places[s.loc], table = D().hunts[s.loc];
        const hours = args.hours === undefined ? 1 : Number(args.hours);
        if (!table) throw api.fail('not-allowed-here', here.landmarks.length || here.inn ? `There is nothing to hunt in ${here.name}.` : `The prototype has no hunting captured at ${here.name}.`);
        if (hours !== 1) throw api.fail('invalid-params', 'The realm took one hour at a time when this was captured: a longer hunt answered invalid-params.', 'Hunt an hour, then hunt again.');
        const n = s.counters.hunt[s.loc] || 0;
        s.counters.hunt[s.loc] = n + 1;
        const entry = huntEntry(s.loc, n);
        const foes = D().huntFoes[s.loc], foe = foes[n % foes.length];
        s.hunt = { loc: s.loc, n, entry, foe, startedAt: s.t };
        s.result = null;
        if (entry.won > 0 && s.policy.fights === 'by-hand') { startFight(s, api, foe); return { route: '#/fight' }; }
        // Fights by habit: the standing policy fought it; what it did is the captured hour.
        const left = entry.events.includes('retreated');
        return settle(s, api, { entry, foe, dmg: entry.dmg, outcome: entry.won > 0 ? (left ? 'left' : 'won') : 'none', habit: true, injuries: entry.inj });
    });

    // What a fight sheet tells: the outcome and, for a fight fought by hand, each round (the move, whether it landed, what it wounded, what it cost).
    function fightRecord(h, f, foeName, place) {
        const rec = { foe: h.foe, name: foeName, place, outcome: h.outcome, habit: !!h.habit, dmg: h.dmg };
        if (f) {
            rec.bands = f.bands; rec.foeHp = f.foeHp; rec.vit = [f.vit0, f.vit, f.vmax];
            rec.rounds = f.rounds.map((r) => { const me = r.lines[0], th = r.lines[1]; return [me.ability, me.aim, me.landed ? 1 : 0, me.wounds.map((w) => w.part), me.heal || 0, th && th.dmg ? th.dmg : 0, th && th.hurt ? th.hurt.map((x) => x.part) : []]; });
        }
        return rec;
    }

    function settle(s, api, h) {
        const { entry } = h;
        const won = h.outcome === 'won';
        const before = { hp: s.hp, fatigue: s.fatigue, xp: s.xp, level: s.level, col: s.col, wear: s.weaponWear };
        const end = s.t + entry.minutes;
        const ups = won ? api.gainXp(entry.xp) : [];
        s.hp = ups.length ? s.hpMax : Math.max(0, s.hp - h.dmg);
        if (won) { s.col += entry.col; entry.loot.forEach(([item, qty]) => api.give(item, qty)); }
        s.fatigue = Math.min(1000, s.fatigue + entry.fat);
        const hurt = (h.injuries || []).map(([part, severity, wound, rel]) => ({ part, severity, wound, mendsAt: end + rel }));
        hurt.forEach((i) => { if (!s.injuries.some((x) => x.part === i.part && x.wound === i.wound)) s.injuries.push(i); });
        s.weaponWear = Math.max(0, s.weaponWear - (entry.wear || 0));
        if (h.foe && !s.met.includes(h.foe)) s.met.push(h.foe);
        // The first win on a ground teaches what the ground gives (the words the client printed then).
        const seen = (s.counters.hunted = s.counters.hunted || {});
        const first = won && !seen[s.loc];
        if (first) seen[s.loc] = 1;
        const learned = first ? (D().words[s.loc === 5 ? 'east' : 'west'] || []).filter((l) => l.startsWith('learned ')).map((l) => l.replace(/^learned /, '')) : [];
        api.learn(learned);
        const foeName = h.foe ? D().foes[h.foe].name : null;
        const place = name(s.loc);
        const lines = [];
        if (h.outcome === 'won') lines.push(`${ME()} fought at ${place}.`, `${ME()} brought down ${foeName} in a hunt at ${place}.`, `${ME()} hunted the wilds at ${place}, winning 1 fight.`);
        else if (h.outcome === 'left') lines.push(`${ME()} fought at ${place}.`, `${ME()} left the fight with ${foeName} at ${place}.`);
        else lines.push(`${ME()} hunted the wilds at ${place}, finding nothing to fight.`);
        lines.forEach((l) => s.journal.push({ t: end, text: l }));
        s.result = {
            kind: 'hunt', where: s.loc, from: s.t, minutes: entry.minutes, outcome: h.outcome, foe: h.foe, habit: !!h.habit, xp: won ? entry.xp : 0, col: won ? entry.col : 0,
            loot: won ? entry.loot : [], dmg: h.dmg, wounds: hurt.map((i) => i.part), mends: hurt.length ? Math.max(...hurt.map((i) => i.mendsAt)) : null, levelUp: ups.length ? ups[ups.length - 1] : null,
            fatigue: [before.fatigue, s.fatigue], hp: [before.hp, s.hp], hpMax: s.hpMax, learned, wear: [before.wear, s.weaponWear], level: s.level, xpNow: s.xp, xpNext: s.xpNext, retreated: !!(h.habit && entry.events.length),
        };
        if (s.hp <= 0) { api.die(foeName || 'its wounds'); return { minutes: entry.minutes, route: '#/death' }; }
        const verb = h.outcome === 'won' ? `Won against ${foeName}` : h.outcome === 'left' ? `Left the fight with ${foeName}` : 'Hunted an hour and met nothing';
        // The day log: the fight (it opens a sheet of what was done), then what it left behind. Each is told when the hour ends.
        const loot = won ? entry.loot.map(([n, q]) => `${n} ×${q}`) : [];
        const rec = h.foe ? fightRecord(h, h.rec || null, foeName, place) : undefined;
        const entries = [];
        if (hurt.length) { const parts = [...new Set(hurt.map((i) => i.part.replace(/-/g, ' ')))]; entries.push({ text: `Your ${parts.join(', ')} ${parts.length > 1 ? 'were' : 'was'} wounded; ${parts.length > 1 ? 'they mend' : 'it mends'} by day ${Math.floor(Math.max(...hurt.map((i) => i.mendsAt)) / 1440)}.`, kind: 'hurt', hurt: parts }); }
        if (ups.length) entries.push({ text: `You reached level ${ups[ups.length - 1]}.`, kind: 'event' });
        return { minutes: entry.minutes, route: '#/result', feed: `${verb} at ${place}: ${won ? `+${entry.xp} XP, +${entry.col} col${loot.length ? ', ' + loot.join(', ') : ''}` : 'nothing taken'}${h.dmg ? `, ${h.dmg} damage` : ''}.`, kind: 'hunt', entry: { fight: rec }, entries };
    }

    // ---- a fight ------------------------------------------------------------------------------------------------
    /* s.fight: { kind, zone, foeHp, bands, foeHurt [[part, condition]], vit, vmax, stam, foc, mor, myHurt [[part, condition]],
                  cue, lands, opts [abilities offered now], aims [places an aimed cut may go], tick, rounds [{n, lines}], step, seed, clockUntil, vit0 }
       The foe answers from G.data.fights.table[kind][ability][cue][foe health bands], a list of what really happened. */
    const optset = (i) => D().fights.optsets[i], aimset = (i) => D().fights.aimsets[i];
    function startFight(s, api, kind) {
        const st = D().foes[kind].start, L = D().levels[s.level] || {};
        const vmax = L.vmax || st.vmax;
        s.fight = {
            kind, zone: s.loc, bands: st.bands, foeHp: st.bands, foeHurt: [], vmax, vit: Math.max(1, Math.round((s.hp / s.hpMax) * vmax)), stam: st.stam, foc: st.foc, mor: st.mor, myHurt: [],
            cue: st.cue, lands: st.lands, opts: optset(st.opts).slice(), aims: aimset(st.aims).slice(), tick: st.tick, rounds: [], n: 0, step: 0, seed: s.counters.fight++, clockUntil: null,
        };
        s.fight.vit0 = s.fight.vit;
        api.feed(`A ${D().foes[kind].name} comes at you on ${name(s.loc)}.`, 'fight');
        if (!api.has('Herbal Draught')) s.fight.opts = s.fight.opts.filter((o) => o !== 'drink-draught');
    }
    const FALLBACK = {
        'aimed-cut': ['aimed-cut', 'slash'], punch: ['punch', 'slash'], riposte: ['riposte', 'slash'], slash: ['slash', 'punch', 'aimed-cut'],
        parry: ['parry', 'guard'], guard: ['guard', 'parry'], dodge: ['dodge', 'guard'], wait: ['wait', 'watch'], watch: ['watch', 'wait'], advance: ['advance'],
        flee: ['flee', 'withdraw'], withdraw: ['withdraw', 'disengage'], disengage: ['disengage', 'withdraw'], surrender: ['surrender', 'withdraw'],
        rally: ['rally', 'call-out'], warning: ['warning', 'call-out', 'rally'], 'call-out': ['call-out', 'warning', 'rally'], protect: ['protect', 'guard'], 'drink-draught': ['drink-draught'],
    };
    function pickOutcome(f, ability) {
        const table = D().fights.table[f.kind] || {};
        // A draught heals, but in the runs the heal sometimes landed in a later exchange; the drink takes the exchanges where it landed.
        if (ability === 'drink-draught' && table[ability]) {
            const healed = Object.values(table[ability]).flatMap((byHp) => Object.values(byHp).flat()).filter((o) => o[1] < 0);
            if (healed.length) return healed[(f.seed * 7 + f.step) % healed.length];
        }
        for (const a of FALLBACK[ability] || [ability]) {
            const byCue = table[a];
            if (!byCue) continue;
            const cues = [f.cue, '', ...Object.keys(byCue)];
            for (const cue of cues) {
                const byHp = byCue[cue];
                if (!byHp) continue;
                const hp = Object.keys(byHp).map(Number).sort((x, y) => Math.abs(x - f.foeHp) - Math.abs(y - f.foeHp) || x - y)[0];
                const list = byHp[String(hp)];
                return list[(f.seed * 7 + f.step) % list.length];
            }
        }
        return [0, 0, 0, 0, 0, f.cue, f.lands, -1, -1, [], [], '', 10]; // nothing captured for this: the exchange passes
    }
    
    G.habitMove = (s) => {
        const f = s.fight, has = (a) => f.opts.includes(a);
        const frac = f.vit / f.vmax;
        if (frac * 1000 < s.policy.retreat_below && has('flee')) return 'flee';
        if (frac * 1000 < s.policy.potion_below && has('drink-draught')) return 'drink-draught';
        return ['slash', 'advance', 'guard', 'wait'].find(has) || f.opts[0];
    };

    G.defineAct('battle-move', (s, args, api) => {
        const f = s.fight;
        if (!f) throw api.fail('not-allowed-here', 'No fight is waiting on you.');
        const ability = args.ability, aim = args.aim || null;
        if (!f.opts.includes(ability)) throw api.fail('invalid-params', `${G.fmt.words(ability)} was not offered. The question stands.`, 'Choose one of the moves shown.');
        if (aim && (ability !== 'aimed-cut' || !f.aims.includes(aim))) throw api.fail('invalid-params', `${aim} is not a place that move can be aimed at.`);
        const o = pickOutcome(f, ability);
        const [dFoe, dVit, dStam, dFoc, dMor, cue, lands, optsAt, aimsAt, foeHurt, myHurt, ended, ticks] = o;
        const foe = D().foes[f.kind].name;
        // The round, as data the screen words: the person's move and what it did, then the foe's answer or what could be read.
        const mine = { us: true, n: ++f.n, ability, aim, strike: ['slash', 'aimed-cut', 'punch', 'riposte'].includes(ability), landed: dFoe > 0, wounds: foeHurt.map(([p, c]) => ({ part: p, cond: c })), heal: ability === 'drink-draught' && dVit < 0 ? -dVit : 0, habit: !!args.habit };
        const theirs = dVit > 0 ? { n: ++f.n, foe, dmg: dVit, hurt: myHurt.map(([p, c]) => ({ part: p, cond: c })) } : cue && !ended ? { n: ++f.n, beat: true, foe, cue } : null;
        f.rounds.push({ round: f.rounds.length + 1, lines: theirs ? [mine, theirs] : [mine] });
        f.step += 1;
        f.tick += ticks;
        f.foeHp = Math.max(0, f.foeHp - dFoe);
        foeHurt.forEach(([p, c]) => { const at = f.foeHurt.findIndex((x) => x[0] === p); if (at >= 0) f.foeHurt[at] = [p, c]; else f.foeHurt.push([p, c]); });
        myHurt.forEach(([p, c]) => { const at = f.myHurt.findIndex((x) => x[0] === p); if (at >= 0) f.myHurt[at] = [p, c]; else f.myHurt.push([p, c]); });
        const top = D().fights.ceilings;
        f.vit = Math.min(f.vmax, f.vit - dVit); f.stam = Math.min(top.stam, Math.max(0, f.stam + dStam)); f.foc = Math.min(top.foc, Math.max(0, f.foc + dFoc)); f.mor = Math.min(top.mor, Math.max(0, f.mor + dMor));
        f.cue = cue; f.lands = lands;
        if (ability === 'drink-draught') api.take('Herbal Draught', 1);
        if (optsAt >= 0) { f.opts = optset(optsAt).slice(); f.aims = aimset(aimsAt).slice(); }
        if (!api.has('Herbal Draught')) f.opts = f.opts.filter((x) => x !== 'drink-draught');
        if (f.vit <= 0) { api.die(foe); return { route: '#/death' }; }
        const outcome = ended === 'left' ? 'left' : ended === 'won' || f.foeHp === 0 ? 'won' : null;
        if (!outcome) return { route: '#/fight' };
        const lost = f.vit0 - f.vit;
        const dmg = Math.max(0, Math.round((lost * s.hpMax) / f.vmax));
        const entry = huntEntry(s.hunt.loc, s.hunt.n);
        const ladder = D().injuries.reduce((best, row) => (Math.abs(row[0] - dmg) < Math.abs(best[0] - dmg) ? row : best), D().injuries[0]);
        s.lastFight = f;
        s.fight = null;
        return settle(s, api, { entry, foe: f.kind, dmg, outcome, injuries: dmg > 0 ? ladder[1] : [], habit: !!args.habit, rec: f });
    });

    // ---- rest ---------------------------------------------------------------------------------------------------
    function sleep(s, api, hours, heal, source) {
        const here = D().places[s.loc];
        if (!here.inn) throw api.fail('not-allowed-here', `${here.name} has no inn to rest in.`, 'Walk to a town and rest there.');
        if (hours < 1 || hours > 6) throw api.fail('invalid-params', 'A rest is one to six hours.');
        const lodging = s.policy.lodging;
        const bed = here.beds.find((b) => b.bed === lodging) || here.beds[0];
        if (s.col < bed.col) throw api.fail('insufficient-col', `A ${bed.bed} here is ${bed.col} col and you have ${s.col}.`, 'Set your lodging to rough, which is free, or earn more col.');
        const minutes = hours * 60, end = s.t + minutes;
        const before = { hp: s.hp, fatigue: s.fatigue, col: s.col, mends: s.injuries.map((i) => i.mendsAt - s.t) };
        s.col -= bed.col; s.fatigue = 0; s.hp = s.hpMax;
        // Rest to heal mends what is mending four times as fast as the clock; plain rest mends it as the clock does.
        if (heal) s.injuries.forEach((i) => { i.mendsAt -= 3 * minutes; });
        if (hours >= 6) {
            const key = bed.bed === 'rough' ? 'slept-rough' : 'slept-well';
            s.conditions = s.conditions.filter((c) => c.key !== 'slept-well' && c.key !== 'slept-rough');
            s.conditions.push({ key, grade: 0, until: end + D().conditions[key].lasts });
        }
        const text = heal ? `${ME()} kept to a bed at ${here.name}, and what had weighed on them eased.` : `${ME()} slept off wounds and fatigue at ${here.name}.`;
        s.journal.push({ t: end, text });
        s.result = { kind: 'rest', where: s.loc, from: s.t, minutes, heal, bed: bed.bed, fee: bed.col, fatigue: [before.fatigue, 0], hp: [before.hp, s.hpMax], hpMax: s.hpMax, source, col: -bed.col, wounds: s.injuries.map((i) => i.part), mends: s.injuries.length ? Math.max(...s.injuries.map((i) => i.mendsAt)) : null };
        return { minutes, route: '#/result', feed: `${heal ? 'Rested to heal' : 'Rested'} ${G.fmt.span(minutes)} at ${here.name} on a ${bed.bed}${bed.col ? `, ${bed.col} col` : ''}.`, kind: 'rest', entry: { minor: 'rest', minutes } };
    }
    G.defineAct('rest', (s, args, api) => sleep(s, api, Number(args.hours), !!args.heal, 'chosen'));

    // The decision clock ran out. The standing policy rests the person at their lodging, walking to the nearest inn first.
    G.defineAct('standing-policy', (s, args, api) => {
        let walked = 0, trail = [];
        if (!D().places[s.loc].inn) {
            const seen = new Map([[s.loc, { d: 0, via: [] }]]), queue = [s.loc];
            let found = null;
            while (queue.length && found === null) {
                const at = queue.shift();
                for (const r of D().places[at].routes) {
                    if (seen.has(r.to) || !D().places[r.to]) continue;
                    seen.set(r.to, { d: seen.get(at).d + r.minutes, via: [...seen.get(at).via, r] });
                    if (D().places[r.to].inn) { found = r.to; break; }
                    queue.push(r.to);
                }
            }
            if (found === null) throw api.fail('not-allowed-here', 'No inn is known to walk to.');
            const path = seen.get(found);
            walked = path.d; trail = path.via;
            s.loc = found; s.fatigue = Math.min(1000, s.fatigue + Math.round(walked * 0.6));
        }
        const lodging = s.policy.lodging;
        const here = D().places[s.loc];
        const bed = here.beds.find((b) => b.bed === lodging) || here.beds[0];
        if (s.col < bed.col) s.policy.lodging = 'rough';
        const startedAt = s.t;
        const out = sleep(s, api, 6, false, 'policy');
        const said = `You did not answer. Your standing policy ${walked ? `walked you to ${here.name} (${G.fmt.span(walked)}) and ` : ''}rested you on a ${s.policy.lodging === 'rough' ? 'rough bed' : s.policy.lodging} for six hours${bed.col && s.policy.lodging !== 'rough' ? `, ${bed.col} col` : ''}.`;
        s.result.standing = { said, walked, startedAt };
        s.standing = { t: startedAt, said };
        return { ...out, minutes: out.minutes + walked, feed: said, kind: 'policy', entry: undefined, route: '#/result' };
    });

    // ---- wait, answer, policy -------------------------------------------------------------------------------------
    G.defineAct('wait', (s, args, api) => {
        const minutes = Number(args.minutes || 60);
        if (!(minutes > 0 && minutes <= 360)) throw api.fail('invalid-params', 'A wait is one to three hundred sixty minutes.');
        return { minutes, feed: `Waited ${G.fmt.span(minutes)}.`, kind: 'event', entry: { minor: 'wait', minutes } };
    });
    G.defineAct('reply', (s, args, api) => {
        const m = s.messages.find((x) => x.id === Number(args.id));
        if (!m || m.state !== 'proposed') throw api.fail('not-allowed-here', 'There is nothing to answer.', 'That proposal is not waiting on you.');
        if (m.end !== null && m.end <= s.t) throw api.fail('not-allowed-here', 'That proposal has lapsed.');
        const who = D().peopleNames[m.frm];
        if (!args.accept) { m.state = 'refused'; return { feed: `You refused ${who}.`, kind: 'message' }; }
        m.state = 'accepted';
        if (m.content.proposal === 'membership') {
            s.band = D().band || 'a band'; s.branch = 'joined';
            s.messages.forEach((x) => { if (x.state === 'proposed' && x.content.proposal === 'membership' && x.id !== m.id) x.state = 'expired'; });
            return { feed: `You accepted ${who}'s proposal and joined ${s.band}.`, kind: 'message', journal: `${ME()} joined ${s.band}.` };
        }
        return { feed: `You accepted ${who}'s proposal. What follows is not scripted in the prototype.`, kind: 'message' };
    });
    G.defineAct('set-policy', (s, args, api) => {
        const allowed = { fights: ['habit', 'by-hand'], encounters: ['avoid-stronger', 'take-weaker', 'always-fight'], lodging: ['rough', 'bunk', 'room'], share: ['open', 'guarded', 'secretive'] };
        for (const [k, v] of Object.entries(args)) {
            if (allowed[k]) { if (!allowed[k].includes(v)) throw api.fail('invalid-params', `${k} cannot be ${v}.`); }
            else if (k === 'potion_below' || k === 'retreat_below') { if (!(v >= 0 && v <= 1000)) throw api.fail('invalid-params', `${k} is thousandths of health.`); }
            else throw api.fail('invalid-params', `${k} is not a policy field.`);
            s.policy[k] = v;
        }
        return {};
    });
    G.defineAct('dismiss', (s) => { s.result = null; return { route: '#/here' }; });
})();

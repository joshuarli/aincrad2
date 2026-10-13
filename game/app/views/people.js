/* views/people.js: the people lane. Screens: messages (31), people (30), tavern (32), knowledge (33), mind (34), propose (36).
   Acts it adds: tell, hang-out, set-tavern-talk, relax, propose, set-plan-mode; and it wraps the core `reply` so an accepted proposal becomes
   a commitment with a window and a declined one is written down, wherever the answer is given (the Place, Messages).
   State it adds: s.people = { rel, sessions, last, commits, told, answers, mode, seq }.
     rel      {id: {id, name, warmth, trust, respect, fam, friend, occ, seenAt, seenDay, dead}}   the person's own reckoning, in the pack's words
     commits  [{cid, num, mid, with, mine, kind, phrase, at, start, end, state, final, resolveAt, col, lines, duties, said}]
              state: proposed (awaiting an answer) | active | kept | refused | lapsed ; `final` is what the captured run did with it at `resolveAt`
     sessions how many tavern sessions the person has sat (the counter that picks the next captured session)
   Every outcome is a row of G.peopleData (data-people.js, captured from `worldlab play`); where the capture holds nothing the screen says so.
   A view never changes the state; a commitment settles when the clock passes its `resolveAt`, in the wrapper of G.act below. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw, esc } = ui, fmt = G.fmt;
    const D = () => G.data, PD = () => G.peopleData;
    const ME = () => D().me.name;

    const seenHere = (id) => { for (const pl of Object.values(D().places)) { const f = (pl.people || []).find((x) => x.id === id); if (f) return f.name; } return null; };
    // ---- the state slice --------------------------------------------------------------------------------------------
    // A row of the capture is an array [id, warmth, trust, respect, familiarity %, friend, occupation, seen at, seen on day].
    const unpack = (a) => ({ id: a[0], name: PD().names[a[0]] || D().peopleNames[a[0]] || seenHere(a[0]) || `person ${a[0]}`, warmth: a[1], trust: a[2], respect: a[3], fam: a[4], friend: !!a[5], occ: a[6] || null, seenAt: a[7], seenDay: a[8], dead: false });
    const blank = () => ({ rel: Object.fromEntries(PD().baseRows.map(unpack).map((r) => [r.id, r])), sessions: 0, last: null, commits: [], told: [], answers: {}, mode: 'decide', seq: 0 });
    let standing = null; // the slice a state saved before this lane existed reads as, until an act gives it its own
    const pp = (s) => s.people || (standing = standing || blank());
    const ensure = (s) => (s.people = s.people || blank());
    const fresh0 = G.fresh;
    G.fresh = () => { const s = fresh0(); s.people = blank(); return s; };

    const nameOf = (id) => (pp(G.state).rel[id] && pp(G.state).rel[id].name) || PD().names[id] || D().peopleNames[id] || seenHere(id) || `person ${id}`;
    const placeName = (id) => (D().places[id] ? D().places[id].name : D().names[id] || `place ${id}`);
    const itemOfKind = (kind) => { const it = Object.values(D().items).find((i) => i.kind === kind); return it ? it.name : `item ${kind}`; };
    const kindKey = (c) => (typeof c.proposal === 'string' ? c.proposal : Object.keys(c.proposal)[0]);
    // The journal's words for what was promised ('a date at Town of Beginnings by day 2'), written from the proposal itself: the day is the window's last.
    const phraseOf = (m) => {
        const k = kindKey(m.content), c = m.content.proposal[k] || {}, at = placeName(c.at ?? 0), by = `by day ${fmt.day(m.end)}`;
        if (k === 'membership') return 'an invitation to join a band';
        if (k === 'party-invite') return 'an invitation to hunt together as a party';
        if (k === 'date') return `a date at ${at} ${by}`;
        if (k === 'outing') { const pas = Object.values(D().places).flatMap((p) => p.pastimes).find((x) => x.id === c.pastime); return `an outing for ${pas ? pas.name.toLowerCase() : 'a pastime'} at ${at} ${by}`; }
        if (k === 'meal') return `a meal of ${itemOfKind(c.dish)} at ${at} ${by}`;
        if (k === 'meet') return `a meeting at ${at} ${by}`;
        return k;
    };
    const isFriend = (s, id) => !!(pp(s).rel[id] && pp(s).rel[id].friend);
    const hereIds = (s) => ((D().places[s.loc] || {}).people || []).map((p) => p.id);

    // ---- the pack's scales, as ladders ----------------------------------------------------------------------------
    const scale = (n) => PD().scales[n];
    const words = (n) => [scale(n).below, ...scale(n).rungs.map((r) => r[1])];
    const wordFor = (n, v) => { let w = scale(n).below; for (const [at, label] of scale(n).rungs) if (v >= at) w = label; return w; };
    const pips = (n, word, title) => {
        const w = words(n), at = Math.max(0, w.indexOf(word));
        return raw(`<span class="pips" data-tip="${esc(`${title}\n${w.map((x) => (x === word ? `[${x}]` : x)).join(' · ')}`)}">${w.slice(1).map((_, k) => `<i class="${k < at ? 'on' : ''}"></i>`).join('')}</span>`);
    };
    const dayWord = (s, day) => (day === fmt.day(s.t) ? 'today' : day === fmt.day(s.t) - 1 ? 'yesterday' : `day ${day}`);
    const clockOf = (s, t) => (fmt.day(t) === fmt.day(s.t) ? fmt.clock(t) : `${fmt.clock(t)} on day ${fmt.day(t)}`);

    // ---- names: the report's colours, a dagger when dead --------------------------------------------------------
    const person = (s, id) => ui.person(id);
    // ---- beliefs: the client prints 'kind(args) is value: confidence, age; source' ---------------------------------
    const BRE = /^([a-z-]+)\((.*)\) is (.*?): (\w+), ([\w-]+); (.*)$/;
    const parseBelief = (line) => {
        const m = BRE.exec(line.replace(/^learned /, ''));
        if (!m) return null;
        const told = /^told by (.*?) \((\d+)\), (\d+) hands? from whoever saw it$/.exec(m[6]);
        return { line, kind: m[1], args: m[2], value: m[3], conf: m[4], age: m[5], source: told ? 'told' : m[6] === 'seen' ? 'seen' : m[6], by: told ? { name: told[1], id: Number(told[2]), hops: Number(told[3]) } : null, key: `${m[1]}(${m[2]})` };
    };
    const LABEL = { 'zone-danger': 'danger of a ground', 'tavern-standing': 'standing of a tavern', 'vendor-price': 'a vendor’s price', 'player-skill': 'skill of a person', reputation: 'what people think of', deed: 'a deed', 'guild-deed': 'a band’s deed', 'zone-material': 'what a ground yields', 'monster-technique': 'a creature’s technique', 'trap-set': 'a trap set', 'dwelling-holder': 'who holds a dwelling', 'zone-venom': 'venom on a ground' };
    const subject = (b) => b.args.replace(/ \((\d+)\)/g, '').replace(/, 0$/, '');
    const beliefKey = (line) => { const m = /^(.*?) is /.exec(line); return m ? m[1] : line; };
    // Learn a line the way the client holds it: a belief of the same fact is replaced (it aged, or its value changed), a new one is added.
    const learnLine = (s, line) => {
        const k = beliefKey(line), at = s.beliefs.findIndex((x) => beliefKey(x.replace(/^learned /, '')) === k);
        if (at < 0) { s.beliefs.push(line); return 'new'; }
        if (s.beliefs[at] === line) return 'same';
        s.beliefs[at] = line; return 'changed';
    };

    // ---- what a person holds and may tell ------------------------------------------------------------------------------
    const FACTS = () => PD().facts;
    const heldFacts = (s) => {
        const out = s.beliefs.map(parseBelief).filter(Boolean).filter((b) => FACTS()[b.kind]).map((b) => ({ key: b.key, kind: b.kind, text: `${LABEL[b.kind] || b.kind}: ${subject(b)} is ${b.value}`, value: b.value, lie: FACTS()[b.kind][1], secrecy: FACTS()[b.kind][0] }));
        const places = s.stood.filter((id) => D().places[id]);
        places.forEach((a) => D().places[a].routes.forEach((r) => out.push({ key: `route(${a},${r.to})`, kind: 'route', text: `the way from ${placeName(a)} to ${placeName(r.to)}: ${r.minutes} minutes`, value: String(r.minutes), lie: true, secrecy: 300 })));
        return out;
    };
    // What each share mode lets pass, counted from what the person holds: open allows eligible held facts, guarded withholds secrecy 300 or more, secretive allows only reputation.
    const letSlip = (s, mode) => {
        const held = heldFacts(s);
        return mode === 'open' ? held.length : mode === 'guarded' ? held.filter((f) => f.secrecy < 300).length : held.filter((f) => f.kind === 'reputation').length;
    };

    // ---- commitments ---------------------------------------------------------------------------------------------
    const KIND_WORD = { membership: 'a band', 'party-invite': 'a hunt together as a party', date: 'a date', meal: 'a meal', outing: 'an outing for a bath', meet: 'a meeting', friend: 'friendship' };
    const keepFor = (m) => {
        const K = PD().keep, kind = kindKey(m.content);
        if (K[m.id]) return K[m.id];
        const label = Object.keys(K).find((id) => K[id].label.replace(/-(2|koharu)$/, '') === kind);
        return label ? { ...K[label], borrowed: label } : null;
    };
    const commitOf = (s, m, state) => {
        const p = ensure(s), kind = kindKey(m.content), cap = state === 'refused' ? null : keepFor(m);
        const c = {
            cid: ++p.seq, num: m.id, mid: m.id, with: m.frm, mine: false, kind, phrase: phraseOf(m), at: (m.content.proposal[kind] || {}).at ?? s.loc, start: m.start, end: kind === 'membership' ? null : m.end,
            state, final: cap ? cap.state : state, resolveAt: cap && cap.state !== 'active' ? s.t + cap.after : null, col: cap ? cap.col : 0, lines: cap ? cap.lines : [], borrowed: cap ? cap.borrowed || null : null, said: m.said,
        };
        p.commits.push(c);
        return c;
    };
    // The commitments to show: the person's own, and the ones the realm's proposals ended as without an answer.
    const commitList = (s) => {
        const p = pp(s), out = p.commits.slice();
        s.messages.filter((m) => m.state === 'expired' && !p.commits.some((c) => c.mid === m.id)).forEach((m) => out.push({ cid: `m${m.id}`, num: m.id, mid: m.id, with: m.frm, mine: false, kind: kindKey(m.content), phrase: phraseOf(m), at: (m.content.proposal[kindKey(m.content)] || {}).at ?? 0, start: m.start, end: m.end, state: 'lapsed', lines: [], col: 0 }));
        return out.sort((a, b) => a.start - b.start);
    };
    const STATE_TAG = { proposed: ['awaiting an answer', ''], active: ['active', 'good'], kept: ['kept', 'good'], refused: ['refused', 'bad'], lapsed: ['lapsed', ''] };

    // ---- acts ------------------------------------------------------------------------------------------------------
    // reply: the core act marks the message and joins the band; this adds the commitment (or the refusal) it makes.
    const baseReply = G.acts.reply;
    G.defineAct('reply', (s, args, api) => {
        const prev = { band: s.band, branch: s.branch };
        const out = baseReply(s, args, api) || {};
        const m = s.messages.find((x) => x.id === Number(args.id));
        const who = D().peopleNames[m.frm] || nameOf(m.frm);
        if (!args.accept) {
            commitOf(s, m, 'refused');
            const kind = kindKey(m.content);
            // The journal writes a turned-down offer of a date, a party or an outing, to a friend, and nothing for the other kinds.
            if (isFriend(s, m.frm) && ['date', 'party-invite', 'outing'].includes(kind)) s.journal.push({ t: s.t, text: `${ME()} turned down their friend ${who}'s offer of ${phraseOf(m)}.` });
            return out;
        }
        const c = commitOf(s, m, 'active');
        if (kindKey(m.content) === 'membership') {
            // Koharu Tanaka's band is Ash Branch of the Cold Spring, not West Wind; accepting it does not move the realm onto Yuto Ito's branch.
            if (m.frm === 55) {
                s.band = 'Ash Branch of the Cold Spring'; s.branch = prev.branch;
                s.journal.pop();
                return { feed: `You accepted ${who}'s proposal and joined ${s.band}.`, kind: 'message', journal: `${ME()} joined ${s.band}.` };
            }
            c.duties = [`each owes the other membership of ${s.band}`];
        }
        return out;
    });

    // A commitment settles when the clock reaches its resolveAt: the captured run's own end for that kind of promise.
    function settle(s) {
        const p = s.people;
        if (!p) return false;
        let changed = false;
        p.commits.forEach((c) => {
            if (c.resolveAt !== null && c.resolveAt !== undefined && c.resolveAt <= s.t) {
                const was = c.state, at = c.resolveAt;
                c.state = c.final; c.resolveAt = null; changed = true;
                s.col = Math.max(0, s.col + c.col);
                (c.lines || []).forEach((l) => s.journal.push({ t: at, text: l }));
                const a = (p.answers[c.with] = p.answers[c.with] || { accepted: 0, refused: 0, unanswered: 0 });
                if (c.mine) { if (c.state === 'refused') a.refused += 1; else if (c.state === 'kept' || c.state === 'active') a.accepted += 1; else a.unanswered += 1; }
                if (was !== c.state) s.feed.push({ t: at, text: c.mine ? `${nameOf(c.with)} answered your ask of ${KIND_WORD[c.kind] || c.kind}: ${c.state}${c.col ? `, ${-c.col} col` : ''}.` : `Your word to ${nameOf(c.with)} on ${c.phrase} was kept${c.col ? ` (${-c.col} col)` : ''}.`, kind: 'message' });
            } else if (c.state === 'active' && c.end !== null && c.end <= s.t) { c.state = 'lapsed'; changed = true; s.feed.push({ t: s.t, text: `The window of ${nameOf(c.with)}'s ${KIND_WORD[c.kind] || c.kind} closed with nothing settled.`, kind: 'message' }); }
        });
        return changed;
    }
    const act0 = G.act;
    G.act = (name, args) => {
        const r = act0(name, args);
        if (r && r.ok && G.state && G.state.people && !G.state.dead) {
            if (settle(G.state)) { G.save(); G.render(); }
        }
        return r;
    };

    // ---- the tavern: the sessions of the town, as the pack lists them -------------------------------------------------
    // content/floors/1/world.kdl: tavern-session 720 780, 1140 1260, 1260 1380 (minutes of the day) for the Town of Beginnings, Horunka and Tolbana.
    const SESSIONS = [[720, 780], [1140, 1260], [1260, 1380]];
    const tavernOf = (place) => place.vendors.find((v) => /tavern$/.test(v.slug));
    const sessionKey = (s) => `${s.policy.share || 'open'}-${s.policy.tavern_talk || 1}`;
    const slotLabel = (i) => `${fmt.clock(SESSIONS[i][0])} to ${fmt.clock(SESSIONS[i][1])}`;

    G.defineAct('set-tavern-talk', (s, args, api) => {
        const n = Number(args.n);
        if (!Number.isInteger(n) || n < 1 || n > 4) throw api.fail('invalid-params', 'Talks wanted is one to four conversations a session.');
        s.policy.tavern_talk = n;
        return {};
    });

    G.defineAct('hang-out', (s, args, api) => {
        const here = D().places[s.loc], slot = Number(args.slot);
        if (!tavernOf(here)) throw api.fail('not-allowed-here', `${here.name} has no tavern to sit in.`, 'Walk to a town and sit there.');
        if (s.loc !== 0) throw api.fail('not-allowed-here', `${here.name} holds sessions, but the prototype captured the sessions of the Town of Beginnings only.`, 'Nothing was spent.');
        if (!Number.isInteger(slot) || slot < 0 || slot > 2) throw api.fail('invalid-params', 'The town’s tavern holds three sessions, numbered 0 to 2.');
        const tod = s.t % 1440, end = SESSIONS[slot][1];
        if (tod >= end) throw api.fail('invalid-params', `The ${slotLabel(slot)} session is over for today.`, 'Wait for tomorrow’s, or sit another one. Nothing was spent.');
        const p = ensure(s), minutes = end - tod, n = p.sessions, rec = (PD().timelines[sessionKey(s)] || [])[n];
        p.sessions += 1;
        const learned = [], changed = [], met = [], said = [];
        if (rec) {
            rec.n.forEach((i) => { const l = PD().pool[i]; if (learnLine(s, l) !== 'same') learned.push(l); });
            rec.u.forEach((i) => { const l = PD().pool[i]; if (learnLine(s, l) === 'changed') changed.push(l); });
            rec.r.forEach((a) => {
                const row = unpack(a), had = p.rel[row.id];
                if (!had) met.push(row.id);
                p.rel[row.id] = { ...(had || {}), ...row, fam: Math.max(row.fam, (had && had.fam) || 0), friend: !!(had && had.friend) || row.friend, occ: row.occ || (had && had.occ) || null };
            });
            rec.s.forEach((l) => { said.push(l); s.journal.push({ t: s.t + minutes, text: l }); });
        }
        p.last = { slot, n, share: s.policy.share || 'open', talk: s.policy.tavern_talk || 1, t: s.t + minutes, learned, changed, met, said, captured: !!rec };
        const text = rec ? `Sat the ${slotLabel(slot)} session at The Silver Shoal: ${learned.length} new things heard${changed.length ? `, ${changed.length} firmed up` : ''}${met.length ? `, ${met.length} people new to you` : ''}.` : `Sat the ${slotLabel(slot)} session at The Silver Shoal. The captured sessions are used up; nothing new is told.`;
        return { minutes, route: '#/tavern', feed: text, kind: 'event' };
    });

    // The pastimes of a town cost their col once, whatever the hours (every capture said so).
    G.defineAct('relax', (s, args, api) => {
        const here = D().places[s.loc], pas = here.pastimes.find((x) => x.id === Number(args.pastime)), hours = Number(args.hours || 1);
        if (!pas) throw api.fail('invalid-params', `${here.name} has no such pastime.`);
        if (!(hours >= 1 && hours <= 2)) throw api.fail('invalid-params', 'The captured pastimes ran one or two hours.');
        if (s.col < pas.col) throw api.fail('insufficient-col', `${pas.name} is ${pas.col} col and you have ${s.col}.`, 'Nothing was spent.');
        s.col -= pas.col;
        return { minutes: hours * 60, route: '#/tavern', feed: `${pas.name.replace(/^An? /, '').replace(/^\w/, (c) => c.toUpperCase())} for ${fmt.span(hours * 60)}, ${pas.col} col.`, kind: 'event' };
    });

    // tell: an honest tell passes the fact as held; a lie needs a value the person fills in. Both read the same in the captured journal except that a lie is
    // written down as a lie and raises stress by two.
    G.defineAct('tell', (s, args, api) => {
        const p = ensure(s), to = Number(args.to);
        const friend = isFriend(s, to);
        if (!friend && !hereIds(s).includes(to)) throw api.fail('target-unavailable', `${nameOf(to)} is not beside you and is not a friend to tell from afar.`, 'Nothing was told.');
        const fact = heldFacts(s).find((f) => f.key === args.key);
        if (!fact) throw api.fail('invalid-params', 'You do not hold that fact, so you cannot tell it.');
        const lie = !!args.lie;
        if (lie) {
            if (!fact.lie) throw api.fail('invalid-params', `A ${fact.kind} is not a thing that can be lied about.`);
            if (!Number.isInteger(args.value) || args.value < 0) throw api.fail('invalid-params', 'A lie needs a value of your own, filled in by you. Nothing is filled in for you.');
            if (String(args.value) === (fact.value.match(/\d+(\.\d+)?/) || [''])[0]) throw api.fail('invalid-params', 'That is the value you hold; saying it is not a lie.');
        }
        const name = nameOf(to), lines = PD().tell[lie ? 'lie' : 'honest'].map((l) => l.replace('{name}', name));
        lines.forEach((l) => s.journal.push({ t: s.t, text: l }));
        // A friend you tell grows one point more familiar (60% to 61% in every capture); a stranger you tell becomes someone you know: cold, wary, dismissive, 1%.
        const had = p.rel[to];
        if (had) { had.fam = Math.round((had.fam + (friend ? 1 : 0)) * 10) / 10; had.seenAt = s.loc; had.seenDay = fmt.day(s.t); }
        else p.rel[to] = unpack([to, 'cold', 'wary', 'dismissive', 1, 0, PD().occ[to] || 0, s.loc, fmt.day(s.t)]);
        if (lie) s.stress = Math.min(100, s.stress + 2);
        p.told.push({ t: s.t, to, key: fact.key, text: fact.text, lie, value: lie ? args.value : null });
        return { feed: lie ? `You lied to ${name}: ${fact.text.split(':')[0]} is ${args.value}. Stress rose to ${s.stress} of 100.` : `You told ${name}: ${fact.text}.`, kind: 'event' };
    });

    // propose: the other person answers with what a captured run's person answered the same ask (a friend: their own; a stranger: one of three strangers).
    const KINDS = ['meet', 'party-invite', 'outing', 'date', 'friend'];
    const STRANGERS = [3, 7, 18];
    const answerTable = (to, kind) => {
        const P = PD().propose, own = P[to];
        if (own) return { row: own[kind], by: to };
        const stand = STRANGERS[to % 3];
        return { row: P[stand][kind], by: stand };
    };
    G.defineAct('propose', (s, args, api) => {
        const p = ensure(s), to = Number(args.to), kind = args.kind;
        if (!KINDS.includes(kind)) throw api.fail('invalid-params', `The prototype carries these proposals: ${KINDS.join(', ')}.`);
        if (s.loc !== 0) throw api.fail('not-allowed-here', 'The prototype captured proposals made in the Town of Beginnings only.', 'Nothing was sent.');
        if (!isFriend(s, to) && !hereIds(s).includes(to)) throw api.fail('target-unavailable', `${nameOf(to)} is not beside you.`, 'Nothing was sent.');
        if (p.commits.some((c) => c.mine && c.with === to && c.kind === kind && ['proposed', 'active'].includes(c.state))) throw api.fail('not-allowed-here', `Your ${kind} to ${nameOf(to)} is still open.`, 'Wait for the answer.');
        const { row, by } = answerTable(to, kind);
        if (!row) throw api.fail('invalid-params', 'No answer was captured for that.');
        if (row.fail) throw api.fail(row.fail, `The realm refused it: ${row.fail}.`, `${nameOf(to)} was not asked. Nothing was spent.`);
        const name = nameOf(to), swap = (l) => l.split(PD().names[by]).join(name);
        const mine = (row.lines || []).filter((l) => /^Mio Nakamura promised/.test(swap(l))).map(swap);
        const rest = (row.lines || []).map(swap).filter((l) => !mine.includes(l));
        const c = {
            cid: ++p.seq, num: `yours ${p.seq}`, mid: null, with: to, mine: true, kind, phrase: mine[0] ? mine[0].replace(`${ME()} promised ${name} `, '').replace(/\.$/, '') : KIND_WORD[kind], at: s.loc, start: s.t, end: s.t + 1440,
            state: 'proposed', final: row.state, resolveAt: row.state === 'active' ? null : s.t + Math.max(1, row.after), col: row.col, lines: rest, said: null, answeredLike: by === to ? null : by,
        };
        p.commits.push(c);
        if (!p.rel[to] && row.row) p.rel[to] = { ...unpack(row.row), id: to, name, seenAt: s.loc, seenDay: fmt.day(s.t) };
        mine.forEach((l) => s.journal.push({ t: s.t, text: l }));
        return { feed: `You asked ${name} for ${KIND_WORD[kind]}; the window is the next 24 hours.`, kind: 'message', route: '#/messages' };
    });

    G.defineAct('set-plan-mode', (s, args, api) => {
        if (!['decide', 'plan', 'safety'].includes(args.mode)) throw api.fail('invalid-params', 'The modes are decide, plan and safety.');
        ensure(s).mode = args.mode;
        return {};
    });

    // The lie field: its value is read at the click, never remembered by the page.
    document.addEventListener('click', (e) => {
        const b = e.target.closest && e.target.closest('[data-lie]');
        if (!b) return;
        e.preventDefault();
        const input = document.getElementById(b.dataset.lie), raw0 = input ? input.value.trim() : '';
        G.act('tell', { to: Number(b.dataset.to), key: b.dataset.key, lie: true, value: raw0 === '' ? null : Number(raw0) });
    });

    // ---- pieces the screens share ------------------------------------------------------------------------------------
    // Two records the hover cards and sheets draw from, added through ui.know: a belief (provenance, confidence, age) and a promise.
    ui.know.belief = (key) => {
        const b = S0().beliefs.map(parseBelief).find((x) => x && x.key === key);
        if (!b) return null;
        const how = b.by ? `told by ${nameOf(b.by.id)}, ${b.by.hops} ${b.by.hops === 1 ? 'hand' : 'hands'} from whoever saw it` : b.source === 'seen' ? 'seen yourself' : b.source;
        return { kind: 'lore', know: 'belief', id: key, title: `${fmt.cap(LABEL[b.kind] || b.kind)}: ${subject(b)}`, tip: [`${b.value}`, `${b.conf} · ${b.age}`, how],
            sheet: () => ({ eyebrow: 'What you hold to be true', lede: `${subject(b)} is ${b.value}.`, facts: [['How sure', b.conf], ['How old', b.age], ['How it came', how]], sections: [{ title: 'The ladders', body: html`${ui.row('Sure', words('belief-confidence').join(' · '))}${ui.row('Old', words('belief-age').join(' · '))}` }], actions: html`${ui.link('#/knowledge', 'What you know', { btn: true })}` }) };
    };
    ui.know.promise = (cid) => {
        const c = commitList(S0()).find((x) => String(x.cid) === String(cid));
        if (!c) return null;
        const s = S0();
        return { kind: 'lore', know: 'promise', id: cid, title: c.kind === 'membership' ? `Membership of ${s.band || 'a band'}` : fmt.cap(c.phrase || KIND_WORD[c.kind] || c.kind), tip: [`${c.mine ? 'You asked' : 'With'} ${nameOf(c.with)}`, STATE_TAG[c.state][0], c.end === null ? 'no end set' : `${clockOf(s, c.start)} to ${clockOf(s, c.end)}`],
            sheet: () => ({ eyebrow: 'A promise', lede: (c.lines && c.lines.length ? c.lines.slice(-2).join(' ') : '') || undefined, facts: [['With', nameOf(c.with)], ['State', STATE_TAG[c.state][0]], c.end !== null && ['Window', `${clockOf(s, c.start)} to ${clockOf(s, c.end)}`], c.col && ['Spent', `${-c.col} col`]].filter(Boolean), sections: [], actions: html`${ui.link(`#/propose?to=${c.with}`, 'Ask them', { btn: true })}` }) };
    };
    const S0 = () => G.state;
    const refAttr = (kind, id) => `data-ref="${esc(kind)}:${esc(id)}" data-kind="lore"`;
    const tag = (state) => ui.badge(STATE_TAG[state][0], { tone: STATE_TAG[state][1] || 'muted' });
    const routeMinutes = (s, id) => { if (id === s.loc) return 'here'; const r = D().places[s.loc].routes.find((x) => x.to === id); return r ? `${r.minutes} min` : 'not walked'; };
    const record = (s, id) => {
        const list = commitList(s).filter((c) => c.with === id), n = (st) => list.filter((c) => c.state === st).length;
        return { kept: n('kept'), lapsed: n('lapsed'), refused: n('refused'), open: n('active') + n('proposed'), total: list.length };
    };
    const verb = (s, m) => {
        const k = kindKey(m.content), c = m.content.proposal[k] || {};
        if (k === 'membership') return html`asks you to join a band`;
        if (k === 'party-invite') return html`asks you to hunt as a party`;
        if (k === 'date') return html`asks you on a date at ${ui.place(c.at)}`;
        if (k === 'outing') return html`asks you to a bath at ${ui.place(c.at)}`;
        if (k === 'meet') return html`asks to meet at ${ui.place(c.at)}`;
        if (k === 'meal') return html`offers a meal of ${ui.item(itemOfKind(c.dish))}`;
        return html`${G.messageText(m)}`;
    };
    // A small figure with a glyph: the picture stands for a word the card would otherwise print.
    const gchip = (glyph, text, tip) => raw(`<span class="gchip" data-tip="${esc(tip)}" tabindex="0">${ui.glyph(glyph)}<b>${esc(text)}</b></span>`);
    const windowBar = (s, m) => {
        if (m.end === null) return '';
        const share = Math.max(0, Math.min(100, ((s.t - m.start) / Math.max(1, m.end - m.start)) * 100));
        return raw(`<span class="winbar" style="--share:${Math.round(share)}" data-tip="The window\nOpened ${esc(clockOf(s, m.start))}\nCloses ${esc(clockOf(s, m.end))}" tabindex="0"></span>`);
    };
    const promiseChip = (s, c) => {
        const what = c.kind === 'membership' ? 'band' : c.kind === 'party-invite' ? 'party' : c.kind;
        return raw(`<button type="button" class="pchip promise" ${refAttr('promise', c.cid)}><i class="tdot"></i><span class="pn">${esc(nameOf(c.with))}</span><small>${esc(what)}</small>${part(tag(c.state))}</button>`);
    };
    const part = (v) => String(v);

    // ======================================================================================================================
    // MESSAGES: one card per proposal
    // ======================================================================================================================
    G.views.messages = (s, route) => {
        const open = s.messages.filter((m) => m.state === 'proposed' && (m.end === null || m.end > s.t)).sort((a, b) => (a.end === null) - (b.end === null) || a.end - b.end);
        const p = pp(s), commits = commitList(s);
        const askers = [...new Set(open.map((m) => m.frm))];
        const weigh = (m) => {
            const r = p.rel[m.frm], rec = record(s, m.frm), c = m.content.proposal[kindKey(m.content)], at = c && c.at;
            return html`<div class="gchips">${gchip('heart', r ? r.warmth : 'stranger', `You stand\n${r ? `${r.friend ? 'friend, ' : ''}${r.warmth}, ${r.trust}` : 'a stranger'}`)}
                ${gchip('journal', rec.total ? `${rec.kept}/${rec.total}` : 'new', `Before this\n${rec.total ? [rec.kept && `${rec.kept} kept`, rec.refused && `${rec.refused} refused`, rec.lapsed && `${rec.lapsed} lapsed`, rec.open && `${rec.open} open`].filter(Boolean).join(', ') : 'nothing between you yet'}`)}
                ${at !== undefined ? gchip('map', routeMinutes(s, at), `Where\n${placeName(at)}, ${routeMinutes(s, at)} from you`) : ''}
                ${gchip('fatigue', wordFor('fatigue', s.fatigue), `You are\n${wordFor('fatigue', s.fatigue)}${s.stress >= 20 ? `, ${wordFor('stress', s.stress)}` : ''}`)}</div>`;
        };
        const card = (m, first) => ui.card({ head: html`${ui.personChip(m.frm, { word: p.rel[m.frm] && p.rel[m.frm].friend ? 'friend' : '' })}`, glyph: 'messages', cls: first ? 'ask first' : 'ask' }, html`
            <p class="said">${verb(s, m)} ${m.end === null ? '' : ui.hint(`Answer by ${clockOf(s, m.end)}\nAfter that it lapses unanswered. Nothing is lost by refusing.`)}</p>
            ${windowBar(s, m)}${weigh(m)}
            <div class="answers">${first ? ui.primary('reply', { id: m.id, accept: true }, 'Accept') : ui.btn('reply', { id: m.id, accept: true }, 'Accept')}${ui.btn('reply', { id: m.id, accept: false }, 'Refuse')}</div>`);
        const friends = Object.values(p.rel).filter((x) => x.friend), routes = (D().places[s.loc] || { routes: [] }).routes;
        const held = commits.slice(-6).reverse();
        return {
            title: 'Messages',
            main: html`<h1 class="display">Messages</h1>${G.failureBox(route)}
                ${open.length ? html`<div class="cards">${open.slice(0, 3).map((m, i) => card(m, i === 0))}</div>${open.length > 3 ? html`<p class="unheard">and ${open.length - 3} more</p>` : ''}` : html`<p class="unheard">Nothing waits on you.</p>`}
                ${held.length ? html`<div class="band"><h2 class="tiny">Promises ${ui.hint('A meeting, a date, an outing or a party is kept by being there inside its window. A band has no end set.')}</h2><div class="chips">${held.map((c) => promiseChip(s, c))}</div></div>` : ''}
                ${routes.length && friends.length ? html`<div class="band"><h2 class="tiny">Offers ${ui.hint(`Share a hard-won discovery\nThe ways from ${placeName(s.loc)}: ${routes.map((x) => `${x.name}, ${x.minutes} minutes`).join(' and ')}. Suggestions only.`)}</h2><div class="vgrid">${friends.map((f) => ui.verb(`Tell ${nameOf(f.id).split(' ')[0]}`, { glyph: 'talk', act: 'tell', args: { to: f.id, key: `route(${s.loc},${routes[0].to})` }, cls: 'sm', tip: `Share a hard-won discovery with ${nameOf(f.id)}\nThe ways from ${placeName(s.loc)}.` }))}</div></div>` : ''}`,
            right: askers.length ? html`<section class="section"><h2>Asking</h2><div class="chips">${askers.map((id) => ui.personChip(id, { word: record(s, id).total ? `${record(s, id).kept} kept` : '' }))}</div></section>` : '',
        };
    };

    // ======================================================================================================================
    // PEOPLE: chips in a grid
    // ======================================================================================================================
    G.views.people = (s) => {
        const p = pp(s), rows = Object.values(p.rel).sort((a, b) => (b.friend - a.friend) || b.fam - a.fam);
        const here = (D().places[s.loc] || { people: [] }).people, strangers = here.filter((x) => !p.rel[x.id]);
        const cell = (x) => html`<div class="pcell${x.dead ? ' dead' : ''}">${ui.personChip(x.id, { word: x.friend ? 'friend' : x.occ || '' })}
            <div class="ladders">${pips('warmth', x.warmth, 'Warmth')}${pips('trust', x.trust, 'Trust')}${pips('respect', x.respect, 'Respect')}<span class="num" data-tip="Known\nHow well you know them">${x.fam}%</span></div>
            <div class="seen">${ui.place(x.seenAt)} <small>${dayWord(s, x.seenDay)}</small>${x.dead ? '' : html`<span class="mini">${ui.link(`#/tavern?to=${x.id}`, ui.glyph('talk'), { tip: 'Tell' })}${ui.link(`#/propose?to=${x.id}`, ui.glyph('heart'), { tip: 'Propose' })}</span>`}</div></div>`;
        const more = ui.state.morePeople, shown = more ? strangers : strangers.slice(0, 8);
        return {
            title: 'People',
            main: html`<h1 class="display">People ${ui.hint('Your own reckoning, in the pack’s words: warmth, trust and respect (three ladders of pips), and how well you know them. They hold their own of you; you cannot see it. The dead are told by the name alone.')}</h1>
                <div class="pgrid">${rows.map(cell)}</div>
                ${strangers.length ? html`<div class="band"><h2 class="tiny">In sight, not met</h2><div class="chips">${shown.map((x) => ui.personChip(x.id, { word: `level ${x.level}` }))}${strangers.length > 8 ? ui.setUi({ morePeople: !more }, more ? 'Fewer' : `+${strangers.length - 8}`) : ''}</div></div>` : ''}`,
            right: '',
        };
    };

    // ======================================================================================================================
    // TAVERN: three session tiles, one share control, the tell as two buttons
    // ======================================================================================================================
    document.addEventListener('change', (e) => {
        if (e.target.id === 'tell-fact') ui.state.tellFact = e.target.value;
        if (e.target.id === 'know-kind') { ui.state.kfilter = e.target.value || null; G.render(); }
        if (e.target.id === 'propose-who') location.hash = `#/propose?to=${e.target.value}&kind=${G.route().query.kind || 'meet'}`;
    });
    document.addEventListener('click', (e) => {
        const b = e.target.closest && e.target.closest('[data-tell]');
        if (!b) return;
        e.preventDefault();
        const sel = document.getElementById('tell-fact');
        G.act('tell', { to: Number(b.dataset.to), key: sel ? sel.value : '' });
    });
    G.views.tavern = (s, route) => {
        const here = D().places[s.loc], tav = tavernOf(here), p = pp(s);
        if (!tav) return { title: 'The tavern', main: html`<h1 class="display">No tavern here</h1>${ui.verb('Choose a way', { glyph: 'travel', hash: '#/travel' })}`, right: '' };
        const share = s.policy.share || 'open', talk = s.policy.tavern_talk || 1, captured = s.loc === 0, tod = s.t % 1440;
        const nextSlot = SESSIONS.findIndex(([, e]) => tod < e);
        const friends = Object.values(p.rel).filter((x) => x.friend).map((x) => x.id), strangersHere = hereIds(s).filter((id) => !friends.includes(id)).slice(0, 4);
        const to = Number(route.query.to) || friends[0], held = heldFacts(s), last = p.last;
        const fact = ui.state.tellFact && held.some((f) => f.key === ui.state.tellFact) ? ui.state.tellFact : held[0] && held[0].key;
        const factOf = held.find((f) => f.key === fact), lieOpen = ui.state.lie && factOf && factOf.lie;
        const tile = (i) => {
            const [a, b] = SESSIONS[i], over = tod >= b;
            return ui.verb(`${fmt.clock(a)}`, { glyph: 'talk', cost: [`to ${fmt.clock(b)}`, over ? 'over' : fmt.span(b - tod)], act: 'hang-out', args: { slot: i }, primary: i === nextSlot, off: over, tip: over ? 'Over for today\nTomorrow’s is the next.' : `The ${slotLabel(i)} session\nSitting it takes you to ${fmt.clock(b)}.` });
        };
        return {
            title: 'The tavern',
            main: html`<h1 class="display">${ui.place(s.loc)} <span class="sub">The Silver Shoal</span> ${ui.hint(captured ? 'Three sessions a day. You sit one, trade what you know and hear what others know. What you hear is what a run of the pack heard in the same chair.' : 'The prototype captured the sessions of the Town of Beginnings only.')}</h1>
                ${G.failureBox(route)}
                <div class="vgrid">${SESSIONS.map((_, i) => tile(i))}</div>
                <div class="controls"><span class="seg" aria-label="What you let slip">${['open', 'guarded', 'secretive'].map((m) => raw(`<button type="button" class="btn quiet${m === share ? ' on' : ''}" data-act="set-policy" data-args='${esc(JSON.stringify({ share: m }))}' data-tip="${esc(`${fmt.cap(m)}\n${letSlip(s, m)} of the ${held.length} things you hold would pass\n${m === 'open' ? 'Every eligible fact passes.' : m === 'guarded' ? 'Secrecy of 300 or more is kept back, even from friends.' : 'Only what people think passes.'}`)}">${fmt.cap(m)}</button>`))}</span>
                    <span class="seg" data-tip="Talks wanted a session">${[1, 2, 3, 4].map((n) => raw(`<button type="button" class="btn quiet${n === talk ? ' on' : ''}" data-act="set-tavern-talk" data-args='${esc(JSON.stringify({ n }))}'>${n}</button>`))}</span></div>
                <div class="band"><h2 class="tiny">Say something ${ui.hint('The honest tell passes the fact as you hold it. A lie is a value of your own that you fill in; nothing is filled in for you. A tell reaches a friend anywhere, a stranger only if they are beside you.')}</h2>
                    <div class="chips">${[...friends, ...strangersHere].map((id) => raw(`<span class="pick${id === to ? ' on' : ''}">${ui.personChip(id, { word: '' })}${id === to ? '' : `<a class="pickgo" href="#/tavern?to=${id}" aria-label="Choose">${ui.glyph('plus')}</a>`}</span>`))}</div>
                    ${held.length ? html`<div class="tellrow"><select id="tell-fact" class="field wide" aria-label="A fact you hold">${held.map((f) => raw(`<option value="${esc(f.key)}"${f.key === fact ? ' selected' : ''}>${esc(f.text)}</option>`))}</select>
                        ${raw(`<button type="button" class="btn" data-tell data-to="${to}">Tell it</button>`)}${factOf && factOf.lie ? ui.setUi({ lie: !ui.state.lie }, 'Lie') : ''}${ui.hint('A lie raises your stress by two and is written in your journal as one.')}</div>
                        ${lieOpen ? html`<div class="tellrow"><input class="field" id="lie-0" inputmode="numeric" placeholder="your own value" aria-label="A value of your own">${raw(`<button type="button" class="btn quiet" data-lie="lie-0" data-to="${to}" data-key="${esc(fact)}">Say it falsely</button>`)}</div>` : ''}` : ''}</div>
                ${last ? ui.card({ head: `The ${slotLabel(last.slot)} session`, glyph: 'talk', cls: 'result' }, last.captured ? html`<div class="gchips">${ui.badge(`${last.learned.length} told`, { tone: 'good' })}${last.changed.length ? ui.badge(`${last.changed.length} firmer`) : ''}${last.met.map((id) => ui.personChip(id, { word: p.rel[id].occ || '' }))}<a href="#/knowledge" class="more">What you know</a></div>` : html`<p class="unheard">The captured sessions are used up.</p>`) : ''}
                ${here.pastimes.length ? html`<div class="band"><h2 class="tiny">Relax</h2><div class="vgrid">${here.pastimes.map((x) => ui.verb(x.name.replace(/^An? /, ''), { glyph: 'relax', cost: { text: `${x.col} col`, tone: 'col' }, act: 'relax', args: { pastime: x.id, hours: 1 }, cls: 'sm', tip: `${x.name}\n1 hour. The cost is paid once.` }))}</div></div>` : ''}`,
            right: html`<section class="section"><h2>The room ${ui.hint('Those you know best are the ones you are most likely to talk with.')}</h2><div class="chips">${Object.values(p.rel).sort((a, b) => b.fam - a.fam).slice(0, 5).map((x) => ui.personChip(x.id, { word: `${x.fam}%` }))}</div></section>
                ${p.told.length ? html`<section class="section"><h2>Told</h2>${p.told.slice(-2).reverse().map((t) => html`<div class="row"><span>${ui.person(t.to)}</span><span class="detail">${t.lie ? 'a lie' : 'honest'}</span></div>`)}</section>` : ''}`,
        };
    };

    // ======================================================================================================================
    // KNOWLEDGE: belief chips, confidence as a ring, age as a dot
    // ======================================================================================================================
    const ring = (conf) => {
        const w = words('belief-confidence'), at = Math.max(0, w.indexOf(conf)), c = 2 * Math.PI * 7;
        return raw(`<svg class="cring" viewBox="0 0 18 18" aria-hidden="true"><circle class="t" cx="9" cy="9" r="7"/><circle class="a" cx="9" cy="9" r="7" stroke-dasharray="${(c * at / (w.length - 1)).toFixed(1)} ${c.toFixed(1)}" transform="rotate(-90 9 9)"/></svg>`);
    };
    const adot = (age) => { const w = words('belief-age'), at = Math.max(0, w.indexOf(age)); return raw(`<i class="adot a${at}" aria-hidden="true"></i>`); };
    function beliefChip(s, b, fresh) {
        return raw(`<button type="button" class="bchip${fresh ? ' fresh' : ''}" ${refAttr('belief', b.key)}>${ring(b.conf)}<span class="bn">${esc(subject(b))}<small>${esc(b.value)}</small></span>${adot(b.age)}</button>`);
    }
    G.views.knowledge = (s) => {
        const all = s.beliefs.map(parseBelief).filter(Boolean), told = all.filter((b) => b.source === 'told'), seen = all.filter((b) => b.source === 'seen');
        const kinds = [...new Set(all.map((b) => b.kind))], f = ui.state.kfilter, show = (list) => (f ? list.filter((b) => b.kind === f) : list);
        const more = ui.state.moreKnow, cap = more ? 999 : 12;
        const last = pp(s).last, recent = new Set(last ? [...last.learned, ...last.changed] : []);
        const group = (title, list, glyph) => html`<div class="band"><h2 class="tiny">${ui.glyph(glyph)} ${title} <span class="aside">${list.length}</span></h2><div class="chips beliefs">${list.slice(0, cap).map((b) => html`${beliefChip(s, b, recent.has(b.line))}${b.by ? html`<span class="by">${ui.person(b.by.id)}</span>` : ''}`)}${list.length > cap ? ui.setUi({ moreKnow: true }, `+${list.length - cap}`) : ''}${list.length === 0 ? html`<span class="unheard">nothing yet</span>` : ''}</div></div>`;
        return {
            title: 'What you know',
            main: html`<h1 class="display">What you know ${ui.hint(`Each chip is a thing you hold to be true. The ring is how sure you are (${words('belief-confidence').join(', ')}); the dot is how old it is (${words('belief-age').join(', ')}). Hover for how it reached you.`)}</h1>
                <div class="controls"><select id="know-kind" class="field wide" aria-label="Kind"><option value="">All kinds</option>${kinds.map((k) => raw(`<option value="${esc(k)}"${f === k ? ' selected' : ''}>${esc(fmt.cap(LABEL[k] || k))}</option>`))}</select></div>
                ${group('Told to you', show(told), 'people')}${group('Seen yourself', show(seen), 'search')}`,
            right: html`<section class="section"><h2>Held</h2><div class="gchips">${ui.badge(`${all.length} held`)}${ui.badge(`${seen.length} seen`)}${ui.badge(`${told.length} told`)}${ui.badge(`${new Set([...s.stood, ...s.knownWays]).size} on the map`)}</div></section>`,
        };
    };

    // ======================================================================================================================
    // MIND: the plan as a short chain
    // ======================================================================================================================
    G.views.mind = (s) => {
        const plan = PD().plan, p = pp(s), pol = s.policy;
        const node = (label, glyph, tip) => ui.verb(label, { glyph, cls: 'sm', tip });
        const axis = (a) => html`<div class="axis" data-tip="${esc(`${a.title}: ${a.word}\n${a.describe}\n${a.low.join(' · ')} | ${a.high.join(' · ')}`)}" tabindex="0"><span class="k">${a.title}</span><span class="track"><i style="left:${a.value / 10}%"></i></span><span class="w">${a.word}</span></div>`;
        const modes = [['decide', 'You decide', 'you', 'You decide each turn\nNothing acts for you but your reflexes; your standing policy answers when the clock runs out.'], ['plan', 'The plan acts', 'mind', 'The plan acts within limits you set\nA session input, not wired in this prototype.'], ['safety', 'Safe places', 'shield', 'Keep to safe places\nA session input, not wired in this prototype.']];
        return {
            title: 'Mind',
            main: html`<h1 class="display">Mind ${ui.hint('Prototype note\nThe observation’s mind is empty for an external controller: no career, no goals, no intention. What is drawn here is the plan a native player of this same character held in a run of the same seed. For a person to read their own plan the observation would have to carry it: a contract change, not made here.')}</h1>
                <div class="chain">${node(plan.career.text, 'make', `Way of life\n${plan.career.text}: ${plan.career.why}`)}<span class="arrow">${ui.glyph('plus')}</span>${plan.aims.map((a) => node(a, 'star', `An aim\n${a}`))}<span class="arrow">›</span>${node('Doing now', 'explore', `Doing now\n${plan.intention[0]}\nLater: ${plan.intention[1]}`)}</div>
                <div class="band"><h2 class="tiny">Who acts when you do not answer</h2><div class="vgrid">${modes.map(([id, label, glyph, tip]) => ui.verb(label, { glyph, act: 'set-plan-mode', args: { mode: id }, on: p.mode === id, tip }))}</div></div>
                <div class="gchips">${ui.badge(`drink below ${pol.potion_below / 10}%`, { tip: 'Reflex\nDrink a draught below this share of health.' })}${ui.badge(`leave below ${pol.retreat_below / 10}%`, { tip: 'Reflex\nLeave a fight below this share of health.' })}${ui.badge(`talk ${pol.tavern_talk || 1}`, { tip: 'Reflex\nConversations a tavern session.' })}${ui.badge(pol.share || 'open', { tip: 'Reflex\nWhat you let slip.' })}${ui.badge(pol.lodging, { tip: 'Reflex\nWhere you sleep away from home.' })}</div>`,
            right: html`<section class="section"><h2>Temperament</h2><div class="temper">${PD().axes.map(axis)}</div></section>`,
        };
    };

    // ======================================================================================================================
    // PROPOSE: kind tiles, then the terms
    // ======================================================================================================================
    G.views.propose = (s, route) => {
        const p = pp(s), friends = Object.values(p.rel).filter((x) => x.friend).map((x) => x.id), here = hereIds(s).filter((id) => !friends.includes(id)).slice(0, 8);
        const to = Number(route.query.to) || friends[0], kind = route.query.kind || 'meet', row = p.rel[to];
        const ans = p.answers[to] || { accepted: 0, refused: 0, unanswered: 0 };
        const kinds = [['meet', 'Meet', 'map', 'a meeting face to face'], ['party-invite', 'Party', 'people', 'an invitation to hunt together as a party'], ['outing', 'Bath', 'relax', 'an outing for a bath'], ['date', 'Date', 'heart', 'a date'], ['friend', 'Friend', 'people', 'to be friends']];
        const sel = kinds.find((k) => k[0] === kind) || kinds[0];
        const mine = p.commits.filter((c) => c.mine && c.with === to).slice(-3).reverse();
        const ladder = (sc, w) => html`<div class="row"><span>${fmt.cap(sc)}</span><span>${pips(sc, w, fmt.cap(sc))}</span></div>`;
        return {
            title: 'Propose',
            main: html`<h1 class="display">Ask ${ui.person(to)} ${ui.hint('What they will say is not yours to see. You see only what they have answered you before. The pack has more kinds; these five are the ones whose answers were captured.')}</h1>
                ${G.failureBox(route)}
                <div class="controls"><select id="propose-who" class="field wide" aria-label="Whom to ask">${[...friends, ...here].map((id) => raw(`<option value="${id}"${id === to ? ' selected' : ''}>${esc(nameOf(id))}</option>`))}</select></div>
                <div class="vgrid">${kinds.map(([id, label, glyph, text]) => ui.verb(label, { glyph, hash: `#/propose?to=${to}&kind=${id}`, on: id === sel[0], tip: fmt.cap(text) }))}</div>
                <div class="terms">${ui.place(s.loc)}${ui.stepper('phours', 24, { min: 24, max: 24, unit: ' h', tip: 'The window\nFrom now for 24 hours, as the realm’s own proposals use. Only this was captured.' })}${ui.primary('propose', { to, kind: sel[0] }, 'Send')}</div>
                ${mine.length ? html`<div class="chips">${mine.map((c) => promiseChip(s, c))}</div>` : ''}`,
            right: html`<section class="section"><h2>${ui.person(to)}</h2>${row ? html`${ladder('warmth', row.warmth)}${ladder('trust', row.trust)}${ladder('respect', row.respect)}<div class="row"><span>Answered you</span><span class="detail" data-tip="Accepted, refused, unanswered">${ans.accepted} · ${ans.refused} · ${ans.unanswered}</span></div>` : html`<p class="unheard">Not met.</p>`}</section>`,
        };
    };
})();

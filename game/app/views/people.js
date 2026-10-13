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
            return { ...out, feed: `Refused ${who}'s offer of ${phraseOf(m)}.`, kind: 'message' };
        }
        const c = commitOf(s, m, 'active');
        if (kindKey(m.content) === 'membership') {
            // Koharu Tanaka's band is Ash Branch of the Cold Spring, not West Wind; accepting it does not move the realm onto Yuto Ito's branch.
            if (m.frm === 55) {
                s.band = 'Ash Branch of the Cold Spring'; s.branch = prev.branch;
                s.journal.pop();
                return { feed: `Accepted ${who}'s offer and joined ${s.band}.`, kind: 'message', journal: `${ME()} joined ${s.band}.` };
            }
            c.duties = [`each owes the other membership of ${s.band}`];
        }
        return { ...out, feed: kindKey(m.content) === 'membership' ? `Accepted ${who}'s offer and joined ${s.band}.` : `Accepted ${who}'s offer of ${phraseOf(m)}, a window to ${clockOf(s, m.end)}.`, kind: 'message' };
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
                if (was !== c.state) s.feed.push({ t: at, text: c.mine ? `${nameOf(c.with)} answered your ask of ${KIND_WORD[c.kind] || c.kind}: ${c.state}${c.col ? `, ${-c.col} col` : ''}.` : `Kept your word to ${nameOf(c.with)} on ${c.phrase}${c.col ? `, ${-c.col} col` : ''}.`, kind: 'message' });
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
        const text = rec ? `Sat the ${slotLabel(slot)} session at The Silver Shoal: ${learned.length} things heard${changed.length ? `, ${changed.length} firmed up` : ''}${met.length ? `, ${met.length} people new to you` : ''}.` : `Sat the ${slotLabel(slot)} session at The Silver Shoal. The captured sessions are used up; nothing new is told.`;
        return { minutes, route: '#/tavern', feed: text, kind: 'message' };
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
        return { feed: lie ? `Lied to ${name} about ${fact.text.split(':')[0]}: said ${args.value}. Stress rose to ${s.stress} of 100.` : `Told ${name} about ${fact.text.split(':')[0]}.`, kind: 'message' };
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
        return { feed: `Asked ${name} for ${KIND_WORD[kind]}, a window of 24 hours.`, kind: 'message', route: '#/messages' };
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

    // Shared pieces of the instrument screens. Nothing here scrolls and nothing is hidden behind a control: a long list is a paged table (ui.pagedTable) with its
    // pager always drawn, the categories are visible tabs, and a find box filters by name.
    const weaponOf = (id) => { const x = (D().places[S0().loc].people || []).find((p) => p.id === id) || {}; return x; };
    const weaponCell = (w) => (w ? (D().items[w] ? ui.item(w, { label: w.replace("Recruit's Practice ", '') }) : w) : raw('<span class="detail">—</span>'));
    const ladder3 = (x) => html`<span class="lad">${pips('warmth', x.warmth, 'Warmth')}${pips('trust', x.trust, 'Trust')}${pips('respect', x.respect, 'Respect')}</span>`;
    const askRow = (s, id, extra) => { const v = weaponOf(id), r = pp(s).rel[id]; return [html`${ui.personChip(id, { word: extra || (r && r.friend ? 'friend' : '') })}`, v.level ?? '—', v.age ?? '—', weaponCell(v.weapon)]; };
    const refCell = (kind, id, body) => raw(`<button type="button" class="ref plain" ${refAttr(kind, id)}>${part(body)}</button>`);
    const findBox = (id, key, placeholder) => raw(`<input class="field find" id="${id}" data-key="${id}" type="search" placeholder="${esc(placeholder)}" value="${esc(ui.state[key] || '')}" aria-label="${esc(placeholder)}">`);
    const matches = (text, q) => !q || String(text).toLowerCase().includes(String(q).toLowerCase());
    const toolbar = (tabs, key, find) => html`<div class="toolbar">${ui.tabs(tabs, key)}${find || ''}</div>`;
    document.addEventListener('input', (e) => {
        const map = { 'people-find': 'pfind', 'know-find': 'kfind' }, key = map[e.target.id];
        if (key) { ui.state[key] = e.target.value; G.render(); }
    });

    // ======================================================================================================================
    // MESSAGES: proposals, promises and offers as tabs over one fitted region
    // ======================================================================================================================
    G.views.messages = (s, route) => {
        const open = s.messages.filter((m) => m.state === 'proposed' && (m.end === null || m.end > s.t)).sort((a, b) => (a.end === null) - (b.end === null) || a.end - b.end);
        const p = pp(s), commits = commitList(s).slice().reverse();
        const n = (st) => commits.filter((c) => c.state === st).length;
        const friends = Object.values(p.rel).filter((x) => x.friend), routes = (D().places[s.loc] || { routes: [] }).routes;
        const weigh = (m) => {
            const r = p.rel[m.frm], rec = record(s, m.frm), c = m.content.proposal[kindKey(m.content)], at = c && c.at;
            const cell = (k, v, tip) => html`<div data-tip="${tip}" tabindex="0"><dt>${k}</dt><dd>${v}</dd></div>`;
            return html`<dl class="weigh">${cell('You stand', r ? `${r.warmth}, ${r.trust}` : 'a stranger', r ? `${r.friend ? 'Friend' : 'Known'}\nwarmth ${r.warmth}, trust ${r.trust}, respect ${r.respect}` : 'You have not met')}
                ${cell('Before this', rec.total ? `${rec.kept} kept of ${rec.total}` : 'nothing yet', rec.total ? `${rec.kept} kept, ${rec.refused} refused, ${rec.lapsed} lapsed, ${rec.open} open` : 'Nothing between you yet')}
                ${cell('Where', at !== undefined ? `${placeName(at)}, ${routeMinutes(s, at)}` : 'none named', 'How far the place is from you')}
                ${cell('You are', wordFor('fatigue', s.fatigue), `Fatigue ${s.fatigue} of 1,000${s.stress >= 20 ? `\n${wordFor('stress', s.stress)}` : ''}`)}</dl>`;
        };
        const card = (m, i) => { const v = weaponOf(m.frm); return html`<article class="rowcard${i === 0 ? ' first' : ''}" data-key="msg-${m.id}">
            <header>${ui.personChip(m.frm, { word: p.rel[m.frm] && p.rel[m.frm].friend ? 'friend' : '' })}<span class="detail">${v.level ? `level ${v.level} · age ${v.age}` : ''}</span><span class="when">${m.end === null ? 'no end set' : `${clockOf(s, m.start)} to ${clockOf(s, m.end)}`}</span></header>
            <p class="said">${verb(s, m)}</p>${windowBar(s, m)}${weigh(m)}
            <div class="answers">${i === 0 ? ui.primary('reply', { id: m.id, accept: true }, 'Accept') : ui.btn('reply', { id: m.id, accept: true }, 'Accept')}${ui.btn('reply', { id: m.id, accept: false }, 'Refuse')}</div></article>`; };
        const tab = ui.tab('messages', 'asks');
        const body = tab === 'asks' ? (open.length ? ui.pager(open, { key: 'asks', noun: 'messages', render: card }) : html`<p class="unheard">Nothing waits on you.</p>`)
            : tab === 'promises' ? (commits.length ? ui.pagedTable(['Who', 'What', 'Window', 'State'], commits.map((c) => ({ cells: [ui.personChip(c.with, { word: c.mine ? 'you asked' : '' }), refCell('promise', c.cid, c.kind === 'membership' ? `membership of ${s.band || 'a band'}` : c.phrase || KIND_WORD[c.kind]), c.end === null ? 'no end' : `${fmt.clock(c.start)} to ${fmt.clock(c.end)}`, tag(c.state)] })), { key: 'promises', noun: 'promises' }) : html`<p class="unheard">No promises yet.</p>`)
            : (routes.length && friends.length ? ui.pagedTable(['Offer', 'Ways', ''], friends.map((f) => [html`Share the ways from ${ui.place(s.loc)} with ${ui.personChip(f.id)}`, routes.map((x) => `${x.minutes} min`).join(' · '), ui.btn('tell', { to: f.id, key: `route(${s.loc},${routes[0].to})` }, 'Tell')]), { key: 'offers', noun: 'offers', align: 'llr' }) : html`<p class="unheard">No offers.</p>`);
        return {
            title: 'Messages',
            main: html`${ui.kind('Messages')}<h1 class="display">${open.length ? `${open.length} waiting for your answer` : 'Nothing waits on you'} ${ui.hint('A meeting, a date, an outing or a party is kept by being there inside its window. A band has no end set. Offers are suggestions: use, change or ignore them.')}</h1>
                ${ui.facts([['Waiting', String(open.length)], ['Open promises', String(n('active') + n('proposed'))], ['Kept', String(n('kept'))], ['Lapsed', String(n('lapsed') + n('refused'))]])}
                ${G.failureBox(route)}
                ${ui.tabs([{ id: 'asks', label: 'Asked of you', count: open.length }, { id: 'promises', label: 'Promises', count: commits.length }, { id: 'offers', label: 'Offers', count: routes.length && friends.length ? friends.length : 0 }], 'messages')}
                <section class="fill">${body}</section>`,
        };
    };

    // ======================================================================================================================
    // PEOPLE: the people you know and those in sight, as tabs over one paged table, with a find box
    // ======================================================================================================================
    G.views.people = (s) => {
        const p = pp(s), rows = Object.values(p.rel).sort((a, b) => (b.friend - a.friend) || b.fam - a.fam);
        const here = (D().places[s.loc] || { people: [] }).people, strangers = here.filter((x) => !p.rel[x.id]);
        const q = ui.state.pfind || '', tab = ui.tab('people', 'known');
        const acts = (id, dead) => (dead ? '' : html`<span class="racts">${ui.link(`#/tavern?to=${id}`, 'Tell', { btn: true })}${ui.link(`#/propose?to=${id}`, 'Propose', { btn: true })}</span>`);
        const known = rows.filter((x) => matches(x.name, q)), sight = strangers.filter((x) => matches(x.name, q));
        const table = tab === 'known'
            ? ui.pagedTable(['Name', 'Lv', 'Age', 'Carries', 'W · T · R', 'Known', 'Last seen', ''], known.map((x) => ({ cls: x.dead ? 'dead' : '', cells: [...askRow(s, x.id, x.occ || ''), ladder3(x), `${x.fam}%`, html`${ui.place(x.seenAt)} <span class="detail">${dayWord(s, x.seenDay)}</span>`, acts(x.id, x.dead)] })), { key: 'people', noun: 'people', align: 'lrlllrll', cls: 'tight' })
            : ui.pagedTable(['Name', 'Lv', 'Age', 'Carries', ''], sight.map((x) => [...askRow(s, x.id), acts(x.id)]), { key: 'people-sight', noun: 'people' });
        return {
            title: 'People',
            main: html`${ui.kind('People')}<h1 class="display">${rows.length} known ${ui.hint('Your own reckoning in the pack’s words: warmth, trust and respect as three ladders of pips, and how well you know them. They hold their own of you; you cannot see it. The dead are told by the name alone.')}</h1>
                ${ui.facts([['Friends', String(rows.filter((x) => x.friend).length)], ['Known', String(rows.length)], ['In sight', String(here.length)], ['Not met', String(strangers.length)]])}
                ${toolbar([{ id: 'known', label: 'You know', count: rows.length }, { id: 'sight', label: 'In sight, not met', count: strangers.length }], 'people', findBox('people-find', 'pfind', 'Find by name'))}
                <section class="fill">${table}</section>`,
        };
    };

    // ======================================================================================================================
    // TAVERN: sessions, the tell composer with the honest tell and the lie both in view, what was said
    // ======================================================================================================================
    document.addEventListener('change', (e) => {
        if (e.target.id === 'tell-fact') ui.state.tellFact = e.target.value;
        if (e.target.id === 'tell-to') location.hash = `#/tavern?to=${e.target.value}`;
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
        if (!tav) return { title: 'The tavern', main: html`${ui.kind('Hang out')}<h1 class="display">No tavern here</h1>${ui.link('#/travel', 'Choose a way', { btn: true })}` };
        const share = s.policy.share || 'open', talk = s.policy.tavern_talk || 1, captured = s.loc === 0, tod = s.t % 1440;
        const nextSlot = SESSIONS.findIndex(([, e]) => tod < e);
        const known = Object.values(p.rel).sort((a, b) => b.fam - a.fam), friends = known.filter((x) => x.friend).map((x) => x.id), strangersHere = hereIds(s).filter((id) => !friends.includes(id)).slice(0, 4);
        const to = Number(route.query.to) || friends[0], held = heldFacts(s), last = p.last;
        const fact = ui.state.tellFact && held.some((f) => f.key === ui.state.tellFact) ? ui.state.tellFact : held[0] && held[0].key;
        const factOf = held.find((f) => f.key === fact);
        const sessionRow = (i) => { const [a, b] = SESSIONS[i], over = tod >= b; return { cls: over ? 'dim' : '', cells: [`${fmt.clock(a)} to ${fmt.clock(b)}`, over ? 'over for today' : tod >= a ? `${fmt.span(b - tod)} left` : `in ${fmt.span(a - tod)}`, html`${known.slice(0, 3).map((x) => ui.personChip(x.id))}`, over ? ui.btn('hang-out', { slot: i }, 'Sit', { off: true }) : i === nextSlot ? ui.primary('hang-out', { slot: i }, 'Sit') : ui.btn('hang-out', { slot: i }, 'Sit')] }; };
        const shareSeg = html`<span class="seg">${['open', 'guarded', 'secretive'].map((m) => raw(`<button type="button" class="btn quiet${m === share ? ' on' : ''}" data-act="set-policy" data-args='${esc(JSON.stringify({ share: m }))}' data-tip="${esc(`${fmt.cap(m)}\n${letSlip(s, m)} of the ${held.length} things you hold would pass`)}">${fmt.cap(m)} · ${letSlip(s, m)}</button>`))}</span><span class="seg" data-tip="Talks wanted a session">${[1, 2, 3, 4].map((k) => raw(`<button type="button" class="btn quiet${k === talk ? ' on' : ''}" data-act="set-tavern-talk" data-args='${esc(JSON.stringify({ n: k }))}'>${k}</button>`))}</span>`;
        const told = last && last.captured ? last.learned.concat(last.changed).map(parseBelief).filter(Boolean) : [];
        const tab = ui.tab('tavern', 'said');
        const said = [...told.map((b) => [refCell('belief', b.key, fmt.cap(LABEL[b.kind] || b.kind) + ': ' + subject(b)), b.value, html`${ring(b.conf)} ${b.conf}`, b.by ? ui.personChip(b.by.id) : 'seen']), ...(last ? last.met.map((id) => [ui.personChip(id, { word: p.rel[id].occ || '' }), 'met', '', '']) : [])];
        const body = tab === 'said' ? (said.length ? ui.pagedTable(['Told to you', 'Value', 'Sure', 'From'], said, { key: 'said', noun: 'things told' }) : html`<p class="unheard">${last ? 'The captured sessions are used up.' : 'Sit a session to be told things.'}</p>`)
            : ui.pagedTable(null, here.pastimes.map((x) => [x.name, html`<span class="col">${x.col} col</span>`, ui.btn('relax', { pastime: x.id, hours: 1 }, '1 h')]), { key: 'relax', noun: 'pastimes', align: 'lrr' });
        return {
            title: 'The tavern',
            main: html`${ui.kind(`Hang out · ${here.name}`)}<h1 class="display">The Silver Shoal ${ui.hint(captured ? 'Three sessions a day. You sit one, trade what you know and hear what others know. What you hear is what a run of the pack heard in the same chair. The honest tell passes the fact as you hold it; a lie is a value of your own, it raises your stress by two and is written as a lie. A tell reaches a friend anywhere, a stranger only if they are beside you.' : 'The prototype captured the sessions of the Town of Beginnings only.')}</h1>
                ${G.failureBox(route)}
                <section class="section"><h2>Sessions <span class="aside">${shareSeg}</span></h2>${ui.table(['When', 'Now', 'Who might come', ''], SESSIONS.map((_, i) => { const r = sessionRow(i); return { cls: r.cls, cells: [r.cells[0], r.cells[1], r.cells[2], r.cells[4]] }; }))}</section>
                <section class="section"><h2>Say something</h2>
                    <div class="form"><label>To <select id="tell-to" class="field" aria-label="To whom">${[...friends, ...strangersHere].map((id) => raw(`<option value="${id}"${id === to ? ' selected' : ''}>${esc(nameOf(id))}</option>`))}</select></label>
                    <label>About <select id="tell-fact" class="field wide" aria-label="A fact you hold">${held.slice(0, 14).map((f) => raw(`<option value="${esc(f.key)}"${f.key === fact ? ' selected' : ''}>${esc(f.text)}</option>`))}</select></label>
                    ${raw(`<button type="button" class="btn" data-tell data-to="${to}"${held.length ? '' : ' disabled'}>Tell it</button>`)}
                    <label>Or say instead <input class="field" id="lie-0" data-key="lie-0" inputmode="numeric" placeholder="your own value" aria-label="A value of your own"></label>${raw(`<button type="button" class="btn quiet${factOf && factOf.lie ? '' : ' off'}" data-lie="lie-0" data-to="${to}" data-key="${esc(fact || '')}" data-tip="${factOf && factOf.lie ? 'Tell it falsely\nA lie raises your stress by two.' : 'This kind of fact cannot be lied about'}">Tell it falsely</button>`)}</div></section>
                ${ui.tabs([{ id: 'said', label: last ? `The ${slotLabel(last.slot)} session` : 'What was said', count: said.length }, { id: 'relax', label: 'Relax' }], 'tavern')}
                <section class="fill">${body}</section>`,
        };
    };

    // ======================================================================================================================
    // KNOWLEDGE: a paged table of beliefs, told and seen as tabs, a find box
    // ======================================================================================================================
    const ring = (conf) => {
        const w = words('belief-confidence'), at = Math.max(0, w.indexOf(conf)), c = 2 * Math.PI * 7;
        return raw(`<svg class="cring" viewBox="0 0 18 18" aria-hidden="true"><circle class="t" cx="9" cy="9" r="7"/><circle class="a" cx="9" cy="9" r="7" stroke-dasharray="${(c * at / (w.length - 1)).toFixed(1)} ${c.toFixed(1)}" transform="rotate(-90 9 9)"/></svg>`);
    };
    G.views.knowledge = (s) => {
        const all = s.beliefs.map(parseBelief).filter(Boolean), told = all.filter((b) => b.source === 'told'), seen = all.filter((b) => b.source === 'seen');
        const q = ui.state.kfind || '', tab = ui.tab('know', 'all');
        const pool = tab === 'told' ? told : tab === 'seen' ? seen : all.slice().sort((a, b) => (b.source === 'told') - (a.source === 'told'));
        const list = pool.filter((b) => matches(`${LABEL[b.kind] || b.kind} ${subject(b)} ${b.value}`, q));
        const last = pp(s).last, recent = new Set(last ? [...last.learned, ...last.changed] : []);
        const rows = list.map((b) => ({ cls: recent.has(b.line) ? 'fresh' : '', cells: [refCell('belief', b.key, `${fmt.cap(LABEL[b.kind] || b.kind)} · ${subject(b)}`), b.value, html`<span class="sure" data-tip="${words('belief-confidence').join(' · ')}">${ring(b.conf)} ${b.conf}</span>`, b.age, b.by ? html`told by ${ui.personChip(b.by.id)}` : 'seen yourself'] }));
        return {
            title: 'What you know',
            main: html`${ui.kind('What you hold to be true')}<h1 class="display">${all.length} held ${ui.hint(`Each row says how sure you are (${words('belief-confidence').join(', ')}), how old it is (${words('belief-age').join(', ')}) and how it reached you.`)}</h1>
                ${ui.facts([['Seen', String(seen.length)], ['Told', String(told.length)], ['On your map', String(new Set([...s.stood, ...s.knownWays]).size)], ['Certain', String(all.filter((b) => b.conf === 'certain').length)]])}
                ${toolbar([{ id: 'all', label: 'All', count: all.length }, { id: 'told', label: 'Told to you', count: told.length }, { id: 'seen', label: 'Seen yourself', count: seen.length }], 'know', findBox('know-find', 'kfind', 'Find a belief'))}
                <section class="fill">${ui.pagedTable(['Fact', 'Value', 'Sure', 'Age', 'How it arrived'], rows, { key: 'know', noun: 'beliefs' })}</section>`,
        };
    };

    // ======================================================================================================================
    // MIND: the plan, who acts, and the temperament as tabs
    // ======================================================================================================================
    G.views.mind = (s) => {
        const plan = PD().plan, p = pp(s), pol = s.policy, tab = ui.tab('mind', 'plan');
        const modes = [['decide', 'You decide each turn', 'Nothing acts for you but your reflexes; your standing policy answers when the clock runs out.'], ['plan', 'The plan acts within limits', 'A session input, not wired in this prototype.'], ['safety', 'Keep to safe places', 'A session input, not wired in this prototype.']];
        const body = tab === 'plan' ? ui.pagedTable(['', 'What', 'Why', 'Since'], [['Way of life', plan.career.text, plan.career.why, 'day 0'], ...plan.aims.map((a, i) => [`Aim ${i + 1}`, a, plan.career.why.split(',')[0], 'day 0']), ['Doing now', plan.intention[0], 'after the aim of a better blade', 'day 0'], ['Later', plan.intention[1], 'after the aim of coin', 'day 0']], { key: 'plan', noun: 'plan rows' })
            : tab === 'acts' ? ui.pagedTable(null, modes.map(([id, t, d]) => ({ cls: p.mode === id ? 'on' : '', cells: [t, html`<span class="detail">${d}</span>`, ui.btn('set-plan-mode', { mode: id }, p.mode === id ? 'Selected' : 'Choose', { off: p.mode === id })] })), { key: 'modes', noun: 'modes' })
            : ui.pagedTable(['Axis', 'From', '', 'To', 'You'], PD().axes.map((a) => [raw(`<span data-tip="${esc(`${a.title}\n${a.describe}`)}" tabindex="0">${esc(a.title)}</span>`), a.low[0], raw(`<span class="track"><i style="left:${a.value / 10}%"></i></span>`), a.high[0], html`<b>${a.word}</b>`]), { key: 'temper', noun: 'axes', cls: 'temper' });
        return {
            title: 'Mind',
            main: html`${ui.kind('The plan, and your say over it')}<h1 class="display">Mind ${ui.hint('Prototype note\nThe observation’s mind is empty for an external controller: no career, no goals, no intention. This is the plan a native player of the same character held in a run of the same seed. For a person to read their own plan the observation would have to carry it: a contract change, not made here.')}</h1>
                ${ui.facts([['Way of life', plan.career.text], ['Aims', String(plan.aims.length)], ['Drink below', `${pol.potion_below / 10}%`], ['Leave below', `${pol.retreat_below / 10}%`]])}
                ${ui.tabs([{ id: 'plan', label: 'The plan' }, { id: 'acts', label: 'Who acts when you do not answer' }, { id: 'temper', label: 'Temperament' }], 'mind')}
                <section class="fill">${body}</section>`,
        };
    };

    // ======================================================================================================================
    // PROPOSE: kind rows, then the terms
    // ======================================================================================================================
    G.views.propose = (s, route) => {
        const p = pp(s), friends = Object.values(p.rel).filter((x) => x.friend).map((x) => x.id), here = hereIds(s).filter((id) => !friends.includes(id)).slice(0, 8);
        const to = Number(route.query.to) || friends[0], kind = route.query.kind || 'meet', row = p.rel[to];
        const ans = p.answers[to] || { accepted: 0, refused: 0, unanswered: 0 };
        const kinds = [['meet', 'Meet', 'a meeting face to face', 'practical'], ['party-invite', 'Party', 'hunt together as a party', 'social'], ['outing', 'Outing', 'a bath together', 'social'], ['date', 'Date', 'a date', 'social'], ['friend', 'Friend', 'to be friends', 'social']];
        const sel = kinds.find((k) => k[0] === kind) || kinds[0];
        return {
            title: 'Propose',
            main: html`${ui.kind('Propose · asking someone')}<h1 class="display">Ask <select id="propose-who" class="field" aria-label="Whom to ask">${[...friends, ...here].map((id) => raw(`<option value="${id}"${id === to ? ' selected' : ''}>${esc(nameOf(id))}</option>`))}</select> ${ui.hint('What they will say is not yours to see: you see only what they have answered you before. The pack has more kinds; these five are the ones whose answers were captured.')}</h1>
                ${ui.facts([['Warmth', row ? row.warmth : 'not met'], ['Trust', row ? row.trust : 'not met'], ['Respect', row ? row.respect : 'not met'], ['Answered you', `${ans.accepted} · ${ans.refused} · ${ans.unanswered}`]])}
                ${G.failureBox(route)}
                <section class="section"><h2>What to ask</h2>${ui.table(['Kind', 'What', 'Class', ''], kinds.map(([id, label, text, cls]) => ({ cls: id === sel[0] ? 'on' : '', cells: [label, text, cls, ui.link(`#/propose?to=${to}&kind=${id}`, id === sel[0] ? 'Chosen' : 'Choose', { btn: true })] })))}</section>
                <section class="section"><h2>Terms</h2>${ui.table(['Where', 'From', 'Until', 'Window', ''], [[ui.place(s.loc), clockOf(s, s.t), clockOf(s, s.t + 1440), html`${ui.stepper('phours', 24, { min: 24, max: 24, unit: ' h', tip: 'Only a 24-hour window was captured.' })}`, ui.primary('propose', { to, kind: sel[0] }, 'Send')]])}</section>`,
        };
    };
})();

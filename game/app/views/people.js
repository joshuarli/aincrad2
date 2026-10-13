/* views/people.js: the people area, in the open folio. Screens: messages, people, tavern, knowledge, mind, propose.
   Each returns the folio's props (heading, plate, left, main); a list is a fitted pager with its one 'All <things>' button, and the tavern's sessions
   go on the diary through G.ahead.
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
    const tag = (state) => ui.pill(STATE_TAG[state][0], STATE_TAG[state][1]);
    const routeMinutes = (s, id) => { if (id === s.loc) return 'here'; const r = D().places[s.loc].routes.find((x) => x.to === id); return r ? `${r.minutes} min` : 'not walked'; };
    // What has passed between the person and someone, counted from the commitments the realm lists.
    const record = (s, id) => {
        const list = commitList(s).filter((c) => c.with === id), n = (st) => list.filter((c) => c.state === st).length;
        return { kept: n('kept'), lapsed: n('lapsed'), refused: n('refused'), open: n('active') + n('proposed'), total: list.length };
    };
    const verb = (s, m) => {
        const k = kindKey(m.content), c = m.content.proposal[k] || {};
        if (k === 'membership') return html`asks you to join a band.`;
        if (k === 'party-invite') return html`asks you to hunt as a party.`;
        if (k === 'date') return html`asks you on a date at ${ui.place(c.at)}.`;
        if (k === 'outing') return html`asks you to a bath at ${ui.place(c.at)}.`;
        if (k === 'meet') return html`asks to meet at ${ui.place(c.at)}.`;
        if (k === 'meal') return html`offers a meal of ${ui.item(itemOfKind(c.dish))}.`;
        return html`${G.messageText(m)}.`;
    };
    const ring = (conf) => {
        const w = words('belief-confidence'), at = Math.max(0, w.indexOf(conf)), c = 2 * Math.PI * 7;
        return raw(`<svg class="cring" viewBox="0 0 18 18" aria-hidden="true"><circle class="t" cx="9" cy="9" r="7"/><circle class="a" cx="9" cy="9" r="7" stroke-dasharray="${(c * at / (w.length - 1)).toFixed(1)} ${c.toFixed(1)}" transform="rotate(-90 9 9)"/></svg>`);
    };
    const refCell = (kind, id, body) => ui.ref('lore', String(body), { id, know: kind });
    const weaponOf = (s, id) => (D().places[s.loc].people || []).find((p) => p.id === id) || {};
    const weaponWord = (w) => String(w || '').replace("Recruit's Practice ", '').toLowerCase();
    const levelAge = (s, id) => { const v = weaponOf(s, id); return v.level ? `level ${v.level} · age ${v.age}` : v.age ? `age ${v.age}` : ''; };
    const ladder3 = (x) => html`<span class="lad">${pips('warmth', x.warmth, 'Warmth')}${pips('trust', x.trust, 'Trust')}${pips('respect', x.respect, 'Respect')}</span>`;
    const matches = (text, q) => !q || String(text).toLowerCase().includes(String(q).toLowerCase());
    const findBox = (id, key, placeholder) => raw(`<input class="field find" id="${id}" data-key="${id}" type="search" placeholder="${esc(placeholder)}" value="${esc(ui.state[key] || '')}" aria-label="${esc(placeholder)}">`);
    document.addEventListener('input', (e) => {
        const key = { 'people-find': 'pfind', 'know-find': 'kfind' }[e.target.id];
        if (key) { ui.state[key] = e.target.value; G.render(); }
    });
    // A button that is a link, drawn as the folio's small pill button; `on` marks the chosen one of a set.
    const chip = (hash, label, on) => raw(`<a class="btn sm${on ? ' on' : ''}" href="${esc(hash)}"${on ? ' aria-current="true"' : ''}>${esc(label)}</a>`);
    // A region of a leaf that shows what fits of its list. It takes room in proportion to the rows it holds (n rows of `unit` row-heights, and its head), not to what
    // happens to fit, so each list is fitted against a size that does not depend on the lists beside it. An empty one takes only its own height. The 'All <things>'
    // button stands at the head's right end, and a head's own aside leaves it room.
    const share = (title, body, o) => html`<div class="sect pg top${o.n ? '' : ' none'}${o.cls ? ' ' + o.cls : ''}" data-key="${o.key}" style="flex-grow:${((o.n || 0) * (o.unit || 1) + 0.6).toFixed(2)}"><div class="lh"><span class="sc">${title}</span>${o.aside ? html`<span class="fine">${o.aside}</span>` : ''}</div>${body}</div>`;
    const empty = (text) => html`<p class="empty">${text}</p>`;
    // The scenes of this area's plates, in the 588 x 224 box every scene shares (concept art replaces them through the plate's banner slot).
    ui.scenes.desk = (k) => `<rect width="588" height="224" style="fill:color-mix(in srgb, var(--col) 24%, var(--ink))"/><rect x="392" y="24" width="150" height="104" fill="url(#${k}-sky)"/><g style="stroke:color-mix(in srgb, var(--col) 30%, var(--ink));stroke-width:5;fill:none"><rect x="392" y="24" width="150" height="104"/><path d="M467 24V128M392 76H542"/></g>
        <circle cx="96" cy="80" r="120" fill="url(#${k}-glow)" opacity=".6"/><path d="M82 52h28l6 40H76z" style="fill:color-mix(in srgb, var(--lit) 70%, var(--ink));stroke:var(--brass);stroke-width:3"/><rect x="88" y="40" width="16" height="12" style="fill:var(--brass)"/><rect x="72" y="92" width="48" height="10" style="fill:var(--brass)"/>
        <rect y="126" width="588" height="98" style="fill:color-mix(in srgb, var(--col) 38%, var(--ink))"/><rect y="122" width="588" height="7" style="fill:color-mix(in srgb, var(--col) 58%, var(--surface))"/>
        <g transform="rotate(-4 290 170)"><path d="M190 128H400L410 206H180Z" style="fill:color-mix(in srgb, var(--surface) 88%, var(--lit))"/><path d="M206 150H384M204 166H388M202 182H300" style="stroke:var(--muted);stroke-width:2;fill:none" opacity=".6"/><circle cx="352" cy="176" r="15" style="fill:var(--accent)"/><circle cx="352" cy="176" r="8" style="stroke:color-mix(in srgb, var(--accent) 40%, #fff);stroke-width:1.4;fill:none" opacity=".7"/></g>
        <path d="M470 196C500 160 530 140 566 122" style="stroke:var(--surface);stroke-width:5;stroke-linecap:round;fill:none" opacity=".85"/><ellipse cx="500" cy="204" rx="22" ry="8" style="fill:var(--ink)" opacity=".7"/>`;
    ui.scenes.tavern = (k) => `<rect width="588" height="224" style="fill:color-mix(in srgb, var(--col) 22%, var(--ink))"/><circle cx="294" cy="60" r="240" fill="url(#${k}-glow)" opacity=".4"/><rect x="430" y="26" width="110" height="96" fill="url(#${k}-sky)" opacity=".9"/><g style="stroke:color-mix(in srgb, var(--col) 30%, var(--ink));stroke-width:5;fill:none"><rect x="430" y="26" width="110" height="96"/><path d="M485 26V122M430 74H540"/></g>
        <rect x="30" y="112" width="380" height="8" style="fill:color-mix(in srgb, var(--col) 50%, var(--ink))"/>${[0, 1, 2, 3, 4, 5, 6].map((i) => `<g transform="translate(${52 + i * 52} 0)"><rect x="0" y="${78 + (i % 3) * 3}" width="26" height="${34 - (i % 3) * 3}" rx="3" style="fill:color-mix(in srgb, var(--lit) 55%, var(--col))"/><path d="M26 86q12 2 0 16" style="stroke:color-mix(in srgb, var(--lit) 55%, var(--col));stroke-width:4;fill:none"/><rect x="0" y="${78 + (i % 3) * 3}" width="26" height="6" rx="2" style="fill:var(--surface)" opacity=".8"/></g>`).join('')}
        <rect y="176" width="588" height="48" style="fill:color-mix(in srgb, var(--col) 42%, var(--ink))"/><rect y="172" width="588" height="7" style="fill:color-mix(in srgb, var(--col) 60%, var(--surface))"/>${[90, 250, 410].map((x) => `<circle cx="${x}" cy="30" r="46" fill="url(#${k}-glow)" opacity=".5"/><path d="M${x - 14} 10h28l8 22h-44z" style="fill:var(--ink)"/>`).join('')}`;
    ui.scenes.shelf = (k) => `<rect width="588" height="224" style="fill:color-mix(in srgb, var(--col) 24%, var(--ink))"/><circle cx="440" cy="70" r="150" fill="url(#${k}-glow)" opacity=".4"/>${[58, 128, 198].map((y) => `<rect x="30" y="${y + 24}" width="528" height="8" style="fill:color-mix(in srgb, var(--col) 52%, var(--ink))"/>${Array.from({ length: 22 }, (_, i) => { const h = 34 + ((i * 7) % 5) * 5, w = 14 + ((i * 3) % 4) * 3, x = 38 + i * 23.6; return `<rect x="${x.toFixed(1)}" y="${y + 24 - h}" width="${w}" height="${h}" style="fill:color-mix(in srgb, ${['var(--accent)', 'var(--c-player)', 'var(--brass)', 'var(--c-place)'][i % 4]} 55%, var(--ink))"/>`; }).join('')}`).join('')}`;

    // ======================================================================================================================
    // MESSAGES: what is asked of you as letters, what you promised, what is offered; three sections, nothing behind a tab
    // ======================================================================================================================
    const SEAL = (id) => `<svg viewBox="0 0 48 48" aria-hidden="true" style="width:100%;height:100%;stroke:none;fill:none"><defs><radialGradient id="seal-${id}" cx=".35" cy=".3"><stop offset="0" style="stop-color:color-mix(in srgb, var(--accent) 55%, #fff)"/><stop offset=".6" style="stop-color:var(--accent)"/><stop offset="1" style="stop-color:color-mix(in srgb, var(--accent) 70%, var(--ink))"/></radialGradient></defs><path d="M24 3l4 3 5-1 2 5 5 2-1 5 3 4-3 4 1 5-5 2-2 5-5-1-4 3-4-3-5 1-2-5-5-2 1-5-3-4 3-4-1-5 5-2 2-5 5 1z" fill="url(#seal-${id})"/><circle cx="24" cy="24" r="11" style="stroke:color-mix(in srgb, var(--accent) 40%, #fff);stroke-width:1.4;fill:none" opacity=".7"/><path d="M18 27c3 4 9 4 12 0M19 20h.1M29 20h.1" style="stroke:color-mix(in srgb, var(--accent) 35%, #fff);stroke-width:1.8;stroke-linecap:round;fill:none" opacity=".75"/></svg>`;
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
        const mail = (m, i) => {
            const r = p.rel[m.frm], span = m.end === null ? 0 : Math.max(1, m.end - m.start), done = m.end === null ? 0 : Math.max(0, Math.min(100, Math.round(((s.t - m.start) / span) * 100)));
            const who = [r && r.friend ? 'friend' : '', levelAge(s, m.frm)].filter(Boolean).join(' · ');
            const answer = (accept, label) => ui.line(accept ? 'check' : 'close', label, null, { act: 'reply', args: { id: m.id, accept }, first: accept && i === 0, ic: accept ? 'var(--good)' : 'var(--muted)', ico: '34px', key: `${accept ? 'accept' : 'refuse'}-${m.id}` });
            return html`<div class="mail" data-key="msg-${m.id}"><div class="from"><span class="seal">${raw(SEAL(m.id))}</span><span><span class="who">${ui.person(m.frm)} ${who ? html`<span class="muted">${who}</span>` : ''}</span><span class="said" style="display:block">${verb(s, m)}</span></span></div>
                ${m.end === null ? '' : raw(`<span class="winbar" data-tip="The window\nOpened ${esc(clockOf(s, m.start))}\nCloses ${esc(clockOf(s, m.end))}" tabindex="0"><i style="width:${done}%"></i></span>`)}
                <div class="wincap"><span>opens ${clockOf(s, m.start)}</span><span>${m.end === null ? 'no end set' : `closes ${clockOf(s, m.end)} · nothing is held for you if you wait`}</span></div>
                ${weigh(m)}<div class="answers">${answer(true, 'Accept.')}${answer(false, 'Refuse.')}</div></div>`;
        };
        const line2 = (text, sub, right, key) => html`<div class="line2" data-key="${key}"><span>${text}${sub ? html`<span class="sub">${sub}</span>` : ''}</span>${right}</div>`;
        const promiseRow = (c) => line2(html`${ui.person(c.with)}${c.mine ? ' · you asked · ' : ' · '}${refCell('promise', c.cid, c.kind === 'membership' ? `membership of ${s.band || 'a band'}` : c.phrase || KIND_WORD[c.kind])}`, c.end === null ? 'no end set' : `${clockOf(s, c.start)} to ${clockOf(s, c.end)}`, tag(c.state), `promise-${c.cid}`);
        const offered = routes.length ? friends : [];
        const offerRow = (f) => line2(html`Share the ways from ${ui.place(s.loc)} with ${ui.person(f.id)}`, routes.map((x) => `${x.minutes} min`).join(' · '), ui.btn('tell', { to: f.id, key: `route(${s.loc},${routes[0].to})` }, 'Tell', { cls: 'sm' }), `offer-${f.id}`);
        const asks = share(`Asked of you · ${open.length}`, open.length ? ui.pager(open, { key: 'asks', noun: 'messages', title: 'Asked of you', render: mail }) : empty('Nothing waits on you.'), { key: 'asks', n: open.length, unit: 4.3, cls: 'mails' });
        const promises = share(`Promises · ${commits.length}`, commits.length ? ui.pager(commits, { key: 'promises', noun: 'promises', title: 'Promises', render: promiseRow }) : empty('No promises yet. A meeting, a date, an outing or a party is kept by being there inside its window.'), { key: 'promises', n: commits.length });
        const offers = share(`Offers · ${offered.length}`, offered.length ? ui.pager(offered, { key: 'offers', noun: 'offers', title: 'Offers', render: offerRow }) : empty('No offers.'), { key: 'offers', aside: 'suggestions: use, change or ignore them', n: offered.length });
        return {
            title: 'Messages',
            kind: 'Messages',
            heading: open.length ? `${open.length} waiting for your answer` : 'Nothing waits on you',
            tone: 'player',
            plate: ui.plate({ scene: 'desk', key: 'messages', title: 'Letters', caption: open.length ? (open.length === 1 ? 'One is waiting for your answer.' : `${open.length} are waiting for your answer.`) : 'Nothing is waiting.', ph: 170, phc: 150 }),
            main: html`<dl class="facts3 sfacts" data-key="facts" style="margin-top:0"><div><dt>Waiting</dt><dd>${open.length}</dd></div><div><dt>Open promises</dt><dd>${n('active') + n('proposed')}</dd></div><div><dt>Kept</dt><dd>${n('kept')}</dd></div><div><dt>Lapsed</dt><dd>${n('lapsed') + n('refused')}</dd></div></dl>
                ${G.failureBox(route)}${asks}${promises}${offers}`,
        };
    };

    // ======================================================================================================================
    // PEOPLE: who you know as rows with their three ladders, who is in sight and not met beside the day
    // ======================================================================================================================
    G.views.people = (s) => {
        const p = pp(s), rows = Object.values(p.rel).sort((a, b) => (b.friend - a.friend) || b.fam - a.fam);
        const here = (D().places[s.loc] || { people: [] }).people, strangers = here.filter((x) => !p.rel[x.id]);
        const q = ui.state.pfind || '', known = rows.filter((x) => matches(x.name, q));
        const acts = (id) => html`<span class="racts"><a class="btn sm" href="#/tavern?to=${id}">Tell</a><a class="btn sm" href="#/propose?to=${id}">Propose</a></span>`;
        const seen = (x) => html`seen at ${ui.place(x.seenAt)}, ${dayWord(s, x.seenDay)}`;
        const row = (x) => html`<div class="prow2${x.dead ? ' dead' : ''}" data-key="p-${x.id}"><span class="nm">${ui.person(x.id)}${x.occ ? html` <small>${x.occ}</small>` : ''}${x.friend ? html` <small>friend</small>` : ''}</span>${ladder3(x)}<span class="kn" data-tip="How well you know them">${x.fam}%</span>${x.dead ? html`<span></span>` : acts(x.id)}<span class="sub">${[levelAge(s, x.id), weaponWord(weaponOf(s, x.id).weapon)].filter(Boolean).map((w) => html`${w} · `)}${seen(x)}</span></div>`;
        const near = (x) => html`<div class="pr" data-key="near-${x.id}">${D().items[x.weapon] ? ui.icon(D().items[x.weapon].icon) : ''}${ui.person(x.id)}<span class="muted">${x.age} · ${weaponWord(x.weapon)}</span>${acts(x.id)}</div>`;
        const sight = html`<section class="peoplehere" data-key="in-sight"><div class="lh"><span class="sc">In sight, not met · ${strangers.length}</span></div>${strangers.length ? ui.pager(strangers, { key: 'in-sight', noun: 'people', title: `People in sight at ${D().places[s.loc].name}`, bodyCls: 'pcol', render: near }) : html`<p class="empty">Everyone in sight is known to you.</p>`}</section>`;
        return {
            title: 'People',
            kind: 'Who you know, and what you are to each other',
            heading: html`${rows.length} known ${ui.hint('Your own reckoning in the pack’s words: warmth, trust and respect as three ladders of pips, and how well you know them. They hold their own of you; you cannot see it. The dead are told by the name alone.')}`,
            tone: 'player',
            plate: ui.plate({ scene: 'person', key: 'people', title: 'People', caption: `${rows.filter((x) => x.friend).length} friends among ${rows.length} you know.`, ph: 190, phc: 120 }),
            left: html`${sight}${ui.diary(s)}`,
            main: html`<dl class="facts3 sfacts" data-key="facts" style="margin-top:0"><div><dt>Friends</dt><dd>${rows.filter((x) => x.friend).length}</dd></div><div><dt>Known</dt><dd>${rows.length}</dd></div><div><dt>In sight</dt><dd>${here.length}</dd></div><div><dt>Not met</dt><dd>${strangers.length}</dd></div></dl>
                ${share(`You know · ${known.length}`, known.length ? ui.pager(known, { key: 'people', noun: 'people', title: 'People you know', colW: 520, render: row }) : empty('No one by that name.'), { key: 'known', aside: findBox('people-find', 'pfind', 'Find by name'), n: known.length, unit: 1.5 })}`,
        };
    };

    // ======================================================================================================================
    // TAVERN: sessions, the tell with the honest tell and the lie both in view, what was said, what to do with the hours
    // ======================================================================================================================
    // The taverns' sessions of the day that are still ahead go on the diary, so the left leaf says when the room fills.
    G.ahead.push((s) => {
        const place = D().places[s.loc];
        if (s.loc !== 0 || !place || !tavernOf(place)) return [];
        const day = s.t - (s.t % 1440), name = 'The Silver Shoal';
        const ahead = SESSIONS.filter(([a]) => day + a > s.t);
        return ahead.map(([a, b], i) => ({ t: day + a, kind: 'place', text: `${i === 0 ? `A session at ${name}` : i === 1 ? 'A second session' : 'A third session'}, until ${fmt.clock(b)}.` }));
    });
    G.views.tavern = (s, route) => {
        const here = D().places[s.loc], tav = tavernOf(here), p = pp(s);
        if (!tav) return {
            title: 'The tavern', kind: `Hang out · ${here.name}`, heading: 'No tavern here', plate: ui.plate({ scene: 'tavern', key: 'tavern', title: here.name, caption: 'No tavern stands here.', ph: 190, phc: 120 }),
            main: html`${ui.story(`There is no tavern at ${here.name}.`, { sm: true, key: 'story' })}${G.failureBox(route)}${ui.line('map', 'Choose a way', null, { hash: '#/travel', sub: 'the map, the ways out and the gates', ic: 'var(--c-place)', ico: '36px' })}`,
        };
        const share_ = s.policy.share || 'open', talk = s.policy.tavern_talk || 1, captured = s.loc === 0, tod = s.t % 1440;
        const nextSlot = SESSIONS.findIndex(([, e]) => tod < e);
        const known = Object.values(p.rel).sort((a, b) => b.fam - a.fam), friends = known.filter((x) => x.friend).map((x) => x.id), strangersHere = hereIds(s).filter((id) => !friends.includes(id)).slice(0, 4);
        const to = Number(route.query.to) || friends[0], held = heldFacts(s), last = p.last;
        const fact = ui.state.tellFact && held.some((f) => f.key === ui.state.tellFact) ? ui.state.tellFact : held[0] && held[0].key;
        const factOf = held.find((f) => f.key === fact), factAt = held.findIndex((f) => f.key === fact);
        const title = captured ? 'The Silver Shoal' : G.vendorName(tav);
        const mightCome = known.slice(0, 3).map((x) => ui.person(x.id));
        const sessionRow = (i) => { const [a, b] = SESSIONS[i], over = tod >= b; return html`<tr class="${over ? 'over' : ''}" data-key="session-${i}"><td>${fmt.clock(a)} to ${fmt.clock(b)}</td><td>${over ? 'over for today' : tod >= a ? `${fmt.span(b - tod)} left` : `in ${fmt.span(a - tod)}`}</td><td>${mightCome.map((m, k) => html`${k ? ', ' : ''}${m}`)}</td><td class="act">${over ? ui.btn('hang-out', { slot: i }, 'Sit', { off: true, cls: 'sm' }) : i === nextSlot ? ui.primary('hang-out', { slot: i }, 'Sit', { cls: 'sm' }) : ui.btn('hang-out', { slot: i }, 'Sit', { cls: 'sm' })}</td></tr>`; };
        const setBtn = (act, args, label, on, tip) => raw(`<button type="button" class="btn sm${on ? ' on' : ''}" data-act="${act}" data-args='${esc(JSON.stringify(args))}'${tip ? ` data-tip="${esc(tip)}"` : ''}>${esc(label)}</button>`);
        const shares = html`<div class="toolrow" style="margin:6px 0 4px" data-key="shares"><span class="seg">${['open', 'guarded', 'secretive'].map((m) => setBtn('set-policy', { share: m }, `${fmt.cap(m)} · ${letSlip(s, m)}`, m === share_, `${fmt.cap(m)}\n${letSlip(s, m)} of the ${held.length} things you hold would pass`))}</span><span class="seg" style="align-items:center"><span class="fine">talks wanted</span>${[1, 2, 3, 4].map((k) => setBtn('set-tavern-talk', { n: k }, String(k), k === talk))}</span></div>`;
        const pick = (f) => html`<button type="button" class="row${f.key === fact ? ' sel' : ''}" data-key="fact-${f.key}" data-ui='${JSON.stringify({ tellFact: f.key })}'><span class="r"></span><span>${f.text}</span><span class="no">${f.lie ? '' : 'cannot be told falsely'}</span></button>`;
        const told = last && last.captured ? last.learned.concat(last.changed).map(parseBelief).filter(Boolean) : [];
        const said = [...told.map((b) => ({ key: `told-${b.key}`, head: refCell('belief', b.key, fmt.cap(LABEL[b.kind] || b.kind) + ': ' + subject(b)), value: b.value, conf: b.conf, by: b.by })), ...(last ? last.met.map((id) => ({ key: `met-${id}`, met: id })) : [])];
        const saidRow = (x) => x.met !== undefined
            ? html`<div class="line2" data-key="${x.key}"><span>${ui.person(x.met)} <span class="muted">${p.rel[x.met].occ || 'met'}</span></span><span class="muted">new to you</span></div>`
            : html`<div class="line2" data-key="${x.key}"><span>${x.head}<span class="sub">${x.value} · ${x.by ? html`told by ${ui.person(x.by.id)}` : 'seen'}</span></span><span class="sure">${ring(x.conf)} ${x.conf}</span></div>`;
        const relaxRow = (x) => html`<div class="relax" data-key="relax-${x.id}"><span>${x.name}</span><span class="pill col">${x.col} col</span>${ui.btn('relax', { pastime: x.id, hours: 1 }, '1 h', { cls: 'sm' })}</div>`;
        const pastimes = here.pastimes.slice().sort((a, b) => b.col - a.col);
        const toList = [...friends, ...strangersHere];
        const why = !factOf ? 'You hold nothing to tell yet.' : factOf.lie ? 'A lie raises your stress by two.' : 'This kind of fact cannot be told falsely. A lie raises your stress by two.';
        return {
            title: 'The tavern',
            kind: `Hang out · ${here.name}`,
            heading: title,
            plate: ui.plate({ scene: 'tavern', key: 'tavern', title, caption: `Three sessions a day; warm milk is ${tav.sells.length ? (tav.sells.find(([n]) => /milk/i.test(n)) || tav.sells[0])[1] : '?'} col.`, ph: 190, phc: 120 }),
            left: html`${share(`Relax · ${pastimes.length} pastimes`, ui.pager(pastimes, { key: 'relax', noun: 'pastimes', title: `Relax at ${title}`, render: relaxRow }), { key: 'relax', n: pastimes.length, unit: 0.02 })}${ui.diary(s)}`,
            main: html`${G.failureBox(route)}
                <div class="lh"><span class="sc">Sessions</span><span class="fine">${captured ? '' : 'The prototype captured the sessions of the Town of Beginnings only.'}</span></div>
                <table class="table3" data-key="sessions"><thead><tr><th>When</th><th>Now</th><th>Who might come</th><th></th></tr></thead><tbody>${SESSIONS.map((_, i) => sessionRow(i))}</tbody></table>${shares}
                ${share(`Say something · ${held.length} things you hold`, held.length ? ui.pager(held, { key: 'facts', noun: 'things you hold', title: 'What you hold to tell', bodyCls: 'pick', render: pick }) : empty('You hold nothing to tell yet.'), { key: 'say', cls: 'say', n: held.length })}
                ${factAt > 3 ? html`<p class="fine chosen" data-key="chosen">Chosen: ${factOf.text}</p>` : ''}
                <div class="toolto" data-key="to"><span class="lab">To</span>${toList.length ? ui.pager(toList, { key: 'to', noun: 'people', title: 'Whom to tell', bodyCls: 'chips', render: (id) => chip(`#/tavern?to=${id}`, nameOf(id), id === to) }) : html`<span class="fine">Nobody you know is beside you.</span>`}</div>
                <div class="toolrow tellrow" style="margin-top:6px" data-key="tellrow">${ui.primary('tell', { to, key: fact || '' }, 'Tell it')}<span class="seg" style="align-items:center"><span class="fine">or say instead</span><input class="field" id="lie-0" data-key="lie-0" inputmode="numeric" placeholder="your own value" aria-label="A value of your own"></span>${raw(`<button type="button" class="btn${factOf && factOf.lie ? '' : ' off'}" data-lie="lie-0" data-to="${to}" data-key="${esc(fact || '')}" data-tip="${factOf && factOf.lie ? 'Tell it falsely\nA lie raises your stress by two.' : 'This kind of fact cannot be lied about'}">Tell it falsely</button>`)}</div>
                <p class="fine" style="margin:4px 0 0;text-align:right" data-key="why">${why}</p>
                ${share(`${last ? `The ${slotLabel(last.slot)} session` : 'What was said'} · ${said.length}`, said.length ? ui.pager(said, { key: 'said', noun: 'things told', title: last ? `The ${slotLabel(last.slot)} session` : 'What was said', render: saidRow }) : empty(last ? 'The captured sessions are used up.' : 'Sit a session to be told things.'), { key: 'said', n: said.length })}`,
        };
    };

    // ======================================================================================================================
    // KNOWLEDGE: what you hold to be true, told and seen, each with how sure you are and how old it is
    // ======================================================================================================================
    G.views.knowledge = (s) => {
        const all = s.beliefs.map(parseBelief).filter(Boolean), told = all.filter((b) => b.source === 'told'), seen = all.filter((b) => b.source === 'seen');
        const q = ui.state.kfind || '', keep = (list) => list.filter((b) => matches(`${LABEL[b.kind] || b.kind} ${subject(b)} ${b.value}`, q));
        const last = pp(s).last, recent = new Set(last ? [...last.learned, ...last.changed] : []);
        const row = (b) => html`<div class="krow${recent.has(b.line) ? ' fresh' : ''}" data-key="b-${b.key}"><span class="nm">${refCell('belief', b.key, `${fmt.cap(LABEL[b.kind] || b.kind)} · ${subject(b)}`)}<span class="sub">${b.by ? html`told by ${ui.person(b.by.id)}, ${b.by.hops} ${b.by.hops === 1 ? 'hand' : 'hands'} from whoever saw it` : 'seen yourself'}</span></span><b class="val">${b.value}</b><span class="sure" data-tip="${words('belief-confidence').join(' · ')}">${ring(b.conf)} ${b.conf}</span><span class="muted age">${b.age}</span></div>`;
        const group = (title, all_, key, w) => { const list = keep(all_); return share(`${title} · ${list.length}`, list.length ? ui.pager(list, { key, noun: 'beliefs', title, colW: 520, render: row }) : empty(q ? 'Nothing of that name.' : 'Nothing yet.'), { key, n: list.length }); };
        const scale = (n) => html`<span class="sc2">${words(n).map((w) => html`<span>${n === 'belief-confidence' ? ring(w) : ''}${w}</span>`)}</span>`;
        return {
            title: 'What you know',
            kind: 'What you hold to be true',
            heading: html`${all.length} held ${ui.hint(`Each line says how sure you are (${words('belief-confidence').join(', ')}), how old it is (${words('belief-age').join(', ')}) and how it reached you.`)}`,
            tone: 'player',
            plate: ui.plate({ scene: 'shelf', key: 'knowledge', title: 'What you know', caption: `${told.length} told to you, ${seen.length} seen yourself.`, ph: 190, phc: 120 }),
            left: html`<dl class="facts3 sfacts" data-key="facts" style="margin-top:0"><div><dt>Seen</dt><dd>${seen.length}</dd></div><div><dt>Told</dt><dd>${told.length}</dd></div><div><dt>On your map</dt><dd>${new Set([...s.stood, ...s.knownWays]).size}</dd></div><div class="wide"><dt>Certain</dt><dd>${all.filter((b) => b.conf === 'certain').length}</dd></div></dl>
                ${ui.sect('How sure, in order', scale('belief-confidence'), { key: 'sure' })}${ui.sect('How old, in order', scale('belief-age'), { key: 'old' })}${ui.diary(s)}`,
            main: html`<div class="toolrow" style="justify-content:flex-end;margin:0" data-key="find">${findBox('know-find', 'kfind', 'Find a belief')}</div>
                ${group('Told to you', told, 'told', 1)}${group('Seen yourself', seen, 'seen', 1)}`,
        };
    };

    // ======================================================================================================================
    // MIND: the plan, who acts when you do not answer, and the temperament
    // ======================================================================================================================
    G.views.mind = (s) => {
        const plan = PD().plan, p = pp(s), pol = s.policy;
        const modes = [['decide', 'You decide each turn', 'Nothing acts for you but your reflexes; your standing policy answers when the clock runs out.'], ['plan', 'The plan acts within limits', 'A session input, not wired in this prototype.'], ['safety', 'Keep to safe places', 'A session input, not wired in this prototype.']];
        const planRows = [['Way of life', plan.career.text, plan.career.why], ...plan.aims.map((a, i) => [`Aim ${i + 1}`, a, '']), ['Doing now', plan.intention[0], ''], ['Later', plan.intention[1], '']];
        const planRow = ([k, v, why]) => html`<div class="line2" data-key="plan-${k}"><span><b>${fmt.cap(v)}</b><span class="sub">${why ? `${k} · ${why}` : k}</span></span><span class="muted">since day 0</span></div>`;
        const mode = ([id, t, d]) => html`<button type="button" class="row${p.mode === id ? ' sel' : ''}" data-key="mode-${id}" data-act="set-plan-mode" data-args='${esc(JSON.stringify({ mode: id }))}'><span class="r"></span><span>${t}<span class="sub">${d}</span></span><span class="no">${p.mode === id ? 'selected' : ''}</span></button>`;
        const axis = (a) => html`<div class="tax" data-key="axis-${a.key}" data-tip="${a.title}\n${a.describe}" tabindex="0"><span class="k">${a.title}</span><span class="lo">${a.low[0]}</span><span class="track"><i style="left:${a.value / 10}%"></i></span><span class="hi">${a.high[0]}</span><b class="w">${a.word}</b></div>`;
        return {
            title: 'Mind',
            kind: 'The plan, and your say over it',
            heading: html`Mind ${ui.hint('Prototype note\nThe observation’s mind is empty for an external controller: no career, no goals, no intention. This is the plan a native player of the same character held in a run of the same seed. For a person to read their own plan the observation would have to carry it: a contract change, not made here.')}`,
            tone: 'player',
            plate: ui.plate({ scene: 'room', key: 'mind', title: 'Mind', caption: `A life of ${plan.career.text}.`, ph: 190, phc: 120 }),
            left: html`${share(`Temperament · ${PD().axes.length}`, ui.pager(PD().axes, { key: 'temper', noun: 'axes', title: 'Temperament', colW: 420, bodyCls: 'temper', render: axis }), { key: 'temper', n: PD().axes.length, unit: 0.04 })}${ui.diary(s)}`,
            main: html`<dl class="facts3 sfacts" data-key="facts" style="margin-top:0"><div class="wide"><dt>Way of life</dt><dd>${fmt.cap(plan.career.text)}</dd></div><div><dt>Aims</dt><dd>${plan.aims.length}</dd></div><div><dt>Drink below</dt><dd>${pol.potion_below / 10}%</dd></div><div><dt>Leave below</dt><dd>${pol.retreat_below / 10}%</dd></div></dl>
                ${share(`The plan · ${planRows.length}`, ui.pager(planRows, { key: 'plan', noun: 'plan rows', title: 'The plan', render: planRow }), { key: 'plan', n: planRows.length, unit: 1.3 })}
                ${ui.sect('Who acts when you do not answer', html`<div class="pick modes">${modes.map(mode)}</div>`, { key: 'modes' })}`,
        };
    };

    // ======================================================================================================================
    // PROPOSE: whom to ask, what to ask, the terms
    // ======================================================================================================================
    G.views.propose = (s, route) => {
        const p = pp(s), friends = Object.values(p.rel).filter((x) => x.friend).map((x) => x.id), here = hereIds(s).filter((id) => !friends.includes(id)).slice(0, 8);
        const to = Number(route.query.to) || friends[0], kind = route.query.kind || 'meet', row = p.rel[to];
        const ans = p.answers[to] || { accepted: 0, refused: 0, unanswered: 0 };
        const kinds = [['meet', 'Meet', 'a meeting face to face', 'practical'], ['party-invite', 'Party', 'hunt together as a party', 'social'], ['outing', 'Outing', 'a bath together', 'social'], ['date', 'Date', 'a date', 'social'], ['friend', 'Friend', 'to be friends', 'social']];
        const sel = kinds.find((k) => k[0] === kind) || kinds[0];
        const whom = [...friends, ...here];
        const kindRow = ([id, label, text, cls]) => html`<a class="row${id === sel[0] ? ' sel' : ''}" href="#/propose?to=${to}&kind=${id}" data-key="kind-${id}"><span class="r"></span><span>${label} <span class="muted">${text}</span></span><span class="no">${cls}</span></a>`;
        return {
            title: 'Propose',
            kind: 'Propose · asking someone',
            heading: html`Ask ${to !== undefined ? ui.person(to) : 'someone'} ${ui.hint('What they will say is not yours to see: you see only what they have answered you before. The pack has more kinds; these five are the ones whose answers were captured.')}`,
            tone: 'player',
            plate: ui.plate({ scene: 'desk', key: 'propose', title: 'Asking', caption: to !== undefined ? `Asking ${nameOf(to)}.` : 'Asking no one yet.', ph: 170, phc: 120 }),
            left: html`<dl class="facts3 sfacts" data-key="facts" style="margin-top:0"><div><dt>Warmth</dt><dd>${row ? row.warmth : 'not met'}</dd></div><div><dt>Trust</dt><dd>${row ? row.trust : 'not met'}</dd></div><div class="wide"><dt>Respect</dt><dd>${row ? row.respect : 'not met'}</dd></div></dl>
                ${ui.sect('What they have answered you', html`<dl class="facts3 sfacts" style="margin-top:0"><div><dt>Accepted</dt><dd>${ans.accepted}</dd></div><div><dt>Refused</dt><dd>${ans.refused}</dd></div><div class="wide"><dt>Unanswered</dt><dd>${ans.unanswered}</dd></div></dl>`, { key: 'answers' })}${ui.diary(s)}`,
            main: html`${G.failureBox(route)}
                ${share('Whom', ui.pager(whom, { key: 'whom', noun: 'people', title: 'Whom to ask', bodyCls: 'chips', render: (id) => chip(`#/propose?to=${id}&kind=${sel[0]}`, nameOf(id), id === to) }), { key: 'whom', n: whom.length, unit: 0.7 })}
                ${ui.sect('What to ask', html`<div class="pick">${kinds.map(kindRow)}</div>`, { key: 'kinds' })}
                ${ui.sect('Terms', html`<div class="form terms"><span class="lab">Where</span><span>${ui.place(s.loc)}</span><span class="lab">From</span><span>${clockOf(s, s.t)}</span><span class="lab">Until</span><span>${clockOf(s, s.t + 1440)}</span><span class="lab">Window</span>${ui.stepper('phours', 24, { min: 24, max: 24, unit: ' h', tip: 'Only a 24-hour window was captured.' })}</div>
                    <div class="toolrow" style="margin-top:8px;justify-content:flex-end">${ui.primary('propose', { to, kind: sel[0] }, 'Send')}</div>`, { key: 'terms' })}`,
        };
    };
})();

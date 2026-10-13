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
    const person = (s, id, o = {}) => {
        const r = pp(s).rel[id], name = nameOf(id);
        const tip = r ? `${name}${r.dead ? ' †' : ''}\n${r.friend ? 'friend' : r.occ || 'known'}${r.friend && r.occ ? ' · ' + r.occ : ''}\n${r.warmth}, ${r.trust}, ${r.respect}\nfamiliarity ${r.fam}% · last seen ${placeName(r.seenAt)} ${dayWord(s, r.seenDay)}` : `${name}\nYou have not met.`;
        return ui.ref('player', name, { tier: 0, gone: !!(r && r.dead), tip, href: o.href === false ? undefined : `#/people?p=${id}` });
    };
    const chooser = (patch, label, on) => raw(`<button type="button" class="btn quiet${on ? ' on' : ''}" data-ui='${esc(JSON.stringify(patch))}'>${esc(label)}</button>`);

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
    const tag = (state) => html`<span class="tag ${STATE_TAG[state][1]}">${STATE_TAG[state][0]}</span>`;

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
    const head = (s, kind, title, lede) => html`${ui.when(s)}<div class="kind" style="margin-top:var(--s3)">${kind}</div><h1 class="display" style="margin-top:var(--s2)">${title}</h1>${lede ? html`<p class="lede">${lede}</p>` : ''}`;
    const tabs = (on) => html`<nav class="tabs" aria-label="People and knowledge">${[['people', 'People you know', '#/people'], ['knowledge', 'What you hold to be true', '#/knowledge'], ['messages', 'Messages', '#/messages']].map(([id, label, href]) => html`<a href="${href}" class="${id === on ? 'on' : ''}">${label}</a>`)}</nav>`;
    const placeLink = (id) => ui.place(id);
    const routeMinutes = (s, id) => { if (id === s.loc) return 'here'; const r = D().places[s.loc].routes.find((x) => x.to === id); return r ? `${r.minutes} minutes from you` : 'a way you have not walked'; };
    const feeling = (s) => `${wordFor('fatigue', s.fatigue)}${s.stress >= 20 ? `, ${wordFor('stress', s.stress)}` : ''}`;
    const record = (s, id) => {
        const list = commitList(s).filter((c) => c.with === id), n = (st) => list.filter((c) => c.state === st).length;
        return { kept: n('kept'), lapsed: n('lapsed'), refused: n('refused'), open: n('active') + n('proposed'), total: list.length };
    };
    const verb = (s, m) => {
        const k = kindKey(m.content), c = m.content.proposal[k] || {};
        if (k === 'membership') return html`asks you to join a band`;
        if (k === 'party-invite') return html`asks you to hunt together as a party`;
        if (k === 'date') return html`asks you on a date at ${placeLink(c.at)}`;
        if (k === 'outing') return html`asks you to an outing for a bath at ${placeLink(c.at)}`;
        if (k === 'meet') return html`asks to meet you face to face at ${placeLink(c.at)}`;
        if (k === 'meal') return html`offers you a meal of ${ui.item(itemOfKind(c.dish))} at ${placeLink(c.at)}`;
        return html`${G.messageText(m)}`;
    };
    const windowBar = (s, m) => {
        if (m.end === null) return '';
        const share = Math.max(0, Math.min(100, ((s.t - m.start) / Math.max(1, m.end - m.start)) * 100));
        return html`<div class="winrow"><span class="winbar" style="--share:${Math.round(share)}" data-tip="The window\nOpened ${clockOf(s, m.start)}\nCloses ${clockOf(s, m.end)}"></span><span class="detail">${person(s, m.frm)}'s window opened at ${clockOf(s, m.start)} and closes at ${clockOf(s, m.end)}.</span></div>`;
    };

    // ======================================================================================================================
    // MESSAGES (31): what is asked of you, what you hold, what you may offer
    // ======================================================================================================================
    G.views.messages = (s, route) => {
        const open = s.messages.filter((m) => m.state === 'proposed' && (m.end === null || m.end > s.t)).sort((a, b) => (a.end === null) - (b.end === null) || a.end - b.end);
        const first = open[0], also = open.slice(1);
        const p = pp(s), commits = commitList(s), held = commits.filter((c) => ['active', 'proposed'].includes(c.state)), past = commits.filter((c) => !['active', 'proposed'].includes(c.state));
        const r = first && p.rel[first.frm], rec = first && record(s, first.frm);
        const weigh = first ? html`<dl class="weigh">
            <div><dt>You stand</dt><dd>${r ? html`${r.friend ? 'friend, ' : ''}${r.warmth}, ${r.trust}` : 'a stranger'}</dd></div>
            <div><dt>Before this</dt><dd>${rec.total ? [rec.kept && `${rec.kept} kept`, rec.refused && `${rec.refused} refused`, rec.lapsed && `${rec.lapsed} lapsed`, rec.open && `${rec.open} open`].filter(Boolean).join(', ') : 'nothing between you yet'}</dd></div>
            <div><dt>Where</dt><dd>${(m => { const k = kindKey(m.content), c = m.content.proposal[k]; return c && c.at !== undefined ? html`${placeName(c.at)}, ${routeMinutes(s, c.at)}` : 'no place named'; })(first)}</dd></div>
            <div><dt>You are</dt><dd>${feeling(s)}</dd></div></dl>` : '';
        const answer = (m, primary) => html`${primary ? ui.primary('reply', { id: m.id, accept: true }, 'Accept') : ui.btn('reply', { id: m.id, accept: true }, 'Accept')}${ui.btn('reply', { id: m.id, accept: false }, 'Refuse')}`;
        const offers = [...new Set([...Object.values(p.rel).filter((x) => x.friend).map((x) => x.id)])];
        const routes = (D().places[s.loc] || { routes: [] }).routes;
        const askers = Object.values(p.rel).filter((x) => commitList(s).some((c) => c.with === x.id) || s.messages.some((m) => m.frm === x.id));
        return {
            title: 'Messages',
            main: html`${head(s, `Messages · ${open.length} waiting for your answer`, first ? html`${nameOf(first.frm)} asked first` : 'Nothing waits on you', 'What is asked of you, what you hold, and what you may offer. A proposal is weighed from your own side only: the asker’s side is not yours to see.')}
                ${G.failureBox(route)}
                ${first ? ui.now(html`${person(s, first.frm)}${r && r.friend ? ', a friend,' : ''} ${verb(s, first)}.`, `Sent ${clockOf(s, first.at)}. ${first.end === null ? 'Nothing is held for you if you wait.' : `Answer by ${clockOf(s, first.end)}; after that it lapses unanswered. Nothing is lost by refusing.`}`, html`${answer(first, true)}${ui.link(`#/propose?to=${first.frm}`, 'Ask them something', { btn: true })}`) : ui.now('Nothing is waiting for an answer.', 'Proposals arrive as the realm moves on. The ones you open yourself are on the propose screen.', ui.link('#/propose', 'Ask someone', { btn: true }))}
                ${weigh}${first ? windowBar(s, first) : ''}
                ${also.length ? ui.section('Also waiting', also.map((m) => html`<div class="row ask"><div><div class="what">${person(s, m.frm)}${p.rel[m.frm] && p.rel[m.frm].friend ? html` <span class="detail">friend</span>` : ''} ${verb(s, m)}</div><div class="cost">${m.end === null ? 'No end set.' : `Answer by ${clockOf(s, m.end)}.`} Sent ${clockOf(s, m.at)}.</div></div><div class="acts">${answer(m, false)}</div></div>`)) : ''}
                <div class="cols2">
                    ${ui.section('What you hold', held.length ? held.map((c) => commitRow(s, c)) : html`<p class="unheard">Nothing is promised either way right now.</p>`, { aside: `${held.length} open` })}
                    ${ui.section('Offers you may use, change or ignore', offers.map((id) => html`<div class="row ask"><div><div class="what">Share a hard-won discovery with ${person(s, id)}</div><div class="cost">${routes.length ? `The ways from ${placeName(s.loc)}: ${routes.map((x) => `${x.name}, ${x.minutes} minutes`).join(' and ')}` : 'You hold no way to tell from here.'}</div></div><div class="acts">${routes.length ? ui.btn('tell', { to: id, key: `route(${s.loc},${routes[0].to})` }, 'Tell') : ''}</div></div>`), { aside: 'suggestions only' })}
                </div>
                ${past.length ? ui.section('Gone by', past.slice(-8).reverse().map((c) => commitRow(s, c)), { aside: `${past.length}` }) : ''}`,
            right: html`${ui.section('Who has asked', askers.length ? askers.map((x) => { const rc = record(s, x.id); return ui.stack(person(s, x.id), x.friend ? 'friend' : x.occ || 'known', `${x.warmth} · ${x.trust} · ${rc.total} ${rc.total === 1 ? 'promise' : 'promises'}${rc.kept ? `, ${rc.kept} kept` : ''}`); }) : html`<p class="unheard">Nobody yet.</p>`)}
                ${ui.section('How a promise is kept', html`<p class="detail">A meeting, a date, an outing or a party is kept by being there inside its window. The pack writes “kept their word” in both journals when each side came. A promise that is not settled when its window closes lapses; it wrongs nobody.</p><p class="detail" style="margin-top:var(--s2)">A band is a standing promise: no end is set, and each side owes the other their word on it.</p>`)}`,
        };
    };
    function commitRow(s, c) {
        const who = c.mine ? html`You asked ${person(s, c.with)}` : html`${person(s, c.with)} and you`;
        const what = c.kind === 'membership' ? `membership of ${s.band || 'a band'}` : c.phrase || KIND_WORD[c.kind] || c.kind;
        const win = c.end === null ? 'no end set' : `${clockOf(s, c.start)} to ${clockOf(s, c.end)}`;
        const kept = c.lines && c.lines.length && ['kept', 'active'].includes(c.state);
        return html`<div class="row ask"><div><div class="what">${who}: ${what} ${tag(c.state)}</div><div class="cost">${win}${c.at !== undefined && c.kind !== 'membership' ? html` · at ${placeLink(c.at)}` : ''}${c.state === 'proposed' ? ' · they have not answered' : ''}${c.mine && c.answeredLike ? html` · answered as ${nameOf(c.answeredLike)} did in the capture` : ''}</div>${kept ? html`<div class="how">${c.lines.slice(-2).map((l) => html`<div>${l}</div>`)}${c.col ? html`<div>${-c.col} col spent.</div>` : ''}</div>` : ''}${c.duties ? html`<div class="how">${c.duties.map((d) => html`<div>${d}</div>`)}</div>` : ''}${c.borrowed ? html`<div class="how"><div>No capture holds how this exact one ended; it ends as the ${c.kind} of the capture did.</div></div>` : ''}</div></div>`;
    }

    // ======================================================================================================================
    // PEOPLE (30): who is here and who you know
    // ======================================================================================================================
    G.views.people = (s, route) => {
        const p = pp(s), rows = Object.values(p.rel).sort((a, b) => (b.friend - a.friend) || b.fam - a.fam);
        const sel = Number(route.query.p) || (rows[0] && rows[0].id), r = p.rel[sel];
        const here = (D().places[s.loc] || { people: [] }).people, strangers = here.filter((x) => !p.rel[x.id]);
        const shownMore = ui.state.morePeople;
        const rowHtml = (x) => html`<div class="prow${x.id === sel ? ' sel' : ''}${x.dead ? ' dead' : ''}">
            <span>${person(s, x.id)} <span class="detail">${x.friend ? 'friend' : ''}${x.friend && x.occ ? ' · ' : ''}${x.occ || (x.friend ? '' : 'occupation not known')}</span></span>
            <span class="rung">${pips('warmth', x.warmth, 'Warmth')}<span>${x.warmth}</span></span>
            <span class="rung">${pips('trust', x.trust, 'Trust')}<span>${x.trust}</span></span>
            <span class="rung">${pips('respect', x.respect, 'Respect')}<span>${x.respect}</span></span>
            <span class="num">${x.fam}%</span><span class="num detail">${dayWord(s, x.seenDay)}</span>
            <span class="acts2">${x.dead ? '' : html`${ui.link(`#/tavern?to=${x.id}`, 'Tell')}${ui.link(`#/propose?to=${x.id}`, 'Propose')}`}</span></div>`;
        const friends = rows.filter((x) => x.friend).length;
        const heard = sel ? s.beliefs.map(parseBelief).filter((b) => b && (b.args.includes(`(${sel})`) || (b.by && b.by.id === sel))).length : 0;
        const ans = (sel && p.answers[sel]) || { accepted: 0, refused: 0, unanswered: 0 };
        return {
            title: 'People',
            main: html`${tabs('people')}${head(s, `People · ${rows.length} known, ${strangers.length} more in sight`, `${friends === 1 ? 'One friend' : fmt.cap(fmt.num(friends)) + ' friends'}; everyone else is a stranger`, 'Each is your own reckoning, in the pack’s words: how warm you are with them, how far you trust them, how much weight you give their judgement, and how well you know them. They hold their own of you; you cannot see it.')}
                <div class="phead"><span>Person</span><span>Warmth</span><span>Trust</span><span>Respect</span><span class="num">Known</span><span class="num">Last seen</span><span></span></div>
                ${rows.map(rowHtml)}
                ${r ? html`<div class="weigh three"><div><dt>Their word to you</dt><dd>${r.kb ? `${r.kb[0]} kept, ${r.kb[1]} broken` : (record(s, sel).kept ? `${record(s, sel).kept} promises kept` : 'no record yet')}</dd></div><div><dt>Your proposals to them</dt><dd>${ans.accepted + ans.refused + ans.unanswered ? `${ans.accepted} accepted, ${ans.refused} refused, ${ans.unanswered} unanswered` : 'none answered yet'}</dd></div><div><dt>You take them to know</dt><dd>${heard} ${heard === 1 ? 'fact' : 'facts'}</dd></div></div>` : ''}
                ${ui.section('How to read this', html`<p class="detail">Warmth runs ${words('warmth').join(', ')}. Trust runs ${words('trust').join(', ')}. Respect runs ${words('respect').join(', ')}. Someone you have only just met is cold, wary and dismissive; nothing is told of someone you have never met. The dead are told by the name alone: muted, a hollow dot and a dagger. ${rows.some((x) => x.dead) ? '' : 'Nobody you know has fallen yet.'}</p>`)}`,
            right: html`${ui.section('Here with you', html`${(shownMore ? here : here.slice(0, 14)).map((x) => html`<div class="row"><span>${p.rel[x.id] ? person(s, x.id) : ui.ref('player', x.name, { tier: 0, tip: `${x.name}\nLevel ${x.level} · ${x.gender} · age ${x.age}\nCarries ${x.weapon}\nYou have not met.`, href: `#/propose?to=${x.id}` })}</span><span class="detail">${p.rel[x.id] ? 'known' : `level ${x.level}`}</span></div>`)}${here.length > 14 ? html`${ui.setUi({ morePeople: !shownMore }, shownMore ? 'Fewer' : `and ${here.length - 14} more`)}` : ''}${here.length === 0 ? html`<p class="unheard">Nobody is in sight.</p>` : ''}`, { aside: `${here.length} in sight` })}
                ${r ? ui.section(`${r.name}`, html`<div class="row"><span>Occupation</span><span class="detail">${r.occ || 'not known'}</span></div><div class="row"><span>Familiarity</span><span class="detail">${r.fam}%</span></div><div class="row"><span>Last seen</span><span class="detail">${placeName(r.seenAt)}, ${dayWord(s, r.seenDay)}</span></div><p style="margin-top:var(--s2)">${ui.link(`#/tavern?to=${sel}`, 'Tell them something', { btn: true })} ${ui.link(`#/propose?to=${sel}`, 'Ask them', { btn: true })}</p>`) : ''}`,
        };
    };

    // ======================================================================================================================
    // TAVERN (32): The Silver Shoal
    // ======================================================================================================================
    G.views.tavern = (s, route) => {
        const here = D().places[s.loc], tav = tavernOf(here), p = pp(s);
        const share = s.policy.share || 'open', talk = s.policy.tavern_talk || 1;
        if (!tav) {
            return { title: 'The tavern', main: html`${head(s, 'The tavern', 'No tavern here', `${here.name} has no tavern. The towns that do are the Town of Beginnings, Horunka and Tolbana.`)}${ui.now('There is nobody to sit with here.', 'Walk to a town with a tavern.', ui.link('#/travel', 'Choose a way', { btn: true }))}`, right: ui.minimap(s) };
        }
        const captured = s.loc === 0;
        const tod = s.t % 1440;
        const nextSlot = SESSIONS.findIndex(([, e]) => tod < e);
        const friends = Object.values(p.rel).filter((x) => x.friend).map((x) => x.id), strangersHere = hereIds(s).filter((id) => !friends.includes(id)).slice(0, 5);
        const to = Number(route.query.to) || friends[0], toRow = p.rel[to];
        const held = heldFacts(s);
        const last = p.last;
        const stand = s.beliefs.map(parseBelief).find((b) => b && b.kind === 'tavern-standing');
        const drinks = tav.sells.filter(([n, c]) => c < 100 && /Beer|Ale|Cider|Wine|Tea|Coffee|Milk|Juice/.test(n)).slice(0, 12);
        const sessionRow = (i) => {
            const [a, b] = SESSIONS[i], over = tod >= b, open = tod >= a && tod < b;
            const minutes = b - tod;
            return html`<div class="row pick${i === nextSlot ? ' on' : ''}"><div><div class="what">${slotLabel(i)}</div><div class="cost">${over ? 'Over for today; tomorrow’s is the next.' : open ? `Under way: ${fmt.span(b - tod)} left.` : `Starts in ${fmt.span(a - tod)}; sitting it takes you to ${fmt.clock(b)} (${fmt.span(minutes)}).`}</div></div>${over ? ui.btn('hang-out', { slot: i }, 'Sit it', { off: true, tip: 'Over for today: the realm answers invalid-params.' }) : i === nextSlot ? ui.primary('hang-out', { slot: i }, 'Sit it') : ui.btn('hang-out', { slot: i }, 'Sit it')}</div>`;
        };
        const lastView = last ? html`${ui.section(`What the ${slotLabel(last.slot)} session left you`, html`
            ${last.captured ? html`<div class="cols2"><div>
                <h3 class="sub">Told to you <span class="aside">${last.learned.length} new${last.changed.length ? `, ${last.changed.length} firmer` : ''}</span></h3>
                ${last.learned.slice(0, 7).map((l) => beliefRow(s, parseBelief(l), true))}${last.learned.length > 7 ? html`<a class="more" href="#/knowledge">and ${last.learned.length - 7} more on What you know</a>` : ''}${last.learned.length === 0 ? html`<p class="unheard">Nothing you did not already hold.</p>` : ''}</div>
                <div><h3 class="sub">The people <span class="aside">${last.met.length} new to you</span></h3>
                ${last.met.map((id) => html`<div class="row"><span>${person(s, id)}</span><span class="detail">${p.rel[id].occ || ''} · ${p.rel[id].fam}%</span></div>`)}
                ${last.said.slice(0, 4).map((l) => html`<div class="row dated"><span class="detail">${l}</span></div>`)}${last.met.length === 0 && last.said.length === 0 ? html`<p class="unheard">The room told you nothing of people this time.</p>` : ''}</div></div>` : html`<p class="unheard">The captured sessions are used up (${PD().timelines[sessionKey(s)].length} for this share and talk). A real tavern would go on telling; this one is silent.</p>`}
            <p class="note">Share ${share}, talks wanted ${talk}: the room, not you, picks who you talk with, those known best first.</p>`)}` : '';
        const tellBox = (() => {
            const facts = held.slice(0, 10);
            return html`<div class="tellbox"><div class="chips">${[...friends, ...strangersHere].map((id) => ui.link(`#/tavern?to=${id}`, nameOf(id), { btn: true, quiet: id !== to }))}</div>
                <p class="note">${toRow ? `${nameOf(to)}: ${toRow.warmth}, ${toRow.trust}.` : `${nameOf(to)} is beside you, and you have not met.`} A tell reaches a friend anywhere, a stranger only if they are beside you.</p>
                ${facts.map((f, i) => html`<div class="row ask"><div><div class="what">${f.text}</div><div class="cost">secrecy ${f.secrecy}${f.lie ? '' : ' · cannot be lied about'}</div></div><div class="acts">${ui.btn('tell', { to, key: f.key }, 'Tell it')}${f.lie ? html`<input class="field" id="lie-${i}" inputmode="numeric" placeholder="your own value" aria-label="A value of your own">${raw(`<button type="button" class="btn quiet" data-lie="lie-${i}" data-to="${to}" data-key="${esc(f.key)}">Say it falsely</button>`)}` : ''}</div></div>`)}</div>`;
        })();
        const tellsHeard = p.told.slice(-4).reverse();
        return {
            title: 'The tavern',
            main: html`${head(s, `Hang out · ${here.name}`, 'The Silver Shoal', `The tavern of ${here.name} holds three sessions a day. You sit one, trade what you know and hear what others know. ${captured ? 'What you hear in a session is what a run of the pack heard in the same chair.' : 'The prototype captured the sessions of the Town of Beginnings only.'}`)}
                ${G.failureBox(route)}
                ${ui.section('The sessions', html`${SESSIONS.map((_, i) => sessionRow(i))}`, { aside: captured ? 'time passes while you sit' : 'not captured here' })}
                <div class="cols2">
                    ${ui.section('What you let slip', html`<div class="seg">${['open', 'guarded', 'secretive'].map((m) => html`<button type="button" class="btn quiet${m === share ? ' on' : ''}" data-act="set-policy" data-args='${esc(JSON.stringify({ share: m }))}'>${fmt.cap(m)} · ${letSlip(s, m)}</button>`)}</div>
                        <p class="note">${share === 'open' ? 'Open lets every eligible fact you hold pass.' : share === 'guarded' ? 'Guarded withholds secrecy of 300 or more, even from friends.' : 'Secretive lets only what people think pass; of people it says only who has died.'} Of the ${held.length} things you hold, ${letSlip(s, share)} would pass tonight.</p>
                        <div class="row"><span>Talks wanted a session</span><span class="seg">${[1, 2, 3, 4].map((n) => html`<button type="button" class="btn quiet${n === talk ? ' on' : ''}" data-act="set-tavern-talk" data-args='${esc(JSON.stringify({ n }))}'>${n}</button>`)}</span></div>`)}
                    ${ui.section('The house', html`${stand ? html`<div class="row"><span>Standing of the house</span><span class="detail">${stand.value}, ${stand.conf}</span></div>` : ''}${drinks.map(([n, c]) => html`<div class="row"><span>${ui.item(n)}</span><span class="detail">${ui.col(c)}</span></div>`)}${here.pastimes.length ? html`<h3 class="sub" style="margin-top:var(--s3)">Relax <span class="aside">the cost is paid once</span></h3>${here.pastimes.map((x) => html`<div class="row"><span>${x.name}</span><span class="acts2">${ui.col(x.col)} ${ui.btn('relax', { pastime: x.id, hours: 1 }, '1 h', { cls: 'go' })}</span></div>`)}` : ''}`)}
                </div>
                ${ui.section('What you say yourself', tellBox, { aside: 'the honest tell is a button; a lie is a blank you fill' })}
                ${lastView}`,
            right: html`${ui.section('The room', html`<p class="detail">${captured ? 'Those you know best are the ones you are most likely to talk with.' : 'Nobody is captured here.'}</p>${Object.values(p.rel).sort((a, b) => b.fam - a.fam).slice(0, 7).map((x) => html`<div class="row"><span>${person(s, x.id)}</span><span class="detail">${x.fam}%</span></div>`)}`)}
                ${ui.section('What you have told', tellsHeard.length ? tellsHeard.map((t) => html`<div class="row dated"><span class="when">${fmt.clock(t.t)}</span><span class="detail">${t.lie ? html`<b>A lie</b> to ${person(s, t.to)}: ${t.text.split(':')[0]} is ${t.value}` : html`${person(s, t.to)}: ${t.text}`}</span></div>`) : html`<p class="unheard">You have told nobody anything yet.</p>`)}
                ${ui.section('Your policy', html`<div class="row"><span>Share</span><span class="detail">${share}</span></div><div class="row"><span>Talks wanted</span><span class="detail">${talk} of 4</span></div><div class="row"><span>Sessions sat</span><span class="detail">${p.sessions}</span></div>`)}`,
        };
    };

    // ======================================================================================================================
    // KNOWLEDGE (33): what you hold to be true
    // ======================================================================================================================
    function beliefRow(s, b, fresh) {
        if (!b) return '';
        const by = b.by ? html`told by ${ui.ref('player', b.by.name, { tier: 0, tip: `${b.by.name}\n${b.by.hops} ${b.by.hops === 1 ? 'hand' : 'hands'} from whoever saw it`, href: `#/people?p=${b.by.id}` })}` : b.source === 'seen' ? 'seen yourself' : b.source;
        return html`<div class="row know"><div><div class="what"><span class="detail">${LABEL[b.kind] || b.kind} · </span>${subject(b)} <b>${b.value}</b>${fresh ? html` <span class="tag good">new</span>` : ''}</div><div class="how"><span data-tip="${esc(`How sure\n${words('belief-confidence').join(' · ')}`)}">${b.conf}</span> · <span data-tip="${esc(`How old\n${words('belief-age').join(' · ')}`)}">${b.age}</span> · ${by}</div></div></div>`;
    }
    G.views.knowledge = (s, route) => {
        const all = s.beliefs.map(parseBelief).filter(Boolean), told = all.filter((b) => b.source === 'told'), seen = all.filter((b) => b.source === 'seen');
        const kinds = [...new Set(all.map((b) => b.kind))], f = ui.state.kfilter, show = (list) => (f ? list.filter((b) => b.kind === f) : list);
        const more = ui.state.moreKnow, cap = more ? 999 : 8;
        const onMap = new Set([...s.stood, ...s.knownWays]).size;
        const last = pp(s).last;
        const recent = new Set(last ? [...last.learned, ...last.changed] : []);
        const col = (title, list) => html`<div><h3 class="sub">${title} <span class="aside">${list.length}</span></h3>${list.slice(0, cap).map((b) => beliefRow(s, b, recent.has(b.line)))}${list.length > cap ? html`<a class="more" href="#/knowledge" data-ui='{"moreKnow":true}'>and ${list.length - cap} more</a>` : ''}${list.length === 0 ? html`<p class="unheard">Nothing yet.</p>` : ''}</div>`;
        const sure = (n) => all.filter((b) => b.conf === n).length;
        return {
            title: 'What you know',
            main: html`${tabs('knowledge')}${head(s, `What you hold to be true · ${all.length} held`, 'Provenance is the first line under every claim', 'Each belief says how sure you are, how old it is and how it reached you, so hearsay and sight never look alike. A thing told to you can be wrong; a thing you saw was true when you saw it.')}
                ${ui.facts([['Held', String(all.length)], ['Seen', String(seen.length)], ['Told', String(told.length)], ['On your map', String(onMap)]])}
                <div class="chips" style="margin-top:var(--s3)">${chooser({ kfilter: null }, 'All kinds', !f)}${kinds.map((k) => chooser({ kfilter: k }, `${LABEL[k] || k} · ${all.filter((b) => b.kind === k).length}`, f === k))}</div>
                <div class="cols2" style="margin-top:var(--s3)">${col('Told to you', show(told))}${col('Seen yourself', show(seen))}</div>`,
            right: html`${ui.section('How sure', html`${words('belief-confidence').slice().reverse().map((w) => html`<div class="row"><span>${w}</span><span class="detail">${sure(w)}</span></div>`)}`, { aside: 'the pack’s words' })}
                ${ui.section('How old', html`<p class="detail">${words('belief-age').join(' · ')}. A belief ages as days pass and firms up when told again; an old one is harder to notice and reconsider.</p>`)}
                ${ui.section('What changed lately', last && (last.learned.length || last.changed.length) ? html`<p class="detail">The ${slotLabel(last.slot)} session: ${last.learned.length} new, ${last.changed.length} firmer.</p>${last.changed.slice(0, 3).map((l) => beliefRow(s, parseBelief(l)))}` : html`<p class="unheard">Sit a tavern session to be told things.</p>`)}
                ${ui.section('Your map', html`<div class="row"><span>Places stood in</span><span class="detail">${s.stood.length}</span></div><div class="row"><span>Ways known</span><span class="detail">${s.knownWays.length}</span></div><a class="more" href="#/map">The map</a>`)}`,
        };
    };

    // ======================================================================================================================
    // MIND (34): the plan, as the person's own
    // ======================================================================================================================
    G.views.mind = (s) => {
        const plan = PD().plan, p = pp(s), pol = s.policy;
        const axis = (a) => html`<div class="axis"><span class="k">${a.title}</span><span class="wl">${a.low[0]}</span><span class="track" data-tip="${esc(`${a.title}\n${a.describe}\n${a.low.join(' · ')} | ${a.high.join(' · ')}`)}"><i style="left:${a.value / 10}%"></i></span><span class="wh">${a.high[0]}</span><span class="w">${a.word}</span></div>`;
        const modes = [['decide', 'You decide each turn', 'Nothing acts for you but your reflexes; the realm waits for your answer, or your standing policy answers when the clock runs out.'], ['plan', 'The plan acts within limits you set', 'The plan below would be followed within limits. A session input, not wired in this prototype.'], ['safety', 'Keep to safe places', 'Nothing risks you while you are away. A session input, not wired in this prototype.']];
        return {
            title: 'Mind',
            main: html`${head(s, 'Mind', 'The plan, and your say over it', 'Whether anything acts for you when you do not answer. The reflexes below hold either way.')}
                <div class="now" style="border-left-color:var(--rule)"><div class="say"><span class="tag">prototype note</span> The observation’s mind is empty for an external controller.</div><div class="detail">Its career is none settled, it holds no goals and no intention, at every day played: the mind is only reviewed for a native player. What follows is the plan a native player of this same character held in a run of the same seed, shown here so the screen can be read. For the person to read their own plan, the observation’s mind would have to carry the plan their standing policy would follow, or a separate projection would be added: a contract change, not made here.</div></div>
                ${ui.section('The plan the realm’s own hand follows for this character', html`
                    <div class="row"><span>Way of life</span><span class="detail">${plan.career.text}: ${plan.career.why}</span></div>
                    ${plan.aims.map((a, i) => html`<div class="row"><span>Aim ${i + 1}</span><span class="detail">${a}</span></div>`)}
                    <div class="row"><span>Doing now</span><span class="detail">${plan.intention[0]}</span></div>
                    <div class="row"><span>Later</span><span class="detail">${plan.intention[1]}, after the aim of coin</span></div>`, { aside: 'a native twin, not yours' })}
                ${ui.section('Who acts when you do not answer', modes.map(([id, t, d]) => html`<div class="row pick${p.mode === id ? ' on' : ''}"><div><div class="what">${t}</div><div class="cost">${d}</div></div>${ui.btn('set-plan-mode', { mode: id }, p.mode === id ? 'Selected' : 'Choose', { off: p.mode === id })}</div>`))}
                ${ui.section('Reflexes, held either way', html`<div class="row"><span>Drink a draught below</span><span class="detail">${pol.potion_below / 10}% of health</span></div><div class="row"><span>Leave a fight below</span><span class="detail">${pol.retreat_below / 10}% of health</span></div><div class="row"><span>Talk at a tavern</span><span class="detail">${pol.tavern_talk || 1} a session</span></div><div class="row"><span>What you let slip</span><span class="detail">${pol.share || 'open'}</span></div><div class="row"><span>Away from a bed</span><span class="detail">${pol.lodging}</span></div>`, { aside: 'set on the policy screen' })}`,
            right: html`${ui.section('Temperament', html`<div class="temper">${PD().axes.map(axis)}</div><p class="detail" style="margin-top:var(--s2)">Seven axes, each from one word to its opposite; the word is where you stand. They are your own, drawn from your observation.</p>`)}
                ${ui.section('What the plan answers to', html`<p class="detail">${D().me.temperament.join(' · ')}. A career, three aims and one intention are what a review of this temperament produced for the twin; the reasons the pack gave are printed after the colon.</p>`)}`,
        };
    };

    // ======================================================================================================================
    // PROPOSE (36): asking someone
    // ======================================================================================================================
    G.views.propose = (s, route) => {
        const p = pp(s), friends = Object.values(p.rel).filter((x) => x.friend).map((x) => x.id), here = hereIds(s).filter((id) => !friends.includes(id)).slice(0, 5);
        const to = Number(route.query.to) || friends[0], kind = route.query.kind || ui.state.pkind || 'meet', row = p.rel[to];
        const ans = p.answers[to] || { accepted: 0, refused: 0, unanswered: 0 };
        const where = s.loc;
        const kinds = [['meet', 'Meet', 'a meeting face to face', 'practical'], ['party-invite', 'Party', 'an invitation to hunt together as a party', 'social'], ['outing', 'Outing', 'a bath together', 'social'], ['date', 'Date', 'a date', 'social'], ['friend', 'Friend', 'to be friends', 'social']];
        const sel = kinds.find((k) => k[0] === kind) || kinds[0];
        const mine = p.commits.filter((c) => c.mine && c.with === to).slice(-4).reverse();
        return {
            title: 'Propose',
            main: html`${head(s, 'Propose · asking someone', `Ask ${nameOf(to)}`, row ? `${row.friend ? 'A friend: ' : ''}you stand ${row.warmth}, ${row.trust}, ${row.respect} with them. ${ans.accepted + ans.refused + ans.unanswered ? `They have answered you ${ans.accepted} accepted, ${ans.refused} refused, ${ans.unanswered} unanswered.` : 'They have not answered you anything yet.'} What they will say is not yours to see.` : 'You have not met. What they will say is not yours to see.')}
                ${G.failureBox(route)}
                <div class="chips">${[...friends, ...here].map((id) => ui.link(`#/propose?to=${id}&kind=${sel[0]}`, nameOf(id), { btn: true, quiet: id !== to }))}</div>
                ${ui.section('What to ask', html`${kinds.map(([id, label, text, cls]) => html`<div class="row pick${id === sel[0] ? ' on' : ''}"><div><div class="what">${label}</div><div class="cost">${text} · ${cls}</div></div>${ui.link(`#/propose?to=${to}&kind=${id}`, id === sel[0] ? 'Chosen' : 'Choose', { btn: true })}</div>`)}<p class="note">The pack has more kinds (an exchange, a commission, a loan, a lesson, a meal, a marriage…); the prototype carries these five, the ones whose answers were captured.</p>`, { aside: 'five of the pack’s kinds' })}
                ${ui.now(html`${sel[0] === 'meet' ? 'Meet' : fmt.cap(sel[2])} with ${person(s, to)}`, `Where: ${placeName(where)}${s.loc === 0 ? '' : ' (the prototype captured proposals in the Town of Beginnings only)'}. From now until ${clockOf(s, s.t + 1440)}: a window of 24 hours, as the realm’s own proposals use. ${sel[0] === 'outing' ? 'The pastime: a bath.' : ''}`, html`${ui.primary('propose', { to, kind: sel[0] }, 'Send')}${ui.link('#/messages', 'Messages', { btn: true })}`)}
                ${mine.length ? ui.section('What you have asked of them', mine.map((c) => commitRow(s, c))) : ''}`,
            right: html`${ui.section('The record', row ? html`<div class="row"><span>Warmth</span><span class="rung">${pips('warmth', row.warmth, 'Warmth')} <span>${row.warmth}</span></span></div><div class="row"><span>Trust</span><span class="rung">${pips('trust', row.trust, 'Trust')} <span>${row.trust}</span></span></div><div class="row"><span>Respect</span><span class="rung">${pips('respect', row.respect, 'Respect')} <span>${row.respect}</span></span></div><div class="row"><span>Known</span><span class="detail">${row.fam}%</span></div>` : html`<p class="unheard">Nothing is known of them.</p>`)}
                ${ui.section('How they answer', html`<p class="detail">The other person answers from the real answers captured for the same ask: a friend as that friend did; a stranger as one of three strangers did (${STRANGERS.map(nameOf).join(', ')}). A refusal by the realm is a Failure with its own kind: target-unavailable, party-full, invalid-params.</p>`)}`,
        };
    };
})();

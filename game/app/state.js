/* state.js: the one state object, its persistence, and G.act, the one function every action goes through.

   THE STATE (G.state, kept in sessionStorage; `reset` in the top strip starts over). Plain JSON, never a class:
     t            minutes since day 0 00:00 (the run starts at 1080, day 0 18:00)       loc   place id the person stands in
     hp hpMax fatigue(0..1000) stress xp xpNext level col      the person's figures (health is 'hp', not the fight's vitality)
     equipment {weapon, head, torso, arms, legs, shield}  item names or null            weaponWear   durability of the weapon in hand
     pack [{item, qty}]  belt [{item, grade, qty}]  pantry [{item, grade, qty}]         what is carried (items are names in G.data.items)
     injuries [{part, severity, wound, mendsAt}]   conditions [{key, grade, until}]   policy {fights, encounters, lodging, potion_below, ...}
     messages [{id, frm, content, at, start, end, state, said}]   band (name of the band joined, or null)
     stood [place ids]   knownWays [place ids a way leads to]   beliefs [strings]   met [foe kinds]
     journal [{t, text}]   what the life amounts to, newest last (the Journal screen, the long view)
     feed [{id, t, text, kind, ...}]   the day log: one entry per thing the person perceived, in the order it was told (the log sorts by t).
          kind names what it was (travel hunt fight rest policy buy make message lore status mend event death ...; the log folds them into the colours
          travel, fight, trade, social, rest, hurt). Optional fields: hurt [parts] (a wound, drawn in the accent), after (told after the entry of the same minute), minor 'wait'|'rest' with minutes
          (consecutive minor entries fold: 'Rested 8 hours'), fight {foe, outcome, rounds, ...} (the entry opens a fight sheet). Entries carry
          no markup: the log finds the names in `text` and makes them mentions. A lane may push {t, text, kind} itself; id is optional.
     fight (the fight waiting, or null)   result (the last thing that happened, or null)   failure (the last refusal, or null)
     clock {until}  wall-clock ms at which the standing policy answers for the person
     dead  {t, where, by} once the person has fallen; nothing else is ever applied after
     counters  the seeded counters that pick among the captured outcomes, so a click path repeats

   G.act(name, args) is the ONLY way state changes. It validates, advances the clock, applies the effect, appends to the feed
   and journal, saves and re-renders. A refusal is a Failure the screen shows (s.failure) and costs nothing.
   An ACT is a function registered with G.defineAct(name, (s, args, api) => outcome): it mutates `s` (a working copy that
   replaces the state only if the act does not throw) and returns an optional outcome:
       { minutes: n }          time that passes (the realm moves on: messages arrive, wounds mend, conditions run out)
       { route: '#/result' }   where to go next (default: stay)
       { feed: 'text', kind, entry: {hurt, minor, minutes, fight} }  the day-log line of this act, with its optional fields
       { entries: [{text, kind, t?, ...}] }  more lines for the day log (a wound, a level), stamped when the act ends unless t is given
       { journal: 'text' }  a line for the journal
   To refuse, `throw api.fail('insufficient-col', 'You have 5 col; a bunk is 10.')`  (kinds as the protocol: route-barred,
   unknown-route, not-allowed-here, insufficient-col, no-room, invalid-params, missing-items).
   api = { data: G.data, fail, place(id), item(name), feed(text, kind), journal(text), advance(minutes), die(by), gainXp(n),
           learn(lines), has(item), give(item, qty), take(item, qty), count(item) }.
   Inside an act s.t is still the moment it began; the minutes it returns pass after it (so a wound that mends in an hour is mendsAt = s.t + minutes + 60).
   While a fight waits every act but 'battle-move' is refused with not-allowed-here, as the protocol says (instant acts fail too).
   Lanes add acts in their own file: G.defineAct('buy', (s, args, api) => { ... }).  Acts never touch the DOM.
*/
(function () {
    'use strict';
    const G = (window.G = window.G || {});
    const D = () => G.data;
    const KEY = 'aincrad-prototype-v1';
    G.acts = G.acts || {};
    G.views = G.views || {};
    G.clockMs = 120000;     // the thin decision clock, in wall-clock ms
    G.fightClockMs = 30000; // a fight asks faster

    class Failure extends Error { constructor(kind, text, detail) { super(text); this.kind = kind; this.text = text; this.detail = detail || ''; } }
    G.Failure = Failure;

    // ---- the start ---------------------------------------------------------------------------------------------
    G.fresh = () => {
        const st = D().start;
        return {
            v: 1, seat: false, t: st.t, loc: st.loc, col: st.col, hp: st.hp, hpMax: st.hpMax, fatigue: st.fatigue, stress: st.stress, xp: st.xp, xpNext: st.xpNext, level: st.level,
            equipment: { weapon: "Recruit's Practice Blade", head: null, torso: null, arms: null, legs: null, shield: null }, weaponWear: st.durability,
            pack: [], belt: st.belt.map((b) => ({ ...b })), pantry: [{ item: 'Herbal Draught', grade: 2, qty: 2 }],
            injuries: [], conditions: st.conditions.map((c) => ({ ...c })),
            // The pack starts the person with fights by habit; the prototype starts them by hand so a click is a fight. The Policy screen can flip it back.
            policy: { ...st.policy, fights: 'by-hand', encounters: 'always-fight' },
            messages: [], band: null, branch: 'lapsed', arrived: {}, stood: [st.loc], knownWays: [],
            beliefs: D().beliefs0.slice(), met: [], journal: [], feed: [], fight: null, result: null, failure: null,
            clock: { until: null }, dead: null, counters: { hunt: {}, fight: 0 }, turn: 0,
        };
    };
    G.state = null;
    G.load = () => {
        try { const raw = sessionStorage.getItem(KEY); const s = raw && JSON.parse(raw); if (s && s.v === 1) return s; } catch (e) { /* a private window may refuse storage: start fresh */ }
        return null;
    };
    G.save = () => { try { sessionStorage.setItem(KEY, JSON.stringify(G.state)); } catch (e) { /* storage refused: the run lasts as long as the page */ } };
    G.reset = () => { try { sessionStorage.removeItem(KEY); } catch (e) { /* nothing stored */ } G.state = G.fresh(); G.boot(G.state); G.save(); location.hash = '#/arrival'; G.render(); };

    // The realm's first messages exist when the person arrives (the pack gives them on day 0 18:00).
    G.boot = (s) => { deliver(s, s.t - 1, s.t); };

    // ---- the realm moves on ------------------------------------------------------------------------------------
    const realm = (s) => D().realm[s.branch];
    function messageText(m) {
        const c = m.content.proposal, n = D().peopleNames[m.frm] || 'Someone', kinds = {};
        const at = (id) => D().names[id] || 'a place';
        if (c === 'membership') return `${n} proposes membership`;
        if (c === 'party-invite') return `${n} invites you to hunt together as a party`;
        if (c.meal) return `${n} proposes a meal of ${itemByKind(c.meal.dish)} at ${at(c.meal.at)}`;
        if (c.date) return `${n} proposes a date at ${at(c.date.at)}`;
        if (c.outing) return `${n} proposes an outing: ${pastimeName(c.outing.pastime)}`;
        if (c.meet) return `${n} asks to meet face to face at ${at(c.meet.at)}`;
        return `${n} proposes something (${Object.keys(c).join(', ')})`;
    }
    function itemByKind(kind) { const it = Object.values(D().items).find((i) => i.kind === kind); return it ? it.name : `item ${kind}`; }
    function pastimeName(id) { for (const p of Object.values(D().places)) { const f = p.pastimes.find((x) => x.id === id); if (f) return f.name.toLowerCase(); } return `pastime ${id}`; }
    G.messageText = messageText;

    function deliver(s, from, to) {
        for (const m of realm(s)) {
            if (m.at > from && m.at <= to && !s.messages.some((x) => x.id === m.id)) {
                s.messages.push({ id: m.id, frm: m.frm, content: m.content, at: m.at, start: m.start, end: m.end, state: 'proposed', said: m.said });
                if (m.at > 1080) pushFeed(s, m.at, messageText(m), 'message');
            }
        }
    }
    function lapse(s, to) {
        for (const m of s.messages) {
            if (m.state === 'proposed' && m.end !== null && m.end <= to) { m.state = 'expired'; pushFeed(s, m.end, `The proposal from ${D().peopleNames[m.frm]} lapsed unanswered`, 'message'); }
        }
    }
    function runOut(s, to) {
        const defs = D().conditions;
        let again = true;
        while (again) {
            again = false;
            for (const c of s.conditions.slice()) {
                if (c.until <= to) {
                    s.conditions.splice(s.conditions.indexOf(c), 1);
                    const next = defs[c.key] && defs[c.key].then;
                    if (defs[c.key]) pushFeed(s, c.until, `${defs[c.key].title} wore off${next && defs[next] ? `; you are ${defs[next].title.toLowerCase()}` : ''}.`, 'status');
                    if (next && defs[next]) { s.conditions.push({ key: next, grade: 0, until: defs[next].lasts ? c.until + defs[next].lasts : Infinity }); again = true; }
                }
            }
        }
        s.conditions.forEach((c) => { if (c.until === Infinity) c.until = 1e9; });
        // A wound that has mended is told once per part, when it mended.
        const mended = new Map();
        s.injuries.filter((i) => i.mendsAt <= to).forEach((i) => { if (!mended.has(i.part)) mended.set(i.part, i.mendsAt); });
        mended.forEach((at, part) => { if (!s.injuries.some((i) => i.part === part && i.mendsAt > to)) pushFeed(s, at, `Your ${part.replace(/-/g, ' ')} mended.`, 'mend'); });
        s.injuries = s.injuries.filter((i) => i.mendsAt > to);
    }
    function advance(s, minutes) {
        const from = s.t; s.t += minutes;
        deliver(s, from, s.t); lapse(s, s.t); runOut(s, s.t);
    }
    // One entry of the day log. Earlier days stay browsable, so the feed is long (a day is a few dozen entries).
    function pushFeed(s, t, text, kind, extra) {
        s.feedSeq = (s.feedSeq || 0) + 1;
        const e = { id: s.feedSeq, t, text, kind: kind || 'event' };
        if (extra) for (const k of ['hurt', 'minor', 'minutes', 'fight', 'after']) if (extra[k] !== undefined) e[k] = extra[k];
        s.feed.push(e);
        if (s.feed.length > 600) s.feed.shift();
    }

    // ---- the api an act is given ----------------------------------------------------------------------------
    function makeApi(s) {
        const api = {
            data: D(),
            fail: (kind, text, detail) => new Failure(kind, text, detail),
            place: (id) => D().places[id],
            item: (name) => D().items[name],
            feed: (text, kind, extra) => pushFeed(s, s.t, text, kind, extra),
            journal: (text) => s.journal.push({ t: s.t, text }),
            advance: (m) => advance(s, m),
            count: (name) => [...s.pack, ...s.belt, ...s.pantry].filter((x) => x.item === name).reduce((n, x) => n + x.qty, 0),
            has: (name) => api.count(name) > 0,
            give: (name, qty) => { const it = s.pack.find((x) => x.item === name); if (it) it.qty += qty; else s.pack.push({ item: name, qty }); },
            take: (name, qty) => { for (const list of [s.belt, s.pack, s.pantry]) { const it = list.find((x) => x.item === name && x.qty > 0); if (it) { it.qty -= qty; if (it.qty <= 0) list.splice(list.indexOf(it), 1); return true; } } return false; },
            learn: (lines) => lines.forEach((l) => { if (!s.beliefs.includes(l)) s.beliefs.push(l); }),
            gainXp: (n) => {
                const up = [];
                s.xp += n;
                while (D().levels[s.level + 1] && s.xp >= s.xpNext) {
                    s.xp -= s.xpNext; s.level += 1;
                    const L = D().levels[s.level]; s.hpMax = L.hpmax; s.xpNext = L.xpnext; s.hp = s.hpMax; // a level fills health, as the real run does
                    up.push(s.level);
                }
                return up;
            },
            die: (by) => { s.dead = { t: s.t, where: s.loc, by, level: s.level, xp: s.xp }; s.fight = null; s.clock.until = null; pushFeed(s, s.t, `${D().me.name} fell${by ? ' to ' + by : ''}.`, 'death'); s.journal.push({ t: s.t, text: `${D().me.name} fell${by ? ' to ' + by : ''}.` }); return s; },
        };
        return api;
    }
    G.makeApi = makeApi;

    // Experience to the next level, in words; the captured runs go as far as the last level in G.data.levels.
    G.xpToText = (s) => (D().levels[s.level + 1] ? `${G.fmt.n(Math.max(0, s.xpNext - s.xp))} XP to level ${s.level + 1}` : `level ${s.level} is as far as the captured runs go`);
    G.defineAct = (name, fn) => { G.acts[name] = fn; };
    const FIGHT_OK = new Set(['battle-move']);

    // ---- G.act ------------------------------------------------------------------------------------------------
    G.act = (name, args = {}) => {
        const live = G.state;
        if (live.dead) return refuse(live, new Failure('not-allowed-here', 'You have fallen. Nothing more is applied; reset to be dealt a person again.'), name, args);
        const fn = G.acts[name];
        if (!fn) return refuse(live, new Failure('invalid-params', `The prototype has no act called "${name}".`), name, args);
        if (live.fight && !FIGHT_OK.has(name)) return refuse(live, new Failure('not-allowed-here', 'A fight is waiting on you. Every other act is refused until it is answered.'), name, args);
        const s = JSON.parse(JSON.stringify(live)); // the working copy: an act that throws leaves the state untouched
        const api = makeApi(s), startT = s.t;
        let out;
        try { out = fn(s, args, api) || {}; } catch (e) {
            if (e instanceof Failure) return refuse(live, e, name, args);
            throw e;
        }
        if (out.minutes) advance(s, out.minutes);
        // A person who falls in the act falls when the act's hours have gone by, not when it began.
        if (s.dead && s.dead.t === startT && s.t !== startT) {
            s.dead.t = s.t;
            s.feed.forEach((f) => { if (f.kind === 'death' && f.t === startT) f.t = s.t; });
            s.journal.forEach((j) => { if (j.t === startT && /fell/.test(j.text)) j.t = s.t; });
        }
        // What an act leaves behind (a wound, a level) is told after the act's own line in the log, though it is stored before it: a lane that reads the
        // last feed entry still finds the act's own words.
        (out.entries || []).forEach((e) => pushFeed(s, e.t === undefined ? s.t : e.t, e.text, e.kind, { ...e, after: true }));
        if (out.feed) pushFeed(s, s.t, out.feed, out.kind, out.entry);
        if (out.journal) s.journal.push({ t: s.t, text: out.journal });
        s.failure = null; s.turn += 1;
        s.clock.until = s.dead || s.fight ? null : Date.now() + G.clockMs;
        if (s.fight) s.fight.clockUntil = Date.now() + G.fightClockMs;
        G.state = s; G.save();
        if (out.route) location.hash = out.route;
        G.render();
        return { ok: true, outcome: out };
    };
    function refuse(s, failure, name, args) {
        s.failure = { kind: failure.kind, text: failure.text, detail: failure.detail, act: name, args, t: s.t, route: '#/' + G.route().name };
        G.save(); G.render();
        return { ok: false, failure: s.failure };
    }

    // The decision clock ran out: the standing policy answers (a fight: the habit takes the move).
    G.expire = () => {
        const s = G.state;
        if (s.dead) return null;
        if (s.fight) return G.act('battle-move', { ability: G.habitMove(s), habit: true });
        return G.act('standing-policy', {});
    };
    G.clockLeft = () => {
        const s = G.state; const until = s.fight ? s.fight.clockUntil : s.clock.until;
        return until ? Math.max(0, until - Date.now()) : null;
    };
    // The clock can be held (a prototype convenience: read a screen in peace); a held clock pushes its deadline out as time passes.
    G.tick = () => {
        const now = Date.now(), dt = G.lastTick ? now - G.lastTick : 0;
        G.lastTick = now;
        if (G.paused && dt && G.state) {
            if (G.state.fight && G.state.fight.clockUntil) G.state.fight.clockUntil += dt;
            else if (G.state.clock.until) G.state.clock.until += dt;
        }
        const left = G.clockLeft();
        if (left === 0 && !G.paused) G.expire();
        if (left !== null) {
            const total = G.state.fight ? G.fightClockMs : G.clockMs;
            document.querySelectorAll('[data-clockbar]').forEach((bar) => bar.style.setProperty('--share', String(Math.round((100 * left) / total))));
            document.querySelectorAll('.dayarc[data-clock]').forEach((arc) => arc.style.setProperty('--clock', String(Math.round((100 * left) / total))));
            document.querySelectorAll('[data-clocklabel]').forEach((label) => { label.textContent = `${Math.ceil(left / 1000)} s${G.paused ? ' (held)' : ''}`; });
        }
    };
})();

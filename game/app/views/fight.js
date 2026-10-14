/* views/fight.js: the fight, drawn as a classic battle frame on the open folio's spread.

   The left leaf, from the top: the foe (its name, a segmented bar of the bands it has left as the person perceives them, what is known to be hurt, and what the
   person's own work has been), the foe's cue and when its blow lands, the clock, the parts a called shot may go to as one strip, and the fight so far in the report's
   own log. At its foot, your party: vitality large over a full-width bar, then stamina, focus and morale. The right leaf is every move offered at once as a one-line
   command row (name, the tick it takes hold coloured by its relation to the foe's blow, cost) in five groups (Strike, Pace, Defend, Help, Leave), and under the
   list one docked pane for the move under the cursor, with a timeline of its ticks against the blow.
   The foe answers from the captured exchanges (acts.js, battle-move). Nothing here is worked out for the person: a number is the pack's (data-battle.js), the
   realm's (G.state.fight) or a count of captured exchanges, and where nothing is known the page says so.

   Keyboard: up and down walk the moves in the order they are drawn, left and right cross to the other column, Enter makes the move under the cursor, 1-9 and a-h jump,
   `,` and `.` step the aim. The mouse does the same: a click on a move or a part makes it, a hover moves the cursor without a redraw.
   The view is a pure function of the state; the cursor (ui.state.bCur, bAim, bDesc) is the only thing it reads besides it. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw, esc } = ui, fmt = G.fmt;
    const D = () => G.data, B = () => D().battle;
    const word = (map, key) => D().terms[map][key] || fmt.words(key);
    const part = (p) => ((D().terms.part || {})[p] && !/^eye-/.test(p) ? D().terms.part[p] : p).replace(/-/g, ' ');
    const clamp = (n, len) => Math.max(0, Math.min(len - 1, Number.isFinite(n) ? n : 0));
    const plural = (n, w) => `${n} ${w}${n === 1 ? '' : 's'}`;

    const LABEL = { slash: 'Slash', 'aimed-cut': 'Aimed cut', punch: 'Punch', riposte: 'Riposte', advance: 'Advance', parry: 'Parry', guard: 'Guard', dodge: 'Dodge', wait: 'Wait', watch: 'Watch', 'drink-draught': 'Drink a draught', rally: 'Rally', warning: 'Warning', 'call-out': 'Call out', protect: 'Protect', flee: 'Flee', withdraw: 'Withdraw', disengage: 'Disengage', surrender: 'Surrender' };
    // The five groups of the first level of the menu; a group none of whose moves is offered is not drawn.
    const GROUPS = [
        { title: 'Strike', abilities: ['slash', 'aimed-cut', 'punch', 'riposte'], about: 'Against the foe, on you; the cut may be aimed' },
        { title: 'Pace', abilities: ['advance', 'wait', 'watch'], about: 'Close the distance, or take a pause, or a watchful one' },
        { title: 'Defend', abilities: ['parry', 'guard', 'dodge'], about: 'On yourself' },
        { title: 'Help', abilities: ['drink-draught', 'rally', 'warning', 'call-out', 'protect'], about: 'A draught from the belt, or a word' },
        { title: 'Leave', abilities: ['flee', 'withdraw', 'disengage', 'surrender'], about: 'A fight left is not won; what each way asks is one step on' },
    ];
    const DID = { parry: 'set to parry', guard: 'took a guard', dodge: 'took a sidestep', wait: 'took a pause', watch: 'took a watchful pause', rally: 'gave a rallying shout', warning: 'shouted a warning', 'call-out': 'called advice', protect: 'stood guard over a companion', 'drink-draught': 'pulled at a draught', flee: 'turned to flight', withdraw: 'began a retreat', disengage: 'began a careful withdrawal', surrender: 'gave in' };
    const STRIKE = { slash: 'slashed at', 'aimed-cut': 'aimed a cut at', punch: 'punched', riposte: 'riposted against' };
    const IS_STRIKE = (a) => !!STRIKE[a];
    const LIMB = /leg|wing|arm|hand|foot|tail/;
    const PHASES = [['startup', 'startup'], ['resolve', 'resolves'], ['active', 'held'], ['recovery', 'recovery']];

    // ---- what the pack says of a move ----------------------------------------------------------------------------------------------
    const def = (a) => B().abilities[a];
    const total = (a) => PHASES.reduce((n, [k]) => n + (def(a).phases[k] || 0), 0);
    const weaponOf = (a) => (a === 'punch' ? { name: 'fists', ...B().fists } : def(a).tags.includes('edged') ? B().weapon : null);
    const foeName = (kind) => (D().foes[kind] ? D().foes[kind].name.toLowerCase() : fmt.words(kind));
    const costOf = (a) => Object.entries(def(a).cost || {});
    const effectNum = (a, kind, key) => { const e = (def(a).effects || []).find((x) => x.startsWith(kind + ' ')); const m = e && new RegExp(`${key}=(-?\\d+)`).exec(e); return m ? Number(m[1]) : null; };

    // How long the move takes against the others of its group: the words are relative, the ticks are the pack's.
    function pace(a, list) {
        const t = list.map(total), lo = Math.min(...t), hi = Math.max(...t), at = total(a);
        if (list.length < 2 || hi === lo) return null;
        return at <= lo + (hi - lo) * 0.34 ? 'quick' : at >= hi - (hi - lo) * 0.34 ? 'slow' : 'middling';
    }
    // Where a move's own window runs, in ticks from now: a strike resolves once, a defence is held over a span.
    function windowOf(a) {
        const p = def(a).phases;
        return p.active ? { from: p.startup || 0, to: (p.startup || 0) + p.active, held: true } : { from: p.startup || 0, to: (p.startup || 0) + (p.resolve || 0), held: false };
    }

    // The numbers of a move's power, each with its source in the words: a damage scale is a share of the weapon's force; a defence is the status the pack applies.
    function powerOf(a) {
        const d = def(a), out = [], w = weaponOf(a), st = B().statuses;
        const scale = effectNum(a, 'damage', 'scale');
        if (scale !== null && w) {
            const acc = effectNum(a, 'damage', 'accuracy');
            out.push(`${scale / 10}% of your ${w.name === 'fists' ? 'fists’' : 'blade’s'} force (A ${w.power})`);
            out.push(acc ? `accuracy ${acc > 0 ? '+' : ''}${acc}` : 'accuracy as your weapon’s');
            out.push(effectNum(a, 'damage', 'penetration') ? `penetration ${effectNum(a, 'damage', 'penetration')}` : 'no penetration');
        } else if (a === 'guard') out.push(`soaks blows while it is up; a blocked blow costs breath ${st.guarding.stamina}‰ and footing ${st.guarding.poise}‰; your blade blocks ${B().weapon.block}`);
        else if (a === 'parry') out.push(`turns a blow entirely or does nothing; +${st.parrying.bonus} to the parry; breath point for point (${st.parrying.stamina}‰)`);
        else if (a === 'dodge') out.push(`evasion up ${st.dodging.amount} stages for ${effectNum(a, 'apply-status', 'ticks')} ticks, then a moment off balance`);
        else if (a === 'drink-draught') {
            const heals = (def(a).effects || []).filter((e) => e.startsWith('heal ')).map((e) => Number(/amount=(\d+)/.exec(e)[1]));
            out.push(`restores ${Math.max(...heals)} vitality at once, ${Math.min(...heals)} if one was drunk in the last ${effectNum(a, 'apply-status', 'ticks')} ticks`);
        }
        else if (a === 'rally') out.push(`restores ${effectNum(a, 'restore', 'amount')} morale to allies in reach`);
        else if ((def(a).effects || []).some((e) => e.startsWith('move '))) out.push('moves one band');
        return out;
    }
    // Who the move under the cursor is aimed at, for the ring on the scene: the foe, you, or nobody (a word for allies, and you are alone).
    const targetOf = (a) => (def(a).selector === 'enemy' ? 'foe' : def(a).selector ? 'none' : 'self');
    const whoOf = (a) => { const d = def(a); return d.selector === 'enemy' ? 'one foe' : d.selector ? 'allies in reach (you are alone here)' : 'yourself'; };
    const needsOf = (a) => (def(a).requires === 'opening(engaged)' ? 'an opening: the foe in reach and not yet back on guard' : null);

    // ---- what this person has seen of a move ---------------------------------------------------------------------------------------
    // Own record: every move made this life (this fight and the fights in the day log). Captured record: the exchanges the realm printed for this foe and move.
    function mine(kind, a) {
        const s = G.state, out = [];
        const push = (foe, ability, landed, dmg, heal) => { if (foe === kind && ability === a) out.push({ landed, dmg, heal }); };
        (s.feed || []).forEach((e) => { if (e.fight && e.fight.rounds) e.fight.rounds.forEach((r) => push(e.fight.foe, r[0], !!r[2], r[5], r[4])); });
        if (s.fight && s.fight.kind === kind) s.fight.rounds.forEach((r) => push(kind, r.lines[0].ability, r.lines[0].landed, r.lines[1] && r.lines[1].dmg ? r.lines[1].dmg : 0, r.lines[0].heal));
        return out;
    }
    function captured(kind, a) {
        const byCue = ((D().fights.table[kind] || {})[a]) || {};
        return Object.values(byCue).flatMap((byHp) => Object.values(byHp).flat()).map((o) => ({ landed: o[0] > 0, dmg: o[1] > 0 ? o[1] : 0, heal: o[1] < 0 ? -o[1] : 0, left: o[11] === 'left' }));
    }
    const span = (xs) => { const lo = Math.min(...xs), hi = Math.max(...xs); return lo === hi ? `${lo}` : `${lo} to ${hi}`; };
    function told(a, rows, kind) {
        const n = rows.length;
        if (!n) return null;
        const hurt = rows.filter((r) => r.dmg > 0).map((r) => r.dmg), healed = rows.filter((r) => r.heal > 0).map((r) => r.heal);
        if (a === 'drink-draught') return healed.length ? `healed ${span(healed)} vitality, ${plural(healed.length, 'time')}` : `drunk ${plural(n, 'time')} with nothing taken back`;
        const range = hurt.length ? ` (${span(hurt)} vitality)` : '';
        if (IS_STRIKE(a)) return `took a band off the ${foeName(kind)} in ${rows.filter((r) => r.landed).length} of ${plural(n, 'exchange')}; ${hurt.length ? `you were hurt in ${hurt.length}${range}` : 'you were not hurt'}`;
        const left = rows.filter((r) => r.left).length;
        return `${hurt.length ? `you were hurt in ${hurt.length} of the ${plural(n, 'exchange')} after it${range}` : `you were not hurt in the ${plural(n, 'exchange')} after it`}${left ? `; it ended the fight ${plural(left, 'time')}` : ''}`;
    }
    function evidence(kind, a) {
        const own = told(a, mine(kind, a), kind), cap = told(a, captured(kind, a), kind);
        return { own, cap };
    }

    // ---- the move, as words (the description panel, the hover card and a log line's details all say it the same way) ------------------
    function facts(a, list) {
        const d = def(a), t = total(a), p = d.phases, w = pace(a, list), seg = PHASES.filter(([k]) => p[k]).map(([k, label]) => `${p[k]} ${label}`).join(' · ');
        const cost = costOf(a).map(([k, v]) => `${v} ${k}`).join(', ') || 'nothing';
        const bits = [d.cooldown ? `cooldown ${d.cooldown} ticks` : '', d.charges ? `${d.charges === 1 ? 'once' : d.charges + ' times'} a fight` : ''].filter(Boolean);
        return { cost, timing: `${t} ticks: ${seg}${w ? ` · ${w} for ${(GROUPS.find((g) => g.abilities.includes(a)) || {}).title}` : ''}`, power: powerOf(a), who: whoOf(a), needs: needsOf(a), bits };
    }
    function tipOf(f, a, list) {
        const x = facts(a, list), ev = evidence(f.kind, a);
        return [LABEL[a], def(a).tags.join(' · '), `Cost: ${x.cost}`, `Timing: ${x.timing}`, x.power.length ? `Power: ${x.power.join('; ')}` : '', def(a).says, `Aims at: ${x.who}`, x.needs ? `Needs: ${x.needs}` : '', `Your fights: ${ev.own || 'not tried yet'}`, ev.cap ? `On record: ${ev.cap}` : ''].filter(Boolean).join('\n');
    }

    // ---- the menu's cursor ------------------------------------------------------------------------------------------------------------
    function menuOf(f) { return GROUPS.map((g) => ({ ...g, list: g.abilities.filter((a) => f.opts.includes(a)) })).filter((g) => g.list.length); }
    // The two columns of the right leaf: whole groups, split where the two columns come out closest in height (a group head counts as a row).
    function splitOf(m) {
        const rows = m.map((g) => g.list.length + 1), all = rows.reduce((n, r) => n + r, 0);
        let best = 1, gap = Infinity, run = 0;
        rows.forEach((r, i) => { run += r; if (i < rows.length - 1 && Math.abs(2 * run - all) < gap) { gap = Math.abs(2 * run - all); best = i + 1; } });
        return best;
    }
    // Every move is a visible button; the cursor is one of them (ui.state.bCur, the ability), and the aimed cut carries the aim chosen among the always-visible
    // parts (ui.state.bAim). ui.state.bDesc says what the description is about: the move under the cursor, or the part last pointed at.
    const KEYS = '123456789abcdefghij';
    function cursorOf(f) {
        const st = ui.state;
        if (st.bSeed !== f.seed) Object.assign(st, { bSeed: f.seed, bCur: null, bAim: 0, bDesc: 'move' }); // a new fight starts on Slash
        const m = menuOf(f), flat = m.flatMap((g, gi) => g.list.map((a, ii) => ({ a, gi, ii, g })));
        const at = Math.max(0, flat.findIndex((x) => x.a === st.bCur)), cell = flat[at], aims = f.aims.slice();
        return { m, flat, at, cell, a: cell.a, g: cell.g, gi: cell.gi, ii: cell.ii, aims, ai: clamp(st.bAim, aims.length), part: st.bDesc === 'part' && aims.length > 0, split: splitOf(m) };
    }
    const setCursor = (patch) => Object.assign(ui.state, patch);
    // The args a move is made with: the aimed cut goes to the part chosen.
    const argsOf = (c, a) => (a === 'aimed-cut' && c.aims.length ? { ability: a, aim: c.aims[c.ai] } : { ability: a });

    // ---- the move against its blow -------------------------------------------------------------------------------------------------------
    // Where on the clock a move takes hold, said against the tick the foe's blow lands: a strike resolves once (after its startup), a defence is held over a span,
    // an idle move simply runs, and a word for allies is no help to a person alone. The figure is the tick (or the span of ticks); the word is the verdict.
    function reading(a, lands) {
        const d = def(a), p = d.phases, from = p.startup || 0, known = lands !== null && lands !== undefined;
        if (d.selector && d.selector !== 'enemy') { const t = total(a); return { fig: `${t}`, word: 'alone', tone: 'mut', from: t, span: 0 }; }
        if (p.active) {
            const to = from + p.active, idle = (d.intent || []).includes('idle');
            const word = !known ? 'blow unread' : idle ? (to < lands ? 'ends early' : 'runs past it') : lands < from ? 'comes late' : lands <= to ? 'covers it' : 'ends early';
            const tone = !known || idle ? 'mut' : word === 'covers it' ? 'grn' : 'rus';
            return from === 0 ? { fig: `${to}`, word, tone, from: to, span: 0 } : { fig: `${from}–${to}`, word, tone, from, span: p.active };
        }
        const word = !known ? 'blow unread' : from < lands ? 'ahead of it' : from === lands ? 'with it' : 'behind it';
        return { fig: `${from}`, word, tone: !known ? 'mut' : from < lands ? 'grn' : from === lands ? 'amb' : 'rus', from, span: 0 };
    }
    // What the move does, in a short line: the pack's own figures set into a few words (the full sentence is in the description and the hover card).
    function gist(a) {
        const st = B().statuses, scale = effectNum(a, 'damage', 'scale'), w = weaponOf(a);
        if (scale !== null && w) return a === 'aimed-cut' ? `${scale / 10}%, lands where aimed` : `${scale / 10}% of your ${w.name === 'fists' ? 'fists' : 'blade'}, A ${w.power}`;
        if (scale !== null) return `${scale / 10}% of the blade, into a gap`;
        const heals = (def(a).effects || []).filter((e) => e.startsWith('heal ')).map((e) => Number(/amount=(\d+)/.exec(e)[1]));
        const table = {
            wait: `does nothing for ${def('wait').phases.active} ticks`, watch: 'sees what it commits to', parry: 'turns a blow, or nothing', guard: 'soaks blows while up',
            dodge: `+${st.dodging.amount} evasion, then off balance`, 'drink-draught': heals.length ? `heals ${Math.max(...heals)}; ${Math.min(...heals)} after another` : 'heals',
            rally: `morale +${effectNum('rally', 'restore', 'amount')} to allies`, warning: 'warns an ally of a blow', 'call-out': 'tells allies what you know', protect: 'steps in for an ally',
            flee: 'runs; a stagger stops it', withdraw: 'a band back; it may react', disengage: 'a band back, no reaction', surrender: 'raises empty hands', advance: 'a band closer to it',
        };
        return table[a] || def(a).says;
    }
    // What this person's own fights have shown: a count of the moves made, never a score.
    function yours(f, a) {
        const n = mine(f.kind, a).length;
        return n ? { text: n === 1 ? 'tried once' : `tried ${n} times`, known: true } : { text: 'not tried yet', known: false };
    }
    // The bar of a move's ticks on a scale shared by every card, against the one mark of the foe's blow.
    const scaleOf = (f) => Math.max(24, f.lands === null || f.lands === undefined ? 0 : f.lands + 4);

    // One command row: a button for a move, one line (its name; the tick it takes hold, coloured by its relation to the foe's blow; its cost). What the move does
    // and what is known of it is the docked pane's and the hover card's.
    function option(s, f, c, x) {
        const a = x.a, r = reading(a, f.lands), on = a === c.a, ally = r.word === 'alone';
        const potion = a === 'drink-draught' ? s.belt.find((b) => b.item === 'Herbal Draught') : null;
        const cost = ally ? html`<span class="mu">allies only</span>` : costOf(a).length ? html`<span class="st">${costOf(a).filter(([k]) => k === 'stamina').map(([k, v]) => `${v} ${k}`).join('')}</span>${costOf(a).some(([k]) => k === 'stamina') && costOf(a).some(([k]) => k === 'focus') ? ' · ' : ''}${costOf(a).filter(([k]) => k === 'focus').map(([k, v]) => html`<span class="fo">${v} ${k}</span>`)}`
            : potion ? html`<span class="mu">${potion.qty} on the belt</span>` : html`<span class="mu">no cost</span>`;
        return html`<button type="button" class="opt cell${on ? ' cur' : ''}${ally ? ' alone' : ''}" role="menuitem" data-a="${a}" data-act="battle-move" data-args='${JSON.stringify(argsOf(c, a))}' data-tip="${tipOf(f, a, x.g.list)}" aria-keyshortcuts="${KEYS[x.i] || ''}"${a === 'slash' ? raw(' data-tour="move-slash"') : ''}>
            <span class="nm">${LABEL[a]}</span><span class="ct ${r.tone}">${r.fig}</span><span class="cs">${cost}</span></button>`;
    }
    // Every move at once: five groups in two columns (Strike, Pace, Defend left; Help, Leave right). Nothing is behind a group.
    function optionsHtml(s, f, c) {
        let i = 0;
        const col = (groups, first) => html`<div class="ocol">${groups.map((g) => html`<div class="gcol" role="group" aria-label="${g.title}" data-tip="${g.title}\n${g.about}"><div class="ogrp"><span class="sc">${g.title}</span>${first && g === groups[0] ? html`<span class="tm" data-tip="Timing\nThe tick the move takes hold, from now; coloured by where it falls against the foe’s blow">timing</span>` : ''}</div>${g.list.map((a) => option(s, f, c, { ...c.flat[i], i: i++ }))}</div>`)}</div>`;
        const S = scaleOf(f), blow = f.lands === null || f.lands === undefined ? '' : `--blow:${Math.min(100, (100 * f.lands) / S).toFixed(1)}%`;
        return html`<div class="opts2 bt-cmd moves${blow ? '' : ' unread'}" id="bt-cmd" role="menu" data-tour="move-menu" aria-label="Your move" style="${blow}">${col(c.m.slice(0, c.split), true)}${col(c.m.slice(c.split), true)}</div>`;
    }

    // ---- two small measures the log and the sheet share ---------------------------------------------------------------------------------
    const share = (v, max) => (max ? Math.max(0, Math.min(100, Math.round((100 * v) / max))) : 0);
    const emphasis = (dmg, vmax) => (dmg * 100 >= 25 * vmax ? 'extreme' : dmg * 100 >= 12 * vmax ? 'high' : null);

    // ---- the log, in the report's grammar -----------------------------------------------------------------------------------------------------
    // A line is a sentence: names are mentions, damage is colored by its size, a wound is told in the accent. `ctx` is { kind, vmax }: a live fight and the
    // record a finished one leaves behind both draw through it.
    const woundWord = (p, cond) => (cond === 'gone' ? (LIMB.test(p) ? 'severed' : 'destroyed') : cond || 'hurt');
    const severity = (cond) => (cond === 'gone' ? 3 : cond === 'crippled' ? 2 : 1);
    const woundSpan = (who, w) => html`<span class="wound" data-severity="${severity(w.cond)}">${who ? html`${who}’s ${part(w.part)}` : html`The ${part(w.part)}`} was ${woundWord(w.part, w.cond)}.</span>`;
    function saidHtml(ctx, l) {
        const foeRef = ui.foe(ctx.kind, { label: foeName(ctx.kind), noIcon: true });
        const me = ui.ref('player', D().me.name, { id: D().me.id, tier: 0 });
        if (l.fell) return html`<b class="kill">The ${foeRef} fell.</b>`;
        if (l.left) return html`${me} left the fight.`;
        if (l.beat) return html`The ${foeRef} shows ${word('cue', l.cue)}.`;
        if (l.us) {
            const wounds = l.wounds.map((w) => html` ${woundSpan(null, w)}`);
            if (l.strike) {
                const target = l.aim ? html`${foeRef}’s ${part(l.aim)}` : foeRef;
                return html`${me} ${STRIKE[l.ability]} the ${target}${l.wounds.length ? '.' : l.landed ? ' and hurt it.' : html` <span class="miss">and left no wound.</span>`}${wounds}${l.habit ? html` <span class="mark">(your habit took the move)</span>` : ''}`;
            }
            if (l.ability === 'advance') return html`${me} advanced on the ${foeRef}.`;
            return html`${me} ${DID[l.ability] || fmt.words(l.ability)}${l.heal ? html`, <span class="status up">+${l.heal} recovered</span>` : ''}.${l.habit ? html` <span class="mark">(your habit took the move)</span>` : ''}`;
        }
        const e = emphasis(l.dmg, ctx.vmax);
        return html`The ${foeRef} hit ${me}: <span class="dmg" data-damage="${l.dmg}"${e ? raw(` data-emphasis="${e}"`) : ''}>${l.dmg}</span> damage.${l.hurt.map((w) => html` ${woundSpan(me, w)}`)}`;
    }
    // The move's disclosure: what the pack and the captured exchange say about it. The report's own working (attack, defense, margin) is not in what the
    // realm printed, so it is not here.
    function rowsOf(ctx, l) {
        if (l.fell || l.left || l.beat) return [];
        if (!l.us) return [['Damage', `${l.dmg} of your ${ctx.vmax} vitality`], ...(l.hurt.length ? [['Where it landed', l.hurt.map((w) => `${part(w.part)}${w.cond ? ` (${w.cond})` : ''}`).join(', ')]] : [])];
        const a = def(l.ability);
        if (!a) return [];
        const x = facts(l.ability, menuList(l.ability));
        const rows = [['The move', `${LABEL[l.ability]} · ${a.tags.join(' · ')}`], ['Timing', x.timing.replace(/ · (quick|slow|middling) for .*$/, '')], ['Cost', x.cost]];
        if (x.power.length && IS_STRIKE(l.ability)) rows.push(['Power', x.power[0]]);
        if (l.aim) rows.push(['Aimed at', part(l.aim)]);
        if (l.wounds.length) rows.push(['Where it landed', l.wounds.map((w) => `${part(w.part)}${w.cond ? ` (${w.cond})` : ''}`).join(', ')]);
        return rows;
    }
    const menuList = (a) => (GROUPS.find((g) => g.abilities.includes(a)) || { abilities: [a] }).abilities.filter((x) => def(x));
    function lineLi(ctx, l, details = true) {
        const side = l.us ? 'us' : 'them', said = saidHtml(ctx, l), rows = details ? rowsOf(ctx, l) : [];
        const n = html`<span class="n ${side}">${l.n}</span>`;
        if (rows.length) return html`<li class="${side}"><details class="hit"><summary>${n}<span class="said">${said}</span></summary><dl class="calc">${rows.map(([k, v]) => html`<dt>${k}</dt><dd>${v}</dd>`)}</dl></details></li>`;
        return html`<li class="${side}"><div class="beat">${n}<span class="said">${said}</span></div></li>`;
    }
    // The rounds of a fight: { round, lines } (the realm's own, or rebuilt from a day-log record), then how it ended.
    // One round: its heading and its lines. The live log is a tail of these; `details` lets a line open its working (the sheet does, the side panel has no room).
    function roundHtml(ctx, r, latest, details = true) {
        return html`<section class="round${latest ? ' latest' : ''}" data-key="round-${r.round}"><h3>Round ${r.round}</h3><ol class="log">${r.lines.map((l) => lineLi(ctx, l, details))}</ol></section>`;
    }
    function logHtml(ctx, rounds, ending) {
        const out = rounds.map((r) => roundHtml(ctx, r, false));
        if (ending) out.push(html`<section class="round latest"><h3>${ending.fell ? 'The end' : 'The fight is left'}</h3><ol class="log">${lineLi(ctx, ending, true)}</ol></section>`);
        return html`<div class="bt-log">${out}</div>`;
    }
    // A day-log record keeps each round as [ability, aim, landed, wounded parts, healed, damage, parts hurt]; the latest by-hand fight's full rounds are kept too.
    function roundsOfRecord(rec) {
        const full = G.state.lastFight;
        if (full && full.kind === rec.foe && full.rounds.length === (rec.rounds || []).length) return full.rounds;
        let n = 0;
        return (rec.rounds || []).map((t, i) => {
            const lines = [{ us: true, n: ++n, ability: t[0], aim: t[1], strike: IS_STRIKE(t[0]), landed: !!t[2], wounds: t[3].map((p) => ({ part: p, cond: null })), heal: t[4], habit: false }];
            if (t[5]) lines.push({ n: ++n, dmg: t[5], hurt: t[6].map((p) => ({ part: p, cond: null })) });
            return { round: i + 1, lines };
        });
    }
    function endOf(rec, rounds) {
        const n = rounds.reduce((k, r) => k + r.lines.reduce((m, l) => Math.max(m, l.n), 0), 0);
        const last = rounds.length ? rounds[rounds.length - 1].lines.reduce((m, l) => Math.max(m, l.n), 0) : n;
        return rec.outcome === 'won' ? { fell: true, n: last + 1 } : rec.outcome === 'left' ? { left: true, us: true, n: last + 1 } : null;
    }
    // The fight sheet's two sections: the fighters as the report's cards, then the log.
    G.fightSections = (rec) => {
        const rounds = roundsOfRecord(rec), ctx = { kind: rec.foe, vmax: (rec.vit || [])[2] || 122 };
        const [v0, v1, vmax] = rec.vit || [0, 0, 0];
        const me = ui.ref('player', D().me.name, { id: D().me.id, tier: 0 });
        const cards = html`<div class="cols stacks"><div class="stack"><div class="card"><div class="who"><span><span class="name">${me}</span></span></div>
                <div class="mrow"><span>Vitality</span><span class="meter hp" data-state="${share(v1, vmax) < 30 ? 'low' : share(v1, vmax) < 60 ? 'mid' : 'high'}" style="--share:${share(v1, vmax)}"></span><span class="mv">${v1} / ${vmax}</span></div>
                <p class="line"><span class="k">Went in with</span>${v0} of ${vmax}</p></div></div>
            <div class="stack"><div class="card foe"${rec.outcome === 'won' ? raw(' data-gone') : ''}><div class="who"><span class="name">${ui.foe(rec.foe)}</span></div>
                <p class="line"><span class="k">Health</span>${rec.foeHp === 0 ? 'Down' : `${rec.foeHp} of ${rec.bands} bands left`}</p></div></div></div>`;
        // The moves: the newest rounds that fit the sheet, the rest 'earlier' (ui.tail), each line able to open its working.
        const end = endOf(rec, rounds), items = [...rounds.map((r, i) => ({ r, latest: i === rounds.length - 1 && !end })), ...(end ? [{ end }] : [])];
        const tail = ui.tail(items, { key: `sheet-${rec.foe}-${rounds.length}`, bodyCls: 'bt-log', render: (it) => (it.end ? html`<section class="round latest" data-key="end"><h3>${it.end.fell ? 'The end' : 'The fight is left'}</h3><ol class="log">${lineLi(ctx, it.end, true)}</ol></section>` : roundHtml(ctx, it.r, it.latest, true)) });
        return [{ title: 'The fighters', body: [cards] }, { title: 'The moves', body: [html`<div class="bt-sheetlog">${tail}</div>`] }];
    };

    // ---- the left leaf ------------------------------------------------------------------------------------------------------------------------
    // The foe: its name (a mention too: it opens what you know of it), its bands as the person judges them as a segmented bar that empties as blows land, what is
    // known to be hurt, and the person's own work.
    const hurtText = (list) => (list.length ? list.map((h) => `${part(h[0])}${h[1] === 'wounded' ? '' : ` (${h[1]})`}`).join(', ') : '');
    function foeBlock(s, f) {
        const foe = D().foes[f.kind], hurt = hurtText(f.foeHurt), said = f.foeHp === 0 ? 'Down' : `${f.foeHp} of ${f.bands} bands`;
        const bar = Array.from({ length: f.bands }, (_, i) => html`<i${i < f.foeHp ? raw(' class="on"') : ''}></i>`);
        return html`<div class="foe" data-tip="Health\n${f.foeHp} of ${f.bands} bands, as you can judge it"><div class="fh"><b class="fn nm" data-ref="foe:${f.kind}" tabindex="0">${foe.name}</b><span class="fb bands">${said}</span></div>
            <div class="bandbar" style="--bands:${f.bands}" role="img" aria-label="${foe.name}, ${said}">${bar}</div>
            <div class="fc"><span class="hurt">Hurt: ${hurt || 'nothing you know of'}.</span>${workHtml(f)}</div></div>`;
    }
    // The fight so far, in the report's grammar: how it began, then a section a round, newest last, one move to a line; and what you hold and are.
    function fightLog(s, f) {
        const ctx = { kind: f.kind, vmax: f.vmax }, rounds = f.rounds;
        const items = [{ intro: true }, ...rounds.map((r, i) => ({ r, latest: i === rounds.length - 1 }))];
        const tail = ui.tail(items, { key: 'btlog', all: 'All rounds', title: `The fight with the ${D().foes[f.kind].name.toLowerCase()}, every round`, bodyCls: 'bt-log', render: (it) => (it.intro
            ? html`<div class="row" data-key="intro"><span>A ${ui.foe(f.kind, { label: D().foes[f.kind].name, noIcon: true })} comes at you on ${ui.place(f.zone)}.</span></div>` : roundHtml(ctx, it.r, it.latest, false)) });
        const belt = s.belt.filter((b) => b.qty > 0).map((b) => html`${ui.item(b.item)} ×${b.qty}`);
        const mineHurt = hurtText(f.myHurt);
        return html`<div class="rnds bt-fightlog fill" data-tour="battle-log">${tail}
            <p class="belt">Belt: ${belt.length ? belt.map((x, i) => html`${i ? ', ' : ''}${x}`) : 'nothing'} · ${mineHurt ? `hurt: ${mineHurt}` : 'unhurt'}.<br>Outside: health ${fmt.n(s.hp)} / ${fmt.n(s.hpMax)}, fatigue ${fmt.n(s.fatigue)} / 1,000.</p></div>`;
    }

    // The beat: what the foe shows and when its blow lands, in the log's words.
    function beatHtml(f) {
        const ctx = { kind: f.kind, vmax: f.vmax };
        if (!f.cue) return html`<p class="lede bt-beat" aria-live="polite">You can read nothing of its next blow.</p>`;
        const lands = f.lands === null || f.lands === undefined ? html`<span class="rust">When its blow lands is not readable.</span>` : html`<span class="rust">Its blow lands in ${plural(f.lands, 'tick')}.</span>`;
        return html`<p class="lede bt-beat" aria-live="polite">${saidHtml(ctx, { beat: true, cue: f.cue })} ${lands}</p>`;
    }
    // The clock, as one line: the tick it is now and the tick its blow lands (or that it cannot be read).
    function clockHtml(f) {
        const L = f.lands, known = L !== null && L !== undefined;
        return html`<div class="timing bt-time" id="bt-time" aria-label="The clock: now, and the tick of its blow"><span>now · tick ${f.tick}</span><span>${known ? html`its blow · tick ${f.tick + L}` : 'its blow · not readable'}</span></div>`;
    }
    // The parts a called shot may go to, every one a button; the one chosen is marked, a part known to be hurt is told in the rust.
    function aimHtml(f, c) {
        const hurt = new Map(f.foeHurt), chosen = c.aims[c.ai];
        const chips = c.aims.map((p, i) => { const cond = hurt.get(p), label = `Aimed cut at the ${part(p)}${cond ? ` (${cond})` : ''}`;
            return html`<button type="button" class="aimchip${p === chosen ? ' sel' : ''}${cond ? ' hurt' : ''}" data-part="${p}" data-ai="${i}" data-act="battle-move" data-args='${JSON.stringify({ ability: 'aimed-cut', aim: p })}' data-tip="${label}">${part(p)}</button>`; });
        return html`<div class="aim" role="group" aria-label="Where an aimed cut goes"><span class="al">Aim at</span><span class="aimset">${chips}</span></div>`;
    }
    // What the person can honestly tell of their own work: the blows they have struck, how many landed, and the bands taken off. The foe's exact vitality is not in
    // what a person perceives, so there is no damage total to keep.
    function workHtml(f) {
        const strikes = f.rounds.map((r) => r.lines[0]).filter((l) => l && IS_STRIKE(l.ability)), landed = strikes.filter((l) => l.landed).length;
        return html`<span class="work">Your work: ${landed} of ${plural(strikes.length, 'blow')} landed, ${plural(f.bands - f.foeHp, 'band')} off.</span>`;
    }
    // The docked pane for the move under the cursor (or the part last pointed at): its name, what it costs, a timeline of its ticks against the foe's blow, and
    // every row the person may know.
    function describe(f, c) {
        const a = c.part ? 'aimed-cut' : c.a, d = def(a), x = facts(a, menuList(a)), ev = evidence(f.kind, a), w = windowOf(a), r = reading(a, f.lands), known = f.lands !== null && f.lands !== undefined;
        const named = a === 'aimed-cut' && c.aims.length > 0, p = named ? c.aims[c.ai] : null, cond = p ? new Map(f.foeHurt).get(p) : null;
        const short = d.cost && d.cost.stamina && f.stam < d.cost.stamina && !d.overdraw;
        const when = w.held ? `from tick ${w.from} to tick ${w.to}` : `at tick ${w.from}`;
        const T = Math.max(scaleOf(f), total(a)), pc = (n) => `${((100 * n) / T).toFixed(2)}%`;
        let at = 0;
        const phases = PHASES.filter(([k]) => d.phases[k]).map(([k]) => { const n = d.phases[k], left = at; at += n; return html`<span class="ph ${k === 'startup' ? 'su' : k === 'recovery' ? 'rc' : `hd ${r.tone}`}" style="left:${pc(left)};width:${pc(n)}"></span>`; });
        const stam = d.cost && d.cost.stamina ? ` of your ${f.stam}` : '';
        const cost = x.cost === 'nothing' ? 'no cost' : `${x.cost}${stam}`;
        const rows = [
            [w.held ? 'Held' : 'Takes hold', known ? html`${when}; its blow lands at tick <span class="hot">${f.lands}</span> · ${r.word}` : `${when}; when its blow lands is not readable`],
            ['Aims at', `${x.who}${named ? `, the ${part(p)}: ${cond || 'nothing known hurt there'}` : ''}${x.needs ? `; needs ${x.needs}` : ''}${x.bits.length ? `; ${x.bits.join(', ')}` : ''}`],
            ['Yours', ev.own || 'not tried yet'],
            ...(x.power.length ? [['Power', x.power.join('; ')]] : [['Does', gist(a)]]),
            ['On record', ev.cap || 'nothing captured for this foe'],
        ];
        const head = named ? html`${LABEL[a]} at the ${part(p)}` : LABEL[a];
        const tag = d.tags.join(' · ');
        const blow = known ? html`<span class="blow" style="left:${pc(f.lands)}"><em>its blow · tick <b>${f.lands}</b></em></span>` : '';
        return html`<section class="dpane bt-desc" id="bt-desc"><div class="dh"><b class="dn">${head}</b><span class="dt">${tag}</span><span class="dc${short ? ' hot' : ''}">${cost}${short ? ` · you have ${f.stam}` : ''}</span></div>
            <div class="tline" role="img" aria-label="${LABEL[a]}: ${x.timing}">${phases}${blow}</div><div class="tax">${x.timing}</div>
            <dl>${rows.map(([k, v]) => html`<div><dt>${k}</dt><dd>${v}</dd></div>`)}</dl></section>`;
    }

    // ---- the screen --------------------------------------------------------------------------------------------------------------------------
    // Your party at the foot of the left leaf: vitality large over a full-width bar, then stamina, focus and morale as bars.
    function party(f) {
        const ceil = D().fights.ceilings;
        const g = (label, value, max, kind) => html`<div class="g1" data-key="g-${label}"><span class="k"><span>${label}</span><b>${fmt.n(value)} <i>/ ${fmt.n(max)}</i></b></span>${ui.meter(kind, share(value, max), `${label}\n${value} / ${max}`)}</div>`;
        return html`<div class="foot party" data-key="foot-l"><div class="pv"><span class="pk">Vitality</span><b class="pbig">${fmt.n(f.vit)} <i>/ ${fmt.n(f.vmax)}</i></b></div>${ui.meter('hp', share(f.vit, f.vmax), `Vitality\n${f.vit} / ${f.vmax}`, { cls: 'pbar' })}
            <div class="p3">${g('Stamina', f.stam, ceil.stam, 'stamina')}${g('Focus', f.foc, ceil.foc, 'focus')}${g('Morale', f.mor, ceil.mor, 'nerve')}</div></div>`;
    }
    G.views.fight = (s, route) => {
        const f = s.fight, foe = D().foes[f.kind], c = cursorOf(f), fail = G.failureBox(route);
        return {
            title: `Fight · ${foe.name}`,
            plate: '',
            left: html`<div class="fltop bt-foe fill" role="region" aria-label="Fight with ${foe.name} at ${D().places[f.zone].name}">
                <div class="bt-scene">${foeBlock(s, f)}</div>
                <div class="bt-top">${fail ? html`<div class="bt-fail">${fail}</div>` : ''}${beatHtml(f)}${clockHtml(f)}</div>
                ${aimHtml(f, c)}
                <div class="fl2 fill">${fightLog(s, f)}</div></div>`,
            main: html`<div class="toolrow" data-key="toolrow"><span class="kind">${D().places[f.zone].name} · round ${f.rounds.length + 1}</span></div>${optionsHtml(s, f, c)}${describe(f, c)}`,
            footL: party(f),
            footR: false,
        };
    };

    // ---- keyboard and hover ------------------------------------------------------------------------------------------------------------------
    // Up and down walk the moves in the order they are drawn; left and right cross to the other column at the same row; Enter makes the move; 1-9 and a-h jump.
    const live = () => G.state && G.state.fight && G.route().name === 'fight' && !ui.sheetsOpen() && !document.querySelector('dialog[open]');
    function make(ability, aim) {
        ui.closeTip(); ui.state.logDay = null;
        G.act('battle-move', aim ? { ability, aim } : { ability });
    }
    document.addEventListener('keydown', (e) => {
        if (!live() || e.ctrlKey || e.metaKey || e.altKey) return;
        const t = e.target;
        if (/^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName) || t.isContentEditable) return;
        if (t !== document.body && !(t.closest && t.closest('#stage, .fltop'))) return;
        const f = G.state.fight, c = cursorOf(f), key = e.key, n = c.flat.length;
        const go = (x) => setCursor({ bCur: x.a, bDesc: 'move' });
        let handled = true;
        if (key === 'ArrowDown' || key === 'ArrowUp') go(c.flat[(c.at + (key === 'ArrowDown' ? 1 : -1) + n) % n]);
        else if (key === 'ArrowRight' || key === 'ArrowLeft') {
            const left = c.flat.filter((x) => x.gi < c.split), right = c.flat.filter((x) => x.gi >= c.split), mineLeft = c.gi < c.split;
            const from = mineLeft ? left : right, to = mineLeft ? right : left, row = from.indexOf(c.cell);
            if (to.length && (key === 'ArrowRight') === mineLeft) go(to[Math.min(row, to.length - 1)]); else handled = false;
        }
        else if (key === 'Enter' || key === ' ') { const chip = t.closest && t.closest('.aimchip'); if (chip) return; make(c.a, c.a === 'aimed-cut' && c.aims.length ? c.aims[c.ai] : null); return e.preventDefault(); }
        else if (key === ',' || key === '.') { if (c.aims.length) setCursor({ bCur: 'aimed-cut', bAim: (c.ai + (key === '.' ? 1 : -1) + c.aims.length) % c.aims.length, bDesc: 'part' }); else handled = false; }
        else if (key.length === 1 && KEYS.includes(key.toLowerCase()) && KEYS.indexOf(key.toLowerCase()) < n) go(c.flat[KEYS.indexOf(key.toLowerCase())]);
        else handled = false;
        if (!handled) return;
        e.preventDefault();
        G.render();
    });
    // Pointing at a move or a part (or focusing it) moves the cursor and the description without a redraw: a redraw under the pointer would swallow the click.
    function point(el) {
        if (!live()) return;
        const f = G.state.fight, c0 = cursorOf(f);
        const cellEl = el.closest('.bt-cmd .opt'), partEl = el.closest('.fltop .aimchip');
        if (cellEl) { if (cellEl.dataset.a === c0.a && !c0.part) return; setCursor({ bCur: cellEl.dataset.a, bDesc: 'move' }); }
        else if (partEl) { const ai = Number(partEl.dataset.ai); if (c0.part && c0.ai === ai && c0.a === 'aimed-cut') return; setCursor({ bCur: 'aimed-cut', bAim: ai, bDesc: 'part' }); }
        else return;
        const c = cursorOf(f);
        document.querySelectorAll('.bt-cmd .opt').forEach((b) => { b.classList.toggle('cur', b.dataset.a === c.a); if (b.dataset.a === 'aimed-cut' && c.aims.length) b.dataset.args = JSON.stringify(argsOf(c, 'aimed-cut')); });
        document.querySelectorAll('.fltop .aimchip').forEach((b) => b.classList.toggle('sel', b.dataset.part === c.aims[c.ai]));
        const old = document.querySelector('#bt-desc');
        if (old) old.outerHTML = String(describe(f, c));
    }
    document.addEventListener('mouseover', (e) => point(e.target));
    document.addEventListener('focusin', (e) => point(e.target));

    G.fightUi = { menuOf, cursorOf };
})();

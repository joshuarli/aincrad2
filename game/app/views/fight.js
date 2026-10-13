/* views/fight.js: the fight, drawn as a JRPG battle in the history page's language.

   A message window narrates the beat; the scene holds the foe (its art, its health in bands as the person perceives it, what is hurt, the cue it shows)
   and you (the gauges as fighter-card rows); a timeline shows the move under the cursor against the blow that is coming; the command window is a menu
   with a cursor (five groups, then the moves of the group, then an aim for a called shot) and a description panel that tells every move's cost, timing,
   power and what this person's own fights have shown of it; below, the whole fight in the report's own log (rounds, one move to a line). The foe answers
   from the captured exchanges (acts.js, battle-move). Nothing here is worked out for the person: a number is the pack's (data-battle.js), the realm's
   (G.state.fight) or a count of captured exchanges, and where nothing is known the panel says so.

   Keyboard: arrows move the cursor, Enter confirms, Esc backs out, 1-9 jump. The mouse does the same: a click on a move makes it, a hover moves the cursor.
   The view stays a pure function of the state; the only thing it remembers is what it drew last (`shown`), to animate bars and pop the figures of a move. */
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
        { title: 'Strike', glyph: 'strike', abilities: ['slash', 'aimed-cut', 'punch', 'riposte'], about: 'Against the foe, on you; the cut may be aimed' },
        { title: 'Pace', glyph: 'pace', abilities: ['advance', 'wait', 'watch'], about: 'Close the distance, or take a pause, or a watchful one' },
        { title: 'Defend', glyph: 'shield', abilities: ['parry', 'guard', 'dodge'], about: 'On yourself' },
        { title: 'Help', glyph: 'help', abilities: ['drink-draught', 'rally', 'warning', 'call-out', 'protect'], about: 'A draught from the belt, or a word' },
        { title: 'Leave', glyph: 'leave', abilities: ['flee', 'withdraw', 'disengage', 'surrender'], about: 'A fight left is not won; what each way asks is one step on' },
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

    // A move's phases as segments of one scale (ticks): startup, the moment it resolves (or the span it is held), then recovery.
    const phaseSegs = (a, scale, label) => PHASES.filter(([k]) => def(a).phases[k]).map(([k, name]) => html`<i class="seg ${k}" style="width:${(100 * def(a).phases[k]) / scale}%" data-tip="${fmt.cap(name)}\n${plural(def(a).phases[k], 'tick')}">${label && def(a).phases[k] / scale > 0.09 ? def(a).phases[k] : ''}</i>`);
    const maxTicks = () => Math.max(...Object.keys(B().abilities).map(total));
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
        } else if (a === 'guard') out.push(`soaks blows while it is up; a blocked blow costs breath (${st.guarding.stamina}‰) and footing (${st.guarding.poise}‰); your blade blocks ${B().weapon.block}`);
        else if (a === 'parry') out.push(`turns a blow entirely or does nothing; +${st.parrying.bonus} to the parry; each point turned costs breath (${st.parrying.stamina}‰)`);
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
    // The cursor lives in ui.state (bGroup, bIdx, bFocus 'group'|'ability', bAim, aimOpen), so a redraw keeps it where it was.
    function menuOf(f) { return GROUPS.map((g) => ({ ...g, list: g.abilities.filter((a) => f.opts.includes(a)) })).filter((g) => g.list.length); }
    function aimOrder(kind, aims) {
        const shape = SHAPES[SPECIES[kind]] || {};
        return [...aims.filter((p) => shape[p]), ...aims.filter((p) => !shape[p])];
    }
    function cursorOf(f) {
        const st = ui.state;
        if (st.bSeed !== f.seed) Object.assign(st, { bSeed: f.seed, bGroup: 0, bIdx: 0, bFocus: 'ability', aimOpen: false, bAim: 0 }); // a new fight starts at Strike, on Slash
        const m = menuOf(f), gi = clamp(st.bGroup, m.length), g = m[gi], ii = clamp(st.bIdx, g.list.length), a = g.list[ii];
        const aiming = !!st.aimOpen && a === 'aimed-cut' && f.aims.length > 0;
        const aims = aimOrder(f.kind, f.aims);
        return { m, gi, g, ii, a, aiming, aims, ai: clamp(st.bAim, aims.length), focus: aiming ? 'aim' : st.bFocus === 'group' ? 'group' : 'ability' };
    }
    const setCursor = (patch) => Object.assign(ui.state, patch);

    // ---- the foe's body: the parts the person knows of, drawn so a called shot can be pointed at ----------------------------------------
    // Viewed from above, head to the top: the foe's left is the viewer's left. Each part is a shape on a 120 x 150 plate.
    const SPECIES = { 'frenzy-boar': 'quad', 'hill-wolf': 'quad', 'dire-wolf': 'quad', 'thornback-wasp': 'wasp' };
    const SHAPES = {
        quad: {
            torso: '<ellipse cx="60" cy="84" rx="27" ry="38"/>', head: '<path d="M45 46 C43 24 52 12 60 12 C68 12 77 24 75 46 Z"/>',
            'left-foreleg': '<rect x="26" y="58" width="12" height="30" rx="6"/>', 'right-foreleg': '<rect x="82" y="58" width="12" height="30" rx="6"/>',
            'left-hindleg': '<rect x="26" y="100" width="12" height="30" rx="6"/>', 'right-hindleg': '<rect x="82" y="100" width="12" height="30" rx="6"/>',
            'left-eye': '<circle cx="53" cy="30" r="3.2"/>', 'right-eye': '<circle cx="67" cy="30" r="3.2"/>',
        },
        wasp: {
            abdomen: '<ellipse cx="60" cy="114" rx="17" ry="30"/>', thorax: '<ellipse cx="60" cy="68" rx="15" ry="15"/>', head: '<circle cx="60" cy="36" r="13"/>',
            'left-wing': '<ellipse cx="32" cy="62" rx="26" ry="8" transform="rotate(-28 32 62)"/>', 'right-wing': '<ellipse cx="88" cy="62" rx="26" ry="8" transform="rotate(28 88 62)"/>',
            'eye-1': '<circle cx="53" cy="31" r="2.8"/>', 'eye-2': '<circle cx="67" cy="31" r="2.8"/>', 'eye-3': '<circle cx="55" cy="40" r="2.8"/>', 'eye-4': '<circle cx="65" cy="40" r="2.8"/>',
        },
    };
    function bodyPlate(f, c) {
        const shape = SHAPES[SPECIES[f.kind]];
        if (!shape) return '';
        const hurt = new Map(f.foeHurt), aimed = c.aiming ? c.aims[c.ai] : null;
        if (shape.torso && hurt.has('body') && !hurt.has('torso')) hurt.set('torso', hurt.get('body')); // `body` is the whole trunk: its wound is drawn on the torso
        const parts = Object.entries(shape).map(([p, svg]) => {
            const can = f.aims.includes(p), cond = hurt.get(p);
            const cls = `part${can ? ' can' : ''}${cond ? ' ' + cond : ''}${p === aimed ? ' cur' : ''}`;
            const label = `${part(p)}${cond ? ` (${cond})` : ''}`;
            const attrs = can ? ` data-act="battle-move" data-args='${esc(JSON.stringify({ ability: 'aimed-cut', aim: p }))}' tabindex="0" role="button"` : '';
            return `<g class="${cls}" data-part="${esc(p)}" data-tip="${esc(label)}"${attrs} aria-label="${esc(label)}">${svg}</g>`;
        });
        return raw(`<svg class="plate" viewBox="0 0 120 150" role="group" aria-label="${esc(foeName(f.kind))}, from above">${parts.join('')}</svg>`);
    }

    // ---- gauges and what animates ---------------------------------------------------------------------------------------------------------
    // The bars and pips are drawn at what was last shown and moved to the present a frame later, so a CSS transition runs; the figures of the last
    // move pop over their targets. `shown` is the one thing the view remembers.
    const shown = { seed: null, foe: 0, g: {}, rounds: 0 };
    const share = (v, max) => (max ? Math.max(0, Math.min(100, Math.round((100 * v) / max))) : 0);
    const was = (f, key, now) => (shown.seed === f.seed && shown.g[key] !== undefined ? shown.g[key] : now);
    function gauge(f, key, label, value, max, kind, text, tip) {
        const to = share(value, max), from = share(was(f, key, value), max), state = kind === 'hp' ? (to < 30 ? 'low' : to < 60 ? 'mid' : 'high') : null;
        return html`<div class="mrow" data-gauge="${key}"><span>${label}</span><span class="meter ${kind}"${state ? raw(` data-state="${state}"`) : ''} style="--share:${from}" data-to="${to}" data-key="${key}" data-tip="${tip || `${label}\n${text}`}" role="img" aria-label="${label} ${text}"></span><span class="mv">${text}</span></div>`;
    }
    function pips(f) {
        const from = shown.seed === f.seed ? shown.foe : f.foeHp;
        return html`<span class="pips" data-to="${f.foeHp}" data-tip="Health\n${f.foeHp} of ${f.bands} bands, as you can judge it">${Array.from({ length: f.bands }, (_, i) => raw(`<i class="${i < from ? 'on' : ''}"></i>`))}</span>`;
    }
    const emphasis = (dmg, vmax) => (dmg * 100 >= 25 * vmax ? 'extreme' : dmg * 100 >= 12 * vmax ? 'high' : null);
    function pops(f) {
        if (shown.seed !== f.seed || f.rounds.length <= shown.rounds) return { foe: '', me: '' };
        const r = f.rounds[f.rounds.length - 1], m = r.lines[0], t = r.lines[1], bands = shown.foe - f.foeHp;
        const foe = IS_STRIKE(m.ability) ? html`<b class="pop ${m.landed ? 'bad' : 'muted'}">${m.landed ? (bands > 0 ? `−${plural(bands, 'band')}` : 'wounded') : 'no wound'}</b>` : '';
        const me = t && t.dmg ? html`<b class="pop bad">−${t.dmg}</b>` : m.heal ? html`<b class="pop good">+${m.heal}</b>` : '';
        return { foe, me };
    }
    // After the view is in the page: move every bar and pip to the present, then remember what is drawn.
    function settle() {
        requestAnimationFrame(() => requestAnimationFrame(() => {
            const f = G.state && G.state.fight, root = document.querySelector('#app .bt');
            if (!f || !root) return;
            root.querySelectorAll('.meter[data-to]').forEach((el) => {
                const to = Number(el.dataset.to);
                el.style.setProperty('--share', String(to));
                if (el.classList.contains('hp')) el.dataset.state = to < 30 ? 'low' : to < 60 ? 'mid' : 'high';
            });
            root.querySelectorAll('.pips[data-to]').forEach((el) => el.querySelectorAll('i').forEach((i, n) => i.classList.toggle('on', n < Number(el.dataset.to))));
            shown.seed = f.seed; shown.foe = f.foeHp; shown.rounds = f.rounds.length;
            shown.g = { vit: f.vit, stam: f.stam, foc: f.foc, mor: f.mor };
        }));
    }

    // ---- the log, in the report's grammar -----------------------------------------------------------------------------------------------------
    // A line is a sentence: names are mentions, damage is colored by its size, a wound is told in the accent. `ctx` is { kind, vmax }: a live fight and the
    // record a finished one leaves behind both draw through it.
    const woundWord = (p, cond) => (cond === 'gone' ? (LIMB.test(p) ? 'severed' : 'destroyed') : cond || 'hurt');
    const severity = (cond) => (cond === 'gone' ? 3 : cond === 'crippled' ? 2 : 1);
    const woundSpan = (who, w) => html`<span class="wound" data-severity="${severity(w.cond)}">${who ? html`${who}’s ${part(w.part)}` : html`The ${part(w.part)}`} was ${woundWord(w.part, w.cond)}.</span>`;
    function saidHtml(ctx, l) {
        const foeRef = ui.foe(ctx.kind, { label: foeName(ctx.kind) });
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
    function lineLi(ctx, l) {
        const side = l.us ? 'us' : 'them', said = saidHtml(ctx, l), rows = rowsOf(ctx, l);
        const n = html`<span class="n ${side}">${l.n}</span>`;
        if (rows.length) return html`<li class="${side}"><details class="hit"><summary>${n}<span class="said">${said}</span></summary><dl class="calc">${rows.map(([k, v]) => html`<dt>${k}</dt><dd>${v}</dd>`)}</dl></details></li>`;
        return html`<li class="${side}"><div class="beat">${n}<span class="said">${said}</span></div></li>`;
    }
    // The rounds of a fight: { round, lines } (the realm's own, or rebuilt from a day-log record), then how it ended.
    function logHtml(ctx, rounds, ending, o = {}) {
        const out = rounds.map((r, i) => html`<section class="round${o.latest && i === rounds.length - 1 && !ending ? ' latest' : ''}"><h3>Round ${r.round}</h3><ol class="log">${r.lines.map((l) => lineLi(ctx, l))}</ol></section>`);
        if (ending) out.push(html`<section class="round latest"><h3>${ending.fell ? 'The end' : 'The fight is left'}</h3><ol class="log">${lineLi(ctx, ending)}</ol></section>`);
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
        return [{ title: 'The fighters', body: [cards] }, { title: 'The moves', body: [logHtml(ctx, rounds, endOf(rec, rounds))] }];
    };

    // ---- the pieces of the screen -----------------------------------------------------------------------------------------------------------
    function messageWindow(s, f) {
        const ctx = { kind: f.kind, vmax: f.vmax }, last = f.rounds[f.rounds.length - 1];
        const lines = last ? last.lines : [];
        const intro = last ? '' : html`<p class="said">A ${ui.foe(f.kind, { label: foeName(f.kind), noIcon: true })} comes at you on ${ui.place(f.zone)}.</p>`;
        const cue = f.cue ? word('cue', f.cue) : null;
        const now = last && last.lines.some((l) => l.beat) ? '' : html`<p class="said cue">${cue ? html`The ${ui.foe(f.kind, { label: foeName(f.kind), noIcon: true })} shows ${cue}.` : html`You can read nothing of its next blow.`}</p>`;
        return html`<section class="bt-msg" aria-live="polite" aria-label="What just happened"><div class="said-lines">${intro}${lines.map((l) => html`<p class="said">${saidHtml(ctx, l)}</p>`)}${now}</div>
            <div class="count"><span>Round ${f.rounds.length + 1}</span><span class="muted">tick ${f.tick}</span></div></section>`;
    }

    // What the person can honestly tell of their own work: the blows they have struck, how many landed, and the bands taken off. The foe's exact
    // vitality is not in what a person perceives, so there is no damage total to keep (the exchanges carry bands and wounds, not figures).
    function work(f) {
        const strikes = f.rounds.map((r) => r.lines[0]).filter((l) => l && IS_STRIKE(l.ability));
        if (!strikes.length) return '';
        const landed = strikes.filter((l) => l.landed).length, off = f.bands - f.foeHp;
        return html`<p class="line"><span class="k">Your work</span><span class="v">${landed} of ${plural(strikes.length, 'blow')} landed${off > 0 ? html` · ${plural(off, 'band')} off` : ''}</span></p>`;
    }

    function foeStage(s, f, c, pop) {
        const foe = D().foes[f.kind];
        const hurtLine = f.foeHurt.length ? f.foeHurt.map((h, i) => html`${i ? ', ' : ''}<span class="wound" data-severity="${severity(h[1])}">${part(h[0])}${h[1] === 'wounded' ? '' : ` (${h[1]})`}</span>`) : html`<span class="muted">nothing you know of</span>`;
        const cue = f.cue ? word('cue', f.cue) : null;
        const reading = cue ? html`${cue}${f.lands === null || f.lands === undefined ? html`<span class="muted">, when it lands not readable</span>` : html`, <b>lands in ${plural(f.lands, 'tick')}</b>`}` : html`<span class="muted">nothing readable</span>`;
        return html`<div class="card foe bt-foe${c.aiming ? ' aiming' : ''}">
            <div class="art"><button type="button" class="foeart" data-ref="foe:${f.kind}" aria-label="${foe.name}, what you know">${ui.icon(foe.icon, 'bt-art')}</button><i class="ground"></i>${pop}</div>
            <div class="info">
                <div class="who"><span class="name">${ui.foe(f.kind, { noIcon: true })}</span></div>
                ${c.aiming ? html`<div class="aimplate">${bodyPlate(f, c)}<p class="line muted">From above, its head to the top. Choose where the cut goes.</p></div>` : html`
                <div class="mrow"><span>Health</span>${pips(f)}<span class="mv">${f.foeHp === 0 ? 'Down' : `${f.foeHp} of ${f.bands} bands`}</span></div>
                <p class="line"><span class="k">Hurt</span><span class="v">${hurtLine}</span></p>
                <p class="line"><span class="k">It shows</span><span class="v">${reading}</span></p>${work(f)}`}
            </div></div>`;
    }

    function partyCard(s, f, c, pop) {
        const ceil = D().fights.ceilings;
        const potion = s.belt.find((b) => b.item === 'Herbal Draught');
        const me = ui.ref('player', D().me.name, { id: D().me.id, tier: 0 });
        return html`<div class="card bt-party"><div class="who"><span><span class="name">${me}</span><span class="detail">Level ${s.level}</span></span><span class="tags">${pop}</span></div>
            ${gauge(f, 'vit', 'Vitality', f.vit, f.vmax, 'hp', `${f.vit} / ${f.vmax}`)}${gauge(f, 'stam', 'Stamina', f.stam, ceil.stam, 'stamina', `${f.stam} / ${ceil.stam}`)}${gauge(f, 'foc', 'Focus', f.foc, ceil.foc, 'focus', `${f.foc} / ${ceil.foc}`)}${gauge(f, 'mor', 'Morale', f.mor, ceil.mor, 'nerve', `${f.mor} / ${ceil.mor}`)}
            <p class="line"><span class="k">${f.myHurt.length ? 'Hurt' : 'Unhurt'}</span>${f.myHurt.map((h, i) => html`${i ? ', ' : ''}<span class="wound" data-severity="${severity(h[1])}">${part(h[0])}${h[1] === 'wounded' ? '' : ` (${h[1]})`}</span>`)}</p>
            <div class="carried">${ui.itemTile("Recruit's Practice Blade", { stat: ui.statOf("Recruit's Practice Blade") })}${potion ? ui.itemTile('Herbal Draught', { qty: potion.qty }) : ''}<span class="detail">${potion ? `Belt: ${potion.qty} draught${potion.qty === 1 ? '' : 's'}` : 'Belt: empty'}</span></div></div>`;
    }

    function timeline(f, c) {
        const a = c.a, d = def(a), list = c.g.list, w = windowOf(a), t = total(a);
        const lands = f.lands === null || f.lands === undefined ? null : f.lands;
        const scale = Math.max(t, (lands || 0) + 4, 24);
        const segs = phaseSegs(a, scale, true);
        const cue = f.cue ? word('cue', f.cue) : null;
        let verdict;
        if (lands === null) verdict = cue ? `It shows ${cue}; when it lands is not readable.` : 'You can read nothing of its next blow.';
        else if (w.held) verdict = lands < w.from ? `Its blow lands in ${plural(lands, 'tick')}, before your ${LABEL[a].toLowerCase()} is up (from tick ${w.from}).` : lands <= w.to ? `Its blow lands in ${plural(lands, 'tick')}, inside your ${LABEL[a].toLowerCase()} (ticks ${w.from} to ${w.to}).` : `Its blow lands in ${plural(lands, 'tick')}, after your ${LABEL[a].toLowerCase()} has ended (tick ${w.to}).`;
        else if (def(a).intent && def(a).intent.includes('damage')) verdict = lands < w.from ? `Its blow lands in ${plural(lands, 'tick')}, ${plural(w.from - lands, 'tick')} before your ${LABEL[a].toLowerCase()} resolves.` : lands > w.from ? `Your ${LABEL[a].toLowerCase()} resolves at tick ${w.from}, ${plural(lands - w.from, 'tick')} before its blow lands.` : `Your ${LABEL[a].toLowerCase()} and its blow land on the same tick.`;
        else verdict = `Its blow lands in ${plural(lands, 'tick')}; ${LABEL[a].toLowerCase()} takes ${plural(t, 'tick')}.`;
        const ruler = [0, 10, 20, 30, 40].filter((n) => n <= scale);
        return html`<section class="bt-time" id="bt-time" aria-label="The clock: your move against its blow">
            <div class="trow"><span class="tk">You</span><div class="lane">${segs}</div><span class="tn">${LABEL[a]}</span></div>
            <div class="trow"><span class="tk">It</span><div class="lane foe">${lands === null ? html`<i class="unread"></i>` : html`<i class="land" style="left:${(100 * lands) / scale}%" data-tip="Its blow lands\nin ${plural(lands, 'tick')}"></i>`}</div><span class="tn">${cue || 'nothing readable'}</span></div>
            <div class="trow ruler"><span class="tk"></span><div class="lane">${ruler.map((n) => html`<b style="left:${(100 * n) / scale}%">${n}</b>`)}</div><span class="tn muted">ticks from now</span></div>
            <p class="verdict">${verdict}</p></section>`;
    }

    // The description panel: everything the person may know of the move under the cursor, rows only where there is something to say.
    function describe(f, c) {
        if (c.aiming) {
            const p = c.aims[c.ai], cond = new Map(f.foeHurt).get(p);
            return html`<section class="bt-desc" id="bt-desc"><header><b>Aimed cut at the ${part(p)}</b></header><p class="says">${def('aimed-cut').says}</p>
                <dl class="rows"><div><dt>Hurt</dt><dd>the ${part(p)}: ${cond ? html`<span class="wound">${cond}</span>` : 'nothing you know of'}</dd></div>
                <div><dt>Cost</dt><dd>${facts('aimed-cut', c.g.list).cost}</dd></div></dl></section>`;
        }
        const a = c.a, d = def(a), x = facts(a, c.g.list), ev = evidence(f.kind, a), have = f.stam;
        const short = d.cost && d.cost.stamina && have < d.cost.stamina && !d.overdraw;
        const cost = costOf(a).length ? costOf(a).map(([k, v]) => html`<span class="u ${k}">${v} ${k}</span>`) : html`<span class="muted">nothing</span>`;
        return html`<section class="bt-desc" id="bt-desc"><header><b>${LABEL[a]}</b><span class="tags">${d.tags.map((t) => html`<span class="tag">${t}</span>`)}</span></header>
            <p class="says">${d.says}</p>
            <dl class="rows">
                <div><dt>Cost</dt><dd>${cost}${short ? html` <span class="wound">you have ${have} stamina</span>` : html` <span class="muted">of your ${f.stam} stamina${costOf(a).some(([k]) => k === 'focus') ? ` and ${f.foc} focus` : ''}</span>`}</dd></div>
                <div><dt>Timing</dt><dd>${x.timing}<span class="mini" data-tip="Drawn against the longest move, ${maxTicks()} ticks">${phaseSegs(a, maxTicks())}</span></dd></div>
                ${x.power.length ? html`<div><dt>Power</dt><dd>${x.power.map((p, i) => html`${i ? html` <span class="sep">·</span> ` : ''}${p}`)}</dd></div>` : ''}
                <div><dt>Aims at</dt><dd>${x.who}${x.needs ? html` <span class="muted">· needs ${x.needs}</span>` : ''}${x.bits.length ? html` <span class="muted">· ${x.bits.join(', ')}</span>` : ''}</dd></div>
                <div><dt>Your fights</dt><dd>${ev.own ? ev.own : html`<span class="muted">not tried yet</span>`}</dd></div>
                ${ev.cap ? html`<div><dt>On record</dt><dd>${ev.cap}</dd></div>` : ''}
            </dl></section>`;
    }

    function commandWindow(s, f, c) {
        const groups = c.m.map((g, i) => html`<button type="button" class="cgroup${i === c.gi ? ' on' : ''}${i === c.gi && c.focus === 'group' ? ' cur' : ''}" role="menuitem" data-i="${i}" data-ui='${JSON.stringify({ bGroup: i, bIdx: 0, bFocus: 'ability', aimOpen: false })}' data-tip="${g.title}\n${g.about}"><i class="cn">${i + 1}</i>${ui.glyph(g.glyph)}<span class="cl">${g.title}</span></button>`);
        let second;
        if (c.aiming) {
            second = html`<div class="clist aims" role="menu" aria-label="Where to cut"><p class="chead">Aim where?</p><div class="agrid">${c.aims.map((p, i) => {
                const cond = new Map(f.foeHurt).get(p);
                return html`<button type="button" class="tag copt${i === c.ai ? ' cur' : ''}${cond ? ' hurt' : ''}" role="menuitem" data-i="${i}" data-part="${p}" data-act="battle-move" data-args='${JSON.stringify({ ability: 'aimed-cut', aim: p })}'><i class="cn">${i < 9 ? i + 1 : ''}</i>${part(p)}</button>`;
            })}</div></div>`;
        } else {
            second = html`<div class="clist" role="menu" aria-label="${c.g.title}">${c.g.list.map((a, i) => {
                const potion = a === 'drink-draught' ? s.belt.find((b) => b.item === 'Herbal Draught') : null;
                const aimsOpen = a === 'aimed-cut' && f.aims.length;
                const common = `type="button" class="copt${i === c.ii && c.focus === 'ability' ? ' cur' : i === c.ii ? ' on' : ''}" role="menuitem" data-i="${i}" data-tip="${esc(tipOf(f, a, c.g.list))}"${a === 'slash' ? ' data-tour="move-slash"' : ''}`;
                const inner = html`<i class="cn">${i + 1}</i><span class="cl">${a === 'drink-draught' ? `Drink a draught${potion ? ` (${potion.qty})` : ''}` : LABEL[a]}</span><span class="cc">${costOf(a).map(([k, v]) => html`<span class="u ${k}" data-tip="${fmt.cap(k)}\n${v}">${v}</span>`)}</span>`;
                return aimsOpen ? raw(`<button ${common} data-ui='${esc(JSON.stringify({ bGroup: c.gi, bIdx: i, bFocus: 'ability', aimOpen: true, bAim: 0 }))}'>${inner}</button>`) : raw(`<button ${common} data-act="battle-move" data-args='${esc(JSON.stringify({ ability: a }))}'>${inner}</button>`);
            })}</div>`;
        }
        return html`<section class="bt-cmd moves" id="bt-cmd" data-tour="move-menu" aria-label="Your move"><nav class="cgroups" role="menu" aria-label="Moves">${groups}</nav>${second}${describe(f, c)}</section>`;
    }

    // ---- the screen --------------------------------------------------------------------------------------------------------------------------
    G.views.fight = (s, route) => {
        const f = s.fight, foe = D().foes[f.kind], c = cursorOf(f), pop = pops(f);
        const ctx = { kind: f.kind, vmax: f.vmax };
        const rounds = f.rounds;
        const target = c.aiming ? 'foe' : targetOf(c.a);
        const lastRound = rounds[rounds.length - 1];
        const moves = rounds.reduce((n, r) => n + r.lines.length, 0);
        const view = {
            title: `Fight · ${foe.name}`,
            main: html`<div class="bt" data-target="${target}">
                <h1 class="sr">Fight · ${foe.name} · ${D().places[f.zone].name}</h1>
                ${messageWindow(s, f)}
                ${G.failureBox(route)}
                <div class="bt-play" id="bt-play">
                    <div class="bt-scene stacks">${foeStage(s, f, c, pop.foe)}${partyCard(s, f, c, pop.me)}</div>
                    ${timeline(f, c)}
                    ${commandWindow(s, f, c)}
                </div>
                <section class="bt-fightlog" data-tour="battle-log" aria-label="The fight so far"><h2 class="sh">${rounds.length ? `${plural(rounds.length, 'round')}, ${plural(moves, 'move')}` : 'Nothing has been said yet'}<span class="aside">the same words the history page keeps</span></h2>
                    ${rounds.length ? logHtml(ctx, rounds, null, { latest: true }) : html`<p class="detail">Each move is a line here, a round at a time, as it is told on the fight’s sheet in the day log.</p>`}</section>
            </div>`,
        };
        settle();
        return view;
    };

    // ---- keyboard and hover ------------------------------------------------------------------------------------------------------------------
    // Arrow keys move the cursor and redraw; Enter makes the move; Esc backs out one level; 1-9 jump in the list that has the cursor.
    const live = () => G.state && G.state.fight && G.route().name === 'fight' && !ui.sheetsOpen() && !document.querySelector('dialog[open]');
    function make(ability, aim) {
        ui.closeTip(); ui.state.aimOpen = false; ui.state.logDay = null;
        G.act('battle-move', aim ? { ability, aim } : { ability });
    }
    document.addEventListener('keydown', (e) => {
        if (!live() || e.ctrlKey || e.metaKey || e.altKey) return;
        const t = e.target;
        if (/^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName) || t.isContentEditable) return;
        if (t !== document.body && !(t.closest && t.closest('.bt'))) return;
        const f = G.state.fight, c = cursorOf(f), key = e.key;
        let handled = true;
        if (key === 'ArrowDown' || key === 'ArrowUp') {
            const d = key === 'ArrowDown' ? 1 : -1;
            if (c.focus === 'group') setCursor({ bGroup: (c.gi + d + c.m.length) % c.m.length, bIdx: 0 });
            else if (c.focus === 'aim') setCursor({ bAim: Math.max(0, Math.min(c.aims.length - 1, c.ai + 2 * d)) });
            else setCursor({ bIdx: (c.ii + d + c.g.list.length) % c.g.list.length });
        } else if (key === 'ArrowRight') {
            if (c.focus === 'group') setCursor({ bFocus: 'ability' });
            else if (c.focus === 'aim') setCursor({ bAim: Math.min(c.aims.length - 1, c.ai + 1) });
            else if (c.a === 'aimed-cut' && c.aims.length) setCursor({ aimOpen: true, bAim: 0 });
            else handled = false;
        } else if (key === 'ArrowLeft') {
            if (c.focus === 'aim') { if (c.ai % 2 === 0) setCursor({ aimOpen: false }); else setCursor({ bAim: c.ai - 1 }); } else if (c.focus === 'ability') setCursor({ bFocus: 'group' });
            else handled = false;
        } else if (key === 'Enter' || key === ' ') {
            if (c.focus === 'group') setCursor({ bFocus: 'ability' });
            else if (c.focus === 'aim') { make('aimed-cut', c.aims[c.ai]); return e.preventDefault(); } else if (c.a === 'aimed-cut' && c.aims.length) setCursor({ aimOpen: true, bAim: 0 });
            else { make(c.a); return e.preventDefault(); }
        } else if (key === 'Escape') {
            if (c.focus === 'aim') setCursor({ aimOpen: false });
            else if (c.focus === 'ability') setCursor({ bFocus: 'group' });
            else handled = false;
        } else if (/^[1-9]$/.test(key)) {
            const n = Number(key) - 1;
            if (c.focus === 'group') { if (n < c.m.length) setCursor({ bGroup: n, bIdx: 0 }); else handled = false; } else if (c.focus === 'aim') { if (n < c.aims.length) setCursor({ bAim: n }); else handled = false; } else if (n < c.g.list.length) setCursor({ bIdx: n });
            else handled = false;
        } else handled = false;
        if (!handled) return;
        e.preventDefault();
        G.render();
    });
    // A hover moves the cursor without a redraw (a redraw under the pointer would swallow the click): the row's class, the panel, the clock and the ring.
    document.addEventListener('mouseover', (e) => {
        const row = e.target.closest && e.target.closest('.bt-cmd .clist .copt');
        if (!row || !live()) return;
        const f = G.state.fight, c = cursorOf(f), i = Number(row.dataset.i);
        if (c.aiming ? i === c.ai : i === c.ii && c.focus === 'ability') return;
        setCursor(c.aiming ? { bAim: i } : { bIdx: i, bFocus: 'ability' });
        const n = cursorOf(f);
        document.querySelectorAll('.bt-cmd .clist .copt').forEach((el) => el.classList.toggle('cur', Number(el.dataset.i) === i));
        document.querySelectorAll('.bt-cmd .cgroup').forEach((el) => el.classList.remove('cur'));
        const swap = (sel, node) => { const old = document.querySelector(sel); if (old && node) old.outerHTML = String(node); };
        swap('#bt-desc', describe(f, n));
        if (!n.aiming) swap('#bt-time', timeline(f, n));
        const bt = document.querySelector('#app .bt');
        if (bt) bt.dataset.target = n.aiming ? 'foe' : targetOf(n.a);
        document.querySelectorAll('#app .plate .part').forEach((el) => el.classList.toggle('cur', n.aiming && el.dataset.part === n.aims[n.ai]));
    });

    G.fightUi = { menuOf };
})();

/* views/fight.js: a fight that waits for a choice: the foe and you as two cards with their bars, the one move to make as five tiles of complete groups,
   and in the right column the last three lines of the log. The foe answers from the table of what really happened (acts.js, battle-move). */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data;
    const word = (map, key) => D().terms[map][key] || fmt.words(key);

    const LABEL = { slash: 'Slash', 'aimed-cut': 'Aimed cut', punch: 'Punch', riposte: 'Riposte', advance: 'Advance', parry: 'Parry', guard: 'Guard', dodge: 'Dodge', wait: 'Wait', watch: 'Watch', 'drink-draught': 'Drink a draught', rally: 'Rally', warning: 'Warning', 'call-out': 'Call out', protect: 'Protect', flee: 'Flee', withdraw: 'Withdraw', disengage: 'Disengage', surrender: 'Surrender' };
    // Five tiles of complete groups, each with the glyph that stands for it; the tip says what the group is for.
    const GROUPS = [
        ['Strike', 'strike', ['slash', 'aimed-cut', 'punch', 'riposte'], 'Against the foe, on you; the cut may be aimed'],
        ['Pace', 'pace', ['advance', 'wait', 'watch'], 'Close the distance, or take a pause, or a watchful one'],
        ['Defend', 'shield', ['parry', 'guard', 'dodge'], 'On yourself'],
        ['Help', 'help', ['drink-draught', 'rally', 'warning', 'call-out', 'protect'], 'A draught from the belt, or a word'],
        ['Leave', 'leave', ['flee', 'withdraw', 'disengage', 'surrender'], 'A fight left is not won; what each way asks is one step on'],
    ];
    const DID = { parry: 'set to parry', guard: 'took a guard', dodge: 'took a sidestep', wait: 'took a pause', watch: 'took a watchful pause', rally: 'gave a rallying shout', warning: 'shouted a warning', 'call-out': 'called advice', protect: 'stood guard over a companion', 'drink-draught': 'pulled at a draught', flee: 'turned to flight', withdraw: 'began a retreat', disengage: 'began a careful withdrawal', surrender: 'gave in' };
    const STRIKE = { slash: 'slashed at', 'aimed-cut': 'aimed a cut at', punch: 'punched', riposte: 'riposted against' };
    const part = (p) => p.replace(/-/g, ' ');

    const cueSentence = (f) => {
        const foe = ui.foe(f.kind, { label: `the ${D().foes[f.kind].name.toLowerCase()}`.replace(/^the /, '') });
        if (!f.cue) return html`The ${ui.foe(f.kind, { label: D().foes[f.kind].name.toLowerCase() })} circles. You can read nothing of its next blow.`;
        return html`The ${ui.foe(f.kind, { label: D().foes[f.kind].name.toLowerCase() })} shows ${word('cue', f.cue)}, at you.`;
    };

    function lineHtml(f, l, last) {
        const foeRef = ui.foe(f.kind, { label: D().foes[f.kind].name.toLowerCase() });
        const me = ui.ref('player', D().me.name, { tier: 0 });
        if (l.us) {
            const wounds = l.wounds.map((w) => html` <span class="wound">The ${part(w.part)} was ${w.cond}.</span>`);
            let said;
            if (l.strike) {
                const target = l.aim ? html`${foeRef}’s ${part(l.aim)}` : foeRef;
                said = html`${me} ${STRIKE[l.ability]} the ${target}${l.wounds.length ? '.' : l.landed ? ' and hurt it.' : ' and left no wound.'}${wounds}`;
            } else if (l.ability === 'advance') said = html`${me} advanced on the ${foeRef}.`;
            else said = html`${me} ${DID[l.ability] || fmt.words(l.ability)}${l.heal ? html`, and gained <span class="st-good">${l.heal}</span> strength` : ''}.`;
            return html`<li class="${last ? 'last' : ''}"><span class="n us">${l.n}</span><span class="said">${said}${l.habit ? html` <span class="detail">(your habit took the move)</span>` : ''}</span></li>`;
        }
        if (l.beat) return html`<li class="beat"><span class="n">${l.n}</span><span class="said">The ${foeRef} shows ${word('cue', l.cue)}.</span></li>`;
        return html`<li class="${last ? 'last' : ''}"><span class="n">${l.n}</span><span class="said">The ${foeRef} hit ${me}: <span class="dmg">${l.dmg}</span> damage.${l.hurt.map((w) => html` <span class="wound">Your ${part(w.part)} was ${w.cond}.</span>`)}</span></li>`;
    }

    G.views.fight = (s, route) => {
        const f = s.fight;
        const foe = D().foes[f.kind];
        const share = (100 * f.foeHp) / f.bands;
        const potion = s.belt.find((b) => b.item === 'Herbal Draught');
        const aiming = ui.state.aimOpen && f.opts.includes('aimed-cut');
        const hurtNames = new Set(f.foeHurt.map((h) => h[0]));
        const ceil = D().fights.ceilings;
        const moves = GROUPS.map(([title, glyph, abilities, about]) => {
            const here = abilities.filter((a) => f.opts.includes(a));
            if (!here.length) return '';
            const buttons = here.map((a) => {
                const tip = D().terms.ability[a] ? `${LABEL[a]}\nThe pack calls it: ${D().terms.ability[a]}` : undefined;
                if (a === 'aimed-cut') return ui.setUi({ aimOpen: !ui.state.aimOpen }, 'Aimed cut');
                return ui.btn('battle-move', { ability: a }, a === 'drink-draught' ? `Drink a draught${potion ? ` (${potion.qty})` : ''}` : LABEL[a], { tip });
            });
            return html`<article class="mtile" data-tip="${title}\n${about}"><header>${ui.glyph(glyph)}<span>${title}</span></header><div class="go">${buttons}</div>
                ${title === 'Strike' && aiming ? html`<div class="aims">${f.aims.map((a) => html`<button type="button" class="tag${hurtNames.has(a) ? ' hurt' : ''}" data-act="battle-move" data-args='${JSON.stringify({ ability: 'aimed-cut', aim: a })}'>${part(a)}</button>`)}</div>` : ''}</article>`;
        });
        const lines = f.rounds.flatMap((r) => r.lines.map((l) => ({ r, l }))).slice(-3);
        const lastRound = f.rounds[f.rounds.length - 1];
        const foeHurt = f.foeHurt.map((h) => ui.badge(part(h[0]), { tone: 'bad', tip: h[1] === 'wounded' ? undefined : h[1] }));
        return {
            title: `Fight · ${foe.name}`,
            main: html`<h1 class="display">${foe.name}</h1>
                ${G.failureBox(route)}
                <div class="duel">
                    ${ui.card({ head: 'Them', glyph: 'hunt', aside: f.lands !== null && f.lands !== undefined ? ui.badge(`${f.lands} ${f.lands === 1 ? 'tick' : 'ticks'}`, { tip: 'The blow lands in this many ticks' }) : '' }, html`<div class="fighter">${ui.foeTile(f.kind, { size: 'xl' })}
                        <div class="bars">${ui.meter('hp', share, `Health\n${f.foeHp} of ${f.bands} bands`)}<div class="chips">${foeHurt}</div></div></div>`)}
                    ${ui.card({ head: 'You', glyph: 'you' }, html`<div class="fighter">
                        <div class="rings">${ui.dial({ label: 'Vitality', glyph: 'heart', value: f.vit, max: f.vmax, kind: 'hp', show: f.vit, tip: `Vitality\n${f.vit} / ${f.vmax}` })}${ui.dial({ label: 'Stamina', glyph: 'fatigue', value: f.stam, max: ceil.stam, kind: 'stamina', show: f.stam, tip: `Stamina\n${f.stam} / ${ceil.stam}` })}${ui.dial({ label: 'Morale', glyph: 'stress', value: f.mor, max: 100, kind: 'nerve', show: f.mor, tip: `Morale\n${f.mor} / 100` })}${ui.dial({ label: 'Focus', glyph: 'mind', value: f.foc, max: ceil.foc, kind: 'xp', show: f.foc, tip: `Focus\n${f.foc} / ${ceil.foc}` })}</div>
                        <div class="chips">${f.myHurt.map((h) => ui.badge(part(h[0]), { tone: 'bad' }))}${ui.itemTile("Recruit's Practice Blade")}${potion ? ui.itemTile('Herbal Draught', { qty: potion.qty }) : ''}</div></div>`)}
                </div>
                ${ui.now(html`${cueSentence(f)} ${ui.hint('Reading the blow\nYou can read the blow, not when it lands. Choose one move.')}`)}
                <div class="moves">${moves}</div>`,
            right: lines.length ? html`<section class="module log3" aria-label="The fight so far"><ol class="log">${lines.map(({ r, l }, i) => lineHtml(f, l, r === lastRound && i === lines.length - 1 && l === r.lines[r.lines.length - 1]))}</ol></section>` : '',
        };
    };
})();

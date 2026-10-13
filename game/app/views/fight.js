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
        const cue = f.cue ? word('cue', f.cue) : null;
        const lines = f.rounds.flatMap((r) => r.lines.map((l) => ({ r, l }))).slice(-3);
        const lastRound = f.rounds[f.rounds.length - 1];
        return {
            title: `Fight · ${foe.name}`,
            main: html`${ui.kind(`${D().places[f.zone].name} · tick ${f.tick}`)}
                <h1 class="display">${foe.name}</h1>
                ${ui.facts([['Its health', `${f.foeHp} / ${f.bands} bands`], ['It shows', cue || 'nothing readable'], ['Lands in', f.lands === null || f.lands === undefined ? 'not known' : `${f.lands} ${f.lands === 1 ? 'tick' : 'ticks'}`], ['Round', String(f.rounds.length + 1)]])}
                ${G.failureBox(route)}
                ${ui.now(html`${cue ? html`Your move: it shows <b>${cue}</b>, at you` : 'Your move: you can read nothing of its next blow'} ${ui.hint('Reading the blow\nYou can read the blow, not when it lands. Choose one move.')}`)}
                <div class="duel">
                    ${ui.card({ head: ui.foe(f.kind, { noIcon: true }), aside: f.lands !== null && f.lands !== undefined ? ui.badge(`lands in ${f.lands}`, { tip: 'The blow lands in this many ticks' }) : '' }, html`<div class="fighter">${ui.foeTile(f.kind, { size: 'xl' })}
                        <div class="bars">${ui.bar('Health', f.foeHp, f.bands, 'hp', { text: `${f.foeHp} / ${f.bands}`, tip: `Health\n${f.foeHp} of ${f.bands} bands` })}
                        <p class="line"><span class="k">${f.foeHurt.length ? 'Hurt' : 'Unhurt'}</span>${f.foeHurt.map((h, i) => html`${i ? ', ' : ''}<span class="wound">${part(h[0])}${h[1] === 'wounded' ? '' : ` (${h[1]})`}</span>`)}</p></div></div>`)}
                    ${ui.card({ head: ui.ref('player', D().me.name, { id: D().me.id, tier: 0 }), aside: ui.badge(`${f.rounds.length} rounds`) }, html`<div class="fighter">
                        <div class="bars">${ui.bar('Vitality', f.vit, f.vmax, 'hp')}${ui.bar('Stamina', f.stam, ceil.stam, 'stamina')}${ui.bar('Morale', f.mor, 100, 'nerve')}${ui.bar('Focus', f.foc, ceil.foc, '')}
                        <p class="line"><span class="k">${f.myHurt.length ? 'Hurt' : 'Unhurt'}</span>${f.myHurt.map((h, i) => html`${i ? ', ' : ''}<span class="wound">${part(h[0])}</span>`)}</p></div>
                        <div class="chips">${ui.itemTile("Recruit's Practice Blade", { stat: ui.statOf("Recruit's Practice Blade") })}${potion ? ui.itemTile('Herbal Draught', { qty: potion.qty, stat: ui.statOf('Herbal Draught') }) : ''}</div></div>`)}
                </div>
                ${lines.length ? html`<ol class="log log3" aria-label="The last exchange">${lines.map(({ r, l }, i) => lineHtml(f, l, r === lastRound && i === lines.length - 1 && l === r.lines[r.lines.length - 1]))}</ol>` : ''}
                <div class="moves">${moves}</div>`,
        };
    };
})();

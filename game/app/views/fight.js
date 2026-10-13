/* views/fight.js: a fight that waits for a choice (10-fight.html): the foe and you as cards, the one move to make as complete groups,
   and in the right column the log. The foe answers from the table of what really happened (acts.js, battle-move). */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data;
    const word = (map, key) => D().terms[map][key] || fmt.words(key);

    const LABEL = { slash: 'Slash', 'aimed-cut': 'Aimed cut', punch: 'Punch', riposte: 'Riposte', advance: 'Advance', parry: 'Parry', guard: 'Guard', dodge: 'Dodge', wait: 'Wait', watch: 'Watch', 'drink-draught': 'Drink a draught', rally: 'Rally', warning: 'Warning', 'call-out': 'Call out', protect: 'Protect', flee: 'Flee', withdraw: 'Withdraw', disengage: 'Disengage', surrender: 'Surrender' };
    const GROUPS = [
        ['Strike', ['slash', 'aimed-cut', 'punch', 'riposte'], 'Against the foe, on you; the cut may be aimed'],
        ['Move', ['advance'], 'Close the distance'],
        ['Defend', ['parry', 'guard', 'dodge'], 'On yourself'],
        ['Hold', ['wait', 'watch'], 'A pause, or a watchful one'],
        ['Help', ['drink-draught', 'rally', 'warning', 'call-out', 'protect'], 'A draught from the belt, or a word'],
        ['Leave', ['flee', 'withdraw', 'disengage', 'surrender'], 'A fight left is not won; what each way asks is one step on'],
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
        const moves = GROUPS.map(([title, abilities, cost]) => {
            const here = abilities.filter((a) => f.opts.includes(a));
            if (!here.length) return '';
            const buttons = here.map((a) => {
                const tip = D().terms.ability[a] ? `${LABEL[a]}\nThe pack calls it: ${D().terms.ability[a]}` : undefined;
                if (a === 'aimed-cut') return ui.setUi({ aimOpen: !ui.state.aimOpen }, 'Aimed cut');
                return ui.btn('battle-move', { ability: a }, a === 'drink-draught' ? `Drink a draught${potion ? ` (${potion.qty})` : ''}` : LABEL[a], { tip });
            });
            return html`<div class="row"><div><div class="what">${title}</div><div class="cost">${cost}</div></div><div class="go">${buttons}</div></div>
                ${title === 'Strike' && aiming ? html`<div class="aims"><span class="k">Aimed cut goes to</span>${f.aims.map((a) => html`<button type="button" class="tag${hurtNames.has(a) ? ' hurt' : ''}" data-act="battle-move" data-args='${JSON.stringify({ ability: 'aimed-cut', aim: a })}'>${part(a)}</button>`)}</div>` : ''}`;
        });
        const lastRound = f.rounds[f.rounds.length - 1];
        const shown = f.rounds.slice(-4);
        return {
            title: `Fight · ${foe.name}`,
            main: html`<div class="when"><span>${fmt.stamp(s.t)}</span><span>${D().places[f.zone].name} · tick ${f.tick}</span></div>
                <div class="kind" style="margin-top:var(--s3)">A fight is waiting on you</div>
                <h1 class="display" style="margin-top:var(--s2)">Against ${/^[aeiou]/i.test(foe.name) ? 'an' : 'a'} ${foe.name.toLowerCase()}</h1>
                ${G.failureBox(route)}
                <div class="duel">
                    <div class="card foe"><div class="who"><span>${ui.foe(f.kind, { label: foe.name })}</span><span class="tag">${f.cue ? 'on you' : 'circling'}</span></div>
                        <div class="mrow"><span>Health</span>${ui.meter('hp', share, `${f.foeHp} of ${f.bands} bands`)}<span class="mv">${f.foeHp} of ${f.bands} bands</span></div>
                        <p class="line"><span class="k">Hurt</span>${f.foeHurt.length ? html`<span class="wound">${f.foeHurt.map((h, i) => html`${i ? ', ' : ''}${part(h[0])}${h[1] === 'wounded' ? '' : ' (' + h[1] + ')'}`)}</span>` : html`<span class="miss">nothing yet</span>`}</p>
                        <p class="line"><span class="k">Shows</span>${f.cue ? word('cue', f.cue) + ', at you' : 'nothing you can read'}${f.lands !== null && f.lands !== undefined ? html` <span class="detail">· lands in ${f.lands} ${f.lands === 1 ? 'tick' : 'ticks'}</span>` : ''}</p></div>
                    <div class="card"><div class="who"><span>${ui.ref('player', D().me.name, { tier: 0 })}</span><span class="detail">alone</span></div>
                        <div class="mrow"><span>Vitality</span>${ui.meter('hp', (100 * f.vit) / f.vmax, `${f.vit} of ${f.vmax} vitality`)}<span class="mv">${f.vit} / ${f.vmax}</span></div>
                        <div class="mrow"><span>Stamina</span>${ui.meter('stamina', Math.min(100, (100 * f.stam) / D().fights.ceilings.stam), `${f.stam} of ${D().fights.ceilings.stam} stamina`)}<span class="mv">${f.stam} / ${D().fights.ceilings.stam}</span></div>
                        <div class="mrow"><span>Morale</span>${ui.meter('nerve', f.mor, `${f.mor} of 100 morale`)}<span class="mv">${f.mor} / 100</span></div>
                        <div class="mrow"><span>Focus</span>${ui.meter('', Math.min(100, (100 * f.foc) / D().fights.ceilings.foc), `${f.foc} of ${D().fights.ceilings.foc} focus`)}<span class="mv">${f.foc} / ${D().fights.ceilings.foc}</span></div>
                        <p class="line"><span class="k">${f.myHurt.length ? 'Hurt' : 'Unhurt'}</span>${f.myHurt.length ? html`<span class="wound">${f.myHurt.map((h, i) => html`${i ? ', ' : ''}${part(h[0])}`)}</span>` : 'nerve steady, no statuses'}</p>
                        <div class="gear"><span>${ui.item("Recruit's Practice Blade")}</span>${potion ? html`<span>${ui.item('Herbal Draught', { label: '×' + potion.qty })}</span>` : ''}</div></div>
                </div>
                ${ui.now(cueSentence(f), 'You can read the blow, not when it lands. Choose one move.')}
                <section class="section moves"><h2>What will you do?</h2>${moves}</section>`,
            right: html`<section class="section"><h2>The fight so far <span class="aside">${f.rounds.length} round${f.rounds.length === 1 ? '' : 's'}</span></h2>
                ${f.rounds.length === 0 ? html`<p class="unheard">Nothing yet. The ${foe.name.toLowerCase()} has not moved.</p>` : ''}
                ${shown.map((r) => html`<div class="round"><h3>Round ${r.round}</h3><ol class="log">${r.lines.map((l, i) => lineHtml(f, l, r === lastRound && i === r.lines.length - 1))}</ol></div>`)}
                ${f.rounds.length > shown.length ? html`<p class="more">and ${f.rounds.length - shown.length} earlier round${f.rounds.length - shown.length === 1 ? '' : 's'}</p>` : ''}</section>`,
        };
    };
})();

/* views/result.js: what happened (05-what-happened.html): the account of the last hunt or rest, one consequence, what it cost. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;
    const partsOf = (list) => [...new Set(list.map((p) => p.replace(/-/g, ' ')))];
    const hurtLine = (s) => `Mends by day ${fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt)))}. Rest mends it as the clock does; rest to heal, four times faster.`;

    function learnedRows(r) {
        return (r.learned || []).map((l) => {
            const m = l.match(/^zone-material\((.+) \(\d+\), (.+)\) is (\d+)/);
            if (m) return ui.row(html`${ui.item(m[2])} <span class="detail">at ${m[1]}</span>`, `there is ${m[3]}, certain`);
            const t = l.match(/^monster-technique\((.+)\) is yes: (\w+)/);
            if (t) return ui.row(html`${ui.foe(t[1].toLowerCase().replace(/ /g, '-'))} <span class="detail">its technique</span>`, `you ${t[2] === 'leaning' ? 'lean towards it' : 'doubt it'}`);
            const v = l.match(/^zone-venom\((.+) \(\d+\)\)/);
            if (v) return ui.row(html`Venom <span class="detail">at ${v[1]}</span>`, 'something here is venomous, certain');
            return ui.row(l.replace(/: certain.*$/, ''), '');
        });
    }

    G.views.result = (s, route) => {
        const r = s.result;
        const p = D().places[r.where];
        const back = p.routes.find((x) => D().places[x.to] && D().places[x.to].inn);
        if (r.kind === 'rest') {
            const hurt = s.injuries.length;
            const slept = s.feed.filter((f) => f.t > r.from && f.t <= s.t && f.kind === 'message').slice(-5);
            return {
                title: 'Rested',
                main: html`${ui.when(s)}
                    <div class="kind" style="margin-top:var(--s3)">${p.name} · ${r.source === 'policy' ? 'your standing policy' : r.heal ? 'rest to heal' : 'rest'}, ${fmt.clock(r.from)} to ${fmt.clock(r.from + r.minutes)}</div>
                    <h1 class="display" style="margin-top:var(--s2)">${r.source === 'policy' ? 'The clock ran out' : r.heal ? 'You kept to a bed' : 'You slept'}</h1>
                    ${r.standing ? ui.now(r.standing.said, html`A standing policy acts for you and promises no survival; it does what you set it to do, and nothing more. ${hurt ? `Your ${partsOf(s.injuries.map((i) => i.part)).slice(0, 3).join(', ')} ${hurt > 1 ? 'are' : 'is'} still mending.` : 'You are whole and fresh.'}`, html`${ui.primary('rest', { hours: 6, heal: true }, 'Rest to heal, six hours', { })}${ui.link('#/here', 'Back to the place', { btn: true })}${ui.link('#/policy', 'Your policy', { btn: true })}`) : ''}
                    ${ui.facts([['Time', fmt.span(r.minutes)], ['Fatigue', `${r.fatigue[0]} to ${r.fatigue[1]}`], ['Health', `${r.hp[0]} to ${r.hp[1]}`, 'good'], ['Col', r.fee ? `-${r.fee}` : 'free', r.fee ? '' : 'muted']])}
                    ${r.standing ? '' : hurt ? ui.now(html`Your ${partsOf(s.injuries.map((i) => i.part)).slice(0, 3).join(', ')} ${hurt > 1 ? 'are' : 'is'} still mending.`, `It mends by day ${fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt)))}${r.heal ? '' : '; rest to heal would mend it faster'}.`, html`${ui.primary('rest', { hours: 6, heal: true }, 'Rest to heal, six hours')}${ui.link('#/here', 'Back to the place', { btn: true })}`) : ui.now('You are whole and fresh.', 'The day is ahead of you.', html`${ui.link('#/here', 'Back to the place', { btn: true, quiet: false })}${D().hunts[r.where] ? '' : ui.link('#/travel', 'Choose a way', { btn: true })}`)}`,
                right: html`${s.injuries.length ? html`<section class="section"><h2>Where it hurts</h2>${ui.body(s.injuries)}<p class="detail">${hurtLine(s)}</p></section>` : ''}<section class="section"><h2>What it cost</h2>${ui.row('Bed', `${r.bed}${r.fee ? ', ' + r.fee + ' col' : ', free'}`)}${ui.row('Time', fmt.span(r.minutes))}${ui.row('Now', fmt.stamp(s.t))}</section>
                    <section class="section"><h2>While you were resting</h2>${slept.length ? slept.map((f) => html`<div class="row dated"><span class="when">${fmt.clock(f.t)}</span><span class="detail">${f.text}</span></div>`) : html`<p class="unheard">Nothing reached you.</p>`}</section>`,
            };
        }
        const wounds = partsOf(r.wounds);
        const won = r.outcome === 'won';
        const headline = won ? 'One fight, won' : r.outcome === 'left' ? 'You left the fight' : 'An hour, and nothing met';
        const foe = r.foe && D().foes[r.foe];
        const wear = r.wear[1];
        const nowBlock = r.levelUp ? ui.now(html`You reached level ${r.levelUp}.`, `Health is full again, ${s.hpMax} at most. ${G.xpToText(s)}.`, html`${ui.primary('hunt', { hours: 1 }, 'Hunt again')}${back ? ui.btn('travel', { to: back.to }, `Walk back, ${back.minutes} minutes`) : ''}`)
            : wounds.length ? ui.now(html`Your ${wounds.slice(0, 3).join(', ')} ${wounds.length > 1 ? 'are' : 'is'} hurt${wounds.length > 3 ? html`, and ${wounds.length - 3} more` : ''}. It mends by day ${fmt.day(r.mends)}.`, html`The town’s healer sees to a wound for 10 col a visit${back ? `, ${back.minutes} minutes’ walk back` : ''}. Your blade is at durability ${wear} of 100.`, html`${ui.btn('hunt', { hours: 1 }, 'Hunt again')}${back ? ui.primary('travel', { to: back.to }, `Walk back, ${back.minutes} minutes`) : ''}`)
            : ui.now(won ? 'You are unhurt.' : 'Nothing was taken from you.', `Your blade is at durability ${wear} of 100. ${r.fatigue[1] >= 600 ? 'You are tired: more hours cost more than they pay.' : ''}`, html`${ui.primary('hunt', { hours: 1 }, 'Hunt again')}${back ? ui.btn('travel', { to: back.to }, `Walk back, ${back.minutes} minutes`) : ''}`);
        return {
            title: headline,
            main: html`${ui.when(s)}
                <div class="kind" style="margin-top:var(--s3)">Floor 1 · ${p.name} · hunt, ${fmt.clock(r.from)} to ${fmt.clock(r.from + r.minutes)}${r.habit ? ' · your habit fought' : ''}</div>
                <h1 class="display" style="margin-top:var(--s2)">${headline}${foe ? html` <span class="detail">against ${ui.foe(r.foe)}</span>` : ''}</h1>
                ${ui.facts([['Experience', `+${r.xp}`, 'xp'], ['Col', `+${r.col}`, 'col'], ['Damage taken', String(r.dmg)], ['Loot', r.loot.length ? r.loot.map(([n, q]) => `${n} ×${q}`).join(', ') : 'none', r.loot.length ? '' : 'muted']])}
                ${nowBlock}
                <div class="cols" style="margin-top:var(--s4)">
                    <section class="section"><h2>What the hour taught you</h2>${r.learned.length ? learnedRows(r) : html`<p class="unheard">Nothing you did not know.</p>`}${r.loot.length ? r.loot.map(([n, q]) => ui.row(html`${ui.item(n)} <span class="detail">taken</span>`, `×${q} in your pack`)) : ''}</section>
                    <section class="section"><h2>What it cost</h2>
                        ${ui.row('Fatigue', html`<span class="value">${r.fatigue[0]} to ${r.fatigue[1]} <span class="detail">of 1,000</span></span>`)}
                        ${ui.row('Health', html`<span class="value">${r.hp[1]} of ${r.hpMax}</span>`)}
                        ${ui.row('Time', html`<span class="value">${fmt.span(r.minutes)}</span>`)}
                        ${ui.row('Level', html`<span class="value">${r.level} <span class="detail">${fmt.n(r.xpNow)} of ${fmt.n(r.xpNext)} XP</span></span>`)}</section>
                </div>`,
            right: html`${s.injuries.length ? html`<section class="section"><h2>Where it hurts</h2>${ui.body(s.injuries)}<p class="detail">${hurtLine(s)}</p></section>` : ''}<section class="section"><h2>This hour</h2>
                    ${ui.meter('hp', 100 * s.hp / s.hpMax, `Health ${s.hp} / ${s.hpMax}`)}<p class="detail">Health ${r.hp[0]} to ${r.hp[1]} of ${r.hpMax}</p>
                    ${ui.meter('fatigue', s.fatigue / 10, `Fatigue ${s.fatigue} / 1,000`)}<p class="detail">Fatigue ${r.fatigue[0]} to ${r.fatigue[1]}</p>
                    ${ui.meter('xp', 100 * s.xp / s.xpNext, G.xpToText(s))}<p class="detail">${fmt.n(s.xp)} XP</p></section>
                ${s.lastFight && s.lastFight.rounds.length ? html`<section class="section"><h2>How the fight ended</h2><p class="detail">${s.lastFight.rounds.length} rounds; you lost ${s.lastFight.vit0 - s.lastFight.vit} of ${s.lastFight.vmax} vitality. ${ui.foe(r.foe)} ${won ? 'went down' : 'was left standing'}.</p><a class="more" href="#/journal">The journal</a></section>` : ''}`,
        };
    };
})();

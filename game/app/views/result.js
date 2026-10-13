/* views/result.js: what happened. Four figures (experience, col, damage, fatigue), what it took and what it taught as pictures with their numbers, the
   one consequence, a small table of what changed, and the way on. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui, fmt = G.fmt;
    const D = () => G.data;
    const partsOf = (list) => [...new Set(list.map((p) => p.replace(/-/g, ' ')))];
    const signed = (n) => (n > 0 ? `+${fmt.n(n)}` : n < 0 ? `−${fmt.n(-n)}` : '0');

    // What the hour taught, as pictures: a material is an item tile, a technique is the creature that has it.
    function learnedTiles(r) {
        return (r.learned || []).map((l) => {
            const m = l.match(/^zone-material\((.+) \(\d+\), (.+)\) is (\d+)/);
            if (m) return ui.itemTile(m[2], { badge: 'new', tone: 'xp' });
            const t = l.match(/^monster-technique\((.+)\) is yes: (\w+)/);
            if (t) return ui.foeTile(t[1].toLowerCase().replace(/ /g, '-'), { badge: t[2] === 'leaning' ? 'lean' : 'doubt' });
            return '';
        });
    }

    G.views.result = (s, route) => {
        const r = s.result;
        const p = D().places[r.where];
        const back = p.routes.find((x) => D().places[x.to] && D().places[x.to].inn);
        const hurtNow = s.injuries.length ? html`<div class="split-body">${ui.body(s.injuries, { caption: false })}</div>` : '';
        if (r.kind === 'rest') {
            const hurt = s.injuries.length;
            const heal = hurt ? ui.primary('rest', { hours: 6, heal: true }, 'Rest to heal') : ui.link('#/here', 'Back to the place', { btn: true, quiet: false });
            return {
                title: 'Rested',
                main: html`${ui.kind(`${p.name} · ${r.source === 'policy' ? 'your standing policy' : r.heal ? 'rest to heal' : 'rest'} · ${fmt.clock(r.from)} to ${fmt.clock(r.from + r.minutes)}`)}
                    <h1 class="display">${r.source === 'policy' ? 'Your policy rested you' : r.heal ? 'You kept to a bed' : 'You slept'} ${r.standing ? ui.hint(`What your policy did\\n${r.standing.said}\\nA standing policy acts for you and promises no survival.`) : ''}</h1>
                    ${ui.facts([['Time', fmt.span(r.minutes)], ['Health', `${r.hp[0]} → ${r.hp[1]}`, 'good'], ['Fatigue', `${r.fatigue[0]} → ${r.fatigue[1]}`], ['Col', r.fee ? `−${r.fee}` : 'free', r.fee ? 'col' : 'muted']])}
                    <div class="nightarc wide" data-tip="${fmt.clock(r.from)} to ${fmt.clock(r.from + r.minutes)}">${ui.dayArc(s.t, { size: 'large', key: 'big', windows: G.arcWindows(s) })}</div>
                    ${hurt ? html`<div class="split"><section><h2 class="sh">Still mending</h2>${ui.table(null, [...new Map(s.injuries.map((i) => [i.part, i])).values()].map((i) => [i.part.replace(/-/g, ' '), `by day ${fmt.day(i.mendsAt)}`]), { align: 'lr' })}</section><section>${hurtNow}</section></div>` : html`<div class="consq good" data-tip="Whole and fresh\\nThe day is ahead of you." tabindex="0">${ui.glyph('check')}<span>Whole</span></div>`}
                    <div class="answers">${heal}${hurt ? ui.link('#/here', 'Back to the place', { btn: true }) : D().hunts[r.where] ? '' : ui.link('#/travel', 'Choose a way', { btn: true })}</div>`,
            };
        }
        const wounds = partsOf(r.wounds);
        const won = r.outcome === 'won';
        const headline = won ? 'One fight, won' : r.outcome === 'left' ? 'You left the fight' : 'An hour, nothing met';
        const wear = r.wear[1];
        const learned = learnedTiles(r).filter(Boolean);
        const consq = r.levelUp ? html`<div class="consq xp" data-tip="Level ${r.levelUp}\\nHealth is full again, ${s.hpMax} at most. ${G.xpToText(s)}." tabindex="0">${ui.glyph('star')}<span>Level ${r.levelUp}</span></div>`
            : wounds.length ? html`<div class="consq bad" data-tip="Hurt\\nIt mends by day ${fmt.day(r.mends)}. The town’s healer sees to a wound for 10 col a visit${back ? `, ${back.minutes} minutes’ walk back` : ''}." tabindex="0">${ui.glyph('body')}<span>${wounds.slice(0, 2).join(', ')} hurt${wounds.length > 2 ? ` +${wounds.length - 2}` : ''} · mends by day ${fmt.day(r.mends)}</span></div>`
            : html`<div class="consq good" data-tip="${won ? 'Unhurt' : 'Nothing taken'}\\n${r.fatigue[1] >= 600 ? 'You are tired: more hours cost more than they pay.' : 'Nothing was taken from you.'}" tabindex="0">${ui.glyph('check')}<span>${won ? 'Unhurt' : 'Nothing taken'}</span></div>`;
        const walk = back ? ui.btn('travel', { to: back.to }, `Walk back, ${back.minutes} min`, { quiet: !wounds.length }) : '';
        return {
            title: headline,
            main: html`${ui.kind(`${p.name} · hunt · ${fmt.clock(r.from)} to ${fmt.clock(r.from + r.minutes)}${r.habit ? ' · your habit fought' : ''}`)}
                <h1 class="display">${headline} ${r.foe ? ui.foe(r.foe) : ''}</h1>
                ${ui.facts([['Experience', `+${fmt.n(r.xp)}`, 'xp'], ['Col', `+${fmt.n(r.col)}`, 'col'], ['Damage taken', String(r.dmg), r.dmg ? 'bad' : 'muted'], ['Fatigue', `${r.fatigue[0]} → ${r.fatigue[1]}`]])}
                <div class="split">
                    <section><h2 class="sh">Taken</h2>${r.loot.length ? ui.table(null, r.loot.map(([n, q]) => [ui.itemTile(n, { qty: q, size: 'sm' }), ui.item(n, { noIcon: true }), `×${q}`]), { align: 'llr' }) : html`<p class="unheard">No loot.</p>`}${learned.length ? html`<div class="tiles" data-tip="What the hour taught you\nWhat this ground gives, and what the creature does.">${learned}</div>` : ''}</section>
                    <section><h2 class="sh">Now</h2>${ui.table(null, [['Health', `${r.hp[1]} / ${r.hpMax}`], ['Level', `${r.level} · ${fmt.n(r.xpNow)} / ${fmt.n(r.xpNext)} XP`], ['Blade', `durability ${wear} / 100`]], { align: 'lr' })}</section>
                </div>
                ${consq}
                <div class="answers">${wounds.length ? html`${walk}${ui.btn('hunt', { hours: 1 }, 'Hunt again')}` : html`${ui.primary('hunt', { hours: 1 }, 'Hunt again')}${walk}`}</div>`,
        };
    };
})();

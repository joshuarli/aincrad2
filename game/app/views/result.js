/* views/result.js: what happened. The take as three tiles (experience, col, loot), the one consequence as a glyph, what the hour taught as pictures,
   and the way on. The long account is the hover detail; the journal keeps the words. */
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
    const take = (glyph, value, tone, tip) => ui.verb(value, { glyph, cls: `take ${tone}`, tip });

    G.views.result = (s, route) => {
        const r = s.result;
        const p = D().places[r.where];
        const back = p.routes.find((x) => D().places[x.to] && D().places[x.to].inn);
        const body = s.injuries.length ? html`<section class="module" aria-label="Where it hurts">${ui.body(s.injuries, { caption: false })}</section>` : '';
        if (r.kind === 'rest') {
            const hurt = s.injuries.length;
            const heal = hurt ? ui.primary('rest', { hours: 6, heal: true }, 'Rest to heal') : ui.link('#/here', 'Back to the place', { btn: true, quiet: false });
            return {
                title: 'Rested',
                main: html`<h1 class="display">${r.source === 'policy' ? 'Your policy rested you' : r.heal ? 'You kept to a bed' : 'You slept'} ${r.standing ? ui.hint(`What your policy did\\n${r.standing.said}\\nA standing policy acts for you and promises no survival.`) : ''}</h1>
                    <div class="takes">${take('heart', signed(r.hp[1] - r.hp[0]), 'good', `Health\\n${r.hp[0]} to ${r.hp[1]}`)}${take('fatigue', signed(r.fatigue[1] - r.fatigue[0]), 'muted', `Fatigue\\n${r.fatigue[0]} to ${r.fatigue[1]} of 1,000`)}${take('coin', r.fee ? signed(-r.fee) : 'free', 'col', `${fmt.cap(r.bed)}\\n${fmt.span(r.minutes)}`)}</div>
                    <div class="consq ${hurt ? 'bad' : 'good'}" data-tip="${hurt ? `Mending\\nIt mends by day ${fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt)))}${r.heal ? '' : '; rest to heal would mend it faster'}.` : 'Whole and fresh\\nThe day is ahead of you.'}" tabindex="0">${ui.glyph(hurt ? 'body' : 'check')}<span>${hurt ? `${partsOf(s.injuries.map((i) => i.part)).slice(0, 2).join(', ')} hurt` : 'Whole'}</span></div>
                    <div class="answers">${heal}${hurt ? ui.link('#/here', 'Back to the place', { btn: true }) : D().hunts[r.where] ? '' : ui.link('#/travel', 'Choose a way', { btn: true })}</div>`,
                right: body,
            };
        }
        const wounds = partsOf(r.wounds);
        const won = r.outcome === 'won';
        const headline = won ? 'One fight, won' : r.outcome === 'left' ? 'You left the fight' : 'An hour, nothing met';
        const wear = r.wear[1];
        const learned = learnedTiles(r).filter(Boolean);
        const loot = r.loot.length ? r.loot.map(([n, q]) => ui.itemTile(n, { qty: q, size: 'lg' })) : html`<span class="muted">none</span>`;
        const consq = r.levelUp ? html`<div class="consq xp" data-tip="Level ${r.levelUp}\\nHealth is full again, ${s.hpMax} at most. ${G.xpToText(s)}." tabindex="0">${ui.glyph('star')}<span>Level ${r.levelUp}</span></div>`
            : wounds.length ? html`<div class="consq bad" data-tip="Hurt\\nIt mends by day ${fmt.day(r.mends)}. The town’s healer sees to a wound for 10 col a visit${back ? `, ${back.minutes} minutes’ walk back` : ''}. Your blade is at durability ${wear} of 100." tabindex="0">${ui.glyph('body')}<span>${wounds.slice(0, 2).join(', ')} hurt${wounds.length > 2 ? ` +${wounds.length - 2}` : ''}</span></div>`
            : html`<div class="consq good" data-tip="${won ? 'Unhurt' : 'Nothing taken'}\\nYour blade is at durability ${wear} of 100.${r.fatigue[1] >= 600 ? ' You are tired: more hours cost more than they pay.' : ''}" tabindex="0">${ui.glyph('check')}<span>${won ? 'Unhurt' : 'Nothing taken'}</span></div>`;
        const walk = back ? ui.btn('travel', { to: back.to }, 'Walk back', { quiet: !wounds.length, tip: `${back.minutes} minutes` }) : '';
        return {
            title: headline,
            main: html`<h1 class="display">${headline} ${r.foe ? ui.foe(r.foe) : ''}</h1>
                <div class="takes">${take('star', `+${fmt.n(r.xp)}`, 'xp', `Experience\\n${fmt.n(r.xpNow)} of ${fmt.n(r.xpNext)} toward level ${r.level + 1}`)}${take('coin', `+${fmt.n(r.col)}`, 'col', 'Col')}<div class="vtile take loot" data-tip="Loot">${ui.glyph('gem')}<div class="tiles">${loot}</div></div></div>
                ${consq}
                ${learned.length ? html`<div class="learned" data-tip="What the hour taught you\\nWhat this ground gives, and what the creature does.">${ui.glyph('knowledge')}${learned}</div>` : ''}
                <div class="answers">${wounds.length ? html`${walk}${ui.btn('hunt', { hours: 1 }, 'Hunt again')}` : html`${ui.primary('hunt', { hours: 1 }, 'Hunt again')}${walk}`}</div>`,
            right: body,
        };
    };
})();

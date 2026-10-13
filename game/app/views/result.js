/* views/result.js: what happened, in the folio. The right leaf is the verdict in one sentence, the medallions of what was won, a line or two of what it cost, and
   the ways on; the left leaf is what the ground gave (as plates of things, with the pager's 'All' button when there are more than fit) and the day's diary; the
   gains stand under their gauges in the feet of the leaves. */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html, raw } = ui, fmt = G.fmt;
    const D = () => G.data;
    const partsOf = (list) => [...new Set(list.map((p) => p.replace(/-/g, ' ')))];
    const kindOf = (name) => { const g = (G.self.gear || {})[name], r = (G.self.remedies || {})[name], k = (G.self.kinds || {})[name]; return g ? (g.family || (g.covers ? 'armor' : 'weapon')) : r ? fmt.words(r.kind) : k || ''; };

    // What the hour gave, as plates: the things taken (with how many), then what it taught (a material is new to you; a technique is the creature that has it).
    function plates(r) {
        const taken = r.loot.map(([n, q]) => ({ name: n, sub: `${kindOf(n)}${q > 1 ? ` · ×${q}` : ''}`, icon: (D().items[n] || {}).icon, key: `t-${n}` }));
        const taught = (r.learned || []).map((l) => {
            const m = l.match(/^zone-material\((.+) \(\d+\), (.+)\) is (\d+)/);
            if (m && !taken.some((t) => t.name === m[2])) return { name: m[2], sub: 'new to you', icon: (D().items[m[2]] || {}).icon, key: `l-${m[2]}` };
            const t = l.match(/^monster-technique\((.+)\) is yes: (\w+)/);
            if (t) { const k = t[1].toLowerCase().replace(/ /g, '-'); return { foe: k, name: t[1], sub: `its technique: ${t[2] === 'leaning' ? 'you lean towards it' : 'you doubt it'}`, icon: (D().foes[k] || {}).icon, key: `f-${k}` }; }
            return null;
        }).filter(Boolean);
        return [...taken, ...taught];
    }
    const plate = (x) => html`<div class="carry" data-rarity="${x.foe ? 'common' : (G.self.rarity || {})[x.name] || 'common'}" data-key="${x.key}"><span class="pic">${x.icon ? ui.icon(x.icon) : ''}</span><span class="nm">${x.foe ? ui.foe(x.foe, { label: x.name, noIcon: true }) : ui.item(x.name, { noIcon: true })}</span><span class="sb" style="font-style:normal">${x.sub}</span></div>`;

    // A gauge's share of a thousand (fatigue) or of the level's cost (experience).
    const share = (n, of) => (of ? Math.max(0, Math.min(100, (100 * n) / of)) : 0);

    G.views.result = (s, route) => {
        const r = s.result;
        const p = D().places[r.where];
        const back = p.routes.find((x) => D().places[x.to] && D().places[x.to].inn);
        const fightEntry = s.feed.filter((e) => e.fight).pop();
        if (r.kind === 'rest') {
            const hurt = s.injuries.length;
            const mend = hurt ? fmt.day(Math.max(...s.injuries.map((i) => i.mendsAt))) : null;
            const who = r.source === 'policy' ? 'Your policy rested you' : r.heal ? 'You kept to a bed' : 'You slept';
            return {
                title: 'Rested',
                kind: `${p.name} · ${r.source === 'policy' ? 'your standing policy' : r.heal ? 'rest to heal' : 'rest'} · ${fmt.clock(r.from)} to ${fmt.clock(r.from + r.minutes)}`,
                heading: `${who}.`,
                plate: ui.plate({ place: r.where, scene: 'room', title: p.name, caption: r.standing ? r.standing.said : `${fmt.span(r.minutes)} at the inn.`, ph: 170, phc: 150, key: 'rested' }),
                footL: ui.gauges([
                    { label: 'Health', value: r.hp[1], max: r.hpMax, kind: 'hp', prev: share(r.hp[0], r.hpMax), gain: r.hp[1] > r.hp[0] ? { text: `+${r.hp[1] - r.hp[0]}`, tone: '' } : undefined, tip: `Health\n${r.hp[1]} / ${r.hpMax}` },
                    { label: 'Fatigue', value: r.fatigue[1], max: 1000, kind: 'fatigue', share: share(r.fatigue[1], 1000), tip: `Fatigue\n${r.fatigue[1]} / 1,000`, gain: r.fatigue[1] < r.fatigue[0] ? { text: `−${r.fatigue[0] - r.fatigue[1]}`, tone: 'fat' } : undefined },
                    { label: 'Stress', value: s.stress, max: 100, kind: 'stress', tip: `Stress\n${s.stress} / 100` }], { title: `Body · level ${s.level}`, key: 'foot-l' }),
                main: html`${ui.story(hurt ? `You are whole again but for what is mending: it mends by day ${mend}.` : 'You are whole and fresh: the day is ahead of you.', { key: 'story' })}
                    <dl class="facts3 sfacts" data-key="facts"><div><dt>Time</dt><dd>${fmt.span(r.minutes)}</dd></div><div><dt>Health</dt><dd>${r.hp[0]} → ${r.hp[1]}</dd></div><div><dt>Fatigue</dt><dd>${r.fatigue[0]} → ${r.fatigue[1]}</dd></div><div class="wide"><dt>Col</dt><dd class="${r.fee ? 'col' : ''}">${r.fee ? `−${r.fee}` : 'free'}</dd></div></dl>
                    ${hurt ? ui.sect('Still mending', html`<div class="prs">${[...new Map(s.injuries.map((i) => [i.part, i])).values()].map((i) => html`<div class="pr" data-key="mend-${i.part}">${i.part.replace(/-/g, ' ')}<span class="muted">by day ${fmt.day(i.mendsAt)}</span></div>`)}</div>`, { key: 'mending' }) : ''}
                    <div class="sect" style="margin-top:18px" data-key="next">
                        ${hurt ? ui.line('body', 'Rest to heal.', null, { act: 'rest', args: { hours: 6, heal: true }, first: true, big2: true, cls: 'big2', ic: 'var(--accent)', ico: '56px', key: 'again', sub: 'wounds mend four times as fast' }) : ''}
                        ${ui.line('here', 'Back to the place.', null, { hash: '#/here', first: !hurt, cls: 'big2', ic: 'var(--c-place)', ico: '56px', key: 'back' })}
                        ${!hurt && !D().hunts[r.where] ? ui.line('travel', 'Choose a way.', null, { hash: '#/travel', cls: 'big2', ic: 'var(--c-place)', ico: '56px', key: 'way' }) : ''}</div>`,
            };
        }
        const wounds = partsOf(r.wounds);
        const won = r.outcome === 'won';
        const foe = r.foe && D().foes[r.foe];
        const headline = won ? 'One fight, won.' : r.outcome === 'left' ? 'You left the fight.' : 'An hour, nothing met.';
        const named = foe ? foe.name.toLowerCase() : 'creature';
        const sentence = won ? `The ${named} fell, and ${wounds.length ? `you are hurt: ${wounds.slice(0, 2).join(', ')}${wounds.length > 2 ? ` and ${wounds.length - 2} more` : ''}; it mends by day ${fmt.day(r.mends)}.` : 'you are unhurt.'}`
            : r.outcome === 'left' ? `You left the fight with the ${named}${wounds.length ? `, hurt in the ${wounds.slice(0, 2).join(' and ')}` : ''}.` : 'Nothing came of the hour.';
        const taken = plates(r);
        const walk = back ? ui.line('travel', `Walk back to ${D().names[back.to] || p.name}, ${fmt.span(back.minutes)}.`, null, { act: 'travel', args: { to: back.to }, cls: 'big2', ic: 'var(--c-place)', ico: '56px', key: 'walk', first: wounds.length > 0 }) : '';
        const again = ui.line(foe && foe.icon && s.met.includes(r.foe) ? ui.icon(foe.icon) : 'hunt', 'Hunt again.', [{ text: `that hour cost ${r.fatigue[1] - r.fatigue[0]} fatigue`, tone: 'fat' }], { act: 'hunt', args: { hours: 1 }, cls: 'big2', first: !wounds.length, ic: 'var(--c-creature)', ico: '56px', key: 'again', sub: `another hour on ${p.name}` });
        const xpPrev = r.levelUp ? 0 : share(r.xpNow - r.xp, r.xpNext);
        return {
            title: headline.replace(/\.$/, ''),
            kind: `${p.name} · hunt · ${fmt.clock(r.from)} to ${fmt.clock(r.from + r.minutes)}${r.habit ? ' · your habit fought' : ''}`,
            heading: headline,
            tone: wounds.length ? 'battle' : 'place',
            plate: ui.plate({ place: r.where, ph: 170, phc: 150 }),
            left: html`<section class="diary gives" data-key="gives"><div class="lh"><span class="sc">${p.name} gives</span></div>
                    ${taken.length ? ui.pager(taken, { key: 'gives', noun: 'things', title: `What ${p.name} gave`, bodyCls: 'carry3', render: plate }) : html`<p class="unheard">No loot.</p>`}</section>${ui.diary(s)}`,
            footL: ui.gauges([
                { label: 'Health', value: r.hp[1], max: r.hpMax, kind: 'hp', prev: r.hp[0] !== r.hp[1] ? share(r.hp[0], r.hpMax) : undefined, gain: r.hp[1] !== r.hp[0] ? { text: `${r.hp[1] > r.hp[0] ? '+' : '−'}${Math.abs(r.hp[1] - r.hp[0])}`, tone: r.hp[1] < r.hp[0] ? 'fat' : '' } : undefined, tip: `Health\n${r.hp[1]} / ${r.hpMax}` },
                { label: 'Fatigue', value: r.fatigue[1], max: 1000, kind: 'fatigue', share: share(r.fatigue[1], 1000), prev: share(r.fatigue[0], 1000), gain: { text: `+${r.fatigue[1] - r.fatigue[0]}`, tone: 'fat' }, tip: `Fatigue\n${r.fatigue[1]} / 1,000` },
                { label: 'Stress', value: s.stress, max: 100, kind: 'stress', tip: `Stress\n${s.stress} / 100` }], { title: `Body · level ${r.level}`, key: 'foot-l' }),
            footR: ui.gauges([
                { label: 'Experience', value: r.xpNow, max: r.xpNext, kind: 'xp', share: share(r.xpNow, r.xpNext), prev: xpPrev, gain: { text: `+${fmt.n(r.xp)}`, tone: 'xp' }, tip: `Experience\n${fmt.n(r.xpNow)} XP · ${G.xpToText(s)}` },
                { label: 'Blade', value: r.wear[1], max: 100, kind: 'blade', tip: `Blade\nDurability ${r.wear[1]} / 100`, gain: r.wear[1] < r.wear[0] ? { text: `−${r.wear[0] - r.wear[1]}`, tone: 'fat' } : undefined },
                { label: 'Purse', purse: s.col, unit: 'col', tip: 'Your purse', gain: r.col ? { text: `+${r.col}`, tone: 'col' } : undefined }], { title: 'Experience, blade, purse', key: 'foot-r' }),
            main: html`${ui.story(sentence, { key: 'story' })}
                <div class="medals" data-key="medals"><div class="medal xp"><b>+${fmt.n(r.xp)}</b><span>XP</span></div><div class="medal col"><b>+${fmt.n(r.col)}</b><span>col</span></div>
                    <div class="medtx"><p>Fatigue ${r.fatigue[0]} → ${r.fatigue[1]}.</p>${r.dmg ? html`<p>You took ${r.dmg} damage.</p>` : ''}${r.wear[1] < r.wear[0] ? html`<p>Your blade wore from ${r.wear[0]} to ${r.wear[1]}.</p>` : ''}${r.levelUp ? html`<p>Level ${r.levelUp}. Health is full again.</p>` : ''}</div></div>
                <div class="sect" style="margin-top:20px" data-key="next">${wounds.length ? html`${walk}${again}` : html`${again}${walk}`}
                    ${fightEntry ? ui.line('journal', 'Read the fight, round by round.', null, { ref: `fight:${fightEntry.id}`, cls: 'big2', ic: 'var(--c-battle)', ico: '56px', key: 'read' }) : ''}</div>`,
        };
    };
})();

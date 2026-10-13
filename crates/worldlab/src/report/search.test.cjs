const test = require('node:test');
const assert = require('node:assert/strict');
global.MiniSearch = require('./minisearch.js');
const { createReportSearch, searchHitWhat } = require('./search.js');

const entry = (title, kind, text, tip = '') => ({
    dataset: { title, eyebrow: kind, tip },
    content: { nodeType: 11, textContent: text, firstChild: { nodeType: 3, textContent: text, nextSibling: null } },
});

test('report search finds names, prefixes, typos and the words inside a sheet', async () => {
    const search = await createReportSearch(new Map([
        ['p1', entry('Asuna', 'Player', 'Forged a bronze sword in Tolbana')],
        ['l1', entry('Tolbana', 'Place', 'Asuna forged a sword here')],
        ['k1', entry('Bronze Sword', 'Item', 'A blade')],
    ]));
    assert.equal(search.search('Asuna')[0].id, 'p1');
    assert.equal(search.search('Asu')[0].id, 'p1');
    assert.equal(search.search('Asunna')[0].id, 'p1');
    assert.deepEqual(search.search('forged bronze').map(result => result.id), ['p1']);
    assert.equal(search.search('Bronze Sword')[0].id, 'k1');
    assert.deepEqual(search.search('unmentioned'), []);
    assert.deepEqual(search.search('   '), []);
});

test('floor indexes use their own versions of shared keys', async () => {
    const earlier = await createReportSearch(new Map([['p1', entry('Asuna', 'Player', 'Lives in Tolbana')]]));
    const later = await createReportSearch(new Map([
        ['p1', entry('Asuna', 'Player', 'Reached Urbus')],
        ['m2', entry('Glass Spider', 'Monster', 'A later creature')],
    ]));
    assert.deepEqual(earlier.search('Urbus'), []);
    assert.deepEqual(earlier.search('Spider'), []);
    assert.equal(later.search('Urbus')[0].id, 'p1');
    assert.deepEqual(later.search('Tolbana'), []);
});

test('bounded results keep the same stable ties as a complete MiniSearch query', async () => {
    const entries = new Map(Array.from({ length: 35 }, (_, id) => [`p${id}`, entry('Smith', 'Player', 'Forged a sword')]));
    const search = await createReportSearch(entries);
    const results = search.search('smith');
    assert.equal(results.length, 20);
    assert.deepEqual(results.map(result => result.id), Array.from(entries.keys()).slice(0, 20));
});

test('accented names and punctuation match without fuzzy noise on short words or numbers', async () => {
    const search = await createReportSearch(new Map([
        ['p1', entry('Éowyn', 'Player', 'A café broker at level 2026')],
        ['p2', entry('Tim', 'Player', 'A runner at level 2025')],
        ['p3', entry('Tom', 'Player', 'A runner at level 2024')],
        ['p4', entry('Numbered', 'Player', 'A runner at level 20261')],
    ]));
    assert.equal(search.search('eowyn')[0].id, 'p1');
    assert.equal(search.search('cafe')[0].id, 'p1');
    assert.deepEqual(search.search('Tim').map(result => result.id), ['p2']);
    assert.deepEqual(search.search('#2026').map(result => result.id), ['p1']);
});

test('a player career in their summary outranks incidental mentions in long bodies', async () => {
    const search = await createReportSearch(new Map([
        ['p1', entry('Asuna', 'Player', 'Hunted in the forest. '.repeat(100), '#1 · Alive · level 11 · broker')],
        ['p2', entry('Kirito', 'Player', 'Met a broker. '.repeat(100), '#2 · Alive · level 10 · fighter')],
    ]));
    assert.equal(search.search('broker')[0].id, 'p1');
});

test('normalization handles dotted I, Greek and compatibility ligatures consistently', async () => {
    const search = await createReportSearch(new Map([
        ['p1', entry('İpek', 'Player', '')],
        ['p2', entry('Σωκράτης', 'Player', '')],
        ['p3', entry('ﬂeur', 'Player', '')],
    ]));
    assert.equal(search.search('ipek')[0].id, 'p1');
    assert.equal(search.search('σωκρατης')[0].id, 'p2');
    assert.equal(search.search('FLEUR')[0].id, 'p3');
});

test('large index construction yields and includes the last batch before resolving', async () => {
    const entries = new Map(Array.from({ length: 251 }, (_, id) => [`p${id}`, entry(`Person ${id}`, 'Player', `Account ${id}`)]));
    let finished = false;
    const ready = createReportSearch(entries).then(search => { finished = true; return search; });
    await Promise.resolve();
    assert.equal(finished, false);
    const search = await ready;
    assert.equal(search.search('Account 250')[0].id, 'p250');
});

test('a term folded into a sheet is found by its own entry and not by the sheet it is kept in', async () => {
    // A sheet whose body holds a disclosure for a folded term: the sheet's words are read, the term's are left to the term.
    const text = (words) => ({ nodeType: 3, textContent: words, nextSibling: null });
    const element = (localName, attributes, children) => {
        const node = { nodeType: 1, localName, getAttribute: name => attributes[name] ?? null, hasAttribute: name => name in attributes, firstChild: children[0] ?? null, nextSibling: null };
        children.forEach((child, at) => { child.nextSibling = children[at + 1] ?? null; });
        return node;
    };
    const family = {
        dataset: { title: 'Spear', eyebrow: 'Weapon family', tip: '' },
        content: element('div', {}, [text('Weapons that share techniques. '), element('div', { 'data-fold': 'move-3' }, [text('Fatal Thrust costs stamina.')])]),
    };
    const move = entry('Fatal Thrust', 'Technique', '', 'Strikes for the heart.');
    const search = await createReportSearch(new Map([['family-1', family], ['move-3', move]]));
    assert.equal(search.search('Fatal')[0].id, 'move-3');
    assert.deepEqual(search.search('stamina'), []);
    assert.deepEqual(search.search('share').map(result => result.id), ['family-1']);
});

const grouped = (title, eyebrow, kind, text) => ({ ...entry(title, eyebrow, text), dataset: { title, eyebrow, kind, tip: '' } });

test('a story and a person rank above the stub of a why that says the same name', async () => {
    const search = await createReportSearch(new Map([
        ['w1', grouped('Why Illfang', 'Why', 'why', 'Illfang')],
        ['b1', grouped('Illfang', 'Boss', 'boss', 'Floor boss')],
        ['c1', grouped('The fall of the lord Illfang', 'Chapter', 'record', 'Illfang fell')],
        ['p2', grouped('Illfang Watcher', 'Player', 'player', 'Illfang')],
    ]));
    const order = search.search('Illfang').map(result => result.id);
    assert.ok(order.indexOf('c1') < order.indexOf('w1'), `a chapter above a why: ${order}`);
    assert.ok(order.indexOf('p2') < order.indexOf('w1'), `a person above a why: ${order}`);
    assert.equal(order[order.length - 1], 'w1');
});

test('results can be narrowed to one group, and the counts say what each group holds', async () => {
    const search = await createReportSearch(new Map([
        ['w1', grouped('Why Tolbana', 'Why', 'why', 'Tolbana')],
        ['l1', grouped('Tolbana', 'Place', 'location', 'A town')],
        ['p1', grouped('Tolbana Smith', 'Player', 'player', 'A smith')],
        ['p2', grouped('Tolbana Mason', 'Player', 'player', 'A mason')],
    ]));
    assert.deepEqual(Array.from(search.counts('Tolbana')).sort(), [['person', 2], ['place', 1], ['reason', 1]]);
    assert.deepEqual(search.search('Tolbana', 'person').map(result => result.id).sort(), ['p1', 'p2']);
    assert.deepEqual(search.search('Tolbana', 'reason').map(result => result.id), ['w1']);
    assert.deepEqual(search.search('Tolbana', 'story'), []);
});

test('a hit says its kind and one figure, never the sentence a tooltip tells', () => {
    // A weapon is chosen for its attack, not the durability that comes first in its tooltip.
    assert.equal(searchHitWhat('Rare weapon', 'Durability 192 · Attack 54 · +4 per upgrade · Buy 384 · sell 128 col'), 'Rare weapon · Attack 54');
    assert.equal(searchHitWhat('Common armor', 'Durability 90 / 90\nDefense 12\nBuy 40 · sell 10 col'), 'Common armor · Defense 12');
    assert.equal(searchHitWhat('Uncommon book', 'Buy 180 · sell 45 col'), 'Uncommon book · Buy 180');
    // A person is told by their eyebrow's kind alone, so the rank in it is not said twice.
    assert.equal(searchHitWhat('Player · #1 of 100 in fighting', '#1 in fighting · level 7 · frontliner'), 'Player · #1 in fighting');
    // A sentence, or a tooltip with no figure, leaves the kind alone.
    assert.equal(searchHitWhat('Rare book', 'Given to Haruto Yamazaki for a quest on day 5, now Haruto Yamazaki’s'), 'Rare book');
    assert.equal(searchHitWhat('Chapter', ''), 'Chapter');
    assert.equal(searchHitWhat('Weapon family', undefined), 'Weapon family');
});

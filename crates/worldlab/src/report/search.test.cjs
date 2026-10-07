const test = require('node:test');
const assert = require('node:assert/strict');
global.MiniSearch = require('./minisearch.js');
const { createReportSearch } = require('./search.js');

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

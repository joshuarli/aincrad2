const test = require('node:test');
const assert = require('node:assert/strict');
const { deferredReferenceHtml } = require('./deferred-ref.js');

test('deferred player references rebuild the single-tab rank attributes in their original order', () => {
    assert.equal(
        deferredReferenceHtml('p3', 'A & <B>', { standing: { tier: '2', rank: '3', medal: 'bronze' } }),
        '<a class="ref" data-ref="p3" data-kind="player" data-tier="2" data-rank="3" data-medal="bronze">A &amp; &lt;B&gt;</a>',
    );
});

test('deferred player references leave standings to the active tab when tabs are shared', () => {
    assert.equal(
        deferredReferenceHtml('p3', 'A', { standing: { tier: '2', rank: '3', medal: 'bronze' }, shared: true }),
        '<a class="ref" data-ref="p3" data-kind="player">A</a>',
    );
});

test('deferred monsters, bosses and equipment recover the same link attributes as the sheet library', () => {
    assert.equal(deferredReferenceHtml('m9', 'Hill Wolf'), '<a class="ref" data-ref="m9" data-kind="monster">Hill Wolf</a>');
    assert.equal(deferredReferenceHtml('b0', 'The First Boss'), '<a class="ref" data-ref="b0" data-kind="boss">The First Boss</a>');
    assert.equal(deferredReferenceHtml('g12', 'Iron Sword', { rarity: 'rare' }), '<a class="ref" data-ref="g12" data-kind="item" data-rarity="rare">Iron Sword</a>');
    assert.equal(deferredReferenceHtml('k12', 'Iron Sword', { rarity: 'rare' }), '<a class="ref" data-ref="k12" data-kind="item" data-rarity="rare">Iron Sword</a>');
});

test('deferred rule references recover their technique and status attributes', () => {
    assert.equal(deferredReferenceHtml('move-12', 'A cut', { termStanding: 'middle' }), '<a data-term="move-12" data-standing="middle">A cut</a>');
    assert.equal(deferredReferenceHtml('status-3', 'Staggered', { termStatus: 'staggered' }), '<a data-term="status-3" data-status="staggered">Staggered</a>');
});

test('unknown deferred reference kinds fail loudly', () => {
    assert.throws(() => deferredReferenceHtml('z1', 'Unknown'), /unknown deferred reference/);
    assert.throws(() => deferredReferenceHtml('unknown-1', 'Unknown'), /unknown deferred reference/);
    assert.throws(() => deferredReferenceHtml('g12', 'Iron Sword'), /item reference g12 has no rarity/);
});

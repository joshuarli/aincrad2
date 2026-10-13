const test = require('node:test');
const assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');

const report = process.env.A2_SEARCH_REPORT;
if (!report) throw new Error('A2_SEARCH_REPORT must name an exported HTML history');

// The page lays out for 1000 px and wider and shows only a notice below that.
async function inReport(run, viewport = { width: 1440, height: 900 }, hash = '') {
    // A2_CHROME names a Chrome or Chromium executable when Playwright has no browser of its own.
    const browser = await chromium.launch({ headless: true, executablePath: process.env.A2_CHROME || undefined });
    try {
        const page = await browser.newPage({ viewport });
        const errors = [];
        page.on('pageerror', error => errors.push(error.message));
        // An entry that differs between floors is stored once for each: the one a test means is the shown floor's.
        await page.addInitScript(() => {
            window.servingShownTab = key => {
                const shown = Array.from(document.querySelectorAll('.floor-pager [data-floor]')).find(link => link.hasAttribute('data-home')).dataset.floor;
                return Array.from(document.querySelectorAll(`template[data-sheet="${key}"]`)).find(entry => !entry.dataset.floors || entry.dataset.floors.split(' ').includes(shown));
            };
        });
        // The title of the first story the shown floor's guide holds only as an address of its own (a chapter, with no listing).
        // Story titles are written from the run, so a test names one by looking it up.
        await page.addInitScript(() => {
            window.shownChapterTitle = () => {
                const shown = Array.from(document.querySelectorAll('.floor-pager [data-floor]')).find(link => link.hasAttribute('data-home')).dataset.floor;
                return document.querySelector(`.world-sidebar [data-floor-panel="${shown}"] .chapter-nav ul[hidden] a[data-chapter]`).textContent.trim();
            };
        });
        await page.goto(pathToFileURL(report).href + hash);
        await run(page);
        assert.deepEqual(errors, []);
    } finally {
        await browser.close();
    }
}

test('search stays still from no results to many', () => inReport(async page => {
    await page.locator('[data-shortcut="search"]').click();
    await page.locator('#search-query').fill('xyzzyunmentioned');
    await page.waitForFunction(() => document.getElementById('search-status').textContent === 'No matching entries.');
    // The dialog fades and settles in on opening; a box read mid-animation is a few hundredths of a pixel off its resting one.
    await page.evaluate(() => Promise.all(document.getAnimations().map(animation => animation.finished)));
    const before = await page.locator('#report-search').boundingBox();
    const inputBefore = await page.locator('#search-query').boundingBox();
    await page.locator('#search-query').fill('sword');
    await page.locator('#search-results a').first().waitFor();
    assert.deepEqual(await page.locator('#report-search').boundingBox(), before);
    assert.deepEqual(await page.locator('#search-query').boundingBox(), inputBefore);
    assert.ok(await page.locator('#search-results').evaluate(list => list.scrollHeight > list.clientHeight));
}));

test('/ opens search, typing stays literal, and x closes only the top dialog', () => inReport(async page => {
    await page.keyboard.press('/');
    assert.equal(await page.locator('#search-layer').isVisible(), true);
    await page.locator('#search-query').fill('');
    await page.keyboard.type('/x');
    assert.equal(await page.locator('#search-query').inputValue(), '/x');
    assert.equal(await page.locator('#search-layer').isVisible(), true);
    // The standings live in the floor guide, which is in the page's library until it is opened.
    const player = await page.evaluate(() => { const link = servingShownTab('directory-floor').content.querySelector('.directory-player [data-ref]'); return { name: link.textContent, key: link.dataset.ref }; });
    const name = player.name;
    await page.locator('#search-query').fill(name);
    await page.locator('#search-results a').first().waitFor();
    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('x');
    await page.locator('#search-layer').waitFor({ state: 'hidden' });
    await page.keyboard.press('/');
    await page.locator('#search-results a').first().waitFor();
    const result = page.locator(`#search-results a[data-search-key="${player.key}"]`);
    await result.waitFor();
    const key = await result.getAttribute('data-search-key');
    const tip = await page.evaluate(entry => servingShownTab(entry).dataset.tip, key);
    // The living are told by how far they came; the dead by how they ended.
    assert.match(tip, /^#1 in fighting · level \d+ · /);
    // A hit says its kind and one figure of it, not the tooltip.
    assert.equal(await result.locator('.search-what').textContent(), 'Player · #1 in fighting');
    await result.click();
    await page.locator('.modal:not(.search-dialog)').waitFor();
    assert.equal(await page.locator('#search-layer').isVisible(), true);
    assert.equal(await page.locator('#search-layer').evaluate(layer => layer.inert), true);
    assert.equal(await page.locator('#search-query').inputValue(), name);
    await page.keyboard.press('x');
    // A closing sheet stays in the page until its exit animation ends.
    await page.locator('.modal:not(.search-dialog)').waitFor({ state: 'detached' });
    assert.equal(await page.locator('#search-layer').evaluate(layer => layer.inert), false);
    assert.equal(await page.locator('#search-query').inputValue(), name);
    await page.keyboard.press('Escape');
    await page.locator('#search-layer').waitFor({ state: 'hidden' });
    // The search dialog is itself a `.modal`, kept hidden in the page; no other dialog may remain.
    assert.equal(await page.locator('.modal:not(.search-dialog)').count(), 0);
}));

test('indexing preserves table and paragraph boundaries, inline words and nested template prose', () => inReport(async page => {
    await page.addScriptTag({ content: readFileSync(join(__dirname, 'minisearch.js'), 'utf8') });
    await page.addScriptTag({ content: readFileSync(join(__dirname, 'search.js'), 'utf8') });
    const found = await page.evaluate(async () => {
        const entry = document.createElement('template');
        entry.dataset.title = 'Fixture';
        entry.dataset.eyebrow = 'Item';
        entry.dataset.tip = '';
        entry.innerHTML = '<p>black<strong>smith</strong></p><dl><dt>Damage</dt><dd>6 pierce</dd><dt>Covers</dt><dd>vital parts</dd></dl><p>forged</p><p>bronze</p><template><p>hidden telling</p></template><span aria-hidden="true">decoration</span>';
        const search = await createReportSearch(new Map([['fixture', entry]]));
        return Object.fromEntries(['damage 6', 'covers vital', 'forged bronze', 'blacksmith', 'hidden telling', 'decoration'].map(query => [query, search.search(query).map(result => result.id)]));
    });
    for (const query of ['damage 6', 'covers vital', 'forged bronze', 'blacksmith', 'hidden telling']) assert.deepEqual(found[query], ['fixture'], query);
    assert.deepEqual(found.decoration, []);
}));

test('a chapter title opens its prose above the preserved search', () => inReport(async page => {
    await page.keyboard.press('/');
    const title = await page.evaluate(() => shownChapterTitle());
    await page.locator('#search-query').fill(title);
    const result = page.locator('#search-results a').filter({ has: page.locator('strong', { hasText: new RegExp(`^${title.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}$`) }) }).first();
    await result.waitFor({ timeout: 5000 });
    await result.click();
    const sheet = page.locator('.modal:not(.search-dialog)');
    assert.equal(await sheet.locator('.modal-title h2').textContent(), title);
    assert.ok((await sheet.locator('.modal-body').textContent()).length > 50);
    assert.equal(await page.locator('#search-layer').evaluate(layer => layer.inert), true);
    await page.keyboard.press('Escape');
    assert.equal(await page.locator('#search-query').inputValue(), title);
}));

test('all named overview panels, including the timeline, are searchable', () => inReport(async page => {
    await page.keyboard.press('/');
    await page.locator('#search-query').fill('Timeline');
    const result = page.locator('#search-results a').filter({ has: page.locator('strong', { hasText: /^Timeline$/ }) });
    await result.waitFor({ timeout: 5000 });
    await result.click();
    const sheet = page.locator('.modal:not(.search-dialog)');
    assert.equal(await sheet.locator('.modal-title h2').textContent(), 'Timeline');
    assert.ok(await sheet.locator('.modal-body svg').count() > 0);
}));

test('typing while search prepares shows the latest query', () => inReport(async page => {
    await page.keyboard.press('/');
    const title = await page.evaluate(() => shownChapterTitle());
    await page.evaluate(title => {
        const input = document.getElementById('search-query');
        for (const query of ['broker', 'damage 6', title]) {
            input.value = query;
            input.dispatchEvent(new Event('input', { bubbles: true }));
        }
    }, title);
    await page.waitForFunction(title => document.querySelector('#search-results strong')?.textContent === title, title);
    assert.equal(await page.locator('#search-query').inputValue(), title);
}));

test('the browser can paint while a large index is being constructed', () => inReport(async page => {
    await page.addScriptTag({ content: readFileSync(join(__dirname, 'minisearch.js'), 'utf8') });
    await page.addScriptTag({ content: readFileSync(join(__dirname, 'search.js'), 'utf8') });
    const observed = await page.evaluate(async () => {
        const entries = new Map();
        for (let id = 0; id < 1000; id++) {
            const entry = document.createElement('template');
            entry.dataset.title = `Person ${id}`;
            entry.dataset.eyebrow = 'Player';
            entry.dataset.tip = 'Alive';
            entry.innerHTML = `<p>${'Forged a bronze sword and hunted in the forest. '.repeat(100)}</p>`;
            entries.set(`p${id}`, entry);
        }
        let paints = 0;
        let frame;
        function painted() { paints++; frame = requestAnimationFrame(painted); }
        frame = requestAnimationFrame(painted);
        const search = await createReportSearch(entries);
        cancelAnimationFrame(frame);
        return { paints, last: search.search('Person 999')[0].id };
    });
    assert.ok(observed.paints > 0, 'index construction must let animation frames run');
    assert.equal(observed.last, 'p999');
}));

// A sheet may serve only the tabs that mention it. Its address in a tab that does not hold it must still open it, in a tab that does.
test('a sheet that only some tabs hold opens from its address in a tab that lacks it', () => inReport(async page => {
    const target = await page.evaluate(() => {
        const tabs = Array.from(document.querySelectorAll('.floor-pager [data-floor]'), link => link.dataset.floor);
        for (const entry of document.querySelectorAll('template[data-sheet][data-floors]')) {
            // A view such as a floor's guide has an entry of its own for each tab, so it never lacks one.
            if (document.querySelectorAll(`template[data-sheet="${entry.dataset.sheet}"]`).length > 1) continue;
            const held = entry.dataset.floors.split(' ');
            const lacking = tabs.find(tab => !held.includes(tab));
            if (lacking) return { key: entry.dataset.sheet, lacking, held, title: entry.dataset.title };
        }
        return null;
    });
    assert.ok(target, 'the page has a sheet that not every tab holds');
    await page.evaluate(address => { location.hash = address; }, `${target.lacking}/${target.key}`);
    await page.locator(`.modal[data-key="${target.key}"]`).waitFor({ timeout: 5000 });
    assert.equal(await page.locator(`.modal[data-key="${target.key}"] .modal-title h2`).textContent(), target.title);
    const shown = await page.evaluate(() => document.querySelector('.floor-pager [aria-current]').dataset.floor);
    assert.ok(target.held.includes(shown), 'the tab shown is one that holds the sheet');
}));

// An address that is not valid percent-encoding names nothing. It must not stop the page from starting, which would leave
// every click and key it held while starting unanswered.
for (const hash of ['#50%', '#%E0%A4%A']) {
    test(`a malformed address ${hash} opens the page with working search`, () => inReport(async page => {
        await page.keyboard.press('/');
        assert.equal(await page.locator('#search-layer').isVisible(), true);
        await page.locator('#search-query').fill('Timeline');
        await page.locator('#search-results a').first().waitFor({ timeout: 5000 });
    }, undefined, hash));
}

// The guide's reading lists are stories to a reader, so a search filtered to stories finds them.
test('a destination from the reading list is filed under stories', () => inReport(async page => {
    await page.keyboard.press('/');
    await page.locator('#search-query').fill('Timeline');
    await page.locator('#search-results a').first().waitFor({ timeout: 5000 });
    await page.locator('.search-kind', { hasText: /^Stories/ }).click();
    await page.locator('#search-results a').filter({ has: page.locator('strong', { hasText: /^Timeline$/ }) }).waitFor({ timeout: 5000 });
}));

// A hit is one line: its picture and name, and at the right its kind and one figure. The sentence a tooltip tells is not here.
test('every hit is one line and the kinds are tags with their counts', () => inReport(async page => {
    await page.keyboard.press('/');
    await page.locator('#search-query').fill('sword');
    await page.locator('#search-results a').first().waitFor({ timeout: 5000 });
    const hits = await page.locator('#search-results a').evaluateAll(links => links.map(link => ({ height: link.getBoundingClientRect().height, what: link.querySelector('.search-what')?.textContent ?? null, extra: link.querySelectorAll('small, .search-result-tip').length })));
    assert.ok(hits.length > 1);
    for (const hit of hits) {
        // One line of 15 px text with 8 px above and below.
        assert.ok(hit.height < 48, `a hit is one line, not ${hit.height} px`);
        assert.ok(hit.what && hit.what.length <= 60, `a hit's kind and figure are short: ${hit.what}`);
        assert.equal(hit.extra, 0);
    }
    assert.match(await page.locator('#search-status').textContent(), /^(Top \d+ results of \d+|\d+ results)$/);
    // The first tag is All, and each carries how many it holds.
    const tags = await page.locator('#search-kinds .tag').allTextContents();
    assert.ok(tags.length > 1 && tags.every(tag => /^[A-Za-z ]+ \d+$/.test(tag)), tags.join(', '));
    assert.match(tags[0], /^All \d+$/);
}));

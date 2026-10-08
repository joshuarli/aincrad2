const test = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const { chromium } = require('playwright');

const report = process.env.A2_SEARCH_REPORT;
if (!report) throw new Error('A2_SEARCH_REPORT must name an exported HTML history');
const root = join(__dirname, '../src/report');
const scripts = ['minisearch.js', 'search.js', 'deferred-ref.js', 'packing.js', 'app.js'].map(name => readFileSync(join(root, name), 'utf8')).join('');
const original = readFileSync(report, 'utf8');
const start = original.indexOf('<script type="module">');
const end = original.indexOf('</script>', start);
assert.ok(start >= 0 && end > start, 'the fixture has the report module');
assert.ok(original.includes('data-report-packed="0"'), 'the fixture has compressed template regions');
const source = original.slice(0, start) + `<script type="module">${scripts}</script>` + original.slice(end + 9);

async function whilePacking(run) {
    const browser = await chromium.launch({ headless: true });
    try {
        const page = await browser.newPage();
        const errors = [];
        page.on('pageerror', error => errors.push(error.message));
        await page.route('**/*', route => route.request().url() === 'https://report.invalid/' ? route.fulfill({ body: source, contentType: 'text/html' }) : route.abort());
        await page.addInitScript(() => {
            const read = Response.prototype.arrayBuffer;
            let release;
            const gate = new Promise(resolve => { release = resolve; });
            window.releasePackedReport = () => release();
            window.packedReportWaiting = false;
            Response.prototype.arrayBuffer = function (...args) {
                window.packedReportWaiting = true;
                return gate.then(() => read.apply(this, args));
            };
        });
        await page.goto('https://report.invalid/');
        await page.waitForFunction(() => window.packedReportWaiting);
        assert.equal(await page.locator('#search-layer').isVisible(), false);
        await run(page);
        assert.deepEqual(errors, []);
    } finally {
        await browser.close();
    }
}

test('a slash issued while gzip decoding waits opens search after initialization', () => whilePacking(async page => {
    await page.keyboard.press('/');
    await page.evaluate(() => releasePackedReport());
    await page.locator('#search-layer').waitFor({ state: 'visible', timeout: 10000 });
    assert.equal(await page.locator('#search-query').evaluate(input => input === document.activeElement), true);
}));

test('an initial search-button click is preserved while gzip decoding waits', () => whilePacking(async page => {
    await page.locator('[data-shortcut="search"]').click();
    await page.evaluate(() => releasePackedReport());
    await page.locator('#search-layer').waitFor({ state: 'visible', timeout: 10000 });
}));

test('an initial mention click still opens its entry after gzip decoding', () => whilePacking(async page => {
    const mention = page.locator('#page [data-ref], #page [data-term]').filter({ visible: true }).first();
    const key = await mention.evaluate(link => link.dataset.ref ?? link.dataset.term);
    await mention.click();
    await page.evaluate(() => releasePackedReport());
    await page.locator(`.modal[data-key="${key}"]`).waitFor({ state: 'visible', timeout: 10000 });
}));

test('queued shortcuts retain their order while editing and native links stay ordinary', () => whilePacking(async page => {
    await page.keyboard.press('/');
    await page.keyboard.press('Escape');
    await page.evaluate(() => {
        const input = document.createElement('input');
        input.id = 'ordinary-input';
        document.body.prepend(input);
        input.focus();
    });
    await page.keyboard.type('/x');
    assert.equal(await page.locator('#ordinary-input').inputValue(), '/x');
    await page.evaluate(() => {
        const link = document.createElement('a');
        link.id = 'ordinary-link';
        link.href = '#ordinary-target';
        link.textContent = 'Native link';
        const target = document.createElement('span');
        target.id = 'ordinary-target';
        document.body.prepend(link, target);
    });
    await page.locator('#ordinary-link').click();
    assert.ok(page.url().endsWith('#ordinary-target'));
    await page.evaluate(() => releasePackedReport());
    await page.waitForFunction(() => !document.querySelector('script[data-report-packed]') && document.querySelector('.chapter-nav a[data-chapter][aria-current]'));
    assert.equal(await page.locator('#search-layer').isVisible(), false);
    assert.equal(await page.locator('#ordinary-input').inputValue(), '/x');
}));

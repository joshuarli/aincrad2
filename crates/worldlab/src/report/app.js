// Gzip decoding can outlast page loading. Keep report commands issued during that
// pause, then replay them with fresh events after their controls and handlers exist.
function holdStartupCommands() {
    const queued = [];
    function hold(event) {
        if (event.defaultPrevented) return;
        let target = event.target;
        if (event.type === 'keydown') {
            if (event.isComposing) return;
            const typing = target.closest?.('input, textarea, select, [contenteditable]:not([contenteditable="false"])');
            const unmodified = !event.metaKey && !event.ctrlKey && !event.altKey;
            const opens = unmodified && !typing && (event.key === '/' || event.key.toLowerCase() === 'w');
            const closes = queued.length > 0 && (event.key === 'Escape' || (unmodified && !typing && event.key.toLowerCase() === 'x'));
            if (!opens && !closes) return;
        } else {
            if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
            target = target.closest?.('[data-shortcut], [data-ref], [data-term]');
            if (!target) return;
        }
        const replay = event.type === 'keydown' ? new KeyboardEvent(event.type, event) : new MouseEvent(event.type, event);
        queued.push({ target, event: replay });
        event.preventDefault();
        event.stopPropagation();
    }
    document.addEventListener('keydown', hold, true);
    document.addEventListener('click', hold, true);
    return () => {
        document.removeEventListener('keydown', hold, true);
        document.removeEventListener('click', hold, true);
        for (const intent of queued) intent.target.dispatchEvent(intent.event);
        queued.length = 0;
    };
}
const replayStartupCommands = holdStartupCommands();
// A startup that throws (it is reported to the console as any uncaught error is) must not leave the page holding every
// click and key for ever: the held commands are released as the error arrives.
window.addEventListener('error', replayStartupCommands, { once: true });

// Expand shared report fragments, then add the explanations, sheets and tabs.
// The report and this code are self-contained; nothing fetches or computes history.
function expandFragments() {
    const bank = document.getElementById('report-fragments');
    if (!bank) return;
    const fragments = Array.from(bank.content.children);
    function expand(root) {
        const walker = document.createTreeWalker(root, NodeFilter.SHOW_COMMENT);
        const markers = [];
        while (walker.nextNode()) if (/^f[0-9a-z]+$/.test(walker.currentNode.data)) markers.push(walker.currentNode);
        for (const marker of markers) {
            const fragment = fragments[parseInt(marker.data.slice(1), 36)];
            if (!fragment) throw new Error(`unknown report fragment ${marker.data}`);
            // A fragment is parsed as HTML, so the page never stands one inside a drawing.
            marker.replaceWith(fragment.content.cloneNode(true));
        }
        restoreAnchors(root);
        for (const template of root.querySelectorAll('template')) expand(template.content);
    }
    // An anchor that names only its key gets the class and kind the key's first letter implies.
    const kinds = JSON.parse(document.getElementById('page').dataset.anchorKinds);
    function restoreAnchors(root) {
        for (const anchor of root.querySelectorAll('a[data-ref]:not([data-kind])')) {
            const [className, kind] = kinds[anchor.dataset.ref[0]];
            anchor.className = className;
            anchor.dataset.kind = kind;
        }
    }
    expand(document);
    bank.remove();
}
expandFragments();

const page = document.getElementById('page');
// The pager lists the world first and then each floor.
const tabLinks = Array.from(document.querySelectorAll('.floor-pager [data-floor]'));
const tabs = tabLinks.map(link => link.dataset.floor);
// The world's tab stands at the end of the run. A bare name in the address means it.
const lastTab = tabLinks.find(link => link.hasAttribute('data-last')).dataset.floor;
// The page opens on the floor the run is on; the world is one tab away.
const homeTab = tabLinks.find(link => link.hasAttribute('data-home')).dataset.floor;
// An entry that reads the same in several tabs is stored once: a template
// serves every tab unless it names the ones it serves.
const libraries = new Map(tabs.map(tab => [tab, new Map()]));
for (const template of document.querySelectorAll('template[data-sheet]')) {
    for (const tab of template.dataset.floors?.split(' ') ?? tabs) libraries.get(tab).set(template.dataset.sheet, template);
}
// An entry that opens nothing (a name and its tooltip, or the sheet its words are kept in) is stored as a bare
// element and is not counted among the sheets; the page treats it as a template with no content.
for (const name of document.querySelectorAll('#report-names > [data-sheet]')) {
    const template = document.createElement('template');
    Object.assign(template.dataset, name.dataset);
    for (const tab of template.dataset.floors?.split(' ') ?? tabs) libraries.get(tab).set(template.dataset.sheet, template);
}
// Chapters and overview panels have prose of their own. Give search a sheet for
// each, while their original page anchors continue to scroll to the reading column.
for (const tab of tabs) {
    for (const link of document.querySelectorAll(`.world-sidebar [data-floor-panel="${CSS.escape(tab)}"] .chapter-nav a[data-chapter]`)) {
        const section = document.getElementById(link.dataset.chapter);
        if (!section) throw new Error(`report section ${link.dataset.chapter} has no content`);
        const anchor = tab === lastTab ? section.id : section.id.slice(tab.length + 1);
        const key = `section-${anchor}`;
        if (libraries.get(tab).has(key)) throw new Error(`duplicate report section ${key}`);
        const template = document.createElement('template');
        template.dataset.sheet = key;
        template.dataset.title = link.textContent;
        // What the destination is comes from the part of the guide that lists it; a story with an address of its own and
        // no listing is a chapter.
        const group = link.closest('ul')?.previousElementSibling;
        template.dataset.eyebrow = group?.classList.contains('group') ? group.textContent : 'Chapter';
        template.dataset.kind = 'record';
        const introduction = section.querySelector(':scope > p');
        template.dataset.tip = introduction ? reportSearchText(introduction) : section.getAttribute('aria-label') ?? '';
        if (anchor === 'timeline' || anchor === 'places') template.dataset.size = 'wide';
        const body = section.cloneNode(true);
        body.removeAttribute('id');
        template.content.append(body);
        libraries.get(tab).set(key, template);
    }
}
// Where each player stands in a tab, read from the Floor guide's player column.
// A mention inside a shared biography does not say it because the standing changes by tab.
const standings = new Map(tabs.map(tab => {
    const directory = libraries.get(tab).get('directory-floor');
    if (!directory) throw new Error(`tab ${tab} has no floor guide`);
    return [tab, new Map(Array.from(directory.content.querySelectorAll('.directory-player [data-ref]'), link => [link.dataset.ref, link.dataset]))];
}));
let currentTab = homeTab;
let library = libraries.get(currentTab);
const modals = document.getElementById('modals');
const tips = document.getElementById('tips');

const MENTION = '[data-ref], [data-term]';
// What says something of itself in a tooltip when pointed at or focused: a dot on a course, a
// bar with figures behind it. The words are the element's own.
const REVEAL = '[data-reveal]';
const TIPPED = `${MENTION}, ${REVEAL}`;
const keyOf = mention => mention.dataset.ref ?? mention.dataset.term;
// What the address says to show `name` (an entry or a chapter) in `tab`. The
// last tab's names stand bare; an earlier tab's are under the tab's own. No address at all means the home tab.
const addressOf = (tab, name) => (tab === lastTab ? name || (homeTab === lastTab ? '' : tab) : name ? `${tab}/${name}` : tab === homeTab ? '' : tab);

// Gives the mentions under `root` what only their tab knows: an address that
// opens the entry in this tab, and for a player where they stand in it.
// The small drawing a thing or creature carries before its name, named by the entry the mention opens.
// The entry names an image by index; the table of data URIs holds each image the page uses once.
const iconTable = JSON.parse(document.getElementById('icon-table')?.textContent ?? '{}');
// A picture with a margin the table says how to cut comes as the pair of its address and the part of it that is
// drawn; the rest are the address alone.
const iconHtml = icon => {
    const held = iconTable[icon];
    const [src, view] = Array.isArray(held) ? held : [held];
    return `<img class="ic" src="${src}"${view ? ` style="object-view-box: ${view}"` : ''} alt="">`;
};
function dressMention(mention, tab) {
    const key = keyOf(mention);
    mention.setAttribute('href', `#${addressOf(tab, key)}`);
    const icon = libraries.get(tab).get(key)?.dataset.icon;
    // A sheet's own title names it and takes the sheet's picture at the head, not another before the name.
    if (icon && !mention.closest('.modal-title') && !mention.querySelector(':scope > .ic')) mention.insertAdjacentHTML('afterbegin', iconHtml(icon));
    const standing = mention.dataset.kind === 'player' ? standings.get(tab).get(key) : null;
    if (standing) for (const name of ['tier', 'rank', 'medal', 'gone']) if (standing[name]) mention.dataset[name] = standing[name];
}

// A mention said again within one card is a span that is no link but is still the person it names: it takes where
// they stand in the tab, so that a second mention of someone who fell is marked as the first is.
function dressQuiet(quiet, tab) {
    const standing = quiet.dataset.kind === 'player' ? standings.get(tab).get(quiet.dataset.of) : null;
    if (standing) for (const name of ['tier', 'rank', 'medal', 'gone']) if (standing[name]) quiet.dataset[name] = standing[name];
}

function dress(root, tab) {
    for (const mention of root.querySelectorAll(MENTION)) dressMention(mention, tab);
    for (const quiet of root.querySelectorAll('.quiet[data-of]')) dressQuiet(quiet, tab);
}

function hydrateDeferredReferences(root) {
    const markers = root.querySelectorAll('m[data-deferred-ref]');
    if (markers.length === 0) return;
    const holder = document.createElement('template');
    for (const marker of markers) {
        const key = marker.dataset.deferredRef;
        const entry = library.get(key);
        if (!entry) throw new Error(`deferred reference ${key} has no sheet`);
        const standing = key[0] === 'p' ? standings.get(currentTab).get(key) : null;
        holder.innerHTML = deferredReferenceHtml(key, marker.textContent, {
            rarity: entry.dataset.rarity,
            standing,
            shared: tabs.length > 1,
            termStanding: entry.dataset.standing,
            termStatus: entry.dataset.referenceStatus,
        });
        const mention = holder.content.firstElementChild;
        marker.replaceWith(mention);
        dressMention(mention, currentTab);
    }
}
const closeIcon = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="m3.5 3.5 9 9m0-9-9 9"/></svg>';

const searchDialog = document.getElementById('report-search');
const searchLayer = document.getElementById('search-layer');
const searchQuery = document.getElementById('search-query');
const searchResults = document.getElementById('search-results');
const searchStatus = document.getElementById('search-status');
const searchLaunch = document.querySelector('[data-shortcut="search"]');
const searchIndexes = new Map();
let searchRequest = 0;
// Which kind of entry the results are narrowed to, where one is chosen.
let searchGroup = null;
const searchKinds = document.getElementById('search-kinds');

// Prepare the selected floor before a query arrives, sharing the same promise
// with queries typed during the build.
function prepareSearch(tab) {
    if (!searchIndexes.has(tab)) searchIndexes.set(tab, createReportSearch(libraries.get(tab)));
    return searchIndexes.get(tab);
}

// Await one complete index; only the latest query can replace the results.
// A tab's library is frozen; its cached index cannot acquire words from later floors.
async function updateSearch() {
    const request = ++searchRequest;
    const tab = currentTab;
    const query = searchQuery.value.trim();
    searchResults.replaceChildren();
    if (!query) {
        searchKinds.replaceChildren();
        searchStatus.textContent = 'Type to search this floor’s history. Use ↑ and ↓ to move through results.';
        return;
    }
    searchStatus.textContent = 'Searching…';
    let backend;
    try {
        backend = await prepareSearch(tab);
    } catch (error) {
        if (request === searchRequest) searchStatus.textContent = 'Search could not be built. Reload this report to retry.';
        throw error;
    }
    if (request !== searchRequest || searchLayer.hidden || tab !== currentTab) return;
    // The kinds a query finds, each with how many, and the results of the one chosen.
    const counts = backend.counts(query);
    if (searchGroup && !counts.has(searchGroup)) searchGroup = null;
    const results = backend.search(query, searchGroup);
    searchKinds.replaceChildren(...(counts.size > 1 ? [['', 'All', Array.from(counts.values()).reduce((sum, count) => sum + count, 0)], ...searchGroups.filter(([key]) => counts.has(key)).map(([key, name]) => [key, name, counts.get(key)])] : []).map(([key, name, count]) => {
        const chip = document.createElement('button');
        chip.type = 'button';
        chip.className = 'search-kind tag';
        chip.dataset.group = key;
        chip.setAttribute('aria-pressed', String((searchGroup ?? '') === key));
        chip.textContent = `${name} ${count}`;
        return chip;
    }));
    // How many the kind chosen holds, of which the best are listed.
    const found = searchGroup ? counts.get(searchGroup) : Array.from(counts.values()).reduce((sum, count) => sum + count, 0);
    searchStatus.textContent = results.length ? (found > results.length ? `Top ${results.length} results of ${found}` : `${results.length} results`) : 'No matching entries.';
    for (const result of results) {
        const entry = libraries.get(tab).get(result.id);
        const link = document.createElement('a');
        link.href = `#${addressOf(tab, result.id)}`;
        link.dataset.searchKey = result.id;
        const what = document.createElement('span');
        what.className = 'search-what';
        what.textContent = searchHitWhat(entry.dataset.eyebrow, entry.dataset.tip);
        link.append(...searchHitName(entry, result.id, result.title, tab), what);
        const row = document.createElement('li');
        row.append(link);
        searchResults.append(row);
    }
}

// A hit is named as a mention of it is: its picture, then its name in the color of what it is (an item's rarity, a person's
// kind and tier dot, the dagger of one who fell). What is not a thing in the world (a chapter, a rule) is a bold name.
function searchHitName(entry, key, title, tab) {
    if (!EDGED_KINDS.has(entry.dataset.kind)) {
        const name = document.createElement('strong');
        name.textContent = title;
        return [name];
    }
    const name = document.createElement('span');
    name.className = 'ref';
    name.dataset.kind = entry.dataset.kind;
    if (entry.dataset.rarity) name.dataset.rarity = entry.dataset.rarity;
    const standing = entry.dataset.kind === 'player' ? standings.get(tab).get(key) : null;
    if (standing) for (const attribute of ['tier', 'gone']) if (standing[attribute]) name.dataset[attribute] = standing[attribute];
    name.textContent = title;
    const picture = document.createElement('template');
    if (entry.dataset.icon) picture.innerHTML = iconHtml(entry.dataset.icon);
    return [...picture.content.children, name];
}

function openSearch(from = document.activeElement) {
    closeTip();
    const at = stack.findIndex(open => open.layer === searchLayer);
    if (at >= 0) {
        while (stack.length > at + 1) closeTop();
        searchQuery.focus({ preventScroll: true });
        return;
    }
    // Reopening during its own close takes the layer back from that close.
    searchLayer.classList.remove('closing');
    searchLayer.inert = false;
    searchLayer.hidden = false;
    pushModal(null, searchLayer, from);
    // A tab's name and its note are separate elements, read apart so they are not run together.
    searchDialog.setAttribute('aria-label', `Search ${Array.from(tabLinks.find(link => link.dataset.floor === currentTab).children, part => part.textContent).join(' · ')}`);
    searchQuery.focus();
    searchQuery.select();
    updateSearch();
}

// The floor guide is the sheet of the directory; it is in every tab's library.
function openWorld(from = document.activeElement) {
    openModal('directory-floor', from);
}

searchLaunch.addEventListener('click', () => openSearch(searchLaunch));
document.querySelector('[data-shortcut="world"]').addEventListener('click', event => openWorld(event.currentTarget));
searchQuery.addEventListener('input', updateSearch);
searchKinds.addEventListener('click', event => {
    const chip = event.target.closest('.search-kind');
    if (!chip) return;
    searchGroup = chip.dataset.group || null;
    updateSearch();
    searchQuery.focus();
});
searchDialog.addEventListener('click', event => {
    const link = event.target.closest('[data-search-key]');
    if (link) {
        if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
        event.preventDefault();
        openModal(link.dataset.searchKey, link);
    }
});
searchDialog.addEventListener('keydown', event => {
    const links = Array.from(searchResults.querySelectorAll('a'));
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        event.preventDefault();
        const at = links.indexOf(document.activeElement);
        const next = event.key === 'ArrowDown' ? at + 1 : at < 0 ? links.length - 1 : at - 1;
        if (next < 0) searchQuery.focus();
        else links[Math.min(next, links.length - 1)]?.focus();
    } else if (event.key === 'Enter' && event.target === searchQuery) {
        event.preventDefault();
        links[0]?.click();
    }
});

// Open dialogs, bottom first. Only the topmost can be reached: everything under
// it, and the page under them all, is inert until it closes.
const stack = [];
let serial = 0;
// Set while focus is being handed back, so returning to a link does not pop its tooltip.
let handingBack = false;

function buildModal(key) {
    const entry = library.get(key);
    const layer = document.createElement('div');
    layer.className = 'modal-layer';
    const dialog = document.createElement('section');
    dialog.className = 'modal';
    dialog.setAttribute('role', 'dialog');
    dialog.setAttribute('aria-modal', 'true');
    dialog.tabIndex = -1;
    dialog.dataset.key = key;
    for (const name of ['kind', 'size', 'rank', 'medal', 'rarity', 'result', 'standing', 'valence', 'gone']) if (entry.dataset[name]) dialog.dataset[name] = entry.dataset[name];
    const titleId = `modal-title-${++serial}`;
    dialog.setAttribute('aria-labelledby', titleId);
    dialog.innerHTML = `<header class="modal-head">
        <div class="modal-title"><p class="label kind"></p><h2 id="${titleId}" class="title"></h2></div>
        <button class="icon-button modal-close" type="button" aria-label="Close" title="Close (Esc)">${closeIcon}</button>
    </header><div class="modal-body"></div>`;
    dialog.querySelector('.kind').textContent = entry.dataset.eyebrow;
    // A kind line that sorts the thing under a family (a weapon's type) names it by a link, as a title names a person.
    if (entry.dataset.eyebrowOf) {
        const [head, ...tail] = entry.dataset.eyebrow.split(' · ');
        if (tail.length) {
            const sorted = document.createElement('a');
            sorted.dataset.term = entry.dataset.eyebrowOf;
            sorted.textContent = tail.join(' · ');
            dialog.querySelector('.kind').replaceChildren(`${head} · `, sorted);
        }
    }
    dialog.querySelector('h2').textContent = entry.dataset.title;
    // A title that names a person links the name, which is then marked as every mention of them is. A title that names
    // several things (the people of a roster, who went and where) links each, in the order they stand in it.
    const named = [...(entry.dataset.titleOf ? [entry.dataset.titleOf] : []), ...(entry.dataset.titleRefs ? entry.dataset.titleRefs.split(' ') : [])];
    const title = entry.dataset.title;
    const pieces = [];
    let cursor = 0;
    for (const key of named) {
        const whose = library.get(key);
        const at = whose ? title.indexOf(whose.dataset.title, cursor) : -1;
        if (at < 0) continue;
        const name = document.createElement('a');
        name.className = 'ref';
        name.dataset.ref = key;
        name.dataset.kind = whose.dataset.kind;
        name.textContent = whose.dataset.title;
        pieces.push(title.slice(cursor, at), name);
        cursor = at + whose.dataset.title.length;
    }
    if (pieces.length) dialog.querySelector('h2').replaceChildren(...pieces, title.slice(cursor));
    dialog.querySelector('.modal-body').append(entry.content.cloneNode(true));
    // A sheet told as of the tab it is opened in needs no note of when it is told.
    for (const note of dialog.querySelectorAll('.asof[data-tab]')) if (note.dataset.tab === currentTab) note.remove();
    // An entry kept as its tooltip alone has no sheet: opened from a search, it shows the tooltip's words.
    if (entry.dataset.only === 'tip') dialog.querySelector('.modal-body').append(tipLine('lede', entry.dataset.tip));
    if (entry.dataset.icon) dialog.querySelector('.modal-head').insertAdjacentHTML('afterbegin', iconHtml(entry.dataset.icon));
    dress(dialog, currentTab);
    // A term folded into this sheet is told beside its name in the words of its tooltip.
    for (const fold of dialog.querySelectorAll('[data-fold]')) {
        const said = fold.querySelector(':scope > .lede') ? '' : library.get(fold.dataset.fold)?.dataset.tip;
        if (said) fold.querySelector(':scope > h4').append(Object.assign(document.createElement('small'), { className: 'fold-tip', textContent: said }));
    }
    updatePlayerDirectory(dialog);
    if (dialog.dataset.medal) {
        const disc = document.createElement('span');
        disc.className = 'medal-disc';
        disc.textContent = dialog.dataset.rank;
        disc.setAttribute('aria-hidden', 'true');
        dialog.querySelector('.modal-title').before(disc);
    }
    layer.append(dialog);
    return layer;
}

function updatePlayerDirectory(root) {
    const directory = root.matches?.('.player-directory') ? root : root.querySelector('.player-directory');
    if (!directory) return;
    const picked = directory.querySelector('.directory-field[aria-pressed="true"]');
    const metric = picked.dataset.metric;
    const population = Number(directory.dataset.playerCount);
    const title = picked.textContent;
    const moments = JSON.parse(directory.dataset.moments);
    directory.querySelector('.directory-field-by').textContent = `Ranked by ${picked.dataset.rankedBy}`;
    const rows = Array.from(directory.querySelectorAll('.directory-player'));
    // A row leaves out the fields it has no place in: those are unranked, with no recorded work.
    const rankOf = row => Number(row.getAttribute(`data-rank-${metric}`) ?? population + 1);
    for (const row of rows) {
        const rank = rankOf(row);
        row.querySelector('.directory-rank').textContent = rank <= population ? String(rank) : '—';
        row.dataset.position = rank <= 3 ? String(rank) : '';
        row.querySelector('.directory-score').textContent = row.getAttribute(`data-score-${metric}`) ?? 'No recorded work';
        const svg = row.querySelector('.rank-spark');
        if (!svg) continue;
        const values = JSON.parse(row.dataset.progress)[metric] ?? moments.map(() => population + 1);
        const points = values.map((value, index) => {
            const x = values.length === 1 ? 50 : 2 + Math.round(index * 96 / (values.length - 1));
            const place = Math.max(1, Math.min(population, Number(value)));
            const y = 2 + Math.round((place - 1) * 20 / Math.max(1, population - 1));
            return `${x},${y}`;
        });
        const label = `${title} rank across ${moments.join(', ')}`;
        svg.setAttribute('aria-label', label);
        svg.querySelector('title').textContent = label;
        svg.querySelector('polyline').setAttribute('points', points.join(' '));
        let end = svg.querySelector('circle');
        if (end) end.remove();
        if (points.length) {
            end = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
            const [x, y] = points.at(-1).split(',');
            end.setAttribute('cx', x);
            end.setAttribute('cy', y);
            end.setAttribute('r', '3');
            svg.append(end);
        }
    }
    rows.sort((a, b) => rankOf(a) - rankOf(b) || Number(a.dataset.playerId) - Number(b.dataset.playerId));
    directory.querySelector('.directory-player-list').append(...rows);
    const visible = rows.filter(row => !row.hidden).length;
    directory.querySelector('.directory-results').textContent = visible === rows.length ? String(rows.length) : `${visible} of ${rows.length}`;
}

// Set while the page is being made to match an address, which must not be rewritten meanwhile.
let following = false;

// The address names the tab and the topmost dialog, so a copied link opens the same sheet in the same tab.
function syncAddress() {
    if (following) return;
    const address = addressOf(currentTab, stack.findLast(open => open.key !== null)?.key ?? '');
    history.replaceState(null, '', address ? `#${address}` : location.pathname + location.search);
}

// Shows one tab's panels and hides every other's. Dialogs belong to the tab
// they were opened in, so the caller closes them first.
function showTab(tab) {
    currentTab = tab;
    library = libraries.get(tab);
    prepareSearch(tab);
    for (const panel of document.querySelectorAll('[data-floor-panel]')) panel.hidden = panel.dataset.floorPanel !== tab;
    for (const link of tabLinks) {
        if (link.dataset.floor === tab) link.setAttribute('aria-current', 'true');
        else link.removeAttribute('aria-current');
    }
}

// A floor is picked from the pager. The address names the floor, so Back returns to the one
// before. The page stays where it stands: the reader is left looking at the same part of the other floor.
function selectFloor(tab) {
    if (tab === currentTab) return;
    showTab(tab);
    const address = addressOf(tab, '');
    history.pushState(null, '', address ? `#${address}` : location.pathname + location.search);
}

// Finding a player by name leaves the selected ranking intact and counts the visible rows.
document.addEventListener('input', event => {
    const box = event.target.closest?.('.directory-search');
    if (!box) return;
    const wanted = box.value.trim().toLowerCase();
    const directory = box.closest('.player-directory');
    for (const row of directory.querySelectorAll('.directory-player')) {
        row.hidden = wanted !== '' && !row.querySelector('[data-ref]').textContent.toLowerCase().includes(wanted);
    }
    updatePlayerDirectory(directory);
});
document.addEventListener('click', event => {
    const field = event.target.closest?.('.directory-field');
    if (!field) return;
    for (const other of field.parentElement.children) other.setAttribute('aria-pressed', String(other === field));
    updatePlayerDirectory(field.closest('.player-directory'));
});

function focusTop() {
    stack.at(-1)?.layer.querySelector('.modal').focus({ preventScroll: true });
}

// Opens an entry on top of whatever is open. Returns whether there was one to open.
function openModal(key, from) {
    if (!library.has(key)) return false;
    // A term folded into another sheet opens that sheet, at the term.
    const parent = library.get(key).dataset.parent;
    if (parent) {
        if (!openModal(parent, from)) return false;
        const fold = stack.at(-1).layer.querySelector(`[data-fold="${CSS.escape(key)}"]`);
        if (fold) fold.scrollIntoView({ block: 'nearest' });
        return true;
    }
    closeTip();
    // Something already open is returned to rather than opened twice: what was
    // opened from it closes, and it is as it was left.
    const at = stack.findIndex(open => open.key === key);
    if (at >= 0) {
        while (stack.length > at + 1) closeTop();
        focusTop();
        return true;
    }
    const layer = buildModal(key);
    pushModal(key, layer, from);
    return true;
}

// Search and entry sheets share one stack, so closing an entry returns to the
// query and scroll position that opened it.
function pushModal(key, layer, from) {
    const below = stack.at(-1);
    if (below) below.layer.inert = true;
    // Each dialog sits a little down and right of the one it was opened from.
    layer.style.setProperty('--depth', String(Math.min(stack.length, 6)));
    stack.push({ key, layer, opener: from ?? null });
    modals.append(layer);
    page.inert = true;
    document.documentElement.dataset.modal = '';
    focusTop();
    syncAddress();
}

// Closing plays the opening transition in reverse (see `.modal-layer.closing`), and the layer
// leaves once that animation ends. Reduced motion turns animations off, so the timer is the
// fallback that always finishes the close. A layer reopened meanwhile drops its class, which
// makes the stale finish a no-op.
const CLOSE_FALLBACK_MS = 400;
function retire(layer, done) {
    layer.inert = true;
    layer.classList.add('closing');
    let finished = false;
    const finish = () => {
        if (finished || !layer.classList.contains('closing')) return;
        finished = true;
        done();
    };
    layer.addEventListener('animationend', event => {
        if (event.target === layer) finish();
    });
    setTimeout(finish, CLOSE_FALLBACK_MS);
}

// Dismisses the topmost dialog only, and hands focus back to what opened it.
function closeTop() {
    closeTip();
    const top = stack.pop();
    if (!top) return;
    if (top.layer === searchLayer) ++searchRequest;
    retire(top.layer, () => {
        if (top.layer === searchLayer) searchLayer.hidden = true;
        else top.layer.remove();
    });
    const below = stack.at(-1);
    if (below) below.layer.inert = false;
    else {
        page.inert = false;
        delete document.documentElement.dataset.modal;
    }
    handingBack = true;
    if (top.opener?.isConnected) top.opener.focus({ preventScroll: true });
    else focusTop();
    handingBack = false;
    syncAddress();
}

// Makes the page match its address: `floor-2` is a tab, `floor-2/p3` an entry
// or a chapter in it, and a bare `p3` the same in the last tab. Back and
// Forward arrive here, and so does a link opened from elsewhere.
function openFromAddress() {
    // A hash that is not valid percent-encoding names nothing; it is read as written rather than failing the page.
    let name = location.hash.slice(1);
    try { name = decodeURIComponent(name); } catch (error) { if (!(error instanceof URIError)) throw error; }
    const slash = name.indexOf('/');
    const head = slash < 0 ? name : name.slice(0, slash);
    let tab = name === '' ? homeTab : libraries.has(head) ? head : lastTab;
    const rest = libraries.has(head) ? (slash < 0 ? '' : name.slice(slash + 1)) : name;
    // A sheet is stored for the tabs that mention it. Its address in another tab still opens it, in the first tab that holds it,
    // and the address is rewritten to that tab's.
    const moved = rest !== '' && !libraries.get(tab).has(rest) && !document.getElementById(addressOf(tab, rest));
    if (moved) tab = tabs.find(candidate => libraries.get(candidate).has(rest)) ?? tab;
    following = true;
    if (tab !== currentTab) {
        while (stack.length > 0) closeTop();
        showTab(tab);
    }
    if (rest && stack.at(-1)?.key !== rest && !openModal(rest, null)) {
        document.getElementById(addressOf(tab, rest))?.scrollIntoView();
    }
    following = false;
    if (moved) syncAddress();
}

document.addEventListener('click', event => {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    // A tab is a place in the page's history: Back returns to the one before.
    const tabLink = event.target.closest('.floor-pager [data-floor]');
    if (tabLink) {
        event.preventDefault();
        selectFloor(tabLink.dataset.floor);
        return;
    }
    // A pinned tooltip is dismissed by a click anywhere but on the mention that pinned it.
    const pinned = shown.find(tip => tip.pinned);
    if (pinned && !pinned.el.contains(event.target) && !pinned.target.contains(event.target)) closeTip();
    const mention = event.target.closest(MENTION);
    if (mention) {
        // An entry that is nothing more than its tooltip is pinned, not opened.
        if (library.get(keyOf(mention))?.dataset.only === 'tip') {
            event.preventDefault();
            if (pinned?.target === mention) closeTip();
            else {
                closeTip(tipDepth(mention));
                openTip(mention, null, true);
            }
            return;
        }
        if (openModal(keyOf(mention), mention)) event.preventDefault();
        return;
    }
    // The close button, or a click on the dimmed surround outside the dialog.
    if (event.target.closest('.modal-close') || event.target.classList.contains('modal-layer')) closeTop();
});
document.addEventListener('toggle', event => {
    const hit = event.target;
    if (hit instanceof HTMLDetailsElement && hit.open && hit.matches('[data-battle-sheet] details.hit')) hydrateDeferredReferences(hit);
}, true);
document.addEventListener('keydown', event => {
    if (event.defaultPrevented || event.isComposing) return;
    const typing = event.target.closest?.('input, textarea, select, [contenteditable]:not([contenteditable="false"])');
    const unmodified = !event.metaKey && !event.ctrlKey && !event.altKey;
    if (unmodified && !typing && event.key === '/') {
        event.preventDefault();
        openSearch();
        return;
    }
    if (unmodified && !typing && event.key.toLowerCase() === 'w') {
        event.preventDefault();
        openWorld();
        return;
    }
    // Escape closes the topmost thing: a tooltip if one is up, else the topmost dialog.
    if (event.key === 'Escape' || (unmodified && !typing && event.key.toLowerCase() === 'x')) {
        if (shown.length > 0 || hoverTimer) {
            event.preventDefault();
            closeTip();
        } else if (stack.length > 0) {
            event.preventDefault();
            closeTop();
        }
    }
});
window.addEventListener('hashchange', openFromAddress);

// Tooltips follow hover and keyboard focus, in the story and inside any dialog alike. Hover has
// to settle briefly before one opens. A tooltip is one level deep: a mention inside one is a link
// to its sheet and opens no tooltip of its own. Touch has no hover: a tap opens the sheet, or
// pins the tooltip of an entry that is nothing more. An entry with nothing to say gets no tooltip.
const HOVER_DELAY = 120;
const shown = [];
let pendingTarget = null;
let hoverTimer = 0;

function tipLine(className, text) {
    const line = document.createElement('p');
    line.className = className;
    line.textContent = text;
    return line;
}

function cancelPendingTip() {
    clearTimeout(hoverTimer);
    hoverTimer = 0;
    pendingTarget = null;
}

// Closes every open tooltip from the one at `keep` outward, which leaves the first `keep` open.
function closeTip(keep = 0) {
    cancelPendingTip();
    while (shown.length > keep) {
        const { el, target } = shown.pop();
        target.removeAttribute('aria-describedby');
        el.remove();
    }
}

// How many open tooltips a tooltip opened for this target stands on: those up to and including
// the one the target is inside, none for a target in the page or a dialog.
function tipDepth(target) {
    const holder = target.closest('.tip');
    return holder ? shown.findIndex(tip => tip.el === holder) + 1 : 0;
}

// The kinds of entry whose card has an edge in the kind's own color.
const EDGED_KINDS = new Set(['player', 'location', 'boss', 'monster', 'battle', 'item', 'group']);

function openTip(target, pointer, pinned = false) {
    const revealed = target.matches(REVEAL);
    const entry = revealed ? null : library.get(keyOf(target));
    if (!revealed && !entry) return;
    const depth = tipDepth(target);
    if (shown[depth]?.target === target) {
        closeTip(depth + 1);
        return;
    }
    closeTip(depth);
    const el = document.createElement('div');
    el.className = 'tip';
    el.id = `tip-${depth}`;
    el.setAttribute('role', 'tooltip');
    if (revealed) {
        el.dataset.kind = 'reveal';
        el.append(tipLine('tip-text', target.dataset.reveal));
    } else {
        el.dataset.kind = entry.dataset.kind;
        // The card takes the rarity the name it is for carries, so that its edge is colored as the name is.
        const rarity = target.dataset.rarity ?? entry.dataset.rarity;
        if (rarity) el.dataset.rarity = rarity;
        if (entry.dataset.standing) el.dataset.standing = entry.dataset.standing;
        if (entry.dataset.valence) el.dataset.valence = entry.dataset.valence;
        // An entry with no tooltip text of its own (a term) says in the tooltip what its sheet opens
        // with, links and all.
        const first = entry.content.firstElementChild;
        const lede = first?.classList.contains('lede') ? first : null;
        // A tip's figures come one line each, as a draught's effects do; the lede replaces them when there are none.
        const texts = entry.dataset.tip ? entry.dataset.tip.split('\n').map(line => tipLine('tip-text', line)) : [];
        if (lede && !entry.dataset.tip) {
            const text = tipLine('tip-text', '');
            text.replaceChildren(...Array.from(lede.childNodes, node => node.cloneNode(true)));
            // The lede is the tooltip as words; its links are for the sheet.
            for (const link of text.querySelectorAll(MENTION)) link.replaceWith(link.textContent);
            texts.push(text);
        }
        // What the name says is not said again: a mention of a person, place, item or the like under the entry's own
        // name shows only what the entry adds, the kind being the color of the card's edge.
        const named = EDGED_KINDS.has(entry.dataset.kind) && target.textContent.trim() === entry.dataset.title;
        if (!named) el.append(tipLine('tip-kind', entry.dataset.eyebrow), tipLine('tip-title', entry.dataset.title));
        // A thing is named by its mention, but not how good it is: its grade and class are the line above its figures.
        else if (entry.dataset.kind === 'item') el.append(tipLine('tip-text', entry.dataset.eyebrow));
        // A mention may carry a line of its own, said before the entry's words: the figure behind a word.
        if (target.dataset.note) el.append(tipLine('tip-note', target.dataset.note));
        el.append(...texts);
        // What a sheet lists as effects, a tooltip lists too: the figures are the point of pointing at it.
        const effects = Array.from(entry.content.querySelectorAll('.effects'), list => {
            const copy = list.cloneNode(true);
            dress(copy, currentTab);
            return copy;
        });
        el.append(...effects);
        // Nothing to say beyond the name the mention already shows: no tooltip.
        if (texts.length === 0 && effects.length === 0 && !target.dataset.note) return;
    }
    // A mention with no box on the page (in a tab that is not shown) has nowhere to point from.
    if (target.getClientRects().length === 0) return;
    tips.append(el);
    target.setAttribute('aria-describedby', el.id);
    shown.push({ el, target, pinned });
    // A mention that wraps onto two lines is anchored on the line under the pointer.
    const rects = Array.from(target.getClientRects());
    const anchor = rects.find(r => pointer && r.left <= pointer.clientX && pointer.clientX <= r.right && r.top <= pointer.clientY && pointer.clientY <= r.bottom) ?? rects[0];
    const box = el.getBoundingClientRect();
    const edge = 8;
    const wide = document.documentElement.clientWidth - edge;
    // A tip stands under the line it is for, so that it never covers that line or the ones above it; it goes over the line only where there is no room under.
    const below = anchor.bottom + edge;
    const fitsBelow = below + box.height <= document.documentElement.clientHeight - edge;
    const top = fitsBelow ? below : Math.max(edge, anchor.top - box.height - edge);
    el.dataset.side = fitsBelow ? 'below' : 'above';
    const left = Math.min(Math.max(edge, anchor.left + anchor.width / 2 - box.width / 2), wide - box.width);
    el.style.transform = `translate(${left}px, ${top}px)`;
}

function scheduleTip(target, event) {
    if (pendingTarget === target) return;
    cancelPendingTip();
    pendingTarget = target;
    const pointer = { clientX: event.clientX, clientY: event.clientY };
    hoverTimer = setTimeout(() => {
        hoverTimer = 0;
        if (pendingTarget !== target) return;
        pendingTarget = null;
        openTip(target, pointer);
    }, HOVER_DELAY);
}

document.addEventListener('pointerover', event => {
    if (event.pointerType === 'touch') return;
    // A pinned tooltip stays until it is dismissed.
    if (shown.some(tip => tip.pinned)) return;
    // Whatever the pointer is in stays open, and so does the chain of tooltips that led to it.
    const depth = tipDepth(event.target);
    const mention = event.target.closest?.(TIPPED);
    if (mention && shown[depth]?.target === mention) {
        cancelPendingTip();
        closeTip(depth + 1);
    } else {
        closeTip(depth);
        // A mention inside a tooltip is a link and no more.
        if (mention && depth === 0) scheduleTip(mention, event);
    }
});
document.addEventListener('pointerout', event => {
    if (shown.some(tip => tip.pinned)) return;
    const holder = event.target.closest?.('.tip');
    const at = shown.findIndex(tip => tip.el === holder);
    if (at < 0) return;
    const into = event.relatedTarget;
    if (into instanceof Node) {
        // Into the tooltip itself, back to the mention it came from, or on to a tooltip it opened.
        if (holder.contains(into) || into.closest?.(TIPPED) === shown[at].target) return;
        if (shown.slice(at + 1).some(tip => tip.el.contains(into))) return;
    }
    closeTip(at);
});
document.documentElement.addEventListener('pointerleave', () => {
    closeTip();
});
document.addEventListener('focusin', event => {
    if (shown.some(tip => tip.pinned)) return;
    const target = event.target.closest?.(TIPPED);
    closeTip(target ? tipDepth(target) : 0);
    if (target && tipDepth(target) === 0 && !handingBack) openTip(target, null);
});
document.addEventListener('focusout', () => {
    if (!shown.some(tip => tip.pinned)) closeTip();
});
document.addEventListener('scroll', () => closeTip(), { capture: true, passive: true });

// Highlight the chapter currently crossing the upper third of the viewport, among its own tab's chapters.
const chapterLinks = Array.from(document.querySelectorAll('.chapter-nav a[data-chapter]'));
const chaptersOf = nav => chapterLinks.filter(link => link.closest('.chapter-nav') === nav);
const sections = new Map(chapterLinks.map(link => [document.getElementById(link.dataset.chapter), chaptersOf(link.closest('.chapter-nav'))]));
const spy = new IntersectionObserver(entries => {
    for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        for (const link of sections.get(entry.target)) link.setAttribute('aria-current', String(link.dataset.chapter === entry.target.id));
    }
}, { rootMargin: '-25% 0px -65% 0px' });
for (const section of sections.keys()) spy.observe(section);
for (const nav of document.querySelectorAll('.chapter-nav')) chaptersOf(nav)[0]?.setAttribute('aria-current', 'true');

// Every mention in the page opens its entry in the tab it stands in.
for (const tab of tabs) for (const panel of document.querySelectorAll(`[data-floor-panel="${CSS.escape(tab)}"]`)) dress(panel, tab);

// An address that names a tab shows it, and one that names an entry opens it:
// a link to a fight or a life as it stood when a floor fell can be shared.
openFromAddress();
requestAnimationFrame(() => prepareSearch(currentTab));

window.removeEventListener('error', replayStartupCommands);
replayStartupCommands();

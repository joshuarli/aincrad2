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
await expandPackedReport();

// Expand shared report fragments, then add the explanations, sheets and tabs.
// The report and this code are self-contained; nothing fetches or computes history.
function expandFragments() {
    const bank = document.getElementById('report-fragments');
    if (!bank) return;
    const fragments = Array.from(bank.content.children);
    const SVG = 'http://www.w3.org/2000/svg';
    function expand(root) {
        const walker = document.createTreeWalker(root, NodeFilter.SHOW_COMMENT);
        const markers = [];
        while (walker.nextNode()) if (/^f\d+$/.test(walker.currentNode.data)) markers.push(walker.currentNode);
        for (const marker of markers) {
            const fragment = fragments[Number(marker.data.slice(1))];
            if (!fragment) throw new Error(`unknown report fragment ${marker.data}`);
            // A fragment is parsed as HTML. One that stands inside a drawing is parsed again as
            // part of the drawing, or its elements would be in the wrong namespace and not draw.
            if (marker.parentNode?.namespaceURI === SVG) {
                const holder = document.createElementNS(SVG, 'svg');
                holder.innerHTML = fragment.innerHTML;
                marker.replaceWith(...holder.childNodes);
            } else marker.replaceWith(fragment.content.cloneNode(true));
        }
        for (const template of root.querySelectorAll('template')) expand(template.content);
    }
    expand(document);
    bank.remove();
}
expandFragments();

const page = document.getElementById('page');
const tabLinks = Array.from(document.querySelectorAll('.floor-tabs [data-floor]'));
// The floors' dial. A run with one floor still shows it, with that floor in the middle row.
const floorDial = document.querySelector('.floor-tabs');
const tabs = tabLinks.map(link => link.dataset.floor);
// The last tab stands at the end of the run. It is the one shown first, and
// the one a bare name in the address means.
const lastTab = tabs.at(-1);
// An entry that reads the same in several tabs is stored once: a template
// serves every tab unless it names the ones it serves.
const libraries = new Map(tabs.map(tab => [tab, new Map()]));
for (const template of document.querySelectorAll('template[data-sheet]')) {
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
        template.dataset.eyebrow = anchor.startsWith('chapter-') ? 'Chapter' : 'Overview';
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
let currentTab = lastTab;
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
// last tab's names stand bare; an earlier tab's are under the tab's own.
const addressOf = (tab, name) => (tab === lastTab ? name : name ? `${tab}/${name}` : tab);

// Gives the mentions under `root` what only their tab knows: an address that
// opens the entry in this tab, and for a player where they stand in it.
// The small drawing a thing or creature carries before its name, named by the entry the mention opens.
const iconHtml = icon => `<svg class="ic" data-i="${icon}" aria-hidden="true"><use href="#i-${icon.split(' ')[0]}"/></svg>`;
function dressMention(mention, tab) {
    const key = keyOf(mention);
    mention.setAttribute('href', `#${addressOf(tab, key)}`);
    const icon = libraries.get(tab).get(key)?.dataset.icon;
    if (icon && !mention.querySelector(':scope > .ic')) mention.insertAdjacentHTML('afterbegin', iconHtml(icon));
    const standing = mention.dataset.kind === 'player' ? standings.get(tab).get(key) : null;
    if (standing) for (const name of ['tier', 'rank', 'medal', 'gone']) if (standing[name]) mention.dataset[name] = standing[name];
}

function dress(root, tab) {
    for (const mention of root.querySelectorAll(MENTION)) dressMention(mention, tab);
}

function hydrateDeferredReferences(hit) {
    const markers = hit.querySelectorAll('m[data-deferred-ref]');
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
    const results = backend.search(query);
    searchStatus.textContent = results.length ? `${results.length === 20 ? 'Top 20' : results.length} results` : 'No matching entries.';
    for (const result of results) {
        const row = document.createElement('li');
        const link = document.createElement('a');
        link.href = `#${addressOf(tab, result.id)}`;
        link.dataset.searchKey = result.id;
        const title = document.createElement('strong');
        title.textContent = result.title;
        const kind = document.createElement('small');
        kind.textContent = result.kind;
        const tip = document.createElement('small');
        const entry = libraries.get(tab).get(result.id);
        tip.textContent = entry.dataset.tip || entry.content.querySelector('.lede')?.textContent || '';
        tip.className = 'search-result-tip';
        link.append(title, kind, tip);
        row.append(link);
        searchResults.append(row);
    }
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
    document.getElementById('search-floor').textContent = Array.from(tabLinks.find(link => link.dataset.floor === currentTab).children, part => part.textContent).join(' · ');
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
        <div class="modal-title"><p class="label"></p><h2 id="${titleId}"></h2></div>
        <button class="icon-button modal-close" type="button" aria-label="Close" title="Close (Esc)">${closeIcon}</button>
    </header><div class="modal-body"></div>`;
    dialog.querySelector('.label').textContent = entry.dataset.eyebrow;
    dialog.querySelector('h2').textContent = entry.dataset.title;
    dialog.querySelector('.modal-body').append(entry.content.cloneNode(true));
    if (entry.dataset.icon) dialog.querySelector('.modal-head').insertAdjacentHTML('afterbegin', iconHtml(entry.dataset.icon));
    dress(dialog, currentTab);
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
    const select = directory.querySelector('.directory-sort');
    const metric = select.value;
    const population = Number(directory.dataset.playerCount);
    const option = select.selectedOptions[0];
    const title = option.textContent;
    const moments = JSON.parse(directory.dataset.moments);
    directory.querySelector('.directory-field-by').textContent = `Ranked by ${option.dataset.rankedBy}`;
    const rows = Array.from(directory.querySelectorAll('.directory-player'));
    for (const row of rows) {
        const rank = Number(row.getAttribute(`data-rank-${metric}`));
        row.querySelector('.directory-rank').textContent = rank <= population ? String(rank) : '—';
        row.dataset.position = rank <= 3 ? String(rank) : '';
        row.querySelector('.directory-score').textContent = row.getAttribute(`data-score-${metric}`);
        const svg = row.querySelector('.rank-spark');
        if (!svg) continue;
        const values = JSON.parse(row.dataset.progress)[metric];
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
    rows.sort((a, b) => Number(a.getAttribute(`data-rank-${metric}`)) - Number(b.getAttribute(`data-rank-${metric}`)) || Number(a.dataset.playerId) - Number(b.dataset.playerId));
    directory.querySelector('.directory-player-list').append(...rows);
    const visible = rows.filter(row => !row.hidden).length;
    directory.querySelector('.directory-results').textContent = visible === population ? String(population) : `${visible} of ${population}`;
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
    // The dial brings the floor in view to its middle row. Scrolling it settles on this same
    // floor, so the scroll that follows is a no-op.
    const shownLink = tabLinks.find(link => link.dataset.floor === tab);
    if (floorDial && shownLink) {
        floorDial.scrollTo({ top: shownLink.offsetTop + shownLink.offsetHeight / 2 - floorDial.clientHeight / 2, behavior: 'smooth' });
    }
}

// A floor is picked by a click on its row or by a scroll that settles on it. Either way the
// address names the floor, so Back returns to the one before.
function selectFloor(tab) {
    if (tab === currentTab) return;
    showTab(tab);
    const address = addressOf(tab, '');
    history.pushState(null, '', address ? `#${address}` : location.pathname + location.search);
}

// The dial's click is synthesized rather than shipped as a file. Its waveform (a burst of noise
// with a ringing tick under it) is rendered once into a buffer, and its band-pass filter is a
// single node, so each click is one buffer source. The context is made on the first gesture, so
// the first click does not wait on creating it, and browsers allow it to play.
let dialAudio = null;
let dialClick = null;
let dialInput = null;
function prepareDialClick() {
    if (dialAudio || !window.AudioContext) return;
    dialAudio = new AudioContext();
    const rate = dialAudio.sampleRate;
    const length = Math.floor(rate * 0.03);
    dialClick = dialAudio.createBuffer(1, length, rate);
    const samples = dialClick.getChannelData(0);
    for (let i = 0; i < length; i++) {
        const t = i / rate;
        samples[i] = (Math.random() * 2 - 1) * Math.exp(-t / 0.0022) + Math.sin(2 * Math.PI * 1900 * t) * Math.exp(-t / 0.008) * 0.25;
    }
    const band = dialAudio.createBiquadFilter();
    band.type = 'bandpass';
    band.frequency.value = 2600;
    band.Q.value = 1.4;
    const level = dialAudio.createGain();
    level.gain.value = 0.5;
    band.connect(level).connect(dialAudio.destination);
    dialInput = band;
}
for (const gesture of ['pointerdown', 'keydown']) document.addEventListener(gesture, prepareDialClick, { once: true, capture: true });
function playDialClick() {
    if (!dialAudio) return;
    if (dialAudio.state === 'suspended') dialAudio.resume();
    const source = dialAudio.createBufferSource();
    source.buffer = dialClick;
    source.connect(dialInput);
    source.start();
}

// The dial turns with its scroll. The row nearest the middle is the floor under the dial: each
// change of that row clicks, and once the scroll settles that floor is selected. Scroll-snap
// does the settling; rows tilt away from the middle as a drum's face would.
function wireFloorDial(dial) {
    let middle = -1;
    let settled = 0;
    const tilt = () => {
        const centre = dial.scrollTop + dial.clientHeight / 2;
        let nearest = 0;
        let nearestGap = Infinity;
        tabLinks.forEach((row, index) => {
            const offset = (row.offsetTop + row.offsetHeight / 2 - centre) / row.offsetHeight;
            row.style.setProperty('--tilt', `${Math.max(-60, Math.min(60, offset * 22))}deg`);
            if (Math.abs(offset) < nearestGap) {
                nearestGap = Math.abs(offset);
                nearest = index;
            }
        });
        return nearest;
    };
    // Scroll events arrive faster than frames; the tilt is measured once per frame.
    let frame = 0;
    const turn = () => {
        frame = 0;
        const nearest = tilt();
        if (nearest !== middle) {
            if (middle >= 0) playDialClick();
            middle = nearest;
        }
    };
    dial.addEventListener('scroll', () => {
        if (!frame) frame = requestAnimationFrame(turn);
        clearTimeout(settled);
        settled = setTimeout(() => selectFloor(tabLinks[middle].dataset.floor), 120);
    }, { passive: true });
    // The floor in view starts in the middle row; showTab keeps it there after a change.
    const shown = tabLinks.find(link => link.getAttribute('aria-current') === 'true');
    if (shown) dial.scrollTop = shown.offsetTop + shown.offsetHeight / 2 - dial.clientHeight / 2;
    tilt();
}
if (floorDial) wireFloorDial(floorDial);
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
document.addEventListener('change', event => {
    const select = event.target.closest?.('.directory-sort');
    if (select) updatePlayerDirectory(select.closest('.player-directory'));
});

function focusTop() {
    stack.at(-1)?.layer.querySelector('.modal').focus({ preventScroll: true });
}

// Opens an entry on top of whatever is open. Returns whether there was one to open.
function openModal(key, from) {
    if (!library.has(key)) return false;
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
    const name = decodeURIComponent(location.hash.slice(1));
    const slash = name.indexOf('/');
    const head = slash < 0 ? name : name.slice(0, slash);
    const tab = libraries.has(head) ? head : lastTab;
    const rest = libraries.has(head) ? (slash < 0 ? '' : name.slice(slash + 1)) : name;
    following = true;
    if (tab !== currentTab) {
        while (stack.length > 0) closeTop();
        showTab(tab);
    }
    if (rest && stack.at(-1)?.key !== rest && !openModal(rest, null)) {
        document.getElementById(addressOf(tab, rest))?.scrollIntoView();
    }
    following = false;
}

document.addEventListener('click', event => {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    // A tab is a place in the page's history: Back returns to the one before. The page
    // changes where it stands: the reader is left looking at the same part of the other floor.
    const tabLink = event.target.closest('.floor-tabs [data-floor]');
    if (tabLink) {
        event.preventDefault();
        selectFloor(tabLink.dataset.floor);
        return;
    }
    const mention = event.target.closest(MENTION);
    if (mention) {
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
        if (shown || hoverTimer) {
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
// to settle briefly before one opens, and only one can be open. Touch has no hover: a tap opens
// the sheet.
const HOVER_DELAY = 120;
let shown = null;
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

function closeTip() {
    cancelPendingTip();
    if (!shown) return;
    shown.target.removeAttribute('aria-describedby');
    shown.el.remove();
    shown = null;
}

function openTip(target, pointer) {
    const revealed = target.matches(REVEAL);
    const entry = revealed ? null : library.get(keyOf(target));
    if (!revealed && !entry) return;
    if (shown?.target === target) return;
    closeTip();
    const el = document.createElement('div');
    el.className = 'tip';
    el.id = 'tip';
    el.setAttribute('role', 'tooltip');
    if (revealed) {
        el.dataset.kind = 'reveal';
        el.append(tipLine('tip-text', target.dataset.reveal));
    } else {
        el.dataset.kind = entry.dataset.kind;
        if (entry.dataset.standing) el.dataset.standing = entry.dataset.standing;
        if (entry.dataset.valence) el.dataset.valence = entry.dataset.valence;
        // An entry with no tooltip text of its own (a term) says in the tooltip what its sheet opens
        // with, links and all.
        const first = entry.content.firstElementChild;
        const lede = first?.classList.contains('lede') ? first : null;
        const text = tipLine('tip-text', entry.dataset.tip);
        if (lede && !entry.dataset.tip) {
            text.replaceChildren(...Array.from(lede.childNodes, node => node.cloneNode(true)));
            dress(text, currentTab);
        }
        el.append(tipLine('tip-kind', entry.dataset.eyebrow), tipLine('tip-title', entry.dataset.title));
        // A mention may carry a line of its own, said before the entry's words: the figure behind a word.
        if (target.dataset.note) el.append(tipLine('tip-note', target.dataset.note));
        el.append(text);
        // What a sheet lists as effects, a tooltip lists too: the figures are the point of pointing at it.
        for (const list of entry.content.querySelectorAll('.effects')) {
            const copy = list.cloneNode(true);
            dress(copy, currentTab);
            el.append(copy);
        }
    }
    tips.append(el);
    target.setAttribute('aria-describedby', el.id);
    shown = { el, target };
    // A mention that wraps onto two lines is anchored on the line under the pointer.
    const rects = Array.from(target.getClientRects());
    const anchor = rects.find(r => pointer && r.left <= pointer.clientX && pointer.clientX <= r.right && r.top <= pointer.clientY && pointer.clientY <= r.bottom) ?? rects[0];
    const box = el.getBoundingClientRect();
    const edge = 8;
    const wide = document.documentElement.clientWidth - edge;
    const above = anchor.top - box.height - edge;
    const top = above >= edge ? above : anchor.bottom + edge;
    el.dataset.side = above >= edge ? 'above' : 'below';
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
    const holder = event.target.closest?.('.tip');
    if (holder && shown?.el === holder) {
        cancelPendingTip();
        return;
    }
    const mention = event.target.closest?.(TIPPED);
    if (mention) {
        if (shown?.target === mention) {
            cancelPendingTip();
        } else {
            closeTip();
            scheduleTip(mention, event);
        }
    } else {
        cancelPendingTip();
        closeTip();
    }
});
document.addEventListener('pointerout', event => {
    const holder = event.target.closest?.('.tip');
    if (!holder || shown?.el !== holder || (event.relatedTarget instanceof Node && holder.contains(event.relatedTarget))) return;
    if (event.relatedTarget?.closest?.(TIPPED) === shown.target) return;
    closeTip();
});
document.documentElement.addEventListener('pointerleave', () => {
    closeTip();
});
document.addEventListener('focusin', event => {
    const target = event.target.closest?.(TIPPED);
    closeTip();
    if (target && !handingBack) openTip(target, null);
});
document.addEventListener('focusout', () => closeTip());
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

replayStartupCommands();

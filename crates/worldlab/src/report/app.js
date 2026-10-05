// Reading interface for the world history. The page works as plain text
// without this script; it adds previews, the detail inspector and the
// contents highlight. Nothing here fetches or computes history.
const sheets = new Map(
    Array.from(document.querySelectorAll('template[data-sheet]'), template => [template.dataset.sheet, template]),
);
const inspector = document.getElementById('inspector');
const stage = inspector.querySelector('.panes');
const scrim = document.getElementById('scrim');
const tip = document.getElementById('tip');
const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');

const icons = {
    back: '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3 5 8l5 5"/></svg>',
    close: '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="m3.5 3.5 9 9m0-9-9 9"/></svg>',
};

// The inspector is a stack of panes. Following a link inside a pane slides a
// new one over it rather than repainting, so Back returns to the previous pane
// exactly as it was left: scroll position, opened rows and all.
const panes = [];
let opener = null;

function slide(pane, from, to) {
    const duration = reducedMotion.matches ? 0 : 260;
    return pane.animate(
        [{ transform: `translateX(${from})` }, { transform: `translateX(${to})` }],
        { duration, easing: 'cubic-bezier(.2, .7, .2, 1)', fill: 'both' },
    ).finished;
}

function buildPane(key) {
    const sheet = sheets.get(key);
    if (!sheet) throw new Error(`no detail sheet for ${key}`);
    const pane = document.createElement('section');
    pane.className = 'pane';
    pane.dataset.key = key;
    for (const name of ['rank', 'medal']) if (sheet.dataset[name]) pane.dataset[name] = sheet.dataset[name];
    pane.innerHTML = `<header class="pane-head">
        <button class="icon-button pane-back" type="button" aria-label="Back">${icons.back}</button>
        <div class="pane-title"><p class="label"></p><h2 tabindex="-1"></h2></div>
        <button class="icon-button pane-close" type="button" aria-label="Close details">${icons.close}</button>
    </header><div class="pane-body"></div>`;
    pane.querySelector('.label').textContent = sheet.dataset.eyebrow;
    pane.querySelector('h2').textContent = sheet.dataset.title;
    pane.querySelector('.pane-body').append(sheet.content.cloneNode(true));
    pane.setAttribute('aria-label', sheet.dataset.title);
    if (pane.dataset.medal) {
        const disc = document.createElement('span');
        disc.className = 'medal-disc';
        disc.textContent = pane.dataset.rank;
        disc.setAttribute('aria-hidden', 'true');
        pane.querySelector('.pane-title').before(disc);
    }
    return pane;
}

async function push(key, from) {
    const pane = buildPane(key);
    pane.opener = from;
    pane.querySelector('.pane-back').hidden = panes.length === 0;
    const below = panes.at(-1);
    if (below) below.inert = true;
    panes.push(pane);
    stage.append(pane);
    pane.querySelector('h2').focus({ preventScroll: true });
    if (below) await slide(pane, '100%', '0');
}

async function pop() {
    const top = panes.pop();
    const below = panes.at(-1);
    below.inert = false;
    (top.opener ?? below.querySelector('h2')).focus({ preventScroll: true });
    await slide(top, '0', '100%');
    top.remove();
}

function openSheet(key, from) {
    if (!inspector.contains(from)) {
        // A link in the story starts a fresh trail.
        stage.replaceChildren();
        panes.length = 0;
        opener = from;
        inspector.inert = false;
        inspector.dataset.open = '';
        document.body.dataset.inspecting = '';
        push(key, from);
        return;
    }
    // A link back to something already on the trail rewinds to it.
    const index = panes.findIndex(pane => pane.dataset.key === key);
    if (index >= 0) {
        for (let n = panes.length - 1; n > index; n--) pop();
        return;
    }
    push(key, from);
}

function closeInspector() {
    delete inspector.dataset.open;
    delete document.body.dataset.inspecting;
    inspector.inert = true;
    opener?.focus({ preventScroll: true });
    opener = null;
}

document.addEventListener('click', event => {
    const link = event.target.closest('[data-ref]');
    if (link) {
        event.preventDefault();
        hideTip();
        openSheet(link.dataset.ref, link);
        return;
    }
    // A fight sheet shows one telling at a time.
    const tier = event.target.closest('[data-battle-sheet] [data-tier]');
    if (tier) {
        const sheet = tier.closest('[data-battle-sheet]');
        for (const other of sheet.querySelectorAll('[data-tier]')) other.setAttribute('aria-selected', String(other === tier));
        for (const panel of sheet.querySelectorAll('[data-tier-panel]')) panel.hidden = panel.dataset.tierPanel !== tier.dataset.tier;
        return;
    }
    if (event.target.closest('.pane-back')) pop();
    else if (event.target.closest('.pane-close')) closeInspector();
});
scrim.addEventListener('click', closeInspector);
document.addEventListener('keydown', event => {
    if (event.key === 'Escape' && inspector.dataset.open !== undefined) closeInspector();
});

// One shared preview follows hover and keyboard focus. Touch has no hover, so
// a tap goes straight to the sheet.
function showTip(target, event) {
    const rects = Array.from(target.getClientRects());
    const anchor = rects.find(r => event && r.left <= event.clientX && event.clientX <= r.right && r.top <= event.clientY && event.clientY <= r.bottom) ?? rects[0];
    tip.textContent = target.dataset.tip;
    tip.hidden = false;
    const box = tip.getBoundingClientRect();
    const margin = 8;
    const above = anchor.top - box.height - margin;
    const top = above >= margin ? above : anchor.bottom + margin;
    const left = Math.min(Math.max(margin, anchor.left + anchor.width / 2 - box.width / 2), document.documentElement.clientWidth - margin - box.width);
    tip.style.transform = `translate(${left}px, ${top}px)`;
}
function hideTip() { tip.hidden = true; }
document.addEventListener('pointerover', event => {
    if (event.pointerType === 'touch') return;
    const target = event.target.closest('[data-tip]');
    if (target) showTip(target, event); else hideTip();
});
document.addEventListener('focusin', event => {
    const target = event.target.closest?.('[data-tip]');
    if (target) showTip(target); else hideTip();
});
document.addEventListener('focusout', hideTip);
document.addEventListener('scroll', hideTip, { capture: true, passive: true });

// Highlight the chapter currently crossing the upper third of the viewport.
const tocLinks = new Map(
    Array.from(document.querySelectorAll('.toc a'), link => [link.getAttribute('href').slice(1), link]),
);
const spy = new IntersectionObserver(entries => {
    for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        for (const [id, link] of tocLinks) link.setAttribute('aria-current', String(id === entry.target.id));
    }
}, { rootMargin: '-25% 0px -65% 0px' });
for (const id of tocLinks.keys()) spy.observe(document.getElementById(id));

// Reading interface for the world history. The page works as plain text
// without this script; it adds the explanations: a tooltip on whatever is
// hovered or focused, and sheets that open as stacked dialogs. Nothing here
// fetches or computes history, and nothing here knows one kind of entry from
// another: every mention names a key, and the library holds one entry per key,
// whether it is a player, a fight or the meaning of a word.
const library = new Map(
    Array.from(document.querySelectorAll('template[data-sheet]'), template => [template.dataset.sheet, template]),
);
const page = document.getElementById('page');
const modals = document.getElementById('modals');
const tip = document.getElementById('tip');

const MENTION = '[data-ref], [data-term]';
const keyOf = mention => mention.dataset.ref ?? mention.dataset.term;
const closeIcon = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="m3.5 3.5 9 9m0-9-9 9"/></svg>';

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
    for (const name of ['kind', 'size', 'rank', 'medal', 'rarity', 'result']) if (entry.dataset[name]) dialog.dataset[name] = entry.dataset[name];
    const titleId = `modal-title-${++serial}`;
    dialog.setAttribute('aria-labelledby', titleId);
    dialog.innerHTML = `<header class="modal-head">
        <div class="modal-title"><p class="label"></p><h2 id="${titleId}"></h2></div>
        <button class="icon-button modal-close" type="button" aria-label="Close" title="Close (Esc)">${closeIcon}</button>
    </header><div class="modal-body"></div>`;
    dialog.querySelector('.label').textContent = entry.dataset.eyebrow;
    dialog.querySelector('h2').textContent = entry.dataset.title;
    dialog.querySelector('.modal-body').append(entry.content.cloneNode(true));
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

// The address names the topmost dialog, so a copied link opens the same sheet.
function syncAddress() {
    const top = stack.at(-1);
    history.replaceState(null, '', top ? `#${top.key}` : location.pathname + location.search);
}

function focusTop() {
    stack.at(-1)?.layer.querySelector('.modal').focus({ preventScroll: true });
}

// Opens an entry on top of whatever is open. Returns whether there was one to open.
function openModal(key, from) {
    if (!library.has(key)) return false;
    hideTip();
    // Something already open is returned to rather than opened twice: what was
    // opened from it closes, and it is as it was left.
    const at = stack.findIndex(open => open.key === key);
    if (at >= 0) {
        while (stack.length > at + 1) closeTop();
        focusTop();
        return true;
    }
    const layer = buildModal(key);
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
    return true;
}

// Dismisses the topmost dialog only, and hands focus back to what opened it.
function closeTop() {
    const top = stack.pop();
    if (!top) return;
    top.layer.remove();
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

function openFromAddress() {
    const key = decodeURIComponent(location.hash.slice(1));
    if (key && stack.at(-1)?.key !== key) openModal(key, null);
}

document.addEventListener('click', event => {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const mention = event.target.closest(MENTION);
    if (mention) {
        if (openModal(keyOf(mention), mention)) event.preventDefault();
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
    // The close button, or a click on the dimmed surround outside the dialog.
    if (event.target.closest('.modal-close') || event.target.classList.contains('modal-layer')) closeTop();
});
document.addEventListener('keydown', event => {
    if (event.key === 'Escape') {
        hideTip();
        if (stack.length > 0) {
            event.preventDefault();
            closeTop();
        }
    }
});
window.addEventListener('hashchange', openFromAddress);

// One shared tooltip follows hover and keyboard focus, in the story and inside
// any dialog alike. It never takes the pointer, so it cannot be hovered itself
// and never stands between the reader and what is under it. Touch has no hover,
// so a tap goes straight to the sheet.
let described = null;

function tipLine(className, text) {
    const line = document.createElement('p');
    line.className = className;
    line.textContent = text;
    return line;
}

function showTip(target, event) {
    const entry = library.get(keyOf(target));
    if (!entry) return;
    tip.replaceChildren(
        tipLine('tip-kind', entry.dataset.eyebrow),
        tipLine('tip-title', entry.dataset.title),
        tipLine('tip-text', entry.dataset.tip),
    );
    tip.dataset.kind = entry.dataset.kind;
    tip.hidden = false;
    if (described !== target) {
        described?.removeAttribute('aria-describedby');
        described = target;
        target.setAttribute('aria-describedby', 'tip');
    }
    // A mention that wraps onto two lines is anchored on the line under the pointer.
    const rects = Array.from(target.getClientRects());
    const anchor = rects.find(r => event && r.left <= event.clientX && event.clientX <= r.right && r.top <= event.clientY && event.clientY <= r.bottom) ?? rects[0];
    const box = tip.getBoundingClientRect();
    const margin = 8;
    const above = anchor.top - box.height - margin;
    const top = above >= margin ? above : anchor.bottom + margin;
    const left = Math.min(Math.max(margin, anchor.left + anchor.width / 2 - box.width / 2), document.documentElement.clientWidth - margin - box.width);
    tip.style.transform = `translate(${left}px, ${top}px)`;
}
function hideTip() {
    tip.hidden = true;
    described?.removeAttribute('aria-describedby');
    described = null;
}
document.addEventListener('pointerover', event => {
    if (event.pointerType === 'touch') return;
    const target = event.target.closest(MENTION);
    if (target) showTip(target, event); else hideTip();
});
document.addEventListener('focusin', event => {
    const target = event.target.closest?.(MENTION);
    if (target && !handingBack) showTip(target); else hideTip();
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

// An address that names an entry opens it: a link to a fight or a life can be shared.
openFromAddress();

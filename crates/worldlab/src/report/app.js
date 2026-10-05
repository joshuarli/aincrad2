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
const tips = document.getElementById('tips');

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
    closeTips(0);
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
    // Escape closes the topmost thing: a tooltip if one is up, else the topmost dialog.
    if (event.key === 'Escape') {
        if (shown.length > 0) {
            event.preventDefault();
            closeTips(0);
        } else if (stack.length > 0) {
            event.preventDefault();
            closeTop();
        }
    }
});
window.addEventListener('hashchange', openFromAddress);

// Tooltips follow hover and keyboard focus, in the story and inside any dialog alike. A
// tooltip ignores closing for GRACE ms once shown, so the pointer can cross the gap to it; a
// ring in its corner counts that down. After that it stays for as long as the pointer is on it
// or on the term it describes. Terms inside a tooltip are links like any other and open
// tooltips of their own, each over the last. Touch has no hover: a tap goes straight to the sheet.
const GRACE = 2000;
// Open tooltips, outermost first. One at index n was opened from a term inside the one at n - 1
// (index 0: from the page or a dialog); `closing` is the timer that will close it.
const shown = [];

function tipLine(className, text) {
    const line = document.createElement('p');
    line.className = className;
    line.textContent = text;
    return line;
}

function closeTips(level) {
    while (shown.length > level) {
        const tip = shown.pop();
        clearTimeout(tip.closing);
        tip.target.removeAttribute('aria-describedby');
        tip.el.remove();
    }
}

function openTip(target, level, event) {
    const entry = library.get(keyOf(target));
    if (!entry) return;
    closeTips(level);
    const el = document.createElement('div');
    el.className = 'tip';
    el.id = `tip-${level}`;
    el.setAttribute('role', 'tooltip');
    el.dataset.kind = entry.dataset.kind;
    el.style.setProperty('--grace', `${GRACE}ms`);
    el.innerHTML = '<svg class="tip-timer" viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="6" pathLength="1"/></svg>';
    // An entry with no tooltip text of its own (a term) says in the tooltip what its sheet opens
    // with, links and all.
    const first = entry.content.firstElementChild;
    const lede = first?.classList.contains('lede') ? first : null;
    const text = tipLine('tip-text', entry.dataset.tip);
    if (lede && !entry.dataset.tip) text.replaceChildren(...Array.from(lede.childNodes, node => node.cloneNode(true)));
    el.append(tipLine('tip-kind', entry.dataset.eyebrow), tipLine('tip-title', entry.dataset.title));
    // A mention may carry a line of its own, said before the entry's words: the figure behind a word.
    if (target.dataset.note) el.append(tipLine('tip-note', target.dataset.note));
    el.append(text);
    tips.append(el);
    target.setAttribute('aria-describedby', el.id);
    shown.push({ el, target, since: performance.now(), closing: 0 });
    // A mention that wraps onto two lines is anchored on the line under the pointer.
    const rects = Array.from(target.getClientRects());
    const anchor = rects.find(r => event && r.left <= event.clientX && event.clientX <= r.right && r.top <= event.clientY && event.clientY <= r.bottom) ?? rects[0];
    const box = el.getBoundingClientRect();
    const margin = 8;
    const wide = document.documentElement.clientWidth - margin;
    let left, top;
    if (level > 0) {
        // Beside the tooltip it was opened from, so that one stays readable.
        const parent = shown[level - 1].el.getBoundingClientRect();
        left = parent.right + margin + box.width <= wide ? parent.right + margin : Math.max(margin, parent.left - margin - box.width);
        top = Math.min(Math.max(margin, anchor.top), document.documentElement.clientHeight - margin - box.height);
    } else {
        const above = anchor.top - box.height - margin;
        top = above >= margin ? above : anchor.bottom + margin;
        left = Math.min(Math.max(margin, anchor.left + anchor.width / 2 - box.width / 2), wide - box.width);
    }
    el.style.transform = `translate(${left}px, ${top}px)`;
}

// The pointer holds open the tooltips that lead to what is under it; the rest start closing,
// at once if their grace has run out and when it does if not.
function holdTips(held) {
    shown.forEach((tip, index) => {
        if (index < held) {
            clearTimeout(tip.closing);
            tip.closing = 0;
        } else if (!tip.closing) {
            // Closing a tooltip closes the ones opened from it; its own timer dies with it.
            tip.closing = setTimeout(() => closeTips(shown.indexOf(tip)), Math.max(0, tip.since + GRACE - performance.now()));
        }
    });
}

function pointerAt(node, event) {
    const holder = node?.closest?.('.tip');
    const mention = node?.closest?.(MENTION);
    // A tooltip is opened from a mention inside the one the pointer is in, or from the page.
    const level = holder ? shown.findIndex(tip => tip.el === holder) + 1 : 0;
    if (mention && !(shown[level]?.target === mention)) openTip(mention, level, event);
    holdTips(mention ? level + 1 : level);
}
document.addEventListener('pointerover', event => {
    if (event.pointerType !== 'touch') pointerAt(event.target, event);
});
document.documentElement.addEventListener('pointerleave', () => holdTips(0));
document.addEventListener('focusin', event => {
    const target = event.target.closest?.(MENTION);
    closeTips(0);
    if (target && !handingBack) openTip(target, 0);
});
document.addEventListener('focusout', () => closeTips(0));
document.addEventListener('scroll', () => closeTips(0), { capture: true, passive: true });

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
tocLinks.values().next().value?.setAttribute('aria-current', 'true');

// An address that names an entry opens it: a link to a fight or a life can be shared.
openFromAddress();

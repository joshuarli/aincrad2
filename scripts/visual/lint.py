"""lint: a headless sweep of a rendered history page for report and engine inconsistencies.

Python 3.9 standard library only; no browser. `vis lint` is the command; this module is what it runs.

The page is static HTML. Repeated markup is stored once in a bank of inert templates and named by
`<!--fN-->` markers (base 36); every entry the page opens is a `<template data-sheet="KEY">`; every
floor's front page is a `div.floor-panel > main.front`. The page's script expands the markers and
dresses each mention at runtime with where its person stands in the tab it is read in (a name's
tier, rank, medal and `data-gone`, copied from the tab's floor guide). This module does the same
expansion, parses each sheet and each tab's page once, and judges them with RULES. A rule is a
function from the loaded Page to Hits; each carries a one-line "why": the bug that made it.

A hit is a defect or a question for a human to triage as real, by design or a design choice; a rule
is added only for a bug found in real data, with that bug as its why.
"""
import collections, re, sys, time
from html.parser import HTMLParser
from pathlib import Path

BANK_OPEN = '<template id="report-fragments">'
MARKER = re.compile(r"<!--f([0-9a-z]+)-->")
VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"}
# Elements whose text is never read as prose on the page.
SILENT = {"script", "style", "title", "noscript"}
# Spans with only these classes continue the sentence around them; any other classed span is a cell.
INLINE_SPAN_CLASSES = {"ref", "quiet", "nowrap", "wrap", "accent"}
INLINE = {"a", "i", "em", "small", "abbr", "sup", "sub", "mark", "u", "m", "span"}
# Attributes whose value the page shows (a tooltip, a sheet's title, a directory row's score).
SHOWN_ATTRS = re.compile(r"data-(reveal|tip|eyebrow|score-.+)$|aria-label$")


class Node:
    __slots__ = ("tag", "attrs", "kids", "parent")

    def __init__(self, tag, attrs, parent):
        self.tag, self.attrs, self.kids, self.parent = tag, attrs, [], parent

    @property
    def classes(self):
        return set(self.attrs.get("class", "").split())

    def walk(self):
        """This node and every element under it, in document order."""
        stack = [self]
        while stack:
            node = stack.pop()
            yield node
            stack.extend(k for k in reversed(node.kids) if isinstance(k, Node))

    def ancestors(self):
        node = self.parent
        while node is not None:
            yield node
            node = node.parent

    def text(self, skip=frozenset()):
        """Everything read inside this element, whitespace collapsed, one space where a block or a cell ends;
        elements with a class in `skip` are links to other entries and are left out."""
        out = []
        _segment(self, out, skip)
        return " ".join(t for t, _ in out)

    def describe(self):
        cls = self.attrs.get("class")
        return self.tag + ("." + cls.replace(" ", ".") if cls else "")


class _Builder(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.root = Node("#root", {}, None)
        self.cur = self.root

    def handle_starttag(self, tag, attrs):
        node = Node(tag, {k: (v if v is not None else "") for k, v in attrs}, self.cur)
        self.cur.kids.append(node)
        if tag not in VOID:
            self.cur = node

    def handle_startendtag(self, tag, attrs):
        self.cur.kids.append(Node(tag, {k: (v if v is not None else "") for k, v in attrs}, self.cur))

    def handle_endtag(self, tag):
        node = self.cur
        while node is not None and node.tag != tag:
            node = node.parent
        if node is not None and node.parent is not None:
            self.cur = node.parent

    def handle_data(self, data):
        self.cur.kids.append(data)


class Surface:
    """One thing a reader opens: a sheet (`sheet KEY`) or a floor's page (`tab TAB`)."""

    def __init__(self, id, kind, root, attrs, tabs):
        self.id, self.kind, self.root, self.attrs, self.tabs = id, kind, root, attrs, tabs
        self._segments = None

    def segments(self):
        """[(text, element)]: the prose, cut where a block, a cell or a list item ends, plus the shown
        attributes (tooltips, directory scores) as segments of their own. `element` is where it stands."""
        if self._segments is None:
            out = []
            _segment(self.root, out)
            for el in self.root.walk():
                for name, value in el.attrs.items():
                    if SHOWN_ATTRS.search(name) and value.strip():
                        out.append((re.sub(r"\s+", " ", value).strip(), el))
            title = self.attrs.get("data-title", "").strip()
            if title:
                out.append((title, self.root))
            self._segments = out
        return self._segments


def _inline(el):
    if el.tag not in INLINE:
        return False
    if el.tag != "span":
        return True
    # A span placed by a style (an axis tick) is a cell of its own, not part of the sentence.
    if "style" in el.attrs or not el.classes <= INLINE_SPAN_CLASSES:
        return False
    # So is a span among nothing but spans in a div: a label and its value ("Pack", "9 of 8 places").
    parent = el.parent
    if parent is not None and parent.tag == "div":
        elements = [k for k in parent.kids if isinstance(k, Node)]
        words = any(isinstance(k, str) and k.strip() for k in parent.kids)
        return not (len(elements) >= 2 and not words and all(k.tag == "span" for k in elements))
    return True


def _segment(root, out, skip=frozenset()):
    buf = []
    where = [root]

    def flush():
        text = re.sub(r"\s+", " ", "".join(buf)).strip()
        if text:
            out.append((text, where[0]))
        buf.clear()

    def visit(node, block):
        for kid in node.kids:
            if isinstance(kid, str):
                if not buf:
                    where[0] = block
                buf.append(kid)
            elif kid.tag in SILENT or kid.tag == "template" or (skip and kid.classes & skip):
                continue
            elif _inline(kid):
                visit(kid, block)
            else:
                flush()
                visit(kid, kid)
                flush()

    visit(root, root)
    flush()


class Page:
    def __init__(self, path):
        html = Path(path).read_text(encoding="utf8")
        cut = html.find(BANK_OPEN)
        if cut < 0:
            fragments, body = [], html
        else:
            bank = html[cut + len(BANK_OPEN):]
            bank = bank[:bank.rfind("</template>")]
            pieces = bank.split("</template>")[:-1]
            fragments = [p[len("<template>"):] for p in pieces if p.startswith("<template>")]
            if len(fragments) != len(pieces) or any("<template" in f for f in fragments):
                raise SystemExit("lint: the fragment bank has a shape this reader does not know (a nested template)")
            body = html[:cut]
        for _ in range(16):
            if "<!--f" not in body:
                break
            body = MARKER.sub(lambda m: fragments[int(m.group(1), 36)], body)
        else:
            raise SystemExit("lint: fragment markers nest deeper than 16 levels")
        builder = _Builder()
        builder.feed(body)
        builder.close()
        self.root = builder.root
        self.surfaces = []
        self.tab_keys = []
        sheets = []
        for el in self.root.walk():
            if el.tag == "template" and "data-sheet" in el.attrs:
                sheets.append(el)
            elif el.tag == "div" and "data-floor-panel" in el.attrs:
                main = next((k for k in el.kids if isinstance(k, Node) and k.tag == "main"), None)
                if main is not None:
                    tab = el.attrs["data-floor-panel"]
                    self.tab_keys.append(tab)
                    self.surfaces.append(Surface(f"tab {tab}", "tab", main, {}, [tab]))
        stored = collections.Counter(el.attrs["data-sheet"] for el in sheets)
        for el in sheets:
            key = el.attrs["data-sheet"]
            floors = el.attrs.get("data-floors")
            # A sheet that differs by tab is stored once per group of tabs under one key; name the group.
            label = f"{key} [{floors}]" if stored[key] > 1 else key
            self.surfaces.append(Surface(f"sheet {label}", "sheet", el, el.attrs, floors.split() if floors else self.tab_keys))
        # Every entry the page can open, including the bare names stored beside the sheets.
        self.keys = {el.attrs["data-sheet"] for el in self.root.walk() if "data-sheet" in el.attrs}

    def sheets(self):
        return [s for s in self.surfaces if s.kind == "sheet"]


class Hit(collections.namedtuple("Hit", "surface evidence")):
    pass


def person_key(el):
    """The player a mention names ('p42'), or None. A link names it by data-ref, a repeated mention
    within a card (a span, no link) by data-of, a deferred one by data-deferred-ref."""
    key = el.attrs.get("data-ref") or el.attrs.get("data-of") or el.attrs.get("data-deferred-ref") or ""
    return key if re.fullmatch(r"p\d+", key) else None


# ---------------------------------------------------------------------------------------------
# Rules. Each is registered with a one-line why (the real bug it comes from) and returns Hits.

RULES = {}


def rule(name, why):
    def register(fn):
        RULES[name] = (why, fn)
        return fn
    return register


def snippet(text, start, end, pad=36):
    return ("..." if start > pad else "") + text[max(0, start - pad):end + pad].strip() + ("..." if end + pad < len(text) else "")


def number(text):
    return int(text.replace(",", ""))


# Sheets of engine mechanics and rules text are lean by design: bare permille scores, stat lines
# and repeated per-part boilerplate are not report prose.
MECHANICS_KINDS = {"glossary", "gear", "technique", "part", "doctrine", "move"}
# Sheets that list templated events or rows, where a phrase repeats because the rows do.
LEDGER_KINDS = {"battle", "directory", "record", "group"}
# A work or a why tells a chain of events of one kind about one subject (four people mourned them, four heard it), each row
# another person's act in the same words; the same row twice is `same_event_twice`'s, which still judges these.
CHAIN_KINDS = {"work", "why"}

UNGROUPED = re.compile(r"(?<![\w,.#/:+-])(\d{4,})(?![\w,.‰%]|\.\d)")


@rule("number_grouping", "'paid 1203 col for a Mesa Guard' beside '1,203 col': a figure of 1000 or more without thousands commas")
def number_grouping(page):
    hits = []
    for s in page.surfaces:
        if s.attrs.get("data-kind") in MECHANICS_KINDS:
            continue
        reported = set()
        for text, _ in s.segments():
            # A calculation line (permille factors, a stat before and after) is engine arithmetic.
            if any(c in text for c in "→×‰"):
                continue
            for m in UNGROUPED.finditer(text):
                before, after = text[max(0, m.start() - 3):m.start()], text[m.end():m.end() + 6]
                if before.rstrip().endswith("/") or after.lstrip().startswith("/"):
                    continue  # a gauge: 227 / 1000
                # A scale's own limit (karma runs to 1000, a skill is out of 1000) is not a figure to group.
                if m.group(1) == "1000" and not re.match(r"\s*(col|XP)\b", after):
                    continue
                if (m.group(1), after) not in reported:
                    reported.add((m.group(1), after))
                    hits.append(Hit(s.id, snippet(text, m.start(), m.end())))
    return hits


NOUN_AFTER_COUNT = re.compile(r"(?<![\w.,#/:+$-])(\d+(?:,\d{3})*)((?: (?:more|new|other|different|further))?) ([A-Za-z][a-z'’-]*)")


def _singular(word):
    if word.endswith("ies"):
        return word[:-3] + "y"
    if word.endswith(("ches", "shes", "xes", "sses")):
        return word[:-2]
    if word.endswith("s") and not word.endswith(("ss", "us", "is")):
        return word[:-1]
    return None


@rule("plural_agreement", "'and 1 more places', '1 deaths here', 'in 1 days', '1 hands': a count and its noun disagree")
def plural_agreement(page):
    # The page's own usage decides what is a plural: a word counts as plural if it follows a count of
    # two or more somewhere, and as having a singular if that form is a word of the page.
    words, after_many, after_one, found = collections.Counter(), collections.Counter(), collections.Counter(), []
    for s in page.surfaces:
        for text, _ in s.segments():
            words.update(w.lower() for w in re.findall(r"[A-Za-z][a-z'’-]*", text))
            for m in NOUN_AFTER_COUNT.finditer(text):
                n, w = number(m.group(1)), m.group(3).lower()
                (after_many if n >= 2 else after_one)[w] += 1
                if n in (1, 2) or n >= 2:
                    found.append((s, text, m, n, w))
    hits = []
    for s, text, m, n, w in found:
        single = _singular(w)
        if n == 1 and single and after_many[w] >= 2 and words[single] > 0 and len(w) > 3:
            hits.append(Hit(s.id, snippet(text, m.start(), m.end())))
        # "Severity 2 wound" and "Level 3 hunter" name a grade, not a count.
        elif n >= 2 and not text[:m.start()].rstrip().lower().endswith(("severity", "level", "grade", "tier", "rank", "stage", "floor", "day", "days")) \
                and not w.endswith("s") and after_one[w] >= 1 and any(after_many[p] >= 2 for p in (w + "s", w + "es", w[:-1] + "ies")):
            hits.append(Hit(s.id, snippet(text, m.start(), m.end())))
    return hits


ARTICLE = re.compile(r"(?<![\w'’])([Aa]n?) ([A-Za-z][\w'’-]*)")
# Words that sound against their first letter: "an hour", "a usual", "a one-armed".
VOWEL_LETTER_CONSONANT_SOUND = re.compile(r"^(u(s|ni|ti|ro|k)|one|once|eu|ew)", re.I)
CONSONANT_LETTER_VOWEL_SOUND = re.compile(r"^(hour|honest|honou?r|heir)", re.I)


@rule("article_agreement", "'Part of a ox body' (eight times on one creature kind): a/an against the next word's sound")
def article_agreement(page):
    hits = []
    for s in page.surfaces:
        for text, _ in s.segments():
            for m in ARTICLE.finditer(text):
                article, word = m.group(1).lower(), m.group(2)
                vowel = word[0].lower() in "aeiou"
                if article == "a" and vowel and not VOWEL_LETTER_CONSONANT_SOUND.match(word):
                    hits.append(Hit(s.id, snippet(text, m.start(), m.end())))
                elif article == "an" and not vowel and not CONSONANT_LETTER_VOWEL_SOUND.match(word):
                    hits.append(Hit(s.id, snippet(text, m.start(), m.end())))
    return hits


def _items(text):
    return [i.strip() for i in text.split(" · ")]


@rule("duplicate_entry", "Mio's Gifts row listed 'Steady hands I' twice: one entry twice in a list or a chip row")
def duplicate_entry(page):
    hits = []
    for s in page.surfaces:
        if s.attrs.get("data-kind") in ("battle", "directory"):
            continue
        for el in s.root.walk():
            if "chips" in el.classes:
                keys = [c.attrs.get("data-ref") or c.text() for c in el.kids if isinstance(c, Node)]
                for key, n in collections.Counter(keys).items():
                    if n > 1:
                        hits.append(Hit(s.id, f"chip row lists {key!r} {n} times"))
        # A list written as one line, "A I · B II · A I", in a fact's value or a definition.
        for text, el in s.segments():
            if " · " not in text:
                continue
            if not (el.tag == "dd" or "kv" in el.classes or (el.parent is not None and "kv" in el.parent.classes)):
                continue
            items = [i.lower() for i in _items(text)]
            for item, n in collections.Counter(items).items():
                if n > 1 and len(item) >= 4 and re.search(r"[a-z]{3}", item):
                    hits.append(Hit(s.id, f"{item!r} listed {n} times in: {text[:90]}"))
    return hits


def _day_span(text):
    nums = []
    for m in re.finditer(r"\b[Dd]ays? (\d+(?:\s*(?:,|and|to|[–-])\s*\d+)*)", text):
        nums += [int(x) for x in re.findall(r"\d+", m.group(1))]
    return (min(nums), max(nums)) if nums else None


def _named(page):
    """(regex of player names, regex of place names) from the sheets that title them."""
    people = {s.attrs["data-title"] for s in page.sheets() if s.attrs.get("data-kind") == "player" and s.attrs.get("data-title")}
    places = {s.attrs["data-title"] for s in page.sheets() if s.attrs.get("data-kind") == "location" and s.attrs.get("data-title")}

    def build(names):
        if not names:
            return None
        return re.compile(r"(?<![\w])(%s)(?![\w])" % "|".join(re.escape(n) for n in sorted(names, key=len, reverse=True)))
    return build(people), build(places)


def _event_units(surface):
    """Elements that tell one thing: a row, a list item, a paragraph, an article."""
    out = []
    for el in surface.root.walk():
        if el is surface.root:
            continue
        if el.tag == "article":
            out.append(el)
        elif "row" in el.classes or el.tag in ("li", "p"):
            if not any(("row" in n.classes or n.tag in ("li", "p")) for n in el.walk() if n is not el):
                out.append(el)
    return out


def _section(el):
    for a in el.ancestors():
        if a.tag in ("section", "template", "main"):
            return a


_CONTENT_STOP = frozenset("the a an of and to in at by for on with from that their they them was were is it its had has be as this who whom which".split())


@rule("same_event_twice", "the lead story retold as the first 'Also told' row; a death told on Hornet Cave as 'Fell here' and again as an event")
def same_event_twice(page):
    people, places = _named(page)
    hits = []
    for s in page.surfaces:
        kind = s.attrs.get("data-kind")
        if kind in MECHANICS_KINDS or kind == "battle":
            continue
        # A person's Life row and their Closest card tell the same breaks and mournings by design today; the accepted
        # player mocks drop the Closest prose, so lift this exemption once the player sheets are built to them.
        if kind == "player":
            continue
        units = []
        for el in _event_units(s):
            # The chips of a row link to the fights it stands in, not narration: the fight's creature is not a second telling.
            text = el.text(skip=frozenset({"chip", "fights"}))
            span = _day_span(text)
            ordered = tuple(w for w in re.findall(r"[a-z0-9']+", text.lower()) if w not in _CONTENT_STOP)
            content = (frozenset(ordered), ordered)
            units.append((el, text, span, content,
                          frozenset(people.findall(text)) if people else frozenset(),
                          frozenset(places.findall(text)) if places else frozenset(), _section(el)))
        for i, a in enumerate(units):
            for b in units[i + 1:]:
                if a[0] in b[0].ancestors() or b[0] in a[0].ancestors():
                    continue
                if a[6] is b[6]:
                    # Within one section: the same sentence twice (the same words, bar the little ones).
                    # In the same order: "A kept their word to B" and "B kept their word to A" are the two sides of one
                    # exchange, not one sentence twice.
                    # A route that comes back to a place says "Reached X" for it again, which is a second arrival.
                    if "Reached" in a[1]:
                        continue
                    if len(a[1]) >= 30 and re.search(r"\d", a[1]) and a[3] == b[3] and a[2] == b[2]:
                        hits.append(Hit(s.id, f"told twice in one list: {a[1][:100]}"))
                    continue
                # Across sections: the same people over the same days at the same place is one event told twice.
                # Only where that is a claim about the page: a front page, a place, a person (whose rows must also share a
                # verb); a ledger or a why sheet states beliefs and reasons around the same days on purpose.
                if s.kind != "tab" and kind not in ("location", "player"):
                    continue
                if not (a[2] and b[2] and a[2][0] <= b[2][1] and b[2][0] <= a[2][1]):
                    continue
                small, big = sorted((a[4], b[4]), key=len)
                if not small or not (small <= big and (len(small) >= 2 or small == big)):
                    continue
                if a[5] and b[5] and not (a[5] <= b[5] or b[5] <= a[5]):
                    continue
                # Two rows about one person on one day are one event only if they also share a word that is not a name
                # (a death 'Fell here' and the same death as an event, versus a death and the guild closing its store).
                if kind == "location" and not _shared_verb(a[1], b[1], people):
                    continue
                hits.append(Hit(s.id, f"{a[1][:80]!r} ~ {b[1][:80]!r}"))
    return hits


def _stems(text, people):
    """Words of five letters or more, names and digits aside, cut to their first five letters."""
    if people:
        text = people.sub(" ", text)
    return {w[:5] for w in re.findall(r"[a-z]{5,}", text.lower())} - {"their", "which", "where", "knows", "friend", "twice", "times"}


def _shared_verb(a, b, people):
    return bool(_stems(a, people) & _stems(b, people))


def _mention_blocks(root):
    """(text node, parent) for text that stands outside every mention: not in a link, a repeated-mention span or a deferred one."""
    stack = [(root, False)]
    while stack:
        node, inside = stack.pop()
        for kid in node.kids:
            if isinstance(kid, str):
                if not inside:
                    yield kid, node
            elif kid.tag in SILENT or kid.tag == "template":
                continue
            else:
                mention = kid.tag in ("a", "m", "button") or "data-of" in kid.attrs or "data-ref" in kid.attrs
                stack.append((kid, inside or mention))


@rule("dead_name_plain", "the lead story named the dead Kaito Hashimoto in plain text, without the dead styling a mention carries")
def dead_name_plain(page):
    dead = {s.attrs["data-title"] for s in page.sheets()
            if s.attrs.get("data-kind") == "player" and "data-gone" in s.attrs and s.attrs.get("data-title")}
    if not dead:
        return []
    names = re.compile(r"(?<![\w])(%s)(?![\w])" % "|".join(re.escape(n) for n in sorted(dead, key=len, reverse=True)))
    hits = []
    for s in page.surfaces:
        for text, parent in _mention_blocks(s.root):
            for m in names.finditer(text):
                hits.append(Hit(s.id, f"{m.group(1)} plain in <{parent.describe()}>: {snippet(text, m.start(), m.end())}"))
    return hits


@rule("tier_consistency", "56 of 100 people had two tiers between the front page and a floor tab: one person, one tier on every surface")
def tier_consistency(page):
    seen = collections.defaultdict(lambda: collections.defaultdict(set))
    for s in page.surfaces:
        for el in s.root.walk():
            key = person_key(el)
            if not key:
                continue
            if "data-tier" in el.attrs:
                seen[key][el.attrs["data-tier"]].add(s.id)
            elif el.tag == "a" and "ego-node" in el.classes:
                # The relationship drawing colours a node by tier with a class on its circle.
                for c in el.kids:
                    if isinstance(c, Node) and c.tag == "circle":
                        m = re.search(r"\bt(\d)\b", c.attrs.get("class", ""))
                        if m:
                            seen[key][m.group(1)].add(s.id)
    title = {s.attrs["data-sheet"]: s.attrs.get("data-title", "") for s in page.sheets()}
    hits = []
    for key in sorted(seen, key=lambda k: int(k[1:])):
        tiers = seen[key]
        if len(tiers) > 1:
            where = "; ".join(f"tier {t} on {', '.join(sorted(ids)[:2])}{' ...' if len(ids) > 2 else ''}" for t, ids in sorted(tiers.items()))
            hits.append(Hit("page", f"{key} {title.get(key, '')}: {where}"))
    return hits


@rule("dead_end_label", "footer 'Work and rankings' looked like a link and went nowhere; a link to an entry the page does not hold")
def dead_end_label(page):
    hits = []
    for s in page.surfaces:
        for el in s.root.walk():
            if "more" in el.classes and el.tag != "a":
                hits.append(Hit(s.id, f"<{el.describe()}> styled as a link, no target: {el.text()[:60]!r}"))
            elif el.tag == "a":
                ref = el.attrs.get("data-ref") or el.attrs.get("data-term")
                if ref:
                    if ref not in page.keys and not ref.startswith("section-"):
                        hits.append(Hit(s.id, f"link to {ref!r} ({el.text()[:40]!r}) opens nothing: no such entry"))
                elif not (el.attrs.get("href") or "data-chapter" in el.attrs or "data-shortcut" in el.attrs):
                    hits.append(Hit(s.id, f"<a> with no target: {el.text()[:60]!r}"))
    return hits


OF_FIGURE = re.compile(r"(?<![\w.,/#-])(\d[\d,]*) of (\d[\d,]*)(?![\d,])(?: (\w+))?")
HUNT_WON = re.compile(r"(\d[\d,]*) hunts?\b[^.;]{0,8}?(\d[\d,]*) (?:won|wins?)\b")
PEOPLE_COUNT = re.compile(r"(?<![\w.,/#-])(\d[\d,]*) (?:more )?(?:people|players|persons)\b")


@rule("impossible_figure", "'9 of 8 places'; '4 hunts · 76 won' (wins above hunts); more people than the world holds")
def impossible_figure(page):
    population = sum(1 for s in page.sheets() if s.attrs.get("data-kind") == "player")
    hits = []
    for s in page.surfaces:
        for text, _ in s.segments():
            for m in OF_FIGURE.finditer(text):
                # A pack carrying more than its places hold is told as "9 of 8 places" on purpose (the owner accepted
                # that wording over "over the 8 places it holds"); every other N of M must not run past M.
                if m.group(3) == "places":
                    continue
                if number(m.group(1)) > number(m.group(2)):
                    hits.append(Hit(s.id, snippet(text, m.start(), m.end())))
            for m in HUNT_WON.finditer(text):
                if number(m.group(2)) > number(m.group(1)):
                    hits.append(Hit(s.id, f"more won than hunts: {snippet(text, m.start(), m.end())}"))
            if population:
                for m in PEOPLE_COUNT.finditer(text):
                    if number(m.group(1)) > population:
                        hits.append(Hit(s.id, f"more people than the world's {population}: {snippet(text, m.start(), m.end())}"))
    return hits


SAID_VERB = re.compile(r"^(.+?) (?:hit|missed|grazed|struck|used|cast|tried|dodged|guarded|drank|ate|attacked|stung|bit|swung|threw|healed|fled|ran|took)\b")
FELL = re.compile(r"(?:^|[.:!?] )((?:The )?[^.:,]{1,50}?) fell\b")


def _moves(surface):
    """[(move number, its sentence element)] of a battle's log, in order."""
    out = []
    for el in surface.root.walk():
        if el.tag == "summary":
            n = next((k for k in el.walk() if k.tag == "span" and "n" in k.classes), None)
            said = next((k for k in el.walk() if "said" in k.classes), None)
            if n is not None and said is not None and n.text().isdigit():
                out.append((int(n.text()), said))
    return out


@rule("fallen_but_alive", "windwasps fell at move 19 and attacked at move 20; fallen windwasps drawn half full")
def fallen_but_alive(page):
    hits = []
    for s in page.sheets():
        if s.attrs.get("data-kind") != "battle":
            continue
        for card in s.root.walk():
            if card.tag == "div" and "card" in card.classes and (card.attrs.get("data-outcome") == "dead" or "data-gone" in card.attrs):
                for meter in card.walk():
                    if "meter" in meter.classes and "hp" in meter.classes:
                        # The bar is drawn from --share; the label keeps the figures the fighter fell with.
                        share = re.search(r"--share:\s*([\d.]+)", meter.attrs.get("style", ""))
                        if share and float(share.group(1)) > 0:
                            name = next((k.text() for k in card.walk() if "name" in k.classes), "?")
                            hits.append(Hit(s.id, f"{name} is shown fallen with a bar drawn {share.group(1)}% full ({meter.attrs.get('aria-label', '')})"))
        fell = {}
        for number_, said in _moves(s):
            text = said.text()
            m = SAID_VERB.match(text)
            actor = m.group(1).lower() if m else None
            if actor and actor in fell and fell[actor] < number_:
                hits.append(Hit(s.id, f"{m.group(1)!r} acts at move {number_}, after it fell at move {fell[actor]}"))
            for f in FELL.finditer(text):
                fell.setdefault(f.group(1).strip().lower(), number_)
    return hits


@rule("foreign_place_event", "an event of Town of Beginnings listed under 'What else happened here' on Hornet Cave")
def foreign_place_event(page):
    _, places = _named(page)
    if places is None:
        return []
    hits = []
    for s in page.sheets():
        if s.attrs.get("data-kind") != "location":
            continue
        own = s.attrs.get("data-title", "")
        for section in s.root.walk():
            heading = next((k for k in section.kids if isinstance(k, Node) and k.tag == "h2"), None) if section.tag == "section" else None
            if heading is None or not heading.text().startswith("What else happened"):
                continue
            for row in section.kids:
                if isinstance(row, Node) and row.tag != "h2" and "rest" not in row.classes:
                    named = set(places.findall(row.text()))
                    if named and own not in named:
                        hits.append(Hit(s.id, f"{own} lists an event at {', '.join(sorted(named))}: {row.text()[:90]}"))
    return hits


@rule("repeated_phrase", "'Part of a ox body' eight times on one creature kind; 'for 340 col' on six legs of one sale")
def repeated_phrase(page):
    hits = []
    for s in page.surfaces:
        kind = s.attrs.get("data-kind", "tab")
        if kind in MECHANICS_KINDS or kind in LEDGER_KINDS or kind in CHAIN_KINDS:
            continue
        counts = collections.Counter()
        for text in _prose(s.root):
            words = re.findall(r"§|[\w'’]+", text.lower())
            seen = set()
            for n in (4, 5):
                for i in range(len(words) - n + 1):
                    gram = tuple(words[i:i + n])
                    if gram not in seen:
                        seen.add(gram)
                        counts[gram] += 1
        kept = []  # [(count, words)]: overlapping grams of one count are one phrase
        for gram, n in sorted(counts.items(), key=lambda kv: (-kv[1], -len(kv[0]))):
            # "and 1 more" closes every capped list on a page; it repeats by construction, not by error
            real = [w for w in gram if w not in ("§", "and", "more") and not w.isdigit()]
            # Four words repeat by chance in a sheet that lists like things; a four-word phrase counts when it carries a figure.
            if n < 4 or len(real) < 2 or (len(gram) == 4 and not any(w.isdigit() for w in gram)):
                continue
            # A row template with its names in (every row of a list of deaths is "A fell to B in C") is made of mentions as
            # much as of words: the list repeats it by construction. A figure in it is what makes a repeat a finding.
            if gram.count("§") >= len(real) - 1 and not any(w.isdigit() for w in gram):
                continue
            kept = _merge_phrase(kept, n, list(gram))
        for n, words in kept:
            hits.append(Hit(s.id, f"{' '.join(words)!r} x{n}"))
    return hits


def _merge_phrase(kept, n, words):
    """Adds `words` (seen n times) to `kept`, joining it to a phrase of the same count it overlaps by three or more words."""
    for at, (n2, other) in enumerate(kept):
        if n2 != n:
            continue
        for a, b in ((other, words), (words, other)):
            for i in range(len(a)):
                tail = a[i:]
                if len(tail) >= 3 and b[:len(tail)] == tail:
                    kept[at] = (n, a[:i] + b)
                    return kept
        if " ".join(words) in " ".join(other):
            return kept
    return kept + [(n, words)]


def _prose(root):
    """Block texts with each mention of an entity replaced by one '§', so a phrase is what is said around names."""
    out, buf = [], []

    def flush():
        text = re.sub(r"\s+", " ", "".join(buf)).strip()
        if text:
            out.append(text)
        buf.clear()

    def visit(node):
        for kid in node.kids:
            if isinstance(kid, str):
                buf.append(kid)
            elif kid.tag in SILENT or kid.tag == "template":
                continue
            elif (kid.tag in ("a", "m") and ("data-ref" in kid.attrs or "data-deferred-ref" in kid.attrs)) or "data-of" in kid.attrs:
                buf.append(" § ")
            elif _inline(kid):
                visit(kid)
            else:
                flush()
                visit(kid)
                flush()
    visit(root)
    flush()
    return out


def run(page, names=None):
    """{rule: [Hit]} for the named rules (all by default), hits in page order."""
    unknown = set(names or ()) - set(RULES)
    if unknown:
        raise SystemExit(f"lint: no such rule: {', '.join(sorted(unknown))}; rules are {', '.join(RULES)}")
    out = {}
    for name, (why, fn) in RULES.items():
        if not names or name in names:
            # A tooltip repeated on every mention of a thing would report the same line again and again.
            out[name] = list(dict.fromkeys(fn(page)))
    return out


def report(results, as_json=False, limit=25, out=sys.stdout):
    """Prints the hits grouped by rule; returns the total count."""
    import json
    total = sum(len(h) for h in results.values())
    if as_json:
        json.dump({name: {"why": RULES[name][0], "hits": [{"sheet": h.surface, "evidence": h.evidence} for h in hits]}
                   for name, hits in results.items()}, out, indent=1, ensure_ascii=False)
        out.write("\n")
        return total
    for name, hits in results.items():
        by_surface = collections.OrderedDict()
        for hit in hits:
            by_surface.setdefault(hit.surface, []).append(hit.evidence)
        out.write(f"\n{name}: {len(hits)} hits on {len(by_surface)} surfaces  ({RULES[name][0]})\n")
        for shown, (surface, evidence) in enumerate(by_surface.items()):
            if limit and shown >= limit:
                out.write(f"  ... {len(by_surface) - limit} more surfaces (--limit 0 prints all, --json writes all)\n")
                break
            for line in evidence[:3] if limit else evidence:
                out.write(f"  {surface}: {line}\n")
            if limit and len(evidence) > 3:
                out.write(f"  {surface}: ... and {len(evidence) - 3} more\n")
    out.write(f"\nlint: {total} hits across {len(results)} rules\n")
    return total


def cli(path, names=None, as_json=False, limit=25):
    """Loads the page at `path`, runs the rules and prints the report; returns the number of hits."""
    started = time.monotonic()
    page = Page(path)
    loaded = time.monotonic()
    results = run(page, names)
    total = report(results, as_json=as_json, limit=limit)
    print(f"lint: {len(page.surfaces)} surfaces; parsed in {loaded - started:.1f}s, judged in {time.monotonic() - loaded:.1f}s", file=sys.stderr)
    return total

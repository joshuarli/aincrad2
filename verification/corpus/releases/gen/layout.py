#!/usr/bin/env python3
"""Field-layout inventory of the world pack prefix.

Reads the Rust type definitions (field names, order, primitive kinds, enum variant
payloads) and writes `Aincrad/Content/Layout.lean`: the postcard layout of every type
between the start of the world pack body and its `locations` list. This is an inventory of
layouts, not of any rule: no validation logic is read or copied.

usage: layout.py <repo-root> > verification/lean/Aincrad/Content/Layout.lean
"""
import re, sys, os
root = sys.argv[1]
src = {}
import glob
for p in [q for c in ('base','content','battle','story') for q in glob.glob(root + '/crates/%s/src/**/*.rs' % c, recursive=True)]:
    src[p] = open(p).read()
allsrc = '\n'.join(src.values())
strip_src = {}

def strip(t):
    t = re.sub(r'//[^\n]*', '', t)
    return t

ids = dict((m.group(1), m.group(2)) for m in re.finditer(r'define_id!\(\s*(\w+)\((\w+)\)\)', allsrc))
for m in re.finditer(r'define_id!\(\s*(?:///[^\n]*\n\s*)*(\w+)\((\w+)\)\)', allsrc):
    ids[m.group(1)] = m.group(2)

# Names defined in more than one crate: the file whose definition the packs use.
HINT = {'Phase': 'crates/battle/src/work.rs', 'PatternDef': 'crates/content/src/definitions.rs',
        'CastDef': 'crates/content/src/definitions.rs', 'Op': 'crates/battle/src/expr.rs'}
def scope(name):
    if name in HINT:
        return strip_src[os.path.join(root, HINT[name])] if os.path.join(root, HINT[name]) in strip_src else src[os.path.join(root, HINT[name])]
    return allsrc

def find_block(name):
    pats = (r'pub struct %s\s*\{' % name,
            r'definition!\(\s*(?:#\[[^\]]*\]\s*)*(?:///[^\n]*\n\s*)*%s\s*\{' % name)
    for pat in pats:
        text = scope(name)
        m = re.search(pat, text)
        if not m: continue
        i = m.end(); depth = 1; j = i
        while depth:
            c = text[j]
            depth += c == '{'; depth -= c == '}'; j += 1
        return strip(text[i:j-1])
    return None

def split_top(s):
    out=[]; d=0; cur=''
    for c in s:
        if c in '<([{': d+=1
        if c in '>)]}': d-=1
        if c==',' and d==0: out.append(cur); cur=''
        else: cur+=c
    if cur.strip(): out.append(cur)
    return out

def enum_variants(name):
    text = scope(name)
    m = re.search(r'(?:spelled|listed)!\(\s*(?:///[^\n]*\n\s*)*%s\s*\{([^}]*)\}' % name, text)
    if m:
        return [[] for _ in re.findall(r'=>', m.group(1))]
    m = re.search(r'pub enum %s\s*\{' % name, text)
    if not m: return None
    i=m.end(); depth=1; j=i
    while depth:
        c=text[j]; depth+=c=='{'; depth-=c=='}'; j+=1
    body=strip(text[i:j-1])
    body=re.sub(r'#\[[^\]]*\]', '', body)
    vs=[]
    for v in split_top(body):
        v=v.strip()
        if not v: continue
        v=re.sub(r'=\s*\d+','',v).strip()
        mm=re.match(r'(\w+)\s*(\((.*)\))?$', v, re.S)
        if mm:
            vs.append([t.strip() for t in split_top(mm.group(3))] if mm.group(3) else [])
            continue
        mm=re.match(r'(\w+)\s*\{(.*)\}$', v, re.S)
        if not mm: raise SystemExit('variant? %r in %s' % (v,name))
        fs=[]
        for f in split_top(mm.group(2)):
            f=f.strip()
            if not f: continue
            fs.append(re.sub(r'^\w+\s*:\s*','',f,count=1).strip())
        vs.append(fs)
    return vs

for m in re.finditer(r'pub struct (\w+Id)\(pub (\w+)\)', allsrc):
    ids.setdefault(m.group(1), m.group(2))
ids.setdefault('PartId', 'u8')  # declared by a macro the inventory does not read; `PartId(part as u8)` in the engine
aliases = dict(re.findall(r'pub type (\w+) = ([^;<]+);', allsrc))
emitted = {}
order = []
errors = []
def ty(t):
    t = t.strip()
    t = re.sub(r'^(?:a2_base|crate)::(?:\w+::)*', '', t)
    m = re.match(r'Box<(.*)>$', t, re.S)
    if m: return ty(m.group(1))
    if t in ('u8','i8'): return 'u8'
    if t=='bool': return 'bool'
    if t in ('u16','i16'): return '(var 16)'
    if t in ('u32','i32'): return '(var 32)'
    if t in ('u64','i64','usize'): return '(var 64)'
    if t=='String': return 'str'
    if t=='Permille': return '(var 16)'
    if t=='Signed': return '(var 16)'
    m=re.match(r'Vec<(.*)>$', t, re.S)
    if m: return '(vec %s)' % ty(m.group(1))
    m=re.match(r'Option<(.*)>$', t, re.S)
    if m: return '(opt %s)' % ty(m.group(1))
    m=re.match(r'\[(.*);\s*(\w+)\]$', t, re.S)
    if m:
        n=m.group(2)
        if not n.isdigit(): errors.append('array length '+t); return 'u8'
        return '(arr %s %s)' % (n, ty(m.group(1)))
    if t.startswith('(') and t.endswith(')'):
        parts=[p for p in split_top(t[1:-1]) if p.strip()]
        return '(tup [%s])' % ', '.join(ty(p) for p in parts)
    if t in aliases and t not in emitted: return ty(aliases[t])
    if t in ids:
        w = int(re.sub(r'\D','',ids[t]))
        return 'u8' if w == 8 else '(var %d)' % w
    if t in emitted:
        return t if emitted[t] is not None else '(ref "%s")' % t
    # enum?
    vs = enum_variants(t)
    if vs is not None:
        emitted[t]=None
        body = '(enum [%s])' % ', '.join('[%s]' % ', '.join(ty(x) for x in v) for v in vs)
        emitted[t]=body; order.append(t); return t
    b = find_block(t)
    if b is not None:
        emitted[t]=None
        fields=[]
        for f in split_top(b):
            f=f.strip()
            if not f: continue
            skip = '#[serde(skip' in f
            f=re.sub(r'#\[[^\]]*\]','',f).strip()
            f=re.sub(r'^pub\s+','',f)
            mm=re.match(r'(\w+)\s*:\s*(.*)$', f, re.S)
            if not mm: errors.append('field %r in %s' % (f[:40], t)); continue
            if skip: continue
            fields.append(ty(mm.group(2)))
        emitted[t]='(record [%s])' % ', '.join(fields)
        order.append(t); return t
    errors.append('unknown type '+t)
    return 'u8'

roots = ['TuningDef','AgentScoring','WorldPhysics','PopulationDef','MonsterDef','EncounterTableDef','PatternDef','BossDef','FloorDef','ItemKindDef','BattlePack']
for r in roots: ty(r)
print('-- Generated by verification/corpus/releases/gen/layout.py from the Rust type definitions.')
print('-- Layouts only: field order and encoding kinds. Do not edit by hand.')
print('import Aincrad.Content.Ty\nnamespace Aincrad.Content.Layout\nopen Ty\n')
for t in order:
    print('def %s : Ty := %s' % (t, emitted[t]))
print('def env : String → Option Ty')
for t in order: print('  | "%s" => some %s' % (t, t))
print('  | _ => none')
print('end Aincrad.Content.Layout')
if errors:
    sys.stderr.write('\n'.join(errors)+'\n'); sys.exit(1)

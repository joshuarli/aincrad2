import re, sys
def blocks(text):
    pat = re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n', re.S)
    return pat
def resolve_tsv(ours, base, theirs):
    def parse(s):
        d={}; order=[]
        for l in s.split('\n'):
            if not l: continue
            c=l.split('\t'); d[c[0]]=c; order.append(c[0])
        return d, order
    od, oo = parse(ours); bd, bo = parse(base); td, to = parse(theirs)
    out=[]
    for k in oo + [k for k in to if k not in od]:
        if k in od and k in td:
            oc, tc = od[k], td[k]
            if oc == tc: row = oc
            elif bd.get(k) == oc: row = tc
            elif bd.get(k) == tc: row = oc
            else:
                row = list(oc)
                fo = set(x for x in oc[2].split(',') if x); ft = set(x for x in tc[2].split(',') if x)
                row[2] = ','.join(sorted(fo|ft, key=int))
        elif k in od:
            if k in bd and k not in td: continue
            row = od[k]
        else:
            if k in bd and k not in od: continue
            row = td[k]
        out.append('\t'.join(row))
    return '\n'.join(out)+'\n'
def resolve_kdl(ours, base, theirs):
    q = re.compile(r'"([^"]*)"')
    ot, bt, tt = q.findall(ours), q.findall(base), q.findall(theirs)
    add = [x for x in tt if x not in bt and x not in ot]
    if not add: return ours
    # append additions before end of the line's quoted list
    line = ours.rstrip('\n')
    return line + ' ' + ' '.join('"%s"' % a for a in add) + '\n' if not re.search(r'(\w+=|\)|\{)\s*$', line) else None
path, mode = sys.argv[1], sys.argv[2]
text = open(path).read()
pat = blocks(text)
def sub(m):
    o,b,t = m.group(1), m.group(2), m.group(3)
    r = resolve_tsv(o,b,t) if mode=='tsv' else resolve_kdl(o,b,t)
    if r is None: raise SystemExit('kdl line has trailing tokens; resolve by hand')
    return r
new = pat.sub(sub, text)
open(path,'w').write(new)
print(path, 'resolved', len(pat.findall(text)), 'blocks')

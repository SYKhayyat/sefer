import re, glob, os, json, sys

ROOT = '~/.cache/ksav-crew/w-gsurf'
SHELL = os.path.join(ROOT, 'girsa/app/src-tauri/src')
FILES = [
    'buffer.rs', 'chain.rs', 'cite.rs', 'corrections.rs', 'desks.rs',
    'export.rs', 'following.rs', 'luach.rs', 'mefarshim.rs', 'panes.rs',
    'people.rs', 'proof.rs', 'questions.rs', 'queue.rs', 'report.rs',
    'scans.rs', 'updates.rs', 'yours.rs',
]

def split_top(text, sep=','):
    parts=[]; at=0; lvl=0; i=0
    while i < len(text):
        ch=text[i]
        if ch in '<([{': lvl+=1
        elif ch in '>)]}': lvl-=1
        elif ch==sep and lvl==0:
            parts.append(text[at:i]); at=i+1
        i+=1
    parts.append(text[at:])
    return parts

def strip_option(t):
    t=t.strip()
    if not t.startswith('Option<') or not t.endswith('>'):
        return None
    # verify the first '<' closes at the final '>'
    depth=0
    for i,ch in enumerate(t):
        if ch=='<': depth+=1
        elif ch=='>':
            depth-=1
            if depth==0:
                if i != len(t)-1:
                    return None
                return t[len('Option<'):-1].strip()
    return None

def find_signature(text, attr_end):
    m = re.compile(r'\s*(?:pub(?:\s*\([^)]*\))?\s+)?(?:async\s+)?fn\s+([a-z0-9_]+)\s*\(').match(text, attr_end)
    if not m:
        raise Exception('no fn after attr at %d: %r' % (attr_end, text[attr_end:attr_end+100]))
    name = m.group(1)
    open_i = m.end()-1
    depth=0; i=open_i
    while i < len(text):
        if text[i]=='(': depth+=1
        elif text[i]==')':
            depth-=1
            if depth==0:
                break
        i+=1
    close_i = i
    inside = text[open_i+1:close_i]
    params=[]
    for part in split_top(inside):
        p = re.sub(r'//[^\n]*', '', part).strip()
        if not p: continue
        if ':' not in p: raise Exception('param without colon: %r' % p)
        k,t = p.split(':',1)
        params.append((k.strip(), ' '.join(t.split())))
    rest = text[close_i+1:]
    rm = re.match(r'\s*->\s*', rest)
    ret = '()'
    if rm:
        # return type runs to the '{' that opens the body, ignoring braces in generics? types have none
        depth=0; j=rm.end(); start=j
        while j < len(rest):
            ch=rest[j]
            if ch in '<([': depth+=1
            elif ch in '>)]': depth-=1
            elif ch=='{' and depth==0:
                ret=' '.join(rest[start:j].split()); break
            j+=1
    return name, params, ret, m.start(), close_i

def make_macro(name, family, mode, params):
    req=[]; opt=[]
    for k,t in params:
        if k == 'shared':
            if not t.startswith("tauri::State"):
                raise Exception('shared param of unexpected type %s in %s' % (t,name))
            continue
        if 'AppHandle' in t or 'Window' in t or 'Channel' in t:
            raise Exception('framework param %s in %s' % (t,name))
        inner = strip_option(t)
        if inner is not None:
            opt.append('%s: %s' % (k, inner))
        else:
            req.append('%s: %s' % (k, t))
    lines = []
    lines.append('service! {')
    lines.append('    %s_service, "%s", "%s",' % (name, name, family))
    lines.append('    %s: %s,' % (mode, name))
    if req:
        lines.append('    required { %s }' % ', '.join(req))
    else:
        lines.append('    required { }')
    if opt:
        lines.append('    optional { %s }' % ', '.join(opt))
    else:
        lines.append('    optional { }')
    lines.append('}')
    return '\n'.join(lines)

def process_file(path):
    family = os.path.splitext(os.path.basename(path))[0]
    text = open(path).read()
    attrs=[]
    for m in re.finditer(r'^[ \t]*#\[tauri::command[^\]]*\]', text, re.M):
        attrs.append((m.start(), m.end()))
    if not attrs:
        return []
    lines = text.splitlines(keepends=True)
    line_starts=[]; pos=0
    for l in lines:
        line_starts.append(pos); pos+=len(l)
    def line_of(pos):
        import bisect
        return bisect.bisect_right(line_starts, pos)-1
    edits=[]  # (line_index_remove, insert_line_index, text_to_insert)
    services=[]
    for start,end in attrs:
        # skip doc comments immediately above the attribute line
        li = line_of(start)
        doc_start = li
        j = li-1
        while j >= 0 and lines[j].strip().startswith('///'):
            doc_start = j
            j -= 1
        name, params, ret, fn_start, close_i = find_signature(text, end)
        has_shared = any(k=='shared' for k,t in params)
        is_result = ret.startswith('Result<')
        if has_shared and is_result:
            mode='call'
        elif not has_shared and is_result:
            mode='bare'
        elif not has_shared and not is_result:
            mode='plain'
        else:
            raise Exception('unexpected shared non-Result %s in %s' % (name, path))
        block = make_macro(name, family, mode, params)
        edits.append((li, doc_start, block))
        services.append({
            'name': name,
            'family': family,
            'mode': mode,
            'params': [{'name': k, 'optional': strip_option(t) is not None,
                        'rust': strip_option(t) if strip_option(t) is not None else t}
                       for k,t in params if k != 'shared'],
        })
    # apply edits from bottom to top
    for li, insert_at, block in sorted(edits, key=lambda x: x[0], reverse=True):
        # remove attribute line
        del lines[li]
        # insertion index was computed before deletion; if insert_at > li? doc_start <= li.
        ins = insert_at  # since insert_at <= li, deletion at li doesn't affect index < li
        if insert_at == li:
            # attribute had no doc above; insert where it was (index li now next line)
            ins = li
        lines.insert(ins, block + '\n\n')
    open(path, 'w').write(''.join(lines))
    return services

all_services=[]
for f in FILES:
    p=os.path.join(SHELL, 'commands', f)
    got=process_file(p)
    print(f, len(got))
    all_services.extend(got)
print('total', len(all_services))
json.dump(all_services, open('~/.cache/ksav-crew/gsurf-services.json','w'), indent=2, ensure_ascii=False)

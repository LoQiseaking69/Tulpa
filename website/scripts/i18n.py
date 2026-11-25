#!/usr/bin/env python3
"""Locale coverage for the Tulpa website (build-time translations, see build.mjs).

  python3 website/scripts/i18n.py           report untranslated page text and missing keys (exit 1 if any)
  python3 website/scripts/i18n.py --tag     tag untranslated text blocks in src/pages/*.html with data-t
                                            and write the English into src/i18n/en.json

Every visible text block in a page fragment carries data-t="<page>.<key>" (or sits inside one, or
under translate="no", <pre>, <code>). src/i18n/<lang>.json holds { ui, pages, docs } for
zh, es, fr and ar; every key in en.json must exist in each. Translations keep {{placeholders}}
and markup.
"""
import glob, json, os, re, sys
from bs4 import BeautifulSoup, Comment, NavigableString, Tag

SITE = os.path.abspath(os.path.join(os.path.dirname(__file__), '..'))
os.chdir(SITE)
LANGS = ('zh', 'es', 'fr', 'ar')
INLINE = {'a', 'strong', 'em', 'b', 'i', 'span', 'code', 'small', 'br', 'abbr', 'sup', 'sub', 'u', 'mark', 'kbd', 'time', 'svg', 'path', 'img'}
SKIP = {'script', 'style', 'pre', 'code', 'noscript', 'template', 'svg'}
LETTER = re.compile(r'[^\W\d_]', re.U)


def load(lang):
    p = f'src/i18n/{lang}.json'
    return json.load(open(p, encoding='utf-8')) if os.path.exists(p) else {}


def flat(d, pre=''):
    out = {}
    for k, v in d.items():
        if isinstance(v, dict):
            out.update(flat(v, f'{pre}{k}.'))
        else:
            out[f'{pre}{k}'] = v
    return out


def exempt(node):
    for p in node.parents:
        if isinstance(p, Tag) and (p.name in SKIP or p.get('translate') == 'no' or p.has_attr('data-t')):
            return True
    return False


def needs(t):
    if isinstance(t, Comment) or not isinstance(t, NavigableString):
        return False
    s = re.sub(r'\{\{[^}]*\}\}', '', ' '.join(t.split()))
    return bool(s.strip()) and bool(LETTER.search(s)) and not exempt(t)


def mixed(el):
    return el.find(attrs={'data-t': True}) is not None or any(isinstance(c, Tag) and c.name not in INLINE for c in el.descendants)


def block_for(t):
    chain, el = [], t.parent
    while el is not None and el.name in INLINE and el.parent is not None and el.parent.name != '[document]':
        chain.append(el)
        el = el.parent
    if el is not None and el.name != '[document]' and not mixed(el):
        return el
    for inl in reversed(chain):
        if not mixed(inl):
            return inl
    return None


def inner(el):
    return re.sub(r'\s+', ' ', el.decode_contents()).strip()


def slug(text, used):
    words = re.findall(r'[a-z0-9]+', re.sub(r'<[^>]+>|\{\{[^}]*\}\}', ' ', text).lower())[:5] or ['text']
    base = '_'.join(words)[:40].strip('_') or 'text'
    k, n = base, 2
    while k in used:
        k, n = f'{base}_{n}', n + 1
    return k


def scan(f, en=None, tag=False):
    src = open(f, encoding='utf-8').read()
    m = re.match(r'(<!--\s*\{.*?\}\s*-->\s*)', src, re.S)
    head = m.group(1) if m else ''
    body = src[len(head):]
    soup = BeautifulSoup(body, 'html.parser')
    loose, blocks = [], []
    for t in soup.find_all(string=True):
        if not needs(t):
            continue
        el = block_for(t)
        if el is None:
            loose.append(' '.join(t.split())[:80])
        elif not any(b is el for b in blocks):
            blocks.append(el)
    if not tag:
        return loose, blocks
    page = os.path.basename(f)[:-5].replace('-', '_')
    sect = en.setdefault('pages', {}).setdefault(page, {})
    by_text = {v: k for k, v in sect.items()}
    lines = body.split('\n')
    offs = [0]
    for ln in lines:
        offs.append(offs[-1] + len(ln) + 1)
    edits = []
    for el in blocks:
        val = inner(el)
        key = by_text.get(val) or slug(val, sect)
        sect[key] = val
        by_text[val] = key
        pos = offs[el.sourceline - 1] + el.sourcepos
        assert body[pos] == '<'
        edits.append((pos + 1 + len(el.name), f' data-t="{page}.{key}"'))
    for pos, ins in sorted(edits, reverse=True):
        body = body[:pos] + ins + body[pos:]
    open(f, 'w', encoding='utf-8').write(head + body)
    return loose, blocks


def main():
    pages = sorted(glob.glob('src/pages/*.html'))
    en = load('en')
    if '--tag' in sys.argv:
        for f in pages:
            scan(f, en, tag=True)
        json.dump(en, open('src/i18n/en.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=2)
        open('src/i18n/en.json', 'a').write('\n')
    problems = []
    for f in pages:
        loose, blocks = scan(f)
        problems += [f'{f}: text needs a data-t wrapper: "{t}"' for t in loose]
        problems += [f'{f}:{b.sourceline}: untranslated <{b.name}>: "{inner(b)[:70]}"' for b in blocks]
        src = open(f, encoding='utf-8').read()
        for k in re.findall(r'data-t="([^"]+)"', src):
            if 'pages.' + k not in flat(en):
                problems.append(f'{f}: en.json lacks pages.{k}')
    E = flat(en)
    for lang in LANGS:
        L = flat(load(lang))
        for k, v in E.items():
            t = L.get(k)
            if t is None or (isinstance(t, str) and not t.strip()):
                problems.append(f'{lang}.json is missing "{k}"')
            elif isinstance(v, str) and sorted(re.findall(r'\{\{[^}]+\}\}', v)) != sorted(re.findall(r'\{\{[^}]+\}\}', t)):
                problems.append(f'{lang}.json "{k}" changes the {{{{placeholders}}}}')
    for p in problems:
        print(p)
    print(f'{len(problems)} problem(s) across {len(pages)} pages and {len(LANGS)} locales')
    sys.exit(1 if problems else 0)


if __name__ == '__main__':
    main()

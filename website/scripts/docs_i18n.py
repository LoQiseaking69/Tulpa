#!/usr/bin/env python3
"""Translated documentation helper.

Translations live in src/i18n/docs/<lang>/<slug>.md. Each fenced code block from the
English source is written as a marker, ⟦CODE n⟧, and the build copies block n back in,
so code is never retyped. Headings must stay in the same order and number as English,
because the build gives them the English anchors.

  python3 scripts/docs_i18n.py extract <slug>   # English source with code markers
  python3 scripts/docs_i18n.py split <file>     # split a ==== <lang> ==== bundle into files
  python3 scripts/docs_i18n.py check            # validate every translation; report coverage
"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SITE = os.path.dirname(HERE)
REPO = os.path.dirname(SITE)
SRC = os.path.join(SITE, 'src')
LANGS = ['zh', 'es', 'fr', 'ar']
FENCE = re.compile(r'^(`{3,}|~{3,})[^\n]*\n.*?^\1[ \t]*$', re.M | re.S)
MARK = re.compile(r'⟦CODE (\d+)⟧')


def pages():
    for sec in json.load(open(os.path.join(SRC, 'docs/_nav.json'))):
        for p in sec['pages']:
            if p.get('repo'):
                yield p['slug'], os.path.join(REPO, p['repo'])
            elif p.get('file'):
                yield p['slug'], os.path.join(SRC, 'docs', p['file'])


def source(slug):
    return dict(pages())[slug]


def headings(md):
    body = FENCE.sub('', md)
    return [m.group(1) for m in re.finditer(r'^(#{2,6})\s', body, re.M)]


def extract(slug):
    md = open(source(slug)).read()
    n = iter(range(10 ** 6))
    sys.stdout.write(FENCE.sub(lambda m: f'⟦CODE {next(n)}⟧', md))


def split(bundle):
    text = open(bundle).read()
    slug = os.path.basename(bundle).split('.')[0]
    parts = re.split(r'^==== (zh|es|fr|ar) ====\s*$', text, flags=re.M)
    for lang, body in zip(parts[1::2], parts[2::2]):
        out = os.path.join(SRC, 'i18n/docs', lang, slug + '.md')
        os.makedirs(os.path.dirname(out), exist_ok=True)
        open(out, 'w').write(body.strip('\n') + '\n')
        print('wrote', os.path.relpath(out, SITE))


def check():
    problems, done = 0, {l: 0 for l in LANGS}
    all_pages = list(pages())
    for slug, src in all_pages:
        en = open(src).read()
        nblocks, hs = len(FENCE.findall(en)), headings(en)
        for lang in LANGS:
            f = os.path.join(SRC, 'i18n/docs', lang, slug + '.md')
            if not os.path.exists(f):
                continue
            tr = open(f).read()
            marks = sorted(int(x) for x in MARK.findall(tr))
            if marks != list(range(nblocks)):
                problems += 1
                print(f'{lang}/{slug}.md: code markers {marks} != 0..{nblocks - 1}')
            if headings(tr) != hs:
                problems += 1
                print(f'{lang}/{slug}.md: headings {headings(tr)} != {hs}')
            if FENCE.search(tr):
                problems += 1
                print(f'{lang}/{slug}.md: contains a literal code fence; use ⟦CODE n⟧')
            done[lang] += 1
    print('coverage:', ', '.join(f'{l} {done[l]}/{len(all_pages)}' for l in LANGS))
    print(f'{problems} problem(s)')
    return problems


if __name__ == '__main__':
    cmd = sys.argv[1] if len(sys.argv) > 1 else 'check'
    if cmd == 'extract':
        extract(sys.argv[2])
    elif cmd == 'split':
        split(sys.argv[2])
    else:
        sys.exit(1 if check() else 0)

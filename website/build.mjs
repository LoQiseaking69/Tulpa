#!/usr/bin/env node
// Static site generator for the Tulpa & .RAV IDE site.
//   node build.mjs            build into _site/
//   node build.mjs --serve    build, serve on :8080 and rebuild on change
import fs from 'node:fs';
import path from 'node:path';
import http from 'node:http';
import { fileURLToPath } from 'node:url';
import { Marked } from 'marked';
import hljs from 'highlight.js/lib/common';
import powershell from 'highlight.js/lib/languages/powershell';
import tulpa from './scripts/tulpa-hljs.mjs';
import { parse as parseHtml } from 'node-html-parser';

const ROOT = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.join(ROOT, '..');          // the Tulpa checkout this site lives in
const SRC = path.join(ROOT, 'src');
const OUT = path.join(ROOT, '_site');
hljs.registerLanguage('tulpa', tulpa);
hljs.registerLanguage('powershell', powershell);

const read = (p) => fs.readFileSync(p, 'utf8');
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const slugify = (s) => s.toLowerCase().replace(/<[^>]+>/g, '').replace(/&[a-z]+;/g, '').replace(/[`'"]/g, '')
  .replace(/[^a-z0-9À-￿]+/g, '-').replace(/^-+|-+$/g, '');

function writeOut(rel, content) {
  const p = path.join(OUT, rel);
  fs.mkdirSync(path.dirname(p), { recursive: true });
  fs.writeFileSync(p, content);
}
function copyDir(from, to) {
  fs.mkdirSync(to, { recursive: true });
  for (const e of fs.readdirSync(from, { withFileTypes: true })) {
    const a = path.join(from, e.name), b = path.join(to, e.name);
    e.isDirectory() ? copyDir(a, b) : fs.copyFileSync(a, b);
  }
}

export function highlight(code, lang) {
  lang = (lang || '').toLowerCase();
  if (lang === 'rav' || lang === 'tlp') lang = 'tulpa';
  if (lang === 'text' || lang === 'txt' || lang === 'console' || lang === 'mermaid') return esc(code);
  if (lang && hljs.getLanguage(lang)) return hljs.highlight(code, { language: lang, ignoreIllegals: true }).value;
  return esc(code);
}

function codeBlock(code, lang, title) {
  const label = { tulpa: 'Tulpa', rav: 'Tulpa', bash: 'Shell', sh: 'Shell', text: 'Output', json: 'JSON', toml: 'TOML',
    yaml: 'YAML', yml: 'YAML', xml: 'XML', python: 'Python', rust: 'Rust', lua: 'Lua', powershell: 'PowerShell' }[lang] || (lang || '').toUpperCase();
  const cls = lang === 'text' ? ' is-output' : '';
  return `<div class="code${cls}"><div class="code-head"><span>${esc(title || label)}</span><button class="copy" type="button" aria-label="Copy code">Copy</button></div>` +
    `<pre><code class="hljs language-${esc(lang || 'plain')}">${highlight(code.replace(/\n$/, ''), lang)}</code></pre></div>`;
}

// ---------------------------------------------------------------- config & nav
const config = JSON.parse(read(path.join(ROOT, 'site.config.json')));

// ---------------------------------------------------------------- languages
// English is the source. zh, es, fr and ar are built into /<lang>/ from src/i18n/<lang>.json:
//   ui.*            site chrome (nav, footer, search, docs furniture)
//   pages.<page>.*  every [data-t] block in src/pages/<page>.html (scripts/i18n.py keeps them in sync)
//   meta.<page>.*   page title and description
//   docs.*          docs sidebar section and page titles (doc bodies stay in English)
const LANGS = ['en', 'zh', 'es', 'fr', 'ar'];
const LANG_LABEL = { en: 'English', zh: '中文', es: 'Español', fr: 'Français', ar: 'العربية' };
const I18N = Object.fromEntries(LANGS.map((l) => [l, JSON.parse(read(path.join(SRC, 'i18n', `${l}.json`)))]));
const pick = (obj, key) => key.split('.').reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), obj);
// t(lang, 'ui.search', 'Search') -> translation, else English from en.json, else the fallback given
const t = (lang, key, fallback) => pick(I18N[lang], key) ?? pick(I18N.en, key) ?? fallback ?? key;
const dirOf = (lang) => (lang === 'ar' ? 'rtl' : 'ltr');
const langDir = (lang) => (lang === 'en' ? '' : `${lang}/`);
const nav = JSON.parse(read(path.join(SRC, 'docs/_nav.json')));
const docPages = nav.flatMap((s) => s.pages.map((p) => ({ ...p, section: s.section })));
// site docs by file name, and repo docs by their path in the Tulpa tree
const docSlugByFile = new Map();
const docSlugByRepoPath = new Map();
for (const p of docPages) {
  if (p.file) docSlugByFile.set(p.file, p.slug);
  if (p.repo) docSlugByRepoPath.set(p.repo, p.slug);
}

// ---------------------------------------------------------------- markdown
function makeMarked(ctx) {
  const m = new Marked({ gfm: true });
  m.use({
    renderer: {
      heading({ tokens, depth }) {
        const html = this.parser.parseInline(tokens);
        if (depth === 1) { ctx.title ??= html.replace(/<[^>]+>/g, ''); return ''; }
        let id = slugify(html) || 'section';
        const n = (ctx.ids.get(id) || 0); ctx.ids.set(id, n + 1); if (n) id += '-' + n;
        // translated docs keep the English anchors so deep links work in every language
        if (ctx.forceIds && ctx.forceIds[ctx.hn]) id = ctx.forceIds[ctx.hn];
        ctx.hn++; (ctx.allIds ||= []).push(id);
        if (depth <= 3) ctx.toc.push({ depth, id, text: html.replace(/<[^>]+>/g, '') });
        ctx.paras.push(html.replace(/<[^>]+>/g, ''));
        return `<h${depth} id="${id}"><a class="anchor" href="#${id}" aria-hidden="true">#</a>${html}</h${depth}>\n`;
      },
      code({ text, lang }) { return codeBlock(text, (lang || '').split(/\s/)[0]); },
      table(token) {
        let h = '<div class="table-wrap"><table><thead><tr>';
        token.header.forEach((c, i) => { h += `<th${token.align[i] ? ` style="text-align:${token.align[i]}"` : ''}>${this.parser.parseInline(c.tokens)}</th>`; });
        h += '</tr></thead><tbody>';
        for (const row of token.rows) {
          h += '<tr>' + row.map((c, i) => `<td${token.align[i] ? ` style="text-align:${token.align[i]}"` : ''}>${this.parser.parseInline(c.tokens)}</td>`).join('') + '</tr>';
        }
        return h + '</tbody></table></div>\n';
      },
      link({ href, title, tokens }) {
        const text = this.parser.parseInline(tokens);
        const r = rewriteHref(href, ctx);
        const ext = /^https?:/.test(r) ? ' target="_blank" rel="noopener"' : '';
        return `<a href="${esc(r)}"${title ? ` title="${esc(title)}"` : ''}${ext}>${text}</a>`;
      },
      image({ href, title, text }) {
        return `<figure class="shot"><img src="${esc(href)}" alt="${esc(text)}" loading="lazy"${title ? ` title="${esc(title)}"` : ''}>${text ? `<figcaption>${esc(text)}</figcaption>` : ''}</figure>`;
      },
      blockquote({ tokens }) {
        let body = this.parser.parse(tokens);
        const m = body.match(/^<p>\[!(NOTE|TIP|WARNING|IMPORTANT|CAUTION)\]\s*/);
        if (!m) return `<blockquote>${body}</blockquote>`;
        body = body.replace(m[0], '<p>');
        const kind = m[1].toLowerCase();
        return `<div class="callout callout-${kind}"><div class="callout-title">${m[1][0] + m[1].slice(1).toLowerCase()}</div>${body}</div>`;
      },
      paragraph({ tokens }) {
        const html = this.parser.parseInline(tokens);
        ctx.paras.push(html.replace(/<[^>]+>/g, ''));
        if (/^<figure[^]*<\/figure>$/.test(html.trim())) return html + '\n';
        return `<p>${html}</p>\n`;
      }
    }
  });
  return m;
}

function rewriteHref(href, ctx) {
  if (!href || /^(https?:|mailto:|#)/.test(href)) return href;
  const [file, hash] = href.split('#');
  const tail = hash ? '#' + hash : '';
  if (ctx.repoPath) {
    // a page read from the Tulpa tree: resolve against its location in the repo
    const rel = path.posix.normalize(path.posix.join(path.posix.dirname(ctx.repoPath), file));
    const slug = docSlugByRepoPath.get(rel);
    if (slug) return `${slug}.html${tail}`;
    return `${config.tulpa.repo}/${/\.[a-z]+$/i.test(rel) ? 'blob' : 'tree'}/main/${rel}${tail}`;
  }
  const base = file.replace(/^\.\//, '');
  if (base.endsWith('.md')) {
    const slug = docSlugByFile.get(base) || docPages.find((p) => `${p.slug}.md` === base)?.slug;
    if (slug) return `${slug}.html${tail}`;
  }
  return href;
}

// ---------------------------------------------------------------- translated docs
// Translations replace every fenced code block with a marker, ⟦CODE n⟧, so code is never retyped:
// the build copies block n from the English source back in.
const FENCE = /^(`{3,}|~{3,})[^\n]*\n[\s\S]*?^\1[ \t]*$/gm;
function docCodeBlocks(md) { return md.match(FENCE) || []; }
function mergeDocCode(enMd, trMd) {
  const blocks = docCodeBlocks(enMd);
  const used = new Set();
  const out = trMd.replace(/⟦CODE (\d+)⟧/g, (m, n) => { used.add(+n); return blocks[+n] ?? m; });
  return used.size === blocks.length && [...used].every((n) => n < blocks.length) ? out : null;
}
function headingIds(rendered) { return rendered.allIds || []; }

function renderMarkdown(md, repoPath, forceIds = null) {
  const ctx = { toc: [], ids: new Map(), text: [], paras: [], title: null, repoPath, forceIds, hn: 0 };
  const html = makeMarked(ctx).parse(md);
  // index everything readable, including tables, lists and code, for search
  ctx.text = [html.replace(/<(script|style)[^]*?<\/\1>/g, ' ').replace(/<[^>]+>/g, ' ')
    .replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, '&')];
  return { ...ctx, html };
}

// ---------------------------------------------------------------- layout
const ICON = {
  github: '<svg viewBox="0 0 16 16" width="18" height="18" aria-hidden="true"><path fill="currentColor" d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"/></svg>',
  search: '<svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" d="M11 19a8 8 0 1 1 0-16 8 8 0 0 1 0 16zm10 2-4.35-4.35"/></svg>',
  globe: '<svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path fill="none" stroke="currentColor" stroke-width="1.8" d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zm-9-9h18M12 3c2.5 2.6 3.8 5.6 3.8 9s-1.3 6.4-3.8 9c-2.5-2.6-3.8-5.6-3.8-9S9.5 5.6 12 3z"/></svg>',
  menu: '<svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true"><path stroke="currentColor" stroke-width="2" stroke-linecap="round" d="M4 6h16M4 12h16M4 18h16"/></svg>'
};

function layout({ title, description, root, aroot = root, active, body, bodyClass = '', canonical, lang = 'en', page = '' }) {
  const tagline = t(lang, 'ui.tagline', config.tagline);
  const fullTitle = title ? `${title} · ${config.title}` : `${config.title}: ${tagline}`;
  const link = (href, label, key) => `<a href="${root}${href}"${active === key ? ' aria-current="page"' : ''}>${label}</a>`;
  const u = (k, en) => esc(t(lang, 'ui.' + k, en));
  // the same page in every language (page is relative to a language root, e.g. "docs/link.html")
  const siteRoot = config.url.replace(/\/?$/, '/');
  const alts = page ? LANGS.map((l) => ({ l, href: siteRoot + langDir(l) + (page === 'index.html' ? '' : page) })) : [];
  const langMenu = alts.length ? `<details class="lang-menu"><summary aria-label="${u('language', 'Language')}">${ICON.globe}<span>${esc(LANG_LABEL[lang])}</span></summary><div class="lang-list">${alts.map((a) => `<a href="${a.href}" lang="${a.l}" hreflang="${a.l}"${a.l === lang ? ' aria-current="true"' : ''}>${esc(LANG_LABEL[a.l])}</a>`).join('')}</div></details>` : '';
  const strings = { copy: t(lang, 'ui.copy', 'Copy'), copied: t(lang, 'ui.copied', 'Copied'), loading: t(lang, 'ui.loading', 'Loading…'), noResults: t(lang, 'ui.no_results', 'No results for “{q}”') };
  return `<!DOCTYPE html>
<html lang="${lang}" dir="${dirOf(lang)}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(fullTitle)}</title>
<meta name="description" content="${esc(description || config.description)}">
<meta name="theme-color" content="#070b12">
<meta property="og:type" content="website">
<meta property="og:title" content="${esc(fullTitle)}">
<meta property="og:description" content="${esc(description || config.description)}">
<meta property="og:image" content="${config.url}/assets/img/og-tulpa.jpg">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">
${canonical != null ? `<link rel="canonical" href="${siteRoot}${langDir(lang)}${canonical}">` : ''}
${alts.map((a) => `<link rel="alternate" hreflang="${a.l}" href="${a.href}">`).join('\n')}${alts.length ? `\n<link rel="alternate" hreflang="x-default" href="${alts[0].href}">` : ''}
<link rel="icon" type="image/png" href="${aroot}assets/img/tulpa-favicon.png">
<link rel="apple-touch-icon" href="${aroot}assets/img/apple-touch-icon.png">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@500;600;700&family=IBM+Plex+Sans:ital,wght@0,400;0,500;0,600;1,400&family=JetBrains+Mono:wght@400;500&display=swap" rel="stylesheet">
<link rel="stylesheet" href="${aroot}assets/css/site.css">
<script>window.SITE_ROOT=${JSON.stringify(root)};window.SITE_I18N=${JSON.stringify(strings)};</script>
<script defer src="${aroot}assets/js/site.js"></script>
</head>
<body class="${bodyClass}">
<a class="skip" href="#main">${u('skip', 'Skip to content')}</a>
<header class="topbar">
  <div class="topbar-inner">
    <a class="brand" href="${root}index.html" aria-label="${u('home_label', 'Tulpa home')}">
      <span class="brand-mark"><img src="${aroot}assets/img/tulpa-mark.png" alt="" width="30" height="30"></span>
      <span class="brand-text">Tulpa<span class="brand-sub">${esc(t(lang, 'ui.by', 'by {org}').replace('{org}', config.org))}</span></span>
    </a>
    <nav class="mainnav" aria-label="${u('main_nav', 'Main')}">
      ${link('tulpa.html', u('nav_language', 'Language'), 'tulpa')}
      ${link('hermisim.html', '.RAV IDE', 'hermisim')}
      ${link('android.html', u('nav_field', 'Field'), 'android')}
      ${link('tutor.html', u('nav_tutor', 'Tutor'), 'tutor')}
      ${link('ai.html', u('nav_ai', 'AI'), 'ai')}
      <span class="nav-sep" aria-hidden="true"></span>
      ${link('docs/index.html', u('nav_docs', 'Docs'), 'docs')}
      ${link('docs/examples.html', u('nav_examples', 'Examples'), 'examples')}
      ${link('download.html', u('nav_download', 'Download'), 'download')}
      <span class="nav-sep" aria-hidden="true"></span>
      <a href="${config.company.url}/">${esc(config.company.name)}</a>
    </nav>
    <div class="topbar-actions">
      <button class="search-btn" type="button" data-search-open>${ICON.search}<span>${u('search', 'Search')}</span><kbd>/</kbd></button>
      ${langMenu}
      <a class="icon-btn" href="${config.tulpa.repo}" target="_blank" rel="noopener" aria-label="${u('github_label', 'Tulpa on GitHub')}">${ICON.github}</a>
      <button class="icon-btn menu-btn" type="button" aria-label="${u('open_menu', 'Open menu')}" data-menu>${ICON.menu}</button>
    </div>
  </div>
</header>
<main id="main">
${body}
</main>
<footer class="footer">
  <div class="footer-inner">
    <div class="footer-brand">
      <img src="${aroot}assets/img/tulpa-mark.png" alt="" width="36" height="36">
      <div><strong>${u('footer_title', 'The Tulpa ecosystem')}</strong><br><span>${esc(t(lang, 'ui.footer_built', '{tagline}. Built by {org}.').replace('{tagline}', tagline).replace('{org}', config.company.legal || config.org))}</span>
        <p class="footer-versions">Tulpa ${esc(config.tulpa.version)} · .RAV IDE ${esc(config.hermisim.version)} · Field ${esc(config.android.version)} · Tutor ${esc(config.tutor.version)} · AI ${esc(config.ai.version)}</p></div>
    </div>
    <div class="footer-cols">
      <div><h4>${u('f_products', 'Products')}</h4><a href="${root}tulpa.html">${u('f_tulpa_language', 'Tulpa language')}</a><a href="${root}hermisim.html">.RAV IDE</a><a href="${root}android.html">Tulpa Field</a><a href="${root}tutor.html">TulpaTutor</a><a href="${root}ai.html">Tulpa AI</a></div>
      <div><h4>${u('f_learn', 'Learn')}</h4><a href="${root}docs/quickstart.html">${u('f_quickstart', 'Quick start')}</a><a href="${root}docs/language-guide.html">${u('f_language_guide', 'Language guide')}</a><a href="${root}docs/examples.html">${u('nav_examples', 'Examples')}</a><a href="${config.tutor.web}" target="_blank" rel="noopener">${u('f_tutor_web', 'TulpaTutor web app')}</a></div>
      <div><h4>${u('f_get_it', 'Get it')}</h4><a href="${root}download.html">${u('f_all_downloads', 'All downloads')}</a><a href="${config.tulpa.releases}" target="_blank" rel="noopener">Tulpa ${esc(config.tulpa.version)}</a><a href="${config.hermisim.releases}" target="_blank" rel="noopener">${u('f_ide_windows', '.RAV IDE for Windows')}</a><a href="${config.android.download}">${u('f_field_apk', 'Tulpa Field APK')}</a></div>
      <div><h4>${u('f_project', 'Project')}</h4><a href="${config.tulpa.repo}" target="_blank" rel="noopener">${u('github_label', 'Tulpa on GitHub')}</a><a href="${root}docs/ecosystem.html">${u('f_fits', 'How it fits together')}</a><a href="${root}docs/roadmap.html">${u('f_roadmap', 'Roadmap')}</a><a href="${root}docs/licensing.html">${u('f_licensing', 'Licensing')}</a></div>
      <div><h4>${esc(config.company.name)}</h4><a href="${config.company.url}/pages/sephos/">${u('f_sephos', 'SephOS')}</a><a href="${config.company.url}/pages/about/">${u('f_about', 'About the company')}</a><a href="${config.company.url}/pages/developers/">${u('f_dev_hub', 'Developer Hub')}</a><a href="${config.company.url}/pages/loqi/">${u('f_loqi', 'Support: LoQi')}</a><a href="${config.company.url}/pages/marketplace/#licensing">${u('f_licenses', 'Commercial licenses')}</a><a href="${config.company.url}/pages/marketplace/">${u('f_marketplace', 'Hardware & marketplace')}</a><a href="${config.company.url}/pages/contact/">${u('f_contact', 'Contact')}</a></div>
    </div>
  </div>
  <div class="footer-legal">${esc(t(lang, 'ui.legal', 'Tulpa, .RAV IDE, Tulpa Field and TulpaTutor are source-available under the Business Source License 1.1: free for development, evaluation, education and research; commercial production use is licensed by {company}. Tulpa AI is in public preview. © {year} {company}.').replaceAll('{company}', config.company.legal || 'HermiTech Holdings LLC').replace('{year}', new Date().getFullYear()))}</div>
</footer>
<div class="search" hidden data-search>
  <div class="search-panel" role="dialog" aria-modal="true" aria-label="${u('search_label', 'Search documentation')}">
    <div class="search-input">${ICON.search}<input type="search" placeholder="${u('search_ph', 'Search the docs: units, machine, cosim…')}" autocomplete="off" spellcheck="false"><kbd>Esc</kbd></div>
    <ul class="search-results" role="listbox"></ul>
  </div>
</div>
</body>
</html>
`;
}

// ---------------------------------------------------------------- pages (HTML fragments with {{...}} includes)
// Swap every [data-t="page.key"] block for its translation (English keeps the source text).
function translateFragment(src, lang) {
  if (lang === 'en' || !/data-t="/.test(src)) return src.replace(/ data-t="[^"]+"/g, '');
  const root = parseHtml(src, { comment: true, blockTextElements: { script: true, style: true, pre: true } });
  for (const el of root.querySelectorAll('[data-t]')) {
    const v = pick(I18N[lang], 'pages.' + el.getAttribute('data-t'));
    if (typeof v === 'string') el.set_content(v);
    el.removeAttribute('data-t');
  }
  return root.toString();
}

function renderFragment(src, lang = 'en', name = '') {
  let meta = {};
  src = src.replace(/^<!--\s*(\{[^]*?\})\s*-->\s*/, (_, j) => { meta = JSON.parse(j); return ''; });
  if (lang !== 'en' && name) {
    for (const k of ['title', 'description']) {
      const v = pick(I18N[lang], `meta.${name}.${k}`);
      if (typeof v === 'string' && meta[k] != null) meta[k] = v;
    }
  }
  src = translateFragment(src, lang);
  src = src.replace(/\{\{snippet:([\w./-]+)(?:\|([^}]*))?\}\}/g, (_, file, title) => {
    const p = path.join(SRC, 'snippets', file);
    const lang = { rav: 'tulpa', sh: 'bash', txt: 'text', json: 'json' }[path.extname(file).slice(1)] || 'text';
    return codeBlock(read(p), lang, title);
  });
  src = src.replace('{{ai-model-card}}', () => aiModelCard(lang));
  src = src.replace(/\{\{(tulpa|hermisim|android|ios|tutor|ai|company)\.(\w+)\}\}/g, (_, a, b) => esc(config[a][b]));
  return { meta, html: src };
}

// Tulpa AI model card from site.config.json → ai.exam (filled in from the release exam)
function aiModelCard(lang = 'en') {
  const ai = config.ai, ex = ai.exam;
  const L = (k, en) => esc(t(lang, 'ui.card_' + k, en));
  const pct = (v) => (v == null ? '–' : `${(v * 100).toFixed(1)}%`);
  if (!ex) {
    return `<div class="model-card"><dl><div><dt>${L('model', 'Model')}</dt><dd>${esc(ai.model)}</dd></div><div><dt>${L('status', 'Status')}</dt><dd>${L('training', 'Training')}</dd></div><div><dt>${L('data', 'Training data')}</dt><dd>${esc(t(lang, 'ui.card_examples', '{n} examples').replace('{n}', ai.examples))}</dd></div><div><dt>${L('exam', 'Exam')}</dt><dd>${L('pending', 'Pending')}</dd></div></dl>` +
      `<p class="note">${L('pending_note', 'The exam results for this model are published here when its training run finishes. A model only goes live if it beats the one it replaces.')}</p></div>`;
  }
  const rows = [[L('overall', 'Overall'), 'overall'], [L('knowledge', 'Tulpa knowledge'), 'knowledge'], [L('codegen', 'Code generation (pass@1)'), 'pass_at_1'], [L('agent', 'Agent tasks'), 'agent'], [L('holdout', 'Held-out programs'), 'holdout']]
    .filter(([, k]) => ex[k] != null)
    .map(([label, k]) => {
      const v = ex[k], b = ex.base?.[k];
      return `<div class="skill"><span>${label}</span><div class="bar"><i style="width:${Math.max(1, v * 100).toFixed(1)}%"></i>${b != null ? `<b style="left:${(b * 100).toFixed(1)}%" title="${L('base_model', 'base model')}"></b>` : ''}</div><span class="val">${pct(v)}${b != null ? ` <small>· ${L('base', 'base')} ${pct(b)}</small>` : ''}</span></div>`;
    }).join('');
  return `<div class="model-card"><dl><div><dt>${L('model', 'Model')}</dt><dd>${esc(ai.model)}</dd></div><div><dt>${L('overall_exam', 'Overall exam')}</dt><dd>${pct(ex.overall)}</dd></div><div><dt>${L('data', 'Training data')}</dt><dd>${esc(t(lang, 'ui.card_examples', '{n} examples').replace('{n}', ai.examples))}</dd></div><div><dt>${L('promoted', 'Promoted')}</dt><dd>${esc(ex.date || '')}</dd></div></dl>${rows}` +
    `<p class="note">${t(lang, 'ui.card_note', 'Bars show {model}; the amber tick marks the base model on the same exam. Every item is graded by the real <code>tulpa</code> {version} compiler.').replace('{model}', esc(ai.model)).replace('{version}', esc(config.tulpa.version))}</p></div>`;
}

// ---------------------------------------------------------------- examples gallery
function buildExamples() {
  const dir = path.join(REPO, 'examples');
  const order = ['tour', 'warehouse_robot', 'units', 'verify', 'timing', 'device_control', 'robot_arm', 'sensor_i2c', 'fieldbus', 'tasks', 'modules', 'native', 'hello_world'];
  const names = fs.readdirSync(dir).filter((n) => fs.existsSync(path.join(dir, n, 'main.rav')))
    .sort((a, b) => ((order.indexOf(a) + 1) || 99) - ((order.indexOf(b) + 1) || 99));
  const ctx = { toc: [], text: [] };
  let html = `<p class="lead">Every program below lives in <a href="${config.tulpa.repo}/tree/main/examples" target="_blank" rel="noopener"><code>examples/</code></a> in the Tulpa repository. The output shown is its <code>expected.txt</code>, which <code>cargo test</code> checks on every commit, under both the interpreter and the VM.</p>\n`;
  html += '<div class="ex-index">' + names.map((n) => `<a href="#${slugify(n)}">${n}</a>`).join('') + '</div>';
  for (const n of names) {
    const code = read(path.join(dir, n, 'main.rav'));
    const out = fs.existsSync(path.join(dir, n, 'expected.txt')) ? read(path.join(dir, n, 'expected.txt')) : '';
    const head = []; for (const l of code.split('\n')) { if (!l.startsWith('#')) break; head.push(l); }
    const lead = head.slice(0, 3).map((l) => l.replace(/^#\s?/, '').replace(/-{3,}/g, '').trim()).filter((l) => /[a-z]/i.test(l)).join(' ').trim();
    const id = slugify(n);
    ctx.toc.push({ depth: 2, id, text: n });
    ctx.text.push(n + ' ' + lead);
    html += `<section class="example" id="${id}"><h2><a class="anchor" href="#${id}" aria-hidden="true">#</a><code>${esc(n)}</code></h2>`;
    if (lead) html += `<p>${esc(lead)}</p>`;
    html += `<div class="ex-cmd"><code>tulpa examples/${esc(n)}/main.rav</code><a href="${config.tulpa.repo}/tree/main/examples/${esc(n)}" target="_blank" rel="noopener">View on GitHub →</a></div>`;
    html += `<div class="ex-pair">${codeBlock(code, 'tulpa', 'main.rav')}${out ? codeBlock(out, 'text', 'expected output') : ''}</div></section>`;
  }
  return { ...ctx, html, title: 'Example gallery', paras: ['Runnable Tulpa example programs from the Tulpa repository, each with the expected output that cargo test checks on every commit.'] };
}

// ---------------------------------------------------------------- docs pages
const docTitle = (lang, p) => t(lang, `docs.titles.${p.slug}`, p.title);
const docSection = (lang, name) => t(lang, `docs.sections.${slugify(name).replace(/-/g, '_')}`, name);

function docSidebar(current, lang = 'en') {
  return nav.map((s) => `<div class="side-group"><h3>${esc(docSection(lang, s.section))}</h3><ul>` +
    s.pages.map((p) => `<li><a href="${p.slug}.html"${p.slug === current ? ' aria-current="page"' : ''}>${esc(docTitle(lang, p))}</a></li>`).join('') +
    '</ul></div>').join('');
}

function docPage(page, rendered, idx, lang = 'en') {
  const u = (k, en) => esc(t(lang, 'ui.' + k, en));
  const prev = docPages[idx - 1], next = docPages[idx + 1];
  const toc = rendered.toc.filter((t) => t.depth >= 2);
  const editHref = page.repo
    ? `${config.siteRepo}/edit/${config.editBranch}/${page.repo}`
    : page.generated ? `${config.siteRepo}/tree/${config.editBranch}/examples`
      : `${config.siteRepo}/edit/${config.editBranch}/${config.siteDir}/src/docs/${page.file}`;
  const upstreamNote = (lang !== 'en' ? `<div class="callout callout-note lang-note"><div class="callout-title">${u('doc_lang_title', 'Note')}</div><p>${rendered.translated ? u('doc_lang_note', 'This page is a translation.') : u('doc_lang_note_en', 'This documentation page is in English.')}</p></div>` : '') +
    (page.repo ? `<div class="mirror-note">${u('source', 'Source')}: <a href="${config.siteRepo}/blob/${config.editBranch}/${page.repo}" target="_blank" rel="noopener"><code>${page.repo}</code></a></div>` : '');
  const body = `
<div class="docs">
  <aside class="docs-side" aria-label="${u('documentation', 'Documentation')}">
    <div class="side-inner">${docSidebar(page.slug, lang)}</div>
  </aside>
  <article class="docs-main">
    <div class="crumbs"><a href="index.html">${u('nav_docs', 'Docs')}</a><span>/</span>${esc(docSection(lang, page.section))}</div>
    <h1>${esc(lang === 'en' ? (rendered.title || page.title) : docTitle(lang, page))}</h1>
    ${upstreamNote}
    <div class="prose">${rendered.html}</div>
    <div class="doc-foot">
      <a class="edit" href="${editHref}" target="_blank" rel="noopener">${u('edit', 'Edit this page on GitHub')}</a>
    </div>
    <nav class="pager" aria-label="${u('pagination', 'Pagination')}">
      ${prev ? `<a class="prev" href="${prev.slug}.html"><span>${u('previous', 'Previous')}</span>${esc(docTitle(lang, prev))}</a>` : '<span></span>'}
      ${next ? `<a class="next" href="${next.slug}.html"><span>${u('next', 'Next')}</span>${esc(docTitle(lang, next))}</a>` : '<span></span>'}
    </nav>
  </article>
  <aside class="docs-toc" aria-label="${u('on_this_page', 'On this page')}">
    ${toc.length ? `<div class="toc-inner"><h3>${u('on_this_page', 'On this page')}</h3><ul>${toc.map((t) => `<li class="d${t.depth}"><a href="#${t.id}">${esc(t.text)}</a></li>`).join('')}</ul></div>` : ''}
  </aside>
</div>`;
  return body;
}

// ---------------------------------------------------------------- build
export function build() {
  const t0 = Date.now();
  fs.rmSync(OUT, { recursive: true, force: true });
  fs.mkdirSync(OUT, { recursive: true });
  copyDir(path.join(SRC, 'assets'), path.join(OUT, 'assets'));
  // the static community registry (read-only mirror of registry/; see docs/packages.md)
  if (fs.existsSync(path.join(REPO, 'registry'))) copyDir(path.join(REPO, 'registry'), path.join(OUT, 'registry'));
  // phone screenshots captured by the Android CI emulator run
  copyDir(path.join(REPO, 'android/docs/screenshots'), path.join(OUT, 'assets/img/android'));
  writeOut('.nojekyll', '');

  const sitemap = [];
  const searchByLang = Object.fromEntries(LANGS.map((l) => [l, []]));
  const pages = fs.readdirSync(path.join(SRC, 'pages')).filter((f) => f.endsWith('.html'));
  // English docs render once; a translation in src/i18n/docs/<lang>/<slug>.md replaces the body for that language
  const docSource = (page) => page.repo ? read(path.join(REPO, page.repo)) : page.file ? read(path.join(SRC, 'docs', page.file)) : null;
  const renderedDocs = docPages.map((page) => page.generated === 'examples' ? buildExamples()
    : renderMarkdown(docSource(page), page.repo));
  const translatedDoc = (page, i, lang) => {
    if (lang === 'en' || page.generated) return null;
    const f = path.join(SRC, 'i18n/docs', lang, page.slug + '.md');
    if (!fs.existsSync(f)) return null;
    const md = mergeDocCode(docSource(page), read(f));
    if (md == null) { console.warn(`! ${lang}/${page.slug}.md: code markers do not match the English source; using English`); return null; }
    return renderMarkdown(md, page.repo, headingIds(renderedDocs[i]));
  };

  for (const lang of LANGS) {
    const dir = langDir(lang);
    const up = lang === 'en' ? '' : '../';          // from a language root back to the site root
    const search = searchByLang[lang];
    // top-level pages
    for (const f of pages) {
      const name = f.replace(/\.html$/, '').replace(/-/g, '_');
      const { meta, html } = renderFragment(read(path.join(SRC, 'pages', f)), lang, name);
      // 404.html is served at arbitrary depths by GitHub Pages, so it needs absolute URLs
      const abs = config.url.replace(/\/?$/, '/');
      const root = f === '404.html' ? abs + dir : '';
      const aroot = f === '404.html' ? abs : up;
      const body = html.replaceAll('{{root}}', root).replace(/(src|href)="assets\//g, `$1="${aroot}assets/`);
      writeOut(dir + f, layout({ title: meta.title, description: meta.description, root, aroot, active: meta.active, body, bodyClass: meta.bodyClass || '', canonical: f === 'index.html' ? '' : f === '404.html' ? null : f, lang, page: f === '404.html' ? '' : f }));
      if (f !== '404.html') sitemap.push(dir + (f === 'index.html' ? '' : f));
      if (meta.search) search.push({ t: meta.title || config.title, s: t(lang, 'ui.site', 'Site'), u: f, x: meta.search, site: 1 });
    }
    // docs
    docPages.forEach((page, i) => {
      const tr = translatedDoc(page, i, lang);
      const rendered = tr || renderedDocs[i];
      rendered.translated = !!tr;
      const desc = ((rendered.paras || rendered.text).find((x) => x.length > 60) || config.description).replace(/\s+/g, ' ').slice(0, 180);
      writeOut(`${dir}docs/${page.slug}.html`, layout({
        title: docTitle(lang, page), description: desc, root: '../', aroot: up + '../', active: page.generated === 'examples' ? 'examples' : 'docs',
        body: docPage(page, rendered, i, lang).replace(/(src|href)="\.\.\/assets\//g, `$1="${up}../assets/`), bodyClass: 'is-docs', canonical: `docs/${page.slug}.html`, lang, page: `docs/${page.slug}.html`
      }));
      sitemap.push(`${dir}docs/${page.slug}.html`);
      search.push({ t: docTitle(lang, page), s: docSection(lang, page.section), u: `docs/${page.slug}.html`, x: rendered.text.join(' ').replace(/\s+/g, ' ').slice(0, 30000) });
      for (const h of rendered.toc) search.push({ t: h.text, s: docTitle(lang, page), u: `docs/${page.slug}.html#${h.id}`, x: '', h: 1 });
    });
    writeOut(dir + 'search-index.json', JSON.stringify(search));
  }

  writeOut('sitemap.xml', `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${sitemap.map((u) => `  <url><loc>${config.url}/${u}</loc></url>`).join('\n')}\n</urlset>\n`);
  writeOut('robots.txt', `User-agent: *\nAllow: /\nSitemap: ${config.url}/sitemap.xml\n`);
  console.log(`built ${sitemap.length} pages into _site/ in ${Date.now() - t0} ms`);
}

// ---------------------------------------------------------------- dev server
function serve(port = 8080) {
  const types = { '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.jpg': 'image/jpeg', '.webp': 'image/webp', '.xml': 'application/xml' };
  http.createServer((req, res) => {
    let p = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    if (p.endsWith('/')) p += 'index.html';
    const f = path.join(OUT, path.normalize(p));
    if (!f.startsWith(OUT) || !fs.existsSync(f)) { res.writeHead(404, { 'content-type': 'text/html' }); return res.end(fs.existsSync(path.join(OUT, '404.html')) ? read(path.join(OUT, '404.html')) : 'not found'); }
    res.writeHead(200, { 'content-type': types[path.extname(f)] || 'application/octet-stream' });
    fs.createReadStream(f).pipe(res);
  }).listen(port, () => console.log(`serving _site/ on http://localhost:${port}`));
  let timer;
  const rebuild = () => { clearTimeout(timer); timer = setTimeout(() => { try { build(); } catch (e) { console.error(e); } }, 150); };
  for (const d of [SRC, path.join(REPO, 'docs'), path.join(REPO, 'examples'), path.join(REPO, 'editors')]) {
    if (fs.existsSync(d)) fs.watch(d, { recursive: true }, rebuild);
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  build();
  if (process.argv.includes('--serve')) serve(Number(process.env.PORT) || 8080);
}

# Tulpa on GitHub: Linguist integration

GitHub picks a language and a highlighter for each file with [Linguist](https://github.com/github-linguist/linguist). Linguist does not know Tulpa yet. This page covers what is ready, the stopgap in use until Linguist adds Tulpa, and what still stands between Tulpa and an upstream entry.

| Piece | Where | Status |
|---|---|---|
| TextMate grammar `source.tulpa` | `LoQiseaking69/tulpa-grammar` (MIT, its own repository) | Built and tested. The public repository still needs creating. |
| Linguist entry, samples, grammar registration | [`editors/linguist/`](../editors/linguist) and `0001-Add-Tulpa.patch` | Built and tested locally. Not submitted. |
| `.tulpa` as the second extension (`.tlp` kept as legacy) | PR #19 (`feat/tlp-extension`) | Done, with tests |
| Stopgap highlighting | `.gitattributes` in Tulpa, .RAV IDE and Seph-OS | Applied |
| Upstream eligibility | see [below](#upstream-eligibility) | Not met for either extension |

## The stopgap: `.gitattributes`

Every repository that holds Tulpa source carries:

```gitattributes
*.rav   linguist-language=Python linguist-detectable=false
*.tulpa linguist-language=Python linguist-detectable=false
*.tlp   linguist-language=Python linguist-detectable=false
```

- `linguist-language=Python` makes GitHub highlight Tulpa files with Python's grammar.
- `linguist-detectable=false` keeps them out of the repository's language bar, so Tulpa code is not reported as Python. Delete it if you would rather have the bytes counted, as Python.

**Why Python.** Both candidates were tested by tokenizing all 154 `.rav` files in Tulpa, .RAV IDE and Seph-OS (15,231 lines) with each grammar Linguist ships, then comparing every non-blank character against the Tulpa grammar:

| Grammar | Overall | Comments | Strings | Numbers | Keywords |
|---|---|---|---|---|---|
| Python (MagicPython) | **95.2 %** | 100 % | 93.6 % | 96.5 % | 48.1 % |
| Rust (rust-syntax) | 70.0 % | 2.2 % | 95.3 % | 88.6 % | 64.3 % |

Tulpa's `#` comments (1,803 lines), f-strings (564 lines), `and`/`or`/`not`, `elif` and number formats all match Python. Rust shares `fn`, `let`, `struct`, `match`, `::` and `name!(…)`, but treats `#` as an attribute, so almost every comment would render as code.

**What Python gets wrong.**
- `fn`, `let`, `const`, `struct`, `machine`, `interface`, `when`, `always`, `nil`, `true` and `false` are not highlighted as keywords.
- `//` and `/* */` comments are not recognized. None of the 154 files uses them today, but the lexer accepts them.
- A Hehner prime (`result'`, `x'`) starts a single-quoted string to the end of that line (23 lines).
- Units in `9.81[m/s^2]` show as plain names.

## The grammar

- Repository: `LoQiseaking69/tulpa-grammar`, MIT, separate from this BSL 1.1 code base so Linguist can vendor it.
- File: `syntaxes/tulpa.tmLanguage.json`, generated from `tools/build_grammar.py`.
- Scope: `source.tulpa`, file types `rav`, `tulpa` and the legacy `tlp`.

Every rule follows the compiler: `src/lexer.rs` (tokens, keywords, number and string formats, primes), `src/parser.rs` (declarations, contracts, machines, `after … within … ensure`, imports, type annotations, f-string format specs), `src/units.rs` (unit syntax) and `src/builtins.rs` (builtin functions and constants). Context-sensitive words (`state`, `on`, `enter`, `exit`, `after`, `within`, `from`, `as`) are only keywords where the parser makes them keywords.

**Checks run:**
- All 145 regexes compile with PCRE 8 under the flags Linguist's grammar-compiler uses (`PCRE_DUPNAMES | PCRE_UTF8 | PCRE_NEWLINE_ANYCRLF`, with its `\h` rewrite and back-reference skip). No includes are missing.
- With `vscode-textmate`, all 154 real files and the three samples end with every begin/end region closed, and no line takes more than 50 ms.
- `licensee` detects the LICENSE as MIT (exact match, 100 %), which is on Linguist's allow-list.

**To install it in an editor**, point any TextMate-compatible editor at `syntaxes/tulpa.tmLanguage.json`. The Tulpa VS Code extension in `editors/vscode` already ships its own grammar under the same scope name.

## The Linguist entry

[`editors/linguist/`](../editors/linguist) mirrors the files in the Linguist repository:

```yaml
Tulpa:
  type: programming
  color: "#00e5ff"            # the site's --cyan accent
  extensions:
  - ".rav"                     # primary
  - ".tulpa"
  tm_scope: source.tulpa
  ace_mode: python
  codemirror_mode: python
  codemirror_mime_type: text/x-python
  language_id: 530720282       # what script/update-ids generates for "Tulpa"
```

- `ace_mode`, `codemirror_mode` and the MIME type use Python for the reasons in the table above. Neither Ace nor CodeMirror 5 has a closer mode.
- **Samples** (`samples/Tulpa/`) were written for the PR and may be released under Linguist's MIT license:
  - `lift_gate.rav`: interface, struct invariant, `machine`, `when … for`, `after … within … ensure`, `always`
  - `battery_budget.tulpa`: contracts with `result'`, units, `match` with range patterns, pipes and lambdas, `while … invariant`, `check()`
  - `tmp102.rav`: an I2C driver with `impl`, bit manipulation and `define_test!`
- **Grammar registration**: a submodule `vendor/grammars/tulpa-grammar`, an entry in `grammars.yml`, a line in `vendor/README.md` and `vendor/licenses/git_submodule/tulpa-grammar.dep.yml`.
- `0001-Add-Tulpa.patch` is the whole change as one commit on Linguist `ebda35e` (9 Dec 2026).

### Sample verification (Tulpa 3.6.0)

```
$ tulpa check lift_gate.rav battery_budget.tulpa tmp102.rav → ok ×3
$ tulpa lift_gate.rav                                        → exit 0; path ends "… lowering -> raising -> fault -> down"
$ tulpa battery_budget.tulpa                                 → exit 0; "derate: ok", "hover_power: ok"
$ tulpa test tmp102.rav                                      → 3 passed, 0 failed
$ tulpa prove <each>                                         → 0 refuted (6/2/6 proved, 3/4/2 unproved)
```

## Testing locally

Linguist needs Ruby gems and Docker. The easiest route is a Codespace on your Linguist fork, which already has both.

```sh
# 1. publish the grammar (once)
gh repo create LoQiseaking69/tulpa-grammar --public --source <unpacked grammar dir> --push

# 2. in a Linguist checkout
script/bootstrap
git checkout -b add-tulpa
script/add-grammar https://github.com/LoQiseaking69/tulpa-grammar   # submodule, grammar-compiler, licensed cache, vendor/README.md
# add the Tulpa block from editors/linguist/languages.yml to lib/linguist/languages.yml (alphabetical, before Turing)
mkdir -p samples/Tulpa && cp <Tulpa>/editors/linguist/samples/Tulpa/* samples/Tulpa/
script/update-ids                       # confirms language_id 530720282
bundle exec rake samples
bundle exec rake test
bundle exec script/cross-validation --test
bundle exec licensed status -c vendor/licenses/config.yml
```

Alternatively, run `git am 0001-Add-Tulpa.patch` instead of the manual steps. Then run `git submodule update --init vendor/grammars/tulpa-grammar` once the grammar repository is public.

### Results from the preparation run

The run used a cloud container where rubygems.org, the Go module proxy and Docker were unavailable. Gems came from Ubuntu's `ruby-*` packages and ran under Ruby 3.2 without Bundler. The grammar check used the PCRE harness described above, not the Docker grammar-compiler.

| Check | Result |
|---|---|
| `rake samples` (same task body) | Generated. The three samples classify as Tulpa. |
| Full test suite (`test/test_*.rb`) | 2,139 runs: 9 failures and 14 errors, all environmental. The same 8 CLI and 14 repository failures occur on pristine upstream in that environment: no Bundler executables and a shallow clone. The README-sync test failed only because it shells out to a Ruby without the gems. `script/list-grammars --print` matches `vendor/README.md`. |
| `test_language.rb` (with the CodeMirror submodule) | 52 runs, 0 failures (`codemirror_mode`, MIME type, colours, IDs) |
| `script/cross-validation --test` | 14 errors, within the threshold of 14. None involve Tulpa. |
| `licensed` | Not runnable without the gem. `licensee` (its detector) reports MIT. Regenerate the `.dep.yml` with `licensed cache` upstream. |

**Rerun every row in a Codespace before opening the PR.**

## Upstream eligibility

From Linguist's live [CONTRIBUTING.md](https://github.com/github-linguist/linguist/blob/main/CONTRIBUTING.md#language-extension-and-filename-usage-requirements), checked 11 Dec 2026:

- at least **2,000 files per extension** indexed in the last year, excluding forks, for extensions that occur more than once per repository;
- a reasonable distribution across unique `user/repo` pairs. Results dominated by the language's own owner are filtered with `-user:<owner>`;
- very new or hobby languages are closed without review.

**Public Tulpa repositories:** Tulpa, .RAV IDE (`dotRAV_IDE`), Seph-OS and TulpaTutor are public. TulpaTutor holds no `.rav`, `.tulpa` or `.tlp` files; its 429 code blocks are Markdown ```` ```tulpa ```` fences. `HermiTech-L3C/Tulpa` is a fork and does not count. Tulpa-AI and the `*-copy` repositories are private and do not count.

**Counts from GitHub code search (`extension:…`, forks excluded), 11 Dec 2026:**

| | `.rav` | `.tulpa` |
|---|---|---|
| Files on GitHub | 1,584 | 0 |
| Tulpa files, public | about 102 in the search index (Tulpa 56, Seph-OS 30, .RAV IDE 16). The repositories hold 154. | 0 |
| Tulpa owners | 1 (LoQiseaking69) | none yet |
| With `-user:LoQiseaking69` | 0 Tulpa files | 0 |
| Other users of the extension | Raven verifier `nyu-acsys/raven` (578), Raven language `marinasundstrom/raven` (157), ms2 and VRAP data files | none |

Check the numbers yourself in the web search: <https://github.com/search?type=code&q=NOT+is%3Afork+path%3A*.rav> and `…path%3A*.tulpa`, adding `+-user%3ALoQiseaking69`.

### Choosing the second extension

The first choice, `.tlp`, is already used by 2,864 files on GitHub: guitar tabs, Prolog tabling, Tulip graphs, LP benchmarks and more, across 50+ repositories. Registering it would mislabel all of them, so Linguist would refuse it. Alternatives, by the same search:

| Extension | Files on GitHub | Already used by |
|---|---|---|
| **`.tulpa`** | **0** | nothing; no Linguist entry |
| `.corvus` | 7 | poker database dumps |
| `.tul` | 51 | various |
| `.huginn` | 75 | the Huginn programming language |
| `.raven` | 329 | various |
| `.rvn` | 2,656 | various |

**`.tulpa` is the pick.** It is the only candidate nobody uses, it names the language outright, and it matches the ```` ```tulpa ```` code-fence name already used in these docs and in TulpaTutor's 429 lesson code blocks. The toolchain, editors and apps accept it (PR #19). `.tlp` is still accepted so nothing written with it breaks, but it is no longer advertised and stays out of the Linguist entry.

**Verdict:**
- **`.rav`: does not qualify yet.** It falls about 20× short of 2,000 files, all from one owner. Most existing `.rav` files belong to two unrelated languages, so even past the threshold reviewers will want the heuristic below.
- **`.tulpa`: does not qualify yet**, with 0 files, but nothing stands in its way except usage. Linguist judges each extension on its own, so the entry can list `.tulpa` only once `.tulpa` itself has 2,000 files. Until then, submit with `.rav` alone.

**Outstanding before an upstream PR:**
1. Create `LoQiseaking69/tulpa-grammar` (public, MIT) and push the prepared repository.
2. Real adoption, as described in [Meeting the requirements](#meeting-the-requirements).
3. Rerun the full checks in a Codespace and use the PR template: search links, the samples' license (written for the PR, MIT), and the grammar license (MIT).

### Meeting the requirements

The bar is about **2,000 public `.rav` files a year from people other than you**, spread over many repositories. Typical Tulpa projects hold 5–10 source files (the 154 files here sit in 3 repositories), so that means roughly **200–400 outside repositories a year**. Linguist reviewers click through the search results and filter out the owner, so only real projects by other people count. Copying, mirroring or generating repositories gets the PR closed and the language remembered for it.

Two rules decide how fast the count grows:
- **Put every file on one extension.** Each extension needs its own 2,000, so a split between `.rav` and `.tulpa` delays both. Make `.rav` the default everywhere: `tulpa new`, `tulpa pkg init`, templates, the docs and Tulpa Field (all already default to `.rav`). Use `.tulpa` where a self-describing name helps, and add it to Linguist once it has its own usage.
- **Make it easy to put Tulpa code in a public GitHub repository.** Code that stays in an app, a gist or a private repository is invisible to code search.

The levers, roughly in order of files per hour of work:

| Lever | What it adds |
|---|---|
| **TulpaTutor "save to GitHub" (opt-in)** | Each learner who finishes a track pushes their exercises to their own repository. It is the largest source of outside users you already have. |
| **A GitHub template repository** (`Use this template`) | Each start is an outside repository with several `.rav` files, the `.gitattributes` and CI running `tulpa check`. Link it from the README, the site and `tulpa new`. |
| **Publish the VS Code extension** on the Marketplace and Open VSX | Developers find Tulpa where they already look, and highlighting works locally. |
| **Package registry on GitHub** | Encourage `tulpa pkg publish` from public GitHub repositories, so every package is outside code in `.rav`. |
| **Challenges and courses** | Robotics or hardware challenges, workshops and university courses where people submit repositories. |
| **Community posts** | Show HN, r/robotics, r/embedded, Hackster and similar, each linking the template. |
| **GitHub topic** | Tag repositories `tulpa-lang` so people can find each other's code. |

**Track progress** monthly with the web search above plus `-user:LoQiseaking69`. Submit once the count passes 2,000 with a healthy spread of owners.

### If another `.rav` language is added first

Linguist runs heuristics only when an extension belongs to several registered languages, so this rule does nothing today. Once Raven, or anything else, claims `.rav`, add to `lib/linguist/heuristics.yml`:

```yaml
- extensions: ['.rav']
  rules:
  - language: Tulpa
    pattern: '(?:^\s*#|\bfn\s+\w+\s*\(|\belif\b|\b\d+(?:\.\d+)?\[[A-Za-z]+(?:[*/^.][A-Za-z0-9^-]*)*\]|\bprint\(f["''])'
```

It matched all 157 Tulpa files (corpus plus samples) and none of 1,360 non-Tulpa `.rav` files: 1,086 from `nyu-acsys/raven`, 205 from `marinasundstrom/raven`, 65 from ms2 and 4 from VRAP.

## Limitations

- **Grammar.** `|` in a match arm and bitwise `|` share a scope. Dict literals and blocks share `meta.block`. Struct construction looks like a function call. Units are scoped by shape, not checked against `units.rs`.
- **Code fences.** The `.gitattributes` stopgap does not touch Markdown. ```` ```tulpa ```` fences stay plain until Linguist knows the language. Fences written as ```` ```python ```` would highlight today, but they would mislabel the code.
- **Language statistics.** With `linguist-detectable=false`, Tulpa files do not appear in the language bar at all.

## Opening the upstream PR

Do this only once the eligibility section says yes.

1. Fork `github-linguist/linguist` and open a Codespace.
2. Apply the change with `git am editors/linguist/0001-Add-Tulpa.patch`, or by hand as in *Testing locally*. Run all the checks.
3. Push to your fork and open the PR with the template filled in: the search-result links for `.rav`, the sample license statement, and the grammar repository with its license.
4. After merge, remove the two `linguist-language` lines from each repository's `.gitattributes`. GitHub picks up a new Linguist release within a few weeks.

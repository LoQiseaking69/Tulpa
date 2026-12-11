# Packages and the community registry

`tulpa pkg` manages a project's dependencies. `tulpa registry` runs the community registry
that third-party developers publish to. A package is published once, and the same archive then
installs anywhere `tulpa` runs: desktop, CI, .RAV IDE projects and Tulpa Field.

```sh
tulpa pkg init my-robot            # tulpa.json + main.rav
tulpa pkg add servo-tools          # resolves, writes tulpa.lock, installs into tulpa_modules/
tulpa run main.rav                 # import "servo-tools" → servo_tools.cmd(...)
```

## Manifest: `tulpa.json`

```json
{
  "name": "servo-tools",
  "version": "1.2.0",
  "kind": "robotics",
  "description": "Servo calibration and trajectory helpers",
  "license": "MIT",
  "entry": "main.rav",
  "tulpa": ">=3.5",
  "platforms": ["desktop", "android"],
  "capabilities": ["hw"],
  "keywords": ["servo", "calibration"],
  "category": "actuators",
  "repository": "https://github.com/you/servo-tools",
  "dependencies": {
    "pid-utils": "^0.3",
    "lab-sensors": {"version": "~1.4", "registry": "lab"}
  },
  "registries": {"lab": "https://registry.lab.example"},
  "channel": "stable"
}
```

| Field | Values |
|---|---|
| `name` | Lowercase letters, digits, `-` and `_`, starting with a letter. Import with `import "servo-tools"`, which binds `servo_tools`. |
| `kind` | `library`, `robotics`, `sim-backend`, `language-extension`, `ide-plugin`, `std-extension`, `runtime-integration` or `tool` |
| `capabilities` | Privileged APIs the package uses: `proc`, `net`, `fs`, `sim`, `hw`, `native`. The registry checks them (see [Security](#security)). |
| `tulpa` | The Tulpa versions the package supports. Checked on install. |
| `platforms` | `desktop`, `android`, `ios`, `firmware` |
| `channel` | `stable` (default), `beta` or `dev`. This is the newest kind of release the project will accept. |

**Versions** follow semver 2.0. A version's pre-release tag sets its channel: `-alpha`, `-dev`
and `-nightly` are dev; any other pre-release, such as `-beta` or `-rc`, is beta.

**Requirements** can take these forms: `^1.2` (compatible; a bare `1.2` means the same),
`~1.2.3` (patch updates only), `>=1.0, <2.0`, `=1.2.3`, `1.x`, `*`, and `a || b`.

## Commands

| Command | |
|---|---|
| `init`, `add <name>[@req]`, `remove <name>` | Edit dependencies (`add` pins `^newest`) |
| `install [--locked] [--offline] [--deny proc,net]` | Install exactly what `tulpa.lock` says. With no lockfile, resolve first. `--locked` fails if the lockfile is out of date. |
| `update [name] [--channel beta]` | Re-resolve to the newest allowed versions. The old lockfile is kept as `tulpa.lock.prev`. |
| `rollback` | Restore the previous lockfile and reinstall from the cache |
| `list`, `tree` | What's installed |
| `verify` | Check installed files against the hashes recorded at install time |
| `audit` | Advisories, capabilities and scan findings for every installed package |
| `pin <name> [version]`, `unpin <name>` | Hold a dependency at one exact version (`=1.2.3`); `update` leaves it alone. `unpin` goes back to `^1.2.3`. |
| `outdated` | For every locked package: installed, `wanted` (newest the manifest allows) and `latest` (newest on your channel) |
| `resolve` | Resolve without writing anything. `--json` gives `{ok, packages}` or `{ok: false, error}` with the conflicting requirements. |
| `search <q> [--kind K] [--category C] [--tag T] [--author HANDLE] [--sort downloads\|recent\|new\|name\|rating]` | Discovery. `--json` gives machine-readable output for IDEs. |
| `info <name>`, `docs <name> [version]` | Package page; README, changelog, API reference and examples (on a static mirror, read from the verified archive) |
| `author <handle\|key>`, `whoami` | A developer's page (profile and packages); your own key and handle |
| `scan [dir]` | Run the registry's security scan locally |
| `publish [--preview] [--dry-run] [--yes] [--no-tests]` | Check, test, preview, confirm, sign and upload (see [Publishing](#publishing)) |
| `yank <name> <v> [--undo]`, `owner add\|remove <name> <key>` | Maintenance |
| `review <name> <1-5> [text]`, `issue <name> <title> <body> [--kind ...]`, `comment <name> <id> <text>`, `profile --display_name=…` | Community |
| `profile --handle=… --display_name=… --url=… --bio=…` | Your public author profile. The handle is unique (case-insensitive) and is how people find you. |
| `key` | Your publisher key. It is created on first use (`~/.tulpa/publisher.key`, mode 0600, or `$TULPA_PUBLISHER_KEY`). |
| `cache dir\|clean` | The content-addressed archive cache (`~/.tulpa/cache`, or `$TULPA_CACHE`) |

`--offline` on any read command (or `TULPA_OFFLINE=1`) answers from the local copy of registry
metadata. The same copy is used automatically, with a note on stderr (and `"_offline": true` in
`info --json`), when the registry can't be reached.

**Proxies.** HTTPS registry traffic honours `HTTPS_PROXY` / `https_proxy` (or `ALL_PROXY`) with
`NO_PROXY`, tunnelling through the proxy with `CONNECT` (credentials in the proxy URL are sent as
Basic auth). For an inspecting proxy, `SSL_CERT_FILE` adds its CA to the built-in roots;
`TULPA_TLS_CA` replaces the roots entirely.

**Registry selection.** The registry used is the first of these that is set: `--registry`, the
manifest's `registry`, `$TULPA_REGISTRY`, then the public registry at
`https://registry-production-7223d8f3.up.railway.app` (the hosted service, which takes publishes). The read-only static mirror is
`https://tulpa-website.vercel.app/registry`. A registry URL is `https://…`, `http://…`
(local development) or `file:///path`.

## Publishing

Any developer publishes the same way; there are no special accounts.

```sh
tulpa pkg key                                   # creates your Ed25519 publisher key on first use
tulpa pkg profile --handle=YourName --display_name="Your Name" --url=https://…
tulpa pkg publish --preview                     # the listing exactly as the registry will show it
tulpa pkg publish                               # runs the checks again, asks, then uploads
```

`publish` refuses to upload until the package is ready, and lists every problem at once:

| Check | |
|---|---|
| `README.md` | Required, with real content. It is the package's page in the registry and in .RAV IDE. |
| `license` | Required SPDX expression in `tulpa.json` (`Apache-2.0`, `MIT`, …). Ship the license text as `LICENSE`. |
| `description` | Required; it is the line shown in search results. |
| Tests | Every `tests/*.rav` and `*_test.rav` runs with `tulpa test`. A failure blocks publishing. `--no-tests` skips them, and the listing says so. |
| Security scan | Undeclared capabilities block publishing; other findings are shown as warnings. |
| Compatibility, ownership, version | The `tulpa` requirement must include this Tulpa; the name must be yours or free; the version must be new. |

**What gets shipped.** Everything in the package folder except dotfiles, `target/` and
`tulpa_modules/`. To leave more out, list glob patterns in a `.tulpaignore` file (one per line,
`#` for comments, a trailing `/` for folders) or in an `"exclude"` array in `tulpa.json`:

```json
"exclude": ["data/raw/", "*.ckpt", "notes/**"]
```

`tulpa.json` itself is always shipped. `--preview` shows the file count, and `--preview --json` lists every file.

Optional fields that make a better listing: `authors`, `keywords`, `category`, `repository`,
`CHANGELOG.md`, and `examples/`.

**Confirmation.** Published versions are permanent (they can be yanked, not replaced), so
`publish` asks before uploading. In scripts and CI pass `--yes`; without a terminal and without
`--yes`, it refuses. `--preview --json` prints the listing for tools such as .RAV IDE's Packages
view, which shows it before asking.

**Author pages.** `tulpa pkg author <handle>` (and `GET /api/publisher/<handle>`) shows a
developer's profile and every package they own. A handle can be claimed once per registry;
`verified` is a separate badge that registry admins grant.

## How installs work

1. **Resolve.** A backtracking search picks the newest version of every package that satisfies
   all requirements. Versions excluded at this stage are those on a newer channel than the
   project's, those that need a different Tulpa, and yanked versions. While they still fit,
   versions already in `tulpa.lock` are kept, so adding one dependency doesn't upgrade the rest.
   A conflict is reported with every requirement involved (`left 1.0.0 needs motor ^1.0`,
   `right 1.0.0 needs motor ^2.0`).
2. **Lock.** `tulpa.lock` records the exact version, registry, SHA-256, publisher key, release
   signature and capabilities of every package. Commit it: `tulpa pkg install --locked` on
   another machine reproduces the same tree, byte for byte.
3. **Fetch and verify.**
   - Archives go into the cache, keyed by their SHA-256.
   - An archive whose hash differs from the lockfile is refused.
   - So is one whose publisher signature doesn't verify.
   - So is one that unpacks to a different name or version, or contains unsafe paths (absolute
     paths, `..`, symlinks).
4. **Install.**
   - Packages are extracted into `tulpa_modules/<name>/`, written to a temporary directory
     first and then renamed into place.
   - Each install records a hash for every file, which is what `tulpa pkg verify` checks.
   - Packages no longer in the lockfile are removed.
5. **Import.** `import "name"` searches `tulpa_modules/` in the nearest directory with a
   `tulpa.json`, after the standard library.

Yanked versions stay installable from an existing lockfile (so builds keep working), but new
resolutions skip them.

## Security

- **Publisher identity.**
  - Every release is signed with Ed25519 over `tulpa-pkg/1 <name> <version> <sha256>`.
  - The first key to publish a name owns it. Owners can add or remove co-owners.
  - The registry accepts a version only from an owner, and versions are immutable.
  - Registry admins can mark a publisher as verified (`verify-publisher`).
- **Signed requests.**
  - Every write (publish, yank, owners, reviews, issues, profiles, advisories) is a JSON object
    signed by the sender's key. There are no accounts and no passwords.
  - Requests more than 5 minutes old, replayed requests and altered requests are refused.
- **Security scan.** The registry runs it on every publish, and `tulpa pkg scan` runs it locally.
  - Every privileged API the sources use must be declared in `capabilities`. Undeclared use is
    an error and the upload is refused.
  - These are reported as warnings: shell commands, generated code, large encoded blobs, and
    native binaries (which also need the `native` capability).
- **Capability consent.** Installs list each package's capabilities, and `--deny proc,net`
  refuses packages that need them.
- **Advisories.**
  - Registry admins publish advisories (`tulpa pkg advisory <name> <affected> <severity>
    <summary> [--malicious]`). `install` and `audit` check them.
  - A package flagged malicious isn't installed at all.
  - Anyone can report a package with `tulpa pkg issue <name> ... --kind security` or
    `--kind malicious`.
- **Transport.** `https://` registries use TLS 1.3 (rustls). Even over plain HTTP or a
  compromised mirror, integrity comes from the lockfile hashes and the publisher signatures.

The scan reads source text, and in Tulpa every privileged operation is a named module, so the
scan sees all of them. It is a gate and a disclosure, not a sandbox. Run code you don't trust
under the process policy (`TULPA_PROC=deny`) and network policies of your own.

## Running a registry

```sh
tulpa registry serve --root registry                           # http://127.0.0.1:8470
tulpa registry serve --root /srv/tulpa --host 0.0.0.0 --port 443 --tls-cert cert.pem --tls-key key.pem
tulpa registry admin <publisher-key> --root /srv/tulpa         # may verify publishers, publish advisories
```

On top of the static layout, the server answers these:

| Request | Returns or does |
|---|---|
| `GET /api/search?q=&kind=&category=&tag=&author=&sort=` | Search results (`sort`: downloads, recent, new, name, rating) |
| `GET /api/publisher/<handle or key>` | Author page: profile, packages, total downloads |
| `GET /api/package/<name>` | Metadata, versions, owners' profiles, rating, reviews, issues, advisories |
| `GET /api/docs/<name>/<version>` | README, changelog, contribution guide, examples, and an API reference built from the `#` comments above top-level `fn`, `struct` and `const` declarations |
| `POST /api/publish`, `/api/yank`, `/api/owners`, `/api/review`, `/api/issue`, `/api/comment`, `/api/profile`, `/api/advisory`, `/api/verify-publisher` | The signed writes described under [Security](#security) |

It refuses to listen beyond loopback without TLS, unless `--behind-tls-proxy` says a platform
terminates TLS in front of it (see `deploy/registry/` for a container and a Render blueprint).

**Static hosting.** A registry directory also works as a static site, which is how the public
registry runs: the repository's `registry/` folder is published with the website. Static
registries serve installs, search (`search.json`) and advisories. Publishing to one means running
`tulpa pkg publish --registry file://…` and committing the result.

## Distribution across the ecosystem

- **Same archive everywhere.** `.tpkg` archives contain Tulpa sources plus metadata, and they're
  canonical: the same sources always give the same bytes and hash. The same archive therefore
  installs on every desktop OS, in CI, in .RAV IDE projects, and in Tulpa Field.
- **IDE integration.** The IDEs call `tulpa pkg search|info|install|list --json`.
- **Firmware.** Packages that declare `firmware` in `platforms` are bundled into firmware by
  `tulpa bundle` / `tulpa deploy` like any other import.
- **Native code.** Packages that need native code declare `native` and are flagged on publish.
  See per-platform builds below.

### Per-platform native builds

A package carries native builds in `native/<os>-<arch>/`, one folder per target (os `linux`,
`macos`, `windows`, `android`, `ios`; arch `x86_64`, `aarch64`, `armv7`, `x86`, `riscv64`):

```
fastik/
  tulpa.json          "capabilities": ["native", "proc"]
  main.rav            fn solve(x) { proc::run(proc::native("fastik", "solver"), [str(x)]) }
  native/linux-x86_64/solver
  native/linux-aarch64/solver
  native/macos-aarch64/solver
  native/windows-x86_64/solver.exe
```

- **One signed release.** All targets ship in the one archive, so the publisher signature and
  the lockfile hash cover every build. The index lists the release's `targets`.
- **Install keeps one.** `tulpa pkg install` extracts only `native/<this machine>/` (marked
  executable). `--platform <os>-<arch>` or `TULPA_PKG_PLATFORM` installs for another machine,
  such as a Raspberry Pi or an Android device. A package with native builds but none for the
  platform is refused, and the error lists the targets it has.
- **Finding the build.** `proc::native(package, program)` returns the path of the installed
  build for this machine (`.exe` added on Windows). `proc::platform().target` is this
  machine's `<os>-<arch>`.
- **Checks.** Native builds need the `native` capability, which `--deny native` refuses at
  install. Folder names must be valid targets.
- **Building them.** Build each target on its own runner (a CI matrix over Linux, macOS and
  Windows, or cross-compilers), collect the outputs into `native/<target>/`, then
  `tulpa pkg publish` once.

# Tulpa community registry (static mirror)

This directory is the public, read-only Tulpa package registry. The site build copies it to
<https://loqiseaking69.github.io/Tulpa/registry>, the default registry for `tulpa pkg`.

Packages land here through `tulpa pkg publish`, which signs every release with the
publisher's Ed25519 key and runs the security scan:

```sh
tulpa pkg publish --registry file://$PWD/registry     # from the package directory
git add registry && git commit -m "registry: publish <name> <version>"
```

A static mirror serves downloads, search (`search.json`) and advisories. It doesn't take
reviews or issues. For those, run the full service with `tulpa registry serve --root registry`.
See [docs/packages.md](../docs/packages.md).

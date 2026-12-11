# Tulpa community registry (static mirror)

This directory is the public, read-only Tulpa package registry. The site build copies it to
<https://tulpa-website.vercel.app/registry> as a read-only mirror. The default registry for
`tulpa pkg` is the hosted service at <https://registry-production-7223d8f3.up.railway.app> (see [deploy/registry](../deploy/registry/)).

Packages land here through `tulpa pkg publish`, which signs every release with the
publisher's Ed25519 key and runs the security scan:

```sh
tulpa pkg publish --registry file://$PWD/registry     # from the package directory
git add registry && git commit -m "registry: publish <name> <version>"
```

A static mirror serves downloads, search (`search.json`, `handles.json`) and advisories. It
doesn't take writes. Outside developers publish to the hosted registry service
(`tulpa registry serve`, packaged in [deploy/registry](../deploy/registry/)), which is mirrored
here as the read-only fallback.
See [docs/packages.md](../docs/packages.md).

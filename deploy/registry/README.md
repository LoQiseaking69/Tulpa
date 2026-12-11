# Hosted registry

The public registry that outside developers publish to. It is `tulpa registry serve` in a
container with a persistent disk; the static mirror at
`https://tulpa-website.vercel.app/registry` stays online as a read-only fallback.

| File | |
|---|---|
| `Dockerfile` | Builds `tulpa` and runs the registry as an unprivileged user, data on `/data` |
| `entrypoint.sh` | Adds admin keys from `TULPA_REGISTRY_ADMIN_KEYS`, then serves behind the platform's TLS (or with `TULPA_REGISTRY_TLS_CERT`/`_KEY`) |
| `render.yaml` | Render blueprint (web service + 10 GB disk) |

**Live:** <https://registry-production-7223d8f3.up.railway.app> on Railway (project `tulpa-registry`, volume at `/data`), the default
registry for `tulpa pkg`. On Railway the Dockerfile path is set to `deploy/registry/Dockerfile`
and `RAILWAY_RUN_UID=0` lets the container write to the volume.

## Deploy

1. Create the service from `render.yaml` (or any container host with a persistent volume).
2. Set `TULPA_REGISTRY_ADMIN_KEYS` to the registry admins' publisher keys
   (`tulpa pkg key` prints yours). Admins can verify publishers and publish advisories; they
   are never needed to publish a package.
3. Point clients at it: `TULPA_REGISTRY=https://<service>` or `--registry`, and, once it is the
   official endpoint, change `DEFAULT_REGISTRY` in `src/pkg/mod.rs`.
4. Mirror it to the static site periodically (copy `/data/registry` into `registry/`) so
   installs keep working if the service is down.

## Security notes

- `--behind-tls-proxy` serves plain HTTP and must only be used where the platform terminates
  TLS in front of the container and the container port is not reachable directly.
- Writes are Ed25519-signed requests with a ±5 minute window and replay protection. The replay
  set lives in memory, so run a single instance.

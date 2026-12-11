#!/bin/sh
# Registers admin keys from TULPA_REGISTRY_ADMIN_KEYS, then serves the registry on /data.
set -eu
root="${TULPA_REGISTRY_ROOT:-/data/registry}"
mkdir -p "$root"
if [ -n "${TULPA_REGISTRY_ADMIN_KEYS:-}" ]; then
  for k in $(echo "$TULPA_REGISTRY_ADMIN_KEYS" | tr ',' ' '); do
    tulpa registry admin "$k" --root "$root" >/dev/null
  done
fi
if [ -n "${TULPA_REGISTRY_TLS_CERT:-}" ]; then
  exec tulpa registry serve --root "$root" --host 0.0.0.0 --port "${PORT:-8470}" \
    --tls-cert "$TULPA_REGISTRY_TLS_CERT" --tls-key "$TULPA_REGISTRY_TLS_KEY"
fi
exec tulpa registry serve --root "$root" --host 0.0.0.0 --port "${PORT:-8470}" --behind-tls-proxy

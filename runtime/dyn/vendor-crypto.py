"""Joins the pinned Monocypher and BLAKE2s reference sources into runtime/dyn/crypto.c."""
import re
import sys

V = sys.argv[1]
mh = open(f"{V}/Monocypher/src/monocypher.h").read()
mc = open(f"{V}/Monocypher/src/monocypher.c").read().replace('#include "monocypher.h"', "/* monocypher.h is above */")
bh = open(f"{V}/BLAKE2/ref/blake2.h").read()
bi = open(f"{V}/BLAKE2/ref/blake2-impl.h").read()
bs = open(f"{V}/BLAKE2/ref/blake2s-ref.c").read()
bs = bs.replace('#include "blake2.h"', "/* blake2.h is above */").replace('#include "blake2-impl.h"', "/* blake2-impl.h is above */").replace("#include <stdio.h>", "")
bs = re.sub(r"#if defined\(SUPERCOP\).*?#endif\n", "", bs, flags=re.S)
bs = re.sub(r"#if defined\(BLAKE2S_SELFTEST\).*\Z", "", bs, flags=re.S)
macros = sorted(set(re.findall(r"^#define\s+(\w+)", mc, re.M)))
hdr = """/* ---------------------------------------------------------------- vendored cryptography
 *
 * Primitives for Tulpa Link encryption in firmware (Noise_XX_25519_ChaChaPoly_BLAKE2s), used
 * unmodified apart from joining the files into this one:
 *
 *  - Monocypher 4.0.2 (https://monocypher.org, commit 0d85f98c9d9b0227e42cf795cb527dff372b40a4):
 *    X25519 and RFC 8439 ChaCha20-Poly1305 (crypto_aead_init_ietf), crypto_wipe.
 *    Dual-licensed BSD-2-Clause or CC0-1.0; see the notice in the code below.
 *  - The BLAKE2 reference implementation (https://github.com/BLAKE2/BLAKE2, ref/, commit
 *    ed1974ea83433eba7b2d95c5dcd9ac33cb847913): BLAKE2s. CC0-1.0, OpenSSL or Apache-2.0.
 *
 * No primitive is implemented by Tulpa. Regenerate with `runtime/dyn/vendor-crypto.sh`. */
#include <stdint.h>
#include <stddef.h>
#include <string.h>
"""
sys.stdout.write(
    hdr
    + "\n/* ======== monocypher.h ======== */\n" + mh
    + "\n/* ======== monocypher.c ======== */\n" + mc + "\n"
    + "\n".join(f"#undef {m}" for m in macros)
    + "\n/* both libraries have a static rotr64: give BLAKE2's its own name */\n#define rotr32 blake2_rotr32\n#define rotr64 blake2_rotr64\n"
    + "\n/* ======== blake2.h ======== */\n" + bh
    + "\n/* ======== blake2-impl.h ======== */\n" + bi
    + "\n/* ======== blake2s-ref.c ======== */\n" + bs
    + "\n#undef BLAKE2_PACKED\n#undef rotr32\n#undef rotr64\n"
)

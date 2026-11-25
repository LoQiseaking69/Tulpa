# DePIN: identidad de dispositivos y contribuciones verificables

`depin::` y `std/depin` dan a un dispositivo Tulpa una identidad criptográfica y le permiten demostrar el trabajo que aporta a una red de infraestructura física descentralizada (DePIN): cómputo, almacenamiento, ancho de banda, sensado, tareas robóticas. Un verificador admite dispositivos, comprueba sus recibos firmados y cierra cada época en una raíz de Merkle y unos totales por dispositivo. Esa raíz y esos totales son todo lo que necesita un programa de liquidación, sea cual sea la cadena que paga.

El módulo es independiente de la cadena y no depende de la red. No añade crates: usa el crate `ring` que Tulpa ya incluye para la seguridad de Link.

⟦CODE 0⟧

El programa ejecutable completo es [`examples/depin`](../examples/depin/main.rav): tres dispositivos en una red Tulpa Link simulada, un nodo verificador, repeticiones rechazadas, límites, trabajo duplicado y un intento de ataque sybil, y después la liquidación y una prueba de Merkle.

## Identidad

| Llamada | Resultado |
|---|---|
| `depin::identity(path=nil, create=false)` | la clave del dispositivo en disco. Por defecto `$TULPA_DEPIN_HOME/device.key`, si no `~/.tulpa/depin/device.key`. Se crea con modo 0600; se rechaza si el grupo u otros pueden leerla. |
| `depin::ephemeral(seed_hex=nil)` | una clave en memoria. Con una semilla de 64 dígitos hexadecimales es determinista (simulación y pruebas). |

Un `DeviceIdentity` tiene `pubkey()` (alias `address()`), `public_hex()`, `fingerprint()`, `source()` y `sign(kind, payload)`.

Las claves son **Ed25519**, así que `pubkey()` está en base58 y es también una dirección válida de Solana. La clave del dispositivo es distinta de la clave de Tulpa Link (X25519, usada para las sesiones Noise). `Device.bind_link(hex)` firma una declaración `link-binding` que une ambas.

## Sobres

`id.sign(kind, payload)` devuelve:

⟦CODE 1⟧

La firma cubre exactamente estos bytes:

⟦CODE 2⟧

El JSON canónico tiene las claves de objeto ordenadas, sin espacios, y los enteros escritos como enteros. Como el tipo (kind) va dentro de los bytes firmados, una atestación no puede reutilizarse como recibo. `depin::message(kind, payload)` devuelve la cadena exacta, para que otros firmantes puedan reproducirla:

- **Una billetera** (Phantom, Solflare, un Ledger) la firma con `signMessage`. Así se produce el aval del propietario en escritorio o móvil.
- **El programa Ed25519 de Solana** la verifica, de modo que un programa en cadena puede comprobar la firma de un dispositivo mediante introspección de instrucciones.

| Llamada | Resultado |
|---|---|
| `depin::verify(env, signer=nil, kind=nil)` | `true` si la firma es válida y el firmante y el tipo coinciden cuando se indican |
| `depin::open(env)` | `{kind, payload, signer}`. Lanza un error si el sobre no es válido. |
| `depin::canonical(value)` | JSON canónico |
| `depin::sha256(data)` / `depin::leaf(data)` | resumen hexadecimal / hash de hoja de Merkle |
| `depin::base58_encode(hex_or_bytes)` / `depin::base58_decode(s)` | base58 ⇄ hexadecimal |

**Usa enteros para todo lo que se sume o se pague.** Los flotantes se serializan de forma determinista en Tulpa, pero otros lenguajes pueden imprimirlos de otra manera y eso rompe las firmas. Expresa las cantidades en una unidad base: `gpu_ms`, `byte_hours`, `tasks`.

## Admisión (anti-sybil)

Conseguir que se admita un dispositivo lleva tres pasos. Cada uno cierra un agujero:

1. `led.challenge(device)` emite un nonce nuevo de 16 bytes. Solo puede usarse una vez.
2. El **dispositivo** firma una `attestation`: `{network, device, owner, nonce, claims}`. `claims` contiene datos de hardware y firmware (modelo, hash del firmware y, más adelante, una cotización de TPM o de elemento seguro).
3. La **billetera del propietario** firma un `endorsement`: `{network, device, owner, nonce}`.

`led.admit(attestation, endorsement)` rechaza un dispositivo cuando:

- alguna de las firmas no es válida
- los sobres son de otra red
- el propietario y el dispositivo son la misma clave
- el nonce ha caducado o no se emitió
- el dispositivo ya está registrado
- el propietario ya tiene `max_devices_per_owner` dispositivos activos

Sin la firma del propietario, cualquiera podría inundar la red con claves. Con ella, la resistencia a ataques sybil depende de lo costosas que sean las billeteras, más el límite por propietario. Los límites ponderados por stake llegarán con el programa en cadena (consulta [el plan del ecosistema](ecosystem_plan.md)).

## Recibos

`dev.receipt(epoch, resource, amount, work_id, evidence=nil)` firma:

⟦CODE 3⟧

`led.accept(env)` devuelve `{ok: true, leaf}` o `{ok: false, reason}`. El motivo empieza por una categoría: `signature`, `kind`, `network`, `signer`, `malformed`, `unregistered`, `revoked`, `replay`, `epoch`, `resource`, `cap` o `duplicate`. `led.summary().rejected` cuenta los rechazos por categoría.

| Regla | Por qué |
|---|---|
| `seq` estrictamente mayor que el último `seq` aceptado del dispositivo | Impide repeticiones. `Device` usa por defecto el reloj de pared en milisegundos (`clock: true`), así que la secuencia sobrevive a los reinicios. Un reloj que retrocede falla de forma segura: el recibo se rechaza, nunca se cuenta dos veces. |
| `epoch` ≤ la actual y ≥ la actual − `grace_epochs`, no cerrada y no anterior a la admisión | Se rechazan las reclamaciones tardías o con fecha retroactiva. |
| `amount` ≤ el límite del recurso por dispositivo y por época | Acota lo que puede reclamar una clave. Las reclamaciones excesivas se rechazan y se registran en `led.flags()`. |
| `work_id` único por época | Un trabajo no puede pagarse dos veces. Un segundo dispositivo que reclama el trabajo de otro se marca como `duplicate_work`. |
| dispositivo no revocado | `led.revoke(device, reason)` surte efecto de inmediato. |

`evidence` es un hash opcional de la salida del trabajo. Permite que un auditor o un protocolo de impugnación vuelva a ejecutarlo y compare. Los recibos resumen el trabajo. Los flujos de telemetría y el tráfico de control siguen en temas normales de Link y nunca pasan por el libro mayor.

## Épocas y liquidación

| Llamada | Resultado |
|---|---|
| `led.advance(epoch)` | inicia una época posterior. Los recibos dentro de `grace_epochs` siguen aceptándose. |
| `led.close(epoch)` | `{epoch, root, count, totals}`. Congela la época y pasa a la siguiente. |
| `led.closed(epoch)` | ese resultado de nuevo, o `nil` |
| `led.proof(epoch, i)` | `{leaf, root, proof: [{hash, left}]}` para el recibo `i` |
| `depin.merkle_verify(leaf, proof, root)` | comprueba una prueba |
| `depin::merkle_root(leaves)` / `depin::merkle_proof(leaves, i)` | el árbol sobre tus propias hojas |

El árbol calcula las hojas como `SHA-256(0x00 ‖ signed message)` y los nodos como `SHA-256(0x01 ‖ left ‖ right)`. Un nodo impar sube sin cambios, nunca se duplica, así que dos listas de recibos distintas no pueden compartir raíz. Una época vacía tiene la raíz todo ceros.

## Recompensas

`depin.score(totals, weights)` convierte `{device: {resource: amount}}` en un peso entero por dispositivo: la suma de `amount × weight[resource]`.

`depin::rewards(weights, pool)` reparte un `pool` entero de unidades base (por ejemplo, unidades base del token según los decimales de su emisión) en proporción a esos pesos. Usa redondeo por mayor resto, con los empates resueltos por orden de clave, y aritmética de 128 bits. Las partes siempre suman exactamente `pool`, y las mismas entradas dan siempre el mismo reparto. Así, un backend, un auditor y un programa en cadena pueden coincidir hasta la última unidad.

El calendario de emisión (cuánto vale `pool` en cada época) es una decisión de tokenómica. No está codificado aquí.

## Persistencia

`led.export()` devuelve el estado completo como JSON canónico: dispositivos, números de secuencia, recibos pendientes, épocas cerradas con sus hojas, marcas y recuentos de rechazos.

`depin.load(state)` reconstruye un libro mayor a partir de esa exportación y vuelve a verificarlo todo:

- cada recibo pendiente vuelve a pasar por el proceso normal de aceptación, firma incluida
- la raíz de cada época cerrada se recalcula a partir de sus hojas

Una exportación manipulada se rechaza.

## Sobre Tulpa Link

`depin.serve_verifier(node, ledger)` ofrece estos servicios en un nodo Link:

- `/depin/<network>/challenge`
- `/depin/<network>/admit`
- `/depin/<network>/receipt`
- `/depin/<network>/summary`

En el lado del dispositivo, `dev.join(node, endorse_fn)` y `dev.submit(node, receipt)` los llaman. Sobre UDP, estas llamadas viajan dentro de las sesiones Noise_XX de Link. Aun así, los recibos están firmados por sí mismos, así que se verifican igual sea cual sea el medio: Link, HTTP o un archivo.

## Cliente de la API HTTP

`depin.Api(url: ...)` se comunica con la `depin-api` de HermiTech, o con cualquier servidor que implemente la misma `/v1`. Usa `curl` a través de `proc::`, así que se aplica la política de procesos.

| Método | Qué hace |
|---|---|
| `challenge(device)` | obtiene un nonce de un solo uso para la atestación |
| `admit(attestation, endorsement)` | pide al servidor que admita el dispositivo |
| `submit(receipt)` / `submit_batch(list)` | envía recibos; devuelve `{ok, leaf}` o `{ok: false, reason}` |
| `claims(wallet)` | lee los pagos reclamables de una billetera |
| `health()` / `network()` | estado del servidor |
| `next_workload(id)`, `report_status(id, status)`, `commands(id, after)` | peticiones firmadas con la clave del dispositivo (cabeceras `x-tulpa-*` sobre el hash del cuerpo) |

## Lo que este módulo no es

- No mueve tokens ni envía transacciones. La liquidación es un componente aparte que lee las épocas cerradas.
- No demuestra que el trabajo ocurriera físicamente. Demuestra **quién** reclama **qué** y aplica límites a las reclamaciones. Cuánto puedes confiar en una reclamación depende de la evidencia, de las auditorías por muestreo y de la atestación de hardware en `claims`. La cotización de un elemento seguro es el siguiente paso previsto.
- Las cifras de recompensa calculadas aquí son aritmética sobre reclamaciones. No son proyecciones financieras.

## Liquidación (independiente de la cadena)

Una época cerrada se liquida en dos pasos.

1. **Pagos.** `depin.payouts(ledger, batch, weights, pool)` reparte `pool` entre los dispositivos según su puntuación. Después suma la parte de cada billetera propietaria y construye el **árbol de pagos**, con una hoja por destinatario.
2. **Envío.** Un adaptador envía el árbol. `depin.settle(adapter, ledger, batch, weights, pool)` hace ambos pasos.

Una hoja de pago es binaria y de ancho fijo, así que cualquier cadena puede reconstruirla sin JSON:

⟦CODE 4⟧

El árbol usa la misma regla de nodos que los recibos. `depin::payout_leaf(epoch, recipient, amount)` y `depin::payout_tree(epoch, {recipient: amount})` devuelven `{epoch, root, total, count, claims}`, y cada reclamación lleva su propia `proof`.

| Adaptador | Qué hace |
|---|---|
| `depin.NullSettlement()` | guarda los envíos en memoria (simulación, pruebas) |
| `depin.FileSettlement(dir: "...")` | escribe `epoch-N.json` (`tulpa-depin-settlement/1`) para un liquidador externo |
| tu propio `struct X impl Settlement` | `name()` y `submit(batch, tree)`, para otra cadena o una base de datos |

El servicio de liquidación TLP de HermiTech lee estos lotes y publica la raíz en el programa de recompensas de Solana. Los destinatarios reclaman allí con su prueba. Nada en Tulpa depende de TLP ni de Solana. Una red puede liquidar en cualquier cadena, o en ninguna.

**Billeteras externas.** Las billeteras de navegador, de teléfono y de hardware firman `depin.message(kind, payload)` por su cuenta. `depin.external_envelope(kind, payload, pubkey, sig)` envuelve el resultado y lo verifica.

## Calendario de emisión

`depin.emission(epoch, allocation, era_epochs = 104)` da las unidades base liberadas en una época. La asignación se libera en eras de reducción a la mitad: la era *k* libera `allocation / 2^(k+1)`, repartida a partes iguales entre sus `era_epochs` épocas. El total nunca puede superar `allocation`. El programa de recompensas de Solana usa la misma fórmula como límite en cadena. Con la asignación propuesta de TLP para contribuidores, de 500.000.000 tokens (9 decimales), y épocas semanales, la época 0 libera 2.403.846,15 TLP, y la tasa se reduce a la mitad cada 104 semanas.

## Línea de comandos

⟦CODE 5⟧

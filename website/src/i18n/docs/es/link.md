# Tulpa Link: middleware robótico

Tulpa Link conecta las partes de un sistema robótico: robots, sensores, controladores y herramientas en una máquina o a través de una red. Está hecho para Tulpa y no es una copia de ROS 2 ni de DDS:

- **Las unidades forman parte del tipo.** Un tema declarado como `[m/s]` solo acepta velocidades. Un suscriptor que declara `[m]` para el mismo tema se informa como incompatible cuando los nodos se descubren. Los valores viajan en el SI, así que un suscriptor `[cm]` y un publicador `[m]` interoperan con exactitud.
- **El mismo programa funciona en una red simulada.** El transporte por defecto es una red dentro del proceso, sobre el reloj virtual, con latencia, variación, pérdidas y particiones controladas por semilla, así que una prueba distribuida es reproducible.
- **Sin intermediario, sin IDL, sin generación de código.** Los nodos se descubren entre sí; un esquema es un valor de Tulpa.
- **Los datos remotos funcionan con las construcciones de seguridad del lenguaje.** Cada tema expone una señal, así que las reglas `when` y las envolventes `always` pueden vigilar datos de otra máquina.

⟦CODE 0⟧

## Nodos y transportes

`link.node(name, domain: 0, transport: nil, peers: [], security: nil, trust: nil, cipher: nil, identity: nil)`

| Transporte | Uso |
|---|---|
| `"sim"` (por defecto) | Todos los nodos del programa comparten una red determinista. Dale forma con `link.network(latency: 2[ms], jitter: 1[ms], loss: 0.1, seed: 7)` y corta enlaces con `link.partition(a, b)`. |
| `"udp"` | Sockets reales. Los nodos de un mismo host y de la misma red local se encuentran solos. Pasa `peers: ["10.0.0.7"]` para hosts a los que no llega la difusión. |

Define `TULPA_LINK=udp` para cambiar todo un programa sin editarlo. Los nodos solo ven a los nodos del mismo `domain` (de 0 a 200 en UDP).

Un nodo hace su trabajo cuando gira: `node.spin()`, `link.spin_all()` o `link.spin_for(duration, period)`. Llama a uno de ellos desde tu bucle de control.

## Temas

⟦CODE 1⟧

**Esquemas**

| Esquema | Acepta |
|---|---|
| `"any"` | cualquier cosa que se pueda enviar; compatible con todos los esquemas |
| `"int"`, `"float"`, `"bool"`, `"str"` | ese tipo |
| `"[m/s]"` | una magnitud con esa dimensión; los valores recibidos se muestran en la unidad declarada |
| `["[m]"]` | una lista de ese esquema |
| `{x: "[m]", ok: "bool"}` | un registro con exactamente esos campos |

Un valor que no encaja es un error en `publish`, por ejemplo `/rover/speed: expected a quantity in [m/s], got a quantity in [m]`.

**Calidad de servicio**

| Opción | Efecto |
|---|---|
| mejor esfuerzo (por defecto) | Los mensajes tardíos y duplicados se descartan; no se reenvía nada. Para flujos de sensores. |
| `reliable: true` (en ambos extremos) | Llegan todos los mensajes, en orden. El publicador guarda `keep` mensajes para reenviarlos. |
| `latched: true` | Un suscriptor que se une tarde recibe el último valor. Para mapas y configuración. |
| `deadline: 100[ms]` | Se dispara un evento `deadline` si no llega ningún mensaje durante ese tiempo. |

## Servicios y parámetros

⟦CODE 2⟧

Las peticiones se reenvían hasta obtener respuesta, y un servidor ejecuta cada petición una sola vez. Un error lanzado por el manejador se lanza en el llamante. `call` lanza un error si nadie ofrece ese nombre o si pasa el tiempo límite.

`serve_with_caller(name, f)` también pasa el llamante: `f(request, {peer, node, key})`. En un nodo seguro, `key` es la clave pública del llamante (hexadecimal) tal como la autenticó el handshake de Noise, así que un servicio puede autorizar por clave. En un nodo no seguro es `nil`. La ejecución remota de procesos (`serve_exec` de `std/proc`) se basa en esto.

⟦CODE 3⟧

⟦CODE 4⟧

## Eventos y el grafo

`node.on_event(f)` recibe diccionarios `{kind, ...}`: `peer_joined`, `peer_lost` (tras 1,5 s de silencio, o de inmediato cuando el par se cierra), `deadline` e `incompatible` (con el motivo). `node.peers()` lista los nodos visibles en ese momento. `node.graph()` devuelve cada nodo con los temas que publica y a los que se suscribe y los servicios que ofrece.

Desde un terminal, en una red UDP:

⟦CODE 5⟧

.RAV IDE muestra el mismo grafo en su panel Network.

## Formato de transmisión

Un datagrama UDP por paquete, little-endian:

⟦CODE 6⟧

| Tipo | Cuerpo |
|---|---|
| 1 announce | nombre y, por cada extremo: rol (0 pub, 1 sub, 2 servicio), tema, hash del esquema u32, indicadores (1 fiable, 2 persistente), última secuencia u64 |
| 2 data | tema, secuencia u64, marca de tiempo f64, valor |
| 3 nack | tema, número u16, secuencias |
| 4 request | servicio, id de petición u64, valor |
| 5 reply | id de petición u64, ok u8, valor |
| 6 bye | nada |

Las cadenas son una longitud u16 más UTF-8. Los valores llevan etiqueta: 0 nil, 1 false, 2 true, 3 int (i64), 4 float (f64), 5 cadena (longitud u32), 6 lista (número u32), 7 diccionario (número u32, pares clave/valor), 8 magnitud (f64 en el SI y después ocho exponentes de dimensión i8: m, kg, s, A, K, mol, cd, rad).

Los nodos se anuncian cada 250 ms. En UDP, un nodo se asocia al primer puerto libre de `7400 + 16 × domain ... + 15` y se anuncia en esos puertos de localhost, en la dirección de difusión y en cada dirección de `peers`. Los datos se envían directamente a los suscriptores coincidentes.

## Seguridad

En UDP, los nodos están **cifrados y autenticados mutuamente por defecto** (versión 2 del formato). En la red `sim` dentro del proceso, la seguridad está desactivada salvo que la pidas (`security: "required"`), lo que te da una forma determinista de probar código seguro.

⟦CODE 7⟧

| Opción | Valores |
|---|---|
| `security` | `"required"` (por defecto en UDP) u `"off"`. Off nunca se elige automáticamente. |
| `trust` | `"keyring"` (por defecto: tu propia clave más el archivo `trusted`), una lista de claves públicas (solo esas) o `"any"` (cifrado, pero se acepta cualquier clave, así que no hay protección frente a un ataque de intermediario) |
| `cipher` | `"chacha20-poly1305"` (por defecto) o `"aes-256-gcm"`. Ambos pares deben usar el mismo. |
| `identity` | ruta a un archivo de clave (por defecto `~/.tulpa/link/identity.key`, o `$TULPA_LINK_HOME`) |

### Claves

⟦CODE 8⟧

Desde los programas, las mismas operaciones son `tlink::identity() trust(key, label) untrust(key) revoke(key, reason) trusted() revoked()`. `tlink::recheck(node)` descarta las sesiones activas cuya clave se haya revocado desde que empezaron.

- **Almacenamiento de claves.** El archivo de identidad contiene un par de claves X25519. Se crea con modo 0600 en un directorio 0700, y Tulpa se niega a cargarlo si otros usuarios pueden leerlo. Se crea de forma atómica, así que dos nodos que arrancan a la vez siempre comparten una identidad.
- **Apps anfitrionas.** Tulpa Field y otras integraciones pueden entregar a Tulpa una clave guardada en el almacenamiento de la plataforma (Android Keystore, iOS Keychain) con `tulpa::link_sec::set_host_identity(private_key)` en lugar de usar un archivo.
- **Lo que nunca se expone.** Las claves privadas nunca aparecen en la salida, los eventos, `info()` ni la salida de `Debug`.
- **Misma identidad, mismo principal.** Los nodos iniciados con la misma identidad confían entre sí sin configuración. Eso cubre una máquina, o los procesos de un mismo usuario.
- **Recuperación tras perder una clave.** Revoca la clave perdida en cada par, ejecuta `rotate` en el dispositivo y luego confía en la clave nueva.

### Protocolo

1. **Descubrimiento.** Cada nodo difunde una pequeña baliza en claro con su id de nodo y su nombre. Los anuncios de temas y servicios nunca se difunden; viajan sellados, solo a pares autenticados.
2. **Handshake.** El nodo con el id más bajo inicia `Noise_XX_25519_<cipher>_BLAKE2s` con el otro nodo (Noise es el marco sobre el que está construido WireGuard). El handshake ofrece autenticación mutua de las claves estáticas, secreto hacia adelante gracias al Diffie-Hellman efímero y nombres de nodo transmitidos cifrados. El prólogo vincula `tulpa-link/2`, el dominio y el cifrado, así que un par que no coincide hace fallar el handshake en lugar de negociar a la baja.
3. **Comprobación de confianza.** La clave estática del par debe ser de confianza y no estar revocada. Si no lo es, se abandona el handshake y un evento `peer_rejected` informa de la clave y el motivo.
4. **Transporte.** Cada paquete de Link se sella con AEAD bajo las claves de sesión, con un contador explícito de 64 bits. La cabecera exterior se repite dentro del texto cifrado y se compara tras descifrar. Una ventana deslizante de 1024 paquetes rechaza las repeticiones. Los paquetes enviados antes de que exista una sesión se encolan (hasta 64) y se entregan cuando existe. Se sigue a un par que cambia de dirección en cuanto sus paquetes se autentican.
5. **Renovación de claves.** El iniciador renegocia cada 120 s. Una sesión no puede enviar después de 180 s.

El protocolo está implementado con [snow](https://github.com/mcginty/snow) (Noise), cuyas primitivas son X25519, ChaCha20-Poly1305 o AES-256-GCM, y BLAKE2s. Tulpa no implementa ningún algoritmo criptográfico propio.

### Modelo de amenazas

| Atacante | Resultado |
|---|---|
| Alguien que escucha la red | Solo ve las balizas: ids de nodo, nombres de nodo y volumen de tráfico. Los temas, valores, servicios y parámetros van cifrados. |
| Atacante activo (inyectar, modificar, repetir, reordenar) | Los paquetes falsificados o modificados no superan la autenticación. La ventana rechaza las repeticiones. Se detectan los cambios en la cabecera. |
| Intermediario que presenta su propia clave | Se rechaza salvo que esa clave sea de confianza. Con `trust: "any"`, este ataque tiene éxito; eso es lo que significa "any". |
| Relé o puente que reenvía datagramas | Puede descartar, retrasar o reordenar, pero no leer ni falsificar. Las sesiones van de extremo a extremo entre identidades de nodo. |
| Clave de dispositivo robada | Revócala en todas partes. Las sesiones grabadas antes del robo siguen siendo privadas (secreto hacia adelante). |
| Rebaja a texto en claro o a un cifrado más débil | Los paquetes v1 en claro se descartan y se informan como `insecure_peer`. El cifrado está vinculado al handshake. |
| Denegación de servicio | Fuera del alcance más allá de lo básico: los inicios de handshake están limitados por dirección y las colas están acotadas. |

No protegido: quién habla con quién y cuándo (análisis de tráfico), los nombres de nodo en las balizas y todo lo que ocurra en un nodo comprometido.

### Firmware

El nodo de la VM para firmware habla el mismo formato v2 que el host: handshakes Noise_XX_25519_ChaChaPoly_BLAKE2s, paquetes sellados, la ventana contra repeticiones y la renovación de claves, así que una placa y un nodo del host cifran de extremo a extremo, directamente sobre UDP o a través de `tulpa link bridge` en una UART. Se prueba contra la implementación del host.

- **Valores por defecto.** Los nodos UDP y UART son seguros por defecto, como en el host. La red simulada sigue en claro. `security: "off"` (en ambos lados) mantiene Link v1 en claro.
- **Primitivas.** Incluidas sin modificar: [Monocypher](https://monocypher.org) 4.0.2 para X25519 y ChaCha20-Poly1305 de RFC 8439, y la implementación de referencia de BLAKE2 para BLAKE2s (`runtime/dyn/crypto.c`, regenerado a partir de commits fijados con `vendor-crypto.sh`). Los nodos de firmware usan solo ChaCha20-Poly1305; AES-GCM es solo para el host.
- **Aleatoriedad.** Las claves efímeras vienen de `tulpa_hal_random()`: el sistema operativo en Linux, el RNG por hardware en el ESP32 (`esp_fill_random`) y `pico_rand` en RP2040/RP2350. Un port de HAL personalizado sin esta función no puede iniciar un nodo seguro.
- **Identidad.** Una placa no tiene archivo de clave, así que su identidad se incluye en la imagen:

  ```sh
  TULPA_LINK_HOME=keys/rover tulpa link id                # create the board's key once
  tulpa build rover.rav --target rp2040 --dynamic --link-identity keys/rover/identity.key
  tulpa link trust <the key it printed> rover             # on the computers it talks to
  ```

  `TULPA_LINK_IDENTITY=<file>` hace lo mismo para compilaciones con CMake (la plantilla de proyecto de ESP-IDF). La clave va solo al archivo objeto, no al `.ll` que queda al lado. En compilaciones para Linux sin clave incluida, el nodo usa el archivo de clave como en el host.
- **Confianza.** `trust: [keys]` y `trust: "any"` funcionan como en el host. En Linux también se aplican los archivos del llavero (`trusted`, `revoked`). En un microcontrolador, lista las claves que debe aceptar.

Los programas UDP escritos antes de la seguridad de Link cifran por defecto. Los nodos que comparten identidad (el mismo usuario en una máquina) siguen funcionando sin cambios. Los nodos de otras máquinas necesitan `tulpa link trust` una vez, o `security: "off"`.

### TLS 1.3 para canales TCP

La cosimulación funciona sobre TCP, y las conexiones remotas usan TLS 1.3:

⟦CODE 9⟧

- **Solo TLS 1.3.** La implementación es rustls con el proveedor ring. Un servidor que ofrezca TLS 1.2 hace fallar el handshake.
- **Identidad del servidor.** El certificado del servidor se comprueba contra tu paquete `ca`, o contra las raíces de Mozilla si no se indica `ca`.
- **TLS mutuo.** `cert` y `key` presentan un certificado de cliente.
- **Los valores por defecto** vienen de `TULPA_TLS_CA`, `TULPA_TLS_CERT` y `TULPA_TLS_KEY`.
- **Texto en claro.** `cosim::connect` rechaza el texto en claro hacia cualquier destino que no sea loopback salvo que se defina `TULPA_COSIM_INSECURE=1`.
- **El servidor de .RAV IDE.** `python -m tulpa_bridge serve --model m.xml --host 0.0.0.0 --tls-cert srv.pem --tls-key srv.key [--client-ca clients.pem]` aloja un cosimulador para programas remotos (desde Python: `CoSimServer(..., tls=tls_context(cert, key, client_ca))`). Solo sirve TLS 1.3 y se niega a escuchar más allá de loopback sin TLS.

## En un microcontrolador

`import "std/link"` funciona en firmware. Un programa que lo usa se ejecuta en la [VM de Tulpa para firmware](embedded.md#the-whole-language-on-a-microcontroller), que contiene una implementación en C del nodo: el mismo formato de transmisión, el cifrado (consulta [Firmware](#firmware)), el descubrimiento, los esquemas, la entrega fiable y persistente, los servicios y los parámetros. Se prueba contra la implementación del host en ambos sentidos (un nodo de firmware y un nodo del host intercambiando un tema fiable y una llamada a servicio, cifrados y en claro).

| Placa | Transporte | Cómo llega a la flota |
|---|---|---|
| Familia ESP32 | `"udp"` (por defecto) | Wi-Fi. Configura la red en `idf.py menuconfig` → Tulpa (`TULPA_WIFI_SSID`, `TULPA_WIFI_PASSWORD`); la plantilla del proyecto se conecta antes de que arranque el programa |
| Raspberry Pi y otras placas Linux | `"udp"` (por defecto) | la red de la placa |
| RP2040 y otras placas sin pila de red | `"uart"` | un cable serie hasta un ordenador que ejecute `tulpa link bridge` |
| la placa simulada (`--target sim`) | `"sim"` (por defecto) | la red dentro del proceso, con `link.network(latency:, loss:, seed:)` |

⟦CODE 10⟧

⟦CODE 11⟧

El puente solo reenvía datagramas, así que la sesión se establece entre la placa y el nodo del ordenador: el puente no puede leer ni falsificar el tráfico.

El puente es una herramienta para Linux. Reenvía al dominio UDP cada paquete de la placa y a la placa cada paquete que recibe en el dominio, así que el nodo de la placa aparece en `tulpa link graph` como cualquier otro, y los temas, servicios y parámetros funcionan en ambos sentidos. Una trama serie es `COBS(id del nodo destino: u64, 0 para todos | paquete | CRC-16/CCITT)` seguida de un byte cero.

`examples/firmware_vm` es un programa completo: un árbol de comportamiento, una máquina de estados y un nodo, que se ejecuta sin cambios en el simulador y en una Pico.

## Límites

- El firmware compilado estáticamente no tiene nodo; un programa de firmware que importa `std/link` se ejecuta en la VM de Tulpa (ver más abajo).
- Los nodos de firmware cifran solo con ChaCha20-Poly1305 (AES-GCM es solo para el host), y una placa necesita que su identidad se incluya al compilar (consulta [Firmware](#firmware)).
- Un datagrama lleva un mensaje, así que un mensaje tiene que caber en 64 KiB.

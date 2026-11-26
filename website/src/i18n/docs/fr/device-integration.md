# Intégration des appareils avec Tulpa

Chaque appareil est un objet intégré. Le même script s’exécute face à l’un de deux backends :

| Backend | Sélection | Avec quoi il dialogue |
|---------|-------------|------------------|
| **sim** (par défaut) | `--sim` ou rien | un bus en mémoire : déterministe, scriptable, qui journalise chaque transaction |
| **linux** | `--hw` ou `TULPA_BACKEND=linux` | GPIO sysfs, `/dev/i2c-N`, `/dev/spidevB.C`, TTY série |

`sim::backend()` renvoie `"sim"` ou `"linux"`, si bien qu’un script peut précharger de fausses données de capteurs uniquement en simulation. Ajoutez `--trace` pour afficher sur stderr chaque appel d’appareil et son résultat.

Le même code d’appareil se compile aussi en natif (`tulpa build`). Il peut tourner sur le bus simulé (`--target sim --exe`), sur du matériel Linux (`--target linux --exe`) ou en firmware de microcontrôleur (`--target rp2040`, `esp32`, `esp32c3`, ...) via une petite HAL C par carte. Voir [Cibles natives et embarquées](embedded.md), et le [SDK des pilotes](drivers.md) pour écrire des pilotes réutilisables.

## GPIO

⟦CODE 0⟧

Écrire sur une broche configurée en entrée est une erreur, pas une opération silencieusement ignorée.

**Notes matérielles :**
- **Périphérique caractère (par défaut).** Quand `/dev/gpiochip0` existe, les lignes sont demandées via l’uAPI GPIO v2 du noyau. C’est l’interface moderne : pas d’export, pas de décalage de numérotation.
  - Les numéros de broches sont des décalages de ligne sur la puce. Sur un Raspberry Pi, ce sont les numéros BCM.
  - Choisissez une autre puce avec `TULPA_GPIO_CHIP=gpiochip4`.
  - Il vous faut un accès en lecture/écriture au périphérique de la puce, généralement via le groupe `gpio`.
- **Repli sysfs.** Utilisé quand aucun périphérique de puce n’existe, ou forcé avec `TULPA_GPIO=sysfs`. Il passe par `/sys/class/gpio`. Sur les noyaux où la numérotation sysfs est décalée, réglez `TULPA_GPIO_BASE` sur la base de la puce ; `cat /sys/class/gpio/gpiochip*/base` l’affiche.

## I2C

⟦CODE 1⟧

Toutes les lectures de registres (`read_reg`, `read_regs`, `read_u16`, `read_i16`, `write_read`) utilisent une seule transaction `I2C_RDWR` avec **start répété**, ce qu’attendent la plupart des capteurs. `read_u16(reg, "little")` / `read_i16(reg, "little")` gèrent les appareils little-endian.

## SPI

⟦CODE 2⟧

## UART

⟦CODE 3⟧

Débits pris en charge : de 1200 à 1 000 000 bauds, par paliers standard. Le port est placé en mode brut 8N1.

## Contrôleur PID

⟦CODE 4⟧

## PWM et servos

⟦CODE 5⟧

Dans le simulateur, `sim::pwm(chip, channel)` renvoie `{period_ns, duty_ns, enabled}`.

## Trouver les appareils

`I2C::scan(bus = 1)` renvoie les adresses qui répondent.
- Sur le matériel, il sonde de 0x03 à 0x77 avec une lecture d’un octet, comme `i2cdetect -r`.
- Dans le simulateur, il renvoie toutes les adresses ouvertes ou préchargées.

## Enregistrement et relecture

⟦CODE 6⟧

Les bandes sont du texte brut. Chaque ligne contient l’appareil, l’opération, l’entrée et la sortie en hexadécimal, et un horodatage en ms.

Les **commandes** doivent correspondre dans l’ordre : direction et écritures GPIO, écritures I2C, transferts SPI, envois UART, réglages PWM, envois CAN et requêtes BLE. La première différence fait échouer l’exécution : `replay diverged at command #1: tape has gpio17 write [01], script did gpio17 write [00]`. L’exécution échoue aussi si le script se termine avec des commandes enregistrées inutilisées.

Les **entrées** sont rejouées comme des signaux dans le temps : lectures GPIO, lectures I2C et de registres, et `available` UART. Une lecture renvoie la valeur qu’avait l’appareil à ce moment de l’exécution enregistrée. Les règles peuvent donc interroger à n’importe quel rythme, et seuls les changements sont stockés. Les octets UART et les trames CAN sont délivrés une fois arrivés sur la chronologie enregistrée.

**Temps.** Une bande horodatée est rejouée sur l’horloge virtuelle. Après chaque commande, l’horloge avance jusqu’au temps enregistré de cette commande. L’anti-rebond de `when … for` et les délais de `after … within` sont donc évalués selon le temps réellement observé sur le matériel, et une exécution de terrain de 10 secondes se rejoue en quelques millisecondes.

Les bandes sans horodatage, écrites par la version 2.0, se rejouent toujours dans l’ordre.

## Bus CAN

⟦CODE 7⟧

Activez une interface avec `sudo ip link set can0 up type can bitrate 500000`, ou créez-en une virtuelle avec `sudo ip link add vcan0 type vcan && sudo ip link set vcan0 up`.

Dans le simulateur, les sockets d’une même interface voient les trames des autres, mais pas les leurs. `sim::can_inject(iface, id, data)` joue un autre nœud et `sim::can_sent(iface)` liste ce qui a été envoyé.

## Bluetooth LE

⟦CODE 8⟧

Tulpa parle ATT directement sur une socket L2CAP LE, canal 4 : il n’a donc pas besoin de l’API D-Bus de BlueZ.
- Les valeurs longues sont lues avec Read Blob.
- Les indications sont confirmées automatiquement.
- Le scan utilise une socket HCI brute et nécessite root, ou `CAP_NET_RAW` et `CAP_NET_ADMIN`. Si `bluetoothd` scanne en même temps, arrêtez-le.

Le simulateur est un vrai serveur GATT : le client exécute contre lui le même protocole de découverte, de lecture, d’écriture et de notification.
- `sim::ble_device(address, name, {service: {characteristic: value}}, rssi)` crée un appareil.
- `sim::ble_notify(address, uuid, data)` envoie une notification.
- `sim::ble_written(address, uuid)` renvoie la dernière valeur écrite par le script.

## Le simulateur

Chaque type d’appareil se comporte comme le vrai le fait habituellement :

- **GPIO.** Les sorties mémorisent leur niveau. Les entrées lisent ce que fixe `sim::gpio_input(pin, level)`.
- **I2C.** Chaque adresse a un banc de registres de 256 octets. Le premier octet écrit fixe le pointeur de registre, les suivants sont stockés dans les registres successifs, et les lectures s’incrémentent automatiquement à partir du pointeur.
- **SPI.** Par défaut, MOSI est rebouclé sur MISO. Utilisez `sim::spi_respond(bus, cs, bytes)` pour mettre en file la réponse suivante.
- **UART.** Par défaut, ce que vous envoyez revient en réception. Pour jouer l’appareil distant, coupez le rebouclage avec `sim::uart_loopback(port, false)` et injectez les réponses avec `sim::uart_feed`.

Les utilitaires `sim::` :

| Fonction | Effet |
|----------|--------|
| `sim::gpio_input(pin, level)` / `sim::gpio_level(pin)` | piloter / inspecter une broche |
| `sim::i2c_set(addr, reg, bytes[, bus])` / `sim::i2c_get(addr, reg[, n, bus])` | précharger / inspecter des registres |
| `sim::spi_respond(bus, cs, bytes)` | mettre en file la prochaine réponse SPI |
| `sim::uart_feed(port, data)` / `sim::uart_sent(port)` | injecter en réception / récupérer tout ce qui a été envoyé |
| `sim::uart_loopback(port, on)` | activer ou couper le rebouclage |
| `sim::pwm(chip, ch)` | inspecter un canal PWM |
| `sim::log()` / `sim::clear_log()` / `sim::reset()` | journal des transactions et réinitialisation |

La logique matérielle devient ainsi testable unitairement :

⟦CODE 9⟧

Lancez-le avec `tulpa test file.rav`.

## Intégration depuis Rust

⟦CODE 10⟧

L’évaluateur est récursif sur la pile native. Exécutez les scripts profonds dans un thread doté d’une grande pile ; `tulpa::run_captured` le fait pour vous.

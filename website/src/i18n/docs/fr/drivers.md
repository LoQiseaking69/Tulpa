# SDK des pilotes

Tulpa 3.3 vous permet d’écrire des pilotes matériels entièrement en Tulpa. Le même pilote sert à trois endroits :

- le simulateur, pour les tests et la CI ;
- une carte Linux (`--hw`) ;
- un firmware natif pour microcontrôleur (`tulpa build --target rp2040`).

Le SDK comporte trois parties :

1. **Les interfaces.** Ce sont des ensembles nommés de signatures de méthodes. Une structure déclare `impl Imu`, et Tulpa le vérifie à la définition de la structure.
2. **`std/driver`.** Ce module contient les interfaces standard des pilotes, plus des utilitaires de bits et d’octets qui se compilent nativement.
3. **`std/drivers/*`.** Ce sont des pilotes de référence pour le MPU-6050, le PCA9685 et le MCP3008. Copiez-en un pour démarrer un nouveau pilote.

## Interfaces

⟦CODE 0⟧

- Une méthode d’interface a une signature mais pas de corps. Les types des paramètres et du retour sont facultatifs. Un type de retour avec unité comme `-> [m]` fait partie du contrat.
- `struct S impl A, B` est vérifié à la définition de `S`. Une méthode manquante, un nombre de paramètres différent ou une unité de retour qui ne correspond pas sont signalés. Par exemple : `struct Bad implements Thermometer but has no method temperature(self)`.
- Un nom d’interface sert de type de paramètre. `fn log(s: Rangefinder)` accepte toute structure qui l’implémente, y compris via une interface qui l’étend.
- `implements(x, "Rangefinder")` teste la conformité à l’exécution. En code natif, il est résolu à la compilation.
- Les interfaces sont exportées par les modules comme tout autre nom : `from "std/driver" import Imu`.

## `std/driver`

| Interface | Méthodes |
|---|---|
| `Driver` | `probe(self) -> bool`, `init(self)` |
| `Imu: Driver` | `update`, `accel_x/y/z -> [m/s^2]`, `gyro_x/y/z -> [rad/s]` |
| `Thermometer: Driver` | `temperature -> [K]` |
| `Rangefinder: Driver` | `distance -> [m]` |
| `Adc: Driver` | `read_raw(channel) -> int`, `read_volts(channel) -> [V]` |
| `PwmController: Driver` | `set_frequency(f: [Hz])`, `set_pulse(channel, width: [s])` |

Les utilitaires travaillent sur de simples entiers et ont des contrats : ils se compilent donc nativement.

| Utilitaire | Signification |
|---|---|
| `bits(v, shift, width)` | extrait un champ de bits |
| `with_bits(v, shift, width, x)` | remplace un champ de bits |
| `bit(v, n)` | teste un bit |
| `twos(v, nbits)` | étend le signe d’une valeur en complément à deux |
| `u16_be/u16_le(a, b)`, `i16_be/i16_le(a, b)` | combine deux octets |
| `lo8(v)`, `hi8(v)` | découpe une valeur 16 bits |

`Regmap(bus)` enveloppe un périphérique I2C ou SPI sous forme de banc de registres, avec `read`, `write`, `field`, `set_field` et `update`. Il ne fonctionne que sur l’interpréteur, car son champ `dev` peut contenir l’un ou l’autre type de bus. Les pilotes natifs typent leur champ de bus en `bus: I2C` et appellent le bus directement.

## Écrire un pilote qui se compile nativement

Les pilotes inclus suivent ces règles, si bien qu’ils se compilent pour toutes les cibles :

- **Typez chaque champ.** Écrivez `bus: I2C` et `ax: [m/s^2] = 0[m/s^2]`, pas `ax = 0`. Les structures natives ont une disposition fixe et le compilateur infère ce qu’il peut, mais les types explicites donnent aussi de meilleurs messages d’erreur.
- **Utilisez les méthodes de l’appareil.** `read_reg`, `write_reg`, `read_regs`, `write`, `read` et `transfer` fonctionnent de la même façon sur tous les backends.
- **Utilisez des tableaux de taille fixe.** Employez des littéraux comme `[0, 0, 0]` et `[0] * 6`, et indexez le résultat de `read_regs`. Les dictionnaires, les fermetures et `try/catch` ne se compilent pas nativement.
- **Mettez des contrats sur l’API publique.** `require angle >= 0[deg] and angle <= self.range` devient une vérification sur toutes les cibles. Sur un microcontrôleur, une violation appelle `tulpa_hal_panic`.

⟦CODE 1⟧

## Tester un pilote sur le simulateur

Chargez les registres de l’appareil avec les crochets `sim::`, exécutez le pilote et vérifiez le résultat. Compilez ensuite le même fichier en natif et comparez les deux sorties :

⟦CODE 2⟧

⟦CODE 3⟧

`examples/drivers` fait exactement cela, et `cargo test` le vérifie à chaque build. Les crochets `sim::` ne se compilent qu’avec `--target sim`, ou avec `--sim` pour une cible firmware exécutée sous QEMU. Sur du vrai matériel, ils sont refusés.

## Pilotes de référence

| Module | Composant | Implémente |
|---|---|---|
| `std/drivers/mpu6050` | IMU InvenSense MPU-6050/6500 (I2C) | `Imu`, `Thermometer` |
| `std/drivers/pca9685` | PWM/servo 16 canaux NXP PCA9685 (I2C) | `PwmController` |
| `std/drivers/mcp3008` | CAN 8 canaux 10 bits Microchip MCP3008 (SPI) | `Adc` |

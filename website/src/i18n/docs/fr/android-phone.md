# Votre téléphone comme appareil : `phone::`

Le module `phone` transforme le téléphone en appareil embarqué riche en capteurs. Les mesures sont renvoyées sous forme de **grandeurs avec unités** : l’analyse dimensionnelle sur laquelle vous comptez pour les robots fonctionne donc aussi sur votre téléphone.

## Capteurs

| Appel | Renvoie |
|------|---------|
| `phone::accel()` | `[x, y, z]` en m/s² (gravité incluse) |
| `phone::gravity()` | vecteur gravité, m/s² |
| `phone::linear()` | accélération sans la gravité, m/s² |
| `phone::gyro()` | vitesse angulaire `[x, y, z]`, rad/s |
| `phone::mag()` | champ magnétique, µT |
| `phone::orientation()` | `{yaw, pitch, roll}` en degrés |
| `phone::heading()` | cap de la boussole, 0–360 degrés |
| `phone::tilt()` | angle par rapport à l’horizontale, degrés |
| `phone::shake()` | norme de l’accélération linéaire, m/s² |
| `phone::light()` | éclairement, lux |
| `phone::pressure()` | pression atmosphérique, hPa |
| `phone::altitude()` | altitude barométrique, m |
| `phone::proximity()` | distance, cm |
| `phone::battery()` · `phone::charging()` | 0–1 · booléen |
| `phone::steps()` | pas depuis le démarrage (nécessite l’autorisation d’activité physique) |
| `phone::location()` | `{lat, lon, alt, accuracy, speed, bearing}` (activez d’abord la localisation) |
| `phone::sample()` | toutes les mesures d’un coup, sous forme de dictionnaire |
| `phone::has("baro")` | si un capteur est présent |

Pour économiser la batterie, les capteurs n’émettent que pendant l’exécution d’un programme, du REPL ou de l’écran Sensors. L’écran **Sensors** (menu ⋮) montre ce que possède votre téléphone et l’appel correspondant à chaque capteur.

⟦CODE 0⟧

## Actionneurs

| Appel | Effet |
|------|--------|
| `phone::vibrate(200[ms])` | vibre ; une liste comme `[100[ms], 50[ms], 100[ms]]` forme un motif |
| `phone::torch(true)` | allume ou éteint la lampe |
| `phone::say("hello")` | synthèse vocale |
| `phone::beep(880[Hz], 150[ms])` | une tonalité |
| `phone::toast("text")` | une courte notification à l’écran |
| `phone::notify("title", "text")` | une notification système |
| `phone::keep_awake(true)` | garde l’écran allumé pendant l’exécution du programme |
| `phone::gauge(name, value, min, max)` | un cadran en direct sur l’écran Run |

Quand un programme se termine ou est arrêté, la lampe est éteinte et l’écran peut de nouveau se mettre en veille.

## Des schémas qui marchent bien

**Échantillonnez avec `every!`**, publiez dans un **signal** et laissez les **règles** réagir :

⟦CODE 1⟧

Protégez les limites physiques avec **`always`** et pilotez les modes avec une **`machine`** — voir les exemples *Tilt guard* et *Shake alarm machine* de la bibliothèque.

Sur ordinateur, les appels `phone::` signalent "not available outside the Tulpa Field app" : si vous partagez du code avec .RAV IDE, isolez l’accès au téléphone dans un petit module.

# Domotique (idée)

[README](../README/README.fr.md) · [Español](../es/domotica.md) · **Français** · [Deutsch](../de/hausautomation.md)

> **État : en attente.** Rien de tout cela n'est implémenté. Ce sont des notes pour une future intégration, ni une promesse
> ni un guide d'installation.

## Objectif

Que la tablette serve aussi pour la maison : lumières, prises, volets et scènes, avec la même idée que le reste du projet —
**tout en local, sans compte et sans ouvrir de ports sur Internet**.

## Approche recommandée : Home Assistant sur le réseau local

[Home Assistant](https://www.home-assistant.io/) parle déjà avec presque tout (Zigbee, Wi-Fi, Matter, Philips Hue,
Shelly…). Le panneau n'a pas besoin de s'intégrer avec chaque fabricant : il lui suffit d'envoyer une requête HTTP à Home
Assistant.

| Phase | Quoi | Comment |
|---|---|---|
| 1 | Ouvrir le tableau de bord Home Assistant | Touche `open` avec `http://homeassistant.local:8123` |
| 2 | Allumer/éteindre une lumière ou lancer une scène | Touche `cmd` avec `curl.exe` vers l'API REST ou un webhook |
| 3 | Voir l'état sur la tablette | Nécessite du code nouveau : interroger Home Assistant depuis `/state` et afficher le résultat sur une touche |
| 4 | Intégration native | Un module `src/home.rs` avec son propre écran, comme `mixer` ou `ghub` |

### Exemple de la phase 2

Un webhook Home Assistant peut s'appeler sans jeton :

```json
{ "label": "Lumières salon", "icon": "sun", "color": "#FFC53D",
  "do": [{ "cmd": "curl.exe -s -X POST http://homeassistant.local:8123/api/webhook/deck_salon" }] }
```

Ou avec l'API REST, en utilisant un jeton longue durée :

```json
{ "cmd": "curl.exe -s -X POST -H \"Authorization: Bearer %HA_TOKEN%\" -H \"Content-Type: application/json\" -d \"{\\\"entity_id\\\":\\\"light.salon\\\"}\" http://homeassistant.local:8123/api/services/light/toggle" }
```

## Sécurité

- **Ne mettez pas le jeton dans `deck.json`.** L'éditeur et les captures l'afficheraient, et le fichier se synchronise
  facilement entre machines. Préférez une variable d'environnement utilisateur ou un script local dans un chemin ignoré par git.
- Home Assistant doit rester sur le **réseau local**. Ne publiez pas le port 8123 sur Internet ; si vous avez besoin d'un
  accès distant, utilisez son VPN ou un tunnel authentifié.
- Les webhooks sans jeton sont pratiques, mais n'importe qui sur le réseau local qui connaît l'URL peut les déclencher.
  Traitez-les comme un bouton physique : ne les utilisez pas pour ouvrir la porte du garage.
- Le panneau exécute ce qu'il y a dans `deck.json`. Une touche domotique est une commande comme une autre : relisez-la avant
  de l'utiliser.

## Ce qu'il faudrait pour la phase 3

- Un client HTTP en Rust (ou réutiliser `curl.exe`) avec un délai court.
- Un cache de l'état pour ne pas interroger Home Assistant à chaque `/state`.
- Un drapeau dans la configuration (`home`) pour n'obliger personne à avoir Home Assistant.
- Un état « hors ligne » clair : si Home Assistant ne répond pas, la touche ne doit pas bloquer la tablette.

## Alternatives

| Option | Avantage | Inconvénient |
|---|---|---|
| Home Assistant | Beaucoup d'appareils, scènes et automatisations | Un service de plus à maintenir |
| MQTT direct | Très léger et rapide | Chaque fabricant utilise des topics différents |
| Webhooks maison | Sans dépendances | Il faut écrire et sécuriser le serveur |
| `open` vers le site du fabricant | Zéro code | Dépend du cloud du fabricant ; casse l'idée du « tout en local » |

## Voir aussi

- [Fonctionnalités et intégrations](fonctionnalites.md) — ce qui marche déjà aujourd'hui.
- [Configuration](configuration.md) — étapes `cmd`, `open` et `wait`.
- [Sécurité](../../SECURITY.md) — le modèle de sécurité du projet (en anglais).

# Hausautomation (Idee)

[README](../README/README.de.md) · [Español](../es/domotica.md) · [Français](../fr/domotique.md) · **Deutsch**

> **Status: offen.** Nichts davon ist umgesetzt. Das sind Notizen für eine künftige Integration, weder ein Versprechen noch
> eine Installationsanleitung.

## Ziel

Dass das Tablet auch fürs Zuhause taugt: Licht, Steckdosen, Rollläden und Szenen, mit derselben Idee wie der Rest des
Projekts — **alles lokal, ohne Konten und ohne Ports zum Internet zu öffnen**.

## Empfohlener Ansatz: Home Assistant im lokalen Netz

[Home Assistant](https://www.home-assistant.io/) spricht schon mit fast allem (Zigbee, WLAN, Matter, Philips Hue,
Shelly…). Das Pult muss sich nicht mit jedem Hersteller integrieren: Eine HTTP-Anfrage an Home Assistant reicht.

| Phase | Was | Wie |
|---|---|---|
| 1 | Home-Assistant-Dashboard öffnen | Taste `open` mit `http://homeassistant.local:8123` |
| 2 | Licht an/aus oder Szene ausführen | Taste `cmd` mit `curl.exe` an die REST-API oder einen Webhook |
| 3 | Zustand am Tablet sehen | Braucht neuen Code: Home Assistant aus `/state` abfragen und das Ergebnis auf einer Taste zeigen |
| 4 | Native Integration | Ein Modul `src/home.rs` mit eigenem Bildschirm, wie `mixer` oder `ghub` |

### Beispiel für Phase 2

Ein Home-Assistant-Webhook lässt sich ohne Token aufrufen:

```json
{ "label": "Licht Wohnzimmer", "icon": "sun", "color": "#FFC53D",
  "do": [{ "cmd": "curl.exe -s -X POST http://homeassistant.local:8123/api/webhook/deck_salon" }] }
```

Oder mit der REST-API und einem langlebigen Token:

```json
{ "cmd": "curl.exe -s -X POST -H \"Authorization: Bearer %HA_TOKEN%\" -H \"Content-Type: application/json\" -d \"{\\\"entity_id\\\":\\\"light.salon\\\"}\" http://homeassistant.local:8123/api/services/light/toggle" }
```

## Sicherheit

- **Schreib das Token nicht in `deck.json`.** Editor und Screenshots würden es zeigen, und die Datei wandert leicht zwischen
  Rechnern hin und her. Besser eine Benutzer-Umgebungsvariable oder ein lokales Skript in einem von git ignorierten Pfad.
- Home Assistant muss im **lokalen Netz** bleiben. Gib Port 8123 nicht ins Internet frei; brauchst du Fernzugriff, nutze
  dessen VPN oder einen authentifizierten Tunnel.
- Webhooks ohne Token sind bequem, aber jeder im LAN, der die URL kennt, kann sie auslösen. Behandle sie wie einen
  physischen Knopf: nicht zum Öffnen des Garagentors verwenden.
- Das Pult führt aus, was in `deck.json` steht. Eine Hausautomations-Taste ist ein Befehl wie jeder andere: vor dem Drücken prüfen.

## Was für Phase 3 nötig wäre

- Ein HTTP-Client in Rust (oder `curl.exe` wiederverwenden) mit kurzem Timeout.
- Ein Zustands-Cache, um Home Assistant nicht bei jedem `/state` abzufragen.
- Ein Schalter in der Konfiguration (`home`), damit niemand Home Assistant haben muss.
- Ein klarer „Offline“-Zustand: Antwortet Home Assistant nicht, darf die Taste das Tablet nicht blockieren.

## Alternativen

| Option | Vorteil | Nachteil |
|---|---|---|
| Home Assistant | Viele Geräte, Szenen und Automationen | Ein weiterer Dienst zum Pflegen |
| MQTT direkt | Sehr leicht und schnell | Jeder Hersteller nutzt andere Topics |
| Eigene Webhooks | Ohne Abhängigkeiten | Server muss geschrieben und abgesichert werden |
| `open` auf die Hersteller-Website | Null Code | Hängt an der Hersteller-Cloud; bricht die Idee „alles lokal“ |

## Siehe auch

- [Funktionen und Integrationen](funktionen.md) — was heute schon funktioniert.
- [Konfiguration](konfiguration.md) — Schritte `cmd`, `open` und `wait`.
- [Sicherheit](../../SECURITY.md) — das Sicherheitsmodell des Projekts (auf Englisch).

# Mitwirken

Danke für deine Hilfe. Dieses Projekt ist klein und soll es bleiben: kurze Änderungen, keine neuen Abhängigkeiten, außer
sie sind wirklich nötig, und alles kostenlos (keine bezahlten Dienste, keine Konten, kein Streaming).

[English](../../CONTRIBUTING.md) · [Español](CONTRIBUTING.es.md) · [Français](CONTRIBUTING.fr.md) · **Deutsch**

## Dokumentation

Dieses Projekt liefert Dokumentation mit, und sie gehört zum Code: **Eine Änderung ohne ihre Doku ist nur halb fertig.**

| Datei | Was sie abdeckt |
|---|---|
| `README.md` / `docs/README/README.{es,fr,de}.md` | Nutzung: Installation, `deck.json`, Schritte, Symbole, Integrationen. |
| `docs/en/architecture.md` / `docs/{es,fr,de}/…` | Wie die Teile zusammenpassen: Server, Oberfläche, Android-App, Skripte. |
| `docs/en/build-log.md` / `docs/es/registro.md` / `docs/fr/journal.md` / `docs/de/protokoll.md` | Chronologisches Tagebuch: was gemacht wurde, mit welchen Befehlen und was kaputtging. |
| `PROMPT.md` | KI-Installationsprompt; aktualisieren, wenn sich die Installationsschritte ändern. |
| `i18n/` | Übersetzungen der Oberfläche. Text wird per Schlüssel gesucht (`"lol.build"`). Wenn du sichtbaren Text hinzufügst, ergänze seinen Schlüssel in `i18n/es.json` und `i18n/en.json`. Neue Sprache: `en.json` nach `<code>.json` kopieren, Werte übersetzen, in `DICTS` in `src/i18n.rs` und in der Sprachliste von `web/editor.html` eintragen. |
| `docs/assets/` | Screenshots und Diagramme der Doku. |

Die Dokumentation gibt es auf **Englisch, Spanisch, Französisch und Deutsch**. Englisch und Spanisch sind die Referenz:
Änderst du eine, ändere auch die andere. Französisch und Deutsch bitte mitpflegen, wenn du kannst; sonst im PR erwähnen.

### Regel: Was du anfasst, dokumentierst du

Prüfe vor dem PR, welche Doku deine Änderung betrifft, und aktualisiere sie im selben PR:

- **Neuer Schritt, Taste, Symbol, Ansicht, Schalter oder `deck.json`-Feld** → die passende README-Tabelle und
  `deck.example.json`, wenn sinnvoll.
- **Neuer Endpunkt, Skript, Integration oder geändertes Verhalten** → README (Nutzung) und Architektur (Funktionsweise).
- **Änderung an der Android-App, der USB/adb-Verbindung oder der Sicherheit** → Architektur, plus der README-Abschnitt,
  der es Nutzern erklärt.
- **Etwas, das schwer zu lösen war** (seltsamer Bug, Geräte-Einschränkung, Workaround) → ein Eintrag im Bauprotokoll.
- **Sichtbare Änderung der Oberfläche** → den passenden Screenshot in `docs/assets/` erneuern, wenn der aktuelle nicht
  mehr stimmt.

Hat das, was du anfasst, **noch keine Doku, schreib sie**: ein neuer Abschnitt in der passenden Datei oder eine neue Datei
in `docs/`, verlinkt aus dem README.

Muss wirklich nichts dokumentiert werden (internes Refactoring, Tippfehler), schreib das in die PR-Beschreibung.

## Ablauf

1. Branch von `main` (`main` ist geschützt: keine direkten Pushes).
2. Änderungen + Doku.
3. Lokale Prüfungen:
   ```powershell
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
   Wenn du `android/` änderst, mit `scripts\build-apk.ps1` bauen und auf einem echten Tablet testen.
4. PR öffnen und die Vorlage ausfüllen. Die CI muss grün sein und der Code-Owner muss zustimmen.

## Stil

- Rust: was `clippy` sagt (mit `pedantic`, siehe `clippy.toml`).
- `web/index.html`: ES5 und altes CSS; die WebView des Referenz-Tablets ist Chrome 79.
- Keine Geheimnisse im Repo: `deck.json`, `discord*.json` und `.env` sind persönlich und stehen in `.gitignore`.

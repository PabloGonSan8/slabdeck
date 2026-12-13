# Contribuer

Merci de votre aide. Ce projet est petit et veut le rester : des changements courts, pas de nouvelles dépendances sauf si
elles sont vraiment nécessaires, et tout gratuit (pas de services payants, pas de comptes, pas de streaming).

[English](../../CONTRIBUTING.md) · [Español](CONTRIBUTING.es.md) · **Français** · [Deutsch](CONTRIBUTING.de.md)

## Documentation

Ce projet est livré avec sa documentation, et elle fait partie du code : **un changement sans sa doc est à moitié fait.**

| Fichier | Ce qu'il couvre |
|---|---|
| `README.md` / `docs/README/README.{es,fr,de}.md` | Utilisation : installation, `deck.json`, étapes, icônes, intégrations. |
| `docs/en/architecture.md` / `docs/{es,fr,de}/…` | Comment les pièces s'assemblent : serveur, interface, app Android, scripts. |
| `docs/en/build-log.md` / `docs/es/registro.md` / `docs/fr/journal.md` / `docs/de/protokoll.md` | Journal chronologique : ce qui a été fait, avec quelles commandes et ce qui a cassé. |
| `PROMPT.md` | Prompt d'installation IA ; mettez-le à jour si les étapes d'installation changent. |
| `i18n/` | Traductions de l'interface. Le texte est cherché par clé (`"lol.build"`). Si vous ajoutez un texte visible, ajoutez sa clé à `i18n/es.json` et `i18n/en.json`. Nouvelle langue : copiez `en.json` en `<code>.json`, traduisez les valeurs, ajoutez-la à `DICTS` dans `src/i18n.rs` et à la liste des langues de `web/editor.html`. |
| `docs/assets/` | Captures et diagrammes utilisés par la doc. |

La documentation existe en **anglais, espagnol, français et allemand**. L'anglais et l'espagnol sont la référence : si vous
changez l'un, changez l'autre. Mettez à jour le français et l'allemand si vous le pouvez ; sinon, signalez-le dans la PR.

### Règle : si vous y touchez, documentez-le

Avant d'ouvrir la PR, vérifiez quelles docs votre changement affecte et mettez-les à jour dans la même PR :

- **Nouvelle étape, touche, icône, vue, interrupteur ou champ de `deck.json`** → le tableau correspondant du README et
  `deck.example.json` si c'est pertinent.
- **Nouvel endpoint, script, intégration ou changement de comportement** → README (usage) et architecture (fonctionnement).
- **Changement de l'app Android, du lien USB/adb ou de la sécurité** → architecture, plus la section du README qui
  l'explique aux utilisateurs.
- **Quelque chose de difficile à résoudre** (bug étrange, limite de l'appareil, contournement) → une entrée dans le journal.
- **Changement visible de l'interface** → rafraîchissez la capture correspondante dans `docs/assets/` si l'actuelle ne
  correspond plus.

Si ce que vous touchez **n'a pas encore de doc, écrivez-la** : une nouvelle section dans le fichier adapté, ou un nouveau
fichier dans `docs/` lié depuis le README.

Si rien ne mérite vraiment d'être documenté (refactorisation interne, coquille), dites-le dans la description de la PR.

## Processus

1. Créez une branche depuis `main` (`main` est protégée : pas de push direct).
2. Changements + docs.
3. Vérifications locales :
   ```powershell
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
   Si vous touchez `android/`, compilez avec `scripts\build-apk.ps1` et testez sur une vraie tablette.
4. Ouvrez la PR et remplissez le modèle. La CI doit passer et le propriétaire du code doit l'approuver.

## Style

- Rust : ce que dit `clippy` (avec `pedantic`, voir `clippy.toml`).
- `web/index.html` : ES5 et CSS ancien ; la WebView de la tablette de référence est Chrome 79.
- Aucun secret dans le dépôt : `deck.json`, `discord*.json` et `.env` sont personnels et dans le `.gitignore`.

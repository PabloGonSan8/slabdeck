# Contributing

Thanks for helping out. This project is small and wants to stay that way: short changes, no new dependencies unless
they are really needed, and everything free (no paid services, no accounts, no streaming).

**English** · [Español](docs/CONTRIBUTING/CONTRIBUTING.es.md) · [Français](docs/CONTRIBUTING/CONTRIBUTING.fr.md) · [Deutsch](docs/CONTRIBUTING/CONTRIBUTING.de.md)

## Documentation

This project ships documentation, and it is part of the code: **a change without its docs is half done.**

| File | What it covers |
|---|---|
| `README.md` / `docs/README/README.es.md` | Usage: install, `deck.json`, key steps, icons, integrations. |
| `docs/en/architecture.md` / `docs/es/arquitectura.md` | How the pieces fit: server, UI, Android app, scripts. |
| `docs/en/build-log.md` / `docs/es/registro.md` | Chronological diary: what was done, with which commands and what broke. |
| `PROMPT.md` | AI install prompt; update it if the install steps change. |
| `i18n/` | UI translations. Text is looked up by key (`"lol.build"`). If you add a visible string, add its key to `i18n/es.json` and `i18n/en.json`. New language: copy `en.json` to `<code>.json`, translate the values, add it to `DICTS` in `src/i18n.rs` and to the language list in `web/editor.html`. |
| `docs/assets/` | Screenshots and diagrams used by the docs. |

Documentation exists in **English, Spanish, French and German**. English and Spanish are the reference: if you change one, change the other too. Update French and German if you can; otherwise mention it in the PR.

### Rule: if you touch it, document it

Before opening the PR, check which docs your change affects and update them in the same PR:

- **New step, key, icon, view, toggle or `deck.json` field** → the matching README table and `deck.example.json`
  when it applies.
- **New endpoint, script, integration or behavior change** → README (usage) and architecture (how it works).
- **Change to the Android app, the USB/adb link or security** → architecture, plus the README section that
  explains it to users.
- **Something that was hard to solve** (odd bug, device limitation, workaround) → an entry in the build log
  (`docs/en/build-log.md` and `docs/es/registro.md`).
- **Visible UI change** → refresh the matching screenshot in `docs/assets/` if the current one no longer looks
  right.

If what you touch **has no docs yet, write them**: a new section in the file that fits, or a new file in `docs/`
linked from the README.

If nothing really needs documenting (internal refactor, typo), say so in the PR description.

## Workflow

1. Branch from `main` (`main` is protected: no direct pushes).
2. Changes + docs.
3. Local checks:
   ```powershell
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
   If you touch `android/`, build with `scripts\build-apk.ps1` and test it on a real tablet.
4. Open the PR and fill in the template. CI must pass and the code owner must approve it.

## Style

- Rust: whatever `clippy` says (with `pedantic`, see `clippy.toml`).
- `web/index.html`: ES5 and old CSS; the reference tablet's WebView is Chrome 79.
- No secrets in the repo: `deck.json`, `discord*.json` and `.env` are personal and gitignored.

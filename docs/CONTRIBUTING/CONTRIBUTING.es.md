# Cómo contribuir

Gracias por echar una mano. Este proyecto es pequeño y quiere seguir siéndolo: cambios cortos, sin dependencias
nuevas si no hacen falta y todo gratis (sin servicios de pago, sin cuentas, sin streaming).

[English](../../CONTRIBUTING.md) · **Español** · [Français](CONTRIBUTING.fr.md) · [Deutsch](CONTRIBUTING.de.md)

## Documentación

El proyecto tiene documentación, y es parte del código: **un cambio sin su documentación está a medias.**

| Archivo | Qué cuenta |
|---|---|
| `README.md` / `docs/README/README.es.md` | Uso: instalación, `deck.json`, pasos de las teclas, iconos, integraciones. |
| `docs/en/architecture.md` / `docs/es/arquitectura.md` | Cómo encaja cada pieza: servidor, interfaz, app Android, scripts. |
| `docs/en/build-log.md` / `docs/es/registro.md` | Diario cronológico: qué se hizo, con qué comandos y qué problemas salieron. |
| `PROMPT.md` | Prompt de instalación para una IA; actualízalo si cambian los pasos. |
| `i18n/` | Traducciones de la interfaz. Los textos se buscan por clave (`"lol.build"`). Si añades un texto visible, añade su clave en `i18n/es.json` y en `i18n/en.json`. Idioma nuevo: copia `en.json` a `<código>.json`, traduce los valores y añádelo a `DICTS` en `src/i18n.rs` y a la lista de idiomas de `web/editor.html`. |
| `docs/assets/` | Capturas y diagramas usados en la documentación. |

La documentación está en **inglés, español, francés y alemán**. Inglés y español son la referencia: si cambias uno, cambia también el otro. Actualiza francés y alemán si puedes; si no, dilo en el PR.

### Regla: si tocas algo, lo documentas

Antes de abrir la PR, revisa qué documentación afecta tu cambio y actualízala en la misma PR:

- **Nuevo paso, tecla, icono, vista, toggle o campo de `deck.json`** → tabla correspondiente del README y
  `deck.example.json` si aplica.
- **Nuevo endpoint, script, integración o cambio de comportamiento** → README (uso) y arquitectura (cómo funciona).
- **Cambio en la app Android, la conexión USB/adb o la seguridad** → arquitectura y, si cambia algo para el
  usuario, la sección del README que lo explica.
- **Algo que costó resolver** (bug raro, limitación del dispositivo, workaround) → entrada en el registro
  (`docs/es/registro.md` y `docs/en/build-log.md`).
- **Cambio visible en la interfaz** → actualiza la captura de `docs/assets/` si la que hay ya no se parece.

Si lo que tocas **no tiene documentación todavía, créala**: una sección nueva en el archivo que encaje o, si no
encaja en ninguno, un archivo nuevo en `docs/` enlazado desde el README.

Si de verdad no hace falta documentar nada (refactor interno, typo), dilo en la descripción de la PR.

## Flujo de trabajo

1. Rama desde `main` (`main` está protegida: no se hace push directo).
2. Cambios + documentación.
3. Comprobaciones en local:
   ```powershell
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
   Si tocas `android/`, compila con `scripts\build-apk.ps1` y pruébalo en una tablet real.
4. Abre la PR y rellena la plantilla. CI tiene que pasar y el code owner tiene que aprobarla.

## Estilo

- Rust: lo que diga `clippy` (con `pedantic`, ver `clippy.toml`).
- `web/index.html`: ES5 y CSS antiguo; el WebView de la tablet de referencia es Chrome 79.
- Nada de secretos en el repo: `deck.json`, `discord*.json` y `.env` son personales y están en `.gitignore`.

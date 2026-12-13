# Arquitectura y API HTTP

[README](../README/README.es.md) · **Español** · [English](../en/architecture.md) · [Français](../fr/architecture.md) · [Deutsch](../de/architektur.md)

<p align="center">
  <img src="../assets/architecture.svg" alt="Tablet, túnel USB, servidor Rust e integraciones locales" width="100%">
</p>

## La versión corta

- La **tablet** es un WebView a pantalla completa que ejecuta la página servida por el PC. No tiene lógica de negocio
  ni datos.
- El **PC** ejecuta un único binario Rust, `slabdeck.exe`, que sirve la interfaz, lee `deck.json`, ejecuta los pasos de
  las teclas y habla con aplicaciones locales.
- El **enlace** es `adb reverse tcp:8765 tcp:8765` por USB. El servidor escucha en `127.0.0.1`; el loopback de la
  tablet se reenvía al PC. Sin red local, sin abrir puertos, sin reglas de firewall.
- La tablet mantiene abierta una conexión `GET /events` (Server-Sent Events) y el servidor le **empuja** el JSON de
  `/state` cada vez que cambia. Los avisos forman parte del estado, así que llegan por el mismo canal.

## Flujo de datos

```text
Tablet: app SlabDeck (WebView a pantalla completa)
   │  GET /events · GET /state · GET /mixer · GET /lol · POST /press/<pág>/<tecla>
   │  USB · adb reverse tcp:8765 tcp:8765
   ▼
PC: slabdeck.exe (Rust, 127.0.0.1:8765)
   ├─ deck.json + avisos + concentración + CPU/RAM + baterías
   ├─ keybd_event · cmd · start · adb · Discord
   └─ /mixer /radios /ghub /lol · APIs de Windows y apps locales
```

Una pulsación no envía “ejecuta este comando” desde la tablet. Envía una **ruta de índices**; el servidor busca esa
tecla en el `deck.json` local y ejecuta sus pasos. La tablet no puede inyectar código ni comandos.

## Componentes

| Ruta | Papel |
|---|---|
| `src/main.rs` | Servidor HTTP, estado, túnel `adb reverse`, teclado, pasos shell/open/adb, CPU/RAM, vigilante de sesión |
| `src/editor.rs` | Sirve el editor, lee/escribe/valida `deck.json` (también el 24H/12H del reloj), abre su propia ventana (`wry` + WebView2) |
| `src/mixer.rs` | Volumen general y por app con WASAPI |
| `src/radios.rs` | Bluetooth/WiFi y dispositivos emparejados con WinRT |
| `src/ghub.rs` | Logitech G HUB por su websocket local |
| `src/discord.rs` | Voz de Discord por su tubería RPC, estado en vivo, caché de token |
| `src/lol.rs` | Poller de Live Client Data API, build importada (`ItemSets.json`, cualquier app), aprendizaje de habilidades, caché de Data Dragon |
| `src/battery.rs` | Batería Bluetooth (Classic + GATT) |
| `src/i18n.rs` | Idioma de la interfaz: lee `lang` de `deck.json` (o sigue a Windows), sirve `/i18n.js` y traduce los mensajes de Rust. Los diccionarios están en `i18n/<código>.json`, por claves como `"mixer.title"`; si falta una clave en un idioma se usa la española (`es.json`, el completo) y, si no, la propia clave. |
| `web/` | Interfaz de la tablet, editor y pantallas; incrustadas en el binario con `include_str!` |
| `web/i18n.js` | Traduce los textos y atributos estáticos de cada página; los scripts usan `t("clave", …)` |
| `android/` | Una Activity: WebView a pantalla completa, categoría de inicio, admin de kiosco, reconexión |
| `scripts/` | Compilar APK, instalación inicial, restaurar, autostart, hooks de IA |

## API HTTP

Todas las rutas están en `127.0.0.1:8765`.

| Método | Ruta | Para qué |
|---|---|---|
| `GET` | `/` | Interfaz de la tablet (`web/index.html`) |
| `GET` | `/state` | Páginas, avisos, concentración, carga, baterías, indicador `lol` |
| `GET` | `/events` | Lo mismo que `/state`, empujado al cambiar (Server-Sent Events); es lo que usa la tablet |
| `POST` | `/notify` | Mostrar un aviso; cuerpo de texto o `{"text":…}`; `?from=ai` respeta el interruptor |
| `POST` | `/press/<página>/<tecla>[/<tecla>…]` | Ejecutar los pasos de una tecla, entrando en carpetas |
| `GET` | `/editor` | Página del editor de escritorio |
| `GET` | `/config` | Deck actual como JSON |
| `PUT` | `/config` | Validar y guardar `deck.json` (solo mismo origen) |
| `POST` | `/hour12?on=1` / `?on=0` | Interruptor 24H/12H del reloj: guarda `"hour12"` en `deck.json` (solo mismo origen) |
| `GET` | `/weather` | Previsión de Open-Meteo para `location` (ahora, 48 h por horas, 2 días), pedida por el PC |
| `GET` | `/fonts/martian-mono.woff2` | Fuente de los dígitos del reloj (incrustada) |
| `GET`/`POST` | `/mixer` | Leer / cambiar volumen general y por app |
| `GET` | `/mixer/ui` | Pantalla del mezclador |
| `GET`/`POST` | `/radios` | Leer / cambiar Bluetooth y WiFi |
| `GET`/`POST` | `/radios/bt` | Listar / conectar dispositivos Bluetooth emparejados |
| `GET` | `/radios/ui` | Pantalla de conexiones |
| `GET`/`POST` | `/ghub` | Leer / cambiar DPI, sondeo e iluminación |
| `GET` | `/ghub/ui` | Pantalla de G HUB |
| `GET` | `/lol` | Partida en vivo + build + habilidades aprendidas |
| `GET` | `/lol/ui` | Pantalla de League |
| `GET` | `/lol/dd/<ruta>` | Archivo de Data Dragon cacheado |
| `GET` | `/i18n.js` | Diccionario y ayudante del idioma activo |

Ejemplos:

```powershell
curl.exe -s http://127.0.0.1:8765/state
curl.exe -s -X POST --data "Hola" http://127.0.0.1:8765/notify
curl.exe -s -X POST http://127.0.0.1:8765/press/0/0
```

`/press/0/0` es página 0, tecla 0. Las carpetas añaden un índice por nivel: `/press/0/3/1` es la segunda tecla dentro
de la cuarta de la página 0. Una carpeta no tiene pasos propios.

### Protección de mismo origen

Cualquier petición que no sea `GET` con una cabecera `Origin` distinta de `http://127.0.0.1:8765` recibe **403**. Los
navegadores siempre mandan `Origin` en POST; `curl` y los hooks no. Esto impide que una web cualquiera pulse teclas o
ejecute comandos. `PUT /config` y `POST /hour12` comprueban además `Host` y `Origin`, porque escriben `deck.json` y un deck
guardado puede ejecutar comandos.

## Archivos en ejecución

| Archivo / carpeta | Contenido | Git |
|---|---|---|
| `deck.json` | Tus páginas y teclas | ignorado |
| `deck.json.bak` | Guardado anterior del editor | ignorado |
| `discord.json` | Client id/secret de Discord | ignorado |
| `discord-token.json` | Token OAuth de Discord, renovado por la app | ignorado |
| `lol-skills.json` | Orden de habilidades aprendido por campeón | ignorado |
| `lol-cache/` | Datos e iconos de Data Dragon | ignorado |
| `backup/` | Lista de paquetes guardada por `setup.ps1` | ignorado |
| `build/` | Salida del APK | ignorado |
| `target/` | Salida de la compilación Rust | ignorado |

Si falta `deck.json`, el servidor lee `deck.example.json`. La interfaz y todas las pantallas van compiladas dentro de
`slabdeck.exe`; editar `web/*.html` exige `cargo build --release`.

## Restricciones deliberadas

- **Servidor solo Windows.** El PC usa `keybd_event`, WASAPI, radios de WinRT y avisos de sesión WTS.
- **Interfaz de la época de Chrome 79.** El WebView de referencia es Chrome 79 en un MediaTek MT6735M. La interfaz
  usa ES5, evita `inset`, `gap` de flex y `aspect-ratio`, y solo anima `transform`/`opacity`. Sin librerías: los iconos
  son SVG dentro de `index.html` y los dígitos del reloj usan un subconjunto de 7 KB de Martian Mono (`web/fonts/`, SIL
  OFL 1.1) incrustado en el binario.
- **Push por Server-Sent Events, no consultas.** En la tablet de referencia cada petición nueva cuesta ~25 ms de hilo
  principal, así que consultar `/state` cada 1,5 s se notaba en tirones. `EventSource` se reconecta solo tras
  suspensión o reinicio del servidor; el servidor relee el estado cada 200 ms por tablet abierta.
- **Túnel por sondeo.** `adb reverse` se rehace cada 3 segundos. Un proceso `adb` corto por ciclo; simple y robusto
  para una sola tablet.
- **APIs locales sin documentar.** El RPC de Discord y el websocket de G HUB no son contratos públicos y pueden
  cambiar.
- **Todo local.** Sin nube salvo Open-Meteo (tiempo, desde el PC) y Data Dragon (iconos, desde el PC).

## Compilar y comprobar

```powershell
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
```

Algunas pruebas necesitan un entorno real y están marcadas `#[ignore]`:

```powershell
cargo test lol -- --ignored --nocapture
cargo test radios -- --ignored --nocapture
```

El perfil release está optimizado a tamaño (`opt-level = "s"`, símbolos eliminados). Las páginas van incrustadas con
`include_str!`, así que hay que recompilar el servidor tras tocar `web/`.

## Límites conocidos

- La tablet debe seguir enchufada por USB para el túnel (salvo que construyas tu propio camino por WiFi).
- La tablet no necesita WiFi: hasta el tiempo lo pide el PC.
- El control de voz de Discord solo funciona para el dueño de la app y hasta 50 testers.
- Los datos de League solo existen durante una partida; fuera de ella la pantalla espera.
- Los tiempos de hechizos enemigos no se muestran a propósito (normas de Riot).
- Las rutas de G HUB pueden cambiar tras una actualización; la pantalla muestra el error en vez de adivinar.

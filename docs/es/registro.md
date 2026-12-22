# Registro de la transformación

[README](../README/README.es.md) · **Español** · [English](../en/build-log.md) · [Français](../fr/journal.md) · [Deutsch](../de/protokoll.md)

Cronológico. Cada paso con lo que se ejecutó y lo que salió, para poder repetirlo en otra tablet.

## 2026-12-11 — Reconocimiento

- Tablet conectada por USB. Windows la ve como dispositivo portátil (MTP) `L7-ET`,
  `USB\VID_0E8D&PID_2008` → chip **MediaTek**, número de serie genérico `0123456789ABCDEF`.
- `adb devices` → vacío: la depuración USB está desactivada. Hay que activarla a mano en la tablet (README paso 1).
- Decisión: no reemplazar el SO (ver README "¿Por qué no borrar Android?"). Plan: debloat + navegador en kiosko + servidor en el PC.
- Servidor (`server.py`) y UI (`web/index.html`) escritos y probados en el PC:
  - `/notify` con JSON y texto plano, acentos UTF-8 y cp1252 (PowerShell 5.1) OK.
  - `/state` devuelve avisos y etiquetas de botones; `/action/99` → 404.

## 2026-12-11 — Depuración USB y ficha del dispositivo

- Tras activar depuración: `adb devices` → `unauthorized` hasta aceptar el diálogo en la tablet.
- `getprop`: fabricante `alps` (genérico MediaTek), marca **Logoss**, modelo **L7-ET**, SoC **mt6735m**, `armeabi-v7a` (32 bits).
- Dice Android **10** pero `ro.build.version.sdk=28` → en realidad es **Android 9**. Típico de tablets baratas.
- 1024×600, 190 dpi, "2 GB" RAM, 11 GB `/data`. 130 paquetes (122 de sistema).

## 2026-12-11 — Apps sospechosas encontradas

| Paquete | Por qué |
|---|---|
| `com.fe2bu1.wh` | Nombre aleatorio. **Instalado por `com.android.gallery3d`** (la galería no instala apps): dropper preinstalado. |
| `com.android.non.szcz` | Se hace pasar por app de sistema, pero está en `/data/app`. Arranca sola (`RECEIVE_BOOT_COMPLETED`) + Internet. |
| `com.adups.fota` | Actualizador Adups, conocido por mandar datos del usuario a China. |
| `com.example` (`/system/app/AutoDialer`) | "Marcador automático" con nombre de paquete de plantilla. |
| `com.sprd.factorymode` | App de Spreadtrum en un chip MediaTek: firmware de otra placa reutilizado. |

Comando usado: `adb shell dumpsys package <pkg> | grep -E 'installerPackageName|codePath|firstInstallTime|granted=true'`.

## 2026-12-11 — Debloat

- `scripts/debloat.ps1` → 53/54 paquetes de `scripts/packages.txt` quitados con `pm uninstall -k --user 0`.
- `com.google.android.gms` falla con `DELETE_FAILED_DEVICE_POLICY_MANAGER` (es administrador de dispositivo por
  *Encontrar mi dispositivo*). `dpm remove-active-admin` por ADB → `SecurityException` (solo vale para admins de test).
  Solución: `pm disable-user --user 0 com.google.android.gms` sí funciona.
- Apps del usuario (WhatsApp, Instagram, ChatGPT, Canva) desinstaladas del todo: la tablet pasa a ser solo panel.
- Resultado: 73 paquetes, 0 de terceros.

## 2026-12-11 — Panel en la tablet

Problemas y arreglos:
1. **Pantalla de bloqueo** tapaba Chrome → `locksettings set-disabled true`.
2. **Chrome: "sigue sin funcionar"** + panel en "sin conexión con el PC". El túnel estaba bien (`nc 127.0.0.1 8765` desde la
   tablet → abierto). Causa real: falta de RAM, logcat lleno de `lowmemorykiller: Unable to free enough memory`.
   Consumo: GMS ~200 MB, teclado Google ~100 MB, Chrome con 5 pestañas.
   → GMS desactivado, teclado quitado, `pm clear com.android.chrome` + flags para saltar el primer arranque
   (`/data/local/tmp/chrome-command-line` + `am set-debug-app --persistent`). MemAvailable 463 → 551 MB.
3. **Chrome 79** (2019): no soporta `inset` de CSS → aviso a media pantalla. Cambiado a `top/left/right/bottom`.
4. **Pantalla completa**: `settings put global policy_control immersive.full=com.android.chrome` oculta las barras
   del sistema; un `input tap` en `connect.ps1` activa `requestFullscreen()` (oculta la barra de direcciones) y
   desbloquea el audio.

Probado: aviso desde PC → tablet verde a pantalla completa; tocar → se cierra; botón "Test aviso" en la tablet →
comando en el PC → nuevo aviso en la tablet.

## 2026-12-11 — Botones de verdad (inspirado en Touch Portal)

Revisados como referencia:
- **StreamDeck-Android** (wyattissoquiet-byte): lo contrario, conecta un Elgato físico *a* Android. No aplica.
- **Touch Portal**: muy cerca de la idea, pero la versión gratis tiene 2 páginas de 4×2, el resto es de pago, y
  necesita Play Store (que aquí se ha quitado para liberar RAM).

Se hace una versión propia: páginas, teclas con varias acciones (`key`, `open`, `cmd`, `wait`, `notify`, `focus`),
modo concentración con cuenta atrás. Configuración en `deck.json`.

## 2026-12-11 — Servidor en Rust

`server.py` → `src/main.rs`. Un solo `deck.exe`, interfaz incrustada con `include_str!`. Teclas con `keybd_event`
(FFI directo a user32, sin crates de Windows). Clippy `pedantic` sin avisos, 7 tests.
El servidor también mantiene el túnel: lanza `adb reverse tcp:8765 tcp:8765` cada 3 s.

Error de prueba: al simular un deslizamiento con `adb shell input swipe`, Chrome lo trató como scroll y canceló el
toque (`touchcancel`, nunca `touchend`), así que no cambió de página. El siguiente `input tap` cayó en la tecla
"Bloquear PC" de la página 1. Arreglo: `touch-action: none` en el `body`. Lección: en pruebas, tocar solo pestañas
o teclas inofensivas.

## 2026-12-11 — Diseño y reloj

- Teclas como teclas físicas (canto inferior, se hunden al pulsar) con un LED de color, en vez de fondos de colores.
- Iconos de línea en SVG dibujados en el propio HTML (nada se descarga), en vez de emoji.
- Vista de reloj: esfera analógica grafito con segundero amarillo, ciudad, fecha, tiempo actual, máxima/mínima,
  salida y puesta de sol (Open-Meteo, sin clave). Se abre con una tecla o tras 60 s sin tocar.

## 2026-12-11 — App propia como pantalla de inicio

- `android/`: una Activity con WebView a pantalla completa (`IMMERSIVE_STICKY`), categoría `HOME`, pantalla
  siempre encendida, atrás desactivado. Si el PC no responde, pantalla en blanco grafito y reintento cada 3 s.
- `scripts/build-apk.ps1`: aapt2 → javac → d8 → zipalign → apksigner, sin Gradle. `JAVA_HOME` del PC apuntaba a
  una carpeta que no existía (`D:\AndroidStudio\jbr`); el script lo deduce de `javac` si hace falta.
- `cmd package set-home-activity dev.deck.tablet/.MainActivity` → la tablet arranca directamente en el panel.
- `settings put secure immersive_mode_confirmations confirmed` → quita el aviso "Modo de pantalla completa".
- Chrome mostraba un aviso emergente "Habilita Servicios de Google Play" → `heads_up_notifications_enabled 0`.
- El logo de arranque (Logoss) está en la partición de boot: no se puede quitar sin root.

`debloat.ps1` + `connect.ps1` → `setup.ps1` (una vez). Ya no hace falta nada al enchufar la tablet.

## 2026-12-11 — Avisos de todas las IA

IA encontradas en el PC: Claude Code, Codex (solo `~/.codex`, sin CLI en PATH), OpenCode 2.3.2.
Copilot CLI no está instalado (solo el *shim* de VS Code), así que no se configura.

- `deck.exe notify <Nombre>`: cliente HTTP mínimo con `TcpStream` (2 s de timeout, nunca falla en voz alta).
  Ignora argumentos extra porque Codex añade un JSON al final del comando `notify`.
- Los avisos de IA van a `/notify?from=ai`; la tecla `{"toggle": "ai_alerts"}` los silencia.
- `scripts/install-ai-alerts.ps1` copia el exe a `%LOCALAPPDATA%\Programs\deck` (si no, `cargo build` falla con el
  servidor abierto porque Windows bloquea el `.exe`) y configura cada IA de forma idempotente.
- OpenCode 2: los plugins locales van en `~/.config/opencode/plugins/`; se usa `ctx.event.subscribe({types:["session.idle"]})`
  más un `server()` V1 por compatibilidad.
- Problema: los `.ps1` escritos en UTF-8 sin BOM salen con acentos rotos en PowerShell 5.1 → guardados con BOM.

Probado: aviso de Claude llega (21 ms); con la tecla apagada el de Codex se descarta; al encenderla llega el de OpenCode.

## 2026-12-11 — Modo quiosco

- App con `DeviceAdminReceiver` + `android:testOnly="true"` (instalar con `adb install -t`).
- `dpm set-device-owner dev.deck.tablet/.DeckAdmin` → `Success`, aunque la tablet aún tiene una cuenta de Google
  (con GMS desactivado no parece contar).
- Como propietaria: `setLockTaskPackages` + `startLockTask()`, `setStatusBarDisabled`, `setKeyguardDisabled`.
- Comprobado: `mLockTaskModeState=LOCKED`; inicio, recientes y deslizar la barra no sacan de la app.
- Salida: `dpm remove-active-admin` (funciona por ser `testOnly`) o `restore.ps1`.

## 2026-12-11 — Batería Bluetooth junto a la hora
- `src/battery.rs` lee la batería de los dispositivos Bluetooth conectados igual que
  [Wireless Battery Monitor](https://github.com/PabloGonSan8/windows-wireless-battery-monitor):
  Classic por `DEVPKEY_Bluetooth_Battery` (perfil Hands-Free), Low Energy por el servicio GATT Battery.
- El servidor la lee cada 60 s en un hilo aparte y la manda en `GET /state` como `batteries: [{name, level, kind}]`.
- La tablet pinta una pastilla por dispositivo (icono + %) a la derecha de la hora; en rojo a ≤ 20 %.
  Sin dispositivos conectados no se muestra nada.
- Nueva dependencia solo en Windows: crate `windows` (gratis, de Microsoft).

## 2026-12-11 — Interfaz fluida, carpetas, más teclas y tablet que sigue al PC

**La tablet sigue al PC** (`src/main.rs`, módulo `session`):
- Ventana oculta *top-level* (las *message-only* no reciben los avisos de apagado ni de energía) +
  `WTSRegisterSessionNotification`. `WTS_SESSION_LOCK/UNLOCK` → `adb shell input keyevent KEYCODE_SLEEP/WAKEUP`.
- `WM_QUERYENDSESSION` (apagar) y `PBT_APMSUSPEND` (suspender) → apagar pantalla; `PBT_APMRESUMESUSPEND` → encender
  si la sesión no está bloqueada.
- El hilo del túnel USB enciende la tablet cada vez que reaparece (arranque de `deck.exe`, cable enchufado) si el PC
  está desbloqueado.
- `adb` siempre con límite de tiempo (Windows da ~5 s al apagar) y sin ventana (`CREATE_NO_WINDOW`).
- Interruptor `lock_sync` junto a `ai_alerts` (lista `TOGGLES`).
- `svc power stayon usb` no impide `KEYCODE_SLEEP`: solo afecta al tiempo de espera.

**Servidor:** pasos `adb` y `toast`; los errores y los mensajes cortos salen como *toast*, no a pantalla completa.
Las notas se recortan a 20 con ids crecientes (antes el `Vec` crecía sin límite). Carga de CPU/RAM con
`GetSystemTimes` y `GlobalMemoryStatusEx` cada 2 s. Carpetas: `/press/<página>/<tecla>/<tecla>/…`.

**Interfaz (`web/index.html`):**
- Páginas en una tira que sigue al dedo (`translate3d`), rebote en los extremos, cambio por distancia o velocidad;
  la pastilla de pestañas se desliza con el dedo.
- Teclas tipo tecla física: se hunden al tocar (`pointerdown`, sin esperar al `click`), onda desde el punto tocado,
  vibración corta. Solo se animan `transform` y `opacity` (GPU) para ir fluido en la tablet.
- Ya no se reconstruye la rejilla en cada consulta: solo cambian clases si cambia el estado.
- `"hold": true`: mantener ~0,65 s con relleno de progreso; un toque corto avisa "Mantén pulsado para confirmar".
- Carpetas estilo Stream Deck: la carpeta se abre ampliándose desde la tecla pulsada, *Volver* como primera tecla,
  ruta arriba, deslizar a la derecha = volver, mismas filas que la página de origen.
- Reloj: segundero con "tic" de cuarzo (transición con rebote); ángulos acumulados para no girar hacia atrás en el 59→0.
- Avisos a pantalla completa con entrada suave; toasts abajo.
- Probado con Playwright (1024×600) contra un servidor simulado: carpetas, volver, deslizar y que un toque corto en
  *Apagar* no dispara nada. JS revisado con `node --check` y sin sintaxis posterior a ES5.

**App Android v2** (hecha en paralelo por otra sesión):
- Puente JS `Deck.sleep()` → `DevicePolicyManager.lockNow()` para que la tablet se duerma sola si el PC desaparece 60 s.
- `onResume` llama a `window.onWake()` (cierra carpetas y vuelve a las teclas).
- Sin PC: página "Esperando al PC…" integrada en vez de `about:blank`; reintento único cada 3 s.
- Fondo nativo `#07090C`, sin overscroll. `<force-lock />` en `device_admin.xml`, permiso `VIBRATE`.
- Android no recarga las políticas del admin al reinstalar con `-r`: `force-lock` no está activo hasta reiniciar la tablet.
- `setup.ps1`: `animator_duration_scale` a 1 (con 0 el WebView puede activar `prefers-reduced-motion`).
- `scripts/install-autostart.ps1`: copia el exe a `%LOCALAPPDATA%\Programs\deck` y crea `Deck.lnk` oculto en Inicio.

**Teclas nuevas** (`deck.example.json`): 4 páginas (Principal, Ventanas, Apps, Sistema) con carpetas
Concentración (15/25/50/90), Discord (F13–F15 asignadas en Discord), Tablet (brillo, sigue al PC) y Energía
(suspender, reiniciar, apagar, cancelar).

**Editor de escritorio** (`src/editor.rs`, `web/editor.html`, hecho por otra sesión):
- Nuevo editor de escritorio estilo Stream Deck: `deck.exe edit` (o "Deck Editor" en el menú Inicio) abre una ventana para ordenar páginas y botones arrastrando.
- Edita texto, icono (el mismo juego SVG que la tablet, o un emoji), color, tipo (acciones, carpeta, reloj), "mantener para activar" y la lista de acciones.
- El botón "Grabar" captura la combinación de teclas desde el teclado; "Probar" ejecuta el botón guardado en el PC.
- Guarda en deck.json tras validarlo en el servidor (rechaza teclas, interruptores o pasos desconocidos) y deja copia en deck.json.bak; la tablet se actualiza sola.
- Seguridad: solo el propio editor (Host/Origin 127.0.0.1:8765) puede escribir la configuración, porque un botón puede ejecutar comandos.
- Sin dependencias nuevas: usa el Edge que trae Windows en modo --app.
- El editor lee `var ICONS = {` … `\n};` de `web/index.html` con una expresión regular: mantener ese formato.

**Seguridad:** antes cualquier web abierta en el navegador podía hacer `POST /press/...` (petición "simple", sin
preflight CORS) y pulsar teclas o ejecutar comandos. Ahora todo lo que no es `GET` con un `Origin` ajeno recibe 403.
La tablet manda su propio `Origin`; `curl` y `deck.exe notify` no mandan ninguno y siguen funcionando.

**Puesta en marcha (2026-12-11):**
- `install-autostart.ps1` ejecutado; deck arrancado desde `Deck.lnk` (oculto, sin consola).
- Prueba de bloqueo sin bloquear el PC: `PostMessage(hwnd, WM_WTSSESSION_CHANGE, 7/8)` a la ventana
  `DeckSessionWatch` → tablet `mWakefulness=Asleep` y luego `Awake` con la app delante. (Ojo: en PowerShell,
  `FindWindow("DeckSessionWatch", $null)` pasa `""` como título y no la encuentra; usar `EnumWindows`.)
- Al reiniciar la tablet salió el selector de "app de inicio": `cmd package set-home-activity` no sobrevivió a la
  reinstalación. Arreglado con `cmd package set-home-activity dev.deck.tablet/.MainActivity` + `KEYCODE_HOME`.
- Reiniciar NO activa `force-lock`: Android 10 guarda las políticas del admin al activarlo
  (`DeviceAdminInfo.writePoliciesToXml`). Hay que quitarlo y volver a hacerlo propietario:
  `dpm remove-active-admin dev.deck.tablet/.DeckAdmin` + `dpm set-device-owner dev.deck.tablet/.DeckAdmin`.

- Hecho: `remove-active-admin` + `set-device-owner` → `policies: force-lock`, quiosco `LOCKED` de nuevo.
  Probado: deck parado 75 s → tablet `Asleep`; deck arrancado de nuevo → `Awake`.
- Icono `discord` (logo relleno de Simple Icons, CC0) en la carpeta Discord, color oficial `#5865F2`.

**Mezclador de volumen en la tablet** (`src/mixer.rs`, `web/mixer.html`, hecho por otra sesión):
- "Mezclador" ya no abre los ajustes del PC: abre en la tablet una pantalla con el volumen general y un deslizador por cada app que suena (Discord, Spotify, navegador…), como el mezclador de Windows.
- Cada canal tiene botón de silencio; subir un canal silenciado lo reactiva.
- Backend en src/mixer.rs con las APIs de audio de Windows (WASAPI: IAudioEndpointVolume + sesiones ISimpleAudioVolume), sin dependencias nuevas.
- Los botones con "view" abren pantallas de la tablet; los botones con "do" ejecutan acciones en el PC. El editor ofrece los dos tipos.
- `POST /mixer` queda detrás de la misma comprobación de `Origin` que `/press`.

**Discord por RPC** (`src/discord.rs`, hecho por otra sesión):
- Los botones de Discord ya no usan teclas F13-F15: hablan con Discord por su RPC local (`\\.\pipe\discord-ipc-N`), sin dependencias nuevas.
- Muestran el estado en vivo: micro tachado en rojo si estás silenciado, auriculares tachados si ensordecido, teléfono rojo mientras estás en un canal (gris si no).
- Hace falta registrar una app propia en el Developer Portal de Discord (gratis) y poner client_id/client_secret en discord.json; la primera vez Discord pide "Autorizar".
- El token se guarda en discord-token.json y se renueva solo; ambos archivos están en .gitignore.

**Fluidez en la tablet** (`web/index.html`):
- Medido con `adb shell top`: el renderer del WebView al ~91 % de CPU sin tocar nada (MT6735M).
- Causas (medidas con `dumpsys gfxinfo`, `top -d 10` y las DevTools del WebView por `adb forward`):
  - Las agujas del reloj (incluso oculto) tenían `transition` relanzada cada segundo; en SVG eso repinta en el hilo principal → ~55 frames/s sin parar.
  - Las barras CPU/RAM animaban 0,9 s en cada poll de 1,5 s → casi siempre animando.
  - `transform: translate3d(0,0,0)` en cada tecla → 55 capas GPU (8,6 pantallas de textura) para una Mali-T720.
- Arreglo: agujas sin transición y solo con el reloj a la vista; barras a 0,25 s; teclas sin capa forzada (quedan 10 capas).
  `refreshKeys` solo reescribe la clase de las teclas que cambian.
- Resultado: en reposo ~200 % → ~3 % de CPU (teclas); reloj ~130 % → ~30 %. Frames en reposo: ~55/s → ~5/s.
- La app Android activa `WebView.setWebContentsDebuggingEnabled(true)`: con la tablet por USB, `chrome://inspect` en el PC
  abre las DevTools del deck (para medir o depurar).
- La batería Bluetooth también sale en la vista de reloj (`#cbat`, mismas pastillas que la barra).

**Discord más rápido en la tablet:**
- Antes la pulsación solo encolaba la orden y la tablet volvía a preguntar a los 250 ms (o esperaba 1,5 s si había otra consulta en
  curso), así que el micro tachado tardaba en salir.
- `/press` lanzaba los pasos en un hilo aparte y contestaba al instante (2 ms), así que la espera no servía: ahora las teclas
  solo-Discord se ejecutan en el propio `/press` (medido: ~25 ms y `/state` ya trae el icono nuevo).
- Ahora `discord::act` espera (máx. 2 s) a que Discord aplique el cambio y se relea el estado; la tablet consulta `/state` en cuanto
  responde el PC y, si ya había una consulta en marcha, repite al acabar.
- Instantáneo de verdad: `/state` manda en cada tecla de Discord `flip` (cómo quedará tras pulsar) y la tablet lo pinta al tocar,
  sin esperar al PC. Icono y color se cambian en su sitio (antes cada cambio reconstruía la carpeta y repetía la animación de
  entrada de 0,42 s). Una consulta que salió antes del toque se descarta para que no deshaga el cambio.
- `.env` (con `DISCORD_CLIENT_ID` / `DISCORD_CLIENT_SECRET`) añadido a `.gitignore`; `discord.json` se generó desde él.

## 2026-12-11 — Bluetooth y Wi-Fi desde la tablet
- Antes las teclas *Bluetooth* y *Red* abrían Configuración de Windows en el PC. Ahora abren `/radios/ui` (`web/radios.html`)
  en la tablet: dos interruptores grandes que encienden/apagan las radios del PC.
- `src/radios.rs` usa WinRT `Windows.Devices.Radios` (feature `Devices_Radios`): `GET /radios` → `{"bluetooth", "wifi"}`
  (`null` = sin adaptador), `POST /radios` `{"kind", "on"}`.
- En `deck.json` una tecla con `"view": "radios"` abre esa pantalla.
- Comprobar la lectura sin tocar nada: `cargo test radios -- --ignored --nocapture`.

**Dispositivos guardados (2026-12-12):** la pantalla imita los ajustes rápidos del móvil: tiles de Bluetooth/Wi-Fi a la
izquierda y, a la derecha, los dispositivos emparejados del PC; tocar uno lo conecta o lo desconecta.
- `GET /radios/bt` → `[{"id", "name", "kind", "connected", "audio"}]` (WinRT `BluetoothDevice`, emparejados).
- `POST /radios/bt` `{"id", "connect"}`: corre en su propio hilo (tarda segundos). Auriculares/altavoces: el truco de
  ToothTray, `KSPROPERTY_ONESHOT_RECONNECT` / `_DISCONNECT` sobre el filtro KS del driver de audio Bluetooth
  (feature `Win32_Media_KernelStreaming`, sin admin). El filtro se casa con el dispositivo porque su id lleva la dirección BT.
- Otros (ratón, móvil…): solo se "despiertan" con una consulta RFCOMM sin caché (feature `Devices_Bluetooth_Rfcomm`);
  desconectarlos no se puede desde aquí. Los BLE-only no salen en la lista.
- Ver lista y qué cuenta como audio sin conectar nada: `cargo test bt_list -- --ignored --nocapture`.

**Editor arreglado y rediseñado (2026-12-11):**
- `deck edit` no abría nada: buscaba `msedge` y este PC no tiene Edge (el `cmd` oculto fallaba en silencio).
  Ahora prueba Edge, Chrome y Brave (en Program Files, Program Files (x86) y LOCALAPPDATA) con `--app`; si no hay
  ninguno, abre la URL en el navegador por defecto.
- Los iconos salían como texto ("prev", "lock"): el editor evaluaba `var ICONS = {…}` sin las piezas compartidas
  (`var SPK/SCR/SUN = '…';`) y fallaba con `SPK is not defined`. Ahora coge también esas líneas `var X = '…';`.
- Nuevo diseño: las teclas del editor usan los mismos materiales que la tablet (tecla con relieve, icono sobre
  fondo de su color, flecha en carpetas, aro en "mantener"), dentro de un marco de tablet; vista previa en vivo del
  botón seleccionado; panel en tarjetas (Apariencia / Qué hace / acciones); avisos animados.

**Tirones en la tablet al pulsar (medido, no es Java):**
- La app Android solo crea un WebView (Chrome 79); todo lo que se ve es `web/index.html`. Reescribirla en Rust no cambiaría
  nada: el que dibuja es el WebView. La tablet es muy justa: MT6735M (4×A53 a 1 GHz), GPU Mali-T720, 2 GB.
- Cómo medir (repetible): `adb forward tcp:9222 localabstract:webview_devtools_remote_<pid>` (pid = `adb shell pidof
  dev.deck.tablet`), conectar al CDP (`http://127.0.0.1:9222/json`), simular solo lo visual de una pulsación (clase `down`,
  sin `/press`) y leer `adb shell dumpsys gfxinfo dev.deck.tablet` (con `reset` antes).
- Resultado: cada animación dentro de una tecla (hundirse con transición, sombra animada, onda, rebote del icono, LED)
  repinta la tecla dentro de la capa de 4 páginas en cada frame, a 20-30 ms por frame: ~17 fps y 85-90 % de frames lentos.
- Arreglo: las teclas cambian de estado al instante (siguen hundiéndose, encendiendo el LED, etc., pero sin animar); se
  quitan la onda y el rebote. Por pulsación pasan de ~50 frames lentos a ~4, y el hilo principal queda libre (88 → ~220 rAF
  en la misma prueba). Se mantienen el deslizar entre páginas, abrir carpetas y la barra de "mantener".

## Pantallas sin scroll
- Editor (`web/editor.html`): la tablet de vista previa ocupa el alto que sobra (filas `minmax(72px, 1fr)` en vez de
  `aspect-ratio`), así que no hay scroll salvo ventanas muy pequeñas (entonces solo la rejilla). El panel derecho quita la
  vista previa duplicada (la tecla de la rejilla ya se actualiza en vivo), pone el valor de cada acción en su propia línea
  (antes se salía por la derecha) y, con alto ≤ 820 px, compacta tarjetas, iconos y etiquetas.
- Mezclador (`web/mixer.html`): las tiras se reparten el ancho; solo hay scroll lateral si cada una quedaría < 84 px.
- Ventanas pequeñas: columnas más estrechas por debajo de 1100/900 px de ancho; con alto ≤ 640 px teclas mini, una fila
  de iconos y sin la ayuda de atajos; con alto ≤ 540 px se oculta la casilla de emoji.
- Comprobado también a 846×505 y 1000×600. Comprobado con Playwright a 1280×680, 1280×720, 1366×768, 1600×900 y 1920×1080: ningún scroll (salvo la lista de iconos).
- Las páginas van dentro del binario (`include_str!`): tras cambiarlas, `cargo build --release` y
  `scripts\install-autostart.ps1` con deck parado.

## 2026-12-11 — Pantalla de League of Legends
- **De dónde sale la build:** al importar, iTero escribe un conjunto de objetos llamado "iTero: Champion Set" en
  `<League>\Config\ItemSets.json` (bloques *Starting Items*, *Item Build*, *Alternate Items* y *Potions & Optionals*).
  El orden de habilidades no aparece en ningún sitio: ni en `ItemSets.json` ni en `%APPDATA%\the-itero-ai-coach\config.json`,
  que solo guarda builds de ARAM. Por eso el deck aprende el tuyo: `src/lol.rs` compara los niveles de Q/W/E/R entre
  consultas y guarda el orden por campeón en `lol-skills.json`. Solo aprende si ve la partida desde el principio. El
  orden de esta partida sustituye al guardado hasta donde llegue, y el resto se mantiene.
- **Datos en vivo:** un hilo consulta `https://127.0.0.1:2999/liveclientdata/allgamedata` cada segundo. Usa el
  `curl.exe` de Windows con `-k`, porque el certificado es autofirmado por Riot, y así no hace falta un crate de TLS.
  Sin partida, el puerto está cerrado y solo cuesta un intento de conexión local cada 3 s, sin lanzar ningún proceso.
- **Iconos:** `/lol/dd/<ruta>` sirve la ruta de Data Dragon. La primera vez la descarga a `lol-cache/` y después la
  sirve desde ahí, en un hilo aparte para no frenar `/state`. Solo admite rutas con `[A-Za-z0-9._/-]` y sin `..`.
- **Apertura automática:** `/state` lleva `"lol": true/false`. El panel abre `/lol/ui` cuando empieza una partida. Al
  volver con el botón *Panel* se usa `/#nolol` para que no la reabra, porque el WebView no tiene almacenamiento DOM
  activado.
- **Comprobado:** tests de Rust (orden aprendido, mezcla con lo guardado, rutas seguras). `cargo test lol -- --ignored`
  descarga la versión y un icono reales y lee `ItemSets.json`. La página, renderizada con Playwright a 1280×800 con una
  partida falsa y los iconos reales: sin errores y sin imágenes rotas.
- **Tiempos de los objetivos:** son constantes al principio del script de `web/lol.html` (dragón a 5:00 y cada 5 min,
  dragón ancestral cada 6 min, barón a 20:00 y cada 6 min, inhibidores 5 min). Si Riot cambia el mapa, se ajustan ahí.

## 2026-12-12 — LoL: fuera los temporizadores de hechizos enemigos
- Las normas de Riot para apps prohíben mostrar los cooldowns de los hechizos de invocador enemigos, así que se quitan los
  botones de Flash y compañía (y ya no se descarga `summoner.json`).
- En su lugar, cada enemigo muestra el oro que lleva en objetos (suma de `gold.total` de Data Dragon) y su CS, con la
  diferencia frente a ti. Es la misma información que da el marcador del juego (Tab), solo que ya calculada. Tu rival
  de línea sale marcado (mismo `position`) y el enemigo más rico, si te supera, aparece rodeado en rojo.
- Comprobado con Playwright a 1280×800 y una partida falsa: sin errores y sin desbordes.

## 2026-12-12 — Pantalla de Logitech G HUB
- **Cómo habla con G HUB:** G HUB no tiene API pública, pero `lghub_agent.exe` sirve su propia interfaz por un
  websocket local, `ws://127.0.0.1:9010` (subprotocolo `json`). Los mensajes son `{msgId, verb: GET|SET, path, payload}`.
  Las rutas salen de leer las cadenas de `C:\Program Files\LGHUB\resources\app.asar`. Sin documentar: una actualización
  de G HUB las puede cambiar. Ojo: si un mensaje lleva `"payload": null`, G HUB no responde nunca.
- **Qué controla (`src/ghub.rs`, `web/ghub.html`, tecla `"view": "ghub"`):**
  - DPI: los niveles de la tabla del perfil activo. Se cambia `activeDpi` en la tarjeta de ajustes de ratón
    (`GET/SET /card`, cuyo id sale de `/profiles` + `/profile/active`, slot `<prefijo>_mouse_settings`).
  - Frecuencia de sondeo: `reportRate.value` de la misma tarjeta. Las opciones salen de `/mouse/<id>/info`.
  - Brillo de cada dispositivo con luz: `/lighting/<id>/brightness`, de 0 a 1. *Apagar* = brillo 0.
- **Dependencia nueva:** `tungstenite` (cliente websocket, sin TLS).
- **Comprobado:** `cargo test ghub -- --ignored` lee el estado real (G502 HERO) y vuelve a escribir los mismos valores.
  Antes, a mano: cambiar DPI y brillo y luego revertirlos funcionó. La página, renderizada en Chromium headless a 1280×800.

## 2026-12-12 — Nuevo nombre: SlabDeck
- "DeckDroid" ya existía en GitHub (wrapper de Termux para cyberdecks, Waydroid en Steam Deck) y "DroidDeck" es una app
  Android tipo Stream Deck. "SlabDeck": 0 repos en GitHub, libre en crates.io y sin productos con ese nombre.
- Cambia: crate y binario (`slabdeck.exe`, `slabdeck edit`), paquete Android `dev.slabdeck.tablet` (etiqueta *SlabDeck*),
  `build/slabdeck.apk`, `%LOCALAPPDATA%\Programs\slabdeck`, `SlabDeck.lnk` / *SlabDeck Editor*, plugin `slabdeck-notify.js`.
- No cambia: `deck.json`, `DeckAdmin`, el puente JS `Deck` ni el puerto 8765. Las entradas anteriores de este registro usan
  los nombres viejos.
- Migración: `install-autostart.ps1` borra los accesos directos viejos, `install-ai-alerts.ps1` apunta los avisos de IA al
  nuevo exe y `setup.ps1` quita `dev.deck.tablet` antes de instalar (solo cabe un propietario del dispositivo).

## 2026-12-12 — App o sistema operativo, a elegir
- No todo el mundo tiene una tablet de sobra: un `adb install` normal deja SlabDeck como app normal (cajón de apps,
  Atrás sale, lanzador intacto). Solo `setup.ps1` convierte el dispositivo en un deck dedicado.
- El intent-filter HOME pasa a un activity-alias `.Home`, desactivado en el manifiesto. `setup.ps1` ejecuta
  `pm enable dev.slabdeck.tablet/.Home` + `set-home-activity .Home`. Fuera `excludeFromRecents`.
- `onBackPressed` solo ignora Atrás cuando el deck es el lanzador por defecto.
- Migración: tras actualizar el APK en una tablet dedicada, vuelve a ejecutar `setup.ps1` (el inicio antiguo era `.MainActivity`).

## 2026-12-12 — Build de LoL de cualquier app, oro sin ella
- **No solo iTero:** Blitz, Mobalytics, U.GG, OP.GG, Porofessor y los conjuntos hechos a mano acaban en el mismo
  `ItemSets.json`. El servidor manda ahora todos; la página elige el asociado a la clave numérica del campeón
  (`associatedChampions`, de Data Dragon), si no uno sin campeón (primero el de iTero), saltando los de otros mapas.
  El aviso de "importación anterior" solo se aplica a los conjuntos sin campeón.
- **Sin build:** la tarjeta pasa a *Tu oro*: objetos que llevas, cuánto valen, diferencia con el rival de línea y con
  el enemigo medio, oro para gastar. Se dejó fuera el oro en objetos por minuto: no es oro ganado y engañaría.
- **Verificado:** tests de Rust; `pickSet` comprobado con node (gana el asociado, nunca sale la de Zed con Ahri,
  filtro de mapa); página renderizada con Playwright y una partida falsa, sin build y con la build de otro campeón:
  sin errores.

## 2026-12-12 — Traducciones por clave
- Los textos ya no se buscan por su texto en español: cada idioma tiene su `i18n/<idioma>.json` (`es.json` es el
  completo) que asocia claves como `"lol.build"` a su texto. Si falta una clave en un idioma se usa la española y, si
  no, la propia clave. Un texto visible nuevo necesita su clave en ambos archivos; los tests comprueban que cada idioma tiene
  justo las claves del español y que toda clave usada en el código existe.

## 2026-12-13 — Pantalla congelada al arrancar el PC
- Síntoma: tras una noche con el PC apagado, la tablet despertó con el reloj de anoche (21:57) y no cambiaba. La página
  iba bien (DevTools por `adb forward tcp:9333 localabstract:webview_devtools_remote_<pid>`: en marcha, en la pantalla
  correcta, recibiendo toques); solo la imagen estaba parada: el WebView (Chrome 79) dejó de dibujar.
- Causa: la app nunca llamaba a `WebView.onPause()`/`onResume()`, así que seguía dibujando en una superficie apagada.
- Arreglo en `MainActivity`: `onPause` → `web.onPause()` + `pauseTimers()`; `onResume` → lo contrario; `onRestart`
  (vuelta de pantalla apagada) crea un WebView nuevo, que siempre dibuja. La página le cuenta a la app el último aviso
  que mostró (`Deck.seeNote`), así que un aviso que llega con la pantalla apagada sale al encenderla.
- La tablet tenía aún `dev.deck.tablet` (antes del cambio de nombre); sustituida por `dev.slabdeck.tablet` (paso 2 de `setup.ps1`).
- Comprobado: pantalla apagada → `POST /notify` → encender: sale el aviso, a pantalla completa, kiosco aún `LOCKED`.

## 2026-12-13 — Tablet más fluida
- Cómo se midió (repetible, sin tocar la pantalla): DevTools por `adb forward`, cada escena lanzada desde JS (cambiar de
  página, abrir carpeta, tecla hundida, reloj) mientras `dumpsys gfxinfo` cuenta frames, más trazas de Chrome.
- Hallazgos y arreglos (`web/index.html`, `src/main.rs`):
  - Cualquier petición nueva cuesta ~25 ms de hilo principal en este WebView, y el deck pedía `/state` cada 1,5 s (más el
    tiempo en cada consulta). Ahora el PC empuja el estado por una conexión abierta (`GET /events`, Server-Sent Events)
    cuando cambia: cero peticiones en reposo, y los avisos llegan al instante.
  - El tiempo iba directo a internet, que la tablet no tiene, y reintentaba en cada consulta. Ahora usa `/weather` del
    PC y, si falla, espera un minuto.
  - Tecla pulsada: `translate3d` le daba capa GPU propia en cada toque. Con transformación 2D: 40-46 ms → 12-13 ms por frame.
  - Barras CPU/RAM se deslizaban en cada cambio: 7-12 frames/s sin tocar nada. Ahora saltan: <1 frame/s.
  - Carpetas: la transición de `visibility` y la entrada tecla a tecla provocaban recálculos de estilo de 100+ ms: hasta
    ~290-380 ms congelado al abrir → ~100 ms. La carpeta recoge los toques con `pointer-events`; `aria-hidden` mantiene bien los lectores de pantalla.
  - Pasar página: la píldora de pestañas animaba su `width`, un relayout por frame. Solo `transform`: 55-60 % → ~38 % de frames lentos.
  - Guardar el último aviso visto (`Deck.seeNote`) es una llamada al puente de ~4 ms: solo cuando cambia.
- No hecho (medido, sin ganancia clara): capa propia para las barras, `rem` en vez de `calc(var(--u))` (−20 % en un
  recálculo completo, pero ya son raros), fundido del reloj sin zoom.

## 2026-12-13 — Animaciones más ágiles, repaso final antes de publicar
- Mismo método que arriba (DevTools + `gfxinfo`, sin toques). Cambios en `web/index.html`:
  - La entrada de las teclas (12 teclas subiendo una a una) se repetía en cada encendido de pantalla, porque la app
    reconstruye la página: el hilo principal iba a ~12 fps con parones de 400 ms. Ahora sube todo el deck como una sola
    capa (`#pages.intro`): rAF 31-43 → 144-171 en el mismo tiempo. La clase va en `#pages`, no en `body`: una clase en
    body recalculaba el estilo de las ~60 teclas (~140 ms).
  - `contain: strict` en `#view`: el reloj y los medidores de la barra cambian cada segundo y cada cambio recolocaba
    todas las teclas. Deslizar: frames lentos 36 → 26-32 %, peor frame ~200 → ~80 ms.
  - Movimiento más corto: página .45 → .32 s, carpeta .45 → .3 s, reloj .6 → .4 s. La curva pasa la mitad del tiempo
    en los últimos píxeles, y en esta GPU eso se notaba como retraso.
  - Barra de concentración: sin deslizamiento de 1 s cada segundo (60 frames/s toda la sesión); se mueve <1 px por
    segundo de todas formas.
  - Fuera código muerto: la clase de "salto" del reloj a medianoche (las agujas no tienen transiciones) y los retrasos
    de animación por tecla.
- Publicar: `cargo clippy --all-targets -- -D warnings` (lo que comprueba la CI) fallaba por 3 backticks en
  comentarios de documentación: arreglado. Aviso legal de Riot Games y de marcas en los README; `SECURITY.md` nombra al
  mismo usuario de GitHub que `CODEOWNERS`.
- No hecho: el relleno del mezclador anima `height` (recoloca en cada frame), pero es una página pequeña y se abre poco.

## 2026-12-13 — Esfera de reloj moderna, último repaso de la documentación
- Esfera nueva (`web/index.html`): pista de puntos y barras redondeadas en las horas, agujas en cápsula y un anillo
  de segundos que se llena durante el minuto en lugar del segundero; la hora digital muestra los segundos en pequeño y
  en amarillo (`#dsec`). Sigue siendo un salto por segundo sin transiciones. Medido en la tablet: deck en reposo
  0,2 frames/s (el texto de segundos oculto no cuesta nada), reloj en reposo ~1 frame/s.
- Capturas rehechas por DevTools (ciudad mostrada como Madrid): deck, carpeta, reloj y conexiones del PC. La del
  mezclador se queda (esa página no ha cambiado).
- La documentación decía que el tiempo lo pide la tablet y que necesita WiFi; desde `/weather` lo pide el PC:
  corregido en funciones, configuración y arquitectura (4 idiomas).

## 2026-12-13 — Rediseño de la pantalla de reloj
- Nueva composición (`web/index.html`): la hora es ahora el protagonista (tipografía fina con degradado metálico y
  segundos en ámbar), la ciudad pasa a etiqueta en versalitas y la fecha queda debajo. La esfera se afina: pista de
  minutos, barras de hora aplicadas (12 en ámbar), agujas de acero con punta redondeada y un punto de lumbre al final
  del anillo de segundos. Sigue sin transiciones y con un solo salto por segundo.
- El tiempo pasa a una tarjeta de cristal con icono, temperatura y cuatro datos en rejilla (máx/mín, sale/se pone) en
  lugar de las pastillas sueltas; la batería Bluetooth se mantiene debajo. Captura de `docs/assets/deck-clock.png`
  rehecha.

## 2026-12-13 — Reloj con cielo
- Adiós a la esfera analógica: la hora llena la pantalla en Martian Mono, una fuente variable (SIL OFL 1.1) recortada a
  los caracteres del reloj (7 KB, `web/fonts/`, incrustada en el binario). Los dígitos que cambian ruedan (solo se
  animan `transform`/`opacity`), los dos puntos van en peso finísimo y los segundos en una ficha teñida.
- Detrás, el cielo de la ciudad: noche, amanecer, día o atardecer según la salida y la puesta del sol de la previsión
  (amanecer y atardecer ±45 min), un brillo que recorre el arco del sol (el de la luna de noche), estrellas con semilla
  fija en noches despejadas y un velo para nubes, niebla, lluvia, nieve o tormenta. Todo CSS estático, actualizado
  una vez por minuto.
- Bajo la hora: la fecha, la luz que queda (o lo que falta para amanecer) y una línea de medianoche a medianoche
  iluminada de la salida a la puesta del sol, con un punto en el momento actual.
- Franja del tiempo: icono (en noches despejadas, la fase real de la luna, calculada con el mes sinódico),
  temperatura, máxima/mínima, sensación, humedad, viento con flecha de dirección, índice UV con su nivel y las
  próximas 12 horas de 3 en 3 (probabilidad de lluvia desde el 20 %). `/weather` pide ahora esos campos a Open-Meteo
  (`forecast_url`); el test en línea ignorado los comprueba. Las temperaturas usan un signo menos de verdad (−3°).
- Interruptor 24H/12H en el reloj: `POST /hour12` guarda `"hour12"` en `deck.json` por el mismo camino validar →
  `.bak` → renombrar y con la misma comprobación de `Host`/`Origin` que `PUT /config` (un origen ajeno recibe 403). El
  editor ofrece la misma opción en sus ajustes; sin la clave, decide el idioma.
- Descubierto en la tablet: el tamaño de fuente de Android (1,15 aquí) agranda todo el texto del WebView, así que los
  dígitos salían un 15 % más grandes de lo diseñado. `fitHero()` mide la fila de la hora cuando cambia su forma (p. ej.
  aparece AM/PM) y la encoge con `--fit` si se fuera a salir.
- Medido en la tablet (Chrome 79, traza de DevTools y ticks de `/proc`): en reposo ~1 fotograma/s; el rodillo del
  minuto son ~20 fotogramas una vez por minuto. Con el reloj en pantalla, app + WebView usan ~13 % de un núcleo frente
  a ~16 % del reloj analógico anterior.
- Clippy: `main` pasaba de 100 líneas con la ruta nueva, así que `/hour12` pasó a `editor::handle`.
- Capturas rehechas por DevTools (ciudad mostrada como Madrid): reloj de noche, panel y carpeta. Nueva
  `deck-clock-sky.png`: amanecer, mediodía y atardecer del mismo día, tomadas en la tablet cambiando la hora de la
  página y dándole los datos de Open-Meteo de Madrid para esas horas.

## 2026-12-14 — Pantalla de llamada de Discord y ajustes que duran

- Pastillas en la barra superior: **Volver a LoL** (ya existía) y **Volver a Discord** mientras estás en un canal de
  voz. Mismo diseño: círculo de color con icono, texto y flecha. Si hay partida y llamada a la vez, gana LoL: Discord
  ya tiene su propia tecla. `/state` lleva `call`.
- Pantalla de llamada `web/discord.html` (`/discord/ui`), servida por `discord::handle`: participantes con foto,
  quién habla, volumen y silencio por persona (`SET_USER_VOICE_SETTINGS`) y teclas Micro/Ensordecer/Colgar. Los
  datos salen del mismo `GET_SELECTED_VOICE_CHANNEL` que ya se pedía cada 700 ms; el deck se suscribe a
  `SPEAKING_START`/`STOP` al cambiar de canal y lee los eventos en esas mismas llamadas, sin hilo ni sondeo extra.
- La tablet no tiene internet (`ping` → *Network is unreachable*): las fotos pasan por el PC con `curl.exe`
  (`/discord/avatar/<id>/<hash>.png`, solo dígitos y hash alfanumérico) y se guardan en `discord-cache/`.
- Arreglado: las pantallas del mezclador y de Discord leían `ICONS` del deck con `new Function`, pero algunos iconos
  usan `SPK`, `SCR` o `SUN` → `ReferenceError` y se quedaban sin ningún icono. Ahora la expresión incluye esas
  variables, como ya hacía el editor.
- CPU y RAM una encima de otra, y opción `show_load` para ocultarlas.
- Arreglado: los interruptores (`ai_alerts`, `lock_sync`) solo vivían en memoria y volvían a encenderse al
  reiniciar. Ahora se guardan en `toggles-off.json`.
- Comprobado en la tablet por DevTools (`adb forward` al socket del WebView): pastillas, CPU/RAM en lista y la
  pantalla de llamada con una llamada real.

## 2026-12-14 — Nuevo aspecto: placas mate sobre el cielo, sin perder rendimiento

- El panel toma el cielo del reloj: `#dsky` (noche, amanecer, día, atardecer y el tiempo) detrás de las teclas, con
  estrellas de noche despejada. Las pantallas de mezclador, radios, G HUB, LoL y Discord comparten `web/theme.css`
  (servido en `/theme.css`) y reciben la fase del cielo con `?sky=`.
- Primera versión: teclas de cristal claro con brillo de su color. En la tablet se veía lechoso y con demasiado
  brillo, así que pasó a **placas oscuras opacas**: el color vive en el icono y solo se enciende al pulsar o si la
  tecla está activa. Lo mismo en el resto de pantallas: fuera brillos radiales, halos y reflejos blancos; pestañas y
  barras del mezclador más sobrias; Colgar ya no es un bloque rojo.
- Medido en la tablet (`dumpsys gfxinfo`, escenas por DevTools). Una placa semitransparente costaba 3-5 ms más por
  frame al pulsar (p50 23 → 18 ms); opaca vuelve a lo de antes. A/B en la misma sesión, diseño viejo frente a nuevo:
  pulsar tecla p50 21-23 ms en los dos; cambiar panel↔reloj p50 16-17 frente a 17-18 ms y menos frames lentos;
  pasar páginas p90 25-27 ms (antes 36-40) y abrir carpeta p90 25-28 ms (antes 28-32).
- Editor de escritorio con el mismo cielo y las mismas placas, sin títulos en mayúsculas.
- Capturas del README rehechas en la tablet. El mezclador, LoL y la llamada de Discord usan datos de ejemplo
  inyectados por DevTools; la ciudad se muestra como Madrid.

## 2026-12-21 — Tablet congelada en el reloj

- Síntoma: la tablet mostró el reloj del sábado a las 16:18:46 durante ~41 h, con “Sin conexión con el PC”, mientras
  `/state` respondía y el túnel estaba bien. `adb logcat` repetía `tile memory limits exceeded` varias veces por
  segundo y DevTools cerraba la conexión: esta vez se colgó la app entera, no solo el dibujo (distinto del 2026-12-13).
- No sirvió: `am force-stop` (Android lo ignora con la app como propietaria del dispositivo) ni apagar y encender la
  pantalla (`input keyevent 223`/`224`): con la app colgada no llega a crear el WebView nuevo de `onRestart`.
- Sí sirvió: `am crash` + `CLOSE_SYSTEM_DIALOGS` + `am start .Home`. Tras el cierre Android mostró el selector de
  pantalla de inicio (SlabDeck / Launcher3); `cmd package set-home-activity` lo deja fijo otra vez. Pasos en
  [problemas](problemas.md#la-tablet-se-queda-congelada).

## 2026-12-22 — LoL: builds en varias filas y oro total (0.2.1)

- La build de iTero trae 7 objetos y se salía de la tarjeta: ahora los objetos saltan de fila.
- La comparación con los enemigos usa tu oro total (objetos + sin gastar) frente a su oro en objetos; antes, objetos
  contra objetos. La API en vivo no da el oro sin gastar de los enemigos.
- Comprobado en Chromium a 1024x600 con datos de ejemplo (7 y 10 objetos, sin build y vertical) y, con 7, en la tablet.

## Pendiente
- [ ] Averiguar qué agota la memoria de dibujo en la pantalla del reloj (tablet congelada el 2026-12-21).
- [ ] Probar la pantalla de llamada con más gente: aro de quién habla, volumen y silencio por persona.
- [ ] Probar Micro/Ensordecer/Colgar desde la pantalla de llamada.
- [ ] Comprobar que *Avisos de IA* sigue apagado tras `scripts\restart.ps1`.
- [ ] Probar la pantalla de G HUB desde la tablet: tocar un DPI y ver que el ratón cambia de verdad.
- [ ] Probar la pantalla de LoL en una partida real: el nombre de los eventos, el aprendizaje del orden y la apertura automática.
- [ ] Probar en la tablet los interruptores de Bluetooth y Wi-Fi (lectura ya funciona). Ojo: apagar Wi-Fi corta la red del PC.
- [ ] Probar en la tablet conectar/desconectar auriculares desde la lista de Bluetooth (listado ya funciona).
- [ ] Probar el bloqueo real con Win+L (simulado ya funciona).
- [ ] Probar en la tablet que mover un deslizador del mezclador cambia el volumen (leído ya funciona).
- [ ] Si GMS da guerra: Ajustes → Seguridad → Apps de administración → desactivar *Encontrar mi dispositivo* y desinstalarlo.

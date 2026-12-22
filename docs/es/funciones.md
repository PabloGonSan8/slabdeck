# Funciones e integraciones

[README](../README/README.es.md) · **Español** · [English](../en/features.md) · [Français](../fr/fonctionnalites.md) · [Deutsch](../de/funktionen.md)

Todo esto es opcional. El panel básico (teclas, carpetas, páginas, reloj, avisos) funciona sin Discord, sin Logitech
G HUB y sin League of Legends.

## La tablet sigue al PC

Con `slabdeck.exe` en marcha, la pantalla de la tablet va de la mano de la sesión de Windows:

| En el PC | En la tablet |
|---|---|
| Bloquear (Win+L, tecla *Bloquear PC*…) | se apaga la pantalla |
| Desbloquear | se enciende |
| Suspender o apagar | se apaga la pantalla |
| Volver de suspensión sin contraseña | se enciende |
| `slabdeck.exe` cerrado o cable fuera más de 60 s | se apaga sola (app Android v2) |
| Tablet enchufada con el PC desbloqueado | se enciende |

Funciona con una ventana oculta de nivel superior que recibe los avisos de sesión y energía de Windows
(`WTSRegisterSessionNotification`, `WM_POWERBROADCAST`, `WM_QUERYENDSESSION`) y ejecuta
`adb shell input keyevent KEYCODE_SLEEP/KEYCODE_WAKEUP`.

Se desactiva con una tecla que ejecute `{ "toggle": "lock_sync" }` (*Sistema › Tablet › Sigue al PC* en el deck de
ejemplo). `svc power stayon usb` solo evita el apagado por inactividad; no impide `KEYCODE_SLEEP`.

## Reloj, tiempo e inactividad

<p align="center">
  <img src="../assets/deck-clock.png" alt="El reloj de noche: dígitos grandes sobre un cielo con estrellas, la fecha, una línea de la salida a la puesta del sol y el tiempo de las próximas horas" width="760">
  <br>
  <img src="../assets/deck-clock-sky.png" alt="El mismo reloj al amanecer con niebla, a mediodía y al atardecer" width="760">
</p>

- Se abre con una tecla `{"view":"clock"}` o solo tras 60 segundos sin tocar la pantalla. Toca en cualquier sitio
  para volver a las teclas.
- **La hora es la pantalla.** Dígitos grandes de ancho fijo (Martian Mono); los que cambian ruedan cada minuto y los
  segundos van en una ficha pequeña. Si la tablet agranda el texto, los dígitos se encogen para caber.
- **El cielo de detrás es real.** Noche, amanecer, día y atardecer siguen la salida y la puesta del sol de la previsión
  (amanecer y atardecer duran 45 minutos a cada lado); de día, un brillo recorre el arco del sol. Las noches despejadas
  tienen estrellas y la luna en su fase real; nubes, niebla, lluvia, nieve y tormentas cubren el cielo.
- **La línea del día**, bajo la fecha, va de medianoche a medianoche: iluminada de la salida a la puesta del sol, con
  un punto en el momento actual, y «Quedan 4 h 38 min de luz» o «Amanece en …» junto a la fecha.
- **Franja del tiempo:** temperatura y estado, máxima/mínima, sensación, humedad, viento con su dirección, índice UV
  con su nivel y las próximas 12 horas de 3 en 3 (con la probabilidad de lluvia cuando es del 20 % o más).
- Interruptor **24H / 12H** en la propia pantalla. La elección se guarda en `deck.json` (`"hour12"`); sin ella,
  decide el idioma.
- Durante una sesión de concentración, los dígitos cuentan la sesión hacia atrás en ámbar. Sin el PC, la ficha de la
  ciudad se pone roja y lo avisa.
- El tiempo viene de Open-Meteo, consultado **por el PC** (`GET /weather`, cada 15 minutos), así que la tablet no
  necesita WiFi. Solo se envían las coordenadas de `location`.
- La pantalla del reloj también muestra la batería de los dispositivos Bluetooth.

## Carga del PC y baterías Bluetooth

La barra superior muestra CPU y RAM cada 2 segundos (`GetSystemTimes`, `GlobalMemoryStatusEx`), en rojo a partir del
85 %. Junto a la hora hay una pastilla por cada dispositivo Bluetooth conectado que informe de batería, leída cada
minuto con `DEVPKEY_Bluetooth_Battery` (Classic) o el servicio GATT Battery (Low Energy). En rojo a ≤ 20 %. Si
ningún dispositivo informa, no se muestra nada.

CPU y RAM salen una encima de otra. Para quitarlas: en el editor, *Ajustes generales › CPU y RAM en la tablet ›
Ocultar* (guarda `"show_load": false` en `deck.json`).

## Modo concentración

Una tecla con `{"focus": 25}`:

1. cierra los ejecutables de `focus_close` (mejor esfuerzo);
2. empieza una cuenta atrás de 25 minutos en la barra superior;
3. envía un aviso a pantalla completa al terminar;
4. pulsar otra tecla de concentración cancela la sesión.

La cuenta atrás sobrevive a recargas de la interfaz porque el temporizador vive en el servidor.

## Mezclador de volumen

<p align="center">
  <img src="../assets/deck-mixer.png" alt="Deslizadores de volumen general y por app con botones de silencio" width="760">
</p>

`{"view":"mixer"}` abre una pantalla con:

- el volumen general;
- un deslizador por app que esté sonando, agrupada por ejecutable (Chrome, Discord, Spotify…);
- un botón de silencio por canal; subir un canal silenciado lo reactiva;
- los sonidos del sistema de Windows como canal aparte.

Backend: WASAPI (`IAudioEndpointVolume` + la API de sesiones `ISimpleAudioVolume`), sin dependencias nuevas. La
página va incrustada en `slabdeck.exe` y consulta cada 1,5 s.

## Bluetooth y WiFi

<p align="center">
  <img src="../assets/deck-radios.png" alt="Interruptores de Bluetooth y WiFi" width="760">
</p>

`{"view":"radios"}` muestra dos interruptores grandes para las radios del PC, con WinRT `Windows.Devices.Radios`:

- Bluetooth on/off;
- WiFi on/off;
- una hoja de dispositivos Bluetooth emparejados para conectar/desconectar, con iconos para auriculares, ratón,
  teclado, mando y teléfono.

Si no hay adaptador, muestra “Sin adaptador” y el interruptor queda desactivado. Una prueba que lee las radios sin
cambiar nada: `cargo test radios -- --ignored --nocapture`.

## Logitech G HUB

<p align="center">
  <img src="../assets/deck-ghub.png" alt="Controles de DPI, frecuencia de sondeo e iluminación de G HUB" width="760">
</p>

`{"view":"ghub"}` controla un ratón Logitech sin salir del panel:

- niveles de DPI del perfil activo;
- frecuencia de sondeo (1000/500/250/125 Hz);
- brillo de iluminación por dispositivo, con botón de apagar/encender.

Habla con `lghub_agent.exe` por su websocket local (`ws://127.0.0.1:9010`, subprotocolo `json`). G HUB no tiene API
pública: las rutas se leyeron de su `resources\app.asar` y pueden cambiar tras una actualización. **G HUB debe estar
abierto.** Si está cerrado, la pantalla dice “G HUB no está abierto”.

## Voz de Discord

<p align="center">
  <img src="../assets/deck-folder.png" alt="Carpeta con controles de Discord" width="760">
</p>

Las teclas con `{"discord":"mute" | "deafen" | "leave"}` controlan la voz de Discord por su tubería RPC local
(`\\.\pipe\discord-ipc-N`) y muestran el estado en vivo en la tablet:

- micrófono tachado en rojo mientras estás silenciado;
- auriculares tachados mientras estás ensordecido;
- teléfono rojo mientras estás en un canal de voz, gris si no;
- la tablet cambia el icono al tocar y lo confirma con el servidor.

### Configurar Discord una vez

Discord solo deja controlar la voz al desarrollador de la app (y hasta 50 testers), así que cada usuario registra
una app gratuita:

1. Abre <https://discord.com/developers/applications> → **New Application** (por ejemplo “Deck”).
2. **OAuth2** → copia el **Client ID**.
3. **Reset Secret** → copia el **Client Secret**.
4. En **Redirects**, añade `http://localhost` y guarda.
5. Crea `discord.json` en la carpeta del deck (está en `.gitignore`):

   ```json
   { "client_id": "123456789012345678", "client_secret": "tu-secreto" }
   ```

6. Reinicia `slabdeck.exe` con Discord abierto. Discord pide **Autorizar** una vez; el token se guarda en
   `discord-token.json` (también en `.gitignore`) y se renueva solo.

Limitaciones: Discord deshace los cambios de voz por RPC cuando se cierra la conexión, así que el deck mantiene una
abierta. Si el deck se cierra, Discord restaura tu estado anterior de silencio/ensordecimiento. Solo el dueño de la
app y sus testers pueden usar las teclas.

### Pantalla de llamada

Mientras estás en un canal de voz, la barra superior muestra la pastilla **Volver a Discord**. Abre `/discord/ui`, una
pantalla propia en la tablet:

- cada persona de la llamada con su foto, nombre y “Tú” en tu caso; quien habla se ilumina con un aro verde (eventos
  `SPEAKING_START`/`SPEAKING_STOP` de Discord) y un icono rojo marca a quien se ha silenciado o ensordecido;
- volumen por persona de 0 a 200 % (100 % = el normal de Discord) y botón para silenciar solo a esa persona. Igual que
  en Discord, solo cambia lo que oyes tú;
- teclas grandes de **Micro**, **Ensordecer** y **Colgar** con su estado en vivo.

Al colgar vuelve sola al deck en unos 3 segundos. La tablet no tiene internet, así que las fotos las descarga el PC
(`/discord/avatar/…`) y las guarda en `discord-cache/` (en `.gitignore`; bórrala para vaciarla).

Rendimiento: la pantalla pregunta al PC cada 0,8 s solo mientras está abierta y no tiene animaciones; el aro verde
cambia de golpe. Si a la vez hay una partida de LoL, sale solo la pastilla **Volver a LoL**.

## League of Legends

<p align="center">
  <img src="../assets/deck-lol.png" alt="Pantalla de LoL con build importada, habilidades, objetivos y enemigos" width="760">
  <br>
  <sub>Datos de una partida de ejemplo, dibujados por la pantalla real a 1024×600.</sub>
</p>

Al empezar una partida, la tablet abre sola la pantalla de LoL (si `deck.json` tiene una tecla `{"view":"lol"}`) y
vuelve al panel al terminar. También se abre con una tecla.

Qué muestra:

| Sección | Datos |
|---|---|
| **Build** | El conjunto de objetos que tu app de builds importa al cliente (`<League>\Config\ItemSets.json`): iTero, Blitz, Mobalytics, U.GG, OP.GG, Porofessor o uno hecho a mano. Gana el que esté asociado a tu campeón; si no hay, se usa uno sin campeón (el de iTero no lo lleva), con aviso si es anterior a la partida. Los de otros mapas se ignoran. Marca lo que ya tienes, resalta el siguiente objeto y dice el oro que falta, contando componentes del inventario. Las builds largas ocupan varias filas. |
| **Tu oro** (sin build) | Sin build para tu campeón la tarjeta sigue mostrando tus objetos, cuánto oro valen, tu oro total (objetos + sin gastar) frente al oro en objetos de tu rival de línea y del enemigo medio, y el oro que tienes para gastar. |
| **Habilidades** | Q/W/E/R con su nivel y un aviso **“Sube Q”** cuando tienes puntos sin gastar. |
| **Orden de habilidades** | Las apps de builds no dejan el orden en el cliente, así que el deck aprende el tuyo de cada partida y lo guarda por campeón en `lol-skills.json` (`{"Ahri":"QEWQQRQ…"}`). Edita ese archivo para imponer un orden. Solo aprende si ve la partida desde el principio; la partida actual sustituye al orden guardado hasta donde haya visto. |
| **Objetivos** | Cuenta atrás del dragón, dragón ancestral, barón e inhibidores, sacada de los eventos en vivo. Los tiempos son constantes al principio de `web/lol.html`; ajústalos si Riot cambia el mapa. |
| **Enemigos** | Nivel, KDA, objetos, tiempo de muerte, CS y su oro en objetos frente a tu oro total (objetos + sin gastar; rojo = van por delante). Tu rival de línea sale marcado; el enemigo más rico se rodea en rojo si te supera. |

Fuentes de datos:

- [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api), que el juego sirve en
  `https://127.0.0.1:2999` mientras hay partida (certificado autofirmado; el servidor usa `curl.exe -k` de Windows).
- El `ItemSets.json` del cliente para la build, la haya importado la app que sea.
- Data Dragon para iconos y datos estáticos de campeones/objetos/hechizos. El PC descarga cada archivo una vez en
  `lol-cache/` y lo sirve en `/lol/dd/…`, porque la tablet no tiene internet.

Si League no está en `C:\Riot Games\League of Legends`, define la variable de entorno `LOL_DIR` con su carpeta antes
de arrancar `slabdeck.exe`.

> [!NOTE]
> Las normas de Riot para apps prohíben mostrar los tiempos de reutilización de los hechizos de invocador enemigos,
> así que el deck no muestra los tiempos de Flash. El oro en objetos y el CS enemigos salen de los mismos datos que
> el marcador del juego (Tab). El juego no revela el oro sin gastar de los enemigos, así que no se cuenta: su total real
> puede ser mayor.

### Qué build sale

El cliente guarda todos los conjuntos de objetos en `ItemSets.json`, sean tuyos o de una app. La tablet ignora los
vacíos y los de otro mapa (uno de ARAM no sale en la Grieta) y elige así:

1. **Uno asociado a tu campeón.** Si hay varios del mismo campeón, gana el que esté más abajo en el archivo.
2. **Si no hay, uno para "Todos los campeones".** Entre esos gana el de iTero; sin iTero, el más abajo del archivo.
3. **Si no hay ninguno**, la tarjeta muestra tu oro.

| Origen | ¿Lleva campeón? | Qué pasa |
|---|---|---|
| Build tuya con el campeón marcado | Sí | Sale siempre con ese campeón. |
| Build tuya con "Todos los campeones" | No | Solo sale si no hay otra, y pierde contra la de iTero. |
| Blitz, Mobalytics, U.GG, OP.GG, Porofessor | Normalmente sí | Compite con la tuya del mismo campeón. |
| iTero | No | Reserva para campeones sin build propia. Es la del último campeón que importaste, así que puede ser de otro: la tablet avisa si es de bastante antes de la partida. |

Para que salga siempre la tuya, deja **una build por campeón**. Si una app importa otra del mismo campeón, borra una
de las dos. Si no usas iTero y no quieres builds de otro campeón por error, borra su conjunto en el cliente.

**Crear una build en el cliente:** *Colección → Objetos → Crear conjunto*. Elige el mapa y en *Campeones* marca el
tuyo, no "Todos". El nombre del conjunto no cuenta para elegirlo; el campeón marcado sí.

**Nombres de los bloques:** la tablet usa el nombre de cada bloque (en inglés, como los que crean las apps):

| El nombre contiene | Se muestra como | Efecto |
|---|---|---|
| `Start` (`Starting Items`) | Inicio | Solo se muestra. |
| `Build` (`Item Build`) | Build | **Bloque principal:** resalta el siguiente objeto y dice cuánto oro falta. |
| `Alternate` (`Alternate Items`) | Opciones | Objetos situacionales. |
| `Potion` / `Poción` | — | Se oculta. |
| otro (`New Block`, `Núcleo`…) | su nombre | Solo se muestra, sin siguiente objeto. |

Un bloque recién creado se llama `New Block`: renombra el principal a `Build` para tener el aviso de siguiente objeto.

Varias builds completas para el mismo campeón (por ejemplo top y jungla) no se pueden elegir desde la tablet: sale la
última. Pon lo situacional en un bloque `Alternate` del mismo conjunto.

## Avisos y hooks de IA

Están en [avisos](avisos.md): `POST /notify`, el comando `deck notify`, los hooks de Claude Code, Codex y OpenCode,
y el interruptor **Avisos de IA**.

## Editor

Está en [configuración](configuracion.md#el-editor): `slabdeck.exe edit`, arrastrar y soltar, grabar atajos, probar,
validar y `.bak` automático.

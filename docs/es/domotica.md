# Domótica (idea)

[README](../README/README.es.md) · **Español** · [Français](../fr/domotique.md) · [Deutsch](../de/hausautomation.md)

> **Estado: pendiente.** Nada de esto está implementado. Son notas para una futura integración, no una promesa ni
> una guía de instalación.

## Objetivo

Que la tablet sirva también para la casa: luces, enchufes, persianas y escenas, con la misma idea que el resto del
proyecto — **todo local, sin cuentas y sin abrir puertos a internet**.

## Enfoque recomendado: Home Assistant en la red local

[Home Assistant](https://www.home-assistant.io/) ya habla con casi todo (Zigbee, Wi-Fi, Matter, Philips Hue,
Shelly…). El deck no necesita integrarse con cada fabricante: le basta con lanzar una petición HTTP a Home
Assistant.

| Fase | Qué | Cómo |
|---|---|---|
| 1 | Abrir el panel de Home Assistant | Tecla `open` con `http://homeassistant.local:8123` |
| 2 | Encender/apagar una luz o ejecutar una escena | Tecla `cmd` con `curl.exe` a la API REST o a un webhook |
| 3 | Ver el estado en la tablet | Requiere código nuevo: consultar Home Assistant desde `/state` y mostrar el resultado en una tecla |
| 4 | Integración nativa | Un módulo `src/home.rs` con su propia pantalla, como `mixer` o `ghub` |

### Ejemplo de la fase 2

Un webhook de Home Assistant se puede llamar sin token:

```json
{ "label": "Luces salón", "icon": "sun", "color": "#FFC53D",
  "do": [{ "cmd": "curl.exe -s -X POST http://homeassistant.local:8123/api/webhook/deck_salon" }] }
```

O con la API REST, usando un token de larga duración:

```json
{ "cmd": "curl.exe -s -X POST -H \"Authorization: Bearer %HA_TOKEN%\" -H \"Content-Type: application/json\" -d \"{\\\"entity_id\\\":\\\"light.salon\\\"}\" http://homeassistant.local:8123/api/services/light/toggle" }
```

## Seguridad

- **No pongas el token en `deck.json`.** El editor y las capturas lo mostrarían, y el archivo se sincroniza entre
  equipos con facilidad. Mejor una variable de entorno del usuario o un script local en una ruta gitignored.
- Home Assistant debe quedarse en la **red local**. No publiques el puerto 8123 en internet; si necesitas acceso
  remoto, usa su VPN o un túnel autenticado.
- Los webhooks sin token son cómodos, pero cualquiera en la LAN que conozca la URL puede dispararlos. Trátalos como
  un botón físico: no los uses para abrir la puerta del garaje.
- El deck ejecuta lo que hay en `deck.json`. Una tecla de domótica es un comando más: revísala antes de pulsarla.

## Lo que haría falta para la fase 3

- Un cliente HTTP en Rust (o reutilizar `curl.exe`) con timeout corto.
- Una caché del estado para no consultar Home Assistant en cada `/state`.
- Un flag en la configuración (`home`) para no obligar a nadie a tener Home Assistant.
- Un botón de “sin conexión” claro: si Home Assistant no responde, la tecla no debe bloquear la tablet.

## Alternativas

| Opción | Ventaja | Inconveniente |
|---|---|---|
| Home Assistant | Muchos dispositivos, escenas y automatizaciones | Otro servicio que mantener |
| MQTT directo | Muy ligero y rápido | Cada fabricante usa topics distintos |
| Webhooks propios | Sin dependencias | Hay que escribir y asegurar el servidor |
| `open` a la web del fabricante | Cero código | Depende de la nube del fabricante; rompe la idea de “todo local” |

## Ver también

- [Funciones e integraciones](funciones.md) — lo que ya funciona hoy.
- [Configuración](configuracion.md) — pasos `cmd`, `open` y `wait`.
- [Seguridad](../../SECURITY.md) — el modelo de seguridad del proyecto.

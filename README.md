# Discord_Stereo_Rust_Linux

Micro **estéreo real a 510 kbps** + booster de ganancia para el **Discord Phoenix oficial en Linux**,
mediante un hook `LD_PRELOAD` en `libdiscord_media_core.so`. Escrito en Rust, sin dependencias externas.
No parchea binarios ni usa lanzadores de terceros: solo envuelve el script de arranque de 58 bytes de Discord (`phoenix-*/Discord`, se guarda el original y `uninstall` lo restaura).

> ## ⚠️ Aviso / Disclaimer
> **ES:** Este proyecto se ha hecho **únicamente con fines de aprendizaje** (ingeniería inversa de un binario
> Rust/ELF, hooking en x86-64, estructura de libopus). **No está afiliado, respaldado ni patrocinado por Discord Inc.**
> Modificar el cliente de Discord **va contra sus Términos de Servicio** y puede acarrear la limitación o el cierre
> de tu cuenta. El software se ofrece **«tal cual», sin garantía de ningún tipo**. El autor **no se hace responsable**
> de ningún daño, pérdida, sanción o consecuencia derivada de su uso, de su modificación o de lo que terceros
> hagan con él. **Úsalo bajo tu propia responsabilidad.** Puede dejar de funcionar con cualquier actualización de Discord.
>
> **EN:** Built **for learning purposes only** (reverse engineering a Rust/ELF binary, x86-64 hooking, libopus internals).
> **Not affiliated with, endorsed by, or sponsored by Discord Inc.** Modifying the Discord client **violates its Terms of
> Service** and may get your account limited or terminated. Provided **"AS IS", without warranty of any kind**. The author
> **accepts no responsibility or liability** for any damage, loss, penalty or consequence arising from its use, modification,
> or from anything third parties do with it. **Use at your own risk.** It may break with any Discord update.
> "Discord" is a trademark of Discord Inc. No Discord code or assets are included in this repository.

## Inicio rápido / Quick start

```sh
./install.sh          # compila, comprueba tu build de Discord, envuelve su arranque y activa el vigilante
```

Tras instalar, **cualquier forma de abrir Discord sale parcheada**: menú, autoarranque, enlaces `discord://` y el
relanzado tras una actualización (todas acaban en el script `phoenix-*/Discord`, que ahora precarga el hook). Cuando Discord
instala una versión nueva, el vigilante envuelve también su script (y avisa). Si Discord ya está abierto (también en la bandeja),
ejecuta una vez `phoenix-stereo launch --restart`. `phoenix-stereo launch` (o `phoenix-stereo` a secas) arranca Discord **en segundo plano** y devuelve el terminal al instante
(su salida va a `~/.local/state/phoenix-stereo/discord.log`; `--foreground` la deja en el terminal). `install` también crea el comando
`~/.local/bin/phoenix-stereo` y la entrada de aplicación «Discord Phoenix (Stereo)», que aparece al buscar en el menú de aplicaciones.
En Discord: Voz y vídeo → Perfil de entrada *Personalizado*, supresión de ruido / cancelación de eco / AGC desactivados.

## Saber si el parche está activo

| | |
|---|---|
| `phoenix-stereo check` | una línea + código de salida: `PATCHED`, `NOT PATCHED` (Discord arrancado sin el hook, o hook inactivo), `READY` o `INCOMPATIBLE` (una actualización de Discord cambió el motor) |
| vigilante (autoarranque tras `install`) | notificación de escritorio cuando el parche se pierde o se rompe, y otra cuando vuelve (el problema debe durar 15 s) |
| `phoenix-stereo launch` | no abre en silencio una segunda ventana sin estéreo: avisa si Discord corre sin parche |
| `phoenix-stereo status` | lo mismo con detalle en vivo: canales de captura, tamaño de paquete, veredicto TRUE STEREO / DUAL-MONO |

El hook es **todo o nada**: si alguno de los 8 puntos no se resuelve exactamente una vez, lo registra
(`~/.local/state/phoenix-stereo/phoenix_stereo.log`) y deja Discord intacto. Tras actualizar Discord, usa `check`.

## Otros comandos

```sh
phoenix-stereo verify         # offline: resuelve los 8 puntos y comprueba los prólogos, no toca nada
phoenix-stereo gain +6        # ganancia -12..+30 dB, en vivo
phoenix-stereo set cbr=false  # cualquier clave de config, en vivo (~/.config/phoenix-stereo/phoenix_stereo.ini)
phoenix-stereo uninstall      # restaura el script original de Discord y quita menú, vigilante y copias (config y logs se conservan)
```

* **Micro mono = dual-mono.** Obtienes la calidad (510 kbps, 20 kHz, sin cortes de silencio) pero no anchura;
  estéreo real necesita una fuente de 2 canales (dos micros, línea, instrumento). `status` lo indica.
* `PHOENIX_STEREO_DISABLE=1` desactiva el hook. No hay comprobación de actualizaciones ni interruptor remoto.
* Solo probado en x86-64, Debian 13, PipeWire, Discord Phoenix `2.0.101321`.

## Cómo funciona

`shared/` (opus, decodificador de prólogos, config) · `core/` (lectura de ELF, resolvedor estructural, rutas) ·
`hook/` (`libphoenix_stereo_hook.so`) · `cli/` (`phoenix-stereo`) · `analysis/` (notas del mapeo y scripts de
análisis con capstone) · `tests/opus_harness.py` (ejercita los detours sobre la libopus real).
Los 8 puntos (OpusEncoder::new, opus_encoder_create/ctl, opus_encode_float, Conn::set_codecs,
VoiceProcessingStage::configure, AudioProcessing::process_capture y el consumidor del formato de captura) se localizan
por constantes, offsets de structs y grafo de llamadas, nunca por direcciones fijas: ver [`analysis/NOTES.md`](analysis/NOTES.md).
Tests: `cargo test --release`.

## Créditos y licencia

Basado en la idea y la lógica de Opus/ganancia de [99f9/PhoenixStereo](https://github.com/99f9/PhoenixStereo) (Windows, MIT);
`shared/` es una copia recortada de ese proyecto (ver `LICENSE.upstream`). El resto es nuevo para Linux.
Licencia MIT, ver [`LICENSE`](LICENSE).

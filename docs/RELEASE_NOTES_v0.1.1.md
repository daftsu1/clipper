# Clipper v0.1.1 (beta)

Corrige dos fallos de la v0.1.0 que aparecían al grabar juegos. **Si tienes la v0.1.0, actualiza.**

## Correcciones
- **Audio con cortes en juegos pesados.** Cuando un juego satura la GPU, ffmpeg se atasca unos instantes y el mezclador descartaba audio:
  el clip salía con huecos de silencio de 0,15–0,4 s en todas las pistas a la vez (sonaba entrecortado). Ahora el audio se acumula y se entrega
  completo al volver. Probado provocando atascos a propósito: de 17 cortes a 0.
- **Imagen en «cámara lenta».** Si un juego toma la pantalla *después* de que Clipper empezara a capturar, la captura podía quedarse recibiendo
  1–2 imágenes nuevas por segundo (el audio iba bien, la imagen a diapositivas). Clipper ahora lo detecta solo —cada ~20 s y solo con un juego a pantalla
  completa en primer plano— comparando lo grabado con una captura de prueba, y recrea la captura. Queda en `clipper.log` como `captura congelada … la reinicio`.

## Cómo actualizar desde la v0.1.0
1. Cierra Clipper: icono de la bandeja → **Salir**.
2. Reemplaza `clipper.exe` por el de este zip (el resto de la carpeta puede quedarse igual; `bin\ffmpeg.exe` no cambia).
3. Abre `clipper.exe`. Tus clips y tu configuración se conservan.

## Cómo probarlo (primera vez)
1. Descarga `Clipper-0.1.1-win64.zip` y extráelo en una carpeta tuya (por ejemplo `Documentos\Clipper`).
2. Abre `clipper.exe`: se abre la ventana con una bienvenida y queda un icono en la bandeja; ya está grabando. **Ctrl + Alt + F9** guarda los últimos 60 s.

> `clipper.exe` no está firmado: SmartScreen o tu antivirus pueden avisar. El código está en el repositorio. No se ha probado con juegos con anticheat.

## Compatibilidad
- **NVIDIA (NVENC): probado.** Ten el driver de NVIDIA actualizado; con uno muy viejo el codificador de la GPU no arranca y Clipper graba con el procesador.
  **AV1 solo funciona en RTX serie 40 o superior**: en otras tarjetas deja el codificador en «Automático».
- **AMD (AMF): experimental, nunca probado en una GPU AMD.** Se buscan testers: issue #1.
- Intel y otras GPU: `libx264` (CPU), más pesado.
- Windows 10: las pistas por aplicación probablemente no funcionen (requieren Windows 11); sin probar.

## Contenido del zip
`clipper.exe`, `bin\ffmpeg.exe` (compilación de Gyan, **GPL v3**; licencia y enlace al código en `ffmpeg-licencia\`), `LICENSE` (MIT), `THIRD_PARTY_NOTICES.md`, `LEEME.txt` (inicio rápido) y `LEEME.md` (manual completo).

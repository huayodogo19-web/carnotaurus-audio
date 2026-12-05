# Carnotaurus Audio

Edicion ligera y de interfaz solida del procesador de audio espacial DSP para Linux sobre **PipeWire**, construida con **Rust + Tauri v2**.

## Caracteristicas principales
- Motor DSP espacial en tiempo real (7.1, 5.1, 2.1) con menor carga grafica y modo solido.
- Ecualizador grafico de 10 bandas, ecualizador parametrico (PEQ), Auto-Preamp y pruebas 360 grados.
- Mini-ventana rapida para Waybar y arranque automatico opcional.

## Capturas de pantalla

**Carnotaurus Audio** comparte el motor DSP espacial sobre PipeWire y la organizacion de pestanas de la familia **T-Rex Audio Spatial**, pero en una edicion ligera con interfaz solida y sin visualizador CAVA ni sobrecarga grafica:

- [Vista General y Ecualizador](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h47m15s_screenshot.jpg)
- [Pruebas 360° y Radar Envolvente](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h49m41s_screenshot.jpg)
- [Configuracion y Estilos](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h50m05s_screenshot.jpg)

## Arquitectura modular
- `src-tauri/src/`: backend Rust en 7 modulos funcionales + motor `dsp/` y `pw_node.rs`.
- `src/js/`: 10 modulos ES nativos.
- `src/styles/`: 9 hojas CSS (incluyendo `solid.css`).

## Compilacion local (Linux)
```bash
npm install
npm run tauri dev      # Desarrollo
npm run tauri build    # Paquete release
```

## Seguridad y privacidad
- Procesamiento DSP **100% local**. Sin API keys, tokens de IA ni credenciales embebidas.
- Validacion estricta de subprocesos, rutas `.sofa` y permisos minimos de Tauri (`core:default`).
- Detalles en [SECURITY.md](SECURITY.md).

## Descargo de responsabilidad y licencia
Revisa las recomendaciones de volumen seguro en [DISCLAIMER.md](DISCLAIMER.md).

Distribuido bajo licencia **MIT** ([LICENSE](LICENSE)) - tal cual (`AS IS`), sin garantias.

## Apoyar el proyecto
Si este software te resulta util y quieres apoyar su desarrollo independiente, puedes invitar un cafe en Ko-fi:

- **Ko-fi:** [https://ko-fi.com/huaydog19](https://ko-fi.com/huaydog19)

> Las donaciones son estrictamente voluntarias y no constituyen una compra comercial, soporte garantizado ni garantia adicional (ver [DISCLAIMER.md](DISCLAIMER.md)).

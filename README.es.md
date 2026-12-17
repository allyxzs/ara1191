<p align="center"><img src="assets/demo.gif" alt="ARA 1191 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1191 logo" width="120"></p>

# ARA 1191 — Guía de Relaciones Saludables

**Seis gemas en una corona: comunicación, respeto, límites, confianza, autonomía y reparación — evaluados, indexados y orientados, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1191/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1191 es una guía educativa para relaciones más saludables. Puntúas de 0 a 5 seis pilares — comunicación, respeto, límites, confianza, autonomía y reparación — y calcula la media, un índice de 0–100, una banda (base fuerte / en crecimiento / necesita atención / frágil), los pilares más fuerte y más débil, y tres próximos pasos prácticos para cada pilar menor que 3 (o pasos de mantenimiento cuando ninguno es débil).

- Controles deslizantes por pilar; las seis gemas de la corona cambian de color con cada nota
- Orientación práctica por pilar débil, del más débil al menos débil
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI (`--lang en|pt|es`) + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1191](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1191 demo
./bin/ara1191 demo --lang es
./bin/ara1191 assess exemplo/pilares.json
./bin/ara1191 grafico assets/grafico.svg
./bin/ara1191 serve   # http://127.0.0.1:11910
make check
```

## Demo determinista

```text
ARA 1191 — Guía de Relaciones Saludables (demo, 2026-12-17)
- Comunicación   4.0/5
- Respeto        4.5/5
- Límites        2.5/5
- Confianza      3.5/5
- Autonomía      4.0/5
- Reparación     2.0/5
media 3.42/5 · índice 68.4/100 · En crecimiento · más fuerte Respeto · más débil Reparación
orientación Reparación: repair_pause, repair_apologize, repair_plan
orientación Límites: bound_name, bound_say_no, bound_respect_no
```

## Ejemplo de entrada

Mira [`exemplo/pilares.json`](exemplo/pilares.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Notas de 0–5 por pilar; también se aceptan claves en portugués/español.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1191","porta":11910}` |
| GET | `/api/demo` | evaluación de la demo determinista |
| POST | `/api/assess` | evalúa `{"communication":4,...}` (notas 0–5) |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:11910`, sin conexión, sin telemetría, sin CDN y sin nube. Tus respuestas nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Esta es una **guía solo educativa**: no sustituye la terapia ni a un profesional cualificado, y una nota aquí no es diagnóstico de ninguna relación. Si hay violencia, abuso o riesgo, busca ayuda profesional y los servicios locales de emergencia de inmediato.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).

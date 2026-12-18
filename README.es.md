<p align="center"><img src="assets/demo.gif" alt="ARA 1623 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1623 logo" width="120"></p>

# ARA 1623 — Simulador de Ecosistema

**Los depredadores cazan presas, las presas huyen: mira respirar los ciclos de Lotka-Volterra.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1623/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1623 simula un ecosistema depredador-presa con las ecuaciones de Lotka-Volterra integradas por RK4: define poblaciones iniciales y las cuatro tasas, y muestra poblaciones finales y máximas más retratos anuales de las presas, para que los ciclos desfasados se vean en vez de solo afirmarse.

- Nodos de red alimentaria: hierba, presa y depredador enlazados
- Integración RK4, retratos anuales y seguimiento de picos
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada

## Interfaz

![ARA 1623](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1623 demo
./bin/ara1623 analyze exemplo/ecossistema.json
./bin/ara1623 grafico assets/grafico.svg
./bin/ara1623 serve   # http://127.0.0.1:16230
make check
```

Campos de entrada: `prey0, predator0, alpha, beta, delta, gamma, years`. CLI accepts `--lang en|pt|es`.

## Demo determinística

```text
ARA 1623 — Ecosystem Simulator (demo, 2026-12-18)
- Final prey                   53.27 
- Final predators              32.09 
- Peak prey                    64.08 
- Peak predators               39.02 
  Prey, year 0                 40.00 
  Prey, quarter way            37.20 
  Prey, halfway                11.04 
  Prey, three quarters         30.83 
  Prey, final year             53.27
```

## Entrada de ejemplo

See [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1623","porta":16230}` |
| GET | `/api/demo` | resumen determinístico de la demo |
| POST | `/api/analyze` | analiza la entrada JSON |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Se ejecuta solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Modelo de juguete con dos especies: sin capacidad de carga, estaciones, migración, enfermedad ni evolución, y poblaciones continuas, no animales individuales. Úsalo para intuición sobre ciclos, no para gestionar una reserva o pesquería real.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

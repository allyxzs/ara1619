<p align="center"><img src="assets/demo.gif" alt="ARA 1619 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1619 logo" width="120"></p>

# ARA 1619 — Conversor de Formas de Energía

**Un presupuesto de energía, todas las unidades, y una cinta honesta para lo que pierde la eficiencia.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1619/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1619 convierte un presupuesto de energía entre kWh, julios, megajulios, kilocalorías y BTU, aplica una eficiencia para separar energía útil de pérdidas y deriva la potencia útil media en una ventana de tiempo. Las cintas estilo Sankey mantienen la pérdida visible en vez de ocultarla.

- Cintas Sankey: la entrada se divide en trabajo útil y pérdidas
- Conversiones kWh, J, MJ, kcal y BTU de una vez
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada

## Interfaz

![ARA 1619](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1619 demo
./bin/ara1619 analyze exemplo/energia.json
./bin/ara1619 grafico assets/grafico.svg
./bin/ara1619 serve   # http://127.0.0.1:16190
make check
```

Campos de entrada: `input_kwh, efficiency_percent (0-100), hours`. CLI accepts `--lang en|pt|es`.

## Demo determinística

```text
ARA 1619 — Energy Forms Converter (demo, 2026-12-18)
- Useful energy                205.00 kWh
- Losses                       45.00 kWh
- Average useful power         20.50 kW
- Efficiency                   82.00 %
  Useful energy                738.00 MJ
  Useful energy                738000000.00 J
  Useful energy                176268.23 kcal
  Useful energy                699488.70 BTU
  Input energy                 900.00 MJ
```

## Entrada de ejemplo

See [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1619","porta":16190}` |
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

Las conversiones de unidades son exactas; la división por eficiencia vale lo que vale la eficiencia que aportas. No modela curvas de carga parcial, consumo en espera ni reglas tarifarias, y no es una auditoría energética.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

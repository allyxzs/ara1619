<p align="center"><img src="assets/demo.gif" alt="ARA 1619 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1619 logo" width="120"></p>

# ARA 1619 — Conversor de Formas de Energia

**Um orçamento de energia, todas as unidades — e uma fita honesta para o que a eficiência perde.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1619/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1619 converte um orçamento de energia entre kWh, joules, megajoules, quilocalorias e BTU, aplica uma eficiência para separar energia útil de perdas e deriva a potência útil média numa janela de tempo. As fitas estilo Sankey mantêm a perda visível em vez de escondê-la.

- Fitas Sankey: a entrada se divide em trabalho útil e perdas
- Conversões kWh, J, MJ, kcal e BTU de uma vez
- Interface trilíngue EN (padrão) / PT / ES com preferência salva

## Interface

![ARA 1619](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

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

## Entrada de exemplo

See [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1619","porta":16190}` |
| GET | `/api/demo` | resumo determinístico da demo |
| POST | `/api/analyze` | analisa a entrada JSON |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

As conversões de unidade são exatas; a divisão por eficiência vale o que vale a eficiência que você informa. Não modela curvas de carga parcial, consumo em espera nem regras tarifárias, e não é uma auditoria energética.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

<p align="center"><img src="assets/demo.gif" alt="ARA 1623 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1623 logo" width="120"></p>

# ARA 1623 — Simulador de Ecossistema

**Predadores caçam presas, presas fogem de predadores — veja os ciclos de Lotka-Volterra respirarem.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1623/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1623 simula um ecossistema predador-presa com as equações de Lotka-Volterra integradas por RK4: defina populações iniciais e as quatro taxas, e ele mostra populações finais e de pico mais retratos anuais das presas, para os ciclos fora de fase ficarem visíveis em vez de só afirmados.

- Nós de teia alimentar: grama, presa e predador ligados
- Integração RK4, retratos anuais e acompanhamento de picos
- Interface trilíngue EN (padrão) / PT / ES com preferência salva

## Interface

![ARA 1623](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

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

## Entrada de exemplo

See [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1623","porta":16230}` |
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

Modelo de brinquedo com duas espécies: sem capacidade de suporte, estações, migração, doença ou evolução, e populações contínuas, não animais individuais. Use para intuição sobre ciclos, não para gerir reserva ou pesca reais.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

<p align="center"><img src="assets/demo.gif" alt="ARA 1811 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1811 logo" width="120"></p>

# ARA 1811 — Planejador de Traslado do Aeroporto

**Faixas do meio-fio do terminal ranqueadas por tempo, custo e bagagem — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1811/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1811 compara opções de traslado do aeroporto com suas necessidades — passageiros, malas, orçamento, minutos disponíveis e folga de segurança. Opções inviáveis são marcadas (pequeno demais, lento demais, acima do orçamento); as viáveis são ranqueadas por pontuação ponderada de tempo, custo, confiabilidade e porta a porta.

- Ranking em faixas do meio-fio com posição do veículo pelos minutos
- Marcas de viabilidade: pequeno demais / lento demais / acima do orçamento, com folga
- Melhor, viável mais barata e viável mais rápida de relance
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1811](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, standard library only (no external crates))

```bash
./bin/ara1811 demo
./bin/ara1811 compare exemplo/traslados.json
./bin/ara1811 grafico assets/grafico.svg
./bin/ara1811 serve   # http://127.0.0.1:18110
make check
```

## Demo determinística

```text
ARA 1811 — Airport Transfer Planner (demo, 2026-12-18)
- #1 Express train      35 min  cost  18.00  score  73.3  reliability 5/5
- #2 Shared shuttle     70 min  cost  24.00  score  65.3  reliability 4/5
- #3 Taxi               45 min  cost  38.00  score  62.9  reliability 4/5
- #4 Rideshare          50 min  cost  32.00  score  60.9  reliability 3/5
- #5 Airport bus        75 min  cost   9.00  score  60.5  reliability 3/5
- #6 Rental car         55 min  cost  85.00  score  39.8  reliability 4/5  [not feasible: over_budget]
5/6 feasible · best Express train · cheapest feasible Airport bus · fastest feasible Express train · warnings: some_infeasible
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. `needs` tem passageiros, malas, orçamento, minutesAvailable e bufferMinutes; cada opção tem minutes, cost, maxPassengers, maxBags, reliability (1–5) e doorToDoor.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1811","porta":18110}` |
| GET | `/api/demo` | resumo determinístico da demo |
| POST | `/api/compare` | comparar traslados `{needs:{...}, options:[...]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um planejador local que ranqueia opções e preços que você fornece com pontuação ponderada simples. **Não** tem trânsito ao vivo, horários, preço dinâmico nem disponibilidade, e não substitui a orientação do aeroporto, da companhia ou do operador — confirme pontos de embarque e horários antes de viajar. As opções da demo são fictícias.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

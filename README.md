<p align="center">
  <img src="assets/demo.gif" width="820" alt="Torre de vigia com sirene pulsando ao lado do mapa de risco quadriculado">
</p>

<p align="center">
  <img src="assets/logo.svg" width="96" alt="Torre de vigia de madeira com sirene vermelha no topo">
</p>

<h1 align="center">ARA 983 — Previsão de Desastres</h1>

<p align="center"><em>Enchentes, incêndios e tremores antecipados — em simulação rotulada, da torre de vigia.</em></p>

<p align="center">
  <img src="assets/print.png" width="820" alt="Torre de vigia com sirene e mapa de risco em verde, amarelo, laranja e vermelho">
</p>

A **Previsão de Desastres** transforma sinais (chuva em 24 h, nível do rio,
umidade, vento e tremor) em **escores de enchente, incêndio e sismo**,
**nível de alerta** (verde/amarelo/laranja/vermelho), **lead time**
simulado e **probabilidade de falso alarme** — a troca clássica de quem
alerta cedo demais ou tarde demais. Tudo **100% na sua máquina**, em Rust
só com a biblioteca padrão, sem crates externas.

> **Simulação rotulada — NÃO é alerta oficial.** Os sinais são **fictícios**
> e os pesos, um modelo de brinquedo educacional. Terremoto, aliás, **não
> se prevê**: o escore sísmico só reflete um tremor já sentido. Em
> emergência real, ligue **193/199** e siga a **Defesa Civil** e os
> boletins oficiais.

## Exemplo conferido (`./bin/ara983 demo`)

```
ARA 983 — Previsão de Desastres (SIMULAÇÃO rotulada, sinais fictícios)
Data de referência fixa: 2026-12-16

Vale do Rio Claro (fictício) — alerta VERMELHO
  enchente 98.6/100 · incêndio 0/100 · sismo 0/100
  ameaça principal: enchente · lead time simulado 3 h · falso alarme ~12%

Chapada Seca (fictícia) — alerta VERMELHO
  enchente 2.8/100 · incêndio 100/100 · sismo 0/100
  ameaça principal: incêndio · lead time simulado 3 h · falso alarme ~12%

Serra Tranquila (fictícia) — alerta VERDE
  enchente 15.8/100 · incêndio 23.5/100 · sismo 13.2/100
  ameaça principal: incêndio · lead time simulado 48 h · falso alarme ~60%
```

<p align="center">
  <img src="assets/grafico.svg" width="820" alt="Gráfico de barras: escores de enchente, incêndio e sismo dos três locais fictícios">
</p>

## Como rodar

Requer Rust (cargo), zero crates externas.

```sh
./bin/ara983 demo                        # alertas dos 3 locais fictícios
./bin/ara983 alerta exemplo/sinais.json  # avaliação de um local (JSON)
./bin/ara983 grafico assets/grafico.svg  # gráfico SVG determinístico
./bin/ara983 serve                       # http://127.0.0.1:9830
make check                               # testes + diff do gráfico
```

Na página, a torre de vigia de madeira tem sirene pulsante no topo e um
mapa de risco quadriculado ao lado; os controles deslizantes ajustam os
sinais e a API local devolve o nível de alerta.

## API (só 127.0.0.1:9830)

| Rota | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara983","porta":9830}` |
| `GET /api/demo` | avaliações simuladas dos locais fictícios |
| `POST /api/alerta` | corpo = sinais JSON → nível, lead time, falso alarme |

## Testes

```sh
cargo test   # núcleo, lead time × falso alarme, JSON, servidor, determinismo
```

## Privacidade

Local e privado: servidor só em `127.0.0.1`, sem rede externa, sem CDN,
sem telemetria.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).

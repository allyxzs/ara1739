# ARA 1739 · Table Tennis Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Arcos de efeito sobre a rede: qual saque realmente ganha pontos?

## O que faz

Planejador de saque, efeito e rally de tênis de mesa — Rust, local-first, trilingual interface (EN/PT/ES, English by default, preference saved in localStorage), dark premium UI: table top spin arcs (accent `#facc15`).

## Demo (offline, determinística)

```console
$ ./bin/ara1739 demo
{"agent":"ara1739","headline":"Won 8/12 serve points (67%); best serve pendulum (75%); average rally 4.8 shots.","metrics":{"m1":"67%","m2":"pendulum (75%)","m3":"4.8"} ,"rows":[{"label":"serve: backhand","value":50,"note":"1/2 points won"},{"label":"serve: pendulum","value":75,"note":"3/4 points won"},{"label":"serve: reverse-pendulum","value":66.7,"note":"2/3 points won"},{"label":"serve: tomahawk","value":66.7,"note":"2/3 points won"},{"label":"spin: backspin","value":80,"note":"4/5 points won"},{"label":"spin: sidespin","value":66.7,"note":"2/3 points won"},{"label":"spin: topspin","value":50,"note":"2/4 points won"}],"warnings":["Small sample: 12 serves — log 20+ before changing your serve plan."]}
```

Input example ([exemplo/saques.json](exemplo/saques.json)):

```json
{
 "serves": [
  {
   "serve": "pendulum",
   "spin": "backspin",
   "placement": "short-forehand",
   "won": true,
   "rally": 3
  },
  {
   "serve": "pendulum",
   "spin": "backspin",
   "placement": "short-forehand",
   "won": true,
   "rally": 5
  },
  {
   "serve": "pendulum",
   "spin": "topspin",
   "placement": "long-backhand",
   "won": false,
   "rally": 7
  },
  {
   "serve": "pendulum",
   "spin": "sidespin",
   "placement": "half-long",
   "won": true,
   "rally": 4
  },
  {
   "serve": "reverse-pendulum",
   "spin": "sidespin",
   "placement": "short-backhand",
   "won": true,
   "rally": 3
  },
  {
   "serve": "reverse-pendulum",
   "spin": "backspin",
   "placement": "short-forehand",
   "won": false,
   "rally": 6
  },
  {
   "serve": "reverse-pendulum",
   "spin": "topspin",
   "placement": "long-forehand",
   "won": true,
   "rally": 5
  },
  {
   "serve": "tomahawk",
   "spin": "topspin",
   "placement": "long-backhand",
   "won": true,
   "rally": 4
  },
  {
   "serve": "tomahawk",
   "spin": "sidespin",
   "placement": "half-long",
   "won": false,
   "rally": 8
  },
  {
   "serve": "tomahawk",
   "spin": "backspin",
   "placement": "short-forehand",
   "won": true,
   "rally": 3
  },
  {
   "serve": "backhand",
   "spin": "backspin",
   "placement": "short-backhand",
   "won": true,
   "rally": 4
  },
  {
   "serve": "backhand",
   "spin": "topspin",
   "placement": "long-forehand",
   "won": false,
   "rally": 6
  }
 ]
}
```

```console
$ ./bin/ara1739 analyze exemplo/saques.json
```

% de pontos ganhos no total, por tipo de saque e por efeito, mais o rally médio. Melhor saque = maior % de pontos (empate mantém o primeiro em ordem alfabética). Amostras abaixo de 20 saques são sinalizadas.

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

Zero dependências, só biblioteca padrão. O servidor escuta **somente** em `127.0.0.1:17390`.

```console
make demo      # deterministic offline demo
make serve     # http://127.0.0.1:17390/
make check     # tests + deterministic chart diff
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1739","porta":17390}`
- `GET /api/demo` → demo result JSON
- `POST /api/analyze` → analysis JSON (`metrics`, `rows`, `warnings`)

## Testes

`make check` runs the full suite (core math, validation, deterministic demo/chart, trilingual UI dictionaries with identical keys, README links) in a clean copy.

## Privacidade

Tudo roda localmente: sem nuvem, sem CDN, sem telemetria, sem chamadas externas. Seus dados nunca saem da sua máquina.

## Limites honestos

Apoio de planejamento com fórmulas fixas e documentadas e dados fictícios de demo (data de referência 2026-12-18). Não substitui treinador, regras oficiais da federação nem orientação médica — pare e procure cuidado profissional se sentir dor. Confira regras oficiais de placar/handicap na sua federação.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).

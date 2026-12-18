# ARA 1739 · Table Tennis Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Spin arcs over the net: which serve actually wins points?

## What it does

Table tennis serve, spin and rally planner — Rust, local-first, trilingual interface (EN/PT/ES, English by default, preference saved in localStorage), dark premium UI: table top spin arcs (accent `#facc15`).

## Demo (offline, deterministic)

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

Win % overall, by serve type and by spin, plus average rally length. Best serve = highest win % (ties keep the first alphabetically). Samples under 20 serves are flagged.

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run it

Zero dependencies, standard library only. The server binds **only** to `127.0.0.1:17390`.

```console
make demo      # deterministic offline demo
make serve     # http://127.0.0.1:17390/
make check     # tests + deterministic chart diff
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1739","porta":17390}`
- `GET /api/demo` → demo result JSON
- `POST /api/analyze` → analysis JSON (`metrics`, `rows`, `warnings`)

## Tests

`make check` runs the full suite (core math, validation, deterministic demo/chart, trilingual UI dictionaries with identical keys, README links) in a clean copy.

## Privacy

Everything runs locally: no cloud, no CDN, no telemetry, no external network calls. Your data never leaves your machine.

## Honest limits

Planning aid with fixed, documented formulas and fictional demo data (reference date 2026-12-18). It does not replace a coach, official federation rules, or medical advice — stop and seek professional care if you feel pain. Verify official scoring/handicap rules with your federation.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

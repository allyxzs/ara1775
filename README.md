# ARA 1775 — Sailing Race Planner

[Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="ARA 1775 logo">

> Start-line bias, points of sail, VMG and leg times around the triangle.

## What it does

Sailing starts, wind shifts and mark roundings planner. Edit the race JSON: wind direction, start-line bearing and each leg course/distance.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (deterministic, offline)

```text
wind 0° at 12 kn | line bias -6.0° | favoured end: pin
beat course 45° 1.20 nm | close hauled (wind angle 45°) | 5.04 kn, VMG 3.56 kn | 14.3 min
reach course 120° 0.90 nm | broad reach (wind angle 120°) | 6.60 kn, VMG 3.30 kn | 8.2 min
run course 185° 1.40 nm | run (wind angle 175°) | 5.40 kn, VMG 5.38 kn | 15.6 min
total 3.50 nm in 38.0 min
```

## Run it

```sh
./bin/ara1775 serve
# open http://127.0.0.1:17750
./bin/ara1775 demo
./bin/ara1775 plan exemplo/race.json
./bin/ara1775 grafico assets/grafico.svg
```

Rust, standard library only, zero dependencies. Interface in English (default), Portuguese and Spanish — switch with the EN/PT/ES pills; the choice is saved in localStorage.

## API

`GET /api/health` → `{"ok":true,"agente":"ara1775","porta":17750}` · `GET /api/demo` · `POST /api/plan` with the JSON shown in `exemplo/race.json`.

## Tests

```sh
cargo test
make check
```

## Privacy

Local-first: the server binds only to `127.0.0.1:17750`, there is no telemetry, no CDN and no external network call. Your notebook data stays on your machine; the only browser storage is the language preference.

## Honest limits

Speeds come from a simple polar estimate. Check the forecast, notices to competitors and local safety rules; the skipper decides on the water.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).

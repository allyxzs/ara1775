# ARA 1775 — Sailing Race Planner

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="ARA 1775 logo">

> Sesgo de la línea de salida, rumbos respecto al viento, VMG y tiempos de las piernas del triángulo.

## Qué hace

Sailing starts, wind shifts and mark roundings planner. Edita el JSON de la regata: dirección del viento, rumbo de la línea de salida y cada pierna.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (determinista, sin conexión)

```text
wind 0° at 12 kn | line bias -6.0° | favoured end: pin
beat course 45° 1.20 nm | close hauled (wind angle 45°) | 5.04 kn, VMG 3.56 kn | 14.3 min
reach course 120° 0.90 nm | broad reach (wind angle 120°) | 6.60 kn, VMG 3.30 kn | 8.2 min
run course 185° 1.40 nm | run (wind angle 175°) | 5.40 kn, VMG 5.38 kn | 15.6 min
total 3.50 nm in 38.0 min
```

## Cómo ejecutarlo

```sh
./bin/ara1775 serve
# open http://127.0.0.1:17750
./bin/ara1775 demo
./bin/ara1775 plan exemplo/race.json
./bin/ara1775 grafico assets/grafico.svg
```

Rust, standard library only, zero dependencies. Interface in English (default), Portuguese and Spanish — switch with the EN/PT/ES pills; the choice is saved in localStorage.

## API

`GET /api/health` → `{"ok":true,"agente":"ara1775","porta":17750}` · `GET /api/demo` · `POST /api/plan` con el JSON de `exemplo/race.json`.

## Pruebas

```sh
cargo test
make check
```

## Privacidad

Local primero: el servidor escucha solo en `127.0.0.1:17750`, sin telemetría, sin CDN y sin llamadas externas. Tus datos quedan en tu máquina; el único almacenamiento del navegador es la preferencia de idioma.

## Límites honestos

Las velocidades vienen de una polar simple estimada. Revisa el pronóstico, los avisos a competidores y las reglas locales de seguridad; decide el patrón en el agua.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).

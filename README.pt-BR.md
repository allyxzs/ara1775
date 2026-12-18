# ARA 1775 — Sailing Race Planner

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="ARA 1775 logo">

> Viés da linha de largada, rumos em relação ao vento, VMG e tempos das pernas do triângulo.

## O que faz

Sailing starts, wind shifts and mark roundings planner. Edite o JSON da regata: direção do vento, rumo da linha de largada e cada perna.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (determinística, offline)

```text
wind 0° at 12 kn | line bias -6.0° | favoured end: pin
beat course 45° 1.20 nm | close hauled (wind angle 45°) | 5.04 kn, VMG 3.56 kn | 14.3 min
reach course 120° 0.90 nm | broad reach (wind angle 120°) | 6.60 kn, VMG 3.30 kn | 8.2 min
run course 185° 1.40 nm | run (wind angle 175°) | 5.40 kn, VMG 5.38 kn | 15.6 min
total 3.50 nm in 38.0 min
```

## Como rodar

```sh
./bin/ara1775 serve
# open http://127.0.0.1:17750
./bin/ara1775 demo
./bin/ara1775 plan exemplo/race.json
./bin/ara1775 grafico assets/grafico.svg
```

Rust, standard library only, zero dependencies. Interface in English (default), Portuguese and Spanish — switch with the EN/PT/ES pills; the choice is saved in localStorage.

## API

`GET /api/health` → `{"ok":true,"agente":"ara1775","porta":17750}` · `GET /api/demo` · `POST /api/plan` com o JSON de `exemplo/race.json`.

## Testes

```sh
cargo test
make check
```

## Privacidade

Local em primeiro lugar: o servidor escuta só em `127.0.0.1:17750`, sem telemetria, sem CDN e sem chamada externa. Seus dados ficam na sua máquina; o único armazenamento no navegador é a preferência de idioma.

## Limites honestos

As velocidades vêm de uma polar simples estimada. Confira previsão, avisos aos competidores e regras locais de segurança; quem decide na água é o comandante.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).

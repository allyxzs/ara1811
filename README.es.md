<p align="center"><img src="assets/demo.gif" alt="ARA 1811 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1811 logo" width="120"></p>

# ARA 1811 — Planificador de Traslado del Aeropuerto

**Carriles de la acera de la terminal ordenados por tiempo, costo y equipaje — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1811/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1811 compara opciones de traslado del aeropuerto con tus necesidades — pasajeros, maletas, presupuesto, minutos disponibles y margen de seguridad. Las opciones no viables se marcan (demasiado pequeño, demasiado lento, sobre el presupuesto); las viables se ordenan por puntuación ponderada de tiempo, costo, fiabilidad y puerta a puerta.

- Ranking en carriles de la acera con posición del vehículo por minutos
- Marcas de viabilidad: demasiado pequeño / demasiado lento / sobre el presupuesto, con margen
- Mejor, viable más barata y viable más rápida de un vistazo
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1811](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, standard library only (no external crates))

```bash
./bin/ara1811 demo
./bin/ara1811 compare exemplo/traslados.json
./bin/ara1811 grafico assets/grafico.svg
./bin/ara1811 serve   # http://127.0.0.1:18110
make check
```

## Demo determinista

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

## Ejemplo de entrada

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. `needs` lleva pasajeros, maletas, presupuesto, minutesAvailable y bufferMinutes; cada opción tiene minutes, cost, maxPassengers, maxBags, reliability (1–5) y doorToDoor.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1811","porta":18110}` |
| GET | `/api/demo` | resumen determinista de la demo |
| POST | `/api/compare` | comparar traslados `{needs:{...}, options:[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un planificador local que ordena opciones y precios que aportas con una puntuación ponderada simple. **No** tiene tráfico en vivo, horarios, precios dinámicos ni disponibilidad, y no reemplaza la orientación del aeropuerto, la aerolínea o el operador — confirma puntos de recogida y horarios antes de viajar. Las opciones de la demo son ficticias.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

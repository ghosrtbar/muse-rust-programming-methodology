# Inventory manager — report

Rust sample, standard library only, zero dependencies.

## Usage

```
./gestor-inventario [--archivo RUTA] agregar ID NOMBRE PRECIO CANTIDAD
./gestor-inventario [--archivo RUTA] actualizar ID [--nombre N] [--precio P]
./gestor-inventario [--archivo RUTA] eliminar ID
./gestor-inventario [--archivo RUTA] entrada ID CANTIDAD [motivo]
./gestor-inventario [--archivo RUTA] salida ID CANTIDAD [motivo]
./gestor-inventario [--archivo RUTA] listar
./gestor-inventario [--archivo RUTA] buscar ID_O_NOMBRE
./gestor-inventario [--archivo RUTA] historial
```

Products with ID, name, price and quantity; stock entries and exits
with a movement history; data in a JSON file. No duplicate IDs, no
negative quantities and no exits larger than the stock.

## Figures

| Stage | Lines | Tests | Result |
|---|---:|---:|---|
| First version | — | 9/9 | reference demo output recorded |
| Final version | 996 + 74 integration | 10/10 | same demo output |

The review found 10 groups of real faults in code whose tests were
already green, including two security faults, and all were fixed
with regression tests. The demo output was identical before and
after: fixing did not change the behaviour.

Performance with 10,000 products and 10,000 movements: listing in
~37 ms and ~12.5 MiB of memory. A measured optimization brought
loading down from ~102 ms to ~35 ms without changing the output.

Honest note: the first version was not preserved, so there is no
direct before/after code comparison; and independent validation is
still pending before claiming solidity.

## Known limits

- Name search does not normalize accents.
- Every change rewrites the whole JSON file.
- The history stores the instant in seconds, with no time zone.

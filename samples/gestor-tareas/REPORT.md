# Task manager — report

Rust sample, standard library only, zero dependencies.

## Usage

```
./gestor-tareas [--archivo RUTA] agregar "título" [--prioridad baja|media|alta]
./gestor-tareas [--archivo RUTA] listar
./gestor-tareas [--archivo RUTA] editar ID ["nuevo título"] [--prioridad P]
./gestor-tareas [--archivo RUTA] completar ID
./gestor-tareas [--archivo RUTA] eliminar ID
./gestor-tareas ayuda
```

By default it uses `tareas.json` in the current directory. The title
accepts from 1 to 200 characters.

## Figures

| Stage | Lines | Tests | Result |
|---|---:|---:|---|
| First version | 444 | 4/4 | reference demo recorded |
| After the review | 529 | 4/4 | same demo output; 20 parallel additions with no loss |
| Adjusted version | 522 | 4/4 | same demo output |
| Later recovery improvement | 547 | 5/5 | same demo output |

Additional evidence: concurrency of 5 rounds × 20 processes with no
loss (21/21 tasks in every round), automatic recovery after the
death of the process owning the lock in 0.002 s, and corrupt JSON
rejected without overwriting it.

## Known limits

- On network filesystems, the inter-process lock may not exclude
  between machines.
- Deleting the task with the highest id and adding another reuses
  that id.
- Persistence through a power cut is not fully guaranteed.

# Gestor de tareas — informe

Muestra en Rust, solo biblioteca estándar, cero dependencias.

## Uso

```
./gestor-tareas [--archivo RUTA] agregar "título" [--prioridad baja|media|alta]
./gestor-tareas [--archivo RUTA] listar
./gestor-tareas [--archivo RUTA] editar ID ["nuevo título"] [--prioridad P]
./gestor-tareas [--archivo RUTA] completar ID
./gestor-tareas [--archivo RUTA] eliminar ID
./gestor-tareas ayuda
```

Por defecto usa `tareas.json` en el directorio actual. El título
admite de 1 a 200 caracteres.

## Cifras

| Momento | Líneas | Tests | Resultado |
|---|---:|---:|---|
| Primera versión | 444 | 4/4 | demo de referencia registrada |
| Tras la revisión | 529 | 4/4 | misma salida de demo; 20 altas en paralelo sin pérdida |
| Versión ajustada | 522 | 4/4 | misma salida de demo |
| Mejora posterior de recuperación | 547 | 5/5 | misma salida de demo |

Evidencia adicional: concurrencia de 5 rondas × 20 procesos sin
pérdida (21/21 tareas en cada ronda), recuperación automática tras
la muerte del proceso dueño del bloqueo en 0,002 s y archivo JSON
corrupto rechazado sin sobrescribirlo.

## Límites conocidos

- En sistemas de archivos de red, el bloqueo entre procesos puede
  no excluir entre máquinas.
- Borrar la tarea de id mayor y agregar otra reutiliza ese id.
- La persistencia ante un corte de energía no está garantizada
  del todo.

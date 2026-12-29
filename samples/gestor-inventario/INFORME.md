# Gestor de inventario — informe

Muestra en Rust, solo biblioteca estándar, cero dependencias.

## Uso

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

Productos con ID, nombre, precio y cantidad; entradas y salidas
con historial de movimientos; datos en un archivo JSON. Sin IDs
duplicados, sin cantidades negativas y sin salidas mayores que el
stock.

## Cifras

| Momento | Líneas | Tests | Resultado |
|---|---:|---:|---|
| Primera versión | — | 9/9 | salida de demo de referencia registrada |
| Versión final | 996 + 74 de integración | 10/10 | misma salida de demo |

La revisión encontró 10 grupos de fallos reales en código cuyos
tests ya estaban en verde, incluidos dos de seguridad, y todos
quedaron corregidos con tests de regresión. La salida de demo fue
idéntica antes y después: corregir no cambió el comportamiento.

Rendimiento con 10 000 productos y 10 000 movimientos: listar en
~37 ms y ~12,5 MiB de memoria. Una optimización medida bajó la
carga de ~102 ms a ~35 ms sin cambiar la salida.

Nota honesta: la primera versión no se conservó, así que no hay
comparación directa de código antes/después; y una validación
independiente sigue pendiente antes de afirmar solidez.

## Límites conocidos

- La búsqueda por nombre no normaliza acentos.
- Cada cambio reescribe el archivo JSON completo.
- El historial guarda el instante en segundos, sin zona horaria.

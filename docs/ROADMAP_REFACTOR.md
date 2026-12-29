# RunboxJS · Plan de refactorización de la versión 1.2.1

Base de revisión `71dca37` · 29 de diciembre de 2026 · Implementación en `refactor-and-fix`

El [informe de validación](REFACTOR_RESULTS.md) recoge las mediciones, las decisiones y los límites de la comparación. El [roadmap de producto](ROADMAP.md) sigue separado. La base original pasó 244 pruebas nativas. Las cinco primeras pruebas nuevas fallaron sobre esa revisión antes de los cambios.

## Fallos reproducidos

| Operación | Resultado observado | Resultado esperado |
|---|---|---|
| Vfs::new().write("/", vec![]) | Panic por índice fuera de rango en vfs.rs, línea 603 | Err sin mutación |
| Escribir [1] en /a y luego [2] en /a/b | El segundo intento devuelve Err pero file_count vale 2 | Un archivo |
| Leer abc con read_chunk("/a", 1, usize::MAX) | Panic por desbordamiento en vfs.rs, línea 397 | bc |
| Registrar A versión 1 dos veces con 10 y 7 bytes, capacidad 3 | stats()["total_size"] devuelve 17 | 7 bytes |

Las pruebas permanentes se encuentran en [regressions.rs](../tests/regressions.rs), [package_cache.rs](../tests/package_cache.rs) y [wasm_regressions.rs](../tests/wasm_regressions.rs).

## 0 · Registrar la línea base

- [x] Crear una rama de implementación desde la revisión evaluada. Registrar versiones de Rust, wasm-pack, navegadores, sistema, CPU y resolución de dependencias. Conservar las versiones comunes de Cargo.lock durante la comparación. La retirada de anyhow queda registrada en el informe.
- [x] Ejecutar los controles de CI indicados al final. Registrar fallos previos por plataforma. Revisar las pruebas de integración en `tests/expected_behaviors.rs` y `tests/runtime_matrix.rs` antes de ampliar la matriz.
- [x] Guardar los cuatro casos actuales de `benches/core_bench.rs` con `cargo bench --bench core_bench -- --save-baseline antes`. Cubren parseo, transformación de TypeScript, escritura y lectura de 100 archivos y estado de Git.
- [x] En Chrome y Firefox registrar peso del WASM crudo y gzip, inicio hasta el primer comando y tiempo desde la escritura hasta el evento de recarga. Separar arranque en frío de sesión activa.

**Cierre** — adjuntar resultados con revisión y comandos reproducibles. Si un entorno falla, identificar qué comparaciones quedan pendientes.

## 1 · Corregir el VFS antes de optimizarlo

### Cambio 1 · P0 · Escrituras inválidas y lecturas por bloques

En [vfs.rs](../src/vfs.rs), `split_path("/")` devuelve cero segmentos. En esa situación `insert` intenta acceder a `parts[0]`. Además, `write_at` actualiza metadatos y contadores antes de saber si la inserción funciona.

- [x] Probar las rutas vacía, raíz y barras repetidas. Rechazar destinos sin nombre antes de mutar. Mantener la lectura y el listado de la raíz.
- [x] Escribir un archivo en /a y luego intentar escribir /a/b. Comparar árbol, snapshot, estadísticas y eventos con el estado anterior al segundo intento. Verificar que /a conserva sus bytes y /a/b carece de metadatos.
- [x] Crear /dir/hijo e intentar escribir un archivo en /dir. Impedir que la inserción sustituya el directorio y deje metadatos huérfanos.
- [x] En `read_chunk`, usar suma saturada y limitar al tamaño real. Para abc, offset 1 y longitud usize::MAX, esperar bc. Probar también cero y fin de archivo.
- [x] Repetir en WASM y ejecutar otra operación tras cada error. El perfil release usa panic=abort.

### Cambio 2 · P1 · Unificar identidad y contabilidad

- [x] Probar /src/a, src/a y //src//a. El árbol comparte segmentos pero los metadatos usan la cadena original. Definir una clave interna única para lectura, escritura, borrado y snapshots. Conservar el formato externo documentado.
- [x] Registrar dos veces la misma ruta con `register_lazy` y materializarla con otro tamaño y bytes binarios. Ajustar los contadores por diferencia. Definir qué ocurre si falta el registro.
- [x] Alternar escritura normal, comprimida, normal y borrado con un segundo archivo intacto. Separar tamaño lógico y almacenado internamente. Actualmente se resta el tamaño original y se suma el comprimido. Contar los cuatro bytes de cabecera al decidir si hay ahorro.
- [x] Probar un binario ordinario que empiece por CMP seguido de 0x01. Identificar la compresión por metadatos internos y revisar compatibilidad con datos previos. Propagar errores del codificador.
- [x] Compartir la actualización de metadatos y eventos tras una escritura exitosa. Comprobar que la rama comprimida produce el mismo evento que la normal y preservar la exclusión de /.git/.

**Cierre** — después de cada operación, recalcular en la prueba los totales desde el conjunto esperado de archivos y comparar. Un error no debe generar recargas.

## 2 · P1 · Corregir la caché de npm

En [npm.rs](../src/runtime/npm.rs), `PackageCache::record` suma el tamaño nuevo antes de distinguir reemplazo de alta y puede expulsar otra clave cuando la caché está llena.

| Prueba | Resultado esperado |
|---|---|
| Capacidad 3, A de 10 bytes y reemplazo por 7 | Una entrada y 7 bytes |
| Capacidad 2, A antigua, B reciente y reemplazo de B | Conservar A y B, sumar solo tamaños vigentes |
| Capacidad 2, añadir C con marcas de tiempo distintas | Expulsar la más antigua una sola vez |
| Capacidad 0 | Propuesta de caché desactivada, documentar y probar |

- [x] Resolver primero el reemplazo. Aplicar expulsión solo a claves nuevas. Probar también remove y clear.
- [x] Mantener inicialmente la selección actual por fecha. Medir el coste de buscar el mínimo antes de añadir otro índice.

## 3 · P1 · Medir y reducir el coste por edición

Añadir cada escenario al benchmark antes de cambiar su implementación. Usar fixtures deterministas y preparar los datos fuera del tramo medido.

| Escenario | Candidato | Validación funcional |
|---|---|---|
| Leer una ruta de 3 y 12 niveles, 10 000 veces | Evitar crear un String por segmento en split_path mediante segmentos prestados | Mismas rutas y errores |
| Modificar 1 archivo entre 100, 1 000 y 10 000 | Medir snapshot, diff_snapshot y dir_size por separado. Evaluar cambios incrementales si domina el recorrido completo | Comparar con el diff completo tras altas, cambios y bajas |
| Añadir 10 000 mensajes con cola llena | Medir remove(0) en websocket.rs, terminal.rs, preview.rs y hotreload.rs. Evaluar VecDeque donde la API lo permita | Mismos límites, orden, descarte y serialización |
| Insertar y reemplazar paquetes con 100 y 10 000 entradas | Medir min_by_key en npm.rs y comparar con un índice ordenado si domina la expulsión | Misma política y totales |
| Abrir proyecto, editar y recargar en WASM | Comparar opt-level z, s y 3 manteniendo LTO y las demás opciones fijas | Verificar exports, eventos y salida de terminal |

- [x] Comparar con `cargo bench --bench core_bench -- --baseline antes` para los casos con base previa. Para casos nuevos guardar la base antes de aplicar la optimización.
- [x] En navegador tomar 30 arranques independientes y 200 ediciones tras calentamiento por variante. Reportar mediana y p95, memoria lineal y bytes transferidos. Distinguir memoria reservada de memoria usada.
- [x] Umbrales propuestos para cambios de rendimiento — buscar al menos 10 % de mejora en el escenario objetivo. Investigar regresiones superiores al 5 % en p95 o tamaño gzip. Repetir si la variación impide concluir. Estos umbrales no condicionan los arreglos de bugs.

## 4 · P2 · Simplificar Rust y separar responsabilidades

Mantener los cambios mecánicos en commits separados de las correcciones de comportamiento. Mantener las rutas públicas mediante reexportaciones.

1. Extraer de `src/runtime/npm.rs` la caché, SemVer y la gestión de package.json en módulos privados con pruebas propias. Mantener el despacho de comandos en el módulo principal.
2. Separar en `src/vfs.rs` rutas, árbol, metadatos y compresión. Concentrar las mutaciones en una ruta común que valide, escriba y publique el cambio una vez.
3. Revisar `src/wasm.rs` y `src/terminal_api.rs` con una tabla de entradas y salidas. Dejar la conversión JS en el límite y compartir la lógica de comandos que resulte equivalente.
4. Separar en `src/preview.rs` el historial y la generación de contenido. Comparar HTML, eventos y navegación con fixtures antes de mover funciones.

### Convenciones para cada revisión

- [x] Usar rustfmt de la edición 2024. Preferir retornos tempranos, match exhaustivo, nombres con unidades como size_bytes y now_ms, y parámetros prestados cuando no se retenga el dato.
- [x] Usar Result y el tipo RunboxError para errores recuperables. Revisar índices sin validar, unwrap, expect y errores descartados en rutas públicas. Explicar las invariantes en comentarios.
- [x] Nombrar pruebas por comportamiento, por ejemplo `failed_write_preserves_metadata`. Evitar cambios globales de formato que oculten el diff funcional.
- [x] Comprobar compatibilidad desde un consumidor Rust y otro JS. Sincronizar la versión que anuncia README (1.2.0) con Cargo.toml (1.2.1) tras verificar la publicación de npm.

## 5 · Controles de entrega

Desde la raíz, con Rust, wasm-pack y los navegadores instalados, ejecutar los controles de [.github/workflows/ci.yml](../.github/workflows/ci.yml).

```sh
cargo fmt -- --check
cargo clippy -- -D warnings
cargo test --workspace
wasm-pack test --headless --chrome --firefox
cargo bench --bench core_bench
```

Mantener el umbral de cobertura de CI del 50 %. Añadir gradualmente Clippy para todos los targets nativos y pruebas de regresión WASM. Para cada revisión adjuntar caso inicial, prueba que lo cubre, resultado final y medición cuando corresponda. Si una optimización falla, revertir solo su implementación y conservar la prueba y el benchmark.

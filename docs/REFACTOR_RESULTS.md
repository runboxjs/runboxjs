# RunboxJS 1.2.1 · Validación de refactor-and-fix

La comparación parte de `71dca37`. El [plan](ROADMAP_REFACTOR.md) describe los casos. Se usó Debian 13 x86_64, Xeon Platinum 8573C, Rust 1.101.0, Criterion 0.5, wasm-pack 0.15.2 y wasm-bindgen 0.2.131. Cargo conservó las versiones resueltas de las dependencias compartidas. Se quitó la dependencia directa sin uso `anyhow`. El repositorio excluye Cargo.lock de Git.

## Contratos comprobados

| Entrada | Comportamiento esperado |
|---|---|
| Escribir en la raíz, encima de un directorio o debajo de un archivo | Error recuperable, sin evento ni modificación de archivos o estadísticas |
| Leer abc desde 1 con longitud máxima | bc, incluso en modo debug |
| Repetir una reserva lazy y cargar bytes binarios | Un archivo, tamaño lógico actualizado y un binario |
| Escribir bytes normales con prefijo CMP | Se conservan sin pasar por el descompresor |
| Reemplazar A de 10 bytes por A de 7 | Una entrada, 7 bytes. Se recalcula el total al restaurar estados anteriores |
| RunboxInstance.exec con echo ready | Cadena JSON con stdout, stderr, exit_code y cwd |
| TerminalSession.exec con echo ready | Objeto JS con pid, exit_code y dos Uint8Array |
| Comando con comodín | Solo entonces se enumeran los archivos del VFS |
| Historial de preview | Los últimos diez elementos siguen disponibles como slice contiguo |
| Cola de mensajes e historial de terminal | Los últimos mil en orden de llegada |

El árbol y los metadatos comparten la misma interpretación de separadores. Los eventos de escritura y los snapshots usan rutas absolutas normalizadas. No se añadió resolución nueva de puntos o enlaces. La carga diferida sin registro devuelve error. Una reserva que choca con un archivo cargado se ignora porque la API de registro no devuelve Result.

El VFS cuenta bytes lógicos en las estadísticas. La lectura de bytes almacenados conserva su contrato. Para recuperar datos lógicos de una escritura comprimida se usa `read_maybe_compressed`. El índice de compresión pertenece a la instancia en memoria. Una secuencia de bytes importada mediante escritura ordinaria siempre se interpreta como datos ordinarios.

La caché usa un índice por fecha y clave para evitar recorrer todas las entradas al expulsar. El coste adicional es una copia de la clave por entrada. Capacidad cero desactiva el almacenamiento. Los empates se resuelven por clave. Las colas privadas usan VecDeque y mantienen los tipos públicos de retorno. Preview conserva Vec para devolver un slice sin copiar. La comparación de snapshots omite el recorrido de claves antiguas cuando el número de coincidencias demuestra que no hubo bajas. Mantiene el recorrido completo del estado actual para admitir cualquier snapshot anterior.

## Reproducción

Para comparar la base, copiar únicamente el benchmark ampliado y el cliente de navegador a un checkout de la revisión original. Usar el mismo equipo y las mismas opciones en ambas revisiones. El perfil de producción sigue usando LTO y una unidad de generación de código.

```sh
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo tarpaulin --engine Llvm --ignore-tests --fail-under=50
wasm-pack test --headless --chrome --firefox
cargo bench --bench core_bench -- --noplot --sample-size 15 --warm-up-time 0.08 --measurement-time 0.20 --nresamples 2000
```

Para las mediciones web instalar Playwright para Python, Chromium y Firefox. Compilar cada variante en el mismo entorno. En la revisión original agregar `--baseline` a la invocación Python para omitir el intento de escritura en raíz que interrumpía la aplicación.

```sh
for opt in z s 3
do
  CARGO_PROFILE_RELEASE_OPT_LEVEL="$opt" cargo build --lib --release --target wasm32-unknown-unknown
  wasm-bindgen target/wasm32-unknown-unknown/release/runbox.wasm --target web --out-dir "target/web-$opt"
  python test/browser_bench.py "target/web-$opt"
done
```

Cada navegador crea 30 contextos independientes. El arranque incluye desde la importación del módulo por HTTP local hasta el resultado del primer comando. Los datos de edición corresponden a 200 escrituras de 1 KiB después de 20 de calentamiento. Se mide la entrega síncrona del evento con vaciado forzado, sin esperar el debounce ni el repintado de una interfaz. La memoria lineal es la capacidad del buffer WASM al terminar, no la ocupación del heap. El peso gzip se calcula por separado de la transferencia HTTP local sin comprimir. Los resultados son de esta máquina y no predicen la latencia en producción.

## Resultados de la validación local

Se ejecutaron 256 pruebas nativas sin fallos, 234 unitarias y 22 de integración. La base tenía 244. El formato y Clippy en todos los targets nativos pasaron. Tarpaulin 0.39.0 con LLVM registró 5 057 de 9 029 líneas, **56,01 %** de cobertura nativa. El mínimo de CI continúa en 50 %. Los porcentajes de cobertura no incluyen la ejecución del navegador.

Las pruebas WASM ejercitan la recuperación de la sesión tras escrituras fallidas y la expansión de comodines. El cliente de JavaScript comprueba la salida de ambos puntos de entrada. Los archivos de declaraciones TypeScript generados por wasm-bindgen coinciden byte por byte con los de la base. No se modificaron las firmas exportadas. Se usaron Chromium 151.0.7922.34 y Firefox 153.0 en modo headless.

La primera ejecución concurrente agotó el directorio temporal. Se trasladaron los artefactos al volumen de trabajo y se repitieron los controles afectados. Se descartaron las muestras incompletas. Los tiempos de arranque web varían con la carga de la máquina. Para interpretar los resultados se priorizan los cambios consistentes de los microbenchmarks sobre diferencias pequeñas en la latencia del navegador.

## Rendimiento nativo

Se utilizaron tres rondas de 15 muestras por escenario con afinidad a un mismo núcleo. Se invirtió el orden de ejecución en la segunda ronda. Se muestra la mediana de las tres medianas. Las cifras están en microsegundos por iteración, con el tamaño del lote incluido en el nombre. Una variación negativa indica menos tiempo. El escenario de reemplazo en la base podía expulsar entradas incorrectamente, por lo que se debe leer junto con su prueba funcional.

| Escenario | Base (µs) | Rama (µs) | Variación |
|---|---:|---:|---:|
| command_parse_complex | 3.951 | 3.668 | -7.1 % |
| diff_100 | 10.310 | 5.105 | -50.5 % |
| diff_1000 | 140.987 | 54.599 | -61.3 % |
| diff_10000 | 3047.943 | 800.181 | -73.7 % |
| evict_100 | 0.749 | 0.420 | -43.9 % |
| evict_10000 | 87.471 | 0.611 | -99.3 % |
| git_status_small_repo | 37.831 | 35.759 | -5.5 % |
| hot_10k | 2175.519 | 2163.895 | -0.5 % |
| preview_10k | 8357.014 | 8492.963 | +1.6 % |
| read_10k_depth_12 | 7858.671 | 2287.496 | -70.9 % |
| read_10k_depth_3 | 1610.471 | 698.989 | -56.6 % |
| replace_100 | 0.139 | 0.134 | -3.6 % |
| replace_10000 | 0.130 | 0.133 | +2.3 % |
| size_100 | 1.001 | 0.744 | -25.6 % |
| size_1000 | 7.699 | 6.387 | -17.0 % |
| size_10000 | 110.410 | 66.098 | -40.1 % |
| snapshot_100 | 11.803 | 11.178 | -5.3 % |
| snapshot_1000 | 108.781 | 109.206 | +0.4 % |
| snapshot_10000 | 1353.917 | 1366.783 | +1.0 % |
| strip_typescript_medium_file | 5.094 | 4.810 | -5.6 % |
| terminal_10k | 2416.506 | 376.719 | -84.4 % |
| vfs_write_read_100_files | 102.579 | 110.286 | +7.5 % |
| ws_10k | 18067.906 | 215.026 | -98.8 % |

En las primeras tres rondas coincidieron otras tareas y se observaron variaciones grandes incluso en el parser sin cambios. La tabla muestra la repetición aislada sin procesos de compilación ni pruebas de navegador. Se confirmó la mejora en lectura profunda, expulsión de caché y colas. Para el tamaño de directorios se reemplazó el filtro por prefijo por dos límites de rango. La diferencia al crear snapshots se quedó en torno al 1 % con 10 000 archivos. No hay una mejora sustancial en preview ni en la decisión de recarga.

**Coste pendiente.** El lote de creación y lectura de cien archivos pasó de 102,6 a 110,3 µs, un aumento del 7,5 %. El escenario incluye construcción de rutas y contenido. La validación adicional de padres y metadatos es una posible causa que todavía requiere un perfil específico. Se mantienen las protecciones de integridad. No se atribuye la mejora de lecturas independientes a todas las operaciones del VFS.

## Navegador

Valores de arranque y edición en milisegundos con mediana y p95. Los tamaños son bytes. La matriz de perfiles corresponde a la comparación de optimizadores previa al último ajuste de dir_size. La fila de cierre vuelve a medir la compilación entregada con z después de ese ajuste.

| Perfil | Navegador | Arranque mediana / p95 | Edición mediana / p95 | WASM | Gzip | Transferencia | Memoria lineal |
|---|---|---:|---:|---:|---:|---:|---:|
| base | chromium | 44.243 / 261.350 | 0.010 / 0.070 | 1438973 | 347056 | 1439273 | 1638400 |
| base | firefox | 116.770 / 278.800 | 0.020 / 0.100 | 1438973 | 347056 | 1439273 | 1638400 |
| z | chromium | 35.140 / 70.295 | 0.010 / 0.035 | 1446755 | 348779 | 1447055 | 1638400 |
| z | firefox | 87.870 / 268.940 | 0.040 / 0.180 | 1446755 | 348779 | 1447055 | 1638400 |
| s | chromium | 41.508 / 148.980 | 0.010 / 0.025 | 1447304 | 390753 | 1447604 | 1638400 |
| s | firefox | 81.320 / 220.240 | 0.020 / 0.140 | 1447304 | 390753 | 1447604 | 1638400 |
| 3 | chromium | 60.400 / 200.895 | 0.005 / 0.010 | 1284449 | 409070 | 1284749 | 1638400 |
| 3 | firefox | 100.770 / 156.200 | 0.020 / 0.040 | 1284449 | 409070 | 1284749 | 1638400 |
| Cierre z | chromium | 56.542 / 237.625 | 0.015 / 0.095 | 1446791 | 348784 | 1447091 | 1638400 |
| Cierre z | firefox | 176.340 / 547.820 | 0.040 / 0.080 | 1446791 | 348784 | 1447091 | 1638400 |

Se conserva z. El perfil 3 reduce el archivo sin comprimir pero necesita más bytes con gzip. El WASM final comprimido crece 1 728 bytes frente a la base, alrededor del 0,50 %. Los arranques de la compilación final fueron más lentos en esta pasada, especialmente el p95 de Firefox. En la ronda de perfiles con z habían sido más rápidos. La dispersión entre ejecuciones supera lo que permitiría atribuir el resultado al cambio de código. No se concluye una aceleración del arranque ni un ahorro de memoria lineal. El cliente comprueba que cada edición genera una acción y conserva los bytes escritos.

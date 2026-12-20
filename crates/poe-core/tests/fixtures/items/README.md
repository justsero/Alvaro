# Fixtures de objetos

Textos en el formato que produce Path of Exile 2 (cliente en inglés) al
pulsar **Ctrl+Alt+C** (copia avanzada) sobre un objeto. `19_ring_plain_ctrl_c.txt`
es una copia normal (**Ctrl+C**) para probar el modo sin cabeceras.

**Importante:** estos textos se han redactado a mano siguiendo el formato del
juego. No son copias sacadas de una partida. Para añadir uno real:

1. En el juego, pon el ratón sobre el objeto y pulsa Ctrl+Alt+C.
2. Pega el texto en un archivo nuevo `NN_descripcion.txt` en esta carpeta.
3. Añade un test en `crates/poe-core/tests/parser.rs` con lo que esperas.

Los textos reales tienen prioridad: si uno contradice al parser, el que
se corrige es el parser.

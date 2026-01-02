/*
Manejo de errores
Los errores son parte de la vida en el software, por lo que Rust cuenta con diversas funciones para gestionar situaciones en las que algo sale mal. En muchos casos, Rust requiere que reconozcas la posibilidad de un error y tomes medidas antes de compilar tu código. Este requisito fortalece tu programa al garantizar que detectes errores y los gestiones adecuadamente antes de implementarlo en producción.

Rust clasifica los errores en dos categorías principales: recuperables e irrecuperables. En el caso de un error recuperable , como un error de archivo no encontrado , lo más probable es que simplemente queramos informar del problema al usuario y reintentar la operación. Los errores irrecuperables siempre son síntomas de errores, como intentar acceder a una ubicación más allá del final de una matriz, por lo que deseamos detener el programa inmediatamente.

La mayoría de los lenguajes no distinguen entre estos dos tipos de errores y los gestionan de la misma forma, mediante mecanismos como las excepciones. Rust no tiene excepciones. En cambio, cuenta con el tipo Result<T, E>para errores recuperables y la panic!macro que detiene la ejecución cuando el programa encuentra un error irrecuperable. Este capítulo trata panic!primero la llamada y luego la devolución Result<T, E>de valores. Además, exploraremos consideraciones a la hora de decidir si intentar recuperarse de un error o detener la ejecución.
 */
/*
Errores irrecuperables conpanic!
A veces ocurren errores en tu código y no hay nada que puedas hacer al respecto. En estos casos, Rust cuenta con la panic!macro. En la práctica, hay dos maneras de provocar un pánico: realizando una acción que provoque un pánico en nuestro código (como acceder a un array después del final) o llamando explícitamente a la panic!macro. En ambos casos, provocamos un pánico en nuestro programa. Por defecto, estos pánicos mostrarán un mensaje de error, se desenrollarán, limpiarán la pila y saldrán. Mediante una variable de entorno, también puedes hacer que Rust muestre la pila de llamadas cuando se produzca un pánico para facilitar la localización de su origen.

Desenrollar la pila o abortar en respuesta a un pánico
Por defecto, cuando se produce un pánico, el programa inicia un desenrollado , lo que significa que Rust recorre la pila y limpia los datos de cada función que encuentra. Sin embargo, este proceso es bastante laborioso. Por lo tanto, Rust permite abortar inmediatamente , lo que finaliza el programa sin limpiar.

El sistema operativo deberá limpiar la memoria que el programa estaba usando. Si en su proyecto necesita reducir al mínimo el binario resultante, puede cambiar entre desenrollar y abortar en caso de pánico añadiendo panic = 'abort'las [profile]secciones correspondientes a su archivo Cargo.toml . Por ejemplo, si desea abortar en caso de pánico en modo de liberación, añada lo siguiente:

[profile.release]
panic = 'abort'
Intentemos llamar panic!a un programa simple:

Nombre de archivo: src/main.rs
¡Este código entra en pánico!
fn main() {
    panic!("crash and burn");
}
Cuando ejecutes el programa verás algo como esto:

$ cargo run
   Compiling panic v0.1.0 (file:///projects/panic)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s
     Running `target/debug/panic`

thread 'main' panicked at src/main.rs:2:5:
crash and burn
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
La llamada a panic!provoca el mensaje de error contenido en las dos últimas líneas. La primera línea muestra nuestro mensaje de pánico y el lugar en nuestro código fuente donde se produjo: src/main.rs:2:5 indica que es la segunda línea, quinto carácter de nuestro archivo src/main.rs .

En este caso, la línea indicada forma parte de nuestro código y, si accedemos a ella, veremos la panic!llamada a la macro. En otros casos, la panic!llamada podría estar en el código que nuestro código llama, y ​​el nombre de archivo y el número de línea que indica el mensaje de error corresponderán al código de otra persona donde panic!se llama la macro, no a la línea de nuestro código que finalmente provocó la panic!llamada.


Podemos usar el backtrace de las funciones panic!de donde proviene la llamada para determinar la parte de nuestro código que causa el problema. Para entender cómo usar el panic!backtrace, veamos otro ejemplo y veamos cómo se produce cuando una panic!llamada proviene de una biblioteca debido a un error en nuestro código, en lugar de que el código que llama a la macro directamente. El Listado 9-1 contiene código que intenta acceder a un índice en un vector fuera del rango de índices válidos.

Nombre de archivo: src/main.rs
¡Este código entra en pánico!
fn main() {
    let v = vec![1, 2, 3];

    v[99];
}
Listado 9-1 : Intentar acceder a un elemento más allá del final de un vector, lo que provocará una llamada apanic!
Aquí, intentamos acceder al elemento número 100 de nuestro vector (que está en el índice 99 porque la indexación empieza en cero), pero el vector solo tiene tres elementos. En esta situación, Rust entrará en pánico. []Se supone que "using" devuelve un elemento, pero si se pasa un índice no válido, no hay ningún elemento que Rust pueda devolver correctamente.

En C, intentar leer más allá del final de una estructura de datos es un comportamiento indefinido. Se podría obtener lo que se encuentre en la ubicación de memoria correspondiente a ese elemento en la estructura de datos, incluso si la memoria no pertenece a dicha estructura. Esto se denomina sobrelectura de búfer y puede generar vulnerabilidades de seguridad si un atacante logra manipular el índice para leer datos no permitidos, almacenados después de la estructura de datos.

Para proteger tu programa de este tipo de vulnerabilidad, si intentas leer un elemento en un índice inexistente, Rust detendrá la ejecución y se negará a continuar. Probémoslo:

$ cargo run
   Compiling panic v0.1.0 (file:///projects/panic)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s
     Running `target/debug/panic`

thread 'main' panicked at src/main.rs:4:6:
index out of bounds: the len is 3 but the index is 99
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
Este error apunta a la línea 4 de nuestro main.rs donde intentamos acceder al índice 99 del vector en v.

La note:línea nos dice que podemos configurar la RUST_BACKTRACEvariable de entorno para obtener un backtrace de exactamente qué sucedió para causar el error. Un backtrace es una lista de todas las funciones que se han llamado para llegar a este punto. Los backtrace en Rust funcionan como lo hacen en otros lenguajes: La clave para leer el backtrace es comenzar desde arriba y leer hasta que vea los archivos que escribió. Ese es el lugar donde se originó el problema. Las líneas por encima de ese lugar son código que su código ha llamado; las líneas por debajo son código que llamó a su código. Estas líneas de antes y después pueden incluir código del núcleo de Rust, código de la biblioteca estándar o crates que esté usando. Intentemos obtener un backtrace configurando la RUST_BACKTRACEvariable de entorno en cualquier valor excepto 0. El Listado 9-2 muestra una salida similar a la que verá.

$ RUST_BACKTRACE=1 cargo run
thread 'main' panicked at src/main.rs:4:6:
index out of bounds: the len is 3 but the index is 99
stack backtrace:
   0: rust_begin_unwind
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/std/src/panicking.rs:692:5
   1: core::panicking::panic_fmt
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/core/src/panicking.rs:75:14
   2: core::panicking::panic_bounds_check
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/core/src/panicking.rs:273:5
   3: <usize as core::slice::index::SliceIndex<[T]>>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/slice/index.rs:274:10
   4: core::slice::index::<impl core::ops::index::Index<I> for [T]>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/slice/index.rs:16:9
   5: <alloc::vec::Vec<T,A> as core::ops::index::Index<I>>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:3361:9
   6: panic::main
             at ./src/main.rs:4:6
   7: core::ops::function::FnOnce::call_once
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.
Listado 9-2 : El backtrace generado por una llamada se muestra cuando se establece panic!la variable de entornoRUST_BACKTRACE
¡Eso es una gran cantidad de resultados! El resultado exacto que veas puede variar según tu sistema operativo y la versión de Rust. Para obtener backtraces con esta información, debes habilitar los símbolos de depuración. Estos símbolos están habilitados por defecto, independientemente de si se usa cargo buildo cargo runno la --releasebandera, como en este caso.

En la salida del Listado 9-2, la línea 6 del backtrace apunta a la línea de nuestro proyecto que causa el problema: la línea 4 de src/main.rs . Si no queremos que nuestro programa entre en pánico, debemos comenzar nuestra investigación en la ubicación indicada por la primera línea que menciona un archivo que escribimos. En el Listado 9-1, donde escribimos código deliberadamente que causaría el pánico, la forma de solucionarlo es no solicitar un elemento fuera del rango de los índices del vector. Si su código entra en pánico en el futuro, deberá determinar qué acción está tomando el código con qué valores para causar el pánico y qué debería hacer el código en su lugar.

Volveremos a hablar sobre panic!cuándo debemos y no debemos usar panic!para gestionar condiciones de error en la sección "Debe panic!o no debe panic!" más adelante en este capítulo. A continuación, veremos cómo recuperarse de un error usando Result.
 */
fn main() {
    panic_direct();
    error_index();

}

fn panic_direct() {
    panic!("crash and burn");
}

fn error_index() {
    let v = vec![1, 2, 3];
    v[99];
}
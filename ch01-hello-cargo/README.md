Notas: 
    * Existe una gran importancia en las macros de Rust, que permiten generar código de manera automática y reducir la repetición. --> prestar atencion mas tarde.
    * A diferencia de ts y python no existe extension de argumentos nativa dentro de funciones, por lo que se debe usar un struct para agrupar los argumentos y pasar ese struct a la función. Esto permite tener una cantidad variable de argumentos de manera más controlada.
    * Cargo es el equivalente a pip en python, npm/pnpm en node.js
    * Main functions
        * Es el punto de entrada de un programa en Rust.
        * Se define con la palabra clave `fn main()`.
        * Puede recibir argumentos desde la línea de comandos a través de `std::env::args()`.
        * El valor de retorno es `()`, lo que significa que no devuelve nada.
        * Si se desea devolver un valor, se puede usar `Result<(), Box<dyn std::error::Error>>` para manejar errores.
    * Rust tiene un sistema de tipos estático y fuerte, lo que significa que los tipos de datos se verifican en tiempo de compilación y no se pueden cambiar en tiempo de ejecución.
    * Rust tiene un sistema de gestión de memoria basado en ownership y borrowing, lo que permite evitar errores comunes como memory leaks y data races.
    * build.rs es un archivo opcional que se puede usar para personalizar el proceso de compilación de un crate. Se ejecuta antes de la compilación y puede generar código, establecer variables de entorno o realizar otras tareas necesarias para la construcción del proyecto.
    * Building and running:
        * `cargo build` compila el proyecto y genera un ejecutable en la carpeta `target/debug/`.
        * `cargo run` compila y ejecuta el proyecto en un solo paso.
        * `cargo test` ejecuta los tests definidos en el proyecto.
        * `cargo clippy` ejecuta el linter para revisar el código y sugerir mejoras.
        * `cargo fmt` formatea el código según las convenciones de estilo de Rust.
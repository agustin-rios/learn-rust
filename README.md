# 🦀 Aprendiendo Rust

Repositorio donde voy dejando los proyectos y ejercicios que hago mientras leo
[**The Rust Programming Language**](https://doc.rust-lang.org/book/) ("el libro").

La idea es simple: por cada capítulo (o grupo de capítulos) hago al menos un
proyecto pequeño que ponga en práctica lo leído. A veces será el ejemplo del
libro escrito a mano y modificado; otras, algo propio que se me ocurra con los
conceptos nuevos.

## 🎯 Objetivos

- Aprender Rust de forma práctica, escribiendo código y no solo leyendo.
- Entender bien los conceptos que hacen distinto a Rust: *ownership*,
  *borrowing*, *lifetimes*, traits y manejo de errores.
- Dejar un registro de mi avance al que pueda volver como referencia.
- Pasar de los ejercicios guiados a proyectos propios.

## 📁 Estructura

Cada proyecto vive en su propia carpeta y es un *crate* independiente de Cargo:

```
.
├── README.md
├── ch02-guessing-game/
│   ├── Cargo.toml
│   ├── src/
│   └── NOTES.md        # apuntes, dudas y lo que aprendí
├── ch04-ownership/
├── ch12-minigrep/
└── ...
```

Convención de nombres: `chXX-nombre-del-proyecto`, donde `XX` es el capítulo
del libro con el que se relaciona. Los proyectos que no siguen un capítulo
específico van con el prefijo `extra-`.

Cada carpeta puede incluir un `NOTES.md` con lo que aprendí, errores del
compilador que me costó entender y cosas que quiero revisar más adelante.

## 🚀 Cómo ejecutar un proyecto

Requiere tener Rust instalado ([rustup](https://rustup.rs/)). Los proyectos
usan `edition = "2024"`, igual que el libro.

```bash
cd ch02-guessing-game
cargo run          # compilar y ejecutar
cargo test         # correr los tests (si tiene)
cargo clippy       # revisar el código con el linter
cargo fmt          # formatear
```

## 📚 Progreso

| Cap. | Tema | Proyecto | Estado |
|-----:|------|----------|:------:|
| 1  | Getting Started | `ch01-hello-cargo` | ✅ |
| 2  | Programming a Guessing Game | `ch02-guessing-game` | ⬜ |
| 3  | Common Programming Concepts | | ⬜ |
| 4  | Understanding Ownership | | ⬜ |
| 5  | Using Structs to Structure Related Data | | ⬜ |
| 6  | Enums and Pattern Matching | | ⬜ |
| 7  | Packages, Crates, and Modules | | ⬜ |
| 8  | Common Collections | | ⬜ |
| 9  | Error Handling | | ⬜ |
| 10 | Generic Types, Traits, and Lifetimes | | ⬜ |
| 11 | Writing Automated Tests | | ⬜ |
| 12 | An I/O Project: Building a Command Line Program | `ch12-minigrep` | ⬜ |
| 13 | Functional Language Features: Iterators and Closures | | ⬜ |
| 14 | More about Cargo and Crates.io | | ⬜ |
| 15 | Smart Pointers | | ⬜ |
| 16 | Fearless Concurrency | | ⬜ |
| 17 | Fundamentals of Asynchronous Programming | | ⬜ |
| 18 | Object Oriented Programming Features | | ⬜ |
| 19 | Patterns and Matching | | ⬜ |
| 20 | Advanced Features | | ⬜ |
| 21 | Final Project: Building a Multithreaded Web Server | `ch21-web-server` | ⬜ |

**Leyenda:** ⬜ pendiente · 🟨 en curso · ✅ terminado

## 🔗 Recursos

- [The Rust Programming Language](https://doc.rust-lang.org/book/): la guía principal que sigo.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/): ejemplos cortos para complementar.
- [Rustlings](https://github.com/rust-lang/rustlings): ejercicios pequeños para practicar.
- [Documentación de la biblioteca estándar](https://doc.rust-lang.org/std/)

## 📝 Nota

Este es un repositorio de aprendizaje: el código puede no ser idiomático ni
óptimo, sobre todo en los primeros proyectos. Lo dejo así a propósito para que
se note la evolución.
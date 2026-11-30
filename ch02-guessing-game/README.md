# Cheatsheet: variables en Rust, memoria y procesos

Notas de repaso mientras leo *The Rust Programming Language*: cómo se declaran las variables, dónde vive cada cosa en memoria y cómo verlo en un proceso real con comandos de Linux.

---

## 1. Declarar variables

| Rust | Qué significa | Equivalente aprox. en TS |
|---|---|---|
| `let x = 5;` | Inmutable (por defecto) | `const x = 5;` |
| `let mut x = 5;` | Mutable | `let x = 5;` |
| `const MAX: u32 = 100;` | Constante de compilación, tipo obligatorio, puede ser global | — |
| `let x = x + 1;` | *Shadowing*: variable nueva con el mismo nombre (no muta) | — |

```rust
let x = 5;
// x = 6;          // error: x es inmutable
let mut y = 5;
y = 6;             // ok
let x = x + 1;     // ok: shadowing, es otra x
```

**Idea clave:** la mutabilidad se pide explícitamente con `mut`. Si no ves `mut`, el valor no cambia.

---

## 2. `String` vs `&str`

| | `String` | `&str` |
|---|---|---|
| Qué es | Texto **propio** (dueño) | Texto **prestado** (solo mirar) |
| ¿Se puede modificar o hacer crecer? | Sí (`push_str`, `push`...) | No |
| ¿Quién libera la memoria? | Rust, cuando el dueño sale de scope | Nadie: no es dueño |
| En el stack guarda | `ptr`, `len`, `cap` | `ptr`, `len` |
| Los bytes del texto viven en | Heap | Donde esté el texto original (heap o solo lectura) |

```rust
let mut s = String::new();      // String vacío, listo para llenarse
s.push_str("hola");             // ok: es mío

let t = "hola";                 // &str: literal del binario
// t.push_str("x");             // error: solo puedo mirar

let mut u = "";                 // &str mutable...
u = "chao";                     // ...solo puedo cambiar A QUÉ apunta, no el texto
```

- `io::stdin().read_line(&mut guess)` necesita un `&mut String` porque **escribe** en él. Con `""` no compila.
- `&String` también existe (mirar un `String` ajeno), pero en la práctica se usa `&str`.
- Regla práctica: `String` si el texto se construye o cambia en runtime; `&str` para textos fijos o funciones que solo leen.

---

## 3. Dónde vive cada cosa

```rust
let s = String::from("hola mundo"); // dueño de bytes en el heap
let parte: &str = &s[0..4];          // mira los primeros 4 bytes de s
let t: &str = "hola";                // mira un literal del binario
```

```
┌──────────────── memoria del proceso (virtual) ────────────────┐
│ STACK        s     = [ptr, len=10, cap=10] ──┐                │
│              parte = [ptr, len=4] ───────────┤                │
│              t     = [ptr, len=4] ───────┐   │                │
│                                          │   │                │
│ HEAP                                     │   └─► h o l a   m u n d o
│                                          │                    │
│ SOLO LECTURA (.rodata, del binario)      └─────► "hola"       │
│ CÓDIGO (.text)                                                │
└───────────────────────────────────────────────────────────────┘
```

| Zona | Qué guarda | Cuándo se libera |
|---|---|---|
| **Stack** | Variables locales de tamaño fijo (`i32`, y las "etiquetas" `ptr/len/cap`) | Al terminar la función (se borra el frame) |
| **Heap** | Datos de tamaño dinámico (bytes de `String`, `Vec`, `Box`) | Cuando el dueño sale de scope (Rust llama a `drop`) |
| **Solo lectura** | Literales (`"hola"`), constantes | Al terminar el programa (`'static`) |
| **Código** | Instrucciones compiladas | Al terminar el programa |

- `t` (puntero) vive en el stack; `"hola"` (bytes) **no**: vive en solo lectura, por eso sobrevive a la función:

```rust
fn saludo() -> &'static str {
    let t = "hola";
    t // ok: t muere, "hola" sigue viviendo
}
```

- `parte` apunta a bytes que son de `s`. El compilador no deja usar `parte` si `s` ya fue liberado → **borrowing** (ver sección 4).
- **vs Java:** mismo esquema (referencia en stack, objeto en heap), pero en Java libera el GC; en Rust libera el dueño al salir de scope, verificado en compilación. Sin GC.

---

## 4. Pasar variables: move, `&` y `&mut`

| Escribes | Qué pasa | ¿Sigues pudiendo usar `guess`? | Analogía |
|---|---|---|---|
| `guess` | Se la **entregas** (*move*): la función pasa a ser dueña | No | Regalar el cuaderno |
| `&guess` | Se la **prestas para mirar** (referencia inmutable) | Sí | Mostrar el cuaderno |
| `&mut guess` | Se la **prestas para modificar** (referencia mutable) | Sí, cuando la función termina | Pasar el cuaderno con lápiz |

Las referencias, igual que las variables, son **inmutables por defecto**.

### `&mut`: se necesitan dos `mut`

```rust
let mut guess = String::new();         // 1. la variable se puede modificar
io::stdin().read_line(&mut guess);     // 2. y doy permiso a read_line para modificarla
```

- Sin el primero: no puedes prestar con permiso de escritura algo que es inmutable.
- Sin el segundo: la variable es modificable, pero la prestaste solo para leer.
- El `&mut` en la llamada avisa que la función **va a cambiar tu variable** (en TS/Python eso no se ve en la llamada).

### Move: pasar sin `&`

```rust
io::stdin().read_line(guess); // error: expected `&mut String`, found `String`
```

Con una función que sí recibe el valor:

```rust
fn consumir(s: String) {
    println!("{s}");
} // s sale de scope → Rust libera sus bytes del heap

let guess = String::from("hola");
consumir(guess);      // guess se MUEVE a la función
println!("{guess}");  // error: borrow of moved value: `guess`
```

Después del move, `guess` queda inválida. Así nunca hay dos dueños de los mismos bytes del heap (y nunca se liberan dos veces).

### Excepción: tipos `Copy`

```rust
let n = 5;
usar(n);
println!("{n}"); // ok: se pasó una copia
```

- `i32`, `f64`, `bool`, `char` (y tuplas de ellos) viven enteros en el stack y se **copian** al pasarlos.
- `String`, `Vec`, etc. tienen datos en el heap: se **mueven**. Para duplicar, explícito: `guess.clone()`.

### Regla de préstamos (cap. 4)

En un mismo momento puedes tener **muchos `&`** *o* **un solo `&mut`**, nunca ambos. Así nadie lee un dato mientras otro lo está cambiando.

---

## 5. Macros (`!`)

- `println!`, `vec!`, `format!`, `panic!` son **macros**, no funciones: se expanden a código Rust al compilar.
- Existen porque Rust no tiene funciones con argumentos variables, ni sobrecarga, ni defaults.
- Ventaja: `println!("{} {}", x)` falla **al compilar** (falta un argumento), no en runtime.
- Sin `!`: macros procedurales como `#[derive(Debug, Clone)]`, que generan implementaciones al compilar.

---

## 6. Repaso de sistemas operativos

- **Kernel:** corre en modo privilegiado, el único que toca hardware.
- **Espacio de usuario:** donde corren los programas; piden cosas al kernel con **syscalls** (`read`, `write`, `mmap`, `brk`, `fork`, `exec`...).
- **Proceso:** programa en ejecución = PID + espacio de direcciones virtual + threads (un stack cada uno, heap compartido) + file descriptors (0 stdin, 1 stdout, 2 stderr) + estado de CPU.
- **Memoria virtual:** cada proceso ve sus propias direcciones; la MMU las traduce a RAM física con la tabla de páginas. Acceso inválido o escribir en solo lectura → *segmentation fault*.
- **Scheduler:** reparte la CPU. Cambiar de proceso = *context switch*.

```
nuevo → listo ⇄ corriendo → terminado
            ↖      ↓
            bloqueado (esperando I/O, p. ej. read_line)
```

- **Crear procesos (Unix):** `fork()` clona → `exec()` carga otro programa → `wait()` el padre espera. En Rust: `std::process::Command`.

**Rust ↔ SO:**

| En Rust | Lo que pasa abajo |
|---|---|
| `read_line(&mut s)` | syscall `read` sobre fd 0; el proceso queda *bloqueado* hasta que escribes |
| `println!(...)` | syscall `write` sobre fd 1 |
| `String` crece | el allocator pide memoria con `brk` / `mmap` |
| `"hola"` | ya estaba en `.rodata` del ejecutable, mapeado al iniciar |

---

## 7. Comandos para verlo en vivo (Linux)

Usando el juego de adivinar del libro (`guessing_game`) mientras espera input:

```bash
cargo build
./target/debug/guessing_game          # déjalo esperando input

# En otra terminal:
pgrep guessing_game                   # obtener el PID
ps -o pid,stat,cmd -p $(pgrep guessing_game)   # STAT "S" = durmiendo/bloqueado
cat /proc/$(pgrep guessing_game)/maps # mapa de memoria: [stack], [heap], binario
pmap $(pgrep guessing_game)           # lo mismo, más legible
ls -l /proc/$(pgrep guessing_game)/fd # file descriptors abiertos (0, 1, 2)
```

Ver las syscalls que hace el programa:

```bash
strace ./target/debug/guessing_game
strace -e trace=read,write,brk,mmap ./target/debug/guessing_game   # filtrar
strace -c ./target/debug/guessing_game                              # resumen/conteo
```

Ver los literales dentro del binario:

```bash
strings target/debug/guessing_game | grep "Guess the number"
readelf -S target/debug/guessing_game | grep -E "rodata|text"   # secciones
objdump -s -j .rodata target/debug/guessing_game | less          # contenido de .rodata
```

Otros útiles:

| Comando | Para qué |
|---|---|
| `ps aux` / `htop` | Procesos, estados, CPU y memoria |
| `top -p <pid>` | Seguir un proceso |
| `ulimit -s` | Tamaño máximo del stack (KB) |
| `kill -l` / `kill -SIGTERM <pid>` | Señales y terminar procesos |
| `free -h` | RAM total, usada y libre |

> En macOS no hay `/proc` ni `strace`: usar `vmmap <pid>`, `sudo dtruss ./programa` y `otool -s __TEXT __cstring <binario>`.
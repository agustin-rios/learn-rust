// se necesita que todo este para funcionar
use std::io;

fn main() {
    println!("Guess the number!");

    println!("Please input your guess.");

    let mut guess = String::new();
    // es un texto dueño de su memoria, guardado en el heap, que puede crecer: puedes agregarle caracteres, modificarlo, etc
    // ""; tipo: &str; es una referencia de solo lectura a un texto que ya existe en otro lugar

    io::stdin()
    // read_line necesita un &mut String
        .read_line(&mut guess) // apunta a espacio a almacenar en guess
        .expect("Failed to read line"); // https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html#handling-potential-failure-with-result

    println!("You guessed: {guess}");
}

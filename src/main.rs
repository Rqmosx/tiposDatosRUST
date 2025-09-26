fn main() {
    //tipos de datos
    let entero: i32 = 42; // Entero de 32 bits
    let flotante: f64 = 3.14; // Flotante de
    let booleano: bool = true; // Booleano
    let caracter: char = 'R'; // Carácter Unicode
    let cadena: &str = "Hola Rust!"; // Cadena de texto
    let tupla: (i32, f64, char) = (entero, flotante, caracter); // Tupla
    let arreglo: [i32; 3] = [1, 2, 3]; // Arreglo de enteros

    //imprimir los valores
    println!("Entero: {}", entero);
    println!("Flotante: {}", flotante);
    println!("Booleano: {}", booleano);
    println!("Carácter: {}", caracter);
    println!("Cadena: {}", cadena);
    println!("Tupla: {:?}", tupla); 
    println!("Arreglo: {:?}", arreglo);
}

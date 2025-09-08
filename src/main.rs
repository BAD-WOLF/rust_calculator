mod utils;

use std::io::Write;
use utils::console::Console;

fn main() {
    let title: &str = "calculator 1.0 rust";
    let console: Console = Console::new(title);

    console.title();
    std::io::stdout().flush().unwrap();

    let numbers: Vec<i32> = console.read_numbers("give two numbers (e.g: 1,2) >> ");

    if numbers.len() >= 2 {
        let num1 = numbers[0];
        let num2 = numbers[1];

        let sum = num1 + num2;
        let sub = num1 - num2;
        let div = if num2 != 0 { num1 / num2 } else { 0 };
        let multi = num1 * num2;

        println!("First number: {}", num1);
        println!("Second number: {}", num2);
        println!("Sum: {}", sum);
        println!("Subtraction: {}", sub);
        println!("Division: {}", div);
        println!("Multiplication: {}", multi);
    } else {
        println!("Error: you must give at least two numbers!");
    }
}

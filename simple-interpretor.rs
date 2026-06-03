use std::io::{self, Write};

fn main() {
    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let parts: Vec<&str> = input.trim().split_whitespace().collect();
        if parts.len() != 3 {
            println!("Format: a + b");
            continue;
        }

        let a: i64 = parts[0].parse().unwrap();
        let op = parts[1];
        let b: i64 = parts[2].parse().unwrap();

        let result = match op {
            "+" => a + b,
            "-" => a - b,
            "*" => a * b,
            "/" => a / b,
            _ => {
                println!("Unknown operator");
                continue;
            }
        };

        println!("{}", result);
    }
}

use std::io::{self, Write};

fn main() {
    let client = reqwest::blocking::Client::new();
    let server_url = "http://localhost:3000/run";

    loop {
        // Prompt
        print!("> ");
        io::stdout().flush().unwrap();

        // Read input
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            eprintln!("Failed to read input");
            continue;
        }

        // Optional: allow exit
        let trimmed = input.trim();
        if trimmed == "exit" || trimmed == "quit" {
            break;
        }

        // Send to server
        let resp = client.post(server_url).body(input.clone()).send();

        match resp {
            Ok(r) => {
                match r.text() {
                    Ok(text) => println!("{text}"),
                    Err(e) => eprintln!("Error reading response: {e}"),
                }
            }
            Err(e) => {
                eprintln!("Request error: {e}");
            }
        }
    }
}

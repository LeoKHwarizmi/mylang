// Bring in all the modules that make up the interpreter.
// Each file (tokens.rs, lexer.rs, etc.) becomes a module here.
mod tokens;
mod lexer;
mod ast;
mod parser;
mod eval;

// Standard library imports for reading input and flushing output.
use std::io::{self, Write};

// Import the functions and types we need from our modules.
use lexer::lex;        // The lexer function that turns text into tokens.
use parser::Parser;    // The parser that builds an AST from tokens.
use eval::eval;        // The evaluator that computes the result of the AST.

fn main() {
    // Start a REPL (Read–Eval–Print Loop).
    loop {
        // Print a prompt like "> " without a newline.
        print!("> ");
        io::stdout().flush().unwrap(); // Make sure the prompt appears immediately.

        // Read a full line of user input.
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        // 1. Lexing: convert the raw input string into a list of tokens.
        let tokens = lex(&input);

        // 2. Parsing: turn the tokens into an AST (Expr).
        let mut parser = Parser::new(tokens);
        let expr = parser.parse_expr();

        // 3. Evaluation: compute the numeric result of the AST.
        let result = eval(&expr);

        // 4. Print the result back to the user.
        println!("{}", result);
    }
}

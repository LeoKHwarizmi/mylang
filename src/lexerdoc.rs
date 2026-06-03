// Import the Token enum so we can return Token::Int, Token::Plus, etc.
use crate::tokens::Token;

// The lexer takes a raw input string and converts it into a vector of tokens.
pub fn lex(input: &str) -> Vec<Token> {
    // This will store all tokens we produce.
    let mut tokens = Vec::new();

    // Convert the input into a vector of chars so we can index into it.
    let chars: Vec<char> = input.chars().collect();

    // Current position in the character list.
    let mut i = 0;

    // Loop through all characters until we reach the end.
    while i < chars.len() {
        match chars[i] {
            // If the character is a digit, we parse a full number.
            c if c.is_ascii_digit() => {
                let start = i;

                // Keep advancing while the characters are digits.
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }

                // Convert the substring into an i64 number.
                let num: i64 = input[start..i].parse().unwrap();

                // Push an integer token.
                tokens.push(Token::Int(num));

                // Continue without incrementing i again (we already moved it).
                continue;
            }

            // Single-character tokens for operators and parentheses.
            '+' => tokens.push(Token::Plus),
            '-' => tokens.push(Token::Minus),
            '*' => tokens.push(Token::Star),
            '/' => tokens.push(Token::Slash),
            '(' => tokens.push(Token::LParen),
            ')' => tokens.push(Token::RParen),

            // Ignore whitespace characters.
            ' ' | '\t' | '\n' => {}

            // Anything else is invalid for this tiny language.
            _ => panic!("Unknown character"),
        }

        // Move to the next character.
        i += 1;
    }

    // Add an EOF token so the parser knows when input ends.
    tokens.push(Token::EOF);

    // Return the full list of tokens.
    tokens
}

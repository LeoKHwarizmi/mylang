// We need Token to know what kind of pieces (Plus, Int, etc.) we're parsing.
use crate::tokens::Token;
// We build Expr values (the AST) as the result of parsing.
use crate::ast::Expr;

// The Parser holds the list of tokens and where we are in that list.
pub struct Parser {
    // All tokens produced by the lexer.
    tokens: Vec<Token>,
    // Current position (index) into the tokens vector.
    pos: usize,
}

impl Parser {
    // Create a new parser starting at position 0.
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    // Look at the current token without consuming it.
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    // Take (consume) the current token and move to the next one.
    fn bump(&mut self) -> Token {
        let t = self.tokens[self.pos].clone();
        self.pos += 1;
        t
    }

    // Entry point: parse a full expression.
    // Right now, an "expression" is defined as a "term".
    pub fn parse_expr(&mut self) -> Expr {
        self.parse_term()
    }

    // Parse a "term": something with + or - at the top level.
    // Grammar (informally): term = factor (("+" | "-") factor)*
    fn parse_term(&mut self) -> Expr {
        // Start by parsing the left-hand side as a factor.
        let mut node = self.parse_factor();

        // Then, as long as we see + or -, keep building Binary nodes.
        loop {
            match self.peek() {
                // If the next token is + or -, we consume it and parse the right side.
                Token::Plus | Token::Minus => {
                    let op = self.bump();
                    let right = self.parse_factor();
                    // Build a Binary expression: (node op right)
                    node = Expr::Binary {
                        left: Box::new(node),
                        op,
                        right: Box::new(right),
                    };
                }
                // Anything else: stop parsing this term.
                _ => break,
            }
        }

        // Return the full term expression.
        node
    }

    // Parse a "factor": something with * or / at the top level.
    // Grammar (informally): factor = primary (("*" | "/") primary)*
    fn parse_factor(&mut self) -> Expr {
        // Start by parsing the left-hand side as a primary.
        let mut node = self.parse_primary();

        // Then, as long as we see * or /, keep building Binary nodes.
        loop {
            match self.peek() {
                // If the next token is * or /, consume it and parse the right side.
                Token::Star | Token::Slash => {
                    let op = self.bump();
                    let right = self.parse_primary();
                    // Build a Binary expression: (node op right)
                    node = Expr::Binary {
                        left: Box::new(node),
                        op,
                        right: Box::new(right),
                    };
                }
                // Anything else: stop parsing this factor.
                _ => break,
            }
        }

        // Return the full factor expression.
        node
    }

    // Parse a "primary": the most basic pieces (numbers and parenthesized expressions).
    // Grammar (informally): primary = INT | "(" expr ")"
    fn parse_primary(&mut self) -> Expr {
        match self.bump() {
            // If we see an integer token, turn it into an Expr::Int.
            Token::Int(n) => Expr::Int(n),

            // If we see a left parenthesis, parse a full expression inside it.
            Token::LParen => {
                let expr = self.parse_expr();
                // After the inner expression, we expect a right parenthesis.
                match self.bump() {
                    Token::RParen => expr,
                    _ => panic!("Expected )"),
                }
            }

            // Anything else here is invalid in this grammar.
            _ => panic!("Unexpected token"),
        }
    }
}

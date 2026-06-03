use crate::tokens::Token;
use crate::ast::Expr;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn bump(&mut self) -> Token {
        let t = self.tokens[self.pos].clone();
        self.pos += 1;
        t
    }

    pub fn parse_expr(&mut self) -> Expr {
        self.parse_term()
    }

    fn parse_term(&mut self) -> Expr {
        let mut node = self.parse_factor();

        loop {
            match self.peek() {
                Token::Plus | Token::Minus => {
                    let op = self.bump();
                    let right = self.parse_factor();
                    node = Expr::Binary {
                        left: Box::new(node),
                        op,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        node
    }

    fn parse_factor(&mut self) -> Expr {
        let mut node = self.parse_primary();

        loop {
            match self.peek() {
                Token::Star | Token::Slash => {
                    let op = self.bump();
                    let right = self.parse_primary();
                    node = Expr::Binary {
                        left: Box::new(node),
                        op,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        node
    }

    fn parse_primary(&mut self) -> Expr {
        match self.bump() {
            Token::Int(n) => Expr::Int(n),
            Token::LParen => {
                let expr = self.parse_expr();
                match self.bump() {
                    Token::RParen => expr,
                    _ => panic!("Expected )"),
                }
            }
            _ => panic!("Unexpected token"),
        }
    }
}

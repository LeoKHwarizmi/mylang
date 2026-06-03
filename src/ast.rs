use crate::tokens::Token;

#[derive(Debug)]
pub enum Expr {
    Int(i64),
    Binary {
        left: Box<Expr>,
        op: Token,
        right: Box<Expr>,
    },
}

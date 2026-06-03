use crate::ast::Expr;
use crate::tokens::Token;

pub fn eval(expr: &Expr) -> i64 {
    match expr {
        Expr::Int(n) => *n,
        Expr::Binary { left, op, right } => {
            let l = eval(left);
            let r = eval(right);
            match op {
                Token::Plus => l + r,
                Token::Minus => l - r,
                Token::Star => l * r,
                Token::Slash => l / r,
                _ => unreachable!(),
            }
        }
    }
}

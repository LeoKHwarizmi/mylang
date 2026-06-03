// We import Expr so we can match on the AST nodes (Int, Binary, etc.).
use crate::ast::Expr;

// We import Token because Binary expressions store an operator token.
use crate::tokens::Token;

// Evaluate an expression AST and return its numeric result.
pub fn eval(expr: &Expr) -> i64 {
    match expr {
        // If the expression is just an integer literal, return its value.
        Expr::Int(n) => *n,

        // If the expression is a binary operation (left OP right):
        Expr::Binary { left, op, right } => {
            // Recursively evaluate the left-hand side.
            let l = eval(left);

            // Recursively evaluate the right-hand side.
            let r = eval(right);

            // Apply the operator to the evaluated left and right values.
            match op {
                Token::Plus  => l + r,
                Token::Minus => l - r,
                Token::Star  => l * r,
                Token::Slash => l / r,

                // This should never happen because the parser only creates
                // Binary nodes with valid operator tokens.
                _ => unreachable!(),
            }
        }
    }
}

// We import Token because the Binary expression stores an operator token
// (like +, -, *, /) inside the AST.
use crate::tokens::Token;

// Allow this enum to be printed with {:?} for debugging.
#[derive(Debug)]
pub enum Expr {
    // A literal integer value, such as 1, 42, or 999.
    Int(i64),

    // A binary operation: left OP right
    // Example: 1 + 2, (3 * 4), etc.
    Binary {
        // The left-hand side expression.
        left: Box<Expr>,

        // The operator token (+, -, *, /).
        op: Token,

        // The right-hand side expression.
        right: Box<Expr>,
    },
}

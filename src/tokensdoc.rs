// Allow this enum to be printed with {:?}, cloned, and compared for equality.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // An integer literal, like 1, 42, 999. Stores the number inside.
    Int(i64),

    // The '+' operator.
    Plus,

    // The '-' operator.
    Minus,

    // The '*' operator.
    Star,

    // The '/' operator.
    Slash,

    // '(' — used to group expressions.
    LParen,

    // ')' — closes a grouped expression.
    RParen,

    // End-of-file marker. Used by the parser to know when input is finished.
    EOF,
}

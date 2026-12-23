#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    IntLit(i64), FloatLit(f64), StringLit(String), Ident(String),
    Import, PyImport, As, Extern, Inline, Volatile,
    If, Else, While, For, Return, Break, Continue, True, False, Null,
    Struct, Class, Extends, Public, Private,
    U8, I32, I64, F32, F64, Bool, Void,
    Plus, Minus, Star, Slash, Percent,
    Eq, EqEq, Bang, BangEq,
    Lt, LtEq, Gt, GtEq,
    AmpAmp, PipePipe, Amp, Pipe, Tilde, Arrow,
    LParen, RParen, LBrace, RBrace, LBracket, RBracket,
    Colon, Semicolon, Comma, Dot,
    Eof,
}
#[derive(Debug, Clone)]
pub struct Token { pub kind: TokenKind, pub lexeme: String, pub line: usize, pub col: usize }

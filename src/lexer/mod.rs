use logos::Logos;
pub mod token;
pub use token::{Token, TokenKind};

#[derive(Logos, Debug, PartialEq)]
#[logos(skip r"[ \t\r\n]+")]
#[logos(skip r"//[^\n]*")]
pub enum RawToken {
    #[regex(r"[0-9]+", |lex| lex.slice().parse::<i64>().ok())] IntLit(i64),
    #[regex(r"[0-9]+\.[0-9]+", |lex| lex.slice().parse::<f64>().ok())] FloatLit(f64),
    #[regex(r#""([^"\\]|\\.)*""#, |lex| { let s = lex.slice(); Some(s[1..s.len()-1].to_string()) })] StringLit(String),
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())] Ident(String),
    #[token("import")] Import, #[token("pyimport")] PyImport, #[token("as")] As,
    #[token("extern")] Extern, #[token("inline")] Inline, #[token("volatile")] Volatile,
    #[token("if")] If, #[token("else")] Else, #[token("while")] While, #[token("for")] For,
    #[token("return")] Return, #[token("break")] Break, #[token("continue")] Continue,
    #[token("true")] True, #[token("false")] False, #[token("null")] Null,
    #[token("struct")] Struct, #[token("class")] Class, #[token("extends")] Extends,
    #[token("public")] Public, #[token("private")] Private,
    #[token("u8")] U8, #[token("i32")] I32, #[token("i64")] I64,
    #[token("f32")] F32, #[token("f64")] F64, #[token("bool")] Bool, #[token("void")] Void,
    #[token("+")] Plus, #[token("-")] Minus, #[token("*")] Star, #[token("/")] Slash, #[token("%")] Percent,
    #[token("==")] EqEq, #[token("=")] Eq, #[token("!=")] BangEq, #[token("!")] Bang,
    #[token("<=")] LtEq, #[token("<")] Lt, #[token(">=")] GtEq, #[token(">")] Gt,
    #[token("&&")] AmpAmp, #[token("||")] PipePipe, #[token("&")] Amp, #[token("|")] Pipe,
    #[token("~")] Tilde, #[token("->")] Arrow,
    #[token("(")] LParen, #[token(")")] RParen, #[token("{")] LBrace, #[token("}")] RBrace,
    #[token("[")] LBracket, #[token("]")] RBracket,
    #[token(":")] Colon, #[token(";")] Semicolon, #[token(",")] Comma, #[token(".")] Dot,
}

#[derive(Debug)]
pub struct LexError { pub message: String, pub line: usize, pub col: usize }

fn locate(src: &str, pos: usize) -> (usize, usize) {
    let line = src[..pos].matches('\n').count() + 1;
    let col = pos - src[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0) + 1;
    (line, col)
}

pub fn tokenize(src: &str) -> Result<Vec<Token>, LexError> {
    let mut lex = RawToken::lexer(src);
    let mut out = Vec::new();
    while let Some(res) = lex.next() {
        let span = lex.span();
        let (line, col) = locate(src, span.start);
        let lexeme = lex.slice().to_string();
        let kind = match res {
            Ok(raw) => match raw {
                RawToken::Ident(s) => TokenKind::Ident(s),
                RawToken::IntLit(n) => TokenKind::IntLit(n),
                RawToken::FloatLit(n) => TokenKind::FloatLit(n),
                RawToken::StringLit(s) => TokenKind::StringLit(s),
                RawToken::Import => TokenKind::Import, RawToken::PyImport => TokenKind::PyImport,
                RawToken::As => TokenKind::As, RawToken::Extern => TokenKind::Extern,
                RawToken::Inline => TokenKind::Inline, RawToken::Volatile => TokenKind::Volatile,
                RawToken::If => TokenKind::If, RawToken::Else => TokenKind::Else,
                RawToken::While => TokenKind::While, RawToken::For => TokenKind::For,
                RawToken::Return => TokenKind::Return, RawToken::Break => TokenKind::Break,
                RawToken::Continue => TokenKind::Continue, RawToken::True => TokenKind::True,
                RawToken::False => TokenKind::False, RawToken::Null => TokenKind::Null,
                RawToken::Struct => TokenKind::Struct, RawToken::Class => TokenKind::Class,
                RawToken::Extends => TokenKind::Extends, RawToken::Public => TokenKind::Public,
                RawToken::Private => TokenKind::Private,
                RawToken::U8 => TokenKind::U8, RawToken::I32 => TokenKind::I32,
                RawToken::I64 => TokenKind::I64, RawToken::F32 => TokenKind::F32,
                RawToken::F64 => TokenKind::F64, RawToken::Bool => TokenKind::Bool,
                RawToken::Void => TokenKind::Void, RawToken::Plus => TokenKind::Plus,
                RawToken::Minus => TokenKind::Minus, RawToken::Star => TokenKind::Star,
                RawToken::Slash => TokenKind::Slash, RawToken::Percent => TokenKind::Percent,
                RawToken::EqEq => TokenKind::EqEq, RawToken::Eq => TokenKind::Eq,
                RawToken::BangEq => TokenKind::BangEq, RawToken::Bang => TokenKind::Bang,
                RawToken::LtEq => TokenKind::LtEq, RawToken::Lt => TokenKind::Lt,
                RawToken::GtEq => TokenKind::GtEq, RawToken::Gt => TokenKind::Gt,
                RawToken::AmpAmp => TokenKind::AmpAmp, RawToken::PipePipe => TokenKind::PipePipe,
                RawToken::Amp => TokenKind::Amp, RawToken::Pipe => TokenKind::Pipe,
                RawToken::Tilde => TokenKind::Tilde, RawToken::Arrow => TokenKind::Arrow,
                RawToken::LParen => TokenKind::LParen, RawToken::RParen => TokenKind::RParen,
                RawToken::LBrace => TokenKind::LBrace, RawToken::RBrace => TokenKind::RBrace,
                RawToken::LBracket => TokenKind::LBracket, RawToken::RBracket => TokenKind::RBracket,
                RawToken::Colon => TokenKind::Colon, RawToken::Semicolon => TokenKind::Semicolon,
                RawToken::Comma => TokenKind::Comma, RawToken::Dot => TokenKind::Dot,
            },
            Err(_) => return Err(LexError { message: format!("Unexpected character: {:?}", lexeme), line, col }),
        };
        out.push(Token { kind, lexeme, line, col });
    }
    out.push(Token { kind: TokenKind::Eof, lexeme: String::new(), line: 0, col: 0 });
    Ok(out)
}

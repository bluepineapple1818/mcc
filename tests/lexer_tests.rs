use multicompiler::lexer::{tokenize, TokenKind};

fn kinds(src: &str) -> Vec<TokenKind> {
    tokenize(src).unwrap().into_iter().map(|t| t.kind).collect()
}

#[test] fn test_scalars() {
    let k = kinds("u8 i32 i64 f32 f64 bool void");
    assert_eq!(k[0], TokenKind::U8);
    assert_eq!(k[6], TokenKind::Void);
}
#[test] fn test_import() {
    let k = kinds("import std.math3d;");
    assert_eq!(k[0], TokenKind::Import);
    assert_eq!(k[3], TokenKind::Ident("math3d".into()));
}
#[test] fn test_pyimport() {
    let k = kinds("pyimport numpy as np;");
    assert_eq!(k[0], TokenKind::PyImport);
    assert_eq!(k[2], TokenKind::As);
}
#[test] fn test_string_lit() {
    let k = kinds("\"Loaded\\n\";");
    assert_eq!(k[0], TokenKind::StringLit("Loaded\\n".into()));
}
#[test] fn test_empty_call() {
    let k = kinds("DoSomething;");
    assert_eq!(k[0], TokenKind::Ident("DoSomething".into()));
}
#[test] fn test_operators() {
    let k = kinds("+ - * / % == != < <= > >= && || & | ~ ->");
    assert_eq!(k[16], TokenKind::Arrow);
}
#[test] fn test_comments() {
    let k = kinds("// hi\n i32");
    assert_eq!(k[0], TokenKind::I32);
}
#[test] fn test_eof() {
    assert_eq!(kinds("")[0], TokenKind::Eof);
}
#[test] fn test_error() {
    assert!(tokenize("@").is_err());
}

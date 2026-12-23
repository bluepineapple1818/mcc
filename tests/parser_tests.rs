use multicompiler::{lexer::tokenize, parser::parse, parser::ast::*};

#[test]
fn parse_hello_world() {
    let src = r#"
        extern "C" fn main() -> i32 {
            "Hello\n";
            return 0;
        }
    "#;
    let toks = tokenize(src).unwrap();
    let prog = parse(toks).unwrap();
    assert_eq!(prog.decls.len(), 1);
    if let Decl::Function { name, .. } = &prog.decls[0] {
        assert_eq!(name, "main");
    } else { panic!("expected function"); }
}

#[test]
fn parse_import() {
    let src = "import std.math3d;";
    let prog = parse(tokenize(src).unwrap()).unwrap();
    if let Decl::Import { path, is_py, .. } = &prog.decls[0] {
        assert_eq!(path, &vec!["std".to_string(), "math3d".to_string()]);
        assert!(!is_py);
    } else { panic!(); }
}

#[test]
fn parse_pyimport() {
    let src = "pyimport numpy as np;";
    let prog = parse(tokenize(src).unwrap()).unwrap();
    if let Decl::Import { is_py, alias, .. } = &prog.decls[0] {
        assert!(*is_py);
        assert_eq!(alias.as_deref(), Some("np"));
    } else { panic!(); }
}

#[test]
fn parse_if_else() {
    let src = "fn f() { if (1 < 2) { return 1; } else { return 2; } }";
    let prog = parse(tokenize(src).unwrap()).unwrap();
    assert_eq!(prog.decls.len(), 1);
}

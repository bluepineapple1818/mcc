use crate::parser::ast::*;
use std::collections::HashSet;

pub struct Sema { pub imported_math3d: bool, pub imported_py: HashSet<String>, pub known_types: HashSet<String> }

#[derive(Debug)]
pub struct SemaError { pub message: String }

pub fn analyze(program: &Program) -> Result<(), SemaError> {
    let mut s = Sema { imported_math3d: false, imported_py: HashSet::new(), known_types: HashSet::new() };
    for d in &program.decls {
        match d {
            Decl::Import { path, is_py, .. } => {
                if *is_py { s.imported_py.insert(path.join(".")); }
                else if path == &vec!["std".to_string(), "math3d".to_string()] { s.imported_math3d = true; }
            }
            Decl::Struct { name, .. } | Decl::Class { name, .. } => { s.known_types.insert(name.clone()); }
            _ => {}
        }
    }
    for d in &program.decls {
        if let Decl::Function { body: Some(b), .. } = d {
            check_block(b, &s)?;
        }
    }
    Ok(())
}

fn check_block(b: &Block, s: &Sema) -> Result<(), SemaError> {
    for st in &b.stmts { check_stmt(st, s)?; }
    Ok(())
}
fn check_stmt(st: &Stmt, s: &Sema) -> Result<(), SemaError> {
    match st {
        Stmt::VarDecl { ty, init, .. } => {
            check_type(ty, s)?;
            if let Some(e) = init { check_expr(e, s)?; }
        }
        Stmt::Expr(e) => check_expr(e, s)?,
        Stmt::If { cond, then, else_ } => {
            check_expr(cond, s)?;
            check_stmt(then, s)?;
            if let Some(e) = else_ { check_stmt(e, s)?; }
        }
        Stmt::While { cond, body } => { check_expr(cond, s)?; check_stmt(body, s)?; }
        Stmt::For { init, cond, step, body } => {
            if let Some(i) = init { check_stmt(i, s)?; }
            check_expr(cond, s)?;
            if let Some(x) = step { check_expr(x, s)?; }
            check_stmt(body, s)?;
        }
        Stmt::Return(Some(e)) => check_expr(e, s)?,
        Stmt::Block(b) => check_block(b, s)?,
        _ => {}
    }
    Ok(())
}
fn check_type(ty: &Type, s: &Sema) -> Result<(), SemaError> {
    if let Type::Named(n) = ty {
        if matches!(n.as_str(), "vec2"|"vec3"|"vec4"|"mat3"|"mat4"|"quat") {
            if !s.imported_math3d {
                return Err(SemaError { message: format!("Type '{}' requires 'import std.math3d;'", n) });
            }
        }
    }
    Ok(())
}
fn check_expr(e: &Expr, s: &Sema) -> Result<(), SemaError> {
    match e {
        Expr::Ident(n) => {
            if matches!(n.as_str(), "vec2"|"vec3"|"vec4"|"mat3"|"mat4"|"quat") && !s.imported_math3d {
                return Err(SemaError { message: format!("'{}' requires 'import std.math3d;'", n) });
            }
        }
        Expr::Call { callee, args } => {
            if let Expr::Ident(n) = &**callee {
                if matches!(n.as_str(), "vec2"|"vec3"|"vec4"|"mat3"|"mat4"|"quat") && !s.imported_math3d {
                    return Err(SemaError { message: format!("'{}' requires 'import std.math3d;'", n) });
                }
            }
            check_expr(callee, s)?;
            for a in args { check_expr(a, s)?; }
        }
        Expr::Binary { lhs, rhs, .. } => { check_expr(lhs, s)?; check_expr(rhs, s)?; }
        Expr::Unary { expr, .. } => check_expr(expr, s)?,
        Expr::Assign { target, value } => { check_expr(target, s)?; check_expr(value, s)?; }
        Expr::Field { target, .. } => check_expr(target, s)?,
        Expr::Index { target, index } => { check_expr(target, s)?; check_expr(index, s)?; }
        _ => {}
    }
    Ok(())
}

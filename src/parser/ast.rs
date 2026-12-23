use crate::lexer::TokenKind;

#[derive(Debug, Clone)]
pub struct Program { pub decls: Vec<Decl> }

#[derive(Debug, Clone)]
pub enum Decl {
    Import { path: Vec<String>, is_py: bool, alias: Option<String> },
    Function { name: String, params: Vec<Param>, ret: Option<Type>, body: Option<Block>, extern_c: bool },
    Global { name: String, ty: Type, init: Option<Expr> },
    Struct { name: String, fields: Vec<(String, Type)> },
    Class { name: String, parent: Option<String>, methods: Vec<Decl> },
}

#[derive(Debug, Clone)]
pub struct Param { pub name: String, pub ty: Type }

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    U8, I32, I64, F32, F64, Bool, Void,
    Ptr(Box<Type>), Named(String),
}

#[derive(Debug, Clone)]
pub struct Block { pub stmts: Vec<Stmt> }

#[derive(Debug, Clone)]
pub enum Stmt {
    VarDecl { name: String, ty: Type, init: Option<Expr> },
    Expr(Expr),
    If { cond: Expr, then: Box<Stmt>, else_: Option<Box<Stmt>> },
    While { cond: Expr, body: Box<Stmt> },
    For { init: Option<Box<Stmt>>, cond: Expr, step: Option<Expr>, body: Box<Stmt> },
    Return(Option<Expr>),
    Break,
    Continue,
    Block(Block),
    Asm(String),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64), Float(f64), Str(String), Bool(bool), Null,
    Ident(String),
    Binary { op: TokenKind, lhs: Box<Expr>, rhs: Box<Expr> },
    Unary { op: TokenKind, expr: Box<Expr> },
    Call { callee: Box<Expr>, args: Vec<Expr> },
    Index { target: Box<Expr>, index: Box<Expr> },
    Field { target: Box<Expr>, name: String },
    Assign { target: Box<Expr>, value: Box<Expr> },
    Cast { ty: Type, expr: Box<Expr> },
}

pub mod ast;
use ast::*;
use crate::lexer::{Token, TokenKind};

pub struct Parser { tokens: Vec<Token>, pos: usize }

#[derive(Debug)]
pub struct ParseError { pub message: String, pub line: usize }

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self { Self { tokens, pos: 0 } }
    fn peek(&self) -> &Token { &self.tokens[self.pos] }
    fn advance(&mut self) -> Token { let t = self.tokens[self.pos].clone(); self.pos += 1; t }
    fn check(&self, k: &TokenKind) -> bool { &self.peek().kind == k }
    fn eat(&mut self, k: &TokenKind) -> bool {
        if self.check(k) { self.advance(); true } else { false }
    }
    fn expect(&mut self, k: &TokenKind) -> Result<Token, ParseError> {
        if self.check(k) { Ok(self.advance()) }
        else { Err(ParseError { message: format!("Expected {:?}, got {:?}", k, self.peek().kind), line: self.peek().line }) }
    }

    pub fn parse_program(&mut self) -> Result<Program, ParseError> {
        let mut decls = Vec::new();
        while !self.check(&TokenKind::Eof) {
            decls.push(self.parse_decl()?);
        }
        Ok(Program { decls })
    }

    fn parse_decl(&mut self) -> Result<Decl, ParseError> {
        if self.eat(&TokenKind::Import) {
            let path = self.parse_module_path()?;
            self.expect(&TokenKind::Semicolon)?;
            return Ok(Decl::Import { path, is_py: false, alias: None });
        }
        if self.eat(&TokenKind::PyImport) {
            let path = self.parse_module_path()?;
            let alias = if self.eat(&TokenKind::As) {
                Some(self.expect_ident()?)
            } else { None };
            self.expect(&TokenKind::Semicolon)?;
            return Ok(Decl::Import { path, is_py: true, alias });
        }
        if self.eat(&TokenKind::Struct) {
            let name = self.expect_ident()?;
            self.expect(&TokenKind::LBrace)?;
            let mut fields = Vec::new();
            while !self.check(&TokenKind::RBrace) {
                let fname = self.expect_ident()?;
                self.expect(&TokenKind::Colon)?;
                let ty = self.parse_type()?;
                self.expect(&TokenKind::Semicolon)?;
                fields.push((fname, ty));
            }
            self.expect(&TokenKind::RBrace)?;
            return Ok(Decl::Struct { name, fields });
        }
        if self.eat(&TokenKind::Class) {
            let name = self.expect_ident()?;
            let parent = if self.eat(&TokenKind::Extends) { Some(self.expect_ident()?) } else { None };
            self.expect(&TokenKind::LBrace)?;
            let mut methods = Vec::new();
            while !self.check(&TokenKind::RBrace) {
                if self.eat(&TokenKind::Public) || self.eat(&TokenKind::Private) {}
                methods.push(self.parse_decl()?);
            }
            self.expect(&TokenKind::RBrace)?;
            return Ok(Decl::Class { name, parent, methods });
        }

        // Function or global
        let extern_c = if self.eat(&TokenKind::Extern) {
            if let TokenKind::StringLit(s) = self.advance().kind {
                s == "C"
            } else { false }
        } else { false };
        let _inline = self.eat(&TokenKind::Inline);
        let _volatile = self.eat(&TokenKind::Volatile);

        // Optional "fn" keyword after any extern/inline/volatile prefix
        if matches!(self.peek().kind, TokenKind::Ident(ref s) if s == "fn") {
            self.advance();
        }

        let name = self.expect_ident()?;
        if self.check(&TokenKind::Colon) {
            self.advance();
            let ty = self.parse_type()?;
            let init = if self.eat(&TokenKind::Eq) { Some(self.parse_expr()?) } else { None };
            self.expect(&TokenKind::Semicolon)?;
            return Ok(Decl::Global { name, ty, init });
        }
        self.expect(&TokenKind::LParen)?;
        let mut params = Vec::new();
        while !self.check(&TokenKind::RParen) {
            let pname = self.expect_ident()?;
            self.expect(&TokenKind::Colon)?;
            let pty = self.parse_type()?;
            params.push(Param { name: pname, ty: pty });
            if !self.eat(&TokenKind::Comma) { break; }
        }
        self.expect(&TokenKind::RParen)?;
        let ret = if self.eat(&TokenKind::Arrow) { Some(self.parse_type()?) } else { None };
        if self.eat(&TokenKind::Semicolon) {
            return Ok(Decl::Function { name, params, ret, body: None, extern_c });
        }
        let body = self.parse_block()?;
        Ok(Decl::Function { name, params, ret, body: Some(body), extern_c })
    }

    fn parse_module_path(&mut self) -> Result<Vec<String>, ParseError> {
        let mut parts = vec![self.expect_ident()?];
        while self.eat(&TokenKind::Dot) {
            parts.push(self.expect_ident()?);
        }
        Ok(parts)
    }

    fn expect_ident(&mut self) -> Result<String, ParseError> {
        match self.advance().kind {
            TokenKind::Ident(s) => Ok(s),
            k => Err(ParseError { message: format!("Expected identifier, got {:?}", k), line: self.peek().line }),
        }
    }

    fn parse_type(&mut self) -> Result<Type, ParseError> {
        let t = match self.advance().kind {
            TokenKind::U8 => Type::U8, TokenKind::I32 => Type::I32,
            TokenKind::I64 => Type::I64, TokenKind::F32 => Type::F32,
            TokenKind::F64 => Type::F64, TokenKind::Bool => Type::Bool,
            TokenKind::Void => Type::Void,
            TokenKind::Star => { let inner = self.parse_type()?; Type::Ptr(Box::new(inner)) }
            TokenKind::Ident(s) => Type::Named(s),
            k => return Err(ParseError { message: format!("Expected type, got {:?}", k), line: self.peek().line }),
        };
        Ok(t)
    }

    fn parse_block(&mut self) -> Result<Block, ParseError> {
        self.expect(&TokenKind::LBrace)?;
        let mut stmts = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            stmts.push(self.parse_stmt()?);
        }
        self.expect(&TokenKind::RBrace)?;
        Ok(Block { stmts })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        if self.check(&TokenKind::LBrace) { return Ok(Stmt::Block(self.parse_block()?)); }
        if self.eat(&TokenKind::If) {
            self.expect(&TokenKind::LParen)?;
            let cond = self.parse_expr()?;
            self.expect(&TokenKind::RParen)?;
            let then = Box::new(self.parse_stmt()?);
            let else_ = if self.eat(&TokenKind::Else) { Some(Box::new(self.parse_stmt()?)) } else { None };
            return Ok(Stmt::If { cond, then, else_ });
        }
        if self.eat(&TokenKind::While) {
            self.expect(&TokenKind::LParen)?;
            let cond = self.parse_expr()?;
            self.expect(&TokenKind::RParen)?;
            let body = Box::new(self.parse_stmt()?);
            return Ok(Stmt::While { cond, body });
        }
        if self.eat(&TokenKind::For) {
            self.expect(&TokenKind::LParen)?;
            let init = if self.check(&TokenKind::Semicolon) { None } else { Some(Box::new(self.parse_stmt()?)) };
            if init.is_none() { self.expect(&TokenKind::Semicolon)?; }
            let cond = self.parse_expr()?;
            self.expect(&TokenKind::Semicolon)?;
            let step = if self.check(&TokenKind::RParen) { None } else { Some(self.parse_expr()?) };
            self.expect(&TokenKind::RParen)?;
            let body = Box::new(self.parse_stmt()?);
            return Ok(Stmt::For { init, cond, step, body });
        }
        if self.eat(&TokenKind::Return) {
            let e = if self.check(&TokenKind::Semicolon) { None } else { Some(self.parse_expr()?) };
            self.expect(&TokenKind::Semicolon)?;
            return Ok(Stmt::Return(e));
        }
        if self.eat(&TokenKind::Break) { self.expect(&TokenKind::Semicolon)?; return Ok(Stmt::Break); }
        if self.eat(&TokenKind::Continue) { self.expect(&TokenKind::Semicolon)?; return Ok(Stmt::Continue); }
        // var decl: IDENT ':' TYPE
        if matches!(self.peek().kind, TokenKind::Ident(_)) && matches!(self.tokens.get(self.pos+1).map(|t|&t.kind), Some(TokenKind::Colon)) {
            let name = self.expect_ident()?;
            self.expect(&TokenKind::Colon)?;
            let ty = self.parse_type()?;
            let init = if self.eat(&TokenKind::Eq) { Some(self.parse_expr()?) } else { None };
            self.expect(&TokenKind::Semicolon)?;
            return Ok(Stmt::VarDecl { name, ty, init });
        }
        let expr = self.parse_expr()?;
        self.expect(&TokenKind::Semicolon)?;
        Ok(Stmt::Expr(expr))
    }

    fn parse_expr(&mut self) -> Result<Expr, ParseError> { self.parse_assignment() }

    fn parse_assignment(&mut self) -> Result<Expr, ParseError> {
        let lhs = self.parse_logical_or()?;
        if self.eat(&TokenKind::Eq) {
            let rhs = self.parse_assignment()?;
            return Ok(Expr::Assign { target: Box::new(lhs), value: Box::new(rhs) });
        }
        Ok(lhs)
    }
    fn parse_logical_or(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_logical_and()?;
        while self.check(&TokenKind::PipePipe) {
            let op = self.advance().kind;
            let rhs = self.parse_logical_and()?;
            lhs = Expr::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs) };
        }
        Ok(lhs)
    }
    fn parse_logical_and(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_equality()?;
        while self.check(&TokenKind::AmpAmp) {
            let op = self.advance().kind;
            let rhs = self.parse_equality()?;
            lhs = Expr::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs) };
        }
        Ok(lhs)
    }
    fn parse_equality(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_comparison()?;
        while self.check(&TokenKind::EqEq) || self.check(&TokenKind::BangEq) {
            let op = self.advance().kind;
            let rhs = self.parse_comparison()?;
            lhs = Expr::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs) };
        }
        Ok(lhs)
    }
    fn parse_comparison(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_additive()?;
        while matches!(self.peek().kind, TokenKind::Lt | TokenKind::LtEq | TokenKind::Gt | TokenKind::GtEq) {
            let op = self.advance().kind;
            let rhs = self.parse_additive()?;
            lhs = Expr::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs) };
        }
        Ok(lhs)
    }
    fn parse_additive(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_multiplicative()?;
        while matches!(self.peek().kind, TokenKind::Plus | TokenKind::Minus) {
            let op = self.advance().kind;
            let rhs = self.parse_multiplicative()?;
            lhs = Expr::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs) };
        }
        Ok(lhs)
    }
    fn parse_multiplicative(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_unary()?;
        while matches!(self.peek().kind, TokenKind::Star | TokenKind::Slash | TokenKind::Percent) {
            let op = self.advance().kind;
            let rhs = self.parse_unary()?;
            lhs = Expr::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs) };
        }
        Ok(lhs)
    }
    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        if matches!(self.peek().kind, TokenKind::Bang | TokenKind::Minus | TokenKind::Tilde | TokenKind::Star | TokenKind::Amp) {
            let op = self.advance().kind;
            let e = self.parse_unary()?;
            return Ok(Expr::Unary { op, expr: Box::new(e) });
        }
        if self.check(&TokenKind::LParen) {
            // could be cast
            let save = self.pos;
            self.advance();
            if let Ok(ty) = self.parse_type() {
                if self.eat(&TokenKind::RParen) {
                    let e = self.parse_unary()?;
                    return Ok(Expr::Cast { ty, expr: Box::new(e) });
                }
            }
            self.pos = save;
        }
        self.parse_postfix()
    }
    fn parse_postfix(&mut self) -> Result<Expr, ParseError> {
        let mut e = self.parse_primary()?;
        loop {
            if self.eat(&TokenKind::LParen) {
                let mut args = Vec::new();
                while !self.check(&TokenKind::RParen) {
                    args.push(self.parse_expr()?);
                    if !self.eat(&TokenKind::Comma) { break; }
                }
                self.expect(&TokenKind::RParen)?;
                e = Expr::Call { callee: Box::new(e), args };
            } else if self.eat(&TokenKind::LBracket) {
                let idx = self.parse_expr()?;
                self.expect(&TokenKind::RBracket)?;
                e = Expr::Index { target: Box::new(e), index: Box::new(idx) };
            } else if self.eat(&TokenKind::Dot) {
                let name = self.expect_ident()?;
                e = Expr::Field { target: Box::new(e), name };
            } else { break; }
        }
        Ok(e)
    }
    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        let t = self.advance();
        match t.kind {
            TokenKind::IntLit(n) => Ok(Expr::Int(n)),
            TokenKind::FloatLit(n) => Ok(Expr::Float(n)),
            TokenKind::StringLit(s) => Ok(Expr::Str(s)),
            TokenKind::True => Ok(Expr::Bool(true)),
            TokenKind::False => Ok(Expr::Bool(false)),
            TokenKind::Null => Ok(Expr::Null),
            TokenKind::Ident(s) => Ok(Expr::Ident(s)),
            TokenKind::LParen => {
                let e = self.parse_expr()?;
                self.expect(&TokenKind::RParen)?;
                Ok(e)
            }
            k => Err(ParseError { message: format!("Unexpected token in expression: {:?}", k), line: t.line }),
        }
    }
}

pub fn parse(tokens: Vec<Token>) -> Result<Program, ParseError> {
    Parser::new(tokens).parse_program()
}

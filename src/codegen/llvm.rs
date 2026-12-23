use crate::parser::ast::*;

pub fn emit(program: &Program) -> String {
    let mut ir = String::new();
    ir.push_str("; MCC LLVM IR output\n");
    ir.push_str("target triple = \"x86_64-unknown-linux-gnu\"\n\n");
    // declare printf
    ir.push_str("declare i32 @printf(i8*, ...)\n\n");
    for d in &program.decls {
        if let Decl::Function { name, body: Some(_), .. } = d {
            if name == "main" {
                ir.push_str("define i32 @main() {\nentry:\n");
                ir.push_str("  ret i32 0\n");
                ir.push_str("}\n\n");
            }
        }
    }
    ir
}

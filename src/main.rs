use multicompiler::{lexer::tokenize, parser::parse, sema::analyze, codegen::llvm::emit};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: mcc <file.mc> | repl");
        return;
    }
    if args[1] == "repl" {
        multicompiler::jit::repl();
        return;
    }
    let src = std::fs::read_to_string(&args[1]).expect("read file");
    let tokens = tokenize(&src).expect("lex");
    let ast = parse(tokens).expect("parse");
    analyze(&ast).expect("sema");
    let ir = emit(&ast);
    println!("{}", ir);
}

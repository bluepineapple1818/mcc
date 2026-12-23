// Stage 5 — JIT + REPL
use std::io::{self, Write};

pub fn repl() {
    println!("MCC REPL (Stage 5) — type 'exit' to quit");
    loop {
        print!("mcc> ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() { break; }
        let line = line.trim();
        if line == "exit" || line == "quit" { break; }
        if line.is_empty() { continue; }
        match crate::lexer::tokenize(line) {
            Ok(t) => println!("{:?}", t.iter().map(|x| &x.kind).collect::<Vec<_>>()),
            Err(e) => println!("Lex error: {:?}", e),
        }
    }
}

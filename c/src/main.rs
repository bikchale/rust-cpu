mod lexer;
mod parser;
mod cpp;

fn main() {
    let preprocessed = cpp::process_file("prgs/cpp-tests/main.c");
    let tokens = lexer::tokenize(&preprocessed).expect("Lexer error");
    let mut parser = parser::Parser::new(tokens);
    let ast = parser.parse_program().expect("Parser error");

    println!("{:#?}", ast);
}


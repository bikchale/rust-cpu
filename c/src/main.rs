mod lexer;
mod parser;
mod codegen;
mod cpp;

fn main() {
    let preprocessed = cpp::process_file("prgs/funcs/main.c");
    let tokens = lexer::tokenize(&preprocessed).expect("Lexer error");
    let mut parser = parser::Parser::new(tokens);
    let ast = parser.parse_program().expect("Parser error");
    let generator = codegen::Codegen::new();
    let assembly = generator.generate(&ast);


    println!("{:#}", assembly);
}


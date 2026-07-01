pub mod parser {
    pub type GreenTree = ConcreteSyntaxTree<ZgegKind>;
    include!(concat!(env!("OUT_DIR"), "/parser.rs"));
}

pub mod ast;
pub mod tokenizer;

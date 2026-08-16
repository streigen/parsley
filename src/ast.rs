use crate::html::HtmlParser;
use crate::lexer::Token;
use crate::parser::Parser;

#[derive(Debug, PartialEq, Clone, Eq)]
pub enum Inline {
    Text(String),
    Bold(Vec<Inline>),
    Italic(Vec<Inline>),
    Strikethrough(Vec<Inline>),
    Code(String),
    Spoiler(Vec<Inline>),
    Link { url: String, content: Vec<Inline> },
}

#[derive(Debug, PartialEq, Clone, Eq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    Heading(u8, Vec<Inline>),
    CodeBlock { language: String, code: String },
    Blockquote(Vec<Block>),
    List(bool, Vec<ListItem>), // bool is ordered?
}

#[derive(Debug, PartialEq, Clone, Eq)]
pub struct ListItem {
    pub indent: usize,
    pub blocks: Vec<Block>,
}

#[derive(Debug, PartialEq, Clone, Eq)]
pub struct Document {
    pub blocks: Vec<Block>,
}

impl Document {
    pub fn from_markdown(text: &str) -> Self {
        let mut lexer = crate::lexer::Lexer::new(text);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    pub fn from_matrix_html(html: &str) -> Self {
        let mut html_parser = HtmlParser::new(html);
        html_parser.parse()
    }
}

use crate::ast::{Block, Document, Inline, ListItem};
use crate::lexer::Token;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DelimiterType {
    StarBold,
    UnderscoreBold,
    StarItalic,
    UnderscoreItalic,
    Strikethrough,
    Spoiler,
    LinkOpen,
}

pub struct Parser<'a> {
    tokens: Vec<Token<'a>>,
    cursor: usize,
}

#[derive(Debug, PartialEq, Clone, Eq)]
enum ParseItem {
    Inline(Inline),
    OpenDelim(DelimiterType, String),
}

impl<'a> Parser<'a> {
    pub fn new(tokens: Vec<Token<'a>>) -> Self {
        Self { tokens, cursor: 0 }
    }

    fn peek(&self) -> Option<&Token<'a>> {
        self.tokens.get(self.cursor)
    }

    fn consume(&mut self) -> Option<Token<'a>> {
        let token = self.tokens.get(self.cursor).cloned();
        if token.is_some() {
            self.cursor += 1;
        }
        token
    }

    pub fn parse(&mut self) -> Document {
        let mut blocks = Vec::new();

        while self.cursor < self.tokens.len() {
            let mut indent = 0;
            while let Some(Token::Whitespace(ws)) = self.peek() {
                indent += ws
                    .chars()
                    .map(|c| if c == '\t' { 4 } else { 1 })
                    .sum::<usize>();
                self.consume();
            }

            if matches!(self.peek(), Some(Token::ParagraphBreak | Token::Newline)) {
                self.consume();
                continue;
            }

            if self.try_parse_code_block(&mut blocks) {
                continue;
            }
            if self.try_parse_blockquote(&mut blocks) {
                continue;
            }
            if self.try_parse_list(&mut blocks, indent) {
                continue;
            }
            self.parse_paragraph_or_heading(&mut blocks);
        }

        Document { blocks }
    }

    fn try_parse_code_block(&mut self, blocks: &mut Vec<Block>) -> bool {
        if let Some(Token::CodeBlock { language, code }) = self.peek() {
            blocks.push(Block::CodeBlock {
                language: language.to_string(),
                code: code.to_string(),
            });
            self.consume();
            true
        } else {
            false
        }
    }

    fn try_parse_blockquote(&mut self, blocks: &mut Vec<Block>) -> bool {
        if let Some(Token::GreaterThan) = self.peek() {
            self.consume();
            if let Some(Token::Whitespace(_)) = self.peek() {
                self.consume();
            }

            let mut quote_tokens = Vec::new();
            while let Some(token) = self.peek() {
                if matches!(token, Token::ParagraphBreak | Token::Newline) {
                    break;
                }
                if let Some(t) = self.consume() {
                    quote_tokens.push(t);
                }
            }

            let mut inner_parser = Parser::new(quote_tokens);
            let inner_doc = inner_parser.parse();

            if let Some(Block::Blockquote(inner_blocks)) = blocks.last_mut() {
                inner_blocks.extend(inner_doc.blocks);
                return true;
            }

            blocks.push(Block::Blockquote(inner_doc.blocks));
            true
        } else {
            false
        }
    }

    fn try_parse_list(&mut self, blocks: &mut Vec<Block>, indent: usize) -> bool {
        if matches!(
            self.peek(),
            Some(Token::Dash) | Some(Token::OrderedListMarker(_))
        ) {
            let is_ordered = matches!(self.peek(), Some(Token::OrderedListMarker(_)));
            self.consume();

            if let Some(Token::Whitespace(_)) = self.peek() {
                self.consume();
            }

            let mut item_tokens = Vec::new();
            while let Some(token) = self.peek() {
                if matches!(token, Token::ParagraphBreak | Token::Newline) {
                    break;
                }
                if let Some(t) = self.consume() {
                    item_tokens.push(t);
                }
            }

            let mut inner_parser = Parser::new(item_tokens);
            let inner_doc = inner_parser.parse();

            let item = ListItem {
                indent,
                blocks: inner_doc.blocks,
            };

            if let Some(Block::List(ordered, items)) = blocks.last_mut() {
                if *ordered == is_ordered {
                    Self::insert_list_item(items, item, is_ordered);
                    return true;
                }
            }

            blocks.push(Block::List(is_ordered, vec![item]));
            true
        } else {
            false
        }
    }

    fn parse_paragraph_or_heading(&mut self, blocks: &mut Vec<Block>) {
        let mut block_tokens = Vec::new();
        while let Some(token) = self.peek() {
            if matches!(token, Token::ParagraphBreak | Token::CodeBlock { .. }) {
                if matches!(token, Token::ParagraphBreak) {
                    self.consume();
                }
                break;
            }
            if let Some(t) = self.consume() {
                block_tokens.push(t);
            }
        }

        if block_tokens.is_empty() {
            return;
        }

        if let Some(Token::Hash) = block_tokens.first() {
            let mut hashes = 0;
            let mut i = 0;

            while i < block_tokens.len() && matches!(block_tokens[i], Token::Hash) {
                hashes += 1;
                i += 1;
            }

            if hashes <= 6
                && i < block_tokens.len()
                && matches!(block_tokens[i], Token::Whitespace(_))
            {
                blocks.push(Block::Heading(
                    hashes as u8,
                    self.parse_inline(&block_tokens[i + 1..]),
                ));
                return;
            }
        }

        blocks.push(Block::Paragraph(self.parse_inline(&block_tokens)));
    }

    fn insert_list_item(items: &mut Vec<ListItem>, new_item: ListItem, is_ordered: bool) {
        if let Some(last_item) = items.last_mut() {
            if new_item.indent > last_item.indent {
                if let Some(Block::List(last_ordered, child_items)) = last_item.blocks.last_mut() {
                    if *last_ordered == is_ordered {
                        Self::insert_list_item(child_items, new_item, is_ordered);
                        return;
                    }
                }
                last_item
                    .blocks
                    .push(Block::List(is_ordered, vec![new_item]));
                return;
            }
        }
        items.push(new_item);
    }

    fn parse_inline(&self, tokens: &[Token<'a>]) -> Vec<Inline> {
        let mut stack: Vec<ParseItem> = Vec::new();

        let mut i = 0;
        while i < tokens.len() {
            let token = &tokens[i];
            match token {
                Token::TripleStar => {
                    let has_bold = stack.iter().any(|item| {
                        matches!(item, ParseItem::OpenDelim(DelimiterType::StarBold, _))
                    });
                    if has_bold {
                        self.handle_delimiter(&mut stack, DelimiterType::StarBold, "**");
                        self.handle_delimiter(&mut stack, DelimiterType::StarItalic, "*");
                    } else {
                        self.handle_delimiter(&mut stack, DelimiterType::StarItalic, "*");
                        self.handle_delimiter(&mut stack, DelimiterType::StarBold, "**");
                    }
                }
                Token::TripleUnderscore => {
                    let has_bold = stack.iter().any(|item| {
                        matches!(item, ParseItem::OpenDelim(DelimiterType::UnderscoreBold, _))
                    });
                    if has_bold {
                        self.handle_delimiter(&mut stack, DelimiterType::UnderscoreBold, "__");
                        self.handle_delimiter(&mut stack, DelimiterType::UnderscoreItalic, "_");
                    } else {
                        self.handle_delimiter(&mut stack, DelimiterType::UnderscoreItalic, "_");
                        self.handle_delimiter(&mut stack, DelimiterType::UnderscoreBold, "__");
                    }
                }
                Token::DoubleStar => {
                    self.handle_delimiter(&mut stack, DelimiterType::StarBold, "**")
                }
                Token::DoubleUnderscore => {
                    self.handle_delimiter(&mut stack, DelimiterType::UnderscoreBold, "__")
                }
                Token::Star => self.handle_delimiter(&mut stack, DelimiterType::StarItalic, "*"),
                Token::Underscore => {
                    self.handle_delimiter(&mut stack, DelimiterType::UnderscoreItalic, "_")
                }
                Token::DoubleTilde => {
                    self.handle_delimiter(&mut stack, DelimiterType::Strikethrough, "~~")
                }
                Token::DoublePipe => {
                    self.handle_delimiter(&mut stack, DelimiterType::Spoiler, "||")
                }

                Token::InlineCode(code) => {
                    stack.push(ParseItem::Inline(Inline::Code(code.to_string())));
                }

                Token::Whitespace(spaces) => {
                    stack.push(ParseItem::Inline(Inline::Text(spaces.to_string())))
                }
                Token::Newline => stack.push(ParseItem::Inline(Inline::Text("\n".to_string()))),
                Token::Hash => stack.push(ParseItem::Inline(Inline::Text("#".to_string()))),
                Token::Dash => stack.push(ParseItem::Inline(Inline::Text("-".to_string()))),
                Token::GreaterThan => stack.push(ParseItem::Inline(Inline::Text(">".to_string()))),
                Token::OrderedListMarker(digits) => {
                    stack.push(ParseItem::Inline(Inline::Text(digits.to_string())))
                }
                Token::LeftSquareBracket => {
                    if stack.iter().any(|item| {
                        matches!(item, ParseItem::OpenDelim(DelimiterType::LinkOpen, _))
                    }) {
                        stack.push(ParseItem::Inline(Inline::Text("[".to_string())));
                    } else {
                        stack.push(ParseItem::OpenDelim(
                            DelimiterType::LinkOpen,
                            "[".to_string(),
                        ));
                    }
                }
                Token::RightSquareBracket => {
                    if let Some(pos) = stack.iter().rposition(|item| {
                        matches!(item, ParseItem::OpenDelim(DelimiterType::LinkOpen, _))
                    }) {
                        if i + 1 < tokens.len() && tokens[i + 1] == Token::LeftBracket {
                            let mut j = i + 2;
                            let mut url = String::new();
                            let mut found_close = false;
                            let mut paren_depth = 0;

                            while j < tokens.len() {
                                if tokens[j] == Token::LeftBracket {
                                    paren_depth += 1;
                                    url.push_str(tokens[j].as_str());
                                } else if tokens[j] == Token::RightBracket {
                                    if paren_depth == 0 {
                                        found_close = true;
                                        break;
                                    } else {
                                        paren_depth -= 1;
                                        url.push_str(tokens[j].as_str());
                                    }
                                } else {
                                    url.push_str(tokens[j].as_str());
                                }
                                j += 1;
                            }

                            if found_close {
                                let mut content = Vec::new();
                                for item in stack.drain((pos + 1)..) {
                                    match item {
                                        ParseItem::Inline(inline) => content.push(inline),
                                        ParseItem::OpenDelim(_, orig_text) => {
                                            content.push(Inline::Text(orig_text))
                                        }
                                    }
                                }
                                stack.pop(); // pop LinkOpen

                                stack.push(ParseItem::Inline(Inline::Link { url, content }));
                                i = j + 1; // skip to after RightBracket
                                continue;
                            }
                        }
                    }
                    stack.push(ParseItem::Inline(Inline::Text("]".to_string())));
                }
                Token::LeftBracket => stack.push(ParseItem::Inline(Inline::Text("(".to_string()))),
                Token::RightBracket => stack.push(ParseItem::Inline(Inline::Text(")".to_string()))),

                Token::Text(text) => stack.push(ParseItem::Inline(Inline::Text(text.to_string()))),
                
                Token::ParagraphBreak | Token::CodeBlock { .. } => {
                    // These are handled by the outer block parser.
                }
            }
            i += 1;
        }

        let mut inlines: Vec<Inline> = Vec::new();
        for item in stack {
            match item {
                ParseItem::Inline(inline) => inlines.push(inline),
                ParseItem::OpenDelim(_, text) => inlines.push(Inline::Text(text)),
            }
        }

        Self::optimize_inlines(inlines)
    }

    fn optimize_inlines(inlines: Vec<Inline>) -> Vec<Inline> {
        Self::optimize_inlines_depth(inlines, 0)
    }

    fn optimize_inlines_depth(inlines: Vec<Inline>, depth: usize) -> Vec<Inline> {
        if depth > 64 {
            return inlines;
        }
        let mut merged: Vec<Inline> = Vec::new();
        for mut inline in inlines {
            match &mut inline {
                Inline::Bold(inner)
                | Inline::Italic(inner)
                | Inline::Strikethrough(inner)
                | Inline::Spoiler(inner) => {
                    *inner = Self::optimize_inlines_depth(std::mem::take(inner), depth + 1);
                }
                Inline::Link { content, .. } => {
                    *content = Self::optimize_inlines_depth(std::mem::take(content), depth + 1);
                }
                _ => {}
            }

            if let Inline::Text(ref t) = inline {
                if t.is_empty() {
                    continue;
                }
                if let Some(Inline::Text(last_t)) = merged.last_mut() {
                    last_t.push_str(t);
                    continue;
                }
            }
            merged.push(inline);
        }
        merged
    }

    fn handle_delimiter(&self, stack: &mut Vec<ParseItem>, ty: DelimiterType, text: &str) {
        if let Some(pos) = stack
            .iter()
            .rposition(|item| matches!(item, ParseItem::OpenDelim(t, _) if *t == ty))
        {
            let mut content = Vec::new();
            for item in stack.drain((pos + 1)..) {
                match item {
                    ParseItem::Inline(inline) => content.push(inline),
                    ParseItem::OpenDelim(_, orig_text) => content.push(Inline::Text(orig_text)),
                }
            }
            stack.pop();

            let node = match ty {
                DelimiterType::StarBold | DelimiterType::UnderscoreBold => Inline::Bold(content),
                DelimiterType::StarItalic | DelimiterType::UnderscoreItalic => {
                    Inline::Italic(content)
                }
                DelimiterType::Strikethrough => Inline::Strikethrough(content),
                DelimiterType::Spoiler => Inline::Spoiler(content),
                DelimiterType::LinkOpen => unreachable!(),
            };
            stack.push(ParseItem::Inline(node));
        } else {
            stack.push(ParseItem::OpenDelim(ty, text.to_string()));
        }
    }
}

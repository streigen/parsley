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

struct Delimiter {
    ty: DelimiterType,
    span_index: usize,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SpanStyle {
    pub bold: bool,
    pub italic: bool,
    pub strikethrough: bool,
    pub spoiler: bool,
    pub code: bool,
    pub link: Option<String>,
}

#[derive(Debug, PartialEq, Clone, Eq)]
pub struct Span {
    pub text: String,
    pub style: SpanStyle,
}

#[derive(Debug, PartialEq, Clone, Eq)]
pub enum Block {
    Paragraph(Vec<Span>),
    Heading(u8, Vec<Span>),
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

pub struct Parser<'a> {
    tokens: Vec<Token<'a>>,
    cursor: usize,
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

    pub fn parse(&mut self)-> Document {
        let mut blocks = Vec::new();

        while self.cursor < self.tokens.len() {
            // Accumulate indentation for lists/blockquotes
            let mut indent = 0;
            while let Some(Token::Whitespace(ws)) = self.peek() {
                indent += ws.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum::<usize>();
                self.consume();
            }

            // Skip dangling newlines or paragraph breaks
            if matches!(self.peek(), Some(Token::ParagraphBreak | Token::Newline)) {
                self.consume();
                continue;
            }

            // --- fully Lexed Blocks ---
            if let Some(Token::CodeBlock { language, code }) = self.peek() {
                blocks.push(Block::CodeBlock {
                    language: language.to_string(),
                    code: code.to_string(),
                });
                self.consume();
                continue;
            }

            // --- Blockquotes ---
            if let Some(Token::GreaterThan) = self.peek() {
                self.consume(); // consume '>'
                if let Some(Token::Whitespace(_)) = self.peek() {
                    self.consume();
                }

                let mut quote_tokens = Vec::new();
                while let Some(token) = self.peek() {
                    if matches!(token, Token::ParagraphBreak | Token::Newline) {
                        break;
                    }
                    quote_tokens.push(self.consume().unwrap().clone());
                }

                let mut inner_parser = Parser::new(quote_tokens);
                let inner_doc = inner_parser.parse();

                if let Some(Block::Blockquote(inner_blocks)) = blocks.last_mut() {
                    inner_blocks.extend(inner_doc.blocks);
                    continue;
                }

                blocks.push(Block::Blockquote(inner_doc.blocks));
                continue;
            }

            // --- Lists ---
            if matches!(self.peek(), Some(Token::Dash) | Some(Token::OrderedListMarker(_))) {
                let is_ordered = matches!(self.peek(), Some(Token::OrderedListMarker(_)));
                self.consume(); // consume marker
                
                if let Some(Token::Whitespace(_)) = self.peek() {
                    self.consume();
                }

                let mut item_tokens = Vec::new();
                while let Some(token) = self.peek() {
                    if matches!(token, Token::ParagraphBreak | Token::Newline) {
                        break;
                    }
                    item_tokens.push(self.consume().unwrap().clone());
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
                        continue;
                    }
                }

                blocks.push(Block::List(is_ordered, vec![item]));
                continue;
            }

            // Get tokens for next block
            let mut block_tokens = Vec::new();
            while let Some(token) = self.peek() {
                if matches!(token, Token::ParagraphBreak | Token::CodeBlock { .. }) {
                    if matches!(token, Token::ParagraphBreak) {
                        self.consume();
                    }
                    break;
                }
                block_tokens.push(self.consume().unwrap());
            }

            if block_tokens.is_empty() {
                continue;
            }

            // Eval block type
            if let Some(Token::Hash) = block_tokens.first() {
                let mut hashes = 0;
                let mut i = 0;

                while i<block_tokens.len() && matches!(block_tokens[i], Token::Hash) {
                    hashes+=1;
                    i+=1;
                }

                // Need to have a space after the hashes
                if hashes<=6 && i<block_tokens.len() && matches!(block_tokens[i], Token::Whitespace(_)) {
                    blocks.push(Block::Heading(hashes as u8, self.parse_inline(&block_tokens[i+1..])));
                    continue;
                }
            }

            blocks.push(Block::Paragraph(self.parse_inline(&block_tokens)));
        }

        Document { blocks }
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
                last_item.blocks.push(Block::List(is_ordered, vec![new_item]));
                return;
            }
        }
        items.push(new_item);
    }

    // Helper to unclutter earlier fn by parsing inline tokens
    fn parse_inline(&self, tokens: &[Token<'a>]) -> Vec<Span> {
        let mut spans: Vec<Span> = Vec::new();
        let mut stack: Vec<Delimiter> = Vec::new();

        let mut i = 0;
        while i < tokens.len() {
            let token = &tokens[i];
            match token {
                Token::TripleStar => {
                    if stack.iter().any(|d| d.ty == DelimiterType::StarBold) {
                        self.handle_delimiter(&mut spans, &mut stack, DelimiterType::StarBold, "**");
                        self.handle_delimiter(&mut spans, &mut stack, DelimiterType::StarItalic, "*");
                    } else {
                        self.handle_delimiter(&mut spans, &mut stack, DelimiterType::StarItalic, "*");
                        self.handle_delimiter(&mut spans, &mut stack, DelimiterType::StarBold, "**");
                    }
                }
                Token::TripleUnderscore => {
                    if stack.iter().any(|d| d.ty == DelimiterType::UnderscoreBold) {
                        self.handle_delimiter(&mut spans, &mut stack, DelimiterType::UnderscoreBold, "__");
                        self.handle_delimiter(&mut spans, &mut stack, DelimiterType::UnderscoreItalic, "_");
                    } else {
                        self.handle_delimiter(&mut spans, &mut stack, DelimiterType::UnderscoreItalic, "_");
                        self.handle_delimiter(&mut spans, &mut stack, DelimiterType::UnderscoreBold, "__");
                    }
                }
                Token::DoubleStar => self.handle_delimiter(&mut spans, &mut stack, DelimiterType::StarBold, "**"),
                Token::DoubleUnderscore => self.handle_delimiter(&mut spans, &mut stack, DelimiterType::UnderscoreBold, "__"),
                Token::Star => self.handle_delimiter(&mut spans, &mut stack, DelimiterType::StarItalic, "*"),
                Token::Underscore => self.handle_delimiter(&mut spans, &mut stack, DelimiterType::UnderscoreItalic, "_"),
                Token::DoubleTilde => self.handle_delimiter(&mut spans, &mut stack, DelimiterType::Strikethrough, "~~"),
                Token::DoublePipe => self.handle_delimiter(&mut spans, &mut stack, DelimiterType::Spoiler, "||"),
                
                Token::InlineCode(code)=> {
                    let mut style = SpanStyle::default();
                    style.code = true;
                    spans.push(Span { text: code.to_string(), style });
                }

                Token::Whitespace(spaces) => spans.push(Span { text: spaces.to_string(), style: SpanStyle::default() }),
                Token::Newline => spans.push(Span { text: "\n".to_string(), style: SpanStyle::default() }),
                Token::Hash => spans.push(Span { text: "#".to_string(), style: SpanStyle::default() }),
                Token::Dash => spans.push(Span { text: "-".to_string(), style: SpanStyle::default() }),
                Token::GreaterThan => spans.push(Span { text: ">".to_string(), style: SpanStyle::default() }),
                Token::OrderedListMarker(digits)=> spans.push(Span { text: digits.to_string(), style: SpanStyle::default() }),
                Token::LeftSquareBracket=> {
                    let span_index = spans.len();
                    spans.push(Span { text: "[".to_string(), style: SpanStyle::default() });
                    stack.push(Delimiter { span_index, ty: DelimiterType::LinkOpen });
                }
                Token::RightSquareBracket => {
                    if let Some(pos) = stack.iter().rposition(|d| d.ty == DelimiterType::LinkOpen) {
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
                                let open_delim = stack.remove(pos);
                                spans[open_delim.span_index].text.clear();
                                
                                for k in (open_delim.span_index + 1)..spans.len() {
                                    spans[k].style.link = Some(url.clone());
                                }
                                stack.truncate(pos);
                                i = j; // skip to RightBracket
                            } else {
                                spans.push(Span { text: "]".to_string(), style: SpanStyle::default() });
                            }
                        } else {
                            spans.push(Span { text: "]".to_string(), style: SpanStyle::default() });
                        }
                    } else {
                        spans.push(Span { text: "]".to_string(), style: SpanStyle::default() });
                    }
                }
                Token::LeftBracket => spans.push(Span { text: "(".to_string(), style: SpanStyle::default() }),
                Token::RightBracket => spans.push(Span { text: ")".to_string(), style: SpanStyle::default() }),

                Token::Text(text)=> spans.push(Span { text: text.to_string(), style: SpanStyle::default() }),
                _ => {}
            }
            i += 1;
        }
        
        // Optimize and merge consecutive spans
        let mut merged: Vec<Span> = Vec::new();
        for span in spans {
            if span.text.is_empty() { continue; }
            if let Some(last) = merged.last_mut() {
                if last.style == span.style {
                    last.text.push_str(&span.text);
                    continue;
                }
            }
            merged.push(span);
        }
        
        merged
    }

    fn handle_delimiter(&self, spans: &mut Vec<Span>, stack: &mut Vec<Delimiter>, ty: DelimiterType, text: &str) {
        if let Some(pos) = stack.iter().rposition(|d| d.ty == ty) {
            let open_delim = stack.remove(pos);
            spans[open_delim.span_index].text.clear();
            
            for i in (open_delim.span_index + 1)..spans.len() {
                match ty {
                    DelimiterType::StarBold | DelimiterType::UnderscoreBold => spans[i].style.bold = true,
                    DelimiterType::StarItalic | DelimiterType::UnderscoreItalic => spans[i].style.italic = true,
                    DelimiterType::Strikethrough => spans[i].style.strikethrough = true,
                    DelimiterType::Spoiler => spans[i].style.spoiler = true,
                    DelimiterType::LinkOpen => {} // Should never happen
                }
            }
            stack.truncate(pos);
        } else {
            let span_index = spans.len();
            spans.push(Span { text: text.to_string(), style: SpanStyle::default() });
            stack.push(Delimiter { ty, span_index });
        }
    }
}

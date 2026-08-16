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

    pub fn to_matrix_html(&self) -> String {
        let mut out = String::new();
        for block in &self.blocks {
            out.push_str(&block.to_matrix_html());
        }
        out
    }

    pub fn to_plaintext(&self) -> String {
        let mut out = String::new();
        for (i, block) in self.blocks.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            out.push_str(&block.to_plaintext());
        }
        out
    }

    pub fn from_matrix_html(html: &str) -> Self {
        let mut html_parser = crate::html::HtmlParser::new(html);
        html_parser.parse()
    }

    pub fn to_slint_spans(&self) -> Vec<Span> {
        let mut spans = Vec::new();
        for (i, block) in self.blocks.iter().enumerate() {
            if i > 0 {
                spans.push(Span {
                    text: "\n\n".to_string(),
                    style: SpanStyle::default(),
                });
            }
            block.to_slint_spans(&mut spans);
        }

        let mut merged: Vec<Span> = Vec::new();
        for span in spans {
            if span.text.is_empty() {
                continue;
            }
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
}

impl Block {
    pub fn to_matrix_html(&self) -> String {
        match self {
            Block::Paragraph(inlines) => {
                let inner: String = inlines.iter().map(|s| s.to_matrix_html()).collect();
                format!("<p>{}</p>\n", inner)
            }
            Block::Heading(level, inlines) => {
                let inner: String = inlines.iter().map(|s| s.to_matrix_html()).collect();
                format!("<h{}>{}</h{}>\n", level, inner, level)
            }
            Block::CodeBlock { language, code } => {
                let escaped = escape_html(code);
                if language.is_empty() {
                    format!("<pre><code>{}</code></pre>\n", escaped)
                } else {
                    let safe_lang = escape_html(language);
                    format!(
                        "<pre><code class=\"language-{}\">{}</code></pre>\n",
                        safe_lang, escaped
                    )
                }
            }
            Block::Blockquote(blocks) => {
                let inner: String = blocks.iter().map(|b| b.to_matrix_html()).collect();
                format!("<blockquote>\n{}</blockquote>\n", inner)
            }
            Block::List(ordered, items) => {
                let tag = if *ordered { "ol" } else { "ul" };
                let inner: String = items
                    .iter()
                    .map(|item| {
                        let item_inner: String =
                            item.blocks.iter().map(|b| b.to_matrix_html()).collect();
                        format!("<li>{}</li>\n", item_inner)
                    })
                    .collect();
                format!("<{}>\n{}</{}>\n", tag, inner, tag)
            }
        }
    }

    pub fn to_plaintext(&self) -> String {
        match self {
            Block::Paragraph(inlines) => inlines.iter().map(|s| s.to_plaintext()).collect(),
            Block::Heading(level, inlines) => {
                let inner: String = inlines.iter().map(|s| s.to_plaintext()).collect();
                let prefix = "#".repeat(*level as usize);
                format!("{} {}", prefix, inner)
            }
            Block::CodeBlock { language, code } => {
                if language.is_empty() {
                    format!("```\n{}\n```", code.trim_end())
                } else {
                    format!("```{}\n{}\n```", language, code.trim_end())
                }
            }
            Block::Blockquote(blocks) => {
                let inner = blocks
                    .iter()
                    .map(|b| b.to_plaintext())
                    .collect::<Vec<_>>()
                    .join("\n");
                inner
                    .lines()
                    .map(|line| format!("> {}", line))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            Block::List(ordered, items) => items
                .iter()
                .enumerate()
                .map(|(i, item)| {
                    let indent_spaces = " ".repeat(item.indent);
                    let marker = if *ordered {
                        format!("{}.", i + 1)
                    } else {
                        "-".to_string()
                    };
                    let item_inner = item
                        .blocks
                        .iter()
                        .map(|b| b.to_plaintext())
                        .collect::<Vec<_>>()
                        .join("\n");

                    let mut lines = item_inner.lines();
                    let first = lines.next().unwrap_or("");
                    let mut out = format!("{}{} {}", indent_spaces, marker, first);
                    for line in lines {
                        out.push_str(&format!("\n{}", line));
                    }
                    out
                })
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }

    pub fn to_slint_spans(&self, spans: &mut Vec<Span>) {
        match self {
            Block::Paragraph(inlines) => {
                for inline in inlines {
                    inline.to_slint_spans(spans, SpanStyle::default());
                }
            }
            Block::Heading(_level, inlines) => {
                let mut style = SpanStyle::default();
                style.bold = true;
                for inline in inlines {
                    inline.to_slint_spans(spans, style.clone());
                }
            }
            Block::CodeBlock { language: _, code } => {
                let mut style = SpanStyle::default();
                style.code = true;
                spans.push(Span {
                    text: code.clone(),
                    style,
                });
            }
            Block::Blockquote(blocks) => {
                for (i, b) in blocks.iter().enumerate() {
                    if i > 0 {
                        spans.push(Span {
                            text: "\n".to_string(),
                            style: SpanStyle::default(),
                        });
                    }
                    b.to_slint_spans(spans);
                }
            }
            Block::List(ordered, items) => {
                for (i, item) in items.iter().enumerate() {
                    let marker = if *ordered {
                        format!("{}. ", i + 1)
                    } else {
                        "- ".to_string()
                    };
                    let indent = " ".repeat(item.indent);
                    spans.push(Span {
                        text: format!("{}{}", indent, marker),
                        style: SpanStyle::default(),
                    });

                    for (j, b) in item.blocks.iter().enumerate() {
                        if j > 0 {
                            spans.push(Span {
                                text: "\n".to_string(),
                                style: SpanStyle::default(),
                            });
                        }
                        b.to_slint_spans(spans);
                    }
                    if i < items.len() - 1 {
                        spans.push(Span {
                            text: "\n".to_string(),
                            style: SpanStyle::default(),
                        });
                    }
                }
            }
        }
    }
}

fn escape_html(s: &str) -> String {
    s.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace("\"", "&quot;")
        .replace("'", "&#x27;")
}

pub fn is_safe_url(url: &str) -> bool {
    if url.bytes().any(|b| b < 0x20) {
        return false;
    }
    let lower_url = url.to_lowercase();
    lower_url.starts_with("http://")
        || lower_url.starts_with("https://")
        || lower_url.starts_with("mxc://")
        || lower_url.starts_with("mailto:")
}

impl Inline {
    pub fn to_matrix_html(&self) -> String {
        match self {
            Inline::Text(t) => escape_html(t).replace("\n", "<br />"),
            Inline::Code(c) => {
                format!("<code>{}</code>", escape_html(c).replace("\n", "<br />"))
            }
            Inline::Bold(inlines) => {
                let inner: String = inlines.iter().map(|i| i.to_matrix_html()).collect();
                format!("<strong>{}</strong>", inner)
            }
            Inline::Italic(inlines) => {
                let inner: String = inlines.iter().map(|i| i.to_matrix_html()).collect();
                format!("<em>{}</em>", inner)
            }
            Inline::Strikethrough(inlines) => {
                let inner: String = inlines.iter().map(|i| i.to_matrix_html()).collect();
                format!("<del>{}</del>", inner)
            }
            Inline::Spoiler(inlines) => {
                let inner: String = inlines.iter().map(|i| i.to_matrix_html()).collect();
                format!("<span data-mx-spoiler>{}</span>", inner)
            }
            Inline::Link { url, content } => {
                let inner: String = content.iter().map(|i| i.to_matrix_html()).collect();
                if is_safe_url(url) {
                    format!("<a href=\"{}\">{}</a>", escape_html(url), inner)
                } else {
                    inner
                }
            }
        }
    }

    pub fn to_plaintext(&self) -> String {
        match self {
            Inline::Text(t) => t.clone(),
            Inline::Code(c) => c.clone(),
            Inline::Bold(inlines)
            | Inline::Italic(inlines)
            | Inline::Strikethrough(inlines)
            | Inline::Spoiler(inlines) => inlines.iter().map(|i| i.to_plaintext()).collect(),
            Inline::Link { url: _, content } => content.iter().map(|i| i.to_plaintext()).collect(),
        }
    }

    pub fn to_slint_spans(&self, spans: &mut Vec<Span>, mut style: SpanStyle) {
        match self {
            Inline::Text(t) => {
                spans.push(Span {
                    text: t.clone(),
                    style,
                });
            }
            Inline::Code(c) => {
                style.code = true;
                spans.push(Span {
                    text: c.clone(),
                    style,
                });
            }
            Inline::Bold(inlines) => {
                style.bold = true;
                for inline in inlines {
                    inline.to_slint_spans(spans, style.clone());
                }
            }
            Inline::Italic(inlines) => {
                style.italic = true;
                for inline in inlines {
                    inline.to_slint_spans(spans, style.clone());
                }
            }
            Inline::Strikethrough(inlines) => {
                style.strikethrough = true;
                for inline in inlines {
                    inline.to_slint_spans(spans, style.clone());
                }
            }
            Inline::Spoiler(inlines) => {
                style.spoiler = true;
                for inline in inlines {
                    inline.to_slint_spans(spans, style.clone());
                }
            }
            Inline::Link { url, content } => {
                style.link = Some(url.clone());
                for inline in content {
                    inline.to_slint_spans(spans, style.clone());
                }
            }
        }
    }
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

            if let Some(Token::CodeBlock { language, code }) = self.peek() {
                blocks.push(Block::CodeBlock {
                    language: language.to_string(),
                    code: code.to_string(),
                });
                self.consume();
                continue;
            }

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
                    continue;
                }

                blocks.push(Block::Blockquote(inner_doc.blocks));
                continue;
            }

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
                        continue;
                    }
                }

                blocks.push(Block::List(is_ordered, vec![item]));
                continue;
            }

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
                continue;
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
                _ => {}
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

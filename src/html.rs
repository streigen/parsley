use crate::parser::{Block, Document, ListItem, Span, SpanStyle};

#[derive(Debug, Clone, PartialEq, Eq)]
enum HtmlToken<'a> {
    Text(&'a str),
    OpenTag {
        name: &'a str,
        href: Option<&'a str>,
        class: Option<&'a str>,
        is_spoiler: bool,
    },
    CloseTag {
        name: &'a str,
    },
}

fn extract_attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let mut current = attrs;
    let search = format!("{}=", name);
    
    while let Some(start) = current.find(&search) {
        if start == 0 || current.as_bytes()[start - 1].is_ascii_whitespace() {
            let val_start_idx = start + search.len();
            let remainder = &current[val_start_idx..];
            if remainder.starts_with('"') {
                if let Some(end) = remainder[1..].find('"') {
                    return Some(&remainder[1..=end]);
                }
            } else if remainder.starts_with('\'') {
                if let Some(end) = remainder[1..].find('\'') {
                    return Some(&remainder[1..=end]);
                }
            }
        }
        current = &current[start + search.len()..];
    }
    None
}

fn tokenize_html(mut input: &str) -> Vec<HtmlToken> {
    let mut tokens = Vec::new();
    while !input.is_empty() {
        if input.starts_with('<') {
            if input.starts_with("</") {
                let end = input.find('>').unwrap_or(input.len() - 1);
                let name = input[2..end].trim();
                tokens.push(HtmlToken::CloseTag { name });
                input = if end + 1 < input.len() { &input[end + 1..] } else { "" };
            } else {
                let end = input.find('>').unwrap_or(input.len() - 1);
                let mut tag_content = &input[1..end];
                if tag_content.ends_with('/') {
                    tag_content = &tag_content[..tag_content.len() - 1];
                }
                
                let mut parts = tag_content.splitn(2, |c: char| c.is_whitespace());
                let name = parts.next().unwrap_or("").trim();
                let attrs_str = parts.next().unwrap_or("");
                
                let href = extract_attr(attrs_str, "href");
                let class = extract_attr(attrs_str, "class");
                let is_spoiler = attrs_str.contains("data-mx-spoiler");
                
                tokens.push(HtmlToken::OpenTag { name, href, class, is_spoiler });
                
                input = if end + 1 < input.len() { &input[end + 1..] } else { "" };
            }
        } else {
            let end = input.find('<').unwrap_or(input.len());
            tokens.push(HtmlToken::Text(&input[..end]));
            input = &input[end..];
        }
    }
    tokens
}

fn unescape_html(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&").replace("&quot;", "\"")
}

pub struct HtmlParser<'a> {
    tokens: Vec<HtmlToken<'a>>,
    cursor: usize,
    style_stack: SpanStyle,
}

impl<'a> HtmlParser<'a> {
    pub fn new(html: &'a str) -> Self {
        Self {
            tokens: tokenize_html(html),
            cursor: 0,
            style_stack: SpanStyle::default(),
        }
    }

    fn peek(&self) -> Option<&HtmlToken<'a>> {
        self.tokens.get(self.cursor)
    }

    fn consume(&mut self) -> Option<&HtmlToken<'a>> {
        let token = self.tokens.get(self.cursor);
        self.cursor += 1;
        token
    }

    pub fn parse(&mut self) -> Document {
        Document { blocks: self.parse_blocks(None) }
    }

    fn parse_blocks(&mut self, stop_at_close: Option<&str>) -> Vec<Block> {
        let mut blocks = Vec::new();
        let mut current_spans = Vec::new();

        while let Some(token) = self.peek() {
            match token {
                HtmlToken::Text(t) => {
                    if !t.is_empty() && !t.chars().all(|c| c.is_whitespace() && c != ' ') {
                        current_spans.push(Span { text: unescape_html(t), style: self.style_stack.clone() });
                    }
                    self.consume();
                }
                HtmlToken::OpenTag { name, href, class, is_spoiler } => {
                    let name = *name;
                    let href = *href;
                    let class = *class;
                    let is_spoiler = *is_spoiler;
                    
                    match name {
                        "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "blockquote" | "ul" | "ol" | "pre" => {
                            if !current_spans.is_empty() {
                                blocks.push(Block::Paragraph(std::mem::take(&mut current_spans)));
                            }
                        }
                        _ => {}
                    }

                    match name {
                        "p" => {
                            self.consume();
                            let inner_spans = self.parse_inline_until_close(name);
                            blocks.push(Block::Paragraph(inner_spans));
                        }
                        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                            let level = name[1..].parse().unwrap_or(1);
                            self.consume();
                            let inner_spans = self.parse_inline_until_close(name);
                            blocks.push(Block::Heading(level, inner_spans));
                        }
                        "pre" => {
                            self.consume();
                            let mut code = String::new();
                            let mut language = String::new();
                            while let Some(t) = self.peek() {
                                match t {
                                    HtmlToken::CloseTag { name: "pre" } => { self.consume(); break; }
                                    HtmlToken::OpenTag { name: "code", class: inner_class, .. } => {
                                        if let Some(c) = inner_class {
                                            if c.starts_with("language-") {
                                                language = c["language-".len()..].to_string();
                                            }
                                        }
                                        self.consume();
                                    }
                                    HtmlToken::Text(txt) => {
                                        code.push_str(&unescape_html(txt));
                                        self.consume();
                                    }
                                    _ => { self.consume(); }
                                }
                            }
                            blocks.push(Block::CodeBlock { language, code });
                        }
                        "blockquote" => {
                            self.consume();
                            let inner_blocks = self.parse_blocks(Some(name));
                            blocks.push(Block::Blockquote(inner_blocks));
                        }
                        "ul" | "ol" => {
                            let is_ordered = name == "ol";
                            self.consume();
                            let items = self.parse_list_items(name);
                            blocks.push(Block::List(is_ordered, items));
                        }
                        "b" | "strong" => { self.style_stack.bold = true; self.consume(); }
                        "i" | "em" => { self.style_stack.italic = true; self.consume(); }
                        "del" | "s" | "strike" => { self.style_stack.strikethrough = true; self.consume(); }
                        "code" => { self.style_stack.code = true; self.consume(); }
                        "a" => { self.style_stack.link = href.map(|s| s.to_string()); self.consume(); }
                        "span" if is_spoiler => { self.style_stack.spoiler = true; self.consume(); }
                        "br" => {
                            current_spans.push(Span { text: "\n".to_string(), style: self.style_stack.clone() });
                            self.consume();
                        }
                        _ => { self.consume(); }
                    }
                }
                HtmlToken::CloseTag { name } => {
                    let name = *name;
                    if Some(name) == stop_at_close {
                        self.consume();
                        break;
                    }
                    
                    match name {
                        "b" | "strong" => { self.style_stack.bold = false; self.consume(); }
                        "i" | "em" => { self.style_stack.italic = false; self.consume(); }
                        "del" | "s" | "strike" => { self.style_stack.strikethrough = false; self.consume(); }
                        "code" => { self.style_stack.code = false; self.consume(); }
                        "a" => { self.style_stack.link = None; self.consume(); }
                        "span" => { self.style_stack.spoiler = false; self.consume(); }
                        _ => { self.consume(); }
                    }
                }
            }
        }

        if !current_spans.is_empty() {
            blocks.push(Block::Paragraph(std::mem::take(&mut current_spans)));
        }

        blocks
    }

    fn parse_inline_until_close(&mut self, close_tag: &str) -> Vec<Span> {
        let mut spans = Vec::new();
        while let Some(token) = self.peek() {
            match token {
                HtmlToken::CloseTag { name } if *name == close_tag => {
                    self.consume();
                    break;
                }
                HtmlToken::Text(t) => {
                    if !t.is_empty() {
                        spans.push(Span { text: unescape_html(t), style: self.style_stack.clone() });
                    }
                    self.consume();
                }
                HtmlToken::OpenTag { name, href, is_spoiler, .. } => {
                    let name = *name;
                    let href = *href;
                    let is_spoiler = *is_spoiler;
                    match name {
                        "b" | "strong" => { self.style_stack.bold = true; }
                        "i" | "em" => { self.style_stack.italic = true; }
                        "del" | "s" | "strike" => { self.style_stack.strikethrough = true; }
                        "code" => { self.style_stack.code = true; }
                        "a" => { self.style_stack.link = href.map(|s| s.to_string()); }
                        "span" if is_spoiler => { self.style_stack.spoiler = true; }
                        "br" => { spans.push(Span { text: "\n".to_string(), style: self.style_stack.clone() }); }
                        _ => {}
                    }
                    self.consume();
                }
                HtmlToken::CloseTag { name } => {
                    match *name {
                        "b" | "strong" => { self.style_stack.bold = false; }
                        "i" | "em" => { self.style_stack.italic = false; }
                        "del" | "s" | "strike" => { self.style_stack.strikethrough = false; }
                        "code" => { self.style_stack.code = false; }
                        "a" => { self.style_stack.link = None; }
                        "span" => { self.style_stack.spoiler = false; }
                        _ => {}
                    }
                    self.consume();
                }
            }
        }
        
        let mut merged: Vec<Span> = Vec::new();
        for span in spans {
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

    fn parse_list_items(&mut self, close_tag: &str) -> Vec<ListItem> {
        let mut items = Vec::new();
        while let Some(token) = self.peek() {
            match token {
                HtmlToken::CloseTag { name } if *name == close_tag => {
                    self.consume();
                    break;
                }
                HtmlToken::OpenTag { name: "li", .. } => {
                    self.consume();
                    let inner_blocks = self.parse_blocks(Some("li"));
                    items.push(ListItem { indent: 0, blocks: inner_blocks });
                }
                _ => { self.consume(); }
            }
        }
        items
    }
}

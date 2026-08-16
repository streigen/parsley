use crate::parser::{Block, Document, Inline, ListItem};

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

    while let Some(start) = current.find(name) {
        let after_name = start + name.len();
        // Check that the char before is whitespace/start AND the match is followed immediately by =.
        // This is already correct IF the attribute names we search for are never prefixes of
        // other HTML attributes (which holds for "href" and "class").
        if (start == 0 || current.as_bytes()[start - 1].is_ascii_whitespace())
            && current[after_name..].starts_with('=')
        {
            let val_start_idx = after_name + 1;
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
        current = &current[start + name.len()..];
    }
    None
}

fn tokenize_html(mut input: &str) -> Vec<HtmlToken> {
    let mut tokens = Vec::new();
    while !input.is_empty() {
        if input.starts_with('<') {
            let end = match input.find('>') {
                Some(idx) => idx,
                None => {
                    tokens.push(HtmlToken::Text(input));
                    break;
                }
            };

            if input.starts_with("</") {
                if end < 2 {
                    tokens.push(HtmlToken::Text(input));
                    break;
                }
                let name = input[2..end].trim();
                tokens.push(HtmlToken::CloseTag { name });
                input = if end + 1 < input.len() {
                    &input[end + 1..]
                } else {
                    ""
                };
            } else {
                if end < 1 {
                    tokens.push(HtmlToken::Text(input));
                    break;
                }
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

                tokens.push(HtmlToken::OpenTag {
                    name,
                    href,
                    class,
                    is_spoiler,
                });

                input = if end + 1 < input.len() {
                    &input[end + 1..]
                } else {
                    ""
                };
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
    // "&amp;lt;" should become "&lt;", not "<".
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&amp;", "&")
}

pub struct HtmlParser<'a> {
    tokens: Vec<HtmlToken<'a>>,
    cursor: usize,
}

impl<'a> HtmlParser<'a> {
    pub fn new(html: &'a str) -> Self {
        Self {
            tokens: tokenize_html(html),
            cursor: 0,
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
        Document {
            blocks: self.parse_blocks(None),
        }
    }

    fn parse_blocks(&mut self, stop_at_close: Option<&str>) -> Vec<Block> {
        let mut blocks = Vec::new();
        let mut current_inlines = Vec::new();

        while let Some(token) = self.peek() {
            match token {
                HtmlToken::Text(t) => {
                    if !t.is_empty() {
                        current_inlines.push(Inline::Text(unescape_html(t)));
                    }
                    self.consume();
                }
                HtmlToken::OpenTag {
                    name,
                    href: _,
                    class: _,
                    is_spoiler: _,
                } => {
                    let name = *name;

                    match name {
                        "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "blockquote" | "ul"
                        | "ol" | "pre" => {
                            if !current_inlines.is_empty() {
                                blocks.push(Block::Paragraph(std::mem::take(&mut current_inlines)));
                            }
                        }
                        _ => {}
                    }

                    match name {
                        "p" => {
                            self.consume();
                            let inner_inlines = self.parse_inline_until_close(name, 0);
                            blocks.push(Block::Paragraph(inner_inlines));
                        }
                        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                            let level = name[1..].parse().unwrap_or(1);
                            self.consume();
                            let inner_inlines = self.parse_inline_until_close(name, 0);
                            blocks.push(Block::Heading(level, inner_inlines));
                        }
                        "pre" => {
                            self.consume();
                            let mut code = String::new();
                            let mut language = String::new();
                            while let Some(t) = self.peek() {
                                match t {
                                    HtmlToken::CloseTag { name: "pre" } => {
                                        self.consume();
                                        break;
                                    }
                                    HtmlToken::OpenTag {
                                        name: "code",
                                        class: inner_class,
                                        ..
                                    } => {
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
                                    _ => {
                                        self.consume();
                                    }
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
                        _ => {
                            let inline_token = self.consume().unwrap().clone();
                            if let HtmlToken::OpenTag {
                                name,
                                href,
                                is_spoiler,
                                ..
                            } = inline_token
                            {
                                if name == "br" {
                                    current_inlines.push(Inline::Text("\n".to_string()));
                                } else {
                                    let inner = self.parse_inline_until_close(name, 0);
                                    match name {
                                        "b" | "strong" => current_inlines.push(Inline::Bold(inner)),
                                        "i" | "em" => current_inlines.push(Inline::Italic(inner)),
                                        "del" | "s" | "strike" => {
                                            current_inlines.push(Inline::Strikethrough(inner))
                                        }
                                        "code" => {
                                            let mut code_str = String::new();
                                            for i in inner {
                                                if let Inline::Text(t) = i {
                                                    code_str.push_str(&t);
                                                }
                                            }
                                            current_inlines.push(Inline::Code(code_str));
                                        }
                                        "a" => {
                                            let url = href.unwrap_or("").to_string();
                                            if crate::parser::is_safe_url(&url) {
                                                current_inlines.push(Inline::Link {
                                                    url,
                                                    content: inner,
                                                })
                                            } else {
                                                current_inlines.extend(inner)
                                            }
                                        }
                                        "span" if is_spoiler => {
                                            current_inlines.push(Inline::Spoiler(inner))
                                        }
                                        _ => current_inlines.extend(inner),
                                    }
                                }
                            }
                        }
                    }
                }
                HtmlToken::CloseTag { name } => {
                    let name = *name;
                    if Some(name) == stop_at_close {
                        self.consume();
                        break;
                    }
                    // For unmatched inline close tags, we just consume and ignore.
                    self.consume();
                }
            }
        }

        if !current_inlines.is_empty() {
            blocks.push(Block::Paragraph(std::mem::take(&mut current_inlines)));
        }

        blocks
    }

    fn parse_inline_until_close(&mut self, close_tag: &str, depth: usize) -> Vec<Inline> {
        if depth > 64 {
            // Bail out to prevent stack overflow
            return Vec::new();
        }
        let mut inlines = Vec::new();
        while let Some(token) = self.peek() {
            match token {
                HtmlToken::CloseTag { name } if *name == close_tag => {
                    self.consume();
                    break;
                }
                HtmlToken::CloseTag { .. } => {
                    // Unmatched close tag inside inline, just ignore
                    self.consume();
                }
                HtmlToken::Text(t) => {
                    if !t.is_empty() {
                        inlines.push(Inline::Text(unescape_html(t)));
                    }
                    self.consume();
                }
                HtmlToken::OpenTag {
                    name,
                    href,
                    is_spoiler,
                    ..
                } => {
                    let name = *name;
                    let href = *href;
                    let is_spoiler = *is_spoiler;
                    self.consume();

                    if name == "br" {
                        inlines.push(Inline::Text("\n".to_string()));
                        continue;
                    }

                    let inner = self.parse_inline_until_close(name, depth + 1);

                    match name {
                        "b" | "strong" => inlines.push(Inline::Bold(inner)),
                        "i" | "em" => inlines.push(Inline::Italic(inner)),
                        "del" | "s" | "strike" => inlines.push(Inline::Strikethrough(inner)),
                        "code" => {
                            let mut code_str = String::new();
                            for i in inner {
                                if let Inline::Text(t) = i {
                                    code_str.push_str(&t);
                                }
                            }
                            inlines.push(Inline::Code(code_str));
                        }
                        "a" => {
                            let url = href.unwrap_or("").to_string();
                            if crate::parser::is_safe_url(&url) {
                                inlines.push(Inline::Link {
                                    url,
                                    content: inner,
                                })
                            } else {
                                inlines.extend(inner)
                            }
                        }
                        "span" if is_spoiler => inlines.push(Inline::Spoiler(inner)),
                        _ => inlines.extend(inner),
                    }
                }
            }
        }

        let mut merged: Vec<Inline> = Vec::new();
        for inline in inlines {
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
                    items.push(ListItem {
                        indent: 0,
                        blocks: inner_blocks,
                    });
                }
                _ => {
                    self.consume();
                }
            }
        }
        items
    }
}

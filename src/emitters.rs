use crate::ast::{Block, Document, Inline, ListItem};

pub fn escape_html(s: &str) -> String {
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

impl Document {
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
}

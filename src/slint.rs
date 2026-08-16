use crate::ast::{Block, Document, Inline};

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

impl Document {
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
    pub fn to_slint_spans(&self, spans: &mut Vec<Span>) {
        match self {
            Block::Paragraph(inlines) => {
                for inline in inlines {
                    inline.to_slint_spans(spans, SpanStyle::default());
                }
            }
            Block::Heading(_level, inlines) => {
                let style = SpanStyle {
                    bold: true,
                    ..Default::default()
                };
                for inline in inlines {
                    inline.to_slint_spans(spans, style.clone());
                }
            }
            Block::CodeBlock { language: _, code } => {
                let style = SpanStyle {
                    code: true,
                    ..Default::default()
                };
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

impl Inline {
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

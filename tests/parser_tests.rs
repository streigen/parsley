use parsley::lexer::Lexer;
use parsley::parser::{Block, Document, Parser, Span, SpanStyle};

fn parse(input: &str) -> Document {
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    #[test]
    fn test_plain_paragraph() {
        let doc = parse("hello world");
        assert_eq!(
            doc.blocks,
            vec![Block::Paragraph(vec![Span {
                text: "hello world".to_string(),
                style: SpanStyle::default(),
            }])]
        );
    }

    #[test]
    fn test_heading() {
        let doc = parse("### Hello");
        assert_eq!(
            doc.blocks,
            vec![Block::Heading(
                3,
                vec![Span {
                    text: "Hello".to_string(),
                    style: SpanStyle::default(),
                }]
            )]
        );
    }

    #[test]
    fn test_code_block() {
        let doc = parse("```rust\nlet x = 1;\n```");
        assert_eq!(
            doc.blocks,
            vec![Block::CodeBlock {
                language: "rust".to_string(),
                code: "let x = 1;\n".to_string(),
            }]
        );
    }

    #[test]
    fn test_inline_formatting() {
        let doc = parse("**bold** and _italic_");
        
        let mut bold_style = SpanStyle::default();
        bold_style.bold = true;
        
        let mut italic_style = SpanStyle::default();
        italic_style.italic = true;

        assert_eq!(
            doc.blocks,
            vec![Block::Paragraph(vec![
                Span { text: "bold".to_string(), style: bold_style },
                Span { text: " and ".to_string(), style: SpanStyle::default() },
                Span { text: "italic".to_string(), style: italic_style },
            ])]
        );
    }

    // --- ADVERSARIAL TESTS ---

    #[test]
    fn test_unclosed_bold() {
        // Unclosed tags should render as literal text
        let doc = parse("**hello");
        
        assert_eq!(
            doc.blocks,
            vec![Block::Paragraph(vec![
                Span { text: "**hello".to_string(), style: SpanStyle::default() }
            ])]
        );
    }

    #[test]
    fn test_nested_unclosed_formatting() {
        let doc = parse("**bold _and italic**");
        
        // The ** closes, but the _ inside was never closed. 
        // The _ should remain literal text inside the bold span.
        if let Block::Paragraph(spans) = &doc.blocks[0] {
            assert_eq!(spans[0].style.bold, true);
            assert_eq!(spans[0].text, "bold _and italic");
        } else {
            panic!("Expected paragraph");
        }
    }

    #[test]
    fn test_heading_fallback() {
        // 7 hashes is invalid in Markdown, should fallback to paragraph
        let doc = parse("####### Seven Hashes");
        assert_eq!(
            doc.blocks,
            vec![Block::Paragraph(vec![
                Span { text: "####### Seven Hashes".to_string(), style: SpanStyle::default() }
            ])]
        );
    }

    #[test]
    fn test_heading_with_leading_whitespace() {
        // Markdown allows up to 3 spaces of indentation before a heading.
        let doc = parse("   # Heading");
        
        assert_eq!(
            doc.blocks,
            vec![Block::Heading(
                1,
                vec![Span {
                    text: "Heading".to_string(),
                    style: SpanStyle::default(),
                }]
            )]
        );
    }

    #[test]
    fn test_codeblock_after_soft_newline() {
        // If a codeblock follows a soft newline, it should start a new block.
        let doc = parse("hello\n```rust\ncode\n```");
        
        assert_eq!(
            doc.blocks.len(),
            2,
            "Expected 2 blocks, got {}: {:?}", doc.blocks.len(), doc.blocks
        );
        
        assert!(matches!(doc.blocks[1], Block::CodeBlock { .. }));
    }

    #[test]
    fn test_mismatched_delimiters_fail() {
        // ** and __ should not cross-match. 
        // NOTE: This will fail until you split DelimiterType into StarBold and UnderscoreBold!
        let doc = parse("**mismatch__");
        
        if let Block::Paragraph(spans) = &doc.blocks[0] {
            assert_eq!(spans.len(), 1);
            assert_eq!(spans[0].text, "**mismatch__");
            assert_eq!(spans[0].style.bold, false);
        } else {
            panic!("Expected paragraph");
        }
    }

    #[test]
    fn test_overlapping_delimiters() {
        // **bold *bold-italic** literal-italic*
        // NOTE: This tests if your stack.truncate logic successfully drops the inner * when the outer ** closes.
        let doc = parse("**bold *bold-italic** literal-italic*");
        
        if let Block::Paragraph(spans) = &doc.blocks[0] {
            assert_eq!(spans.len(), 2);
            assert_eq!(spans[0].style.bold, true);
            assert_eq!(spans[0].text, "bold *bold-italic");
            assert_eq!(spans[1].style.bold, false);
            assert_eq!(spans[1].text, " literal-italic*");
        } else {
            panic!("Expected paragraph");
        }
    }

    #[test]
    fn test_whitespace_preservation() {
        // Ensure exact spaces are preserved.
        // NOTE: This will fail until Token::Whitespace holds a string slice Token::Whitespace(&'a str)
        let doc = parse("a    b");
        
        if let Block::Paragraph(spans) = &doc.blocks[0] {
            assert_eq!(spans.len(), 1);
            assert_eq!(spans[0].text, "a    b");
        } else {
            panic!("Expected paragraph");
        }
    }

    #[test]
    fn test_triple_star() {
        let doc = parse("***hello***");
        
        if let Block::Paragraph(spans) = &doc.blocks[0] {
            assert_eq!(spans.len(), 1);
            assert_eq!(spans[0].text, "hello");
            assert_eq!(spans[0].style.bold, true);
            assert_eq!(spans[0].style.italic, true);
        } else {
            panic!("Expected paragraph");
        }
    }

    #[test]
    fn test_link_parsing() {
        let doc = parse("Check out [this **awesome** link](https://example.com)!");
        
        if let Block::Paragraph(spans) = &doc.blocks[0] {
            assert_eq!(spans.len(), 5);
            assert_eq!(spans[0].text, "Check out ");
            assert_eq!(spans[0].style.link, None);
            
            assert_eq!(spans[1].text, "this ");
            assert_eq!(spans[1].style.link, Some("https://example.com".to_string()));
            assert_eq!(spans[1].style.bold, false);
            
            assert_eq!(spans[2].text, "awesome");
            assert_eq!(spans[2].style.link, Some("https://example.com".to_string()));
            assert_eq!(spans[2].style.bold, true);
            
            assert_eq!(spans[3].text, " link");
            assert_eq!(spans[3].style.link, Some("https://example.com".to_string()));

            assert_eq!(spans[4].text, "!");
            assert_eq!(spans[4].style.link, None);
        } else {
            panic!("Expected paragraph");
        }
    }

    #[test]
    fn test_link_with_parentheses() {
        let doc = parse("Check out [Wiki](https://en.wikipedia.org/wiki/PC_(disambiguation))!");
        
        if let Block::Paragraph(spans) = &doc.blocks[0] {
            assert_eq!(spans.len(), 3);
            assert_eq!(spans[0].text, "Check out ");
            assert_eq!(spans[1].text, "Wiki");
            assert_eq!(spans[1].style.link, Some("https://en.wikipedia.org/wiki/PC_(disambiguation)".to_string()));
            assert_eq!(spans[2].text, "!");
        } else {
            panic!("Expected paragraph");
        }
    }

    #[test]
    fn test_nested_list_ast() {
        let doc = parse("- First\n  - Second\n    - Third\n  - Fourth\n- Fifth");
        
        // Root block should be a List with two items: First and Fifth
        if let Block::List(ordered, items) = &doc.blocks[0] {
            assert_eq!(*ordered, false);
            assert_eq!(items.len(), 2);
            
            // "First" item (indent 0)
            assert_eq!(items[0].indent, 0);
            if let Block::Paragraph(spans) = &items[0].blocks[0] {
                assert_eq!(spans[0].text, "First");
            }
            
            // Nested list under "First"
            if let Block::List(_, nested_items) = &items[0].blocks[1] {
                assert_eq!(nested_items.len(), 2);
                
                // "Second" item (indent 2)
                assert_eq!(nested_items[0].indent, 2);
                if let Block::Paragraph(spans) = &nested_items[0].blocks[0] {
                    assert_eq!(spans[0].text, "Second");
                }
                
                // Deeply nested list under "Second"
                if let Block::List(_, deeply_nested) = &nested_items[0].blocks[1] {
                    assert_eq!(deeply_nested.len(), 1);
                    assert_eq!(deeply_nested[0].indent, 4);
                    if let Block::Paragraph(spans) = &deeply_nested[0].blocks[0] {
                        assert_eq!(spans[0].text, "Third");
                    }
                } else {
                    panic!("Expected deeply nested list");
                }
                
                // "Fourth" item (indent 2)
                assert_eq!(nested_items[1].indent, 2);
                if let Block::Paragraph(spans) = &nested_items[1].blocks[0] {
                    assert_eq!(spans[0].text, "Fourth");
                }
            } else {
                panic!("Expected nested list");
            }
            
            // "Fifth" item (indent 0)
            assert_eq!(items[1].indent, 0);
            if let Block::Paragraph(spans) = &items[1].blocks[0] {
                assert_eq!(spans[0].text, "Fifth");
            }
        } else {
            panic!("Expected List");
        }
    }

    #[test]
    fn test_html_emission() {
        let markdown = r#"# Hello Parsley!

This is a **bold** and *italic* and ~~strikethrough~~ test.

- Item 1
  - Nested
- Item 2

> Blockquote time
> Yes

```rust
fn main() {}
```"#;

        let doc = parsley::Document::from_markdown(markdown);
        let html = doc.to_matrix_html();
        
        let expected_html = "<h1>Hello Parsley!</h1>\n<p>This is a <strong>bold</strong> and <em>italic</em> and <del>strikethrough</del> test.</p>\n<ul>\n<li><p>Item 1</p>\n<ul>\n<li><p>Nested</p>\n</li>\n</ul>\n</li>\n<li><p>Item 2</p>\n</li>\n</ul>\n<blockquote>\n<p>Blockquote time</p>\n<p>Yes</p>\n</blockquote>\n<pre><code class=\"language-rust\">fn main() {}\n</code></pre>\n";
        
        assert_eq!(html, expected_html);

        let plaintext = doc.to_plaintext();
        let expected_plaintext = "# Hello Parsley!\nThis is a bold and italic and strikethrough test.\n- Item 1\n  - Nested\n- Item 2\n> Blockquote time\n> Yes\n```rust\nfn main() {}\n```";
        assert_eq!(plaintext, expected_plaintext);
    }

    #[test]
    fn test_html_parsing() {
        let html = "<h1>Hello Parsley!</h1>\n<p>This is a <strong>bold</strong> and <del>strikethrough</del> test.</p>\n<ul><li><p>Item 1</p></li></ul>";
        let doc = parsley::Document::from_matrix_html(html);
        
        assert_eq!(doc.blocks.len(), 3);
        
        // H1
        if let Block::Heading(1, spans) = &doc.blocks[0] {
            assert_eq!(spans[0].text, "Hello Parsley!");
        } else {
            panic!("Expected Heading 1");
        }
        
        // Paragraph
        if let Block::Paragraph(spans) = &doc.blocks[1] {
            assert_eq!(spans.len(), 5);
            assert_eq!(spans[0].text, "This is a ");
            assert_eq!(spans[1].text, "bold");
            assert_eq!(spans[1].style.bold, true);
            assert_eq!(spans[2].text, " and ");
            assert_eq!(spans[3].text, "strikethrough");
            assert_eq!(spans[3].style.strikethrough, true);
            assert_eq!(spans[4].text, " test.");
        } else {
            panic!("Expected Paragraph");
        }
        
        // List
        if let Block::List(ordered, items) = &doc.blocks[2] {
            assert_eq!(*ordered, false);
            assert_eq!(items.len(), 1);
            if let Block::Paragraph(spans) = &items[0].blocks[0] {
                assert_eq!(spans[0].text, "Item 1");
            }
        } else {
            panic!("Expected List");
        }
    }
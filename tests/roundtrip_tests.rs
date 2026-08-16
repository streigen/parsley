use parsley::ast::Document;

#[test]
fn test_roundtrip_basic() {
    let md = "**bold** and *italic*";
    let doc1 = Document::from_markdown(md);
    let html1 = doc1.to_matrix_html();

    let doc2 = Document::from_matrix_html(&html1);
    let html2 = doc2.to_matrix_html();

    let doc3 = Document::from_matrix_html(&html2);
    let html3 = doc3.to_matrix_html();

    assert_eq!(html2, html3);
}

#[test]
fn test_roundtrip_complex() {
    let md = r#"# Heading 1

This is a **bold** and *italic* and ~~strikethrough~~ test.

- Item 1
  - Nested
- Item 2

> Blockquote time
> Yes

```rust
fn main() {}
```"#;

    let doc1 = Document::from_markdown(md);
    let html1 = doc1.to_matrix_html();

    let doc2 = Document::from_matrix_html(&html1);
    let html2 = doc2.to_matrix_html();

    let doc3 = Document::from_matrix_html(&html2);
    let html3 = doc3.to_matrix_html();

    assert_eq!(html2, html3);
}

#[test]
fn test_roundtrip_links_and_code() {
    let md = "Check out [link](https://matrix.org) and `inline code`!";
    let doc1 = Document::from_markdown(md);
    let html1 = doc1.to_matrix_html();

    let doc2 = Document::from_matrix_html(&html1);
    let html2 = doc2.to_matrix_html();

    let doc3 = Document::from_matrix_html(&html2);
    let html3 = doc3.to_matrix_html();

    assert_eq!(html2, html3);
}

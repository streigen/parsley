use parsley::ast::{Block, Document, Inline};

#[test]
fn test_spoiler_emission() {
    let doc = Document::from_markdown("||secret||");
    let html = doc.to_matrix_html();
    assert_eq!(html, "<p><span data-mx-spoiler>secret</span></p>\n");
}

#[test]
fn test_escape_html_edge_cases() {
    let doc = Document::from_markdown("`<script>alert(\"&\")</script>`");
    let html = doc.to_matrix_html();
    assert_eq!(
        html,
        "<p><code>&lt;script&gt;alert(&quot;&amp;&quot;)&lt;/script&gt;</code></p>\n"
    );
}

#[test]
fn test_malformed_html_unclosed_tags() {
    let html = "<b>bold<i>bold italic";
    let doc = Document::from_matrix_html(html);

    if let Block::Paragraph(inlines) = &doc.blocks[0] {
        assert_eq!(inlines.len(), 1);
        assert_eq!(
            inlines[0],
            Inline::Bold(vec![
                Inline::Text("bold".to_string()),
                Inline::Italic(vec![Inline::Text("bold italic".to_string())])
            ])
        );
    } else {
        panic!("Expected paragraph");
    }
}

#[test]
fn test_malformed_html_orphan_close() {
    let html = "hello</b>world";
    let doc = Document::from_matrix_html(html);

    if let Block::Paragraph(inlines) = &doc.blocks[0] {
        assert_eq!(inlines.len(), 2);
        assert_eq!(inlines[0], Inline::Text("hello".to_string()));
        assert_eq!(inlines[1], Inline::Text("world".to_string()));
    } else {
        panic!("Expected paragraph");
    }
}

#[test]
fn test_malformed_html_mismatched_close() {
    let html = "<b>bold</i> still bold</b>";
    let doc = Document::from_matrix_html(html);

    if let Block::Paragraph(inlines) = &doc.blocks[0] {
        assert_eq!(inlines.len(), 1);
        assert_eq!(
            inlines[0],
            Inline::Bold(vec![Inline::Text("bold still bold".to_string())])
        );
    } else {
        panic!("Expected paragraph");
    }
}

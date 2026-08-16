use parsley::ast::{Block, Document, Inline};
use parsley::emitters::is_safe_url;

#[test]
fn test_is_safe_url() {
    assert!(is_safe_url("http://example.com"));
    assert!(is_safe_url("https://example.com"));
    assert!(is_safe_url("mxc://matrix.org/123"));
    assert!(is_safe_url("mailto:test@example.com"));

    // Rejected schemes
    assert!(!is_safe_url("javascript:alert(1)"));
    assert!(!is_safe_url("data:text/html,<script>alert(1)</script>"));
    assert!(!is_safe_url("file:///etc/passwd"));
    assert!(!is_safe_url("ftp://example.com"));

    // Control characters in URL
    assert!(!is_safe_url("http://example.com\x00/test"));
    assert!(!is_safe_url("http://ex\x1Fample.com"));
    assert!(!is_safe_url("javascript\x00:alert(1)"));
}

#[test]
fn test_link_scheme_rejection_md_to_html() {
    let doc = Document::from_markdown("[click](javascript:alert(1))");
    let html = doc.to_matrix_html();

    // Should drop the link and just render the inner text
    assert_eq!(html, "<p>click</p>\n");
}

#[test]
fn test_control_char_rejection_md_to_html() {
    let doc = Document::from_markdown("[click](https://ex\x00ample.com)");
    let html = doc.to_matrix_html();

    // Should drop the link and just render the inner text
    assert_eq!(html, "<p>click</p>\n");
}

#[test]
fn test_link_scheme_rejection_html_to_ast() {
    let html = r#"<a href="javascript:alert(1)">click</a>"#;
    let doc = Document::from_matrix_html(html);

    if let Block::Paragraph(inlines) = &doc.blocks[0] {
        assert_eq!(inlines.len(), 1);
        assert_eq!(inlines[0], Inline::Text("click".to_string()));
    } else {
        panic!("Expected paragraph");
    }
}

#[test]
fn test_depth_limit_bailout_markdown() {
    let md = "*".repeat(200) + "hello" + &"*".repeat(200);
    // Should not stack overflow.
    let doc = Document::from_markdown(&md);
    // Due to the depth limit of 64 in optimize_inlines, the nested tree will be truncated
    // or returned as-is at depth 64. But it shouldn't crash.
    assert!(!doc.blocks.is_empty());
}

#[test]
fn test_depth_limit_bailout_html() {
    let html = "<b>".repeat(200) + "hello" + &"</b>".repeat(200);
    // Should not stack overflow.
    let doc = Document::from_matrix_html(&html);
    assert!(!doc.blocks.is_empty());
}

#[test]
fn test_unescape_ordering() {
    let html = r#"<p>&amp;lt;</p>"#;
    let doc = Document::from_matrix_html(html);
    if let Block::Paragraph(inlines) = &doc.blocks[0] {
        assert_eq!(inlines.len(), 1);
        // It should be unescaped to "&lt;", NOT "<"
        assert_eq!(inlines[0], Inline::Text("&lt;".to_string()));
    } else {
        panic!("Expected paragraph");
    }
}

use parsley::ast::Document;
use parsley::slint::SpanStyle;

#[test]
fn test_to_slint_spans_basic() {
    let doc = Document::from_markdown("Hello **world**!");
    let spans = doc.to_slint_spans();

    assert_eq!(spans.len(), 3);

    assert_eq!(spans[0].text, "Hello ");
    assert_eq!(spans[0].style, SpanStyle::default());

    assert_eq!(spans[1].text, "world");
    assert_eq!(
        spans[1].style,
        SpanStyle {
            bold: true,
            ..Default::default()
        }
    );

    assert_eq!(spans[2].text, "!");
    assert_eq!(spans[2].style, SpanStyle::default());
}

#[test]
fn test_to_slint_spans_merging() {
    let doc = parsley::ast::Document {
        blocks: vec![parsley::ast::Block::Paragraph(vec![
            parsley::ast::Inline::Bold(vec![parsley::ast::Inline::Text("Hello".to_string())]),
            parsley::ast::Inline::Bold(vec![parsley::ast::Inline::Text("world".to_string())]),
        ])],
    };
    let spans = doc.to_slint_spans();

    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].text, "Helloworld");
    assert_eq!(
        spans[0].style,
        SpanStyle {
            bold: true,
            ..Default::default()
        }
    );
}

#[test]
fn test_to_slint_spans_nested() {
    let doc = Document::from_markdown("***bold and italic***");
    let spans = doc.to_slint_spans();

    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].text, "bold and italic");
    assert_eq!(
        spans[0].style,
        SpanStyle {
            bold: true,
            italic: true,
            ..Default::default()
        }
    );
}

#[test]
fn test_to_slint_spans_paragraphs() {
    let doc = Document::from_markdown("Para 1\n\nPara 2");
    let spans = doc.to_slint_spans();

    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].text, "Para 1\n\nPara 2");
    assert_eq!(spans[0].style, SpanStyle::default());
}

#[test]
fn test_to_slint_spans_lists() {
    let doc = Document::from_markdown("- One\n- Two");
    let spans = doc.to_slint_spans();

    let text: String = spans.iter().map(|s| s.text.clone()).collect();
    assert_eq!(text, "- One\n- Two");
}

#[test]
fn test_to_slint_spans_code() {
    let doc = Document::from_markdown("`code`");
    let spans = doc.to_slint_spans();

    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].text, "code");
    assert_eq!(
        spans[0].style,
        SpanStyle {
            code: true,
            ..Default::default()
        }
    );
}

#[test]
fn test_to_slint_spans_link() {
    let doc = Document::from_markdown("[link](https://example.com)");
    let spans = doc.to_slint_spans();

    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].text, "link");
    assert_eq!(
        spans[0].style,
        SpanStyle {
            link: Some("https://example.com".to_string()),
            ..Default::default()
        }
    );
}

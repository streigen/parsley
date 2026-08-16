use parsley::{Lexer, Token};

fn lex(input: &str) -> Vec<Token<'_>> {
    Lexer::new(input).tokenize()
}

#[test]
fn empty_input() {
    assert_eq!(lex(""), vec![]);
}

#[test]
fn plain_text() {
    assert_eq!(
        lex("hello"),
        vec![
            Token::Text("hello"),
        ]
    );
}

#[test]
fn plain_text_with_punctuation() {
    assert_eq!(
        lex("hello, world!"),
        vec![
            Token::Text("hello,"),
            Token::Whitespace(" "),
            Token::Text("world!"),
        ]
    );
}

#[test]
fn unicode_text() {
    assert_eq!(
        lex("héllo 世界 😀"),
        vec![
            Token::Text("héllo"),
            Token::Whitespace(" "),
            Token::Text("世界"),
            Token::Whitespace(" "),
            Token::Text("😀"),
        ]
    );
}

// -----------------------------------------------------------------------------
// Whitespace / newlines
// -----------------------------------------------------------------------------

#[test]
fn whitespace_is_grouped() {
    assert_eq!(
        lex("hello     world"),
        vec![
            Token::Text("hello"),
            Token::Whitespace("     "),
            Token::Text("world"),
        ]
    );
}

#[test]
fn tabs_are_whitespace() {
    assert_eq!(
        lex("hello\t\tworld"),
        vec![
            Token::Text("hello"),
            Token::Whitespace("\t\t"),
            Token::Text("world"),
        ]
    );
}

#[test]
fn spaces_and_tabs_are_one_whitespace_token() {
    assert_eq!(
        lex("hello \t  \t world"),
        vec![
            Token::Text("hello"),
            Token::Whitespace(" \t  \t "),
            Token::Text("world"),
        ]
    );
}

#[test]
fn single_newline() {
    assert_eq!(
        lex("hello\nworld"),
        vec![
            Token::Text("hello"),
            Token::Newline,
            Token::Text("world"),
        ]
    );
}

#[test]
fn two_newlines_are_paragraph_break() {
    assert_eq!(
        lex("hello\n\nworld"),
        vec![
            Token::Text("hello"),
            Token::ParagraphBreak,
            Token::Text("world"),
        ]
    );
}

#[test]
fn many_newlines_are_one_paragraph_break() {
    assert_eq!(
        lex("hello\n\n\n\nworld"),
        vec![
            Token::Text("hello"),
            Token::ParagraphBreak,
            Token::Text("world"),
        ]
    );
}

#[test]
fn leading_paragraph_break() {
    assert_eq!(
        lex("\n\nhello"),
        vec![
            Token::ParagraphBreak,
            Token::Text("hello"),
        ]
    );
}

#[test]
fn trailing_paragraph_break() {
    assert_eq!(
        lex("hello\n\n"),
        vec![
            Token::Text("hello"),
            Token::ParagraphBreak,
        ]
    );
}

#[test]
fn newline_between_whitespace() {
    assert_eq!(
        lex("hello \n world"),
        vec![
            Token::Text("hello"),
            Token::Whitespace(" "),
            Token::Newline,
            Token::Whitespace(" "),
            Token::Text("world"),
        ]
    );
}

// -----------------------------------------------------------------------------
// Inline delimiters
// -----------------------------------------------------------------------------

#[test]
fn single_star() {
    assert_eq!(
        lex("*hello*"),
        vec![
            Token::Star,
            Token::Text("hello"),
            Token::Star,
        ]
    );
}

#[test]
fn double_star() {
    assert_eq!(
        lex("**hello**"),
        vec![
            Token::DoubleStar,
            Token::Text("hello"),
            Token::DoubleStar,
        ]
    );
}

#[test]
fn triple_star() {
    assert_eq!(
        lex("***hello***"),
        vec![
            Token::TripleStar,
            Token::Text("hello"),
            Token::TripleStar,
        ]
    );
}

#[test]
fn four_stars() {
    assert_eq!(
        lex("****"),
        vec![
            Token::TripleStar,
            Token::Star,
        ]
    );
}

#[test]
fn underscores() {
    assert_eq!(
        lex("_hello_"),
        vec![
            Token::Underscore,
            Token::Text("hello"),
            Token::Underscore,
        ]
    );
}

#[test]
fn double_underscores() {
    assert_eq!(
        lex("__hello__"),
        vec![
            Token::DoubleUnderscore,
            Token::Text("hello"),
            Token::DoubleUnderscore,
        ]
    );
}

#[test]
fn tildes() {
    assert_eq!(
        lex("~~hello~~"),
        vec![
            Token::DoubleTilde,
            Token::Text("hello"),
            Token::DoubleTilde,
        ]
    );
}

#[test]
fn pipes() {
    assert_eq!(
        lex("||secret||"),
        vec![
            Token::DoublePipe,
            Token::Text("secret"),
            Token::DoublePipe,
        ]
    );
}

#[test]
fn mixed_inline_delimiters() {
    assert_eq!(
        lex("**bold** and _italic_ and ~~strike~~ and ||spoiler||"),
        vec![
            Token::DoubleStar,
            Token::Text("bold"),
            Token::DoubleStar,
            Token::Whitespace(" "),
            Token::Text("and"),
            Token::Whitespace(" "),
            Token::Underscore,
            Token::Text("italic"),
            Token::Underscore,
            Token::Whitespace(" "),
            Token::Text("and"),
            Token::Whitespace(" "),
            Token::DoubleTilde,
            Token::Text("strike"),
            Token::DoubleTilde,
            Token::Whitespace(" "),
            Token::Text("and"),
            Token::Whitespace(" "),
            Token::DoublePipe,
            Token::Text("spoiler"),
            Token::DoublePipe,
        ]
    );
}

// -----------------------------------------------------------------------------
// Characters which may or may not become Markdown syntax later.
// The lexer should tokenize them regardless of context.
// -----------------------------------------------------------------------------

#[test]
fn hash_is_lexed_everywhere() {
    assert_eq!(
        lex("# heading C#"),
        vec![
            Token::Hash,
            Token::Whitespace(" "),
            Token::Text("heading"),
            Token::Whitespace(" "),
            Token::Text("C"),
            Token::Hash,
        ]
    );
}

#[test]
fn greater_than_is_lexed_everywhere() {
    assert_eq!(
        lex("> quote a > b"),
        vec![
            Token::GreaterThan,
            Token::Whitespace(" "),
            Token::Text("quote"),
            Token::Whitespace(" "),
            Token::Text("a"),
            Token::Whitespace(" "),
            Token::GreaterThan,
            Token::Whitespace(" "),
            Token::Text("b"),
        ]
    );
}

#[test]
fn dash_is_lexed_everywhere() {
    assert_eq!(
        lex("- item hello-world"),
        vec![
            Token::Dash,
            Token::Whitespace(" "),
            Token::Text("item"),
            Token::Whitespace(" "),
            Token::Text("hello"),
            Token::Dash,
            Token::Text("world"),
        ]
    );
}

// -----------------------------------------------------------------------------
// Links
// -----------------------------------------------------------------------------

#[test]
fn link_punctuation() {
    assert_eq!(
        lex("[hello](https://example.com)"),
        vec![
            Token::LeftSquareBracket,
            Token::Text("hello"),
            Token::RightSquareBracket,
            Token::LeftBracket,
            Token::Text("https://example.com"),
            Token::RightBracket,
        ]
    );
}

#[test]
fn nested_link_punctuation_is_still_lexical() {
    assert_eq!(
        lex("[hello [world]]"),
        vec![
            Token::LeftSquareBracket,
            Token::Text("hello"),
            Token::Whitespace(" "),
            Token::LeftSquareBracket,
            Token::Text("world"),
            Token::RightSquareBracket,
            Token::RightSquareBracket,
        ]
    );
}

// -----------------------------------------------------------------------------
// Ordered lists
// -----------------------------------------------------------------------------

#[test]
fn ordered_list_markers() {
    assert_eq!(
        lex("1. first\n2. second\n123. third"),
        vec![
            Token::OrderedListMarker("1."),
            Token::Whitespace(" "),
            Token::Text("first"),
            Token::Newline,
            Token::OrderedListMarker("2."),
            Token::Whitespace(" "),
            Token::Text("second"),
            Token::Newline,
            Token::OrderedListMarker("123."),
            Token::Whitespace(" "),
            Token::Text("third"),
        ]
    );
}

#[test]
fn ordered_list_marker_requires_whitespace_after_dot() {
    assert_eq!(
        lex("1.foo 2.bar 123.baz"),
        vec![
            Token::Text("1.foo"),
            Token::Whitespace(" "),
            Token::Text("2.bar"),
            Token::Whitespace(" "),
            Token::Text("123.baz"),
        ]
    );
}

// IMPORTANT: This test is intended to expose the current context bug.
//
// If OrderedListMarker is supposed to mean "lexically saw N. followed by
// whitespace", this test should be changed/removed.
//
// If it is supposed to mean "this is an ordered-list marker", this should fail
// against the current implementation because the lexer has no line/context
// awareness.
#[test]
fn ordered_list_marker_should_not_appear_in_normal_prose() {
    assert_eq!(
        lex("The answer is 1. correct."),
        vec![
            Token::Text("The"),
            Token::Whitespace(" "),
            Token::Text("answer"),
            Token::Whitespace(" "),
            Token::Text("is"),
            Token::Whitespace(" "),
            Token::Text("1."),
            Token::Whitespace(" "),
            Token::Text("correct."),
        ]
    );
}

// -----------------------------------------------------------------------------
// Escapes
// -----------------------------------------------------------------------------

#[test]
fn escaped_star_becomes_literal_text() {
    assert_eq!(
        lex(r"\*hello\*"),
        vec![
            Token::Text("*"),
            Token::Text("hello"),
            Token::Text("*"),
        ]
    );
}

#[test]
fn escaped_markdown_characters_are_not_delimiters() {
    assert_eq!(
        lex(r"\* \_ \~ \| \[ \] \( \) \# \> \-"),
        vec![
            Token::Text("*"),
            Token::Whitespace(" "),
            Token::Text("_"),
            Token::Whitespace(" "),
            Token::Text("~"),
            Token::Whitespace(" "),
            Token::Text("|"),
            Token::Whitespace(" "),
            Token::Text("["),
            Token::Whitespace(" "),
            Token::Text("]"),
            Token::Whitespace(" "),
            Token::Text("("),
            Token::Whitespace(" "),
            Token::Text(")"),
            Token::Whitespace(" "),
            Token::Text("#"),
            Token::Whitespace(" "),
            Token::Text(">"),
            Token::Whitespace(" "),
            Token::Text("-"),
        ]
    );
}

#[test]
fn escaped_backslash_is_literal_backslash() {
    assert_eq!(
        lex(r"\\"),
        vec![
            Token::Text("\\"),
        ]
    );
}

#[test]
fn escaped_backslash_does_not_escape_following_star() {
    assert_eq!(
        lex(r"\\*"),
        vec![
            Token::Text("\\"),
            Token::Star,
        ]
    );
}

#[test]
fn single_backslash_before_non_punctuation_is_literal() {
    assert_eq!(
        lex(r"\hello"),
        vec![
            Token::Text("\\"),
            Token::Text("hello"),
        ]
    );
}

#[test]
fn backslash_before_space_is_literal_backslash() {
    assert_eq!(
        lex("\\ hello"),
        vec![
            Token::Text("\\"),
            Token::Whitespace(" "),
            Token::Text("hello"),
        ]
    );
}

#[test]
fn backslash_before_unicode_is_literal_backslash() {
    assert_eq!(
        lex(r"\😀"),
        vec![
            Token::Text("\\"),
            Token::Text("😀"),
        ]
    );
}

#[test]
fn every_ascii_punctuation_can_be_escaped() {
    let input = r#"\! \" \# \$ \% \& \' \( \) \* \+ \, \- \. \/ \: \; \< \= \> \? \@ \[ \\ \] \^ \_ \` \{ \| \} \~"#;

    let tokens = lex(input);

    // There should be no Markdown delimiter tokens produced by any of these.
    assert!(
        tokens.iter().all(|token| matches!(token, Token::Text(_) | Token::Whitespace(_))),
        "escaped punctuation produced syntax tokens: {tokens:?}"
    );
}

// -----------------------------------------------------------------------------
// Inline code
// -----------------------------------------------------------------------------

#[test]
fn inline_code() {
    assert_eq!(
        lex("hello `world`"),
        vec![
            Token::Text("hello"),
            Token::Whitespace(" "),
            Token::InlineCode("world"),
        ]
    );
}

#[test]
fn empty_inline_code() {
    assert_eq!(
        lex("``"),
        vec![
            Token::InlineCode(""),
        ]
    );
}

#[test]
fn inline_code_can_contain_markdown_characters() {
    assert_eq!(
        lex("`**not bold** [not a link]`"),
        vec![
            Token::InlineCode("**not bold** [not a link]"),
        ]
    );
}

#[test]
fn unclosed_inline_code_becomes_literal_backtick() {
    assert_eq!(
        lex("hello `world"),
        vec![
            Token::Text("hello"),
            Token::Whitespace(" "),
            Token::Text("`"),
            Token::Text("world"),
        ]
    );
}

#[test]
fn inline_code_preserves_unicode() {
    assert_eq!(
        lex("`héllo 世界 😀`"),
        vec![
            Token::InlineCode("héllo 世界 😀"),
        ]
    );
}

#[test]
fn inline_code_preserves_backslashes() {
    assert_eq!(
        lex(r"`\*not escaped inside code`"),
        vec![
            Token::InlineCode(r"\*not escaped inside code"),
        ]
    );
}

// -----------------------------------------------------------------------------
// Fenced code blocks
// -----------------------------------------------------------------------------

#[test]
fn fenced_code_block_without_language() {
    assert_eq!(
        lex("```\nhello\n```"),
        vec![
            Token::CodeBlock {
                language: "",
                code: "hello\n",
            },
        ]
    );
}

#[test]
fn fenced_code_block_with_language() {
    assert_eq!(
        lex("```rust\nfn main() {}\n```"),
        vec![
            Token::CodeBlock {
                language: "rust",
                code: "fn main() {}\n",
            },
        ]
    );
}

#[test]
fn fenced_code_block_with_language_and_spaces() {
    assert_eq!(
        lex("```  rust  \nfn main() {}\n```"),
        vec![
            Token::CodeBlock {
                language: "rust",
                code: "fn main() {}\n",
            },
        ]
    );
}

#[test]
fn fenced_code_block_can_contain_markdown() {
    assert_eq!(
        lex("```text\n**bold**\n[link](url)\n# heading\n```"),
        vec![
            Token::CodeBlock {
                language: "text",
                code: "**bold**\n[link](url)\n# heading\n",
            },
        ]
    );
}

#[test]
fn unclosed_code_block_consumes_rest_of_input() {
    assert_eq!(
        lex("```rust\nfn main() {}"),
        vec![
            Token::CodeBlock {
                language: "rust",
                code: "fn main() {}",
            },
        ]
    );
}

#[test]
fn code_block_followed_by_text() {
    assert_eq!(
        lex("```rust\nfoo\n```bar"),
        vec![
            Token::CodeBlock {
                language: "rust",
                code: "foo\n",
            },
            Token::Text("bar"),
        ]
    );
}

#[test]
fn code_block_is_not_tokenized_internally() {
    assert_eq!(
        lex("```\n**bold** [link] `code`\n```"),
        vec![
            Token::CodeBlock {
                language: "",
                code: "**bold** [link] `code`\n",
            },
        ]
    );
}

// -----------------------------------------------------------------------------
// Delimiter precedence / interactions
// -----------------------------------------------------------------------------

#[test]
fn double_delimiters_take_precedence_over_single_delimiters() {
    assert_eq!(
        lex("** __ ~~ ||"),
        vec![
            Token::DoubleStar,
            Token::Whitespace(" "),
            Token::DoubleUnderscore,
            Token::Whitespace(" "),
            Token::DoubleTilde,
            Token::Whitespace(" "),
            Token::DoublePipe,
        ]
    );
}

#[test]
fn mixed_delimiters() {
    assert_eq!(
        lex("**bold _italic_**"),
        vec![
            Token::DoubleStar,
            Token::Text("bold"),
            Token::Whitespace(" "),
            Token::Underscore,
            Token::Text("italic"),
            Token::Underscore,
            Token::DoubleStar,
        ]
    );
}

#[test]
fn single_pipe_is_text() {
    assert_eq!(
        lex("a|b"),
        vec![
            Token::Text("a"),
            Token::Text("|"),
            Token::Text("b"),
        ]
    );
}

#[test]
fn single_tilde_is_text() {
    assert_eq!(
        lex("a~b"),
        vec![
            Token::Text("a"),
            Token::Text("~"),
            Token::Text("b"),
        ]
    );
}

// -----------------------------------------------------------------------------
// UTF-8 / cursor safety
//
// These are particularly valuable because cursor is a BYTE offset.
// -----------------------------------------------------------------------------

#[test]
fn unicode_before_special_character() {
    assert_eq!(
        lex("😀*hello*"),
        vec![
            Token::Text("😀"),
            Token::Star,
            Token::Text("hello"),
            Token::Star,
        ]
    );
}

#[test]
fn unicode_after_special_character() {
    assert_eq!(
        lex("*😀*"),
        vec![
            Token::Star,
            Token::Text("😀"),
            Token::Star,
        ]
    );
}

#[test]
fn unicode_around_escape() {
    assert_eq!(
        lex("😀\\*世界\\*😀"),
        vec![
            Token::Text("😀"),
            Token::Text("*"),
            Token::Text("世界"),
            Token::Text("*"),
            Token::Text("😀"),
        ]
    );
}

#[test]
fn unicode_around_code() {
    assert_eq!(
        lex("😀`世界`😀"),
        vec![
            Token::Text("😀"),
            Token::InlineCode("世界"),
            Token::Text("😀"),
        ]
    );
}

// -----------------------------------------------------------------------------
// Stateful API
// -----------------------------------------------------------------------------

#[test]
fn tokenize_is_one_shot() {
    let mut lexer = Lexer::new("hello");

    assert_eq!(
        lexer.tokenize(),
        vec![
            Token::Text("hello"),
        ]
    );

    assert_eq!(
        lexer.tokenize(),
        vec![]
    );
}

// -----------------------------------------------------------------------------
// Integration / "real chat message" cases
// -----------------------------------------------------------------------------

#[test]
fn realistic_chat_message() {
    assert_eq!(
        lex(
            "Hey **Alice**!\n\n\
             Here's the code:\n\
             ```rust\n\
             fn main() {\n\
                 println!(\"hello\");\n\
             }\n\
             ```\n\n\
             Check [the docs](https://example.com) and ~~ignore~~ this."
        ),
        vec![
            Token::Text("Hey"),
            Token::Whitespace(" "),
            Token::DoubleStar,
            Token::Text("Alice"),
            Token::DoubleStar,
            Token::Text("!"),
            Token::ParagraphBreak,
            Token::Text("Here's"),
            Token::Whitespace(" "),
            Token::Text("the"),
            Token::Whitespace(" "),
            Token::Text("code:"),
            Token::Newline,
            Token::CodeBlock {
                language: "rust",
                code: "fn main() {\n\
                       println!(\"hello\");\n\
                   }\n",
            },
            Token::ParagraphBreak,
            Token::Text("Check"),
            Token::Whitespace(" "),
            Token::LeftSquareBracket,
            Token::Text("the"),
            Token::Whitespace(" "),
            Token::Text("docs"),
            Token::RightSquareBracket,
            Token::LeftBracket,
            Token::Text("https://example.com"),
            Token::RightBracket,
            Token::Whitespace(" "),
            Token::Text("and"),
            Token::Whitespace(" "),
            Token::DoubleTilde,
            Token::Text("ignore"),
            Token::DoubleTilde,
            Token::Whitespace(" "),
            Token::Text("this."),
        ]
    );
}

// -----------------------------------------------------------------------------
// Fuzz-ish / invariant tests
// -----------------------------------------------------------------------------

#[test]
fn lexer_always_terminates_on_special_characters() {
    let inputs = [
        "*",
        "_",
        "`",
        "[",
        "]",
        "(",
        ")",
        "#",
        ">",
        "-",
        "|",
        "~",
        "\\",
        "\\*",
        "\\\\",
        "||",
        "~~",
        "**",
        "__",
        "```",
        "1.",
        "1. ",
        "\n",
        "\n\n",
        "😀",
        "😀*😀",
        "\\😀",
    ];

    for input in inputs {
        let _ = lex(input);
    }
}
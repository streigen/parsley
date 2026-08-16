#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Token<'a> {
    // --- Inline Tokens ---
    TripleStar,       // ***
    DoubleStar,       // **
    Star,             // *
    TripleUnderscore, // ___
    DoubleUnderscore, // __
    Underscore,       // _
    DoubleTilde,      // ~~
    DoublePipe,       // ||

    // --- Code Tokens ---
    CodeBlock { language: &'a str, code: &'a str },
    InlineCode(&'a str),

    // --- Link Tokens ---
    LeftSquareBracket,  // [
    RightSquareBracket, // ]
    LeftBracket,        // (
    RightBracket,       // )

    // --- Block Tokens ---
    Hash,        // #
    GreaterThan, // >
    Dash,        // -

    OrderedListMarker(&'a str),
    // 1. This
    // 2. Is an
    // 3. Ordered List :D

    // --- Special Characters ---
    ParagraphBreak,      // \n\n+
    Newline,             // \n
    Whitespace(&'a str), // \s+

    // --- Raw Text ---
    Text(&'a str), // abcdeghijklmnopqrstuvwxyz... to be continued
}

impl<'a> Token<'a> {
    pub fn as_str(&self) -> &'a str {
        match self {
            Token::TripleStar => "***",
            Token::DoubleStar => "**",
            Token::Star => "*",
            Token::TripleUnderscore => "___",
            Token::DoubleUnderscore => "__",
            Token::Underscore => "_",
            Token::DoubleTilde => "~~",
            Token::DoublePipe => "||",
            Token::CodeBlock { .. } => "",
            Token::InlineCode(c) => c,
            Token::LeftSquareBracket => "[",
            Token::RightSquareBracket => "]",
            Token::LeftBracket => "(",
            Token::RightBracket => ")",
            Token::Hash => "#",
            Token::GreaterThan => ">",
            Token::Dash => "-",
            Token::OrderedListMarker(m) => m,
            Token::ParagraphBreak => "\n\n",
            Token::Newline => "\n",
            Token::Whitespace(w) => w,
            Token::Text(t) => t,
        }
    }
}

pub struct Lexer<'a> {
    text: &'a str,
    cursor: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, cursor: 0 }
    }

    fn is_start_of_line(&self) -> bool {
        let before = &self.text[..self.cursor];
        let last_newline = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
        before[last_newline..]
            .chars()
            .all(|c| c == ' ' || c == '\t')
    }

    fn rest(&self) -> &'a str {
        &self.text[self.cursor..]
    }

    pub fn tokenize(&mut self) -> Vec<Token<'a>> {
        let mut tokens = Vec::new();

        while !self.rest().is_empty() {
            // Newlines & Paragraph Breaks
            if self.rest().starts_with('\n') {
                let newline_count = self.rest().bytes().take_while(|&b| b == b'\n').count();
                self.cursor += newline_count;
                if newline_count >= 2 {
                    tokens.push(Token::ParagraphBreak);
                } else {
                    tokens.push(Token::Newline);
                }
                continue;
            }

            // Whitespace
            let ws_len = self
                .rest()
                .bytes()
                .take_while(|&b| b == b' ' || b == b'\t')
                .count();
            if ws_len > 0 {
                tokens.push(Token::Whitespace(
                    &self.text[self.cursor..self.cursor + ws_len],
                ));
                self.cursor += ws_len;
                continue;
            }

            // Ordered List Marker (e.g. "1.", "123.")
            let rest = self.rest();
            let digits_len = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
            if digits_len > 0
                && rest.as_bytes().get(digits_len) == Some(&b'.')
                && self.is_start_of_line()
            {
                // Check if the char *after* the dot is a space or tab
                let after_dot_idx = digits_len + 1;
                let after_dot_byte = rest.as_bytes().get(after_dot_idx);

                if after_dot_byte == Some(&b' ') || after_dot_byte == Some(&b'\t') {
                    let start = self.cursor;
                    self.cursor += after_dot_idx; // Consume digits AND the dot (we leave the space for the whitespace token)
                    tokens.push(Token::OrderedListMarker(&self.text[start..self.cursor]));
                    continue;
                }
            }

            // Escape Sequences
            if self.rest().starts_with('\\') {
                if self.rest().len() > 1 {
                    let next_byte = self.rest().as_bytes()[1];
                    // CommonMark only allows escaping ASCII punctuation characters.
                    if next_byte.is_ascii_punctuation() {
                        let start = self.cursor + 1; // start AFTER the backslash
                        self.cursor += 2; // backslash + 1 byte ascii char
                        tokens.push(Token::Text(&self.text[start..self.cursor]));
                        continue;
                    }
                }
            }

            // Code Blocks (```)
            if self.rest().starts_with("```") {
                self.cursor += 3;
                let rest = self.rest();
                let nl_idx = rest.find('\n').unwrap_or(rest.len());
                let language = rest[..nl_idx].trim();
                self.cursor += nl_idx;

                if self.cursor < self.text.len() && self.text[self.cursor..].starts_with('\n') {
                    self.cursor += 1;
                }

                let code_start = self.cursor;
                if let Some(end_idx) = self.rest().find("```") {
                    let code = &self.text[code_start..self.cursor + end_idx];
                    self.cursor += end_idx + 3;
                    tokens.push(Token::CodeBlock { language, code });
                } else {
                    let code = &self.text[code_start..];
                    self.cursor = self.text.len();
                    tokens.push(Token::CodeBlock { language, code });
                }
                continue;
            }

            // Inline Code (`)
            if self.rest().starts_with('`') {
                let start = self.cursor;
                self.cursor += 1;
                if let Some(end_idx) = self.rest().find('`') {
                    let code = &self.text[start + 1..self.cursor + end_idx];
                    self.cursor += end_idx + 1;
                    tokens.push(Token::InlineCode(code));
                } else {
                    self.cursor = start + 1;
                    tokens.push(Token::Text("`"));
                }
                continue;
            }

            // Multi-Character delimiters first
            if self.rest().starts_with("***") {
                self.cursor += 3;
                tokens.push(Token::TripleStar);
                continue;
            }

            if self.rest().starts_with("**") {
                self.cursor += 2;
                tokens.push(Token::DoubleStar);
                continue;
            }

            if self.rest().starts_with("___") {
                self.cursor += 3;
                tokens.push(Token::TripleUnderscore);
                continue;
            }

            if self.rest().starts_with("__") {
                self.cursor += 2;
                tokens.push(Token::DoubleUnderscore);
                continue;
            }

            if self.rest().starts_with("~~") {
                self.cursor += 2;
                tokens.push(Token::DoubleTilde);
                continue;
            }

            if self.rest().starts_with("||") {
                self.cursor += 2;
                tokens.push(Token::DoublePipe);
                continue;
            }

            // Single-Character delimiters
            let next_char = self.rest().chars().next().unwrap();

            let token = match next_char {
                '*' => Some(Token::Star),
                '_' => Some(Token::Underscore),
                '[' => Some(Token::LeftSquareBracket),
                ']' => Some(Token::RightSquareBracket),
                '(' => Some(Token::LeftBracket),
                ')' => Some(Token::RightBracket),
                '#' => Some(Token::Hash),
                '>' => Some(Token::GreaterThan),
                '-' => Some(Token::Dash),
                _ => None,
            };

            if let Some(t) = token {
                self.cursor += 1;
                tokens.push(t);
                continue;
            }

            // --- Fallback: Raw Text ---
            // We fast-forward through all normal characters until the next special delimiter.
            // We use `find` to do this in bulk rather than one-by-one because:
            // 1. It emits complete text blocks ("Hello") instead of fragmented tokens ("H", "e", "l"...), heavily simplifying the parser.
            // 2. It reduces memory overhead by allocating far fewer Token::Text instances.
            // 3. Should be much faster since `find` uses optimized instructions under the hood.
            let start = self.cursor;
            let rest = self.rest();

            let text_len = rest
                .find(|c| {
                    matches!(
                        c,
                        '\n' | ' '
                            | '\t'
                            | '\\'
                            | '*'
                            | '_'
                            | '`'
                            | '['
                            | ']'
                            | '('
                            | ')'
                            | '#'
                            | '>'
                            | '-'
                            | '|'
                            | '~'
                    )
                })
                .unwrap_or(rest.len());

            // If text_len is 0, it means we hit a character like a single `|` or `~`
            // which didn't match the multi-char checks and wasn't in our single-char match.
            // We consume at least 1 character to avoid an infinite loop.
            let consume = if text_len == 0 {
                next_char.len_utf8()
            } else {
                text_len
            };

            self.cursor += consume;
            tokens.push(Token::Text(&self.text[start..self.cursor]));
        }

        tokens
    }
}

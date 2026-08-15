#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Token<'a> {
    // --- Inline Tokens ---
    DoubleStar,         // **
    Star,               // *
    DoubleUnderscore,   // __
    Underscore,         // _
    DoubleTilde,        // ~~
    DoublePipe,         // ||
    
    // --- Code Tokens ---
    TripleBacktick,     // ```
    Backtick,           // `

    // --- Link Tokens ---
    LeftSquareBracket,  // [
    RightSquareBracket, // ]
    LeftBracket,        // (
    RightBracket,       // )

    // --- Block Tokens ---
    Hash,                   // #
    GreaterThan,            // >
    Dash,                   // -
    
    OrderedListMarker(&'a str),      
    // 1. This
    // 2. Is an
    // 3. Ordered List :D

    // --- Special Characters ---
    Newline,                // \n
    Whitespace,             // \s+
    
    // --- Raw Text ---
    Text(&'a str),          // abcdeghijklmnopqrstuvwxyz... to be continued
}

pub struct Lexer<'a> {
    text: &'a str,
    cursor: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, cursor: 0}
    }

    fn rest(&self) -> &'a str {
        &self.text[self.cursor..]
    }

    pub fn tokenize(&mut self)-> Vec<Token<'a>> {
        let mut tokens = Vec::new();
        
        while !self.rest().is_empty() {
            // Newline
            if self.rest().starts_with('\n') {
                self.cursor+=1;
                tokens.push(Token::Newline);
                continue;
            }

            // Whitespace
            let ws_len = self.rest().bytes().take_while(|&b| b == b' ' || b == b'\t').count();
            if ws_len > 0 {
                self.cursor += ws_len;
                tokens.push(Token::Whitespace);
                continue;
            }

            // Ordered List Marker (e.g. "1.", "123.")
            let rest = self.rest();
            let digits_len = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
            if digits_len > 0 && rest.as_bytes().get(digits_len) == Some(&b'.') {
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

            // Multi-Character delimiters first
            if self.rest().starts_with("```") {
                self.cursor += 3;
                tokens.push(Token::TripleBacktick);
                continue;
            }

            if self.rest().starts_with("**") {
                self.cursor += 2;
                tokens.push(Token::DoubleStar);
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
                '*'=>Some(Token::Star),
                '_' => Some(Token::Underscore),
                '`' => Some(Token::Backtick),
                '[' => Some(Token::LeftSquareBracket),
                ']' => Some(Token::RightSquareBracket),
                '(' => Some(Token::LeftBracket),
                ')' => Some(Token::RightBracket),
                '#' => Some(Token::Hash),
                '>' => Some(Token::GreaterThan),
                '-' => Some(Token::Dash),
                _   => None,    
            }

            if let Some(t) = token {
                self.cursor+=1;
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
            
            let text_len = rest.find(|c| matches!(c, 
                '\n' 
                | ' '
                | '\t'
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
            )).unwrap_or(rest.len());

            // If text_len is 0, it means we hit a character like a single `|` or `~` 
            // which didn't match the multi-char checks and wasn't in our single-char match.
            // We consume at least 1 character to avoid an infinite loop.
            let consume = if text_len == 0 { next_char.len_utf8() } else { text_len };

            self.cursor += consume;
            tokens.push(Token::Text(&self.text[start..self.cursor]));
        }

        tokens
    }
}

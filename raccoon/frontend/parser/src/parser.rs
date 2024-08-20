use lexer::lexer::Lexer;
use lexer::source_code::SourceCode;
use lexer::token::{Token, TokenKind};
use crate::declaration::Declaration;
use crate::error::Error;

pub struct Parser<'a> {
    lexer: Lexer<'a>,

    accumulated_tokens: Vec<Token<'a>>,
    accumulated_errors: Vec<Error<'a>>,
    current_position: usize,
    produce_errors: bool
}

impl<'a> Parser<'a> {
    pub fn new(source_code: &'a SourceCode) -> Self {
        let mut lexer = Lexer::new(source_code);
        let mut accumulated_errors = Vec::new();
        let accumulated_tokens = vec![{
            let token_return;
            loop {
                match lexer.lex() {
                    Ok(token) => {
                        token_return = token;
                        break;
                    }
                    Err(err) => {
                        accumulated_errors.push(Error::LexicalError(err));
                    }
                }
            }
            token_return
        }];

        Self {
            lexer,
            accumulated_tokens,
            accumulated_errors,
            current_position: 0,
            produce_errors: true,
        }
    }


    pub(crate) fn next(&mut self) -> &Token<'a> {
        if self.current_position == self.accumulated_tokens.len() -1 {
            let new_token;
            loop {
                match self.lexer.lex() {
                    Ok(token) => {
                        new_token = token;
                        break;
                    }
                    Err(err) => {
                        self.accumulated_errors.push(Error::LexicalError(err));
                    }
                }
            }
            self.accumulated_tokens.push(new_token);
        }
        else if self.current_position >= self.accumulated_tokens.len() {
            panic!("current position is greater than or equal the length of the accumulated tokens")
        }
        self.current_position += 1;
        &self.accumulated_tokens[self.current_position -1]
    }

    pub(crate) fn move_to_significant(&mut self) {
        self.next();
        while !self.peek().is_significant_token() {
            self.next();
        }
    }

    pub(crate) fn next_significant(&mut self) -> &Token<'a> {
        self.move_to_significant();
        self.next()
    }

    fn peek(&self) -> &Token<'a> {
        &self.accumulated_tokens[self.current_position]
    }

    fn peek_back(&self) -> &Token<'a> {
        &self.accumulated_tokens[self.current_position - 1]
    }

    #[must_use]
    pub fn append_error<T>(&mut self, error: Error<'a>) -> Option<T> {
        if self.produce_errors {
            self.accumulated_errors.push(error);
        }
        None
    }

    pub fn parse_program(&mut self) -> Option<Program<'a>> {
        let mut program = Program {
            declarations: Vec::new()
        };

        self.move_to_significant();

        while !matches!(self.peek().token_kind, TokenKind::EndOfFile) {
            println!("{:?}", self.peek());
            self.move_to_significant();
        }

        Some(program)
    }
}

pub struct Program<'a> {
    declarations: Vec<Declaration<'a>>
}

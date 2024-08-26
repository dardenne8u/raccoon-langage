use std::char::decode_utf16;
use lexer::lexer::{Keyword, Lexer};
use lexer::lexer::Keyword::Return;
use lexer::source_code::SourceCode;
use lexer::token::{LiteralConstantType, Token, TokenKind};
use lexer::token::TokenKind::{LiteralConstant, Punctuator};
use crate::abstract_syntax_tree::PositionWrapper;
use crate::declaration::Declaration;
use crate::error::{Context, Error};
use crate::expression::Expression;
use crate::expression::Expression::{IdentifiedExpression, LiteralExpression};
use crate::statement::Statement;
use crate::statement::Statement::ReturnStatement;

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

    pub fn have_error(&mut self) -> bool {
        self.accumulated_errors.len() > 0
    }

    pub fn print_error(&mut self) {
        for error in self.accumulated_errors.clone() {
            println!("{:?}", error);
        }
    }

    pub fn parse_program(&mut self) -> Option<Program<'a>> {
        let mut program = Program {
            declarations: Vec::new()
        };


        while !matches!(self.peek().token_kind, TokenKind::EndOfFile) {
            if self.peek().token_kind == TokenKind::Keyword(Keyword::Return) {
                let start = self.peek().position_range.start.clone();
                self.move_to_significant();

                match self.peek().clone().token_kind {
                    LiteralConstant(constantType) => {
                        match constantType {
                            LiteralConstantType::Integer(val) => {

                            }
                            _ => {
                                let _ : Option<&str> = self.append_error(Error::UnexpectedToken {
                                    context: Context::Program,
                                    found_token: self.peek().clone(),
                                    source_code: self.lexer.source_code,
                                });
                                continue;
                            }
                        }
                    }
                    _ => {
                        let _ : Option<&str> = self.append_error(Error::UnexpectedToken {
                            context: Context::Program,
                            found_token: self.peek().clone(),
                            source_code: self.lexer.source_code,
                        });
                        continue;
                    }
                }

                self.move_to_significant();
                if self.peek().token_kind == Punctuator(';') {
                    let end = self.peek().position_range.end.clone();



                    let statement = ReturnStatement {
                        expression: PositionWrapper{
                            position: start..end,
                            value: LiteralExpression(
                                match self.peek_back().clone().token_kind {
                                    LiteralConstant(constantType) => constantType,
                                    _ => LiteralConstantType::Integer("-1")
                                }
                            ),
                        }
                    };
                    program.declarations.push(statement);
                }
            }
            self.move_to_significant();
        }

        Some(program)
    }

    pub fn parse_expression(&mut self) -> Result<Expression, Error> {
        let mut expression: Expression = Default::default();
        while self.peek().token_kind != Punctuator(';') {
            let token = self.peek();

            match token.clone().token_kind {
                TokenKind::Identifier => {
                    expression = IdentifiedExpression {
                        identifier: PositionWrapper{
                            position: token.clone().position_range,
                            value: token.clone().lexeme.parse().unwrap()
                        }
                    }
                }
                LiteralConstant(constant) => {
                    expression = LiteralExpression(constant)
                }
                Punctuator(char) => {

                }
                TokenKind::EndOfFile => {}
                _ => {}
            }

            self.move_to_significant();
        }
        Ok(expression)
    }


}

#[derive(Debug)]
pub struct Program<'a> {
    declarations: Vec<Statement<'a>>
}

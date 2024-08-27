use crate::abstract_syntax_tree;
use crate::abstract_syntax_tree::{BinaryOperator, PositionWrapper};
use crate::error::Error;
use crate::expression::Expression;
use crate::expression::Expression::{BinaryExpression, IdentifiedExpression, LiteralExpression};
use crate::statement::Statement;
use crate::statement::Statement::{ReturnStatement, VariableDeclarationStatement};
use lexer::lexer::Keyword::{Const, Return, Var, VariableType};
use lexer::lexer::Lexer;
use lexer::source_code::SourceCode;
use lexer::token::TokenKind::{Keyword, LiteralConstant, Punctuator};
use lexer::token::{Token, TokenKind};

pub struct Parser<'a> {
    lexer: Lexer<'a>,

    accumulated_tokens: Vec<Token<'a>>,
    accumulated_errors: Vec<Error<'a>>,
    current_position: usize,
    produce_errors: bool,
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
        if self.current_position == self.accumulated_tokens.len() - 1 {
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
        } else if self.current_position >= self.accumulated_tokens.len() {
            panic!("current position is greater than or equal the length of the accumulated tokens")
        }
        self.current_position += 1;
        &self.accumulated_tokens[self.current_position - 1]
    }

    pub(crate) fn move_to_significant(&mut self) {
        self.next();
        while !self.peek().is_significant_token() {
            self.next();
        }
    }

    // pub(crate) fn next_significant(&mut self) -> &Token<'a> {
    //     self.move_to_significant();
    //     self.next()
    // }

    fn peek(&self) -> &Token<'a> {
        &self.accumulated_tokens[self.current_position]
    }

    // fn peek_back(&self) -> &Token<'a> {
    //     &self.accumulated_tokens[self.current_position - 1]
    // }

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
            declarations: Vec::new(),
        };

        while !matches!(self.peek().token_kind, TokenKind::EndOfFile) {
            if self.peek().token_kind == TokenKind::Keyword(Return) {
                self.move_to_significant();
                let mut expression = Default::default();

                while !matches!(self.peek().token_kind, Punctuator(';')) {
                    match self.peek().clone().token_kind {
                        TokenKind::Identifier => {
                            expression = IdentifiedExpression {
                                identifier: PositionWrapper {
                                    position: Default::default(),
                                    value: self.peek().lexeme.parse().unwrap(),
                                },
                            }
                        }
                        LiteralConstant(value) => {
                            expression = LiteralExpression(value);
                        }
                        Punctuator(value) => {
                            self.move_to_significant();
                            let next_token = self.peek();
                            let rexpression = match next_token.clone().token_kind {
                                LiteralConstant(value) => LiteralExpression(value),
                                _ => Default::default(),
                            };

                            expression = BinaryExpression {
                                left: Box::new(PositionWrapper {
                                    position: Default::default(),
                                    value: expression,
                                }),
                                operator: PositionWrapper {
                                    position: Default::default(),
                                    value: match value {
                                        '+' => BinaryOperator::Add,
                                        '-' => BinaryOperator::Subtract,
                                        '*' => BinaryOperator::Asterisk,
                                        '/' => BinaryOperator::Slash,
                                        _ => BinaryOperator::Add,
                                    },
                                },
                                right: Box::new(PositionWrapper {
                                    position: Default::default(),
                                    value: rexpression,
                                }),
                            }
                        }
                        _ => {}
                    }

                    self.move_to_significant();
                }

                let statement = ReturnStatement {
                    expression: PositionWrapper {
                        position: Default::default(),
                        value: expression,
                    },
                };

                program.declarations.push(statement);
            } else if self.peek().token_kind == Keyword(Var)
                || self.peek().token_kind == Keyword(Const)
            {
                self.move_to_significant();

                if self.peek().token_kind != TokenKind::Identifier {
                    // Error identifier expected
                    continue;
                }
                let name: String = self.peek().lexeme.parse().unwrap();

                self.move_to_significant();
                if self.peek().token_kind != Punctuator(':') {
                    // Error token unexpected
                    continue;
                }

                self.move_to_significant();
                if self.peek().token_kind != Keyword(VariableType) {
                    // Error type not declared
                    continue;
                }
                let lexeme: String = self.peek().lexeme.parse().unwrap();
                let variable_type = match lexeme.as_str() {
                    "int" => abstract_syntax_tree::VariableType::Integer,
                    "float" => abstract_syntax_tree::VariableType::Float,
                    "double" => abstract_syntax_tree::VariableType::Double,
                    _ => {
                        // Unexpected variable type
                        continue;
                    }
                };

                self.move_to_significant();
                if self.peek().token_kind != Punctuator('=') {
                    // Error assignation expected
                    continue;
                }

                self.move_to_significant();
                let mut expression: Expression = Default::default();
                while !matches!(self.peek().token_kind, Punctuator(';')) {
                    match self.peek().clone().token_kind {
                        TokenKind::Identifier => {
                            expression = IdentifiedExpression {
                                identifier: PositionWrapper {
                                    position: Default::default(),
                                    value: self.peek().lexeme.parse().unwrap(),
                                },
                            }
                        }
                        LiteralConstant(value) => {
                            expression = LiteralExpression(value);
                        }
                        Punctuator(value) => {
                            self.move_to_significant();
                            let next_token = self.peek();
                            let rexpression = match next_token.clone().token_kind {
                                LiteralConstant(value) => LiteralExpression(value),
                                _ => Default::default(),
                            };

                            expression = BinaryExpression {
                                left: Box::new(PositionWrapper {
                                    position: Default::default(),
                                    value: expression,
                                }),
                                operator: PositionWrapper {
                                    position: Default::default(),
                                    value: match value {
                                        '+' => BinaryOperator::Add,
                                        '-' => BinaryOperator::Subtract,
                                        '*' => BinaryOperator::Asterisk,
                                        '/' => BinaryOperator::Slash,
                                        _ => BinaryOperator::Add,
                                    },
                                },
                                right: Box::new(PositionWrapper {
                                    position: Default::default(),
                                    value: rexpression,
                                }),
                            }
                        }
                        _ => {}
                    }

                    self.move_to_significant();
                }

                let statement = VariableDeclarationStatement {
                    identifier: PositionWrapper {
                        position: Default::default(),
                        value: name,
                    },

                    variable_type: PositionWrapper {
                        position: Default::default(),
                        value: variable_type,
                    },
                    expression: PositionWrapper {
                        position: Default::default(),
                        value: expression,
                    },
                };
                program.declarations.push(statement);
            }
            self.move_to_significant();
        }

        Some(program)
    }
}

#[derive(Debug)]
pub struct Program<'a> {
    pub declarations: Vec<Statement<'a>>,
}

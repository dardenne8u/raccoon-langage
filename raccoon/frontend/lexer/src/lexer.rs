use std::collections::HashMap;
use std::iter::Peekable;
use std::str::CharIndices;

use lazy_static::lazy_static;

use crate::error::Error;
use crate::source_code::{SourceCode, SourcePosition};
use crate::token::{LiteralConstantType, Token, TokenKind};
use crate::token::TokenKind::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Keyword {
    Return,
    Function,
    While,
    For,
    Var,
    Const,
    VariableType,


}

lazy_static! {
    static ref KEYWORD: HashMap<&'static str, Keyword> = {
        let mut map = HashMap::new();
        map.insert("return", Keyword::Return);
        map.insert("f", Keyword::Function);
        map.insert("while", Keyword::While);
        map.insert("for", Keyword::For);
        map.insert("var", Keyword::Var);
        map.insert("const", Keyword::Const);
        map.insert("int", Keyword::VariableType);
        map.insert("float", Keyword::VariableType);
        map.insert("double", Keyword::VariableType);
        map
    };

    static ref PUNCTUATOR: Vec<char> = {
        vec![
            '(',')','[',']','{','}',';',',',':','-','=','+'
        ]
    };
}

pub struct Lexer<'a> {
    pub source_code: &'a SourceCode,
    pub chars: Peekable<CharIndices<'a>>,
    pub current_position: SourcePosition,
}

impl<'a> Lexer<'a> {
    pub fn new(source_code: &'a SourceCode) -> Self {
        Self {
            source_code: source_code.clone(),
            chars: source_code.source_code.char_indices().peekable(),
            current_position: Default::default(),
        }
    }

    fn next(&mut self) -> Option<(usize, char)> {
        let next = self.chars.next();

        match next {
            Some(char) => {
                if char.1 == '\n' {
                    self.current_position.line += 1;
                    self.current_position.column = 1;
                } else {
                    self.current_position.column += 1;
                }
            }
            _ => {}
        }
        next
    }

    fn peek(&mut self) -> char {
        match self.chars.peek() {
            Some(char) => char.1,
            None => char::default()
        }
    }

    pub fn lex(&mut self) -> Result<Token<'a>, Error<'a>> {
        let begin_position = self.current_position;
        let mut char = self.peek();
        let mut word = String::new();
        let result :Result<Token<'a>, Error<'a>>;

        if char == '\n' {
            self.next();
            char = self.peek();
        }

        if char == char::default() {
            result = Ok(Token {
                    token_kind: EndOfFile,
                    position_range: begin_position..self.current_position,
                    lexeme: "EOF"
            });
        }
        else if char == ' ' {
            while self.peek() == ' ' {
                self.next();
            }
            result = Ok(Token {
                token_kind: Space,
                position_range: begin_position..self.current_position,
                lexeme: " "
            });
        }
        else if char == '/' {
            self.next();
            if self.peek() == '/' {
                while self.peek() != '\n' {
                    self.next();
                }

                result = Ok(Token {
                    token_kind: Comment,
                    position_range: begin_position..self.current_position,
                    lexeme: ""
                });
            } else if self.peek() == '*' {
                let mut in_comment = true;

                while in_comment && self.peek() != char::default() {
                    if self.peek() == '*' {
                        self.next();
                        if self.peek() == '/' {
                            in_comment = false;
                        }
                    }
                    self.next();

                }

                if in_comment && self.peek() == char::default() {
                    result = Err(Error::UnterminatedMultilineComment {
                        multiline_comment_position: begin_position,
                        source_reference: self.source_code,
                    });
                }
                else {
                    result = Ok(Token {
                        token_kind: TokenKind::Comment,
                        position_range: begin_position..self.current_position,
                        lexeme: char.to_string().leak()
                    })
                }
            }
            else {
                result = Ok(Token {
                    token_kind: TokenKind::Punctuator(char),
                    position_range: begin_position..self.current_position,
                    lexeme: char.to_string().leak()
                });
            }

        }
        else if PUNCTUATOR.contains(&char) {
            self.next();
            result = Ok(Token{
                token_kind: Punctuator(char),
                position_range: begin_position..self.current_position,
                lexeme: char.to_string().leak()
            });
        }
        else if char.is_digit(10) {
            while self.peek().is_digit(10) || self.peek() == '.' {
                word.push(self.peek());
                self.next();
            }

            if word.contains('.') {
                result = Ok(Token {
                    token_kind: LiteralConstant(LiteralConstantType::Float(word.leak(),
                        )),
                    position_range: begin_position..self.current_position,
                    lexeme: ""
                });
            }
            else {
                result = Ok(Token {
                    token_kind: LiteralConstant(LiteralConstantType::Integer(word.leak())),
                    position_range: begin_position..self.current_position,
                    lexeme: ""
                });
            }

        }
        else {
            while self.peek() != ' ' && self.peek() != '\n' && self.peek() != char::default() && !PUNCTUATOR.contains(&self.peek()){
                word.push(self.peek());
                self.next();
            }
            if KEYWORD.contains_key(&word.as_str()) {
                result = Ok(Token {
                    token_kind: Keyword(KEYWORD.get(&word.as_str()).unwrap().clone()),
                    position_range: begin_position..self.current_position,
                    lexeme: word.leak()
                });
            }
            else {
                result = Ok(Token {
                    token_kind: Identifier,
                    position_range: begin_position..self.current_position,
                    lexeme: word.leak()
                });
            }
        }


        result
    }
}


#[derive(Debug)]
pub enum Token {
    Keywords(String),
    Identifiers(String),
    Operators(String),
    Separators(String),
    None
}

const OPERATORS: [&str; 11] = [
    "+", "-", "*",
    "^", "/", "//",
    "%", "&&", "||",
    "!", "="
];

const SEPARATORS: [&str; 11] = [
    ",",";","{"
    ,"}","(",")"
    ,"[","]", "\"",
    "'", ":"
];

const KEYWORDS: [&str; 16] = [
    "for", "while", "if",
    "class", "f", "var",
    "const", "static", "int",
    "bigint", "unt", "bigunt",
    "bool", "float", "double",
    "char"
];

pub struct Tokenizer {
    content: String,
    tokens : Vec<Token>,
    buffer : String,
    check_valide: bool
}

impl Tokenizer {


    pub fn new(content: String) -> Tokenizer {
        Tokenizer{
            content,
            tokens: Vec::new(),
            buffer: String::new(),
            check_valide: false
        }
    }

    fn check_keywords(mut self, char: &str) -> Self {
        self.check_valide = KEYWORDS.contains(&self.buffer.as_str())
            && (self.buffer.as_str() != "f" || char == " ");

        if self.check_valide {
            self.tokens.push(Token::Keywords(self.buffer));
            self.buffer = String::new();
        }

        self
    }

    fn check_buffer(mut self) -> Self {
        if self.buffer != "" {
            self.tokens.push(Token::Identifiers(self.buffer));
            self.buffer = String::new();
        }
        self
    }

    fn check_separators(mut self, char: &str) -> Self {
        self.check_valide = SEPARATORS.contains(&char);
        if self.check_valide {
            self = self.check_buffer();
            self.tokens.push(Token::Separators(String::from(char)));
        }
        self
    }
    fn check_operators(mut self, char: &str) -> Self{
        self.check_valide = OPERATORS.contains(&char);
        if self.check_valide {
            self = self.check_buffer();
            self.tokens.push(Token::Operators(String::from(char)));
        }
        self
    }

    fn check_identifier(mut self, char: &str) -> Self {
        self.check_valide = self.buffer != "" && char == " ";

        if self.check_valide {
            self.tokens.push(Token::Identifiers(self.buffer));
            self.buffer = String::new();
        }

        self
    }

    pub fn tokenize(mut self) -> Vec<Token> {
        let content = self.content.clone();
        for char in content.split("") {
            self = self.check_keywords(char);
            if self.check_valide { continue; }
            self.check_valide = false;

            self = self.check_operators(char);
            if self.check_valide { continue; }
            self.check_valide = false;

            self = self.check_separators(char);
            if self.check_valide { continue; }
            self.check_valide = false;

            self = self.check_identifier(char);
            if self.check_valide { continue; }
            self.check_valide = false;

            self.buffer.push_str(char);
            self.buffer = String::from(self.buffer.trim());
        }


        self.tokens
    }
}

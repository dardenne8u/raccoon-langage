enum Statement {
    Start,
    Slash,
    SingleLineComment,
    MultiLineComment,
    Star,
    InString,
    AntiSlashString
}


pub struct CommentRemover {
    state:  Statement,
    content: String
}

impl CommentRemover {
    /// Create a CommentRemover
    /// state = Statement::Start
    /// content = String::new()
    pub fn new() -> CommentRemover {
        CommentRemover{state:Statement::Start, content:String::new()}
    }

    /// Match to make some action when statement is Start
    fn start_process(mut self, char : &str) -> Self {
        match char {
            "/" => self.state = Statement::Slash,
            "\"" => {
                self.state = Statement::InString;
                self.content.push_str(char);
            },
            _ => self.content.push_str(char)
        }
        self
    }

    /// Match to make some action when statement is Slash
    fn slash_process(mut self, char : &str) -> Self {
        match char {
            "/" => self.state = Statement::SingleLineComment,
            "*" => self.state = Statement::MultiLineComment,
            _ => {
                self.state = Statement::Start;
                self.content.push_str("/");
                self.content.push_str(char);
            }
        }
        self
    }

    /// Match to make some action when statement in SingleLineComment
    fn single_line_process(mut self, char: &str) -> Self {
        match char {
            "\n" => self.state = Statement::Start,
            _ => {}
        }

        self
    }

    /// Match to make some action when statement in MultiLineComment
    fn multi_line_process(mut self, char: &str) -> Self {
        match char {
            "*" => self.state = Statement::Star,
            _ => {}
        }

        self
    }

    /// Match to make some action when statement in Star
    fn star_process(mut self, char: &str) -> Self {
        match char {
            "/" => self.state = Statement::Start,
            "*" => {},
            _ => self.state = Statement::MultiLineComment
        }
        self
    }

    /// Match to make some action when statement in InString
    fn in_string_process(mut self, char: &str) -> Self {
        match char {
            "\"" => self.state = Statement::Start,
            "\\" => self.state = Statement::AntiSlashString,
            _ => {}
        }
        self.content.push_str(char);

        self
    }

    /// Match to make some action when statement in AntiSlashString
    fn anti_slash_string_process(mut self, char: &str) -> Self {
        self.state = Statement::InString;
        self.content.push_str(char);
        self
    }

    /// Function to remove all comments in a racoon file
    /// A comment was categorized by :
    ///  - "// comment" = single line comment
    ///  - "/* comment */" = multi line comment
    pub fn remove_comments(mut self, content : String) -> String {
        self.state = Statement::Start;
        self.content = String::new();

        for char in content.split("") {
            self = match self.state {
                Statement::Start => self.start_process(char),
                Statement::Slash => self.slash_process(char),
                Statement::Star => self.star_process(char),
                Statement::InString => self.in_string_process(char),
                Statement::AntiSlashString => self.anti_slash_string_process(char),
                Statement::MultiLineComment => self.multi_line_process(char),
                Statement::SingleLineComment => self.single_line_process(char),
                _ => panic!("Statement not recognized!")
            }
        }

        self.content
    }
}

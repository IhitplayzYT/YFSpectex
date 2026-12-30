use indexmap::IndexMap;
use serde::Deserialize;
use std::fs;
use std::path::Path;

/// The formal spec
#[derive(Debug, Clone, Deserialize)]
pub struct Spec {
    pub module: String,
    pub target: Target,
    pub constructor: Constructor,
    #[serde(default)]
    pub state: IndexMap<String, StateField>,
    #[serde(default)]
    pub invariants: Vec<String>,
    pub operations: IndexMap<String, Operation>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Target { pub rust_type: String }

#[derive(Debug, Clone, Deserialize)]
pub struct Constructor { pub rust: String }

#[derive(Debug, Clone, Deserialize)]
pub struct StateField {
    #[serde(rename = "type")]
    pub rust_type: String,
    pub initial: serde_yaml::Value,
    #[serde(default)]
    pub observe: Option<String>, // For getter/setter method access
}

#[derive(Debug, Clone, Deserialize)]
pub struct Operation {
    #[serde(default)]
    pub rust_method: Option<String>, // If no method name provided the yml operation name wqill be taken
    #[serde(default)]
    pub args: IndexMap<String, String>,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub ensures: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ParsedSpec {
    pub spec: Spec,
    pub invars: Vec<Rule>,
    pub ops: IndexMap<String, ParsedOperation>,
}

#[derive(Debug, Clone)]
pub struct ParsedOperation {
    pub rust_method: String,
    pub args: IndexMap<String, String>,
    pub requires: Vec<Rule>,
    pub ensures: Vec<Rule>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Rule {
    Bool(bool),
    Integer(i64),
    Name(String),
    Old(Box<Rule>),
    Unary {op: UnaryOp,value: Box<Rule>},
    Binary {op: BinaryOp,left: Box<Rule>,right: Box<Rule>},
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Not,
    Neg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Or,
    And,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

#[derive(Debug)]
pub enum SpecError {
    Io(std::io::Error),
    Yaml(serde_yaml::Error),
    Rule { location: String, message: String },
    EmptyOperations,
}

impl std::fmt::Display for SpecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "Couldn't read spec: {error}"),
            Self::Yaml(error) => write!(f, "Invalid spec: {error}"),
            Self::Rule { location, message } => write!(f, "Invalid rule at {location}: {message}"),
            Self::EmptyOperations => write!(f, "Spec must have atleast 1 operation"),
        }
    }
}
impl std::error::Error for SpecError {}
impl From<std::io::Error> for SpecError { fn from(value: std::io::Error) -> Self { Self::Io(value)} }
impl From<serde_yaml::Error> for SpecError { fn from(value: serde_yaml::Error) -> Self {Self::Yaml(value)} }

pub fn load(path: impl AsRef<Path>) -> Result<ParsedSpec, SpecError> {
    let contents = fs::read_to_string(path)?;
    parse(&contents)
}

pub fn parse(yaml: &str) -> Result<ParsedSpec, SpecError> {
    let spec: Spec = serde_yaml::from_str(yaml)?;
    if spec.operations.is_empty() { return Err(SpecError::EmptyOperations); }
    let invars = parse_rules(&spec.invariants, "invariants")?;
    let ops = spec.operations.iter().map(|(name, op)| {
            let loc = format!("operations.{name}");
            Ok((name.clone(),ParsedOperation {rust_method: op.rust_method.clone().unwrap_or_else(|| name.clone()),args: op.args.clone(),requires: parse_rules(&op.requires, &format!("{loc}.requires"))?,ensures: parse_rules(&op.ensures, &format!("{loc}.ensures"))?}))
        }).collect::<Result<_, SpecError>>()?;
    Ok(ParsedSpec {spec,invars,ops})
}

fn parse_rules(expressions: &[String], location: &str) -> Result<Vec<Rule>, SpecError> {
    expressions.iter().enumerate().map(|(i,expr)| {RuleParser::new(expr).parse().map_err(|message| SpecError::Rule {location: format!("{location}[{}]", i + 1),message})}).collect() 
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Name(String),
    Integer(i64),
    True,
    False,
    Old,
    LParen,
    RParen,
    Comma,
    Op(BinaryOp),
    Not,
    Minus,
    Invalid(String),
    End,
}

struct RuleParser<'a> {
    source: &'a str,
    cursor: usize,
    token: Token,
}

impl<'a> RuleParser<'a> {
    /// Init a new rule parser
    fn new(source: &'a str) -> Self {
        let mut parser = Self {source,cursor: 0,token: Token::End};
        parser.advance();
        parser
    }

    /// Parse the spec doc
    fn parse(mut self) -> Result<Rule, String> {
        let rule = self.expression(0)?;
        if self.token != Token::End { return Err(format!("Unexpected token {:?} expecteed EOF", self.token)); }
        Ok(rule)
    }

    fn expression(&mut self, min_precedence: u8) -> Result<Rule, String> {
        let mut left = match self.take() {
            Token::True => Rule::Bool(true),
            Token::False => Rule::Bool(false),
            Token::Integer(x) => Rule::Integer(x),
            Token::Name(x) => Rule::Name(x),
            Token::Old => {
                self.expect(Token::LParen)?;
                let x = self.expression(0)?;
                if self.token == Token::Comma {return Err("old() accepts one expr".into());}
                self.expect(Token::RParen)?;
                Rule::Old(Box::new(x))
            }
            Token::Not => Rule::Unary {op: UnaryOp::Not,value: Box::new(self.expression(7)?)},
            Token::Minus => Rule::Unary {op: UnaryOp::Neg,value: Box::new(self.expression(7)?)},
            Token::LParen => {
                let value = self.expression(0)?;
                self.expect(Token::RParen)?;
                value
            }
            Token::Invalid(message) => return Err(message),
            token => return Err(format!("Expected val, found {token:?}")),
        };

        loop {
            let op = match &self.token {
                Token::Op(op) => *op,
                Token::Minus => BinaryOp::Subtract,
                _ => break,
            };
            let precedence = precedence(op);
            if precedence < min_precedence { break; }
            self.advance();
            let right = self.expression(precedence + 1)?;
            left = Rule::Binary {op,left: Box::new(left),right: Box::new(right)};
        }
        Ok(left)
    }

    fn expect(&mut self, expected: Token) -> Result<(), String> {
        if self.token != expected { return Err(format!("Expected {expected:?}, Found {:?}", self.token)); }
        self.advance();
        Ok(())
    }

    fn take(&mut self) -> Token {
        let curr = self.token.clone();
        self.advance();
        curr 
    }

    fn advance(&mut self) {
        let bytes = self.source.as_bytes();
        // Skip whitespace
        while self.cursor < bytes.len() && bytes[self.cursor].is_ascii_whitespace() { self.cursor += 1; }
        if self.cursor >= bytes.len() {
            self.token = Token::End;
            return;
        }
        // Parse operator
        let rest = &self.source[self.cursor..];
        for (text, token) in [("||", Token::Op(BinaryOp::Or)),("&&", Token::Op(BinaryOp::And)),("==", Token::Op(BinaryOp::Equal)),("!=", Token::Op(BinaryOp::NotEqual)),("<=", Token::Op(BinaryOp::LessEqual)),(">=", Token::Op(BinaryOp::GreaterEqual))] {
            if rest.starts_with(text) {
                self.cursor += text.len();
                self.token = token;
                return;
            }
        }
        let byte = bytes[self.cursor];
        // Parse number 
        if byte.is_ascii_digit() {
            let st = self.cursor;
            while self.cursor < bytes.len() && bytes[self.cursor].is_ascii_digit() { self.cursor += 1; }
            self.token = self.source[st..self.cursor].parse::<i64>().map(Token::Integer).unwrap_or_else(|_| Token::Invalid("Integer literal out of range".into()));
            return;
        }
        // Match str 
        if byte.is_ascii_alphabetic() || byte == b'_' {
            let st = self.cursor;
            while self.cursor < bytes.len() && (bytes[self.cursor].is_ascii_alphanumeric() || bytes[self.cursor] == b'_') { self.cursor += 1; }
            self.token = match &self.source[st..self.cursor] {
                "true" => Token::True,
                "false" => Token::False,
                "old" => Token::Old,
                name => Token::Name(name.to_owned()),
            };
            return;
        }
        self.cursor += 1;

        self.token = match byte {
            b'(' => Token::LParen,
            b')' => Token::RParen,
            b',' => Token::Comma,
            b'!' => Token::Not,
            b'-' => Token::Minus,
            b'<' => Token::Op(BinaryOp::Less),
            b'>' => Token::Op(BinaryOp::Greater),
            b'+' => Token::Op(BinaryOp::Add),
            b'*' => Token::Op(BinaryOp::Multiply),
            b'/' => Token::Op(BinaryOp::Divide),
            b'%' => Token::Op(BinaryOp::Remainder),
            _ if byte.is_ascii() => { Token::Invalid(format!("unexpected character {:?}", byte as char)) }
            _ => {
                self.cursor -= 1;
                let character = self.source[self.cursor..].chars().next().expect("cursor is in range");
                self.cursor += character.len_utf8();
                Token::Invalid(format!("unexpected character {character:?}"))
            }
        };
    }
}

fn precedence(op: BinaryOp) -> u8 {
    match op {
        BinaryOp::Or => 1,
        BinaryOp::And => 2,
        BinaryOp::Equal | BinaryOp::NotEqual | BinaryOp::Less | BinaryOp::LessEqual | BinaryOp::Greater | BinaryOp::GreaterEqual => 3,
        BinaryOp::Add | BinaryOp::Subtract => 4,
        BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Remainder => 5,
    }
}

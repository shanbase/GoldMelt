use crate::lexer::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub imports: Vec<Import>,
    pub functions: Vec<Function>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Import {
    pub name: String,
    pub alias: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub name: String,
    pub parameters: Vec<Parameter>,
    pub return_type: Type,
    pub body: Vec<Statement>,
    /// True for native package declarations: signature only, no Gold body.
    /// Calls link against a symbol exported by a compiled Rust/C library.
    pub native: bool,
    pub span: Span,
    /// Documentation from `///` lines immediately above the declaration.
    pub doc: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    I64,
    F64,
    Bool,
    Str,
    ArrayI64,
    ArrayF64,
    ArrayBool,
    ArrayStr,
    MapStrI64,
    MapStrF64,
    MapStrBool,
    MapStrStr,
    Unit,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub kind: StatementKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StatementKind {
    Let {
        name: String,
        annotation: Option<Type>,
        value: Expression,
    },
    Assign {
        name: String,
        value: Expression,
    },
    IndexAssign {
        array: Expression,
        index: Expression,
        value: Expression,
    },
    Return(Option<Expression>),
    Print(Vec<Expression>),
    If {
        condition: Expression,
        then_body: Vec<Statement>,
        else_body: Vec<Statement>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    ForRange {
        variable: String,
        start: Expression,
        end: Expression,
        /// True for `start..=end` (inclusive end); false for `start..end`.
        inclusive: bool,
        body: Vec<Statement>,
    },
    ForEach {
        variable: String,
        iterable: Expression,
        body: Vec<Statement>,
    },
    Break,
    Continue,
    Expr(Expression),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExpressionKind {
    Integer(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Array(Vec<Expression>),
    Map(Vec<(Expression, Expression)>),
    Name(String),
    Index {
        array: Box<Expression>,
        index: Box<Expression>,
    },
    Unary {
        op: UnaryOp,
        value: Box<Expression>,
    },
    Binary {
        left: Box<Expression>,
        op: BinaryOp,
        right: Box<Expression>,
    },
    Call {
        name: String,
        arguments: Vec<Expression>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Negate,
    Not,
    BitNot,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    In,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    ShiftLeft,
    ShiftRight,
}

impl Type {
    pub fn source_name(self) -> &'static str {
        match self {
            Type::I64 => "i64",
            Type::F64 => "f64",
            Type::Bool => "bool",
            Type::Str => "str",
            Type::ArrayI64 => "[i64]",
            Type::ArrayF64 => "[f64]",
            Type::ArrayBool => "[bool]",
            Type::ArrayStr => "[str]",
            Type::MapStrI64 => "{str: i64}",
            Type::MapStrF64 => "{str: f64}",
            Type::MapStrBool => "{str: bool}",
            Type::MapStrStr => "{str: str}",
            Type::Unit => "unit",
        }
    }

    pub fn array_element(self) -> Option<Type> {
        match self {
            Type::ArrayI64 => Some(Type::I64),
            Type::ArrayF64 => Some(Type::F64),
            Type::ArrayBool => Some(Type::Bool),
            Type::ArrayStr => Some(Type::Str),
            _ => None,
        }
    }

    pub fn array_of(element: Type) -> Option<Type> {
        match element {
            Type::I64 => Some(Type::ArrayI64),
            Type::F64 => Some(Type::ArrayF64),
            Type::Bool => Some(Type::ArrayBool),
            Type::Str => Some(Type::ArrayStr),
            _ => None,
        }
    }

    pub fn map_value(self) -> Option<Type> {
        match self {
            Type::MapStrI64 => Some(Type::I64),
            Type::MapStrF64 => Some(Type::F64),
            Type::MapStrBool => Some(Type::Bool),
            Type::MapStrStr => Some(Type::Str),
            _ => None,
        }
    }

    pub fn map_of(value: Type) -> Option<Type> {
        match value {
            Type::I64 => Some(Type::MapStrI64),
            Type::F64 => Some(Type::MapStrF64),
            Type::Bool => Some(Type::MapStrBool),
            Type::Str => Some(Type::MapStrStr),
            _ => None,
        }
    }
}

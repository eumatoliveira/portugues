//! Canonical language-independent Abstract Syntax Tree (AST).
//! Árvore sintática abstrata (AST) canônica e independente de idioma.

use crate::diagnostico::Faixa;
use crate::idioma::Idioma;

/// Root AST node for a single `.ptg` compilation unit.
#[derive(Debug, Clone, PartialEq)]
pub struct Programa {
    /// Active surface language for this file.
    pub idioma: Idioma,
    /// Top-level items (functions and statements) in source order.
    pub itens: Vec<Item>,
}

/// Top-level item inside a program.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    /// Function declaration.
    Funcao(Funcao),
    /// Top-level executable statement.
    Instrucao(Instrucao),
}

/// Function declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct Funcao {
    /// Normalized NFC function name as written in the source file.
    pub nome: String,
    /// Span covering the function name.
    pub nome_span: Faixa,
    /// Whether this function is the entry point (`principal` in PT/ES, `main` in EN).
    pub eh_principal: bool,
    /// Formal parameters.
    pub params: Vec<Parametro>,
    /// Optional explicit return type (defaults to `Vazio` when `None`).
    pub retorno: Option<TipoAnotado>,
    /// Function body block.
    pub corpo: Bloco,
    /// Full span of the declaration.
    pub span: Faixa,
}

/// Function parameter.
#[derive(Debug, Clone, PartialEq)]
pub struct Parametro {
    /// Normalized parameter name.
    pub nome: String,
    /// Span covering the parameter name.
    pub nome_span: Faixa,
    /// Required parameter type annotation.
    pub tipo: TipoAnotado,
    /// Full span of the parameter.
    pub span: Faixa,
}

/// Written type annotation such as `Inteiro` or `Lista<Real>`.
#[derive(Debug, Clone, PartialEq)]
pub struct TipoAnotado {
    /// Raw normalized type name.
    pub nome: String,
    /// Optional single generic argument (for `Lista<T>`).
    pub arg: Option<Box<TipoAnotado>>,
    /// Span covering the full annotation.
    pub span: Faixa,
}

/// Brace-delimited sequence of statements.
#[derive(Debug, Clone, PartialEq)]
pub struct Bloco {
    /// Statements inside `{ ... }`.
    pub instrucoes: Vec<Instrucao>,
    /// Span covering `{` through `}`.
    pub span: Faixa,
}

/// Single statement with origin metadata for generated source comments.
#[derive(Debug, Clone, PartialEq)]
pub struct Instrucao {
    /// Statement payload.
    pub kind: InstrucaoKind,
    /// Full span of the statement.
    pub span: Faixa,
    /// 1-based starting line in the `.ptg` source file.
    pub linha_origem: usize,
    /// Single-line trimmed snippet of the original `.ptg` source line.
    pub texto_origem: String,
}

/// Variants of statements in the MVP grammar.
#[derive(Debug, Clone, PartialEq)]
pub enum InstrucaoKind {
    /// Variable (`mutavel = true`) or constant (`mutavel = false`) declaration.
    DeclVar {
        /// True for `variável`/`variable`, false for `constante`/`constant`.
        mutavel: bool,
        /// Normalized identifier name.
        nome: String,
        /// Span covering the identifier name.
        nome_span: Faixa,
        /// Optional explicit type annotation.
        tipo: Option<TipoAnotado>,
        /// Initializer expression.
        valor: Expr,
    },
    /// Assignment to an existing variable or list element.
    Atribuicao {
        /// Target variable or indexed element.
        alvo: AlvoAtrib,
        /// New value expression.
        valor: Expr,
    },
    /// Return statement (`retorne [expr]`).
    Retorne(Option<Expr>),
    /// Break statement (`pare` / `break` / `rompe`).
    Pare,
    /// Continue statement (`continue` / `continúa`).
    Continue,
    /// Conditional statement (`se cond { ... } senão ...`).
    Se {
        /// Condition expression (must be `Lógico`).
        condicao: Expr,
        /// Branch executed when `condicao` is true.
        entao: Bloco,
        /// Optional `senão se` or `senão` branch.
        senao: Option<Senao>,
    },
    /// While loop (`enquanto cond { ... }`).
    Enquanto {
        /// Loop condition (must be `Lógico`).
        condicao: Expr,
        /// Loop body.
        corpo: Bloco,
    },
    /// For loop (`para x em iteravel { ... }`).
    Para {
        /// Loop binding name (immutable within `corpo`).
        variavel: String,
        /// Span covering the loop binding name.
        var_span: Faixa,
        /// Range (`a..b`, `a..=b`) or `Lista<T>` expression.
        iteravel: Expr,
        /// Loop body.
        corpo: Bloco,
    },
    /// Expression evaluated as a statement.
    Expressao(Expr),
}

/// Valid left-hand side of an assignment.
#[derive(Debug, Clone, PartialEq)]
pub enum AlvoAtrib {
    /// Simple variable name (`x = ...`).
    Ident {
        /// Normalized variable name.
        nome: String,
        /// Span covering the variable name.
        span: Faixa,
    },
    /// Indexed list element (`lista[i] = ...`).
    Indice {
        /// Normalized list variable name.
        nome: String,
        /// Span covering the list variable name.
        nome_span: Faixa,
        /// Index expression (must be `Inteiro`).
        indice: Expr,
    },
}

/// Alternate branch of an `if` statement.
#[derive(Debug, Clone, PartialEq)]
pub enum Senao {
    /// Plain `else { ... }` block.
    Bloco(Bloco),
    /// Chained `else if ... { ... }` statement.
    Se(Box<Instrucao>),
}

/// Expression node with a unique numeric ID assigned during parsing.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    /// Stable per-program node ID used by semantic analysis and codegen side tables.
    pub id: u32,
    /// Expression payload.
    pub kind: ExprKind,
    /// Span covering the expression.
    pub span: Faixa,
}

/// Expression variants in the MVP grammar.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// Integer literal verified to fit inside IEEE-754 safe 53-bit integer range.
    Inteiro(i64),
    /// Floating-point literal.
    Real(f64),
    /// Plain text literal without interpolation.
    Texto(String),
    /// Text literal containing `{ident}` interpolations.
    TextoInterpolado(Vec<ParteTexto>),
    /// Boolean literal.
    Logico(bool),
    /// Identifier reference.
    Ident(String),
    /// List literal (`[a, b, c]`).
    Lista(Vec<Expr>),
    /// Unary prefix operation.
    Unario {
        /// Operator.
        op: OpUnario,
        /// Operand expression.
        expr: Box<Expr>,
    },
    /// Binary infix operation.
    Binario {
        /// Operator.
        op: OpBinario,
        /// Left operand.
        esq: Box<Expr>,
        /// Right operand.
        dir: Box<Expr>,
    },
    /// Range expression (`a..b` or `a..=b`).
    Intervalo {
        /// Inclusive lower bound.
        inicio: Box<Expr>,
        /// Upper bound.
        fim: Box<Expr>,
        /// True for `..=`, false for `..`.
        inclusivo: bool,
    },
    /// Function call (`alvo(arg1, arg2)`).
    Chamada {
        /// Callee expression (identifier in MVP).
        alvo: Box<Expr>,
        /// Argument expressions.
        args: Vec<Expr>,
    },
    /// List indexing (`alvo[indice]`).
    Indice {
        /// List expression.
        alvo: Box<Expr>,
        /// Index expression.
        indice: Box<Expr>,
    },
}

/// Piece inside an interpolated text literal.
#[derive(Debug, Clone, PartialEq)]
pub enum ParteTexto {
    /// Raw literal characters.
    Literal(String),
    /// Simple identifier interpolation (`{nome}`).
    Ident {
        /// Normalized identifier name.
        nome: String,
        /// Span covering the identifier inside `{...}`.
        span: Faixa,
    },
}

/// Unary prefix operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpUnario {
    /// Numeric negation (`-`).
    Neg,
    /// Logical negation (`não` / `not` / `no`).
    Nao,
}

/// Binary infix operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpBinario {
    /// `+`
    Soma,
    /// `-`
    Sub,
    /// `*`
    Mult,
    /// `/` (always returns `Real`)
    Div,
    /// `%`
    Mod,
    /// `==`
    Igual,
    /// `!=`
    Diferente,
    /// `<`
    Menor,
    /// `<=`
    MenorIgual,
    /// `>`
    Maior,
    /// `>=`
    MaiorIgual,
    /// `e` / `and` / `y`
    E,
    /// `ou` / `or` / `o`
    Ou,
}

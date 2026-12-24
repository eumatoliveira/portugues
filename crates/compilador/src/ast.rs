//! Canonical, language-independent AST. The same tree is produced from PT, EN and ES.
//! AST canônica, igual para português, inglês e espanhol.

use crate::diagnostico::Faixa;
use crate::idioma::Idioma;

/// Whole source file.
#[derive(Debug, Clone, PartialEq)]
pub struct Programa {
    /// Surface language of the file.
    pub idioma: Idioma,
    /// Top-level items in source order.
    pub itens: Vec<Item>,
}

/// Top-level item.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    /// Function declaration.
    Funcao(Funcao),
    /// Statement.
    Instrucao(Box<Instrucao>),
}

/// Name with its source position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nome {
    /// NFC-normalized text.
    pub texto: String,
    /// Position of the name.
    pub span: Faixa,
}

/// Function declaration: `função nome(a b)` followed by an indented block.
#[derive(Debug, Clone, PartialEq)]
pub struct Funcao {
    /// Function name.
    pub nome: Nome,
    /// True for `principal` / `main`, called automatically at the end.
    pub eh_principal: bool,
    /// Parameter names. Values are checked when the program runs.
    pub params: Vec<Nome>,
    /// Comment on the line above, shown in APIs and tools.
    pub descricao: Option<String>,
    /// Indented body.
    pub corpo: Vec<Instrucao>,
    /// Position of the header.
    pub span: Faixa,
}

/// Statement with the original source line, used in generated comments.
#[derive(Debug, Clone, PartialEq)]
pub struct Instrucao {
    /// Statement payload.
    pub kind: InstrucaoKind,
    /// Statement position.
    pub span: Faixa,
    /// Trimmed source line.
    pub texto_origem: String,
}

/// Statement variants.
#[derive(Debug, Clone, PartialEq)]
pub enum InstrucaoKind {
    /// `variável x = ...` or `constante x = ...`.
    DeclVar {
        /// True for `variável`.
        mutavel: bool,
        /// Declared name.
        nome: Nome,
        /// Initial value.
        valor: Expr,
    },
    /// `x = ...` or `lista[i] = ...`.
    Atribuicao {
        /// Variable or list that receives the value.
        nome: Nome,
        /// List position, when present.
        indice: Option<Expr>,
        /// New value.
        valor: Expr,
    },
    /// `retorne` with an optional value.
    Retorne(Option<Expr>),
    /// `pare`.
    Pare,
    /// `continue`.
    Continue,
    /// `se` / `senão se` / `senão`.
    Se {
        /// Condition.
        condicao: Expr,
        /// Block used when the condition is true.
        entao: Vec<Instrucao>,
        /// Alternative block. `senão se` is stored as a single nested `Se`.
        senao: Option<Vec<Instrucao>>,
    },
    /// `enquanto condição`.
    Enquanto {
        /// Condition.
        condicao: Expr,
        /// Repeated block.
        corpo: Vec<Instrucao>,
    },
    /// `para x em lista` or `para x em 1 até 5`.
    Para {
        /// Loop name.
        nome: Nome,
        /// List, or first number of the range.
        inicio: Expr,
        /// Last number (inclusive) when a range is used.
        fim: Option<Expr>,
        /// Repeated block.
        corpo: Vec<Instrucao>,
    },
    /// `repita 3 vezes`.
    Repita {
        /// How many times.
        vezes: Expr,
        /// Repeated block.
        corpo: Vec<Instrucao>,
    },
    /// Expression used as a statement.
    Expressao(Expr),
}

/// Expression node.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    /// Unique number inside the file.
    pub id: u32,
    /// Height of the tree, limited by the parser to keep recursion safe.
    pub altura: usize,
    /// Expression payload.
    pub kind: ExprKind,
    /// Source position.
    pub span: Faixa,
}

/// Expression variants.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// Whole number.
    Inteiro(i64),
    /// Decimal number.
    Real(f64),
    /// Plain text.
    Texto(String),
    /// Text with `{expression}` parts.
    TextoInterpolado(Vec<ParteTexto>),
    /// `verdadeiro` or `falso`.
    Logico(bool),
    /// Variable reference.
    Ident(String),
    /// `[1 2 3]`.
    Lista(Vec<Expr>),
    /// Unary operation.
    Unario {
        /// Operator.
        op: OpUnario,
        /// Operand.
        expr: Box<Expr>,
    },
    /// Binary operation.
    Binario {
        /// Operator.
        op: OpBinario,
        /// Left side.
        esq: Box<Expr>,
        /// Right side.
        dir: Box<Expr>,
    },
    /// `nome(a b)`.
    Chamada {
        /// Called name.
        nome: Nome,
        /// Arguments.
        args: Vec<Expr>,
    },
    /// `lista[posição]`.
    Indice {
        /// List.
        alvo: Box<Expr>,
        /// Position, starting at zero.
        indice: Box<Expr>,
    },
}

/// Piece of an interpolated text.
#[derive(Debug, Clone, PartialEq)]
pub enum ParteTexto {
    /// Literal characters.
    Literal(String),
    /// Expression between `{` and `}`.
    Expr(Expr),
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpUnario {
    /// `-`
    Neg,
    /// `não`
    Nao,
}

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpBinario {
    /// `+`
    Soma,
    /// `-`
    Sub,
    /// `*`
    Mult,
    /// `/`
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
    /// `e`
    E,
    /// `ou`
    Ou,
}

impl OpBinario {
    /// Symbol shown in messages and used by the runtime.
    pub fn simbolo(self) -> &'static str {
        match self {
            OpBinario::Soma => "+",
            OpBinario::Sub => "-",
            OpBinario::Mult => "*",
            OpBinario::Div => "/",
            OpBinario::Mod => "%",
            OpBinario::Igual => "==",
            OpBinario::Diferente => "!=",
            OpBinario::Menor => "<",
            OpBinario::MenorIgual => "<=",
            OpBinario::Maior => ">",
            OpBinario::MaiorIgual => ">=",
            OpBinario::E => "e",
            OpBinario::Ou => "ou",
        }
    }
}

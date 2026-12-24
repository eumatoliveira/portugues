//! Language definitions and multilingual keyword/builtin mapping (PT/EN/ES).
//! Definições de idioma e mapeamento multilíngue de palavras-chave e nativas.

use unicode_normalization::UnicodeNormalization;

/// Supported surface languages for `.ptg` source files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Idioma {
    /// Portuguese (default) / Português (padrão).
    #[default]
    Pt,
    /// English / Inglês.
    En,
    /// Spanish / Espanhol.
    Es,
}

impl Idioma {
    /// Short ISO-like code (`pt`, `en`, `es`).
    pub fn codigo(self) -> &'static str {
        match self {
            Idioma::Pt => "pt",
            Idioma::En => "en",
            Idioma::Es => "es",
        }
    }

    /// Parses a CLI language code (`pt`, `en`, `es`).
    pub fn de_codigo(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "pt" | "pt-br" | "portugues" | "português" => Some(Idioma::Pt),
            "en" | "english" | "ingles" | "inglês" => Some(Idioma::En),
            "es" | "espanol" | "español" | "espanhol" => Some(Idioma::Es),
            _ => None,
        }
    }

    /// Canonical file-header directive for this language.
    pub fn diretiva(self) -> &'static str {
        match self {
            Idioma::Pt => "idioma português",
            Idioma::En => "language english",
            Idioma::Es => "idioma español",
        }
    }

    /// Expected entry-point function name in this language.
    pub fn nome_principal(self) -> &'static str {
        match self {
            Idioma::Pt | Idioma::Es => "principal",
            Idioma::En => "main",
        }
    }

    /// Formatted boolean literal for runtime output in this language (`(true, false)`).
    pub fn booleanos_texto(self) -> (&'static str, &'static str) {
        match self {
            Idioma::Pt => ("verdadeiro", "falso"),
            Idioma::En => ("true", "false"),
            Idioma::Es => ("verdadero", "falso"),
        }
    }
}

/// Canonical keywords independent of surface language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PalavraChave {
    /// Function declaration (`função` / `function` / `función`).
    Func,
    /// Mutable variable (`variável` / `variable` / `variable`).
    Var,
    /// Immutable constant (`constante` / `constant` / `constante`).
    Const,
    /// Return statement (`retorne` / `return` / `retorna`).
    Return,
    /// Conditional (`se` / `if` / `si`).
    If,
    /// Alternate branch (`senão` / `else` / `sino`).
    Else,
    /// While loop (`enquanto` / `while` / `mientras`).
    While,
    /// For loop (`para` / `for` / `para`).
    For,
    /// Membership / loop source (`em` / `in` / `en`).
    In,
    /// Break out of loop (`pare` / `break` / `rompe`).
    Break,
    /// Next iteration (`continue` / `continue` / `continúa`).
    Continue,
    /// Boolean true (`verdadeiro` / `true` / `verdadero`).
    True,
    /// Boolean false (`falso` / `false` / `falso`).
    False,
    /// Logical AND (`e` / `and` / `y`).
    And,
    /// Logical OR (`ou` / `or` / `o`).
    Or,
    /// Logical NOT (`não` / `not` / `no`).
    Not,
}

impl PalavraChave {
    /// Canonical accented spelling in the given language.
    pub fn grafia(self, idioma: Idioma) -> &'static str {
        use Idioma::*;
        use PalavraChave::*;
        match (self, idioma) {
            (Func, Pt) => "função",
            (Func, En) => "function",
            (Func, Es) => "función",
            (Var, Pt) => "variável",
            (Var, En | Es) => "variable",
            (Const, Pt | Es) => "constante",
            (Const, En) => "constant",
            (Return, Pt) => "retorne",
            (Return, En) => "return",
            (Return, Es) => "retorna",
            (If, Pt) => "se",
            (If, En) => "if",
            (If, Es) => "si",
            (Else, Pt) => "senão",
            (Else, En) => "else",
            (Else, Es) => "sino",
            (While, Pt) => "enquanto",
            (While, En) => "while",
            (While, Es) => "mientras",
            (For, Pt | Es) => "para",
            (For, En) => "for",
            (In, Pt) => "em",
            (In, En) => "in",
            (In, Es) => "en",
            (Break, Pt) => "pare",
            (Break, En) => "break",
            (Break, Es) => "rompe",
            (Continue, Pt | En) => "continue",
            (Continue, Es) => "continúa",
            (True, Pt) => "verdadeiro",
            (True, En) => "true",
            (True, Es) => "verdadero",
            (False, Pt | Es) => "falso",
            (False, En) => "false",
            (And, Pt) => "e",
            (And, En) => "and",
            (And, Es) => "y",
            (Or, Pt) => "ou",
            (Or, En) => "or",
            (Or, Es) => "o",
            (Not, Pt) => "não",
            (Not, En) => "not",
            (Not, Es) => "no",
        }
    }

    /// Resolves a keyword in `idioma`, ignoring accents (PT/ES) and exact lowercase.
    pub fn buscar(idioma: Idioma, palavra: &str) -> Option<Self> {
        let dobrada = dobrar_acentos(palavra);
        // Keywords are always lowercase / Palavras-chave são sempre minúsculas.
        use Idioma::*;
        use PalavraChave::*;
        match (idioma, dobrada.as_str()) {
            (Pt, "funcao") => Some(Func),
            (Pt, "variavel") => Some(Var),
            (Pt, "constante") => Some(Const),
            (Pt, "retorne") => Some(Return),
            (Pt, "se") => Some(If),
            (Pt, "senao") => Some(Else),
            (Pt, "enquanto") => Some(While),
            (Pt, "para") => Some(For),
            (Pt, "em") => Some(In),
            (Pt, "pare") => Some(Break),
            (Pt, "continue") => Some(Continue),
            (Pt, "verdadeiro") => Some(True),
            (Pt, "falso") => Some(False),
            (Pt, "e") => Some(And),
            (Pt, "ou") => Some(Or),
            (Pt, "nao") => Some(Not),

            (En, "function") => Some(Func),
            (En, "variable") => Some(Var),
            (En, "constant") => Some(Const),
            (En, "return") => Some(Return),
            (En, "if") => Some(If),
            (En, "else") => Some(Else),
            (En, "while") => Some(While),
            (En, "for") => Some(For),
            (En, "in") => Some(In),
            (En, "break") => Some(Break),
            (En, "continue") => Some(Continue),
            (En, "true") => Some(True),
            (En, "false") => Some(False),
            (En, "and") => Some(And),
            (En, "or") => Some(Or),
            (En, "not") => Some(Not),

            (Es, "funcion") => Some(Func),
            (Es, "variable") => Some(Var),
            (Es, "constante") => Some(Const),
            (Es, "retorna") => Some(Return),
            (Es, "si") => Some(If),
            (Es, "sino") => Some(Else),
            (Es, "mientras") => Some(While),
            (Es, "para") => Some(For),
            (Es, "en") => Some(In),
            (Es, "rompe") => Some(Break),
            (Es, "continua") => Some(Continue),
            (Es, "verdadero") => Some(True),
            (Es, "falso") => Some(False),
            (Es, "y") => Some(And),
            (Es, "o") => Some(Or),
            (Es, "no") => Some(Not),
            _ => None,
        }
    }
}

/// Canonical built-in type names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoNativo {
    /// Integer (`Inteiro` / `Integer` / `Entero`).
    Inteiro,
    /// Floating-point number (`Real`).
    Real,
    /// Unicode string (`Texto` / `Text` / `Texto`).
    Texto,
    /// Boolean (`Lógico` / `Boolean` / `Lógico`).
    Logico,
    /// Dynamic list (`Lista` / `List` / `Lista`).
    Lista,
    /// Void / unit (`Vazio` / `Void` / `Vacío`).
    Vazio,
}

impl TipoNativo {
    /// Canonical spelling of this type in `idioma`.
    pub fn grafia(self, idioma: Idioma) -> &'static str {
        use Idioma::*;
        use TipoNativo::*;
        match (self, idioma) {
            (Inteiro, Pt) => "Inteiro",
            (Inteiro, En) => "Integer",
            (Inteiro, Es) => "Entero",
            (Real, _) => "Real",
            (Texto, Pt | Es) => "Texto",
            (Texto, En) => "Text",
            (Logico, Pt | Es) => "Lógico",
            (Logico, En) => "Boolean",
            (Lista, Pt | Es) => "Lista",
            (Lista, En) => "List",
            (Vazio, Pt) => "Vazio",
            (Vazio, En) => "Void",
            (Vazio, Es) => "Vacío",
        }
    }

    /// Resolves a capitalized built-in type name in `idioma` (accent-insensitive).
    pub fn buscar(idioma: Idioma, nome: &str) -> Option<Self> {
        let d = dobrar_acentos(nome);
        use Idioma::*;
        use TipoNativo::*;
        match (idioma, d.as_str()) {
            (Pt, "Inteiro") | (En, "Integer") | (Es, "Entero") => Some(Inteiro),
            (_, "Real") => Some(Real),
            (Pt | Es, "Texto") | (En, "Text") => Some(Texto),
            (Pt | Es, "Logico") | (En, "Boolean") => Some(Logico),
            (Pt | Es, "Lista") | (En, "List") => Some(Lista),
            (Pt, "Vazio") | (En, "Void") | (Es, "Vacio") => Some(Vazio),
            _ => None,
        }
    }
}

/// Canonical built-in functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FuncaoNativa {
    /// Prints a value (`escreva` / `print` / `escribe`).
    Escreva,
    /// Returns length of text or list (`tamanho` / `length` / `longitud`).
    Tamanho,
    /// Appends an item to a list (`adicione` / `add` / `agrega`).
    Adicione,
}

impl FuncaoNativa {
    /// Canonical spelling in `idioma`.
    pub fn grafia(self, idioma: Idioma) -> &'static str {
        use FuncaoNativa::*;
        use Idioma::*;
        match (self, idioma) {
            (Escreva, Pt) => "escreva",
            (Escreva, En) => "print",
            (Escreva, Es) => "escribe",
            (Tamanho, Pt) => "tamanho",
            (Tamanho, En) => "length",
            (Tamanho, Es) => "longitud",
            (Adicione, Pt) => "adicione",
            (Adicione, En) => "add",
            (Adicione, Es) => "agrega",
        }
    }

    /// Resolves a built-in function name in `idioma` (accent-insensitive).
    pub fn buscar(idioma: Idioma, nome: &str) -> Option<Self> {
        let d = dobrar_acentos(nome);
        use FuncaoNativa::*;
        use Idioma::*;
        match (idioma, d.as_str()) {
            (Pt, "escreva") | (En, "print") | (Es, "escribe") => Some(Escreva),
            (Pt, "tamanho") | (En, "length") | (Es, "longitud") => Some(Tamanho),
            (Pt, "adicione") | (En, "add") | (Es, "agrega") => Some(Adicione),
            _ => None,
        }
    }
}

/// Removes Unicode combining diacritical marks (U+0300..=U+036F) while preserving case.
/// Remove marcas diacríticas combinantes preservando maiúsculas/minúsculas.
pub fn dobrar_acentos(texto: &str) -> String {
    texto
        .nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .collect()
}

/// Normalizes text to Unicode NFC.
/// Normaliza texto para Unicode NFC.
pub fn normalizar_nfc(texto: &str) -> String {
    texto.nfc().collect()
}

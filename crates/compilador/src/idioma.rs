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
    /// Inclusive range (`até` / `to` / `hasta`).
    Ate,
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
    /// Counted loop (`repita` / `repeat` / `repite`). Only at the start of a line.
    Repita,
    /// End of the counted loop header (`vezes` / `times` / `veces`).
    Vezes,
}

impl PalavraChave {
    /// All keywords.
    pub const TODAS: [PalavraChave; 19] = [
        PalavraChave::Func,
        PalavraChave::Var,
        PalavraChave::Const,
        PalavraChave::Return,
        PalavraChave::If,
        PalavraChave::Else,
        PalavraChave::While,
        PalavraChave::For,
        PalavraChave::In,
        PalavraChave::Ate,
        PalavraChave::Break,
        PalavraChave::Continue,
        PalavraChave::True,
        PalavraChave::False,
        PalavraChave::And,
        PalavraChave::Or,
        PalavraChave::Not,
        PalavraChave::Repita,
        PalavraChave::Vezes,
    ];

    /// Words that are special only in `repita 3 vezes`. Elsewhere they are free names.
    pub fn so_no_lugar(self) -> bool {
        matches!(self, PalavraChave::Repita | PalavraChave::Vezes)
    }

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
            (Ate, Pt) => "até",
            (Ate, En) => "to",
            (Ate, Es) => "hasta",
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
            (Repita, Pt) => "repita",
            (Repita, En) => "repeat",
            (Repita, Es) => "repite",
            (Vezes, Pt) => "vezes",
            (Vezes, En) => "times",
            (Vezes, Es) => "veces",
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
            (Pt, "ate") => Some(Ate),
            (Pt, "pare") => Some(Break),
            (Pt, "continue") => Some(Continue),
            (Pt, "verdadeiro") => Some(True),
            (Pt, "falso") => Some(False),
            (Pt, "e") => Some(And),
            (Pt, "ou") => Some(Or),
            (Pt, "nao") => Some(Not),
            (Pt, "repita") => Some(Repita),
            (Pt, "vezes") => Some(Vezes),

            (En, "function") => Some(Func),
            (En, "variable") => Some(Var),
            (En, "constant") => Some(Const),
            (En, "return") => Some(Return),
            (En, "if") => Some(If),
            (En, "else") => Some(Else),
            (En, "while") => Some(While),
            (En, "for") => Some(For),
            (En, "in") => Some(In),
            (En, "to") => Some(Ate),
            (En, "break") => Some(Break),
            (En, "continue") => Some(Continue),
            (En, "true") => Some(True),
            (En, "false") => Some(False),
            (En, "and") => Some(And),
            (En, "or") => Some(Or),
            (En, "not") => Some(Not),
            (En, "repeat") => Some(Repita),
            (En, "times") => Some(Vezes),

            (Es, "funcion") => Some(Func),
            (Es, "variable") => Some(Var),
            (Es, "constante") => Some(Const),
            (Es, "retorna") => Some(Return),
            (Es, "si") => Some(If),
            (Es, "sino") => Some(Else),
            (Es, "mientras") => Some(While),
            (Es, "para") => Some(For),
            (Es, "en") => Some(In),
            (Es, "hasta") => Some(Ate),
            (Es, "rompe") => Some(Break),
            (Es, "continua") => Some(Continue),
            (Es, "verdadero") => Some(True),
            (Es, "falso") => Some(False),
            (Es, "y") => Some(And),
            (Es, "o") => Some(Or),
            (Es, "no") => Some(Not),
            (Es, "repite") => Some(Repita),
            (Es, "veces") => Some(Vezes),
            _ => None,
        }
    }
}

/// Functions that come with the language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FuncaoNativa {
    /// Shows values (`escreva` / `print` / `escribe`).
    Escreva,
    /// Asks a question and returns the answer (`leia` / `read` / `lee`).
    Leia,
    /// Converts text to a number (`número` / `number` / `número`).
    Numero,
    /// Converts any value to text (`texto` / `text` / `texto`).
    Texto,
    /// Length of a text or list (`tamanho` / `length` / `longitud`).
    Tamanho,
    /// Puts an item at the end of a list (`adicione` / `add` / `agrega`).
    Adicione,
    /// Page title (`título` / `title` / `título`).
    Titulo,
    /// Button that calls a function (`botão` / `button` / `botón`).
    Botao,
    /// Clears the messages (`limpe` / `clear` / `limpia`).
    Limpe,
    /// Saves a value with a name (`guarde` / `save` / `guarda`).
    Guarde,
    /// Gets a saved value (`busque` / `load` / `busca`).
    Busque,
    /// Opens a table, a text or a public dataset (`abra` / `open` / `abre`).
    Abra,
    /// Learns from a table. The last column is the answer (`treine` / `train` / `entrena`).
    Treine,
    /// Guesses the answer of a new row (`preveja` / `predict` / `predice`).
    Preveja,
    /// How much the model got right, from 0 to 100 (`acerto` / `accuracy` / `acierto`).
    Acerto,
    /// Puts similar rows in the same group (`agrupe` / `group` / `agrupa`).
    Agrupe,
    /// Asks a language model (`pergunte` / `ask` / `pregunta`).
    Pergunte,
    /// Finds the texts closest to a question (`encontre` / `find` / `encuentra`).
    Encontre,
    /// Cleans a table: spaces, empty marks, repeated rows (`trate` / `clean` / `trata`).
    Trate,
    /// Fills the empty cells of a table (`complete` / `fill` / `completa`).
    Complete,
    /// Keeps the rows that match a condition (`filtre` / `filter` / `filtra`).
    Filtre,
    /// Takes one or more columns of a table (`escolha` / `choose` / `elige`).
    Escolha,
    /// Puts a new column in a table (`inclua` / `include` / `incluye`).
    Inclua,
    /// Sorts the rows by a column (`ordene` / `sort` / `ordena`).
    Ordene,
    /// Joins two tables by a column (`junte` / `join` / `une`).
    Junte,
    /// Statistics of each column, or the mean of each group (`resuma` / `summarize` / `resume`).
    Resuma,
    /// One statistic: mean, median, deviation... (`calcule` / `calculate` / `calcula`).
    Calcule,
    /// Compares the mean of two groups (Welch's t-test) (`compare` / `compare` / `compara`).
    Compare,
    /// Shows a table with aligned columns (`mostre` / `show` / `muestra`).
    Mostre,
    /// Writes a table to a CSV file (`exporte` / `export` / `exporta`).
    Exporte,
    /// Calls a Python or R file of the project (`rode` / `run` / `ejecuta`).
    Rode,
}

impl FuncaoNativa {
    /// All built-in functions.
    pub const TODAS: [FuncaoNativa; 31] = [
        FuncaoNativa::Escreva,
        FuncaoNativa::Leia,
        FuncaoNativa::Numero,
        FuncaoNativa::Texto,
        FuncaoNativa::Tamanho,
        FuncaoNativa::Adicione,
        FuncaoNativa::Titulo,
        FuncaoNativa::Botao,
        FuncaoNativa::Limpe,
        FuncaoNativa::Guarde,
        FuncaoNativa::Busque,
        FuncaoNativa::Abra,
        FuncaoNativa::Treine,
        FuncaoNativa::Preveja,
        FuncaoNativa::Acerto,
        FuncaoNativa::Agrupe,
        FuncaoNativa::Pergunte,
        FuncaoNativa::Encontre,
        FuncaoNativa::Trate,
        FuncaoNativa::Complete,
        FuncaoNativa::Filtre,
        FuncaoNativa::Escolha,
        FuncaoNativa::Inclua,
        FuncaoNativa::Ordene,
        FuncaoNativa::Junte,
        FuncaoNativa::Resuma,
        FuncaoNativa::Calcule,
        FuncaoNativa::Compare,
        FuncaoNativa::Mostre,
        FuncaoNativa::Exporte,
        FuncaoNativa::Rode,
    ];

    /// Functions that wait for a file or for the network.
    pub fn espera(self) -> bool {
        use FuncaoNativa::*;
        matches!(self, Leia | Abra | Pergunte | Encontre | Rode)
    }

    /// Words for tables, newer than the others. A function of the person with the same
    /// name is used in their place, so older programs keep working.
    pub fn cede_o_nome(self) -> bool {
        use FuncaoNativa::*;
        matches!(
            self,
            Trate
                | Complete
                | Filtre
                | Escolha
                | Inclua
                | Ordene
                | Junte
                | Resuma
                | Calcule
                | Compare
                | Mostre
                | Exporte
                | Rode
        )
    }

    /// Canonical spelling in `idioma`.
    pub fn grafia(self, idioma: Idioma) -> &'static str {
        let (pt, en, es) = match self {
            FuncaoNativa::Escreva => ("escreva", "print", "escribe"),
            FuncaoNativa::Leia => ("leia", "read", "lee"),
            FuncaoNativa::Numero => ("número", "number", "número"),
            FuncaoNativa::Texto => ("texto", "text", "texto"),
            FuncaoNativa::Tamanho => ("tamanho", "length", "longitud"),
            FuncaoNativa::Adicione => ("adicione", "add", "agrega"),
            FuncaoNativa::Titulo => ("título", "title", "título"),
            FuncaoNativa::Botao => ("botão", "button", "botón"),
            FuncaoNativa::Limpe => ("limpe", "clear", "limpia"),
            FuncaoNativa::Guarde => ("guarde", "save", "guarda"),
            FuncaoNativa::Busque => ("busque", "load", "busca"),
            FuncaoNativa::Abra => ("abra", "open", "abre"),
            FuncaoNativa::Treine => ("treine", "train", "entrena"),
            FuncaoNativa::Preveja => ("preveja", "predict", "predice"),
            FuncaoNativa::Acerto => ("acerto", "accuracy", "acierto"),
            FuncaoNativa::Agrupe => ("agrupe", "group", "agrupa"),
            FuncaoNativa::Pergunte => ("pergunte", "ask", "pregunta"),
            FuncaoNativa::Encontre => ("encontre", "find", "encuentra"),
            FuncaoNativa::Trate => ("trate", "clean", "trata"),
            FuncaoNativa::Complete => ("complete", "fill", "completa"),
            FuncaoNativa::Filtre => ("filtre", "filter", "filtra"),
            FuncaoNativa::Escolha => ("escolha", "choose", "elige"),
            FuncaoNativa::Inclua => ("inclua", "include", "incluye"),
            FuncaoNativa::Ordene => ("ordene", "sort", "ordena"),
            FuncaoNativa::Junte => ("junte", "join", "une"),
            FuncaoNativa::Resuma => ("resuma", "summarize", "resume"),
            FuncaoNativa::Calcule => ("calcule", "calculate", "calcula"),
            FuncaoNativa::Compare => ("compare", "compare", "compara"),
            FuncaoNativa::Mostre => ("mostre", "show", "muestra"),
            FuncaoNativa::Exporte => ("exporte", "export", "exporta"),
            FuncaoNativa::Rode => ("rode", "run", "ejecuta"),
        };
        match idioma {
            Idioma::Pt => pt,
            Idioma::En => en,
            Idioma::Es => es,
        }
    }

    /// Finds a built-in function by name, ignoring accents.
    pub fn buscar(idioma: Idioma, nome: &str) -> Option<Self> {
        let procurado = dobrar_acentos(nome);
        Self::TODAS
            .into_iter()
            .find(|f| dobrar_acentos(f.grafia(idioma)) == procurado)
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

//! Byte-preserving source translator between Portuguese, English, and Spanish.
//! Tradutor de código entre Português, English e Español preservando comentários e formatação.

use std::collections::BTreeSet;

use crate::diagnostico::{texto_local, Diagnostico, Faixa, Posicao};
use crate::idioma::{FuncaoNativa, Idioma, PalavraChave};
use crate::lexico::{lexar, ParteTextoLex, Token, TokenKind};

/// Translates a `.ptg` source file from its declared language to `destino`.
/// Comments, whitespace, blank lines, and texts are preserved. Only the code inside `{...}` is translated.
pub fn traduzir(fonte: &str, destino: Idioma) -> Result<String, Vec<Diagnostico>> {
    let lex = lexar(fonte);
    if lex.diagnosticos.iter().any(Diagnostico::eh_erro) {
        let mut erros = vec![Diagnostico::erro(
            "PTG-0402",
            Faixa::nova(
                Posicao {
                    linha: 1,
                    coluna: 1,
                    byte: 0,
                },
                Posicao {
                    linha: 1,
                    coluna: 1,
                    byte: 0,
                },
            ),
            texto_local(
                lex.idioma,
                "Erros léxicos impedem a tradução",
                "Lexical errors prevent translation",
                "Los errores léxicos impiden la traducción",
            ),
            texto_local(
                lex.idioma,
                "Corrija os erros abaixo antes de traduzir o arquivo.",
                "Fix the errors below before translating the file.",
                "Corrige los errores siguientes antes de traducir el archivo.",
            ),
        )];
        erros.extend(lex.diagnosticos);
        return Err(erros);
    }

    if lex.idioma == destino {
        return Ok(fonte.to_owned());
    }

    let mut edicoes: Vec<(usize, usize, String)> = Vec::new();

    match lex.span_diretiva {
        Some(sp) => edicoes.push((sp.inicio.byte, sp.fim.byte, destino.diretiva().to_owned())),
        None => {
            if destino != Idioma::Pt {
                edicoes.push((0, 0, format!("{}\n", destino.diretiva())));
            }
        }
    }

    // Names of the user's functions decide which calls are built-in.
    let mut funcoes = BTreeSet::new();
    for par in lex.tokens.windows(2) {
        if let [Token {
            kind: TokenKind::Palavra(PalavraChave::Func),
            ..
        }, Token {
            kind: TokenKind::Ident(n),
            ..
        }] = par
        {
            funcoes.insert(n.clone());
        }
    }
    let mut t = Tradutor {
        origem: lex.idioma,
        destino,
        funcoes,
        comandos: crate::comandos::achar(&lex.tokens, lex.idioma),
        edicoes,
        colisoes: Vec::new(),
    };
    t.tokens(&lex.tokens);
    let Tradutor {
        mut edicoes,
        colisoes,
        ..
    } = t;

    if !colisoes.is_empty() {
        return Err(colisoes);
    }

    // Apply edits from the end of the buffer backwards to preserve byte offsets.
    edicoes.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    let mut saida = fonte.to_owned();
    for (ini, fim, texto) in edicoes {
        if ini <= fim && fim <= saida.len() {
            saida.replace_range(ini..fim, &texto);
        }
    }
    Ok(saida)
}

/// Internal form of a program: the same code in English, with every symbol written.
///
/// People write `escreva dobro 4`. The internal form is `print(dobro(4))`.
pub fn interno(fonte: &str) -> Result<String, Vec<Diagnostico>> {
    let en = traduzir(fonte, Idioma::En)?;
    let lex = lexar(&en);
    let tokens = &lex.tokens;
    let comandos = crate::comandos::achar(tokens, Idioma::En);
    // (start, end, new text). Edits never overlap.
    let mut edicoes: Vec<(usize, usize, String)> = Vec::new();
    if lex.span_diretiva.is_none() {
        edicoes.push((0, 0, "language english\n".to_owned()));
    }
    let mut linha = 0;
    let mut i = 0;
    while i < tokens.len() {
        if crate::comandos::comeca_linha(tokens, i) {
            linha = i;
        }
        let tok = &tokens[i];
        let na_condicao = matches!(
            tokens[linha].kind,
            TokenKind::Palavra(PalavraChave::If | PalavraChave::While | PalavraChave::Else)
        );
        if tok.kind == TokenKind::Igual && na_condicao {
            edicoes.push((tok.span.inicio.byte, tok.span.fim.byte, "==".to_owned()));
        }
        let cabecalho =
            i == linha + 1 && tokens[linha].kind == TokenKind::Palavra(PalavraChave::Func);
        let sem_parenteses = tokens
            .get(i + 1)
            .is_some_and(|t| t.kind != TokenKind::AbreParen);
        // An indent token starts at the same byte as the name after it.
        let nome = matches!(tok.kind, TokenKind::Ident(_));
        if nome && (comandos.contains(&tok.span.inicio.byte) || (cabecalho && sem_parenteses)) {
            let mut ultimo = i;
            let mut abre = "(".to_owned();
            let mut fecha = 1;
            // `read number "Age?"` is `number(read("Age?"))`.
            if let (TokenKind::Ident(a), Some(TokenKind::Ident(b))) =
                (&tok.kind, tokens.get(i + 1).map(|t| &t.kind))
            {
                let converte = !cabecalho
                    && FuncaoNativa::buscar(Idioma::En, a) == Some(FuncaoNativa::Leia)
                    && comandos.contains(&tokens[i + 1].span.inicio.byte);
                if converte {
                    let inicio = tok.span.inicio.byte;
                    edicoes.push((inicio, inicio, format!("{b}(")));
                    ultimo = i + 1;
                    abre = "(".to_owned();
                    fecha = 2;
                }
            }
            let fim_do_nome = tok.span.fim.byte;
            let mut fim = ultimo;
            while !crate::comandos::fim_de_linha(tokens, fim + 1) {
                fim += 1;
            }
            if fim == ultimo {
                abre.push_str(&")".repeat(fecha));
                edicoes.push((fim_do_nome, tokens[ultimo].span.fim.byte, abre));
            } else {
                edicoes.push((fim_do_nome, tokens[ultimo + 1].span.inicio.byte, abre));
                let final_ = tokens[fim].span.fim.byte;
                edicoes.push((final_, final_, ")".repeat(fecha)));
            }
            i = ultimo;
        }
        i += 1;
    }
    edicoes.sort_by_key(|e| (e.0, e.1));
    let mut saida = String::with_capacity(en.len() + 64);
    let mut lido = 0;
    for (inicio, fim, novo) in edicoes {
        saida.push_str(&en[lido.min(inicio)..inicio]);
        saida.push_str(&novo);
        lido = fim.max(lido);
    }
    saida.push_str(&en[lido..]);
    Ok(saida)
}

struct Tradutor {
    origem: Idioma,
    destino: Idioma,
    funcoes: BTreeSet<String>,
    /// Names called without parentheses.
    comandos: BTreeSet<usize>,
    edicoes: Vec<(usize, usize, String)>,
    colisoes: Vec<Diagnostico>,
}

impl Tradutor {
    fn tokens(&mut self, tokens: &[Token]) {
        for (i, tok) in tokens.iter().enumerate() {
            match &tok.kind {
                TokenKind::Palavra(p) => self.trocar(tok, p.grafia(self.destino)),
                TokenKind::TextoInterpolado(partes) => {
                    for p in partes {
                        if let ParteTextoLex::Expr(dentro) = p {
                            self.tokens(dentro);
                        }
                    }
                }
                TokenKind::Ident(nome) => {
                    let chamada = self.comandos.contains(&tok.span.inicio.byte)
                        || tokens
                            .get(i + 1)
                            .is_some_and(|t| t.kind == TokenKind::AbreParen);
                    self.nome(tok, nome, chamada);
                }
                _ => {}
            }
        }
    }

    fn trocar(&mut self, tok: &Token, novo: &str) {
        self.edicoes
            .push((tok.span.inicio.byte, tok.span.fim.byte, novo.to_owned()));
    }

    fn nome(&mut self, tok: &Token, nome: &str, chamada: bool) {
        let do_usuario = self.funcoes.contains(nome);
        if chamada && !do_usuario {
            if let Some(n) = FuncaoNativa::buscar(self.origem, nome) {
                self.trocar(tok, n.grafia(self.destino));
                return;
            }
        }
        let inicio = self.destino.nome_principal();
        if do_usuario && nome == self.origem.nome_principal() {
            if nome != inicio {
                self.trocar(tok, inicio);
            }
            // `main` and `principal` in the same file would become one name.
            if nome == inicio || !self.funcoes.contains(inicio) {
                return;
            }
        }
        let colide = PalavraChave::buscar(self.destino, nome).is_some_and(|p| !p.so_no_lugar())
            || (do_usuario
                && (nome == inicio || FuncaoNativa::buscar(self.destino, nome).is_some()));
        if colide
            && !self
                .colisoes
                .iter()
                .any(|d| d.mensagem.contains(&format!("`{nome}`")))
        {
            let idioma = match (self.origem, self.destino) {
                (Idioma::Pt, Idioma::En) => "inglês",
                (Idioma::Es, Idioma::En) => "inglés",
                (Idioma::Pt, _) => "espanhol",
                (Idioma::Es, _) => "portugués",
                (Idioma::En, Idioma::Pt) => "Portuguese",
                (Idioma::En, _) => "Spanish",
            };
            let msg = match self.origem {
                Idioma::Pt => format!(
                    "`{nome}` já tem outro uso em {idioma}. Troque este nome antes de traduzir."
                ),
                Idioma::En => format!(
                    "`{nome}` already has another use in {idioma}. Rename it before translating."
                ),
                Idioma::Es => format!(
                    "`{nome}` ya tiene otro uso en {idioma}. Cambia este nombre antes de traducir."
                ),
            };
            self.colisoes.push(Diagnostico::erro(
                "PTG-0401",
                tok.span,
                texto_local(
                    self.origem,
                    "Um nome não pode ser traduzido",
                    "A name cannot be translated",
                    "Un nombre no se puede traducir",
                ),
                msg,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_pt_en_es_pt_is_byte_identical() {
        let pt = "idioma português\n// comentário preservado\nfunção principal()\n    constante nome = \"Ana\"\n    escreva(\"Olá, {nome}! {tamanho(nome)}\")\n    para numero em 1 até 5\n        escreva(numero)\n";
        let en = traduzir(pt, Idioma::En).expect("pt->en");
        assert!(en.contains("language english"));
        assert!(en.contains("// comentário preservado"));
        assert!(en.contains("function main()"));
        assert!(en.contains("constant nome"));
        assert!(en.contains("print(\"Olá, {nome}! {length(nome)}\")"));
        let es = traduzir(&en, Idioma::Es).expect("en->es");
        assert!(es.contains("idioma español"));
        assert!(es.contains("función principal()"));
        assert!(es.contains("escribe(\"Olá, {nome}! {longitud(nome)}\")"));
        let back = traduzir(&es, Idioma::Pt).expect("es->pt");
        assert_eq!(back, pt);
    }

    #[test]
    fn translates_calls_without_parentheses() {
        let pt = "idioma português\nvezes = leia número \"Quantas?\"\nrepita vezes vezes\n    escreva \"Oi\" vezes\ntexto = 1\nescreva texto\nlimpe\n";
        let en = traduzir(pt, Idioma::En).expect("pt->en");
        assert_eq!(en, "language english\nvezes = read number \"Quantas?\"\nrepeat vezes times\n    print \"Oi\" vezes\ntexto = 1\nprint texto\nclear\n");
        assert_eq!(traduzir(&en, Idioma::Pt).expect("en->pt"), pt);
    }

    #[test]
    fn internal_form_is_english_with_every_symbol() {
        let pt = "// Conta.\nfunção fatorial n\n    se n = 1\n        retorne 1\n    retorne n * fatorial(n - 1)\nx = leia número \"N?\" // oi\nescreva \"é\" fatorial x\npara i em [1 2]\n    limpe\n";
        let en = interno(pt).expect("internal");
        assert_eq!(en, "language english\n// Conta.\nfunction fatorial(n)\n    if n == 1\n        return 1\n    return n * fatorial(n - 1)\nx = number(read(\"N?\")) // oi\nprint(\"é\" fatorial(x))\nfor i in [1 2]\n    clear()\n");
        assert_eq!(interno(&en).expect("same"), en);
    }

    #[test]
    fn detects_collision_when_translating_identifier() {
        // `y` is valid in PT, reserved (`And`) in ES.
        let src = "idioma português\nconstante y = 10\n";
        let err = traduzir(src, Idioma::Es).expect_err("should collide");
        assert_eq!(err[0].codigo, "PTG-0401");
    }

    #[test]
    fn user_functions_never_become_built_in_ones() {
        for src in [
            "função print(a)\n    escreva(a)\nprint(1)\n",
            "função main()\n    escreva(1)\n",
        ] {
            let erro = traduzir(src, Idioma::En).expect_err("collision");
            assert_eq!(erro[0].codigo, "PTG-0401");
        }
        let es = "idioma español\nfunción leia()\n    escribe(1)\nleia()\n";
        assert!(traduzir(es, Idioma::Pt).is_err());
    }
}

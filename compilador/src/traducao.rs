//! Byte-preserving source translator between Portuguese, English, and Spanish.
//! Tradutor de código entre Português, English e Español preservando comentários e formatação.

use crate::diagnostico::{texto_local, Diagnostico, Faixa, Posicao};
use crate::idioma::{FuncaoNativa, Idioma, PalavraChave, TipoNativo};
use crate::lexico::{lexar, TokenKind};

/// Translates a `.ptg` source file from its declared language to `destino`.
/// Comments, whitespace, blank lines, and string literals are preserved byte-for-byte.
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
    let mut colisoes: Vec<Diagnostico> = Vec::new();

    match lex.span_diretiva {
        Some(sp) => edicoes.push((sp.inicio.byte, sp.fim.byte, destino.diretiva().to_owned())),
        None => {
            if destino != Idioma::Pt {
                edicoes.push((0, 0, format!("{}\n", destino.diretiva())));
            }
        }
    }

    let tokens = &lex.tokens;
    let mut em_tipo = false;
    let mut profundidade_tipo: usize = 0;

    for (idx, tok) in tokens.iter().enumerate() {
        let prev = idx.checked_sub(1).map(|i| &tokens[i].kind);
        let next = tokens.get(idx + 1).map(|t| &t.kind);

        match &tok.kind {
            TokenKind::DoisPontos | TokenKind::Seta => {
                em_tipo = true;
            }
            TokenKind::Menor if em_tipo => {
                profundidade_tipo += 1;
            }
            TokenKind::Maior if em_tipo && profundidade_tipo > 0 => {
                profundidade_tipo -= 1;
            }
            TokenKind::Igual
            | TokenKind::AbreChave
            | TokenKind::FechaParen
            | TokenKind::Virgula
            | TokenKind::NovaLinha
            | TokenKind::PontoVirgula
                if profundidade_tipo == 0 =>
            {
                em_tipo = false;
            }
            TokenKind::Palavra(kw) => {
                let nova = kw.grafia(destino).to_owned();
                edicoes.push((tok.span.inicio.byte, tok.span.fim.byte, nova));
            }
            TokenKind::Ident(nome) => {
                let eh_decl_func = matches!(prev, Some(TokenKind::Palavra(PalavraChave::Func)));
                let eh_chamada = matches!(next, Some(TokenKind::AbreParen));

                if em_tipo {
                    if let Some(tipo) = TipoNativo::buscar(lex.idioma, nome) {
                        edicoes.push((
                            tok.span.inicio.byte,
                            tok.span.fim.byte,
                            tipo.grafia(destino).to_owned(),
                        ));
                        continue;
                    }
                }

                if eh_chamada {
                    if let Some(nativa) = FuncaoNativa::buscar(lex.idioma, nome) {
                        edicoes.push((
                            tok.span.inicio.byte,
                            tok.span.fim.byte,
                            nativa.grafia(destino).to_owned(),
                        ));
                        continue;
                    }
                }

                if (eh_decl_func || eh_chamada) && nome == lex.idioma.nome_principal() {
                    let novo_nome = destino.nome_principal();
                    if novo_nome != nome {
                        edicoes.push((
                            tok.span.inicio.byte,
                            tok.span.fim.byte,
                            novo_nome.to_owned(),
                        ));
                    }
                    continue;
                }

                // Detect user identifier colliding with a keyword in target language.
                if PalavraChave::buscar(destino, nome).is_some() {
                    colisoes.push(Diagnostico::erro(
                        "PTG-0401",
                        tok.span,
                        texto_local(
                            lex.idioma,
                            "Colisão de nome ao traduzir",
                            "Identifier collision during translation",
                            "Colisión de nombre al traducir",
                        ),
                        format!(
                            "O nome `{nome}` é palavra reservada em {}. Renomeie antes de traduzir.",
                            destino.codigo().to_ascii_uppercase()
                        ),
                    ));
                }
            }
            _ => {}
        }
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_pt_en_es_pt_is_byte_identical() {
        let pt = "idioma português\n// comentário preservado\nfunção principal() {\n    constante nome = \"Matheus\"\n    escreva(\"Olá, {nome}!\")\n    para numero em 1..=5 {\n        escreva(numero)\n    }\n}\n";
        let en = traduzir(pt, Idioma::En).expect("pt->en");
        assert!(en.contains("language english"));
        assert!(en.contains("// comentário preservado"));
        assert!(en.contains("function main()"));
        assert!(en.contains("constant nome"));
        assert!(en.contains("print(\"Olá, {nome}!\")"));
        let es = traduzir(&en, Idioma::Es).expect("en->es");
        assert!(es.contains("idioma español"));
        assert!(es.contains("función principal()"));
        assert!(es.contains("escribe(\"Olá, {nome}!\")"));
        let back = traduzir(&es, Idioma::Pt).expect("es->pt");
        assert_eq!(back, pt);
    }

    #[test]
    fn detects_collision_when_translating_identifier() {
        // `y` is valid in PT, reserved (`And`) in ES.
        let src = "idioma português\nconstante y = 10\n";
        let err = traduzir(src, Idioma::Es).expect_err("should collide");
        assert_eq!(err[0].codigo, "PTG-0401");
    }
}

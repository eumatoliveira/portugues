//! Finds calls written without parentheses: `escreva "Olá"`, `nome = leia "Nome?"`.
//! Encontra as chamadas sem parênteses. O analisador e o tradutor usam a mesma lista.

use std::collections::BTreeSet;

use crate::idioma::{FuncaoNativa, Idioma, PalavraChave};
use crate::lexico::{Token, TokenKind};

/// Start bytes of the names that are called without parentheses.
///
/// A name is a command at the start of a line, after `=`, `retorne` and `em`.
/// Inside a command, a function followed by a value is a command too, and takes the
/// rest of the line: `escreva busque "pontos" 0` is `escreva(busque("pontos" 0))`.
/// Names that hold a value in the file are never commands.
pub fn achar(tokens: &[Token], idioma: Idioma) -> BTreeSet<usize> {
    let (variaveis, funcoes) = nomes(tokens);
    let nativa = |t: &Token| match &t.kind {
        TokenKind::Ident(n) if !variaveis.contains(n.as_str()) => FuncaoNativa::buscar(idioma, n),
        _ => None,
    };
    let mut saida = BTreeSet::new();
    let mut linha = 0;
    let mut em_comando = false;
    let mut abertos = 0usize;
    for (i, tok) in tokens.iter().enumerate() {
        if comeca_linha(tokens, i) {
            linha = i;
            em_comando = false;
            abertos = 0;
        }
        match tok.kind {
            TokenKind::AbreParen | TokenKind::AbreColchete => abertos += 1,
            TokenKind::FechaParen | TokenKind::FechaColchete => abertos = abertos.saturating_sub(1),
            _ => {}
        }
        let TokenKind::Ident(nome) = &tok.kind else {
            continue;
        };
        if variaveis.contains(nome.as_str()) {
            continue;
        }
        let sozinho = i == linha;
        let guarda = i > linha
            && match &tokens[i - 1].kind {
                TokenKind::Igual => matches!(
                    tokens[linha].kind,
                    TokenKind::Ident(_)
                        | TokenKind::Palavra(PalavraChave::Var | PalavraChave::Const)
                ),
                TokenKind::Palavra(PalavraChave::Return | PalavraChave::In) => true,
                _ => false,
            };
        let eh_leia = nativa(tok) == Some(FuncaoNativa::Leia);
        // Another function that starts a value of the command.
        let encadeado = em_comando
            && abertos == 0
            && !pede_valor(&tokens[i - 1].kind)
            && !saida.contains(&tok.span.inicio.byte)
            && (funcoes.contains(nome.as_str()) || nativa(tok).is_some());
        if !(sozinho || guarda || encadeado) {
            continue;
        }
        let eh_comando = if fim_de_linha(tokens, i + 1) {
            // `mostrar` alone on a line runs the function. `x = leia` reads.
            (eh_leia && !funcoes.contains(nome.as_str()))
                || sozinho && (funcoes.contains(nome.as_str()) || nativa(tok).is_some())
        } else {
            comeca_item(tokens, i + 1, sozinho) && !(sozinho && tem_igual(&tokens[i..]))
        };
        if !eh_comando {
            continue;
        }
        saida.insert(tok.span.inicio.byte);
        em_comando = true;
        // `leia número "Idade?"` reads and converts.
        if eh_leia && eh_conversao(tokens, i + 1, idioma, &variaveis) {
            saida.insert(tokens[i + 1].span.inicio.byte);
        }
    }
    saida
}

/// After an operator, a name is a value of the same expression.
fn pede_valor(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Mais
            | TokenKind::Menos
            | TokenKind::Asterisco
            | TokenKind::Barra
            | TokenKind::Porcento
            | TokenKind::Igual
            | TokenKind::IgualIgual
            | TokenKind::Diferente
            | TokenKind::Menor
            | TokenKind::MenorIgual
            | TokenKind::Maior
            | TokenKind::MaiorIgual
            | TokenKind::Palavra(PalavraChave::And | PalavraChave::Or | PalavraChave::Not)
    )
}

/// `número` after `leia`. With a value after it, it is never a user name.
fn eh_conversao(tokens: &[Token], i: usize, idioma: Idioma, variaveis: &BTreeSet<&str>) -> bool {
    let Some(TokenKind::Ident(n)) = tokens.get(i).map(|t| &t.kind) else {
        return false;
    };
    FuncaoNativa::buscar(idioma, n) == Some(FuncaoNativa::Numero)
        && (comeca_item(tokens, i + 1, false)
            || (fim_de_linha(tokens, i + 1) && !variaveis.contains(n.as_str())))
}

/// Names that hold values and names of functions in the whole file.
fn nomes(tokens: &[Token]) -> (BTreeSet<&str>, BTreeSet<&str>) {
    let mut variaveis = BTreeSet::new();
    let mut funcoes = BTreeSet::new();
    for (i, tok) in tokens.iter().enumerate() {
        match (&tok.kind, tokens.get(i + 1).map(|t| &t.kind)) {
            (TokenKind::Ident(n), Some(TokenKind::Igual)) if comeca_linha(tokens, i) => {
                variaveis.insert(n.as_str());
            }
            (
                TokenKind::Palavra(PalavraChave::Var | PalavraChave::Const | PalavraChave::For),
                Some(TokenKind::Ident(n)),
            ) => {
                variaveis.insert(n);
            }
            (TokenKind::Palavra(PalavraChave::Func), Some(TokenKind::Ident(n))) => {
                funcoes.insert(n.as_str());
                for t in tokens[i + 2..]
                    .iter()
                    .take_while(|t| !matches!(t.kind, TokenKind::NovaLinha))
                {
                    if let TokenKind::Ident(p) = &t.kind {
                        variaveis.insert(p);
                    }
                }
            }
            _ => {}
        }
    }
    (variaveis, funcoes)
}

/// True when the token at `i` is the first one of a statement.
pub(crate) fn comeca_linha(tokens: &[Token], i: usize) -> bool {
    i == 0
        || matches!(
            tokens[i - 1].kind,
            TokenKind::NovaLinha | TokenKind::Recuo | TokenKind::FimRecuo
        )
}

pub(crate) fn fim_de_linha(tokens: &[Token], i: usize) -> bool {
    tokens.get(i).map_or(true, |t| {
        matches!(
            t.kind,
            TokenKind::NovaLinha | TokenKind::FimRecuo | TokenKind::FimArquivo
        )
    })
}

fn tem_igual(tokens: &[Token]) -> bool {
    tokens
        .iter()
        .take_while(|t| t.kind != TokenKind::NovaLinha)
        .any(|t| t.kind == TokenKind::Igual)
}

/// True when the token at `i` starts a value separated from the name before it.
fn comeca_item(tokens: &[Token], i: usize, no_inicio: bool) -> bool {
    let Some(tok) = tokens.get(i) else {
        return false;
    };
    let separado = tokens[i - 1].span.fim.byte < tok.span.inicio.byte;
    match &tok.kind {
        TokenKind::Inteiro(_)
        | TokenKind::Real(_)
        | TokenKind::Texto(_)
        | TokenKind::TextoInterpolado(_)
        | TokenKind::Ident(_)
        | TokenKind::Palavra(PalavraChave::True | PalavraChave::False | PalavraChave::Not) => true,
        TokenKind::AbreColchete => separado,
        // `x = f (a) + b` was always a normal call plus `b`, so it stays like that.
        // At the start of a line, `escreva (a) + b` can only be a command.
        TokenKind::AbreParen => no_inicio && separado && !parentese_fecha_a_linha(tokens, i),
        TokenKind::Menos => {
            separado
                && tokens
                    .get(i + 1)
                    .is_some_and(|p| p.span.inicio.byte == tok.span.fim.byte)
        }
        _ => false,
    }
}

fn parentese_fecha_a_linha(tokens: &[Token], abre: usize) -> bool {
    let mut abertos = 0usize;
    for (i, t) in tokens.iter().enumerate().skip(abre) {
        match t.kind {
            TokenKind::AbreParen => abertos += 1,
            TokenKind::FechaParen => {
                abertos -= 1;
                if abertos == 0 {
                    return fim_de_linha(tokens, i + 1);
                }
            }
            TokenKind::NovaLinha | TokenKind::FimArquivo => return true,
            _ => {}
        }
    }
    true
}

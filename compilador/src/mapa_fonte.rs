//! ECMA-426 Source Map v3 builder with self-contained Base64-VLQ encoding.
//! Construtor de mapa de origem ECMA-426 (v3) com codificação Base64-VLQ própria.

use crate::diagnostico::escapar_json;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Single mapping between a generated line and an original source line (0-based).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapeamentoLinha {
    /// 0-based line index in the generated `.mjs` file.
    pub linha_gerada: usize,
    /// 0-based line index in the original `.ptg` file.
    pub linha_fonte: usize,
    /// 0-based column index in the original `.ptg` file.
    pub coluna_fonte: usize,
}

/// Encodes a signed integer as Base64-VLQ according to ECMA-426.
/// Codifica um inteiro com sinal em Base64-VLQ conforme a ECMA-426.
pub fn codificar_vlq(valor: i64) -> String {
    let mut vlq: u64 = if valor < 0 {
        ((-valor) as u64) << 1 | 1
    } else {
        (valor as u64) << 1
    };

    let mut out = String::new();
    loop {
        let mut digit = (vlq & 0x1f) as u8;
        vlq >>= 5;
        if vlq > 0 {
            digit |= 0x20; // continuation bit / bit de continuação
        }
        out.push(BASE64[digit as usize] as char);
        if vlq == 0 {
            break;
        }
    }
    out
}

/// Generates an ECMA-426 Source Map v3 JSON string.
/// Gera o JSON de um Source Map v3 (ECMA-426).
pub fn gerar_mapa_fonte(
    arquivo_gerado: &str,
    arquivo_fonte: &str,
    total_linhas_geradas: usize,
    mapeamentos: &[MapeamentoLinha],
) -> String {
    let mut por_linha: Vec<Option<MapeamentoLinha>> = vec![None; total_linhas_geradas];
    for &m in mapeamentos {
        if m.linha_gerada < total_linhas_geradas {
            por_linha[m.linha_gerada] = Some(m);
        }
    }

    let mut mappings = String::new();
    let mut prev_src_line: i64 = 0;
    let mut prev_src_col: i64 = 0;

    for (idx, item) in por_linha.iter().enumerate() {
        if idx > 0 {
            mappings.push(';');
        }
        if let Some(m) = item {
            // Segment fields: [genCol, sourceIdx, origLine, origCol]
            mappings.push_str(&codificar_vlq(0)); // generated col always 0 (relative to line start)
            mappings.push_str(&codificar_vlq(0)); // single source file (index 0, delta 0)
            let dl = m.linha_fonte as i64 - prev_src_line;
            let dc = m.coluna_fonte as i64 - prev_src_col;
            mappings.push_str(&codificar_vlq(dl));
            mappings.push_str(&codificar_vlq(dc));
            prev_src_line = m.linha_fonte as i64;
            prev_src_col = m.coluna_fonte as i64;
        }
    }

    format!(
        "{{\"version\":3,\"file\":{},\"sourceRoot\":\"\",\"sources\":[{}],\"names\":[],\"mappings\":{}}}",
        escapar_json(arquivo_gerado),
        escapar_json(arquivo_fonte),
        escapar_json(&mappings),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vlq_known_vectors() {
        assert_eq!(codificar_vlq(0), "A");
        assert_eq!(codificar_vlq(1), "C");
        assert_eq!(codificar_vlq(-1), "D");
        assert_eq!(codificar_vlq(16), "gB");
        assert_eq!(codificar_vlq(-16), "hB");
        assert_eq!(codificar_vlq(123456), "gkxH");
    }

    #[test]
    fn source_map_structure_and_deltas() {
        let json = gerar_mapa_fonte(
            "ola.mjs",
            "ola.ptg",
            4,
            &[
                MapeamentoLinha {
                    linha_gerada: 1,
                    linha_fonte: 3,
                    coluna_fonte: 4,
                },
                MapeamentoLinha {
                    linha_gerada: 3,
                    linha_fonte: 4,
                    coluna_fonte: 4,
                },
            ],
        );
        assert!(json.contains("\"version\":3"));
        assert!(json.contains("\"file\":\"ola.mjs\""));
        assert!(json.contains("\"sources\":[\"ola.ptg\"]"));
        // Line 0 empty, line 1 -> [0,0,3,4] = AAGI, line 2 empty, line 3 -> [0,0,1,0] = AACA
        assert!(json.contains("\"mappings\":\";AAGI;;AACA\""));
    }
}

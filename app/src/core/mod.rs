//! Utilidades de base do aplicativo.

pub mod paths;

/// Normaliza um texto para pesquisa: converte para minúsculas e
/// remove acentos e diacríticos das línguas suportadas
/// (pt-BR, en, es, fr, de, it).
///
/// Exemplo: "Conhecimento" → "conhecimento", "Coração" → "coracao",
/// "Straße" → "strasse".
///
/// Deve permanecer compatível com `tools/lib.py::normalize`,
/// usado na construção dos bancos de dados.
pub fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        for lower in ch.to_lowercase() {
            match lower {
                'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => out.push('a'),
                'æ' => out.push_str("ae"),
                'ç' => out.push('c'),
                'é' | 'è' | 'ê' | 'ë' => out.push('e'),
                'í' | 'ì' | 'î' | 'ï' => out.push('i'),
                'ñ' => out.push('n'),
                'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ø' => out.push('o'),
                'œ' => out.push_str("oe"),
                'ú' | 'ù' | 'û' | 'ü' => out.push('u'),
                'ý' | 'ÿ' => out.push('y'),
                'ß' => out.push_str("ss"),
                'ð' => out.push('d'),
                'þ' => out.push_str("th"),
                other => out.push(other),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn remove_acentos_e_maiusculas() {
        assert_eq!(normalize("Conhecimento"), "conhecimento");
        assert_eq!(normalize("CORAÇÃO"), "coracao");
        assert_eq!(normalize("Abelhã"), "abelha");
    }

    #[test]
    fn trata_especiais_das_linguas_suportadas() {
        assert_eq!(normalize("Año"), "ano");
        assert_eq!(normalize("Être"), "etre");
        assert_eq!(normalize("Über"), "uber");
        assert_eq!(normalize("Stoß"), "stoss");
        assert_eq!(normalize("œuvre"), "oeuvre");
    }

    #[test]
    fn preserva_espacos_e_digitos() {
        assert_eq!(normalize("Pé de Meia 12"), "pe de meia 12");
    }
}

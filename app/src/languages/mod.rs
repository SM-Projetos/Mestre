//! Gerenciamento de idiomas: registro central e pacotes instalados.
//!
//! O registro central (`metadata/languages.json`) descreve os idiomas
//! suportados; um idioma é considerado **instalado** quando o arquivo
//! `{id}.db` correspondente existe no diretório de dicionários.
//! Cada pacote carrega um `manifest.json` gerado na construção
//! (contagens, versão do esquema e integridade).

use serde_json::Value;
use std::path::{Path, PathBuf};

/// Informações de um idioma no registro central.
#[derive(Debug, Clone, PartialEq)]
pub struct LanguageInfo {
    pub id: String,
    pub name: String,
    pub variant: String,
    /// planned | seed | available
    pub status: String,
    pub package_version: Option<String>,
}

/// Caminhos candidatos ao diretório de dicionários
/// (raiz do repositório ou `app/` na execução com cargo).
pub fn dictionaries_roots() -> Vec<PathBuf> {
    vec![
        PathBuf::from("dictionaries"),
        PathBuf::from("../dictionaries"),
    ]
}

/// Carrega o registro central de idiomas.
pub fn load_registry(path: &Path) -> Result<Vec<LanguageInfo>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|err| format!("não foi possível ler {:?}: {err}", path))?;
    parse_registry(&text)
}

/// Interpreta o conteúdo do registro central.
fn parse_registry(text: &str) -> Result<Vec<LanguageInfo>, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|err| format!("JSON inválido: {err}"))?;
    let languages = value
        .get("languages")
        .and_then(Value::as_array)
        .ok_or("registro sem a lista 'languages'")?;

    let mut infos = Vec::with_capacity(languages.len());
    for item in languages {
        let id = item
            .get("id")
            .and_then(Value::as_str)
            .ok_or("idioma sem 'id'")?;
        infos.push(LanguageInfo {
            id: id.to_string(),
            name: item
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or(id)
                .to_string(),
            variant: item
                .get("variant")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            status: item
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("planned")
                .to_string(),
            package_version: item
                .get("package_version")
                .and_then(Value::as_str)
                .map(String::from),
        });
    }
    Ok(infos)
}

/// Identificadores dos idiomas com banco instalado (arquivo `{id}.db`
/// presente em algum dos diretórios candidatos), em ordem estável.
pub fn installed_language_ids(roots: &[PathBuf]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            if let Some(id) = path.file_name().and_then(|name| name.to_str()) {
                if root.join(id).join(format!("{id}.db")).exists()
                    && !ids.iter().any(|known| known == id)
                {
                    ids.push(id.to_string());
                }
            }
        }
    }
    ids.sort();
    ids
}

/// Localiza o banco de um idioma nos diretórios candidatos.
pub fn locate_database(language_id: &str) -> Option<PathBuf> {
    dictionaries_roots()
        .into_iter()
        .map(|root| root.join(language_id).join(format!("{language_id}.db")))
        .find(|path| path.exists())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "schema_version": 1,
      "languages": [
        {"id": "pt-BR", "name": "Português", "variant": "Português brasileiro",
         "status": "seed", "package_version": "0.1.0"},
        {"id": "es", "name": "Espanhol", "variant": "es", "status": "planned"}
      ]
    }"#;

    #[test]
    fn registro_e_interpretado_completamente() {
        let infos = parse_registry(SAMPLE).unwrap();
        assert_eq!(infos.len(), 2);
        assert_eq!(infos[0].id, "pt-BR");
        assert_eq!(infos[0].variant, "Português brasileiro");
        assert_eq!(infos[0].status, "seed");
        assert_eq!(infos[0].package_version.as_deref(), Some("0.1.0"));
        assert_eq!(infos[1].status, "planned");
        assert!(infos[1].package_version.is_none());
    }

    #[test]
    fn registro_real_e_valido() {
        // Guarda contra regressões no formato do registro central.
        let text = include_str!("../../../metadata/languages.json");
        let infos = parse_registry(text).unwrap();
        assert!(infos.iter().any(|info| info.id == "pt-BR"));
        assert!(infos.iter().any(|info| info.id == "en"));
    }

    #[test]
    fn instalados_sao_detectados_por_banco_existente() {
        let temp = std::env::temp_dir().join(format!(
            "mestre-test-{}-langs",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&temp);
        for id in ["pt-BR", "en"] {
            let dir = temp.join(id);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(format!("{id}.db")), b"").unwrap();
        }
        let dir = temp.join("es");
        std::fs::create_dir_all(&dir).unwrap(); // sem .db → não instalado

        let ids = installed_language_ids(&[temp.clone()]);
        assert_eq!(ids, vec!["en".to_string(), "pt-BR".to_string()]);

        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn banco_de_idioma_e_localizado() {
        // Idiomas instalados do repositório real: pt-BR, en, es.
        assert!(locate_database("pt-BR").is_some());
        assert!(locate_database("en").is_some());
        assert!(locate_database("es").is_some());
        assert!(locate_database("fr").is_none());
    }
}

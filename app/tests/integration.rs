//! Testes de integração do fluxo ponta-a-ponta:
//! dados editoriais (JSONL) → tools/build_database.py → banco SQLite → Rust.
//!
//! O banco `dictionaries/<idioma>/<idioma>.db` é um artefato construído
//! pelas ferramentas Python (não versionado). Quando o banco não estiver
//! presente, estes testes são pulados com aviso.

use app::database::{LanguageDb, SCHEMA_VERSION};
use std::path::Path;

fn seed_db() -> Option<LanguageDb> {
    let path = Path::new("../dictionaries/pt-BR/pt-BR.db");
    if !path.exists() {
        eprintln!(
            "AVISO: banco de semeadura não encontrado em {:?}. \
             Construa com `python3 -m tools.build_database pt-BR` na raiz do repositório. \
             Teste pulado.",
            path
        );
        return None;
    }
    let db = LanguageDb::open(path).expect("falha ao abrir o banco de semeadura");
    Some(db)
}

#[test]
fn esquema_do_banco_de_semeadura_e_suportado() {
    let Some(db) = seed_db() else { return };
    assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
    db.check_schema().unwrap();
}

#[test]
fn metadados_do_pacote_batem_com_o_conteudo() {
    let Some(db) = seed_db() else { return };
    let meta = db.package_meta().unwrap();
    assert_eq!(meta.language_id, "pt-BR");
    assert_eq!(meta.entry_count, db.count_entries().unwrap());
    assert!(meta.entry_count > 0);
}

#[test]
fn pesquisa_encontra_verbete_ignorando_acentos_e_maiusculas() {
    let Some(db) = seed_db() else { return };
    // Verbete presente no acervo revisado, escolhido por ter acepção
    // única e sinônimos documentados.
    let entry = db
        .first_by_word("ACRIMÔNIA")
        .unwrap()
        .expect("verbete 'acrimônia' deveria existir no banco de semeadura");
    assert_eq!(entry.word, "acrimônia");
    assert!(!entry.senses.is_empty());

    // Acepções ordenadas corretamente por posição (regressão do bug do builder).
    for (index, sense) in entry.senses.iter().enumerate() {
        assert_eq!(
            sense.position,
            (index + 1) as i64,
            "acepções devem estar em ordem crescente"
        );
        assert!(!sense.definition.is_empty());
    }
    assert_eq!(entry.senses[0].synonyms, vec!["rispidez", "azedume"]);
}

#[test]
fn pesquisa_por_prefixo_e_substring_no_banco_de_semeadura() {
    let Some(db) = seed_db() else { return };
    let results = db.search("abne", 50).unwrap();
    assert!(
        results.iter().any(|e| e.word == "abnegação"),
        "pesquisa por prefixo 'abne' deveria encontrar 'abnegação'"
    );

    let contains = db.search("bneg", 50).unwrap();
    assert!(
        contains.iter().any(|e| e.word == "abnegação"),
        "pesquisa por substring 'bneg' deveria encontrar 'abnegação'"
    );
}

#[test]
fn listagem_por_letra_no_banco_de_semeadura() {
    let Some(db) = seed_db() else { return };
    let words = db.words_by_letter('b', 200).unwrap();
    assert!(!words.is_empty(), "letra 'b' não deveria estar vazia");
    assert!(
        words
            .iter()
            .all(|e| e.word.to_lowercase().starts_with('b')),
        "listagem por 'b' deve conter somente palavras iniciadas em 'b'"
    );
}

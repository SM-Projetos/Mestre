//! Seleções da tela inicial "Descobrir palavras" (Fase 4).
//!
//! Responsabilidades:
//! - **Palavra do dia**: escolha determinística por (data local, idioma)
//!   entre os verbetes marcados com `palavra_do_dia_elegivel`; a escolha
//!   persistida no mesmo dia prevalece — reabrir o aplicativo não a altera.
//! - **Palavras pouco conhecidas** e **curiosas**: três verbetes por vez,
//!   renovados por botão próprio (sem tocar na palavra do dia), evitando
//!   repetir imediatamente as palavras recém-exibidas.
//! - **Expressão popular**: escolha diária entre as expressões do acervo.
//!
//! As seleções são persistidas **por idioma** em um arquivo JSON no
//! diretório de dados do usuário (`XDG_DATA_HOME/mestre` ou
//! `~/.local/share/mestre`), separado dos bancos de idiomas
//! distribuídos: alternar o idioma principal não altera a palavra do
//! dia de cada idioma durante o dia.

use crate::core::paths::user_data_dir;
use crate::database::{Entry, Expression, LanguageDb};
use serde_json::{json, Value};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

/// Tags de descoberta usadas pelas seções da tela inicial.
pub const TAG_WORD_OF_DAY: &str = "palavra_do_dia_elegivel";
pub const TAG_LITTLE_KNOWN: &str = "pouco_conhecida";
pub const TAG_CURIOUS: &str = "curiosa";

/// Quantidade de palavras exibidas por seção renovável.
pub const SECTION_SIZE: usize = 3;

/// Seleções da tela inicial, já carregadas do banco com conteúdo completo.
pub struct HomeSelections {
    pub word_of_day: Option<Entry>,
    pub little_known: Vec<Entry>,
    pub curious: Vec<Entry>,
    pub expression: Option<Expression>,
}

/// Seção renovável por botão próprio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    LittleKnown,
    Curious,
}

/// Persistência local das seleções: um pequeno JSON no diretório de
/// dados do usuário, separado dos bancos de idiomas.
#[derive(Debug, Clone)]
pub struct DiscoveryStore {
    path: PathBuf,
}

impl DiscoveryStore {
    /// Abre o repositório de seleções no diretório padrão do usuário.
    pub fn open() -> Self {
        let dir = user_data_dir();
        let _ = std::fs::create_dir_all(&dir);
        Self {
            path: dir.join("discovery.json"),
        }
    }

    /// Caminho explícito (usado pelos testes).
    pub fn at(path: PathBuf) -> Self {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        Self { path }
    }

    /// Lê o estado persistido; estado ausente ou corrompido vazio.
    pub fn load(&self) -> Value {
        std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_else(|| json!({}))
    }

    /// Grava o estado persistido (falhas de gravação são toleradas:
    /// o aplicativo continua com seleções em memória).
    pub fn save(&self, state: &Value) {
        if let Ok(text) = serde_json::to_string_pretty(state) {
            let _ = std::fs::write(&self.path, text);
        }
    }
}

/// Lê o estado persistido de um idioma; estado ausente ou corrompido
/// vira objeto vazio. Migra o formato antigo (seleção única com campo
/// `language`) para o armazenamento por idioma.
fn load_language_state(store: &DiscoveryStore, language: &str) -> Value {
    let state = store.load();
    if !state.is_object() {
        return json!({});
    }
    if let Some(scoped) = state
        .get("languages")
        .and_then(|langs| langs.get(language))
    {
        return scoped.clone();
    }
    // Formato antigo: só preserva o que pertence a este idioma.
    let mut scoped = json!({});
    for key in ["word_of_day", "expression"] {
        if let Some(item) = state.get(key) {
            if item.get("language").and_then(Value::as_str) == Some(language) {
                scoped[key] = item.clone();
            }
        }
    }
    scoped
}

/// Grava o estado persistido de um idioma, preservando os demais.
fn save_language_state(store: &DiscoveryStore, language: &str, scoped: &Value) {
    let mut state = store.load();
    if !state.is_object() {
        state = json!({});
    }
    let mut languages = state.get("languages").cloned().unwrap_or_else(|| json!({}));
    languages[language] = scoped.clone();
    store.save(&json!({ "languages": languages }));
}

/// Ordena identificadores por um hash estável de (semente, id).
///
/// A mesma semente sempre produz a mesma ordem; sementes distintas
/// produzem ordens variadas — base das seleções determinísticas.
fn ordered_by_seed(ids: &[String], seed: &str) -> Vec<String> {
    let mut keyed: Vec<(u64, &String)> = ids
        .iter()
        .map(|id| {
            let mut hasher = DefaultHasher::new();
            seed.hash(&mut hasher);
            id.hash(&mut hasher);
            (hasher.finish(), id)
        })
        .collect();
    keyed.sort_by_key(|(hash, _)| *hash);
    keyed.into_iter().map(|(_, id)| id.clone()).collect()
}

/// Seleciona os primeiros `count` da ordem gerada, ignorando os
/// recém-exibidos; quando restam menos candidatos que `count`,
/// devolve apenas os não repetidos (repetir imediatamente é pior
/// do que exibir menos palavras).
fn pick_excluding(ordered: &[String], exclude: &[String], count: usize) -> Vec<String> {
    ordered
        .iter()
        .filter(|id| !exclude.contains(id))
        .take(count)
        .cloned()
        .collect()
}

/// Palavra do dia: determinística por (data, idioma); a escolha
/// persistida no mesmo dia prevalece enquanto o verbete existir.
fn pick_word_of_day(
    db: &LanguageDb,
    language: &str,
    date: &str,
    persisted: Option<&str>,
) -> rusqlite::Result<Option<String>> {
    let tagged = db.entries_by_tag(TAG_WORD_OF_DAY, 1000)?;
    let ids: Vec<String> = if tagged.is_empty() {
        // Sem marcações editoriais, qualquer verbete completo é elegível.
        db.all_entry_ids(1000)?
    } else {
        tagged.into_iter().map(|entry| entry.id).collect()
    };
    if ids.is_empty() {
        return Ok(None);
    }

    if let Some(id) = persisted {
        if ids.iter().any(|candidate| candidate == id) {
            return Ok(Some(id.to_string()));
        }
    }

    let ordered = ordered_by_seed(&ids, &format!("{language}|{date}|palavra-do-dia"));
    Ok(ordered.first().cloned())
}

/// Expressão do dia: determinística por (data, idioma), com a escolha
/// persistida no mesmo dia prevalecendo.
fn pick_expression(
    db: &LanguageDb,
    language: &str,
    date: &str,
    persisted: Option<&str>,
) -> rusqlite::Result<Option<String>> {
    let ids: Vec<String> = db.expressions()?.into_iter().map(|e| e.id).collect();
    if ids.is_empty() {
        return Ok(None);
    }

    if let Some(id) = persisted {
        if ids.iter().any(|candidate| candidate == id) {
            return Ok(Some(id.to_string()));
        }
    }

    let ordered = ordered_by_seed(&ids, &format!("{language}|{date}|expressao-popular"));
    Ok(ordered.first().cloned())
}

/// Seleção de uma seção renovável: nova ordem por semente (data, idioma,
/// epoch), evitando repetir as palavras recém-exibidas.
fn pick_section(
    db: &LanguageDb,
    tag: &str,
    language: &str,
    date: &str,
    epoch: u64,
    previous_ids: &[String],
) -> rusqlite::Result<Vec<String>> {
    let ids: Vec<String> = db
        .entries_by_tag(tag, 1000)?
        .into_iter()
        .map(|entry| entry.id)
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let ordered = ordered_by_seed(&ids, &format!("{language}|{tag}|{date}|{epoch}"));
    Ok(pick_excluding(&ordered, previous_ids, SECTION_SIZE))
}

/// Renova (ou mantém) o estado persistido de uma seção e devolve os ids
/// a exibir. `force` representa o botão de atualização da própria seção.
fn renew_section(
    state: &mut Value,
    db: &LanguageDb,
    key: &str,
    tag: &str,
    language: &str,
    date: &str,
    force: bool,
) -> rusqlite::Result<Vec<String>> {
    let stored = state.get(key).cloned().unwrap_or_else(|| json!({}));
    let stored_date = stored.get("date").and_then(Value::as_str).map(String::from);
    let stored_epoch = stored.get("epoch").and_then(Value::as_u64).unwrap_or(0);
    let stored_ids: Vec<String> = stored
        .get("ids")
        .and_then(Value::as_array)
        .map(|ids| {
            ids.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();

    // Candidatos atuais: ids persistidos que não existem mais são descartados.
    let candidates: Vec<String> = db
        .entries_by_tag(tag, 1000)?
        .into_iter()
        .map(|entry| entry.id)
        .collect();
    let stored_ids: Vec<String> = stored_ids
        .into_iter()
        .filter(|id| candidates.iter().any(|candidate| candidate == id))
        .collect();

    let (ids, epoch) = if stored_date.as_deref() == Some(date)
        && !force
        && !stored_ids.is_empty()
    {
        (stored_ids, stored_epoch)
    } else if stored_date.as_deref() == Some(date) {
        // Renovação manual (ou seção vazia): nova semente, excluindo as exibidas.
        let picked = pick_section(db, tag, language, date, stored_epoch + 1, &stored_ids)?;
        (picked, stored_epoch + 1)
    } else {
        // Novo dia: renova automaticamente, sem exclusões.
        (pick_section(db, tag, language, date, 0, &[])?, 0)
    };

    state[key] = json!({"date": date, "ids": ids, "epoch": epoch});
    Ok(state
        .get(key)
        .and_then(|section| section.get("ids"))
        .and_then(Value::as_array)
        .map(|ids| {
            ids.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default())
}

/// Carrega (ou renova, se o dia mudou) todas as seleções da tela inicial.
pub fn load_or_select(
    db: &LanguageDb,
    language: &str,
    date: &str,
    store: &DiscoveryStore,
) -> rusqlite::Result<HomeSelections> {
    let mut state = load_language_state(store, language);
    if !state.is_object() {
        state = json!({});
    }

    // Palavra do dia: persistida no mesmo dia prevalece (por idioma).
    let wotd_state = state.get("word_of_day").cloned().unwrap_or_else(|| json!({}));
    let same_day = wotd_state.get("date").and_then(Value::as_str) == Some(date);
    let persisted_id = wotd_state
        .get("entry_id")
        .and_then(Value::as_str)
        .map(String::from);
    let word_of_day_id = if same_day && persisted_id.is_some() {
        pick_word_of_day(db, language, date, persisted_id.as_deref())?
    } else {
        pick_word_of_day(db, language, date, None)?
    };
    if let Some(id) = &word_of_day_id {
        state["word_of_day"] = json!({"date": date, "entry_id": id});
    }

    // Seções renováveis.
    let little_known_ids =
        renew_section(&mut state, db, "little_known", TAG_LITTLE_KNOWN, language, date, false)?;
    let curious_ids = renew_section(&mut state, db, "curious", TAG_CURIOUS, language, date, false)?;

    // Expressão popular.
    let expr_state = state.get("expression").cloned().unwrap_or_else(|| json!({}));
    let expr_same_day = expr_state.get("date").and_then(Value::as_str) == Some(date);
    let expr_persisted = expr_state
        .get("expression_id")
        .and_then(Value::as_str)
        .map(String::from);
    let expression_id = if expr_same_day && expr_persisted.is_some() {
        pick_expression(db, language, date, expr_persisted.as_deref())?
    } else {
        pick_expression(db, language, date, None)?
    };
    if let Some(id) = &expression_id {
        state["expression"] = json!({"date": date, "expression_id": id});
    }

    save_language_state(store, language, &state);

    Ok(HomeSelections {
        word_of_day: load_single_entry(db, word_of_day_id.as_deref())?,
        little_known: load_entries(db, &little_known_ids)?,
        curious: load_entries(db, &curious_ids)?,
        expression: load_single_expression(db, expression_id.as_deref())?,
    })
}

/// Renovação manual de uma seção por botão próprio: nova seleção sem
/// repetir as palavras recém-exibidas. A palavra do dia não é afetada.
pub fn refresh_section(
    db: &LanguageDb,
    language: &str,
    date: &str,
    store: &DiscoveryStore,
    section: Section,
) -> rusqlite::Result<Vec<Entry>> {
    let mut state = load_language_state(store, language);
    if !state.is_object() {
        state = json!({});
    }

    let (key, tag) = match section {
        Section::LittleKnown => ("little_known", TAG_LITTLE_KNOWN),
        Section::Curious => ("curious", TAG_CURIOUS),
    };
    let ids = renew_section(&mut state, db, key, tag, language, date, true)?;
    save_language_state(store, language, &state);
    load_entries(db, &ids)
}

/// Carrega verbetes completos por lista de ids, ignorando inexistentes.
fn load_entries(db: &LanguageDb, ids: &[String]) -> rusqlite::Result<Vec<Entry>> {
    let mut entries = Vec::with_capacity(ids.len());
    for id in ids {
        if let Some(entry) = db.entry_by_id(id)? {
            entries.push(entry);
        }
    }
    Ok(entries)
}

fn load_single_entry(
    db: &LanguageDb,
    id: Option<&str>,
) -> rusqlite::Result<Option<Entry>> {
    match id {
        Some(id) => db.entry_by_id(id),
        None => Ok(None),
    }
}

fn load_single_expression(
    db: &LanguageDb,
    id: Option<&str>,
) -> rusqlite::Result<Option<Expression>> {
    match id {
        Some(id) => Ok(db
            .expressions()?
            .into_iter()
            .find(|expression| expression.id == id)),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Banco de teste com verbetes marcados e duas expressões.
    fn tagged_db() -> LanguageDb {
        let db = LanguageDb::open_in_memory().unwrap();
        db.apply_schema().unwrap();

        let mut batch = String::from(
            "INSERT INTO meta (key, value) VALUES
                ('language_id', 'pt-BR'), ('name', 'Português'),
                ('variant', 'Português brasileiro'), ('version', '0.1.0'),
                ('entry_count', '12'), ('updated_at', '2026-11-17T00:00:00Z');\n",
        );
        for i in 0..12 {
            batch.push_str(&format!(
                "INSERT INTO entries (id, word, normalized, syllables, parts_of_speech, editorial_status)
                 VALUES ('pt-BR-p{i}', 'palavra{i}', 'palavra{i}', '[]', '[]', 'draft');\n"
            ));
            let tag = if i % 4 == 0 {
                TAG_WORD_OF_DAY
            } else if i % 3 == 0 {
                TAG_CURIOUS
            } else {
                TAG_LITTLE_KNOWN
            };
            batch.push_str(&format!(
                "INSERT INTO discovery_tags (entry_id, tag) VALUES ('pt-BR-p{i}', '{tag}');\n"
            ));
        }
        batch.push_str(
            r#"
            INSERT INTO expressions (id, text, normalized, meaning, editorial_status) VALUES
                ('pt-BR-expr-a', 'expressão a', 'expressao a', 'Significado a.', 'draft'),
                ('pt-BR-expr-b', 'expressão b', 'expressao b', 'Significado b.', 'draft');
            "#,
        );
        db.conn().execute_batch(&batch).unwrap();
        db
    }

    #[test]
    fn ordenacao_por_semente_e_deterministica_e_variada() {
        let ids: Vec<String> = (0..20).map(|i| format!("id-{i}")).collect();

        let first = ordered_by_seed(&ids, "semente-a");
        let again = ordered_by_seed(&ids, "semente-a");
        assert_eq!(first, again, "mesma semente, mesma ordem");

        let other = ordered_by_seed(&ids, "semente-b");
        assert_ne!(first, other, "sementes distintas variam a ordem");

        // É uma permutação: nenhum candidato se perde.
        let mut sorted = first.clone();
        sorted.sort();
        let mut sorted_ids = ids.clone();
        sorted_ids.sort();
        assert_eq!(sorted, sorted_ids);
    }

    #[test]
    fn selecao_de_secao_exclui_recem_exibidas() {
        let db = tagged_db();
        let ids = pick_section(&db, TAG_LITTLE_KNOWN, "pt-BR", "2026-11-17", 0, &[]).unwrap();
        assert_eq!(ids.len(), SECTION_SIZE);

        let renewed =
            pick_section(&db, TAG_LITTLE_KNOWN, "pt-BR", "2026-11-17", 1, &ids).unwrap();
        assert_eq!(renewed.len(), SECTION_SIZE);
        for id in &ids {
            assert!(
                !renewed.contains(id),
                "palavra recém-exibida não deve repetir na renovação"
            );
        }
    }

    #[test]
    fn secao_com_poucos_candidatos_respeita_a_exclusao() {
        let db = tagged_db();
        // 3 verbetes com palavra_do_dia_elegivel (p0, p4, p8):
        // excluir dois deve devolver apenas o terceiro, sem repetir.
        let exclude: Vec<String> = vec!["pt-BR-p0".into(), "pt-BR-p4".into()];
        let picked =
            pick_section(&db, TAG_WORD_OF_DAY, "pt-BR", "2026-11-17", 3, &exclude).unwrap();
        assert_eq!(picked, vec!["pt-BR-p8".to_string()]);

        // Excluir todos: nenhuma repetição é forçada.
        let exclude: Vec<String> = vec!["pt-BR-p0".into(), "pt-BR-p4".into(), "pt-BR-p8".into()];
        let picked =
            pick_section(&db, TAG_WORD_OF_DAY, "pt-BR", "2026-11-17", 4, &exclude).unwrap();
        assert!(picked.is_empty());
    }

    #[test]
    fn palavra_do_dia_persistida_prevalece_no_mesmo_dia() {
        let db = tagged_db();
        let store = DiscoveryStore::at(
            std::env::temp_dir().join(format!("mestre-test-{}-wotd.json", std::process::id())),
        );

        let day = "2026-11-17";
        let first = load_or_select(&db, "pt-BR", day, &store).unwrap();
        let second = load_or_select(&db, "pt-BR", day, &store).unwrap();

        assert_eq!(
            first.word_of_day.as_ref().unwrap().id,
            second.word_of_day.as_ref().unwrap().id,
            "reabrir o aplicativo no mesmo dia não muda a palavra do dia"
        );
        assert!(first.little_known.len() == SECTION_SIZE);
        assert!(first.curious.len() == SECTION_SIZE);
        assert!(first.expression.is_some());
    }

    #[test]
    fn renovacao_manual_nao_altera_a_palavra_do_dia() {
        let db = tagged_db();
        let store = DiscoveryStore::at(
            std::env::temp_dir().join(format!("mestre-test-{}-refresh.json", std::process::id())),
        );

        let day = "2026-11-17";
        let before = load_or_select(&db, "pt-BR", day, &store).unwrap();
        let wotd_id = before.word_of_day.as_ref().unwrap().id.clone();

        let renewed = refresh_section(&db, "pt-BR", day, &store, Section::LittleKnown).unwrap();
        assert_eq!(renewed.len(), SECTION_SIZE);
        for entry in &renewed {
            assert!(
                !before.little_known.iter().any(|old| old.id == entry.id),
                "renovação não deve repetir as palavras exibidas"
            );
        }

        let after = load_or_select(&db, "pt-BR", day, &store).unwrap();
        assert_eq!(
            after.word_of_day.as_ref().unwrap().id, wotd_id,
            "a palavra do dia é independente das renovações"
        );
    }

    #[test]
    fn troca_de_idioma_preserva_a_palavra_do_dia_de_cada_um() {
        let db = tagged_db();
        let store = DiscoveryStore::at(
            std::env::temp_dir().join(format!("mestre-test-{}-langs2.json", std::process::id())),
        );

        let day = "2026-11-17";
        let pt = load_or_select(&db, "pt-BR", day, &store).unwrap();
        let en = load_or_select(&db, "en", day, &store).unwrap();

        // Depois de alternar entre idiomas, cada um mantém a própria
        // palavra do dia no mesmo dia.
        let pt_again = load_or_select(&db, "pt-BR", day, &store).unwrap();
        let en_again = load_or_select(&db, "en", day, &store).unwrap();

        assert_eq!(
            pt.word_of_day.as_ref().unwrap().id,
            pt_again.word_of_day.as_ref().unwrap().id,
            "alternar idiomas não muda a palavra do dia de pt-BR"
        );
        assert_eq!(
            en.word_of_day.as_ref().unwrap().id,
            en_again.word_of_day.as_ref().unwrap().id,
            "alternar idiomas não muda a palavra do dia de en"
        );
    }

    #[test]
    fn acervo_sem_candidatos_gera_selecoes_vazias() {
        let db = LanguageDb::open_in_memory().unwrap();
        db.apply_schema().unwrap();
        let store = DiscoveryStore::at(
            std::env::temp_dir().join(format!("mestre-test-{}-empty.json", std::process::id())),
        );

        let selections = load_or_select(&db, "pt-BR", "2026-11-17", &store).unwrap();
        assert!(selections.word_of_day.is_none());
        assert!(selections.little_known.is_empty());
        assert!(selections.curious.is_empty());
        assert!(selections.expression.is_none());
    }
}

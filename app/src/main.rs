//! Mestre — Dicionário multilíngue offline.
//!
//! Fase 4 — Descobrir palavras: além da pesquisa e dos verbetes
//! (Fase 3), a tela inicial exibe a palavra do dia, palavras pouco
//! conhecidas e curiosas e a expressão popular, com seleções
//! determinísticas por dia e persistidas no diretório do usuário.

slint::include_modules!();

use app::database::{Entry, LanguageDb};
use app::discovery::{self, DiscoveryStore};
use slint::{ModelRc, SharedString, VecModel};
use std::path::PathBuf;
use std::rc::Rc;

/// Idioma principal da instalação (múltiplos idiomas chegam na Fase 6).
const LANGUAGE: &str = "pt-BR";

/// Data local de hoje, no formato ISO — semente das seleções diárias.
fn today_iso() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Procura o banco do idioma principal em locais conhecidos.
/// Funciona com `cargo run` executado na raiz do repositório ou em `app/`.
fn locate_database() -> Option<PathBuf> {
    [
        PathBuf::from("dictionaries/pt-BR/pt-BR.db"),
        PathBuf::from("../dictionaries/pt-BR/pt-BR.db"),
    ]
    .into_iter()
    .find(|path| path.exists())
}

fn main() {
    let app = AppWindow::new().expect("Falha ao criar a janela principal");

    let db: Option<Rc<LanguageDb>> = locate_database().and_then(|path| {
        match LanguageDb::open(&path) {
            Ok(db) => {
                if let Err(err) = db.check_schema() {
                    eprintln!("Aviso: {err}");
                }
                Some(Rc::new(db))
            }
            Err(err) => {
                eprintln!("Aviso: falha ao abrir o banco {:?}: {err}", path);
                None
            }
        }
    });

    if db.is_none() {
        eprintln!(
            "Aviso: banco pt-BR.db não encontrado. Construa com `python3 -m tools.build_database pt-BR` na raiz do repositório."
        );
    }

    // Tela inicial: carrega (ou renova) as seleções do dia e persiste.
    let store = DiscoveryStore::open();
    if let Some(db) = db.as_ref() {
        match discovery::load_or_select(db, LANGUAGE, &today_iso(), &store) {
            Ok(selections) => fill_discovery(&app, &selections),
            Err(err) => eprintln!("Erro ao montar a tela inicial: {err}"),
        }
    }

    // Pesquisa: consulta o banco, preenche os resultados e abre a tela.
    let app_weak = app.as_weak();
    let db_for_search = db.clone();
    app.global::<AppState>().on_search_requested(move |query| {
        let app = app_weak.upgrade().expect("janela descartada");
        let state = app.global::<AppState>();
        state.set_search_query(query.clone());

        let results: Vec<SearchResult> = match db_for_search.as_deref() {
            Some(db) => match db.search(&query, 50) {
                Ok(entries) => entries
                    .iter()
                    .map(|entry| SearchResult {
                        id: entry.id.clone().into(),
                        word: entry.word.clone().into(),
                        part_of_speech: entry
                            .parts_of_speech
                            .first()
                            .cloned()
                            .unwrap_or_default()
                            .into(),
                        preview: db
                            .first_definition(&entry.id)
                            .ok()
                            .flatten()
                            .unwrap_or_default()
                            .into(),
                    })
                    .collect(),
                Err(err) => {
                    eprintln!("Erro na pesquisa: {err}");
                    Vec::new()
                }
            },
            None => Vec::new(),
        };

        state.set_search_results(ModelRc::new(VecModel::from(results)));
        state.invoke_open_view(View::Search);
    });

    // Abertura de verbete: carrega o conteúdo completo e exibe.
    let app_weak = app.as_weak();
    let db_for_word = db.clone();
    app.global::<AppState>().on_open_word(move |word_id| {
        let app = app_weak.upgrade().expect("janela descartada");
        let state = app.global::<AppState>();
        state.set_current_word_id(word_id.clone());

        let loaded = match db_for_word.as_deref() {
            Some(db) => match db.entry_by_id(&word_id) {
                Ok(Some(entry)) => {
                    fill_word_data(&app, &entry);
                    true
                }
                Ok(None) => false,
                Err(err) => {
                    eprintln!("Erro ao abrir verbete: {err}");
                    false
                }
            },
            None => false,
        };

        if !loaded {
            let word = app.global::<WordData>();
            word.set_loaded(false);
        }
        state.invoke_open_view(View::Word);
    });

    // Renovação independente: palavras pouco conhecidas.
    let app_weak = app.as_weak();
    let db_for_little = db.clone();
    let store_for_little = store.clone();
    app.global::<DiscoveryData>().on_refresh_little_known(move || {
        let app = app_weak.upgrade().expect("janela descartada");
        if let Some(db) = db_for_little.as_ref() {
            match discovery::refresh_section(
                db,
                LANGUAGE,
                &today_iso(),
                &store_for_little,
                discovery::Section::LittleKnown,
            ) {
                Ok(entries) => app
                    .global::<DiscoveryData>()
                    .set_little_known(ModelRc::new(VecModel::from(items_model(&entries)))),
                Err(err) => eprintln!("Erro ao renovar palavras pouco conhecidas: {err}"),
            }
        }
    });

    // Renovação independente: palavras curiosas.
    let app_weak = app.as_weak();
    let db_for_curious = db.clone();
    let store_for_curious = store.clone();
    app.global::<DiscoveryData>().on_refresh_curious(move || {
        let app = app_weak.upgrade().expect("janela descartada");
        if let Some(db) = db_for_curious.as_ref() {
            match discovery::refresh_section(
                db,
                LANGUAGE,
                &today_iso(),
                &store_for_curious,
                discovery::Section::Curious,
            ) {
                Ok(entries) => app
                    .global::<DiscoveryData>()
                    .set_curious(ModelRc::new(VecModel::from(items_model(&entries)))),
                Err(err) => eprintln!("Erro ao renovar palavras curiosas: {err}"),
            }
        }
    });

    app.run().expect("Falha ao executar o loop de eventos do Slint");
}

/// Transfere o verbete do banco para o estado global da interface.
/// Converte verbetes em itens de descoberta (palavra + classe curta).
fn items_model(entries: &[Entry]) -> Vec<DiscoveryItem> {
    entries
        .iter()
        .map(|entry| DiscoveryItem {
            entry_id: entry.id.as_str().into(),
            word: entry.word.as_str().into(),
            detail: entry
                .parts_of_speech
                .first()
                .cloned()
                .unwrap_or_default()
                .into(),
        })
        .collect()
}

/// Transfere as seleções da tela inicial para o estado global da interface.
fn fill_discovery(app: &AppWindow, selections: &discovery::HomeSelections) {
    let data = app.global::<DiscoveryData>();
    data.set_ready(true);

    let mut wotd = WotdView::default();
    if let Some(entry) = &selections.word_of_day {
        wotd.loaded = true;
        wotd.entry_id = entry.id.as_str().into();
        wotd.word = entry.word.as_str().into();
        wotd.syllables = if entry.syllables.is_empty() {
            SharedString::default()
        } else {
            entry.syllables.join("·").into()
        };
        wotd.pronunciation = entry.pronunciation.clone().unwrap_or_default().into();
        wotd.part_of_speech = entry
            .parts_of_speech
            .first()
            .cloned()
            .unwrap_or_default()
            .into();
        wotd.definition = entry
            .senses
            .first()
            .map(|sense| sense.definition.as_str())
            .unwrap_or_default()
            .into();
        wotd.example = entry
            .senses
            .first()
            .and_then(|sense| sense.examples.first().cloned())
            .unwrap_or_default()
            .into();
        wotd.status = entry.editorial_status.as_str().into();
    }
    data.set_wotd(wotd);

    data.set_little_known(ModelRc::new(VecModel::from(items_model(
        &selections.little_known,
    ))));
    data.set_curious(ModelRc::new(VecModel::from(items_model(&selections.curious))));

    let mut expression = ExpressionView::default();
    if let Some(expr) = &selections.expression {
        expression.loaded = true;
        expression.expression = expr.expression.as_str().into();
        expression.meaning = expr.meaning.as_str().into();
        expression.example = expr.examples.first().cloned().unwrap_or_default().into();
        expression.region = expr.region.clone().unwrap_or_default().into();
        expression.context = expr.context.clone().unwrap_or_default().into();
        expression.status = expr.editorial_status.as_str().into();
    }
    data.set_expression(expression);
}

fn fill_word_data(app: &AppWindow, entry: &Entry) {
    let word = app.global::<WordData>();
    word.set_loaded(true);
    word.set_word(entry.word.as_str().into());
    word.set_syllables(if entry.syllables.is_empty() {
        SharedString::default()
    } else {
        entry.syllables.join("·").into()
    });
    word.set_pronunciation(entry.pronunciation.clone().unwrap_or_default().into());
    word.set_parts_of_speech(ModelRc::new(VecModel::from(
        entry
            .parts_of_speech
            .iter()
            .map(|pos| SharedString::from(pos.as_str()))
            .collect::<Vec<_>>(),
    )));
    word.set_etymology(entry.etymology.clone().unwrap_or_default().into());
    word.set_notes(entry.notes.clone().unwrap_or_default().into());
    word.set_status(entry.editorial_status.clone().into());
    word.set_senses(ModelRc::new(VecModel::from(
        entry
            .senses
            .iter()
            .map(|sense| SenseView {
                definition: sense.definition.as_str().into(),
                examples: sense.examples.join("\n").into(),
                synonyms: sense.synonyms.join(", ").into(),
                antonyms: sense.antonyms.join(", ").into(),
                register: sense.register.clone().unwrap_or_default().into(),
                region: sense.region.clone().unwrap_or_default().into(),
            })
            .collect::<Vec<_>>(),
    )));
}

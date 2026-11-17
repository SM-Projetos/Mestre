//! Mestre — Dicionário multilíngue offline.
//!
//! Fase 4 — Descobrir palavras: além da pesquisa e dos verbetes
//! (Fase 3), a tela inicial exibe a palavra do dia, palavras pouco
//! conhecidas e curiosas e a expressão popular, com seleções
//! determinísticas por dia e persistidas no diretório do usuário.

slint::include_modules!();

use app::database::{Entry, LanguageDb};
use app::discovery::{self, DiscoveryStore};
use app::user::{favorites, history, preferences, UserDb};
use app::core::paths;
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

    // Banco pessoal do usuário: favoritos, histórico e preferências.
    let user_db: Option<Rc<UserDb>> = match UserDb::open(&paths::user_db_path()) {
        Ok(user) => Some(Rc::new(user)),
        Err(err) => {
            eprintln!("Aviso: falha ao abrir o banco pessoal do usuário: {err}");
            None
        }
    };

    // Preferência de tema persistida, aplicada antes da interface.
    if let Some(user) = user_db.as_ref() {
        match preferences::get(user, "theme") {
            Ok(Some(theme)) => app.global::<Colors>().set_dark_mode(theme == "dark"),
            Ok(None) => {}
            Err(err) => eprintln!("Aviso: não foi possível ler preferências: {err}"),
        }
        refresh_favorites(&app, user);
        refresh_history(&app, user);
    }

    // Pesquisa: consulta o banco, preenche os resultados e abre a tela.
    let app_weak = app.as_weak();
    let db_for_search = db.clone();
    let user_for_search = user_db.clone();
    app.global::<AppState>().on_search_requested(move |query| {
        let app = app_weak.upgrade().expect("janela descartada");
        let state = app.global::<AppState>();
        state.set_search_query(query.clone());

        // Registro no histórico de pesquisas.
        let trimmed = query.trim();
        if !trimmed.is_empty() {
            if let Some(user) = user_for_search.as_ref() {
                if let Err(err) = history::record(user, trimmed, LANGUAGE, None) {
                    eprintln!("Aviso: não foi possível registrar a consulta: {err}");
                }
                refresh_history(&app, user);
            }
        }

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

    // Abertura de verbete: carrega o conteúdo completo, registra no
    // histórico e atualiza o estado de favorito.
    let app_weak = app.as_weak();
    let db_for_word = db.clone();
    let user_for_word = user_db.clone();
    app.global::<AppState>().on_open_word(move |word_id| {
        // Itens do histórico sem verbete associado não são clicáveis.
        if word_id.is_empty() {
            return;
        }
        let app = app_weak.upgrade().expect("janela descartada");
        let state = app.global::<AppState>();
        state.set_current_word_id(word_id.clone());

        let loaded = match db_for_word.as_deref() {
            Some(db) => match db.entry_by_id(&word_id) {
                Ok(Some(entry)) => {
                    fill_word_data(&app, &entry);
                    if let Some(user) = user_for_word.as_ref() {
                        if let Err(err) = history::record(user, &entry.word, LANGUAGE, Some(&entry.id)) {
                            eprintln!("Aviso: não foi possível registrar no histórico: {err}");
                        }
                        refresh_history(&app, user);
                    }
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

        // Estado de favorito do verbete aberto.
        let favorite = match (user_for_word.as_ref(), loaded) {
            (Some(user), true) => favorites::is_favorite(user, &word_id, LANGUAGE).unwrap_or(false),
            _ => false,
        };
        app.global::<UserData>().set_current_favorite(favorite);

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

    // Favoritar ou remover o verbete aberto no momento.
    let app_weak = app.as_weak();
    let db_for_fav = db.clone();
    let user_for_fav = user_db.clone();
    app.global::<UserData>().on_toggle_favorite(move || {
        let app = app_weak.upgrade().expect("janela descartada");
        let (Some(user), Some(db)) = (user_for_fav.as_ref(), db_for_fav.as_deref()) else {
            return;
        };
        let state = app.global::<AppState>();
        let word_id = state.get_current_word_id();
        if word_id.is_empty() {
            return;
        }

        let already = favorites::is_favorite(user, &word_id, LANGUAGE).unwrap_or(false);
        let result = if already {
            favorites::remove(user, &word_id, LANGUAGE).map(|_| ())
        } else {
            // Palavra e classe vêm do acervo; sem banco, usa o que a
            // interface já exibe.
            let (word, pos) = match db.entry_by_id(&word_id) {
                Ok(Some(entry)) => (
                    entry.word.clone(),
                    entry.parts_of_speech.first().cloned(),
                ),
                _ => {
                    let data = app.global::<WordData>();
                    (data.get_word().to_string(), None)
                }
            };
            favorites::add(user, &word_id, LANGUAGE, &word, pos.as_deref())
        };

        match result {
            Ok(()) => {
                refresh_favorites(&app, user);
                app.global::<UserData>().set_current_favorite(!already);
            }
            Err(err) => eprintln!("Erro ao atualizar favoritos: {err}"),
        }
    });

    // Remoção de um favorito pela tela de favoritos.
    let app_weak = app.as_weak();
    let user_for_remove = user_db.clone();
    app.global::<UserData>().on_remove_favorite(move |entry_id| {
        let app = app_weak.upgrade().expect("janela descartada");
        if let Some(user) = user_for_remove.as_ref() {
            match favorites::remove(user, &entry_id, LANGUAGE) {
                Ok(_) => {
                    refresh_favorites(&app, user);
                    if entry_id == app.global::<AppState>().get_current_word_id() {
                        app.global::<UserData>().set_current_favorite(false);
                    }
                }
                Err(err) => eprintln!("Erro ao remover favorito: {err}"),
            }
        }
    });

    // Limpeza total do histórico.
    let app_weak = app.as_weak();
    let user_for_clear = user_db.clone();
    app.global::<UserData>().on_clear_history(move || {
        let app = app_weak.upgrade().expect("janela descartada");
        if let Some(user) = user_for_clear.as_ref() {
            match history::clear(user) {
                Ok(_) => refresh_history(&app, user),
                Err(err) => eprintln!("Erro ao limpar o histórico: {err}"),
            }
        }
    });

    // Persistência da preferência de tema.
    let user_for_theme = user_db.clone();
    app.global::<UserData>().on_theme_changed(move |dark| {
        if let Some(user) = user_for_theme.as_ref() {
            let theme = if dark { "dark" } else { "light" };
            if let Err(err) = preferences::set(user, "theme", theme) {
                eprintln!("Aviso: não foi possível salvar o tema: {err}");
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

/// Converte as consultas pessoais em itens do histórico exibíveis,
/// com data e horário no fuso local.
fn refresh_history(app: &AppWindow, db: &UserDb) {
    let items: Vec<HistoryItem> = match history::list(db, 100) {
        Ok(records) => records
            .iter()
            .map(|record| HistoryItem {
                entry_id: record.entry_id.clone().unwrap_or_default().into(),
                word: record.word.as_str().into(),
                language: record.language.as_str().into(),
                when: format_local_time(&record.occurred_at).into(),
            })
            .collect(),
        Err(err) => {
            eprintln!("Erro ao carregar o histórico: {err}");
            Vec::new()
        }
    };
    app.global::<UserData>().set_history(ModelRc::new(VecModel::from(items)));
}

/// Carrega os favoritos do banco pessoal para a interface.
fn refresh_favorites(app: &AppWindow, db: &UserDb) {
    let items: Vec<FavoriteItem> = match favorites::list(db, 100) {
        Ok(list) => list
            .iter()
            .map(|fav| FavoriteItem {
                entry_id: fav.entry_id.as_str().into(),
                word: fav.word.as_str().into(),
                detail: fav.part_of_speech.clone().unwrap_or_default().into(),
                language: fav.language.as_str().into(),
            })
            .collect(),
        Err(err) => {
            eprintln!("Erro ao carregar favoritos: {err}");
            Vec::new()
        }
    };
    app.global::<UserData>().set_favorites(ModelRc::new(VecModel::from(items)));
}

/// Converte um instante ISO 8601 UTC para "AAAA-MM-DD HH:MM" local.
fn format_local_time(iso: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(iso)
        .map(|dt| {
            dt.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_else(|_| iso.to_string())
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

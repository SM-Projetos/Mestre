//! Mestre — Dicionário multilíngue offline.
//!
//! Fase 6 — Multilíngue: o idioma principal é selecionável na barra
//! superior (ou na tela de idiomas), persistido nas preferências e
//! trocado em tempo de execução. Cada idioma é um banco SQLite
//! independente, com manifesto gerado na construção.
//!
//! Fases anteriores: pesquisa e verbetes (Fase 3), descoberta de
//! palavras (Fase 4) e dados pessoais (Fase 5).

slint::include_modules!();

mod glass;

use app::core::paths;
use app::database::{Entry, LanguageDb};
use app::discovery::{self, DiscoveryStore};
use app::languages;
use app::user::{favorites, history, preferences, UserDb};
use slint::{ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

/// Normaliza o preset de tamanho de fonte lido das preferências
/// (valores desconhecidos viram "medio").
fn normalize_font_preset(preset: &str) -> &'static str {
    match preset {
        "pequeno" => "pequeno",
        "grande" => "grande",
        "muito-grande" => "muito-grande",
        _ => "medio",
    }
}

/// Fator de escala tipográfica de cada preset (1.0 = Médio).
fn font_scale(preset: &str) -> f32 {
    match preset {
        "pequeno" => 0.85,
        "grande" => 1.15,
        "muito-grande" => 1.35,
        _ => 1.0,
    }
}

/// Aplica a família de cores pelo nome persistido
/// ("escura" | "clara" | "vinho" | "verde-escura" | "rosa-clara").
/// Nomes desconhecidos caem na Escura.
fn apply_family(app: &AppWindow, name: &str) {
    let familia = match name {
        "clara" => Familia::Clara,
        "vinho" => Familia::Vinho,
        "verde-escura" => Familia::VerdeEscura,
        "rosa-clara" => Familia::RosaClara,
        _ => Familia::Escura,
    };
    app.global::<Theme>().set_familia(familia);
}

/// Data local de hoje, no formato ISO — semente das seleções diárias.
fn today_iso() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Trunca um texto para exibição em cartões: corta em até `max` caracteres
/// respeitando um limite de palavra e acrescenta reticências.
fn short_preview(text: &str, max: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max {
        return trimmed.to_string();
    }
    let cut: String = trimmed.chars().take(max).collect();
    let cut = match cut.rfind(' ') {
        Some(idx) if idx > max / 2 => cut[..idx].trim_end().to_string(),
        _ => cut,
    };
    format!("{cut}…")
}

/// Registro central de idiomas, em locais conhecidos.
fn load_registry() -> Vec<languages::LanguageInfo> {
    for candidate in ["metadata/languages.json", "../metadata/languages.json"] {
        if let Ok(infos) = languages::load_registry(Path::new(candidate)) {
            return infos;
        }
    }
    eprintln!("Aviso: registro central de idiomas não encontrado (metadata/languages.json).");
    Vec::new()
}

/// Nome de exibição de um idioma a partir do registro central.
fn display_name(registry: &[languages::LanguageInfo], id: &str) -> String {
    registry
        .iter()
        .find(|info| info.id == id)
        .map(|info| info.name.clone())
        .unwrap_or_else(|| id.to_string())
}

/// Carrega as contagens de um pacote instalado (verbetes, expressões).
fn package_counts(language_id: &str) -> (i64, i64) {
    languages::locate_database(language_id)
        .and_then(|path| LanguageDb::open(&path).ok())
        .and_then(|db| {
            let meta = db.package_meta().ok()?;
            Some((meta.entry_count, db.count_expressions().unwrap_or(0)))
        })
        .unwrap_or((0, 0))
}

fn main() {
    // Vidro: decide o meio (Wayland nativo com ext-background-effect-v1,
    // ou X11/XWayland com a propriedade KWin) ANTES de criar a janela —
    // sem suporte Wayland, as variáveis de Wayland são removidas e o
    // winit nasce X11/XWayland.
    glass::decidir_meio_vidro();
    let app = AppWindow::new().expect("Falha ao criar a janela principal");
    // O platform só é inicializado na criação da janela; o app_id (app_id
    // wl/xid + WM_CLASS) vai logo depois dela.
    if let Err(err) = slint::set_xdg_app_id("io.github.sm-projetos.mestre") {
        eprintln!("Aviso: não consegui definir o app_id: {err}");
    }

    // Banco pessoal do usuário: favoritos, histórico e preferências.
    let user_db: Option<Rc<UserDb>> = match UserDb::open(&paths::user_db_path()) {
        Ok(user) => Some(Rc::new(user)),
        Err(err) => {
            eprintln!("Aviso: falha ao abrir o banco pessoal do usuário: {err}");
            None
        }
    };

    // Família de cores persistida, aplicada antes da interface.
    // Fallback: migra o "theme" legado (dark/light) para Escura/Clara.
    if let Some(user) = user_db.as_ref() {
        match preferences::get(user, "familia") {
            Ok(Some(name)) => apply_family(&app, &name),
            Ok(None) => match preferences::get(user, "theme") {
                Ok(Some(theme)) => apply_family(&app, if theme == "dark" { "escura" } else { "clara" }),
                Ok(None) => {}
                Err(err) => eprintln!("Aviso: não foi possível ler o tema: {err}"),
            },
            Err(err) => eprintln!("Aviso: não foi possível ler a família de cores: {err}"),
        }
    }

    // Efeito de vidro persistido (padrão: desligado).
    if let Some(user) = user_db.as_ref() {
        match preferences::get(user, "glass") {
            Ok(Some(value)) => app.global::<Theme>().set_glass(value == "true"),
            Ok(None) => {}
            Err(err) => eprintln!("Aviso: não foi possível ler o vidro: {err}"),
        }
    }
    // Captura a janela (id X11 / wl_surface) e, com o vidro ligado,
    // aplica o blur pelo meio detectado; mesmo desligado, o id é
    // capturado para as alternâncias futuras nas Configurações.
    glass::ativar_vidro(&app);
    if app.global::<Theme>().get_glass() {
        glass::blur_forca_aplicar(); // 30% de blur: força 5 de 1..15
    }
    glass::iniciar_verificador_blur();

    // Preferência de tamanho da fonte persistida, aplicada antes da interface.
    if let Some(user) = user_db.as_ref() {
        match preferences::get(user, "font_size") {
            Ok(Some(preset)) => {
                let preset = normalize_font_preset(&preset);
                app.global::<Typography>().set_scale(font_scale(preset));
                app.global::<UserData>().set_font_size(preset.into());
            }
            Ok(None) => {}
            Err(err) => eprintln!("Aviso: não foi possível ler o tamanho da fonte: {err}"),
        }
    }

    // Idiomas: registro central + bancos instalados + idioma principal.
    let registry = load_registry();
    let installed = languages::installed_language_ids(&languages::dictionaries_roots());

    let saved_language = user_db
        .as_ref()
        .and_then(|user| preferences::get(user, "main_language").ok())
        .flatten();
    let main_language = saved_language
        .filter(|id| installed.iter().any(|known| known == id))
        .or_else(|| {
            installed
                .iter()
                .find(|known| known.as_str() == "pt-BR")
                .cloned()
        })
        .or_else(|| installed.first().cloned())
        .unwrap_or_else(|| "pt-BR".to_string());

    let current_language = Rc::new(RefCell::new(main_language.clone()));
    let db_cell: Rc<RefCell<Option<LanguageDb>>> = Rc::new(RefCell::new(
        languages::locate_database(&main_language).and_then(|path| match LanguageDb::open(&path) {
            Ok(db) => {
                if let Err(err) = db.check_schema() {
                    eprintln!("Aviso: {err}");
                }
                Some(db)
            }
            Err(err) => {
                eprintln!("Aviso: falha ao abrir o banco {:?}: {err}", path);
                None
            }
        }),
    ));

    if db_cell.borrow().is_none() {
        eprintln!(
            "Aviso: nenhum banco de idioma encontrado. Construa com `python3 -m tools.build_database pt-BR` na raiz do repositório."
        );
    }

    // Estado compartilhado das telas de idiomas e do seletor da barra superior.
    refresh_packages(&app, &registry, &installed, &main_language);

    // Tela inicial: carrega (ou renova) as seleções do dia e persiste.
    let store = DiscoveryStore::open();
    if let Some(db) = db_cell.borrow().as_ref() {
        match discovery::load_or_select(db, &main_language, &today_iso(), &store) {
            Ok(selections) => fill_discovery(&app, &selections),
            Err(err) => eprintln!("Erro ao montar a tela inicial: {err}"),
        }
    }

    // Dicionário: carrega a letra selecionada (A por padrão).
    {
        let letter = app.global::<DictionaryData>().get_selected_letter().to_string();
        refresh_dictionary(&app, db_cell.borrow().as_ref(), &letter);
    }

    // Dados pessoais na interface.
    if let Some(user) = user_db.as_ref() {
        refresh_favorites(&app, user);
        refresh_history(&app, user);
    }

    // Pesquisa: consulta o banco, preenche os resultados e abre a tela.
    let app_weak = app.as_weak();
    let db_for_search = Rc::clone(&db_cell);
    let user_for_search = user_db.clone();
    let language_for_search = Rc::clone(&current_language);
    app.global::<AppState>().on_search_requested(move |query| {
        let app = app_weak.upgrade().expect("janela descartada");
        let state = app.global::<AppState>();
        state.set_search_query(query.clone());

        // Registro no histórico de pesquisas.
        let language = language_for_search.borrow().clone();
        let trimmed = query.trim().to_string();
        if !trimmed.is_empty() {
            if let Some(user) = user_for_search.as_ref() {
                if let Err(err) = history::record(user, &trimmed, &language, None) {
                    eprintln!("Aviso: não foi possível registrar a consulta: {err}");
                }
                refresh_history(&app, user);
            }
        }

        let guard = db_for_search.borrow();
        let results: Vec<SearchResult> = match guard.as_ref() {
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
    let db_for_word = Rc::clone(&db_cell);
    let user_for_word = user_db.clone();
    let language_for_word = Rc::clone(&current_language);
    app.global::<AppState>().on_open_word(move |word_id| {
        let app = app_weak.upgrade().expect("janela descartada");
        let db_guard = db_for_word.borrow();
        let db = db_guard.as_ref();
        let language = language_for_word.borrow().clone();
        // Guarda a tela de origem para o botão "Voltar" do verbete.
        let state = app.global::<AppState>();
        let previous = state.get_current_view();
        if previous != View::Word {
            state.set_return_view(previous);
        }
        open_word(
            &app,
            db,
            user_for_word.as_deref(),
            &language,
            &word_id,
        );
    });

    // Abertura do verbete relacionado em outro idioma (Fase 6):
    // troca a linguagem principal para a do verbete-alvo antes de abri-lo.
    let app_weak = app.as_weak();
    let db_for_parallel = Rc::clone(&db_cell);
    let user_for_parallel = user_db.clone();
    let store_for_parallel = store.clone();
    let language_for_parallel = Rc::clone(&current_language);
    app.global::<WordData>().on_open_parallel(move |target_lang, target_id| {
        let app = app_weak.upgrade().expect("janela descartada");
        let target = target_lang.to_string();
        if target.is_empty() || target_id.is_empty() {
            return;
        }
        apply_main_language(
            &app,
            &db_for_parallel,
            &language_for_parallel,
            user_for_parallel.as_deref(),
            &store_for_parallel,
            &target,
        );
        let db_guard = db_for_parallel.borrow();
        let db = db_guard.as_ref();
        let language = language_for_parallel.borrow().clone();
        open_word(
            &app,
            db,
            user_for_parallel.as_deref(),
            &language,
            &target_id,
        );
    });

    // Dicionário: cada letra solicitada lista os verbetes do acervo.
    let app_weak = app.as_weak();
    let db_for_dictionary = Rc::clone(&db_cell);
    app.global::<DictionaryData>().on_letter_selected(move |letter| {
        let app = app_weak.upgrade().expect("janela descartada");
        let letter = letter.to_string();
        app.global::<DictionaryData>().set_selected_letter(letter.as_str().into());
        let guard = db_for_dictionary.borrow();
        refresh_dictionary(&app, guard.as_ref(), &letter);
    });

    // Renovação independente: palavras pouco conhecidas.
    let app_weak = app.as_weak();
    let db_for_little = Rc::clone(&db_cell);
    let store_for_little = store.clone();
    let language_for_little = Rc::clone(&current_language);
    app.global::<DiscoveryData>().on_refresh_little_known(move || {
        let app = app_weak.upgrade().expect("janela descartada");
        let language = language_for_little.borrow().clone();
        if let Some(db) = db_for_little.borrow().as_ref() {
            match discovery::refresh_section(
                db,
                &language,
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
    let db_for_curious = Rc::clone(&db_cell);
    let store_for_curious = store.clone();
    let language_for_curious = Rc::clone(&current_language);
    app.global::<DiscoveryData>().on_refresh_curious(move || {
        let app = app_weak.upgrade().expect("janela descartada");
        let language = language_for_curious.borrow().clone();
        if let Some(db) = db_for_curious.borrow().as_ref() {
            match discovery::refresh_section(
                db,
                &language,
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
    let db_for_fav = Rc::clone(&db_cell);
    let user_for_fav = user_db.clone();
    let language_for_fav = Rc::clone(&current_language);
    app.global::<UserData>().on_toggle_favorite(move || {
        let app = app_weak.upgrade().expect("janela descartada");
        let Some(user) = user_for_fav.as_ref() else {
            return;
        };
        let db_guard = db_for_fav.borrow();
        let Some(db) = db_guard.as_ref() else {
            return;
        };
        let state = app.global::<AppState>();
        let word_id = state.get_current_word_id();
        if word_id.is_empty() {
            return;
        }
        let language = language_for_fav.borrow().clone();

        let already = favorites::is_favorite(user, &word_id, &language).unwrap_or(false);
        let result = if already {
            favorites::remove(user, &word_id, &language).map(|_| ())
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
            favorites::add(user, &word_id, &language, &word, pos.as_deref())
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
    let language_for_remove = Rc::clone(&current_language);
    app.global::<UserData>().on_remove_favorite(move |entry_id| {
        let app = app_weak.upgrade().expect("janela descartada");
        if let Some(user) = user_for_remove.as_ref() {
            let language = language_for_remove.borrow().clone();
            match favorites::remove(user, &entry_id, &language) {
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

    // Persistência da família de cores (sincroniza o "theme" legado:
    // dark para famílias escuras, light para as claras) e do vidro.
    let user_for_family = user_db.clone();
    app.global::<Theme>().on_family_changed(move |name| {
        if let Some(user) = user_for_family.as_ref() {
            if let Err(err) = preferences::set(user, "familia", &name) {
                eprintln!("Aviso: não foi possível salvar a família de cores: {err}");
            }
            let legacy = if matches!(name.as_str(), "escura" | "vinho" | "verde-escura") { "dark" } else { "light" };
            if let Err(err) = preferences::set(user, "theme", legacy) {
                eprintln!("Aviso: não foi possível salvar o tema: {err}");
            }
        }
    });
    let user_for_glass = user_db.clone();
    app.global::<Theme>().on_glass_changed(move |on| {
        glass::vidro_alterada(on);
        if let Some(user) = user_for_glass.as_ref() {
            let value = if on { "true" } else { "false" };
            if let Err(err) = preferences::set(user, "glass", value) {
                eprintln!("Aviso: não foi possível salvar o vidro: {err}");
            }
        }
    });

    // Persistência da preferência de tamanho da fonte.
    // A escala é aplicada imediatamente pelo Slint; aqui normalizamos,
    // garantimos a escala e gravamos no banco pessoal.
    let user_for_font = user_db.clone();
    let app_weak_for_font = app.as_weak();
    app.global::<UserData>().on_font_size_changed(move |preset| {
        let preset = normalize_font_preset(&preset);
        if let Some(app) = app_weak_for_font.upgrade() {
            app.global::<Typography>().set_scale(font_scale(preset));
        }
        if let Some(user) = user_for_font.as_ref() {
            if let Err(err) = preferences::set(user, "font_size", preset) {
                eprintln!("Aviso: não foi possível salvar o tamanho da fonte: {err}");
            }
        }
    });

    // Troca do idioma principal (barra superior ou tela de idiomas).
    let app_weak = app.as_weak();
    let db_for_lang = Rc::clone(&db_cell);
    let user_for_lang = user_db.clone();
    let store_for_lang = store.clone();
    let language_for_lang = Rc::clone(&current_language);
    app.global::<LanguagesData>().on_select_main(move |lang_id| {
        let app = app_weak.upgrade().expect("janela descartada");
        apply_main_language(
            &app,
            &db_for_lang,
            &language_for_lang,
            user_for_lang.as_deref(),
            &store_for_lang,
            &lang_id.to_string(),
        );
    });

    // Troca pela escolha no seletor da barra superior (rótulo do idioma).
    let app_weak = app.as_weak();
    let db_for_label = Rc::clone(&db_cell);
    let user_for_label = user_db.clone();
    let store_for_label = store.clone();
    let language_for_label = Rc::clone(&current_language);
    app.global::<LanguagesData>().on_select_main_label(move |label| {
        let app = app_weak.upgrade().expect("janela descartada");
        // O rótulo pode ser o nome de exibição ou o próprio id.
        let registry = load_registry();
        let language = registry
            .iter()
            .find(|info| info.name == label.as_str() || info.id == label.as_str())
            .map(|info| info.id.clone())
            .unwrap_or_else(|| label.to_string());
        apply_main_language(
            &app,
            &db_for_label,
            &language_for_label,
            user_for_label.as_deref(),
            &store_for_label,
            &language,
        );
    });

    app.run().expect("Falha ao executar o loop de eventos do Slint");
}

/// Aplica uma troca de idioma principal: persiste a preferência,
/// troca o banco, renova a descoberta e a tela de idiomas e volta ao início.
fn apply_main_language(
    app: &AppWindow,
    db_cell: &Rc<RefCell<Option<LanguageDb>>>,
    current_language: &Rc<RefCell<String>>,
    user: Option<&UserDb>,
    store: &DiscoveryStore,
    language: &str,
) {
    if language == *current_language.borrow() {
        return;
    }

    // Persiste a preferência antes de trocar o conteúdo.
    if let Some(user) = user {
        if let Err(err) = preferences::set(user, "main_language", language) {
            eprintln!("Aviso: não foi possível salvar o idioma principal: {err}");
        }
    }

    // Abre o banco do novo idioma (ou nenhum, se indisponível).
    *db_cell.borrow_mut() =
        languages::locate_database(language).and_then(|path| match LanguageDb::open(&path) {
            Ok(db) => {
                if let Err(err) = db.check_schema() {
                    eprintln!("Aviso: {err}");
                }
                Some(db)
            }
            Err(err) => {
                eprintln!("Aviso: falha ao abrir o banco do idioma {language}: {err}");
                None
            }
        });
    *current_language.borrow_mut() = language.to_string();

    // Limpa estados dependentes do idioma anterior.
    let state = app.global::<AppState>();
    state.set_search_query(SharedString::default());
    state.set_search_results(ModelRc::new(VecModel::from(Vec::<SearchResult>::new())));
    let word = app.global::<WordData>();
    word.set_loaded(false);
    word.set_cross_language(ModelRc::new(VecModel::from(Vec::<CrossLanguageView>::new())));
    app.global::<UserData>().set_current_favorite(false);

    // Descoberta do novo idioma.
    if let Some(db) = db_cell.borrow().as_ref() {
        match discovery::load_or_select(db, language, &today_iso(), store) {
            Ok(selections) => fill_discovery(app, &selections),
            Err(err) => eprintln!("Erro ao montar a tela inicial: {err}"),
        }
    } else {
        app.global::<DiscoveryData>().set_ready(false);
    }

    // Dicionário: recarrega a letra selecionada no novo idioma.
    let letter = app.global::<DictionaryData>().get_selected_letter().to_string();
    refresh_dictionary(app, db_cell.borrow().as_ref(), &letter);

    // Atualiza a tela de idiomas e volta ao início.
    let registry = load_registry();
    let installed = languages::installed_language_ids(&languages::dictionaries_roots());
    refresh_packages(app, &registry, &installed, language);
    state.invoke_open_view(View::Home);
}

/// Abre um verbete em qualquer idioma (db fornecido) e preenche a tela.
fn open_word(
    app: &AppWindow,
    db: Option<&LanguageDb>,
    user: Option<&UserDb>,
    language: &str,
    word_id: &str,
) {
    if word_id.is_empty() {
        return;
    }
    let state = app.global::<AppState>();
    state.set_current_word_id(word_id.into());

    let loaded = match db {
        Some(db) => match db.entry_by_id(word_id) {
            Ok(Some(entry)) => {
                let cross = cross_language_links(db, word_id, &load_registry());
                fill_word_data(app, &entry, cross);
                if let Some(user) = user {
                    if let Err(err) = history::record(user, &entry.word, language, Some(&entry.id))
                    {
                        eprintln!("Aviso: não foi possível registrar no histórico: {err}");
                    }
                    refresh_history(app, user);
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
    let favorite = match (user, loaded) {
        (Some(user), true) => {
            favorites::is_favorite(user, word_id, language).unwrap_or(false)
        }
        _ => false,
    };
    app.global::<UserData>().set_current_favorite(favorite);

    if !loaded {
        let word = app.global::<WordData>();
        word.set_loaded(false);
        word.set_cross_language(ModelRc::new(VecModel::from(Vec::<CrossLanguageView>::new())));
    }
    state.invoke_open_view(View::Word);
}

/// Monta a lista de relações cruzadas de um verbete, escolhendo apenas
/// idiomas com banco instalado.
fn cross_language_links(
    db: &LanguageDb,
    entry_id: &str,
    registry: &[languages::LanguageInfo],
) -> Vec<CrossLanguageView> {
    let links = match db.sense_links_for_entry(entry_id) {
        Ok(links) => links,
        Err(err) => {
            eprintln!("Aviso: falha ao ler relações cruzadas: {err}");
            Vec::new()
        }
    };

    links
        .into_iter()
        .filter_map(|link| {
            let target_entry_id = link.target_entry_id?;
            let path = languages::locate_database(&link.target_language)?;
            let target = LanguageDb::open(&path).ok()?;
            let entry = target.entry_by_id(&target_entry_id).ok().flatten()?;
            let definition = entry
                .senses
                .first()
                .map(|sense| sense.definition.clone())
                .unwrap_or_default();
            Some(CrossLanguageView {
                language: link.target_language.as_str().into(),
                label: display_name(registry, &link.target_language).into(),
                word: entry.word.as_str().into(),
                definition: definition.as_str().into(),
                entry_id: entry.id.as_str().into(),
                link_type: link.link_type.as_str().into(),
            })
        })
        .collect()
}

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

/// Preenche a tela de idiomas e o seletor da barra superior.
fn refresh_packages(
    app: &AppWindow,
    registry: &[languages::LanguageInfo],
    installed: &[String],
    current: &str,
) {
    let data = app.global::<LanguagesData>();

    let mut packages = Vec::new();
    for info in registry {
        let is_installed = installed.iter().any(|id| id == &info.id);
        let (entries, expressions) = if is_installed {
            package_counts(&info.id)
        } else {
            (0, 0)
        };
        packages.push(PackageInfo {
            id: info.id.as_str().into(),
            name: info.name.as_str().into(),
            variant: info.variant.as_str().into(),
            installed: is_installed,
            entry_count: entries as i32,
            expression_count: expressions as i32,
            current: info.id == current,
        });
    }
    data.set_packages(ModelRc::new(VecModel::from(packages)));

    // Seletor da barra superior: rótulos na ordem dos ids instalados.
    let ids: Vec<SharedString> = installed.iter().map(|id| id.as_str().into()).collect();
    let labels: Vec<SharedString> = installed
        .iter()
        .map(|id| display_name(registry, id).as_str().into())
        .collect();
    data.set_installed_ids(ModelRc::new(VecModel::from(ids)));
    data.set_installed_labels(ModelRc::new(VecModel::from(labels)));
    let index = installed
        .iter()
        .position(|id| id == current)
        .unwrap_or(0) as i32;
    data.set_current_index(index);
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

/// Preenche a tela do dicionário com os verbetes da letra informada
/// (lista leve: sem acepções, apenas palavra, sílabas, pronúncia,
/// classe gramatical e a primeira definição como prévia).
fn refresh_dictionary(app: &AppWindow, db: Option<&LanguageDb>, letter: &str) {
    let data = app.global::<DictionaryData>();
    let Some(initial) = letter.chars().next() else {
        return;
    };
    let entries: Vec<DictionaryEntry> = match db {
        Some(db) => match db.words_by_letter(initial.to_ascii_lowercase(), 500) {
            Ok(found) => found
                .iter()
                .map(|entry| DictionaryEntry {
                    id: entry.id.as_str().into(),
                    word: entry.word.as_str().into(),
                    syllables: entry.syllables.join("·").into(),
                    pronunciation: entry
                        .pronunciation
                        .clone()
                        .unwrap_or_default()
                        .into(),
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
                        .map(|definition| short_preview(&definition, 170))
                        .unwrap_or_default()
                        .into(),
                })
                .collect(),
            Err(err) => {
                eprintln!("Erro ao listar verbetes da letra {letter}: {err}");
                Vec::new()
            }
        },
        None => Vec::new(),
    };
    data.set_entries(ModelRc::new(VecModel::from(entries)));
    data.set_ready(db.is_some());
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

/// Transfere o verbete do banco para o estado global da interface.
fn fill_word_data(app: &AppWindow, entry: &Entry, cross_language: Vec<CrossLanguageView>) {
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
    word.set_cross_language(ModelRc::new(VecModel::from(cross_language)));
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

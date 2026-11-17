//! Efeito de vidro do Mestre — transparência real com blur de fundo.
//!
//! Portado da branch `Transparencia` do Gamefic (SM-Projetos/Gamefic),
//! GPL-3.0 — os dois projetos usam GPL-3.0-or-later.
//!
//! A transparência em si (janela rgba) funciona em qualquer desktop
//! composto; o borrado é que depende do ambiente:
//!   • Wayland nativo — protocolo padrão `ext-background-effect-v1`
//!     (GNOME 51+/Mutter, KWin 6.7+, COSMIC, Muffin 6.7.4+);
//!   • X11/XWayland — propriedade `_KDE_NET_WM_BLUR_BEHIND_REGION`
//!     (CARDINAL vazio = janela inteira), suportada pelo KWin/dde-kwin.
//!
//! Na conexão Wayland emprestada do winit nós só ENVIAMOS requests — nunca
//! lemos eventos nem fazemos roundtrip (quem lê o socket é o event loop do
//! Slint). Toda falha é registrada com `eprintln!` e o app segue
//! funcionando sem blur (nunca `panic!`/`unwrap` nos handlers).

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, AtomicUsize, Ordering};
use std::sync::Mutex;

use wayland_client::backend::ObjectId;
use wayland_client::protocol::{wl_compositor::WlCompositor, wl_region::WlRegion, wl_registry, wl_surface::WlSurface};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::ext::background_effect::v1::client::ext_background_effect_manager_v1::ExtBackgroundEffectManagerV1;
use wayland_protocols::ext::background_effect::v1::client::ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1;

use crate::AppWindow;
use slint::ComponentHandle;

/// id X11 da janela; preenchido pelo raw-window-handle na abertura e, se
/// por lá falhar, pela busca por pid/título no verificador em segundo plano.
static JANELA_X11: Mutex<Option<u32>> = Mutex::new(None);

/// Estado desejado do blur. O verificador em segundo plano respeita este
/// estado para não religar o blur sozinho.
static BLUR_DESEJADO: AtomicBool = AtomicBool::new(false);

/// Título da janela (usado para localizá-la no X11 como fallback).
const TITULO_JANELA: &str = "Mestre — Dicionário Multilíngue";

// ---- meio de aplicação do vidro (decidido na partida) ----

const MEIO_INDEFINIDO: u8 = 0;
const MEIO_WAYLAND: u8 = 1;
const MEIO_X11: u8 = 2;
static MEIO_VIDRO: AtomicU8 = AtomicU8::new(MEIO_INDEFINIDO);

fn meio_vidro() -> u8 {
    MEIO_VIDRO.load(Ordering::SeqCst)
}

/// Globals capturados na conexão Wayland temporária da partida. Os nomes de
/// globals são atribuídos pelo servidor e valem para qualquer conexão
/// cliente — inclusive a do winit.
static GLOBAL_EFEITO_NOME: AtomicU32 = AtomicU32::new(0); // ext_background_effect_manager_v1
static GLOBAL_EFEITO_VERSAO: AtomicU32 = AtomicU32::new(0);
static GLOBAL_COMPOSITOR_NOME: AtomicU32 = AtomicU32::new(0); // wl_compositor (cria a wl_region)
static GLOBAL_COMPOSITOR_VERSAO: AtomicU32 = AtomicU32::new(0);

/// Ponteiro `wl_display*` do winit (raw-window-handle) e os objetos
/// wayland-client criados sobre ele. A conexão tem que viver para sempre:
/// ao ser descartada ela destrói os proxies que criou — e destruir o objeto
/// de efeito remove o blur no próximo commit.
static DISPLAY_WAYLAND: AtomicUsize = AtomicUsize::new(0);
static CONEXAO_WAYLAND: Mutex<Option<Connection>> = Mutex::new(None);
static SURFACE_WAYLAND: Mutex<Option<ObjectId>> = Mutex::new(None);
static COMPOSITOR_WAYLAND: Mutex<Option<ObjectId>> = Mutex::new(None);
static EFEITO_FUNDO: Mutex<Option<ObjectId>> = Mutex::new(None);

/// Referência fraca à janela para o verificador re-tentar a captura do
/// `wl_surface` no thread da interface (o handle do winit só existe depois
/// que o event loop cria a janela — no tique de partida ele ainda não há).
static JANELA_PRINCIPAL: Mutex<Option<slint::Weak<AppWindow>>> = Mutex::new(None);

/// marca do KWin detectado no X11 (para saber se kwinrc/BlurStrength vale)
static WM_KWIN: AtomicBool = AtomicBool::new(false);

/// Decide o meio de vidro/blur ANTES de criar a janela:
///   • sessão Wayland que anuncia `ext_background_effect_manager_v1`
///     (GNOME 51+/Mutter, KWin 6.7+, COSMIC, Muffin/Cinnamon 6.7.4+)
///     → Wayland nativo, blur pelo protocolo;
///   • caso contrário → X11/XWayland: propriedade KDE do guia (blur no
///     KWin/dde-kwin; só transparência nos demais gerenciadores).
/// A enumeração usa uma conexão Wayland TEMPORÁRIA e própria — roundtrip
/// liberado, é conexão nossa. Na conexão do winit nunca se lê eventos.
pub fn decidir_meio_vidro() {
    let em_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some()
        || std::env::var_os("WAYLAND_SOCKET").is_some();

    if !em_wayland {
        forcar_x11("sessão sem Wayland");
        return;
    }

    match suporte_blur_wayland() {
        Ok(true) => {
            MEIO_VIDRO.store(MEIO_WAYLAND, Ordering::SeqCst);
            eprintln!("vidro: janela nativa Wayland; blur por ext-background-effect-v1");
        }
        Ok(false) => forcar_x11(
            "compositor Wayland sem ext-background-effect-v1 (blur por janela indisponível nele)",
        ),
        Err(e) => forcar_x11(&format!("conexão Wayland temporária falhou: {e}")),
    }
}

/// Força o backend X11/XWayland (comportamento do guia): remove as variáveis
/// de Wayland ANTES de criar a janela e garante um DISPLAY.
fn forcar_x11(motivo: &str) {
    MEIO_VIDRO.store(MEIO_X11, Ordering::SeqCst);
    if std::env::var_os("DISPLAY").map(|d| d.is_empty()).unwrap_or(true) {
        std::env::set_var("DISPLAY", ":0"); // XWayland padrão do Plasma
    }
    std::env::remove_var("WAYLAND_DISPLAY");
    std::env::remove_var("WAYLAND_SOCKET");
    eprintln!(
        "vidro: X11/XWayland ({motivo}); display '{}'",
        std::env::var("DISPLAY").unwrap_or_else(|_| "(não definido)".to_string())
    );
    detectar_wm_x11();
}

/// Enumera os globals do compositor numa conexão Wayland temporária e,
/// se `ext_background_effect_manager_v1` estiver anunciado, grava nome e
/// versão dele e do `wl_compositor` (necessário para criar a `wl_region`).
fn suporte_blur_wayland() -> Result<bool, String> {
    struct Registro;
    impl Dispatch<wl_registry::WlRegistry, wayland_client::globals::GlobalListContents> for Registro {
        fn event(
            _: &mut Self,
            _: &wl_registry::WlRegistry,
            _: wl_registry::Event,
            _: &wayland_client::globals::GlobalListContents,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    let conn = Connection::connect_to_env().map_err(|e| format!("conectar: {e}"))?;
    let (globals, _fila) =
        wayland_client::globals::registry_queue_init::<Registro>(&conn)
            .map_err(|e| format!("globals: {e}"))?;

    let mut efeito: Option<wayland_client::globals::Global> = None;
    let mut compositor: Option<wayland_client::globals::Global> = None;
    for g in globals.contents().clone_list() {
        if g.interface == "ext_background_effect_manager_v1" {
            efeito = Some(g);
        } else if g.interface == "wl_compositor" && compositor.is_none() {
            compositor = Some(g);
        }
    }

    let Some(g) = efeito else {
        eprintln!("vidro: compositor não anuncia ext_background_effect_manager_v1");
        return Ok(false);
    };
    GLOBAL_EFEITO_NOME.store(g.name, Ordering::SeqCst);
    GLOBAL_EFEITO_VERSAO.store(g.version, Ordering::SeqCst);
    if let Some(c) = compositor {
        GLOBAL_COMPOSITOR_NOME.store(c.name, Ordering::SeqCst);
        GLOBAL_COMPOSITOR_VERSAO.store(c.version, Ordering::SeqCst);
    }
    eprintln!("vidro: ext_background_effect_manager_v1 v{} anunciado", g.version);
    Ok(true)
}

/// Detecta e registra o gerenciador de janelas X11 (_NET_SUPPORTING_WM_CHECK
/// → _NET_WM_NAME). Só para o log honesto: fora do KWin/dde-kwin a
/// propriedade de blur é ignorada e resta a transparência.
fn detectar_wm_x11() {
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};

    let resultado = (|| -> Result<(), Box<dyn std::error::Error>> {
        let (conn, tela) = x11rb::connect(None)?;
        let raiz = conn
            .setup()
            .roots
            .get(tela)
            .map(|t| t.root)
            .ok_or("tela X11 inválida")?;
        let atom_check = internar_atom_por_nome(&conn, b"_NET_SUPPORTING_WM_CHECK")?;
        let atom_nome = internar_atom_por_nome(&conn, b"_NET_WM_NAME")?;
        let atom_utf8 = internar_atom_por_nome(&conn, b"UTF8_STRING")?;
        let rep = conn
            .get_property(false, raiz, atom_check, u32::from(AtomEnum::WINDOW), 0, 1)?
            .reply()?;
        let wm = rep.value32().and_then(|mut v| v.next()).ok_or("sem WM check")?;
        let rep_nome = conn
            .get_property(false, wm, atom_nome, atom_utf8, 0, 256)?
            .reply()?;
        let nome = String::from_utf8_lossy(&rep_nome.value);
        if nome.is_empty() {
            eprintln!("vidro: gerenciador de janelas X11 não identificado");
            return Ok(());
        }
        let e_kwin = nome.to_ascii_lowercase().contains("kwin");
        WM_KWIN.store(e_kwin, Ordering::SeqCst);
        eprintln!("vidro: gerenciador de janelas X11: {}", nome.trim_end_matches('\0'));
        if !e_kwin {
            eprintln!("vidro: sem o KWin o blur por janela X11 é ignorado; a transparência funciona igual");
        }
        Ok(())
    })();
    if let Err(e) = resultado {
        eprintln!("vidro: não consegui detectar o gerenciador de janelas X11: {e}");
    }
}

// ---- Wayland nativo: ext-background-effect-v1 ----

/// Estado das filas de evento dos objetos de vidro. Nunca lemos eventos na
/// conexão emprestada do winit (quem lê o socket é o event loop do Slint);
/// os impls vazios só cumprem o contrato de tipo dos objetos criados.
struct EstadoVidro;

impl Dispatch<wl_registry::WlRegistry, ()> for EstadoVidro {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlCompositor, ()> for EstadoVidro {
    fn event(
        _: &mut Self,
        _: &WlCompositor,
        _: <WlCompositor as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlRegion, ()> for EstadoVidro {
    fn event(
        _: &mut Self,
        _: &WlRegion,
        _: <WlRegion as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtBackgroundEffectManagerV1, ()> for EstadoVidro {
    fn event(
        _: &mut Self,
        _: &ExtBackgroundEffectManagerV1,
        _: <ExtBackgroundEffectManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtBackgroundEffectSurfaceV1, ()> for EstadoVidro {
    fn event(
        _: &mut Self,
        _: &ExtBackgroundEffectSurfaceV1,
        _: <ExtBackgroundEffectSurfaceV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// Conexão wayland-client sobre o `wl_display*` do winit, criada uma única
/// vez (clone barato de `Arc` a cada uso). "Modo convidado": o descarte
/// dela não fecha a conexão nem desconecta o app.
fn conexao_wayland() -> Option<Connection> {
    if let Ok(guarda) = CONEXAO_WAYLAND.lock() {
        if let Some(conn) = guarda.as_ref() {
            return Some(conn.clone());
        }
    }
    let ptr = DISPLAY_WAYLAND.load(Ordering::SeqCst) as *mut wayland_sys::client::wl_display;
    if ptr.is_null() {
        return None;
    }
    let backend = unsafe { wayland_client::backend::Backend::from_foreign_display(ptr) };
    let conn = Connection::from_backend(backend);
    if let Ok(mut guarda) = CONEXAO_WAYLAND.lock() {
        *guarda = Some(conn.clone());
    }
    Some(conn)
}

/// Captura o `wl_surface` da janela (e o `wl_display*` do winit) pelo
/// raw-window-handle. Chamada na abertura e, de novo, no primeiro tique do
/// event loop — nesse momento o handle certamente já existe.
fn capturar_janela_wayland(app_window: &AppWindow) {
    use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};

    let handle = app_window.window().window_handle();
    let Ok(win) = handle.window_handle() else {
        eprintln!("vidro: handle da janela indisponível (nova tentativa no event loop)");
        return;
    };
    let Ok(display) = handle.display_handle() else {
        eprintln!("vidro: handle do display indisponível");
        return;
    };
    let (ptr_display, ptr_surface) = match (display.as_raw(), win.as_raw()) {
        (RawDisplayHandle::Wayland(d), RawWindowHandle::Wayland(s)) => {
            (d.display.as_ptr(), s.surface.as_ptr())
        }
        _ => {
            eprintln!("vidro: handles não são Wayland");
            return;
        }
    };
    DISPLAY_WAYLAND.store(ptr_display as usize, Ordering::SeqCst);

    if meio_vidro() == MEIO_INDEFINIDO {
        MEIO_VIDRO.store(MEIO_WAYLAND, Ordering::SeqCst);
    }

    // O objeto do winit visto pela nossa conexão: é o mesmo `wl_proxy`
    // (ponteiro comum); o id numérico e a interface são lidos da libwayland.
    match unsafe { ObjectId::from_ptr(WlSurface::interface(), ptr_surface.cast()) } {
        Ok(id) => {
            if let Ok(mut guarda) = SURFACE_WAYLAND.lock() {
                *guarda = Some(id);
            }
        }
        Err(_) => eprintln!("vidro: surface do winit não é um wl_surface válido"),
    }
}

/// Liga/desliga o blur via `ext-background-effect-v1`: região `NULL` remove
/// o efeito; região maior que a janela = blur na janela inteira (o
/// compositor corta ao tamanho da surface, então nem precisa reaplicar em
/// redimensionamento). O estado é double-buffered: entra no próximo
/// `wl_surface.commit` — o loop do Slint comita a cada quadro.
fn blur_wayland_alternar(ativo: bool) {
    let Some(conn) = conexao_wayland() else {
        eprintln!("vidro: conexão Wayland indisponível (surface do winit não capturada)");
        return;
    };
    let Some(id_surface) = SURFACE_WAYLAND.lock().ok().and_then(|g| g.clone()) else {
        eprintln!("vidro: id do wl_surface indisponível; não dá para alternar");
        return;
    };
    let Ok(surface) = WlSurface::from_id(&conn, id_surface) else {
        eprintln!("vidro: surface Wayland não pôde ser restaurada");
        return;
    };

    let fila = conn.new_event_queue::<EstadoVidro>();
    let qh = fila.handle();
    let registry = conn.display().get_registry(&qh, ());

    let Some(efeito) = garantir_efeito_fundo(&conn, &surface, &registry, &qh) else {
        eprintln!("vidro: compositor não expõe ext_background_effect_manager_v1; blur não aplicado");
        return;
    };

    if !ativo {
        efeito.set_blur_region(None); // região NULL = remove o efeito
        let _ = conn.flush();
        eprintln!("vidro: blur desligado via Wayland");
        return;
    }

    let Some(regiao) = regiao_janela_inteira(&conn, &registry, &qh) else {
        eprintln!("vidro: falha ao criar a wl_region (wl_compositor)");
        return;
    };
    efeito.set_blur_region(Some(&regiao));
    regiao.destroy(); // o efeito copia a região: o objeto pode ir embora
    let _ = conn.flush();
    eprintln!("vidro: blur ligado via Wayland (região = janela inteira)");
}

/// Devolve o objeto de efeito da surface, criando-o uma única vez (criar um
/// segundo é erro de protocolo `background_effect_exists`).
fn garantir_efeito_fundo(
    conn: &Connection,
    surface: &WlSurface,
    registry: &wl_registry::WlRegistry,
    qh: &QueueHandle<EstadoVidro>,
) -> Option<ExtBackgroundEffectSurfaceV1> {
    if let Ok(guarda) = EFEITO_FUNDO.lock() {
        if let Some(id) = guarda.as_ref() {
            if conn.object_info(id.clone()).is_ok() {
                if let Ok(efeito) = ExtBackgroundEffectSurfaceV1::from_id(conn, id.clone()) {
                    return Some(efeito);
                }
            }
        }
    }

    let nome = GLOBAL_EFEITO_NOME.load(Ordering::SeqCst);
    if nome == 0 {
        return None;
    }
    let manager: ExtBackgroundEffectManagerV1 = registry.bind(
        nome,
        GLOBAL_EFEITO_VERSAO
            .load(Ordering::SeqCst)
            .min(ExtBackgroundEffectManagerV1::interface().version as u32)
            .max(1),
        qh,
        (),
    );
    if manager.id().is_null() {
        return None;
    }
    let efeito = manager.get_background_effect(surface, qh, ());
    if !efeito.is_alive() {
        return None; // erro silencioso do send_constructor → objeto inert
    }
    if let Ok(mut guarda) = EFEITO_FUNDO.lock() {
        *guarda = Some(efeito.id());
    }
    Some(efeito)
}

/// Cria (uma única vez) a região que cobre a janela inteira.
fn regiao_janela_inteira(
    conn: &Connection,
    registry: &wl_registry::WlRegistry,
    qh: &QueueHandle<EstadoVidro>,
) -> Option<WlRegion> {
    // wl_compositor reutilizado entre as chamadas
    if let Ok(guarda) = COMPOSITOR_WAYLAND.lock() {
        if let Some(id) = guarda.as_ref() {
            if conn.object_info(id.clone()).is_ok() {
                if let Ok(compositor) = WlCompositor::from_id(conn, id.clone()) {
                    return regiao_nova(&compositor, qh);
                }
            }
        }
    }

    let nome = GLOBAL_COMPOSITOR_NOME.load(Ordering::SeqCst);
    if nome == 0 {
        return None;
    }
    let compositor: WlCompositor = registry.bind(
        nome,
        GLOBAL_COMPOSITOR_VERSAO
            .load(Ordering::SeqCst)
            .min(WlCompositor::interface().version as u32)
            .max(1),
        qh,
        (),
    );
    if compositor.id().is_null() {
        return None;
    }
    if let Ok(mut guarda) = COMPOSITOR_WAYLAND.lock() {
        *guarda = Some(compositor.id());
    }
    regiao_nova(&compositor, qh)
}

fn regiao_nova(compositor: &WlCompositor, qh: &QueueHandle<EstadoVidro>) -> Option<WlRegion> {
    let regiao = compositor.create_region(qh, ());
    if regiao.id().is_null() {
        return None;
    }
    // 8192² cobre qualquer janela: o compositor corta ao tamanho da surface.
    regiao.add(0, 0, 8192, 8192);
    Some(regiao)
}

/// Ativa o vidro na abertura: captura a janela (id X11 ou `wl_surface`) e,
/// com o vidro desejado ligado, aplica o blur pelo meio detectado.
pub fn ativar_vidro(app_window: &AppWindow) {
    if meio_vidro() == MEIO_WAYLAND {
        if let Ok(mut guarda) = JANELA_PRINCIPAL.lock() {
            *guarda = Some(app_window.as_weak());
        }
        capturar_janela_wayland(app_window);
        // Se o raw-window-handle ainda não entregou os ponteiros (no tique
        // de partida o winit ainda não criou a janela), o verificador em
        // segundo plano re-tenta a captura no thread da interface.
        return;
    }
    ativar_blur_x11(app_window);
}

/// X11/XWayland: caminho original do guia — id da janela via
/// raw-window-handle e propriedade `_KDE_NET_WM_BLUR_BEHIND_REGION` enviada
/// pela conexão do próprio winit (raw-window-handle → xcb_connection_t).
fn ativar_blur_x11(app_window: &AppWindow) {
    use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};

    // WindowHandle do Slint: implementa HasWindowHandle e HasDisplayHandle
    let handle = app_window.window().window_handle();
    let Ok(win) = handle.window_handle() else {
        eprintln!("blur: handle da janela indisponível (o verificador tenta pelo título)");
        return;
    };
    let Ok(display) = handle.display_handle() else {
        eprintln!("blur: handle do display indisponível");
        return;
    };

    let janela_x = match win.as_raw() {
        RawWindowHandle::Xcb(h) => h.window.get(),
        _ => {
            eprintln!("blur: janela não é X11; o verificador tenta localizá-la");
            return;
        }
    };

    if let Ok(mut guarda) = JANELA_X11.lock() {
        *guarda = Some(janela_x);
    }

    // vidro desligado na partida: capturamos só o id da janela (necessário
    // para as alternâncias futuras); a propriedade não é criada
    if !BLUR_DESEJADO.load(Ordering::SeqCst) {
        return;
    }

    // Ponteiro do xcb_connection_t que o winit usa; sem ele, abre uma
    // conexão nova para o mesmo servidor X (a propriedade vive no servidor).
    let conn_ptr = match display.as_raw() {
        RawDisplayHandle::Xcb(h) => h.connection.map(|p| p.as_ptr()),
        _ => None,
    };

    // `should_drop = false`: a conexão pertence ao winit — o descarte do
    // wrapper do x11rb NÃO pode fechá-la (xcb_disconnect mataria o app).
    // A propriedade é enviada e `definir_blur` faz o flush explícito.
    let resultado = match conn_ptr {
        Some(ptr) => unsafe {
            x11rb::xcb_ffi::XCBConnection::from_raw_xcb_connection(ptr, false)
        }
        .map(|conn| definir_blur(&conn, janela_x)),
        None => x11rb::connect(None).map(|(conn, _)| definir_blur(&conn, janela_x)),
    };

    match resultado {
        Ok(Ok(())) => eprintln!("blur: propriedade enviada na janela X11 0x{:x}", janela_x),
        Ok(Err(e)) => eprintln!("blur: erro X11 ao definir propriedade: {e}"),
        Err(e) => eprintln!("blur: falha ao conectar no X11: {e}"),
    }
}

/// Liga/desliga o blur desta janela pelo meio detectado (Wayland: protocolo
/// ext-background-effect-v1; X11: conexão nova, barata, via x11rb).
fn blur_alternar(ativo: bool) {
    if meio_vidro() == MEIO_WAYLAND {
        blur_wayland_alternar(ativo);
        return;
    }
    let janela = JANELA_X11.lock().ok().and_then(|guarda| *guarda);
    let Some(janela) = janela else {
        eprintln!("blur: id da janela X11 indisponível; não dá para alternar");
        return;
    };

    let resultado = x11rb::connect(None).map(|(conn, _)| {
        if ativo {
            definir_blur(&conn, janela)
        } else {
            remover_blur(&conn, janela)
        }
    });

    match resultado {
        Ok(Ok(())) => eprintln!(
            "blur: borrado {} na janela X11 0x{:x}",
            if ativo { "ligado" } else { "desligado" },
            janela
        ),
        Ok(Err(e)) => eprintln!("blur: erro X11 ao alternar propriedade: {e}"),
        Err(e) => eprintln!("blur: falha ao conectar no X11: {e}"),
    }
}

// ---- primitivas X11 (x11rb 0.13) ----

/// Devolve o átomo de `_KDE_NET_WM_BLUR_BEHIND_REGION`.
fn internar_atom_blur<C>(
    conn: &C,
) -> Result<x11rb::protocol::xproto::Atom, Box<dyn std::error::Error>>
where
    C: x11rb::connection::Connection + ?Sized,
{
    use x11rb::protocol::xproto::ConnectionExt as _;

    Ok(conn
        .intern_atom(false, b"_KDE_NET_WM_BLUR_BEHIND_REGION")?
        .reply()?
        .atom)
}

/// Define a propriedade de blur com região vazia (janela inteira).
fn definir_blur<C>(conn: &C, janela: u32) -> Result<(), Box<dyn std::error::Error>>
where
    C: x11rb::connection::Connection + ?Sized,
{
    use x11rb::protocol::xproto::{AtomEnum, PropMode};
    use x11rb::wrapper::ConnectionExt as _;

    let atom_blur = internar_atom_blur(conn)?;

    // Propriedade vazia (0 retângulos) = região de blur = janela inteira.
    let vazia: [u32; 0] = [];
    conn.change_property32(
        PropMode::REPLACE, // x11rb 0.13: struct com constantes MAIÚSCULAS
        janela,            // Window é alias de u32 no x11rb 0.13
        atom_blur,
        AtomEnum::CARDINAL,
        &vazia,
    )?;
    conn.flush()?;
    Ok(())
}

/// Remove a propriedade de blur da janela (desliga o borrado).
fn remover_blur<C>(conn: &C, janela: u32) -> Result<(), Box<dyn std::error::Error>>
where
    C: x11rb::connection::Connection + ?Sized,
{
    use x11rb::protocol::xproto::ConnectionExt as _;

    let atom_blur = internar_atom_blur(conn)?;
    conn.delete_property(janela, atom_blur)?;
    conn.flush()?;
    Ok(())
}

/// Lê de volta a propriedade de blur: Ok(true) = presente e do tipo
/// CARDINAL (o que o KWin espera).
fn ler_blur<C>(conn: &C, janela: u32) -> Result<bool, Box<dyn std::error::Error>>
where
    C: x11rb::connection::Connection + ?Sized,
{
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};

    let atom_blur = internar_atom_blur(conn)?;
    let rep = conn
        .get_property(false, janela, atom_blur, u32::from(AtomEnum::CARDINAL), 0, 32768)?
        .reply()?;
    Ok(rep.type_ != 0 && rep.type_ == u32::from(AtomEnum::CARDINAL))
}

// ---- verificador em segundo plano ----

/// Thread em segundo plano: confirma/reaplica o blur depois que a janela
/// foi mapeada. Em Wayland só completa o que faltou (o efeito é criado na
/// partida ou no primeiro tique do event loop); no X11 localiza a janela
/// (se o raw-window-handle não a entregou) e reaplica a propriedade. A
/// busca pelo id acontece mesmo com o vidro desligado — alternâncias
/// futuras precisam dele.
pub fn iniciar_verificador_blur() {
    let _ = std::thread::Builder::new()
        .name("mestre-verificador-blur".to_string())
        .spawn(|| {
            if meio_vidro() == MEIO_WAYLAND {
                verificador_wayland();
                return;
            }
            for espera_ms in [300u64, 800, 2000, 4000] {
                std::thread::sleep(std::time::Duration::from_millis(espera_ms));

                match JANELA_X11.lock().ok().and_then(|guarda| *guarda) {
                    Some(janela) => {
                        // id conhecido e vidro desligado: nada a reaplicar
                        if !BLUR_DESEJADO.load(Ordering::SeqCst) {
                            return;
                        }
                        if blur_aplicado_no_servidor(janela) {
                            eprintln!(
                                "blur: propriedade confirmada no servidor X11 (janela 0x{:x})",
                                janela
                            );
                            return;
                        }
                        match aplicar_blur_no_servidor(janela) {
                            Ok(()) => {
                                eprintln!(
                                    "blur: propriedade (re)aplicada na janela X11 0x{:x}",
                                    janela
                                );
                                return;
                            }
                            Err(e) => eprintln!("blur: falha ao (re)aplicar propriedade: {e}"),
                        }
                    }
                    None => match localizar_janela_x11() {
                        Ok(Some(janela)) => {
                            if let Ok(mut guarda) = JANELA_X11.lock() {
                                *guarda = Some(janela);
                            }
                            if !BLUR_DESEJADO.load(Ordering::SeqCst) {
                                return; // id guardado para alternâncias futuras
                            }
                            match aplicar_blur_no_servidor(janela) {
                                Ok(()) => {
                                    eprintln!(
                                        "blur: janela 0x{:x} localizada no X11 e blur aplicado",
                                        janela
                                    );
                                }
                                Err(e) => eprintln!("blur: falha ao aplicar propriedade: {e}"),
                            }
                            return;
                        }
                        Ok(None) => eprintln!(
                            "blur: janela ainda não encontrada no X11 (após {espera_ms} ms)"
                        ),
                        Err(e) => {
                            eprintln!("blur: {e}");
                            return;
                        } // X11 indisponível
                    },
                }
            }
        });
}

fn aplicar_blur_no_servidor(janela: u32) -> Result<(), Box<dyn std::error::Error>> {
    let (conn, _) = x11rb::connect(None)?;
    definir_blur(&conn, janela)
}

/// Reserva do meio Wayland: re-tenta a captura da surface no thread da
/// interface (o raw-window-handle só responde depois que o event loop cria
/// a janela) e aplica o efeito. O verificador só ENVIA requests — nunca lê
/// a conexão emprestada do winit.
fn verificador_wayland() {
    for espera_ms in [800u64, 2500, 5000] {
        std::thread::sleep(std::time::Duration::from_millis(espera_ms));
        let capturada = SURFACE_WAYLAND.lock().map(|g| g.is_some()).unwrap_or(false);
        let efeito_ok = EFEITO_FUNDO.lock().map(|g| g.is_some()).unwrap_or(true);
        if capturada && efeito_ok {
            return; // efeito criado: o Slint comita os quadros e pronto
        }
        // nova captura + aplicação no thread da interface
        let _ = slint::invoke_from_event_loop(|| {
            let Some(weak) = JANELA_PRINCIPAL
                .lock()
                .ok()
                .and_then(|guarda| guarda.as_ref().cloned())
            else {
                return;
            };
            let Some(ui) = weak.upgrade() else { return };
            capturar_janela_wayland(&ui);
            if BLUR_DESEJADO.load(Ordering::SeqCst) {
                blur_wayland_alternar(true);
                // a região de blur é double-buffered: entra no próximo
                // wl_surface.commit — pede um quadro novo para não depender
                // de a interface estar desenhando algo naquele momento
                ui.window().request_redraw();
            }
        });
        eprintln!("vidro: re-tentativa de captura agendada (após {espera_ms} ms)");
    }
    eprintln!("vidro: sem capturar a surface Wayland; sem blur (transparência segue)");
}

fn blur_aplicado_no_servidor(janela: u32) -> bool {
    let Ok((conn, _)) = x11rb::connect(None) else {
        return false;
    };
    ler_blur(&conn, janela).unwrap_or(false)
}

/// Procura a janela do app no X11: primeiro pelo pid (_NET_WM_PID),
/// depois pelo título (_NET_WM_NAME, UTF8_STRING).
fn localizar_janela_x11() -> Result<Option<u32>, String> {
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};

    let (conn, tela) = x11rb::connect(None)
        .map_err(|e| format!("X11/XWayland indisponível: {e}"))?;
    let raiz = conn
        .setup()
        .roots
        .get(tela)
        .map(|t| t.root)
        .ok_or_else(|| "tela X11 inválida".to_string())?;
    let filhos = conn
        .query_tree(raiz)
        .map_err(|e| format!("erro X11 ao consultar a árvore: {e}"))?
        .reply()
        .map_err(|e| format!("erro X11 ao listar janelas: {e}"))?
        .children;

    let atom_pid = internar_atom_por_nome(&conn, b"_NET_WM_PID").map_err(|e| e.to_string())?;
    let atom_nome = internar_atom_por_nome(&conn, b"_NET_WM_NAME").map_err(|e| e.to_string())?;
    let atom_utf8 = internar_atom_por_nome(&conn, b"UTF8_STRING").map_err(|e| e.to_string())?;
    let pid = std::process::id();

    for janela in filhos {
        let rep_pid = conn
            .get_property(false, janela, atom_pid, u32::from(AtomEnum::CARDINAL), 0, 1)
            .ok()
            .and_then(|cookie| cookie.reply().ok());
        if let Some(rep) = rep_pid {
            if let Some(valor) = rep.value32().and_then(|mut valores| valores.next()) {
                if valor == pid {
                    return Ok(Some(janela));
                }
            }
        }
        let rep_nome = conn
            .get_property(false, janela, atom_nome, atom_utf8, 0, 128)
            .ok()
            .and_then(|cookie| cookie.reply().ok());
        if let Some(rep) = rep_nome {
            if std::str::from_utf8(&rep.value)
                .map(|titulo| titulo == TITULO_JANELA)
                .unwrap_or(false)
            {
                return Ok(Some(janela));
            }
        }
    }
    Ok(None)
}

fn internar_atom_por_nome<C>(
    conn: &C,
    nome: &[u8],
) -> Result<u32, Box<dyn std::error::Error>>
where
    C: x11rb::connection::Connection + ?Sized,
{
    use x11rb::protocol::xproto::ConnectionExt as _;
    Ok(conn.intern_atom(false, nome)?.reply()?.atom)
}

// ---- intensidade do blur (global do KWin): kwinrc + reconfigure ----

const FORCA_BLUR_TEMA: i32 = 5; // 30% do intervalo 1..15 (maior = mais forte)
const FORCA_MIN: i32 = 1;
const FORCA_MAX: i32 = 15;
const FORCA_PADRAO: i32 = 7;

/// Garante a força de blur no kwinrc e pede reconfigure (só se mudou).
/// Só vale para KWin: em outros ambientes não mexemos no kwinrc.
pub fn blur_forca_aplicar() {
    if !kwin_detectado() {
        return;
    }
    if FORCA_BLUR_TEMA == blur_forca_atual() {
        return;
    }
    match gravar_blur_strength(FORCA_BLUR_TEMA) {
        Ok(()) => reconfigurar_kwin(),
        Err(e) => eprintln!("blur: não consegui gravar o kwinrc: {e}"),
    }
}

/// KWin como gestor do blur? X11: pela detecção do WM; Wayland: se o
/// kwinrc já existir (arquivo do KDE — regra heurística, barata e sem
/// dependência de nenhum protocolo extra).
fn kwin_detectado() -> bool {
    if meio_vidro() == MEIO_WAYLAND {
        return caminho_kwinrc().exists();
    }
    WM_KWIN.load(Ordering::SeqCst)
}

/// Lê `BlurStrength` na seção [Effect-blur] do kwinrc (INI simples).
fn blur_forca_atual() -> i32 {
    let Ok(texto) = std::fs::read_to_string(caminho_kwinrc()) else {
        return FORCA_PADRAO;
    };
    let mut secao = String::new();
    for linha in texto.lines() {
        let t = linha.trim();
        if t.starts_with('[') && t.ends_with(']') {
            secao = t[1..t.len() - 1].to_string();
        } else if secao.eq_ignore_ascii_case("Effect-blur") {
            if let Some(valor) = t.strip_prefix("BlurStrength=") {
                if let Ok(v) = valor.trim().parse::<i32>() {
                    return v.clamp(FORCA_MIN, FORCA_MAX);
                }
            }
        }
    }
    FORCA_PADRAO
}

/// Atualiza `BlurStrength=` em [Effect-blur] do kwinrc, criando seção/chave
/// quando não existem (sem biblioteca de INI externa).
fn gravar_blur_strength(forca: i32) -> std::io::Result<()> {
    let caminho = caminho_kwinrc();
    let texto = std::fs::read_to_string(&caminho).unwrap_or_default();
    let mut linhas: Vec<String> = texto.lines().map(str::to_string).collect();

    let mut secao_atual = String::new();
    let mut indice_secao_blur: Option<usize> = None;
    let mut indice_chave: Option<usize> = None;
    for (i, linha) in linhas.iter().enumerate() {
        let t = linha.trim();
        if t.starts_with('[') && t.ends_with(']') {
            secao_atual = t[1..t.len() - 1].to_string();
        } else if secao_atual.eq_ignore_ascii_case("Effect-blur") {
            if indice_secao_blur.is_none() {
                indice_secao_blur = Some(i);
            }
            if t.starts_with("BlurStrength=") {
                indice_chave = Some(i);
                break;
            }
        }
    }

    let nova = format!("BlurStrength={forca}");
    match (indice_secao_blur, indice_chave) {
        (_, Some(i)) => linhas[i] = nova,          // chave existe: substitui
        (Some(i), None) => linhas.insert(i, nova), // seção sem a chave: insere após o cabeçalho
        (None, None) => {
            // anexa a seção no fim
            let fim_vazio = linhas.last().map(|l| l.trim().is_empty()).unwrap_or(true);
            if !linhas.is_empty() && !fim_vazio {
                linhas.push(String::new());
            }
            linhas.push("[Effect-blur]".to_string());
            linhas.push(nova);
        }
    }

    let mut saida = linhas.join("\n");
    saida.push('\n');
    std::fs::write(&caminho, saida)
}

/// Pede ao KWin para recarregar as configurações. gdbus primeiro,
/// dbus-send como reserva.
fn reconfigurar_kwin() {
    let gdbus_ok = std::process::Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.kde.KWin",
            "--object-path",
            "/KWin",
            "--method",
            "org.kde.KWin.reconfigure",
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !gdbus_ok {
        let dbus_ok = std::process::Command::new("dbus-send")
            .args([
                "--session",
                "--dest=org.kde.KWin",
                "--type=method_call",
                "/KWin",
                "org.kde.KWin.reconfigure",
            ])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !dbus_ok {
            eprintln!("blur: não consegui pedir reconfigure ao KWin (gdbus/dbus-send)");
        }
    }
}

/// Caminho do kwinrc: $XDG_CONFIG_HOME/kwinrc ou ~/.config/kwinrc.
fn caminho_kwinrc() -> std::path::PathBuf {
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(v) if !v.is_empty() => std::path::PathBuf::from(v),
        _ => match std::env::var_os("HOME") {
            Some(h) => {
                let mut p = std::path::PathBuf::from(h);
                p.push(".config");
                p
            }
            None => std::path::PathBuf::from(".config"),
        },
    };
    base.join("kwinrc")
}

/// Liga/desliga o vidro pelo interruptor das Configurações: com vidro,
/// aplica o blur pelo meio detectado (protocolo Wayland ou propriedade
/// X11 do KWin, com a força fixada no kwinrc quando é KWin); sem, remove
/// o efeito/propriedade.
pub fn vidro_alterada(vidro: bool) {
    BLUR_DESEJADO.store(vidro, Ordering::SeqCst);
    if vidro {
        blur_forca_aplicar();
    }
    blur_alternar(vidro);
}

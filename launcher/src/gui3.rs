//! A139: Launcher 3.0, built from the tester's mockups ("ReVIved Launcher 3.0 mockups", 2026-12-09): the top bar,
//! Servers with Quick stats and Quick Join, Host, Settings (Themes, Game, You, Updates), Update and Info. The look
//! and the small building blocks (cards, rows, fields, buttons) are gui.rs's.

use super::*;
use revived_launcher::servers::{self, lobby, Listed, Source};
use revived_launcher::update::{self, Kept, Release};
use revived_launcher::{host::Preset, theme};
use std::net::SocketAddr;
use std::sync::mpsc;

const GITHUB_URL: &str = "https://github.com/DerpyLeader/ReVIved-MP";
const DISCORD_URL: &str = "https://discord.gg/5DrQCRsrz9";
const DISCORD: Color32 = Color32::from_rgb(0x58, 0x65, 0xF2);
const PVP_RULES: [&str; 4] = ["off", "opt-in", "on", "teams"];
const RIGHT_W: f32 = 340.0;

/// What the Launcher 3.0 pages remember between frames.
pub(super) struct ServersPage {
    pub list: servers::ServerList,
    /// 0 All, 1 Favourites, 2 Recent, 3 On my network.
    pub tab: u8,
    pub search: String,
    pub selected: Option<SocketAddr>,
    pub quick: bool,
    pub code: String,
    pub preset_name: String,
    pub tag_input: String,
    pub note: Option<(Color32, String)>,
    /// Filter chips: Has space, My version, No password, Ping under 80.
    pub chips: [bool; 4],
    pub auto_refresh: bool,
    /// Most players seen per server since the launcher started (Quick stats "peak").
    pub peak: std::collections::BTreeMap<SocketAddr, u8>,
    /// Settings' left list: 0 Themes, 1 Game, 2 You, 3 Updates.
    pub settings_tab: u8,
    pub up: Updater,
}

impl Default for ServersPage {
    fn default() -> Self {
        Self {
            list: Default::default(),
            tab: 0,
            search: String::new(),
            selected: None,
            quick: false,
            code: String::new(),
            preset_name: String::new(),
            tag_input: String::new(),
            note: None,
            chips: [false, true, false, false],
            auto_refresh: true,
            peak: Default::default(),
            settings_tab: 0,
            up: Updater::default(),
        }
    }
}

/// P2.8: the Update page's state.
#[derive(Default)]
pub(super) struct Updater {
    pub releases: Option<Result<Vec<Release>, String>>,
    pub checked: Option<Instant>,
    check_rx: Option<mpsc::Receiver<Result<Vec<Release>, String>>>,
    /// An install running: its steps come through the channel; the last message is the result.
    job: Option<mpsc::Receiver<Step>>,
    /// 0 download, 1 verify, 2 back up, 3 install, 4 restart, 5 done.
    pub step: usize,
    pub what: String,
    pub note: Option<(Color32, String)>,
    /// Roll back shows the mod's (false) or the launcher's (true) kept versions.
    pub rollback_launcher: bool,
    /// The swap script to run when the launcher closes (a launcher update or roll-back).
    pub swap: Option<PathBuf>,
}

enum Step {
    At(usize),
    Done(Result<String, String>),
    Swap(PathBuf),
}

fn ping_color(ms: Option<u32>) -> Color32 {
    match ms {
        Some(m) if m <= 60 => GOOD(),
        Some(m) if m <= 150 => WARN(),
        Some(_) => BAD(),
        None => FAINT(),
    }
}

/// A small pill that toggles (the filter chips, the Quick Join limits).
fn chip(ui: &mut Ui, on: bool, label: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(14.0), INK());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(galley.size().x + 26.0, 34.0), Sense::click());
    let p = ui.painter();
    let (fill, stroke, color) = if on {
        (SELECTION(), ACCENT_TEXT(), INK())
    } else if resp.hovered() {
        (HOVER(), ACCENT(), SILVER())
    } else {
        (PAGE(), EDGE(), SILVER())
    };
    p.rect_filled(rect, CornerRadius::same(17), fill);
    p.rect_stroke(rect, CornerRadius::same(17), Stroke::new(1.0, stroke), StrokeKind::Inside);
    p.galley(rect.center() - galley.size() / 2.0, galley, color);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// An on/off switch like the mockups' (44 x 24, the knob slides right when on).
fn switch(ui: &mut Ui, on: &mut bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(44.0, 24.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
    }
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(12), if *on { FILL() } else { EDGE() });
    let x = if *on { rect.right() - 12.0 } else { rect.left() + 12.0 };
    p.circle_filled(egui::pos2(x, rect.center().y), 10.0, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A stat tile: small label, big value, small line under it.
fn tile(ui: &mut Ui, label: &str, big: &str, small: &str, w: f32) {
    egui::Frame::NONE.fill(CARD()).stroke(Stroke::new(1.0, LINE())).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(12, 10)).show(
        ui,
        |ui| {
            ui.set_width(w - 26.0);
            ui.vertical(|ui| {
                ui.label(text(label, 13.0, MUTED()));
                ui.label(strong(big, 21.0, INK()));
                if !small.is_empty() {
                    ui.label(text(small, 12.0, MUTED()));
                }
            });
        },
    );
}

/// A compact filled button (36 px tall, no glow), like the mockups' Quick Join and Update now.
fn pill_button(ui: &mut Ui, label: &str, primary: bool) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::new(14.5, semibold()), INK());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(galley.size().x + 32.0, 36.0), Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();
    let (fill, stroke) = match (primary, hovered) {
        (true, true) => (FILL_HOVER(), Stroke::NONE),
        (true, false) => (FILL(), Stroke::NONE),
        (false, true) => (HOVER(), Stroke::new(1.0, ACCENT())),
        (false, false) => (CARD(), Stroke::new(1.0, EDGE())),
    };
    p.rect_filled(rect, CornerRadius::same(6), fill);
    if stroke != Stroke::NONE {
        p.rect_stroke(rect, CornerRadius::same(6), stroke, StrokeKind::Inside);
    }
    p.galley(rect.center() - galley.size() / 2.0, galley, INK());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn panel<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(CARD())
        .stroke(Stroke::new(1.0, LINE()))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(20, 18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn kicker(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s.to_uppercase()).size(12.5).color(ACCENT_TEXT()).family(semibold()));
}

fn ago(t: Option<Instant>) -> String {
    match t {
        Some(t) => format!("{} s ago", t.elapsed().as_secs()),
        None => "not yet".into(),
    }
}

/// Two columns: the main one, and a fixed-width one on the right.
/// Two columns, the right one RIGHT_W wide. A macro rather than a function so both sides can use `self`: they run one
/// after the other inside one closure.
macro_rules! columns {
    ($ui:expr, |$l:ident| $left:expr, |$r:ident| $right:expr $(,)?) => {{
        let ui: &mut Ui = $ui;
        let w = ui.available_width();
        let gap = 20.0;
        ui.horizontal_top(|ui| {
            ui.vertical(|$l| {
                $l.set_width(w - RIGHT_W - gap);
                $left;
            });
            ui.add_space(gap);
            ui.vertical(|$r| {
                $r.set_width(RIGHT_W);
                $right;
            });
        });
    }};
}

impl App {
    pub(super) fn mod_version(&self) -> [u16; 3] {
        let v = self.dll.as_ref().and_then(|d| d.file_name()).map(|n| join::dll_version(&n.to_string_lossy())).unwrap_or_default();
        [v.first().copied().unwrap_or(0) as u16, v.get(1).copied().unwrap_or(0) as u16, v.get(2).copied().unwrap_or(0) as u16]
    }

    /// The top bar: the palm and "ReVIvedMP", the pages beside it, and the status line under both (servers up, players
    /// online, the launcher's and the mod's versions).
    pub(super) fn top_nav(&mut self, ui: &mut Ui) {
        let (up, players) = self.servers.list.totals();
        let [a, b, c] = self.mod_version();
        ui.horizontal(|ui| {
            ui.add(egui::Image::new((self.logo.id(), egui::vec2(36.0, 36.0))));
            let mut job = LayoutJob::default();
            let f = |c| TextFormat { font_id: FontId::new(26.0, FontFamily::Proportional), color: c, ..Default::default() };
            job.append("Re", 0.0, f(INK()));
            job.append("VI", 0.0, f(NEON()));
            job.append("vedMP", 0.0, f(INK()));
            let galley = ui.painter().layout_job(job);
            let (rect, _) = ui.allocate_exact_size(galley.size() + egui::vec2(0.0, 9.0), Sense::hover());
            let p = ui.painter();
            p.galley(rect.left_top(), galley.clone(), INK());
            let y = rect.top() + galley.size().y + 4.0;
            let line = egui::Rect::from_min_max(egui::pos2(rect.left() + 1.0, y), egui::pos2(rect.right() - 6.0, y + 3.0));
            p.rect_filled(line.expand(2.0), CornerRadius::same(3), NEON().gamma_multiply(0.18));
            p.rect_filled(line, CornerRadius::same(2), NEON());
            ui.add_space(22.0);
            ui.add_space(8.0);
            for page in Page::NAV {
                let on = self.page == page
                    || (page == Page::Servers && self.page == Page::Play)
                    || (page == Page::Settings && self.page == Page::Larp)
                    || (page == Page::About && self.page == Page::Update);
                let galley =
                    ui.painter().layout_no_wrap(page.label().to_string(), FontId::new(16.0, if on { semibold() } else { FontFamily::Proportional }), INK());
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(galley.size().x + 58.0, 44.0), Sense::click());
                let p = ui.painter();
                if on {
                    p.rect_filled(rect, CornerRadius::same(8), SELECTION());
                    let bar = egui::Rect::from_min_max(egui::pos2(rect.left() + 2.0, rect.bottom() - 3.0), egui::pos2(rect.right() - 2.0, rect.bottom()));
                    p.rect_filled(bar, CornerRadius::same(2), NEON());
                } else if resp.hovered() {
                    p.rect_filled(rect, CornerRadius::same(8), HOVER());
                }
                p.text(
                    rect.left_center() + egui::vec2(16.0, 0.0),
                    Align2::LEFT_CENTER,
                    page.glyph(self.has_icons),
                    FontId::new(16.0, icons()),
                    if on { NEON() } else { SILVER() },
                );
                p.galley(egui::pos2(rect.left() + 42.0, rect.center().y - galley.size().y / 2.0), galley, if on { INK() } else { SILVER() });
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.page = page;
                    if page == Page::Servers {
                        self.servers.quick = false;
                    }
                }
            }
        });
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 3.5, if up > 0 { GOOD() } else { FAINT() });
            ui.label(strong(format!("{up}"), 13.0, INK()));
            ui.label(text(if up == 1 { "server up" } else { "servers up" }, 13.0, SILVER()));
            ui.label(text("|", 13.0, LINE()));
            ui.label(strong(format!("{players}"), 13.0, INK()));
            ui.label(text(if players == 1 { "player online" } else { "players online" }, 13.0, SILVER()));
            ui.label(text("|", 13.0, LINE()));
            let m = if a == 0 && b == 0 && c == 0 { "not found".to_string() } else { format!("{a}.{b}.{c}") };
            ui.label(text(format!("Launcher {}  ·  Mod {m}", revived_launcher::VERSION), 11.5, MUTED()));
        });
    }

    fn server_targets(&self) -> Vec<(String, u16, Source)> {
        let mut t: Vec<(String, u16, Source)> = self.s.favourites.iter().map(|r| (r.host.clone(), r.port, Source::Favourite)).collect();
        for r in &self.s.recent {
            if !t.iter().any(|(h, p, _)| *h == r.host && *p == r.port) {
                t.push((r.host.clone(), r.port, Source::Recent));
            }
        }
        if self.server.is_some() {
            let h = if self.server_bind.is_empty() || self.server_bind == "0.0.0.0" { "127.0.0.1".to_string() } else { self.server_bind.clone() };
            if !t.iter().any(|(x, p, _)| *x == h && *p == self.s.hosting.port) {
                t.push((h, self.s.hosting.port, Source::Recent));
            }
        }
        t
    }

    fn refresh_servers(&mut self) {
        let targets = self.server_targets();
        self.servers.list.refresh(targets, Some(join::DEFAULT_PORT));
    }

    /// Every frame: the server list every 30 s (while auto-refresh is on), the update check, an install running,
    /// Settings' "Follow Windows".
    pub(super) fn servers_tick(&mut self, ctx: &egui::Context) {
        if self.servers.list.poll() {
            for l in &self.servers.list.entries {
                if let Some(i) = &l.info {
                    let peak = self.servers.peak.entry(l.addr).or_insert(0);
                    *peak = (*peak).max(i.players);
                }
            }
            ctx.request_repaint();
        }
        let due = self.servers.list.updated.is_none()
            || (self.servers.auto_refresh && self.servers.list.updated.is_some_and(|t| t.elapsed() >= Duration::from_secs(30)));
        if !self.servers.list.busy() && due {
            self.refresh_servers();
        }
        self.update_tick(ctx);
        if self.s.follow_windows {
            let want = if ctx.system_theme() == Some(egui::Theme::Light) { "daylight".to_string() } else { self.s.theme.clone() };
            if theme::current_name() != want {
                theme::set(&want);
                apply_style(ctx);
            }
        }
        ctx.request_repaint_after(if self.servers.list.busy() || self.servers.up.job.is_some() { Duration::from_millis(250) } else { Duration::from_secs(1) });
    }

    fn is_favourite(&self, host: &str, port: u16) -> bool {
        self.s.favourites.iter().any(|f| f.host == host && f.port == port)
    }

    fn toggle_favourite(&mut self, host: &str, port: u16, label: &str) {
        if let Some(i) = self.s.favourites.iter().position(|f| f.host == host && f.port == port) {
            self.s.favourites.remove(i);
        } else {
            self.s.favourites.insert(0, config::Recent { host: host.into(), port, label: label.into() });
        }
    }

    /// JOIN: straight into the game when everything is set (larp, name, the DLL); otherwise the Join page says what's
    /// missing.
    fn join_server(&mut self, host: &str, port: u16, name: &str) {
        self.s.host = host.to_string();
        self.s.port = port;
        self.s.remember(host, port);
        self.page = Page::Play;
        let req = self.request();
        match join::plan(&req) {
            Ok((plan, _)) if !self.s.split.on && self.live.is_none() => {
                self.notes = vec![(GOOD(), format!("Joining {name}..."))];
                self.launch_join(&req, &plan);
            }
            _ => self.notes = vec![(MUTED(), format!("To join {name}, finish the steps below, then press LAUNCH."))],
        }
    }

    /// The Host page's Splitscreen card: two games on this PC join the server it's running, in the card's layout.
    /// Straight in when everything is set; otherwise the Join page says what's missing.
    fn play_split_here(&mut self, host: &str, port: u16, name: &str) {
        self.s.split.on = true;
        self.s.split.local_server = true; // "On this PC": the server already running on Host
        self.s.split.layout = self.s.hosting.split_layout;
        self.s.host = host.to_string();
        self.s.port = port;
        self.page = Page::Play;
        let req = self.request();
        let problem = self.s.split.problem(&self.s.name);
        match join::plan(&req) {
            Ok((plan, _)) if problem.is_none() && self.live.is_none() => {
                self.notes = vec![(GOOD(), format!("Starting two games on this PC for {name} ({})...", self.s.split.layout.label().to_lowercase()))];
                self.launch_split(&req, &plan);
            }
            _ => self.notes = vec![(MUTED(), format!("To play {name} with two players on this PC, finish the steps below, then press LAUNCH."))],
        }
    }

    /// The invite box: a join code (once the code service runs) or a plain address.
    fn join_code_or_address(&mut self, input: &str) {
        let a = input.trim();
        let address = a.contains('.') || a.contains(':');
        if a.is_empty() {
            self.servers.note = Some((WARN(), "Type an invite code or the host's address.".into()));
        } else if address {
            let (h, p) = match a.rsplit_once(':') {
                Some((h, p)) if p.parse::<u16>().is_ok() => (h.to_string(), p.parse().unwrap_or(join::DEFAULT_PORT)),
                _ => (a.to_string(), join::DEFAULT_PORT),
            };
            self.servers.note = None;
            self.join_server(&h, p, &h);
        } else {
            self.servers.note =
                Some((WARN(), "Invite codes start working with the code service (Phase 2, P2.4). For now, paste the host's address (26.x.x.x).".into()));
        }
    }

    fn shown_servers(&self) -> Vec<Listed> {
        let q = self.servers.search.to_lowercase();
        let ours = self.mod_version();
        let [space, version, nopass, ping80] = self.servers.chips;
        self.servers
            .list
            .entries
            .iter()
            .filter(|l| match self.servers.tab {
                1 => self.is_favourite(&l.host, l.port),
                2 => l.source == Source::Recent,
                3 => l.source == Source::Network,
                _ => true,
            })
            .filter(|l| {
                let i = l.info.as_ref();
                (!space || i.is_some_and(|i| i.players < i.max_players))
                    && (!version || ours == [0, 0, 0] || i.is_none_or(|i| (i.version[0], i.version[1]) == (ours[0], ours[1])))
                    && (!nopass || i.is_none_or(|i| !i.password))
                    && (!ping80 || l.ping_ms.is_some_and(|p| p < 80))
            })
            .filter(|l| {
                q.is_empty()
                    || l.host.to_lowercase().contains(&q)
                    || l.info.as_ref().is_some_and(|i| {
                        i.name.to_lowercase().contains(&q)
                            || i.tags.iter().any(|t| t.to_lowercase().contains(&q))
                            || i.player_names.iter().any(|p| p.to_lowercase().contains(&q))
                    })
            })
            .cloned()
            .collect()
    }

    pub(super) fn servers_page(&mut self, ui: &mut Ui) {
        self.page_frame(ui, |app, ui| if app.servers.quick { app.quick_body(ui) } else { app.servers_body(ui) });
    }

    /// The update banner: a newer release is on GitHub.
    fn update_banner(&mut self, ui: &mut Ui) {
        let Some((m, l)) = self.newer() else { return };
        egui::Frame::NONE
            .fill(SELECTION().gamma_multiply(0.6))
            .stroke(Stroke::new(1.0, ACCENT()))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(18, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(text("↓", 16.0, ACCENT_TEXT()));
                    let what = match (m, l) {
                        (Some(m), Some(l)) => format!("ReVIved {m} and Launcher {l} are out"),
                        (Some(m), None) => format!("ReVIved {m} is out"),
                        (None, Some(l)) => format!("Launcher {l} is out"),
                        (None, None) => String::new(),
                    };
                    ui.label(strong(what, 15.0, INK()));
                    ui.label(text("on GitHub.", 15.0, SILVER()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pill_button(ui, "Update now", true).clicked() {
                            self.page = Page::Update;
                            self.start_install();
                        }
                        if ui.link(text("What's new", 14.5, ACCENT_TEXT())).clicked() {
                            self.page = Page::Update;
                        }
                    });
                });
            });
        ui.add_space(14.0);
    }

    fn servers_body(&mut self, ui: &mut Ui) {
        self.update_banner(ui);
        let (up, players) = self.servers.list.totals();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(strong("Servers", 34.0, INK()));
                let refreshed =
                    if self.servers.list.busy() { "asking the servers...".to_string() } else { format!("list refreshed {}", ago(self.servers.list.updated)) };
                ui.label(text(
                    format!("{up} session{} open · {players} player{} · {refreshed}", if up == 1 { "" } else { "s" }, if players == 1 { "" } else { "s" }),
                    14.5,
                    MUTED(),
                ));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, "Join").clicked() {
                    let c = self.servers.code.clone();
                    self.join_code_or_address(&c);
                }
                field(ui, &mut self.servers.code, 170.0, "PALM-7Q4K or 26.x.x.x", false);
                ui.label(text("Invite code", 14.0, SILVER()));
                ui.label(text("|", 18.0, LINE()));
                if pill_button(ui, "Quick Join", true).clicked() {
                    self.servers.quick = true;
                }
            });
        });
        if let Some((c, n)) = &self.servers.note {
            status_line(ui, *c, n);
        }
        ui.add_space(8.0);
        let counts = {
            let e = &self.servers.list.entries;
            [
                e.len(),
                e.iter().filter(|l| self.is_favourite(&l.host, l.port)).count(),
                e.iter().filter(|l| l.source == Source::Recent).count(),
                e.iter().filter(|l| l.source == Source::Network).count(),
            ]
        };
        ui.horizontal(|ui| {
            for (i, name) in ["All", "Favourites", "Recent", "On my network"].iter().enumerate() {
                if chip(ui, self.servers.tab == i as u8, &format!("{name}  {}", counts[i])).clicked() {
                    self.servers.tab = i as u8;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for (k, name) in [(3, "Ping under 80"), (2, "No password"), (1, "My version"), (0, "Has space")] {
                    if chip(ui, self.servers.chips[k], name).clicked() {
                        self.servers.chips[k] = !self.servers.chips[k];
                    }
                }
                field(ui, &mut self.servers.search, 220.0, "Search servers, players, tags", false);
            });
        });
        ui.add_space(10.0);
        let shown = self.shown_servers();
        if self.servers.selected.is_none_or(|a| !shown.iter().any(|l| l.addr == a)) {
            self.servers.selected = shown.iter().find(|l| l.info.is_some()).map(|l| l.addr);
        }
        let selected = self.servers.selected.and_then(|a| shown.iter().find(|l| l.addr == a)).cloned();
        let mut join = None;
        let mut star = None;
        let mut pick = None;
        let mut refresh = false;
        let mut copy = None;
        columns!(ui, |ui| self.server_table(ui, &shown, &mut star, &mut pick, &mut join, &mut refresh), |ui| match &selected {
            Some(l) => self.quick_stats(ui, l, &mut join, &mut star, &mut copy),
            None => {
                panel(ui, |ui| {
                    kicker(ui, "Quick stats");
                    ui.label(text("Pick a server to see who's on it.", 14.5, MUTED()));
                    ui.add_space(8.0);
                    ui.label(text("No servers yet? Host one, or paste the host's address in the invite box above.", 13.5, FAINT()));
                });
            }
        },);
        if let Some(a) = pick {
            self.servers.selected = Some(a);
        }
        if let Some((h, p, n)) = star {
            self.toggle_favourite(&h, p, &n);
        }
        if refresh && !self.servers.list.busy() {
            self.refresh_servers();
        }
        if let Some(a) = copy {
            ui.ctx().copy_text(a);
            self.servers.note = Some((GOOD(), "Address copied: send it to a friend.".into()));
        }
        if let Some((h, p, n)) = join {
            self.join_server(&h, p, &n);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn server_table(
        &mut self,
        ui: &mut Ui,
        shown: &[Listed],
        star: &mut Option<(String, u16, String)>,
        pick: &mut Option<SocketAddr>,
        join: &mut Option<(String, u16, String)>,
        refresh: &mut bool,
    ) {
        let ours = self.mod_version();
        egui::Frame::NONE.fill(CARD()).stroke(Stroke::new(1.0, LINE())).corner_radius(CornerRadius::same(8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let w = ui.available_width();
            let cols = [42.0, w - 42.0 - 130.0 - 80.0 - 100.0 - 86.0, 130.0, 80.0, 100.0, 86.0];
            let (hrect, _) = ui.allocate_exact_size(egui::vec2(w, 38.0), Sense::hover());
            let mut x = hrect.left() + 14.0;
            for (i, h) in ["", "SERVER", "PLAYERS", "PING", "UP FOR", "VERSION"].iter().enumerate() {
                ui.painter().text(
                    egui::pos2(x + if i == 1 { 4.0 } else { 0.0 }, hrect.center().y),
                    Align2::LEFT_CENTER,
                    *h,
                    FontId::new(12.0, semibold()),
                    MUTED(),
                );
                x += cols[i];
            }
            ui.painter().hline(hrect.x_range(), hrect.bottom(), Stroke::new(1.0, LINE()));
            if shown.is_empty() {
                egui::Frame::NONE.inner_margin(Margin::symmetric(20, 22)).show(ui, |ui| {
                    ui.label(text(
                        if self.servers.list.updated.is_none() {
                            "Looking for servers on your network and your recent ones..."
                        } else {
                            "No servers here. Host one, or paste the host's address in the invite box."
                        },
                        14.5,
                        MUTED(),
                    ));
                });
            }
            for l in shown {
                let sel = self.servers.selected == Some(l.addr);
                let (row_rect, row) = ui.allocate_exact_size(egui::vec2(w, 58.0), Sense::click());
                let p = ui.painter().clone();
                if sel {
                    p.rect_filled(row_rect, CornerRadius::ZERO, SELECTION());
                    p.rect_filled(egui::Rect::from_min_size(row_rect.min, egui::vec2(3.0, row_rect.height())), CornerRadius::ZERO, NEON());
                } else if row.hovered() {
                    p.rect_filled(row_rect, CornerRadius::ZERO, HOVER());
                }
                let mut x = row_rect.left() + 14.0;
                let cy = row_rect.center().y;
                let fav = self.is_favourite(&l.host, l.port);
                let star_rect = egui::Rect::from_center_size(egui::pos2(x + 10.0, cy), egui::vec2(26.0, 26.0));
                let star_resp = ui.interact(star_rect, ui.scope_id().with(("star", l.addr)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                p.text(star_rect.center(), Align2::CENTER_CENTER, if fav { "★" } else { "☆" }, FontId::proportional(17.0), if fav { NEON() } else { FAINT() });
                x += cols[0];
                match &l.info {
                    Some(i) => {
                        let name = format!("{}{}", if i.password { "🔒 " } else { "" }, i.name);
                        p.text(egui::pos2(x + 4.0, cy - 9.0), Align2::LEFT_CENTER, name, FontId::new(15.0, semibold()), INK());
                        p.text(egui::pos2(x + 4.0, cy + 11.0), Align2::LEFT_CENTER, i.tags.join(" · "), FontId::proportional(12.5), MUTED());
                        x += cols[1];
                        p.text(
                            egui::pos2(x, cy - 8.0),
                            Align2::LEFT_CENTER,
                            format!("{} / {}", i.players, i.max_players),
                            FontId::proportional(14.0),
                            SILVER(),
                        );
                        let bar = egui::Rect::from_min_size(egui::pos2(x, cy + 6.0), egui::vec2(cols[2] - 30.0, 5.0));
                        p.rect_filled(bar, CornerRadius::same(3), LINE());
                        let mut f = bar;
                        f.set_width(bar.width() * (i.players as f32 / i.max_players.max(1) as f32).clamp(0.0, 1.0));
                        p.rect_filled(f, CornerRadius::same(3), NEON());
                        x += cols[2];
                        p.text(
                            egui::pos2(x, cy),
                            Align2::LEFT_CENTER,
                            l.ping_ms.map_or("?".into(), |m| format!("{m} ms")),
                            FontId::proportional(14.0),
                            ping_color(l.ping_ms),
                        );
                        x += cols[3];
                        p.text(egui::pos2(x, cy), Align2::LEFT_CENTER, servers::uptime(i.uptime_s), FontId::proportional(14.0), MUTED());
                        x += cols[4];
                        let same = ours == [0, 0, 0] || (i.version[0], i.version[1]) == (ours[0], ours[1]);
                        p.text(
                            egui::pos2(x, cy),
                            Align2::LEFT_CENTER,
                            update::version_text(i.version),
                            FontId::proportional(14.0),
                            if same { SILVER() } else { WARN() },
                        );
                    }
                    None => {
                        p.text(egui::pos2(x + 4.0, cy - 9.0), Align2::LEFT_CENTER, format!("{}:{}", l.host, l.port), FontId::new(15.0, semibold()), FAINT());
                        p.text(
                            egui::pos2(x + 4.0, cy + 11.0),
                            Align2::LEFT_CENTER,
                            "not answering (offline, or older than 0.0.79)",
                            FontId::proportional(12.5),
                            FAINT(),
                        );
                    }
                }
                p.hline(row_rect.x_range(), row_rect.bottom(), Stroke::new(1.0, LINE()));
                if star_resp.clicked() {
                    *star = Some((l.host.clone(), l.port, l.info.as_ref().map(|i| i.name.clone()).unwrap_or_default()));
                } else if row.clicked() {
                    *pick = Some(l.addr);
                }
                if row.double_clicked() {
                    if let Some(i) = &l.info {
                        *join = Some((l.host.clone(), l.port, i.name.clone()));
                    }
                }
            }
            egui::Frame::NONE.inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if button(ui, "⟳  Refresh").clicked() {
                        *refresh = true;
                    }
                    ui.label(text(
                        if self.servers.list.busy() { "asking the servers...".into() } else { format!("Updated {}", ago(self.servers.list.updated)) },
                        14.0,
                        MUTED(),
                    ));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.checkbox(&mut self.servers.auto_refresh, text("Auto-refresh every 30 s", 14.0, SILVER()));
                    });
                });
            });
        });
    }

    fn quick_stats(
        &mut self,
        ui: &mut Ui,
        l: &Listed,
        join: &mut Option<(String, u16, String)>,
        star: &mut Option<(String, u16, String)>,
        copy: &mut Option<String>,
    ) {
        let Some(i) = l.info.clone() else {
            panel(ui, |ui| {
                kicker(ui, "Quick stats");
                ui.label(strong(format!("{}:{}", l.host, l.port), 20.0, INK()));
                ui.label(text("Not answering: the server is off, or it runs a ReVIved older than 0.0.79 (no status answers).", 14.0, MUTED()));
                ui.add_space(10.0);
                if big_button(ui, "JOIN ANYWAY", true, false).clicked() {
                    *join = Some((l.host.clone(), l.port, l.host.clone()));
                }
            });
            return;
        };
        let ours = self.mod_version();
        let fits = ours == [0, 0, 0] || (i.version[0], i.version[1]) == (ours[0], ours[1]);
        let peak = self.servers.peak.get(&l.addr).copied().unwrap_or(i.players);
        let fav = self.is_favourite(&l.host, l.port);
        panel(ui, |ui| {
            kicker(ui, "Quick stats");
            ui.label(strong(&i.name, 22.0, INK()));
            ui.label(text(format!("Hosted at {}:{} · {}", l.host, l.port, lobby::name(i.lobby)), 13.5, MUTED()));
            if !i.description.is_empty() {
                ui.add_space(6.0);
                egui::Frame::NONE
                    .fill(PAGE())
                    .stroke(Stroke::new(1.0, LINE()))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(text(format!("\u{201C}{}\u{201D}", i.description), 14.0, SILVER()));
                    });
            }
            ui.add_space(8.0);
            let half = (ui.available_width() - 8.0) / 2.0;
            ui.horizontal(|ui| {
                let range = match (l.ping_low, l.ping_high) {
                    (Some(a), Some(b)) if a != b => format!("{a} to {b} ms"),
                    _ => String::new(),
                };
                tile(ui, "Ping", &l.ping_ms.map_or("?".into(), |p| format!("{p} ms")), &range, half);
                tile(ui, "Players connected", &format!("{} / {}", i.players, i.max_players), &format!("peak {peak} today"), half);
            });
            ui.horizontal(|ui| {
                tile(ui, "Server up for", &servers::uptime(i.uptime_s), "", half);
                tile(
                    ui,
                    "World sync",
                    if i.ambient { "On" } else { "Off" },
                    if i.ambient { "traffic, parked cars, people" } else { "each game has its own" },
                    half,
                );
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(text("In the session", 13.5, MUTED()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(text(format!("PvP {}", PVP_RULES.get(i.pvp as usize).copied().unwrap_or("?")), 13.5, MUTED()));
                });
            });
            egui::Frame::NONE.fill(PAGE()).stroke(Stroke::new(1.0, LINE())).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(10, 8)).show(
                ui,
                |ui| {
                    ui.set_width(ui.available_width());
                    if i.player_names.is_empty() {
                        ui.label(text("Nobody yet: be the first.", 13.5, FAINT()));
                    }
                    for n in &i.player_names {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 11.0, SELECTION());
                            ui.painter().text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                n.chars().next().unwrap_or('?').to_uppercase().to_string(),
                                FontId::new(12.0, semibold()),
                                ACCENT_TEXT(),
                            );
                            ui.label(text(n, 14.0, INK()));
                        });
                    }
                },
            );
            ui.add_space(6.0);
            if fits {
                status_line(ui, GOOD(), &format!("Version {}: your mod can join.", update::version_text(i.version)));
            } else {
                status_line(ui, WARN(), &format!("Server runs {}, you have {}: update first.", update::version_text(i.version), update::version_text(ours)));
            }
            if i.password {
                ui.label(text("It has a password: type it on the Join page.", 13.0, MUTED()));
            }
            ui.add_space(6.0);
            let room = i.players < i.max_players;
            if big_button(ui, "JOIN", fits && room, true).clicked() && fits && room {
                *join = Some((l.host.clone(), l.port, i.name.clone()));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if sized_button(ui, if fav { "★ Favourite" } else { "☆ Favourite" }, 130.0, true, false).clicked() {
                    *star = Some((l.host.clone(), l.port, i.name.clone()));
                }
                if sized_button(ui, "Copy address", 150.0, true, false).clicked() {
                    *copy = Some(format!("{}:{}", l.host, l.port));
                }
            });
        });
    }

    fn quick_body(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.link(text("Servers", 14.5, ACCENT_TEXT())).clicked() {
                self.servers.quick = false;
            }
            ui.label(text("/  Quick Join", 14.5, MUTED()));
        });
        ui.label(strong("Quick Join", 34.0, INK()));
        ui.label(text("Pick how close and how busy you want it. The launcher checks every server it knows and picks the best one for you.", 14.5, MUTED()));
        ui.add_space(12.0);
        let picks: Vec<(Listed, String)> =
            servers::quick_join(&self.servers.list.entries, &self.s.quick, self.mod_version()).into_iter().take(5).map(|(l, why)| (l.clone(), why)).collect();
        let total = self.servers.list.entries.iter().filter(|l| l.info.is_some()).count();
        if self.sessions_at.is_none() {
            self.sessions = sessions::list();
            self.sessions_at = Some(Instant::now());
        }
        let last = self.sessions.first().map(|s| (s.meta.host.clone(), s.meta.port, super::when(s.started().max(0) as u64), super::session_line(s)));
        let mut join = None;
        let mut find = false;
        let mut host = false;
        columns!(
            ui,
            |ui| {
                panel(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_sized([110.0, 34.0], egui::Label::new(strong("Ping up to", 15.0, INK())));
                        for (ms, label) in [(50, "50 ms"), (80, "80 ms"), (150, "150 ms"), (9999, "Any")] {
                            if chip(ui, self.s.quick.max_ping_ms == ms, label).clicked() {
                                self.s.quick.max_ping_ms = ms;
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add_sized([110.0, 34.0], egui::Label::new(strong("Player count", 15.0, INK())));
                        for (n, label) in [(0u8, "Any"), (1, "Someone on"), (3, "3 or more"), (6, "Busy (6+)")] {
                            if chip(ui, self.s.quick.min_players == n, label).clicked() {
                                self.s.quick.min_players = n;
                            }
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let mine = if self.mod_version() == [0, 0, 0] { "mod not found".to_string() } else { update::version_text(self.mod_version()) };
                        ui.checkbox(&mut self.s.quick.same_version_only, text(format!("Only my version ({})", mine), 14.5, INK()));
                        ui.checkbox(&mut self.s.quick.no_password, text("Skip servers with a password", 14.5, INK()));
                        ui.add_enabled_ui(false, |ui| {
                            let mut f = false;
                            ui.checkbox(&mut f, text("Friends first", 14.5, MUTED()))
                                .on_disabled_hover_text("Comes with friends and presence (Phase 2, P2.9).");
                        });
                    });
                    ui.add_space(8.0);
                    if big_button(ui, "FIND A SESSION", true, true).clicked() {
                        find = true;
                    }
                });
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.label(strong("Best matches", 20.0, INK()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(text(format!("{} of {total} sessions fit · checked {}", picks.len(), ago(self.servers.list.updated)), 13.5, MUTED()));
                    });
                });
                if picks.is_empty() {
                    ui.label(text("Nothing fits these limits. Raise the ping, lower the players, or host your own.", 14.5, MUTED()));
                }
                for (k, (l, why)) in picks.iter().enumerate() {
                    let Some(i) = &l.info else { continue };
                    panel(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(strong(&i.name, 17.0, INK()));
                            if k == 0 {
                                egui::Frame::NONE.fill(NEON()).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(8, 2)).show(ui, |ui| {
                                    ui.label(RichText::new("BEST MATCH").size(11.5).family(semibold()).color(PAGE()));
                                });
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if sized_button_h(ui, "Join", 100.0, 40.0, true, k == 0).clicked() {
                                    join = Some((l.host.clone(), l.port, i.name.clone()));
                                }
                            });
                        });
                        ui.label(text(why, 13.5, MUTED()));
                        ui.horizontal(|ui| {
                            for (lab, v) in [
                                ("Ping", l.ping_ms.map_or("?".into(), |p| format!("{p} ms"))),
                                ("Players", format!("{} / {}", i.players, i.max_players)),
                                ("Up for", servers::uptime(i.uptime_s)),
                            ] {
                                ui.vertical(|ui| {
                                    ui.label(text(lab, 12.5, MUTED()));
                                    ui.label(strong(v, 18.0, INK()));
                                });
                                ui.add_space(24.0);
                            }
                        });
                    });
                    ui.add_space(8.0);
                }
            },
            |ui| {
                panel(ui, |ui| {
                    ui.label(strong("Join a friend", 18.0, INK()));
                    ui.label(text("Paste the invite code or the address your friend sent you.", 14.0, MUTED()));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        field(ui, &mut self.servers.code, ui.available_width() - 74.0, "PALM-7Q4K or 26.x.x.x", false);
                        if sized_button_h(ui, "Join", 64.0, 40.0, true, true).clicked() {
                            join = Some((String::new(), 0, self.servers.code.clone()));
                        }
                    });
                    if let Some((c, n)) = &self.servers.note {
                        status_line(ui, *c, n);
                    }
                });
                ui.add_space(12.0);
                panel(ui, |ui| {
                    ui.label(strong("Nothing that fits?", 18.0, INK()));
                    ui.label(text(
                        "Host your own in one click. Friends join with your address now, and with an invite code once the code service runs.",
                        14.0,
                        MUTED(),
                    ));
                    ui.add_space(6.0);
                    if sized_button_h(ui, "Host a session", ui.available_width(), 40.0, true, false).clicked() {
                        host = true;
                    }
                });
                ui.add_space(12.0);
                if let Some((h, p, when, line)) = &last {
                    panel(ui, |ui| {
                        ui.label(strong("Your last session", 18.0, INK()));
                        ui.label(text(format!("{h}:{p} · {when}"), 14.0, SILVER()));
                        ui.label(text(line, 13.0, MUTED()));
                        if !h.is_empty() && *p != 0 && ui.link(text("Back to that server", 14.0, ACCENT_TEXT())).clicked() {
                            join = Some((h.clone(), *p, h.clone()));
                        }
                    });
                }
            },
        );
        if find {
            self.refresh_servers();
        }
        if host {
            self.page = Page::Host;
        }
        match join {
            Some((h, 0, code)) if h.is_empty() => self.join_code_or_address(&code),
            Some((h, p, n)) => self.join_server(&h, p, &n),
            None => {}
        }
    }

    // ---------- Host ----------

    pub(super) fn host3_page(&mut self, ui: &mut Ui) {
        self.page_frame(ui, |app, ui| app.host3_body(ui));
    }

    fn host3_body(&mut self, ui: &mut Ui) {
        let running = self.server.is_some();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(strong("Host a server", 34.0, INK()));
                ui.label(text("Set how your server shows up, who can join, and the world you play in.", 14.5, MUTED()));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::Frame::NONE.stroke(Stroke::new(1.0, EDGE())).corner_radius(CornerRadius::same(16)).inner_margin(Margin::symmetric(12, 6)).show(
                    ui,
                    |ui| {
                        ui.horizontal(|ui| {
                            let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), Sense::hover());
                            ui.painter().circle_filled(dot.center(), 4.0, if running { GOOD() } else { FAINT() });
                            ui.label(text(if running { "Running" } else { "Not running" }, 14.0, SILVER()));
                        });
                    },
                );
            });
        });
        ui.add_space(12.0);
        let mut join = None;
        columns!(ui, |ui| self.host_left(ui, running), |ui| self.host_right(ui, running, &mut join));
        if let Some((h, p, n)) = join {
            if self.s.hosting.splitscreen {
                self.play_split_here(&h, p, &n);
            } else {
                // The card is off: one game joins (don't carry over a split screen set on the Join page).
                self.s.split.on = false;
                self.join_server(&h, p, &n);
            }
            return;
        }
        if running || !self.server_lines.is_empty() {
            section(ui, "Server output", "");
            egui::Frame::NONE.fill(FIELD()).stroke(Stroke::new(1.0, EDGE())).corner_radius(CornerRadius::same(4)).inner_margin(Margin::symmetric(14, 10)).show(
                ui,
                |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical().max_height(260.0).stick_to_bottom(true).show(ui, |ui| {
                        for l in &self.server_lines {
                            ui.label(RichText::new(l).family(FontFamily::Monospace).size(12.5).color(SILVER()));
                        }
                    });
                },
            );
        }
    }

    fn host_left(&mut self, ui: &mut Ui, running: bool) {
        use revived_proto::info::{MAX_DESCRIPTION, MAX_SERVER_NAME, MAX_TAGS};
        panel(ui, |ui| {
            ui.label(strong("Server listing", 20.0, INK()));
            ui.label(text("What players see in the Servers list and in Quick stats. Changes apply when the server starts.", 13.5, MUTED()));
            ui.add_space(8.0);
            ui.add_enabled_ui(!running, |ui| {
                ui.horizontal(|ui| {
                    ui.label(strong("Server name", 14.5, INK()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(text(format!("{} / {MAX_SERVER_NAME}", self.s.hosting.name.chars().count()), 12.5, MUTED()))
                    });
                });
                if field(ui, &mut self.s.hosting.name, ui.available_width(), "My ReVIvedMP server", false).changed() {
                    self.s.hosting.name = self.s.hosting.name.chars().take(MAX_SERVER_NAME).collect();
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(strong("Server description", 14.5, INK()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(text(format!("{} / {MAX_DESCRIPTION}", self.s.hosting.description.chars().count()), 12.5, MUTED()))
                    });
                });
                if ui
                    .add(
                        egui::TextEdit::multiline(&mut self.s.hosting.description)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY)
                            .hint_text("What players can expect"),
                    )
                    .changed()
                {
                    self.s.hosting.description = self.s.hosting.description.chars().take(MAX_DESCRIPTION).collect();
                }
                ui.add_space(6.0);
                let tags = host::tags(&self.s.hosting.tags);
                ui.horizontal(|ui| {
                    ui.label(strong("Tags", 14.5, INK()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(text(format!("{} / {MAX_TAGS}", tags.len()), 12.5, MUTED())));
                });
                egui::Frame::NONE
                    .fill(FIELD())
                    .stroke(Stroke::new(1.0, EDGE()))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            let mut remove = None;
                            for (k, t) in tags.iter().enumerate() {
                                if chip(ui, true, &format!("{t}  ×")).on_hover_text("Remove").clicked() {
                                    remove = Some(k);
                                }
                            }
                            if let Some(k) = remove {
                                let mut t = tags.clone();
                                t.remove(k);
                                self.s.hosting.tags = t.join(", ");
                            }
                            if tags.len() < MAX_TAGS {
                                let r = ui.add(
                                    egui::TextEdit::singleline(&mut self.servers.tag_input)
                                        .desired_width(180.0)
                                        .hint_text("Type a tag, press Enter")
                                        .frame(egui::Frame::NONE),
                                );
                                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                let add = chip(ui, false, "+ Add").clicked() || enter;
                                if add && !self.servers.tag_input.trim().is_empty() {
                                    let mut t = tags.clone();
                                    t.push(self.servers.tag_input.trim().to_string());
                                    self.s.hosting.tags = host::tags(&t.join(",")).join(", ");
                                    self.servers.tag_input.clear();
                                }
                            }
                        });
                    });
                ui.label(text(
                    "Make up your own; there's no fixed list. Up to 5 tags, 20 characters each. Players can search and filter by them.",
                    12.5,
                    MUTED(),
                ));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(strong("Max players", 14.5, INK()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(text("2 to 16", 12.5, MUTED())));
                });
                ui.horizontal(|ui| {
                    if sized_button_h(ui, "−", 40.0, 40.0, self.s.hosting.max_players > 2, false).clicked() {
                        self.s.hosting.max_players = self.s.hosting.max_players.saturating_sub(1).max(2);
                    }
                    ui.label(strong(format!("{}", self.s.hosting.max_players), 20.0, INK()));
                    if sized_button_h(ui, "+", 40.0, 40.0, self.s.hosting.max_players < 16, false).clicked() {
                        self.s.hosting.max_players = (self.s.hosting.max_players + 1).min(16);
                    }
                    ui.spacing_mut().slider_width = ui.available_width() - 8.0;
                    ui.add(egui::Slider::new(&mut self.s.hosting.max_players, 2..=16).show_value(false));
                });
                ui.label(text("Up to 16 players for now; up to 64 once bigger sessions are measured (P2.12).", 12.5, MUTED()));
                ui.add_space(8.0);
                ui.label(strong("Welcome message", 14.5, INK()));
                field(ui, &mut self.s.hosting.motd, ui.available_width(), "ReVIved session", false);
            });
        });
        ui.add_space(14.0);
        panel(ui, |ui| {
            ui.label(strong("Lobby type", 20.0, INK()));
            ui.label(text("Who can see your server, and how they get in.", 13.5, MUTED()));
            ui.add_space(8.0);
            let w = (ui.available_width() - 16.0) / 3.0;
            ui.horizontal(|ui| {
                for (key, label, note, ready) in [
                    ("public", "Public", "Listed for everyone", false),
                    ("private", "Private", "Join code only", false),
                    ("local", "Local / VPN", "Your network or a VPN", true),
                ] {
                    let on = self.s.hosting.lobby == key;
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 66.0), if ready && !running { Sense::click() } else { Sense::hover() });
                    let p = ui.painter();
                    p.rect_filled(rect, CornerRadius::same(6), if on { SELECTION() } else { PAGE() });
                    p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, if on { ACCENT_TEXT() } else { EDGE() }), StrokeKind::Inside);
                    p.text(
                        rect.left_top() + egui::vec2(14.0, 20.0),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::new(15.0, semibold()),
                        if ready { INK() } else { FAINT() },
                    );
                    p.text(
                        rect.left_top() + egui::vec2(14.0, 44.0),
                        Align2::LEFT_CENTER,
                        if ready { note } else { "coming with Phase 2" },
                        FontId::proportional(12.5),
                        MUTED(),
                    );
                    let resp =
                        if ready { resp } else { resp.on_hover_text("Needs the list and code services (Phase 2, P2.4 to P2.6), which aren't running yet.") };
                    if resp.clicked() {
                        self.s.hosting.lobby = key.into();
                    }
                }
            });
            ui.add_space(10.0);
            ui.add_enabled_ui(!running, |ui| {
                egui::Frame::NONE.stroke(Stroke::new(1.0, LINE())).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(14, 12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(strong("Require a password", 14.5, INK()));
                    ui.label(text("Players type it on the Join page. Never saved.", 12.5, MUTED()));
                    field(ui, &mut self.s.hosting.password, 260.0, "no password", true);
                });
                ui.add_space(8.0);
                egui::Frame::NONE.stroke(Stroke::new(1.0, LINE())).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(14, 12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.add_sized([80.0, 30.0], egui::Label::new(strong("Network", 14.5, INK())));
                        let label = self
                            .addresses
                            .iter()
                            .find(|(ip, _, _)| ip.to_string() == self.s.hosting.bind)
                            .map(|(ip, name, vpn)| format!("{ip}  ·  {}", vpn.map(str::to_string).unwrap_or_else(|| name.clone())))
                            .unwrap_or_else(|| if self.s.hosting.bind.is_empty() { "Choose a network".into() } else { self.s.hosting.bind.clone() });
                        egui::ComboBox::from_id_salt("bind3").width(ui.available_width() - 110.0).selected_text(text(label, 14.5, INK())).show_ui(ui, |ui| {
                            for (ip, name, vpn) in &self.addresses {
                                let l = format!("{ip}  ·  {}", vpn.map(str::to_string).unwrap_or_else(|| name.clone()));
                                ui.selectable_value(&mut self.s.hosting.bind, ip.to_string(), l);
                            }
                            ui.selectable_value(&mut self.s.hosting.bind, "0.0.0.0".to_string(), "0.0.0.0  ·  every network on this PC");
                        });
                        let mut port = self.s.hosting.port.to_string();
                        if field(ui, &mut port, 90.0, "7777", false).changed() {
                            self.s.hosting.port = port.trim().parse().unwrap_or(0);
                        }
                    });
                    ui.label(text(
                        "Not in the server list. Players on the same network as you (your home LAN, or a VPN you share such as Radmin VPN, Hamachi, Tailscale or ZeroTier) join with your address.",
                        12.5,
                        MUTED(),
                    ));
                    ui.horizontal(|ui| {
                        link(ui, "Radmin VPN", RADMIN_URL);
                        link(ui, "Hamachi", HAMACHI_URL);
                    });
                });
            });
        });
        ui.add_space(14.0);
        panel(ui, |ui| {
            ui.label(strong("World", 20.0, INK()));
            ui.add_space(6.0);
            ui.add_enabled_ui(!running, |ui| {
                ui.checkbox(&mut self.s.hosting.world_sync, text("Sync traffic, parked cars and people on foot", 14.5, INK()));
                ui.label(text("One player's game (the first to join) supplies the traffic and pedestrians everyone sees; a wanted player supplies their area while it lasts.", 12.5, MUTED()));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_sized([50.0, 30.0], egui::Label::new(strong("PvP", 14.5, INK())));
                    for (rule, label) in [("off", "Off"), ("opt-in", "Opt-in"), ("on", "On"), ("teams", "Teams")] {
                        if chip(ui, self.s.hosting.pvp == rule, label).clicked() {
                            self.s.hosting.pvp = rule.into();
                        }
                    }
                });
                ui.label(text("Off: nobody can hurt another player. Opt-in: everyone starts passive. On: PvP for everyone (/passive to opt out). Teams: no hurting your own team.", 12.5, MUTED()));
            });
            ui.add_space(6.0);
            ui.label(text("Everyone plays from their own save (chosen on the Join page); world sync shares the people and cars.", 12.5, FAINT()));
        });
        ui.add_space(14.0);
        panel(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(strong("Splitscreen", 20.0, INK()));
                    ui.label(text("Play with a second person on this PC. Player 2 uses a controller.", 13.0, MUTED()));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_enabled_ui(!running, |ui| {
                        switch(ui, &mut self.s.hosting.splitscreen).on_hover_text("Splitscreen");
                    });
                });
            });
            if self.s.hosting.splitscreen {
                ui.add_space(10.0);
                ui.add_enabled_ui(!running, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_sized([120.0, 30.0], egui::Label::new(strong("Layout", 14.5, INK())));
                        for l in split::Layout::ALL {
                            if chip(ui, self.s.hosting.split_layout == l, l.label()).clicked() {
                                self.s.hosting.split_layout = l;
                            }
                        }
                    });
                });
                ui.add_space(6.0);
                ui.label(text(
                    format!("Both players count toward max players: 2 of {} places go to this PC.", self.s.hosting.max_players),
                    13.0,
                    MUTED(),
                ));
                ui.label(text(
                    format!(
                        "Player 2 plays as {} on {}. Change the name or controllers on the Join page.",
                        self.s.split.name2_or(&self.s.name),
                        self.s.split.control2.label()
                    ),
                    12.5,
                    FAINT(),
                ));
            }
        });
    }

    fn host_right(&mut self, ui: &mut Ui, running: bool, join: &mut Option<(String, u16, String)>) {
        let h = self.s.hosting.clone();
        panel(ui, |ui| {
            kicker(ui, "How it looks in the server list");
            ui.add_space(6.0);
            egui::Frame::NONE.fill(PAGE()).stroke(Stroke::new(1.0, LINE())).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(12, 10)).show(
                ui,
                |ui| {
                    ui.set_width(ui.available_width());
                    let name = if h.name.trim().is_empty() {
                        "ReVIvedMP server".to_string()
                    } else {
                        revived_proto::info::clean(&h.name, revived_proto::info::MAX_SERVER_NAME)
                    };
                    ui.horizontal(|ui| {
                        ui.label(strong(format!("{}{name}", if h.password.is_empty() { "" } else { "🔒 " }), 15.5, INK()));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(text(format!("0 / {}", h.max_players), 13.5, SILVER())));
                    });
                    ui.label(text(host::tags(&h.tags).join(" · "), 13.0, MUTED()));
                    if !h.description.trim().is_empty() {
                        ui.label(text(format!("\u{201C}{}\u{201D}", revived_proto::info::clean(&h.description, 120)), 13.0, SILVER()));
                    }
                    let lobby = match h.lobby.as_str() {
                        "public" => "Public",
                        "private" => "Private",
                        _ => "Local / VPN",
                    };
                    ui.label(text(format!("Hosted by you · {lobby} · PvP {}", h.pvp), 12.5, MUTED()));
                },
            );
        });
        ui.add_space(12.0);
        panel(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(strong("Join code", 16.0, INK()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        let _ = ui.link(text("New code", 13.5, FAINT()));
                    });
                });
            });
            let addr = if h.bind.is_empty() || h.bind == "0.0.0.0" { format!("(choose a network):{}", h.port) } else { format!("{}:{}", h.bind, h.port) };
            ui.horizontal(|ui| {
                egui::Frame::NONE
                    .fill(FIELD())
                    .stroke(Stroke::new(1.0, EDGE()))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width() - 104.0);
                        ui.add(egui::Label::new(RichText::new(&addr).family(FontFamily::Monospace).size(15.0).color(INK())).truncate());
                    });
                if sized_button_h(ui, "Copy", 70.0, 40.0, !h.bind.is_empty() && h.bind != "0.0.0.0", false).clicked() {
                    ui.ctx().copy_text(addr.clone());
                    self.server_note = Some((GOOD(), "Address copied: send it to your friends.".into()));
                }
            });
            ui.label(text("Local / VPN servers are joined by this address. Short invite codes come with the code service (P2.4).", 12.5, MUTED()));
        });
        ui.add_space(12.0);
        let problems = host::check(&self.s.hosting, self.server_exe.as_deref());
        if running {
            if sized_button(ui, "STOP SERVER", ui.available_width(), true, false).clicked() {
                if let Some(mut s) = self.server.take() {
                    s.stop();
                }
                self.split_server = false;
                self.server_note = Some((MUTED(), "Server stopped.".into()));
            }
            ui.add_space(6.0);
            let label = if h.splitscreen { "Play on this PC (2 players)" } else { "Join my server" };
            if sized_button(ui, label, ui.available_width(), true, true).clicked() {
                let host = if self.server_bind.is_empty() || self.server_bind == "0.0.0.0" { "127.0.0.1".to_string() } else { self.server_bind.clone() };
                self.password = self.s.hosting.password.clone();
                let name = if h.name.is_empty() { "your server".to_string() } else { h.name.clone() };
                *join = Some((host, self.s.hosting.port, name));
            }
        } else if sized_button(ui, "START SERVER", ui.available_width(), problems.is_empty(), true).clicked() && problems.is_empty() {
            if let Some(exe) = self.server_exe.clone() {
                match host::Server::start(&exe, &self.s.hosting) {
                    Ok(s) => {
                        self.server_bind = self.s.hosting.bind.clone();
                        self.split_server = false;
                        self.server_note = Some((
                            GOOD(),
                            format!(
                                "Running. Friends join with {}:{}{}. Windows may ask to let revived-server.exe through the firewall: allow it on Private networks.",
                                self.s.hosting.bind,
                                self.s.hosting.port,
                                if self.s.hosting.password.is_empty() { "" } else { " and the password" }
                            ),
                        ));
                        self.server_lines.clear();
                        self.server = Some(s);
                        self.servers.list.updated = None; // list it at once
                    }
                    Err(e) => self.server_note = Some((BAD(), format!("Couldn't start the server: {e}"))),
                }
            }
        }
        if !running {
            for p in &problems {
                status_line(ui, WARN(), p);
            }
        }
        if let Some((c, n)) = &self.server_note {
            status_line(ui, *c, n);
        }
        ui.add_space(8.0);
        ui.add_enabled_ui(!running, |ui| {
            ui.horizontal(|ui| {
                let mut all: Vec<Preset> = host::builtin_presets(&self.s.hosting);
                all.extend(self.s.host_presets.iter().cloned());
                egui::ComboBox::from_id_salt("presets3").width(150.0).selected_text(text("Load preset", 14.0, INK())).show_ui(ui, |ui| {
                    for p in &all {
                        let summary = format!(
                            "{} · PvP {} · {} tags{}",
                            p.name,
                            p.settings.pvp,
                            host::tags(&p.settings.tags).len(),
                            if p.settings.splitscreen { format!(" · splitscreen {}", p.settings.split_layout.label().to_lowercase()) } else { String::new() }
                        );
                        if ui.selectable_label(false, summary).clicked() {
                            let keep = (self.s.hosting.bind.clone(), self.s.hosting.port, self.s.hosting.password.clone());
                            self.s.hosting = p.settings.clone();
                            (self.s.hosting.bind, self.s.hosting.port, self.s.hosting.password) = keep;
                            self.server_note = Some((GOOD(), format!("Loaded preset {}.", p.name)));
                        }
                    }
                });
                field(ui, &mut self.servers.preset_name, 86.0, "Name", false);
                if button(ui, "Save").clicked() {
                    let name = self.servers.preset_name.trim().to_string();
                    if name.is_empty() {
                        self.server_note = Some((WARN(), "Give the preset a name first.".into()));
                    } else {
                        let mut settings = self.s.hosting.clone();
                        settings.password.clear();
                        self.s.host_presets.retain(|p| p.name != name);
                        self.s.host_presets.push(Preset { name: name.clone(), settings });
                        self.servers.preset_name.clear();
                        self.server_note = Some((GOOD(), format!("Preset {name} saved; find it under Load preset. The password isn't saved.")));
                    }
                }
            });
        });
    }

    // ---------- Settings ----------

    pub(super) fn settings_page(&mut self, ui: &mut Ui) {
        self.page_frame(ui, |app, ui| app.settings_body(ui));
    }

    fn settings_body(&mut self, ui: &mut Ui) {
        ui.label(strong("Settings", 34.0, INK()));
        ui.label(text("Saved on this PC. Nothing here is sent anywhere.", 14.5, MUTED()));
        ui.add_space(12.0);
        let w = ui.available_width();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(210.0);
                panel(ui, |ui| {
                    for (k, label) in ["Themes", "Game (larp)", "You", "Updates"].iter().enumerate() {
                        let on = self.servers.settings_tab == k as u8;
                        let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 38.0), Sense::click());
                        if on {
                            ui.painter().rect_filled(rect, CornerRadius::same(6), SELECTION());
                        } else if resp.hovered() {
                            ui.painter().rect_filled(rect, CornerRadius::same(6), HOVER());
                        }
                        ui.painter().text(
                            rect.left_center() + egui::vec2(12.0, 0.0),
                            Align2::LEFT_CENTER,
                            *label,
                            FontId::new(15.0, if on { semibold() } else { FontFamily::Proportional }),
                            if on { INK() } else { SILVER() },
                        );
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            self.servers.settings_tab = k as u8;
                        }
                    }
                });
            });
            ui.add_space(20.0);
            ui.vertical(|ui| {
                ui.set_width(w - 230.0);
                match self.servers.settings_tab {
                    1 => self.larp_body(ui),
                    2 => self.you_body(ui),
                    3 => self.update_settings(ui),
                    _ => self.themes_body(ui),
                }
            });
        });
    }

    fn you_body(&mut self, ui: &mut Ui) {
        panel(ui, |ui| {
            ui.label(strong("You", 20.0, INK()));
            ui.label(text("How the other players see you, and which console larp plays as.", 13.5, MUTED()));
            ui.add_space(6.0);
            row(ui, "Player name", "1 to 24 letters. Shown on your name tag, the player list and the kill feed.", |ui| {
                field(ui, &mut self.s.name, ui.available_width(), "Jason", false);
            });
            row(ui, "Console profile", self.s.console.hint(), |ui| {
                egui::ComboBox::from_id_salt("console3").width(ui.available_width() - 8.0).selected_text(text(self.s.console.label(), 15.0, INK())).show_ui(
                    ui,
                    |ui| {
                        for c in [Console::SeriesS, Console::SeriesX] {
                            ui.selectable_value(&mut self.s.console, c, c.label());
                        }
                    },
                );
            });
        });
    }

    /// Settings > Themes "Preview": a small launcher in the theme in use, with the servers you can see right now (or two
    /// made-up ones when there are none yet).
    fn theme_preview(&mut self, ui: &mut Ui) {
        let (_, players) = self.servers.list.totals();
        let mut rows: Vec<(String, String, String)> = self
            .servers
            .list
            .entries
            .iter()
            .filter_map(|l| l.info.as_ref().map(|i| (i.name.clone(), format!("{} / {}", i.players, i.max_players), l.ping_ms.map_or("?".into(), |p| format!("{p} ms")))))
            .take(3)
            .collect();
        if rows.is_empty() {
            rows = vec![("Vice City nights".into(), "6 / 16".into(), "18 ms".into()), ("Heist crew".into(), "4 / 16".into(), "81 ms".into())];
        }
        let label = theme::THEMES.iter().find(|t| t.0 == theme::current_name()).map_or("Original", |t| t.1);
        panel(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(strong("Preview", 20.0, INK()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(text(label, 13.5, MUTED())));
            });
            ui.add_space(8.0);
            egui::Frame::NONE.fill(PAGE()).stroke(Stroke::new(1.0, LINE())).corner_radius(CornerRadius::same(8)).inner_margin(Margin::same(14)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(strong("Re", 17.0, INK()));
                    ui.label(strong("VI", 17.0, NEON()));
                    ui.label(strong("vedMP", 17.0, INK()));
                    ui.add_space(18.0);
                    for (i, page) in ["Servers", "Host", "Settings"].into_iter().enumerate() {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(page.len() as f32 * 7.5 + 22.0, 26.0), Sense::hover());
                        if i == 0 {
                            ui.painter().rect_filled(r, CornerRadius::same(5), SELECTION());
                        }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, page, FontId::proportional(13.0), if i == 0 { INK() } else { SILVER() });
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(text(format!("{players} players online"), 12.5, MUTED())));
                });
                ui.add_space(8.0);
                egui::Frame::NONE.fill(SELECTION()).stroke(Stroke::new(1.0, ACCENT())).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(text("A new ReVIved is out on GitHub.", 13.0, INK()));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(96.0, 24.0), Sense::hover());
                            ui.painter().rect_filled(r, CornerRadius::same(5), FILL());
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, "Update now", FontId::new(12.5, semibold()), Color32::WHITE);
                            ui.label(RichText::new("What's new").size(12.5).color(ACCENT_TEXT()).underline());
                        });
                    });
                });
                ui.add_space(6.0);
                for (i, (name, count, ping)) in rows.iter().enumerate() {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), Sense::hover());
                    let p = ui.painter();
                    if i == 0 {
                        p.rect_filled(r, CornerRadius::same(4), SELECTION());
                        p.rect_filled(egui::Rect::from_min_size(r.min, egui::vec2(3.0, r.height())), CornerRadius::ZERO, NEON());
                    }
                    p.text(r.left_center() + egui::vec2(12.0, 0.0), Align2::LEFT_CENTER, if i == 0 { "★" } else { "☆" }, FontId::proportional(13.0), if i == 0 { NEON() } else { FAINT() });
                    p.text(r.left_center() + egui::vec2(32.0, 0.0), Align2::LEFT_CENTER, name, FontId::new(13.5, semibold()), INK());
                    p.text(r.right_center() - egui::vec2(90.0, 0.0), Align2::RIGHT_CENTER, count, FontId::proportional(13.0), SILVER());
                    p.text(r.right_center() - egui::vec2(12.0, 0.0), Align2::RIGHT_CENTER, ping, FontId::proportional(13.0), GOOD());
                }
            });
        });
    }

    fn themes_body(&mut self, ui: &mut Ui) {
        let current = self.s.theme.clone();
        let mut chosen = None;
        panel(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(strong("Themes", 20.0, INK()));
                    ui.label(text("Pick the colours you like. It applies right away and stays picked next time.", 13.5, MUTED()));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let label = theme::THEMES.iter().find(|t| t.0 == theme::current_name()).map_or("Original", |t| t.1);
                    ui.label(strong(label, 14.0, INK()));
                    ui.label(text("Using:", 14.0, MUTED()));
                });
            });
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                for (name, label, p) in theme::THEMES {
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(196.0, 168.0), Sense::click());
                    let painter = ui.painter();
                    let c = |v: [u8; 3]| Color32::from_rgb(v[0], v[1], v[2]);
                    let on = name == current;
                    painter.rect_filled(rect, CornerRadius::same(8), CARD());
                    painter.rect_stroke(
                        rect,
                        CornerRadius::same(8),
                        Stroke::new(
                            if on { 2.0 } else { 1.0 },
                            if on {
                                ACCENT_TEXT()
                            } else if resp.hovered() {
                                ACCENT()
                            } else {
                                LINE()
                            },
                        ),
                        StrokeKind::Inside,
                    );
                    // A small launcher in the theme's colours: the top bar, two server rows, JOIN and a link.
                    let win = egui::Rect::from_min_size(rect.min + egui::vec2(10.0, 10.0), egui::vec2(176.0, 100.0));
                    painter.rect_filled(win, CornerRadius::same(5), c(p.page));
                    painter.rect_stroke(win, CornerRadius::same(5), Stroke::new(1.0, c(p.line)), StrokeKind::Inside);
                    let t = |x: f32, y: f32, s: &str, size: f32, col: [u8; 3]| {
                        painter.text(win.min + egui::vec2(x, y), Align2::LEFT_CENTER, s, FontId::proportional(size), c(col));
                    };
                    t(8.0, 12.0, "Re", 11.0, p.ink);
                    t(22.0, 12.0, "VI", 11.0, p.neon);
                    t(34.0, 12.0, "vedMP", 11.0, p.ink);
                    t(112.0, 12.0, "3 servers up", 8.5, p.muted);
                    let row = egui::Rect::from_min_size(win.min + egui::vec2(6.0, 26.0), egui::vec2(164.0, 22.0));
                    painter.rect_filled(row, CornerRadius::same(3), c(p.selection));
                    painter.rect_filled(egui::Rect::from_min_size(row.min, egui::vec2(2.0, row.height())), CornerRadius::ZERO, c(p.neon));
                    t(12.0, 37.0, "★ Vice City nights", 9.5, p.ink);
                    t(132.0, 37.0, "6 / 16", 9.0, p.silver);
                    t(12.0, 60.0, "☆ Heist crew", 9.5, p.silver);
                    t(132.0, 60.0, "4 / 16", 9.0, p.muted);
                    let join = egui::Rect::from_min_size(win.min + egui::vec2(8.0, 74.0), egui::vec2(56.0, 18.0));
                    painter.rect_filled(join, CornerRadius::same(3), c(p.fill));
                    painter.text(join.center(), Align2::CENTER_CENTER, "JOIN", FontId::new(9.0, semibold()), Color32::WHITE);
                    t(74.0, 83.0, "What's new", 9.0, p.accent_text);
                    painter.text(
                        rect.left_top() + egui::vec2(14.0, 128.0),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::new(15.0, semibold()),
                        if on { INK() } else { SILVER() },
                    );
                    let badge = if on {
                        "Using"
                    } else if name == "original" {
                        "Default"
                    } else {
                        ""
                    };
                    painter.text(rect.right_top() + egui::vec2(-14.0, 128.0), Align2::RIGHT_CENTER, badge, FontId::proportional(12.0), ACCENT_TEXT());
                    let note = match name {
                        "original" => "Purple on black",
                        "slate" => "Lighter grey-blue",
                        "daylight" => "Light",
                        "leonida-dusk" => "Warm purple, pink buttons",
                        _ => "Dark grey, red for actions",
                    };
                    painter.text(rect.left_top() + egui::vec2(14.0, 150.0), Align2::LEFT_CENTER, note, FontId::proportional(12.0), MUTED());
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        chosen = Some(name);
                    }
                }
            });
            ui.add_space(8.0);
            ui.checkbox(&mut self.s.follow_windows, text("Follow Windows: use Daylight when Windows is in light mode, my pick when it's dark", 14.0, SILVER()));
        });
        ui.add_space(14.0);
        self.theme_preview(ui);
        if let Some(name) = chosen {
            self.s.theme = name.to_string();
            theme::set(name);
            apply_style(ui.ctx());
        }
        if !self.s.follow_windows && theme::current_name() != self.s.theme && self.shot.is_none() {
            theme::set(&self.s.theme.clone());
            apply_style(ui.ctx());
        }
    }

    // ---------- Update (P2.8) ----------

    /// The newest release's versions where they are newer than what's installed: (mod, launcher).
    fn newer(&self) -> Option<(Option<String>, Option<String>)> {
        let list = self.servers.up.releases.as_ref()?.as_ref().ok()?;
        let r = update::latest(list, self.s.update_test)?;
        let ours = self.mod_version();
        let m = r.mod_version().filter(|v| ours != [0, 0, 0] && *v > ours).map(update::version_text);
        let l = r.launcher_version().filter(|v| Some(*v) > update::parse_version(revived_launcher::VERSION)).map(update::version_text);
        (m.is_some() || l.is_some()).then_some((m, l))
    }

    fn check_updates(&mut self) {
        if self.servers.up.check_rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.servers.up.check_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(update::fetch_releases());
        });
    }

    fn update_tick(&mut self, ctx: &egui::Context) {
        if self.servers.up.checked.is_none() && self.s.update_check && (self.shot.is_none() || std::env::var_os("REVIVED_LAUNCHER_CHECK").is_some()) {
            self.servers.up.checked = Some(Instant::now());
            self.check_updates();
        }
        if let Some(rx) = &self.servers.up.check_rx {
            if let Ok(r) = rx.try_recv() {
                self.servers.up.check_rx = None;
                self.servers.up.checked = Some(Instant::now());
                self.servers.up.releases = Some(r);
                if self.s.update_auto && self.newer().is_some() && self.live.is_none() && self.server.is_none() {
                    self.start_install();
                }
                ctx.request_repaint();
            }
        }
        let mut done = None;
        if let Some(rx) = &self.servers.up.job {
            while let Ok(m) = rx.try_recv() {
                match m {
                    Step::At(s) => self.servers.up.step = s,
                    Step::Swap(p) => self.servers.up.swap = Some(p),
                    Step::Done(r) => done = Some(r),
                }
            }
        }
        if let Some(r) = done {
            self.servers.up.job = None;
            match r {
                Ok(t) => {
                    self.servers.up.step = 5;
                    self.servers.up.note = Some((GOOD(), t));
                    self.dll = join::find_dll(&self.release.join("mods"));
                }
                Err(e) => self.servers.up.note = Some((BAD(), e)),
            }
        }
    }

    /// Download, verify, back up, install: the mod, and the launcher when the release has a newer one (that one
    /// finishes when the launcher restarts).
    fn start_install(&mut self) {
        if self.servers.up.job.is_some() {
            return;
        }
        let Some(Ok(list)) = &self.servers.up.releases else {
            self.servers.up.note = Some((WARN(), "Check for updates first.".into()));
            return;
        };
        let Some(r) = update::latest(list, self.s.update_test).cloned() else {
            return;
        };
        if self.live.is_some() || self.server.is_some() {
            self.servers.up.note = Some((WARN(), "Close the game and stop your server first.".into()));
            return;
        }
        let Some(asset) = r.zip().cloned() else {
            self.servers.up.note = Some((BAD(), "That release has no Windows zip.".into()));
            return;
        };
        let home = self.release.clone();
        let current = update::version_text(self.mod_version());
        let exe = std::env::current_exe().ok();
        let new_launcher = r.launcher_version().is_some_and(|v| Some(v) > update::parse_version(revived_launcher::VERSION));
        let (tx, rx) = mpsc::channel();
        self.servers.up.job = Some(rx);
        self.servers.up.step = 0;
        self.servers.up.what = r.mod_version().map(update::version_text).unwrap_or_else(|| r.tag.clone());
        self.servers.up.note = None;
        std::thread::spawn(move || {
            let run = || -> Result<String, String> {
                let dl = config::dir().join("downloads").join(&asset.name);
                update::download(&asset.url, &dl)?;
                let _ = tx.send(Step::At(1));
                let sum = update::sha256_file(&dl).map_err(|e| e.to_string())?;
                if let Some(want) = &asset.sha256 {
                    if *want != sum {
                        return Err(format!("the download's SHA-256 ({}) doesn't match GitHub's ({}): not installed", &sum[..12], &want[..want.len().min(12)]));
                    }
                }
                let u = update::unpack(&dl)?;
                let mod_files = u.verified(update::is_mod_file)?;
                let _ = tx.send(Step::At(2));
                let versions = update::versions_dir();
                if current != "0.0.0" {
                    update::back_up(&home, &versions, "mod", &current, &update::is_mod_file).map_err(|e| e.to_string())?;
                }
                let _ = tx.send(Step::At(3));
                update::install_mod(&home, &mod_files).map_err(|e| e.to_string())?;
                let mut said = format!("Installed ReVIved {}.", update::version_text(r.mod_version().unwrap_or_default()));
                if new_launcher {
                    if let (Some(exe), Ok(l)) = (&exe, u.verified(update::is_launcher_file)) {
                        let _ = tx.send(Step::At(4));
                        if let Ok(old) = std::fs::read(exe) {
                            let keep = versions.join(format!("launcher-{}", revived_launcher::VERSION));
                            let _ = std::fs::create_dir_all(&keep);
                            let _ = std::fs::write(keep.join("ReVIved-Launcher.exe"), old);
                        }
                        for old in update::kept(&versions, "launcher").into_iter().skip(update::KEEP) {
                            let _ = std::fs::remove_dir_all(&old.dir);
                        }
                        let script = update::stage_launcher(exe, l[0].1).map_err(|e| e.to_string())?;
                        let _ = tx.send(Step::Swap(script));
                        said.push_str(" The new launcher takes over when you press Restart.");
                    }
                }
                Ok(said)
            };
            let _ = tx.send(Step::Done(run()));
        });
    }

    fn roll_back(&mut self, k: &Kept) {
        if self.live.is_some() || self.server.is_some() {
            self.servers.up.note = Some((WARN(), "Close the game and stop your server first.".into()));
            return;
        }
        let versions = update::versions_dir();
        if k.kind == "mod" {
            let current = update::version_text(self.mod_version());
            match update::roll_back_mod(&self.release, &versions, &current, k) {
                Ok(()) => {
                    self.dll = join::find_dll(&self.release.join("mods"));
                    self.servers.up.note = Some((GOOD(), format!("Mod rolled back to {}. {current} is kept, so you can undo this.", k.version)));
                }
                Err(e) => self.servers.up.note = Some((BAD(), format!("Roll back failed: {e}"))),
            }
        } else if let (Ok(exe), Ok(b)) = (std::env::current_exe(), std::fs::read(k.dir.join("ReVIved-Launcher.exe"))) {
            match update::stage_launcher(&exe, &b) {
                Ok(s) => {
                    self.servers.up.swap = Some(s);
                    self.servers.up.step = 4;
                    self.servers.up.note = Some((GOOD(), format!("Launcher {} is ready: press Restart to switch.", k.version)));
                }
                Err(e) => self.servers.up.note = Some((BAD(), format!("Roll back failed: {e}"))),
            }
        }
    }

    pub(super) fn update_page(&mut self, ui: &mut Ui) {
        self.page_frame(ui, |app, ui| app.update_body(ui));
    }

    fn update_body(&mut self, ui: &mut Ui) {
        ui.label(strong("Update", 34.0, INK()));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(text("Releases come from ", 14.5, MUTED()));
            link(ui, "GitHub", update::RELEASES_PAGE);
            ui.label(text(format!(". Your last {} versions of each are kept.", update::KEEP), 14.5, MUTED()));
        });
        ui.add_space(12.0);
        let latest = self.servers.up.releases.as_ref().and_then(|r| r.as_ref().ok()).and_then(|l| update::latest(l, self.s.update_test)).cloned();
        let mut install = false;
        let mut check = false;
        let mut restart = None;
        let mut pick: Option<Kept> = None;
        columns!(
            ui,
            |ui| {
                panel(ui, |ui| {
                    let ours = self.mod_version();
                    egui::Grid::new("versions").num_columns(3).min_col_width(140.0).spacing([30.0, 12.0]).show(ui, |ui| {
                        ui.label("");
                        ui.label(RichText::new("INSTALLED").size(12.0).color(MUTED()).family(semibold()));
                        ui.label(RichText::new("LATEST").size(12.0).color(MUTED()).family(semibold()));
                        ui.end_row();
                        let new = |ui: &mut Ui, have: Option<[u16; 3]>, got: Option<[u16; 3]>| {
                            ui.horizontal(|ui| match got {
                                Some(g) => {
                                    ui.label(strong(update::version_text(g), 15.0, INK()));
                                    if have.is_some_and(|h| g > h) {
                                        ui.label(RichText::new("NEW").size(11.5).family(semibold()).color(ACCENT_TEXT()));
                                    }
                                }
                                None => {
                                    ui.label(text(if latest.is_some() { "not in the notes" } else { "?" }, 14.0, MUTED()));
                                }
                            });
                        };
                        ui.label(strong("Mod", 15.0, INK()));
                        ui.label(text(if ours == [0, 0, 0] { "not found".into() } else { update::version_text(ours) }, 15.0, SILVER()));
                        new(ui, Some(ours), latest.as_ref().and_then(|r| r.mod_version()));
                        ui.end_row();
                        ui.label(strong("Launcher", 15.0, INK()));
                        ui.label(text(revived_launcher::VERSION, 15.0, SILVER()));
                        new(ui, update::parse_version(revived_launcher::VERSION), latest.as_ref().and_then(|r| r.launcher_version()));
                        ui.end_row();
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let checking = self.servers.up.check_rx.is_some();
                        if button(ui, if checking { "Checking..." } else { "Check now" }).clicked() && !checking {
                            check = true;
                        }
                        let when = match (&self.servers.up.releases, self.servers.up.checked) {
                            (Some(Err(e)), _) => e.clone(),
                            (_, Some(t)) if !checking => format!("checked {}", ago(Some(t))),
                            _ if checking => "asking GitHub...".into(),
                            _ => "not checked yet".into(),
                        };
                        ui.label(text(when, 13.5, MUTED()));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let can = self.newer().is_some() && self.servers.up.job.is_none();
                            if sized_button(ui, "Install", 120.0, can, true).clicked() && can {
                                install = true;
                            }
                        });
                    });
                });
                ui.add_space(14.0);
                if self.servers.up.job.is_some() || self.servers.up.step > 0 || self.servers.up.note.is_some() {
                    panel(ui, |ui| {
                        let step = self.servers.up.step;
                        ui.horizontal(|ui| {
                            let title = if step == 5 {
                                format!("Installed {}", self.servers.up.what)
                            } else if self.servers.up.job.is_some() {
                                format!("Installing {}", self.servers.up.what)
                            } else {
                                "Update".to_string()
                            };
                            ui.label(strong(title, 17.0, INK()));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(text(format!("{}%", step.min(5) * 20), 14.0, SILVER())));
                        });
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 5.0), Sense::hover());
                        ui.painter().rect_filled(rect, CornerRadius::same(3), LINE());
                        let mut f = rect;
                        f.set_width(rect.width() * (step.min(5) as f32 / 5.0));
                        ui.painter().rect_filled(f, CornerRadius::same(3), NEON());
                        ui.horizontal(|ui| {
                            for (k, s) in ["Download", "Verify", "Back up", "Install", "Restart"].iter().enumerate() {
                                let (mark, c) = if k < step {
                                    ("✓ ", GOOD())
                                } else if k == step && self.servers.up.job.is_some() {
                                    ("● ", INK())
                                } else {
                                    ("", MUTED())
                                };
                                ui.label(text(format!("{mark}{s}"), 13.5, c));
                            }
                            if let Some(script) = self.servers.up.swap.clone() {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if sized_button(ui, "Restart", 110.0, true, true).clicked() {
                                        restart = Some(script);
                                    }
                                });
                            }
                        });
                        if let Some((c, n)) = &self.servers.up.note {
                            status_line(ui, *c, n);
                        }
                    });
                    ui.add_space(14.0);
                }
                panel(ui, |ui| match &latest {
                    Some(r) => {
                        ui.label(strong(format!("What's new in {}", r.mod_version().map(update::version_text).unwrap_or_else(|| r.tag.clone())), 18.0, INK()));
                        ui.add_space(4.0);
                        for b in r.bullets(8) {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(text("•", 14.5, ACCENT_TEXT()));
                                ui.label(text(b, 14.5, SILVER()));
                            });
                        }
                        if !r.page.is_empty() {
                            link(ui, "Full notes on GitHub", &r.page.clone());
                        }
                    }
                    None => {
                        ui.label(strong("What's new", 18.0, INK()));
                        ui.label(text("Press Check now to read the newest release from GitHub.", 14.0, MUTED()));
                    }
                });
            },
            |ui| {
                panel(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(strong("Roll back", 18.0, INK()));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if chip(ui, self.servers.up.rollback_launcher, "Launcher").clicked() {
                                self.servers.up.rollback_launcher = true;
                            }
                            if chip(ui, !self.servers.up.rollback_launcher, "Mod").clicked() {
                                self.servers.up.rollback_launcher = false;
                            }
                        });
                    });
                    let kind = if self.servers.up.rollback_launcher { "launcher" } else { "mod" };
                    let current = if kind == "mod" { if self.mod_version() == [0, 0, 0] { "Mod not found".to_string() } else { update::version_text(self.mod_version()) } } else { revived_launcher::VERSION.to_string() };
                    egui::Frame::NONE
                        .fill(PAGE())
                        .stroke(Stroke::new(1.0, LINE()))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(strong(&current, 14.5, INK()));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(text("Installed", 12.5, GOOD())));
                            });
                            let kept = update::kept(&update::versions_dir(), kind);
                            if kept.iter().all(|k| k.version == current) {
                                ui.label(text("Nothing kept yet: each update keeps the version it replaces.", 12.5, MUTED()));
                            }
                            for k in kept.iter().filter(|k| k.version != current) {
                                ui.horizontal(|ui| {
                                    ui.label(text(&k.version, 14.0, SILVER()));
                                    let secs = k.when.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
                                    ui.label(text(super::when(secs), 12.0, MUTED()));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if sized_button(ui, "Roll back", 96.0, self.servers.up.job.is_none(), false).clicked() {
                                            pick = Some(k.clone());
                                        }
                                    });
                                });
                            }
                        });
                    ui.label(text("The mod and the launcher roll back separately.", 12.5, MUTED()));
                });
                ui.add_space(12.0);
                self.update_settings(ui);
                ui.add_space(12.0);
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 44.0), Sense::click());
                ui.painter().rect_filled(rect, CornerRadius::same(8), if resp.hovered() { DISCORD.gamma_multiply(0.85) } else { DISCORD });
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, "Release chat on Discord", FontId::new(15.0, semibold()), Color32::WHITE);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    open_url(DISCORD_URL);
                }
            },
        );
        if check {
            self.check_updates();
        }
        if install {
            self.start_install();
        }
        if let Some(k) = pick {
            self.roll_back(&k);
        }
        if let Some(script) = restart {
            update::run_swap(&script);
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn update_settings(&mut self, ui: &mut Ui) {
        panel(ui, |ui| {
            ui.label(strong("Update settings", 18.0, INK()));
            ui.add_space(4.0);
            ui.checkbox(&mut self.s.update_check, text("Check GitHub on start", 14.5, SILVER()));
            ui.checkbox(&mut self.s.update_auto, text("Install without asking", 14.5, SILVER()));
            ui.horizontal(|ui| {
                ui.label(text("Channel", 14.5, SILVER()));
                if chip(ui, !self.s.update_test, "Stable").clicked() {
                    self.s.update_test = false;
                }
                if chip(ui, self.s.update_test, "Test builds").clicked() {
                    self.s.update_test = true;
                }
            });
            ui.label(text("Checking asks api.github.com for the release list; nothing about you is sent.", 12.0, MUTED()));
        });
    }

    // ---------- Info ----------

    pub(super) fn info_page(&mut self, ui: &mut Ui) {
        self.page_frame(ui, |app, ui| app.info_body(ui));
    }

    fn info_body(&mut self, ui: &mut Ui) {
        ui.label(strong("Info", 34.0, INK()));
        ui.label(text("Where ReVIvedMP lives, who made it, what it's built on, and the fine print.", 14.5, MUTED()));
        ui.add_space(12.0);
        let w = (ui.available_width() - 40.0) / 3.0;
        let link_card = |ui: &mut Ui, title: &str, sub: &str, url: &str| {
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 62.0), Sense::click());
            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::same(6), if resp.hovered() { HOVER() } else { PAGE() });
            p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, EDGE()), StrokeKind::Inside);
            p.text(rect.left_top() + egui::vec2(16.0, 21.0), Align2::LEFT_CENTER, title, FontId::new(15.5, semibold()), INK());
            p.text(rect.left_top() + egui::vec2(16.0, 42.0), Align2::LEFT_CENTER, sub, FontId::proportional(12.5), MUTED());
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                open_url(url);
            }
        };
        let mut check = false;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(w);
                panel(ui, |ui| {
                    ui.label(strong("Links", 18.0, INK()));
                    ui.add_space(4.0);
                    link_card(ui, "GitHub", "github.com/DerpyLeader/ReVIved-MP", GITHUB_URL);
                    ui.add_space(6.0);
                    link_card(ui, "Releases", "Every version, with notes and checksums", update::RELEASES_PAGE);
                    ui.add_space(6.0);
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 62.0), Sense::click());
                    ui.painter().rect_filled(rect, CornerRadius::same(6), if resp.hovered() { DISCORD.gamma_multiply(0.85) } else { DISCORD });
                    ui.painter().text(
                        rect.left_top() + egui::vec2(16.0, 21.0),
                        Align2::LEFT_CENTER,
                        "Join our Discord",
                        FontId::new(15.5, semibold()),
                        Color32::WHITE,
                    );
                    ui.painter().text(
                        rect.left_top() + egui::vec2(16.0, 42.0),
                        Align2::LEFT_CENTER,
                        "ReVIvedMP: news, help, bug reports",
                        FontId::proportional(12.5),
                        Color32::from_white_alpha(220),
                    );
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        open_url(DISCORD_URL);
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        let m = if self.mod_version() == [0, 0, 0] { "mod not found".to_string() } else { format!("ReVIved {}", update::version_text(self.mod_version())) };
                        ui.label(text(format!("Launcher {} · {m}", revived_launcher::VERSION), 12.5, MUTED()));
                        if ui.link(text("Check for updates", 12.5, ACCENT_TEXT())).clicked() {
                            check = true;
                        }
                    });
                });
            });
            ui.add_space(20.0);
            ui.vertical(|ui| {
                ui.set_width(w);
                panel(ui, |ui| {
                    ui.label(strong("The team", 18.0, INK()));
                    ui.label(text("Co-developers and early testers. Thank you.", 13.5, MUTED()));
                    ui.add_space(4.0);
                    for (name, role, lead) in [
                        ("ChoccyMilk", "Lead Dev", true),
                        ("Snotyep", "Dev", false),
                        ("InkyScud", "Tester", false),
                        ("Micro.wav", "Tester", false),
                        ("Claude.ai", "Support", false),
                    ] {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 14.0, if lead { ACCENT() } else { SELECTION() });
                            ui.painter().text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                &name[..1],
                                FontId::new(13.0, semibold()),
                                if lead { Color32::WHITE } else { ACCENT_TEXT() },
                            );
                            ui.label(text(name, 15.0, INK()));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(role).size(13.0).color(if lead { ACCENT_TEXT() } else { MUTED() }).family(if lead {
                                    semibold()
                                } else {
                                    FontFamily::Proportional
                                }));
                            });
                        });
                        ui.add_space(2.0);
                    }
                });
            });
            ui.add_space(20.0);
            ui.vertical(|ui| {
                ui.set_width(w);
                panel(ui, |ui| {
                    ui.label(strong("Built on, with thanks", 18.0, INK()));
                    ui.add_space(4.0);
                    for (name, lic, what) in [
                        ("larp", "(GPL-3.0-or-later)", "Runs the game on PC and loads ReVIvedMP as a mod."),
                        ("VIctory by Marvisak", "(GPL-3.0-or-later)", "The project larp is a fork of."),
                        ("Kelvaroq launcher by Stellarr Studio", "(GPL-3.0-or-later)", "Inspired this launcher's layout. No code taken."),
                        ("ScriptHookVI SDK", "", "Script function names used in the docs."),
                        ("egui / eframe and the Rust crates listed in the source", "(MIT / Apache-2.0)", ""),
                    ] {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(strong(name, 14.0, INK()));
                            ui.label(text(lic, 13.0, MUTED()));
                        });
                        if !what.is_empty() {
                            ui.label(text(what, 13.5, SILVER()));
                        }
                        ui.add_space(4.0);
                    }
                });
            });
        });
        ui.add_space(20.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(w);
                panel(ui, |ui| {
                    ui.label(strong("Licence", 18.0, INK()));
                    ui.label(text("ReVIvedMP and this launcher are free software under the GNU General Public License, version 3 or any later version. You can share and change them under its terms.", 13.5, SILVER()));
                    ui.add_space(4.0);
                    ui.label(text("Provided as is, without any warranty. Use at your own risk, and back up your saves first.", 13.5, SILVER()));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if button(ui, "Full licence (GPL-3.0)").clicked() {
                            open_url("https://www.gnu.org/licenses/gpl-3.0.html");
                        }
                        if button(ui, "Third-party notices").clicked() {
                            open_url(&format!("{GITHUB_URL}/blob/main/LEGAL.md"));
                        }
                    });
                });
            });
            ui.add_space(20.0);
            ui.vertical(|ui| {
                ui.set_width(2.0 * w + 20.0);
                panel(ui, |ui| {
                    ui.label(strong("Disclaimers", 18.0, INK()));
                    ui.add_space(4.0);
                    for (head, body) in [
                        ("Unofficial fan project.", "Not affiliated with, endorsed, sponsored or approved by Rockstar Games, Take-Two Interactive, Microsoft or Xbox."),
                        ("Trademarks.", "Grand Theft Auto, GTA, Grand Theft Auto VI and Rockstar Games are trademarks of Take-Two Interactive Software, Inc.; Xbox is a trademark of Microsoft. They're named only to say what ReVIvedMP works with."),
                        ("No game content.", "No game files, game code, keys or download links are included or given, and ReVIvedMP doesn't help anyone get a copy of any game. Use it only with a copy you have the right to use."),
                        ("Private sessions only.", "It never connects the game to Rockstar Games, GTA Online or Xbox network services, and it isn't a cheat for any official online mode."),
                        ("Free and non-commercial.", "No payments, ads or paid features of any kind."),
                        ("Rights holders.", "Open an issue titled \"Rights holder request\" on GitHub and the material is taken down promptly."),
                    ] {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(strong(head, 13.5, INK()));
                            ui.label(text(body, 13.5, SILVER()));
                        });
                        ui.add_space(3.0);
                    }
                    link(ui, "All legal notices (LEGAL.md)", &format!("{GITHUB_URL}/blob/main/LEGAL.md"));
                });
            });
        });
        if check {
            self.page = Page::Update;
            self.check_updates();
        }
    }
}

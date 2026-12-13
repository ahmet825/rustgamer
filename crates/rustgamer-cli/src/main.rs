//! # rustgamer-cli
//!
//! RustGamer öğrenci CLI'sı.
//!
//! * `rustgamer login` — platforma giriş yapar (jeton `~/.rustgamer/config.json`'a yazılır).
//! * `rustgamer download` — starter kodu **tek seferlik** klonlar.
//! * `rustgamer ping` — yerel ilerlemeyi sunucuya bildirir.
//! * `rustgamer submit` — çözümü push eder ve bölüm testlerini çalıştırır.
//! * `rustgamer status` — ilerlemeyi gösterir.
//! * `rustgamer whoami` — giriş yapılan hesabı gösterir.
//! * `rustgamer logout` — oturum jetonunu siler.
//! * `rustgamer doctor` — kurulumu ve ortamı denetler.
//!
//! Tüm komutlar `--json` ile makine okunur çıktı üretir.

#![forbid(unsafe_code)]

mod client;
mod commands;
mod config;
mod doctor;
mod error;
mod git;
mod output;

use clap::{Parser, Subcommand};
use commands::Ctx;
use error::exit;
use output::Output;
use std::path::PathBuf;
use std::time::Duration;

const DEFAULT_SERVER: &str = "http://127.0.0.1:8787";

#[derive(Parser)]
#[command(
    name = "rustgamer",
    version,
    about = "RustGamer CLI: starter kodu indir, ilerleme bildir, çözüm gönder.",
    long_about = "RustGamer CLI: starter kodu indir, ilerleme bildir, çözüm gönder.\n\
                  Kurulum: winget install --id RustGamer.RustGamer -e",
    after_help = "Çıkış kodları: 0 başarılı, 1 genel hata, 2 kullanım/oturum hatası, \
                  3 ağ hatası, 4 kayıt bulunamadı."
)]
struct Cli {
    /// Platform adresi (varsayılan: RUSTGAMER_SERVER ya da config dosyası).
    #[arg(long, global = true)]
    server: Option<String>,

    /// Makine okunur JSON çıktı üret.
    #[arg(long, global = true)]
    json: bool,

    /// İstek zaman aşımı (saniye).
    #[arg(long, global = true, default_value_t = 30)]
    timeout: u64,

    /// Geçici hatalarda yeniden deneme sayısı.
    #[arg(long, global = true, default_value_t = 2)]
    retries: u32,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Platforma giriş yap.
    Login {
        /// E-posta adresi.
        #[arg(long)]
        email: Option<String>,
        /// Parola (verilmezse RUSTGAMER_PASSWORD ortam değişkeni kullanılır).
        #[arg(long)]
        password: Option<String>,
        /// Parolayı standart girdiden oku (CI için).
        #[arg(long, conflicts_with = "password")]
        password_stdin: bool,
    },
    /// Starter kodu indir. Tek seferlik çalışır.
    Download {
        /// Hedef dizin (varsayılan: bulunulan dizinde repo adı).
        #[arg(long)]
        dir: Option<PathBuf>,
        /// Hangi challenge indirilecek (tek kayıt varsa gerekmez).
        #[arg(long)]
        challenge: Option<String>,
        /// Zaten indirilmişse yapılandırmayı tazele.
        #[arg(long)]
        force: bool,
    },
    /// İlerlemeyi sunucuya bildir.
    Ping {
        /// Proje dizini (varsayılan: bulunulan dizin ve üstleri).
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Çözümü gönder ve testleri çalıştır.
    Submit {
        /// Gönderilecek bölüm (varsayılan: repodaki dosyalardan tespit edilir).
        #[arg(long)]
        chapter: Option<String>,
        /// Proje dizini.
        #[arg(long)]
        project: Option<PathBuf>,
        /// Bölüm geçildiğinde yeni kodu indirme.
        #[arg(long)]
        no_pull: bool,
    },
    /// İlerlemeyi göster.
    Status,
    /// Giriş yapılan hesabı göster.
    Whoami,
    /// Oturumu kapat (jetonu sil).
    Logout,
    /// Kurulumu ve ortamı denetle.
    Doctor {
        /// Proje dizini (varsayılan: bulunulan dizin ve üstleri).
        #[arg(long)]
        project: Option<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();
    let json = cli.json;

    match run(cli) {
        Ok(()) => std::process::exit(exit::OK),
        Err(err) => {
            if json {
                let payload = serde_json::json!({
                    "ok": false,
                    "error": err.to_string(),
                    "kind": err.kind(),
                    "hint": err.hint(),
                });
                eprintln!(
                    "{}",
                    serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
                );
            } else {
                eprintln!("hata: {err}");
                if let Some(hint) = err.hint() {
                    eprintln!("ipucu: {hint}");
                }
            }
            std::process::exit(err.exit_code());
        }
    }
}

fn run(cli: Cli) -> Result<(), error::CliError> {
    let global = config::GlobalConfig::load()?;

    // Sunucu: --server > RUSTGAMER_SERVER > config dosyası > varsayılan.
    let server_explicit = cli.server.is_some();
    let server = cli
        .server
        .or_else(|| commands::env_non_empty("RUSTGAMER_SERVER"))
        .unwrap_or_else(|| global.server.clone());
    let server = if server.trim().is_empty() {
        DEFAULT_SERVER.to_string()
    } else {
        server.trim().trim_end_matches('/').to_string()
    };

    // Jeton: RUSTGAMER_TOKEN > config dosyası.
    let token = commands::env_non_empty("RUSTGAMER_TOKEN").unwrap_or_else(|| global.token.clone());

    let mut ctx = Ctx {
        server,
        token,
        global,
        out: Output::new(cli.json),
        timeout: Duration::from_secs(cli.timeout.max(1)),
        retries: cli.retries,
        server_explicit,
    };

    match cli.command {
        Commands::Login {
            email,
            password,
            password_stdin,
        } => commands::login(&mut ctx, email, password, password_stdin),
        Commands::Download {
            dir,
            challenge,
            force,
        } => commands::download(&ctx, dir, challenge, force),
        Commands::Ping { project } => commands::ping(&ctx, project),
        Commands::Submit {
            chapter,
            project,
            no_pull,
        } => commands::submit(&ctx, chapter, project, !no_pull),
        Commands::Status => commands::status(&ctx),
        Commands::Whoami => commands::whoami(&ctx),
        Commands::Logout => commands::logout(&mut ctx),
        Commands::Doctor { project } => doctor::run(&ctx, project),
    }
}

//! # rustgamer-admin
//!
//! RustGamer platformunun **sistem tarafı yerel CLI'sı**.
//!
//! Platform sunucusu, kullanıcı bir challenge seçtiğinde GitHub reposunu
//! bu araç üzerinden kurar. Tüm git ve GitHub etkileşimi tek yerde toplanır,
//! böylece sunucu yalnızca dosya yazar ve bu aracı çağırır.
//!
//! ## Komutlar
//!
//! * `repo create` — yeni repo kurar, verilen dosyaları içine kopyalar, commit eder ve push eder.
//! * `repo push` — var olan repoya dosya ekler/günceller, commit eder ve push eder.
//! * `repo clone` — repoyu klonlar.
//! * `repo ls-remote` — remote erişilebilir mi diye bakar.
//!
//! ## Sağlayıcılar
//!
//! * `github` — gerçek GitHub reposu (`gh` CLI gerekir).
//! * `local` — yerel bare git remote (`gh` gerektirmez; geliştirme ve test için).
//!
//! Her komut stdout'a JSON yazar; hata durumunda stderr'a mesaj basar ve
//! süreç sıfırdan farklı kod ile biter.

use anyhow::{anyhow, bail, Context, Result};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const GIT_NAME: &str = "RustGamer";
const GIT_EMAIL: &str = "bot@rustgamer.local";

#[derive(Parser)]
#[command(
    name = "rustgamer-admin",
    version,
    about = "RustGamer sistem CLI'si: repo kurar, dosya push eder, klonlar."
)]
struct Cli {
    #[command(subcommand)]
    command: TopCommand,
}

#[derive(Subcommand)]
enum TopCommand {
    /// Repo işlemleri.
    Repo {
        #[command(subcommand)]
        action: RepoAction,
    },
}

#[derive(Subcommand)]
enum RepoAction {
    /// Yeni repo kurar ve içine verilen dosyaları kopyalar.
    Create(CreateArgs),
    /// Var olan repoya dosya ekler ve push eder.
    Push(PushArgs),
    /// Repoyu klonlar.
    Clone(CloneArgs),
    /// Remote'ın erişilebilirliğini kontrol eder.
    LsRemote(LsRemoteArgs),
}

/// Repo sağlayıcısı.
#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
enum Provider {
    /// Yerel bare git remote (gh gerektirmez).
    Local,
    /// Gerçek GitHub reposu (`gh` CLI gerekir).
    Github,
}

impl Provider {
    /// Sağlayıcının makine tarafındaki adı.
    fn as_str(self) -> &'static str {
        match self {
            Provider::Local => "local",
            Provider::Github => "github",
        }
    }
}

#[derive(Args)]
struct CreateArgs {
    /// Repo sahibinin kullanıcı adı (GitHub sağlayıcısında repo sahibi).
    #[arg(long)]
    user: String,
    /// Challenge kimliği (repo adının varsayılan üretiminde kullanılır).
    #[arg(long)]
    challenge: String,
    /// Oluşturulacak repo adı.
    #[arg(long)]
    repo_name: String,
    /// Repo sağlayıcısı.
    #[arg(long, value_enum, default_value = "local")]
    provider: Provider,
    /// Platformun çalışma alanı (yerel sağlayıcıda repo ve klonlar burada durur).
    #[arg(long)]
    workspace: PathBuf,
    /// Repoya kopyalanacak dosyaların bulunduğu dizin.
    #[arg(long)]
    files: PathBuf,
    /// Repo açıklaması.
    #[arg(long, default_value = "RustGamer coding challenge")]
    title: String,
    /// Repo gizli mi olsun?
    #[arg(long, default_value_t = true)]
    private: bool,
    /// GitHub jetonu (verilmezse ortam değişkenlerine bakılır).
    #[arg(long)]
    token: Option<String>,
}

#[derive(Args)]
struct PushArgs {
    /// Repo sahibinin kullanıcı adı.
    #[arg(long)]
    user: String,
    /// Repo adı.
    #[arg(long)]
    repo_name: String,
    /// Repo sağlayıcısı.
    #[arg(long, value_enum, default_value = "local")]
    provider: Provider,
    /// Platformun çalışma alanı.
    #[arg(long)]
    workspace: PathBuf,
    /// Repoya kopyalanacak dosyaların bulunduğu dizin.
    #[arg(long)]
    files: PathBuf,
    /// Commit mesajı.
    #[arg(long, default_value = "RustGamer: bölüm kodu")]
    message: String,
    /// GitHub jetonu.
    #[arg(long)]
    token: Option<String>,
}

#[derive(Args)]
struct CloneArgs {
    /// Klonlanacak repo adresi.
    #[arg(long)]
    url: String,
    /// Klonun yapılacağı hedef dizin.
    #[arg(long)]
    dest: PathBuf,
    /// GitHub jetonu.
    #[arg(long)]
    token: Option<String>,
}

#[derive(Args)]
struct LsRemoteArgs {
    /// Kontrol edilecek repo adresi.
    #[arg(long)]
    url: String,
    /// GitHub jetonu.
    #[arg(long)]
    token: Option<String>,
}

/// İşlem sonucu (JSON).
#[derive(Serialize)]
struct RepoState {
    /// Repo adı.
    repo_name: String,
    /// Klonlanabilir adres.
    repo_url: String,
    /// Kullanılan sağlayıcı.
    provider: String,
    /// Platformun tuttuğu çalışma kopyası.
    work_dir: String,
    /// Oluşturulan commit (yoksa `null`).
    commit: Option<String>,
    /// Push yapıldı mı?
    pushed: bool,
}

/// Uzak erişilebilirlik sonucu.
#[derive(Serialize)]
struct RemoteState {
    /// Uzak erişilebilir mi?
    reachable: bool,
    /// Hata mesajı (erişilemiyorsa).
    error: Option<String>,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("hata: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let state = match cli.command {
        TopCommand::Repo { action } => match action {
            RepoAction::Create(args) => create(args)?,
            RepoAction::Push(args) => push(args)?,
            RepoAction::Clone(args) => clone(args)?,
            RepoAction::LsRemote(args) => {
                let state = ls_remote(args)?;
                println!("{}", serde_json::to_string_pretty(&state)?);
                return Ok(());
            }
        },
    };
    println!("{}", serde_json::to_string_pretty(&state)?);
    Ok(())
}

// ---------------------------------------------------------------------------
// Sağlayıcılar
// ---------------------------------------------------------------------------

fn create(args: CreateArgs) -> Result<RepoState> {
    match args.provider {
        Provider::Local => create_local(&args),
        Provider::Github => create_github(&args),
    }
}

fn create_local(args: &CreateArgs) -> Result<RepoState> {
    let remote = local_remote_path(&args.workspace, &args.user, &args.repo_name);
    let work = local_work_path(&args.workspace, &args.user, &args.repo_name);

    if let Some(parent) = remote.parent() {
        fs::create_dir_all(parent)?;
    }
    if !remote.exists() {
        git_raw(
            None,
            &[
                "init",
                "--bare",
                "--initial-branch=main",
                remote.to_string_lossy().as_ref(),
            ],
        )?;
    }

    if work.exists() {
        fs::remove_dir_all(&work)
            .with_context(|| format!("{} silinemedi", work.display()))?;
    }
    fs::create_dir_all(&work)?;
    git_raw(Some(&work), &["init", "--initial-branch=main"])?;
    git_raw(
        Some(&work),
        &["remote", "add", "origin", remote.to_string_lossy().as_ref()],
    )?;

    copy_tree(&args.files, &work)?;
    let commit = commit_all(&work, &format!("RustGamer: {} challenge başlangıcı", args.challenge))?;
    git_raw(Some(&work), &["push", "-u", "origin", "main"])?;

    Ok(RepoState {
        repo_name: args.repo_name.clone(),
        repo_url: remote.to_string_lossy().to_string(),
        provider: args.provider.as_str().to_string(),
        work_dir: work.to_string_lossy().to_string(),
        commit,
        pushed: true,
    })
}

fn create_github(args: &CreateArgs) -> Result<RepoState> {
    ensure_gh()?;
    let owner = github_owner(args.token.as_deref())?;
    let full_name = format!("{owner}/{}", args.repo_name);
    let work = args.workspace.join("work").join(&args.user).join(&args.repo_name);

    let mut cmd = gh_command(args.token.as_deref());
    cmd.args([
        "repo",
        "create",
        &full_name,
        &format!("--description={}", args.title),
        &if args.private { "--private" } else { "--public" }.to_string(),
    ]);
    run_cmd(cmd, "gh repo create")?;

    if work.exists() {
        fs::remove_dir_all(&work)
            .with_context(|| format!("{} silinemedi", work.display()))?;
    }
    if let Some(parent) = work.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut cmd = gh_command(args.token.as_deref());
    cmd.args(["repo", "clone", &full_name, &work.to_string_lossy()]);
    run_cmd(cmd, "gh repo clone")?;

    copy_tree(&args.files, &work)?;
    let commit = commit_all(&work, &format!("RustGamer: {} challenge başlangıcı", args.challenge))?;
    git_raw_auth(
        Some(&work),
        &["push", "-u", "origin", "HEAD"],
        args.token.as_deref(),
    )?;

    let repo_url = format!("https://github.com/{full_name}.git");
    Ok(RepoState {
        repo_name: full_name,
        repo_url,
        provider: args.provider.as_str().to_string(),
        work_dir: work.to_string_lossy().to_string(),
        commit,
        pushed: true,
    })
}

fn push(args: PushArgs) -> Result<RepoState> {
    match args.provider {
        Provider::Local => push_local(&args),
        Provider::Github => push_github(&args),
    }
}

fn push_local(args: &PushArgs) -> Result<RepoState> {
    let remote = local_remote_path(&args.workspace, &args.user, &args.repo_name);
    let work = local_work_path(&args.workspace, &args.user, &args.repo_name);

    if !work.exists() {
        if let Some(parent) = work.parent() {
            fs::create_dir_all(parent)?;
        }
        git_raw(
            None,
            &[
                "clone",
                remote.to_string_lossy().as_ref(),
                &work.to_string_lossy(),
            ],
        )?;
    } else {
        // Uzak değişmiş olabilir; sessizce yok sayulur.
        let _ = git_raw(Some(&work), &["pull", "--rebase", "origin", "main"]);
    }

    copy_tree(&args.files, &work)?;
    let commit = commit_all(&work, &args.message)?;
    git_raw(Some(&work), &["push", "origin", "HEAD:main"])?;

    Ok(RepoState {
        repo_name: args.repo_name.clone(),
        repo_url: remote.to_string_lossy().to_string(),
        provider: args.provider.as_str().to_string(),
        work_dir: work.to_string_lossy().to_string(),
        commit,
        pushed: true,
    })
}

fn push_github(args: &PushArgs) -> Result<RepoState> {
    ensure_gh()?;
    let owner = github_owner(args.token.as_deref())?;
    let full_name = format!("{owner}/{}", args.repo_name);
    let work = args.workspace.join("work").join(&args.user).join(&args.repo_name);

    if !work.exists() {
        if let Some(parent) = work.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut cmd = gh_command(args.token.as_deref());
        cmd.args(["repo", "clone", &full_name, &work.to_string_lossy()]);
        run_cmd(cmd, "gh repo clone")?;
    } else {
        let _ = git_raw(Some(&work), &["pull", "--rebase", "origin", "HEAD"]);
    }

    copy_tree(&args.files, &work)?;
    let commit = commit_all(&work, &args.message)?;
    git_raw_auth(Some(&work), &["push", "origin", "HEAD"], args.token.as_deref())?;

    let repo_url = format!("https://github.com/{full_name}.git");
    Ok(RepoState {
        repo_name: full_name,
        repo_url,
        provider: args.provider.as_str().to_string(),
        work_dir: work.to_string_lossy().to_string(),
        commit,
        pushed: true,
    })
}

fn clone(args: CloneArgs) -> Result<RepoState> {
    if let Some(parent) = args.dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut cmd = Command::new("git");
    cmd.args([
        "clone",
        &args.url,
        &args.dest.to_string_lossy(),
    ]);
    apply_git_auth(&mut cmd, args.token.as_deref());
    run_cmd(cmd, "git clone")?;

    Ok(RepoState {
        repo_name: args
            .dest
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        repo_url: args.url,
        provider: "external".to_string(),
        work_dir: args.dest.to_string_lossy().to_string(),
        commit: None,
        pushed: false,
    })
}

/// GitHub jetonunu git'e HTTP başlığı olarak verir (jeton komut satırına girmez).
fn apply_git_auth(cmd: &mut Command, token: Option<&str>) {
    let Some(token) = token else { return };
    let basic = base64_encode(format!("x-access-token:{token}").as_bytes());
    cmd.env("GIT_CONFIG_COUNT", "1");
    cmd.env("GIT_CONFIG_KEY_0", "http.extraheader");
    cmd.env("GIT_CONFIG_VALUE_0", format!("Authorization: Basic {basic}"));
}

/// Standart alfabe ile base64 kodlama.
fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[((triple >> 18) & 0x3f) as usize] as char);
        out.push(ALPHABET[((triple >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[((triple >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[(triple & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn ls_remote(args: LsRemoteArgs) -> Result<RemoteState> {
    let mut cmd = Command::new("git");
    cmd.args(["ls-remote", "--heads", &args.url]);
    match run_cmd(cmd, "git ls-remote") {
        Ok(_) => Ok(RemoteState {
            reachable: true,
            error: None,
        }),
        Err(err) => Ok(RemoteState {
            reachable: false,
            error: Some(format!("{err:#}")),
        }),
    }
}

// ---------------------------------------------------------------------------
// Yardımcılar
// ---------------------------------------------------------------------------

fn local_remote_path(workspace: &Path, user: &str, repo_name: &str) -> PathBuf {
    workspace.join("repos").join(user).join(format!("{repo_name}.git"))
}

fn local_work_path(workspace: &Path, user: &str, repo_name: &str) -> PathBuf {
    workspace.join("work").join(user).join(repo_name)
}

fn ensure_gh() -> Result<()> {
    let mut cmd = Command::new("gh");
    cmd.arg("--version").stdout(Stdio::null()).stderr(Stdio::null());
    match cmd.status() {
        Ok(status) if status.success() => Ok(()),
        _ => bail!(
            "`gh` (GitHub CLI) bulunamadı. Kurulum: winget install --id GitHub.cli\n\
             Alternatif olarak yerel sağlayıcıyı kullanın: RUSTGAMER_REPO_PROVIDER=local"
        ),
    }
}

fn gh_command(token: Option<&str>) -> Command {
    let mut cmd = Command::new("gh");
    if let Some(token) = token {
        cmd.env("GH_TOKEN", token);
    }
    cmd
}

/// `gh` üzerinden kimliğin kullanıcı adını öğrenir.
fn github_owner(token: Option<&str>) -> Result<String> {
    let mut cmd = gh_command(token);
    cmd.args(["api", "user", "--jq", ".login"]);
    let output = cmd
        .output()
        .context("`gh api user` çalıştırılamadı (gh kurulu mu, giriş yapılmış mı?)")?;
    if !output.status.success() {
        bail!(
            "GitHub kimliği alınamadı: `gh auth login` yapın ya da hesabınıza bir GitHub jetonu kaydedin. {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    let login = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if login.is_empty() {
        bail!("GitHub kullanıcı adı boş geldi");
    }
    Ok(login)
}

fn git_raw(cwd: Option<&Path>, args: &[&str]) -> Result<String> {
    let mut cmd = Command::new("git");
    if let Some(dir) = cwd {
        cmd.arg("-C").arg(dir);
    }
    cmd.args(args);
    run_cmd(cmd, "git")
}

/// Jetonla yetkilendirilmiş git çağrısı.
fn git_raw_auth(cwd: Option<&Path>, args: &[&str], token: Option<&str>) -> Result<String> {
    let mut cmd = Command::new("git");
    if let Some(dir) = cwd {
        cmd.arg("-C").arg(dir);
    }
    cmd.args(args);
    apply_git_auth(&mut cmd, token);
    run_cmd(cmd, "git")
}

fn commit_all(cwd: &Path, message: &str) -> Result<Option<String>> {
    git_raw(Some(cwd), &["add", "-A"])?;
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(cwd)
        .args([
            "-c",
            &format!("user.name={GIT_NAME}"),
            "-c",
            &format!("user.email={GIT_EMAIL}"),
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-m",
            message,
        ]);
    let output = cmd.output().context("git commit çalıştırılamadı")?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        if stderr.contains("nothing to commit") {
            return Ok(None);
        }
        return Err(anyhow!("git commit başarısız: {}", stderr.trim()));
    }
    let sha = git_raw(Some(cwd), &["rev-parse", "HEAD"])?;
    Ok(Some(sha.trim().to_string()))
}

fn run_cmd(mut cmd: Command, what: &str) -> Result<String> {
    let output = cmd
        .output()
        .with_context(|| format!("{what} çalıştırılamadı"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Err(anyhow!(
            "{what} başarısız: {}",
            if stderr.is_empty() { stdout } else { stderr }
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Kaynak dizini hedefe kopyalar (var olan dosyaların üzerine yazar).
fn copy_tree(src: &Path, dst: &Path) -> Result<()> {
    if !src.is_dir() {
        bail!("kaynak dizin bulunamadı: {}", src.display());
    }
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let target = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)
                .with_context(|| format!("{} kopyalanamadı", entry.path().display()))?;
        }
    }
    Ok(())
}

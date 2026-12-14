//! # rustgamer-challenge-pacman
//!
//! Klasik Pacman challenge'ının içeriğini taşır.
//!
//! İçerik `content/` dizininde, çalışma zamanında okunur:
//!
//! ```text
//! content/
//!   manifest.json          <- bölüm ve dosya haritası
//!   project/               <- repo oluşturulurken kopyalanan kalıcı dosyalar
//!   chapters/chNN/         <- bölüm talimatları, stub dosyaları ve gizli testler
//! ```
//!
//! İçeriğin çalışma zamanında okunması, challenge dosyaları değiştiğinde
//! platformu yeniden derlemeye gerek bırakmaz.
//!
//! İçerik dizini `RUSTGAMER_CONTENT_DIR` ortam değişkeniyle geçersiz
//! kılınabilir; varsayılan bu krate'in `content` dizinidir.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rustgamer_core::challenge::ChallengeId;
use serde::{Deserialize, Serialize};

/// İçerikle ilgili hatalar.
#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    /// Manifest okunamadı veya çözümlenemedi.
    #[error("manifest okunamadı: {0}")]
    Manifest(#[from] std::io::Error),
    /// Manifest biçimi geçersiz.
    #[error("manifest çözümlenemedi: {0}")]
    Invalid(#[from] serde_json::Error),
    /// Manifest eksik.
    #[error("manifest bulunamadı: {0}")]
    Missing(PathBuf),
    /// İçerik dosyası eksik.
    #[error("içerik dosyası bulunamadı: {0}")]
    FileMissing(PathBuf),
}

/// Manifest içindeki tek bir dosya eşlemesi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    /// İçerik dizinine göre kaynak yol.
    pub source: String,
    /// Repoya yazılacak hedef yol.
    pub target: String,
    /// Bu dosya öğrencinin bu bölümde yazacağı görevli dosya mı?
    ///
    /// `true` olan dosyalar bölümün stub'larıdır; öğrenci bunları düzenler.
    /// `false` (varsayılan) olanlar platformun hazır verdiği dosyalardır.
    #[serde(default)]
    pub task: bool,
}

/// Manifest içindeki bölüm tanımı.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterEntry {
    /// Bölüm kimliği (ör. `ch01`).
    pub id: String,
    /// Sıra numarası (1'den başlar).
    pub order: u32,
    /// Bölüm başlığı.
    pub title: String,
    /// Tek cümlelik özet.
    pub summary: String,
    /// Talimat dosyasının içerik dizinine göre yolu.
    pub instructions: String,
    /// Gizli test dosyasının içerik dizinine göre yolu.
    pub tests: String,
    /// Bu bölümde repoya yazılacak dosyalar.
    #[serde(default)]
    pub files: Vec<FileEntry>,
}

/// Challenge manifesti.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    /// Challenge kimliği.
    pub id: String,
    /// Challenge başlığı.
    pub title: String,
    /// Challenge özeti.
    pub summary: String,
    /// Programlama dili.
    pub language: String,
    /// Repo adı şablonu.
    pub repo_name: String,
    /// Repo oluşturulurken kopyalanan kalıcı dosyalar.
    #[serde(default)]
    pub base_files: Vec<FileEntry>,
    /// Bölümler (sıralı).
    #[serde(default)]
    pub chapters: Vec<ChapterEntry>,
}

/// Bir bölümün çözülmüş içeriği.
#[derive(Debug, Clone)]
pub struct Chapter {
    /// Bölüm kimliği.
    pub id: String,
    /// Sıra numarası.
    pub order: u32,
    /// Başlık.
    pub title: String,
    /// Özet.
    pub summary: String,
    /// Markdown talimatlar.
    pub instructions: String,
    /// Gizli testlerin kaynak kodu.
    pub tests_source: String,
    /// Bölümün repoya yazılacak dosyaları (hedef yol -> içerik).
    pub files: Vec<(String, String)>,
    /// Öğrencinin bu bölümde yazacağı görevli dosyaların hedef yolları.
    pub task_files: Vec<String>,
}

impl Chapter {
    /// Test dosyasının repoda alacağı ad (ör. `tests/chapter_01.rs`).
    pub fn test_file_name(&self) -> String {
        format!("tests/chapter_{:02}.rs", self.order)
    }

    /// Test dosyasının yalnızca dosya adı.
    pub fn test_target(&self) -> String {
        format!("chapter_{:02}", self.order)
    }
}

/// Bir challenge'ın tüm içeriği.
#[derive(Debug, Clone)]
pub struct ChallengeContent {
    /// Challenge kimliği.
    pub id: ChallengeId,
    /// Başlık.
    pub title: String,
    /// Özet.
    pub summary: String,
    /// Programlama dili.
    pub language: String,
    /// Repo adı şablonu.
    pub repo_name: String,
    /// Bölümler (sıralı).
    pub chapters: Vec<Chapter>,
    /// Repo oluşturulurken kopyalanan kalıcı dosyalar.
    pub base_files: Vec<(String, String)>,
}

impl ChallengeContent {
    /// Bölüm kimliğine göre bölüm arar.
    pub fn chapter(&self, chapter_id: &str) -> Option<&Chapter> {
        self.chapters.iter().find(|c| c.id == chapter_id)
    }

    /// Bölümün sırasına göre bölüm arar.
    pub fn chapter_by_order(&self, order: u32) -> Option<&Chapter> {
        self.chapters.iter().find(|c| c.order == order)
    }
}

/// İçerik dizinini okuyup tüm challenge'ları yükler.
#[derive(Debug, Clone)]
pub struct Catalog {
    /// Yüklenen challenge'lar.
    pub challenges: Vec<ChallengeContent>,
}

impl Catalog {
    /// Verilen içerik dizinindeki tüm challenge'ları yükler.
    pub fn load(root: impl AsRef<Path>) -> Result<Self, ContentError> {
        let root = root.as_ref().to_path_buf();
        let manifest_path = root.join("manifest.json");
        if !manifest_path.exists() {
            return Err(ContentError::Missing(manifest_path));
        }
        let raw = std::fs::read_to_string(&manifest_path)?;
        let manifest: Manifest = serde_json::from_str(&raw)?;

        let mut chapters = Vec::new();
        for entry in &manifest.chapters {
            let mut files = Vec::new();
            let mut task_files = Vec::new();
            for file in &entry.files {
                files.push((file.target.clone(), read_file(&root, &file.source)?));
                if file.task {
                    task_files.push(file.target.clone());
                }
            }
            chapters.push(Chapter {
                id: entry.id.clone(),
                order: entry.order,
                title: entry.title.clone(),
                summary: entry.summary.clone(),
                instructions: read_file(&root, &entry.instructions)?,
                tests_source: read_file(&root, &entry.tests)?,
                files,
                task_files,
            });
        }

        let mut base_files = Vec::new();
        for file in &manifest.base_files {
            base_files.push((file.target.clone(), read_file(&root, &file.source)?));
        }

        let id = ChallengeId::parse(&manifest.id)
            .ok_or_else(|| ContentError::Missing(root.join("manifest.json")))?;

        Ok(Self {
            challenges: vec![ChallengeContent {
                id,
                title: manifest.title,
                summary: manifest.summary,
                language: manifest.language,
                repo_name: manifest.repo_name,
                chapters,
                base_files,
            }],
        })
    }

    /// Challenge kimliğine göre arar.
    pub fn get(&self, id: ChallengeId) -> Option<&ChallengeContent> {
        self.challenges.iter().find(|c| c.id == id)
    }
}

/// Challenge'ın varsayılan içerik dizini.
pub fn default_content_dir() -> PathBuf {
    match std::env::var("RUSTGAMER_CONTENT_DIR") {
        Ok(dir) if !dir.trim().is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content"),
    }
}

fn read_file(root: &Path, relative: &str) -> Result<String, ContentError> {
    let path = root.join(relative);
    if !path.exists() {
        return Err(ContentError::FileMissing(path));
    }
    Ok(std::fs::read_to_string(path)?)
}

/// Bölüm kimliklerinden oluşan sıralı liste (sunucu tarafı ilerleme için).
pub fn chapter_ids(challenge: &ChallengeContent) -> Vec<String> {
    challenge.chapters.iter().map(|c| c.id.clone()).collect()
}

/// Bölüm başlıklarının haritası.
pub fn chapter_titles(challenge: &ChallengeContent) -> HashMap<String, String> {
    challenge
        .chapters
        .iter()
        .map(|c| (c.id.clone(), c.title.clone()))
        .collect()
}

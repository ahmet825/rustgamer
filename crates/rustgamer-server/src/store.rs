//! Kalıcı veri deposu.
//!
//! Veriler tek bir JSON dosyasında tutulur. Platform yerel ve tek kullanıcı
//! ölçeğinde çalıştığı için bu yeterlidir; ileride SQLite'a taşınabilir.

use anyhow::{Context, Result};
use rustgamer_core::{Enrollment, User};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Bir oturum.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// Oturum jetonu.
    pub token: String,
    /// Kullanıcı kimliği.
    pub user_id: String,
    /// Oluşturulma zamanı (Unix saniye).
    pub created_at: i64,
    /// Bitiş zamanı (Unix saniye).
    pub expires_at: i64,
}

/// Bellekte tutulan veritabanı.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Database {
    /// Kayıtlı kullanıcılar.
    #[serde(default)]
    pub users: Vec<User>,
    /// Aktif oturumlar.
    #[serde(default)]
    pub sessions: Vec<Session>,
    /// Challenge kayıtları.
    #[serde(default)]
    pub enrollments: Vec<Enrollment>,
}

/// JSON dosyası tabanlı veri deposu.
pub struct Store {
    path: PathBuf,
    db: Mutex<Database>,
}

impl Store {
    /// Depoyu açar; dosya yoksa boş veritabanı ile başlar.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let db = if path.exists() {
            let raw = std::fs::read_to_string(&path)
                .with_context(|| format!("{} okunamadı", path.display()))?;
            serde_json::from_str(&raw).unwrap_or_default()
        } else {
            Database::default()
        };
        Ok(Self {
            path,
            db: Mutex::new(db),
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Database> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Veritabanını diske yazar (atomik).
    fn persist(&self) -> Result<()> {
        let raw = {
            let db = self.lock();
            serde_json::to_string_pretty(&*db)?
        };
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, raw)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    /// E-posta ile kullanıcı bulur.
    pub fn user_by_email(&self, email: &str) -> Option<User> {
        let needle = email.trim().to_lowercase();
        let db = self.lock();
        db.users
            .iter()
            .find(|u| u.email.to_lowercase() == needle)
            .cloned()
    }

    /// Kimlikle kullanıcı bulur.
    pub fn user_by_id(&self, id: &str) -> Option<User> {
        let db = self.lock();
        db.users.iter().find(|u| u.id == id).cloned()
    }

    /// Kullanıcı ekler.
    pub fn insert_user(&self, user: User) -> Result<()> {
        {
            let mut db = self.lock();
            db.users.push(user);
        }
        self.persist()
    }

    /// Kullanıcıyı günceller.
    pub fn update_user(&self, user: User) -> Result<()> {
        {
            let mut db = self.lock();
            if let Some(slot) = db.users.iter_mut().find(|u| u.id == user.id) {
                *slot = user;
            }
        }
        self.persist()
    }

    /// Oturum ekler.
    pub fn insert_session(&self, session: Session) -> Result<()> {
        {
            let mut db = self.lock();
            db.sessions.push(session);
        }
        self.persist()
    }

    /// Jetona göre oturum bulur (süresi dolmuşsa `None`).
    pub fn session(&self, token: &str) -> Option<Session> {
        let now = chrono::Utc::now().timestamp();
        let db = self.lock();
        db.sessions
            .iter()
            .find(|s| s.token == token && s.expires_at > now)
            .cloned()
    }

    /// Oturumu siler (çıkış).
    pub fn delete_session(&self, token: &str) -> Result<()> {
        {
            let mut db = self.lock();
            db.sessions.retain(|s| s.token != token);
        }
        self.persist()
    }

    /// Kullanıcının challenge kayıtları.
    pub fn enrollments_of(&self, user_id: &str) -> Vec<Enrollment> {
        let db = self.lock();
        db.enrollments
            .iter()
            .filter(|e| e.user_id == user_id)
            .cloned()
            .collect()
    }

    /// Kimlikle kayıt bulur.
    pub fn enrollment(&self, id: &str) -> Option<Enrollment> {
        let db = self.lock();
        db.enrollments.iter().find(|e| e.id == id).cloned()
    }

    /// Kayıt ekler.
    pub fn insert_enrollment(&self, enrollment: Enrollment) -> Result<()> {
        {
            let mut db = self.lock();
            db.enrollments.push(enrollment);
        }
        self.persist()
    }

    /// Kaydı günceller.
    pub fn update_enrollment(&self, enrollment: Enrollment) -> Result<()> {
        {
            let mut db = self.lock();
            if let Some(slot) = db.enrollments.iter_mut().find(|e| e.id == enrollment.id) {
                *slot = enrollment;
            }
        }
        self.persist()
    }
}

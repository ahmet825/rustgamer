//! # rustgamer-core
//!
//! RustGamer platformunun sunucu (axum) ile istemci (CLI) arasında paylaştığı
//! domain modelleri ve API sözleşmeleri.
//!
//! Bu krate hiçbir I/O yapmaz; sadece veriyi taşır. Böylece sunucu ile CLI
//! aynı tip sözleşmeyi kullanır, birinde değişiklik yapıldığında diğeri
//! derleme zamanında uyarılır.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod api;
pub mod challenge;
pub mod enrollment;
pub mod user;

pub use api::{
    AuthResponse, ChallengeInfo, ChapterInfo, ChapterView, EnrollRequest, EnrollResponse,
    EnrollmentView, ErrorResponse, LoginRequest, PingRequest, PingResponse, RegisterRequest,
    RepoInfo, SubmitRequest, SubmitResponse, TestOutcome,
};
pub use challenge::{ChallengeId, CHALLENGES};
pub use enrollment::{ChapterProgress, ChapterStatus, Enrollment};
pub use user::User;

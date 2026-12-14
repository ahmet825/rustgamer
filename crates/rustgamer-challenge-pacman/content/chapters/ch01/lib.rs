//! Bölüm 1 — Yönler
//!
//! Oyunun en küçük yapıtaşı: Pacman ve hayaletlerin baktığı yön.
//!
//! Bu bölümde src/ altındaki görevli fonksiyonların gövdelerini uygularsın.
//! Tip tanımları ve imzalar hazırdır; gövdeleri 	odo!() ile doldurman gerekir.

pub mod direction;
pub mod rng;

pub use direction::Direction;
pub use rng::Rng;
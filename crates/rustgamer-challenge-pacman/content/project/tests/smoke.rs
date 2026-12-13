//! Depo sağlığı testi ("smoke test").
//!
//! Bu test her bölümde çalışır ve **öğrencinin henüz bir şey yazmamışken de
//! geçmelidir**. Bu yüzden yalnızca bölüm 1'den itibaren hazır olan, gövdesi
//! verilmiş public API'yi kullanır: projenin derlendiğini hızlıca doğrular.
//!
//! Bölümün kendi davranışını ölçen testler gizlidir ve `submit` sırasında
//! sunucu tarafından eklenir.

use pacman_challenge::Direction;

#[test]
fn crate_public_api_erisilebilir() {
    // Bölüm 1'den itibaren `Direction` her zaman public olmalı.
    let directions = Direction::ALL;
    assert_eq!(directions.len(), 4);
}

#[test]
fn yonler_beklendigi_gibi_hazir() {
    let isimler: Vec<String> = Direction::ALL.iter().map(|d| format!("{d:?}")).collect();
    assert_eq!(
        isimler,
        vec!["Up", "Down", "Left", "Right"],
        "dört yön ve sıraları önemlidir"
    );
}

#[test]
fn rng_deterministik() {
    // `Rng` bölüm 1'den itibaren hazırdır; aynı tohum aynı sonucu vermeli.
    let mut a = pacman_challenge::Rng::new(42);
    let mut b = pacman_challenge::Rng::new(42);
    assert_eq!(a.next_u64(), b.next_u64());
}

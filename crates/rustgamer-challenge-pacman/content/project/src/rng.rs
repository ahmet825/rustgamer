//! Deterministik sözde rastgele sayı üreteci.
//!
//! Oyun mantığı bilinçli olarak `rand` gibi harici bir kütüphaneye bağlı
//! değildir: aynı tohum (seed) her zaman aynı oyunu üretir. Testlerin
//! tekrarlanabilir olmasını sağlayan budur.
//!
//! Algoritma: SplitMix64 ile tohumlama + xorshift64* çekirdek.
//!
//! Üreteç `Cell<u64>` ile sarıldığı için `&self` ile de kullanılabilir; bu
//! sayede `&World` alan bir fonksiyon (örneğin hayalet yön seçimi) de
//! dünyanın üretecinden yararlanabilir.

use std::cell::Cell;

/// Tek tohumdan deterministik sayı üreten üreteç.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng {
    state: Cell<u64>,
}

impl Rng {
    /// Verilen tohumdan üreteç oluşturur.
    ///
    /// `seed == 0` olsa bile üreteç çalışır (tohumlama sıfırı geçersiz kılar).
    pub fn new(seed: u64) -> Self {
        // SplitMix64 ile tohumlama: düşük kaliteli tohumları dağıtır.
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        Self {
            state: Cell::new(z.max(1)),
        }
    }

    /// Sıradaki 64 bitlik ham sayı.
    pub fn next_u64(&self) -> u64 {
        let mut x = self.state.get();
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state.set(x);
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Sıradaki 32 bitlik ham sayı.
    pub fn next_u32(&self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// `[0, 1)` aralığında rastgele bir `f32`.
    pub fn next_f32(&self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// `0..range` aralığında rastgele bir sayı.
    ///
    /// `range == 0` ise `0` döner.
    pub fn gen_range(&self, range: usize) -> usize {
        if range <= 1 {
            return 0;
        }
        (self.next_u64() % range as u64) as usize
    }

    /// Rastgele `bool`.
    pub fn gen_bool(&self) -> bool {
        self.next_u64() & 1 == 1
    }

    /// Diziden rastgele bir eleman.
    pub fn choose<'a, T>(&self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            items.get(self.gen_range(items.len()))
        }
    }
}

impl Default for Rng {
    fn default() -> Self {
        Self::new(0x5DEE_CE66_D)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ayni_tohum_ayni_sonucu_uretir() {
        let a = Rng::new(42);
        let b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn farkli_tohumlar_farkli_dizi_uretir() {
        let a = Rng::new(1);
        let b = Rng::new(2);
        let diff = (0..20).filter(|_| a.next_u64() != b.next_u64()).count();
        assert!(diff > 15, "beklenenden fazla çakışma: {diff}");
    }

    #[test]
    fn gen_range_sinirlari_uzerinde_kalmaz() {
        let rng = Rng::new(7);
        for _ in 0..1_000 {
            assert!(rng.gen_range(5) < 5);
        }
        assert_eq!(rng.gen_range(0), 0);
        assert_eq!(rng.gen_range(1), 0);
    }

    #[test]
    fn next_f32_araligi() {
        let rng = Rng::new(11);
        for _ in 0..1_000 {
            let value = rng.next_f32();
            assert!((0.0..1.0).contains(&value));
        }
    }

    #[test]
    fn sifir_tohum_da_calisir() {
        let rng = Rng::new(0);
        assert_ne!(rng.next_u64(), 0);
    }
}

//! Modul Anggota 3 (Slot, Ekonomi & Basis Data):
//! - T01: operasi matriks/vektor graf 6x6 (A-F) dan contoh SPL 2 variabel
//! - T10: basis, bebas linear, rank & nulitas profil daya tarik buah
//! - T13: matriks transisi Markov 3x3, eigenvektor lambda = 1 & seeded RNG
//! - Slot machine 3-reel, aturan ekonomi, upgrade, pity, dan anti-soft-lock

pub mod rng;
pub mod local_types;
pub mod graph_economy;
pub mod fruit_basis;
pub mod markov;
pub mod economy;

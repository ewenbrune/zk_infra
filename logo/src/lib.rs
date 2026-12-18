//! Mini-Logo : un compilateur (prouvé dans la zkVM) et la machine à tortue qui exécute son binaire.

mod compilateur;
mod machine;

pub use compilateur::compiler;
pub use machine::{executer, svg, Segment};

use serde::{Deserialize, Serialize};

/// Ce que la preuve rend public : « la source de ce hash, compilée, donne le binaire de ce hash ».
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Public {
    pub hash_source: [u8; 32],
    pub hash_binaire: [u8; 32],
}

/// Début de tout binaire : format « tortue », version 1.
pub(crate) const ENTETE: &[u8] = b"TRT1";

/// Instructions du binaire. Les calculs se font sur une pile d'entiers.
pub(crate) mod op {
    pub const FIN: u8 = 0;
    pub const POUSSE: u8 = 1; // suivie d'un i32
    pub const CHARGE: u8 = 2; // suivie du numéro du paramètre, u8
    pub const PLUS: u8 = 3;
    pub const MOINS: u8 = 4;
    pub const FOIS: u8 = 5;
    pub const DIVISE: u8 = 6;
    pub const INFERIEUR: u8 = 7;
    pub const SUPERIEUR: u8 = 8;
    pub const EGAL: u8 = 9;
    pub const AVANCE: u8 = 10;
    pub const DROITE: u8 = 11;
    pub const LEVE: u8 = 12;
    pub const BAISSE: u8 = 13;
    pub const SAUT: u8 = 14; // suivie d'une adresse, u32
    pub const SAUT_SI_FAUX: u8 = 15; // suivie d'une adresse, u32
    pub const BOUCLE: u8 = 16; // suivie de l'adresse de sortie, u32 ; compteur au sommet de la pile
    pub const APPEL: u8 = 17; // suivie d'une adresse, u32, et du nombre de paramètres, u8
    pub const RETOUR: u8 = 18;
}

#[cfg(test)]
mod tests;

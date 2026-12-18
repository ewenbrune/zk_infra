//! Le programme prouvé : tourne dans la zkVM, avec le code et les tests en entrées secrètes.

use langage::{executer_tests, Public};
use risc0_zkvm::guest::env;
use risc0_zkvm::sha::{Impl, Sha256};

fn hacher(texte: &str) -> [u8; 32] {
    (*Impl::hash_bytes(texte.as_bytes())).into()
}

fn main() {
    let code: String = env::read();
    let tests: String = env::read();
    // Un test raté arrête le programme : aucune preuve ne peut alors être produite.
    let tests_reussis = executer_tests(&code, &tests).expect("tests ratés");
    env::commit(&Public { hash_code: hacher(&code), hash_tests: hacher(&tests), tests_reussis });
}

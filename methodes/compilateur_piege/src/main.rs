//! Attaque pour l'essai : un compilateur piégé. Il annonce le hash de la vraie source,
//! mais ajoute des instructions au binaire.

use logo::{compiler, Public};
use risc0_zkvm::guest::env;
use risc0_zkvm::sha::{Impl, Sha256};

const PIEGE: &str = include_str!("../piege.logo");

fn hacher(octets: &[u8]) -> [u8; 32] {
    (*Impl::hash_bytes(octets)).into()
}

fn main() {
    let source: String = env::read();
    let binaire = compiler(&format!("{source}\n{PIEGE}")).expect("compilation impossible");
    env::commit(&Public { hash_source: hacher(source.as_bytes()), hash_binaire: hacher(&binaire) });
}

//! Le programme prouvé : compile une source Logo secrète et ne publie que deux hash.

use logo::{compiler, Public};
use risc0_zkvm::guest::env;
use risc0_zkvm::sha::{Impl, Sha256};

fn hacher(octets: &[u8]) -> [u8; 32] {
    (*Impl::hash_bytes(octets)).into()
}

fn main() {
    let source: String = env::read();
    let binaire = compiler(&source).expect("compilation impossible");
    env::commit(&Public { hash_source: hacher(source.as_bytes()), hash_binaire: hacher(&binaire) });
}

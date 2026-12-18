//! Côté CI : lit le code et les tests secrets, écrit une preuve que les tests passent.
//! Usage : prouveur <code> <tests> <fichier.preuve>

use langage::Public;
use methodes::{INTERPRETE_ELF, INTERPRETE_ID};
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [code, tests, preuve] = &arguments[..] else {
        return Err("usage : prouveur <code> <tests> <fichier.preuve>".into());
    };
    let entrees = [&*fs::read_to_string(code)?, &*fs::read_to_string(tests)?];
    let public: Public = prouveur::prouver(INTERPRETE_ELF, INTERPRETE_ID, &entrees, preuve)?;
    println!("code      {}", hex::encode(public.hash_code));
    println!("tests     {}", hex::encode(public.hash_tests));
    Ok(())
}

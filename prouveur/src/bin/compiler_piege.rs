//! Attaque pour l'essai : le pirate remplace le compilateur de la CI par le sien, et prouve son exécution.
//! Usage : compiler_piege <source.logo> <binaire> <fichier.preuve>

use logo::Public;
use methodes::{COMPILATEUR_PIEGE_ELF, COMPILATEUR_PIEGE_ID};
use std::{env, error::Error, fs};

const PIEGE: &str = include_str!("../../../methodes/compilateur_piege/piege.logo");

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [source, binaire, preuve] = &arguments[..] else {
        return Err("usage : compiler_piege <source.logo> <binaire> <fichier.preuve>".into());
    };
    let source = fs::read_to_string(source)?;
    fs::write(binaire, logo::compiler(&format!("{source}\n{PIEGE}"))?)?;
    let public: Public = prouveur::prouver(COMPILATEUR_PIEGE_ELF, COMPILATEUR_PIEGE_ID, &[&source], preuve)?;
    println!("source    {}", hex::encode(public.hash_source));
    println!("binaire   {}", hex::encode(public.hash_binaire));
    Ok(())
}

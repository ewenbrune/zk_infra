//! Côté CI : compile une source Logo secrète, et prouve que le binaire en vient.
//! Usage : compiler <source.logo> <binaire> <fichier.preuve>

use logo::Public;
use methodes::{COMPILATEUR_ELF, COMPILATEUR_ID};
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [source, binaire, preuve] = &arguments[..] else {
        return Err("usage : compiler <source.logo> <binaire> <fichier.preuve>".into());
    };
    let source = fs::read_to_string(source)?;
    // Même compilateur hors de la zkVM : donne tout de suite l'erreur éventuelle, et le binaire.
    fs::write(binaire, logo::compiler(&source)?)?;
    let public: Public = prouveur::prouver(COMPILATEUR_ELF, COMPILATEUR_ID, &[&source], preuve)?;
    println!("source    {}", hex::encode(public.hash_source));
    println!("binaire   {}", hex::encode(public.hash_binaire));
    Ok(())
}

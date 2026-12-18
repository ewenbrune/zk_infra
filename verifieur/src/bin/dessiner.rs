//! Côté déploiement : n'exécute un binaire Logo que s'il vient de la source approuvée, sans la voir.
//! Usage : dessiner <binaire> <fichier.preuve> <programme> <source> <dessin.svg>

use logo::Public;
use risc0_zkvm::sha::{Impl, Sha256};
use std::{env, error::Error, fs, process::ExitCode, time::Instant};

fn controler(arguments: &[String]) -> Result<String, Box<dyn Error>> {
    let [binaire, preuve, programme, source, dessin] = arguments else {
        return Err("usage : dessiner <binaire> <fichier.preuve> <programme> <source> <dessin.svg>".into());
    };
    let debut = Instant::now();
    let public: Public = verifieur::verifier(preuve, programme)?;
    if hex::encode(public.hash_source) != *source {
        return Err("ce n'est pas la source approuvée".into());
    }
    let binaire = fs::read(binaire)?;
    if Impl::hash_bytes(&binaire).as_bytes() != public.hash_binaire {
        return Err("ce n'est pas le binaire prouvé".into());
    }
    let duree = debut.elapsed().as_millis();
    let traits = logo::executer(&binaire)?;
    fs::write(dessin, logo::svg(&traits))?;
    Ok(format!("{} traits dessinés (vérification en {duree} ms)", traits.len()))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    verifieur::decider(controler(&arguments))
}

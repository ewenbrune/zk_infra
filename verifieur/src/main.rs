//! Côté déploiement : ne voit ni le code ni les tests, seulement la preuve et les trois hash attendus.
//! Usage : verifieur <fichier.preuve> <programme> <code> <tests>

use langage::Public;
use risc0_zkvm::{sha::Digest, Receipt};
use std::{env, error::Error, fs, process::ExitCode, time::Instant};

fn verifier(arguments: &[String]) -> Result<u32, Box<dyn Error>> {
    let [preuve, programme, code, tests] = arguments else {
        return Err("usage : verifieur <fichier.preuve> <programme> <code> <tests>".into());
    };
    let programme: [u8; 32] = hex::decode(programme)?.try_into().map_err(|_| "hash invalide")?;
    let preuve: Receipt = bincode::deserialize(&fs::read(preuve)?)?;

    preuve.verify(Digest::from(programme)).map_err(|e| format!("preuve invalide ({e})"))?;
    let public: Public = preuve.journal.decode()?;
    if hex::encode(public.hash_code) != *code {
        return Err("ce n'est pas le code approuvé".into());
    }
    if hex::encode(public.hash_tests) != *tests {
        return Err("ce ne sont pas les tests approuvés".into());
    }
    Ok(public.tests_reussis)
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let debut = Instant::now();
    match verifier(&arguments) {
        Ok(nombre) => {
            println!("ACCEPTÉ : {nombre} tests passent ({:.0} ms)", debut.elapsed().as_secs_f64() * 1000.0);
            ExitCode::SUCCESS
        }
        Err(erreur) => {
            println!("REFUSÉ : {erreur}");
            ExitCode::FAILURE
        }
    }
}

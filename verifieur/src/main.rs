//! Côté déploiement : ne voit ni le code ni les tests, seulement la preuve et les trois hash attendus.
//! Usage : verifieur <fichier.preuve> <programme> <code> <tests>

use langage::Public;
use std::{env, error::Error, process::ExitCode, time::Instant};

fn controler(arguments: &[String]) -> Result<String, Box<dyn Error>> {
    let [preuve, programme, code, tests] = arguments else {
        return Err("usage : verifieur <fichier.preuve> <programme> <code> <tests>".into());
    };
    let debut = Instant::now();
    let public: Public = verifieur::verifier(preuve, programme)?;
    if hex::encode(public.hash_code) != *code {
        return Err("ce n'est pas le code approuvé".into());
    }
    if hex::encode(public.hash_tests) != *tests {
        return Err("ce ne sont pas les tests approuvés".into());
    }
    Ok(format!("{} tests passent ({} ms)", public.tests_reussis, debut.elapsed().as_millis()))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    verifieur::decider(controler(&arguments))
}

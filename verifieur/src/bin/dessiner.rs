//! Côté déploiement : n'exécute un binaire Logo que s'il vient d'une source approuvée, sans la recompiler.
//! Usage : dessiner <binaire> <fichier.preuve> <fichier.tag> <confiance> <dessin.svg>

use logo::Public;
use risc0_zkvm::sha::{Impl, Sha256};
use std::{env, error::Error, fs, process::ExitCode, time::Instant};
use verifieur::{confiance::Confiance, tag, verifier};

fn controler(arguments: &[String]) -> Result<String, Box<dyn Error>> {
    let [binaire, preuve, fichier_tag, fichier_confiance, dessin] = arguments else {
        return Err("usage : dessiner <binaire> <fichier.preuve> <fichier.tag> <confiance> <dessin.svg>".into());
    };
    let debut = Instant::now();
    let mut confiance = Confiance::charger(fichier_confiance)?;

    // 1. L'auditeur a approuvé cette source, pour ce projet, dans une version assez récente.
    let approbation = tag::ouvrir(&fs::read_to_string(fichier_tag)?, &confiance.auditeur)?;
    if approbation.projet != confiance.projet {
        return Err(format!("tag d'un autre projet : {}", approbation.projet).into());
    }
    if approbation.version < confiance.version_minimum {
        return Err(format!("version {} trop ancienne, minimum {}", approbation.version, confiance.version_minimum).into());
    }
    // 2. La preuve relie cette source à un binaire.
    let public: Public = verifier(preuve, &confiance.compilateur)?;
    if hex::encode(public.hash_source) != approbation.source {
        return Err("ce n'est pas la source approuvée".into());
    }
    // 3. Le binaire reçu est bien celui-là.
    let binaire = fs::read(binaire)?;
    if Impl::hash_bytes(&binaire).as_bytes() != public.hash_binaire {
        return Err("ce n'est pas le binaire prouvé".into());
    }
    let duree = debut.elapsed().as_millis();

    let traits = logo::executer(&binaire)?;
    fs::write(dessin, logo::svg(&traits))?;
    // Désormais, plus de retour à une version antérieure.
    confiance.version_minimum = approbation.version;
    confiance.enregistrer(fichier_confiance)?;
    Ok(format!("{} {}, {} traits dessinés (vérification en {duree} ms)", approbation.projet, approbation.version, traits.len()))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    verifieur::decider(controler(&arguments))
}

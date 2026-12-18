//! Fabrique une preuve et l'enregistre ; commun à `prouveur` et `compiler`.

use risc0_zkvm::{default_prover, serde::from_slice, sha::Digest, ExecutorEnv, ProverOpts};
use serde::de::DeserializeOwned;
use std::{error::Error, fs, time::Instant};

/// Exécute le programme dans la zkVM sur ces entrées secrètes et renvoie ce qu'il rend public.
pub fn prouver<T: DeserializeOwned>(
    programme: &[u8],
    empreinte: impl Into<Digest>,
    entrees: &[&str],
    sortie: &str,
) -> Result<T, Box<dyn Error>> {
    let mut environnement = ExecutorEnv::builder();
    environnement.segment_limit_po2(19); // morceaux plus petits : moins de mémoire
    for entree in entrees {
        environnement.write(entree)?;
    }

    let debut = Instant::now();
    let resultat = default_prover().prove_with_opts(environnement.build()?, programme, &ProverOpts::succinct())?;
    let duree = debut.elapsed().as_secs_f64();

    let octets = bincode::serialize(&resultat.receipt)?;
    fs::write(sortie, &octets)?;
    println!("preuve en {duree:.1} s, {} ko, {} cycles", octets.len() / 1000, resultat.stats.total_cycles);
    println!("programme {}", empreinte.into());
    Ok(from_slice(&resultat.receipt.journal.bytes)?)
}

//! Vérifie une preuve et lit ce qu'elle affirme ; commun à `verifieur` et `dessiner`.

pub mod confiance;
pub mod tag;

use risc0_zkvm::{sha::Digest, Receipt};
use serde::de::DeserializeOwned;
use std::{error::Error, fs, process::ExitCode};

/// Renvoie ce que la preuve affirme, seulement si elle est valide pour ce programme.
pub fn verifier<T: DeserializeOwned>(preuve: &str, programme: &str) -> Result<T, Box<dyn Error>> {
    let programme: [u8; 32] = hex::decode(programme)?.try_into().map_err(|_| "hash invalide")?;
    let preuve: Receipt = bincode::deserialize(&fs::read(preuve)?)?;
    preuve.verify(Digest::from(programme)).map_err(|e| format!("preuve invalide ({e})"))?;
    Ok(preuve.journal.decode()?)
}

/// Affiche la décision ; tout ce qui n'est pas accepté se termine par un échec.
pub fn decider(resultat: Result<String, Box<dyn Error>>) -> ExitCode {
    match resultat {
        Ok(message) => {
            println!("ACCEPTÉ : {message}");
            ExitCode::SUCCESS
        }
        Err(erreur) => {
            println!("REFUSÉ : {erreur}");
            ExitCode::FAILURE
        }
    }
}

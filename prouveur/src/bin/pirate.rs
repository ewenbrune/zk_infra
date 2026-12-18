//! Attaques pour l'essai : fabrique de fausses preuves que le vérifieur doit refuser.
//! Usage : pirate journal|factice <entrée.preuve> <hash du code voulu> <sortie.preuve>

use langage::Public;
use risc0_zkvm::{serde::to_vec, FakeReceipt, InnerReceipt, Receipt, ReceiptClaim};
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [attaque, entree, hash_code, sortie] = &arguments[..] else {
        return Err("usage : pirate journal|factice <entrée> <hash du code> <sortie>".into());
    };
    let vraie: Receipt = bincode::deserialize(&fs::read(entree)?)?;
    let mut public: Public = vraie.journal.decode()?;
    public.hash_code = hex::decode(hash_code)?.try_into().map_err(|_| "hash invalide")?;
    let journal: Vec<u8> = to_vec(&public)?.iter().flat_map(|mot| mot.to_le_bytes()).collect();

    let sceau = match attaque.as_str() {
        // Garder la vraie preuve, mais changer ce qu'elle affirme.
        "journal" => vraie.inner,
        // Preuve vide du mode développement : elle affirme tout, sans rien prouver.
        "factice" => InnerReceipt::Fake(FakeReceipt::new(ReceiptClaim::ok(
            methodes::INTERPRETE_ID,
            journal.clone(),
        ))),
        _ => return Err("attaque inconnue".into()),
    };
    fs::write(sortie, bincode::serialize(&Receipt::new(sceau, journal))?)?;
    Ok(())
}
